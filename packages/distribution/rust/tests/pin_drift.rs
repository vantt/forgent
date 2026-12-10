//! `pin_drift` against the shared golden the doctor row's test also reads: one
//! comparison rule, two readers.

use fgos_distribution::{
    pin_drift, pin_note, PinFile, TrackedDistributionPin, WorkspaceActivationBinding,
};
use serde_json::{json, Value};

const CASES: &str = include_str!("goldens/pin-drift-cases.json");
const ACTIVATION_BASE: &str = include_str!("goldens/activation-binding-minimal.json");

fn activation_of(case: &Value) -> WorkspaceActivationBinding {
    let mut record: Value = serde_json::from_str(ACTIVATION_BASE).unwrap();
    record["artifactDigest"] = case["activation"]["artifactDigest"].clone();
    if let Some(reason) = case["activation"]["pinOverrideReason"].as_str() {
        record["pinOverrideReason"] = json!(reason);
    }
    serde_json::from_value(record).unwrap()
}

fn pin_of(case: &Value) -> Option<TrackedDistributionPin> {
    let pin = case["pin"].as_object()?;
    let mut runtime = json!({ "policy": "exact-digest", "artifactDigest": pin["artifactDigest"] });
    if let Some(tag) = pin.get("releaseVersion") {
        runtime["releaseVersion"] = tag.clone();
    }
    Some(serde_json::from_value(json!({ "schemaVersion": 1, "projectRuntime": runtime })).unwrap())
}

fn pin_file_of(case: &Value) -> PinFile {
    if case["pin"] == "unreadable" {
        return PinFile::Unreadable;
    }
    pin_of(case).map_or(PinFile::Absent, PinFile::Present)
}

#[test]
fn pin_drift_says_exactly_what_the_shared_cases_say() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let line = pin_note(&activation_of(case), &pin_file_of(case));
        assert_eq!(line.as_deref(), case["line"].as_str(), "{}", case["name"]);
    }
}

#[test]
fn an_override_reason_is_carried_only_when_the_activation_has_one() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let by_name = |name: &str| {
        cases["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"].as_str().unwrap().starts_with(name))
            .unwrap()
            .clone()
    };
    let explained = by_name("activation differs and an override");
    let drift = pin_drift(&activation_of(&explained), pin_of(&explained).as_ref()).unwrap();
    assert_eq!(
        drift.override_reason.as_deref(),
        Some("testing the next build")
    );
    let bare = by_name("activation differs with no override");
    let drift = pin_drift(&activation_of(&bare), pin_of(&bare).as_ref()).unwrap();
    assert_eq!(drift.override_reason, None);
}

#[test]
fn a_local_build_upgrade_reads_as_an_explained_override_not_unexplained_drift() {
    let reason = fgos_distribution::init::LOCAL_BUILD_UPGRADE_REASON;
    let mut record: Value = serde_json::from_str(ACTIVATION_BASE).unwrap();
    record["artifactDigest"] = json!("sha256:local");
    record["pinOverrideReason"] = json!(reason);
    let activation: WorkspaceActivationBinding = serde_json::from_value(record).unwrap();
    let pin: TrackedDistributionPin = serde_json::from_value(json!({
        "schemaVersion": 1,
        "projectRuntime": { "policy": "exact-digest", "artifactDigest": "sha256:pinned" }
    }))
    .unwrap();
    let drift = pin_drift(&activation, Some(&pin)).unwrap();
    assert_eq!(drift.override_reason.as_deref(), Some(reason));
    let line = pin_note(&activation, &PinFile::Present(pin)).unwrap();
    assert!(line.contains("upgrade from a local build"), "{line}");
}

/// A release tree with the minimum a stage, preflight and publish accept: a
/// host entry that is a shell script, a legacy-node entry and a manifest whose
/// digest is the canonical digest of its own body.
#[cfg(unix)]
fn write_local_build(root: &std::path::Path) {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;
    let sha = |bytes: &[u8]| format!("sha256:{:x}", Sha256::digest(bytes));
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::create_dir_all(root.join("libexec/legacy-node/bin")).unwrap();
    let host: &[u8] = b"#!/bin/sh\nexit 0\n";
    std::fs::write(root.join("bin/fgos"), host).unwrap();
    std::fs::set_permissions(
        root.join("bin/fgos"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    let legacy: &[u8] = b"console.log('legacy');\n";
    std::fs::write(root.join("libexec/legacy-node/bin/fgos.mjs"), legacy).unwrap();
    let mut manifest = json!({
        "schemaVersion": 1,
        "entries": { "fgos": "bin/fgos" },
        "components": { "legacyNode": {
            "root": "libexec/legacy-node", "entry": "bin/fgos.mjs", "digest": sha(legacy) } },
        "requires": {},
        "stateSchemas": { "read": ["1"], "write": ["1"], "migrations": [] },
        // A target that claims no WAL Git writer, so the fixture needs no native addon.
        "target": { "os": "windows", "arch": "x64" },
        "files": [
            { "path": "bin/fgos", "kind": "file", "digest": sha(host),
              "mode": "755", "class": "immutable-entry" },
            { "path": "libexec/legacy-node/bin/fgos.mjs", "kind": "file", "digest": sha(legacy),
              "mode": "644", "class": "immutable-runtime" }
        ]
    });
    let digest = sha(fgos_distribution::to_canonical_json(&manifest).as_bytes());
    manifest["artifactDigest"] = json!(digest);
    std::fs::write(
        root.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

/// A git workspace whose activation names an older release, with or without a
/// committed pin; returns the workspace root.
#[cfg(unix)]
fn workspace_with_activation(
    base: &std::path::Path,
    name: &str,
    pin: Option<&[u8]>,
) -> std::path::PathBuf {
    let ws = base.join(name);
    std::fs::create_dir_all(ws.join(".fgos/installation")).unwrap();
    let git = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&ws)
        .status()
        .unwrap();
    assert!(git.success());
    let mut record: Value = serde_json::from_str(ACTIVATION_BASE).unwrap();
    record["artifactDigest"] = json!("sha256:older");
    std::fs::write(
        ws.join(".fgos/installation/activation.json"),
        serde_json::to_vec_pretty(&record).unwrap(),
    )
    .unwrap();
    if let Some(bytes) = pin {
        std::fs::write(ws.join(".fgos/distribution.json"), bytes).unwrap();
    }
    ws
}

#[cfg(unix)]
#[test]
fn a_local_build_upgrade_never_writes_the_pin_whether_it_is_present_or_absent() {
    let base = std::env::temp_dir().join(format!("fgos_local_upgrade_pin_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    // The only test in this binary that reads the machine store root.
    std::env::set_var("FGOS_STATE_ROOT", base.join("state"));
    let build = base.join("build");
    write_local_build(&build);

    // Bytes no serializer would produce, so any rewrite shows.
    let committed: &[u8] = b"{\"schemaVersion\":1,  \"projectRuntime\":{\"policy\":\"exact-digest\",\"artifactDigest\":\"sha256:pinned\"}}\n";
    let with_pin = workspace_with_activation(&base, "with-pin", Some(committed));
    let without_pin = workspace_with_activation(&base, "without-pin", None);

    let file_url = format!("file://{}", build.display());
    for ws in [&with_pin, &without_pin] {
        // The closing tail runs the new release's shim; this fixture build is
        // not a runnable fgOS, so only what was written before it is asserted.
        let _ = fgos_distribution::upgrade_workspace(ws, &build);
        let activation: Value = serde_json::from_slice(
            &std::fs::read(ws.join(".fgos/installation/activation.json")).unwrap(),
        )
        .unwrap();
        assert_ne!(
            activation["artifactDigest"],
            json!("sha256:older"),
            "not upgraded"
        );
        assert_eq!(activation["previousArtifactDigest"], json!("sha256:older"));
        assert_eq!(
            activation["pinOverrideReason"],
            json!(fgos_distribution::init::LOCAL_BUILD_UPGRADE_REASON)
        );
    }
    assert_eq!(
        std::fs::read(with_pin.join(".fgos/distribution.json")).unwrap(),
        committed,
        "a local upgrade rewrote the committed pin"
    );
    assert!(
        !without_pin.join(".fgos/distribution.json").exists(),
        "a local upgrade created a pin"
    );

    // `--from file://<dir>` is a local build too: same policy, pin untouched.
    let via_url = workspace_with_activation(&base, "via-file-url", Some(committed));
    let inputs = fgos_distribution::fetch::SourceInputs {
        from_flag: Some(file_url),
        ..Default::default()
    };
    let _ = fgos_distribution::init::upgrade_workspace_resolving(
        &via_url,
        &inputs,
        &fgos_distribution::fetch::DownloadEndpoint::default(),
    );
    let activation = activation_of_ws(&via_url);
    assert_ne!(activation["artifactDigest"], json!("sha256:older"));
    assert_eq!(
        activation["pinOverrideReason"],
        json!(fgos_distribution::init::LOCAL_BUILD_UPGRADE_REASON)
    );
    assert_eq!(
        std::fs::read(via_url.join(".fgos/distribution.json")).unwrap(),
        committed,
        "a file:// upgrade rewrote the committed pin"
    );

    // Repair back to the previous local build keeps the pin and the reason.
    // Point the activation at a later release whose previous one is the staged build.
    let build_digest = activation_of_ws(&with_pin)["artifactDigest"].clone();
    let mut later = activation_of_ws(&with_pin);
    later["artifactDigest"] = json!("sha256:later");
    later["previousArtifactDigest"] = build_digest.clone();
    later["pinOverrideReason"] = Value::Null;
    std::fs::write(
        with_pin.join(".fgos/installation/activation.json"),
        serde_json::to_vec_pretty(&later).unwrap(),
    )
    .unwrap();
    let _ = fgos_distribution::init::repair_workspace(&with_pin);
    let repaired = activation_of_ws(&with_pin);
    assert_eq!(
        repaired["artifactDigest"], build_digest,
        "repair did not run"
    );
    assert_eq!(
        repaired["pinOverrideReason"],
        json!(fgos_distribution::init::LOCAL_BUILD_UPGRADE_REASON)
    );
    assert_eq!(
        std::fs::read(with_pin.join(".fgos/distribution.json")).unwrap(),
        committed,
        "a repair to a local build rewrote the committed pin"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(unix)]
fn activation_of_ws(ws: &std::path::Path) -> Value {
    serde_json::from_slice(&std::fs::read(ws.join(".fgos/installation/activation.json")).unwrap())
        .unwrap()
}

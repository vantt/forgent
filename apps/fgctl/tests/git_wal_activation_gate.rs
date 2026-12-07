//! Real controller admission, including publication and same-digest paths.
// Fence placement and the process scan exist on Linux and Windows only.
#![cfg(any(target_os = "linux", target_os = "windows"))]
use fgos_git::wal::{self, Begin, Intent, OperationKind, Phase, Tip};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Command, Stdio},
};
fn hash(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}
#[test]
fn quiesce_scan_route_with_a_malformed_process_table_is_unavailable() {
    let dir = std::env::temp_dir().join(format!("fgos-scan-route-table-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let table = dir.join("table.json");
    fs::write(&table, r#"[{"pid":1,"cwd":3}]"#).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fgctl"))
        .args(["internal", "quiesce-scan", "--protocol", "1", "--root"])
        .arg(&dir)
        .arg("--process-table")
        .arg(&table)
        .output()
        .unwrap();
    let scan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(scan["result"], "unavailable", "{scan}");
    assert_eq!(out.status.code(), Some(12));
    fs::remove_dir_all(&dir).unwrap();
}
const OS: &str = if cfg!(windows) { "windows" } else { "linux" };
/// The manifest entry is the same on every platform; the workspace shim execs it.
const HOST_ENTRY: &str = "bin/fgos";
/// A Windows release also stages the same bytes as `bin/fgos.exe`, as the real build does.
const HOST_ENTRIES: &[&str] = if cfg!(windows) {
    &["bin/fgos", "bin/fgos.exe"]
} else {
    &["bin/fgos"]
};
/// The addon target the release manifest invariant expects for this OS: its
/// rule is private to the distribution crate (`windows` releases name `win32-x64`).
const ADDON_TARGET: &str = if cfg!(windows) {
    "win32-x64"
} else {
    "linux-x64"
};
/// The Git door trusts only owner-only state directories; Windows has no mode bits to set.
fn owner_only(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[cfg(windows)]
    let _ = path;
}
/// Compiles the stand-in host once per test process and returns its bytes.
#[cfg(windows)]
fn windows_host() -> Vec<u8> {
    use std::sync::OnceLock;
    static HOST: OnceLock<Vec<u8>> = OnceLock::new();
    HOST.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("fgctl-stand-in-host-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("fgos.exe");
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stand_in_host.rs");
        let built = Command::new(rustc)
            .args(["--edition", "2021", "-O"])
            .arg(source)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let bytes = fs::read(&exe).unwrap();
        fs::remove_dir_all(dir).unwrap();
        bytes
    })
    .clone()
}
fn assert_addon_next_step(stderr: &str) {
    let script = if cfg!(windows) {
        "install.ps1"
    } else {
        "install.sh"
    };
    assert!(stderr.contains("git-addon-missing"), "{stderr}");
    assert!(
        stderr.contains(&format!("install script ({script}) for tag v0.1.0-fixture")),
        "{stderr}"
    );
    assert!(
        stderr.contains("restore the global and project config files"),
        "{stderr}"
    );
}
fn candidate(root: &Path, wal: bool) {
    // The tail's last call, `doctor --json`, must answer with a doctor result.
    #[cfg(unix)]
    let host: Vec<u8> = b"#!/bin/sh\ncase \"$*\" in *--json*) echo '{\"data\":{\"ok\":true,\"next\":[],\"checks\":[]}}';; esac\nexit 0\n".to_vec();
    // The workspace shim launches `bin\fgos.exe` directly on Windows, so the host
    // must be a real program; it must not be `fgctl`, whose `init` would take the
    // activation lock the controller still holds while it runs the tail.
    #[cfg(windows)]
    let host: Vec<u8> = windows_host();
    let host = host.as_slice();
    let legacy = b"console.log('fixture');\n";
    fs::create_dir_all(root.join("bin")).unwrap();
    fs::create_dir_all(root.join("libexec/legacy-node/bin")).unwrap();
    for entry in HOST_ENTRIES {
        fs::write(root.join(entry), host).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(root.join(entry), fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    fs::write(root.join("libexec/legacy-node/bin/fgos.mjs"), legacy).unwrap();
    let mut m = serde_json::json!({"schemaVersion":1,"entries":{"fgos":HOST_ENTRY},"releaseVersion":"v0.1.0-fixture","capabilities":if wal { vec!["git-wal-v1"] } else { vec![] },"components":{"legacyNode":{"root":"libexec/legacy-node","entry":"bin/fgos.mjs","digest":hash(legacy)}},"requires":{},"stateSchemas":{"read":["1"],"write":["1"],"migrations":[]},"target":{"os":OS,"arch":"x64"},"files":HOST_ENTRIES.iter().map(|entry| serde_json::json!({"path":entry,"kind":"file","digest":hash(host),"mode":"755","class":"immutable-entry"})).chain([serde_json::json!({"path":"libexec/legacy-node/bin/fgos.mjs","kind":"file","digest":hash(legacy),"mode":"644","class":"immutable-runtime"})]).collect::<Vec<_>>()});
    let addon = b"fixture native addon";
    fs::create_dir_all(root.join("native")).unwrap();
    fs::write(root.join("native/fgos.node"), addon).unwrap();
    m["components"]["nativeAddon"] = serde_json::json!({"path":"native/fgos.node","digest":format!("{:x}",Sha256::digest(addon)),"target":ADDON_TARGET,"napiVersion":8,"capabilities":["git-wal-v1"],"crateChecksums":fgos_distribution::manifest::native_addon_crate_checksums()});
    m["files"].as_array_mut().unwrap().push(serde_json::json!({"path":"native/fgos.node","kind":"file","digest":hash(addon),"mode":"644","class":"immutable-runtime"}));
    let path = root.join("manifest.json");
    fs::write(&path, serde_json::to_vec(&m).unwrap()).unwrap();
    m["artifactDigest"] = fgos_distribution::verify::recompute_artifact_digest(&path)
        .unwrap()
        .into();
    fs::write(path, serde_json::to_vec(&m).unwrap()).unwrap();
}
fn controller(ws: &Path, state: &Path, verb: &str, from: &Path) -> std::process::Output {
    controller_with(ws, state, verb, from, &[])
}
fn controller_with(
    ws: &Path,
    state: &Path,
    verb: &str,
    from: &Path,
    extra: &[&str],
) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_fgctl"))
        .args([verb, "--from"])
        .arg(from)
        .args(extra)
        .current_dir(ws)
        .env("FGOS_STATE_ROOT", state)
        .output()
        .unwrap()
}
fn success(out: std::process::Output) {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
struct Authority;
impl wal::PublicationAuthority for Authority {
    fn validate_publication_borrow(&self, _: &Intent) -> wal::WalResult<()> {
        Ok(())
    }
}
#[test]
fn controller_publication_and_idempotent_paths_enforce_wal_and_keep_the_fence() {
    let root = std::env::temp_dir().join(format!("fgctl-git-c5-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    // A WAL opens only by its real path; Windows may hand out an 8.3 short temp path.
    let root = fgos_process::path::plain_path(&root.canonicalize().unwrap());
    owner_only(&root);
    let ws = root.join("ws");
    fs::create_dir(&ws).unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .arg(&ws)
        .status()
        .unwrap()
        .success());
    // A linked worktree outside the workspace root: only the Git listing the
    // gate passes to quiesce-scan as --dir makes a process there a member.
    let linked = root.join("linked");
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&ws)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .status()
            .unwrap()
            .success())
    };
    git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    owner_only(&state);
    let old = root.join("old");
    let new = root.join("new");
    candidate(&old, false);
    candidate(&new, true);
    success(controller(&ws, &state, "init", &old));
    let scan = Command::new(env!("CARGO_BIN_EXE_fgctl"))
        .args(["internal", "quiesce-scan", "--protocol", "1", "--root"])
        .arg(&ws)
        .env("FGOS_STATE_ROOT", &state)
        .output()
        .unwrap();
    let scan: serde_json::Value = serde_json::from_slice(&scan.stdout).unwrap();
    if scan["result"] == "unavailable" {
        let out = controller(&ws, &state, "upgrade", &new);
        assert!(!out.status.success());
        let message = String::from_utf8_lossy(&out.stderr);
        // The linked worktree listing succeeded; the scan itself refused.
        assert!(
            message.contains("git-predecessor-writer-live")
                && message.contains("process scan unavailable"),
            "{message}"
        );
        assert!(!fgos_holder_lock::tombstone::is_tombstone(
            &ws.join(".fgos/locks/activation.lock"),
            "activation",
            "fgos git"
        ));
        let common = ws.join(".git");
        let journal = wal::Wal::with_filesystem(&common, wal::OsFileSystem).unwrap();
        let intent = Intent {
            kind: OperationKind::PublicationCas,
            request_digest: "1".repeat(64),
            repo_identity: journal.repository_identity().into(),
            resource_set: vec!["refs/fgos/events/test".into()],
            authority_binding: "test".into(),
            writer_identity: "test".into(),
            object_format: fgos_git::ObjectFormat::Sha1,
            expected: Tip::Absent,
            next: Tip::Oid("1".repeat(40)),
        };
        let chain = match journal.begin("pending", intent, &Authority).unwrap() {
            Begin::Created(c) => c,
            _ => panic!(),
        };
        let pending_refusal = controller(&ws, &state, "init", &old);
        assert!(!pending_refusal.status.success());
        assert!(String::from_utf8_lossy(&pending_refusal.stderr).contains("git-wal-pending"));
        journal
            .append(&chain, Phase::Outcome(wal::Outcome::AbandonedBeforeAttempt))
            .unwrap();
        eprintln!(
            "C5 refused unavailable real process scan: {}",
            scan["detail"]
        );
        fs::remove_dir_all(root).unwrap();
        return;
    }
    let script = ws.join("fgos.mjs");
    fs::write(
        &script,
        "console.log('ready'); setInterval(()=>{},10000);\n",
    )
    .unwrap();
    let mut writer = Command::new("node")
        .arg(&script)
        .current_dir(&ws)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(writer.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let rejected = controller(&ws, &state, "upgrade", &new);
    writer.kill().unwrap();
    writer.wait().unwrap();
    assert!(!rejected.status.success());
    let message = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        message.contains("git-predecessor-writer-live") && message.contains("fgos.mjs"),
        "{message}"
    );
    let script = linked.join("fgos.mjs");
    fs::write(
        &script,
        "console.log('ready'); setInterval(()=>{},10000);\n",
    )
    .unwrap();
    let mut writer = Command::new("node")
        .arg(&script)
        .current_dir(&linked)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(writer.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let rejected = controller(&ws, &state, "upgrade", &new);
    writer.kill().unwrap();
    writer.wait().unwrap();
    assert!(!rejected.status.success());
    let message = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        message.contains("git-predecessor-writer-live") && message.contains("fgos.mjs"),
        "{message}"
    );
    let other = root.join("other-workspace");
    fs::create_dir(&other).unwrap();
    let other_script = other.join("fgos.mjs");
    fs::write(
        &other_script,
        "console.log('ready'); setInterval(()=>{},10000);\n",
    )
    .unwrap();
    let mut unrelated = Command::new("node")
        .arg(&other_script)
        .args(["run", "--dir"])
        .arg(&other)
        .current_dir(&other)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(unrelated.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let mut directed = Command::new("node")
        .arg(&other_script)
        .args(["run", "--worktree"])
        .arg(&ws)
        .current_dir(&other)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(directed.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let rejected = controller(&ws, &state, "upgrade", &new);
    directed.kill().unwrap();
    directed.wait().unwrap();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("git-predecessor-writer-live"));
    let pin_path = ws.join(".fgos/distribution.json");
    let pin_before = fs::read(&pin_path).unwrap();
    let activated = controller(&ws, &state, "upgrade", &new);
    let unrelated_pid = unrelated.id();
    unrelated.kill().unwrap();
    unrelated.wait().unwrap();
    if !activated.status.success() {
        // Another same-user process whose cwd cannot be read and whose argv could
        // be fgOS (a CI runner's own node process) rightly blocks activation.
        // The gate's own refusal is the one scan: it must be a writer-live
        // refusal and must not name the process of another workspace.
        let message = String::from_utf8_lossy(&activated.stderr);
        assert!(message.contains("git-predecessor-writer-live"), "{message}");
        assert!(
            message.contains("could be fgOS"),
            "the refusal is not the hidden-process class: {message}"
        );
        assert!(
            !message.contains(&format!("pid {unrelated_pid} ")),
            "the refusal names the unrelated process of another workspace: {message}"
        );
        eprintln!("activation refused by a process of this machine: {message}");
        fs::remove_dir_all(root).unwrap();
        return;
    }
    // A local upgrade records the release in the activation and keeps the pin.
    assert_eq!(fs::read(&pin_path).unwrap(), pin_before);
    let fence = ws.join(".fgos/locks/activation.lock");
    assert!(fgos_holder_lock::tombstone::is_tombstone(
        &fence,
        "activation",
        "fgos git"
    ));
    // The fence is written only by activating a WAL-capable release (`new`).
    // The pin still names `old` after the local upgrade, so plain `init --from
    // new` would refuse with a pin mismatch; init takes the documented recovery
    // path `--override-pin` (new is staged by the upgrade), upgrade needs none.
    for (verb, extra) in [
        ("init", &["--override-pin", "prove the init fence"][..]),
        ("upgrade", &[][..]),
    ] {
        fs::remove_dir_all(&fence).unwrap(); // Simulate activation by a pre-C5 controller.
        success(controller_with(&ws, &state, verb, &new, extra));
        assert!(fgos_holder_lock::tombstone::is_tombstone(
            &fence,
            "activation",
            "fgos git"
        ));
    }
    let common = ws.join(".git");
    let journal = wal::Wal::with_filesystem(&common, wal::OsFileSystem).unwrap();
    let intent = Intent {
        kind: OperationKind::PublicationCas,
        request_digest: "1".repeat(64),
        repo_identity: journal.repository_identity().into(),
        resource_set: vec!["refs/fgos/events/test".into()],
        authority_binding: "test".into(),
        writer_identity: "test".into(),
        object_format: fgos_git::ObjectFormat::Sha1,
        expected: Tip::Absent,
        next: Tip::Oid("1".repeat(40)),
    };
    let chain = match journal.begin("pending", intent, &Authority).unwrap() {
        Begin::Created(c) => c,
        _ => panic!(),
    };
    let rejected = controller(&ws, &state, "upgrade", &old);
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("git-wal-pending"));
    journal
        .append(&chain, Phase::Outcome(wal::Outcome::AbandonedBeforeAttempt))
        .unwrap();
    success(controller(&ws, &state, "upgrade", &old));
    assert!(fgos_holder_lock::tombstone::is_tombstone(
        &fence,
        "activation",
        "fgos git"
    ));
    fs::remove_dir_all(root).unwrap();
}

// Unix only: the launching-shell case needs `sh -c`, which Windows does not have.
#[cfg(unix)]
#[test]
fn the_shell_that_launched_the_upgrade_does_not_block_it() {
    let root = std::env::temp_dir().join(format!("fgctl-git-c5-shell-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    owner_only(&root);
    let ws = root.join("ws");
    fs::create_dir(&ws).unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .arg(&ws)
        .status()
        .unwrap()
        .success());
    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    owner_only(&state);
    let (old, new) = (root.join("old"), root.join("new"));
    candidate(&old, false);
    candidate(&new, true);
    success(controller(&ws, &state, "init", &old));
    let scan = Command::new(env!("CARGO_BIN_EXE_fgctl"))
        .args(["internal", "quiesce-scan", "--protocol", "1", "--root"])
        .arg(&ws)
        .env("FGOS_STATE_ROOT", &state)
        .output()
        .unwrap();
    let scan: serde_json::Value = serde_json::from_slice(&scan.stdout).unwrap();
    if scan["result"] == "unavailable" {
        eprintln!("process scan unavailable here: {}", scan["detail"]);
        fs::remove_dir_all(root).unwrap();
        return;
    }
    // The launching shell sits in the workspace and its command text names
    // fgos; the trailing `:` keeps it from exec'ing away into fgctl.
    let script = "echo fgos run; \"$1\" upgrade --from \"$2\"; :";
    let out = Command::new("sh")
        .args(["-c", script, "sh", env!("CARGO_BIN_EXE_fgctl")])
        .arg(&new)
        .current_dir(&ws)
        .env("FGOS_STATE_ROOT", &state)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let message = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !message.contains("git-predecessor-writer-live"),
        "{message}"
    );
    assert!(fgos_holder_lock::tombstone::is_tombstone(
        &ws.join(".fgos/locks/activation.lock"),
        "activation",
        "fgos git"
    ));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn addon_admission_names_missing_payload_or_capability_and_preserves_activation() {
    let root = std::env::temp_dir().join(format!("fgctl-addon-m10-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let ws = root.join("ws");
    fs::create_dir_all(&ws).unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .arg(&ws)
        .status()
        .unwrap()
        .success());
    let state = root.join("state");
    fs::create_dir_all(&state).unwrap();
    // The Git driver refuses a state root that is group or world writable, whatever the umask.
    owner_only(&state);
    let good = root.join("good");
    candidate(&good, false);
    success(controller(&ws, &state, "init", &good));
    let activation = ws.join(".fgos/installation/activation.json");
    let before = fs::read(&activation).unwrap();
    for missing in [true, false] {
        let bad = root.join(if missing { "missing" } else { "capability" });
        // A Windows release is only required to carry the addon when it claims git-wal-v1.
        candidate(&bad, true);
        let manifest = bad.join("manifest.json");
        let mut m: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
        if missing {
            m["components"]
                .as_object_mut()
                .unwrap()
                .remove("nativeAddon");
        } else {
            m["components"]["nativeAddon"]["capabilities"] = serde_json::json!([]);
        }
        m.as_object_mut().unwrap().remove("artifactDigest");
        fs::write(&manifest, serde_json::to_vec(&m).unwrap()).unwrap();
        m["artifactDigest"] = fgos_distribution::verify::recompute_artifact_digest(&manifest)
            .unwrap()
            .into();
        fs::write(&manifest, serde_json::to_vec(&m).unwrap()).unwrap();
        for verb in ["init", "upgrade"] {
            let fresh = root.join(if missing {
                "fresh-missing"
            } else {
                "fresh-capability"
            });
            fs::create_dir_all(&fresh).unwrap();
            assert!(Command::new("git")
                .args(["init", "-q"])
                .arg(&fresh)
                .status()
                .unwrap()
                .success());
            let out = controller(
                if verb == "init" { &fresh } else { &ws },
                &state,
                verb,
                &bad,
            );
            assert!(!out.status.success());
            assert_addon_next_step(&String::from_utf8_lossy(&out.stderr));
            assert_eq!(fs::read(&activation).unwrap(), before);
        }
        success(controller(&ws, &state, "stage", &bad));
        let mut rollback_binding: serde_json::Value = serde_json::from_slice(&before).unwrap();
        rollback_binding["previousArtifactDigest"] = m["artifactDigest"].clone();
        fs::write(&activation, serde_json::to_vec(&rollback_binding).unwrap()).unwrap();
        let rollback_before = fs::read(&activation).unwrap();
        let repair = Command::new(env!("CARGO_BIN_EXE_fgctl"))
            .arg("repair")
            .current_dir(&ws)
            .env("FGOS_STATE_ROOT", &state)
            .output()
            .unwrap();
        assert!(!repair.status.success());
        assert_addon_next_step(&String::from_utf8_lossy(&repair.stderr));
        assert_eq!(fs::read(&activation).unwrap(), rollback_before);
        fs::write(&activation, &before).unwrap();
        let mut parsed: fgos_distribution::manifest::ReleaseManifest =
            serde_json::from_value(m).unwrap();
        parsed.target.os = "windows".into();
        parsed.target.arch = "x64".into();
        parsed.components.native_addon = None;
        assert!(fgos_distribution::verify::require_git_addon(&parsed).is_err());
        parsed.capabilities.clear();
        assert!(fgos_distribution::verify::require_git_addon(&parsed).is_ok());
    }
    fs::remove_dir_all(root).unwrap();
}

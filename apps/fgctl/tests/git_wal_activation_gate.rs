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
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-scan-route-table-{}", std::process::id()));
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
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgctl-stand-in-host-{}", std::process::id()));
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
/// A staged release as this build writes it: schema version 2, one content payload, nothing of Node.
fn candidate(root: &Path, wal: bool) {
    stage_candidate(root, wal, 2);
}
/// A staged release as one built before the content payload: schema version 1, a Node payload and the native addon
/// it loaded. `fgctl` must still verify and reactivate one, so a rollback to an older release keeps working.
fn candidate_v1(root: &Path, wal: bool) {
    stage_candidate(root, wal, 1);
}
fn stage_candidate(root: &Path, wal: bool, version: u32) {
    // The tail's last call, `doctor --json`, must answer with a doctor result.
    #[cfg(unix)]
    let host: Vec<u8> = b"#!/bin/sh\ncase \"$*\" in *--json*) echo '{\"data\":{\"ok\":true,\"next\":[],\"checks\":[]}}';; esac\nexit 0\n".to_vec();
    // The workspace shim launches `bin\fgos.exe` directly on Windows, so the host
    // must be a real program; it must not be `fgctl`, whose `init` would take the
    // activation lock the controller still holds while it runs the tail.
    #[cfg(windows)]
    let host: Vec<u8> = windows_host();
    let host = host.as_slice();
    fs::create_dir_all(root.join("bin")).unwrap();
    for entry in HOST_ENTRIES {
        #[cfg(unix)]
        fgos_process::test_support::install_script(&root.join(entry), host);
        #[cfg(windows)]
        fs::write(root.join(entry), host).unwrap();
    }
    let (payload, payload_file): (&[u8], &str) = if version == 1 {
        (
            b"console.log('fixture');\n",
            "libexec/legacy-node/bin/fgos.mjs",
        )
    } else {
        (b"# shipped content\n", "share/fgos/core/README.md")
    };
    fs::create_dir_all(root.join(payload_file).parent().unwrap()).unwrap();
    fs::write(root.join(payload_file), payload).unwrap();
    let mut m = serde_json::json!({"schemaVersion":version,"entries":{"fgos":HOST_ENTRY},"releaseVersion":"v0.1.0-fixture","capabilities":if wal { vec!["git-wal-v1"] } else { vec![] },"components":{},"requires":{},"stateSchemas":{"read":["1"],"write":["1"],"migrations":[]},"target":{"os":OS,"arch":"x64"},"files":HOST_ENTRIES.iter().map(|entry| serde_json::json!({"path":entry,"kind":"file","digest":hash(host),"mode":"755","class":"immutable-entry"})).chain([serde_json::json!({"path":payload_file,"kind":"file","digest":hash(payload),"mode":"644","class":"immutable-runtime"})]).collect::<Vec<_>>()});
    if version == 1 {
        m["components"]["legacyNode"] = serde_json::json!({"root":"libexec/legacy-node","entry":"bin/fgos.mjs","digest":hash(payload)});
        m["requires"]["node"] = serde_json::json!(">=18");
        // An older release's addon entry is read as it stands: its bytes are proved by their `files[]` row.
        let addon = b"fixture native addon";
        fs::create_dir_all(root.join("native")).unwrap();
        fs::write(root.join("native/fgos.node"), addon).unwrap();
        m["components"]["nativeAddon"] = serde_json::json!({"path":"native/fgos.node","digest":format!("{:x}",Sha256::digest(addon)),"target":"linux-x64","napiVersion":8,"capabilities":["git-wal-v1"],"crateChecksums":{}});
        m["files"].as_array_mut().unwrap().push(serde_json::json!({"path":"native/fgos.node","kind":"file","digest":hash(addon),"mode":"644","class":"immutable-runtime"}));
    } else {
        m["components"]["payload"] =
            serde_json::json!({"root":"share/fgos","digest":"sha256:pending"});
        m["artifactDigest"] = serde_json::json!("sha256:pending");
        let parsed = fgos_distribution::manifest::parse_manifest_str(&m.to_string()).unwrap();
        m["components"]["payload"]["digest"] =
            fgos_distribution::verify::content_payload_digest(&parsed, "share/fgos")
                .unwrap()
                .into();
    }
    m.as_object_mut().unwrap().remove("artifactDigest");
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
    let root =
        fgos_process::test_support::temp_dir().join(format!("fgctl-git-c5-{}", std::process::id()));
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
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgctl-git-c5-shell-{}", std::process::id()));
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

/// Schema version 2 is read by this `fgctl` in both directions of an upgrade: it activates a version 2 release
/// over an older version 1 one, and `fgctl repair` rolls back to that version 1 release.
#[test]
fn an_upgrade_to_a_version_2_release_rolls_back_to_the_version_1_release_before_it() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgctl-manifest-v2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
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
    let digest = |release: &Path| -> String {
        let m: serde_json::Value =
            serde_json::from_slice(&fs::read(release.join("manifest.json")).unwrap()).unwrap();
        m["artifactDigest"].as_str().unwrap().to_owned()
    };
    let active = || -> serde_json::Value {
        serde_json::from_slice(&fs::read(ws.join(".fgos/installation/activation.json")).unwrap())
            .unwrap()
    };
    let old = root.join("old");
    candidate_v1(&old, false);
    success(controller(&ws, &state, "init", &old));
    assert_eq!(active()["artifactDigest"], digest(&old));

    let new = root.join("new");
    candidate(&new, false);
    success(controller(&ws, &state, "upgrade", &new));
    assert_eq!(active()["artifactDigest"], digest(&new));
    assert_eq!(active()["previousArtifactDigest"], digest(&old));

    let repair = Command::new(env!("CARGO_BIN_EXE_fgctl"))
        .arg("repair")
        .current_dir(&ws)
        .env("FGOS_STATE_ROOT", &state)
        .output()
        .unwrap();
    success(repair);
    assert_eq!(active()["artifactDigest"], digest(&old));
    fs::remove_dir_all(root).unwrap();
}

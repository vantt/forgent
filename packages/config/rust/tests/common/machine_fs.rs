//! Shared by the runners that lay machine files out on a real disk and hold a real lock from a
//! child process: `machine_files.rs`, `relocate.rs` and `write_concurrency.rs` include this file by path.
#![allow(dead_code)]
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use fgos_config::snapshot::{SnapshotError, SnapshotRequest};
use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
use serde_json::Value;

const ROLE: &str = "MACHINE_TEST_LOCK";
const NAME: &str = "MACHINE_TEST_LOCK_NAME";
const READY: &str = "MACHINE_TEST_READY";

/// The `--exact` name of the `child_entry` test of the module that calls it, from that module's
/// `module_path!()`. libtest names a test by its path from the crate root, so a file joined into
/// `tests/all.rs` answers to `machine_files::child_entry` while `module_path!()` there is
/// `all::machine_files` (the binary's own name comes first); a file that keeps a target of its own
/// answers to the bare `child_entry`.
pub fn test_name(in_module: &str, name: &str) -> String {
    match in_module.split_once("::") {
        Some((_binary, path)) => format!("{path}::{name}"),
        None => name.to_owned(),
    }
}

/// The same for the `child_entry` test that shares this file.
pub fn child_entry(in_module: &str) -> String {
    test_name(in_module, "child_entry")
}

/// The body of the child test `child_entry`: take the lock named by the environment, say so, keep
/// it until killed. Does nothing without the environment.
pub fn child_body() {
    let Ok(path) = std::env::var(ROLE) else {
        return;
    };
    let resource = Resource::new(std::env::var(NAME).unwrap(), PathBuf::from(path));
    let Acquire::Acquired(held) = acquire(&resource, Mode::Ex, Wait::Ms(20_000), 2000) else {
        panic!("child could not take the lock");
    };
    fs::write(std::env::var(READY).unwrap(), "held").unwrap();
    let _keep = held;
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

/// A child killed and reaped when dropped.
pub struct Holder(pub Child);
impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts a child of this test binary that holds `global-config` under `dir/locks`.
pub fn hold(dir: &Path, entry: &str) -> Holder {
    hold_lock(
        dir,
        "global-config",
        &dir.join("locks/global-config.lock"),
        entry,
    )
}

/// Starts a child of this test binary that holds the lock `name` at `lock`, and returns once it does.
/// `entry` is the `--exact` name of the calling module's `child_entry` test ([`child_entry`]).
pub fn hold_lock(dir: &Path, name: &str, lock: &Path, entry: &str) -> Holder {
    let ready = dir.join("ready");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let args = ["--exact", entry, "--nocapture", "--test-threads", "1"];
    let child = Command::new(std::env::current_exe().unwrap())
        .args(args)
        .env(ROLE, lock)
        .env(NAME, name)
        .env(READY, &ready)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut holder = Holder(child);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !ready.exists() {
        assert!(
            holder.0.try_wait().unwrap().is_none(),
            "the holder exited early"
        );
        assert!(Instant::now() < deadline, "the holder never took the lock");
        std::thread::sleep(Duration::from_millis(5));
    }
    holder
}

pub fn octal(text: &str) -> u32 {
    u32::from_str_radix(text, 8).unwrap()
}

pub fn mode_of(path: &Path) -> String {
    format!(
        "{:o}",
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    )
}

/// Lays a case out: `files` (lines), then `raw` (exact bytes; `@PAD@` is `pad` letters), `dirs`,
/// `links` (path to the relative target it links to) and `modes` (path to octal).
pub fn lay(dir: &Path, input: &Value) -> SnapshotRequest {
    let req = super::common::lay_out(dir, input);
    fs::create_dir_all(dir.join("home")).unwrap();
    fs::create_dir_all(dir.join("project")).unwrap();
    let pad = "a".repeat(input["pad"].as_u64().unwrap_or(0) as usize);
    for (rel, text) in input["raw"].as_object().into_iter().flatten() {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text.as_str().unwrap().replace("@PAD@", &pad)).unwrap();
    }
    for rel in input["dirs"].as_array().into_iter().flatten() {
        fs::create_dir_all(dir.join(rel.as_str().unwrap())).unwrap();
    }
    for (rel, target) in input["links"].as_object().into_iter().flatten() {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        symlink(dir.join(target.as_str().unwrap()), path).unwrap();
    }
    for (rel, mode) in input["modes"].as_object().into_iter().flatten() {
        let perms = fs::Permissions::from_mode(octal(mode.as_str().unwrap()));
        fs::set_permissions(dir.join(rel), perms).unwrap();
    }
    req
}

/// What a person could read of a refusal: its text and both debug forms.
pub fn shown(error: &SnapshotError) -> String {
    match error {
        SnapshotError::Refused(all) => all.iter().map(|r| format!("{r} {r:?} {r:#?}")).collect(),
        SnapshotError::Io(error) => format!("{error} {error:?}"),
    }
}

/// A refusal is the one `want` names (`code`, and `path`, `file`, `reason` when it gives them) and
/// shows no sentinel; without a `code` in `want` the result must be a success.
pub fn check_refusal(id: &str, sentinels: &Value, want: &Value, got: Result<(), SnapshotError>) {
    let Err(error) = got else {
        assert!(want["code"].is_null(), "{id}: expected a refusal");
        return;
    };
    let text = shown(&error);
    for sentinel in sentinels.as_array().into_iter().flatten() {
        let sentinel = sentinel.as_str().unwrap();
        assert!(!text.contains(sentinel), "{id}: a value leaked: {text}");
    }
    let SnapshotError::Refused(all) = &error else {
        panic!("{id}: {error:?}");
    };
    let detail = all[0].detail.clone().unwrap_or_default();
    assert_eq!(Some(all[0].code), want["code"].as_str(), "{id}: {text}");
    for (key, have) in [
        ("path", all[0].path.clone()),
        ("file", all[0].file.clone()),
        ("reason", detail.keyword.clone()),
    ] {
        if let Some(want) = want[key].as_str() {
            assert_eq!(have.as_deref(), Some(want), "{id}: {text}");
        }
    }
}

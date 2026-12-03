#![cfg(unix)]
//! A confined process whose state root is read-only still opens the event store: the Git driver
//! probes its floor in temp scratch and records nothing, so a sandboxed census scan finishes.
mod common;
use common::Repo;
use fgos_event_store::resolve::resolve_repo;
use std::{fs, os::unix::fs::PermissionsExt};

struct Restore(std::path::PathBuf, fs::Permissions);
impl Drop for Restore {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, self.1.clone());
    }
}

#[test]
fn the_event_store_opens_from_a_read_only_state_root() {
    let repo = Repo::new();
    let state_root = repo.root.join("state-root");
    // Setup prepared the root's directories earlier; the sandboxed process only reads it.
    drop(fgos_git::GitDriver::new(&state_root).unwrap());
    let restore = Restore(
        state_root.clone(),
        fs::metadata(&state_root).unwrap().permissions(),
    );
    fs::set_permissions(&state_root, fs::Permissions::from_mode(0o500)).unwrap();
    let (driver, handle) = resolve_repo(&repo.root, &state_root, &repo.root, false)
        .expect("a read-only state root still resolves the repository");
    let floor = driver
        .git_floor_verdict()
        .expect("the floor is probed in temp scratch");
    assert!(floor.supported, "{floor:?}");
    drop(handle);
    drop(restore);
    assert!(
        !state_root.join("git-floor-verdict.json").exists(),
        "a verdict probed in temp scratch is never recorded"
    );
}

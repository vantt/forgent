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

#[test]
fn the_unsealed_age_reads_on_a_read_only_mount_without_taking_or_creating_the_append_lock() {
    let repo = Repo::new();
    repo.append(1);
    let lock = repo.layout.root.join("locks/event-append.lock");
    let locks_dir = lock.parent().unwrap().to_path_buf();
    let _ = fs::remove_file(&lock);
    fs::create_dir_all(&locks_dir).unwrap();
    let restore = Restore(
        locks_dir.clone(),
        fs::metadata(&locks_dir).unwrap().permissions(),
    );
    fs::set_permissions(&locks_dir, fs::Permissions::from_mode(0o500)).unwrap();
    if fs::File::create(locks_dir.join("probe")).is_ok() {
        // A superuser ignores the mode; the mount is not read-only for it.
        let _ = fs::remove_file(locks_dir.join("probe"));
        return;
    }
    let age = fgos_event_store::seal::oldest_unsealed_age_sec(
        &repo.layout,
        std::slice::from_ref(&repo.stream),
    )
    .expect("a read needs no write access to the lock directory");
    assert!(age > 0, "the appended event has an age");
    fgos_event_store::diagnostics::maintenance(&repo.layout)
        .expect("the maintenance read runs on a read-only lock directory");
    assert!(!lock.exists(), "a read never creates the append lock");
    drop(restore);
}

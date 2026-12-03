//! Owning proof that a path outside any repository is answered from the disk topology before the floor probe
//! can spawn Git. It is its own test binary because the floor verdict is cached for the whole process: here it
//! is empty, and `git` on `PATH` is a script that records every spawn.
#![cfg(target_os = "linux")]
use fgos_git::{GitDriver, ResolveRepo};
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn a_path_outside_any_repository_answers_without_spawning_git() {
    let root = std::env::temp_dir().join(format!("fgos-no-git-spawn-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    let marker = root.join("spawned");
    let fake = bin.join("git");
    fs::write(
        &fake,
        format!("#!/bin/sh\necho spawned >> '{}'\nexit 1\n", marker.display()),
    )
    .unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("PATH", &bin);

    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let driver = GitDriver::new(&state).unwrap();

    let outside = root.join("outside");
    fs::create_dir(&outside).unwrap();
    assert!(matches!(
        driver.resolve_repo(&outside, &outside).unwrap(),
        ResolveRepo::NotARepository
    ));
    assert!(!marker.exists(), "git was spawned for a non-repository");
    assert!(!state.join("git-floor-verdict.json").exists());

    // The same driver does spawn Git for a repository: the observable is live, not vacuous.
    let repo = root.join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::write(repo.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let _ = driver.resolve_repo(&repo, &repo);
    assert!(marker.exists(), "a repository path never reached the floor probe");
    let _ = fs::remove_dir_all(&root);
}

//! Owning proof that a path outside any repository is answered from the disk topology before the floor probe
//! can spawn Git. It is its own test binary because the floor verdict is cached for the whole process: in the
//! probe child it is empty, and `git` on `PATH` is a script that records every spawn. The probe runs in a child
//! process (this binary re-executed) so the parent never mutates its own environment.
#![cfg(target_os = "linux")]
use fgos_git::{GitDriver, ResolveRepo};
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

const CHILD_ROOT: &str = "FGOS_GIT_NO_SPAWN_CHILD_ROOT";
const CHILD_TEST: &str = "a_path_outside_any_repository_probe_child";

struct RemoveOnDrop(PathBuf);
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_path_outside_any_repository_answers_without_spawning_git() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-no-git-spawn-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let _cleanup = RemoveOnDrop(root.clone());
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    let marker = root.join("spawned");
    let fake = bin.join("git");
    fgos_process::test_support::install_script(
        &fake,
        format!(
            "#!/bin/sh\necho spawned >> '{}'\nexit 1\n",
            marker.display()
        )
        .as_bytes(),
    );

    let mut path = bin.into_os_string();
    if let Some(old) = std::env::var_os("PATH") {
        path.push(":");
        path.push(old);
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .envs([("TMPDIR", fgos_process::test_support::temp_dir())])
        .args(["--exact", CHILD_TEST, "--nocapture", "--test-threads=1"])
        .env("PATH", path)
        .env(CHILD_ROOT, &root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "probe child failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Child entry: does nothing unless the parent test set the marker variable.
#[test]
fn a_path_outside_any_repository_probe_child() {
    let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    let marker = root.join("spawned");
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
    assert!(
        marker.exists(),
        "a repository path never reached the floor probe"
    );
}

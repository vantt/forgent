//! Owning proof that `config show` on a repository is a read of disk facts: with the fgOS state root pinned
//! to a path that does not exist, the answer is given and the path stays absent. One test body: the provider
//! reads `HOME` and the pinned root, which are process-wide.
#![cfg(all(unix, feature = "host-provider"))]
mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use fgos_config::provider::{answer, ConfigRequest, Verb};

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git {args:?}");
}

#[test]
fn showing_the_config_of_a_repository_never_creates_the_state_root() {
    let dir = common::temp("show-state-root", "all");
    fs::create_dir_all(dir.join("home")).unwrap();
    std::env::set_var("HOME", dir.join("home"));
    std::env::remove_var("FGOS_CONFINED");
    let absent = dir.join("state-never-created");
    std::env::set_var(fgos_holder_lock::state_root::PINNED_ROOT_ENV, &absent);

    let project = dir.join("project");
    fs::create_dir_all(project.join(".fgos")).unwrap();
    git(&project, &["init", "-q"]);

    let shown = answer(&ConfigRequest {
        root: project.clone(),
        verb: Verb::Show { path: None },
    });
    assert!(shown.is_ok(), "show on a repository: {shown:?}");
    assert!(!absent.exists(), "config show created the state root");
}

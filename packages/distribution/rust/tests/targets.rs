use fgos_distribution::targets::{list, reap, Outcome, Reaped};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("fgos-targets-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn layout() -> (Scratch, PathBuf, PathBuf) {
    let root = Scratch::new();
    let worktrees = root.0.join("worktrees");
    let land = root.0.join("main/.fgos/runtime/land/cargo-target");
    for lane in ["closed-lane", "busy-lane", "open-lane"] {
        std::fs::create_dir_all(worktrees.join("targets").join(lane)).unwrap();
    }
    std::fs::create_dir_all(worktrees.join("devhost-target")).unwrap();
    std::fs::create_dir_all(&land).unwrap();
    (root, worktrees, land)
}

fn outcome_of<'a>(done: &'a [Reaped], name: &str) -> &'a Outcome {
    &done
        .iter()
        .find(|r| r.target.dir.ends_with(name))
        .unwrap()
        .outcome
}

#[test]
fn reap_removes_a_closed_lane_target_refuses_one_in_use_and_keeps_the_land_target() {
    let (_root, worktrees, land) = layout();
    let registered = vec![worktrees.join("open-lane")];
    let busy = |dir: &Path| dir.ends_with("busy-lane") || dir.ends_with("cargo-target");
    let targets = list(&worktrees, &land, &registered, &busy);
    assert_eq!(targets.len(), 5);

    let cleaned = RefCell::new(Vec::new());
    let clean = |dir: &Path| {
        cleaned.borrow_mut().push(dir.to_path_buf());
        Ok(())
    };
    let done = reap(targets, &clean);

    assert_eq!(outcome_of(&done, "closed-lane"), &Outcome::Reaped);
    assert_eq!(outcome_of(&done, "devhost-target"), &Outcome::Reaped);
    assert_eq!(outcome_of(&done, "busy-lane"), &Outcome::Kept("in-use"));
    assert_eq!(outcome_of(&done, "open-lane"), &Outcome::Kept("lane-open"));
    assert_eq!(
        outcome_of(&done, "cargo-target"),
        &Outcome::Kept("land-target")
    );
    let mut cleaned = cleaned.into_inner();
    cleaned.sort();
    assert_eq!(
        cleaned,
        vec![
            worktrees.join("devhost-target"),
            worktrees.join("targets/closed-lane")
        ]
    );
}

#[test]
fn the_land_target_is_kept_even_when_no_build_runs() {
    let (_root, worktrees, land) = layout();
    let targets = list(&worktrees, &land, &[], &|_| false);
    let done = reap(targets, &|_| Ok(()));
    assert_eq!(
        outcome_of(&done, "cargo-target"),
        &Outcome::Kept("land-target")
    );
}

#[cfg(unix)]
#[test]
fn a_target_with_an_open_cargo_lock_is_kept_as_in_use_through_the_process_facts() {
    let (_root, worktrees, land) = layout();
    let lock_dir = worktrees.join("targets/closed-lane/debug");
    std::fs::create_dir_all(&lock_dir).unwrap();
    let _held = std::fs::File::create(lock_dir.join(".cargo-lock")).unwrap();
    let targets = list(
        &worktrees,
        &land,
        &[],
        &fgos_distribution::targets::in_use_by_process,
    );
    let done = reap(targets, &|_| Ok(()));
    assert_eq!(outcome_of(&done, "closed-lane"), &Outcome::Kept("in-use"));
}

#[cfg(unix)]
#[test]
fn a_symlinked_targets_root_is_not_followed() {
    let (root, worktrees, land) = layout();
    let outside = root.0.join("outside");
    std::fs::create_dir_all(outside.join("stray-lane")).unwrap();
    std::fs::remove_dir_all(worktrees.join("targets")).unwrap();
    std::os::unix::fs::symlink(&outside, worktrees.join("targets")).unwrap();
    let targets = list(&worktrees, &land, &[], &|_| false);
    assert!(targets.iter().all(|t| !t.dir.ends_with("stray-lane")));
}

#[test]
fn a_failed_clean_is_reported_not_swallowed() {
    let (_root, worktrees, land) = layout();
    let targets = list(&worktrees, &land, &[], &|_| false);
    let done = reap(targets, &|_| Err("cargo missing".to_owned()));
    assert_eq!(
        outcome_of(&done, "closed-lane"),
        &Outcome::Failed("cargo missing".to_owned())
    );
}

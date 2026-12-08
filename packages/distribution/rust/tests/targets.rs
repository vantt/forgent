use fgos_distribution::targets::{
    effective_budgets, head_dirs, list, reap, trim_shared_to_budget_and_floor, trim_to_budget,
    trim_to_budget_and_floor, Outcome, Reaped, TargetKind, Trim,
};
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

/// A release-check target path that does not exist, for layouts that list only the land target and lanes.
fn absent_release(land: &Path) -> PathBuf {
    land.with_file_name("absent-release-target")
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
    let targets = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &registered,
        &busy,
    );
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
    let targets = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &[],
        &|_| false,
    );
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
        &absent_release(&land),
        &absent_release(&land),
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
    let targets = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &[],
        &|_| false,
    );
    assert!(targets.iter().all(|t| !t.dir.ends_with("stray-lane")));
}

#[test]
fn a_failed_clean_is_reported_not_swallowed() {
    let (_root, worktrees, land) = layout();
    let targets = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &[],
        &|_| false,
    );
    let done = reap(targets, &|_| Err("cargo missing".to_owned()));
    assert_eq!(
        outcome_of(&done, "closed-lane"),
        &Outcome::Failed("cargo missing".to_owned())
    );
}

/// A land target holding three profile outputs of 100 bytes each (oldest first), a one-byte marker outside the
/// trimmed directories and the `CACHEDIR.TAG` cargo requires: 301 bytes in all.
fn filled_land_target() -> (Scratch, PathBuf) {
    let root = Scratch::new();
    let land = root.0.join("cargo-target");
    let deps = land.join("debug/deps");
    std::fs::create_dir_all(&deps).unwrap();
    std::fs::write(land.join("CACHEDIR.TAG"), "").unwrap();
    std::fs::write(land.join("debug/.marker"), "x").unwrap();
    for (age, name) in [(3, "oldest"), (2, "middle"), (1, "newest")] {
        let file = deps.join(name);
        std::fs::write(&file, [0u8; 100]).unwrap();
        let when = std::time::SystemTime::now() - std::time::Duration::from_secs(age * 1000);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(when)
            .unwrap();
    }
    (root, land)
}

#[test]
fn an_idle_land_target_over_budget_loses_its_oldest_outputs_until_it_fits() {
    let (_root, land) = filled_land_target();
    let done = trim_to_budget(&land, 250, &|_| false);
    assert_eq!(
        done,
        Trim::Trimmed {
            before: 301,
            after: 201,
            removed: 1
        }
    );
    assert!(!land.join("debug/deps/oldest").exists());
    assert!(land.join("debug/deps/middle").exists());
    assert!(land.join("debug/deps/newest").exists());
    assert!(
        land.join("debug/.marker").exists(),
        "only profile output entries are trimmed"
    );
}

#[test]
fn an_idle_release_check_target_over_budget_is_trimmed_and_listed_with_its_own_kind() {
    let (root, release) = filled_land_target();
    let worktrees = root.0.join("worktrees");
    let land = root.0.join("absent-land");
    let listed = list(
        &worktrees,
        &land,
        &release,
        &absent_release(&land),
        &[],
        &|_| false,
    );
    assert_eq!(listed.len(), 1);
    assert_eq!(
        listed[0].kind,
        fgos_distribution::targets::TargetKind::Release
    );
    let done = trim_to_budget_and_floor(&release, 250, None, 0, &|_| false);
    assert!(matches!(done, Trim::Trimmed { removed: 1, .. }), "{done:?}");
    assert_eq!(
        outcome_of(&reap(listed, &|_| Ok(())), "cargo-target"),
        &Outcome::Kept("release-target")
    );
}

#[test]
fn a_head_target_is_listed_kept_by_reap_and_trimmed_to_its_own_budget_unless_a_process_uses_it() {
    let (root, filled) = filled_land_target();
    let worktrees = root.0.join("worktrees");
    let head = worktrees.join("targets/head-lead-x");
    std::fs::create_dir_all(head.parent().unwrap()).unwrap();
    std::fs::rename(&filled, &head).unwrap();
    assert_eq!(head_dirs(&worktrees), vec![head.clone()]);
    let land = root.0.join("absent-land");
    let listed = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &[],
        &|_| false,
    );
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, TargetKind::Head);
    // A closed lane's head directory is never removed whole: its warm build survives the head's rotation.
    assert_eq!(
        outcome_of(&reap(listed, &|_| Ok(())), "head-lead-x"),
        &Outcome::Kept("head-target")
    );
    let in_use = trim_shared_to_budget_and_floor(&[(head.as_path(), 250)], None, 0, &|_| true);
    assert_eq!(in_use, vec![Trim::InUse { bytes: 301 }]);
    let idle = trim_shared_to_budget_and_floor(&[(head.as_path(), 250)], None, 0, &|_| false);
    assert_eq!(
        idle,
        vec![Trim::Trimmed {
            before: 301,
            after: 201,
            removed: 1
        }]
    );
}

#[test]
fn budgets_exceeding_the_disk_total_minus_the_floor_shrink_in_proportion() {
    let fits = effective_budgets(&[60, 60], 20, Some(200));
    assert_eq!((fits.bytes, fits.clamped), (vec![60, 60], false));
    let clamped = effective_budgets(&[60, 120, 0], 20, Some(120));
    assert!(clamped.clamped);
    assert_eq!(clamped.bytes, vec![33, 66, 0]);
    let unknown = effective_budgets(&[60, 60], 20, None);
    assert!(!unknown.clamped);
}

#[test]
fn a_target_under_its_budget_is_trimmed_while_free_disk_is_under_the_floor() {
    let (_root, land) = filled_land_target();
    // Free disk is 50 bytes short of the floor: the target must shrink to 251 bytes, so the oldest 100-byte
    // output goes (301 -> 201).
    let done = trim_to_budget_and_floor(&land, 1000, Some(950), 1000, &|_| false);
    assert_eq!(
        done,
        Trim::Trimmed {
            before: 301,
            after: 201,
            removed: 1
        }
    );
    let (_root, land) = filled_land_target();
    assert_eq!(
        trim_to_budget_and_floor(&land, 1000, Some(1000), 1000, &|_| false),
        Trim::WithinBudget { bytes: 301 },
        "free disk at the floor trims nothing under budget"
    );
}

#[test]
fn a_target_in_use_is_kept_whole_while_free_disk_is_under_the_floor() {
    let (_root, land) = filled_land_target();
    assert_eq!(
        trim_to_budget_and_floor(&land, 1000, Some(0), 1000, &|_| true),
        Trim::InUse { bytes: 301 }
    );
    assert!(land.join("debug/deps/oldest").exists());
}

#[test]
fn a_land_target_in_use_is_kept_whole_even_over_budget() {
    let (_root, land) = filled_land_target();
    assert_eq!(
        trim_to_budget(&land, 10, &|_| true),
        Trim::InUse { bytes: 301 }
    );
    assert!(land.join("debug/deps/oldest").exists());
}

#[test]
fn a_land_target_within_budget_is_left_alone_and_a_directory_without_the_cargo_mark_is_never_touched(
) {
    let (_root, land) = filled_land_target();
    assert_eq!(
        trim_to_budget(&land, 301, &|_| false),
        Trim::WithinBudget { bytes: 301 }
    );
    std::fs::remove_file(land.join("CACHEDIR.TAG")).unwrap();
    assert_eq!(
        trim_to_budget(&land, 1, &|_| false),
        Trim::WithinBudget { bytes: 0 }
    );
    assert!(land.join("debug/deps/oldest").exists());
}

#[cfg(unix)]
#[test]
fn a_symlinked_output_directory_is_never_followed_by_a_trim() {
    let (root, land) = filled_land_target();
    let outside = root.0.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("keep"), [0u8; 100]).unwrap();
    std::fs::create_dir_all(land.join("release")).unwrap();
    std::os::unix::fs::symlink(&outside, land.join("release/deps")).unwrap();

    let done = trim_to_budget(&land, 1, &|_| false);
    assert!(matches!(done, Trim::Trimmed { removed: 3, .. }), "{done:?}");
    assert!(
        outside.join("keep").exists(),
        "a file behind a symlinked output directory is never removed"
    );
}

#[test]
fn two_idle_targets_together_free_only_the_floor_shortfall() {
    let (_first_root, first) = filled_land_target();
    let (_second_root, second) = filled_land_target();
    // Free disk is 150 bytes short of the floor: the first target frees 200 (two outputs), which covers it, so the
    // second keeps its outputs instead of trimming the same shortfall again.
    let done = trim_shared_to_budget_and_floor(
        &[(first.as_path(), 1000), (second.as_path(), 1000)],
        Some(850),
        1000,
        &|_| false,
    );
    assert_eq!(
        done,
        vec![
            Trim::Trimmed {
                before: 301,
                after: 101,
                removed: 2
            },
            Trim::WithinBudget { bytes: 301 }
        ]
    );
    assert!(second.join("debug/deps/oldest").exists());
}

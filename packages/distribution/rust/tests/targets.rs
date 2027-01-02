use fgos_distribution::targets::{
    effective_budgets, head_dirs, kept_caches, list, reap, trim_by_filesystem,
    trim_shared_to_budget_and_floor, trim_to_budget, trim_to_budget_and_floor, KeptCache, Outcome,
    Reaped, TargetKind, Trim,
};
use fgos_process::facts::{DiskSpace, Volume};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        // The clock reads in microseconds on macOS, so two tests of this process can start in the same tick: the
        // counter keeps their directories apart.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = fgos_process::test_support::temp_dir().join(format!(
            "fgos-targets-{}-{nanos}-{serial}",
            std::process::id()
        ));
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

fn ttl() -> std::time::Duration {
    std::time::Duration::from_secs(7 * 24 * 3600)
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
    let done = reap(targets, ttl(), &clean);

    assert_eq!(outcome_of(&done, "closed-lane"), &Outcome::Reaped);
    assert_eq!(outcome_of(&done, "devhost-target"), &Outcome::Reaped);
    assert_eq!(outcome_of(&done, "busy-lane"), &Outcome::Kept("in-use"));
    assert_eq!(
        outcome_of(&done, "open-lane"),
        &Outcome::Kept("build-recent")
    );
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

// The `pool/<k>` part: the land gate pool is retired, so nothing builds into those children any more and no other
// test lists them; an unused one is reaped, one a process uses is kept, and the land target itself stays.
#[test]
fn the_land_target_is_kept_even_when_no_build_runs_and_its_gate_pool_leftovers_are_reaped() {
    let (_root, worktrees, land) = layout();
    std::fs::create_dir_all(land.join("pool/0")).unwrap();
    std::fs::create_dir_all(land.join("pool/1")).unwrap();
    let targets = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &[],
        &|dir: &Path| dir.ends_with("pool/1"),
    );
    let pool: Vec<_> = targets
        .iter()
        .filter(|t| t.dir.starts_with(&land) && t.dir != land)
        .collect();
    assert_eq!(pool.len(), 2, "each pool slot is listed on its own");
    assert!(pool
        .iter()
        .all(|t| t.kind == TargetKind::Lane && t.lane.is_none() && !t.lane_open));
    let cleaned = RefCell::new(Vec::new());
    let done = reap(targets, ttl(), &|dir: &Path| {
        cleaned.borrow_mut().push(dir.to_path_buf());
        Ok(())
    });
    assert_eq!(
        outcome_of(&done, "cargo-target"),
        &Outcome::Kept("land-target")
    );
    assert_eq!(outcome_of(&done, "pool/0"), &Outcome::Reaped);
    assert_eq!(outcome_of(&done, "pool/1"), &Outcome::Kept("in-use"));
    assert!(cleaned.borrow().contains(&land.join("pool/0")));
    assert!(!cleaned.borrow().contains(&land));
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
    let done = reap(targets, ttl(), &|_| Ok(()));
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
    let done = reap(targets, ttl(), &|_| Err("cargo missing".to_owned()));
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
        fgos_process::test_support::set_modified(&file, when);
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
        outcome_of(&reap(listed, ttl(), &|_| Ok(())), "cargo-target"),
        &Outcome::Kept("release-target")
    );
}

#[test]
fn a_head_target_is_listed_and_trimmed_to_its_own_budget_unless_a_process_uses_it() {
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
    // The shared trim completes the fixture's empty marker before it measures.
    let marked = 301 + fgos_git::CACHEDIR_TAG_SIGNATURE.len() as u64;
    let in_use = trim_shared_to_budget_and_floor(&[(head.as_path(), 250)], None, 0, &|_| true);
    assert_eq!(in_use, vec![Trim::InUse { bytes: marked }]);
    let idle = trim_shared_to_budget_and_floor(&[(head.as_path(), 250)], None, 0, &|_| false);
    assert_eq!(
        idle,
        vec![Trim::Trimmed {
            before: marked,
            after: marked - 100,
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
        Trim::Unmarked { bytes: 301 }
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
    // The shared trim completes each fixture's empty marker before it measures.
    let marked = 301 + fgos_git::CACHEDIR_TAG_SIGNATURE.len() as u64;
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
                before: marked,
                after: marked - 200,
                removed: 2
            },
            Trim::WithinBudget { bytes: marked }
        ]
    );
    assert!(second.join("debug/deps/oldest").exists());
}

fn age_tree(path: &Path, age: std::time::Duration) {
    let when = std::time::SystemTime::now() - age;
    for entry in std::fs::read_dir(path).unwrap().flatten() {
        if entry.file_type().unwrap().is_dir() {
            age_tree(&entry.path(), age);
        } else {
            fgos_process::test_support::set_modified(&entry.path(), when);
        }
    }
    fgos_process::test_support::set_modified(path, when);
}

/// Owns the reap of head cargo directories (it replaces the test
/// `a_head_target_is_listed_kept_by_reap_and_trimmed_to_its_own_budget_unless_a_process_uses_it`): the reap
/// writes the marker `cargo clean` requires into a closed head's directory before cleaning it, so a directory
/// created without one is removed too. No earlier test proves the age and use rules for heads.
#[test]
fn a_reap_removes_the_cargo_directory_of_a_closed_head_that_no_process_uses_and_keeps_one_built_within_the_ttl(
) {
    let root = Scratch::new();
    let worktrees = root.0.join("worktrees");
    let targets = worktrees.join("targets");
    let old = std::time::Duration::from_secs(10 * 24 * 3600);
    for name in ["head-unmarked", "head-marked", "head-recent", "head-busy"] {
        let dir = targets.join(name);
        std::fs::create_dir_all(dir.join("debug/deps")).unwrap();
        std::fs::write(dir.join("debug/deps/out"), [0u8; 10]).unwrap();
        if name != "head-unmarked" {
            std::fs::write(dir.join("CACHEDIR.TAG"), "").unwrap();
        }
        if name != "head-recent" {
            age_tree(&dir, old);
        }
    }
    #[cfg(unix)]
    {
        let elsewhere = root.0.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, targets.join("head-linked-away")).unwrap();
    }
    let land = root.0.join("absent-land");
    let listed = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &absent_release(&land),
        &[],
        &|dir| dir.ends_with("head-busy"),
    );
    // A symlinked entry is never listed, so never touched.
    assert!(listed.iter().all(|t| !t.dir.ends_with("head-linked-away")));

    let cleaned = RefCell::new(Vec::new());
    let clean = |dir: &Path| {
        // `cargo clean` refuses a directory without the marker: the reap must have written it first.
        assert!(dir.join("CACHEDIR.TAG").is_file(), "{dir:?} has no marker");
        cleaned.borrow_mut().push(dir.to_path_buf());
        Ok(())
    };
    let done = reap(listed, ttl(), &clean);

    assert_eq!(outcome_of(&done, "head-unmarked"), &Outcome::Reaped);
    assert_eq!(outcome_of(&done, "head-marked"), &Outcome::Reaped);
    assert_eq!(
        outcome_of(&done, "head-recent"),
        &Outcome::Kept("head-recent")
    );
    assert_eq!(outcome_of(&done, "head-busy"), &Outcome::Kept("in-use"));
    let mut cleaned = cleaned.into_inner();
    cleaned.sort();
    assert_eq!(
        cleaned,
        vec![targets.join("head-marked"), targets.join("head-unmarked")]
    );
    assert!(!root.0.join("elsewhere/CACHEDIR.TAG").exists());
    // The marker the reap wrote is the shared signature.
    assert_eq!(
        std::fs::read_to_string(targets.join("head-unmarked/CACHEDIR.TAG")).unwrap(),
        fgos_git::CACHEDIR_TAG_SIGNATURE
    );
}

/// Behaviour: the shared trim marks a kept cache that has no marker, then trims it. No earlier test starts from an
/// unmarked directory and expects a trim.
#[test]
fn the_shared_trim_marks_a_kept_cache_and_then_trims_it_to_its_budget() {
    let (_root, filled) = filled_land_target();
    std::fs::remove_file(filled.join("CACHEDIR.TAG")).unwrap();
    let empty_root = Scratch::new();
    let empty = empty_root.0.join("cargo-target");
    std::fs::create_dir_all(&empty).unwrap();
    let done = trim_shared_to_budget_and_floor(
        &[(filled.as_path(), 250), (empty.as_path(), 250)],
        None,
        0,
        &|_| false,
    );
    let tag = fgos_git::CACHEDIR_TAG_SIGNATURE;
    for dir in [&filled, &empty] {
        assert_eq!(
            std::fs::read_to_string(dir.join("CACHEDIR.TAG")).unwrap(),
            tag
        );
    }
    // 1 marker byte, three 100-byte outputs and the signature: one output goes to fit 250.
    let before = 301 + tag.len() as u64;
    assert_eq!(
        done,
        vec![
            Trim::Trimmed {
                before,
                after: before - 100,
                removed: 1
            },
            Trim::WithinBudget {
                bytes: tag.len() as u64
            }
        ]
    );
    assert_eq!(std::fs::read_dir(&empty).unwrap().count(), 1);
}

/// Behaviour: the shared trim creates no cache and never marks or trims through a symlinked one. The existing
/// symlink test covers output directories inside a cache, not the cache itself.
#[cfg(unix)]
#[test]
fn the_shared_trim_leaves_an_absent_cache_absent_and_a_symlinked_one_untouched() {
    for tagged in [false, true] {
        let (root, real) = filled_land_target();
        if !tagged {
            std::fs::remove_file(real.join("CACHEDIR.TAG")).unwrap();
        }
        let link = root.0.join("linked-target");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let absent = root.0.join("absent-target");
        // Free disk is far below the floor, the case that would otherwise size the link itself.
        let done = trim_shared_to_budget_and_floor(
            &[(absent.as_path(), 1), (link.as_path(), 1)],
            Some(0),
            1000,
            &|_| false,
        );
        assert_eq!(
            done,
            vec![
                Trim::WithinBudget { bytes: 0 },
                Trim::Unmarked { bytes: 301 }
            ]
        );
        assert!(!absent.exists());
        assert_eq!(real.join("CACHEDIR.TAG").exists(), tagged);
        assert!(real.join("debug/deps/oldest").exists());
    }
}

// Linux only: the process facts read another process's environment from `/proc`; macOS can hide the environment of
// a copied system program, which would make the "uses it" cases unprovable there.
#[cfg(target_os = "linux")]
mod running_processes {
    use super::Scratch;
    use fgos_distribution::targets::in_use_by_process;
    use std::io::{BufRead, BufReader};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};

    struct Running(Child);

    impl Drop for Running {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// A copy of the shell at `at`, so the process runs under that file name and from that directory. Not `sleep`:
    /// where it is one binary for all the core utilities, a copy under another name exits at once.
    fn program(at: &Path) -> PathBuf {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::copy("/bin/sh", at).unwrap();
        at.to_path_buf()
    }

    fn run(program: &Path, cwd: &Path, target_dir: Option<&str>) -> Running {
        let mut command = Command::new(program);
        // Answers once it runs, then waits on its input until it is killed.
        command
            .args(["-c", "echo ready; read _"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .current_dir(cwd)
            .env_remove("CARGO_TARGET_DIR");
        if let Some(value) = target_dir {
            command.env("CARGO_TARGET_DIR", value);
        }
        // A sibling test forking while the copy was still open for writing makes exec answer "text file busy".
        for _ in 0..100 {
            match command.spawn() {
                Ok(child) => {
                    let mut running = Running(child);
                    let mut ready = String::new();
                    BufReader::new(running.0.stdout.take().unwrap())
                        .read_line(&mut ready)
                        .unwrap();
                    assert_eq!(ready, "ready\n", "{} did not stay up", program.display());
                    return running;
                }
                Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(error) => panic!("{error}"),
            }
        }
        panic!("{} stayed busy", program.display())
    }

    fn dir(root: &Scratch, name: &str) -> PathBuf {
        let path = root.0.join(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn a_cargo_that_names_the_cache_uses_it_and_another_program_with_the_variable_does_not() {
        let root = Scratch::new();
        let cache = dir(&root, "cache");
        let value = cache.to_str().unwrap();
        assert!(!in_use_by_process(&cache));
        {
            let shell = program(&root.0.join("bin/not-cargo"));
            let _other = run(&shell, &root.0, Some(value));
            assert!(!in_use_by_process(&cache), "the variable alone is not use");
        }
        let _cargo = run(&program(&root.0.join("bin/cargo")), &root.0, Some(value));
        assert!(in_use_by_process(&cache));
    }

    #[test]
    fn a_program_running_from_inside_the_cache_uses_it() {
        let root = Scratch::new();
        let cache = dir(&root, "cache");
        let _test_binary = run(&program(&cache.join("debug/deps/unit-1")), &root.0, None);
        assert!(in_use_by_process(&cache));
    }

    #[test]
    fn a_relative_target_directory_is_read_from_the_working_directory_of_that_cargo() {
        // The name is one the test's own working directory (the crate) also resolves.
        let root = Scratch::new();
        let theirs = dir(&root, "work/src");
        let ours = std::env::current_dir().unwrap().join("src");
        assert!(ours.is_dir());
        let cargo = program(&root.0.join("bin/cargo"));
        let _running = run(&cargo, &root.0.join("work"), Some("src"));
        assert!(in_use_by_process(&theirs));
        assert!(!in_use_by_process(&ours));
    }

    #[test]
    fn a_cargo_without_the_variable_uses_the_cache_its_config_file_names() {
        let root = Scratch::new();
        let cache = dir(&root, "cache");
        let other = dir(&root, "other");
        let below = dir(&root, "worktree/crates/one");
        // The file above the worktree names the other cache: only the nearest file counts.
        for (base, named) in [("worktree", &cache), (".", &other)] {
            dir(&root, &format!("{base}/.cargo"));
            std::fs::write(
                root.0.join(base).join(".cargo/config.toml"),
                format!(
                    "[build]\ntarget-dir = {}\n",
                    serde_json::to_string(named.to_str().unwrap()).unwrap()
                ),
            )
            .unwrap();
        }
        let _cargo = run(&program(&root.0.join("bin/cargo")), &below, None);
        assert!(in_use_by_process(&cache));
        assert!(!in_use_by_process(&other));
    }
}

// Why no existing test proves it: the other cases list cargo targets beside the worktrees, never inside one.
#[test]
fn a_finished_roles_build_output_goes_at_once_and_an_idle_worktrees_only_after_the_idle_age() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-worktree-builds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let worktree = root.join("project-worktrees/lane");
    let tagged = |dir: &std::path::Path| {
        std::fs::create_dir_all(dir).unwrap();
        fgos_git::write_cachedir_tag(dir).unwrap();
    };
    let target = worktree.join("target");
    let nested = worktree.join("apps/x/target");
    let stage = worktree.join(".fgos/runtime/git-addon");
    let head = root.join("project-worktrees/targets/head-head_lead-x");
    for dir in [&target, &nested, &head] {
        tagged(dir);
    }
    // Not build output: a source directory that only carries the name, and a stage-like directory in the sources.
    std::fs::create_dir_all(worktree.join("src/target")).unwrap();
    std::fs::create_dir_all(&stage).unwrap();
    std::fs::create_dir_all(worktree.join("git-addon")).unwrap();

    let found = fgos_distribution::targets::worktree_builds(&worktree);
    assert_eq!(found, [nested.clone(), target.clone(), stage.clone()]);

    let listed = list(
        &root.join("project-worktrees"),
        &root.join("land"),
        &root.join("release"),
        &root.join("seat"),
        std::slice::from_ref(&worktree),
        &|_| false,
    );
    let day = std::time::Duration::from_secs(24 * 3600);
    let builds = listed
        .into_iter()
        .filter(|t| t.kind == TargetKind::Build)
        .collect();
    for reaped in reap(builds, day, &|_| panic!("a recent build stays")) {
        assert_eq!(reaped.outcome, Outcome::Kept("build-recent"));
    }

    let clean = |dir: &std::path::Path| {
        assert!(
            dir.join("CACHEDIR.TAG").is_file(),
            "cargo clean needs the marker"
        );
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
    };
    // The worktree's own two directories go with its role, whatever their age.
    let own = root.join("project-worktrees/targets/lane");
    let gate = root.join("project-worktrees/targets/gate-lane");
    for dir in [&own, &gate] {
        tagged(dir);
    }
    let done = fgos_distribution::targets::free_builds(
        Some(&head),
        Some(&root.join("project-worktrees")),
        std::slice::from_ref(&worktree),
        &|dir| dir == nested,
        &clean,
    );
    assert_eq!(done.len(), 6);
    assert!(!head.exists() && !target.exists() && !stage.exists());
    assert!(!own.exists() && !gate.exists());
    assert!(nested.is_dir(), "a directory a process uses is kept");
    assert!(worktree.join("src/target").is_dir());
    std::fs::remove_dir_all(&root).unwrap();
}

/// A marked cache holding one build output of `size` bytes, last built `age` ago.
fn built(dir: &Path, size: usize, age: std::time::Duration) -> PathBuf {
    let output = dir.join("debug/deps/unit");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    std::fs::write(&output, vec![0u8; size]).unwrap();
    std::fs::write(dir.join("CACHEDIR.TAG"), "Signature").unwrap();
    let at = std::time::SystemTime::now() - age;
    for path in [
        output,
        dir.join("CACHEDIR.TAG"),
        dir.join("debug/deps"),
        dir.join("debug"),
        dir.to_path_buf(),
    ] {
        fgos_process::test_support::set_modified(&path, at);
    }
    dir.to_path_buf()
}

#[test]
fn a_floor_is_judged_and_trimmed_on_the_filesystem_holding_each_directory_oldest_idle_first() {
    let root = Scratch::new();
    let main = root.0.join("main");
    let other = root.0.join("worktrees");
    let day = std::time::Duration::from_secs(24 * 3600);
    let land = built(&main.join("land"), 100, 9 * day);
    let old_head = built(&other.join("targets/head-old"), 100, 3 * day);
    let new_head = built(&other.join("targets/head-new"), 100, day);
    let lane = built(&other.join("targets/lane"), 100, 2 * day);
    let busy = built(&other.join("targets/busy"), 100, 4 * day);
    let kept: Vec<KeptCache> = [&land, &old_head, &new_head]
        .into_iter()
        .map(|dir| KeptCache {
            dir: dir.clone(),
            budget: None,
        })
        .collect();
    // The main checkout's filesystem has room; the worktrees' one is 150 bytes short of the floor.
    let probe = |dir: &Path| {
        let (id, free_bytes) = if dir.starts_with(&other) {
            (2, 850)
        } else {
            (1, 5000)
        };
        Some(Volume {
            id,
            space: DiskSpace {
                total_bytes: 10_000,
                free_bytes,
            },
        })
    };
    let idle = || {
        vec![
            new_head.clone(),
            lane.clone(),
            busy.clone(),
            old_head.clone(),
        ]
    };

    let done = trim_by_filesystem(&kept, &idle, 1000, &probe, &|dir| dir == busy);

    let output = |dir: &Path| dir.join("debug/deps/unit").exists();
    assert!(output(&land), "the filesystem with room is left alone");
    assert!(
        !output(&old_head),
        "the longest unbuilt idle cache goes first"
    );
    assert!(!output(&lane), "then the next, until the floor is covered");
    assert!(
        output(&new_head),
        "the newest stays once the floor is covered"
    );
    assert!(output(&busy), "a cache in use is kept whole");
    assert!(matches!(done.kept[1], Trim::Trimmed { .. }));
    assert_eq!(done.others.len(), 2, "{:?}", done.others);
    assert!(old_head.is_dir(), "only outputs go; the directory stays");
}

// No existing test proves this: the reap and cap rules of a worktree's own build directories, open or gone, and of
// the shared seat directory they replaced.
#[test]
fn a_worktrees_own_build_directories_go_when_idle_or_gone_and_keep_what_fgos_did_not_make() {
    let (root, worktrees, land) = layout();
    let targets = worktrees.join("targets");
    let week = std::time::Duration::from_secs(8 * 24 * 3600);
    // Marked as cargo marks a directory it created.
    let made = |dir: &Path, age: std::time::Duration| {
        let dir = built(dir, 10, age);
        std::fs::remove_file(dir.join("CACHEDIR.TAG")).unwrap();
        fgos_git::write_cachedir_tag(&dir).unwrap();
        dir
    };
    let idle = |name: &str| made(&targets.join(name), week);
    let fresh = |name: &str| made(&targets.join(name), std::time::Duration::ZERO);
    for dir in [idle("idle-one"), idle("gate-idle-one"), idle("gone")] {
        age_tree(&dir, week);
    }
    fresh("working");
    // A directory made for a worker that has built nothing yet, and one left by a removed worktree.
    for name in ["working-new", "gone-new"] {
        std::fs::create_dir_all(targets.join(name)).unwrap();
        fgos_git::write_cachedir_tag(&targets.join(name)).unwrap();
    }
    std::fs::create_dir_all(targets.join("a-checkout/.git")).unwrap();
    let seat = made(&root.0.join("seat-target"), week);
    age_tree(&seat, week);
    let registered = ["idle-one", "working", "working-new"]
        .map(|name| worktrees.join(name))
        .to_vec();
    let listed: Vec<_> = list(
        &worktrees,
        &land,
        &absent_release(&land),
        &seat,
        &registered,
        &|_| false,
    )
    .into_iter()
    .filter(|t| {
        t.kind == TargetKind::Seat || t.kind == TargetKind::Worktree && t.dir.starts_with(&targets)
    })
    .collect();
    let cleaned = RefCell::new(Vec::new());
    let done = reap(listed, ttl(), &|dir: &Path| {
        cleaned.borrow_mut().push(dir.to_path_buf());
        fgos_distribution::targets::remove_marked(dir)
    });

    for name in [
        "idle-one",
        "gate-idle-one",
        "gone",
        "gone-new",
        "seat-target",
    ] {
        assert_eq!(outcome_of(&done, name), &Outcome::Reaped, "{name}");
    }
    for name in ["working", "working-new"] {
        assert_eq!(
            outcome_of(&done, name),
            &Outcome::Kept("build-recent"),
            "{name}"
        );
    }
    assert_eq!(outcome_of(&done, "a-checkout"), &Outcome::Kept("checkout"));
    // A directory with only the marker goes without cargo.
    assert!(!targets.join("gone-new").exists());
    assert!(!cleaned.borrow().iter().any(|dir| dir.ends_with("gone-new")));
    // Scratch without the marker is not removed by the fallback.
    let scratch = targets.join("scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    std::fs::write(scratch.join("notes"), "x").unwrap();
    assert!(fgos_distribution::targets::remove_marked(&scratch).is_err());
    assert!(scratch.join("notes").is_file());
    assert!(fgos_distribution::targets::lane_dirs(&worktrees).contains(&scratch));
}

// No other test proves this: the gate-seat and branch-point directories are kept and trimmed like the release target,
// and one a process uses is kept whole.
#[test]
fn gate_seat_and_branch_point_directories_are_listed_kept_and_trimmed_unless_a_process_uses_them() {
    let root = Scratch::new();
    let seat = root.0.join(".fgos/runtime/gate-seat/1-CARGO_TARGET_DIR");
    let cache = root.0.join(".fgos/runtime/branch-point/CARGO_TARGET_DIR");
    for dir in [&seat, &cache] {
        std::fs::create_dir_all(dir.join("debug/deps")).unwrap();
        std::fs::write(dir.join("debug/deps/out"), vec![0u8; 300]).unwrap();
    }
    let listed = kept_caches(&root.0, &|dir: &Path| dir == cache);
    let kinds: Vec<_> = listed.iter().map(|t| (t.kind, t.in_use)).collect();
    assert_eq!(
        kinds,
        vec![
            (TargetKind::GateSeat, false),
            (TargetKind::BranchPoint, true)
        ]
    );
    let done = reap(listed, std::time::Duration::ZERO, &|_| Ok(()));
    assert_eq!(done[0].outcome, Outcome::Kept("gate-seat-target"));
    assert_eq!(done[1].outcome, Outcome::Kept("branch-point-cache"));
    let shared = [(seat.as_path(), 0), (cache.as_path(), 0)];
    let trims = trim_shared_to_budget_and_floor(&shared, None, 0, &|dir: &Path| dir == cache);
    assert!(matches!(trims[0], Trim::Trimmed { .. }), "{trims:?}");
    assert!(matches!(trims[1], Trim::InUse { .. }), "{trims:?}");
    assert!(!seat.join("debug/deps/out").exists());
    assert!(cache.join("debug/deps/out").exists());
}

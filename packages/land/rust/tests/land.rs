// Linux only: its Git children run through a borrowed lock, which on Windows needs a helper executable that a library test harness is not; the Windows proof of this port runs from apps/fgos/tests/windows_git_custody.rs, and its fixture uses Unix permissions.
#![cfg(target_os = "linux")]
// The tests return the library's by-value LandRefusal (see src/land.rs), so they share its allow.
#![allow(clippy::result_large_err)]
//! The landing use case against a real bare remote and a real clone. The Land port's own refusals
//! are owned by `packages/git/rust/tests/land.rs`; one pass-through proof lives here.
use fgos_git::{GitDriver, RemoteGrant, RepoHandle, ResolveRepo};
use fgos_land::land::{
    catch_up, catch_up_if_behind, land, land_paths_held, land_with, sync_held, with_target_slot,
    ConsentRefusal, LandCommand, LandHooks, LandOutcome, LandPorts, TrunkChange,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SERIAL: AtomicU64 = AtomicU64::new(0);

fn git(root: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap().trim().into()
}

fn git_ok(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

struct Env {
    driver: GitDriver,
    repo: RepoHandle,
    grant: RemoteGrant,
}

impl Env {
    fn open(temp: &Path) -> Self {
        let main = temp.join("repo");
        let driver = GitDriver::new(&temp.join("state"))
            .unwrap()
            .with_git_program(install_git_shim())
            .unwrap();
        let repo = match driver.resolve_repo(&main, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!("not a repository"),
        };
        let grant = RemoteGrant {
            name: "origin".into(),
            pinned_url: temp.join("remote.git").to_str().unwrap().into(),
        };
        Self {
            driver,
            repo,
            grant,
        }
    }
}

struct Fixture {
    temp: PathBuf,
    main: PathBuf,
    remote: PathBuf,
    other: PathBuf,
    env: Env,
    ids: AtomicU64,
}

impl Fixture {
    fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        let temp = fgos_process::test_support::temp_dir().join(format!(
            "fgos-land-tx-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&temp).unwrap();
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o700)).unwrap();
        let remote = temp.join("remote.git");
        git(
            &temp,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=trunk",
                remote.to_str().unwrap(),
            ],
        );
        let main = temp.join("repo");
        git(
            &temp,
            &[
                "init",
                "-q",
                "--initial-branch=trunk",
                main.to_str().unwrap(),
            ],
        );
        git(&main, &["config", "user.name", "Fixture"]);
        git(&main, &["config", "user.email", "fixture@example.invalid"]);
        for name in ["a", "b", "c", "d", "src.txt", "census.txt"] {
            fs::write(main.join(name), "base\n").unwrap();
        }
        git(&main, &["add", "."]);
        git(&main, &["commit", "-qm", "base"]);
        git(
            &main,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git(&main, &["push", "-q", "origin", "trunk"]);
        let fence = main.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        fs::create_dir(temp.join("state")).unwrap();
        fs::set_permissions(temp.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
        let other = temp.join("other");
        git(
            &temp,
            &[
                "clone",
                "-q",
                remote.to_str().unwrap(),
                other.to_str().unwrap(),
            ],
        );
        git(&other, &["config", "user.name", "Other"]);
        git(&other, &["config", "user.email", "other@example.invalid"]);
        let env = Env::open(&temp);
        Self {
            temp,
            main,
            remote,
            other,
            env,
            ids: AtomicU64::new(0),
        }
    }

    /// A topic branch with the given file contents, committed in the main checkout, then back on trunk.
    fn topic(&self, name: &str, files: &[(&str, &str)]) {
        git(&self.main, &["checkout", "-qb", name]);
        for (path, text) in files {
            let full = self.main.join(path);
            if let Some(parent) = full.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(&full, text).unwrap();
            git(&self.main, &["add", path]);
        }
        git(&self.main, &["commit", "-qm", name]);
        git(&self.main, &["checkout", "-q", "trunk"]);
    }

    /// Advance the remote trunk from the other clone.
    fn move_remote(&self, file: &str, text: &str) {
        git(&self.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
        fs::write(self.other.join(file), text).unwrap();
        git(&self.other, &["add", "."]);
        git(&self.other, &["commit", "-qm", "moved"]);
        git(&self.other, &["push", "-q", "origin", "trunk"]);
    }

    fn remote_tip(&self) -> String {
        git(&self.remote, &["rev-parse", "refs/heads/trunk"])
    }

    fn local_tip(&self) -> String {
        git(&self.main, &["rev-parse", "refs/heads/trunk"])
    }

    fn catch_up(&self) -> Result<(), fgos_land::land::LandRefusal> {
        let next = || format!("up-{}", self.ids.fetch_add(1, Ordering::Relaxed));
        catch_up(&paths(&["a"]), &ports(&self.env, &next, 30_000))
    }

    fn land(
        &self,
        command: &LandCommand,
    ) -> Result<fgos_land::land::LandOutcome, fgos_land::land::LandRefusal> {
        run_land(&self.env, "op", &self.ids, command, 30_000)
    }
}

fn ports<'a>(env: &'a Env, next: &'a dyn Fn() -> String, wait_ms: u64) -> LandPorts<'a> {
    LandPorts {
        git: &env.driver,
        repo: &env.repo,
        remote: &env.grant,
        writer: "fixture",
        operation_id: next,
        writer_is_dead: &|_| false,
        wait_ms,
        // The fixture's one bound: a test that asks for no wait means the merge slot it takes first as well.
        slot_wait_ms: wait_ms,
        load_1m: None,
        capacity: None,
        consent: None,
        sibling: None,
    }
}

fn run_land(
    env: &Env,
    prefix: &str,
    ids: &AtomicU64,
    command: &LandCommand,
    wait_ms: u64,
) -> Result<fgos_land::land::LandOutcome, fgos_land::land::LandRefusal> {
    let next = || format!("{prefix}-{}", ids.fetch_add(1, Ordering::Relaxed));
    land(command, &ports(env, &next, wait_ms))
}

/// `run_land` through `land_with`, so a test can inject the clock and read the steps a refused land reached.
fn run_land_with(
    env: &Env,
    ids: &AtomicU64,
    command: &LandCommand,
    hooks: LandHooks<'_>,
) -> fgos_land::land::LandRun {
    let next = || format!("op-{}", ids.fetch_add(1, Ordering::Relaxed));
    land_with(command, &ports(env, &next, 30_000), hooks)
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.temp);
    }
}

fn branch(name: &str) -> LandCommand {
    LandCommand {
        branch: Some(name.into()),
        target: Some("trunk".into()),
        message: format!("land {name}"),
        ..Default::default()
    }
}

fn paths(names: &[&str]) -> LandCommand {
    LandCommand {
        paths: Some(names.iter().map(|s| s.to_string()).collect()),
        target: Some("trunk".into()),
        message: "land paths".into(),
        ..Default::default()
    }
}

/// Owns AC1: a branch land is the trunk transaction alone. It lands, pushes and publishes, and every step it names
/// (progress, the time outside the slot, the tail) is a transaction step: nothing gates, generates or writes a
/// door file.
#[test]
fn a_branch_land_runs_no_command_and_names_only_transaction_steps() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let phases = std::cell::RefCell::new(Vec::<String>::new());
    let progress = |phase: &str, _: u32| phases.borrow_mut().push(phase.to_owned());
    let run = run_land_with(
        &f.env,
        &f.ids,
        &branch("topic"),
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    );
    let out = run.result.unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(out.landed_paths, vec!["a".to_string()]);
    assert_eq!(out.retries, 0);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    let outside: Vec<&str> = out.outside_steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(outside, vec!["sync", "slot-wait"], "{outside:?}");
    let mut tail: Vec<&str> = out.tail_steps.iter().map(|s| s.name.as_str()).collect();
    tail.sort_unstable();
    assert_eq!(
        tail,
        vec![
            "delete-branch",
            "free-retained-chains",
            "journal-scan",
            "release-candidate",
        ],
        "{tail:?}"
    );
    assert_eq!(
        *phases.borrow(),
        vec!["sync", "slot-wait", "slot-held", "pushing", "tail"]
    );
}

#[test]
fn a_delivered_land_releases_its_candidate_checkout() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    f.land(&branch("topic")).unwrap();
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    let left = fs::read_dir(&candidates).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0, "a delivered land leaves no candidate checkout");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

/// Any textual conflict refuses before a candidate is prepared; one in a derived file names the repair, because
/// the branch carries its own generated bytes now.
#[test]
fn a_conflict_refuses_before_any_candidate_and_names_the_repair_for_a_derived_path() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "topic\n"), ("census.txt", "topic\n")]);
    f.move_remote("a", "trunk\n");
    f.move_remote("census.txt", "trunk\n");
    let before = f.remote_tip();
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(refusal.detail.contains('a'), "{refusal}");
    assert!(refusal.detail.contains("census.txt"), "{refusal}");
    assert!(!refusal.detail.contains("derived:"), "{refusal}");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
    assert_eq!(f.remote_tip(), before);

    let derived = LandCommand {
        derived: vec!["census.txt".into()],
        ..branch("topic")
    };
    let refusal = f.land(&derived).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal
            .detail
            .contains("census.txt derived: refresh the branch against the target"),
        "{refusal}"
    );
    assert_eq!(f.remote_tip(), before);
    assert_eq!(pins(&f), "", "no candidate was prepared");
}

fn pins(f: &Fixture) -> String {
    git(&f.main, &["for-each-ref", "refs/fgos/git-operations"])
}

#[test]
fn a_push_that_cannot_reach_the_remote_is_not_settled_and_names_the_recovery_verb() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let away = f.temp.join("remote-away.git");
    // Run by the shim right before the push: the remote goes away after the candidate is prepared.
    fs::write(
        f.temp.join("before-push"),
        format!("mv {} {}\n", f.remote.display(), away.display()),
    )
    .unwrap();
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

#[test]
fn a_publish_that_fails_after_the_push_answers_delivered_and_names_the_recovery_verb() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let worktree = f.temp.join("topic-wt");
    git(
        &f.main,
        &["worktree", "add", "-q", worktree.to_str().unwrap(), "topic"],
    );
    // A file the land writes in the main checkout is edited right after the push reached the remote:
    // publish refuses the dirty overlap with the remote already holding the candidate.
    lose_push_answer(&f, "after");
    after_push(
        &f,
        &format!("echo local > {}\n", f.main.join("a").display()),
    );
    let before = f.local_tip();
    let out = f.land(&branch("topic")).unwrap();

    let candidate = f.remote_tip();
    assert_ne!(candidate, before);
    assert_eq!(out.main_sha, candidate);
    assert_eq!(out.landed_paths, vec!["a".to_string()]);
    assert_eq!(f.local_tip(), before);
    let warning = out.checkout_warning.expect("the failed publish is named");
    for part in [
        "main-checkout-dirty-overlap",
        "fgos git recover",
        "fgos land --catch-up",
        "the keeper",
        "the next land",
    ] {
        assert!(warning.contains(part), "{part}: {warning}");
    }
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
    let kept = out.branch_kept.expect("why the branch stays");
    assert!(kept.contains("not known to hold"), "{kept}");
    assert_eq!(out.branch_deleted, None);
    assert!(git_ok(&f.main, &["rev-parse", "--verify", "topic"]));
    assert!(worktree.join("a").exists());

    git(&f.main, &["checkout", "-q", "--", "a"]);
    // The open operation is the one whose pins are left: `refs/fgos/git-operations/<id>/...`.
    let id = git(
        &f.main,
        &[
            "for-each-ref",
            "--count=1",
            "--format=%(refname)",
            "refs/fgos/git-operations",
        ],
    );
    let id = id.split('/').nth(3).unwrap();
    f.env
        .driver
        .recover_land_within(&f.env.repo, vec![], "fixture", id, 30_000)
        .unwrap();
    f.catch_up().unwrap();
    assert_eq!(f.local_tip(), candidate);
    assert_eq!(f.remote_tip(), candidate, "nothing was pushed again");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

/// The `leave_local_behind` option of a branch land: delivered at origin, nothing local moved and nothing left
/// open. Without it the same branch shape is published as before.
#[test]
fn a_land_that_leaves_the_local_target_behind_ends_once_origin_holds_the_commit() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let before = f.local_tip();
    let index = git(&f.main, &["ls-files", "--stage"]);
    let out = f
        .land(&LandCommand {
            leave_local_behind: true,
            squash: true,
            ..branch("topic")
        })
        .unwrap();

    let candidate = f.remote_tip();
    assert_ne!(candidate, before);
    assert_eq!(out.main_sha, candidate);
    assert_eq!(out.landed_paths, vec!["a".to_string()]);
    assert_eq!(out.checkout_warning, None);
    assert_eq!(out.push_record_warning, None);
    assert_eq!(f.local_tip(), before);
    assert_eq!(git(&f.main, &["ls-files", "--stage"]), index);
    assert_eq!(git(&f.main, &["status", "--porcelain", "-uno"]), "");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "base\n");
    assert_eq!(pins(&f), "", "no operation stays pending");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
    // The local target does not contain it, so the branch is the caller's to delete.
    assert_eq!(out.branch_deleted, None);
    assert!(out.branch_kept.is_some());
    assert!(git_ok(&f.main, &["rev-parse", "--verify", "topic"]));

    // Still behind, a second such land does not catch up: it refuses and moves neither side.
    f.topic("next", &[("b", "incoming\n")]);
    let refusal = f
        .land(&LandCommand {
            leave_local_behind: true,
            squash: true,
            ..branch("next")
        })
        .unwrap_err();
    assert_eq!(refusal.code, "land-target-behind", "{}", refusal.detail);
    assert_eq!(f.local_tip(), before);
    assert_eq!(f.remote_tip(), candidate);
    assert_eq!(git(&f.main, &["status", "--porcelain", "-uno"]), "");

    let out = f.land(&branch("next")).unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert_eq!(fs::read_to_string(f.main.join("b")).unwrap(), "incoming\n");
    assert!(out.branch_deleted.is_some(), "{:?}", out.branch_kept);
}

#[test]
fn a_rejected_push_settles_the_operation_and_a_second_land_works() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    move_remote_before_push(&f, false);
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert_eq!(pins(&f), "", "every rejected attempt was settled");
    fs::remove_file(f.temp.join("before-push")).unwrap();
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn the_remote_moving_once_between_prepare_and_push_lands_on_the_second_try() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    move_remote_before_push(&f, true);
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

/// Makes the shim move the remote trunk right before each push (or only the first one with `once`), the way a
/// second machine landing in between does.
fn move_remote_before_push(f: &Fixture, once: bool) {
    let guard = if once {
        let done = f.temp.join("moved-once");
        format!("[ -e {d} ] && exit 0; touch {d}\n", d = done.display())
    } else {
        String::new()
    };
    let o = f.other.display();
    let script = format!(
        "{guard}cd {o} && git pull -q --ff-only origin trunk && echo $$ > moved-$$ && git add . && git commit -qm moved && git push -q origin trunk\n"
    );
    fs::write(f.temp.join("before-push"), script).unwrap();
}

/// Makes the shim move the remote trunk and fast-forward the main checkout's trunk to it right before the attempt's
/// merge-tree (or only the first time with `once`), the way another land taking the merge slot first does: the target
/// then changes between what the attempt read and its slotted prepare.
fn move_target_before_the_slotted_prepare(f: &Fixture, once: bool) {
    let guard = if once {
        let done = f.temp.join("moved-target-once");
        format!("[ -e {d} ] && exit 0; touch {d}\n", d = done.display())
    } else {
        String::new()
    };
    let script = format!(
        "{guard}cd {o} && git pull -q --ff-only origin trunk && echo x >> moved-target && git add . && git commit -qm moved \
         && git push -q origin trunk && git -C {m} fetch -q origin trunk && git -C {m} merge -q --ff-only FETCH_HEAD\n",
        o = f.other.display(),
        m = f.main.display()
    );
    fs::write(f.temp.join("before-merge-tree"), script).unwrap();
}

// Why no existing test proves it: the slotted prepare losing a race on the local target is a different loss from a
// rejected push. It reads the target again without spending a retry: after one re-read, the land still survives
// `MAX_RETRIES` (3) lost pushes and ends delivered.
#[test]
fn the_target_moving_before_the_slotted_prepare_is_read_again_without_spending_a_retry() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    move_target_before_the_slotted_prepare(&f, true);
    let count = f.temp.join("pushes");
    let o = f.other.display();
    fs::write(
        f.temp.join("before-push"),
        format!(
            "n=$(cat {c} 2>/dev/null || echo 0); n=$((n+1)); echo $n > {c}\n[ $n -le 3 ] || exit 0\n\
             cd {o} && git pull -q --ff-only origin trunk && echo x >> pushed && git add . && git commit -qm moved \
             && git push -q origin trunk\n",
            c = count.display()
        ),
    )
    .unwrap();
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(
        out.retries, 4,
        "three lost pushes and one re-read, and the re-read spent no retry"
    );
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

#[test]
fn a_target_that_moves_under_every_slot_first_attempt_ends_after_sixteen_rereads_with_nothing_landed(
) {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    move_target_before_the_slotted_prepare(&f, false);
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        refusal
            .detail
            .contains("the target moved under 17 attempts to take the merge slot"),
        "{}",
        refusal.detail
    );
    assert!(!git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "topic", "trunk"]
    ));
}

#[test]
fn a_land_onto_a_dirty_main_checkout_path_refuses_before_building_a_candidate() {
    // Owns: the early dirty-overlap refusal. The rule the prepare applies refuses at the start of the attempt, so
    // no candidate is built; the unrelated-dirt case stays with
    // `an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint`.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("a"), "dirty local\n").unwrap();
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "main-checkout-dirty-overlap", "{refusal:?}");
    assert!(
        refusal.detail.contains("dirty path a "),
        "{}",
        refusal.detail
    );
    assert_eq!(pins(&f), "", "a candidate was prepared");
    assert_eq!(
        fs::read_to_string(f.main.join("a")).unwrap(),
        "dirty local\n"
    );
}

#[test]
fn a_land_below_the_disk_floor_at_its_second_attempt_refuses_before_that_candidate() {
    // Owns: the capacity port is asked before each attempt's candidate, not only at call start.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let asked = std::cell::Cell::new(0);
    let capacity = || {
        asked.set(asked.get() + 1);
        (asked.get() >= 2).then(|| "free disk is under the floor".to_owned())
    };
    let next = || format!("op-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let ports = LandPorts {
        capacity: Some(&capacity),
        ..ports(&f.env, &next, 30_000)
    };
    // The remote moves under the first push, so the first attempt loses the race and a second one starts.
    move_remote_before_push(&f, true);
    let refusal = land(&branch("topic"), &ports).unwrap_err();
    assert_eq!(refusal.code, "capacity-held", "{refusal:?}");
    assert!(
        refusal.detail.contains("free disk is under the floor"),
        "{refusal:?}"
    );
    assert_eq!(asked.get(), 2, "asked once per attempt");
    assert_eq!(pins(&f), "", "the second attempt prepared no candidate");
    assert!(!git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "topic", "trunk"]
    ));
}

/// A branch that changes `a` and deletes `b`, committed in the main checkout, then back on trunk.
fn guarded_topic(f: &Fixture) {
    git(&f.main, &["checkout", "-qb", "topic"]);
    fs::write(f.main.join("a"), "incoming\n").unwrap();
    git(&f.main, &["rm", "-q", "b"]);
    git(&f.main, &["commit", "-qam", "topic"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
}

#[test]
fn a_branch_land_onto_the_trunk_refuses_without_consent_before_any_candidate_and_lands_with_a_grant(
) {
    // Owns: the consent port of a land. No other test asks it: a refusal carries the port's own code and nothing is
    // built or pushed; with a grant the same diff lands; the port reads the branch's own diff and the
    // caller's Iron Law word.
    let f = Fixture::new();
    guarded_topic(&f);
    let granted = std::cell::Cell::new(false);
    let asked = std::cell::RefCell::new(Vec::<TrunkChange>::new());
    let consent = |change: &TrunkChange| {
        asked.borrow_mut().push(change.clone());
        if granted.get() {
            Ok(())
        } else {
            Err(ConsentRefusal {
                code: "merge-consent-missing".into(),
                detail: "merge work:topic needs the owner's consent; q-t0 waits".into(),
            })
        }
    };
    let candidates = std::cell::Cell::new(0);
    let progress = |phase: &str, _: u32| {
        if phase == "slot-wait" {
            candidates.set(candidates.get() + 1);
        }
    };
    let next = || format!("op-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let ports = LandPorts {
        consent: Some(&consent),
        ..ports(&f.env, &next, 30_000)
    };
    let hooks = LandHooks {
        progress: Some(&progress),
        now: None,
    };
    let before = f.remote_tip();

    let refusal = land_with(&branch("topic"), &ports, hooks)
        .result
        .unwrap_err();
    assert_eq!(refusal.code, "merge-consent-missing", "{refusal:?}");
    assert!(refusal.detail.contains("q-t0 waits"), "{}", refusal.detail);
    assert_eq!(candidates.get(), 0, "a candidate was built");
    assert_eq!(f.remote_tip(), before, "the refused land pushed");
    assert_eq!(f.local_tip(), before, "the refused land moved local trunk");

    granted.set(true);
    let landed = land_with(&branch("topic"), &ports, hooks)
        .result
        .expect("the granted land");
    assert_eq!(f.remote_tip(), landed.main_sha);
    assert_eq!(git(&f.remote, &["show", "trunk:a"]), "incoming");
    assert!(
        !git_ok(&f.remote, &["cat-file", "-e", "trunk:b"]),
        "b landed"
    );

    let asked = asked.borrow();
    assert_eq!(asked.len(), 2, "asked once per land");
    assert_eq!(
        asked[0],
        TrunkChange {
            branch: "topic".into(),
            writes: vec!["a".into()],
            deletes: vec!["b".into()],
            changed_lines: 3,
            digest: asked[0].digest.clone(),
        }
    );
    assert!(
        asked[0].digest.len() == 40 && asked[0].digest.chars().all(|c| c.is_ascii_hexdigit()),
        "a patch id: {asked:?}"
    );
    assert_eq!(asked[1].digest, asked[0].digest, "the same diff");
}

#[test]
fn a_branch_land_onto_a_branch_that_is_not_the_trunk_asks_no_consent() {
    // Owns: the consent port is asked at the trunk boundary alone. No other test lands onto a second branch with
    // the port set.
    let f = Fixture::new();
    git(&f.main, &["branch", "side", "trunk"]);
    git(&f.main, &["push", "-q", "origin", "side"]);
    git(&f.main, &["remote", "set-head", "origin", "trunk"]);
    guarded_topic(&f);
    let asked = std::cell::Cell::new(0);
    let consent = |_: &TrunkChange| {
        asked.set(asked.get() + 1);
        Err(ConsentRefusal {
            code: "merge-consent-missing".into(),
            detail: "asked".into(),
        })
    };
    let next = || format!("op-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let ports = LandPorts {
        consent: Some(&consent),
        ..ports(&f.env, &next, 30_000)
    };
    let command = LandCommand {
        target: Some("side".into()),
        ..branch("topic")
    };
    let landed = land(&command, &ports).expect("the land onto side");
    assert_eq!(asked.get(), 0, "a land onto a side branch was asked");
    assert_eq!(
        git(&f.remote, &["rev-parse", "refs/heads/side"]),
        landed.main_sha
    );
    assert_eq!(git(&f.remote, &["show", "side:a"]), "incoming");
}

/// Commits `file` in the other clone on `name` (from the remote trunk) and force-pushes it; answers its tip.
fn push_from_other(f: &Fixture, name: &str, file: &str) -> String {
    git(&f.other, &["fetch", "-q", "origin"]);
    git(&f.other, &["checkout", "-qB", name, "origin/trunk"]);
    fs::write(f.other.join(file), format!("{name}\n")).unwrap();
    git(&f.other, &["add", file]);
    git(&f.other, &["commit", "-qm", name]);
    git(&f.other, &["push", "-qf", "origin", name]);
    git(&f.other, &["rev-parse", "HEAD"])
}

/// The sibling port of these tests: the branches under `demo/` serve the landing branch's work.
fn demo_sibling(name: &str) -> bool {
    name.starts_with("demo/")
}

fn tracking(f: &Fixture, name: &str) -> String {
    git(
        &f.main,
        &["rev-parse", &format!("refs/remotes/origin/{name}")],
    )
}

#[test]
fn a_branch_land_refuses_by_name_while_a_sibling_branch_on_the_remote_holds_unlanded_commits() {
    // Owns: a branch land reads the remote's other branches of the same work and refuses before consent. The
    // `claim-lost` proofs cover the holder of a claim, never another branch.
    for own_name in [false, true] {
        let f = Fixture::new();
        f.topic("demo/plan", &[("a", "incoming\n")]);
        // The tracking ref of the landing branch: the tip this checkout last pushed.
        git(&f.main, &["push", "-q", "origin", "demo/plan"]);
        let seen = tracking(&f, "demo/plan");
        let name = if own_name { "demo/plan" } else { "demo/p01" };
        let tip = push_from_other(&f, name, "b");
        let asked = std::cell::Cell::new(0);
        let consent = |_: &TrunkChange| {
            asked.set(asked.get() + 1);
            Ok(())
        };
        let next = || format!("op-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let ports = LandPorts {
            consent: Some(&consent),
            sibling: Some(&demo_sibling),
            ..ports(&f.env, &next, 30_000)
        };
        let before = f.remote_tip();

        let refusal = land(&branch("demo/plan"), &ports).unwrap_err();

        assert_eq!(refusal.code, "land-sibling-unlanded", "{refusal:?}");
        let count = if own_name {
            "count unknown: this checkout does not hold that commit"
        } else {
            "1 missing"
        };
        assert!(
            refusal
                .detail
                .contains(&format!("`{name}` at {tip} ({count})")),
            "{}",
            refusal.detail
        );
        assert_eq!(f.remote_tip(), before, "the refused land pushed");
        assert_eq!(f.local_tip(), before, "the refused land moved local trunk");
        assert_eq!(asked.get(), 0, "consent was asked of a refused land");
        assert_eq!(
            tracking(&f, "demo/plan"),
            seen,
            "the push lease of the landing branch moved"
        );
    }
}

#[test]
fn a_sibling_whose_commits_are_landed_merged_or_equal_by_patch_does_not_refuse() {
    // Owns: what counts as delivered is judged commit by commit. No other test lands beside a second branch.
    let f = Fixture::new();
    // One sibling commit ends up on the target only, the other in the landing branch only, both under new ids.
    push_from_other(&f, "demo/p01", "b");
    fs::write(f.other.join("c"), "second\n").unwrap();
    git(&f.other, &["commit", "-qam", "second"]);
    git(&f.other, &["push", "-q", "origin", "demo/p01"]);
    // A sibling the landing branch merges, and a branch of other work that nobody lands.
    push_from_other(&f, "demo/p02", "d");
    push_from_other(&f, "scratch/x", "src.txt");
    git(&f.main, &["fetch", "-q", "origin"]);
    f.topic("demo/plan", &[("a", "incoming\n")]);
    // The tip of the landing branch on the remote is an older one of its own, rebased since.
    git(&f.main, &["push", "-q", "origin", "demo/plan"]);
    f.move_remote("census.txt", "moved\n");
    git(&f.main, &["fetch", "-q", "origin"]);
    git(&f.main, &["merge", "-q", "--ff-only", "origin/trunk"]);
    git(&f.main, &["cherry-pick", "origin/demo/p01~1"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    git(&f.main, &["checkout", "-q", "demo/plan"]);
    git(&f.main, &["rebase", "-q", "trunk"]);
    git(&f.main, &["cherry-pick", "origin/demo/p01"]);
    git(&f.main, &["merge", "-q", "--no-edit", "origin/demo/p02"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    let next = || format!("op-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let ports = LandPorts {
        sibling: Some(&demo_sibling),
        ..ports(&f.env, &next, 30_000)
    };

    let landed = land(&branch("demo/plan"), &ports).expect("every sibling commit is delivered");

    assert_eq!(f.remote_tip(), landed.main_sha);
    assert_eq!(git(&f.remote, &["show", "trunk:b"]), "demo/p01");
    assert_eq!(git(&f.remote, &["show", "trunk:c"]), "second");
}

#[test]
fn a_second_land_on_the_same_paths_is_not_refused_dirty_overlap_and_reports_no_checkout_warning() {
    let f = Fixture::new();
    f.topic("first", &[("a", "one\n")]);
    let first = f.land(&branch("first")).unwrap();
    assert!(first.checkout_warning.is_none());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "one\n");
    // Same bytes, new stat on the path the next land writes.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(f.main.join("a"), "one\n").unwrap();
    f.topic("second", &[("a", "two\n")]);
    let second = f.land(&branch("second")).unwrap();
    assert!(second.checkout_warning.is_none());
    assert_eq!(second.main_sha, f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "two\n");
}

#[test]
fn a_land_whose_landed_path_the_checkout_kept_stale_under_a_pending_receipt_warns_naming_that_path()
{
    let f = Fixture::new();
    // An ignored runtime-store file sits where the land writes: the checkout update is skipped, so
    // the receipt says pending while the landed path stays stale.
    f.topic(
        "topic",
        &[("a", "incoming\n"), (".fgos/kept.json", "landed\n")],
    );
    fs::write(f.main.join(".git/info/exclude"), ".fgos/\n").unwrap();
    fs::write(f.main.join(".fgos/kept.json"), "local\n").unwrap();
    let out = f.land(&branch("topic")).unwrap();
    let warning = out.checkout_warning.expect("a stale landed path is warned");
    assert!(warning.contains(".fgos/kept.json"), "{warning}");
    assert!(warning.contains("fgos git recover"), "{warning}");
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_land_over_unrelated_dirt_whose_landed_paths_are_current_reports_no_checkout_warning() {
    let f = Fixture::new();
    fs::write(f.main.join("b"), "unrelated dirt\n").unwrap();
    f.topic("topic", &[("a", "incoming\n")]);
    let out = f.land(&branch("topic")).unwrap();
    assert!(out.checkout_warning.is_none(), "{:?}", out.checkout_warning);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert_eq!(
        fs::read_to_string(f.main.join("b")).unwrap(),
        "unrelated dirt\n"
    );
}

#[test]
fn the_remote_moving_every_time_ends_retries_exhausted_with_no_local_land() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let local_before = f.local_tip();
    move_remote_before_push(&f, false);
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        refusal
            .detail
            .contains("the remote moved on every one of 4 attempts"),
        "{refusal}"
    );
    assert_ne!(f.remote_tip(), local_before);
    assert!(git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "trunk", "origin/trunk"]
    ));
    assert!(!git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "topic", "trunk"]
    ));
}

#[test]
fn a_land_that_keeps_losing_races_stops_after_its_retry_budget_naming_each_attempt() {
    // Why no other test proves it: the retry-count test above ends on attempts, never on elapsed time. The clock is
    // injected, so each reading advances 400 s and the second attempt ends past the 15-minute budget.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let base = std::time::Instant::now();
    let reads = std::cell::Cell::new(0u64);
    let clock = || {
        reads.set(reads.get() + 1);
        base + std::time::Duration::from_secs(reads.get() * 400)
    };
    move_remote_before_push(&f, false);
    let run = run_land_with(
        &f.env,
        &f.ids,
        &branch("topic"),
        LandHooks {
            progress: None,
            now: Some(&clock),
        },
    );
    let refusal = run.result.unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        refusal.detail.contains("2 attempts") && refusal.detail.contains("400000, 400000"),
        "{}",
        refusal.detail
    );
    // A refused land's answer carries the steps it reached.
    let names: Vec<&str> = run.outside_steps.iter().map(|s| s.name.as_str()).collect();
    assert!(
        names.contains(&"sync") && names.contains(&"slot-wait"),
        "{names:?}"
    );
}

#[test]
fn a_branch_path_outside_the_footprint_refuses_and_names_the_path() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["b".into()]);
    let refusal = f.land(&cmd).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert!(refusal.detail.contains('a'));
}

#[test]
fn a_footprint_listed_store_file_lands_and_an_unlisted_or_wildcard_covered_one_is_refused() {
    let f = Fixture::new();
    f.topic("topic", &[(".fgos/config.yaml", "gate: 1\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec![".fgos/config.yaml".into()]);
    f.land(&cmd).unwrap();
    assert_eq!(
        git(&f.main, &["show", "trunk:.fgos/config.yaml"]),
        "gate: 1"
    );

    let g = Fixture::new();
    g.topic("other", &[(".fgos/other.yaml", "x: 1\n")]);
    let mut cmd = branch("other");
    cmd.footprint = Some(vec![".fgos/config.yaml".into(), ".fgos/**".into()]);
    let refusal = g.land(&cmd).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert!(refusal.detail.contains(".fgos/other.yaml"));
}

#[test]
fn a_paths_land_commits_an_edited_tracked_store_file_it_names_literally() {
    let f = Fixture::new();
    f.topic("topic", &[(".fgos/config.yaml", "gate: 1\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec![".fgos/config.yaml".into()]);
    f.land(&cmd).unwrap();

    fs::write(f.main.join(".fgos/config.yaml"), "gate: 2\n").unwrap();
    f.land(&paths(&[".fgos/config.yaml"])).unwrap();
    assert_eq!(
        git(&f.main, &["show", "trunk:.fgos/config.yaml"]),
        "gate: 2"
    );
}

#[test]
fn an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("plans/p")).unwrap();
    fs::write(f.main.join("plans/p/tracked.md"), "base plan\n").unwrap();
    git(&f.main, &["add", "plans/p/tracked.md"]);
    git(&f.main, &["commit", "-qm", "add tracked plan file"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);

    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("d"), "keep local\n").unwrap();
    fs::create_dir_all(f.main.join("plans/p/reports")).unwrap();
    fs::write(f.main.join("plans/p/reports/note.md"), "untracked note\n").unwrap();
    fs::write(f.main.join("plans/p/tracked.md"), "modified tracked\n").unwrap();

    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["a".into(), "plans/p/**".into()]);
    let out = f.land(&cmd).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("d")).unwrap(),
        "keep local\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("plans/p/reports/note.md")).unwrap(),
        "untracked note\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("plans/p/tracked.md")).unwrap(),
        "modified tracked\n"
    );
}

// The early refusal's test holds other bytes; no test lands a branch over a file that already holds its content.
#[test]
fn a_branch_land_goes_through_over_a_main_checkout_file_already_at_its_content() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("a"), "incoming\n").unwrap();
    let before = f.remote_tip();
    let out = f.land(&branch("topic")).unwrap();

    assert_ne!(f.remote_tip(), before, "the land was pushed");
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(out.checkout_warning, None);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "");
}

#[test]
fn a_git_refusal_passes_through_with_its_own_code() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("a"), "dirty\n").unwrap();
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["a".into()]);
    let refusal = f.land(&cmd).unwrap_err();
    assert_eq!(refusal.code, "main-checkout-dirty-overlap");
}

/// The pass-through above reads only the code; a Git deadline also names the land step it arose in and the Git
/// command that ran out of time with its times, which `fgos backlog checkpoint` forwards in its own detail. The
/// stalled call is the sync's ancestry read (`merge-base`), a plumbing read with the driver's 30 s deadline.
#[test]
fn a_git_call_out_of_time_in_the_sync_refuses_at_step_sync_naming_the_command_and_its_times() {
    let f = Fixture::new();
    f.move_remote("moved.txt", "from elsewhere\n");
    fs::write(f.main.join("a"), "landed\n").unwrap();
    fs::write(f.temp.join("stall-merge-base"), "").unwrap();
    let refusal = f.land(&paths(&["a"])).unwrap_err();
    assert_eq!(refusal.code, "git-timeout", "{refusal:?}");
    assert_eq!(refusal.step, Some("sync"), "{refusal:?}");
    let call = refusal
        .timed_out
        .clone()
        .expect("the timed-out call is named");
    assert!(
        call.starts_with("git merge-base --is-ancestor ran out of time: prepare "),
        "{call}"
    );
    let run_ms: u64 = call
        .rsplit_once("run ")
        .and_then(|(_, ms)| ms.strip_suffix(" ms"))
        .and_then(|ms| ms.parse().ok())
        .expect("a run time");
    assert!(run_ms >= 30_000, "{call}");
    assert!(refusal.detail.contains(&call), "{refusal:?}");
    assert!(
        refusal.detail.ends_with(
            "After this timeout: this land did not move local `trunk`; it made no candidate or local commit; \
             no operation of this land is still pending; run `fgos git recover` to settle anything left behind."
        ),
        "{refusal:?}"
    );
    assert_eq!(refusal.detail.matches("After this timeout").count(), 1);
    assert_eq!(f.local_tip(), git(&f.other, &["rev-parse", "HEAD~1"]));
}

// No other case times out once a candidate exists, where the sentence must report what was made and pushed instead
// of the sync case's "nothing was made". The stalled call is the read of the candidate's changes, before the push.
#[test]
fn a_git_call_out_of_time_after_the_candidate_says_it_was_released() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "landed\n")]);
    fs::write(f.temp.join("stall-candidate-diff"), "").unwrap();
    let before = f.local_tip();
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "git-timeout", "{refusal:?}");
    assert!(
        refusal.detail.ends_with(
            "After this timeout: this land did not move local `trunk`; its candidate was made and released; \
             no operation of this land is still pending; run `fgos git recover` to settle anything left behind."
        ),
        "{refusal:?}"
    );
    assert_eq!(f.local_tip(), before);
    assert_eq!(f.remote_tip(), before);
}

/// Owns AC2: a paths land commits exactly the named paths and runs nothing: no gate, no generator, no index or
/// door write, whatever else is dirty in the checkout.
#[test]
fn a_paths_land_of_a_doc_commits_it_and_runs_nothing() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("docs")).unwrap();
    fs::write(f.main.join("docs/guide.md"), "# Guide\n").unwrap();
    fs::write(f.main.join("b"), "still dirty\n").unwrap();
    let before = f.remote_tip();
    let out = f.land(&paths(&["docs/guide.md"])).unwrap();
    assert_eq!(out.landed_paths, vec!["docs/guide.md".to_string()]);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        git(
            &f.main,
            &[
                "rev-list",
                "--count",
                &format!("{before}..{}", out.main_sha)
            ]
        ),
        "1",
        "one commit"
    );
    assert_eq!(
        git(&f.main, &["show", "--name-only", "--format=", "HEAD"]),
        "docs/guide.md"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("b")).unwrap(),
        "still dirty\n"
    );
    assert_eq!(
        git(&f.main, &["status", "--porcelain", "--", ".", ":!.fgos"]),
        "M b",
        "nothing else was written"
    );
    let tail: Vec<&str> = out.tail_steps.iter().map(|s| s.name.as_str()).collect();
    assert!(
        tail.iter()
            .all(|t| ["journal-scan", "free-retained-chains"].contains(t)),
        "{tail:?}"
    );
}

#[test]
fn catch_up_settles_a_pending_land_only_for_a_writer_the_ports_prove_dead() {
    use fgos_git::{wal, LandRequest};
    let f = Fixture::new();
    f.topic("left", &[("b", "left\n")]);
    let request = LandRequest {
        source: git(&f.main, &["rev-parse", "refs/heads/left"]),
        target: f.local_tip(),
        destination: "refs/heads/trunk".into(),
        message: "left by a crash".into(),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
    };
    let session = f
        .env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            "dead-session",
            "left-land",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
    f.move_remote("moved.txt", "from elsewhere\n");
    let next = || format!("up-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut live = ports(&f.env, &next, 30_000);
    let refusal = catch_up(&paths(&["a"]), &live).unwrap_err();
    assert_eq!(refusal.code, "resource-recovery-required", "{refusal}");
    assert_ne!(f.local_tip(), f.remote_tip());
    let proof = |writer: &str| writer == "dead-session";
    live.writer_is_dead = &proof;
    catch_up(&paths(&["a"]), &live).unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
}

/// The child half of the killed-writer proof: a real process that begins a land as its own writer, leaves the
/// pending chain in the write-ahead log, then waits to be killed. Does nothing unless the parent started it.
#[test]
fn killed_writer_child_begins_a_land_and_waits() {
    use fgos_git::{wal, LandRequest};
    let Some(temp) = std::env::var_os("FGOS_TEST_KILLED_WRITER_TEMP") else {
        return;
    };
    let temp = PathBuf::from(temp);
    let env = Env::open(&temp);
    let request = LandRequest {
        source: std::env::var("FGOS_TEST_KILLED_WRITER_SOURCE").unwrap(),
        target: std::env::var("FGOS_TEST_KILLED_WRITER_TARGET").unwrap(),
        destination: "refs/heads/trunk".into(),
        message: "left by a killed writer".into(),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
    };
    let _session = env
        .driver
        .prepare_land(
            &env.repo,
            vec![],
            &request,
            &std::process::id().to_string(),
            "killed-land",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    fs::write(temp.join("child-began"), "").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(600));
}

#[test]
fn a_land_by_another_writer_settles_the_pending_chain_of_a_killed_writer_and_lands() {
    let f = Fixture::new();
    f.topic("left", &[("b", "left\n")]);
    f.topic("next", &[("c", "next\n")]);
    let child = Command::new(std::env::current_exe().unwrap())
        // A killed child removes nothing: what it makes lands in this process's temp dir and leaves with it.
        .envs([("TMPDIR", fgos_process::test_support::temp_dir())])
        .args([
            "--exact",
            "killed_writer_child_begins_a_land_and_waits",
            "--nocapture",
        ])
        .env("FGOS_TEST_KILLED_WRITER_TEMP", &f.temp)
        .env(
            "FGOS_TEST_KILLED_WRITER_SOURCE",
            git(&f.main, &["rev-parse", "refs/heads/left"]),
        )
        .env("FGOS_TEST_KILLED_WRITER_TARGET", f.local_tip())
        .spawn()
        .unwrap();
    let pid = child.id();
    struct KillOnDrop(std::process::Child);
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut child = KillOnDrop(child);
    let began = f.temp.join("child-began");
    for _ in 0..600 {
        if began.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(began.exists(), "the writer began its land");

    // Alive, the writer holds the merge slot with its chain: another writer's land is refused busy and the trunk is
    // untouched. The guard kills the child if an assertion fails before the explicit kill below.
    let tip = f.local_tip();
    let process = PathBuf::from(format!("/proc/{pid}"));
    let proof = |writer: &str| writer == pid.to_string() && !process.exists();
    let next = || format!("by-other-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut other = ports(&f.env, &next, 300);
    other.writer = "other-writer";
    other.writer_is_dead = &proof;
    let refusal = land(&branch("next"), &other).unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    assert_eq!(f.local_tip(), tip);

    // Killed and reaped, the writer is proven gone by the OS: the same land settles the chain and lands.
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    assert!(!process.exists(), "the killed writer is gone");
    other.wait_ms = 30_000;
    other.slot_wait_ms = 30_000;
    // The chain is the dead writer's, so the port's proof is what frees it: the retried land itself settles it under
    // the merge slot, with no privileged verb, and lands.
    f.move_remote("moved.txt", "from elsewhere\n");
    let landed = land(&branch("next"), &other)
        .expect("the retried land settles the dead writer's chain and lands");
    assert_eq!(landed.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert!(f.main.join("c").exists());
}

#[test]
fn catch_up_alone_fast_forwards_and_refuses_a_local_branch_with_commits_the_remote_lacks() {
    let f = Fixture::new();
    f.move_remote("moved.txt", "from elsewhere\n");
    f.catch_up().unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
    assert!(f.main.join("moved.txt").exists());

    fs::write(f.main.join("a"), "unpushed\n").unwrap();
    git(&f.main, &["commit", "-qam", "unpushed"]);
    f.move_remote("moved-again.txt", "again\n");
    let (local, remote) = (f.local_tip(), f.remote_tip());
    let refusal = f.catch_up().unwrap_err();
    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert_eq!(f.local_tip(), local);
    assert_eq!(f.remote_tip(), remote);
}

/// The child half of a merge slot held by another process: takes the trunk's slot, then waits to be killed. Does
/// nothing unless the parent started it.
#[test]
fn slot_holder_child_holds_the_merge_slot_and_waits() {
    let Some(temp) = std::env::var_os("FGOS_TEST_SLOT_HOLDER_TEMP") else {
        return;
    };
    let temp = PathBuf::from(temp);
    let env = Env::open(&temp);
    let _slot = env
        .driver
        .acquire_merge_slot(
            &env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    fs::write(temp.join("slot-held"), "").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(600));
}

/// Another process holding the trunk's merge slot until dropped.
struct SlotHolder(std::process::Child);

impl SlotHolder {
    fn start(f: &Fixture) -> Self {
        let child = Command::new(std::env::current_exe().unwrap())
            // A killed child removes nothing: what it makes lands in this process's temp dir and leaves with it.
            .envs([("TMPDIR", fgos_process::test_support::temp_dir())])
            .args([
                "--exact",
                "slot_holder_child_holds_the_merge_slot_and_waits",
                "--nocapture",
            ])
            .env("FGOS_TEST_SLOT_HOLDER_TEMP", &f.temp)
            .spawn()
            .unwrap();
        let holder = Self(child);
        let held = f.temp.join("slot-held");
        for _ in 0..600 {
            if held.exists() {
                return holder;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("the child never took the merge slot");
    }
}

impl Drop for SlotHolder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `catch_up_if_behind` without waiting for the slot, so a held slot answers at once.
fn catch_up_if_behind_now(f: &Fixture) -> Result<(), fgos_land::land::LandRefusal> {
    let next = || format!("up-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    catch_up_if_behind(&paths(&["a"]), &ports(&f.env, &next, 0))
}

// Why no existing test proves it: `catch_up` always takes the merge slot; only the keeper's variant looks first.
#[test]
fn a_catch_up_that_looks_first_takes_the_merge_slot_only_when_there_is_something_to_read() {
    let f = Fixture::new();
    let holder = SlotHolder::start(&f);
    catch_up_if_behind_now(&f).unwrap();

    f.move_remote("moved.txt", "from elsewhere\n");
    let before = f.local_tip();
    let refusal = catch_up_if_behind_now(&f).unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    assert_eq!(f.local_tip(), before);

    fs::write(f.temp.join("fault-ls-all"), "").unwrap();
    let refusal = catch_up_if_behind_now(&f).unwrap_err();
    assert_eq!(refusal.code, "remote-advertisement-failed", "{refusal}");
    fs::remove_file(f.temp.join("fault-ls-all")).unwrap();

    git(&f.main, &["checkout", "-qb", "side"]);
    let refusal = catch_up_if_behind_now(&f).unwrap_err();
    assert_eq!(refusal.code, "land-target-not-checked-out", "{refusal}");
    git(&f.main, &["checkout", "-q", "trunk"]);

    drop(holder);
    catch_up_if_behind_now(&f).unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
}

// Why no existing test proves it: a tracking ref left behind the local branch is read by other doors as the trunk.
#[test]
fn a_catch_up_that_looks_first_refreshes_a_stale_tracking_ref_under_the_merge_slot() {
    let f = Fixture::new();
    let old = f.local_tip();
    f.move_remote("moved.txt", "from elsewhere\n");
    catch_up_if_behind_now(&f).unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
    let tracking = "refs/remotes/origin/trunk";
    git(&f.main, &["update-ref", tracking, &old]);

    let holder = SlotHolder::start(&f);
    let refusal = catch_up_if_behind_now(&f).unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    assert_eq!(git(&f.main, &["rev-parse", tracking]), old);

    drop(holder);
    catch_up_if_behind_now(&f).unwrap();
    assert_eq!(git(&f.main, &["rev-parse", tracking]), f.remote_tip());

    // The reverse staleness: a plain fetch moved the tracking ref and left the local branch behind.
    f.move_remote("moved-again.txt", "again\n");
    git(
        &f.main,
        &["fetch", "-q", "origin", &format!("trunk:{tracking}")],
    );
    assert_eq!(git(&f.main, &["rev-parse", tracking]), f.remote_tip());
    assert_ne!(f.local_tip(), f.remote_tip());
    catch_up_if_behind_now(&f).unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
}

#[test]
fn a_paths_land_finishes_an_unpublished_land_door_commit_without_a_hand_push() {
    let f = Fixture::new();
    // Simulate a paths land stopping after scoped_commit:
    let slot = f
        .env
        .driver
        .acquire_merge_slot(
            &f.env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    let baseline = f
        .env
        .driver
        .preflight_commit(&f.env.repo, slot.lend().unwrap(), None, None)
        .unwrap();
    fs::write(f.main.join("a"), "first unpushed commit\n").unwrap();
    // Simulate an interrupted land door where compaction was not completed, leaving the chain retained:
    let fgos_dir = f.main.join(".git/fgos");
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(&fgos_dir).unwrap();
    fs::set_permissions(&fgos_dir, fs::Permissions::from_mode(0o700)).unwrap();
    let comp_dir = fgos_dir.join("git/compacted");
    fs::create_dir_all(&comp_dir).unwrap();
    fs::set_permissions(fgos_dir.join("git"), fs::Permissions::from_mode(0o700)).unwrap();
    fs::set_permissions(&comp_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let commit_res = f
        .env
        .driver
        .scoped_commit(
            &f.env.repo,
            slot.lend().unwrap(),
            &baseline,
            &fgos_git::CommitRequest {
                writes: vec!["a".into()],
                message: "first unpushed commit".into(),
            },
            "writer-1",
            "land-orphan-1",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap();
    let first_commit = commit_res.oid.unwrap();
    fs::set_permissions(&comp_dir, fs::Permissions::from_mode(0o700)).unwrap();
    drop(slot);

    assert_eq!(f.local_tip(), first_commit.as_str());
    assert_ne!(f.remote_tip(), first_commit.as_str());

    // A second writer's paths land succeeds with no hand push:
    fs::write(f.main.join("b"), "second landed commit\n").unwrap();
    let cmd = LandCommand {
        message: "second landed commit".into(),
        ..paths(&["b"])
    };
    let out = f.land(&cmd).unwrap();

    assert_eq!(out.main_sha, f.remote_tip());
    let log = git(&f.remote, &["log", "--oneline", "refs/heads/trunk"]);
    assert!(log.contains("first unpushed commit"), "remote log: {log}");
    assert!(log.contains("second landed commit"), "remote log: {log}");
}

#[test]
fn a_by_hand_commit_on_local_main_still_refuses_land_target_ahead_and_is_never_pushed() {
    let f = Fixture::new();
    let remote_before = f.remote_tip();

    fs::write(f.main.join("a"), "by-hand commit\n").unwrap();
    git(&f.main, &["commit", "-qam", "by-hand commit"]);
    let local = f.local_tip();
    assert_ne!(local, remote_before);

    fs::write(f.main.join("b"), "second\n").unwrap();
    let refusal = f.land(&paths(&["b"])).unwrap_err();

    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert!(
        refusal.detail.contains(&local),
        "detail must name foreign commit {local}: {refusal}"
    );
    assert_eq!(f.remote_tip(), remote_before);
}

#[test]
fn a_linked_worktree_commit_fast_forwarded_to_main_still_refuses_land_target_ahead() {
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new();
    let remote_before = f.remote_tip();

    let wt = f.temp.join("linked-wt");
    git(
        &f.main,
        &["worktree", "add", "-qb", "feature", wt.to_str().unwrap()],
    );

    let m = fs::metadata(&wt).unwrap();
    let birth = m
        .created()
        .unwrap_or(std::time::SystemTime::now())
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let key = format!("dispatch-cwd--{}-{}-{}.lock", m.dev(), m.ino(), birth);
    let lease = match fgos_holder_lock::acquire(
        &fgos_holder_lock::Resource::new("dispatch-cwd", f.main.join(".fgos/locks").join(key)),
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Ms(100),
        5000,
    ) {
        fgos_holder_lock::Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    };
    let wt_repo = match f.env.driver.resolve_repo(&wt, &f.main).unwrap() {
        fgos_git::ResolveRepo::Repository(r) => r,
        _ => panic!(),
    };
    let baseline = f
        .env
        .driver
        .preflight_commit(
            &wt_repo,
            vec![fgos_holder_lock::BorrowedHandle::new(&lease).unwrap()],
            None,
            None,
        )
        .unwrap();
    fs::write(wt.join("c"), "worktree commit\n").unwrap();
    let commit_res = f
        .env
        .driver
        .scoped_commit(
            &wt_repo,
            vec![fgos_holder_lock::BorrowedHandle::new(&lease).unwrap()],
            &baseline,
            &fgos_git::CommitRequest {
                writes: vec!["c".into()],
                message: "worktree commit".into(),
            },
            "writer-wt",
            "scoped-wt-1",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap();
    let wt_commit = commit_res.oid.unwrap();
    drop(lease);

    git(&f.main, &["merge", "--ff-only", wt_commit.as_str()]);
    assert_eq!(f.local_tip(), wt_commit.as_str());
    assert_ne!(f.remote_tip(), wt_commit.as_str());

    fs::write(f.main.join("b"), "second\n").unwrap();
    let refusal = f.land(&paths(&["b"])).unwrap_err();

    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert!(
        refusal.detail.contains(wt_commit.as_str()),
        "detail must name foreign commit {}: {refusal}",
        wt_commit.as_str()
    );
    assert_eq!(f.remote_tip(), remote_before);
}

#[test]
fn a_branch_land_does_not_push_unpushed_commits_without_holding_a_slot() {
    let f = Fixture::new();
    let slot = f
        .env
        .driver
        .acquire_merge_slot(
            &f.env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    let baseline = f
        .env
        .driver
        .preflight_commit(&f.env.repo, slot.lend().unwrap(), None, None)
        .unwrap();
    fs::write(f.main.join("a"), "unpushed\n").unwrap();
    let commit_res = f
        .env
        .driver
        .scoped_commit(
            &f.env.repo,
            slot.lend().unwrap(),
            &baseline,
            &fgos_git::CommitRequest {
                writes: vec!["a".into()],
                message: "unpushed".into(),
            },
            "writer-1",
            "land-orphan-1",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap();
    let unpushed_commit = commit_res.oid.unwrap();
    drop(slot);

    f.topic("topic", &[("b", "branch change\n")]);
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert_ne!(f.remote_tip(), unpushed_commit.as_str());
}

#[test]
fn a_paths_land_fast_forwards_to_a_remote_that_moved_first() {
    let f = Fixture::new();
    f.move_remote("moved.txt", "from elsewhere\n");
    let moved = f.remote_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let out = f.land(&paths(&["a"])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.main, &["rev-parse", "HEAD^"]), moved);
    assert!(f.main.join("moved.txt").exists());
}

#[test]
fn an_empty_paths_set_is_refused() {
    let f = Fixture::new();
    let refusal = f.land(&paths(&[])).unwrap_err();
    assert_eq!(refusal.code, "land-paths-empty");

    // Nothing to commit and a name no tracked file matches: a typo is never answered as delivered.
    fs::write(f.main.join(".git/info/exclude"), "ignored.log\n").unwrap();
    fs::write(f.main.join("ignored.log"), "noise\n").unwrap();
    for named in ["missing.txt", "*.nothing", "ignored.log"] {
        let refusal = f.land(&paths(&["a", named])).unwrap_err();
        assert_eq!(refusal.code, "land-paths-empty", "{named}: {refusal}");
        assert!(
            refusal.detail.ends_with(&format!("matches: {named}")),
            "only the unmatched entry is named: {refusal}"
        );
    }
}

/// A paths land that waits for the merge slot not at all, so a held slot answers at once.
fn land_paths_now(
    f: &Fixture,
    names: &[&str],
) -> Result<LandOutcome, fgos_land::land::LandRefusal> {
    run_land(&f.env, "now", &f.ids, &paths(names), 0)
}

// Why no existing test proves it: the only other test of a paths land with nothing to commit names no existing file.
#[test]
fn a_paths_land_of_files_the_trunk_already_holds_answers_nothing_to_land_without_the_merge_slot() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join(".fgos/notes")).unwrap();
    for store in [".fgos/config.yaml", ".fgos/notes/kept.md"] {
        fs::write(f.main.join(store), "base\n").unwrap();
        git(&f.main, &["add", "-f", store]);
    }
    git(&f.main, &["commit", "-qm", "store"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    let tracking = "refs/remotes/origin/trunk";
    let assert_no_op = |out: LandOutcome| {
        assert!(out.nothing_to_land, "{out:?}");
        assert_eq!(out.main_sha, f.local_tip());
        assert!(out.landed_paths.is_empty());
        assert!(
            out.outside_steps.is_empty() && out.tail_steps.is_empty(),
            "{out:?}"
        );
    };

    let holder = SlotHolder::start(&f);
    let tip = f.local_tip();
    assert_no_op(land_paths_now(&f, &["a", "b"]).unwrap());
    // Origin moved since the last fetch: the look fetches nothing and answers from what it holds.
    f.move_remote("moved.txt", "from elsewhere\n");
    assert_no_op(land_paths_now(&f, &["a"]).unwrap());
    assert_eq!(f.local_tip(), tip);
    assert_eq!(git(&f.main, &["rev-parse", tracking]), tip);
    assert!(git_ok(&f.main, &["diff", "--quiet", "HEAD"]));

    // A paths land can leave the tracking ref behind what it pushed. Newer git moves it on a push to the remote's URL,
    // so the lag is set here rather than left to the installed git.
    drop(holder);
    fs::remove_file(f.temp.join("slot-held")).unwrap();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    f.land(&paths(&["a"])).unwrap();
    git(&f.main, &["update-ref", tracking, "HEAD^"]);
    assert_ne!(git(&f.main, &["rev-parse", tracking]), f.local_tip());
    let _holder = SlotHolder::start(&f);
    let pushed = f.remote_tip();
    assert_no_op(land_paths_now(&f, &["a"]).unwrap());
    assert_eq!(f.remote_tip(), pushed);

    // An edit is never answered early, and neither is any entry under `.fgos/`.
    let assert_needs_slot = |name: &str| {
        let refusal = land_paths_now(&f, &[name]).unwrap_err();
        assert_eq!(refusal.code, "merge-slot-busy", "{name}: {refusal}");
    };
    fs::write(f.main.join("b"), "edited\n").unwrap();
    assert_needs_slot("b");
    fs::write(f.main.join(".fgos/config.yaml"), "edited\n").unwrap();
    assert_needs_slot(".fgos/config.yaml");
    assert_needs_slot("./.fgos/config.yaml");
    fs::write(f.main.join(".fgos/notes/new.md"), "new\n").unwrap();
    assert_needs_slot(".fgos/notes");
}

// Why no existing test proves it: a paths land that has to catch up first is only proven with a file to commit.
#[test]
fn a_paths_land_that_finds_nothing_after_its_catch_up_answers_nothing_to_land() {
    let f = Fixture::new();
    f.move_remote("moved.txt", "from elsewhere\n");
    git(
        &f.main,
        &["fetch", "-q", "origin", "trunk:refs/remotes/origin/trunk"],
    );

    let holder = SlotHolder::start(&f);
    let refusal = land_paths_now(&f, &["a"]).unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    drop(holder);

    let out = f.land(&paths(&["a"])).unwrap();
    assert!(out.nothing_to_land, "{out:?}");
    assert!(out.landed_paths.is_empty());
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert!(f.main.join("moved.txt").exists());
}

#[test]
fn a_land_after_an_interrupted_one_completes_or_names_the_recovery_verb() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    // A land that stopped after prepare: its session is gone, its WAL intent and candidate remain.
    let main = git(&f.main, &["rev-parse", "refs/heads/trunk"]);
    let source = git(&f.main, &["rev-parse", "refs/heads/topic"]);
    let request = fgos_git::LandRequest {
        source,
        target: main,
        destination: "refs/heads/trunk".into(),
        message: "interrupted".into(),
        squash: false,
        footprint: None,
        subtree: None,
    };
    let session = f
        .env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            "fixture",
            "interrupted",
            &fgos_git::wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
    match f.land(&branch("topic")) {
        Ok(out) => assert_eq!(out.main_sha, f.remote_tip()),
        Err(refusal) => {
            assert_eq!(refusal.code, "land-recovery-required");
            assert!(refusal.detail.contains("fgos git recover"));
        }
    }
}

#[test]
fn two_concurrent_lands_into_one_target_serialize() {
    let f = Fixture::new();
    f.topic("one", &[("a", "one\n")]);
    f.topic("two", &[("b", "two\n")]);
    let ids = AtomicU64::new(0);
    let second = Env::open(&f.temp);
    let (first_result, second_result) = std::thread::scope(|s| {
        let h1 = s.spawn(|| run_land(&f.env, "one", &ids, &branch("one"), 30_000));
        let h2 = s.spawn(|| run_land(&second, "two", &ids, &branch("two"), 30_000));
        (h1.join().unwrap(), h2.join().unwrap())
    });
    for result in [&first_result, &second_result] {
        if let Err(refusal) = result {
            assert_eq!(refusal.code, "land-slot-already-held", "{refusal}");
        }
    }
    assert!(first_result.is_ok() || second_result.is_ok());
}

#[test]
fn a_paths_land_whose_hook_changes_the_commit_refuses_with_nothing_pushed() {
    let f = Fixture::new();
    let hooks = f.temp.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("pre-commit");
    fgos_process::test_support::install_script(&hook, b"#!/bin/sh\nprintf hook > c\ngit add c\n");
    git(
        &f.main,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let before = f.remote_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let refusal = f.land(&paths(&["a"])).unwrap_err();
    assert_eq!(refusal.code, "land-commit-contract-violation");
    assert_eq!(f.remote_tip(), before);
    assert_eq!(f.local_tip(), before, "the unpublished commit was undone");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
}

#[test]
fn a_paths_land_whose_commit_call_ends_containment_unproven_undoes_the_commit_and_leaves_main_not_ahead(
) {
    let f = Fixture::new();
    // The commit lands, then its hook leaves a process outside the call's domain (no inherited
    // descriptor, its own session, started before the hook exits): the call succeeded in Git but its
    // containment cannot be proven.
    let hooks = f.temp.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("post-commit");
    fgos_process::test_support::install_script(
        &hook,
        format!(
            "#!/bin/sh\n\
             for fd in 3 4 5 6 7 8 9; do eval \"exec $fd>&-\" 2>/dev/null; done\n\
             (setsid sh -c 'echo $$ > {0}/escapee.pid; exec sleep 5' </dev/null >/dev/null 2>&1 &)\n\
             while [ ! -s {0}/escapee.pid ]; do sleep 0.05; done\n",
            f.temp.display()
        )
        .as_bytes(),
    );
    git(
        &f.main,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let before = f.remote_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    // Where the driver proves the escapee contained (namespace containment ends it with the call) the
    // land succeeds; where it cannot, the land refuses and undoes its commit. Either way main is never
    // ahead of the remote and no operation is left pending.
    match f.land(&paths(&["a"])) {
        Err(refusal) => {
            assert_eq!(refusal.code, "containment-unproven", "{refusal}");
            assert!(refusal.retryable, "{refusal}");
            assert!(refusal.detail.contains("was undone"), "{refusal}");
            assert_eq!(f.remote_tip(), before);
            assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
        }
        Ok(out) => {
            assert_ne!(f.remote_tip(), before, "the land delivered");
            assert_eq!(out.main_sha, f.remote_tip());
        }
    }
    assert_eq!(
        f.local_tip(),
        f.remote_tip(),
        "main is not ahead of the remote"
    );
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
    assert_eq!(pins(&f), "", "no operation is left pending");
}

#[test]
fn a_paths_land_whose_push_is_rejected_undoes_its_commit_and_lands_on_the_retry() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    move_remote_before_push(&f, true);
    let out = f.land(&paths(&["a"])).unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
}

/// Loses the answer of the next push to the fixture remote, the way a dropped connection does. The
/// fixture driver runs a shim `git` (see `install_git_shim`) as its transport: `after` sends the push and answers nothing, `before` sends nothing and
/// answers nothing, `unreadable` sends the push and then cannot read the remote at all. The shim
/// passes every other call, and every fixture without a mode file, straight to the real git.
fn lose_push_answer(f: &Fixture, mode: &str) {
    fs::write(f.temp.join("fault-mode"), mode).unwrap();
}

/// Writes the fault-injecting `git` once and returns its path; every driver in this file is given it through
/// `with_git_program`, so no test changes the process environment.
fn install_git_shim() -> &'static Path {
    static SHIM: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    SHIM.get_or_init(|| {
        let path = std::env::var("PATH").unwrap_or_default();
        let real = path
            .split(':')
            .map(|d| Path::new(d).join("git"))
            .find(|c| c.is_file())
            .expect("git on PATH");
        let dir = fgos_process::test_support::temp_dir().join(format!("fgos-land-tx-shim-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = r#"#!/bin/sh
cmd=''; dir=''
for a in "$@"; do
  case "$a" in
    push|ls-remote|merge-tree|merge-base|diff) [ -z "$cmd" ] && cmd=$a ;;
    */remote.git) dir=$(dirname "$a") ;;
  esac
done
# A merge-tree names no remote: it runs in the fixture's main checkout, whose parent holds the hook files.
if [ "$cmd" = merge-tree ] && [ -z "$dir" ]; then dir=$(dirname "$(pwd)"); fi
# A stalled ancestry read outlasts the driver's plumbing deadline.
if [ "$cmd" = merge-base ] && [ -f "$(dirname "$(pwd)")/stall-merge-base" ]; then exec sleep 60; fi
# A stalled diff once a candidate is pinned: the land's read of what the candidate changes.
if [ "$cmd" = diff ] && [ -f "$(dirname "$(pwd)")/stall-candidate-diff" ] && [ -n "$(find .git/refs/fgos -name candidate 2>/dev/null)" ]; then exec sleep 60; fi
# One failed read of the local trunk after a publish, armed by the `fail-trunk-read` file: the publish's checkout
# update marks the point, its own closing read of the trunk passes and the read after it fails.
f="$(dirname "$(pwd)")/fail-trunk-read"
case "$*" in
  *"read-tree -m -u "*) [ -f "$f" ] && : > "$f.published" ;;
  *for-each-ref*" -- refs/heads/trunk")
    if [ -f "$f.published" ]; then
      if [ -f "$f.passed" ]; then rm -f "$f" "$f.published" "$f.passed"; exit 128; fi
      : > "$f.passed"
    fi ;;
esac
if [ "$cmd" = merge-tree ] && [ -f "$dir/before-merge-tree" ]; then sh "$dir/before-merge-tree" >/dev/null 2>&1; fi
mode=$(cat "$dir/fault-mode" 2>/dev/null)
if [ "$cmd" = push ] && [ -f "$dir/before-push" ]; then sh "$dir/before-push" >/dev/null 2>&1; fi
case "$cmd:$mode" in
  push:after) REAL "$@" >/dev/null 2>&1; [ -f "$dir/after-push" ] && sh "$dir/after-push" >/dev/null 2>&1; exit 1 ;;
  push:before) : > "$dir/fault-ls-once"; exit 1 ;;
  push:unreadable) REAL "$@" >/dev/null 2>&1; : > "$dir/fault-ls-all"; exit 1 ;;
  ls-remote:*)
    if [ -e "$dir/fault-ls-once" ]; then rm -f "$dir/fault-ls-once"; exit 128; fi
    if [ -e "$dir/fault-ls-all" ]; then exit 128; fi ;;
esac
exec REAL "$@"
"#
        .replace("REAL", &format!("'{}'", real.display()));
        let shim = dir.join("git");
        fgos_process::test_support::install_script(&shim, script.as_bytes());
        shim
    })
}

/// Owns the unknown push outcome of a branch land: the remote holds the candidate, so the land
/// settles as delivered with nothing pending and its candidate freed.
#[test]
fn a_branch_land_whose_push_answer_is_lost_after_the_remote_moved_settles_as_delivered() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let before = f.remote_tip();
    lose_push_answer(&f, "after");
    let out = f.land(&branch("topic")).unwrap();
    assert_ne!(f.remote_tip(), before);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(pins(&f), "", "no pending Land and no kept candidate");
}

/// Runs `script` right after the next lost-answer push reached the remote, to move the remote on.
fn after_push(f: &Fixture, script: &str) {
    fs::write(f.temp.join("after-push"), script).unwrap();
}

/// A commit on top of the remote trunk, pushed from the other clone; `fetch` also brings it into
/// the main checkout so that repository knows the object.
fn descendant_script(f: &Fixture, fetch: bool) -> String {
    let mut s = format!(
        "set -e\ngit -C {o} pull -q --ff-only origin trunk\necho more > {o}/d\ngit -C {o} add d\ngit -C {o} commit -qm more\ngit -C {o} push -q origin trunk\n",
        o = f.other.display()
    );
    if fetch {
        s.push_str(&format!(
            "git -C {} fetch -q origin trunk\n",
            f.main.display()
        ));
    }
    s
}

/// Owns the failed read of the local target after a successful publish: the land is delivered and settled, and
/// the branch and its worktree stay. The failed-publish test never reaches that read.
#[test]
fn a_trunk_read_that_fails_after_the_publish_keeps_the_branch_and_its_worktree() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let worktree = f.temp.join("topic-wt");
    git(
        &f.main,
        &["worktree", "add", "-q", worktree.to_str().unwrap(), "topic"],
    );
    fs::write(f.temp.join("fail-trunk-read"), "").unwrap();
    let out = f.land(&branch("topic")).unwrap();

    assert!(!f.temp.join("fail-trunk-read").exists(), "the read failed");
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), out.main_sha, "the publish succeeded");
    let warning = out.checkout_warning.expect("the failed read is named");
    assert!(warning.contains("could not be read"), "{warning}");
    let kept = out.branch_kept.expect("why the branch stays");
    assert!(kept.contains("not known to hold"), "{kept}");
    assert_eq!(out.branch_deleted, None);
    assert!(git_ok(&f.main, &["rev-parse", "--verify", "topic"]));
    assert!(worktree.join("a").exists());
    assert_eq!(pins(&f), "", "the published operation is settled");
}

/// Owns the delivered decision for a remote tip that descends from the candidate: another push
/// landed on top of it, so the land settles as delivered.
#[test]
fn a_branch_land_whose_remote_tip_descends_from_the_candidate_settles_as_delivered() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "after");
    after_push(&f, &descendant_script(&f, true));
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(pins(&f), "", "no pending Land and no kept candidate");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert!(git_ok(
        &f.main,
        &[
            "merge-base",
            "--is-ancestor",
            &out.main_sha,
            &f.remote_tip()
        ]
    ));
}

/// Owns the cannot-decide case: the remote tip is an object this repository does not have, so the
/// land is never rolled back and keeps the recovery refusal.
#[test]
fn a_branch_land_whose_remote_tip_is_unknown_locally_stays_for_recover_and_is_not_rolled_back() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "after");
    after_push(&f, &descendant_script(&f, false));
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert!(
        refusal.code.ends_with("remote-outcome-unknown"),
        "{refusal:?}"
    );
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(!refusal.retryable);
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

/// Owns the delivered path when the push record cannot close: a recovery already running holds its
/// lock, yet the remote holds the candidate, so the land still publishes locally.
#[test]
fn a_delivered_branch_land_publishes_even_when_the_push_record_cannot_be_closed() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "after");
    let scope = hold_recovery_lock(&f);
    let out = f.land(&branch("topic")).unwrap();
    drop(scope);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip(), "published locally");
    let warning = out.push_record_warning.expect("open push record is warned");
    assert!(warning.contains("-push"), "{warning}");
    assert!(warning.contains("fgos git recover"), "{warning}");
}

/// A recovery already running holds the recovery lock, so a push record cannot be closed.
fn hold_recovery_lock(f: &Fixture) -> fgos_holder_lock::LockScope<'_> {
    use std::os::unix::fs::PermissionsExt;
    let mut scope = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
    let run_dir = f.main.join(".git/fgos/git");
    fs::create_dir_all(&run_dir).unwrap();
    for dir in [f.main.join(".git/fgos"), run_dir.clone()] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    scope
        .acquire(
            "recovery",
            &std::collections::BTreeMap::from([(
                "runDir".to_string(),
                run_dir.to_string_lossy().into_owned(),
            )]),
            fgos_holder_lock::Wait::Ms(0),
        )
        .unwrap();
    scope
}

/// Owns the delivered paths land whose push record cannot close: the commit is kept, the land
/// settles as delivered, and the open record is warned about.
#[test]
fn a_delivered_paths_land_keeps_its_commit_and_warns_when_the_push_record_cannot_be_closed() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    lose_push_answer(&f, "after");
    let scope = hold_recovery_lock(&f);
    let out = f.land(&paths(&["a"])).unwrap();
    drop(scope);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip(), "the commit is kept");
    let warning = out.push_record_warning.expect("open push record is warned");
    assert!(warning.contains("fgos git recover"), "{warning}");
}

/// Owns the unknown push outcome of a branch land whose push never reached the remote: the attempt
/// is abandoned and settled, and the refusal is retryable with the push's own code.
#[test]
fn a_branch_land_whose_push_answer_is_lost_before_the_remote_moved_is_abandoned_and_retryable() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let before = f.remote_tip();
    lose_push_answer(&f, "before");
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert!(refusal.retryable, "{refusal:?}");
    assert!(!refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert_eq!(f.remote_tip(), before);
    assert_eq!(pins(&f), "", "the abandoned attempt is settled");
    fs::remove_file(f.temp.join("fault-mode")).unwrap();
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

/// Owns the unknown push outcome of a branch land whose remote cannot be read: today's refusal that
/// names `fgos git recover` and leaves the operation pending.
#[test]
fn a_branch_land_whose_push_answer_is_lost_and_remote_unreadable_names_recover() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "unreadable");
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "remote-outcome-unknown", "{refusal:?}");
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(!refusal.retryable);
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

/// Owns the unknown push outcome of a paths land: the remote holds the commit, so the commit stays
/// and the land is delivered.
#[test]
fn a_paths_land_whose_push_answer_is_lost_after_the_remote_moved_settles_as_delivered() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    lose_push_answer(&f, "after");
    let out = f.land(&paths(&["a"])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(pins(&f), "");
}

/// Owns the unknown push outcome of a paths land whose push never reached the remote: the commit is
/// undone, local main is back, and the bytes stay.
#[test]
fn a_paths_land_whose_push_answer_is_lost_before_the_remote_moved_undoes_its_commit() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let (local, remote) = (f.local_tip(), f.remote_tip());
    lose_push_answer(&f, "before");
    let refusal = f.land(&paths(&["a"])).unwrap_err();
    assert!(refusal.retryable, "{refusal:?}");
    assert_eq!(f.remote_tip(), remote);
    assert_eq!(f.local_tip(), local, "local main is back where it was");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
}

/// Owns the unknown push outcome of a paths land whose remote cannot be read: today's refusal.
#[test]
fn a_paths_land_whose_push_answer_is_lost_and_remote_unreadable_keeps_the_commit_for_recover() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let local = f.local_tip();
    lose_push_answer(&f, "unreadable");
    let refusal = f.land(&paths(&["a"])).unwrap_err();
    assert_eq!(refusal.code, "remote-outcome-unknown", "{refusal:?}");
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert_ne!(f.local_tip(), local, "the commit stays for the next sync");
}

#[test]
fn a_paths_land_whose_push_is_rejected_every_time_leaves_local_main_not_ahead_and_the_bytes_in_place(
) {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    move_remote_before_push(&f, false);
    let refusal = f.land(&paths(&["a"])).unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        git_ok(
            &f.main,
            &["merge-base", "--is-ancestor", "trunk", "origin/trunk"]
        ),
        "local main holds no commit the remote lacks"
    );
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
    fs::remove_file(f.temp.join("before-push")).unwrap();
    f.catch_up().unwrap();
}

#[test]
fn a_paths_land_whose_push_is_refused_before_sending_undoes_its_commit_and_restores_the_bytes() {
    let f = Fixture::new();
    f.topic("topic", &[("c", "incoming\n")]);
    // A land that stopped after prepare leaves a dead pending chain on the target ref: the commit
    // of the checkout is admitted, the push to that ref is refused before anything is sent.
    let main = git(&f.main, &["rev-parse", "refs/heads/trunk"]);
    let source = git(&f.main, &["rev-parse", "refs/heads/topic"]);
    let request = fgos_git::LandRequest {
        source,
        target: main,
        destination: "refs/heads/trunk".into(),
        message: "interrupted".into(),
        squash: false,
        footprint: None,
        subtree: None,
    };
    drop(
        f.env
            .driver
            .prepare_land(
                &f.env.repo,
                vec![],
                &request,
                "fixture",
                "interrupted",
                &fgos_git::wal::OsFileSystem,
                0,
            )
            .unwrap(),
    );
    let remote_before = f.remote_tip();
    let local_before = f.local_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let refusal = f.land(&paths(&["a"])).unwrap_err();
    assert_eq!(refusal.code, "resource-recovery-required", "{refusal:?}");
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(
        f.local_tip(),
        local_before,
        "the refused push leaves local main where it was"
    );
    assert_eq!(
        f.local_tip(),
        f.remote_tip(),
        "the refused push leaves local main equal to origin"
    );
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
}

/// Why a land-door commit was once refused as foreign: the journal of a finished commit is compacted
/// as soon as the next commit of the checkout is admitted, leaving only a ledger receipt that holds
/// a digest of the checkout it was taken for. Recognition read only the retained journals, so every
/// compacted commit counted as "not ours" and the catch-up refused `land-target-ahead`. Recognition
/// now also matches the ledger receipt against this checkout's resource set and lock identity.
#[test]
fn a_paths_land_finishes_a_land_door_commit_whose_journal_was_compacted_by_a_later_scoped_commit() {
    let f = Fixture::new();
    let slot = f
        .env
        .driver
        .acquire_merge_slot(
            &f.env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    let commit = |name: &str, id: &str| {
        let baseline = f
            .env
            .driver
            .preflight_commit(&f.env.repo, slot.lend().unwrap(), None, None)
            .unwrap();
        fs::write(f.main.join(name), format!("{name}\n")).unwrap();
        f.env
            .driver
            .scoped_commit(
                &f.env.repo,
                slot.lend().unwrap(),
                &baseline,
                &fgos_git::CommitRequest {
                    writes: vec![name.into()],
                    message: format!("unpushed {name}"),
                },
                "writer-1",
                id,
                &fgos_git::wal::OsFileSystem,
            )
            .unwrap()
            .oid
            .unwrap()
    };
    let first = commit("a", "land-orphan-1");
    let second = commit("b", "land-orphan-2");
    drop(slot);
    assert_eq!(f.local_tip(), second.as_str());
    assert_ne!(f.remote_tip(), first.as_str());
    fs::write(f.main.join("c"), "third\n").unwrap();
    let cmd = LandCommand {
        message: "third landed".into(),
        ..paths(&["c"])
    };
    let out = f.land(&cmd).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    let log = git(&f.remote, &["log", "--oneline", "refs/heads/trunk"]);
    assert!(
        log.contains("unpushed a") && log.contains("unpushed b"),
        "{log}"
    );
}

#[test]
fn a_paths_land_into_a_target_the_main_checkout_is_not_on_refuses() {
    let f = Fixture::new();
    git(&f.main, &["branch", "other"]);
    git(&f.main, &["push", "-q", "origin", "other"]);
    let other_before = git(&f.remote, &["rev-parse", "refs/heads/other"]);
    let trunk_before = f.local_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let mut cmd = paths(&["a"]);
    cmd.target = Some("other".into());
    let refusal = f.land(&cmd).unwrap_err();
    assert_eq!(refusal.code, "land-target-not-checked-out");
    assert_eq!(
        git(&f.remote, &["rev-parse", "refs/heads/other"]),
        other_before
    );
    assert_eq!(f.local_tip(), trunk_before);
}

#[test]
fn a_paths_land_refuses_busy_while_a_land_of_its_target_holds_the_merge_slot() {
    let f = Fixture::new();
    f.topic("topic", &[("b", "incoming\n")]);
    let request = fgos_git::LandRequest {
        source: git(&f.main, &["rev-parse", "refs/heads/topic"]),
        target: f.local_tip(),
        destination: "refs/heads/trunk".into(),
        message: "branch land".into(),
        squash: false,
        footprint: None,
        subtree: None,
    };
    let session = f
        .env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            "fixture",
            "branch-land",
            &fgos_git::wal::OsFileSystem,
            0,
        )
        .unwrap();
    let (remote_before, local_before) = (f.remote_tip(), f.local_tip());
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let refusal = run_land(&f.env, "paths", &f.ids, &paths(&["a"]), 0).unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    assert_eq!(f.local_tip(), local_before);
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
    drop(session);
}

#[test]
fn with_no_target_and_no_remote_head_a_main_checkout_on_a_side_branch_refuses_target_unknown() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    git(&f.main, &["checkout", "-qb", "side"]);
    let (remote_before, side_before) = (
        f.remote_tip(),
        git(&f.main, &["rev-parse", "refs/heads/side"]),
    );
    let mut cmd = branch("topic");
    cmd.target = None;
    let refusal = f.land(&cmd).unwrap_err();
    assert_eq!(refusal.code, "land-target-unknown", "{refusal}");
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/side"]), side_before);
}

const PLAN_PATH: &str = "plans/260101-0000-demo/plan.md";

fn plan_text(footprint: &[&str]) -> String {
    let lines: String = footprint.iter().map(|f| format!("  - {f}\n")).collect();
    format!("---\ncontract: plan-v1\ntitle: demo\nstatus: running\npriority: P2\nfootprint:\n{lines}created: 2026-01-01\n---\n\n# Demo\n\n## Phases\n\n| Phase | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n")
}

// Why no existing test proves it: the branch-deletion cases land branches that no worktree has checked out.
#[test]
fn a_branch_land_keeps_the_landed_worktree_and_its_branch() {
    let f = Fixture::new();
    let wt = f.temp.join("landed-worktree");
    git(
        &f.main,
        &["worktree", "add", wt.to_str().unwrap(), "-b", "topic-kept"],
    );
    fs::write(wt.join("file-kept.txt"), "kept\n").unwrap();
    git(&wt, &["add", "."]);
    git(&wt, &["commit", "-qm", "kept branch commit"]);

    let next = || format!("rm-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let outcome = land(&branch("topic-kept"), &ports(&f.env, &next, 30_000)).unwrap();

    assert!(wt.join("file-kept.txt").is_file());
    assert_eq!(outcome.branch_deleted, None);
    let kept = outcome
        .branch_kept
        .expect("a checked-out branch is reported");
    assert!(kept.contains("branch-in-use"), "{kept}");
    git(&f.main, &["rev-parse", "--verify", "refs/heads/topic-kept"]);
}

/// An attempt of `writer` that ended with its candidate kept: prepared, settled as abandoned, never
/// acknowledged, so the chain is finished and its candidate worktree is still on disk.
fn leave_kept_attempt(f: &Fixture, writer: &str, id: &str, topic: &str) {
    let session = prepare_for(f, writer, id, topic, "refs/heads/trunk", f.local_tip());
    drop(session);
    f.env
        .driver
        .recover_land_within(&f.env.repo, vec![], writer, id, 0)
        .unwrap();
}

/// Prepares a candidate for `writer` merging a fresh topic into `destination`.
fn prepare_for(
    f: &Fixture,
    writer: &str,
    id: &str,
    topic: &str,
    destination: &str,
    target: String,
) -> fgos_git::LandSession {
    use fgos_git::{wal, LandRequest};
    f.topic(topic, &[("b", topic)]);
    let request = LandRequest {
        source: git(&f.main, &["rev-parse", &format!("refs/heads/{topic}")]),
        target,
        destination: destination.into(),
        message: format!("{topic} kept"),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
    };
    f.env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            writer,
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap()
}

/// A delivered land of `writer` (journal ends in a Land outcome) whose consumer never acknowledged it, so
/// its candidate worktree and pins are still held. It lands on a side branch so the trunk stays put.
fn leave_delivered_chain(f: &Fixture, writer: &str, id: &str, topic: &str) {
    use fgos_git::{wal, LandEvidence};
    let side = format!("side-{id}");
    git(&f.main, &["branch", &side, &f.local_tip()]);
    let target = git(&f.main, &["rev-parse", &format!("refs/heads/{side}")]);
    let mut session = prepare_for(f, writer, id, topic, &format!("refs/heads/{side}"), target);
    let c = session.candidate().unwrap().clone();
    let evidence = LandEvidence {
        source: c.source,
        target: c.target,
        candidate: c.candidate,
        tree_digest: c.tree_digest,
        evidence_digest: "fixture-run".into(),
    };
    f.env
        .driver
        .publish_land(&f.env.repo, &mut session, &evidence, &wal::OsFileSystem, 0)
        .unwrap();
    drop(session);
    git(&f.main, &["checkout", "-q", "trunk"]);
}

/// The retained chains whose candidate worktree is still on disk.
fn retained_with_worktree(f: &Fixture) -> Vec<String> {
    let listing = f.env.driver.list_retained_land(&f.env.repo, 4096).unwrap();
    let mut ids: Vec<String> = listing["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["worktreePresent"] == true)
        .map(|c| c["operationId"].as_str().unwrap().to_owned())
        .collect();
    ids.sort();
    ids
}

/// Owns the land door's closing step: a land frees the finished candidates earlier lands left, whether the
/// chain was delivered or abandoned and whether its writer is proven dead or is the caller itself, keeps a
/// writer not proven dead, and itself succeeds.
#[test]
fn a_land_frees_finished_candidates_of_dead_writers_and_its_own_and_keeps_a_live_writers() {
    let f = Fixture::new();
    leave_delivered_chain(&f, "dead-one", "kept-dead-delivered", "left-delivered");
    leave_kept_attempt(&f, "dead-two", "kept-dead-abandoned", "left-abandoned");
    leave_kept_attempt(&f, "fixture", "kept-own", "left-own");
    leave_kept_attempt(&f, "live-other", "kept-live", "left-live");
    assert_eq!(retained_with_worktree(&f).len(), 4);
    let listing = f.env.driver.list_retained_land(&f.env.repo, 4096).unwrap();
    let live_row = listing["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["operationId"] == "kept-live")
        .unwrap();
    assert_eq!(
        live_row["pins"],
        serde_json::json!([
            "refs/fgos/git-operations/kept-live/candidate",
            "refs/fgos/git-operations/kept-live/source/candidate",
            "refs/fgos/git-operations/kept-live/target/candidate"
        ]),
        "the listing names every pin a chain holds"
    );
    f.topic("incoming", &[("a", "incoming\n")]);

    let proof = |writer: &str| ["dead-one", "dead-two"].contains(&writer);
    let next = || format!("up-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut live = ports(&f.env, &next, 30_000);
    live.writer_is_dead = &proof;
    let out = land(&branch("incoming"), &live).unwrap();

    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(retained_with_worktree(&f), vec!["kept-live".to_string()]);
    let note = out.retained_note.expect("the closing step reports");
    for id in [
        "kept-dead-delivered",
        "kept-dead-abandoned",
        "kept-own",
        "kept-live",
    ] {
        assert!(note.contains(id), "{note}");
    }
}

/// Owns the best-effort rule: when no writer is proven dead the closing step frees nothing, names what
/// it kept, and the land still succeeds.
#[test]
fn a_land_still_succeeds_when_the_closing_free_keeps_every_chain() {
    let f = Fixture::new();
    leave_kept_attempt(&f, "dead-one", "kept-dead-one", "left-one");
    f.topic("incoming", &[("a", "incoming\n")]);
    let out = f.land(&branch("incoming")).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        retained_with_worktree(&f),
        vec!["kept-dead-one".to_string()]
    );
    let note = out.retained_note.expect("kept is named");
    assert!(note.contains("kept-dead-one"), "{note}");
}

#[test]
fn a_branch_land_deletes_a_fully_merged_branch_and_reports_one_with_commits_not_on_the_target() {
    let f = Fixture::new();
    f.topic("merged", &[("a", "incoming\n")]);
    let tip = git(&f.main, &["rev-parse", "merged"]);
    let out = f.land(&branch("merged")).unwrap();
    assert_eq!(
        out.branch_deleted,
        Some(format!("merged at {}", tip.trim()))
    );
    assert_eq!(out.branch_kept, None);
    assert!(!git_ok(
        &f.main,
        &["rev-parse", "--verify", "-q", "refs/heads/merged"]
    ));

    // A branch holding a commit the target lacks is reported and stays.
    f.topic("extra", &[("b", "later\n")]);
    let tip = git(&f.main, &["rev-parse", "extra"]);
    let next = || format!("id-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let with_ports = ports(&f.env, &next, 30_000);
    let mut outcome = LandOutcome::default();
    fgos_land::land::delete_merged_branch(&with_ports, "extra", "trunk", &mut outcome);
    let kept = outcome.branch_kept.expect("an unmerged branch is reported");
    assert!(kept.starts_with("extra kept:"), "{kept}");
    assert_eq!(outcome.branch_deleted, None);
    assert_eq!(git(&f.main, &["rev-parse", "extra"]), tip);
}

// ---- Gates run outside the merge slot ----

// ---- the portfolio checkpoint ------------------------------------------------------------------------------------
//
// The land's side of the checkpoint: what it hands the port, what it commits from the answer, what it settles. The
// reverse load, the render and the owner question are the composition root's, proven in
// `apps/fgos/tests/session_write_publish.rs` over the real record.

/// Commits `files` on the trunk and pushes them, so the branch a test starts next has them in its base.
fn seed(f: &Fixture, files: &[(&str, &str)]) {
    for (path, text) in files {
        let full = f.main.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&full, text).unwrap();
        git(&f.main, &["add", path]);
    }
    git(&f.main, &["commit", "-qm", "seed"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
}

const FIVE_LINES: &str = "l1\nl2\nl3\nl4\nl5\n";

// Why no existing test proves it: the base-overlap rule is new in this crate. A branch behind the target lands when
// the commits that entered the target changed only other paths.
#[test]
fn a_branch_whose_base_is_behind_lands_when_main_moved_other_paths() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    f.move_remote("b", "moved\n");
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.remote, &["show", "trunk:a"]), "incoming");
    assert_eq!(git(&f.remote, &["show", "trunk:b"]), "moved");
}

// Why no existing test proves it: the base-overlap refusal is new. A clean textual merge of a path both sides changed
// to other bytes refuses, names the path and the target commit, and lands nothing.
#[test]
fn a_branch_whose_base_is_behind_refuses_base_overlap_when_main_moved_one_of_its_paths() {
    let f = Fixture::new();
    seed(&f, &[("doc.txt", FIVE_LINES)]);
    f.topic("topic", &[("doc.txt", "mine\nl2\nl3\nl4\nl5\n")]);
    f.move_remote("doc.txt", "l1\nl2\nl3\nl4\ntheirs\n");
    let moved = f.remote_tip();
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-base-overlap", "{refusal}");
    assert!(!refusal.retryable);
    assert!(refusal.detail.contains("doc.txt"), "{refusal}");
    assert!(
        refusal.detail.contains(&format!("{moved} moved")),
        "the target commit is named: {refusal}"
    );
    assert!(
        refusal
            .detail
            .contains("refresh the branch against trunk and redo verification"),
        "{refusal}"
    );
    assert_eq!(f.remote_tip(), moved, "nothing landed");
    assert_eq!(pins(&f), "", "no candidate was prepared");
}

// Why no existing test proves it: a path both sides changed counts only when the bytes differ, so a stacked branch
// whose parent was squash-landed (main holds the same bytes) lands.
#[test]
fn a_stacked_branch_whose_overlapping_paths_hold_main_s_bytes_lands() {
    let f = Fixture::new();
    seed(&f, &[("doc.txt", FIVE_LINES)]);
    f.topic(
        "topic",
        &[("doc.txt", "mine\nl2\nl3\nl4\nl5\n"), ("c", "mine\n")],
    );
    f.move_remote("doc.txt", "mine\nl2\nl3\nl4\nl5\n");
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.remote, &["show", "trunk:c"]), "mine");
}

// Why no existing test proves it: a derived path is produced again by its owner, so both sides changing it cleanly is
// not an overlap; the same change to a path not declared derived refuses.
#[test]
fn a_derived_path_both_sides_changed_cleanly_does_not_count_as_overlap() {
    let f = Fixture::new();
    seed(&f, &[("census.txt", FIVE_LINES)]);
    f.topic("topic", &[("census.txt", "mine\nl2\nl3\nl4\nl5\n")]);
    f.move_remote("census.txt", "l1\nl2\nl3\nl4\ntheirs\n");
    let refusal = f.land(&branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-base-overlap", "{refusal}");
    let derived = LandCommand {
        derived: vec!["census.txt".into()],
        ..branch("topic")
    };
    let out = f.land(&derived).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        git(&f.remote, &["show", "trunk:census.txt"]),
        "mine\nl2\nl3\nl4\ntheirs"
    );
}

// Why no existing test proves it: a derived path the branch writes passes the footprint, which still refuses any
// other path outside it.
#[test]
fn a_derived_path_outside_the_footprint_lands() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n"), ("census.txt", "regen\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["a".into()]);
    let refusal = f.land(&cmd).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert!(refusal.detail.contains("census.txt"), "{refusal}");
    cmd.derived = vec!["census.txt".into()];
    let out = f.land(&cmd).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.remote, &["show", "trunk:census.txt"]), "regen");
}

/// Owns AC3: the transaction reads no plan or item file, so a trunk holding an invalid plan and an item with an
/// unknown status takes a branch land and a paths land of other files, and a paths land of a plan file whose
/// footprint changed.
#[test]
fn a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status() {
    let f = Fixture::new();
    seed(
        &f,
        &[
            (
                "plans/260101-0000-broken/plan.md",
                "---\ncontract: plan-v1\nstatus: [not, a, status\nfootprint: 7\n---\n",
            ),
            (
                "plans/backlog/p-aaaaaaaaaa-first.md",
                "---\nid: p-aaaaaaaaaa\nstatus: somewhere-else\n---\n",
            ),
        ],
    );
    f.topic(
        "topic",
        &[
            ("a", "incoming\n"),
            ("plans/260101-0000-broken/notes.md", "n\n"),
        ],
    );
    let out = f.land(&branch("topic")).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    fs::write(f.main.join("b"), "paths\n").unwrap();
    let out = f.land(&paths(&["b"])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.remote, &["show", "trunk:b"]), "paths");

    // A paths land of a plan file that changes its footprint lands too: the plan-file rules are the head frame's
    // (`fgos_supervision::plan_guard`), never the transaction's.
    seed(&f, &[(PLAN_PATH, &plan_text(&["src/**"]))]);
    fs::write(f.main.join(PLAN_PATH), plan_text(&["docs/**"])).unwrap();
    let out = f.land(&paths(&[PLAN_PATH])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

// Why no existing test proves it: `with_target_slot` and `land_paths_held` are the client door that writes its own
// files under the slot and lands them in one serialised step; the slot stays held across the land and is freed
// only when the client's closure returns.
#[test]
fn a_paths_land_held_under_a_client_s_slot_commits_and_releases_nothing_early() {
    let f = Fixture::new();
    f.move_remote("c", "moved\n");
    let name = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
    let env = &f.env;
    let busy = || env.driver.acquire_merge_slot(&env.repo, &name, 0).is_err();
    let next = || format!("held-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let ports = ports(env, &next, 30_000);
    let out = with_target_slot(&ports, Some("trunk"), 30_000, |held| {
        assert_eq!(held.target(), "trunk");
        assert!(busy(), "the slot is held");
        sync_held(&ports, held).unwrap();
        assert_eq!(f.local_tip(), f.remote_tip(), "synced under the slot");
        fs::write(f.main.join("a"), "client\n").unwrap();
        let out = land_paths_held(&paths(&["a"]), &ports, held).unwrap();
        assert!(busy(), "the land did not free the client's slot");
        let refusal = land_paths_held(&branch("topic"), &ports, held).unwrap_err();
        assert_eq!(refusal.code, "land-request-invalid");
        out
    })
    .unwrap();
    assert!(!busy(), "the slot is freed when the closure returns");
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(out.landed_paths, vec!["a".to_string()]);
    assert_eq!(git(&f.remote, &["show", "trunk:a"]), "client");
    assert_eq!(git(&f.remote, &["show", "trunk:c"]), "moved");
}

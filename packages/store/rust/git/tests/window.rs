//! Window refs on real git: scratch clones of one bare origin.
mod support;

use fgos_store_core::{
    conformance::{self, event},
    error::ErrorCode,
    floor::Floor,
    ledger::LedgerId,
    ports::window::{Listing, WindowPlace},
};
use fgos_store_git::GitWindows;
use std::{
    fs,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use support::{git, seconds, Clone, World};

const LEDGER: &str = "project:alpha";
const REF: &str = "refs/fgos/window/alpha.100.machine-aa";

fn ledger() -> LedgerId {
    LedgerId::parse(LEDGER).unwrap()
}

fn snapshot(step: u64) -> Floor {
    serde_json::from_value(serde_json::json!({
        "ledger": LEDGER, "covers": {}, "hashes": {}, "states": [], "step": step,
    }))
    .unwrap()
}

fn windows(clone: &Clone) -> GitWindows {
    let (driver, repo) = clone.open_repo();
    GitWindows::open(driver, repo, &clone.machine, "origin", seconds).unwrap()
}

fn refs(at: &std::path::Path, prefix: &str) -> Vec<String> {
    git(at, &["for-each-ref", "--format=%(refname)", prefix])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// No ref of the clone keeps what a deleted window ref held, and no journal record names a window ref.
fn nothing_left(clone: &Clone) {
    for prefix in [
        "refs/fgos/window/",
        "refs/fgos/remotes/origin/window/",
        "refs/fgos/git-operations/",
    ] {
        assert_eq!(refs(&clone.root, prefix), Vec::<String>::new(), "{prefix}");
    }
    assert_eq!(records(clone), Vec::<String>::new());
}

fn records(clone: &Clone) -> Vec<String> {
    let (_, repo) = clone.open_repo();
    fgos_git::wal::Wal::open(&repo)
        .unwrap()
        .retained(1_000)
        .unwrap()
        .into_iter()
        .filter(|chain| {
            chain
                .intent()
                .resource_set
                .iter()
                .any(|name| name.contains("/window/"))
        })
        .map(|chain| chain.last().operation_id.clone())
        .collect()
}

fn publishes_and_reads_back(world: &World) {
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let mut place = windows(&one);
    let first = event('a', LEDGER, 7, &[], "first");
    assert!(place
        .append(&ledger(), 100, None, std::slice::from_ref(&first))
        .is_err());
    let started = place
        .append(
            &ledger(),
            100,
            Some(&snapshot(1_000)),
            std::slice::from_ref(&first),
        )
        .unwrap();
    let second = event('a', LEDGER, 8, &[], "second");
    let appended = place
        .append(&ledger(), 100, None, std::slice::from_ref(&second))
        .unwrap();
    assert_ne!(started.tip, appended.tip);

    let mut peer = windows(&two);
    let listing = peer.refresh(&ledger()).unwrap();
    assert_eq!(listing.refs, vec![appended.clone()]);
    let content = peer.read(&appended).unwrap();
    assert_eq!(content.snapshots, vec![snapshot(1_000)]);
    assert_eq!(content.events, vec![first, second]);
    let commits = git(&world.remote, &["rev-list", "--reverse", "--parents", REF]);
    let root = commits.lines().next().unwrap().to_owned();
    assert!(!root.contains(' '), "{root}");
    assert_eq!(
        git(&world.remote, &["ls-tree", "--name-only", &root]),
        "snapshot.json"
    );
    // The ledger's refs are no part of the shared event refs.
    assert_eq!(world.far_refs(), Vec::<String>::new());
    assert_eq!(refs(&one.root, "refs/fgos/events/"), Vec::<String>::new());
    assert_eq!(records(&one), Vec::<String>::new());
    assert_eq!(records(&two), Vec::<String>::new());
}

#[test]
fn the_git_windows_pass_the_window_place_suite() {
    let world = World::new();
    let away = world.root.join("away.git");
    let mut names = ["a", "b"].into_iter().zip(['a', 'b']);
    let mut open = |machine: &str| {
        let (name, id) = names.next().unwrap();
        Box::new(windows(&world.clone(name, machine, id))) as Box<dyn WindowPlace>
    };
    conformance::window_place(&mut open, &|down| {
        let (from, to) = if down {
            (&world.remote, &away)
        } else {
            (&away, &world.remote)
        };
        fs::rename(from, to).unwrap();
    });
}

#[test]
fn a_ref_starts_with_a_snapshot_and_another_clone_reads_it_back() {
    publishes_and_reads_back(&World::new());
}

#[test]
fn a_repository_with_long_object_ids_works_the_same() {
    let world = World::new();
    fs::remove_dir_all(&world.remote).unwrap();
    let remote = world.remote.to_str().unwrap();
    git(
        &world.root,
        &["init", "--bare", "-q", "--object-format=sha256", remote],
    );
    publishes_and_reads_back(&world);
}

#[test]
fn a_deleted_ref_leaves_origin_every_mirror_and_the_local_ref_of_its_writer() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let three = world.clone("c", "machine-cc", 'c');
    let mut writer = windows(&one);
    writer
        .append(&ledger(), 100, Some(&snapshot(1)), &[])
        .unwrap();
    let mut first = windows(&two);
    let mut second = windows(&three);
    let seen = first.refresh(&ledger()).unwrap().refs.remove(0);
    second.refresh(&ledger()).unwrap();

    assert!(first.delete(&seen).unwrap());
    // The other deleter finds it gone.
    assert!(second.delete(&seen).unwrap());
    assert_eq!(
        refs(&world.remote, "refs/fgos/window/"),
        Vec::<String>::new()
    );
    nothing_left(&two);
    nothing_left(&three);
    // The writer learns of it at its next look.
    assert_eq!(writer.refresh(&ledger()).unwrap(), Listing::default());
    nothing_left(&one);
}

#[test]
fn a_deletion_leaves_a_ref_that_moved_after_it_was_read() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let mut writer = windows(&one);
    writer
        .append(&ledger(), 100, Some(&snapshot(1)), &[])
        .unwrap();
    let mut deleter = windows(&two);
    let seen = deleter.refresh(&ledger()).unwrap().refs.remove(0);
    let moved = writer
        .append(&ledger(), 100, Some(&snapshot(2)), &[])
        .unwrap();

    assert!(!deleter.delete(&seen).unwrap());
    assert_eq!(git(&world.remote, &["rev-parse", REF]), moved.tip);
    assert_eq!(
        deleter.refresh(&ledger()).unwrap().refs,
        vec![moved.clone()]
    );
    assert_eq!(deleter.read(&moved).unwrap().snapshots.len(), 2);
}

#[test]
fn a_new_period_leaves_no_local_ref_of_the_old_one() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let mut writer = windows(&one);
    writer
        .append(&ledger(), 100, Some(&snapshot(1)), &[])
        .unwrap();
    // A push the origin refuses leaves an unpublished local ref.
    let release = world.refuse_updates(REF);
    let lost = event('a', LEDGER, 1, &[], "lost");
    assert!(writer
        .append(&ledger(), 100, None, std::slice::from_ref(&lost))
        .is_err());
    release();
    writer
        .append(
            &ledger(),
            200,
            Some(&snapshot(2)),
            std::slice::from_ref(&lost),
        )
        .unwrap();
    assert_eq!(
        refs(&one.root, "refs/fgos/window/"),
        ["refs/fgos/window/alpha.200.machine-aa"]
    );
    let old = writer.mirrored(&ledger()).unwrap().refs.remove(0);
    assert_eq!(writer.read(&old).unwrap().events, Vec::new());
}

#[test]
fn a_foreign_or_unreadable_ref_is_named_and_left() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let tree = git(&one.root, &["mktree"]);
    let commit = git(
        &one.root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit-tree",
            "-m",
            "x",
            &tree,
        ],
    );
    for name in ["odd", "alpha.100.machine-zz"] {
        let spec = format!("{commit}:refs/fgos/window/{name}");
        git(&one.root, &["push", "-q", "origin", &spec]);
    }
    let mut place = windows(&one);
    let listing = place.refresh(&ledger()).unwrap();
    assert_eq!(listing.refused.len(), 1);
    assert_eq!(listing.refused[0].reference, "refs/fgos/window/odd");
    let error = place.read(&listing.refs[0]).unwrap_err();
    assert_eq!(error.code, ErrorCode::StoreGap, "{error}");
    assert_eq!(refs(&world.remote, "refs/fgos/window/").len(), 2);
}

const KILLED: &str = "FGOS_TEST_WINDOW_KILLED";

/// The process that is killed while it pushes.
#[test]
fn killed_writer_process() {
    let Some(root) = std::env::var_os(KILLED) else {
        return;
    };
    // The parent made the clone; only its repository is opened here.
    fgos_holder_lock::HelperExe::set_process_default(
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .with_file_name("examples")
            .join("store-git-borrow-helper"),
    );
    let root = std::path::PathBuf::from(root);
    let driver = fgos_git::GitDriver::new(root.parent().unwrap()).unwrap();
    let fgos_git::ResolveRepo::Repository(repo) = driver.resolve_repo(&root, &root).unwrap() else {
        panic!("a clone is a repository")
    };
    let mut place = GitWindows::open(driver, repo, "machine-aa", "origin", seconds).unwrap();
    let _ = place.append(&ledger(), 100, Some(&snapshot(2)), &[]);
}

/// `pid` and the processes below it.
#[cfg(target_os = "linux")]
fn tree_of(pid: u32) -> Vec<u32> {
    let parents: Vec<(u32, u32)> = fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entry| {
            let id: u32 = entry.ok()?.file_name().to_str()?.parse().ok()?;
            let stat = fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
            let parent = stat.rsplit_once(')')?.1.split_whitespace().nth(1)?;
            Some((id, parent.parse().ok()?))
        })
        .collect();
    let mut found = vec![pid];
    let mut at = 0;
    while at < found.len() {
        let of = found[at];
        found.extend(parents.iter().filter(|p| p.1 == of).map(|p| p.0));
        at += 1;
    }
    found
}

#[cfg(target_os = "linux")]
#[test]
fn a_push_of_a_killed_process_is_made_good_by_the_next_append() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let mut place = windows(&one);
    place
        .append(&ledger(), 100, Some(&snapshot(1)), &[])
        .unwrap();
    // The origin waits for a ref lock held here, so the push is still under way when its processes are killed.
    git(&world.remote, &["config", "core.filesRefLockTimeout", "-1"]);
    let held = world.remote.join(format!("{REF}.lock"));
    fs::write(&held, "").unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["killed_writer_process", "--exact", "--test-threads=1"])
        .envs([(KILLED, &one.root)])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let started = Instant::now();
    let pushing = || {
        tree_of(child.id()).into_iter().any(|id| {
            fs::read(format!("/proc/{id}/cmdline"))
                .is_ok_and(|c| String::from_utf8_lossy(&c).contains("receive-pack"))
        })
    };
    while !pushing() {
        assert!(started.elapsed() < Duration::from_secs(60), "no push began");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(300));
    let all: Vec<String> = tree_of(child.id()).iter().map(u32::to_string).collect();
    let killed = Command::new("kill").arg("-9").args(&all).status().unwrap();
    assert!(killed.success());
    child.wait().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    fs::remove_file(held).unwrap();
    assert!(!records(&one).is_empty());

    let appended = place
        .append(&ledger(), 100, Some(&snapshot(3)), &[])
        .unwrap();
    assert_eq!(git(&world.remote, &["rev-parse", REF]), appended.tip);
    assert_eq!(
        place.read(&appended).unwrap().snapshots,
        vec![snapshot(1), snapshot(3)]
    );
    assert_eq!(records(&one), Vec::<String>::new());
    assert_eq!(
        refs(&one.root, "refs/fgos/git-operations/"),
        Vec::<String>::new()
    );
}

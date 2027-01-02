//! The verbs on a window ledger: rebuild, status, export and the way back, on scratch clones of one bare origin. The
//! refs are filled by the core's pass itself.
#![cfg(unix)]
mod common;

use common::host::{activate, answer};
use common::*;
use fgos_git::{GitDriver, ResolveRepo};
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::MergeRule,
    ledger::LedgerId,
    memory::{MemoryLock, SeededRandom},
    ports::{clock::Clock, ledger::Ledger},
    state::{FoldRule, Row, Rows},
    store::{Ports, Store},
};
use fgos_store_git::GitWindows;
use fgos_store_open::{rebuild, revert_conversion, Layout, OpenStore, Record, Setup, SyncRequest};
use fgos_store_sqlite::SqliteStorage;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const WINDOWED: &str = "project:alpha";
const EARLY: &str = "2026-01-01T00:00:00.000Z";
const LATER: &str = "2026-01-20T00:00:00.000Z";
const HOST_DIR: &str = "FGOS_TEST_WINDOW_WAY_BACK";

struct Tags(LedgerId);
impl FoldRule for Tags {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        "tags"
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        rows.put(Row {
            key: event.payload["key"].as_str().unwrap_or_default().to_owned(),
            value: true.into(),
            fields: BTreeMap::new(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}
impl MergeRule for Tags {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
}

/// [`setup`], and [`WINDOWED`] declared with `durable`.
fn with_alpha(dir: &Path, durable: &str) -> Setup {
    let mut given = setup(dir);
    given
        .declarations
        .add_document(&format!(
            r#"{{"v":1,"types":[],"ledgers":[{{"ledger":"{WINDOWED}",{durable}"state":"mergeable","folds":[{{"name":"tags","ruleVersion":1}}]}}]}}"#
        ))
        .unwrap();
    given
        .rules
        .push(Box::new(Tags(LedgerId::parse(WINDOWED).unwrap())));
    given
}

fn windowed(dir: &Path) -> Setup {
    with_alpha(dir, r#""durable":"git-window","keep":2,"period":1,"#)
}

fn open_with(dir: &Path, given: Setup) -> OpenStore {
    fgos_store_open::open_for_writing(dir, given, writer())
        .unwrap()
        .unwrap()
}

fn open_windowed(dir: &Path) -> OpenStore {
    open_with(dir, windowed(dir))
}

/// A clone whose database exists: it has one event of the forever ledger.
fn clone_with_store(world: &World, name: &str, machine: &str) -> PathBuf {
    let dir = world.clone(name, machine);
    append(&mut open_windowed(&dir), &format!("forever-{name}"));
    dir
}

fn layout(dir: &Path) -> Layout {
    let common = git(dir, &["rev-parse", "--git-common-dir"]);
    Layout::new(&dir.join(common)).unwrap()
}

struct At(&'static str);
impl Clock for At {
    fn day(&self) -> u64 {
        fgos_identity::text::iso_utc_secs(self.0).unwrap() / 86_400
    }
    fn timestamp(&self) -> String {
        self.0.into()
    }
    fn millis(&self) -> u64 {
        0
    }
}

/// The clone's database as the core sees it, with a clock that says `now`.
fn core_store(dir: &Path, now: &'static str) -> Store {
    let lock = MemoryLock::default();
    let local = SqliteStorage::open(&layout(dir).database(), &lock, Vec::new()).unwrap();
    let ports = Ports {
        local: Box::new(local),
        lock: Box::new(lock),
        clock: Box::new(At(now)),
        random: Box::new(SeededRandom::new(7)),
    };
    let given = windowed(dir);
    Store::open_for_writing(
        ports,
        given.declarations,
        given.rules,
        "test",
        writer().masker,
    )
    .unwrap()
}

fn alpha() -> LedgerId {
    LedgerId::parse(WINDOWED).unwrap()
}

fn note(store: &mut Store, key: &str) {
    store
        .ledger(&alpha())
        .unwrap()
        .append(&[input(key)])
        .unwrap();
}

fn pass(store: &mut Store, dir: &Path, machine: &str, publish: bool) -> Result<(), Error> {
    let driver = GitDriver::new(&state_of(dir)).unwrap();
    let ResolveRepo::Repository(repo) = driver.resolve_repo(dir, dir).unwrap() else {
        panic!("a clone is a repository")
    };
    let date = fgos_identity::text::iso_utc_secs;
    let mut place = GitWindows::open(driver, repo, machine, "origin", date).unwrap();
    store.window_pass(&alpha(), &mut place, publish).map(|_| ())
}

fn tags_of(dir: &Path) -> Vec<String> {
    let mut store = open_windowed(dir);
    let rows = store.ledger(WINDOWED).unwrap().state("tags").unwrap().rows;
    let mut keys: Vec<String> = rows.into_iter().map(|row| row.key).collect();
    keys.sort();
    keys
}

#[test]
fn a_rebuild_reads_the_window_refs_and_what_was_never_pushed() {
    let world = World::new();
    let dir = clone_with_store(&world, "a", "machine-a");
    let mut store = core_store(&dir, EARLY);
    note(&mut store, "pushed");
    pass(&mut store, &dir, "machine-a", true).unwrap();
    let reference = git(
        &world.remote,
        &["for-each-ref", "--format=%(refname)", "refs/fgos/window/"],
    );
    // Origin refuses to move the ref: the event stays on this clone's local ref.
    let held = world.remote.join(format!("{reference}.lock"));
    fs::write(&held, "").unwrap();
    note(&mut store, "unpushed");
    assert!(pass(&mut store, &dir, "machine-a", true).is_err());
    fs::remove_file(held).unwrap();
    drop(store);
    let before = tags_of(&dir);
    for suffix in ["", "-wal", "-shm"] {
        let mut path = layout(&dir).database().into_os_string();
        path.push(suffix);
        let _ = fs::remove_file(path);
    }

    let rebuilt = rebuild(&dir, windowed(&dir), writer()).unwrap().unwrap();

    assert_eq!(rebuilt.warnings, Vec::<String>::new());
    assert_eq!(tags_of(&dir), before);
    assert_eq!(before, ["pushed", "unpushed"]);
    let waiting = open_windowed(&dir).store().window_unpublished(&alpha());
    assert_eq!(
        waiting.unwrap().len(),
        1,
        "what only this clone holds still waits"
    );
}

#[test]
fn status_names_each_ref_what_waits_and_what_cannot_be_deleted() {
    let world = World::new();
    let dir = clone_with_store(&world, "a", "machine-a");
    // A ref under the window names that does not start with a snapshot.
    let tree = git(&dir, &["mktree"]);
    let mut args = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
    args.extend(["commit-tree", "-m", "x", &tree]);
    let commit = git(&dir, &args);
    let odd = "refs/fgos/window/alpha.9.machine-zz";
    git(&dir, &["push", "-q", "origin", &format!("{commit}:{odd}")]);
    let mut store = core_store(&dir, EARLY);
    note(&mut store, "published");
    pass(&mut store, &dir, "machine-a", true).unwrap();
    note(&mut store, "waiting");
    drop(store);

    let status = open_windowed(&dir).status("origin").unwrap();

    let row = &status["windows"][0];
    assert_eq!(row["ledger"], WINDOWED);
    assert_eq!((&row["days"], &row["period"]), (&2.into(), &1.into()));
    assert_eq!(row["unpublished"], 1);
    assert!(row["refused"].is_null(), "{row}");
    let refs = row["refs"].as_array().unwrap();
    assert!(refs
        .iter()
        .any(|r| r["machine"] == "machine-a" && r["pastWindow"] == true));
    assert_eq!(row["blocked"][0]["ref"], odd, "{row}");
}

#[test]
fn status_and_sync_refuse_by_name_a_ledger_that_has_history_on_the_shared_ref() {
    let world = World::new();
    let dir = clone_with_store(&world, "a", "machine-a");
    let other = world.clone("b", "machine-b");
    let mut there = open_with(&other, with_alpha(&other, ""));
    there
        .ledger(WINDOWED)
        .unwrap()
        .append(&[input("old")])
        .unwrap();
    push(&there);
    open_windowed(&dir).pull().unwrap();

    let status = open_windowed(&dir).status("origin").unwrap();

    let refused = status["windows"][0]["refused"].as_str().unwrap();
    assert!(refused.starts_with(WINDOWED), "{refused}");

    // A sync says the same and its pass never starts: nothing of the ledger reaches a window ref.
    let mut store = open_windowed(&dir);
    store
        .ledger(WINDOWED)
        .unwrap()
        .append(&[input("new")])
        .unwrap();
    let request = SyncRequest {
        remote: "origin",
        no_push: false,
        opportunistic: false,
    };
    let warnings = store.sync(request).unwrap().warnings;
    assert!(warnings.iter().any(|w| w == refused), "{warnings:?}");
    assert_eq!(
        git(&world.remote, &["for-each-ref", "refs/fgos/window"]),
        ""
    );
}

#[test]
fn an_export_names_the_ledgers_whose_older_events_are_gone() {
    let world = World::new();
    let dir = clone_with_store(&world, "a", "machine-a");
    let mut store = core_store(&dir, EARLY);
    note(&mut store, "gone");
    pass(&mut store, &dir, "machine-a", true).unwrap();
    drop(store);
    // Days later the first ref is replaced by a snapshot.
    pass(&mut core_store(&dir, LATER), &dir, "machine-a", true).unwrap();
    let other = clone_with_store(&world, "b", "machine-b");
    pass(&mut core_store(&other, LATER), &other, "machine-b", false).unwrap();
    let out = world.root.join("out");

    let answered = open_windowed(&other)
        .export(Some(&[alpha()]), None, &out)
        .unwrap();

    assert_eq!(
        answered["eventsGoneBelowFloor"],
        serde_json::json!([WINDOWED])
    );
    assert_eq!(fs::read(out.join("events.jsonl")).unwrap(), b"");
}

/// The body of the activated host; does nothing in the ordinary test process.
#[test]
fn window_host_process() {
    let Some(dir) = std::env::var_os(HOST_DIR) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let reverted = revert_conversion(&dir, windowed(&dir), &[], &mut |_| {});
    println!("\nANSWER {reverted:?}");
}

#[test]
fn the_way_back_leaves_a_window_ledger_behind_and_says_so() {
    let world = World::new();
    let dir = clone_with_store(&world, "a", "machine-a");
    let mut store = core_store(&dir, EARLY);
    note(&mut store, "published");
    pass(&mut store, &dir, "machine-a", true).unwrap();
    note(&mut store, "never-published");
    drop(store);

    let state = state_of(&dir);
    let helper = borrow_helper();
    let output = Command::new(activate(&dir))
        .args([
            "window_host_process",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .envs([
            (HOST_DIR, dir.as_path()),
            ("FGOS_STATE_HOME", state.as_path()),
            (BORROW_HELPER, helper.as_path()),
        ])
        .output()
        .unwrap();

    let answered = answer(&output);
    assert!(answered.starts_with("Ok("), "{answered}");
    assert!(
        answered.contains("windows_left: [") && answered.contains(WINDOWED),
        "{answered}"
    );
    assert_eq!(Record::read(&layout(&dir)).unwrap().unwrap().v, 1);
    let root = layout(&dir).root;
    assert!(root.join(older::ledger_dir_name(LEDGER)).is_dir());
    assert!(!root.join(older::ledger_dir_name(WINDOWED)).exists());
}

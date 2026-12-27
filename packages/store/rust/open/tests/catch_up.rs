//! Retention between clones: floors placed at different points, a clone that was away longer than the retention,
//! one whose database is gone, and a run killed while it prunes.
#![cfg(unix)]
mod common;

use common::*;
use fgos_holder_lock::port::{acquire, Acquire, Handle, Mode, Resource, Wait};
use fgos_message_bus::outbox::Outbox;
use fgos_store_open::{open_for_writing, rebuild, Arrived, Layout, OpenStore};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::Duration,
};

/// 2027-01-15, a clock of the test's own.
const START: u64 = 1_800_000_000;
const DAY: u64 = 24 * 60 * 60;
/// Set in the child that is killed while it prunes: the clone to run retention on.
const PRUNE: &str = "FGOS_TEST_PRUNE";
const MACHINES: [&str; 3] = ["machine-a", "machine-b", "machine-c"];

struct Mesh {
    _world: World,
    dirs: [PathBuf; 3],
    bus: PathBuf,
    _accepting: Handle,
}

impl Mesh {
    fn new() -> Self {
        let world = World::new();
        let dirs = [("a", MACHINES[0]), ("b", MACHINES[1]), ("c", MACHINES[2])]
            .map(|(name, machine)| world.clone(name, machine));
        let bus = world.root.join("message-bus-open.lock");
        let resource = Resource::new("message-bus-open", &bus);
        let Acquire::Acquired(accepting) = acquire(&resource, Mode::Ex, Wait::Try, 0) else {
            panic!("the lock is free")
        };
        Self {
            _world: world,
            dirs,
            bus,
            _accepting: accepting,
        }
    }

    fn open(&self, at: usize) -> OpenStore {
        let mut given = kept_setup(&self.dirs[at]);
        given.link = Some(self.bus.clone());
        open_for_writing(&self.dirs[at], given, writer())
            .unwrap()
            .unwrap()
    }

    /// Carries what the outboxes hold between the clones `up` until nothing moves; what is for another is lost.
    fn carry(&self, up: &[usize], now_sec: u64) {
        for _ in 0..200 {
            let mut moved = false;
            for &from in up {
                let outbox = Outbox::of_checkout(&self.dirs[from]);
                for entry in outbox.list() {
                    let Some(item) = outbox.take(&entry) else {
                        continue;
                    };
                    moved = true;
                    let Some(to) = up
                        .iter()
                        .find(|&&at| item.to.as_deref() == Some(MACHINES[at]))
                    else {
                        continue;
                    };
                    let arrived = [Arrived {
                        from: MACHINES[from].to_owned(),
                        clone: item.clone.clone(),
                        body: item.body.clone(),
                    }];
                    self.open(*to).deliver(&arrived, now_sec * 1000).unwrap();
                }
            }
            if !moved {
                return;
            }
        }
        panic!("the clones keep sending");
    }

    /// Every link between the clones `up` compares numbers, twice, so that what the first round brings is compared.
    fn meet(&self, up: &[usize], now_sec: u64) {
        for _ in 0..2 {
            for &at in up {
                for &peer in up.iter().filter(|&&peer| peer != at) {
                    let clone = self.open(peer).clone_id().unwrap();
                    let link = [Arrived {
                        from: MACHINES[peer].into(),
                        clone,
                        body: serde_json::json!({"kind": "link", "up": true}),
                    }];
                    self.open(at).deliver(&link, now_sec * 1000).unwrap();
                    self.carry(up, now_sec);
                }
            }
        }
    }
}

fn database(dir: &Path) -> PathBuf {
    Layout::new(&dir.join(".git")).unwrap().database()
}

fn pruner(dir: &Path) -> OpenStore {
    open_for_writing(dir, kept_setup(dir), writer())
        .unwrap()
        .unwrap()
}

#[test]
fn clones_with_floors_at_different_points_a_long_absent_one_and_a_lost_database_hold_one_state() {
    let mesh = Mesh::new();
    keep(&mut mesh.open(0), "a-old", START);
    keep(&mut mesh.open(1), "b-old", START);
    mesh.meet(&[0, 1, 2], START);
    // C is away from here on and writes on its own.
    keep(&mut mesh.open(2), "c-away", START + DAY);
    keep(&mut mesh.open(0), "a-mid", START + 20 * DAY);
    mesh.meet(&[0, 1], START + 20 * DAY);
    keep(&mut mesh.open(1), "b-new", START + 39 * DAY);

    // A's run covers less than B's.
    mesh.open(0).retain_at(START + 10 * DAY).unwrap();
    mesh.open(1).retain_at(START + 40 * DAY).unwrap();
    assert_eq!(kept_events(&mut mesh.open(1)), 1, "b-new is young");
    assert!(kept_events(&mut mesh.open(0)) > 0);
    assert_eq!(tags(&mut mesh.open(0)), ["a-mid", "a-old", "b-old"]);
    // Its own floor leaves no hole: a clone that pruned writes on, and reads what it wrote.
    keep(&mut mesh.open(1), "b-pruned", START + 40 * DAY);
    assert!(tags(&mut mesh.open(1)).contains(&"b-pruned".to_owned()));

    let all = ["a-mid", "a-old", "b-new", "b-old", "b-pruned", "c-away"];
    mesh.meet(&[0, 1, 2], START + 40 * DAY);
    for at in 0..3 {
        assert_eq!(tags(&mut mesh.open(at)), all, "clone {at}");
    }

    // A database that is gone is made again; a floor and what follows bring the state back.
    for suffix in ["", "-wal", "-shm"] {
        let mut file = database(&mesh.dirs[2]).into_os_string();
        file.push(suffix);
        let _ = fs::remove_file(PathBuf::from(file));
    }
    rebuild(&mesh.dirs[2], kept_setup(&mesh.dirs[2]), writer()).unwrap();
    mesh.meet(&[0, 1, 2], START + 40 * DAY);
    assert_eq!(tags(&mut mesh.open(2)), all);
}

/// Does nothing unless started by the test below, which kills it.
#[test]
fn the_child_that_prunes() {
    if let Ok(dir) = std::env::var(PRUNE) {
        pruner(Path::new(&dir)).retain_at(START + 10 * DAY).unwrap();
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    }
}

/// A statement that never ends: the run stops inside the transaction, at the row the trigger fires on.
const HANG: &str = "SELECT count(*) FROM \
    (WITH RECURSIVE c(x) AS (VALUES (1) UNION ALL SELECT x + 1 FROM c) SELECT x FROM c);";

/// Where a run is stopped: what fires there, or `None` for after its commit.
const KILL_POINTS: [(&str, Option<&str>); 5] = [
    ("before the first removal", Some("BEFORE DELETE ON events")),
    (
        "half way through the removals",
        Some("AFTER DELETE ON events WHEN (SELECT count(*) FROM events) = 101"),
    ),
    (
        "before the floor is written",
        Some("BEFORE INSERT ON floors"),
    ),
    ("before the commit", Some("AFTER INSERT ON floors")),
    ("after the commit", None),
];

/// Whether another process holds the database for writing.
fn being_written(db: &fgos_store_sqlite::rusqlite::Connection) -> bool {
    match db.execute_batch("BEGIN IMMEDIATE") {
        Ok(()) => {
            db.execute_batch("ROLLBACK").unwrap();
            false
        }
        Err(_) => true,
    }
}

/// Waits until the child stands at the kill point: inside its transaction for a second on end, or past the commit.
fn wait_for(db: &fgos_store_sqlite::rusqlite::Connection, inside: bool) {
    let mut held = 0;
    for _ in 0..6_000 {
        thread::sleep(Duration::from_millis(10));
        if inside {
            held = if being_written(db) { held + 1 } else { 0 };
            if held == 100 {
                return;
            }
        } else {
            let floors = db.query_row("SELECT count(*) FROM floors", [], |r| r.get::<_, i64>(0));
            if floors.is_ok_and(|n| n > 0) {
                return;
            }
        }
    }
    panic!("the child never reached the kill point");
}

#[test]
fn a_run_killed_while_it_prunes_loses_nothing() {
    for (point, fires) in KILL_POINTS {
        let world = World::new();
        let dir = world.clone("a", "machine-a");
        let mut store = pruner(&dir);
        for i in 0..200 {
            keep(&mut store, &format!("old-{i:03}"), START);
        }
        keep(&mut store, "young", START + 9 * DAY);
        let expected = tags(&mut store);
        drop(store);
        let db = fgos_store_sqlite::rusqlite::Connection::open(database(&dir)).unwrap();
        db.busy_timeout(Duration::ZERO).unwrap();
        if let Some(fires) = fires {
            db.execute_batch(&format!(
                "CREATE TRIGGER stop_here {fires} BEGIN {HANG} END"
            ))
            .unwrap();
        }
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["the_child_that_prunes", "--exact"])
            .envs([(PRUNE, &dir)])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        wait_for(&db, fires.is_some());
        child.kill().unwrap();
        child.wait().unwrap();
        db.execute_batch("DROP TRIGGER IF EXISTS stop_here")
            .unwrap();
        drop(db);
        let mut store = pruner(&dir);
        assert_eq!(tags(&mut store), expected, "killed {point}");
        let left = if fires.is_some() { 201 } else { 1 };
        assert_eq!(kept_events(&mut store), left, "killed {point}");
        store.retain_at(START + 10 * DAY).unwrap();
        assert_eq!((tags(&mut store), kept_events(&mut store)), (expected, 1));
    }
}

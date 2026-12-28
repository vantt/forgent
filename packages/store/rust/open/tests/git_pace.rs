//! The pace of pushes of a paced clone, on a driven clock: the clock of every event, message and sync is given.
#![cfg(unix)]
mod common;

use common::*;
use fgos_holder_lock::port::{acquire, Acquire, Handle, Mode, Resource, Wait};
use fgos_message_bus::outbox::Outbox;
use fgos_store_core::{
    ledger::LedgerId,
    pace::Pace,
    ports::ledger::{EventInput, Ledger},
};
use fgos_store_open::{open_for_writing, Arrived, OpenStore, Paced, SyncRequest};
use std::{
    fs,
    path::{Path, PathBuf},
};

const PACE: Paced = Paced {
    pace: Pace {
        copied_sec: 1800,
        alone_sec: 120,
        apart_sec: 300,
    },
    down_after_sec: 120,
};
/// 2027-01-15, a clock of the test's own.
const START: u64 = 1_800_000_000;
const BACKGROUND: SyncRequest<'static> = SyncRequest {
    remote: "origin",
    no_push: false,
    opportunistic: true,
};
const ASKED: SyncRequest<'static> = SyncRequest {
    remote: "origin",
    no_push: false,
    opportunistic: false,
};
/// A ledger with no durable place.
const PRIVATE: &str = "project:private";

struct Pair {
    world: World,
    a: PathBuf,
    b: PathBuf,
    bus: PathBuf,
    _accepting: Handle,
}

impl Pair {
    fn new() -> Self {
        let world = World::new();
        let a = world.clone("a", "machine-a");
        let b = world.clone("b", "machine-b");
        let bus = world.root.join("message-bus-open.lock");
        let resource = Resource::new("message-bus-open", &bus);
        let Acquire::Acquired(accepting) = acquire(&resource, Mode::Ex, Wait::Try, 0) else {
            panic!("the lock is free")
        };
        Self {
            world,
            a,
            b,
            bus,
            _accepting: accepting,
        }
    }

    fn open(&self, dir: &Path) -> OpenStore {
        let mut given = setup(dir);
        given
            .declarations
            .add_document(
                r#"{"v":1,"types":[],"ledgers":[{"ledger":"project:private","durable":"none"}]}"#,
            )
            .unwrap();
        given.link = Some(self.bus.clone());
        open_for_writing(dir, given, writer()).unwrap().unwrap()
    }

    /// Carries what the two outboxes hold until both are empty.
    fn carry(&self, a: &mut OpenStore, b: &mut OpenStore, now_sec: u64) {
        loop {
            let mut moved = false;
            for (from, machine) in [(&self.a, "machine-a"), (&self.b, "machine-b")] {
                let outbox = Outbox::of_checkout(from);
                for entry in outbox.list() {
                    let Some(item) = outbox.take(&entry) else {
                        continue;
                    };
                    moved = true;
                    let arrived = [Arrived {
                        from: machine.to_owned(),
                        clone: item.clone.clone(),
                        body: item.body.clone(),
                    }];
                    let to = if machine == "machine-a" {
                        &mut *b
                    } else {
                        &mut *a
                    };
                    to.deliver(&arrived, now_sec * 1000).unwrap();
                }
            }
            if !moved {
                return;
            }
        }
    }

    /// The link of the two is up: each compares numbers with the other.
    fn pulse(&self, a: &mut OpenStore, b: &mut OpenStore, now_sec: u64) {
        let up = [Arrived {
            from: "machine-b".into(),
            clone: b.clone_id().unwrap(),
            body: serde_json::json!({"kind": "link", "up": true}),
        }];
        a.deliver(&up, now_sec * 1000).unwrap();
        self.carry(a, b, now_sec);
    }

    fn commits_at_origin(&self) -> u64 {
        let found = git(
            &self.world.remote,
            &["for-each-ref", "refs/fgos/events/machine-a"],
        );
        if found.is_empty() {
            return 0;
        }
        git(
            &self.world.remote,
            &["rev-list", "--count", "refs/fgos/events/machine-a"],
        )
        .parse()
        .unwrap()
    }
}

fn write_at(store: &mut OpenStore, ledger: &str, key: &str, now_sec: u64) {
    store
        .ledger(ledger)
        .unwrap()
        .append(&[EventInput {
            event_type: "sample.noted".into(),
            schema_version: 1,
            payload: serde_json::json!({"key": key}),
            ts: fgos_identity::text::iso_utc(now_sec, 0),
        }])
        .unwrap();
}

#[test]
fn a_day_of_writes_with_a_healthy_link_pushes_at_most_48_times_one_commit_each() {
    let pair = Pair::new();
    let mut a = pair.open(&pair.a);
    let mut b = pair.open(&pair.b);
    let (mut pushes, mut commits) = (0, 0);
    for tick in 0..24 * 30 {
        let now = START + tick * 120;
        if tick % 3 == 0 {
            write_at(&mut a, LEDGER, &format!("k{tick}"), now);
            write_at(&mut a, PRIVATE, &format!("p{tick}"), now);
        }
        pair.pulse(&mut a, &mut b, now);
        a.sync_at(BACKGROUND, Some(PACE), now).unwrap();
        let held = pair.commits_at_origin();
        if held != commits {
            assert_eq!(held, commits + 1, "one commit for the one changed ledger");
            (pushes, commits) = (pushes + 1, held);
        }
    }
    assert!((40..=48).contains(&pushes), "{pushes} pushes");
    let seen = git(
        &pair.world.remote,
        &["log", "-p", "--format=%s", "refs/fgos/events/machine-a"],
    );
    assert!(seen.contains("project:sample"));
    assert!(!seen.contains("project:private"), "a ledger without git");
}

#[test]
fn data_on_one_disk_is_pushed_within_two_minutes_and_a_stalled_origin_delays_no_write() {
    let pair = Pair::new();
    let mut a = pair.open(&pair.a);
    // No other machine has answered: the only copy is here.
    write_at(&mut a, LEDGER, "one", START);
    a.sync_at(BACKGROUND, Some(PACE), START).unwrap();
    assert_eq!(pair.commits_at_origin(), 1);
    write_at(&mut a, LEDGER, "two", START + 10);
    a.sync_at(BACKGROUND, Some(PACE), START + 10).unwrap();
    assert_eq!(pair.commits_at_origin(), 1, "not twice in two minutes");
    a.sync_at(BACKGROUND, Some(PACE), START + 120).unwrap();
    assert_eq!(pair.commits_at_origin(), 2);

    let gone = pair.world.root.join("gone.git");
    fs::rename(&pair.world.remote, &gone).unwrap();
    write_at(&mut a, LEDGER, "three", START + 600);
    assert!(a.sync_at(BACKGROUND, Some(PACE), START + 600).is_err());
    write_at(&mut a, LEDGER, "four", START + 601);
    // The failed push had its turn: nothing is tried again inside the spacing.
    assert!(!a.due(&PACE, START + 602, false).unwrap().push);
    assert!(a.due(&PACE, START + 720, false).unwrap().push);
    fs::rename(&gone, &pair.world.remote).unwrap();
    a.sync_at(BACKGROUND, Some(PACE), START + 720).unwrap();
    assert_eq!(a.lifecycle().unwrap().holders[0].durable_place, 4);
}

#[test]
fn the_events_of_an_absent_clone_are_pushed_for_it_once_they_are_overdue() {
    let pair = Pair::new();
    let mut a = pair.open(&pair.a);
    let mut b = pair.open(&pair.b);
    write_at(&mut b, LEDGER, "from-b", START);
    pair.pulse(&mut a, &mut b, START);
    pair.pulse(&mut a, &mut b, START);
    let ledger = LedgerId::parse(LEDGER).unwrap();
    assert_eq!(a.held().unwrap().len(), 1, "{ledger} arrived");
    // B is not heard again. A hour later its events are still not in git.
    a.sync_at(BACKGROUND, Some(PACE), START + 3599).unwrap();
    let there = |dir: &Path| {
        git(dir, &["for-each-ref", "refs/fgos/events/"])
            .lines()
            .count()
    };
    assert_eq!(there(&pair.world.remote), 0);
    a.sync_at(BACKGROUND, Some(PACE), START + 4000).unwrap();
    assert_eq!(there(&pair.world.remote), 1);
}

#[test]
fn a_ledger_taken_off_git_by_the_project_stops_being_pushed_and_continues_when_put_back() {
    let pair = Pair::new();
    let config = pair.a.join(".fgos");
    let off = "store:\n  ledgers:\n    project:sample:\n      durable: none\n      keep: forever\n";
    write_at(&mut pair.open(&pair.a), LEDGER, "one", START);
    pair.open(&pair.a).sync_at(BACKGROUND, None, START).unwrap();
    assert_eq!(pair.commits_at_origin(), 1);
    fs::write(config.join("config.yaml"), off).unwrap();
    let mut store = pair.open(&pair.a);
    write_at(&mut store, LEDGER, "two", START + 10);
    store.sync_at(BACKGROUND, None, START + 10).unwrap();
    assert_eq!(pair.commits_at_origin(), 1);
    fs::remove_file(config.join("config.yaml")).unwrap();
    pair.open(&pair.a)
        .sync_at(BACKGROUND, None, START + 20)
        .unwrap();
    assert_eq!(pair.commits_at_origin(), 2, "continued where it stopped");
}

/// The place takes no event before its causes. Two clones that took each other's unpublished events over the link and
/// wrote after them have to publish both lines in turn, each on its own machine's ref, from one sync of either.
#[test]
fn clones_that_each_wrote_after_the_others_unpublished_events_publish_from_one_sync() {
    let pair = Pair::new();
    let mut a = pair.open(&pair.a);
    let mut b = pair.open(&pair.b);
    write_at(&mut a, LEDGER, "a0", START);
    a.sync_at(ASKED, None, START).unwrap();
    write_at(&mut b, LEDGER, "b0", START + 1);
    b.sync_at(ASKED, None, START + 1).unwrap();
    pair.pulse(&mut a, &mut b, START + 2);
    for (round, key) in ["a1", "b1", "a2", "b2", "a3"].into_iter().enumerate() {
        let now = START + 3 + round as u64;
        let writer = if round % 2 == 0 { &mut a } else { &mut b };
        write_at(writer, LEDGER, key, now);
        pair.pulse(&mut a, &mut b, now);
    }

    assert_eq!(
        a.sync_at(ASKED, None, START + 10).unwrap().warnings,
        [""; 0]
    );
    // The other clone and one that only reads git both take every event in, each after its causes.
    assert_eq!(
        b.sync_at(ASKED, None, START + 11).unwrap().warnings,
        [""; 0]
    );
    // Its line was carried onto its ref by the first clone, so its next push joins two histories of that ref.
    write_at(&mut b, LEDGER, "b3", START + 11);
    assert_eq!(
        b.sync_at(ASKED, None, START + 11).unwrap().warnings,
        [""; 0]
    );
    pair.pulse(&mut a, &mut b, START + 11);
    let c = pair.world.clone("c", "machine-c");
    let mut reader = pair.open(&c);
    write_at(&mut reader, PRIVATE, "c", START + 12);
    assert_eq!(
        reader.sync_at(ASKED, None, START + 12).unwrap().warnings,
        [""; 0]
    );
    assert_eq!(keys(&mut reader), keys(&mut a));
    assert_eq!(keys(&mut reader).len(), 8);
}

#[test]
fn events_carried_for_a_clone_that_never_pushed_go_to_its_own_machines_ref() {
    let pair = Pair::new();
    let mut a = pair.open(&pair.a);
    let mut b = pair.open(&pair.b);
    write_at(&mut a, LEDGER, "a0", START);
    a.sync_at(ASKED, None, START).unwrap();
    pair.pulse(&mut a, &mut b, START + 1);
    for (round, key) in ["b0", "a1", "b1"].into_iter().enumerate() {
        let now = START + 2 + round as u64;
        let writer = if round % 2 == 0 { &mut b } else { &mut a };
        write_at(writer, LEDGER, key, now);
        pair.pulse(&mut a, &mut b, now);
    }

    assert_eq!(
        a.sync_at(ASKED, None, START + 10).unwrap().warnings,
        [""; 0]
    );
    let refs = git(
        &pair.world.remote,
        &["for-each-ref", "--format=%(refname)", "refs/fgos/events/"],
    );
    assert_eq!(
        refs.lines().collect::<Vec<_>>(),
        ["refs/fgos/events/machine-a", "refs/fgos/events/machine-b"]
    );
    assert_eq!(
        b.sync_at(ASKED, None, START + 11).unwrap().warnings,
        [""; 0]
    );
}

/// A clone that wrote after another's unpublished events publishes them with its own: it does not wait for the other
/// to publish, which may be never.
#[test]
fn a_clone_publishes_the_unpublished_causes_of_its_events_without_waiting_for_their_clone() {
    let pair = Pair::new();
    let mut a = pair.open(&pair.a);
    let mut b = pair.open(&pair.b);
    write_at(&mut a, LEDGER, "a0", START);
    a.sync_at(ASKED, None, START).unwrap();
    write_at(&mut b, LEDGER, "b0", START + 1);
    b.sync_at(ASKED, None, START + 1).unwrap();
    pair.pulse(&mut a, &mut b, START + 2);
    write_at(&mut a, LEDGER, "a1", START + 3);
    pair.pulse(&mut a, &mut b, START + 3);
    write_at(&mut b, LEDGER, "b1", START + 8);

    assert_eq!(b.sync_at(ASKED, None, START + 9).unwrap().warnings, [""; 0]);
    let c = pair.world.clone("c", "machine-c");
    let mut reader = pair.open(&c);
    write_at(&mut reader, PRIVATE, "c", START + 10);
    reader.sync_at(ASKED, None, START + 10).unwrap();
    assert_eq!(keys(&mut reader).len(), 4);
    assert_eq!(
        a.sync_at(ASKED, None, START + 11).unwrap().warnings,
        [""; 0]
    );
}

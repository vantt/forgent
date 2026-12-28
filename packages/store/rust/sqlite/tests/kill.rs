//! Killing a writer keeps every write it answered as done, and never leaves half a group.
mod common;

use std::{
    collections::BTreeSet,
    io::{BufRead, BufReader},
    path::Path,
    time::Duration,
};

use common::{database, input, ledger, scratch, spawn, storage, store, FOLD};
use fgos_store_core::{
    order::Positions,
    ports::{ledger::Ledger, local::LocalStorage},
    state::Query,
};

const GROUP: usize = 3;
const ROUNDS: u64 = 60;

/// The writer that gets killed; it does nothing in an ordinary run.
#[test]
fn child_entry() {
    let Some((role, dir)) = common::role() else {
        return;
    };
    let mut store = store(&dir);
    let mut group = 0u64;
    loop {
        let events: Vec<_> = (0..GROUP)
            .map(|n| input(&format!("{role}-{group}-{n}")))
            .collect();
        store.ledger(&ledger()).unwrap().append(&events).unwrap();
        common::say(&format!("{role}-{group}"));
        group += 1;
    }
}

/// Lets the child answer `acks` groups, kills it after `pause`, and returns what it had answered.
fn run(dir: &Path, round: u64, acks: usize, pause: Duration) -> Vec<String> {
    let mut child = spawn(&format!("r{round}"), dir);
    let mut lines = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| line.strip_prefix("child ").map(str::to_owned));
    let mut answered: Vec<String> = lines.by_ref().take(acks).collect();
    assert_eq!(answered.len(), acks, "the writer stopped on its own");
    std::thread::sleep(pause);
    child.kill().unwrap();
    child.wait().unwrap();
    answered.extend(lines);
    answered
}

#[test]
fn a_killed_writer_loses_nothing_it_answered_and_leaves_no_half_group() {
    let dir = scratch("kill");
    drop(store(&dir));
    let mut answered = Vec::new();
    for round in 0..ROUNDS {
        // Half of the rounds kill at once after an answer, the others inside a later write.
        let acks = 1 + (round as usize * 7) % 13;
        let pause = Duration::from_micros(if round % 2 == 0 {
            0
        } else {
            (round * 1_733) % 20_000
        });
        answered.extend(run(&dir, round, acks, pause));

        let db = rusqlite::Connection::open(database(&dir)).unwrap();
        let sound: String = db
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(sound, "ok");
        drop(db);

        let local = storage(&dir).unwrap();
        let events = local.events(&ledger()).unwrap();
        let keys: BTreeSet<&str> = events
            .iter()
            .map(|e| e.payload["key"].as_str().unwrap())
            .collect();
        for group in &answered {
            for n in 0..GROUP {
                let key = format!("{group}-{n}");
                assert!(
                    keys.contains(key.as_str()),
                    "{key} was answered and is gone"
                );
            }
        }
        assert_eq!(events.len() % GROUP, 0, "half a group is there");
        // The numbers run without a gap, and the kept state is that of exactly these events.
        let held: Positions = local.held(&ledger()).unwrap();
        assert_eq!(held.values().sum::<u64>(), events.len() as u64);
        let rows = local.rows(&ledger(), FOLD, &Query::default()).unwrap();
        assert_eq!(
            rows.iter().map(|r| r.key.as_str()).collect::<BTreeSet<_>>(),
            keys
        );
    }
    let mut store = store(&dir);
    let mut sample = store.ledger(&ledger()).unwrap();
    let state = sample.state(FOLD).unwrap();
    assert_eq!(
        state.rows.len(),
        sample.read(&Positions::new()).unwrap().events.len()
    );
    assert!(!state.behind);
    println!("{ROUNDS} kills, {} groups answered", answered.len());
}

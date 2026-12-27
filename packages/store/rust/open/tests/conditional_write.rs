//! A conditional write under eight processes that write without pause succeeds, or says that its condition
//! changed; it never fails because the store kept moving, and its check runs once.
mod common;

use common::*;
use fgos_store_core::{
    envelope::Envelope,
    ports::ledger::{Decision, Ledger, Written},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const ROLE: &str = "STORE_OPEN_ROLE";
const WRITERS: usize = 8;
const EACH: usize = 60;

fn wait_for(file: &Path) {
    let end = Instant::now() + Duration::from_secs(60);
    while !file.exists() {
        assert!(Instant::now() < end, "{} never appeared", file.display());
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The body of a writer process; nothing in an ordinary run.
#[test]
fn child_entry() {
    let Ok(spec) = std::env::var(ROLE) else {
        return;
    };
    let (number, dir) = spec.split_once('=').unwrap();
    let dir = PathBuf::from(dir);
    wait_for(&dir.join("go"));
    let mut store = write_to(&dir);
    for n in 0..EACH {
        append(&mut store, &format!("w{number}-{n}"));
    }
}

fn spawn(number: usize, dir: &Path) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_entry", "--nocapture"])
        .envs([(ROLE, format!("{number}={}", dir.display()))])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}

fn key(event: &Envelope) -> &str {
    event.payload["key"].as_str().unwrap()
}

#[test]
fn a_conditional_write_among_writers_succeeds_or_names_the_change() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "start");
    let mut children: Vec<Child> = (0..WRITERS).map(|n| spawn(n, &dir)).collect();
    std::fs::write(dir.join("go"), "").unwrap();

    let mut claims = 0;
    let mut newer_seen = 0;
    while children
        .iter_mut()
        .any(|child| child.try_wait().unwrap().is_none())
    {
        let claim = format!("claim-{claims}");
        let read = store
            .ledger(LEDGER)
            .unwrap()
            .read(&Default::default())
            .unwrap();
        let known = read.events.len();
        // Another writer moves the store between the read and the write.
        std::thread::sleep(Duration::from_millis(5));
        let mut calls = 0;
        let mut handed = 0;
        let answer = store
            .ledger(LEDGER)
            .unwrap()
            .append_after(&read.positions, &mut |newer| {
                calls += 1;
                handed = newer.len();
                Ok(Decision::Write(vec![input(&claim)]))
            })
            .expect("never refused because the store moved");
        assert!(matches!(answer, Written::Appended(_)));
        assert_eq!(calls, 1, "there is no retry");
        let at = keys(&mut store).iter().position(|k| *k == claim).unwrap();
        assert!(at >= known + handed, "the check saw all that came before");
        newer_seen += handed;
        claims += 1;
    }
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    assert!(
        newer_seen > 0,
        "the writers ran beside the conditional writes"
    );

    let all = keys(&mut store);
    assert_eq!(all.len(), 1 + WRITERS * EACH + claims);
    assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), all.len());

    // What was read before another writer's claim is told that its condition changed, and nothing is written.
    let before = store
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .positions;
    append(&mut write_to(&dir), "taken");
    let answer = store
        .ledger(LEDGER)
        .unwrap()
        .append_after(&before, &mut |newer| {
            Ok(if newer.iter().any(|e| key(e) == "taken") {
                Decision::Changed("taken".into())
            } else {
                Decision::Write(vec![input("mine")])
            })
        })
        .unwrap();
    assert!(matches!(answer, Written::Changed(why) if why == "taken"));
    assert_eq!(keys(&mut store).len(), all.len() + 1);
}

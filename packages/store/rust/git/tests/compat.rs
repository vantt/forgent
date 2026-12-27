//! What an older release wrote is read here, and a commit made here is the commit it made. `fixtures/` was written by
//! the older release's own code before it was removed: an event ref per machine holding a merge of two clones under
//! one machine id and a promotion of a branch, and the events that release read back from them.
mod support;

use fgos_store_core::{
    envelope::Envelope,
    ledger::writer_key,
    ports::durable::{Batch, DurablePlace},
};
use fgos_store_git::EventRefs;
use std::path::Path;
use support::{git, World};

/// The commit that release made for the one event of machine-cc.
const SEALED_BY_THE_OLDER_RELEASE: &str = "c959a76da7bfd3888351e0648ea958ac0d8001d2";
const WRITER_OF_IT: &str = "084642d2c4ba7f9bebdc535bbcd54b13";

fn read_back() -> Vec<Envelope> {
    include_str!("fixtures/older-release-events.jsonl")
        .lines()
        .map(|line| Envelope::parse(format!("{line}\n").as_bytes()).unwrap())
        .collect()
}

fn lines(events: impl IntoIterator<Item = Envelope>) -> Vec<Vec<u8>> {
    let mut lines: Vec<_> = events
        .into_iter()
        .map(|e| e.canonical_line().unwrap())
        .collect();
    lines.sort();
    lines
}

#[test]
fn what_an_older_release_published_is_read_byte_for_byte() {
    let world = World::new();
    let clone = world.clone("reader", "machine-rr", 'a');
    let bundle = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/older-release.bundle");
    git(
        &clone.root,
        &[
            "fetch",
            "-q",
            bundle.to_str().unwrap(),
            "refs/fgos/events/*:refs/fgos/remotes/origin/events/*",
        ],
    );
    let (driver, repo) = clone.open_repo();
    let mut refs = EventRefs::default();
    let advance = refs.advance(&driver, &repo, &clone.machine).unwrap();
    assert!(advance.skipped.is_empty(), "{:?}", advance.skipped);
    assert_eq!(lines(advance.added), lines(read_back()));
}

#[test]
fn a_commit_made_here_is_the_commit_an_older_release_made() {
    let world = World::new();
    let mut clone = world.clone("a", "machine-cc", 'a');
    clone.id = WRITER_OF_IT.into();
    let events: Vec<_> = read_back()
        .into_iter()
        .filter(|e| e.origin == WRITER_OF_IT)
        .collect();
    let taken = clone
        .place()
        .take(&[Batch {
            writer: writer_key(WRITER_OF_IT, "project"),
            events,
        }])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    assert_eq!(
        git(&world.remote, &["rev-parse", "refs/fgos/events/machine-cc"]),
        SEALED_BY_THE_OLDER_RELEASE
    );
}

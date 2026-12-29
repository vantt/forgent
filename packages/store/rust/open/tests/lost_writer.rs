//! A writer whose machine is gone: what waits for it is named, a declaration releases it, the durable place takes
//! what depends on it, and an original that turns up later is still accepted.
mod common;

use common::*;
use fgos_store_core::{envelope::Envelope, ledger::LedgerId};
use fgos_store_open::{OpenStore, SyncRequest};

const SYNC: SyncRequest<'static> = SyncRequest {
    remote: "origin",
    no_push: false,
    opportunistic: false,
};

fn missing(store: &OpenStore) -> usize {
    store.status("origin").unwrap()["missing"]
        .as_array()
        .unwrap()
        .len()
}

fn sorted(mut keys: Vec<String>) -> Vec<String> {
    keys.sort();
    keys
}

#[test]
fn a_lost_writer_is_waited_for_until_declared_and_its_original_is_still_taken() {
    let world = World::new();
    let (a, b) = (world.clone("a", "machine-a"), world.clone("b", "machine-b"));
    // A writes three; only the first and the third ever reach B, and A's disk is gone.
    let written: Vec<Envelope> = {
        let mut first = write_to(&a);
        for key in ["one", "two", "three"] {
            append(&mut first, key);
        }
        events(&mut first)
    };
    let lost = written[0].origin.clone();
    let mut second = write_to(&b);
    second
        .receive(&[written[0].clone(), written[2].clone()])
        .unwrap();
    append(&mut second, "own");
    assert_eq!(sorted(keys(&mut second)), ["one", "own"]);
    assert_eq!(missing(&second), 1);
    // B's own event carries the cause B holds to origin; what stands above the gap waits for the gap.
    second.sync(SYNC).unwrap();
    let early = world.clone("d", "machine-d");
    let mut reader = write_to(&early);
    reader.sync(SYNC).unwrap();
    assert_eq!(sorted(keys(&mut reader)), ["one", "own"]);

    assert!(second.declare_lost(&lost, 4, "gone").is_err(), "nothing");
    let declared = second.declare_lost(&lost, 2, "disk lost").unwrap();
    assert_eq!(declared.len(), 1);
    assert_eq!(declared[0].highest, 3, "the highest number known");
    assert_eq!(missing(&second), 0);
    assert_eq!(sorted(keys(&mut second)), ["one", "own", "three"]);
    let status = second.status("origin").unwrap();
    assert_eq!(status["declaredLost"][0]["reason"], "disk lost");

    // What stood above the gap, and what was written after it, reach origin.
    append(&mut second, "after");
    second.sync(SYNC).unwrap();
    let record = second.sync_record().unwrap();
    assert_eq!((record.error, record.unpublished_since), (None, None));
    let third = world.clone("c", "machine-c");
    let mut reader = write_to(&third);
    reader.sync(SYNC).unwrap();
    assert_eq!(sorted(keys(&mut reader)), ["after", "one", "own", "three"]);
    assert!(reader.status("origin").unwrap()["skippedMirrors"]
        .as_array()
        .unwrap()
        .is_empty());

    // The original turns up after all.
    second.receive(&[written[1].clone()]).unwrap();
    assert_eq!(
        sorted(keys(&mut second)),
        ["after", "one", "own", "three", "two"]
    );
    assert!(
        second.held().unwrap().values().any(|high| *high == 3),
        "the lost writer's line is whole again"
    );
    let ledger = LedgerId::parse(LEDGER).unwrap();
    assert_eq!(declared[0].ledger, ledger);
}

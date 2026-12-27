//! The keeper's history over the two ledgers it is in: the one releases from before the move write, and its own.
use crate::memory_clone::MemoryClone;
use fgos_store_core::{order::Positions, ports::ledger::Ledger};
use fgos_supervision::keeper::{rounds, Action, Decision, History, POOL_FULL};
use fgos_supervision::keeper_history::{record, snapshot, LedgerHistory};
use std::cell::RefCell;

fn decision(action: Action, reason: &str) -> Decision {
    Decision {
        item: "item-1".into(),
        step: "build".into(),
        action,
        reason: reason.into(),
    }
}

#[test]
fn rounds_and_the_latest_decision_are_read_from_both_ledgers_and_old_records_stay_readable_by_old_releases(
) {
    let clone = MemoryClone::new("machine-aa", 1);
    let mut shared = clone.shared();
    record(
        &mut shared,
        &decision(Action::Start, "go"),
        "2026-12-01T00:00:00.000Z",
    )
    .unwrap();

    let mut own = clone.ledger();
    for (second, action, reason) in [
        (1, Action::Start, "go"),
        (2, Action::Hold, POOL_FULL),
        (3, Action::Start, "again"),
    ] {
        let ts = format!("2026-12-01T00:00:0{second}.000Z");
        record(&mut own, &decision(action, reason), &ts).unwrap();
    }

    let read = snapshot(&mut own).unwrap();
    assert_eq!(rounds(&read.decisions, "item-1", "build"), 2);
    let key = ("item-1".to_owned(), "build".to_owned());
    assert_eq!(read.latest[&key].0.reason, "again");
    assert_eq!(read.latest[&key].1, "2026-12-01T00:00:03.000Z");
    assert_eq!(
        LedgerHistory(RefCell::new(&mut own)).read().unwrap(),
        read.decisions
    );

    // A release from before the move refuses a field it does not know, so only the new ledger may carry one.
    for event in shared.read(&Positions::new()).unwrap().events {
        serde_json::from_value::<Decision>(event.payload).unwrap();
    }
}

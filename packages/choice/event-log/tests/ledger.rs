//! Behaviour: the decision log over the ledger it is handed. An answered record and a settle against it are read back
//! from the `project` ledger; a settle against an unknown decision is refused.
use fgos_choice::testing::{raw, FakeModel};
use fgos_choice::{choose, ChooseRequest, DecisionLog};
use fgos_choice_event_log::EventLog;
use fgos_store_core::{memory::MemoryClone, order::Positions, ports::ledger::Ledger, split::Split};
use std::collections::BTreeMap;
use std::path::PathBuf;

const DECLARATIONS: &str = include_str!("../../contracts/event-streams.v1.json");

#[test]
fn an_answered_record_and_its_settle_are_read_back_from_the_ledger() {
    let clone = MemoryClone::new(&[DECLARATIONS], 1).unwrap();
    let log = EventLog::new(clone.ledger("project").unwrap());
    let payload = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let kinds = fgos_choice::kinds::Kinds::load(&payload).unwrap();
    let model = FakeModel::new(Ok(BTreeMap::from([(
        "q".to_owned(),
        raw("k1", &[("k1", 0.9), ("k2", 0.1)]),
    )])));
    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t", "state": {"text": "SECRET-STATE-TEXT"}, "questions": {"q": {"kind": "intent"}}
    }))
    .unwrap();
    let answered = choose(&request, &kinds, Some(&model), &log).unwrap();

    assert!(log.settled("nope:1", "q", "clear", "secretary").is_err());
    log.settled(&answered.decision_id, "q", "unclear", "secretary")
        .unwrap();
    assert!(log
        .settled(&answered.decision_id, "zz", "x", "secretary")
        .is_err());

    let read = clone
        .ledger("project")
        .unwrap()
        .read(&Positions::new())
        .unwrap();
    let ours: Vec<_> = read
        .events
        .iter()
        .filter(|e| e.event_type.starts_with("choice."))
        .collect();
    assert_eq!(ours.len(), 2, "{ours:?}");
    assert_eq!(ours[0].event_type, "choice.answered");
    assert_eq!(
        format!("{}:{}", ours[0].origin, ours[0].seq),
        answered.decision_id
    );
    assert_eq!(ours[0].payload["questions"]["q"]["choice"], "clear");
    assert!(!ours[0].payload.to_string().contains("SECRET-STATE-TEXT"));
    assert_eq!(ours[1].event_type, "choice.settled");
    assert_eq!(ours[1].payload["pick"], "unclear");
}

#[test]
fn a_decision_recorded_before_the_log_moved_is_settled_from_its_own_ledger() {
    let clone = MemoryClone::new(&[DECLARATIONS], 2).unwrap();
    let ledger = |name: &str| Box::new(clone.ledger(name).unwrap()) as Box<dyn Ledger>;
    let split = |moved| Split::new(ledger("project"), ledger("project:choice"), moved);
    let payload = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let kinds = fgos_choice::kinds::Kinds::load(&payload).unwrap();
    let model = FakeModel::new(Ok(BTreeMap::from([(
        "q".to_owned(),
        raw("k1", &[("k1", 0.9), ("k2", 0.1)]),
    )])));
    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t", "state": {"text": "a state"}, "questions": {"q": {"kind": "intent"}}
    }))
    .unwrap();
    let answer = |moved| {
        let log = EventLog::new(split(moved));
        choose(&request, &kinds, Some(&model), &log)
            .unwrap()
            .decision_id
    };
    let (before, own) = (answer(false), answer(true));
    assert_ne!(before, own, "the two ledgers number from one each");
    let after = EventLog::new(split(true));
    after.settled(&before, "q", "clear", "secretary").unwrap();
    after.settled(&own, "q", "clear", "secretary").unwrap();

    let read = split(true).read(&Positions::new()).unwrap();
    assert_eq!(read.events.len(), 4);
}

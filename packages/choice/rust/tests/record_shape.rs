//! Behaviour: every call appends exactly one decision record, whatever the outcome, and the record holds ids and
//! numbers only (no state text, no option meaning).
use fgos_choice::event_log::{answered_payload, settled_payload};
use fgos_choice::testing::{raw, FakeModel, MemoryLog};
use fgos_choice::{choose, ChooseRequest, ModelError};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn kinds() -> fgos_choice::kinds::Kinds {
    let payload = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    fgos_choice::kinds::Kinds::load(&payload).unwrap()
}

fn request() -> ChooseRequest {
    serde_json::from_value(serde_json::json!({
        "job": "secretary-intake",
        "state": {"text": "SECRET-STATE-TEXT"},
        "questions": {
            "q": {"kind": "intent", "options": {"clear": "MEANING-ONE", "unclear": "MEANING-TWO"}},
            "z": {"kind": "no-such-kind"}
        }
    }))
    .unwrap()
}

#[test]
fn one_record_per_call_without_text_and_a_fixed_state_hash() {
    let model = FakeModel::new(Ok(BTreeMap::from([(
        "q".to_owned(),
        raw("k1", &[("k1", 0.9), ("k2", 0.1)]),
    )])));
    let log = MemoryLog::default();
    let answered = choose(&request(), &kinds(), Some(&model), &log).unwrap();
    assert_eq!(answered.decision_id, "dc-1");
    assert_eq!(log.answered.borrow().len(), 1);

    let payload = answered_payload(&log.answered.borrow()[0]);
    let text = payload.to_string();
    for forbidden in ["SECRET-STATE-TEXT", "MEANING-ONE", "MEANING-TWO"] {
        assert!(!text.contains(forbidden), "{forbidden} reached the record");
    }
    assert_eq!(payload["job"], "secretary-intake");
    assert_eq!(payload["adapter"], "fake");
    assert_eq!(payload["stateHash"].as_str().unwrap().len(), 16);
    assert_eq!(payload["questions"]["q"]["outcome"], "chose");
    assert_eq!(payload["questions"]["q"]["choice"], "clear");
    assert_eq!(payload["questions"]["q"]["pTop"], 0.9);
    assert_eq!(payload["questions"]["z"]["outcome"], "no-decision");
    assert_eq!(payload["questions"]["z"]["reason"], "kind-unknown");

    // The hash depends on the state only, and stays the same for the same state.
    choose(&request(), &kinds(), Some(&model), &log).unwrap();
    let records = log.answered.borrow();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].state_hash, records[1].state_hash);
}

#[test]
fn a_failed_call_is_recorded_too() {
    let model = FakeModel::new(Err(ModelError::Timeout));
    let log = MemoryLog::default();
    choose(&request(), &kinds(), Some(&model), &log).unwrap();
    choose(&request(), &kinds(), None, &log).unwrap();
    let records = log.answered.borrow();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].questions["q"].reason.as_deref(), Some("timeout"));
    assert_eq!(records[1].adapter, "none");
    assert_eq!(records[1].questions["q"].reason.as_deref(), Some("off"));
}

#[test]
fn the_settled_payload_names_the_record_the_question_the_pick_and_who() {
    let payload = settled_payload("o:7", "q", "clear", "secretary");
    assert_eq!(
        payload,
        serde_json::json!({"decisionId": "o:7", "questionId": "q", "pick": "clear", "by": "secretary"})
    );
}

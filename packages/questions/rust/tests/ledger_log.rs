//! One run of the verbs over a ledger of the store core, through a test-only adapter of the `QuestionLog` port: the
//! event types are the ones the shipped declaration document names, payloads pass the store's validation, and a
//! second writer's answer folds as a conflict behind the first.

mod store_support;
use fgos_questions::facts::Facts;
use fgos_questions::record::STREAM;
use fgos_questions::store::{LoggedEvent, QuestionLog};
use fgos_questions::usecase::Which;
use fgos_questions::Refusal;
use fgos_store_core::{
    memory::MemoryClone,
    order::Positions,
    ports::ledger::{EventInput, Ledger},
};
use serde_json::Value;
use store_support::*;

const DECLARATIONS: &str = include_str!("../../contracts/question-event-streams.v1.json");

struct StoreLog(MemoryClone);

fn fault(e: impl std::fmt::Display) -> Refusal {
    Refusal::new("store-io", e.to_string())
}

impl QuestionLog for StoreLog {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.0
            .ledger(STREAM)
            .and_then(|mut ledger| {
                ledger.append(&[EventInput {
                    event_type: event_type.to_owned(),
                    schema_version: 1,
                    payload,
                    ts: FACTS.now(),
                }])
            })
            .map(drop)
            .map_err(fault)
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        Ok(self
            .0
            .ledger(STREAM)
            .and_then(|ledger| ledger.read(&Positions::new()))
            .map_err(fault)?
            .events
            .into_iter()
            .map(|e| LoggedEvent {
                event_type: e.event_type,
                payload: e.payload,
            })
            .collect())
    }
}

#[test]
fn a_question_runs_ask_answer_ack_over_a_ledger_and_a_second_writers_answer_is_a_conflict() {
    let checkout = checkout();
    let clone = MemoryClone::new(&[DECLARATIONS], 1).unwrap();
    let first = StoreLog(clone.clone());
    let second = StoreLog(clone);

    let asker = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let id = wired(&first, &asker, &checkout)
        .ask(&input("plan:p"))
        .unwrap()
        .value;

    // Both writers answer before either has read the other's answer: the second append is made as
    // the owner on the second writer, after the first one's is in the stream, so the fold reads the
    // store's order and shows the later answer as a conflict.
    let owner = Fixed(Ok(owner()));
    wired(&first, &owner, &checkout)
        .answer(&id, Some("A"), None, None, None)
        .unwrap();
    second
        .append(
            "questions.answered",
            serde_json::json!({ "id": id, "option": "B", "by": "owner", "answeredAt": "2026-11-18T00:00:00.000Z" }),
        )
        .unwrap();

    let view = wired(&second, &asker, &checkout);
    let shown = view.show(&id).unwrap().value;
    assert_eq!(shown.answer.as_ref().unwrap().option.as_deref(), Some("A"));
    assert_eq!(shown.conflicts.len(), 1);
    assert_eq!(shown.conflicts[0].option.as_deref(), Some("B"));
    assert_eq!(view.list(Which::Answered).unwrap().value.questions.len(), 1);

    wired(&first, &asker, &checkout).ack(&id).unwrap();
    assert_eq!(
        wired(&second, &asker, &checkout)
            .list(Which::Open)
            .unwrap()
            .value
            .needs_you,
        0
    );
    assert!(checkout.cache.join("questions.json").is_file());
}

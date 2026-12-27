//! The store behind the decision log: the adapter of the `DecisionLog` port over the `project` ledger the host hands
//! it. Event types `choice.answered` and `choice.settled` are declared by the consumer `choice`
//! (`packages/choice/contracts/event-streams.v1.json`); the store's own append (which masks declared secrets) is the
//! only writer.
use fgos_choice::{AnsweredRecord, DecisionLog, LogError};
use fgos_store_core::{
    envelope::Envelope,
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, Written},
};
use serde_json::{json, Value};
use std::cell::RefCell;

pub const ANSWERED: &str = "choice.answered";
pub const SETTLED: &str = "choice.settled";
pub struct EventLog<L: Ledger> {
    ledger: RefCell<L>,
}

fn fault(e: impl std::fmt::Display) -> LogError {
    LogError(e.to_string())
}

/// The `choice.answered` payload: ids, numbers and the state hash, never a state, a meaning or a secret.
pub fn answered_payload(record: &AnsweredRecord) -> Value {
    serde_json::to_value(record).unwrap_or(Value::Null)
}

pub fn settled_payload(decision_id: &str, question_id: &str, pick: &str, by: &str) -> Value {
    json!({"decisionId": decision_id, "questionId": question_id, "pick": pick, "by": by})
}

fn input(event_type: &str, payload: Value) -> EventInput {
    EventInput {
        event_type: event_type.to_owned(),
        schema_version: 1,
        payload,
        ts: fgos_identity::text::iso_utc_now(),
    }
}

impl<L: Ledger> EventLog<L> {
    /// The log kept in `ledger`, the `project` ledger of one clone.
    pub fn new(ledger: L) -> Self {
        Self {
            ledger: RefCell::new(ledger),
        }
    }
}

impl<L: Ledger> DecisionLog for EventLog<L> {
    fn answered(&self, record: &AnsweredRecord) -> Result<String, LogError> {
        let ack = self
            .ledger
            .borrow_mut()
            .append(&[input(ANSWERED, answered_payload(record))])
            .map_err(fault)?;
        Ok(format!("{}:{}", ack.origin, ack.first_seq))
    }

    fn settled(
        &self,
        decision_id: &str,
        question_id: &str,
        pick: &str,
        by: &str,
    ) -> Result<(), LogError> {
        let answers = |events: &[Envelope]| {
            events.iter().any(|e| {
                e.event_type == ANSWERED
                    && format!("{}:{}", e.origin, e.seq) == decision_id
                    && e.payload
                        .get("questions")
                        .and_then(|q| q.get(question_id))
                        .is_some()
            })
        };
        let refused = format!("no answered record {decision_id} with question {question_id}");
        let reading = self
            .ledger
            .borrow()
            .read(&Positions::new())
            .map_err(fault)?;
        let known = answers(&reading.events);
        let settled = input(SETTLED, settled_payload(decision_id, question_id, pick, by));
        let written = self
            .ledger
            .borrow_mut()
            .append_after(&reading.positions, &mut |newer| {
                Ok(if known || answers(newer) {
                    Decision::Write(vec![settled.clone()])
                } else {
                    Decision::Changed(refused.clone())
                })
            })
            .map_err(fault)?;
        match written {
            Written::Appended(_) => Ok(()),
            Written::Changed(why) => Err(LogError(why)),
        }
    }
}

//! The store behind the decision log: the adapter of the `DecisionLog` port over the ledger the host hands it
//! (`project:choice`, read as one with `project`, where older releases wrote). Event types `choice.answered` and `choice.settled` are declared by the consumer `choice`
//! (`packages/choice/contracts/event-streams.v1.json`); the store's own append (which masks declared secrets) is the
//! only writer.
use fgos_choice::{AnsweredRecord, DecisionLog, LogError};
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, Written},
    state::{FoldRule, Query, Row, Rows},
};
use serde_json::{json, Value};
use std::cell::RefCell;

pub const ANSWERED: &str = "choice.answered";
pub const SETTLED: &str = "choice.settled";
/// The kept state: one row per recorded answer, under its decision id.
pub const FOLD: &str = "decisions";
/// The ledgers the fold is kept on.
pub const LEDGERS: [&str; 2] = ["project", "project:choice"];

/// The id a decision is settled by. Older releases wrote `<clone>:<number>` into `project`; a ledger of its own
/// numbers from one again, so its ids name it.
fn decision_id(origin: &str, ledger: &str, seq: u64) -> String {
    match ledger.strip_prefix("project:") {
        Some(own) => format!("{origin}:{own}:{seq}"),
        None => format!("{origin}:{seq}"),
    }
}

fn row_key(decision_id: &str) -> String {
    format!("d:{decision_id}")
}

struct Answers(LedgerId);

impl FoldRule for Answers {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        FOLD
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        if event.event_type == ANSWERED {
            rows.put(Row {
                key: row_key(&decision_id(&event.origin, &event.stream, event.seq)),
                value: event.payload.get("questions").cloned().unwrap_or_default(),
                fields: Default::default(),
            });
        }
        Ok(())
    }
}

/// The rules the program that opens the store hands it.
pub fn rules() -> Result<Vec<Box<dyn FoldRule>>, Error> {
    LEDGERS
        .iter()
        .map(|name| Ok(Box::new(Answers(LedgerId::parse(name)?)) as Box<dyn FoldRule>))
        .collect()
}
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

fn decision_id_of(event: &Envelope) -> String {
    decision_id(&event.origin, &event.stream, event.seq)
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
    /// The log kept in `ledger` of one clone.
    pub fn new(ledger: L) -> Self {
        Self {
            ledger: RefCell::new(ledger),
        }
    }
}

impl<L: Ledger> EventLog<L> {
    /// Whether the answer is recorded, from the kept rows, and how far that read. The events are read only when
    /// there are no kept rows to ask.
    fn answered_before(
        &self,
        decision_id: &str,
        question_id: &str,
        answers: &dyn Fn(&[Envelope]) -> bool,
    ) -> Result<(bool, Positions), LogError> {
        let none = Query {
            limit: Some(0),
            ..Query::default()
        };
        let mut ledger = self.ledger.borrow_mut();
        let kept = ledger.select(FOLD, &none).map_err(fault)?;
        if !kept.behind {
            let row = ledger.get(FOLD, &row_key(decision_id)).map_err(fault)?;
            let known = row.is_some_and(|row| row.value.get(question_id).is_some());
            return Ok((known, kept.covers));
        }
        let reading = ledger.read(&Positions::new()).map_err(fault)?;
        Ok((answers(&reading.events), reading.positions))
    }
}

impl<L: Ledger> DecisionLog for EventLog<L> {
    fn answered(&self, record: &AnsweredRecord) -> Result<String, LogError> {
        let ack = self
            .ledger
            .borrow_mut()
            .append(&[input(ANSWERED, answered_payload(record))])
            .map_err(fault)?;
        Ok(decision_id(&ack.origin, &ack.stream, ack.first_seq))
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
                    && decision_id_of(e) == decision_id
                    && e.payload
                        .get("questions")
                        .and_then(|q| q.get(question_id))
                        .is_some()
            })
        };
        let refused = format!("no answered record {decision_id} with question {question_id}");
        let (known, read_to) = self.answered_before(decision_id, question_id, &answers)?;
        let settled = input(SETTLED, settled_payload(decision_id, question_id, pick, by));
        let written = self
            .ledger
            .borrow_mut()
            .append_after(&read_to, &mut |newer| {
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

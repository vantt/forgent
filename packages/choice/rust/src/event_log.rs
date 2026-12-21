//! The Event Store behind the decision log: the adapter of the `DecisionLog` port for the `project` stream of the
//! clone a verb runs in. Event types `choice.answered` and `choice.settled` are registered by the consumer
//! `choice` (`packages/choice/contracts/event-streams.v1.json`); the store's own append (which masks declared
//! secrets) is the only writer.
use crate::ports::{DecisionLog, LogError};
use crate::types::AnsweredRecord;
use fgos_event_store::append::EventInput;
use fgos_event_store::clone::{open, EventStoreClone};
use fgos_event_store::errors::ErrorCode;
use fgos_event_store::layout::StreamId;
use serde_json::{json, Value};
use std::path::Path;

pub const ANSWERED: &str = "choice.answered";
pub const SETTLED: &str = "choice.settled";
const STREAM: &str = "project";
const ATTEMPTS: usize = 8;

pub struct EventLog {
    clone: EventStoreClone,
    stream: StreamId,
    writer: String,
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

impl EventLog {
    /// The log of the clone `dir` is in, written as `writer`.
    pub fn open(dir: &Path, writer: &str) -> Result<EventLog, LogError> {
        let clone = open(dir)
            .map_err(|e| fault(e.detail))?
            .ok_or_else(|| LogError("event-store-no-repository".into()))?;
        Ok(EventLog {
            clone,
            stream: StreamId::parse(STREAM).map_err(fault)?,
            writer: writer.to_owned(),
        })
    }

    /// Append one event after a fresh read, reading again when the store moved; `check` sees that read first.
    fn append(
        &self,
        event_type: &str,
        payload: &Value,
        check: impl Fn(&fgos_event_store::read::ReadResult) -> Result<(), LogError>,
    ) -> Result<String, LogError> {
        for _ in 0..ATTEMPTS {
            let read = self.clone.read_stream(&self.stream).map_err(fault)?;
            check(&read)?;
            let event = EventInput {
                event_type: event_type.to_owned(),
                schema_version: 1,
                payload: payload.clone(),
                ts: fgos_identity::text::iso_utc_now(),
            };
            let cover = read.cursor.cover.into_iter().collect();
            match self
                .clone
                .append_after(&self.stream, &self.writer, &cover, event)
            {
                Ok(done) => return Ok(format!("{}:{}", done.ack.origin, done.ack.first_seq)),
                Err(e) if e.code == ErrorCode::StaleCursor => continue,
                Err(e) => return Err(fault(e)),
            }
        }
        Err(LogError("choice-log-stale: the store kept moving".into()))
    }
}

impl DecisionLog for EventLog {
    fn answered(&self, record: &AnsweredRecord) -> Result<String, LogError> {
        self.append(ANSWERED, &answered_payload(record), |_| Ok(()))
    }

    fn settled(
        &self,
        decision_id: &str,
        question_id: &str,
        pick: &str,
        by: &str,
    ) -> Result<(), LogError> {
        let known = |read: &fgos_event_store::read::ReadResult| {
            let found = read.sequence.iter().any(|e| {
                e.event_type == ANSWERED
                    && format!("{}:{}", e.origin, e.seq) == decision_id
                    && e.payload
                        .get("questions")
                        .and_then(|q| q.get(question_id))
                        .is_some()
            });
            if found {
                Ok(())
            } else {
                Err(LogError(format!(
                    "no answered record {decision_id} with question {question_id}"
                )))
            }
        };
        self.append(
            SETTLED,
            &settled_payload(decision_id, question_id, pick, by),
            known,
        )
        .map(|_| ())
    }
}

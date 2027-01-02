//! The door's own Store stream: what was asked (`human-gate.asked`) and what the policy granted
//! (`human-gate.auto`). The question and its answer live in the owner-question store, never here. The crate
//! reaches the store only through the [`GateLog`] port; the host wires it. Contracts:
//! `packages/human-gate/contracts/human-gate-event-{streams,payloads}.v1.json`.

use crate::frame::Frame;
use crate::subject::Subject;
use crate::Refusal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The Store stream the door writes.
pub const STREAM: &str = "project:human-gate";
pub const ASKED: &str = "human-gate.asked";
pub const AUTO: &str = "human-gate.auto";

/// One event as the store hands it back, in the store's deterministic order. `writer` and `origin` are the
/// envelope's writer and machine when the adapter knows them.
#[derive(Debug, Clone, PartialEq)]
pub struct LoggedEvent {
    pub event_type: String,
    pub payload: Value,
    pub writer: Option<String>,
    pub origin: Option<String>,
}

/// The stream of one clone. A refusal of the store passes through with its own code (`store-*`).
pub trait GateLog {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal>;
    /// Every event of the stream the clone holds, in the store's order (never by timestamp).
    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal>;
    /// The events about `subject`, in the store's order. A log that keeps them by subject reads only those.
    fn read_subject(&self, subject: &Subject) -> Result<Vec<LoggedEvent>, Refusal> {
        Ok(self
            .read()?
            .into_iter()
            .filter(|event| {
                Event::parse(event).is_some_and(|e| {
                    let held = e.subject();
                    held.kind == subject.kind && held.reference == subject.reference
                })
            })
            .collect())
    }
}

/// The door asked the owner-question store `ask_id` about `subject`; an answer of `approve_option` through a human
/// channel grants `frame`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Asked {
    pub ask_id: String,
    pub subject: Subject,
    pub frame: Frame,
    pub approve_option: String,
    pub asked_at: String,
}

/// The policy let `subject` run without a human: a policy grant of `frame`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Auto {
    pub subject: Subject,
    pub frame: Frame,
    pub reasons: Vec<String>,
    pub at: String,
}

/// One event of the stream, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Asked(Box<Asked>),
    Auto(Box<Auto>),
}

impl Event {
    pub fn subject(&self) -> &Subject {
        match self {
            Self::Asked(asked) => &asked.subject,
            Self::Auto(auto) => &auto.subject,
        }
    }

    /// `None` for a type or payload the door does not know, which the projection skips.
    pub fn parse(event: &LoggedEvent) -> Option<Self> {
        let value = event.payload.clone();
        match event.event_type.as_str() {
            ASKED => serde_json::from_value(value)
                .ok()
                .map(|e| Self::Asked(Box::new(e))),
            AUTO => serde_json::from_value(value)
                .ok()
                .map(|e| Self::Auto(Box::new(e))),
            _ => None,
        }
    }
}

//! The write use case: fold the stream, apply the new event to that view, and append it only when the fold
//! accepts it. A refused event appends nothing.

use serde_json::Value;

use super::fold::{apply, fold, FoldError};
use super::view::View;
use super::{EventKind, KnowledgeEvent, Refusal, RequestItems};

/// A failure of the stream itself, passed through with the store's own code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFailure {
    pub code: String,
    pub detail: String,
}

/// The stream the registry's events travel in ([`super::STREAM`]). The host implements it over the Event Store.
/// A read and the append after it must not interleave with another writer's: the adapter holds the stream's
/// write order across one [`write`].
pub trait KnowledgeLog {
    /// Every event of the stream, in the store's order.
    fn read(&self) -> Result<Vec<KnowledgeEvent>, LogFailure>;
    /// Appends one event stamped `ts` and answers it as the stream stored it.
    fn append(&self, kind: EventKind, payload: Value, ts: &str) -> Result<Value, LogFailure>;
}

/// What a write left: the view after the event, and the event as the stream stored it.
#[derive(Debug, Clone, PartialEq)]
pub struct Written {
    pub view: View,
    pub event: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// The registry's rules refuse the event; nothing was appended.
    Refused(Refusal),
    /// The stream already holds an event the fold refuses, so no write is judged against it.
    Unfoldable(FoldError),
    Log(LogFailure),
}

/// Appends one event of `kind` with `payload`, stamped `now`, when the registry accepts it, and answers the view
/// after it with the stored event.
pub fn write(
    log: &dyn KnowledgeLog,
    items: &dyn RequestItems,
    kind: EventKind,
    payload: Value,
    now: &str,
) -> Result<Written, WriteError> {
    let events = log.read().map_err(WriteError::Log)?;
    let mut view = fold(&events, items).map_err(WriteError::Unfoldable)?;
    let event = KnowledgeEvent {
        event_type: kind.as_str().to_owned(),
        payload,
        ts: now.to_owned(),
    };
    apply(&mut view, &event, items).map_err(WriteError::Refused)?;
    let event = log
        .append(kind, event.payload, now)
        .map_err(WriteError::Log)?;
    Ok(Written { view, event })
}

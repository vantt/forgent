//! The Work events of one project, as the program's entry reads them from its store. The store owns discovery,
//! integrity and order; this module only refuses a history that is not all there and shapes what is.
use fgos_observe::contract::SourceError;
use fgos_store_core::ports::ledger::Reading;
use serde_json::{json, Value};
use std::path::Path;

/// What the `project` ledger of a project holds.
#[derive(Debug, Default)]
pub struct History {
    /// The events of the sealed history of an earlier release, oldest first.
    pub legacy: Vec<Value>,
    pub current: Reading,
}

/// Reads the history of the project at a root.
pub type ReadHistory = fn(&Path) -> Result<History, String>;

pub(crate) fn events(read: ReadHistory, root: &Path) -> Result<Vec<Value>, SourceError> {
    let failed = |message: String| SourceError::ReadFailed {
        source_id: "work",
        message,
    };
    let history = read(root).map_err(failed)?;
    if !history.current.deferred.is_empty() || !history.current.missing.is_empty() {
        return Err(failed("store-incomplete-history".into()));
    }
    let mut events = history.legacy;
    events.extend(
        history
            .current
            .events
            .into_iter()
            .map(|e| json!({"type":e.event_type,"ts":e.ts,"seq":e.seq,"payload":e.payload})),
    );
    Ok(events)
}

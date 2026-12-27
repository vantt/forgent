//! A writer whose machine is gone for good can be declared lost, so that what waits for its numbers goes on. The store
//! records that as an event of its own, under a type no component can declare. It waives the numbers nobody holds; an
//! original that turns up later is taken like any event.
use serde::{Deserialize, Serialize};

pub const WRITER_LOST: &str = "store.writer-lost";

/// The payload of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lost {
    /// The writer key that is declared lost.
    pub writer: String,
    /// The first and the last number that no longer has to arrive.
    pub from: u64,
    pub highest: u64,
    pub reason: String,
}

/// Whether an event is one of the store's statements about a writer, which no component is given.
pub fn is_statement(event_type: &str) -> bool {
    event_type == WRITER_LOST || event_type == crate::sync::closing::WRITER_CLOSED
}

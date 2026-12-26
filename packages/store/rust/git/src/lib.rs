//! The durable port of the store on git.

/// The refs this adapter writes: one per machine below this prefix.
pub const EVENT_REF_PREFIX: &str = "refs/fgos/events/";

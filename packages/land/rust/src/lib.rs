//! Land: the trunk transaction behind `fgos land`. It commits an accepted change to the trunk safely and nothing
//! else: no command, no verification, no plan or work-item read or write.
#![forbid(unsafe_code)]

pub mod land;

/// The Observe kinds and attrs of a land attempt, for the composition root's declaration list.
pub const OBSERVE_KINDS: &str = include_str!("../observe-kinds.json");

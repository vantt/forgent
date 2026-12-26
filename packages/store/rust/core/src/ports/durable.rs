//! The durable place: somewhere outside this machine's disk that keeps the events of a ledger. No call here is made
//! under the store's lock, and no failure here stops a local write.
use crate::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    order::{Position, Positions},
};

/// An unbroken run of one writer's events.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub writer: String,
    pub events: Vec<Envelope>,
}

/// Why one writer's batch was not taken. The others are not affected.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub writer: String,
    pub code: ErrorCode,
    pub detail: String,
    /// Positions the place lacks and the batch was written after.
    pub missing: Vec<Position>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Taken {
    /// The number each writer is now held to: the writers of a take, every writer after a refresh.
    pub held: Positions,
    /// The writers not taken, or whose copy on the far side was not read: missing, rewound or damaged.
    pub refused: Vec<Refusal>,
}

pub trait DurablePlace {
    /// Takes the batches, of one or several ledgers, in one go. A batch is taken only when it continues what the
    /// place holds of its writer (a repeat of held events is fine) and everything its events were written after is
    /// there or arrives in the same call. The writer may be another clone, which later takes its events back.
    /// `Err` means nothing could be done at all.
    fn take(&mut self, batches: &[Batch]) -> Result<Taken, Error>;
    /// Up to which number each writer is held, as last learnt; contacts nobody.
    fn held(&self) -> Result<Positions, Error>;
    /// Asks the far side what it holds now. A writer whose copy cannot be used is named in `refused` and stops
    /// none of the others.
    fn refresh(&mut self) -> Result<Taken, Error>;
    /// The held events of `writer` from number `from`, ascending, at most `limit`, as of the last [`Self::refresh`]
    /// or [`Self::take`].
    fn give(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error>;
}

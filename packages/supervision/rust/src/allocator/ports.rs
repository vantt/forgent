//! The seven things the allocator asks the outside for. The host gives each one adapter.

use super::snapshot::{Item, Judged, Machine, Phase, Project, SeatState};
use crate::ledger;

/// A port could not answer. A run that lacks an answer decides nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{port}: {detail}")]
pub struct PortError {
    pub port: &'static str,
    pub detail: String,
}

pub trait Items {
    /// The open items in value order, with their pins, hints, dependencies and claims.
    fn open_items(&self) -> Result<Vec<Item>, PortError>;
}

pub trait Phases {
    /// The phases the items stand in front of or are in, as their domains declare them.
    fn phases(&self, items: &[Item]) -> Result<Vec<Phase>, PortError>;
}

pub trait Rooms {
    /// Every known machine with its room.
    fn machines(&self) -> Result<Vec<Machine>, PortError>;
}

pub trait Person {
    /// What each project asks of the person.
    fn projects(&self) -> Result<Vec<Project>, PortError>;
}

pub trait Conditions {
    /// Which of the open waits are met, and who queues at the heavy steps.
    fn judge(&self, waits: &[ledger::Wait]) -> Result<Judged, PortError>;
}

pub trait Ledger {
    fn read(&self) -> Result<ledger::State, PortError>;

    /// Append what `decide` answers for the ledger as it is at the write: when it moved, `decide` is asked again.
    /// Nothing is appended for an empty answer. Returns what was appended.
    fn append(
        &self,
        decide: &mut dyn FnMut(&ledger::State) -> Vec<ledger::Body>,
    ) -> Result<Vec<ledger::Body>, PortError>;
}

pub trait Seat {
    /// The seat as it stands, taken or taken over by this machine when the rules allow; a taken seat starts above
    /// `above_epoch`.
    fn hold(&self, above_epoch: u64) -> Result<SeatState, PortError>;

    /// Record that a run under `seat` succeeded.
    fn succeeded(&self, seat: &SeatState) -> Result<(), PortError>;
}

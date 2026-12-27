//! The allocator's core, in its own words: one [`snapshot::Snapshot`] of a project goes in, and what it needs from
//! the outside comes through the seven ports of [`ports`]. Nothing here reads a file, a process, a clock or a store,
//! and no type of another component appears.
//!
//! [`decide`] is the whole rule: what is not allowed is filtered out with a named reason ([`Reason`]), the item
//! policy orders what is left, the limits of the resources and the machine policy place it, and the difference with
//! the ledger's `next` entries is what gets written. A started entry is only ever told to pause or to resume, by the
//! rules of [`waits`].

mod assign;
pub mod board;
pub mod entries;
pub mod holds;
mod limits;
pub mod pause;
pub mod policy;
pub mod ports;
pub mod snapshot;
pub mod trial;
pub mod waits;

pub use assign::{decide, digest, PLACE_REQUEST_SECS};
pub use limits::PLAN_CAP;

use crate::ledger;

/// Why an item, or one phase of it, is not given to a machine in this run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// The hold with this id covers it.
    Held(String),
    RoundsUsedUp,
    ClaimedElsewhere,
    NotTriaged,
    NotApproved,
    DependsOnOpen,
    /// As many entries are worked on with the person as may be.
    PersonRunning,
    /// The free places with the person go to other projects.
    PersonYielded,
    /// Too many results wait for the person.
    PersonWaiting,
    /// Too many items queue in front of a phase that follows.
    MachineQueue,
    /// The machine already has as many planners and leads together as it may.
    PlannerCap,
    NoRoom,
    PinnedSilent,
    PinnedFull,
    /// A machine heard from runs an older release, which claims neither discovery nor shaping.
    OlderMachine,
    /// No phase is named for the item: nothing matches it, or its route leaves the choice to judgement.
    NoPhase,
}

impl Reason {
    pub fn code(&self) -> &'static str {
        match self {
            Reason::Held(_) => "held",
            Reason::RoundsUsedUp => "rounds-used-up",
            Reason::ClaimedElsewhere => "claimed-elsewhere",
            Reason::NotTriaged => "not-triaged",
            Reason::NotApproved => "not-approved",
            Reason::DependsOnOpen => "depends-on-open",
            Reason::PersonRunning => "person-running",
            Reason::PersonYielded => "person-yielded",
            Reason::PersonWaiting => "person-waiting",
            Reason::MachineQueue => "machine-queue",
            Reason::PlannerCap => "planner-cap",
            Reason::NoRoom => "no-room",
            Reason::PinnedSilent => "pinned-silent",
            Reason::PinnedFull => "pinned-full",
            Reason::OlderMachine => "older-machine",
            Reason::NoPhase => "no-phase",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub item: String,
    /// None when the item has no phase to hold.
    pub phase: Option<ledger::PhaseKey>,
    pub reason: Reason,
}

/// Something to tell once: the same `key` is the same notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub key: String,
    pub item: Option<String>,
    pub text: String,
}

/// What one run answers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Decisions {
    /// The digest of the snapshot these were decided on; every placement names it.
    pub snapshot: String,
    /// What to append to the ledger; empty unless the deciding machine holds the seat.
    pub bodies: Vec<ledger::Body>,
    pub held: Vec<Held>,
    pub notices: Vec<Notice>,
    /// Projects that did not answer, so what they ask of the person is not counted.
    pub unreadable: Vec<String>,
}

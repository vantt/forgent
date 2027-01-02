//! Everything one allocator run decides on (shape: `contracts/allocation-snapshot.v1.json`). It is recorded as it is,
//! so a decision can be made again. Time and configuration are values in it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{ledger, portfolio};

/// The version of the recorded form.
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub v: u32,
    /// Seconds, on the clock of the machine that took it.
    pub taken_at: u64,
    /// The machine that decides.
    pub machine: String,
    pub seat: SeatState,
    pub limits: Limits,
    /// Open items in value order, the first the most valuable.
    pub items: Vec<Item>,
    pub phases: Vec<Phase>,
    pub machines: Vec<Machine>,
    /// Every project whose work needs the same person, this one included.
    pub projects: Vec<Project>,
    pub conditions: Judged,
    pub ledger: ledger::View,
    /// The step the decisions of this run are written with.
    pub next_step: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub person_running: u32,
    pub person_waiting: u32,
    pub machine_waiting: u32,
    pub fast_lane_leads: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub domain: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    /// Items of equal value share a number; a smaller one is worth more.
    pub value_class: u32,
    pub triaged: bool,
    pub approved: bool,
    /// The items it depends on that are still open.
    pub blocked_by: Vec<String>,
    /// The machine it must run on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
    /// The address that holds the pin, when it is not the item's own row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin_on: Option<String>,
    /// The machine it would rather run on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    pub claims: Vec<Claim>,
}

/// A claim held now on one address of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub artifact: String,
    pub machine: String,
    #[serde(flatten)]
    pub claim: ledger::ClaimRef,
    /// Who holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder: Option<String>,
}

impl Snapshot {
    /// The head that holds `claim`; none for a claim no head holds.
    pub(super) fn head_of(&self, claim: &ledger::ClaimRef) -> Option<&str> {
        let mut held = self.items.iter().flat_map(|item| &item.claims);
        let holder = held.find(|c| c.claim == *claim)?.holder.as_deref()?;
        portfolio::claim_persona(holder).map(|_| holder)
    }

    /// The places of the person that work under `claims` takes, one claim for each entry worked on with them. A head
    /// is one session with the person however many claims it holds (a row and its discussion), so its claims take
    /// one place; a claim no head holds takes its own.
    pub(super) fn places<'a>(
        &self,
        claims: impl IntoIterator<Item = Option<&'a ledger::ClaimRef>>,
    ) -> u32 {
        let mut heads = BTreeSet::new();
        let mut others = 0;
        for claim in claims {
            match claim.and_then(|claim| self.head_of(claim)) {
                Some(head) => {
                    heads.insert(head);
                }
                None => others += 1,
            }
        }
        others + u32::try_from(heads.len()).unwrap_or(u32::MAX)
    }
}

/// What a start takes on a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoomKind {
    Lead,
    FastLead,
    Planner,
    Worker,
    Session,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WithPerson {
    /// Worked on together with a person.
    During,
    /// Its result waits for a person.
    After,
}

/// The phase an item stands in front of, or is in, for one address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Phase {
    #[serde(flatten)]
    pub key: ledger::PhaseKey,
    pub room: RoomKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<WithPerson>,
    pub may_reach_person: bool,
    pub hops_left: u32,
    pub next: Vec<String>,
    pub rounds_left: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Machine {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Heard from recently enough to be given work.
    pub fresh: bool,
    pub age_secs: u64,
    /// Free starts by kind; none for a machine whose release does not publish them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rooms: Option<BTreeMap<RoomKind, u32>>,
    pub planners_and_leads: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    /// None for a project that did not answer: it is named, never guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load: Option<PersonLoad>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_request: Option<ledger::PlaceRequest>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonLoad {
    /// Entries being worked on together with the person.
    pub working: u32,
    /// Results waiting for the person.
    pub waiting: u32,
}

/// What the conditions port saw of the open waits and the heavy steps.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Judged {
    /// The ids of the waits whose condition is met.
    pub met_waits: BTreeSet<String>,
    pub heavy_queues: Vec<HeavyQueue>,
}

/// The items queued at one heavy step of one machine, in that step's own order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeavyQueue {
    pub machine: String,
    pub step: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatState {
    /// None when the seat was given up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder: Option<String>,
    pub epoch: u64,
    /// The last run of the holder that succeeded, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub succeeded_at: Option<u64>,
}

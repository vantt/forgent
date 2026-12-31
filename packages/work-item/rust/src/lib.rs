//! The work item record: facts, status transitions, stages, layer-c names, write-time checks and the fold
//! from events to view state. The crate knows no Store, file system, clock or Identity: it reaches them
//! through the ports below, and the host wires the real ones. Contracts: `packages/work-item/contracts/`.

pub mod model;

pub mod query;

/// Render side (frontmatter and `plans/backlog.md` from the store); filled by a later phase.
pub mod render;

use std::collections::BTreeMap;

pub use model::event::Event;
pub use model::refusal::Refusal;
pub use model::stage::StageDecl;
pub use model::text::{fold_text, TextRow};
pub use model::view::View;

/// The Store stream of work-item events, as the crate needs it.
pub trait ItemLog {
    /// Append one event. The caller reads the stream again to learn whether the fold accepted it.
    fn append(&self, event: &Event) -> Result<(), Refusal>;
    /// Every event after `sequence` (exclusive), in order, with its sequence.
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal>;
    /// The view of the whole stream. A log that keeps the folded view answers without reading the events.
    fn view(&self) -> Result<View, Refusal> {
        Ok(View::fold_converging(self.read_since(0)?))
    }
    /// Appends `event`, built on `view`, and brings `view` up to the stream as it is then. Whether the fold
    /// accepted the event: one that lost a race with another writer's did not.
    fn append_onto(&self, view: &mut View, event: &Event) -> Result<bool, Refusal> {
        self.append(event)?;
        *view = self.view()?;
        Ok(view.key_seen(event.target(), &event.envelope().idempotency_key))
    }
    /// Every item's text row. A log that keeps the text fold answers without reading the events.
    fn text_rows(&self) -> Result<BTreeMap<String, TextRow>, Refusal> {
        let events = self.read_since(0)?;
        Ok(fold_text(events.iter().map(|(_, event)| event)))
    }
    /// The text of item `id` as the text fold holds it; an empty row for an item with none.
    fn text_row(&self, id: &str) -> Result<TextRow, Refusal> {
        Ok(self.text_rows()?.remove(id).unwrap_or_default())
    }
    /// Appends every event of `events` or none, under one guard: after reading what arrived, the base version and key
    /// of every target are checked, in order. `view` is brought up to the stream as it is then; `false` when nothing
    /// was written because one event lost a race, or because `holds` answered false on that view: it judges what the
    /// write rests on and no event of it guards.
    fn append_all_onto(
        &self,
        view: &mut View,
        events: &[Event],
        holds: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal>;
}

/// Who is calling, as Identity resolves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallerInfo {
    pub handle: String,
    pub roles: Vec<String>,
    pub machine: String,
    /// An agent CLI is among the caller's process ancestors; a person is the caller otherwise.
    pub is_agent: bool,
}

/// `writer-unresolved` when the caller cannot be told from any other.
pub trait Caller {
    fn caller(&self) -> Result<CallerInfo, Refusal>;
}

/// One domain's layer b/c lists and workflow stage lists, read from `domains/<domain>/compiled.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DomainSpec {
    /// The workType values of the domain's classification.
    pub work_types: Vec<String>,
    /// Layer b name -> layer-a status. Empty: the layer-a names are the layer-b names.
    pub layer_b: BTreeMap<String, String>,
    /// workType -> layer c name -> layer b name. A workType with no entry uses its layer-b names.
    pub layer_c: BTreeMap<String, BTreeMap<String, String>>,
    /// workType -> layer-a status -> the layer c name chosen by position when the writer names none.
    pub default_c: BTreeMap<String, BTreeMap<String, String>>,
    /// workType -> stage list of the workflow that workType resolves to.
    pub workflows: BTreeMap<String, Vec<StageDecl>>,
    /// Stage list of the domain's default workflow.
    pub default_workflow: Vec<StageDecl>,
}

/// The compiled domain registry.
pub trait Registry {
    fn domain(&self, domain: &str) -> Option<DomainSpec>;
}

/// Where "now" comes from.
pub trait Clock {
    /// UTC instant, `YYYY-MM-DDTHH:MM:SS[.fff]Z`.
    fn now(&self) -> String;
}

/// The holder recorded under a claim ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimHolder {
    pub holder: String,
    pub host: String,
    /// The Identity handle of the session that took the claim (resolved by the door, never given by a caller).
    pub handle: String,
    /// The claim's generation: `create` writes 1, `advance` keeps it, a ref written before epochs reads as 0.
    pub epoch: u64,
    pub base: String,
    pub claim_ref: String,
    /// The claim's own id, the commit that made it, kept while the claim lives; empty when not known.
    pub id: String,
}

/// The one text of `held-other-machine:<host>`: every builder and reader of that refusal goes through it.
pub fn held_other_machine_text(host: &str) -> String {
    format!("held-other-machine:{host}")
}

/// The refusal of a machine that no longer holds the claim of `artifact`: origin's ref names another host, or a
/// higher epoch than the one `machine` recorded when it took the claim. `None` while the claim is still this
/// machine's at its recorded epoch. One verdict for the land and for the claim verbs.
pub fn claim_lost(
    artifact: &str,
    origin: &ClaimHolder,
    machine: &str,
    recorded_epoch: u64,
) -> Option<Refusal> {
    (origin.host != machine || origin.epoch > recorded_epoch).then(|| {
        Refusal::new("claim-lost")
            .with("ref", artifact)
            .with("host", origin.host.clone())
            .with("holder", origin.holder.clone())
            .with("epoch", origin.epoch)
    })
}

/// A change of the pin (`host`, hard) and the preference (`preferHost`, soft) of a row, plan or discussion:
/// `Some(None)` clears one, `None` leaves it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostFacts {
    pub host: Option<Option<String>>,
    pub prefer_host: Option<Option<String>>,
}

impl HostFacts {
    pub fn is_empty(&self) -> bool {
        self.host.is_none() && self.prefer_host.is_none()
    }
}

/// The one text of `held-claimed:<role>`.
pub fn held_claimed_text(holder: &str) -> String {
    format!("held-claimed:{holder}")
}

/// The cross-machine claim ref of a plan or discussion (a compare-and-swap on origin). The crate calls this
/// port and never implements it; a claim fact is written only on the door's claim path.
pub trait ClaimRef {
    fn create(
        &self,
        artifact: &str,
        holder: &str,
        host: &str,
        base: &str,
    ) -> Result<ClaimHolder, Refusal>;
    fn advance(&self, artifact: &str, holder: &str, base: &str) -> Result<ClaimHolder, Refusal>;
    fn read_holder(&self, artifact: &str) -> Result<Option<ClaimHolder>, Refusal>;
    fn delete(&self, artifact: &str, holder: &str) -> Result<(), Refusal>;
    /// The holder's deliberate transfer: the claim of `artifact` (held by this machine as `holder`) moves to machine
    /// `to` one epoch higher. Only the git adapter implements it.
    fn handoff(&self, _artifact: &str, _holder: &str, _to: &str) -> Result<ClaimHolder, Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
    /// A taker's move: the claim `from`, as the caller just read and judged it, becomes this machine's as `holder`
    /// one epoch higher. Two takers race on the ref's tip; the one origin rejects is told who won.
    fn take_over(
        &self,
        _artifact: &str,
        _holder: &str,
        _from: &ClaimHolder,
    ) -> Result<ClaimHolder, Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
}

/// How a machine's presence stands, as the machine that observes it judges it (`fgos_identity::presence`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Fresh,
    Stale,
    Retired,
    /// Never seen: nothing proves the machine alive or gone, so nothing takes its claims.
    Unknown,
}

impl Standing {
    /// Whether a claim of a machine standing so may be taken over.
    pub fn takeable(self) -> bool {
        matches!(self, Self::Stale | Self::Retired)
    }
}

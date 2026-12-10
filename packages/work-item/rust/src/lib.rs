//! The work item record: facts, status transitions, stages, layer-c names, write-time checks and the fold
//! from events to view state. The crate knows no Event Store, file system, clock or Identity: it reaches them
//! through the ports below, and the host wires the real ones. Contracts: `packages/work-item/contracts/`.

pub mod model;

/// Read side of the item set (ready list, dependency order, what-if, ...); filled by a later phase.
pub mod query {}

/// Render side (frontmatter and `plans/backlog.md` from the store); filled by a later phase.
pub mod render {}

use std::collections::BTreeMap;

pub use model::event::Event;
pub use model::refusal::Refusal;
pub use model::stage::StageDecl;

/// The Event Store stream of work-item events, as the crate needs it.
pub trait ItemLog {
    /// Append one event; returns its sequence in the stream.
    fn append(&self, event: &Event) -> Result<u64, Refusal>;
    /// Every event after `sequence` (exclusive), in order, with its sequence.
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal>;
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
    pub base: String,
    pub claim_ref: String,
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
}

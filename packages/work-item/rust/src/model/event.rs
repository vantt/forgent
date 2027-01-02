//! Event payloads of the work-item stream, as `work-item-events.v1.json` defines them. A nullable field is
//! `Option<Option<_>>`: absent leaves the fact alone, `null` clears it.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::text::{CreatedText, Section, SectionChange};
use super::value::ValueFacts;

/// The base version no target ever holds: an append and a text copy carry it, so they compete with no write. A fold
/// that does not know them drops them; this one adds them and leaves the version where it is.
pub const NEVER_BASE: &str = "never";

pub(crate) fn nullable<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Writer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, rename = "sessionId", skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    pub handle: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persona: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pane: Option<String>,
    pub machine: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

/// What every event carries besides its facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub writer: Writer,
    #[serde(rename = "baseVersion")]
    /// The idempotency key of the last accepted event on the target when the writer read it; empty before the first.
    pub base_version: String,
    #[serde(rename = "idempotencyKey")]
    pub idempotency_key: String,
    pub at: String,
    /// The claim epoch of the artifact the writer saw when it wrote a status fact (absent when the artifact had
    /// no claim). The fold holds a fact written under an older epoch than the artifact's current one out of the
    /// view when its writer's machine is not the current holder.
    #[serde(
        default,
        rename = "claimEpoch",
        skip_serializing_if = "Option::is_none"
    )]
    pub claim_epoch: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source: Vec<String>,
    #[serde(default, rename = "dependsOn", skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(
        default,
        rename = "discoveredFrom",
        skip_serializing_if = "Option::is_none"
    )]
    pub discovered_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(
        default,
        rename = "mergedInto",
        skip_serializing_if = "Option::is_none"
    )]
    pub merged_into: Option<String>,
    /// Held `waits-for` edges: they order like `dependsOn` (plan 261220-1731, D5).
    #[serde(default, rename = "waitsFor", skip_serializing_if = "Vec::is_empty")]
    pub waits_for: Vec<String>,
    /// Held `related` edges: they group and never order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<String>,
    /// The older row this one replaces; never orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    /// Edges the machine or a person proposed: they carry their evidence and change nothing until accepted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proposed: Vec<ProposedEdge>,
    /// The one-line reason of a held edge, where one was given.
    #[serde(
        default,
        rename = "edgeEvidence",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub edge_evidence: Vec<EdgeNote>,
}

/// A relation waiting for a person or agent to keep or drop it, with the digest of both rows' text when it was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedEdge {
    pub relation: String,
    pub to: String,
    pub evidence: String,
    #[serde(rename = "pairDigest")]
    pub pair_digest: String,
}

/// Why a held edge exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeNote {
    pub relation: String,
    pub to: String,
    pub evidence: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub source: String,
    #[serde(default, rename = "legacyId", skip_serializing_if = "Option::is_none")]
    pub legacy_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Created {
    pub id: String,
    pub title: String,
    pub domain: String,
    #[serde(rename = "workType")]
    pub work_type: String,
    pub priority: String,
    pub area: String,
    pub status: String,
    #[serde(default, rename = "statusB", skip_serializing_if = "Option::is_none")]
    pub status_b: Option<String>,
    #[serde(default, rename = "statusC", skip_serializing_if = "Option::is_none")]
    pub status_c: Option<String>,
    #[serde(rename = "statusCategory")]
    pub status_category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    #[serde(
        default,
        rename = "workflowDigest",
        skip_serializing_if = "Option::is_none"
    )]
    pub workflow_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, rename = "goalRank", skip_serializing_if = "Option::is_none")]
    pub goal_rank: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<String>,
    #[serde(
        default,
        rename = "parkReason",
        skip_serializing_if = "Option::is_none"
    )]
    pub park_reason: Option<String>,
    #[serde(default, rename = "notBefore", skip_serializing_if = "Option::is_none")]
    pub not_before: Option<String>,
    #[serde(default, rename = "waitingOn", skip_serializing_if = "Option::is_none")]
    pub waiting_on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    pub created: String,
    #[serde(default, rename = "createdBy", skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// The row's text as it is created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<CreatedText>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusSet {
    pub id: String,
    pub status: String,
    #[serde(default, rename = "statusB", skip_serializing_if = "Option::is_none")]
    pub status_b: Option<String>,
    #[serde(default, rename = "statusC", skip_serializing_if = "Option::is_none")]
    pub status_c: Option<String>,
    #[serde(rename = "statusCategory")]
    pub status_category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(
        default,
        rename = "parkReason",
        skip_serializing_if = "Option::is_none"
    )]
    pub park_reason: Option<String>,
    #[serde(
        default,
        rename = "notBefore",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub not_before: Option<Option<String>>,
    #[serde(
        default,
        rename = "waitingOn",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub waiting_on: Option<Option<String>>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageSet {
    pub id: String,
    pub stage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    #[serde(
        default,
        rename = "workflowDigest",
        skip_serializing_if = "Option::is_none"
    )]
    pub workflow_digest: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerCSet {
    pub id: String,
    #[serde(rename = "statusC")]
    pub status_c: String,
    #[serde(default, rename = "statusB", skip_serializing_if = "Option::is_none")]
    pub status_b: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkChange {
    pub id: String,
    pub relation: String,
    pub target: String,
    /// A proposed edge: recorded with its evidence and pair digest, held by nothing until a later held add.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proposed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    #[serde(
        default,
        rename = "pairDigest",
        skip_serializing_if = "Option::is_none"
    )]
    pub pair_digest: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

impl LinkChange {
    /// A plain held link change: no proposal, no evidence.
    pub fn held(id: &str, relation: &str, target: &str, envelope: Envelope) -> Self {
        Self {
            id: id.into(),
            relation: relation.into(),
            target: target.into(),
            proposed: false,
            evidence: None,
            pair_digest: None,
            envelope,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalListSet {
    pub id: String,
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub goal: Option<Option<String>>,
    #[serde(
        default,
        rename = "goalRank",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub goal_rank: Option<Option<u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(
        default,
        rename = "strategicTheme",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub strategic_theme: Option<Option<String>>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CeilingSet {
    pub id: String,
    pub ceiling: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

/// What the owner wants done with an item: a word of the vocabulary's `intents` and whose word it is (`owner`). When
/// it was said and who wrote it down are the event's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub word: String,
    pub by: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactsSet {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, rename = "workType", skip_serializing_if = "Option::is_none")]
    pub work_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    #[serde(
        default,
        rename = "parkReason",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub park_reason: Option<Option<String>>,
    #[serde(
        default,
        rename = "notBefore",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub not_before: Option<Option<String>>,
    #[serde(
        default,
        rename = "waitingOn",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub waiting_on: Option<Option<String>>,
    /// The value facts (mission, tier, effort, risk, Done-when facet) this event sets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Box<ValueFacts>>,
    /// The machine pin (hard) and preference (soft) of the row: `Some(None)` clears one.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub host: Option<Option<String>>,
    #[serde(
        default,
        rename = "preferHost",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub prefer_host: Option<Option<String>>,
    /// The owner's intent on the row: `Some(None)` clears it.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub intent: Option<Option<Intent>>,
    /// Whole sections of the row's text, each with the text it replaces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<BTreeMap<Section, SectionChange>>,
    /// A note added after the notes the row holds.
    #[serde(
        default,
        rename = "noteAppend",
        skip_serializing_if = "Option::is_none"
    )]
    pub note_append: Option<String>,
    /// `text` is the one-time copy of a row's old file: it applies only where the row has no text yet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copied: bool,
    #[serde(flatten)]
    pub envelope: Envelope,
}

/// Paths a plan's phase may write beyond its footprint, added or taken back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widen {
    pub op: WidenOp,
    pub phase: String,
    pub paths: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidenOp {
    Add,
    Withdraw,
}

/// The pin and the preference of a plan or discussion, set or cleared (`Some(None)`), and the widens of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactHostSet {
    #[serde(rename = "ref")]
    pub artifact: String,
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub host: Option<Option<String>>,
    #[serde(
        default,
        rename = "preferHost",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub prefer_host: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widen: Option<Widen>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Imported {
    pub target: String,
    pub source: String,
    /// The rendered fields the file changed, by rendered name, plus `stage`/`step`/`statusCategory` when this
    /// import creates the item: the door derives those, the file never says them.
    pub fields: BTreeMap<String, Value>,
    #[serde(default, rename = "blobSha", skip_serializing_if = "Option::is_none")]
    pub blob_sha: Option<String>,
    #[serde(default, rename = "legacyId", skip_serializing_if = "Option::is_none")]
    pub legacy_id: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactStatusSet {
    #[serde(rename = "ref")]
    pub artifact: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifts: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

/// A take other than the order's advice (VO-D5): the item the owner lens put first for the take's stage, the item the
/// claimed artifact answers instead, and the taker's reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deviation {
    pub advised: String,
    pub chosen: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactClaimSet {
    #[serde(rename = "ref")]
    pub artifact: String,
    pub holder: String,
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, rename = "claimRef", skip_serializing_if = "Option::is_none")]
    pub claim_ref: Option<String>,
    /// The claim ref's epoch when the take was recorded; absent on a fact recorded before epochs (reads as 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epoch: Option<u64>,
    /// The claim's own id, the commit that made it; absent on a fact recorded before claim ids.
    #[serde(default, rename = "claimId", skip_serializing_if = "Option::is_none")]
    pub claim_id: Option<String>,
    /// Set only when the take differs from the owner lens's advice; `--advance` and `--release` record none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deviation: Option<Deviation>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactClaimReleased {
    #[serde(rename = "ref")]
    pub artifact: String,
    pub holder: String,
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(flatten)]
    pub envelope: Envelope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Event {
    #[serde(rename = "work-item.created")]
    Created(Box<Created>),
    #[serde(rename = "work-item.status-set")]
    StatusSet(StatusSet),
    #[serde(rename = "work-item.stage-set")]
    StageSet(StageSet),
    #[serde(rename = "work-item.layer-c-set")]
    LayerCSet(LayerCSet),
    #[serde(rename = "work-item.link-added")]
    LinkAdded(LinkChange),
    #[serde(rename = "work-item.link-removed")]
    LinkRemoved(LinkChange),
    #[serde(rename = "work-item.goal-list-set")]
    GoalListSet(GoalListSet),
    #[serde(rename = "work-item.ceiling-set")]
    CeilingSet(CeilingSet),
    #[serde(rename = "work-item.facts-set")]
    FactsSet(FactsSet),
    #[serde(rename = "work-item.imported")]
    Imported(Imported),
    #[serde(rename = "work-item.artifact-status-set")]
    ArtifactStatusSet(ArtifactStatusSet),
    #[serde(rename = "work-item.artifact-claim-set")]
    ArtifactClaimSet(ArtifactClaimSet),
    #[serde(rename = "work-item.artifact-claim-released")]
    ArtifactClaimReleased(ArtifactClaimReleased),
    #[serde(rename = "work-item.artifact-host-set")]
    ArtifactHostSet(ArtifactHostSet),
}

impl Event {
    /// The item id or artifact ref the event is about.
    pub fn target(&self) -> &str {
        match self {
            Event::Created(e) => &e.id,
            Event::StatusSet(e) => &e.id,
            Event::StageSet(e) => &e.id,
            Event::LayerCSet(e) => &e.id,
            Event::LinkAdded(e) | Event::LinkRemoved(e) => &e.id,
            Event::GoalListSet(e) => &e.id,
            Event::CeilingSet(e) => &e.id,
            Event::FactsSet(e) => &e.id,
            Event::Imported(e) => &e.target,
            Event::ArtifactStatusSet(e) => &e.artifact,
            Event::ArtifactClaimSet(e) => &e.artifact,
            Event::ArtifactClaimReleased(e) => &e.artifact,
            Event::ArtifactHostSet(e) => &e.artifact,
        }
    }

    /// Whether the event is a note append or a text copy: outside the version chain of its target.
    pub fn is_append(&self) -> bool {
        matches!(self, Event::FactsSet(e) if e.envelope.base_version == NEVER_BASE
            && (e.note_append.is_some() || (e.copied && e.text.is_some())))
    }

    pub fn envelope(&self) -> &Envelope {
        match self {
            Event::Created(e) => &e.envelope,
            Event::StatusSet(e) => &e.envelope,
            Event::StageSet(e) => &e.envelope,
            Event::LayerCSet(e) => &e.envelope,
            Event::LinkAdded(e) | Event::LinkRemoved(e) => &e.envelope,
            Event::GoalListSet(e) => &e.envelope,
            Event::CeilingSet(e) => &e.envelope,
            Event::FactsSet(e) => &e.envelope,
            Event::Imported(e) => &e.envelope,
            Event::ArtifactStatusSet(e) => &e.envelope,
            Event::ArtifactClaimSet(e) => &e.envelope,
            Event::ArtifactClaimReleased(e) => &e.envelope,
            Event::ArtifactHostSet(e) => &e.envelope,
        }
    }
}

//! The registry as the fold leaves it: topics and docs by id in first-registered order, and the locate decisions
//! recorded per capture. It serializes to the view shape the readers already know (camelCase keys, `lineage: null`).

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TopicStatus {
    #[default]
    Active,
    Retired,
}

/// Where a topic came from. Each field is set by the event that names it and kept after.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Lineage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renamed_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_from: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Topic {
    pub topic_id: String,
    pub purpose_slug: String,
    /// Kept as given; the slug when none was given.
    pub purpose_title: Value,
    pub entities: Vec<Value>,
    pub status: TopicStatus,
    pub lineage: Option<Lineage>,
    pub created_at: String,
    pub updated_at: String,
}

/// A doc's lifecycle. A doc is live while it is neither retired nor superseded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lifecycle {
    #[default]
    Reserved,
    Provisional,
    Active,
    Superseded,
    Retired,
}

impl Lifecycle {
    pub const ALL: [Lifecycle; 5] = [
        Lifecycle::Reserved,
        Lifecycle::Provisional,
        Lifecycle::Active,
        Lifecycle::Superseded,
        Lifecycle::Retired,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Lifecycle::Reserved => "reserved",
            Lifecycle::Provisional => "provisional",
            Lifecycle::Active => "active",
            Lifecycle::Superseded => "superseded",
            Lifecycle::Retired => "retired",
        }
    }

    pub fn parse(text: &str) -> Option<Lifecycle> {
        Lifecycle::ALL.into_iter().find(|l| l.as_str() == text)
    }

    /// Still the authoritative occupant of its slot: the one liveness rule every reader shares.
    pub fn is_live(self) -> bool {
        !matches!(self, Lifecycle::Retired | Lifecycle::Superseded)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Doc {
    pub doc_id: String,
    pub topic_id: String,
    pub role: String,
    pub framework: String,
    pub mode: String,
    pub doc_lifecycle: Lifecycle,
    pub current_path: String,
    pub aliases: Vec<Value>,
    pub source_capture_ids: Vec<Value>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
}

/// One locate candidate as the writer judged it; `section` and `why_not` are kept as given.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Candidate {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_not: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Handling {
    Updated,
    Unaffected,
    TooCommon,
}

impl Handling {
    pub const ALL: [Handling; 3] = [Handling::Updated, Handling::Unaffected, Handling::TooCommon];

    pub fn as_str(self) -> &'static str {
        match self {
            Handling::Updated => "updated",
            Handling::Unaffected => "unaffected",
            Handling::TooCommon => "too-common",
        }
    }
}

/// How the writer handled one literal hit of the locate answer. Completeness is the writer's claim.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mention {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<Value>,
    pub missed_by_search: bool,
    pub handling: Handling,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Value>,
}

/// The locate result a write carries: the query run, why each candidate does not carry the claim, and the
/// `places` and `mentions` the writer recorded. An empty candidate list is valid: the query records that nothing
/// was found.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Locate {
    pub query: String,
    pub candidates: Vec<Candidate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub places: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions: Option<Vec<Mention>>,
}

/// A capture that grew an existing doc.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attest {
    pub doc_id: String,
    /// Always `grow`.
    pub decision: &'static str,
    pub locate: Locate,
    pub ts: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HandoffDecision {
    Create,
    NoPlace,
}

/// A claim no existing doc carries, handed to an admission request item with its material.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Handoff {
    pub request_id: String,
    pub claim: String,
    pub material: String,
    pub decision: HandoffDecision,
    pub locate: Locate,
    pub ts: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub topics: IndexMap<String, Topic>,
    pub docs: IndexMap<String, Doc>,
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub attests_by_capture: IndexMap<String, Vec<Attest>>,
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub handoffs_by_capture: IndexMap<String, Vec<Handoff>>,
}

impl View {
    /// The active docs of one slot, in registration order.
    pub fn active_docs<'a>(
        &'a self,
        topic_id: &'a str,
        role: &'a str,
    ) -> impl Iterator<Item = &'a Doc> {
        self.docs.values().filter(move |d| {
            d.topic_id == topic_id && d.role == role && d.doc_lifecycle == Lifecycle::Active
        })
    }

    /// The doc of a slot as the lifecycle verbs name it: the slot's first live doc, else its first doc.
    pub fn slot_doc(&self, topic_id: &str, role: &str) -> Option<&Doc> {
        let mut slot = self
            .docs
            .values()
            .filter(move |d| d.topic_id == topic_id && d.role == role);
        let first = slot.next()?;
        if first.doc_lifecycle.is_live() {
            return Some(first);
        }
        Some(slot.find(|d| d.doc_lifecycle.is_live()).unwrap_or(first))
    }
}

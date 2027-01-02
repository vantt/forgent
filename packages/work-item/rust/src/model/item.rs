//! The item record and the artifact record as the fold builds them.

use serde::{Deserialize, Serialize};

use super::event::{Intent, Links, Origin};
use super::value::ValueRecord;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub domain: String,
    pub work_type: String,
    pub priority: String,
    pub area: String,
    /// Stored layer-a status; `doing` is never stored (see [`Item::effective_status`]).
    pub status: String,
    pub status_b: Option<String>,
    pub status_c: Option<String>,
    pub status_category: String,
    /// Last reason a status was set with (a return from review, a wait).
    pub reason: Option<String>,
    pub stage: Option<String>,
    pub step: Option<String>,
    pub workflow: Option<String>,
    pub workflow_digest: Option<String>,
    pub goal: Option<String>,
    pub goal_rank: Option<u64>,
    pub strategic_theme: Option<String>,
    pub reviewed: Option<String>,
    pub active: Option<bool>,
    /// A root stage, inclusive: the item does not go past it.
    pub ceiling: Option<String>,
    pub park_reason: Option<String>,
    pub not_before: Option<String>,
    pub waiting_on: Option<String>,
    pub links: Links,
    pub origin: Option<Origin>,
    pub created: String,
    pub created_by: Option<String>,
    /// Blob sha of the markdown last imported for this item.
    pub imported_blob: Option<String>,
    /// Mission, tier, effort, risk and the Done-when facet, each written with its evidence.
    #[serde(default)]
    pub value: ValueRecord,
    /// The machine the item is pinned to (hard: only that machine claims it, and a plan made from it inherits it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// The machine the item prefers (soft: admission waits for it while it is fresh and not busy, never refuses).
    #[serde(
        default,
        rename = "preferHost",
        skip_serializing_if = "Option::is_none"
    )]
    pub prefer_host: Option<String>,
    /// What the owner wants done with the item, in the owner's own word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<Intent>,
}

/// The priority an item holds (VO-D10): `P0` or none. P1-P3 are retired; an old event or file that names one folds to
/// none, and nothing in the store is rewritten.
pub fn held_priority(priority: &str) -> String {
    if priority == "P0" {
        priority.to_owned()
    } else {
        String::new()
    }
}

impl Item {
    /// An item with no fact yet, at the id it enters the record under: what an initial load fills in from the row
    /// file it reads.
    pub(crate) fn blank(id: &str) -> Item {
        Item {
            id: id.to_string(),
            title: String::new(),
            domain: String::new(),
            work_type: String::new(),
            priority: String::new(),
            area: String::new(),
            status: String::new(),
            status_b: None,
            status_c: None,
            status_category: String::new(),
            reason: None,
            stage: None,
            step: None,
            workflow: None,
            workflow_digest: None,
            goal: None,
            goal_rank: None,
            strategic_theme: None,
            reviewed: None,
            active: None,
            ceiling: None,
            park_reason: None,
            not_before: None,
            waiting_on: None,
            links: Links::default(),
            origin: None,
            created: String::new(),
            created_by: None,
            imported_blob: None,
            value: ValueRecord::default(),
            host: None,
            prefer_host: None,
            intent: None,
        }
    }

    /// `doing` is what a `todo` item is while an agent holds it; it is derived, never written.
    pub fn effective_status(&self, claimed: bool) -> &str {
        if claimed && self.status == "todo" {
            "doing"
        } else {
            &self.status
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub holder: String,
    pub host: String,
    pub base: Option<String>,
    pub claim_ref: Option<String>,
    /// The claim's generation; a claim recorded before epochs reads as 0.
    #[serde(default)]
    pub epoch: u64,
    /// The claim's own id, the commit that made it: the epoch restarts at 1 when an address is claimed again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artifact {
    pub address: String,
    pub status: Option<String>,
    pub reason: Option<String>,
    pub lifts: Option<String>,
    pub claim: Option<Claim>,
    pub imported_blob: Option<String>,
    /// The pin and the hint of a plan or discussion, as of an item (see [`Item::host`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(
        default,
        rename = "preferHost",
        skip_serializing_if = "Option::is_none"
    )]
    pub prefer_host: Option<String>,
    /// The paths a plan's phases hold beyond their footprint: every add not withdrawn since.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub widens: Vec<LiveWiden>,
}

/// One live widened path of a phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveWiden {
    pub phase: String,
    pub path: String,
    pub reason: String,
}

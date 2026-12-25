//! Refusals carry a reason code from `work-item-refusals.v1.json` and the fields that contract lists.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;

pub mod code {
    pub const STALE_BASE_VERSION: &str = "stale-base-version";
    pub const REPLAYED_KEY: &str = "replayed-key";
    pub const TRANSITION_NOT_ALLOWED: &str = "transition-not-allowed";
    pub const UNKNOWN_ITEM: &str = "unknown-item";
    pub const UNKNOWN_LAYER_C: &str = "unknown-layer-c";
    pub const STAGE_NOT_DERIVABLE: &str = "stage-not-derivable";
    pub const CYCLE: &str = "cycle";
    pub const HAND_WRITTEN_STAGE: &str = "hand-written-stage";
    pub const CLAIM_NOT_HELD: &str = "claim-not-held";
    pub const UNKNOWN_DOMAIN: &str = "unknown-domain";
    pub const UNKNOWN_WORK_TYPE: &str = "unknown-work-type";
    pub const INVALID_CEILING: &str = "invalid-ceiling";
    pub const WRITER_UNRESOLVED: &str = "writer-unresolved";
    pub const NOT_PROPOSED: &str = "not-proposed";
    pub const NOT_A_GOAL: &str = "not-a-goal";
    pub const STRATEGIC_THEME_UNKNOWN: &str = "strategic-theme-unknown";
    pub const VALUE_FACT_UNKNOWN: &str = "value-fact-unknown";
    pub const VALUE_FACT_EVIDENCE_REQUIRED: &str = "value-fact-evidence-required";
    pub const VALUE_FACT_ON_GOAL: &str = "value-fact-on-goal";
    pub const FACET_NEEDS_GOAL: &str = "facet-needs-goal";
    pub const LIFTS_NOT_CHECKABLE: &str = "lifts-not-checkable";

    /// Every code the model owns: the contract's codes minus the pass-through ones and the door's own
    /// (`both-sides-changed`, `held-claimed`, `held-other-machine`). `writer-unresolved` is listed but built by the door.
    pub const ALL: [&str; 21] = [
        STALE_BASE_VERSION,
        REPLAYED_KEY,
        TRANSITION_NOT_ALLOWED,
        UNKNOWN_ITEM,
        UNKNOWN_LAYER_C,
        STAGE_NOT_DERIVABLE,
        CYCLE,
        HAND_WRITTEN_STAGE,
        CLAIM_NOT_HELD,
        UNKNOWN_DOMAIN,
        UNKNOWN_WORK_TYPE,
        INVALID_CEILING,
        WRITER_UNRESOLVED,
        NOT_PROPOSED,
        NOT_A_GOAL,
        STRATEGIC_THEME_UNKNOWN,
        VALUE_FACT_UNKNOWN,
        VALUE_FACT_EVIDENCE_REQUIRED,
        VALUE_FACT_ON_GOAL,
        FACET_NEEDS_GOAL,
        LIFTS_NOT_CHECKABLE,
    ];
}

/// The embedded refusal contract, so a test can hold every code and its fields to it.
pub const CONTRACT: &str = include_str!("../../../contracts/work-item-refusals.v1.json");

#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub code: String,
    pub carries: BTreeMap<String, Value>,
}

impl Refusal {
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_string(),
            carries: BTreeMap::new(),
        }
    }

    pub fn with(mut self, field: &str, value: impl Into<Value>) -> Self {
        self.carries.insert(field.to_string(), value.into());
        self
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code)?;
        for (key, value) in &self.carries {
            write!(f, " {key}={value}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Refusal {}

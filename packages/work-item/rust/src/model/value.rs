//! The value facts of an item: mission, tier, effort and risk, each written once with its evidence and its writer
//! kind, and the Done-when facet a goal member carries. The order reads them (VO-D1); this file owns their sets and
//! the checks a write passes. Nothing here reads a file or another crate.

use serde::{Deserialize, Serialize};

use super::event::nullable;
use super::refusal::{code, Refusal};

/// What the item serves: a project or a workflow outside fgOS (#1 and #2, equal), or fgOS itself (#3).
pub const MISSIONS: [&str; 3] = ["project", "workflow", "self"];
/// The product priority order of `product-priority-order`, first is most valuable.
pub const TIERS: [&str; 4] = ["ship-faster", "release-humans", "dod", "polish"];
/// Effort, smaller first.
pub const EFFORTS: [&str; 3] = ["S", "M", "L"];
/// Risk, lower first; it only brakes.
pub const RISKS: [&str; 3] = ["low", "medium", "high"];
/// Who wrote a fact: a person or agent through `backlog set`, or the decide component.
pub const SOURCES: [&str; 2] = ["set", "decide"];

/// One judged fact with the evidence it was written with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
    pub value: String,
    pub evidence: String,
    pub source: String,
}

/// The value facts an item holds, as the fold builds them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueRecord {
    pub mission: Option<Fact>,
    pub tier: Option<Fact>,
    pub effort: Option<Fact>,
    pub risk: Option<Fact>,
    #[serde(rename = "doneWhenFacet")]
    pub done_when_facet: Option<String>,
}

/// The value facts one event sets: an absent field leaves the fact alone; a facet of `null` clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueFacts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<Fact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<Fact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Fact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<Fact>,
    #[serde(
        default,
        rename = "doneWhenFacet",
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub done_when_facet: Option<Option<String>>,
}

impl ValueRecord {
    /// Applies one event's facts: a fact replaces an earlier one of its field.
    pub fn apply(&mut self, facts: &ValueFacts) {
        for (slot, new) in [
            (&mut self.mission, &facts.mission),
            (&mut self.tier, &facts.tier),
            (&mut self.effort, &facts.effort),
            (&mut self.risk, &facts.risk),
        ] {
            if new.is_some() {
                slot.clone_from(new);
            }
        }
        if let Some(facet) = &facts.done_when_facet {
            self.done_when_facet.clone_from(facet);
        }
    }
}

impl ValueFacts {
    /// Whether the event sets nothing.
    pub fn is_empty(&self) -> bool {
        *self == ValueFacts::default()
    }

    fn judged(&self) -> [(&'static str, &Option<Fact>, &'static [&'static str]); 4] {
        [
            ("mission", &self.mission, &MISSIONS),
            ("tier", &self.tier, &TIERS),
            ("effort", &self.effort, &EFFORTS),
            ("risk", &self.risk, &RISKS),
        ]
    }
}

/// A write of value facts on item `id` of `work_type` whose goal after the write is `goal`: no fact on a goal item;
/// each value in its set (`value-fact-unknown`); each fact with evidence and a known source; a facet only on a row
/// that serves a goal.
pub fn check_value_facts(
    id: &str,
    work_type: &str,
    goal: Option<&str>,
    facts: &ValueFacts,
) -> Result<(), Refusal> {
    if work_type == "goal" {
        return Err(Refusal::new(code::VALUE_FACT_ON_GOAL).with("id", id));
    }
    for (field, fact, set) in facts.judged() {
        let Some(fact) = fact else { continue };
        if !set.contains(&fact.value.as_str()) {
            return Err(Refusal::new(code::VALUE_FACT_UNKNOWN)
                .with("field", field)
                .with("value", fact.value.as_str()));
        }
        if !SOURCES.contains(&fact.source.as_str()) {
            return Err(Refusal::new(code::VALUE_FACT_UNKNOWN)
                .with("field", "fact-source")
                .with("value", fact.source.as_str()));
        }
        if fact.evidence.trim().is_empty() {
            return Err(Refusal::new(code::VALUE_FACT_EVIDENCE_REQUIRED).with("field", field));
        }
    }
    if matches!(&facts.done_when_facet, Some(Some(label)) if !label.is_empty()) && goal.is_none() {
        return Err(Refusal::new(code::FACET_NEEDS_GOAL).with("id", id));
    }
    Ok(())
}

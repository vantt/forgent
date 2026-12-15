//! The platform vocabulary of the work item, compiled in from `work-item-vocabulary.v2.json`: the root stage
//! list, the layer-a statuses with their categories, the transition table and the artifact kinds.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

const SOURCE: &str = include_str!("../../../contracts/work-item-vocabulary.v2.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    HolderOnly,
    ReasonRequired,
    PersonOnly,
    AfterLastStage,
    PlanClosed,
}

impl Condition {
    pub fn name(self) -> &'static str {
        match self {
            Condition::HolderOnly => "holder-only",
            Condition::ReasonRequired => "reason-required",
            Condition::PersonOnly => "person-only",
            Condition::AfterLastStage => "after-last-stage",
            Condition::PlanClosed => "plan-closed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Transition {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub condition: Option<Condition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LayerA {
    pub category: String,
    pub derived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactKind {
    pub address_pattern: String,
    pub statuses: Vec<String>,
    #[serde(default)]
    pub parked_requires: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vocabulary {
    pub root_stages: Vec<String>,
    pub layer_a_statuses: BTreeMap<String, LayerA>,
    pub transitions: Vec<Transition>,
    pub artifacts: BTreeMap<String, ArtifactKind>,
}

/// The vocabulary; the embedded document is validated by the `vocabulary` test.
pub fn vocabulary() -> &'static Vocabulary {
    static CELL: OnceLock<Vocabulary> = OnceLock::new();
    CELL.get_or_init(|| serde_json::from_str(SOURCE).expect("work-item-vocabulary.v2.json parses"))
}

impl Vocabulary {
    /// Position of a root stage in the closed list, `None` for a name outside it.
    pub fn stage_index(&self, stage: &str) -> Option<usize> {
        self.root_stages.iter().position(|s| s == stage)
    }

    pub fn transition(&self, from: &str, to: &str) -> Option<&Transition> {
        self.transitions
            .iter()
            .find(|t| t.from == from && t.to == to)
    }

    /// The category of a layer-a status: a name the vocabulary does not declare reads as `todo`.
    pub fn category(&self, status: &str) -> String {
        self.layer_a_statuses
            .get(status)
            .map_or_else(|| "todo".to_owned(), |a| a.category.clone())
    }
}

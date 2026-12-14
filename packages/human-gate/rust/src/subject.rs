//! What a gate is about: the subject `decide` judges.

use serde_json::Value;

/// Which guarded step the subject stands before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubjectKind {
    /// Accepting an item's context artifact (`contextApprove`).
    Context,
    /// Accepting an item's plan before it is materialized (`validateApprove`).
    Plan,
}

impl SubjectKind {
    /// The kind a skill gate name stands for, if it names one.
    pub fn from_gate(gate: &str) -> Option<Self> {
        match gate {
            "contextApprove" => Some(Self::Context),
            "validateApprove" => Some(Self::Plan),
            _ => None,
        }
    }
}

/// The facts of the Work item a gate is about, as the Work view holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkFacts {
    pub title: String,
    pub description: String,
    pub size: Option<String>,
    pub footprint: Vec<String>,
}

impl WorkFacts {
    /// Reads the facts from one item of the Work view. A field of the wrong type reads as absent.
    pub fn from_item(item: &Value) -> Self {
        Self {
            title: text(&item["title"]),
            description: text(&item["description"]),
            size: item["size"].as_str().map(str::to_owned),
            footprint: strings(&item["footprint"]),
        }
    }
}

/// One child the plan will materialize: only its string fields count.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChildSpec {
    pub title: Option<String>,
    pub verify: Option<String>,
    pub action: Option<String>,
    pub footprint: Vec<String>,
}

impl ChildSpec {
    /// Reads the child specs of a plan. Anything but an array of objects contributes nothing.
    pub fn list_from(value: &Value) -> Vec<Self> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter(|child| child.is_object())
            .map(|child| Self {
                title: child["title"].as_str().map(str::to_owned),
                verify: child["verify"].as_str().map(str::to_owned),
                action: child["action"].as_str().map(str::to_owned),
                footprint: strings(&child["footprint"]),
            })
            .collect()
    }
}

/// The subject of one gate decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub kind: SubjectKind,
    pub work: Option<WorkFacts>,
    /// The context artifact's text (`Context`).
    pub artifact_text: Option<String>,
    /// The plan's text (`Plan`).
    pub plan_text: Option<String>,
    pub child_specs: Vec<ChildSpec>,
    /// The session's own cost verdict (`Plan`): only exactly `REVERSIBLE` lets the gate pass.
    pub cost: Option<String>,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

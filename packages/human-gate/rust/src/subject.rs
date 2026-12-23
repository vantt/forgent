//! What a gate is about: the subject the door decides, asks about and requires a grant for.
//!
//! A subject is its kind, its ref (`work:<id>[#<gate>]` or `case:<run>#<step>`), the facts of the action (paths it
//! writes and deletes, capabilities, reach outside the worktree, size), a digest when it is digest-bound, and the
//! reasons a caller raises. The policy's `hint` (the item's size, the gated artifact, the session's cost verdict, a
//! merge's approved scope) feeds the decision only and is never recorded; no code matches words in it.

use crate::Refusal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Which guarded step the subject stands before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SubjectKind {
    /// The retired context gate. Read from grants already recorded; no new subject takes it.
    Context,
    /// Accepting an item's plan before it is materialized (`validateApprove`).
    Plan,
    /// Merging a change: bound to the digest of the real diff.
    Merge,
    /// A guarded Workflow step: bound to the digest of the step's subject.
    WorkflowStep,
}

impl SubjectKind {
    /// The kind a skill gate name stands for, if it names one.
    pub fn from_gate(gate: &str) -> Option<Self> {
        (gate == "validateApprove").then_some(Self::Plan)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Context => "context",
            Self::Plan => "plan",
            Self::Merge => "merge",
            Self::WorkflowStep => "workflow-step",
        }
    }

    /// A digest-bound subject is covered only by a grant for the same digest.
    pub fn digest_bound(self) -> bool {
        matches!(self, Self::Merge | Self::WorkflowStep)
    }
}

/// The facts of the action, as declared before the work or read from the real diff at merge.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Facts {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub writes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deletes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside_reach: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_lines: Option<u64>,
}

/// The facts of the work item a gate is about, as its row in the work-item record holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkFacts {
    pub size: Option<String>,
    pub footprint: Vec<String>,
}

impl WorkFacts {
    /// Reads the facts from one row of the work-item record. A field it lacks, or of the wrong type, reads as absent.
    pub fn from_item(item: &Value) -> Self {
        Self {
            size: item["size"].as_str().map(str::to_owned),
            footprint: strings(&item["footprint"]),
        }
    }
}

/// The footprints of the children a plan will materialize, in order. Anything but an array of objects, or a
/// footprint that is not an array of strings, contributes nothing.
pub fn child_footprints(children: &Value) -> Vec<String> {
    children
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|child| strings(&child["footprint"]))
        .collect()
}

/// A set of path globs a caller says was approved before the action, and the text naming where it comes from (the
/// `approved-scope:<source>` reason a grant on it records). The door never reads its source: the host that supplies
/// a scope answers for it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovedScope {
    pub paths: Vec<String>,
    pub source: String,
}

/// What the policy reads besides the facts: the Work item's size, the plan, the session's cost verdict
/// and, for a merge, the approved scope. Never recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hint {
    pub work: Option<WorkFacts>,
    /// The plan's text (`Plan`).
    pub plan_text: Option<String>,
    /// The session's own cost verdict (`Plan`): only exactly `REVERSIBLE` lets the gate pass.
    pub cost: Option<String>,
    /// The scope approved before a merge (`Merge`): a high diff inside it that names each high class it touches
    /// runs alone.
    pub approved_scope: Option<ApprovedScope>,
}

/// The subject of one gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Subject {
    pub kind: SubjectKind,
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default)]
    pub facts: Facts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    #[serde(skip)]
    pub hint: Hint,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raise: Vec<String>,
}

impl Subject {
    /// A subject of `kind` for `reference` with no facts, digest or hint.
    pub fn new(kind: SubjectKind, reference: impl Into<String>) -> Self {
        Self {
            kind,
            reference: reference.into(),
            facts: Facts::default(),
            digest: None,
            hint: Hint::default(),
            raise: Vec::new(),
        }
    }

    /// Reads a subject of the contract's shape, refusing `subject-invalid` for an unknown field or kind or a ref of
    /// neither form.
    pub fn parse(value: &Value) -> Result<Self, Refusal> {
        let subject: Self = serde_json::from_value(value.clone())
            .map_err(|e| Refusal::new("subject-invalid", e.to_string()))?;
        if subject.kind == SubjectKind::Context {
            return Err(Refusal::new(
                "subject-invalid",
                "kind \"context\" is retired: there is no context gate",
            ));
        }
        if !ref_form(&subject.reference) {
            return Err(Refusal::new(
                "subject-invalid",
                format!(
                    "ref {:?} is neither work:<id>[#<gate>] nor case:<run>#<step>",
                    subject.reference
                ),
            ));
        }
        Ok(subject)
    }

    /// The subject as the log records it: without the hint.
    pub fn recorded(&self) -> Self {
        Self {
            hint: Hint::default(),
            ..self.clone()
        }
    }
}

/// A path segment of a ref: letters, digits, `.`, `_`, `-`, and not `.` or `..`.
fn segment(text: &str) -> bool {
    !text.is_empty()
        && text != "."
        && text != ".."
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// `work:<id>[#<gate>]` or `case:<run>#<step>`, each name one path segment.
pub fn ref_form(reference: &str) -> bool {
    let Some((kind, rest)) = reference.split_once(':') else {
        return false;
    };
    let (name, anchor) = match rest.split_once('#') {
        Some((name, anchor)) => (name, Some(anchor)),
        None => (rest, None),
    };
    segment(name)
        && match kind {
            "work" => anchor.is_none_or(segment),
            "case" => anchor.is_some_and(segment),
            _ => false,
        }
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

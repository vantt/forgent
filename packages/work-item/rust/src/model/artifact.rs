//! Artifact facts: the status of a plan, a plan's phase row and a discussion, with their transitions; claim
//! facts and the rule that a claim fact is written only by the door's claim path.
//!
//! The vocabulary lists the statuses of each artifact kind; the edges between them are the table below.

use serde_json::Value;

use super::refusal::{code, Refusal};
use super::view::View;
use super::vocabulary::vocabulary;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    Plan,
    Phase,
    Discussion,
}

impl ArtifactKind {
    fn key(self) -> &'static str {
        match self {
            ArtifactKind::Plan => "plan",
            ArtifactKind::Phase => "phase",
            ArtifactKind::Discussion => "discussion",
        }
    }
}

fn name_ok(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The kind an artifact address names, `None` for an address outside the vocabulary's formats.
pub fn kind_of(address: &str) -> Option<ArtifactKind> {
    if let Some(rest) = address.strip_prefix("plan:") {
        return match rest.split_once("#phase-") {
            Some((dir, id)) if name_ok(dir) && name_ok(id) => Some(ArtifactKind::Phase),
            None if name_ok(rest) => Some(ArtifactKind::Plan),
            _ => None,
        };
    }
    address
        .strip_prefix("discussion:")
        .filter(|id| name_ok(id))
        .map(|_| ArtifactKind::Discussion)
}

/// The edges between the statuses of each artifact kind.
fn allowed(kind: ArtifactKind, from: &str, to: &str) -> bool {
    let terminal_ok = matches!(from, "draft" | "ready" | "running" | "parked");
    match (kind, from, to) {
        (ArtifactKind::Discussion, "open", "paused" | "settled") => true,
        (ArtifactKind::Discussion, "paused", "open" | "settled") => true,
        (ArtifactKind::Discussion, _, _) => false,
        (_, "draft", "ready") | (_, "ready", "draft") | (_, "ready", "running") => true,
        (_, "running", "ready" | "done") => true,
        (_, _, "withdrawn") => terminal_ok,
        (ArtifactKind::Phase, "draft" | "ready" | "running", "parked") => true,
        (ArtifactKind::Phase, "parked", "draft" | "ready") => true,
        _ => false,
    }
}

fn refuse(from: &str, to: &str) -> Refusal {
    Refusal::new(code::TRANSITION_NOT_ALLOWED)
        .with("from", from)
        .with("to", to)
        .with("condition", Value::Null)
}

/// Write-time check of an artifact status change. `reason` and `lifts` are what the writer gave. A plan goes
/// `running` only with a claim fact in the view; `parked` needs a reason and a lifter. A first status may be any
/// the kind declares (an artifact enters the store at whatever status its file already has).
pub fn check_artifact_status(
    view: &View,
    address: &str,
    to: &str,
    reason: Option<&str>,
    lifts: Option<&str>,
) -> Result<(), Refusal> {
    let kind =
        kind_of(address).ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", address))?;
    let spec = &vocabulary().artifacts[kind.key()];
    let current = view.artifacts.get(address);
    let from = current.and_then(|a| a.status.as_deref());
    if !spec.statuses.iter().any(|s| s == to) {
        return Err(refuse(from.unwrap_or(""), to));
    }
    if let Some(from) = from {
        if !allowed(kind, from, to) {
            return Err(refuse(from, to));
        }
    }
    if to == "parked" {
        let given = |name: &str| match name {
            "reason" => reason.is_some_and(|r| !r.trim().is_empty()),
            _ => lifts.is_some_and(|l| !l.trim().is_empty()),
        };
        if let Some(missing) = spec.parked_requires.iter().find(|n| !given(n)) {
            return Err(
                refuse(from.unwrap_or(""), to).with("condition", format!("{missing}-required"))
            );
        }
    }
    if kind == ArtifactKind::Plan
        && to == "running"
        && current.and_then(|a| a.claim.as_ref()).is_none()
    {
        return Err(Refusal::new(code::CLAIM_NOT_HELD)
            .with("ref", address)
            .with("holder", Value::Null));
    }
    Ok(())
}

/// Where a write came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritePath {
    /// The door's claim path: it took or released the cross-machine claim ref first.
    Claim,
    /// Any other write path (set, import, ...).
    Other,
}

/// A claim fact is written only by the door's claim path; any other path is refused.
pub fn check_claim_fact_path(address: &str, holder: &str, path: WritePath) -> Result<(), Refusal> {
    match path {
        WritePath::Claim => Ok(()),
        WritePath::Other => Err(Refusal::new(code::CLAIM_NOT_HELD)
            .with("ref", address)
            .with("holder", holder)),
    }
}

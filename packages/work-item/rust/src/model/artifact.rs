//! Artifact facts: the status of a plan, a plan's phase row and a discussion; claim facts and the rule that a
//! claim fact is written only by the door's claim path.
//!
//! The vocabulary lists the statuses and the address pattern of each artifact kind. It declares no edges between
//! statuses, so any move between declared statuses is allowed; only the sourced rules below are enforced.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

use super::lifts::{lift_conditions, LIFTS_ACCEPTED};
use super::refusal::{code, Refusal};
use super::view::View;
use super::vocabulary::{vocabulary, Condition};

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

/// The kind an artifact address names, `None` for an address outside the vocabulary's address patterns.
pub fn kind_of(address: &str) -> Option<ArtifactKind> {
    static PATTERNS: OnceLock<Vec<(ArtifactKind, Regex)>> = OnceLock::new();
    PATTERNS
        .get_or_init(|| {
            [
                ArtifactKind::Plan,
                ArtifactKind::Phase,
                ArtifactKind::Discussion,
            ]
            .into_iter()
            .map(|kind| {
                let pattern = &vocabulary().artifacts[kind.key()].address_pattern;
                (kind, Regex::new(pattern).expect("addressPattern compiles"))
            })
            .collect()
        })
        .iter()
        .find(|(_, re)| re.is_match(address))
        .map(|(kind, _)| *kind)
}

fn refuse(from: &str, to: &str) -> Refusal {
    Refusal::new(code::TRANSITION_NOT_ALLOWED)
        .with("from", from)
        .with("to", to)
        .with("condition", Value::Null)
}

/// Write-time check of an artifact status change. `reason` and `lifts` are what the writer gave. A status the
/// kind does not declare is refused; between declared statuses any move is allowed (an artifact enters the store
/// at whatever status its file already has). A plan goes `running` only with a claim fact in the view; `parked`
/// needs a reason and a lifter, and an unmet one is refused with the `reason-required` condition. A lifter the
/// writer gives that nothing can check ([`lift_conditions`]) is refused `lifts-not-checkable`, on the first status
/// too. The other conditions are about a move: the artifact's first status is the fact its file already carries, so it is not checked
/// against the claim or the park facts the record does not hold yet.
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
    let from = current.and_then(|a| a.status.as_deref()).unwrap_or("");
    if !spec.statuses.iter().any(|s| s == to) {
        return Err(refuse(from, to));
    }
    if let Some(free) = lifts.filter(|l| to == "parked" && !l.trim().is_empty()) {
        if lift_conditions(free).is_none() {
            return Err(Refusal::new(code::LIFTS_NOT_CHECKABLE)
                .with("lifts", free)
                .with("accepted", LIFTS_ACCEPTED));
        }
    }
    if from.is_empty() {
        return Ok(());
    }
    if to == "parked" {
        let given = |name: &str| match name {
            "reason" => reason.is_some_and(|r| !r.trim().is_empty()),
            _ => lifts.is_some_and(|l| !l.trim().is_empty()),
        };
        if spec.parked_requires.iter().any(|n| !given(n)) {
            return Err(refuse(from, to).with("condition", Condition::ReasonRequired.name()));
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

//! What a grant allows, and whether it covers a subject.
//!
//! A frame is fixed when the door asks (or when the policy grants): the paths and capabilities the subject may
//! touch, the highest risk class it may carry, and for a digest-bound subject (merge, workflow step) the exact
//! digest. Paths match as `fgos-write-scope` matches a write scope, so there is one glob dialect.

use crate::subject::Subject;
use serde::{Deserialize, Serialize};

/// How risky a subject is, lowest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskClass {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Frame {
    /// Path globs every written or deleted path must match.
    pub paths: Vec<String>,
    /// Capabilities the subject may need.
    pub capabilities: Vec<String>,
    /// The highest risk class the frame covers.
    pub risk_class: RiskClass,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<String>,
    /// The digest a digest-bound subject must carry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
}

impl Frame {
    /// The frame of `subject` itself: exactly what it writes, deletes and needs, at its own risk class.
    pub fn of(subject: &Subject, risk_class: RiskClass) -> Self {
        let mut paths: Vec<String> = Vec::new();
        for path in subject.facts.writes.iter().chain(&subject.facts.deletes) {
            if !paths.contains(path) {
                paths.push(path.clone());
            }
        }
        Self {
            paths,
            capabilities: subject.facts.capabilities.clone(),
            risk_class,
            budget: None,
            digest: subject.digest.clone(),
        }
    }
}

/// Whether a frame covers a subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    Covered,
    /// Digest-bound, and the digests differ: the thing approved is not the thing about to run.
    Stale,
    /// A path, a capability or the risk class falls outside the frame.
    Outside,
}

/// Whether `frame` covers `subject`, whose risk class is `risk`. Equal digests always cover. A digest-bound subject
/// is covered only by an equal digest. Otherwise every written and deleted path must match a frame path, every
/// capability must be in the frame, and the subject's risk class must not be above the frame's.
pub fn coverage(frame: &Frame, subject: &Subject, risk: RiskClass) -> Coverage {
    let same_digest = matches!((&frame.digest, &subject.digest), (Some(a), Some(b)) if a == b);
    if same_digest {
        return Coverage::Covered;
    }
    if subject.kind.digest_bound() {
        return Coverage::Stale;
    }
    let facts = &subject.facts;
    let paths = facts
        .writes
        .iter()
        .chain(&facts.deletes)
        .all(|path| path_in(path, &frame.paths));
    let capabilities = facts
        .capabilities
        .iter()
        .all(|capability| frame.capabilities.contains(capability));
    if paths && capabilities && risk <= frame.risk_class {
        Coverage::Covered
    } else {
        Coverage::Outside
    }
}

/// Whether `path` matches one of `globs`, `.fgos/` paths included. A glob the write-scope grammar refuses matches
/// nothing, so a malformed frame never widens a grant.
pub fn path_in(path: &str, globs: &[String]) -> bool {
    globs.iter().any(|glob| {
        fgos_write_scope::matches_including_store(path.as_bytes(), std::slice::from_ref(glob))
            .unwrap_or(false)
    })
}

//! `fgos-human-gate` crate: the human gate door.
//!
//! The one authority that decides whether a guarded step needs a human (`decide`), records a question (`ask`), turns
//! a human answer into a grant (`grant`) and refuses a guarded step without one (`require`). It reaches its Event
//! Store stream only through [`log::GateLog`], the owner-question store only through [`ops::Asker`], and the clock
//! through [`ops::Clock`]; the host wires the adapters. Spec: `docs/platform/human-gate/spec.md`; contracts:
//! `packages/human-gate/contracts/`.

pub mod channel;
pub mod decide;
pub mod frame;
pub mod level;
pub mod log;
pub mod ops;
pub mod project;
pub mod risk;
pub mod subject;

use serde::Serialize;

/// A refusal: a stable code of `packages/human-gate/contracts/refusals.v1.json` (or one passed through from the
/// questions door or the Event Store), what happened, and the pending `q-` id a `consent-missing` or `ask-pending`
/// names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refusal {
    pub code: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<String>,
}

impl Refusal {
    pub fn new(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            detail: detail.into(),
            pending: None,
        }
    }

    /// The same refusal, naming the pending ask `id`.
    pub fn pending(self, id: &str) -> Self {
        Self {
            pending: Some(id.to_owned()),
            ..self
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for Refusal {}

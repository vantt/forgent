//! `fgos-human-gate` crate: the human gate door.
//!
//! The one authority that decides whether a guarded step needs a human. Spec: `docs/platform/human-gate/spec.md`.

pub mod decide;
pub mod level;
pub mod subject;

//! Workflow (`docs/platform/workflow/spec.md`): the guide and definition kernel, the case ledger and its projection,
//! reservations and route events, the bindings of a case's units, the playbook proposer, and the admission port the
//! execution engine asks. It sits above `fgos-execution` (T5 never imports Workflow) and below the host wiring, which
//! injects its admission port into the engine.
//!
//! The modules arrive one per job as the Node files they replace go: the definition kernel first, then the ledger
//! read side and projection, `workflow propose`, the ledger write side with the `advance` lock, the native admission
//! port and consent, and the case start, resume and unit hand-off.

pub mod admission;
pub mod bindings;
pub mod close;
pub mod definition;
pub mod digests;
pub mod gate;
pub mod handoff;
pub mod inherit;
pub mod ledger;
pub mod lock;
pub mod projection;
pub mod propose;
pub mod proposer;
pub mod records;
pub mod runtime;
pub mod start;
pub mod status;

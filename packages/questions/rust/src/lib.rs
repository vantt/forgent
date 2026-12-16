//! Owner questions: the store behind `fgos questions`. A question is asked, answered, acknowledged or
//! cancelled in one Event Store stream, with delivery tracked separately; every list folds that stream.
//!
//! The crate reaches the store only through the [`store::QuestionLog`] port (the host wires it to the
//! Event Store), the caller only through [`caller::CallerSource`], the clock, id mint, role rule and checkout head only
//! through [`facts::Facts`], and writes nothing but the per-machine
//! view `.fgos/cache/questions.json`. Spec: `docs/platform/questions/spec.md`; contracts:
//! `packages/questions/contracts/`.

pub mod caller;
pub mod facts;
pub mod free_text;
pub mod notifier;
pub mod record;
pub mod refcheck;
pub mod refusal;
pub mod shape;
pub mod store;
mod time;
pub mod usecase;

pub use refusal::Refusal;

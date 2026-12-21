//! Choice: one verb, `choose`, for judgments that pick one option from a small closed set.
//!
//! The use case ([`choose::choose`]) owns the request and answer types, short keys, clipping, answer validation,
//! `p_top` and `margin`, the per-kind threshold and the one decision record per call. A model sits behind the
//! [`ports::ChoiceModel`] port and the record behind [`ports::DecisionLog`]; neither is known here by name.
//! The Event Store adapter of the log is the crate `fgos-choice-event-log`; the model adapter is `fgos-choice-clef`.
//! Spec: `docs/platform/choice/spec.md`.

pub mod choose;
pub mod kinds;
pub mod ports;
pub mod types;
pub mod validate;

#[cfg(feature = "testing")]
pub mod testing;

pub use choose::choose;
pub use ports::{ChoiceModel, DecisionLog, LogError, ModelError};
pub use types::{
    Answered, AnsweredRecord, ChooseRequest, Outcome, Question, QuestionRecord, RawAnswer,
    WireQuestion,
};

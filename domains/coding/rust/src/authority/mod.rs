//! `fgos coding authority`: the component authority model, the `locate` lookup over it, the `render` of its ownership
//! views, the layering `check` and the `declare` of a row, with the verb that projects a call onto them (`verb`).
//!
//! The model is the set of YAML files of the project's `authority.modelDir` (`model_dir`); `model` loads them through
//! `fgos-yaml-doc` into typed rows, `locate` ranks rows against a sentence describing work (by text; a caller that
//! searched the component rows by meaning hands its result to `rank_components_by_meaning`) and `render` writes
//! the generated blocks of the platform docs.

pub mod check;
pub mod declare;
pub(crate) mod git;
pub mod locate;
pub mod model;
pub mod model_dir;
pub mod render;
mod rows;
mod score;
pub use score::rules as score_rules;
pub mod verb;

pub use declare::{
    declare, Approvals, DecisionState, DeclareRequest, Declared, Kind, QuestionState, Refusal,
};
pub use locate::{fold, locate, rank_components_by_meaning, Match, MatchKind, MatchedOn};
pub use model::{
    Component, Contract, Coverage, Door, DoorPath, Layering, LayeringValue, Layers, Model,
    ModelError, Port,
};

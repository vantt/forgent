//! The record and its rules. Each file owns one rule set; `view` folds events into the state the rest reads.

pub mod artifact;
pub mod checks;
pub mod edges;
pub mod event;
pub mod item;
pub mod kept;
pub mod layer;
pub mod lifts;
pub mod refusal;
pub mod stage;
pub mod text;
pub mod transition;
pub mod value;
pub mod view;
pub mod vocabulary;

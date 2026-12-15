//! `fgos-work-state` crate.
//!
//! The Rust reader of the Work view (`WorkSource`) and its typed data.

mod event_reader;
pub mod work_source;
pub use work_source::{
    LearningChannelData, MissingOutcomeNagData, OutcomeEntry, SettlementChannelData,
    WorkEntropySignals, WorkOutcomesReport, WorkSource, DOMAIN_ENTRY_STAGES_JSON, FINAL_STATUSES,
};

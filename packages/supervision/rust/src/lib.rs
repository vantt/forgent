//! Supervision: the portfolio reader, event queue, watcher, wake door, supervisor verbs, discussion
//! source and plan-file guards of the project supervisor (the land door is `fgos-land`). Each module is filled by its own phase.
#![forbid(unsafe_code)]

pub mod discussion_source;
pub mod fast_lane;
pub mod keeper;
pub mod notify;
pub mod pending;
pub mod plan_guard;
pub mod portfolio;
pub mod portfolio_verdict;
pub mod pull_notice;
pub mod pull_order;
pub mod queue;
pub mod sources;
pub mod standing_order_source;
pub mod supervisor;
pub mod wake;
pub mod watcher;

//! Supervision: the portfolio reader, event queue, watcher, wake door, supervisor verbs, discussion
//! source and landing use case of the project supervisor. Each module is filled by its own phase.
#![forbid(unsafe_code)]

pub mod discussion_source;
pub mod fast_lane;
pub mod keeper;
pub mod land;
pub mod notify;
pub mod pending;
pub mod plan_guard;
pub mod portfolio;
pub mod portfolio_verdict;
pub mod queue;
pub mod sources;
pub mod standing_order_source;
pub mod supervisor;
pub mod wake;
pub mod watcher;

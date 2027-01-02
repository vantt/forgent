//! Supervision: the portfolio reader, event queue, watcher, wake door, supervisor verbs, discussion
//! source and plan-file guards of the project supervisor (the land door is `fgos-land`). Each module is filled by its own phase.
//!
//! The watcher and keeper run as rows of the scheduler's job table (`packages/scheduler/contracts/job-table.v1.json`,
//! `docs/platform/scheduler/spec.md`): the scheduler starts them, they decide and act.
#![forbid(unsafe_code)]

pub mod allocator;
pub mod discussion_source;
pub mod fast_lane;
pub mod keep;
pub mod keeper;
pub mod keeper_history;
pub mod kept;
pub mod ledger;
pub mod ledger_rule;
pub mod machine_level;
pub mod moot;
pub mod park;
pub mod pending;
pub mod plan_guard;
pub mod portfolio;
pub mod portfolio_verdict;
pub mod pull_notice;
pub mod pull_order;
pub mod queue;
pub mod release_check;
pub mod sources;
pub mod standing_order_source;
pub mod steps;
pub mod supervisor;
pub mod wake;
pub mod watcher;

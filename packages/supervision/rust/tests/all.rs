//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-supervision <file name>` still selects one file's tests.

#[path = "allocator.rs"]
mod allocator;

#[path = "allocator_entries.rs"]
mod allocator_entries;

#[path = "allocator_holds.rs"]
mod allocator_holds;

#[path = "allocator_limits.rs"]
mod allocator_limits;

#[path = "allocator_policy.rs"]
mod allocator_policy;

#[path = "allocator_waits.rs"]
mod allocator_waits;

#[path = "definitions.rs"]
mod definitions;

#[path = "discussion_source.rs"]
mod discussion_source;

#[path = "fast_lane.rs"]
mod fast_lane;

#[path = "keeper.rs"]
mod keeper;

#[path = "keeper_history.rs"]
mod keeper_history;
#[path = "ledger.rs"]
mod ledger;

#[path = "machine_level.rs"]
mod machine_level;

#[path = "support/memory_clone.rs"]
mod memory_clone;

#[path = "moot.rs"]
mod moot;

#[path = "park.rs"]
mod park;

#[path = "plan_guard.rs"]
mod plan_guard;

#[path = "portfolio.rs"]
mod portfolio;

#[path = "portfolio_verdict.rs"]
mod portfolio_verdict;

#[path = "pull_order.rs"]
mod pull_order;

#[path = "queue.rs"]
mod queue;

#[path = "sources.rs"]
mod sources;

#[path = "standing_order_source.rs"]
mod standing_order_source;

#[path = "wake.rs"]
mod wake;

#[path = "watcher.rs"]
mod watcher;

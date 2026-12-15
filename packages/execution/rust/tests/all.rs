//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-execution <file name>` still selects one file's tests.

mod common;

#[path = "core_loops.rs"]
mod core_loops;

#[path = "core_runner_config.rs"]
mod core_runner_config;

#[path = "core_unit.rs"]
mod core_unit;

#[path = "golden_agents.rs"]
mod golden_agents;

#[path = "golden_bind.rs"]
mod golden_bind;

#[path = "golden_checks.rs"]
mod golden_checks;

#[path = "golden_decide.rs"]
mod golden_decide;

#[path = "golden_executor_model.rs"]
mod golden_executor_model;
#[path = "plan_lint.rs"]
mod plan_lint;

#[path = "record_facts.rs"]
mod record_facts;

#[path = "run_result.rs"]
mod run_result;

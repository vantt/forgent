//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-component-authority <file name>` still selects one file's tests.

#[path = "check_edges.rs"]
mod check_edges;

#[path = "check_rules.rs"]
mod check_rules;

#[path = "check_score.rs"]
mod check_score;

#[path = "model_checks.rs"]
mod model_checks;

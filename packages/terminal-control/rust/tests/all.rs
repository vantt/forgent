//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-terminal-control <file name>` still selects one file's tests.

mod common;

#[path = "core_failures.rs"]
mod core_failures;

#[path = "core_rules.rs"]
mod core_rules;

#[path = "herdr_driver_fake.rs"]
mod herdr_driver_fake;

#[path = "herdr_driver_fixtures.rs"]
mod herdr_driver_fixtures;

#[path = "policy_fixtures.rs"]
mod policy_fixtures;

#[path = "store_publish.rs"]
mod store_publish;

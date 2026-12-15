//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-run-result <file name>` still selects one file's tests.

#[path = "layout_fixture.rs"]
mod layout_fixture;

#[path = "projection_records.rs"]
mod projection_records;

#[path = "unit_result_fixtures.rs"]
mod unit_result_fixtures;

#[path = "unit_summary.rs"]
mod unit_summary;

#[path = "usage_parse.rs"]
mod usage_parse;

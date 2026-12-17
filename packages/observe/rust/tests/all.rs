//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-observe <file name>` still selects one file's tests.

#[path = "boundary_test.rs"]
mod boundary_test;

#[path = "coach_views.rs"]
mod coach_views;

#[path = "definition_record_roundtrip.rs"]
mod definition_record_roundtrip;

#[path = "definition_test.rs"]
mod definition_test;

#[path = "entropy_trend_test.rs"]
mod entropy_trend_test;

#[path = "eval_journal_test.rs"]
mod eval_journal_test;

#[path = "fixture_test.rs"]
mod fixture_test;

#[path = "prune.rs"]
mod prune;

#[path = "query_engine_test.rs"]
mod query_engine_test;

#[path = "record_contract_test.rs"]
mod record_contract_test;

#[path = "record_registry_test.rs"]
mod record_registry_test;

#[path = "runs_preset_test.rs"]
mod runs_preset_test;

#[path = "store_door.rs"]
mod store_door;

#[path = "store_lock_multiprocess.rs"]
mod store_lock_multiprocess;

#[path = "transcript_citations.rs"]
mod transcript_citations;

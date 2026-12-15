//! One integration-test binary for this crate: every file under `tests/` is loaded here as a module
//! (`autotests = false`; no file of this crate shares process-global state, so none keeps a target of its own).
//! `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

mod common;

#[path = "check.rs"]
mod check;

#[path = "compose.rs"]
mod compose;

#[path = "outside.rs"]
mod outside;

#[path = "repository_units.rs"]
mod repository_units;

#[path = "rule_unit.rs"]
mod rule_unit;

#[path = "set.rs"]
mod set;

#[path = "store.rs"]
mod store;

#[path = "vectors.rs"]
mod vectors;

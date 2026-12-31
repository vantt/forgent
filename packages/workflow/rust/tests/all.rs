//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-workflow <file name>` still selects one file's tests.

#[path = "admission.rs"]
mod admission;

#[path = "compile.rs"]
mod compile;

#[path = "definition.rs"]
mod definition;

#[path = "handoff.rs"]
mod handoff;

#[path = "laws.rs"]
mod laws;

#[path = "ledger_write.rs"]
mod ledger_write;

#[path = "projection.rs"]
mod projection;

#[path = "propose.rs"]
mod propose;

#[path = "proposer.rs"]
mod proposer;

#[path = "show.rs"]
mod show;

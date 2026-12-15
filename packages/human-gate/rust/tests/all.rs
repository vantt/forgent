//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-human-gate <file name>` still selects one file's tests.

#[path = "decide.rs"]
mod decide;

#[path = "facts.rs"]
mod facts;

#[path = "frame.rs"]
mod frame;

#[path = "require.rs"]
mod require;

#[path = "risk.rs"]
mod risk;

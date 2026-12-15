//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`). `test/scripts/rust-test-targets.test.mjs` fails when a new
//! top-level file is in neither `tests/all.rs` nor `Cargo.toml`.
//!
//! Module names are the file names, so `cargo test -p fgos-agent-start-context <file name>` still selects one
//! file's tests.

#[path = "compose_vectors.rs"]
mod compose_vectors;

#[path = "goldens.rs"]
mod goldens;

#[path = "outside_placement.rs"]
mod outside_placement;

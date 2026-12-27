//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`). `test/scripts/rust-test-targets.test.mjs` fails when a new
//! top-level file is in neither `tests/all.rs` nor `Cargo.toml`.
//!
//! Module names are the file names, so `cargo test -p fgos-documentation <file name>` still selects one file's
//! tests.

#[path = "doc_checks.rs"]
mod doc_checks;
#[path = "knowledge.rs"]
mod knowledge;
#[path = "knowledge_indexes.rs"]
mod knowledge_indexes;
#[path = "knowledge_lints.rs"]
mod knowledge_lints;
#[path = "locate.rs"]
mod locate;
#[path = "writer_door.rs"]
mod writer_door;

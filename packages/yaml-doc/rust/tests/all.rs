//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-yaml-doc <file name>` still selects one file's tests.

mod common;

#[path = "api_seal.rs"]
mod api_seal;

#[path = "fixture_shape.rs"]
mod fixture_shape;

#[path = "golden_comment.rs"]
mod golden_comment;

#[path = "golden_edit.rs"]
mod golden_edit;

#[path = "golden_merge.rs"]
mod golden_merge;

#[path = "golden_parse.rs"]
mod golden_parse;

#[path = "golden_path.rs"]
mod golden_path;

#[path = "golden_prescan.rs"]
mod golden_prescan;

#[path = "third_party_integrity.rs"]
mod third_party_integrity;

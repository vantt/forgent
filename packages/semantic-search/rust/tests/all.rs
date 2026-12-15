//! One integration-test binary for this crate: every file under `tests/` is loaded here as a module
//! (`autotests = false`). `test/scripts/rust-test-targets.test.mjs` fails when a new top-level file is in neither
//! `tests/all.rs` nor `Cargo.toml`.
//!
//! The binary needs the features `index` and `test-embedder` (`required-features` in `Cargo.toml`): the tests run
//! the real index with the deterministic embedder, so no model file is read. Module names are the file names, so
//! `cargo test -p fgos-semantic-search --features index,test-embedder <file name>` selects one file's tests.

#[path = "support.rs"]
mod support;

#[path = "declarations.rs"]
mod declarations;

#[path = "external_space.rs"]
mod external_space;

#[path = "profile_and_model.rs"]
mod profile_and_model;

#[path = "third_party.rs"]
mod third_party;

#[path = "thread_spaces.rs"]
mod thread_spaces;

#[path = "unit_space.rs"]
mod unit_space;

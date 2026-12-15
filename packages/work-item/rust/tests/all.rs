//! One integration-test binary for this crate: `model`, `query` and `render` load here as modules
//! (`autotests = false`), each keeping its own `support` module once. `test/scripts/rust-test-targets.test.mjs`
//! fails when a new top-level file is in neither `tests/all.rs` nor `Cargo.toml`.
//!
//! Module names keep the suite prefixes, so `cargo test -p fgos-work-item <model|query|render>` still selects
//! one suite's tests.

#[path = "model/main.rs"]
mod model;

#[path = "query/main.rs"]
mod query;

#[path = "render/main.rs"]
mod render;

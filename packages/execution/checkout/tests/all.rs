//! One integration-test binary for this crate (`autotests = false`): the shared `Fixture` sets the
//! process environment once, under its own lock, so the files under `tests/` can share a process and are
//! loaded here as modules. `test/scripts/rust-test-targets.test.mjs` fails when a new top-level file is
//! in neither `tests/all.rs` nor `Cargo.toml`.
//!
//! Module names are the file names, so `cargo test -p fgos-checkout <file name>` still selects one file's tests.

#[cfg(unix)]
mod common;

#[cfg(unix)]
#[path = "checkout.rs"]
mod checkout;

#[path = "record.rs"]
mod record;

#[cfg(unix)]
#[path = "work.rs"]
mod work;

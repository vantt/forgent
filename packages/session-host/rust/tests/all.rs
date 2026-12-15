//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-session-host <file name>` still selects one file's tests.

#[path = "forwarder.rs"]
mod forwarder;

#[path = "host.rs"]
mod host;

#[path = "release.rs"]
mod release;

#[path = "typed_wake.rs"]
mod typed_wake;

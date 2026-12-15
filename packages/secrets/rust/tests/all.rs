//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-secrets <file name>` still selects one file's tests.

mod common;

#[path = "declaration_contract.rs"]
mod declaration_contract;

#[path = "file_source.rs"]
mod file_source;

#[path = "no_stdin.rs"]
mod no_stdin;

#[path = "resolver.rs"]
mod resolver;

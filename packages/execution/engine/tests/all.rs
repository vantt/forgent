//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-execution-engine <file name>` still selects one file's tests.

mod common;

#[path = "accounts.rs"]
mod accounts;

#[path = "assignment.rs"]
mod assignment;

#[path = "confinement_driver.rs"]
mod confinement_driver;

#[path = "confinement_policy.rs"]
mod confinement_policy;

#[path = "confinement_request.rs"]
mod confinement_request;

#[path = "contract.rs"]
mod contract;

#[path = "credentials.rs"]
mod credentials;

#[path = "credentials_sqlite.rs"]
mod credentials_sqlite;

#[path = "handoff.rs"]
mod handoff;

#[path = "transport.rs"]
mod transport;

#[path = "assignment_runner.rs"]
mod assignment_runner;

#[path = "planning.rs"]
mod planning;

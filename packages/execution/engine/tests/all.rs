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

// The three confinement files (driver, policy, request) replay the bwrap cage the Node modules built: POSIX roots,
// owner modes, symbolic links and `/usr/bin/bwrap`. The cage exists on Unix hosts only, as `confinement_cleanup`'s own
// target says; on Windows a seat that needs confinement is refused by name (`posture-unavailable`, docs/platform/git/spec.md).
// Named gap: backlog row p-g4wltf3zwd.
#[cfg(unix)]
#[path = "confinement_driver.rs"]
mod confinement_driver;

#[cfg(unix)]
#[path = "confinement_policy.rs"]
mod confinement_policy;

#[cfg(unix)]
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

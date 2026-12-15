//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-mailbox-core <file name>` still selects one file's tests.

mod common;

#[path = "counters.rs"]
mod counters;

#[path = "delivery.rs"]
mod delivery;

#[path = "limits_contract.rs"]
mod limits_contract;

#[path = "names.rs"]
mod names;

#[path = "policies.rs"]
mod policies;

#[path = "registry.rs"]
mod registry;

#[path = "remote.rs"]
mod remote;

#[path = "report.rs"]
mod report;

#[path = "scripted_pair.rs"]
mod scripted_pair;

#[path = "snapshot.rs"]
mod snapshot;

#[path = "stop_blocks.rs"]
mod stop_blocks;

#[path = "sweep.rs"]
mod sweep;

#[path = "wake.rs"]
mod wake;

//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-mailbox <file name>` still selects one file's tests.

mod common;

#[path = "adapters.rs"]
mod adapters;

#[path = "ancestry.rs"]
mod ancestry;

#[path = "head.rs"]
mod head;

#[path = "head_finder.rs"]
mod head_finder;

#[path = "hook_shell.rs"]
mod hook_shell;

#[path = "hook_payloads.rs"]
mod hook_payloads;

#[path = "limits_contract.rs"]
mod limits_contract;

#[path = "limits_loader.rs"]
mod limits_loader;

#[path = "nudge.rs"]
mod nudge;

#[path = "nudge_typed.rs"]
mod nudge_typed;

#[path = "record_bodies.rs"]
mod record_bodies;

#[path = "record_ceiling.rs"]
mod record_ceiling;

#[path = "record_contention.rs"]
mod record_contention;

#[path = "record_crash.rs"]
mod record_crash;

#[path = "record_ingest.rs"]
mod record_ingest;

#[path = "record_prune.rs"]
mod record_prune;

#[path = "record_snapshot.rs"]
mod record_snapshot;

#[path = "verbs.rs"]
mod verbs;

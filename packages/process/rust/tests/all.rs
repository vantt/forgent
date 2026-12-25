//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-process <file name>` still selects one file's tests.

mod common;

#[path = "containment_bwrap.rs"]
mod containment_bwrap;

#[path = "containment_conformance.rs"]
mod containment_conformance;

#[path = "containment_pgroup.rs"]
mod containment_pgroup;

#[path = "containment_spawn_timeout.rs"]
mod containment_spawn_timeout;

#[path = "file_users.rs"]
mod file_users;

#[path = "holders_multiprocess.rs"]
mod holders_multiprocess;

#[path = "judge_vectors.rs"]
mod judge_vectors;

#[path = "macos_scan.rs"]
mod macos_scan;

#[path = "signal_identity.rs"]
mod signal_identity;

#[path = "spawn_fds_leak.rs"]
mod spawn_fds_leak;

#[path = "spawn_session_stdio.rs"]
mod spawn_session_stdio;

#[path = "supervised.rs"]
mod supervised;

#[path = "sweep.rs"]
mod sweep;

#[path = "test_temp_dir.rs"]
mod test_temp_dir;

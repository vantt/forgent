//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-holder-lock <file name>` still selects one file's tests.

mod common;

#[path = "beacon.rs"]
mod beacon;
#[path = "borrow_io.rs"]
mod borrow_io;

#[path = "fair_queue.rs"]
mod fair_queue;

#[path = "handle_file.rs"]
mod handle_file;

#[path = "multiprocess.rs"]
mod multiprocess;

#[path = "predecessor_record_shape.rs"]
mod predecessor_record_shape;

#[path = "scope_rank.rs"]
mod scope_rank;

#[path = "state_root_vectors.rs"]
mod state_root_vectors;

#[path = "stress.rs"]
mod stress;

#[path = "windows_lock_path.rs"]
mod windows_lock_path;

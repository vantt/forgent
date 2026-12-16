//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-distribution <file name>` still selects one file's tests.

#[path = "fetch_download.rs"]
mod fetch_download;

#[path = "outside_text.rs"]
mod outside_text;

#[path = "release_files.rs"]
mod release_files;

#[path = "schema_golden.rs"]
mod schema_golden;
#[path = "store_entry_names.rs"]
mod store_entry_names;

#[path = "targets.rs"]
mod targets;

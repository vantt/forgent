//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-durable-file <file name>` still selects one file's
//! tests.

#[path = "creation_modes.rs"]
mod creation_modes;

#[path = "install.rs"]
mod install;

#[path = "beneath_windows.rs"]
mod beneath_windows;

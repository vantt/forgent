//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgctl <file name>` still selects one file's tests.

#[path = "cli_surface.rs"]
mod cli_surface;

#[path = "uninstall_surface.rs"]
mod uninstall_surface;

#[path = "windows_holder_lock_gate.rs"]
mod windows_holder_lock_gate;

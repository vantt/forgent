//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-host-runtime <file name>` still selects one file's tests.

#[path = "support/echo_operation.rs"]
mod echo_operation;

#[path = "activation.rs"]
mod activation;

#[path = "external_process_router_integration.rs"]
mod external_process_router_integration;

#[path = "external_process_tests.rs"]
mod external_process_tests;

#[path = "external_provider_manifest_and_registry.rs"]
mod external_provider_manifest_and_registry;

#[path = "module_graph.rs"]
mod module_graph;

#[path = "two_projectors.rs"]
mod two_projectors;

#[path = "packs.rs"]
mod packs;

#[path = "verify_report.rs"]
mod verify_report;

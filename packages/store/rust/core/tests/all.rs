//! One integration-test binary for this crate (`autotests = false`).
mod common;
#[path = "declaration.rs"]
mod declaration;
#[path = "incremental.rs"]
mod incremental;
#[path = "ports.rs"]
mod ports;
#[path = "store.rs"]
mod store;
#[path = "vectors.rs"]
mod vectors;

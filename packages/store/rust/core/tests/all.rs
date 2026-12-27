//! One integration-test binary for this crate (`autotests = false`).
mod common;
#[path = "declaration.rs"]
mod declaration;
#[path = "ports.rs"]
mod ports;
#[path = "store.rs"]
mod store;
#[path = "vectors.rs"]
mod vectors;

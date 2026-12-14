//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

#[path = "contracts.rs"]
mod contracts;
#[path = "head_in_listing.rs"]
mod head_in_listing;
#[path = "head_switch.rs"]
mod head_switch;
#[path = "head_tree.rs"]
mod head_tree;
#[path = "incidents.rs"]
mod incidents;
#[path = "inspect.rs"]
mod inspect;
#[path = "land_push_catch_up.rs"]
mod land_push_catch_up;
#[path = "publication_children.rs"]
mod publication_children;
#[path = "repository_facts.rs"]
mod repository_facts;
#[path = "scoped_commit_sync.rs"]
mod scoped_commit_sync;
#[path = "sequence.rs"]
mod sequence;
#[path = "ssh_transport.rs"]
mod ssh_transport;
#[path = "walk_changes.rs"]
mod walk_changes;

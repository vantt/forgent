//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

// The ref-family table several of the files below hand their driver.
#[cfg(target_os = "linux")]
#[path = "support/families.rs"]
mod families;

#[path = "common_dir_identity.rs"]
mod common_dir_identity;
#[path = "contracts.rs"]
mod contracts;
#[path = "delete_guard.rs"]
mod delete_guard;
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
#[path = "land_crash_matrix.rs"]
mod land_crash_matrix;
#[path = "land_push_catch_up.rs"]
mod land_push_catch_up;
#[path = "pending_op_liveness.rs"]
mod pending_op_liveness;
#[path = "publication_children.rs"]
mod publication_children;
#[path = "recovery_matrix.rs"]
mod recovery_matrix;
#[path = "ref_families.rs"]
mod ref_families;
#[path = "refs_remote.rs"]
mod refs_remote;
#[path = "repository_config.rs"]
mod repository_config;
#[path = "repository_facts.rs"]
mod repository_facts;
#[path = "safe_restore.rs"]
mod safe_restore;
#[path = "scoped_commit_sync.rs"]
mod scoped_commit_sync;
#[path = "sequence.rs"]
mod sequence;
#[path = "ssh_transport.rs"]
mod ssh_transport;
#[path = "walk_changes.rs"]
mod walk_changes;

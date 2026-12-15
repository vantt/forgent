//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

mod common;
// The reader and sync fixtures write state roots with `std::os::unix` modes, and every file that uses them is a
// Linux proof, so both are declared under that gate.
#[cfg(target_os = "linux")]
mod reader_support;
#[cfg(target_os = "linux")]
mod sync_support;

#[path = "append_recovery.rs"]
mod append_recovery;
#[path = "branch_local_refs.rs"]
mod branch_local_refs;
#[path = "checkpoint.rs"]
mod checkpoint;
#[path = "cursor_incremental.rs"]
mod cursor_incremental;
#[path = "distribution_compatibility.rs"]
mod distribution_compatibility;
#[path = "framing_prefixes.rs"]
mod framing_prefixes;
#[path = "kill_append.rs"]
mod kill_append;
#[path = "legacy_import.rs"]
mod legacy_import;
#[path = "legacy_reader.rs"]
mod legacy_reader;
#[path = "lifecycle.rs"]
mod lifecycle;
#[path = "offline_sync.rs"]
mod offline_sync;
#[path = "order_kahn.rs"]
mod order_kahn;
#[path = "p02_review.rs"]
mod p02_review;
#[path = "read_memo.rs"]
mod read_memo;
#[path = "read_only_state_root.rs"]
mod read_only_state_root;
#[path = "reader_review_regressions.rs"]
mod reader_review_regressions;
#[path = "reader_seal_stress.rs"]
mod reader_seal_stress;
#[path = "registry_identity_layout.rs"]
mod registry_identity_layout;
#[path = "registry_rows.rs"]
mod registry_rows;
#[path = "review_fixes.rs"]
mod review_fixes;
#[path = "seal_cas_race.rs"]
mod seal_cas_race;
#[path = "seal_checkpoint.rs"]
mod seal_checkpoint;
#[path = "seal_publication.rs"]
mod seal_publication;
#[path = "shared_machine_id.rs"]
mod shared_machine_id;
#[path = "sync_review.rs"]
mod sync_review;
#[path = "three_clones.rs"]
mod three_clones;
#[path = "vectors.rs"]
mod vectors;
#[path = "walk_certified.rs"]
mod walk_certified;

//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

mod common;

// The lock child of `machine_files`, `relocate` and `write_concurrency`; declared once so the aggregate
// compiles it once. It symlinks and sets file modes with `std::os::unix`.
#[cfg(unix)]
#[path = "common/machine_fs.rs"]
mod machine_fs;

#[path = "authoring_equivalence.rs"]
mod authoring_equivalence;
#[path = "cache.rs"]
mod cache;
#[path = "detect_path.rs"]
mod detect_path;
#[path = "event_store_section.rs"]
mod event_store_section;
#[path = "failure_matrix.rs"]
mod failure_matrix;
#[path = "files_open.rs"]
mod files_open;
#[path = "files_select.rs"]
mod files_select;
#[path = "fixture_shape.rs"]
mod fixture_shape;
#[path = "golden_docs.rs"]
mod golden_docs;
#[path = "golden_doctor.rs"]
mod golden_doctor;
#[path = "golden_grammar.rs"]
mod golden_grammar;
#[path = "golden_init.rs"]
mod golden_init;
#[path = "golden_lint.rs"]
mod golden_lint;
#[path = "golden_meta.rs"]
mod golden_meta;
#[path = "golden_migrate.rs"]
mod golden_migrate;
#[path = "golden_no_echo.rs"]
mod golden_no_echo;
#[path = "golden_schema.rs"]
mod golden_schema;
#[path = "golden_scope.rs"]
mod golden_scope;
#[path = "golden_snapshot.rs"]
mod golden_snapshot;
#[path = "golden_standard.rs"]
mod golden_standard;
#[path = "golden_validate.rs"]
mod golden_validate;
#[path = "inspect_verbs.rs"]
mod inspect_verbs;
#[path = "lock_rows.rs"]
mod lock_rows;
#[path = "machine_files.rs"]
mod machine_files;
#[path = "machine_view.rs"]
mod machine_view;
#[path = "migrate_files.rs"]
mod migrate_files;
#[path = "registry_defaults.rs"]
mod registry_defaults;
#[path = "relocate.rs"]
mod relocate;
#[path = "session.rs"]
mod session;
#[path = "validator_acceptance.rs"]
mod validator_acceptance;
#[path = "write_concurrency.rs"]
mod write_concurrency;
#[path = "write_golden.rs"]
mod write_golden;

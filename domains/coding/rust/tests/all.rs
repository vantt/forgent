//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p fgos-coding <file name>` still selects one file's tests.

mod support;

#[path = "authority_check_edges.rs"]
mod authority_check_edges;

#[path = "authority_check_rules.rs"]
mod authority_check_rules;

#[path = "authority_check_score.rs"]
mod authority_check_score;

#[path = "authority_check_verb.rs"]
mod authority_check_verb;

#[path = "authority_model_checks.rs"]
mod authority_model_checks;

#[path = "authority_verb.rs"]
mod authority_verb;

#[path = "rust_adapter.rs"]
mod rust_adapter;

#[path = "node_adapter.rs"]
mod node_adapter;

#[path = "declared_adapter.rs"]
mod declared_adapter;

#[path = "adapter_contract.rs"]
mod adapter_contract;

#[path = "results.rs"]
mod results;

#[path = "selection.rs"]
mod selection;

#[path = "limits.rs"]
mod limits;

#[path = "sample_projects.rs"]
mod sample_projects;

#[path = "test_changes_git.rs"]
mod test_changes_git;

#[path = "test_depmap_lock.rs"]
mod test_depmap_lock;

#[path = "test_run.rs"]
mod test_run;

#[path = "verify.rs"]
mod verify;

#[path = "test_verbs.rs"]
mod test_verbs;

#[path = "plan_check.rs"]
mod plan_check;

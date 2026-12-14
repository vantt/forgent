//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

// The checkout fixture this crate's tests share with the execution crate's own tests.
#[path = "../../../packages/execution/checkout/tests/common/mod.rs"]
mod common;

// Wiring sources two joined test files load; declared once here so the aggregate compiles them once.
#[allow(dead_code)]
#[path = "../src/wiring/authority_model_dir.rs"]
mod authority_model_dir;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;

#[path = "attention_definitions.rs"]
mod attention_definitions;
#[path = "authority_check.rs"]
mod authority_check;
#[path = "backlog_door_schema.rs"]
mod backlog_door_schema;
#[path = "context_engine.rs"]
mod context_engine;
#[path = "doc_locate.rs"]
mod doc_locate;
#[path = "driving_definitions.rs"]
mod driving_definitions;
#[path = "git_recover_confirm_dead.rs"]
mod git_recover_confirm_dead;
#[path = "mailbox_routes.rs"]
mod mailbox_routes;
#[path = "mailbox_sync_child.rs"]
mod mailbox_sync_child;
#[path = "migrate_portfolio.rs"]
mod migrate_portfolio;
#[path = "outside_text.rs"]
mod outside_text;
#[path = "portfolio_check.rs"]
mod portfolio_check;
#[path = "sleeping_lead_worktree.rs"]
mod sleeping_lead_worktree;
#[path = "start_context.rs"]
mod start_context;
#[path = "windows_doctor_lock_rows.rs"]
mod windows_doctor_lock_rows;
#[path = "windows_lock_hold_route.rs"]
mod windows_lock_hold_route;
#[path = "windows_semantics_probe.rs"]
mod windows_semantics_probe;

//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.

// Wiring sources two joined test files load; declared once here so the aggregate compiles them once.
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;

#[path = "support/store_fixture.rs"]
mod store_fixture;

#[path = "attention_definitions.rs"]
mod attention_definitions;
#[path = "backlog_door_schema.rs"]
mod backlog_door_schema;
#[path = "choose_verb.rs"]
mod choose_verb;
#[path = "cli_tests.rs"]
mod cli_tests;
#[path = "context_engine.rs"]
mod context_engine;
#[path = "decision_question_hook.rs"]
mod decision_question_hook;
#[path = "delete_guard_hook.rs"]
mod delete_guard_hook;
#[path = "doc_check.rs"]
mod doc_check;
#[path = "doc_locate.rs"]
mod doc_locate;
#[path = "doc_ticket.rs"]
mod doc_ticket;
#[path = "driving_definitions.rs"]
mod driving_definitions;
#[path = "git_recover_confirm_dead.rs"]
mod git_recover_confirm_dead;
#[path = "head_relay.rs"]
mod head_relay;
#[path = "head_session.rs"]
mod head_session;
#[path = "human_gate_verb.rs"]
mod human_gate_verb;
#[path = "knowledge_verbs.rs"]
mod knowledge_verbs;
#[path = "mailbox_routes.rs"]
mod mailbox_routes;
#[path = "mailbox_sync_child.rs"]
mod mailbox_sync_child;
#[path = "migrate_portfolio.rs"]
mod migrate_portfolio;
#[path = "outside_text.rs"]
mod outside_text;
#[path = "owner_reaction_hook.rs"]
mod owner_reaction_hook;
#[path = "pack_release.rs"]
mod pack_release;
#[path = "pack_route.rs"]
mod pack_route;
#[path = "plan_lint.rs"]
mod plan_lint;
#[path = "portfolio_check.rs"]
mod portfolio_check;
#[path = "renumbered_device.rs"]
mod renumbered_device;
#[path = "start_context.rs"]
mod start_context;
#[path = "windows_doctor_lock_rows.rs"]
mod windows_doctor_lock_rows;
#[path = "windows_lock_hold_route.rs"]
mod windows_lock_hold_route;
#[path = "windows_semantics_probe.rs"]
mod windows_semantics_probe;
#[path = "workflow_verbs.rs"]
mod workflow_verbs;

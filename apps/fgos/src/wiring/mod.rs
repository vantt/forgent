//! Source wiring modules for composition root.

pub mod agents;
// Nothing calls the adapters until the run that appends to the ledger does.
#[allow(dead_code)]
pub mod allocator;
#[allow(dead_code)]
pub mod allocator_seat;
pub mod attempt_step;
pub mod backlog_checkpoint;
#[allow(dead_code)]
pub mod backlog_door;
pub mod backlog_host;
// Only its tests reach the print until the verb does.
#[allow(dead_code)]
pub mod backlog_print;
pub mod branch_refresh;
pub mod broad_root;
pub mod can_i;
pub mod choose;
pub mod context_engine;
pub mod conversation;
pub mod daemon;
pub mod decision_question_hook;
pub mod delete_guard_hook;
pub mod discovered_work;
pub mod dispatch_decide;
pub mod dispatch_subs;
pub mod doc_check;
pub mod doc_locate;
pub mod doc_ticket;
pub mod doctor;
pub mod execution_routes;
pub mod fleet;
pub mod gate_level;
pub mod gateway_control;
pub mod git_housekeeping;
pub mod git_incidents;
pub mod head_claim;
pub mod head_questions;
pub mod head_relay;
pub mod head_session;
pub mod human_gate;
pub mod identity_log;
pub mod init;
pub(crate) mod instructions;
pub mod item_discovery;
pub mod knowledge;
pub mod knowledge_views;
pub mod land;
pub mod lock_fence;
pub mod lock_status;
#[cfg(unix)]
pub mod mailbox_body;
pub mod mailbox_config;
#[cfg(unix)]
pub mod mailbox_hook;
#[cfg(not(unix))]
#[path = "mailbox_hook_unsupported.rs"]
pub mod mailbox_hook;
#[cfg(unix)]
pub mod mailbox_identity;
#[cfg(unix)]
pub mod mailbox_ingest;
#[cfg(unix)]
pub mod mailbox_remote;
#[cfg(unix)]
pub mod mailbox_root;
pub mod mailbox_surface;
#[cfg(unix)]
pub mod mailbox_sync;
#[cfg(not(unix))]
#[path = "mailbox_sync_unsupported.rs"]
pub mod mailbox_sync;
#[cfg(unix)]
pub mod mailbox_verbs;
#[cfg(not(unix))]
#[path = "mailbox_verbs_unsupported.rs"]
pub mod mailbox_verbs;
pub mod main_checkout_reset;
pub mod message_bus;
pub mod metrics_sources;
pub mod migrate;
pub mod observe_declarations;
pub mod observe_query;
pub mod observe_sources;
pub mod origin_ref;
pub mod outside_text;
pub mod owner_reaction_hook;
pub mod plan_branch_push;
pub mod plan_lint;
pub mod portfolio;
pub mod presence;
pub mod questions;
#[cfg(unix)]
pub mod questions_hook;
#[cfg(not(unix))]
#[path = "questions_hook_unsupported.rs"]
pub mod questions_hook;
#[cfg(all(test, unix))]
mod record_fixture;
pub mod resource_check;
pub mod run;
pub mod run_dirs;
pub mod scheduler;
pub mod search_space;
pub mod seat_binding;
#[cfg(unix)]
pub mod session_rotation_hook;
#[cfg(not(unix))]
#[path = "session_rotation_hook_unsupported.rs"]
pub mod session_rotation_hook;
pub mod session_write_publish;
pub mod start_context;
pub mod store;
pub mod store_host;
pub mod store_triggers;
pub mod strategic_themes;
pub mod supervision;
pub mod terminal_route;
pub mod terminal_tabs;
pub mod uninstall;
pub mod unit_run_host;
pub mod value_signals;
pub mod wire_agents;
pub mod workflow;
pub mod workflow_advance;
pub mod workflow_laws;
pub mod workflow_start;
pub mod worktree;

/// The process environment as the list the packaging readers take. A variable whose name or value is not UTF-8 is
/// left out.
pub(crate) fn process_env() -> Vec<(String, String)> {
    std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect()
}

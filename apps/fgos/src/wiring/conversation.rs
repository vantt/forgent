//! The machine facts of a conversation head (`fgos_session_host::rotation::conversation` decides over them): whether
//! a persona talks with a person, where its talk stands (from the transcript its placement names, kept in the lineage)
//! and whether it has an unanswered owner question.

use std::path::Path;

use serde_json::Value;

use fgos_session_host::placement;
use fgos_session_host::rotation::conversation::{self, Talk};
use fgos_session_host::rotation::handoff::lineage_dir;
use fgos_session_host::rotation::last_message::session_transcript;

use super::mailbox_config::effective_config;

/// Whether `persona` is in `watcher.conversationPersonas` of an effective config.
pub fn talks(config: &Value, persona: &str) -> bool {
    config["watcher"]["conversationPersonas"]
        .as_array()
        .is_some_and(|list| list.iter().any(|p| p == persona))
}

pub fn is_conversation(root: &Path, persona: &str) -> bool {
    effective_config(&root.join(".fgos")).is_ok_and(|config| talks(&config, persona))
}

/// The talk in the transcript of the lineage's current placement.
fn live(lineage: &Path) -> Option<Talk> {
    let record = placement::read(lineage).ok().flatten()?;
    let folder = fgos_execution::seat_session::seat_session_dir(
        Path::new(record["runDir"].as_str()?),
        record["placement"]["key"].as_str(),
    )?;
    conversation::talk_of(&session_transcript(&folder).ok()?)
}

/// The talk of a conversation head's current session, not kept.
pub fn talk_now(root: &Path, persona: &str, name: &str) -> Option<Talk> {
    live(&lineage_dir(&root.join(".fgos"), persona, name).ok()?)
}

/// The talk a successor is told of: the current session's when a person wrote in it (kept for later successors),
/// else the one kept before. `None` for a persona that does not talk with a person.
pub fn recall(root: &Path, persona: &str, name: &str) -> Option<Talk> {
    if !is_conversation(root, persona) {
        return None;
    }
    let lineage = lineage_dir(&root.join(".fgos"), persona, name).ok()?;
    match live(&lineage) {
        Some(talk) => {
            let _ = conversation::keep(&lineage, &talk);
            Some(talk)
        }
        None => conversation::kept(&lineage),
    }
}

/// When the head's own hold started, while it is within `max_ms`.
pub fn held_since(root: &Path, persona: &str, name: &str, now_ms: i64, max_ms: i64) -> Option<i64> {
    let lineage = lineage_dir(&root.join(".fgos"), persona, name).ok()?;
    conversation::held_since(&lineage, now_ms, max_ms)
}

/// Whether an open owner question was asked by `role`. An unreadable store says none.
pub fn pending_question(root: &Path, role: &str) -> bool {
    use fgos_questions::store::{fold, LogOpener, State};
    let Ok(Some(log)) = super::questions::HostLogOpener::reader().open(root) else {
        return false;
    };
    let Ok(events) = log.read() else {
        return false;
    };
    fold(&events)
        .questions()
        .any(|q| q.state == State::Open && q.asked.asker.head_roles().any(|r| r == role))
}

//! The head verbs the host answers itself: `session list`, `start`, `stop`, `rotate` and a successor's `answered` (session-host spec, D-ADR0090 (target
//! shape of the session layer once its Node goes)). The rules live in the crates (the placement record, the lineage
//! folder and the handoff writer in `fgos_session_host`, the cage in its permission table); this module is the wiring
//! over them. Every refusal carries the code the Node use cases used (vectors:
//! `packages/session-host/contracts/head-session-refusals.v1.json`).

pub mod list;
pub mod rotate;
pub mod start;
pub mod stop;
#[cfg(test)]
mod vectors;

use std::path::{Path, PathBuf};

use serde_json::Value;

use fgos_session_host::rotation::handoff;

/// A head verb refused by code. The CLI shows `<code>: <message>` under the category the code carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadRefusal {
    pub code: String,
    pub message: String,
}

impl HeadRefusal {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        HeadRefusal {
            code: code.into(),
            message: message.into(),
        }
    }

    /// The exit category of the code: a malformed argument is validation, a rotation or start already running is
    /// conflict, anything else (a refusal, or a request that started nothing) is precondition.
    pub fn category(&self) -> &'static str {
        if ARGUMENT_CODES.contains(&self.code.as_str()) {
            "validation"
        } else if matches!(
            self.code.as_str(),
            "rotation-in-progress" | "start-in-progress"
        ) {
            "conflict"
        } else {
            "precondition"
        }
    }
}

/// The codes of a malformed call.
pub const ARGUMENT_CODES: &[&str] = &[
    "bad-persona",
    "bad-name",
    "bad-project-root",
    "bad-generation",
    "bad-question",
    "bad-args",
    "bad-role",
    "bad-reason",
    "bad-stop-facts",
    "wake-at-invalid",
    "path-invalid",
    "request-too-large",
];

/// `head:<persona>-<name>`.
pub fn head_role(persona: &str, name: &str) -> String {
    format!("head:{persona}-{name}")
}

/// The key of one generation's attempt: `head-<persona>-<name>-<gen>`.
pub fn head_key(persona: &str, name: &str, gen: u64) -> String {
    format!("head-{persona}-{name}-{gen}")
}

fn persona_ok(persona: &str) -> bool {
    let bytes = persona.as_bytes();
    (1..=64).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

fn name_ok(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn question_ok(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// The persona and name of a head, checked as the start and stop use cases check them.
pub fn check_head_args(
    persona: &str,
    name: &str,
    for_question: Option<&str>,
) -> Result<(), HeadRefusal> {
    if !persona_ok(persona) {
        return Err(HeadRefusal::new(
            "bad-persona",
            format!(
                "persona must be an agent name (a-z, 0-9, hyphen; starts with a letter), got {}",
                Value::from(persona)
            ),
        ));
    }
    if !name_ok(name) {
        return Err(HeadRefusal::new(
            "bad-name",
            format!(
                "name must be 1 to 32 characters of a-z, 0-9 and hyphen, got {}",
                Value::from(name)
            ),
        ));
    }
    if let Some(id) = for_question {
        if !question_ok(id) {
            return Err(HeadRefusal::new(
                "bad-question",
                format!(
                    "forQuestion must be a question id (letters, digits, dot, underscore, hyphen; at most 64), got {}",
                    Value::from(id)
                ),
            ));
        }
    }
    Ok(())
}

/// The lineage folder of a persona-name under the project at `root`.
pub fn lineage_of(root: &Path, persona: &str, name: &str) -> Result<PathBuf, HeadRefusal> {
    handoff::lineage_dir(&root.join(".fgos"), persona, name)
        .map_err(|e| HeadRefusal::new("bad-args", e.to_string()))
}

/// Whether a head of the lineage may have been placed and not ended: its placement record says so, or cannot be read.
fn placement_may_be_pending(lineage: &Path) -> bool {
    match std::fs::read(lineage.join(fgos_session_host::placement::PLACEMENT_FILE)) {
        Ok(record) => crate::wiring::supervision::placement_pending(&record),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// Who holds `role` on this machine: Identity's record of the one live session (with its `ids`), or `None` when no
/// live session holds it. Identity stays the only authority for who is alive; nothing is cached here.
pub fn identity_holder(role: &str) -> Result<Option<Value>, HeadRefusal> {
    let (state, _) = fgos_holder_lock::state_root();
    match fgos_identity::directory::resolve(
        &state,
        role,
        &fgos_process::facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    ) {
        Ok(listed) => serde_json::to_value(listed).map(Some).map_err(|e| {
            HeadRefusal::new(
                "identity-unavailable",
                format!("Identity's answer for {role} is not readable: {e}"),
            )
        }),
        Err(r) if r.reason == "not-found" => Ok(None),
        // Identity already rescans an ambiguous answer under its own lock, so this one is real or a take in flight.
        Err(r) if r.reason == "ambiguous" => Err(HeadRefusal::new(
            "identity-ambiguous",
            format!(
                "Identity found more than one holder of {role}: {}",
                r.detail
            ),
        )),
        Err(r) => Err(HeadRefusal::new(
            "identity-unavailable",
            format!(
                "Identity refused the lookup of {role}: {}: {}",
                r.reason, r.detail
            ),
        )),
    }
}

fn effective_config(root: &Path) -> Result<Value, String> {
    super::mailbox_config::effective_config(&root.join(".fgos")).map_err(|e| e.detail())
}

/// The `sessionRotation` section of the project's effective config.
pub fn rotation_section(root: &Path) -> Result<Value, String> {
    let snapshot = effective_config(root)?;
    Ok(snapshot
        .get("sessionRotation")
        .cloned()
        .unwrap_or(Value::Null))
}

/// Unix milliseconds now.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// RFC 3339 UTC with milliseconds, as `Date.toISOString` writes it.
pub fn iso(ms: i64) -> String {
    fgos_host_runtime::civil_time::format_unix_millis_rfc3339(ms, 0).unwrap_or_default()
}

/// A session host refusal as one line: its code, then its detail in brackets.
pub fn host_refusal(r: &fgos_session_host::Refusal) -> String {
    let code = serde_json::to_value(r.code)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| format!("{:?}", r.code));
    match &r.detail {
        Some(detail) => format!("{code} ({detail})"),
        None => code,
    }
}

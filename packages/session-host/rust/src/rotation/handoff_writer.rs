//! The handoff a head leaves for its successor, written beside its reader (`handoff.rs`): one immutable
//! `<yymmdd>-<hhmm>-<sid8>.md` per rotation or sleep, a `latest.json` pointer replaced atomically AFTER the file
//! exists, and only the newest `keep` files retained. The text describes state, never actions, and is redacted
//! before it is written. Byte-compatible with the Node handoff store it replaces
//! (`src/session-rotation/handoff-store.mjs`); contract `packages/session-host/contracts/rotation-files.v1.json`.

use regex::Regex;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::handoff::{handoff_file_name, lineage_dir, HandoffError};

/// The reasons a handoff may be written for.
pub const HANDOFF_REASONS: &[&str] = &["soft", "hard", "manual", "sleep", "release", "login"];
/// The first line of every handoff.
pub const VERIFY_LINE: &str = "Verify against the repo before acting: this handoff describes state as it was, not what is true now.";
const REDACTION: &str = "[redacted]";
const FILE_MODE: u32 = 0o600;

/// What a handoff says besides who wrote it and why.
#[derive(Debug, Clone, Default)]
pub struct HandoffContent {
    pub portfolio: Vec<String>,
    pub delta: String,
    pub last_assistant_message: Option<String>,
    pub pending_question: Option<String>,
    /// `{ schedule, prompt, recurring }` objects.
    pub session_crons: Vec<Value>,
    /// `{ id, command, description }` objects.
    pub background_tasks: Vec<Value>,
    pub plan: Option<String>,
    pub phase: Option<String>,
    pub wake_at: Option<String>,
    /// The talk with a person, carried for every reason.
    pub talk: Option<super::conversation::Talk>,
}

/// One handoff to write.
#[derive(Debug, Clone)]
pub struct HandoffWrite<'a> {
    pub persona: &'a str,
    pub name: &'a str,
    pub session_id: &'a str,
    pub rotate: &'a str,
    pub keep: usize,
    /// Unix milliseconds of the write (the file's stamp and the pointer's `writtenAt`).
    pub now_ms: i64,
    pub content: HandoffContent,
}

/// Why a handoff was not written.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error("handoff store: unknown reason {0:?}")]
    BadReason(String),
    #[error("handoff store: sessionId has no usable characters")]
    BadSession,
    #[error("handoff-exists: {file} is already stored for {lineage}")]
    Exists { file: String, lineage: String },
    #[error(transparent)]
    Name(#[from] HandoffError),
    #[error("{path}: {why}")]
    Io { path: String, why: String },
}

impl WriteError {
    /// The code a caller reports this by.
    pub fn code(&self) -> &'static str {
        match self {
            WriteError::BadReason(_) => "bad-reason",
            WriteError::Exists { .. } => "handoff-exists",
            _ => "handoff-not-written",
        }
    }
}

fn io(path: &Path, why: impl std::fmt::Display) -> WriteError {
    WriteError::Io {
        path: path.display().to_string(),
        why: why.to_string(),
    }
}

fn patterns() -> &'static (Vec<Regex>, Regex) {
    static PATTERNS: OnceLock<(Vec<Regex>, Regex)> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let b = r"(?-u:\b)";
        let secrets = [
            r"-----BEGIN [A-Z ]*PRIVATE KEY-----(?s:.)*?(?:-----END [A-Z ]*PRIVATE KEY-----|$)".to_owned(),
            format!(r"{b}(?:sk|pk|rk)-[A-Za-z0-9_-]{{16,}}"),
            format!(r"{b}gh[pousr]_[A-Za-z0-9]{{20,}}"),
            format!(r"{b}github_pat_[A-Za-z0-9_]{{20,}}"),
            format!(r"{b}xox[abprs]-[A-Za-z0-9-]{{10,}}"),
            format!(r"{b}AKIA[0-9A-Z]{{16}}{b}"),
            format!(r"{b}eyJ[A-Za-z0-9_-]{{8,}}\.[A-Za-z0-9_-]{{8,}}\.[A-Za-z0-9_-]{{8,}}"),
            format!(r"(?i){b}Bearer\s+[A-Za-z0-9._~+/=-]{{12,}}"),
        ]
        .iter()
        .map(|p| Regex::new(p).expect("a fixed secret pattern compiles"))
        .collect();
        let assignment = Regex::new(&format!(
            r#"(?i){b}([A-Za-z0-9_.-]*(?:secret|password|passwd|token|api[_-]?key|credential)[A-Za-z0-9_.-]*)(\s*[:=]\s*)(?:"[^"\n]*"|'[^'\n]*'|[^\s"',;]+)"#
        ))
        .expect("the fixed assignment pattern compiles");
        (secrets, assignment)
    })
}

/// `text` with secret-shaped values (keys, bearer and JWT tokens, private keys, `name=value` credentials) masked.
/// Best-effort patterns: the secrets redactor elsewhere masks declared values only.
pub fn redact_text(text: &str) -> String {
    let (secrets, assignment) = patterns();
    let mut out = text.to_owned();
    for pattern in secrets {
        out = pattern.replace_all(&out, REDACTION).into_owned();
    }
    assignment
        .replace_all(&out, format!("${{1}}${{2}}{REDACTION}").as_str())
        .into_owned()
}

/// `text` in a code fence its content cannot close: backticks one longer than its longest backtick run (at least
/// three), so a heading quoted in it stays text and is never read as a section.
pub fn fenced(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{fence}text\n{text}\n{fence}")
}

/// `text` as one line: a JSON string's body without its quotes.
pub fn escape_single_line(text: &str) -> String {
    let quoted = Value::from(text).to_string();
    quoted[1..quoted.len() - 1].to_owned()
}

fn field<'a>(object: &'a Value, key: &str) -> Option<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// The text of a JS `String(value ?? '')`, for a cron prompt.
fn js_string(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// The Markdown body: pointers, delta, optional crons and tasks, and on `hard` or `manual` the last assistant
/// message (fenced) and the pending question verbatim.
pub fn build_handoff(
    persona: &str,
    name: &str,
    session_id: &str,
    rotate: &str,
    c: &HandoffContent,
) -> String {
    let mut lines: Vec<String> = vec![
        VERIFY_LINE.into(),
        String::new(),
        format!("# Handoff: {persona}-{name}"),
        String::new(),
        format!("- session: {session_id}"),
        format!("- rotation: {rotate}"),
        String::new(),
    ];
    if rotate == "sleep" {
        lines.push(format!(
            "- plan: {}",
            escape_single_line(c.plan.as_deref().unwrap_or("(none)"))
        ));
        lines.push(format!(
            "- phase: {}",
            escape_single_line(c.phase.as_deref().unwrap_or("(none)"))
        ));
        lines.push(format!(
            "- wake at: {}",
            escape_single_line(c.wake_at.as_deref().unwrap_or(""))
        ));
        lines.push(String::new());
    }
    lines.push("## Portfolio files to reread".into());
    lines.push(String::new());
    if c.portfolio.is_empty() {
        lines.push("- (none listed)".into());
    } else {
        lines.extend(c.portfolio.iter().map(|p| format!("- {p}")));
    }
    lines.push(String::new());
    lines.push("## Delta since the last handoff".into());
    lines.push(String::new());
    let delta = c.delta.trim();
    lines.push(if delta.is_empty() {
        "(none recorded)".into()
    } else {
        delta.to_owned()
    });
    lines.push(String::new());
    if !c.session_crons.is_empty() {
        lines.push("## Crons to recreate".into());
        lines.push(String::new());
        for cron in &c.session_crons {
            let schedule = field(cron, "schedule")
                .map(|s| escape_single_line(s).replace('\'', "\\'"))
                .unwrap_or_else(|| "(no schedule)".into());
            let prompt = Value::from(js_string(cron.get("prompt"))).to_string();
            let recurring = if cron.get("recurring") == Some(&Value::Bool(false)) {
                " (one-shot)"
            } else {
                ""
            };
            lines.push(format!("- Recreate with the session's cron tool before the first task: schedule '{schedule}', prompt {prompt}{recurring}."));
        }
        lines.push(String::new());
    }
    if !c.background_tasks.is_empty() {
        lines.push("## Background tasks that were running".into());
        lines.push(String::new());
        for task in &c.background_tasks {
            let id = field(task, "id").map_or("task".to_owned(), |id| {
                format!("task {}", escape_single_line(id))
            });
            let cmd = field(task, "command")
                .map(|c| format!(": `{}`", escape_single_line(c).replace('`', "\\`")))
                .unwrap_or_default();
            let desc = field(task, "description")
                .map(|d| format!(" ({})", escape_single_line(d)))
                .unwrap_or_default();
            lines.push(format!(
                "- {id}{cmd}{desc}: rerun only if its result still matters."
            ));
        }
        lines.push(String::new());
    }
    if rotate == "hard" || rotate == "manual" {
        lines.push("## Last assistant message (verbatim)".into());
        lines.push(String::new());
        lines.push(
            c.last_assistant_message
                .as_deref()
                .map_or("(none)".into(), fenced),
        );
        lines.push(String::new());
        lines.push("## Pending question (verbatim)".into());
        lines.push(String::new());
        lines.push(
            c.pending_question
                .clone()
                .unwrap_or_else(|| "(none)".into()),
        );
        lines.push(String::new());
    }
    if let Some(talk) = &c.talk {
        lines.push(super::conversation::render(talk));
    }
    lines.join("\n")
}

/// `yymmdd-hhmm` of `now_ms`, in UTC.
pub fn stamp_of(now_ms: i64) -> String {
    let iso =
        fgos_host_runtime::civil_time::format_unix_millis_rfc3339(now_ms, 0).unwrap_or_default();
    // `YYYY-MM-DDTHH:MM:...`
    format!(
        "{}{}{}-{}{}",
        &iso[2..4],
        &iso[5..7],
        &iso[8..10],
        &iso[11..13],
        &iso[14..16]
    )
}

/// Writes one handoff under `<fgos_dir>/runtime/session-rotation/<persona>-<name>/`. Refuses to overwrite an
/// existing file, installs `latest.json` last, then prunes to the newest `keep`. Returns the file's path.
pub fn write_handoff(fgos_dir: &Path, w: &HandoffWrite<'_>) -> Result<PathBuf, WriteError> {
    if !HANDOFF_REASONS.contains(&w.rotate) {
        return Err(WriteError::BadReason(w.rotate.to_owned()));
    }
    let dir = lineage_dir(fgos_dir, w.persona, w.name)?;
    let sid8: String = w
        .session_id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(8)
        .collect();
    if sid8.is_empty() {
        return Err(WriteError::BadSession);
    }
    crate::private_fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
    let file = format!("{}-{sid8}.md", stamp_of(w.now_ms));
    let body = redact_text(&build_handoff(
        w.persona,
        w.name,
        w.session_id,
        w.rotate,
        &w.content,
    ));
    match fgos_durable_file::install_once_with_mode(&dir, &file, body.as_bytes(), FILE_MODE) {
        Ok(fgos_durable_file::Installed::AlreadyExists) => {
            return Err(WriteError::Exists {
                file,
                lineage: format!("{}-{}", w.persona, w.name),
            })
        }
        Ok(_) => {}
        Err(e) => return Err(io(&dir.join(&file), e)),
    }
    let written_at =
        fgos_host_runtime::civil_time::format_unix_millis_rfc3339(w.now_ms, 0).unwrap_or_default();
    let pointer = json!({ "file": file, "session": w.session_id, "rotate": w.rotate, "writtenAt": written_at });
    let mut bytes = pointer.to_string().into_bytes();
    bytes.push(b'\n');
    fgos_durable_file::replace_durably_with_mode(&dir, "latest.json", &bytes, FILE_MODE)
        .map_err(|e| io(&dir.join("latest.json"), e))?;
    prune(&dir, w.keep, &file).map_err(|e| io(&dir, e))?;
    Ok(dir.join(file))
}

/// Removes all but the newest `keep` handoff files; `current` is never removed.
fn prune(dir: &Path, keep: usize, current: &str) -> std::io::Result<()> {
    let mut files: Vec<String> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| handoff_file_name(f))
        .collect();
    files.sort();
    let excess = files.len().saturating_sub(keep);
    for old in files.iter().take(excess).filter(|f| f.as_str() != current) {
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_shaped_values_are_masked_and_plain_text_is_kept() {
        let text = "key sk-abcdefghijklmnop1234 and ghp_abcdefghijklmnopqrstuv1 Bearer abcdefghijklmnop\napi_key = \"s3cr3t\" password: hunter2, ok\nAKIAABCDEFGHIJKLMNOP done\n-----BEGIN RSA PRIVATE KEY-----\nxyz\n-----END RSA PRIVATE KEY----- after";
        assert_eq!(
            redact_text(text),
            "key [redacted] and [redacted] [redacted]\napi_key = [redacted] password: [redacted], ok\n[redacted] done\n[redacted] after"
        );
        assert_eq!(redact_text("nothing to hide"), "nothing to hide");
    }

    #[test]
    fn a_fence_is_longer_than_any_backtick_run_in_its_text() {
        assert_eq!(fenced("a"), "```text\na\n```");
        assert_eq!(fenced("x ```` y"), "`````text\nx ```` y\n`````");
    }

    #[test]
    fn a_sleep_handoff_names_its_plan_phase_and_wake_and_carries_no_last_message() {
        let c = HandoffContent {
            portfolio: vec!["plans/p/plan.md".into()],
            plan: Some("plans/p".into()),
            phase: Some("03".into()),
            wake_at: Some("2026-12-16T00:00:00Z".into()),
            ..Default::default()
        };
        assert_eq!(
            build_handoff("lead", "x", "sid", "sleep", &c),
            format!("{VERIFY_LINE}\n\n# Handoff: lead-x\n\n- session: sid\n- rotation: sleep\n\n- plan: plans/p\n- phase: 03\n- wake at: 2026-12-16T00:00:00Z\n\n## Portfolio files to reread\n\n- plans/p/plan.md\n\n## Delta since the last handoff\n\n(none recorded)\n")
        );
        let manual = build_handoff(
            "lead",
            "x",
            "sid",
            "manual",
            &HandoffContent {
                last_assistant_message: Some("bye".into()),
                session_crons: vec![
                    json!({"schedule": "*/5 * * * *", "prompt": "go", "recurring": false}),
                ],
                background_tasks: vec![json!({"id": "t1", "command": "npm test"})],
                ..Default::default()
            },
        );
        // The talk with a person is carried for every reason, a release included.
        let release = build_handoff(
            "shaper",
            "x",
            "sid",
            "release",
            &HandoffContent {
                talk: Some(super::super::conversation::Talk {
                    owner: "and the cache?".into(),
                    reply: Some("still open".into()),
                    at_ms: 0,
                    unrecorded: false,
                }),
                ..Default::default()
            },
        );
        assert!(release.contains("## Where the talk stood"));
        assert!(release.contains("and the cache?") && release.contains("still open"));
        assert!(manual.contains("- (none listed)"));
        assert!(manual.contains("- Recreate with the session's cron tool before the first task: schedule '*/5 * * * *', prompt \"go\" (one-shot)."));
        assert!(manual.contains("- task t1: `npm test`: rerun only if its result still matters."));
        assert!(manual.ends_with("## Last assistant message (verbatim)\n\n```text\nbye\n```\n\n## Pending question (verbatim)\n\n(none)\n"));
    }

    #[test]
    fn a_handoff_is_written_once_its_pointer_after_it_and_old_ones_pruned_to_keep() {
        let d = super::super::TestDir::new("rot-handoff-write", "w");
        let at = |ms: i64, sid: &'static str| HandoffWrite {
            persona: "lead",
            name: "x",
            session_id: sid,
            rotate: "sleep",
            keep: 2,
            now_ms: ms,
            content: HandoffContent::default(),
        };
        // 2026-12-15T01:02:03.004Z
        let t = 1_797_296_523_004;
        let first = write_handoff(&d, &at(t, "ab-cd")).unwrap();
        assert_eq!(first.file_name().unwrap(), "261215-0102-abcd.md");
        let lineage = first.parent().unwrap().to_path_buf();
        let pointer: Value =
            serde_json::from_str(&std::fs::read_to_string(lineage.join("latest.json")).unwrap())
                .unwrap();
        assert_eq!(
            pointer,
            json!({"file": "261215-0102-abcd.md", "session": "ab-cd", "rotate": "sleep", "writtenAt": "2026-12-15T01:02:03.004Z"})
        );
        let again = write_handoff(&d, &at(t, "ab-cd")).unwrap_err();
        assert_eq!(again.code(), "handoff-exists");
        write_handoff(&d, &at(t + 60_000, "s2")).unwrap();
        write_handoff(&d, &at(t + 120_000, "s3")).unwrap();
        let mut left: Vec<String> = std::fs::read_dir(&lineage)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|f| f.ends_with(".md"))
            .collect();
        left.sort();
        assert_eq!(left, ["261215-0103-s2.md", "261215-0104-s3.md"]);
        assert_eq!(
            write_handoff(&d, &at(t + 60_000, "s2")).unwrap_err().code(),
            "handoff-exists"
        );
        let mut bad = at(t, "s");
        bad.rotate = "nope";
        assert_eq!(write_handoff(&d, &bad).unwrap_err().code(), "bad-reason");
        assert!(matches!(
            write_handoff(&d, &at(t, "--")),
            Err(WriteError::BadSession)
        ));
    }
}

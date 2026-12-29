//! `fgos hook session-rotation --event <stop|session-start>`: the rotation hook of a head session, served natively
//! before the composition root (a `HookKind` of `apps/fgos/src/routing.rs`).
//!
//! The hook only measures, decides and asks. Identity moves roles and the rotation executor rotates; the hook
//! reaches them through the head request socket of its own supervisor (`session answered` for a successor's first
//! answer, `session rotate` for a full context). A head session is one with `FGOS_HEAD_ROLE` set (the role is never
//! parsed: the persona and name come from `FGOS_HEAD_PERSONA` and `FGOS_HEAD_NAME`, declared by the session start
//! door). In any other session only the session start acts: it prints what the start-context composer selects for a
//! session opened by hand. The hook never blocks, prints nothing to the conversation except the session start's one
//! `additionalContext` object, and ends with status 0 on every path. A failure leaves one line on stderr, which Claude Code does not
//! show the model. Files read: `packages/session-host/contracts/rotation-files.v1.json`.
use super::mailbox_config::effective_config;
use super::mailbox_identity::state_root;
use fgos_distribution::shim::project_shim_path;
use fgos_run_supervisor::head_client::{
    request_head_waiting, ClientError, RotationWait, REPLY_TIMEOUT,
};
use fgos_session_host::rotation::conversation::{talk_of, HoldFacts, RECORD_REASON};
use fgos_session_host::rotation::decide::{decide, AtRest, Level, RotationConfig};
use fgos_session_host::rotation::handoff::{
    awaits_answer, lineage_dir, read_latest, rotation_id_of,
};
use fgos_session_host::rotation::measure::{measure, Source, Sources, FRESH_WAIT};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_STDIN: u64 = 4 * 1024 * 1024;
const MAX_TEXT: usize = 8000;
const MAX_PORTFOLIO: usize = 50;
const MAX_PATH_CHARS: usize = 300;
const MAX_FACT_LIST: usize = 20;
const SIDECAR_MAX_BYTES: u64 = 256 * 1024;
const SIDECAR_KEEP_LINES: usize = 500;
/// The reason of a stop that measured below soft: the host records it and rotates nothing.
const NO_ROTATION_REASON: &str = "none";

/// Runs one hook call and ends the process with status 0.
pub fn main(args: &[OsString]) -> ! {
    let _ = std::panic::catch_unwind(|| run(args));
    std::process::exit(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Stop,
    SessionStart,
    StatusLine,
}

/// `--event <stop|session-start|status-line>`, once, nothing else.
fn parse(args: &[OsString]) -> Option<Event> {
    match args {
        [flag, value] if flag == "--event" => match value.to_str()? {
            "stop" => Some(Event::Stop),
            "session-start" => Some(Event::SessionStart),
            "status-line" => Some(Event::StatusLine),
            _ => None,
        },
        _ => None,
    }
}

/// The head the call runs in, from the environment the session start door declared.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Head {
    persona: String,
    name: String,
    gen: Option<u64>,
    socket: Option<PathBuf>,
}

fn head_from_env(get: &dyn Fn(&str) -> Option<String>) -> Option<Head> {
    let set = |key: &str| get(key).filter(|v| !v.is_empty());
    set("FGOS_HEAD_ROLE")?;
    Some(Head {
        persona: set("FGOS_HEAD_PERSONA")?,
        name: set("FGOS_HEAD_NAME")?,
        gen: set("FGOS_HEAD_GEN").and_then(|g| g.parse().ok()),
        socket: set("FGOS_HEAD_REQUEST_SOCKET").map(PathBuf::from),
    })
}

/// What a stop needs from outside the files: the verb door, the session's Identity id, the config.
struct Ports<'a> {
    ask: &'a dyn Fn(&str, &Value) -> Result<Value, ClientError>,
    session_id: &'a dyn Fn() -> Option<String>,
    config: &'a dyn Fn() -> Result<RotationConfig, String>,
    now_ms: u64,
    wait: Duration,
    /// The open-or-unrecorded talk facts of a conversation head.
    talk: &'a dyn Fn(Option<&Path>) -> TalkNow,
}

/// What the hook knows of the talk with a person: the default is a head that talks with none.
#[derive(Debug, Clone, Copy, Default)]
struct TalkNow {
    open: bool,
    unrecorded: bool,
}

/// `text` cut to at most `MAX_TEXT` UTF-16 units, the bound the verbs state.
fn bounded(text: &str) -> String {
    let mut units = 0;
    text.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= MAX_TEXT
        })
        .collect()
}

fn payload_str<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn count(payload: &Value, key: &str) -> usize {
    payload
        .get(key)
        .and_then(Value::as_array)
        .map_or(0, Vec::len)
}

struct StopError {
    code: String,
    detail: String,
    message: String,
}

impl StopError {
    fn new(code: &str, detail: impl ToString) -> Self {
        let detail = detail.to_string();
        Self {
            code: code.into(),
            message: detail.clone(),
            detail,
        }
    }

    fn from_client(e: ClientError, verb: &str) -> Self {
        let message = format!("{verb}: {e}");
        let detail = e.detail.or(e.message).unwrap_or_else(|| e.code.clone());
        let mut error = Self::new(&e.code, detail);
        error.message = message;
        error
    }
}

fn record_incident(lineage: &Path, code: &str, detail: &str) {
    let file = lineage.join("incidents.jsonl");
    let at = fgos_host_runtime::civil_time::format_system_time_utc(SystemTime::now());
    let detail_bounded: String = detail.chars().take(300).collect();
    let line = json!({
        "at": at,
        "event": "stop-failed",
        "code": code,
        "detail": detail_bounded,
    });
    let _ = std::fs::create_dir_all(lineage);
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| {
            use std::io::Write;
            writeln!(f, "{line}")
        });
}

/// A stop: a successor whose generation the pending rotation waits for answers it; any other stop measures,
/// decides and, on soft or hard, asks for the rotation. A stop that answered does not also measure.
fn stop(head: &Head, fgos_dir: &Path, payload: &Value, ports: &Ports) -> Result<(), String> {
    let lineage = lineage_dir(fgos_dir, &head.persona, &head.name).map_err(|e| e.to_string())?;
    match stop_inner(head, &lineage, payload, ports) {
        Ok(()) => Ok(()),
        Err(err) => {
            record_incident(&lineage, &err.code, &err.detail);
            Err(err.message)
        }
    }
}

fn stop_inner(
    head: &Head,
    lineage: &Path,
    payload: &Value,
    ports: &Ports,
) -> Result<(), StopError> {
    if let Some(gen) = head.gen {
        if awaits_answer(lineage, gen).map_err(|e| StopError::new("awaits-answer-error", e))? {
            return answer(head, lineage, payload, ports);
        }
    }
    let config = (ports.config)().map_err(|e| StopError::new("config-error", e))?;
    let thresholds = config
        .thresholds_for(&head.persona)
        .map_err(|e| StopError::new("thresholds-error", e))?;
    let transcript = payload_str(payload, "transcript_path").map(PathBuf::from);
    let session = payload_str(payload, "session_id");
    let sidecar = match (&transcript, session) {
        (Some(t), Some(s)) => fgos_session_host::rotation::measure::sidecar_path(t, s),
        _ => None,
    };
    let measured = measure(
        &Sources {
            sidecar: sidecar.as_deref(),
            transcript: transcript.as_deref(),
            session_id: session,
            after_ms: ports.now_ms,
            window_size: config.window_size,
        },
        ports.wait,
    );
    let talk = (ports.talk)(transcript.as_deref());
    let rest = AtRest {
        pending_question: false,
        conversation_open: talk.open,
        background_tasks: count(payload, "background_tasks"),
        session_crons: count(payload, "session_crons"),
    };
    let weekly_used = measured
        .as_ref()
        .and_then(|m| m.quota.as_ref())
        .map(|q| q.weekly_used);
    let decision = decide(
        measured.as_ref().map(|m| m.fraction),
        thresholds,
        rest,
        weekly_used,
    );
    // A rotation that cannot wait has the talk recorded first: this stop is refused once, the next one rotates.
    let record_first = decision.rotate == Level::Hard
        && talk.unrecorded
        && payload["stop_hook_active"] != json!(true);
    // Every stop asks, so the host sees and records each decision; below soft the host starts nothing.
    let reason = if record_first {
        NO_ROTATION_REASON
    } else {
        decision.rotate.reason().unwrap_or(NO_ROTATION_REASON)
    };
    let measure = json!({
        "fraction": measured.as_ref().map(|m| m.fraction),
        "source": measured.as_ref().map(|m| match m.source { Source::Sidecar => "sidecar", Source::Transcript => "transcript" }),
        "stale": measured.as_ref().is_some_and(|m| m.stale),
        "decision": if record_first { "record-before-rotation" } else { decision.reason },
    });
    if record_first {
        println!(
            "{}",
            json!({ "decision": "block", "reason": RECORD_REASON })
        );
    }
    if reason == NO_ROTATION_REASON {
        return (ports.ask)(
            "session rotate",
            &json!({ "persona": head.persona, "name": head.name, "reason": reason, "measure": measure }),
        )
        .map(|_| ())
        .map_err(|e| StopError::from_client(e, "session rotate"));
    }
    let portfolio: Vec<&String> = config
        .reload_of(&head.persona)
        .iter()
        .filter(|p| !p.is_empty() && p.chars().count() <= MAX_PATH_CHARS)
        .take(MAX_PORTFOLIO)
        .collect();
    let mut facts = json!({ "portfolio": portfolio });
    if let Some(id) = session {
        facts["sessionId"] = json!(bounded(id));
    }
    if let Some(message) = payload_str(payload, "last_assistant_message") {
        facts["lastAssistantMessage"] = json!(bounded(message));
    }
    if let Some(crons) = payload.get("session_crons").and_then(Value::as_array) {
        let list: Vec<Value> = crons
            .iter()
            .take(MAX_FACT_LIST)
            .filter_map(|c| c.as_object())
            .map(|obj| {
                let mut entry = serde_json::Map::new();
                if let Some(s) = obj.get("schedule").and_then(Value::as_str) {
                    entry.insert("schedule".into(), json!(bounded(s)));
                }
                if let Some(p) = obj.get("prompt").and_then(Value::as_str) {
                    entry.insert("prompt".into(), json!(bounded(p)));
                }
                if let Some(r) = obj.get("recurring").and_then(Value::as_bool) {
                    entry.insert("recurring".into(), json!(r));
                }
                Value::Object(entry)
            })
            .collect();
        facts["sessionCrons"] = json!(list);
    }
    if let Some(tasks) = payload.get("background_tasks").and_then(Value::as_array) {
        let list: Vec<Value> = tasks
            .iter()
            .take(MAX_FACT_LIST)
            .filter_map(|t| t.as_object())
            .map(|obj| {
                let mut entry = serde_json::Map::new();
                if let Some(id) = obj.get("id").and_then(Value::as_str) {
                    entry.insert("id".into(), json!(bounded(id)));
                }
                if let Some(desc) = obj.get("description").and_then(Value::as_str) {
                    entry.insert("description".into(), json!(bounded(desc)));
                }
                if let Some(cmd) = obj.get("command").and_then(Value::as_str) {
                    entry.insert("command".into(), json!(bounded(cmd)));
                }
                Value::Object(entry)
            })
            .collect();
        facts["backgroundTasks"] = json!(list);
    }
    if decision.reason == "weekly-quota-near-limit" {
        if let Some(quota) = measured.as_ref().and_then(|m| m.quota.as_ref()) {
            let mut q = serde_json::Map::new();
            q.insert("weeklyUsed".into(), json!(quota.weekly_used));
            if let Some(resets_at) = &quota.resets_at {
                q.insert("resetsAt".into(), json!(resets_at));
            }
            facts["quota"] = Value::Object(q);
        }
    }
    let args = json!({ "persona": head.persona, "name": head.name, "reason": reason, "stopFacts": facts, "measure": measure });
    (ports.ask)("session rotate", &args)
        .map(|_| ())
        .map_err(|e| StopError::from_client(e, "session rotate"))
}

/// The talk facts of this stop's own transcript, for a persona in `watcher.conversationPersonas`.
fn talk_now(fgos_dir: &Path, head: &Head, transcript: Option<&Path>, now_ms: u64) -> TalkNow {
    let (Ok(config), Some(root)) = (effective_config(fgos_dir), fgos_dir.parent()) else {
        return TalkNow::default();
    };
    if !super::conversation::talks(&config, &head.persona) {
        return TalkNow::default();
    }
    let talk = transcript.and_then(talk_of);
    let now = i64::try_from(now_ms).unwrap_or(i64::MAX);
    let millis = |key: &str| {
        config["watcher"][key]
            .as_i64()
            .map_or(0, |secs| secs.saturating_mul(1000))
    };
    let facts = HoldFacts {
        held: super::conversation::held_since(
            root,
            &head.persona,
            &head.name,
            now,
            millis("conversationHoldMaxSec"),
        )
        .is_some(),
        pending_question: super::conversation::pending_question(
            root,
            &format!("head:{}-{}", head.persona, head.name),
        ),
        unrecorded: talk.as_ref().is_some_and(|t| t.unrecorded),
        owner_at_ms: talk.as_ref().map(|t| t.at_ms),
    };
    TalkNow {
        open: facts.open(now, millis("conversationQuietSec")),
        unrecorded: facts.unrecorded,
    }
}

/// The successor's first answer: its session id, the rotation id read from its own handoff, and its first message.
fn answer(head: &Head, lineage: &Path, payload: &Value, ports: &Ports) -> Result<(), StopError> {
    // No message yet: this stop was not an answer; the next one is.
    let Some(message) = payload_str(payload, "last_assistant_message") else {
        return Ok(());
    };
    let latest = read_latest(lineage)
        .map_err(|e| StopError::new("handoff-read-error", e))?
        .ok_or_else(|| {
            StopError::new(
                "no-handoff",
                "the successor has no handoff to read the rotation id from",
            )
        })?;
    let rotation_id = rotation_id_of(&latest.text)
        .ok_or_else(|| StopError::new("no-rotation-id", "the handoff carries no rotation id"))?;
    let session_id = (ports.session_id)()
        .ok_or_else(|| StopError::new("no-session-id", "this session has no Identity id"))?;
    let args = json!({ "persona": head.persona, "name": head.name, "sessionId": session_id, "rotationId": rotation_id, "message": bounded(message) });
    (ports.ask)("session answered", &args)
        .map(|_| ())
        .map_err(|e| StopError::from_client(e, "session answered"))
}

/// A session start: when a rotation waits for this session's first answer, the instruction to give it as the one
/// `additionalContext` object; otherwise nothing. The handoff itself reaches the successor once, in its opening,
/// through the start-context composer's handoff contributor.
fn session_start(head: &Head, fgos_dir: &Path) -> Result<Option<String>, String> {
    let lineage = lineage_dir(fgos_dir, &head.persona, &head.name).map_err(|e| e.to_string())?;
    let awaiting = match head.gen {
        Some(gen) => awaits_answer(&lineage, gen).map_err(|e| e.to_string())?,
        None => false,
    };
    let root = fgos_dir.parent().unwrap_or(Path::new(""));
    if !awaiting {
        return Ok(start_output(&with_outside_check(String::new(), root)));
    }
    let instruction = format!(
        "A rotation is waiting for this session's first answer; right after the start ritual's one line, in this same turn, answer by running printf '%s' '{{\"last_assistant_message\":\"<that line, with no quote characters>\"}}' | \"{}\" hook session-rotation --event stop ; use the installed path, not the fgos shell function; role-gated verbs wait until the role moves.",
        project_shim_path(root).display()
    );
    Ok(start_output(&with_outside_check(instruction, root)))
}

/// The read-only outside-text check (project files only, no ancestor walk) appended to a session start's context:
/// nothing when clean, one line when it cannot run.
fn with_outside_check(text: String, root: &Path) -> String {
    let lines = super::outside_text::check_lines(root);
    if lines.is_empty() {
        return text;
    }
    let check = lines.join("\n");
    if text.is_empty() {
        check
    } else {
        format!("{text}\n\n{check}")
    }
}

/// A session opened by hand (no head identity): its start composed by the start-context composer as a hand-opened
/// Claude session of the project, under the configured entry persona; empty when no block is selected. A refusal or
/// an unreadable config is an error for stderr; it never blocks the session.
fn hand_opened_start(fgos_dir: &Path) -> Result<String, String> {
    let root = fgos_dir
        .parent()
        .ok_or("the .fgos directory has no project")?;
    let config = effective_config(fgos_dir).map_err(|e| e.detail())?;
    let persona = config
        .pointer("/startContext/entryPersona")
        .and_then(Value::as_str)
        .ok_or("startContext.entryPersona is not set")?;
    let project = std::fs::read(fgos_dir.join("project.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|v| v["handle"].as_str().map(str::to_owned))
        .or_else(|| root.file_name().map(|n| n.to_string_lossy().into_owned()))
        .ok_or("the project has no name")?;
    let request = json!({
        "facts": {"sessionType": "hand-opened", "agentCli": "claude", "project": project, "persona": persona},
        "payloads": [],
        "delivery": "hook-context"
    });
    let args: Vec<String> = ["compose", "--protocol", "1", "--root"]
        .iter()
        .map(|s| s.to_string())
        .chain([root.to_string_lossy().into_owned()])
        .collect();
    let (_, answer) = super::start_context::run(&args, &request.to_string());
    if let Some(refused) = answer.get("refusal").or_else(|| answer.get("error")) {
        return Err(format!("the start context is refused: {refused}"));
    }
    let text = answer["result"]["blocks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    Ok(text)
}

/// The one `additionalContext` object of a session start, or nothing for an empty text.
fn start_output(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| {
        json!({ "hookSpecificOutput": { "hookEventName": "SessionStart", "additionalContext": text } })
            .to_string()
    })
}

/// `<project>/.fgos` of the directory the head was started in: Claude Code's project directory when it names a
/// directory (its hook cwd follows the model's `cd`), else the cwd. That is the `projectRoot` the session start door
/// recorded the lineage under, which is not always the main checkout (a head started in a linked worktree).
fn fgos_dir_of(
    head_project_root: Option<&std::ffi::OsStr>,
    claude_project_dir: Option<&std::ffi::OsStr>,
    cwd: &Path,
) -> Option<PathBuf> {
    fn named(v: Option<&std::ffi::OsStr>) -> Option<&Path> {
        v.filter(|d| !d.is_empty())
            .map(Path::new)
            .filter(|d| d.is_dir())
    }
    // The launch door names the project root the lineage was recorded under; a head in a linked worktree has a
    // `.fgos` of its own there, so Claude's project directory alone would read the wrong one.
    if let Some(dir) = named(head_project_root)
        .map(|d| d.join(".fgos"))
        .filter(|d| d.is_dir())
    {
        return Some(dir);
    }
    let start = named(claude_project_dir).unwrap_or(cwd);
    Some(start.join(".fgos")).filter(|dir| dir.is_dir())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

fn append_sidecar_record(sidecar: &Path, record: &Value) -> Result<(), std::io::Error> {
    if let Some(parent) = sidecar.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let line = serde_json::to_string(record)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(sidecar)?;
    use std::io::Write;
    writeln!(f, "{line}")?;
    if let Ok(meta) = std::fs::metadata(sidecar) {
        if meta.len() > SIDECAR_MAX_BYTES {
            if let Ok(text) = std::fs::read_to_string(sidecar) {
                let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
                if lines.len() > SIDECAR_KEEP_LINES {
                    let kept = &lines[lines.len() - SIDECAR_KEEP_LINES..];
                    let mut truncated = kept.join("\n");
                    truncated.push('\n');
                    let _ = std::fs::write(sidecar, truncated);
                }
            }
        }
    }
    Ok(())
}

/// ANSI wrapper with the same stable prefix and suffix the ak status line uses,
/// so a color never leaks into the text around it.
fn paint(text: &str, code: &str, color: bool) -> String {
    if color {
        format!("\x1b[22m\x1b[39m{code}{text}\x1b[0m\x1b[22m\x1b[39m")
    } else {
        text.to_string()
    }
}

/// One quota window of the status line: its label, used percentage and the
/// seconds left until it resets, when the payload says so.
struct QuotaWindow {
    label: &'static str,
    pct: f64,
    left_secs: Option<u64>,
}

/// Time to reset in the ak form: `42m`, `1h30m`, `2h`, `4d`; empty once past.
fn countdown(secs: u64) -> String {
    let mins = secs / 60;
    if secs == 0 {
        String::new()
    } else if mins < 60 {
        format!("{mins}m")
    } else if mins < 1440 {
        match mins % 60 {
            0 => format!("{}h", mins / 60),
            m => format!("{}h{m}m", mins / 60),
        }
    } else {
        format!("{}d", mins / 1440)
    }
}

/// The person's home under the one home rule, as text.
fn home_text() -> Option<String> {
    fgos_config::machine::home_dir(|key| std::env::var(key).ok())
        .map(|home| home.to_string_lossy().into_owned())
}

/// The working directory with the home folder written as `~`, as ak shows it.
fn tilde(dir: &str, home: Option<&str>) -> String {
    match home.filter(|h| !h.is_empty()) {
        Some(h) if dir == h => "~".to_string(),
        Some(h) => dir
            .strip_prefix(h)
            .filter(|rest| rest.starts_with('/'))
            .map_or_else(|| dir.to_string(), |rest| format!("~{rest}")),
        None => dir.to_string(),
    }
}

/// The checked-out branch of the repository holding `dir`, read from the repo's
/// HEAD file without starting git (a linked worktree's `.git` file is followed). A
/// detached HEAD shows its first seven characters; outside a repository there is none.
fn git_branch(dir: &Path) -> Option<String> {
    for d in dir.ancestors() {
        let dot = d.join(".git");
        let git_dir = if dot.is_dir() {
            dot
        } else if dot.is_file() {
            let text = std::fs::read_to_string(&dot).ok()?;
            let target = Path::new(text.trim().strip_prefix("gitdir:")?.trim());
            d.join(target)
        } else {
            continue;
        };
        let head = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
        let head = head.trim();
        return Some(match head.strip_prefix("ref: refs/heads/") {
            Some(branch) => branch.to_string(),
            None => head.chars().take(7).collect(),
        });
    }
    None
}

/// Renders the head status line in the ak layout: model and context percentage
/// joined by " - ", then the quota windows with an hourglass, each as
/// `label pct% (time to reset)`, then the folder and the git branch. The model is
/// cyan; the context percentage is green below 70, yellow from 70 and red from 85;
/// the quota is green and turns red when any window is at 85 or more; the folder is
/// yellow and the branch magenta. Segments are separated by two spaces, a missing
/// figure is left out, and with color off the text alone stays readable.
fn render_status_line(
    model: Option<&str>,
    ctx_pct: Option<f64>,
    quota: &[QuotaWindow],
    dir: Option<&str>,
    branch: Option<&str>,
    write_err: Option<&str>,
    color: bool,
) -> String {
    let model = model
        .filter(|m| !m.trim().is_empty())
        .unwrap_or("fgOS head");
    let mut head = format!("\u{1F916} {}", paint(model, "\x1b[36m", color));
    if let Some(c) = ctx_pct {
        let code = if c.round() >= 85.0 {
            "\x1b[31m"
        } else if c.round() >= 70.0 {
            "\x1b[33m"
        } else {
            "\x1b[32m"
        };
        head.push_str(&format!(" - {}", paint(&format!("{c:.0}%"), code, color)));
    }
    let mut parts = vec![head];
    if !quota.is_empty() {
        let code = if quota.iter().any(|w| w.pct.round() >= 85.0) {
            "\x1b[31m"
        } else {
            "\x1b[32m"
        };
        let text = quota
            .iter()
            .map(
                |w| match w.left_secs.map(countdown).filter(|c| !c.is_empty()) {
                    Some(c) => format!("{} {:.0}% ({c})", w.label, w.pct),
                    None => format!("{} {:.0}%", w.label, w.pct),
                },
            )
            .collect::<Vec<_>>()
            .join("  ");
        parts.push(format!("\u{231B} {}", paint(&text, code, color)));
    }
    if let Some(d) = dir.filter(|d| !d.is_empty()) {
        parts.push(format!("\u{1F4C1} {}", paint(d, "\x1b[33m", color)));
    }
    if let Some(b) = branch.filter(|b| !b.is_empty()) {
        parts.push(format!("\u{1F33F} {}", paint(b, "\x1b[35m", color)));
    }
    if let Some(err) = write_err {
        parts.push(paint(&format!("({err})"), "\x1b[31m", color));
    }
    parts.join("  ")
}

fn status_line(head_role: Option<&str>, payload: &Value) -> Option<String> {
    head_role.filter(|r| !r.trim().is_empty())?;
    let session_id = payload
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let transcript = payload
        .get("transcript_path")
        .and_then(Value::as_str)
        .map(Path::new);
    let sidecar = match (transcript, session_id) {
        (Some(t), s) if !s.is_empty() => fgos_session_host::rotation::measure::sidecar_path(t, s),
        _ => None,
    };
    let mut record = json!({
        "ts": now_ms(),
        "session_id": session_id,
    });
    if let Some(cw) = payload.get("context_window").filter(|v| v.is_object()) {
        record["context_window"] = cw.clone();
    }
    if let Some(seven_day) = payload
        .pointer("/rate_limits/seven_day")
        .and_then(Value::as_object)
    {
        let used_percentage = seven_day.get("used_percentage").and_then(Value::as_f64);
        let resets_at = seven_day.get("resets_at").and_then(Value::as_i64);
        if let (Some(pct), Some(secs)) = (used_percentage, resets_at.filter(|s| *s > 0)) {
            let reset_sys = UNIX_EPOCH + Duration::from_secs(secs as u64);
            let iso = fgos_host_runtime::civil_time::format_system_time_utc(reset_sys);
            let mut quota = serde_json::Map::new();
            quota.insert("weeklyUsed".into(), json!(pct / 100.0));
            quota.insert("resetsAt".into(), json!(iso));
            record["quota"] = Value::Object(quota);
        }
    }
    let write_err: Option<String> = if let Some(sidecar_path) = &sidecar {
        if let Err(e) = append_sidecar_record(sidecar_path, &record) {
            Some(format!("sidecar write failed: {e}"))
        } else {
            None
        }
    } else {
        Some("sidecar path unavailable: missing transcript_path or session_id".to_string())
    };

    let ctx_pct = payload
        .pointer("/context_window/used_percentage")
        .and_then(Value::as_f64);
    let cwd = payload
        .pointer("/workspace/current_dir")
        .or_else(|| payload.get("cwd"))
        .and_then(Value::as_str);
    let dir = cwd.map(|d| tilde(d, home_text().as_deref()));
    let branch = cwd.and_then(|d| git_branch(Path::new(d)));
    let now_secs = now_ms() / 1000;
    let window = |label: &'static str, pct: Option<f64>, key: &str| {
        pct.map(|pct| QuotaWindow {
            label,
            pct,
            left_secs: payload
                .pointer(&format!("/rate_limits/{key}/resets_at"))
                .and_then(Value::as_u64)
                .map(|at| at.saturating_sub(now_secs)),
        })
    };
    let quota: Vec<QuotaWindow> = [
        window(
            "5h",
            payload
                .pointer("/rate_limits/five_hour/used_percentage")
                .and_then(Value::as_f64),
            "five_hour",
        ),
        window(
            "wk",
            record
                .pointer("/quota/weeklyUsed")
                .and_then(Value::as_f64)
                .map(|u| u * 100.0),
            "seven_day",
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    let color = std::env::var_os("NO_COLOR").is_none();
    let model = payload
        .pointer("/model/display_name")
        .and_then(Value::as_str);
    Some(render_status_line(
        model,
        ctx_pct,
        &quota,
        dir.as_deref(),
        branch.as_deref(),
        write_err.as_deref(),
        color,
    ))
}

/// What this head's running ticket is doing, so a pane that sits idle says what it sits for.
fn waiting_of(role: &str) -> Option<String> {
    let cwd = std::env::current_dir().ok()?;
    let fgos_dir = fgos_dir_of(
        std::env::var_os("FGOS_HEAD_PROJECT_ROOT").as_deref(),
        std::env::var_os("CLAUDE_PROJECT_DIR").as_deref(),
        &cwd,
    )?;
    let now = i64::try_from(now_ms()).ok()?;
    fgos_run_supervisor::head_ticket::waiting_line(fgos_dir.parent()?, role, now)
}

fn handle_status_line(head_role: Option<&str>, stdin: impl Read) -> Option<String> {
    let mut text = String::new();
    let _ = stdin.take(MAX_STDIN).read_to_string(&mut text);
    let payload: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    status_line(head_role, &payload)
}

fn run(args: &[OsString]) {
    let Some(event) = parse(args) else { return };
    if event == Event::StatusLine {
        let head_role = std::env::var("FGOS_HEAD_ROLE").ok();
        if let Some(mut line) = handle_status_line(head_role.as_deref(), std::io::stdin()) {
            if let Some(waiting) = head_role.as_deref().and_then(waiting_of) {
                line.push_str(&format!("  \u{23F3} {waiting}"));
            }
            println!("{line}");
        }
        return;
    }
    let head = head_from_env(&|key| std::env::var(key).ok());
    let fail = |why: String| eprintln!("fgos hook session-rotation: {why}");
    let Ok(cwd) = std::env::current_dir() else {
        return;
    };
    let fgos_dir = fgos_dir_of(
        std::env::var_os("FGOS_HEAD_PROJECT_ROOT").as_deref(),
        std::env::var_os("CLAUDE_PROJECT_DIR").as_deref(),
        &cwd,
    );
    let Some(head) = head else {
        // A session opened by hand: no head identity, so it gets what the composer selects for its facts.
        if let (Event::SessionStart, Some(fgos_dir)) = (event, fgos_dir) {
            // The outside-text check does not depend on the composed start: a refused start still shows it.
            let text = hand_opened_start(&fgos_dir).unwrap_or_else(|why| {
                fail(why);
                String::new()
            });
            let root = fgos_dir.parent().unwrap_or(Path::new(""));
            if let Some(out) = start_output(&with_outside_check(text, root)) {
                println!("{out}");
            }
        }
        return;
    };
    let Some(fgos_dir) = fgos_dir else {
        return fail("the project has no .fgos directory".into());
    };
    match event {
        Event::SessionStart => match session_start(&head, &fgos_dir) {
            Ok(Some(out)) => println!("{out}"),
            Ok(None) => {}
            Err(why) => fail(why),
        },
        Event::StatusLine => unreachable!(),
        Event::Stop => {
            let mut text = String::new();
            let _ = std::io::stdin().take(MAX_STDIN).read_to_string(&mut text);
            let payload: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let ask = |verb: &str, args: &Value| {
                let socket = head.socket.as_deref().ok_or_else(|| ClientError {
                    code: "no-request-socket".into(),
                    detail: None,
                    message: None,
                })?;
                let id = format!("hook-{}-{}", std::process::id(), now_ms());
                // The stop hook answers at once: it never waits out a rotation hand-over.
                request_head_waiting(socket, verb, args, &id, REPLY_TIMEOUT, RotationWait::NONE)
            };
            let session_id = || {
                let root = state_root()?;
                fgos_identity::current_session(&root, std::process::id())
                    .ok()
                    .map(|s| s.info.id)
            };
            let config = || {
                let snapshot = effective_config(&fgos_dir).map_err(|e| e.detail())?;
                RotationConfig::from_section(
                    snapshot.get("sessionRotation").unwrap_or(&Value::Null),
                )
                .map_err(|e| e.to_string())
            };
            let talk = |transcript: Option<&Path>| talk_now(&fgos_dir, &head, transcript, now_ms());
            let ports = Ports {
                talk: &talk,
                ask: &ask,
                session_id: &session_id,
                config: &config,
                now_ms: now_ms(),
                wait: FRESH_WAIT,
            };
            if let Err(why) = stop(&head, &fgos_dir, &payload, &ports) {
                fail(why);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key| map.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    fn head(gen: Option<u64>) -> Head {
        Head {
            persona: "secretary".into(),
            name: "miu".into(),
            gen,
            socket: None,
        }
    }

    /// A test's `.fgos` directory; dropping it removes the whole temp root it sits in, on a pass or a panic.
    struct FgosDir {
        path: PathBuf,
        root: PathBuf,
    }

    impl std::ops::Deref for FgosDir {
        type Target = PathBuf;
        fn deref(&self) -> &PathBuf {
            &self.path
        }
    }

    impl AsRef<Path> for FgosDir {
        fn as_ref(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for FgosDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn fgos(tag: &str) -> (FgosDir, PathBuf) {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("srh-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let fgos_dir = FgosDir {
            path: root.join(".fgos"),
            root,
        };
        let lineage = lineage_dir(&fgos_dir, "secretary", "miu").unwrap();
        std::fs::create_dir_all(&lineage).unwrap();
        (fgos_dir, lineage)
    }

    fn transcript(dir: &Path, tokens: u64) -> PathBuf {
        let f = dir.join("t.jsonl");
        let line = json!({ "type": "assistant", "message": { "id": "m", "usage": { "input_tokens": tokens } } });
        std::fs::write(&f, format!("{line}\n")).unwrap();
        f
    }

    fn config() -> Result<RotationConfig, String> {
        RotationConfig::from_section(&json!({ "soft": 0.4, "hard": 0.7, "windowSize": 1000, "personas": { "secretary": { "reload": ["plans/a.md"] } } })).map_err(|e| e.to_string())
    }

    #[test]
    fn the_shipped_standard_rotates_the_secretary_and_supervisor_at_a_lower_soft_than_every_other_persona(
    ) {
        let (schemas, _) = fgos_config::schema::Schemas::bundled().unwrap();
        let standard = fgos_config::standard::Standard::bundled(&schemas).unwrap();
        let config =
            RotationConfig::from_section(standard.value().get("sessionRotation").unwrap()).unwrap();
        for persona in ["secretary", "supervisor"] {
            let t = config.thresholds_for(persona).unwrap();
            assert_eq!((t.soft, t.hard), (0.15, 0.7), "{persona}");
        }
        let t = config.thresholds_for("planner").unwrap();
        assert_eq!((t.soft, t.hard), (0.4, 0.7));
    }

    /// Runs one stop with a recording verb door; returns the calls and the result.
    fn run_stop(
        head: &Head,
        fgos_dir: &Path,
        payload: Value,
        reply: Result<Value, ClientError>,
    ) -> (Vec<(String, Value)>, Result<(), String>) {
        run_stop_talking(head, fgos_dir, payload, reply, TalkNow::default())
    }

    fn run_stop_talking(
        head: &Head,
        fgos_dir: &Path,
        payload: Value,
        reply: Result<Value, ClientError>,
        talk: TalkNow,
    ) -> (Vec<(String, Value)>, Result<(), String>) {
        let calls = RefCell::new(Vec::new());
        let ask = |verb: &str, args: &Value| {
            calls.borrow_mut().push((verb.to_string(), args.clone()));
            reply.clone()
        };
        let session_id = || Some("m1/claude-x".to_string());
        let ports = Ports {
            talk: &|_| talk,
            ask: &ask,
            session_id: &session_id,
            config: &config,
            now_ms: 0,
            wait: Duration::ZERO,
        };
        let result = stop(head, fgos_dir, &payload, &ports);
        (calls.into_inner(), result)
    }

    #[test]
    fn a_heads_own_hold_keeps_the_talk_open_for_the_stop_hook() {
        let (fgos_dir, lineage) = fgos("hold");
        let head = Head {
            persona: "secretary".to_owned(),
            ..head(None)
        };
        let now = 1_000_000;
        assert!(!talk_now(&fgos_dir, &head, None, now).open);
        fgos_session_host::rotation::conversation::take_hold(&lineage, 1_000_000).unwrap();
        assert!(talk_now(&fgos_dir, &head, None, now).open);
    }

    #[test]
    fn an_unrecorded_talk_is_recorded_before_a_hard_rotation_and_holds_a_soft_one() {
        let (fgos_dir, _) = fgos("talk");
        let talk = TalkNow {
            open: true,
            unrecorded: true,
        };
        let root = fgos_dir.parent().unwrap().to_path_buf();
        let asked = |tokens, active: bool| {
            let t = transcript(&root, tokens);
            let payload =
                json!({ "session_id": "s", "transcript_path": t, "stop_hook_active": active });
            let reply = Ok(json!({ "started": true }));
            let (calls, result) = run_stop_talking(&head(None), &fgos_dir, payload, reply, talk);
            result.unwrap();
            (
                calls[0].1["reason"].clone(),
                calls[0].1["measure"]["decision"].clone(),
            )
        };
        assert_eq!(
            asked(900, false),
            (json!("none"), json!("record-before-rotation"))
        );
        assert_eq!(asked(900, true).0, json!("hard"));
        assert_eq!(
            asked(500, false),
            (json!("none"), json!("conversation-open"))
        );
    }

    #[test]
    fn the_hook_does_nothing_without_a_head_role_and_takes_persona_and_name_from_their_own_variables(
    ) {
        assert_eq!(
            head_from_env(&env(&[("FGOS_HEAD_PERSONA", "p"), ("FGOS_HEAD_NAME", "n")])),
            None
        );
        assert_eq!(
            head_from_env(&env(&[
                ("FGOS_HEAD_ROLE", "head:a-b-c"),
                ("FGOS_HEAD_PERSONA", "a-b"),
                ("FGOS_HEAD_NAME", "c"),
                ("FGOS_HEAD_GEN", "2"),
                ("FGOS_HEAD_REQUEST_SOCKET", "/s")
            ])),
            Some(Head {
                persona: "a-b".into(),
                name: "c".into(),
                gen: Some(2),
                socket: Some("/s".into())
            })
        );
        assert_eq!(head_from_env(&env(&[("FGOS_HEAD_ROLE", "head:a-b")])), None);
    }

    #[test]
    fn the_lineage_root_is_the_project_directory_the_head_started_in_not_the_main_checkout() {
        let (fgos_dir, _) = fgos("root");
        let project = fgos_dir.parent().unwrap();
        let elsewhere = std::env::temp_dir();
        assert_eq!(
            fgos_dir_of(None, Some(project.as_os_str()), &elsewhere),
            Some(fgos_dir.clone())
        );
        assert_eq!(fgos_dir_of(None, None, project), Some(fgos_dir.clone()));
        assert_eq!(
            fgos_dir_of(None, Some(std::ffi::OsStr::new("/no/such/dir")), project),
            Some(fgos_dir.clone())
        );
        assert_eq!(
            fgos_dir_of(None, None, &elsewhere.join("srh-no-fgos")),
            None
        );
    }

    #[test]
    fn a_head_in_a_worktree_with_its_own_fgos_resolves_the_project_fgos_from_the_launch_root() {
        let (fgos_dir, _) = fgos("wt-root");
        let project = fgos_dir.parent().unwrap();
        let worktree = project.join("wt-checkout");
        std::fs::create_dir_all(worktree.join(".fgos")).unwrap();
        assert_eq!(
            fgos_dir_of(
                Some(project.as_os_str()),
                Some(worktree.as_os_str()),
                &worktree
            ),
            Some(fgos_dir.clone())
        );
        assert_eq!(
            fgos_dir_of(None, Some(worktree.as_os_str()), &worktree),
            Some(worktree.join(".fgos"))
        );
        assert_eq!(
            fgos_dir_of(
                Some(std::ffi::OsStr::new("/no/such/dir")),
                Some(worktree.as_os_str()),
                &worktree
            ),
            Some(worktree.join(".fgos"))
        );
    }

    #[test]
    fn only_the_event_flag_with_a_known_value_is_accepted() {
        let a = |parts: &[&str]| parts.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(parse(&a(&["--event", "stop"])), Some(Event::Stop));
        assert_eq!(
            parse(&a(&["--event", "session-start"])),
            Some(Event::SessionStart)
        );
        assert_eq!(parse(&a(&["--event", "post-tool-use"])), None);
        assert_eq!(parse(&a(&["--event"])), None);
        assert_eq!(parse(&a(&["stop"])), None);
    }

    #[test]
    fn a_stop_at_or_above_soft_asks_for_a_rotation_with_the_stop_facts_and_below_soft_asks_for_a_record_only(
    ) {
        let (fgos_dir, lineage) = fgos("rot");
        let payload = |tokens| json!({ "session_id": "s-1", "transcript_path": transcript(&lineage, tokens), "last_assistant_message": "done" });
        let (calls, result) = run_stop(&head(Some(1)), &fgos_dir, payload(300), Ok(json!({})));
        assert!(result.is_ok());
        assert_eq!(
            calls,
            vec![(
                "session rotate".to_string(),
                json!({
                    "persona": "secretary", "name": "miu", "reason": "none",
                    "measure": { "fraction": 0.3, "source": "transcript", "stale": true, "decision": "below-soft" }
                })
            )]
        );
        let (calls, result) = run_stop(
            &head(Some(1)),
            &fgos_dir,
            payload(500),
            Ok(json!({ "started": true })),
        );
        assert!(result.is_ok());
        assert_eq!(
            calls,
            vec![(
                "session rotate".to_string(),
                json!({
                    "persona": "secretary", "name": "miu", "reason": "soft",
                    "stopFacts": { "portfolio": ["plans/a.md"], "sessionId": "s-1", "lastAssistantMessage": "done" },
                    "measure": { "fraction": 0.5, "source": "transcript", "stale": true, "decision": "at-or-above-soft" }
                })
            )]
        );
        let (calls, _) = run_stop(&head(Some(1)), &fgos_dir, payload(800), Ok(json!({})));
        assert_eq!(calls[0].1["reason"], "hard");
    }

    #[test]
    fn a_head_that_stays_above_soft_across_many_stops_asks_at_every_stop() {
        let (fgos_dir, lineage) = fgos("many");
        let payload = json!({ "session_id": "s-1", "transcript_path": transcript(&lineage, 500) });
        for stop_number in 0..25 {
            // The host's answer (a rotation already running, a refusal) never makes a later stop skip its question.
            let reply = if stop_number % 2 == 0 {
                Ok(json!({ "started": false, "reason": "rotation-in-progress" }))
            } else {
                Err(ClientError {
                    code: "spawn-failed".into(),
                    detail: None,
                    message: None,
                })
            };
            let (calls, _) = run_stop(&head(Some(1)), &fgos_dir, payload.clone(), reply);
            assert_eq!(calls.len(), 1, "stop {stop_number} asked once");
            assert_eq!(calls[0].1["reason"], "soft");
        }
    }

    #[test]
    fn a_running_background_task_holds_the_rotation_and_a_refused_request_is_the_error_not_a_panic()
    {
        let (fgos_dir, lineage) = fgos("busy");
        let busy = json!({ "transcript_path": transcript(&lineage, 500), "background_tasks": [{ "id": "b" }] });
        let (calls, _) = run_stop(&head(None), &fgos_dir, busy, Ok(json!({})));
        assert_eq!(calls[0].1["reason"], "none");
        assert_eq!(calls[0].1["measure"]["decision"], "background-task-running");
        let busy_hard = json!({
            "transcript_path": transcript(&lineage, 900),
            "background_tasks": [{ "id": "b", "command": "sleep 10" }],
            "session_crons": [{ "schedule": "*/5 * * * *", "prompt": "hi", "recurring": true }]
        });
        let (calls_hard, _) = run_stop(&head(None), &fgos_dir, busy_hard, Ok(json!({})));
        assert_eq!(calls_hard[0].1["reason"], "hard");
        assert_eq!(
            calls_hard[0].1["stopFacts"]["backgroundTasks"],
            json!([{ "id": "b", "command": "sleep 10" }])
        );
        assert_eq!(
            calls_hard[0].1["stopFacts"]["sessionCrons"],
            json!([{ "schedule": "*/5 * * * *", "prompt": "hi", "recurring": true }])
        );
        let full = json!({ "transcript_path": transcript(&lineage, 900) });
        let (_, result) = run_stop(
            &head(None),
            &fgos_dir,
            full,
            Err(ClientError {
                code: "verb-not-granted".into(),
                detail: None,
                message: None,
            }),
        );
        assert_eq!(result.unwrap_err(), "session rotate: verb-not-granted");
    }

    #[test]
    fn a_successor_answers_with_the_rotation_id_of_its_handoff_and_its_own_session_and_does_not_measure(
    ) {
        let (fgos_dir, lineage) = fgos("answer");
        std::fs::write(
            lineage.join("rotation.json"),
            r#"{"id":"0123456789abcdef","gen":2}"#,
        )
        .unwrap();
        std::fs::write(
            lineage.join("261118-1000-abc12345.md"),
            "Rotation id: 0123456789abcdef\n",
        )
        .unwrap();
        std::fs::write(
            lineage.join("latest.json"),
            r#"{"file":"261118-1000-abc12345.md"}"#,
        )
        .unwrap();
        let payload = json!({ "transcript_path": transcript(&lineage, 900), "last_assistant_message": "ready" });
        let (calls, result) = run_stop(
            &head(Some(2)),
            &fgos_dir,
            payload.clone(),
            Ok(json!({ "accepted": true })),
        );
        assert!(result.is_ok());
        assert_eq!(
            calls,
            vec![(
                "session answered".to_string(),
                json!({
                    "persona": "secretary", "name": "miu", "sessionId": "m1/claude-x", "rotationId": "0123456789abcdef", "message": "ready"
                })
            )]
        );
        // Another generation is not the successor the rotation waits for: it measures like any head.
        assert_eq!(
            run_stop(&head(Some(1)), &fgos_dir, payload, Ok(json!({}))).0[0].0,
            "session rotate"
        );
        // No message yet: nothing is sent, and the next stop answers.
        assert!(
            run_stop(&head(Some(2)), &fgos_dir, json!({}), Ok(json!({})))
                .0
                .is_empty()
        );
    }

    #[test]
    fn a_successor_with_no_rotation_id_in_its_handoff_sends_nothing_and_says_why() {
        let (fgos_dir, lineage) = fgos("noid");
        std::fs::write(
            lineage.join("rotation.json"),
            r#"{"id":"0123456789abcdef","gen":2}"#,
        )
        .unwrap();
        let (calls, result) = run_stop(
            &head(Some(2)),
            &fgos_dir,
            json!({ "last_assistant_message": "ready" }),
            Ok(json!({})),
        );
        assert!(calls.is_empty());
        assert!(result.unwrap_err().contains("no handoff"));
    }

    #[test]
    fn the_session_start_prints_only_the_answer_instruction_while_a_rotation_awaits_it_and_never_the_handoff(
    ) {
        let (fgos_dir, lineage) = fgos("start-instruction");
        let expected_bin = project_shim_path(fgos_dir.parent().unwrap());
        assert!(expected_bin.is_absolute());
        std::fs::write(lineage.join("261118-1000-abc12345.md"), "handoff text\n").unwrap();
        std::fs::write(
            lineage.join("latest.json"),
            r#"{"file":"261118-1000-abc12345.md"}"#,
        )
        .unwrap();
        assert_eq!(
            session_start(&head(None), &fgos_dir).unwrap(),
            None,
            "no rotation generation"
        );
        std::fs::write(
            lineage.join("rotation.json"),
            r#"{"id":"0123456789abcdef","gen":2}"#,
        )
        .unwrap();
        let head = head(Some(2));
        let out: Value =
            serde_json::from_str(&session_start(&head, &fgos_dir).unwrap().unwrap()).unwrap();
        let expected_instruction = format!(
            "A rotation is waiting for this session's first answer; right after the start ritual's one line, in this same turn, answer by running printf '%s' '{{\"last_assistant_message\":\"<that line, with no quote characters>\"}}' | \"{}\" hook session-rotation --event stop ; use the installed path, not the fgos shell function; role-gated verbs wait until the role moves.",
            expected_bin.display()
        );
        assert_eq!(
            out,
            json!({ "hookSpecificOutput": { "hookEventName": "SessionStart", "additionalContext": expected_instruction } })
        );
        std::fs::write(lineage.join("answered.json"), r#"{"gen":2}"#).unwrap();
        assert_eq!(session_start(&head, &fgos_dir).unwrap(), None, "answered");
    }

    #[test]
    fn text_sent_to_a_verb_is_cut_at_the_stated_unit_bound() {
        assert_eq!(bounded(&"a".repeat(9000)).len(), MAX_TEXT);
        assert_eq!(bounded(&"😀".repeat(9000)).encode_utf16().count(), MAX_TEXT);
    }

    #[test]
    fn a_stop_hook_that_fails_before_the_node_route_runs_leaves_one_incident_line_in_the_lineage() {
        let (fgos_dir, lineage) = fgos("incident");
        let full = json!({ "transcript_path": transcript(&lineage, 900) });
        let (_, result) = run_stop(
            &head(None),
            &fgos_dir,
            full,
            Err(ClientError {
                code: "verb-not-granted".into(),
                detail: Some("supervisor refused verb".into()),
                message: None,
            }),
        );
        assert_eq!(
            result.unwrap_err(),
            "session rotate: verb-not-granted (supervisor refused verb)"
        );
        let incidents_file = lineage.join("incidents.jsonl");
        assert!(incidents_file.exists(), "incidents.jsonl must exist");
        let content = std::fs::read_to_string(&incidents_file).unwrap();
        let lines: Vec<&str> = content.trim().split('\n').collect();
        assert_eq!(lines.len(), 1, "exactly one incident line expected");
        let incident: Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(incident["event"], "stop-failed");
        assert_eq!(incident["code"], "verb-not-granted");
        assert_eq!(incident["detail"], "supervisor refused verb");
        assert!(incident["at"]
            .as_str()
            .is_some_and(|s| s.contains('T') && s.ends_with('Z')));
        assert_eq!(incident.as_object().unwrap().len(), 4);

        // The same owning proof also exercises the character bound without splitting Unicode.
        let (fgos_dir, lineage) = fgos("incident-bounded");
        let (_, result) = run_stop(
            &head(None),
            &fgos_dir,
            json!({}),
            Err(ClientError {
                code: "busy".into(),
                detail: Some("😀".repeat(301)),
                message: None,
            }),
        );
        assert!(result.is_err());
        let content = std::fs::read_to_string(lineage.join("incidents.jsonl")).unwrap();
        let lines: Vec<_> = content.lines().collect();
        assert_eq!(lines.len(), 1);
        let incident: Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(incident["event"], "stop-failed");
        assert_eq!(incident["code"], "busy");
        assert_eq!(incident["detail"], "😀".repeat(300));
    }

    #[test]
    fn one_record_is_written_for_a_head_payload_and_nothing_is_written_outside_a_head() {
        let (_fgos_dir, lineage) = fgos("status-line");
        let transcript_dir = lineage.join("transcripts");
        std::fs::create_dir_all(&transcript_dir).unwrap();
        let transcript_path = transcript_dir.join("test-sid-123.jsonl");
        let payload = json!({
            "session_id": "test-sid-123",
            "transcript_path": transcript_path.to_str().unwrap(),
            "context_window": {
                "total_input_tokens": 15420,
                "total_output_tokens": 3120,
                "context_window_size": 200000,
                "current_usage": {
                    "input_tokens": 15420,
                    "output_tokens": 3120,
                    "cache_creation_input_tokens": 0,
                    "cache_read_input_tokens": 0
                },
                "used_percentage": 9.27,
                "remaining_percentage": 90.73
            },
            "rate_limits": {
                "seven_day": {
                    "used_percentage": 42.0,
                    "resets_at": 1732800000
                }
            }
        });

        // 1. Head payload -> one record is written beside the transcript
        let line = status_line(Some("secretary"), &payload).unwrap();
        assert!(
            line.contains("fgOS head"),
            "model falls back to the head label: {line}"
        );
        assert!(
            line.contains("9%") && line.contains("wk 42%"),
            "figures must match the payload: {line}"
        );
        // Exact rendering, ak layout: plain text, then the same text colored.
        let windows = [
            QuotaWindow {
                label: "5h",
                pct: 20.0,
                left_secs: Some(5400),
            },
            QuotaWindow {
                label: "wk",
                pct: 42.0,
                left_secs: Some(4 * 86400 + 100),
            },
        ];
        assert_eq!(
            render_status_line(
                Some("Opus"),
                Some(9.27),
                &windows,
                Some("~/p"),
                Some("main"),
                None,
                false
            ),
            "\u{1F916} Opus - 9%  \u{231B} 5h 20% (1h30m)  wk 42% (4d)  \u{1F4C1} ~/p  \u{1F33F} main"
        );
        let hot = [QuotaWindow {
            label: "wk",
            pct: 90.0,
            left_secs: None,
        }];
        assert_eq!(
            render_status_line(Some("Opus"), Some(72.0), &hot, None, Some("main"), None, true),
            "\u{1F916} \x1b[22m\x1b[39m\x1b[36mOpus\x1b[0m\x1b[22m\x1b[39m - \x1b[22m\x1b[39m\x1b[33m72%\x1b[0m\x1b[22m\x1b[39m  \u{231B} \x1b[22m\x1b[39m\x1b[31mwk 90%\x1b[0m\x1b[22m\x1b[39m  \u{1F33F} \x1b[22m\x1b[39m\x1b[35mmain\x1b[0m\x1b[22m\x1b[39m"
        );
        assert_eq!(
            render_status_line(None, None, &[], None, None, None, false),
            "\u{1F916} fgOS head"
        );
        assert_eq!(
            render_status_line(
                Some("Opus"),
                Some(85.0),
                &[],
                None,
                None,
                Some("sidecar write failed: x"),
                false
            ),
            "\u{1F916} Opus - 85%  (sidecar write failed: x)"
        );
        // Branch: a plain repository, a linked worktree (file pointing at its own
        // git dir, detached HEAD) and a folder outside any repository.
        let (branch_fgos_dir, _) = fgos("branch");
        let base = branch_fgos_dir.parent().unwrap().to_path_buf();
        std::fs::create_dir_all(base.join("repo/.git")).unwrap();
        std::fs::create_dir_all(base.join("repo/sub/dir")).unwrap();
        std::fs::write(base.join("repo/.git/HEAD"), "ref: refs/heads/feat/x\n").unwrap();
        assert_eq!(
            git_branch(&base.join("repo/sub/dir")),
            Some("feat/x".to_string())
        );
        std::fs::create_dir_all(base.join("wt")).unwrap();
        std::fs::create_dir_all(base.join("gitdirs/wt")).unwrap();
        std::fs::write(base.join("wt/.git"), "gitdir: ../gitdirs/wt\n").unwrap();
        std::fs::write(base.join("gitdirs/wt/HEAD"), "0123456789abcdef\n").unwrap();
        assert_eq!(git_branch(&base.join("wt")), Some("0123456".to_string()));
        assert_eq!(git_branch(Path::new("/proc")), None);
        assert_eq!(tilde("/home/a/p", Some("/home/a")), "~/p");
        assert_eq!(tilde("/home/a", Some("/home/a")), "~");
        assert_eq!(tilde("/home/ab/p", Some("/home/a")), "/home/ab/p");
        assert_eq!(tilde("/x", None), "/x");
        assert_eq!(
            [0, 59, 60, 3540, 3600, 5400, 86399, 86400, 8 * 86400].map(countdown),
            ["", "0m", "1m", "59m", "1h", "1h30m", "23h59m", "1d", "8d"]
        );
        let sidecar = transcript_dir.join("test-sid-123.context-sidecar.jsonl");
        assert!(sidecar.exists(), "sidecar must exist beside transcript");
        let text = std::fs::read_to_string(&sidecar).unwrap();
        let records: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert_eq!(records.len(), 1);
        let rec: Value = serde_json::from_str(records[0]).unwrap();
        assert_eq!(rec["session_id"], "test-sid-123");
        assert_eq!(rec["context_window"]["context_window_size"], 200000);
        assert_eq!(rec["quota"]["weeklyUsed"], 0.42);
        assert!(rec["quota"]["resetsAt"]
            .as_str()
            .is_some_and(|s| s.contains('T') && s.ends_with('Z')));

        // 2. If writer cannot write, it still exits 0 (returns Ok), but prints failure in its status line
        let no_transcript_payload = json!({
            "session_id": "test-sid-123",
            "context_window": {
                "used_percentage": 9.27
            }
        });
        let failed_line = status_line(Some("secretary"), &no_transcript_payload).unwrap();
        assert!(
            failed_line.contains("sidecar path unavailable") || failed_line.contains("failed"),
            "failure must be printed in the status line: {failed_line}"
        );

        // 3. Outside a head: head_from_env returns None, and status_line returns None
        assert_eq!(head_from_env(&env(&[])), None);
        assert_eq!(status_line(None, &payload), None);
    }

    #[test]
    fn run_writes_nothing_outside_a_head() {
        let (_fgos_dir, lineage) = fgos("run-outside");
        let transcript_dir = lineage.join("transcripts");
        std::fs::create_dir_all(&transcript_dir).unwrap();
        let transcript_path = transcript_dir.join("outside.jsonl");
        let expected_sidecar = transcript_dir.join("outside-sid.context-sidecar.jsonl");

        let payload = json!({
            "session_id": "outside-sid",
            "transcript_path": transcript_path.to_str().unwrap(),
            "context_window": {
                "used_percentage": 10.0
            }
        });
        let payload_bytes = serde_json::to_vec(&payload).unwrap();

        // 1. Outside a head: nothing is written
        let res = handle_status_line(None, &payload_bytes[..]);
        assert_eq!(res, None);
        assert!(
            !expected_sidecar.exists(),
            "outside a head nothing is written"
        );

        // 2. Inside a head: one record is written
        let res = handle_status_line(Some("head:secretary-miu"), &payload_bytes[..]);
        assert!(res.is_some());
        assert!(
            expected_sidecar.exists(),
            "inside a head one record is written"
        );
        let text = std::fs::read_to_string(&expected_sidecar).unwrap();
        let records: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert_eq!(records.len(), 1);
    }

    #[test]
    fn a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context(
    ) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (fgos_dir, _) = fgos("hand-opened");
        let root = fgos_dir.parent().unwrap();
        for tracked in [
            "core/instructions/dispatch-decide-door.md",
            "core/agents/secretary.yaml",
        ] {
            let copy = root.join(tracked);
            std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
            std::fs::copy(source.join(tracked), copy).unwrap();
        }
        let rules = fgos_agent_context_engine::store::read_corpus(
            root,
            &fgos_agent_context_engine::check::OwnerList(Default::default()),
        )
        .unwrap();
        let effective = fgos_dir.join("instructions/effective");
        std::fs::create_dir_all(&effective).unwrap();
        std::fs::write(
            effective.join("rules.json"),
            fgos_agent_context_engine::set::EffectiveSet::from_composed(&rules).to_bytes(),
        )
        .unwrap();
        std::fs::write(
            fgos_dir.join("config.yaml"),
            "startContext:\n  entryPersona: secretary\n",
        )
        .unwrap();
        let out: Value =
            serde_json::from_str(&start_output(&hand_opened_start(&fgos_dir).unwrap()).unwrap())
                .unwrap();
        assert_eq!(out["hookSpecificOutput"]["hookEventName"], "SessionStart");
        let context = out["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap();
        assert!(context.contains("# Dispatch Decide Door"), "{context}");
    }
}

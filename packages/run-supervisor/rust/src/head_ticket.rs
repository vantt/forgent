//! The ticket of a long verb a head asks through its request socket (`land`, `run`, `supervisor widen`, a planner's
//! `session start`): the file under `<project>/.fgos/runtime/head-tickets/<head>/<id>.json` the request route writes
//! (`running`), the detached runner (`fgos internal head-ticket --ticket <file>`) settles (`done` or `failed`), and
//! `ticket` reads. The shape is `head-request.v1.json`'s ticket; a ticket an older writer left is read the
//! same way. Nothing here starts a process: the route and the runner in the host bring their own.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Map, Value};

use crate::head_relay::Refusal;

/// The longest message a failed ticket keeps, and the stderr tail it keeps (lines, then characters).
const FAILURE_MESSAGE_MAX_CHARS: usize = 1024;
const STDERR_TAIL_LINES: usize = 12;
/// A settled result larger than this is stored as `{truncated: true}`.
const RESULT_MAX_CHARS: usize = 20_000;
/// The most tickets a list shows, newest first.
const LIST_MAX: usize = 50;
/// How many settled tickets a list shows beside the running ones.
const LIST_SETTLED: usize = 5;
/// How often a waiting read looks again, and how often it reports a status line.
const RESULT_POLL: Duration = Duration::from_millis(200);
const RESULT_STATUS_INTERVAL_MS: i64 = 10_000;
/// How long `ticket wait` waits when the caller names no `--timeout`, and at most.
pub const RESULT_WAIT_MAX_S: f64 = 7200.0;
pub const ROUTE_RESULT_WAIT_MAX_S: f64 = 50.0;
/// The exit of a `run` that ended with no outcome line.
const RUN_ENDED_WITHOUT_OUTCOME_EXIT: i32 = 11;
const RUN_VERB: &str = "run";

fn refusal(code: &str, message: impl Into<String>) -> Refusal {
    Refusal::new(code, message)
}

/// A request id a ticket may carry: a letter or digit, then at most 63 of letters, digits, `.`, `_` and `-`.
pub fn valid_request_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && id.len() <= 64
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// A unit run id a run ticket names: a letter or digit, then at most 127 of letters, digits, `.`, `_` and `-`.
fn valid_unit_run_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && id.len() <= 128
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The folder of `role`'s tickets under `project_root`; `bad-role` for anything but `head:<lowercase name>`.
pub fn ticket_dir(project_root: &Path, role: &str) -> Result<PathBuf, Refusal> {
    let folder = role.strip_prefix("head:").filter(|rest| {
        rest.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    });
    match folder {
        Some(folder) => Ok(project_root.join(".fgos/runtime/head-tickets").join(folder)),
        None => Err(refusal(
            "bad-role",
            format!("{} is not a head role", Value::from(role)),
        )),
    }
}

/// Writes `ticket` to `file`: replaced durably, or (with `exclusive`) only when no file is there yet.
pub fn write(file: &Path, ticket: &Value, exclusive: bool) -> std::io::Result<()> {
    let dir = file.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "ticket path has no parent",
        )
    })?;
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    let name = file.file_name().and_then(|n| n.to_str()).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "ticket name is not UTF-8")
    })?;
    let bytes = format!("{ticket}\n");
    let placed = if exclusive {
        fgos_durable_file::install_once_with_mode(dir, name, bytes.as_bytes(), 0o600)
    } else {
        fgos_durable_file::replace_durably_with_mode(dir, name, bytes.as_bytes(), 0o600)
    };
    match placed {
        Ok(fgos_durable_file::Installed::AlreadyExists) => {
            Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
        }
        Ok(_) => Ok(()),
        Err(e) => Err(std::io::Error::new(e.source.kind(), e.to_string())),
    }
}

/// The JSON object a ticket file holds, or `None` when it is missing or not a JSON object.
pub fn read_file(file: &Path) -> Option<Value> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(Value::is_object)
}

/// Writes the `running` ticket of request `id` under `role`'s folder: refused `bad-args` for an id that is no ticket
/// id and `ticket-used` when that id has a ticket already (the first one stays as it was).
pub fn create(
    project_root: &Path,
    role: &str,
    id: &str,
    verb: &str,
    argv: &[String],
    host_bin: &str,
    started_at: &str,
) -> Result<(PathBuf, Value), Refusal> {
    if !valid_request_id(id) {
        return Err(refusal("bad-args", "the request id is not a ticket id"));
    }
    let file = ticket_dir(project_root, role)?.join(format!("{id}.json"));
    let ticket = json!({
        "id": id, "verb": verb, "state": "running", "runner": null, "startedAt": started_at,
        "hostBin": host_bin, "argv": argv, "cwd": project_root,
    });
    match write(&file, &ticket, true) {
        Ok(()) => Ok((file, ticket)),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(refusal(
            "ticket-used",
            format!("ticket {id} already exists"),
        )),
        Err(e) => Err(refusal(
            "verb-failed",
            format!("the ticket could not be written: {e}"),
        )),
    }
}

/// What a detached runner may run: the ticket at `file` when its canonical path is `<id>.json` directly in a head
/// folder of `<cwd>/.fgos/runtime/head-tickets` (the `cwd` the ticket names), it is still `running`, and the argv it
/// names is one `persona_allows` grants the persona of that folder's role (a policy verb, never a forwarded one).
/// Returns the ticket and its canonical file.
pub fn admit(
    file: &Path,
    persona_allows: &dyn Fn(&str, &[String]) -> bool,
) -> Result<(Value, PathBuf), Refusal> {
    let outside = |why: &str| refusal("ticket-outside-head-tickets", why.to_string());
    let canonical = std::fs::canonicalize(file)
        .map_err(|e| outside(&format!("the ticket file cannot be resolved: {e}")))?;
    let ticket = read_file(&canonical)
        .ok_or_else(|| refusal("ticket-unreadable", "the ticket is not a JSON object"))?;
    let id = ticket["id"].as_str().unwrap_or_default();
    let folder = canonical
        .parent()
        .and_then(Path::file_name)
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string();
    let under = ticket["cwd"].as_str().and_then(|cwd| {
        std::fs::canonicalize(Path::new(cwd).join(".fgos/runtime/head-tickets")).ok()
    });
    let named = canonical.file_name().and_then(|n| n.to_str()) == Some(&format!("{id}.json"));
    if !valid_request_id(id)
        || !named
        || under.is_none()
        || canonical.parent().and_then(Path::parent) != under.as_deref()
        || ticket_dir(Path::new("/"), &format!("head:{folder}")).is_err()
    {
        return Err(outside(
            "a ticket runs only as <id>.json in a head folder of the head-tickets directory of the project it names",
        ));
    }
    if ticket["state"] != "running" {
        return Err(refusal(
            "ticket-settled",
            format!("ticket {id} is not running"),
        ));
    }
    let argv: Option<Vec<String>> = ticket["argv"].as_array().and_then(|words| {
        words
            .iter()
            .map(|w| w.as_str().map(str::to_string))
            .collect()
    });
    match argv {
        Some(argv) if !argv.is_empty() && persona_allows(&format!("head:{folder}"), &argv) => {
            Ok((ticket, canonical))
        }
        _ => Err(refusal(
            "ticket-argv-not-granted",
            format!("the argv of ticket {id} is not a verb the head {folder} may ask for"),
        )),
    }
}

/// The last JSON object `text` holds: the whole text when it is one (a pretty-printed `--json` answer), else the last
/// line that is one.
pub fn last_json_object(text: &str) -> Option<Value> {
    let whole = text.trim();
    if let Ok(value) = serde_json::from_str::<Value>(whole) {
        if value.is_object() || value.is_array() {
            return Some(value);
        }
    }
    whole.lines().rev().find_map(|line| {
        serde_json::from_str::<Value>(line)
            .ok()
            .filter(|v| v.is_object() || v.is_array())
    })
}

fn is_code(text: &str) -> bool {
    text.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The host's refusal of a failed run: its JSON line's `code`/`message` (also under `error`), else the last stderr
/// line `fgos: <message> [<code>]`, `fgos: <code>: <message>` or `fgos: <message>` (the "invocation fault recorded"
/// note after it is not the refusal). Either may be absent.
pub fn refusal_of(stderr: &str, line: Option<&Value>) -> (Option<String>, Option<String>) {
    let refusal = fgos_session_host::forwarder::read_refusal(stderr);
    let field = |key: &str| {
        line.and_then(|l| {
            l.get(key)
                .or_else(|| l.get("error").and_then(|e| e.get(key)))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
    };
    let code = field("code")
        .or_else(|| refusal.as_ref().and_then(|r| r.code()).map(str::to_string))
        .filter(|c| is_code(c));
    let message = field("message")
        .or_else(|| refusal.as_ref().map(|r| r.message().to_string()))
        .filter(|m| !m.is_empty());
    (code, message)
}

fn text_of(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn error_text(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(_)) => text_of(value),
        Some(other) => text_of(other.get("message")),
        None => None,
    }
}

fn run_outcome_reason(data: &Value) -> Option<String> {
    if let Some(direct) =
        text_of(data.get("infrastructureReason")).or_else(|| text_of(data.get("reason")))
    {
        return Some(direct);
    }
    for r in data["results"].as_array().into_iter().flatten() {
        if r["commit"]["status"] == "failed" {
            if let Some(reason) = text_of(r["commit"].get("reason")) {
                return Some(if reason.starts_with("commit-failed:") {
                    reason
                } else {
                    format!("commit-failed:{reason}")
                });
            }
        }
        if r["seat"] == "verify" {
            if let Some(reason) = text_of(r.get("infrastructureReason")) {
                return Some(if reason.starts_with("verify-") {
                    reason
                } else {
                    format!("verify-{reason}")
                });
            }
        }
        // A seat that passed says nothing about why the run did not.
        if r["outcome"] == "pass" {
            continue;
        }
        let classification = &r["runResult"]["classification"];
        if let Some(reason) = text_of(classification["outcome"].get("reason"))
            .or_else(|| text_of(classification["failure"].get("code")))
            .or_else(|| text_of(r["refused"].get("reason")))
        {
            return Some(reason);
        }
    }
    if data["started"]["value"] == false {
        return text_of(data["started"].get("reason"));
    }
    None
}

fn run_outcome_message(data: &Value) -> Option<String> {
    if let Some(direct) = text_of(data.get("message"))
        .or_else(|| error_text(data.get("error")))
        .or_else(|| text_of(data.get("infrastructureDetail")))
    {
        return Some(direct);
    }
    for r in data["results"].as_array().into_iter().flatten() {
        let classification = &r["runResult"]["classification"];
        let claim = &r["runResult"]["agentClaim"];
        let found = error_text(r["commit"].get("error"))
            .or_else(|| text_of(r["commit"].get("stderr")))
            .or_else(|| error_text(r.get("error")))
            .or_else(|| text_of(r["refused"].get("detail")))
            .or_else(|| text_of(r["refused"].get("message")))
            .or_else(|| text_of(classification["failure"].get("message")))
            .or_else(|| text_of(classification["outcome"].get("detail")))
            .or_else(|| text_of(claim.get("blocker")))
            .or_else(|| error_text(claim.get("error")))
            .or_else(|| text_of(claim.get("summary")));
        if found.is_some() {
            return found;
        }
    }
    let findings = data["findings"].as_array().filter(|f| !f.is_empty())?;
    let first = &findings[0];
    let named = if first.is_string() {
        text_of(Some(first))
    } else {
        ["summary", "message", "detail", "title"]
            .iter()
            .find_map(|key| first.get(*key))
            .and_then(|v| text_of(Some(v)))
    };
    Some(named.unwrap_or_else(|| format!("{} finding(s)", findings.len())))
}

/// The code and message of a failed run that printed an outcome document (bare or under `data`); `None` for a
/// refusal line, which [`refusal_of`] reads.
fn run_outcome_failure(line: Option<&Value>) -> Option<(String, Option<String>)> {
    let line = line.filter(|l| l.is_object())?;
    if line["result"] == "error"
        || line.get("code").is_some_and(|c| !c.is_null() && c != "")
        || line["error"].get("code").is_some()
    {
        return None;
    }
    let data = if line["outcome"].is_string() {
        line
    } else if line["data"].is_object() && line["data"]["outcome"].is_string() {
        &line["data"]
    } else {
        return None;
    };
    let outcome = data["outcome"].as_str().filter(|o| !o.is_empty())?;
    let code = match run_outcome_reason(data) {
        Some(reason) => format!("{outcome}:{reason}"),
        None => outcome.to_string(),
    };
    Some((code, run_outcome_message(data)))
}

/// The unit run id anywhere in `value` (the last one found, at most six levels down).
pub fn unit_run_id_of(value: &Value) -> Option<String> {
    fn walk(value: &Value, depth: usize, found: &mut Option<String>) {
        if depth > 6 {
            return;
        }
        let Some(map) = value.as_object() else {
            if let Some(list) = value.as_array() {
                for v in list {
                    walk(v, depth + 1, found);
                }
            }
            return;
        };
        if let Some(id) = map
            .get("unitRunId")
            .and_then(Value::as_str)
            .filter(|id| valid_unit_run_id(id))
        {
            *found = Some(id.to_string());
        }
        for v in map.values() {
            walk(v, depth + 1, found);
        }
    }
    let mut found = None;
    walk(value, 0, &mut found);
    found
}

fn bounded(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// What one finished run of a ticket's argv makes of the ticket: `done` on exit 0, else `failed` with the host's
/// code and bounded message and stderr tail. A `run` keeps only its unit run id (from its line, else from the
/// progress it wrote); any other verb keeps its JSON answer, or `{truncated: true}` when it is too large.
#[allow(clippy::too_many_arguments)]
pub fn settle(
    ticket: &Value,
    runner: &Value,
    exit: Option<i32>,
    stdout: &str,
    stderr: &str,
    spawn_error: Option<&str>,
    progress: Option<&Value>,
    ended_at: &str,
) -> Value {
    let line = last_json_object(stdout);
    let ok = exit == Some(0);
    let mut done = ticket.clone();
    done["runner"] = runner.clone();
    done["state"] = json!(if ok { "done" } else { "failed" });
    done["exit"] = exit.map_or(Value::Null, Value::from);
    done["endedAt"] = json!(ended_at);
    let run = ticket["verb"] == RUN_VERB;
    if !ok {
        let (code, message) = match run_outcome_failure(line.as_ref()) {
            Some((code, message)) => {
                let (_, refused) = refusal_of(stderr, line.as_ref());
                let message = message
                    .or(refused)
                    .or_else(|| spawn_error.map(str::to_string))
                    .unwrap_or_else(|| code.clone());
                (code, Some(message))
            }
            None => {
                let (code, message) = refusal_of(stderr, line.as_ref());
                let code = code.unwrap_or_else(|| {
                    if run && exit == Some(RUN_ENDED_WITHOUT_OUTCOME_EXIT) && line.is_none() {
                        "run-ended-without-outcome".to_string()
                    } else {
                        format!(
                            "exit-{}",
                            exit.map_or("signal".to_string(), |e| e.to_string())
                        )
                    }
                });
                (code, message.or_else(|| spawn_error.map(str::to_string)))
            }
        };
        done["code"] = json!(code);
        if let Some(message) = message {
            done["message"] = json!(bounded(&message, FAILURE_MESSAGE_MAX_CHARS));
        }
        let lines: Vec<&str> = stderr.trim().lines().collect();
        let tail = lines[lines.len().saturating_sub(STDERR_TAIL_LINES)..].join("\n");
        let chars: Vec<char> = tail.chars().collect();
        let tail: String = chars[chars.len().saturating_sub(FAILURE_MESSAGE_MAX_CHARS)..]
            .iter()
            .collect();
        if !tail.is_empty() {
            done["stderrTail"] = json!(tail);
        }
    }
    if run {
        let from_progress = progress.and_then(unit_run_id_of);
        if let Some(id) = line.as_ref().and_then(unit_run_id_of).or(from_progress) {
            done["unitRunId"] = json!(id);
        }
    } else if let Some(line) = line {
        done["result"] = if line.to_string().chars().count() > RESULT_MAX_CHARS {
            json!({"truncated": true})
        } else {
            line
        };
    }
    done
}

/// The code a ticket closes with when its runner is gone.
pub const RUNNER_GONE: &str = "runner-gone";

/// A `running` ticket whose runner is proven dead, settled `failed` with code [`RUNNER_GONE`]; any other ticket is
/// returned as it is. Written by the caller through [`write`], as a settled ticket is.
pub fn close_runner_gone(ticket: &Value, ended_at: &str) -> Value {
    let mut closed = ticket.clone();
    if ticket["state"] == "running" {
        closed["state"] = json!("failed");
        closed["exit"] = Value::Null;
        closed["endedAt"] = json!(ended_at);
        closed["code"] = json!(RUNNER_GONE);
        closed["message"] = json!("the runner of this ticket is gone; it never settled the ticket");
    }
    closed
}

/// The line the runner mails the owning head once its ticket settled.
pub fn wake_line(done: &Value) -> String {
    let id = done["id"].as_str().unwrap_or_default();
    let code = match (done["state"].as_str(), done["code"].as_str()) {
        (Some("failed"), Some(code)) if !code.is_empty() => format!(": {code}"),
        _ => String::new(),
    };
    format!(
        "ticket {id} ({}) {}{code}; read it with fgos ticket wait {id}",
        done["verb"].as_str().unwrap_or_default(),
        done["state"].as_str().unwrap_or_default()
    )
}

/// A millisecond span as the lock messages print it: `2m15s`, `45s`.
pub fn duration_text(ms: i64) -> String {
    if ms < 0 {
        return "unknown".into();
    }
    let seconds = ms / 1000;
    if seconds >= 60 {
        format!("{}m{}s", seconds / 60, seconds % 60)
    } else {
        format!("{seconds}s")
    }
}

fn ms_of(value: &Value) -> Option<i64> {
    value
        .as_str()
        .and_then(fgos_host_runtime::civil_time::parse_rfc3339_millis)
}

fn read_progress(file: &Path) -> Option<Value> {
    read_file(file)
}

/// How many other `running` tickets of any head under the same `head-tickets` directory wait in `slot-wait` since
/// strictly earlier than this one.
fn slot_wait_ahead(own_progress_file: &Path, own: &Value) -> usize {
    let Some(own_since) = ms_of(&own["since"]) else {
        return 0;
    };
    let Some(tickets_root) = own_progress_file.parent().and_then(Path::parent) else {
        return 0;
    };
    let mut count = 0;
    for head in std::fs::read_dir(tickets_root)
        .into_iter()
        .flatten()
        .flatten()
    {
        if !head.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        for entry in std::fs::read_dir(head.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".progress") else {
                continue;
            };
            if !valid_request_id(id) || path == own_progress_file {
                continue;
            }
            if read_file(&head.path().join(format!("{id}.json")))
                .is_none_or(|t| t["state"] != "running")
            {
                continue;
            }
            let Some(other) = read_progress(&path) else {
                continue;
            };
            if other["phase"] == "slot-wait"
                && ms_of(&other["since"]).is_some_and(|s| s < own_since)
            {
                count += 1;
            }
        }
    }
    count
}

/// One line saying what `role` waits for: its oldest running ticket, the time it has run, its phase and, when the
/// run is queued, what it is queued behind. `None` with no running ticket.
pub fn waiting_line(project_root: &Path, role: &str, now_ms: i64) -> Option<String> {
    let dir = ticket_dir(project_root, role).ok()?;
    let mut running: Vec<(i64, Value)> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|entry| read_file(&entry.path()))
        .filter(|ticket| ticket["state"] == "running")
        .map(|ticket| (ms_of(&ticket["startedAt"]).unwrap_or(now_ms), ticket))
        .collect();
    running.sort_by_key(|(started, _)| *started);
    let (started, ticket) = running.first()?;
    let id = ticket["id"].as_str()?;
    let mut line = format!(
        "waiting on {} {} {}",
        ticket["verb"].as_str().unwrap_or("ticket"),
        id,
        duration_text(now_ms - started)
    );
    if let Some(progress) = read_progress(&dir.join(format!("{id}.progress"))) {
        for key in ["phase", "waitingOn"] {
            if let Some(text) = progress[key].as_str().filter(|t| !t.is_empty()) {
                line.push_str(&format!(", {}", text.replace(['\r', '\n'], " ")));
            }
        }
    }
    if running.len() > 1 {
        line.push_str(&format!(" (+{} more)", running.len() - 1));
    }
    Some(line)
}

fn status_line(ticket: &Value, progress: Option<&Value>, elapsed: &str) -> String {
    let state = ticket["state"].as_str().unwrap_or_default();
    let base = format!(
        "ticket {} {state} {elapsed}",
        ticket["id"].as_str().unwrap_or_default()
    );
    let Some(progress) = progress.filter(|_| state == "running") else {
        return base;
    };
    let Some(phase) = progress["phase"].as_str().filter(|p| !p.is_empty()) else {
        return base;
    };
    let mut detail = format!(
        ": {} {}",
        ticket["verb"].as_str().unwrap_or_default(),
        phase.replace(['\r', '\n'], " ")
    );
    if let Some(gate) = progress["gate"].as_str().filter(|g| !g.is_empty()) {
        detail.push_str(&format!(" {}", Value::from(gate)));
    }
    if let Some(attempt) = progress["attempt"].as_f64() {
        detail.push_str(&format!(
            " (attempt {})",
            Value::from(attempt)
                .as_i64()
                .map_or(attempt.to_string(), |a| a.to_string())
        ));
    }
    if phase == "slot-wait" {
        if let Some(ahead) = progress["ahead"].as_u64() {
            detail.push_str(&format!(", {ahead} ahead"));
        }
    }
    format!("{base}{detail}")
}

/// What `ticket` shows of a ticket as stored, its progress while it runs and the assignment of its unit run
/// (read through `assignment`).
pub fn view(
    ticket: &Value,
    ticket_dir: &Path,
    with_result: bool,
    now_ms: i64,
    assignment: &dyn Fn(&str) -> Value,
) -> Value {
    let state = ticket["state"].as_str().unwrap_or_default();
    let mut view = Map::new();
    for key in ["id", "verb", "state", "startedAt"] {
        view.insert(key.into(), ticket.get(key).cloned().unwrap_or(Value::Null));
    }
    for key in ["endedAt", "exit", "code", "message", "stderrTail", "argv"] {
        match ticket.get(key) {
            // An exit is shown even when a signal left it null; every other field only when it says something.
            Some(Value::Null) if key == "exit" => {
                view.insert(key.into(), Value::Null);
            }
            Some(Value::Null) | None => {}
            Some(Value::String(s)) if s.is_empty() => {}
            Some(value) => {
                view.insert(key.into(), value.clone());
            }
        }
    }
    let mut progress = None;
    if state == "running" {
        let id = ticket["id"].as_str().unwrap_or_default();
        let file = ticket_dir.join(format!("{id}.progress"));
        if let Some(mut raw) = read_progress(&file) {
            if raw["phase"] == "slot-wait" {
                raw["ahead"] = json!(slot_wait_ahead(&file, &raw));
            }
            view.insert("progress".into(), raw.clone());
            progress = Some(raw);
        }
    }
    let unit_run_id = ticket["unitRunId"]
        .as_str()
        .map(str::to_string)
        .or_else(|| {
            (state == "running" && ticket["verb"] == RUN_VERB)
                .then(|| {
                    progress.as_ref()?["unitRunId"]
                        .as_str()
                        .filter(|id| valid_unit_run_id(id))
                        .map(str::to_string)
                })
                .flatten()
        });
    if let Some(id) = unit_run_id {
        view.insert("assignment".into(), assignment(&id));
        view.insert("unitRunId".into(), json!(id));
    }
    if with_result {
        if let Some(result) = ticket.get("result") {
            view.insert("result".into(), result.clone());
        }
    }
    let elapsed = match ms_of(&ticket["startedAt"]) {
        Some(start) => {
            let end = match ticket.get("endedAt").filter(|e| !e.is_null()) {
                Some(end) => ms_of(end),
                None => Some(now_ms),
            };
            end.map_or("unknown".into(), |end| duration_text((end - start).max(0)))
        }
        None => "unknown".into(),
    };
    view.insert(
        "status".into(),
        json!(status_line(ticket, progress.as_ref(), &elapsed)),
    );
    view.insert("elapsed".into(), json!(elapsed));
    if let Some(target) = target_of(ticket) {
        view.insert("target".into(), json!(target));
    }
    // A verb that did not end well names its log, so the reader opens it instead of looking for it.
    let log = ticket_dir.join(format!("{}.log", ticket["id"].as_str().unwrap_or_default()));
    if exit_of(&Value::Object(view.clone())) == EXIT_FAILED && log.is_file() {
        view.insert("log".into(), json!(log));
    }
    Value::Object(view)
}

/// What the ticket's verb works on: the branch it lands, or the name of the worktree it runs in.
fn target_of(ticket: &Value) -> Option<String> {
    let argv: Vec<&str> = ticket["argv"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let flag = |name: &str| {
        argv.iter()
            .position(|w| *w == name)
            .and_then(|at| argv.get(at + 1))
            .copied()
    };
    if let Some(branch) = flag("--branch") {
        return Some(branch.to_string());
    }
    let worktree = flag("--worktree").or_else(|| ticket["cwd"].as_str())?;
    Path::new(worktree)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

/// The exits of `fgos ticket wait`: the verb ended well, it failed or a check is red, or it is still running.
pub const EXIT_SETTLED: i32 = 0;
pub const EXIT_FAILED: i32 = 1;
pub const EXIT_RUNNING: i32 = 2;

/// The outcome a ticket's view says.
pub fn exit_of(view: &Value) -> i32 {
    match view["state"].as_str() {
        Some("running") => EXIT_RUNNING,
        Some("done")
            if view.get("exit").is_none_or(|e| e.as_i64() == Some(0))
                && view["result"]["passed"] != false
                && view["result"]["green"] != false =>
        {
            EXIT_SETTLED
        }
        _ => EXIT_FAILED,
    }
}

/// The most of a failure message one line carries.
const LINE_MESSAGE_CHARS: usize = 300;

/// One ticket in one line: what, on what, how it stands and, when it did not end well, why and where to read.
pub fn line(view: &Value) -> String {
    let text = |key: &str| view[key].as_str().unwrap_or_default();
    let mut line = format!("{} {}", text("id"), text("verb"));
    if !text("target").is_empty() {
        line.push_str(&format!(" · {}", text("target")));
    }
    let elapsed = text("elapsed");
    match exit_of(view) {
        EXIT_RUNNING => {
            line.push_str(&format!(" · running {elapsed}"));
            for key in ["phase", "waitingOn"] {
                if let Some(now) = view["progress"][key].as_str().filter(|t| !t.is_empty()) {
                    line.push_str(&format!(" · {now}"));
                }
            }
            if let Some(ahead) = view["progress"]["ahead"].as_u64() {
                line.push_str(&format!(" · {ahead} ahead"));
            }
        }
        EXIT_SETTLED => line.push_str(&format!(" · done after {elapsed}")),
        _ => {
            let how = if view["state"] == "done" {
                "RED"
            } else {
                "FAILED"
            };
            line.push_str(&format!(" · {how} after {elapsed}"));
            if let Some(exit) = view["exit"].as_i64() {
                line.push_str(&format!(" · exit {exit}"));
            }
            let red: Vec<&str> = view["result"]["checks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["exit"].as_i64() != Some(0))
                .filter_map(|c| c["name"].as_str())
                .collect();
            if !red.is_empty() {
                line.push_str(&format!(" · red: {}", red.join(", ")));
            }
            let why: String = [text("code"), text("message")]
                .iter()
                .filter(|t| !t.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(": ")
                .chars()
                .take(LINE_MESSAGE_CHARS)
                .collect();
            if !why.is_empty() {
                line.push_str(&format!(" · {}", why.replace(['\r', '\n'], " ")));
            }
            if !text("log").is_empty() {
                line.push_str(&format!(" · log {}", text("log")));
            }
        }
    }
    if !text("unitRunId").is_empty() {
        line.push_str(&format!(" · {}", text("unitRunId")));
    }
    line
}

/// What `fgos ticket` prints for a read, and its exit: one line per ticket; a list always exits 0.
pub fn answer_of(data: &Value) -> (String, i32) {
    match data["tickets"].as_array() {
        Some(tickets) if tickets.is_empty() => ("no tickets\n".into(), EXIT_SETTLED),
        Some(tickets) => (
            tickets.iter().map(|t| line(t) + "\n").collect(),
            EXIT_SETTLED,
        ),
        None => (line(data) + "\n", exit_of(data)),
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// `ticket` over the tickets in `dir`: without an id the newest [`LIST_MAX`] as `{tickets}`; with one, its
/// view, read again every [`RESULT_POLL`] while it runs until `wait_s` (at most `max_wait_s`) has passed, with a
/// status line to `on_status` every ten seconds of waiting.
pub fn read(
    dir: &Path,
    id: Option<&str>,
    wait_s: f64,
    max_wait_s: f64,
    assignment: &dyn Fn(&str) -> Value,
    on_status: &dyn Fn(&str),
) -> Result<Value, Refusal> {
    let Some(id) = id else {
        let mut tickets: Vec<Value> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|e| read_file(&e.path()))
            .collect();
        let started = |t: &Value| match &t["startedAt"] {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        tickets.sort_by_key(|t| std::cmp::Reverse(started(t)));
        tickets.truncate(LIST_MAX);
        // Every running ticket, and only the newest few settled ones.
        let mut settled = 0;
        tickets.retain(|t| {
            t["state"] == "running" || {
                settled += 1;
                settled <= LIST_SETTLED
            }
        });
        let now = now_ms();
        let tickets: Vec<Value> = tickets
            .iter()
            .map(|t| view(t, dir, false, now, assignment))
            .collect();
        return Ok(json!({ "tickets": tickets }));
    };
    let unknown = || {
        refusal(
            "ticket-unknown",
            format!("this role has no ticket {}", Value::from(id)),
        )
    };
    if !valid_request_id(id) {
        return Err(unknown());
    }
    let file = dir.join(format!("{id}.json"));
    let start = now_ms();
    let until = start + (wait_s.min(max_wait_s) * 1000.0) as i64;
    let mut next_status = start + RESULT_STATUS_INTERVAL_MS;
    loop {
        let ticket = read_file(&file).ok_or_else(unknown)?;
        let at = now_ms();
        let shown = view(&ticket, dir, true, at, assignment);
        if shown["state"] != "running" || at >= until {
            return Ok(shown);
        }
        if at >= next_status {
            on_status(shown["status"].as_str().unwrap_or_default());
            while next_status <= at {
                next_status += RESULT_STATUS_INTERVAL_MS;
            }
        }
        std::thread::sleep(RESULT_POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_ticket_whose_runner_is_gone_closes_failed_and_a_settled_one_stays() {
        let running = json!({"id": "r1", "verb": "run", "state": "running", "runner": {"pid": 1}});
        let closed = close_runner_gone(&running, "2026-12-20T00:00:00Z");
        assert_eq!(closed["state"], "failed");
        assert_eq!(closed["code"], RUNNER_GONE);
        assert_eq!(closed["endedAt"], "2026-12-20T00:00:00Z");
        assert_eq!(closed["id"], "r1");
        let done = json!({"id": "r2", "state": "done"});
        assert_eq!(close_runner_gone(&done, "x"), done);
    }

    #[test]
    fn a_ticket_id_is_a_bounded_plain_name_and_a_head_role_names_its_folder() {
        assert!(valid_request_id("r1") && valid_request_id("a.b_c-1"));
        assert!(!valid_request_id("") && !valid_request_id(".x") && !valid_request_id("a/b"));
        assert!(!valid_request_id(&"x".repeat(65)));
        let root = Path::new("/p");
        assert_eq!(
            ticket_dir(root, "head:lead-x").unwrap(),
            Path::new("/p/.fgos/runtime/head-tickets/lead-x")
        );
        assert_eq!(ticket_dir(root, "lead-x").unwrap_err().code, "bad-role");
        assert_eq!(ticket_dir(root, "head:../x").unwrap_err().code, "bad-role");
    }

    #[test]
    fn a_host_refusal_is_read_from_its_json_line_or_from_its_stderr_forms() {
        let line = json!({"error": {"code": "lock-busy", "message": "held"}});
        assert_eq!(
            refusal_of("", Some(&line)),
            (Some("lock-busy".into()), Some("held".into()))
        );
        assert_eq!(
            refusal_of(
                "fgos: the plan is gone [plan-not-found]\nfgos: invocation fault recorded x",
                None
            ),
            (
                Some("plan-not-found".into()),
                Some("the plan is gone".into())
            )
        );
        assert_eq!(
            refusal_of("fgos: no-head-role: nothing here", None),
            (Some("no-head-role".into()), Some("nothing here".into()))
        );
        assert_eq!(
            refusal_of("fgos: Run Failed With Words", None),
            (None, Some("Run Failed With Words".into()))
        );
        assert_eq!(
            refusal_of(
                "fgos: commit refused:\nERROR plan.md: overlap [commit-rejected]\nfgos: invocation fault recorded x",
                None
            ),
            (
                Some("commit-rejected".into()),
                Some("commit refused:\nERROR plan.md: overlap".into())
            )
        );
    }

    // Ported from main's head-request.test.mjs (7a5bada41b): the wake line a settled ticket mails its head. No other
    // test pins its wording; the refused-wake path is owned by apps/fgos/tests/head_relay.rs.
    #[test]
    fn the_wake_line_names_the_ticket_verb_and_state_and_a_failure_adds_its_code() {
        let done = json!({"id": "r1", "verb": "run", "state": "done"});
        assert_eq!(
            wake_line(&done),
            "ticket r1 (run) done; read it with fgos ticket wait r1"
        );
        let failed =
            json!({"id": "r2", "verb": "run", "state": "failed", "code": "writes-need-worktree"});
        assert_eq!(
            wake_line(&failed),
            "ticket r2 (run) failed: writes-need-worktree; read it with fgos ticket wait r2"
        );
        let bare = json!({"id": "r3", "verb": "land", "state": "failed"});
        assert_eq!(
            wake_line(&bare),
            "ticket r3 (land) failed; read it with fgos ticket wait r3"
        );
    }

    #[test]
    fn a_failed_run_names_its_outcome_and_reason_and_a_land_keeps_its_answer() {
        let ticket = json!({"id": "t1", "verb": "run", "state": "running", "argv": ["run", "x"]});
        let out = json!({"data": {"outcome": "failed", "results": [{"commit": {"status": "failed", "reason": "dirty", "error": "tree dirty"}}], "unitRunId": "u-1"}});
        let done = settle(
            &ticket,
            &json!({}),
            Some(1),
            &out.to_string(),
            "",
            None,
            None,
            "now",
        );
        assert_eq!(done["code"], "failed:commit-failed:dirty");
        assert_eq!(done["message"], "tree dirty");
        assert_eq!(done["unitRunId"], "u-1");
        assert!(done.get("result").is_none());
        // The reason is the first seat that did not pass, never a passing one's `completed-pass`.
        let seat = |outcome: &str, reason: &str| json!({"outcome": outcome, "runResult": {"classification": {"outcome": {"reason": reason}}}});
        let seats = json!({"data": {"outcome": "execution-failure", "results": [
            seat("pass", "completed-pass"), seat("execution-failure", "infra-no-report")]}});
        let failed = settle(
            &ticket,
            &json!({}),
            Some(1),
            &seats.to_string(),
            "",
            None,
            None,
            "now",
        );
        assert_eq!(failed["code"], "execution-failure:infra-no-report");
        let silent = settle(
            &ticket,
            &json!({}),
            Some(11),
            "",
            "",
            None,
            Some(&json!({"unitRunId": "u-2"})),
            "now",
        );
        assert_eq!(silent["code"], "run-ended-without-outcome");
        assert_eq!(silent["unitRunId"], "u-2");
        let land = json!({"id": "t2", "verb": "land", "state": "running"});
        let ok = settle(
            &land,
            &json!({}),
            Some(0),
            "{\n  \"landed\": true\n}\n",
            "",
            None,
            None,
            "now",
        );
        assert_eq!(
            (ok["state"].as_str(), ok["result"]["landed"].as_bool()),
            (Some("done"), Some(true))
        );
        let long = "x\n".repeat(40) + &"y".repeat(3000);
        let long_message = json!({"message": "m".repeat(5000)}).to_string();
        let failed = settle(
            &land,
            &json!({}),
            Some(3),
            &long_message,
            &long,
            None,
            None,
            "now",
        );
        assert_eq!(failed["code"], "exit-3");
        assert!(
            failed["stderrTail"].as_str().unwrap().chars().count() <= FAILURE_MESSAGE_MAX_CHARS
        );
        assert_eq!(
            failed["message"].as_str().unwrap().chars().count(),
            FAILURE_MESSAGE_MAX_CHARS
        );
    }

    #[test]
    fn a_running_ticket_shows_its_progress_and_the_slot_queue_ahead_of_it() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ticket-view-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mine = root.join("lead-a");
        let other = root.join("lead-b");
        std::fs::create_dir_all(&mine).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let running = |id: &str| json!({"id": id, "verb": "land", "state": "running", "startedAt": "2026-12-14T10:00:00.000Z"});
        write(&mine.join("t1.json"), &running("t1"), false).unwrap();
        write(&other.join("t0.json"), &running("t0"), false).unwrap();
        write(
            &mine.join("t1.progress"),
            &json!({"phase": "slot-wait", "since": "2026-12-14T10:00:05.000Z"}),
            false,
        )
        .unwrap();
        write(
            &other.join("t0.progress"),
            &json!({"phase": "slot-wait", "since": "2026-12-14T10:00:01.000Z"}),
            false,
        )
        .unwrap();
        let at = fgos_host_runtime::civil_time::parse_rfc3339_millis("2026-12-14T10:02:15.000Z")
            .unwrap();
        let shown = view(&running("t1"), &mine, true, at, &|_| Value::Null);
        assert_eq!(shown["progress"]["ahead"], 1);
        assert_eq!(
            shown["status"],
            "ticket t1 running 2m15s: land slot-wait, 1 ahead"
        );
        // Ported from main's head-request.test.mjs (367dc676cf): a gate names itself and its attempt, an unreadable
        // sidecar shows no progress, and a run reads its unit run id from progress before the host printed one.
        write(
            &mine.join("t1.progress"),
            &json!({"phase": "gate", "gate": "cargo test", "attempt": 2}),
            false,
        )
        .unwrap();
        let shown = view(&running("t1"), &mine, true, at, &|_| Value::Null);
        assert_eq!(shown["progress"]["attempt"], 2);
        assert!(shown["progress"].get("ahead").is_none(), "{shown}");
        assert_eq!(
            shown["status"],
            "ticket t1 running 2m15s: land gate \"cargo test\" (attempt 2)"
        );
        std::fs::write(mine.join("t1.progress"), "{not json").unwrap();
        let shown = view(&running("t1"), &mine, true, at, &|_| Value::Null);
        assert!(shown.get("progress").is_none(), "{shown}");
        assert_eq!(shown["status"], "ticket t1 running 2m15s");
        let run = json!({"id": "r1", "verb": "run", "state": "running", "startedAt": "2026-12-14T10:00:00.000Z"});
        write(&mine.join("r1.json"), &run, false).unwrap();
        write(
            &mine.join("r1.progress"),
            &json!({"unitRunId": "unit-run-live-9"}),
            false,
        )
        .unwrap();
        let shown = view(&run, &mine, true, at, &|id| json!({ "asked": id }));
        assert_eq!(shown["unitRunId"], "unit-run-live-9");
        assert_eq!(shown["assignment"]["asked"], "unit-run-live-9");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_ticket_reads_as_one_line_and_an_exit_that_says_the_outcome() {
        let running = json!({"id": "c-1", "verb": "coding verify", "state": "running", "target": "261226-x",
            "elapsed": "28m", "progress": {"phase": "tests", "waitingOn": "full-suite (pid 7591)"}});
        assert_eq!(
            answer_of(&running),
            (
                "c-1 coding verify · 261226-x · running 28m · tests · full-suite (pid 7591)\n"
                    .into(),
                EXIT_RUNNING
            )
        );
        // A run that ended but proved nothing green is red, whatever its state says.
        let red = json!({"id": "c-2", "verb": "coding verify", "state": "done", "elapsed": "57m", "exit": 0,
            "result": {"passed": false, "checks": [{"name": "fmt", "exit": 0}, {"name": "tests", "exit": 101}]},
            "log": "/t/c-2.log"});
        assert_eq!(
            answer_of(&red),
            (
                "c-2 coding verify · RED after 57m · exit 0 · red: tests · log /t/c-2.log\n".into(),
                EXIT_FAILED
            )
        );
        let failed = json!({"id": "c-3", "verb": "land", "state": "failed", "elapsed": "2m",
            "code": "land-conflict", "message": "a\nb"});
        assert_eq!(
            answer_of(&failed),
            (
                "c-3 land · FAILED after 2m · land-conflict: a b\n".into(),
                EXIT_FAILED
            )
        );
        let (listed, exit) = answer_of(&json!({"tickets": [running, failed]}));
        assert_eq!((listed.lines().count(), exit), (2, EXIT_SETTLED));
    }
}

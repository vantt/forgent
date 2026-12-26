//! `fgos hook questions [--cli <claude|codex>] --event <user-prompt-submit|stop|post-tool-use>`: the receipt hook,
//! served natively before the composition root (the route table's `native_subcommands` of `hook`).
//!
//! It tells a session that the owner answered its question. On its receipt events it writes no project state
//! except one best-effort, deduplicated friction row (through the friction door, at most one per cause per 10
//! minutes) when its Event Store read is slower than 1 s or misses the deadline: it reads the questions crate's stream fold and,
//! on a stop, the session's transcript. Outside a repository or when the stream cannot be read it can read the bounded per-machine view
//! `.fgos/cache/questions.json`. A question belongs to
//! this session when the asker is this session or holds one of the `head:` roles of this session, which covers a
//! rotated successor. The hook prints nothing when the caller, the view or the event does not resolve, and ends with
//! status 0 on every path.
//!
//! - `user-prompt-submit` (Claude Code): one context line per answered question that has no ack.
//! - `stop` (Claude Code and Codex): when `stop_hook_active` is false, one `{"decision":"block","reason":…}` object
//!   listing only the questions whose notice is not yet in the transcript; otherwise nothing, so a reply is not
//!   followed by a forced turn after the notice has been given once. The payload and the output shape come from the
//!   mailbox's adapter of the CLI. A Codex hook process carries no session variable, so the caller is the thread
//!   the payload names (`CODEX_THREAD_ID`), the key a Codex tool process holds.
//! - `post-tool-use` (Claude Code, matcher `AskUserQuestion`): the one event that writes. Each answer of the tool's
//!   result whose question text carries a `[q-<id>]` marker becomes the answer of that question through the
//!   questions door's tool-result route (`answer_from_tool_result`, `via` `hook:claude`), which takes only an open
//!   question the payload's own session asked and only one of its options. The payload names its session by the
//!   CLI's bare id; this process's caller is `<machine>/<id>`, and either form matches. One context line per marked
//!   answer: recorded, or `NOT recorded (<code>)` with what to do (a subagent's event, another session's payload, a
//!   refusal, a store this process cannot write, or no confirmation within `RECORD_DEADLINE`). A result with no
//!   marker or another tool writes and prints nothing. A confined head cannot write the store, so its hook forwards
//!   each answer to the host over the head's request socket (`questions click`, `wiring::head_questions`).
use super::portfolio::question_ports::{IdentityCaller, PayloadKeyCaller};
use fgos_mailbox::hook::{Adapter, HookEvent};
use fgos_observe::friction::{record_unless_recent, FrictionInput};
use fgos_observe::record::types::SubjectRef;
use fgos_questions::caller::{Caller, CallerSource};
use fgos_questions::store::LogOpener;
use fgos_questions::usecase::{ClickRoute, Questions, VIEW_FILE};
use fgos_run_supervisor::head_client::{request_head_waiting, RotationWait};
use fgos_run_supervisor::head_request_names::{CLICK_VERB, MAX_ID_LEN};
use serde_json::Value;
use std::ffi::OsString;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const MAX_STDIN: u64 = 4 * 1024 * 1024;
const MAX_VIEW: u64 = 4 * 1024 * 1024;
/// The newest part of a transcript that is searched: a notice shown in this turn is at its end.
const TRANSCRIPT_TAIL: u64 = 8 * 1024 * 1024;

/// Runs one hook call and ends the process with status 0.
pub fn main(args: &[OsString]) -> ! {
    let _ = std::panic::catch_unwind(|| run(args));
    std::process::exit(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    UserPromptSubmit,
    Stop,
    PostToolUse,
}

/// `[--cli <claude|codex>] --event <user-prompt-submit|stop|post-tool-use>`, each once, nothing else. Claude Code
/// is the default CLI; Codex has only the stop event.
fn parse(args: &[OsString]) -> Option<(Adapter, Event)> {
    let mut cli = None;
    let mut event = None;
    let mut rest = args.iter().map(|a| a.to_str());
    while let Some(flag) = rest.next() {
        let value = rest.next().flatten();
        match flag? {
            "--cli" if cli.is_none() => {
                cli = Some(match value? {
                    "claude" => Adapter::Claude,
                    "codex" => Adapter::Codex,
                    _ => return None,
                })
            }
            "--event" if event.is_none() => {
                event = Some(match value? {
                    "user-prompt-submit" => Event::UserPromptSubmit,
                    "stop" => Event::Stop,
                    "post-tool-use" => Event::PostToolUse,
                    _ => return None,
                })
            }
            _ => return None,
        }
    }
    let (cli, event) = (cli.unwrap_or(Adapter::Claude), event?);
    (cli == Adapter::Claude || event == Event::Stop).then_some((cli, event))
}

/// One answered question the session has not acked: its id, and the line that tells the session about it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Notice {
    id: String,
    line: String,
}

fn text<'a>(value: &'a Value, path: &[&str]) -> Option<&'a str> {
    path.iter()
        .try_fold(value, |at, key| at.get(key))
        .and_then(Value::as_str)
}

/// The option, else the text, of the answer that counts.
fn answer_text(question: &Value) -> Option<&str> {
    let answer = question.get("answer")?;
    ["option", "text"]
        .iter()
        .find_map(|key| text(answer, &[key]).filter(|t| !t.is_empty()))
}

/// The default text applied when a question timed out without an owner answer.
fn defaulted_text(question: &Value) -> Option<&str> {
    text(question, &["defaulted", "default"])
        .filter(|t| !t.is_empty())
        .or_else(|| text(question, &["asked", "parts", "default"]).filter(|t| !t.is_empty()))
}

/// Whether the asker is this session or holds one of its `head:` roles.
fn is_ours(question: &Value, session_id: &str, head_roles: &[String]) -> bool {
    let Some(asker) = question.get("asked").and_then(|a| a.get("asker")) else {
        return false;
    };
    if text(asker, &["sessionId"]) == Some(session_id) {
        return true;
    }
    asker
        .get("roles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|role| role.starts_with("head:") && head_roles.iter().any(|mine| mine == role))
}

/// Whether the view holds any answered or defaulted question: with none, no caller has to be resolved.
fn has_answered(view: &Value) -> bool {
    view.get("questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|q| matches!(text(q, &["state"]), Some("answered" | "defaulted")))
}

/// The answered or defaulted, unacked questions of this session in the view, in the order the view lists them.
fn notices(view: &Value, session_id: &str, head_roles: &[String]) -> Vec<Notice> {
    view.get("questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|q| {
            matches!(text(q, &["state"]), Some("answered" | "defaulted"))
                && is_ours(q, session_id, head_roles)
        })
        .filter_map(|q| {
            let state = text(q, &["state"])?;
            let id = text(q, &["asked", "id"])?;
            let reference = text(q, &["asked", "ref", "value"])?;
            let handle = text(q, &["asked", "asker", "handle"])?;
            let line = if state == "defaulted" {
                let default = defaulted_text(q)?;
                format!(
                    "default applied for {id} ({reference}, asked by {handle}): {default}; apply it at {reference}, then: fgos questions ack {id}"
                )
            } else {
                let answer = answer_text(q)?;
                format!(
                    "owner answered {id} ({reference}, asked by {handle}): {answer}; write it back to {reference}, then: fgos questions ack {id}"
                )
            };
            Some(Notice {
                id: id.to_string(),
                line,
            })
        })
        .collect()
}

/// The ack command a notice carries; the transcript holds it once the notice was shown.
fn ack_marker(id: &str) -> String {
    format!("fgos questions ack {id}")
}

/// The stop's block reason: the notices not yet in the transcript, or nothing.
fn stop_reason(notices: &[Notice], transcript: &[u8], first_stop: bool) -> Option<String> {
    if !first_stop {
        return None;
    }
    let lines: Vec<&str> = notices
        .iter()
        .filter(|n| !contains(transcript, ack_marker(&n.id).as_bytes()))
        .map(|n| n.line.as_str())
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// The first `limit` bytes of the file.
fn read_head(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(limit)
        .read_to_end(&mut out)
        .ok()?;
    Some(out)
}

/// The last `limit` bytes of the file (all of it when smaller).
fn read_tail(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(limit))).ok()?;
    let mut out = Vec::new();
    file.read_to_end(&mut out).ok()?;
    Some(out)
}

/// Claude Code's project directory when it names a directory, else the cwd.
fn project_root<'a>(claude_project_dir: Option<&'a std::ffi::OsStr>, cwd: &'a Path) -> &'a Path {
    claude_project_dir
        .filter(|d| !d.is_empty())
        .map(Path::new)
        .filter(|d| d.is_dir())
        .unwrap_or(cwd)
}

/// `<project>/.fgos/cache/<view>` of [`project_root`].
fn view_path(claude_project_dir: Option<&std::ffi::OsStr>, cwd: &Path) -> PathBuf {
    project_root(claude_project_dir, cwd)
        .join(".fgos")
        .join("cache")
        .join(VIEW_FILE)
}

/// The whole stream read (repository check, store open, fold) is given this long; past it the cached view serves.
const STREAM_DEADLINE: Duration = Duration::from_secs(2);
/// The most the friction record may wait on its own thread.
const FRICTION_WAIT: Duration = Duration::from_millis(500);
/// The hook's overall budget: the stream deadline plus the friction wait.
const HOOK_BUDGET: Duration = Duration::from_millis(2_500);
/// A stream read slower than this leaves one friction row.
const SLOW_READ: Duration = Duration::from_secs(1);
/// The same cause from this hook leaves one friction inside this window.
const FRICTION_WINDOW: Duration = Duration::from_secs(10 * 60);

/// What the stream read did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// The read finished; the flag says it certified and saved a new checkpoint.
    Read { checkpoint_written: bool },
    /// The read gave no stream (not a repository, a store fault, or a worker that died).
    NoStream,
    /// The read did not finish within the deadline.
    TimedOut,
}

/// A stream reader: the project directory in, the view and whether a checkpoint was written out.
type Reader = fn(&Path) -> Option<(Value, bool)>;

/// The production reader: the authoritative fold of the stream.
fn read_stream(project: &Path) -> Option<(Value, bool)> {
    // Disk-only discovery avoids initializing machine Git state outside a repository.
    fgos_git::GitDriver::topology_at(project).ok()??;
    let (folded, written) = super::questions::receipt_fold(project)?;
    Some((
        serde_json::json!({ "v": 1, "questions": folded.questions().collect::<Vec<_>>() }),
        written,
    ))
}

/// Read the authoritative fold whenever a repository is available, on a worker thread under `deadline`. No cache
/// watermark describes the stream's causal contents, so even a newer local view cannot certify it contains a
/// remote answer. Outside a repository, on a stream-read failure, a dead worker or past the deadline, retain the
/// bounded, possibly stale view fallback. A worker past the deadline is not joined: the process ends first, and
/// its checkpoint write is atomic.
fn receipt_view(path: &Path, deadline: Duration, reader: Reader) -> (Option<Value>, Outcome) {
    let project = path
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    let (view, outcome) = match project {
        None => (None, Outcome::NoStream),
        Some(project) => {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(reader(&project));
            });
            match rx.recv_timeout(deadline) {
                Ok(Some((view, checkpoint_written))) => {
                    (Some(view), Outcome::Read { checkpoint_written })
                }
                Ok(None) | Err(mpsc::RecvTimeoutError::Disconnected) => (None, Outcome::NoStream),
                Err(mpsc::RecvTimeoutError::Timeout) => (None, Outcome::TimedOut),
            }
        }
    };
    let view = view.or_else(|| {
        read_head(path, MAX_VIEW).and_then(|bytes| serde_json::from_slice(&bytes).ok())
    });
    (view, outcome)
}

/// The friction row, if any, for a stream read of this outcome and time: none for a read that was fast and did
/// not time out.
fn friction_for(
    outcome: Outcome,
    elapsed: Duration,
    session: Option<&str>,
) -> Option<FrictionInput> {
    let (class, cause) = match outcome {
        Outcome::TimedOut => ("questions-hook-timed-out", "the stream read timed out"),
        _ if elapsed <= SLOW_READ => return None,
        Outcome::Read {
            checkpoint_written: true,
        } => (
            "questions-hook-checkpoint-written",
            "the stream read was slow and wrote a new checkpoint",
        ),
        _ => ("questions-hook-slow-read", "the stream read was slow"),
    };
    let subject = match session {
        Some(id) => SubjectRef {
            kind: "session".to_owned(),
            id: id.to_owned(),
        },
        None => SubjectRef {
            kind: "run".to_owned(),
            id: "questions-hook".to_owned(),
        },
    };
    Some(FrictionInput {
        subject,
        kind: Some("instability".to_owned()),
        refs: Vec::new(),
        layer: "state".to_owned(),
        error_class: class.to_owned(),
        disposition: "advisory".to_owned(),
        detail: format!("{cause}: {} ms", elapsed.as_millis()),
        producer: "questions-hook".to_owned(),
        attempts: None,
        doc_type: None,
    })
}

/// Records the friction on its own thread (the friction door scans its whole store), waiting at most
/// `FRICTION_WAIT` and never past the hook's budget; a record that does not finish is dropped. Fail-safe.
fn record_friction(project: &Path, input: FrictionInput, started: Instant) {
    let wait = FRICTION_WAIT.min(HOOK_BUDGET.saturating_sub(started.elapsed()));
    let root = project.to_path_buf();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(record_unless_recent(&root, input, FRICTION_WINDOW));
    });
    let _ = rx.recv_timeout(wait);
}

/// The caller of this hook call: for Codex the thread its payload names, else this process as Identity knows it.
fn caller_of(adapter: Adapter, session: Option<String>) -> Option<Caller> {
    let state_root = fgos_holder_lock::state_root().0;
    let pid = std::process::id();
    match adapter {
        Adapter::Codex => PayloadKeyCaller {
            state_root,
            pid,
            source: fgos_identity::resolve::CODEX_THREAD_VAR,
            value: session?,
        }
        .caller(),
        _ => IdentityCaller {
            state_root,
            pid,
            pane: None,
        }
        .caller(),
    }
    .ok()
}

/// The tool whose result answers a question.
const ASK_TOOL: &str = "AskUserQuestion";
/// How long recording may take before the hook says it is not confirmed: under the hook table's 10 s timeout, past
/// which the CLI kills the hook and the agent is told nothing.
const RECORD_DEADLINE: Duration = Duration::from_secs(8);

/// The question id a `[q-<id>]` marker in `text` names: `q-` and lower-case letters, digits or `-`.
fn marker(text: &str) -> Option<&str> {
    let start = text.find("[q-")? + 1;
    let rest = &text[start..];
    let end = rest.find(']')?;
    let id = &rest[..end];
    (id.len() > 2
        && id[2..]
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then_some(id)
}

/// The `(question id, selected text)` pairs of an `AskUserQuestion` result: `tool_response.answers` maps each
/// question's text to the label the owner picked (or the text typed; another value is kept as its JSON text, which
/// no option matches). Other tools and other shapes give none.
fn marked_answers(doc: &Value) -> Vec<(String, String)> {
    if text(doc, &["tool_name"]) != Some(ASK_TOOL) {
        return Vec::new();
    }
    doc.get("tool_response")
        .and_then(|r| r.get("answers"))
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(question, selected)| {
            let selected = selected
                .as_str()
                .map_or_else(|| selected.to_string(), str::to_owned);
            Some((marker(question)?.to_owned(), selected))
        })
        .collect()
}

/// The context line of a marked answer that was not recorded: the id, the refusal code, why, and what to do.
fn not_recorded(id: &str, code: &str, detail: &str) -> String {
    let again =
        format!("ask the owner again with AskUserQuestion, keeping [{id}] in the question text");
    let next = match code {
        "question-not-open" => {
            format!("`fgos questions show {id}` has its outcome; do not ask the owner again.")
        }
        "question-unclear" => format!("Then {again} and the option labels copied exactly."),
        "not-asker" | "session-mismatch" | "subagent-event" => "A click counts only in the session that asked: ask your own question with `fgos questions ask`, then ask the owner with AskUserQuestion carrying its [q-id]. Do not hand the owner a command to type.".to_owned(),
        _ => format!(
            "Then {again}. If it is still not recorded, report this code to the secretary; do not hand the owner a command to type."
        ),
    };
    format!("{id} NOT recorded ({code}): {detail}. {next}")
}

/// Whether the payload's session is the caller: the caller's `<machine>/<id>`, or its bare id (the form a CLI
/// payload carries). A confined or unconfined head is the CLI session Identity bound it to.
fn is_caller_session(payload: &str, caller: &str) -> bool {
    payload == caller || caller.split_once('/').is_some_and(|(_, id)| payload == id)
}

/// `post-tool-use`: records the marked answers of this session's own `AskUserQuestion` result and returns one
/// line per marked answer, recorded or not. A result with no marked answer gives none.
fn answer_tool_result(adapter: Adapter, input: &[u8], project: &Path) -> Vec<String> {
    let Ok(doc) = serde_json::from_slice::<Value>(input) else {
        return Vec::new();
    };
    let answers = marked_answers(&doc);
    if answers.is_empty() {
        return Vec::new();
    }
    let ids: Vec<String> = answers.iter().map(|(id, _)| id.clone()).collect();
    let (input, project) = (input.to_vec(), project.to_path_buf());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(record_answers(adapter, &input, &project, answers));
    });
    rx.recv_timeout(RECORD_DEADLINE).unwrap_or_else(|_| {
        ids.iter()
            .map(|id| {
                not_recorded(
                    id,
                    "record-unconfirmed",
                    "the record did not finish in time",
                )
            })
            .collect()
    })
}

fn record_answers(
    adapter: Adapter,
    input: &[u8],
    project: &Path,
    answers: Vec<(String, String)>,
) -> Vec<String> {
    let none = |code: &str, detail: &str| -> Vec<String> {
        answers
            .iter()
            .map(|(id, _)| not_recorded(id, code, detail))
            .collect()
    };
    let payload = match adapter.parse(HookEvent::PostToolUse, input) {
        Ok(payload) => payload,
        Err(_) => return none("payload-unreadable", "the hook payload could not be read"),
    };
    if payload.subordinate {
        return none(
            "subagent-event",
            "a subagent's prompt is not the asker's own",
        );
    }
    // A confined head cannot write the store: its supervisor's request socket takes the click to the host, which
    // names the asker itself (no session field is sent).
    if super::supervision::is_confined() {
        if let Some(socket) = super::supervision::head_socket() {
            return forward_answers(&socket, &answers);
        }
    }
    let caller = match (IdentityCaller {
        state_root: fgos_holder_lock::state_root().0,
        pid: std::process::id(),
        pane: None,
    })
    .caller()
    {
        Ok(caller) => caller,
        Err(refusal) => return none(&refusal.code, &refusal.detail),
    };
    if !payload
        .session
        .as_deref()
        .is_some_and(|session| is_caller_session(session, &caller.session_id))
    {
        return none(
            "session-mismatch",
            "the payload names another session than this hook process",
        );
    }
    let log = match super::questions::HostLogOpener::new(caller.session_id.clone()).open(project) {
        Ok(Some(log)) => log,
        Ok(None) => {
            return none(
                "event-store-missing",
                "this directory has no question stream",
            )
        }
        Err(refusal) => return none(&refusal.code, &refusal.detail),
    };
    let cache_dir = project.join(".fgos").join("cache");
    let fixed = FixedCaller(caller.clone());
    let questions = Questions {
        log: log.as_ref(),
        caller: &fixed,
        facts: &super::questions::HostFacts,
        checkout: project,
        cache_dir: &cache_dir,
    };
    answers
        .iter()
        .map(|(id, selected)| {
            match questions.answer_from_tool_result(id, selected, ClickRoute::Hook) {
                Ok(_) => format!("{id} answered: {selected}"),
                Err(refusal) => not_recorded(id, &refusal.code, &refusal.detail),
            }
        })
        .collect()
}

/// The most a forwarded click may take, retries of a busy socket included: under [`RECORD_DEADLINE`].
const FORWARD_BUDGET: Duration = Duration::from_secs(7);
const BUSY_PAUSE: Duration = Duration::from_millis(300);

/// Sends each marked answer to the host as a [`CLICK_VERB`] request, one connection each.
fn forward_answers(socket: &Path, answers: &[(String, String)]) -> Vec<String> {
    let until = Instant::now() + FORWARD_BUDGET;
    answers
        .iter()
        .map(|(id, selected)| {
            let args = serde_json::json!({ "id": id, "selected": selected });
            let mut request_id = format!("click-{}-{id}", std::process::id());
            request_id.truncate(MAX_ID_LEN);
            loop {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return not_recorded(
                        id,
                        "record-unconfirmed",
                        "the record did not finish in time",
                    );
                }
                match request_head_waiting(
                    socket,
                    CLICK_VERB,
                    &args,
                    &request_id,
                    left,
                    RotationWait::NONE,
                ) {
                    // The event store lock was held: the supervisor keeps retrying under a ticket.
                    Ok(data) if data["state"] == "running" => {
                        return format!(
                            "{id} not confirmed yet (lock-busy): the host is still recording it; check `fgos questions show {id}` before asking again."
                        )
                    }
                    Ok(_) => return format!("{id} answered: {selected}"),
                    Err(e) if e.code == "busy" => std::thread::sleep(BUSY_PAUSE.min(left)),
                    Err(e) => return not_recorded(id, &e.code, &e.explanation()),
                }
            }
        })
        .collect()
}

/// The caller already resolved for this hook call.
struct FixedCaller(Caller);

impl CallerSource for FixedCaller {
    fn caller(&self) -> Result<Caller, fgos_questions::Refusal> {
        Ok(self.0.clone())
    }
}

fn run(args: &[OsString]) {
    let Some((adapter, event)) = parse(args) else {
        return;
    };
    let Ok(cwd) = std::env::current_dir() else {
        return;
    };
    let project_dir = std::env::var_os("CLAUDE_PROJECT_DIR");
    if event == Event::PostToolUse {
        let mut input = Vec::new();
        let _ = std::io::stdin().take(MAX_STDIN).read_to_end(&mut input);
        let project = project_root(project_dir.as_deref(), &cwd);
        let lines = answer_tool_result(adapter, &input, project);
        if let (false, Some(shape)) = (lines.is_empty(), adapter.shape(HookEvent::PostToolUse)) {
            println!("{}", shape.render(&lines.join("\n")));
        }
        return;
    }
    let started = Instant::now();
    let (view, outcome) = receipt_view(
        &view_path(project_dir.as_deref(), &cwd),
        STREAM_DEADLINE,
        read_stream,
    );
    let elapsed = started.elapsed();
    if elapsed > SLOW_READ || outcome == Outcome::TimedOut {
        let session = fgos_identity::resolve::resolve_current().id.to_string();
        if let Some(input) = friction_for(outcome, elapsed, Some(&session)) {
            record_friction(project_root(project_dir.as_deref(), &cwd), input, started);
        }
    }
    let Some(view) = view.filter(has_answered) else {
        return;
    };
    // A stop's payload: the CLI adapter's facts (first stop, the session it names) and the transcript's path.
    let mut stop = None;
    if event == Event::Stop {
        let mut input = Vec::new();
        let _ = std::io::stdin().take(MAX_STDIN).read_to_end(&mut input);
        let Ok(payload) = adapter.parse(HookEvent::Stop, &input) else {
            return;
        };
        let transcript = serde_json::from_slice::<Value>(&input)
            .ok()
            .and_then(|doc| text(&doc, &["transcript_path"]).map(PathBuf::from));
        stop = Some((payload, transcript));
    }
    let session = stop
        .as_ref()
        .and_then(|(payload, _)| payload.session.clone());
    let Some(caller) = caller_of(adapter, session) else {
        return;
    };
    let head_roles: Vec<String> = caller.head_roles().cloned().collect();
    let found = notices(&view, &caller.session_id, &head_roles);
    if found.is_empty() {
        return;
    }
    match stop {
        None => {
            for notice in &found {
                println!("{}", notice.line);
            }
        }
        Some((payload, transcript)) => {
            let shown = transcript
                .and_then(|path| read_tail(&path, TRANSCRIPT_TAIL))
                .unwrap_or_default();
            let first_stop = payload.first_stop.unwrap_or(true);
            let reason = stop_reason(&found, &shown, first_stop);
            if let Some(shape) = adapter.shape(HookEvent::Stop) {
                if let Some(reason) = reason {
                    println!("{}", shape.render(&reason));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sleeping(_: &Path) -> Option<(Value, bool)> {
        std::thread::sleep(Duration::from_secs(3));
        None
    }

    fn scratch_view(tag: &str, cached: Option<&Value>) -> PathBuf {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-qhook-{tag}-{}", std::process::id()));
        let cache = root.join(".fgos").join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        let path = cache.join(VIEW_FILE);
        if let Some(view) = cached {
            std::fs::write(&path, view.to_string()).unwrap();
        }
        path
    }

    #[test]
    fn a_stalled_stream_read_returns_within_the_deadline_with_the_cached_view_or_nothing() {
        let cached = json!({ "v": 1, "questions": [] });
        let with = scratch_view("with", Some(&cached));
        let started = Instant::now();
        let (view, outcome) = receipt_view(&with, Duration::from_millis(100), sleeping);
        assert!(started.elapsed() < Duration::from_secs(2));
        assert_eq!((view, outcome), (Some(cached), Outcome::TimedOut));
        let without = scratch_view("without", None);
        let (view, outcome) = receipt_view(&without, Duration::from_millis(100), sleeping);
        assert_eq!((view, outcome), (None, Outcome::TimedOut));
    }

    #[test]
    fn a_dead_worker_counts_as_no_stream_and_a_finished_read_is_the_view() {
        let path = scratch_view("dead", None);
        let (view, outcome) = receipt_view(&path, STREAM_DEADLINE, |_| panic!("worker dies"));
        assert_eq!((view, outcome), (None, Outcome::NoStream));
        let (view, outcome) =
            receipt_view(&path, STREAM_DEADLINE, |_| Some((json!({ "v": 1 }), true)));
        assert_eq!(
            (view, outcome),
            (
                Some(json!({ "v": 1 })),
                Outcome::Read {
                    checkpoint_written: true
                }
            )
        );
    }

    #[test]
    fn a_slow_or_timed_out_read_names_its_cause_in_a_valid_friction_and_a_fast_read_records_none() {
        let slow = SLOW_READ + Duration::from_millis(1);
        let read = |checkpoint_written| Outcome::Read { checkpoint_written };
        let cases = [
            (
                Outcome::TimedOut,
                STREAM_DEADLINE,
                "questions-hook-timed-out",
            ),
            (read(true), slow, "questions-hook-checkpoint-written"),
            (read(false), slow, "questions-hook-slow-read"),
            (Outcome::NoStream, slow, "questions-hook-slow-read"),
        ];
        for (outcome, elapsed, class) in cases {
            for session in [Some("s-1"), None] {
                let input = friction_for(outcome, elapsed, session).unwrap();
                assert_eq!(input.error_class, class);
                fgos_observe::friction::validate_record_input(&input).unwrap();
            }
        }
        assert!(friction_for(read(true), SLOW_READ, Some("s-1")).is_none());
        assert!(friction_for(Outcome::NoStream, Duration::ZERO, None).is_none());
    }

    fn question(id: &str, state: &str, session: &str, roles: &[&str]) -> Value {
        json!({
            "state": state,
            "asked": { "id": id, "ref": { "value": "plans/x.md#q" }, "asker": { "sessionId": session, "handle": "miu", "roles": roles } },
            "answer": { "id": id, "option": "A", "by": "owner" }
        })
    }

    #[test]
    fn a_question_is_ours_when_the_session_or_one_of_its_head_roles_asked_and_only_while_answered()
    {
        let view = json!({ "v": 1, "questions": [
            question("q-1", "answered", "s-1", &[]),
            question("q-2", "answered", "s-old", &["head:secretary-miu"]),
            question("q-3", "answered", "s-2", &["head:planner-x"]),
            question("q-4", "open", "s-1", &[]),
            question("q-5", "acked", "s-1", &[]),
        ]});
        let ids = |s: &str, roles: &[&str]| {
            let roles: Vec<String> = roles.iter().map(|r| r.to_string()).collect();
            notices(&view, s, &roles)
                .into_iter()
                .map(|n| n.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("s-1", &[]), ["q-1"]);
        assert_eq!(ids("s-new", &["head:secretary-miu"]), ["q-2"]);
        assert!(ids("s-3", &[]).is_empty());
    }

    #[test]
    fn the_notice_line_names_the_answer_the_ref_the_asker_and_the_ack_door() {
        let view = json!({ "questions": [question("q-1", "answered", "s-1", &[])] });
        assert_eq!(
            notices(&view, "s-1", &[])[0].line,
            "owner answered q-1 (plans/x.md#q, asked by miu): A; write it back to plans/x.md#q, then: fgos questions ack q-1"
        );
    }

    #[test]
    fn a_stop_blocks_once_for_notices_not_yet_in_the_transcript_and_passes_when_active_or_shown() {
        let view = json!({ "questions": [
            question("q-1", "answered", "s-1", &[]),
            question("q-2", "answered", "s-1", &[]),
        ]});
        let found = notices(&view, "s-1", &[]);
        let reason = stop_reason(&found, b"", true).unwrap();
        assert!(reason.contains("q-1") && reason.contains("q-2"));
        // Both CLIs render the reason as the block object their adapter was recorded accepting.
        for cli in [Adapter::Claude, Adapter::Codex] {
            let block = cli.shape(HookEvent::Stop).unwrap().render(&reason);
            let block: Value = serde_json::from_str(&block).unwrap();
            assert_eq!(block["decision"], "block");
            assert_eq!(block["reason"], reason.as_str());
        }
        assert_eq!(stop_reason(&found, b"", false), None);
        let shown = b"context: fgos questions ack q-1 and fgos questions ack q-2";
        assert_eq!(stop_reason(&found, shown, true), None);
        let only_second = stop_reason(&found, b"fgos questions ack q-1", true).unwrap();
        assert!(only_second.contains("q-2") && !only_second.contains("q-1"));
    }

    #[test]
    fn a_transcript_is_searched_from_its_end_and_only_a_view_with_an_answer_needs_a_caller() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-questions-hook-unit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("transcript.jsonl");
        let mut bytes = vec![b'x'; 100];
        bytes.extend_from_slice("\u{e9} fgos questions ack q-1".as_bytes());
        std::fs::write(&path, &bytes).unwrap();
        // Not valid UTF-8 at the cut, still searchable; only the last bytes are read.
        let tail = read_tail(&path, 40).unwrap();
        assert_eq!(tail.len(), 40);
        assert!(contains(&tail, b"fgos questions ack q-1"));
        assert_eq!(read_tail(&path, u64::MAX).unwrap(), bytes);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!has_answered(
            &json!({ "questions": [question("q-1", "open", "s", &[])] })
        ));
        assert!(has_answered(
            &json!({ "questions": [question("q-1", "answered", "s", &[])] })
        ));
    }

    #[test]
    fn only_marked_answers_of_ask_user_question_are_read() {
        let doc = |tool: &str| {
            json!({ "tool_name": tool, "tool_response": { "answers": {
                "Approve the plan? [q-ab12cd]": "Approve",
                "No marker here": "Yes",
                "Broken [q-AB]": "Yes",
                "[q-x9] typed": "free text"
            }}})
        };
        let mut got = marked_answers(&doc("AskUserQuestion"));
        got.sort();
        assert_eq!(
            got,
            [
                ("q-ab12cd".to_owned(), "Approve".to_owned()),
                ("q-x9".to_owned(), "free text".to_owned())
            ]
        );
        assert!(marked_answers(&doc("Bash")).is_empty());
        assert!(
            marked_answers(&json!({ "tool_name": "AskUserQuestion", "tool_response": "x" }))
                .is_empty()
        );
        assert_eq!(marker("[q-]"), None);
    }

    #[test]
    fn the_flags_accept_claude_by_default_codex_only_on_a_stop_and_nothing_else() {
        let a = |parts: &[&str]| parts.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(
            parse(&a(&["--event", "stop"])),
            Some((Adapter::Claude, Event::Stop))
        );
        assert_eq!(
            parse(&a(&["--event", "user-prompt-submit"])),
            Some((Adapter::Claude, Event::UserPromptSubmit))
        );
        assert_eq!(
            parse(&a(&["--cli", "codex", "--event", "stop"])),
            Some((Adapter::Codex, Event::Stop))
        );
        assert_eq!(
            parse(&a(&["--cli", "codex", "--event", "user-prompt-submit"])),
            None
        );
        assert_eq!(
            parse(&a(&["--event", "post-tool-use"])),
            Some((Adapter::Claude, Event::PostToolUse))
        );
        assert_eq!(
            parse(&a(&["--cli", "codex", "--event", "post-tool-use"])),
            None
        );
        assert_eq!(parse(&a(&["--cli", "pi", "--event", "stop"])), None);
        assert_eq!(parse(&a(&["--event", "session-start"])), None);
        assert_eq!(parse(&a(&["stop"])), None);
    }
}

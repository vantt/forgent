//! `fgos git status|recover|compact`: the open Git incidents of the main checkout's repository, and the journal's
//! housekeeping, as native operations (`git.status`, `git.recover`, `git.compact`). The model is `fgos_git::incidents`; this module only carries the call to it: which
//! checkout the caller means (the `main-checkout` root rule of the Git door), where the state root is, and which
//! writer recovers. A checkout the Git door refuses is the caller's usage error, as for every verb that acts on the
//! main checkout.
use crate::routing::Call;
use fgos_git::incidents::{compact_git_journal, read_git_status, recover_git_operations};
use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_host_runtime::cli_args::{parse_args_repeating, FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

/// A Git driver failure as a person reads it: the cause, then what Git said.
pub fn describe_operation_error(error: &fgos_git::OperationError) -> String {
    let text = String::from_utf8_lossy(&error.stderr).trim().to_owned();
    if text.is_empty() {
        error.cause.clone()
    } else {
        format!("{}: {text}", error.cause)
    }
}

/// Why the Git WAL could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenWalError {
    /// The controller activation fence is missing: only an activation (`fgctl init`, `fgctl upgrade`) places it, so
    /// no fix of fgOS's own can open the WAL.
    FenceMissing,
    Other(String),
}

impl std::fmt::Display for OpenWalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FenceMissing => f.write_str("git-fence-missing"),
            Self::Other(text) => f.write_str(text),
        }
    }
}

/// Creates and trusts the Git WAL of the repository at `root` (opening it is what makes it trusted), through the
/// one call both `fgos init` and the `git-wal-dir` doctor fix make. `Ok(false)` when `root` is no repository.
pub fn open_wal(
    driver: &fgos_git::GitDriver,
    root: &std::path::Path,
) -> Result<bool, OpenWalError> {
    match driver
        .resolve_repo(root, root)
        .map_err(|error| OpenWalError::Other(describe_operation_error(&error)))?
    {
        fgos_git::ResolveRepo::Repository(repo) => match fgos_git::wal::Wal::open(&repo) {
            Ok(_) => Ok(true),
            Err(fgos_git::wal::WalError::FenceMissing) => Err(OpenWalError::FenceMissing),
            Err(error) => Err(OpenWalError::Other(error.to_string())),
        },
        _ => Ok(false),
    }
}

pub const STATUS_OPERATION_ID: &str = "git.status";
pub const RECOVER_OPERATION_ID: &str = "git.recover";
pub const COMPACT_OPERATION_ID: &str = "git.compact";

/// The sub-commands `fgos git` serves.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["status", "recover", "compact"];

const fn descriptor(
    operation: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(operation),
        operation_id: OperationId::from_static(operation),
        component_class: Cow::Borrowed("git"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const STATUS_DESCRIPTOR: ProviderDescriptor = descriptor(
    STATUS_OPERATION_ID,
    "git.status.request",
    "git.status.outcome",
);
pub const RECOVER_DESCRIPTOR: ProviderDescriptor = descriptor(
    RECOVER_OPERATION_ID,
    "git.recover.request",
    "git.recover.outcome",
);

pub const COMPACT_DESCRIPTOR: ProviderDescriptor = descriptor(
    COMPACT_OPERATION_ID,
    "git.compact.request",
    "git.compact.outcome",
);

/// Which of the operations a call asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitOperation {
    Status,
    Recover,
    Compact,
}

/// One `fgos git` invocation, as the projector read it: where it ran and the project `--dir` names, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRequest {
    pub operation: GitOperation,
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub home: Option<PathBuf>,
    /// The writer ids the owner named with `--confirm-writer-dead` (an empty id is a bare use of the option).
    pub confirm_dead: Vec<String>,
    /// `compact --restore-archive`: move the archived ledger entries back and do nothing else.
    pub restore_archive: bool,
    /// `status <ticket>`: also read the head ticket of that id (record, journal entry, log tail, live pids).
    pub ticket: Option<String>,
}

impl GitRequest {
    pub fn operation_id(&self) -> &'static str {
        match self.operation {
            GitOperation::Status => STATUS_OPERATION_ID,
            GitOperation::Recover => RECOVER_OPERATION_ID,
            GitOperation::Compact => COMPACT_OPERATION_ID,
        }
    }
}

/// Reads a call of `git` (`args[0]` is the verb) through the shared parser. The sub-command and the flags were
/// checked before this runs; an unserved sub-command never reaches it.
pub fn project_git_request(args: &[OsString]) -> GitRequest {
    let call = Call::new(args);
    let operation = match call.parsed().positional.first().map(String::as_str) {
        Some("recover") => GitOperation::Recover,
        Some("compact") => GitOperation::Compact,
        _ => GitOperation::Status,
    };
    GitRequest {
        operation,
        restore_archive: call.parsed().flag("restore-archive").is_some(),
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        dir: call.named_dir(),
        home: fgos_config::machine::home_dir(|key| std::env::var(key).ok()),
        confirm_dead: confirmed_writers(args),
        ticket: match operation {
            GitOperation::Status => call.parsed().positional.get(1).cloned(),
            _ => None,
        },
    }
}

/// The writer ids `--confirm-writer-dead` names, each use in order; a bare use reads as the empty id.
fn confirmed_writers(args: &[OsString]) -> Vec<String> {
    let id = |scalar: &FlagScalar| match scalar {
        FlagScalar::Str(text) => text.clone(),
        FlagScalar::Bool => String::new(),
    };
    let before_separator = args.iter().position(|a| a == "--").unwrap_or(args.len());
    let parsed = parse_args_repeating(
        args.get(1..before_separator).unwrap_or_default(),
        &["--confirm-writer-dead"],
    )
    .unwrap_or_default();
    match parsed.flag("confirm-writer-dead") {
        None => Vec::new(),
        Some(FlagValue::One(one)) => vec![id(one)],
        Some(FlagValue::Many(all)) => all.iter().map(id).collect(),
    }
}

/// The writer a recovery runs as: this process's identity. An attempted chain is recovered only by the writer that
/// started it, so every caller of recovery names its writer through this one.
pub(crate) fn own_writer() -> String {
    fgos_identity::resolve_current().id.to_string()
}

/// The positive proof recovery needs to free another writer's finished Land: Identity holds the writer's session
/// and its agent head and CLI process are judged gone. Anything else, including a session Identity no longer
/// holds, is not proof.
pub(crate) fn writer_is_dead(state_root: &std::path::Path) -> impl Fn(&str) -> bool + '_ {
    move |writer| {
        fgos_identity::directory::session_proven_dead(
            state_root,
            writer,
            &fgos_process::facts::judge_here,
        )
    }
}

/// The writers the owner confirmed dead, or the refusal that says why the confirmation is not taken. Only the owner
/// confirms: a caller with an agent CLI among its process ancestors never does. A confirmation never names the
/// caller's own writer or a writer Identity still holds alive (a session row not proven dead, a live bare pid).
fn confirmed_dead_writers(
    request: &GitRequest,
    state_root: &std::path::Path,
    own: &str,
    tree: &dyn fgos_identity::ProcessTree,
    pid: u32,
) -> Result<Vec<String>, String> {
    if request.confirm_dead.is_empty() {
        return Ok(Vec::new());
    }
    if fgos_identity::resolve::agent_in_ancestry(tree, Some(pid)).is_some() {
        return Err("only the owner confirms a dead writer: an agent CLI is among this caller's process ancestors".to_owned());
    }
    let judge = &fgos_process::facts::judge_here;
    let held = fgos_identity::directory::list(state_root, None, false, judge, None)
        .map(|listed| listed.sessions)
        .unwrap_or_default();
    for id in &request.confirm_dead {
        if id.is_empty() {
            return Err("--confirm-writer-dead requires a writer id".to_owned());
        }
        if id == own {
            return Err(format!(
                "{id} is this caller's own writer; never confirm a live writer dead"
            ));
        }
        let held_alive = held.iter().any(|session| &session.id == id);
        let pid_alive = id.bytes().all(|b| b.is_ascii_digit())
            && !fgos_identity::directory::session_proven_dead(state_root, id, judge);
        if held_alive || pid_alive {
            return Err(format!(
                "{id} is not dead: Identity holds it alive; never confirm a live writer dead"
            ));
        }
    }
    Ok(request.confirm_dead.clone())
}

#[cfg(unix)]
fn recover_with_release_reap(
    root: &std::path::Path,
    recovered: &fgos_git::incidents::GitRecovered,
) -> Result<serde_json::Value, serde_json::Error> {
    let linked = fgos_run_supervisor::head_request::linked_worktree_roots(root);
    let reaped =
        fgos_run_supervisor::head_request::reap_release_checkouts(root, &linked, &|path, tip| {
            fgos_session_host::check_checkout::remove_check_checkout(
                &|words| {
                    let os_words: Vec<OsString> = words.iter().map(OsString::from).collect();
                    let mut req = crate::wiring::worktree::project_worktree_request(&os_words)
                        .map_err(|refusal| refusal.message)?;
                    if let crate::wiring::worktree::WorktreeRequest::Remove { cwd, .. } = &mut req {
                        *cwd = root.to_path_buf();
                    }
                    crate::wiring::worktree::run(&req)
                        .map(|_| ())
                        .map_err(|refusal| refusal.message)
                },
                path,
                tip,
            )
        });
    let mut value = serde_json::to_value(recovered)?;
    if let Some(obj) = value.as_object_mut() {
        let mut extras = Vec::new();
        if !reaped.removed_checkouts.is_empty() {
            extras.push(format!(
                "removed leftover release checkouts: {}",
                reaped
                    .removed_checkouts
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !reaped.settled_tickets.is_empty() {
            extras.push(format!(
                "settled dead release tickets: {}",
                reaped
                    .settled_tickets
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !reaped.unreadable_tickets.is_empty() {
            extras.push(format!(
                "leftover release checkouts with unreadable tickets: {}",
                reaped
                    .unreadable_tickets
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !reaped.ambiguous_tickets.is_empty() {
            extras.push(format!(
                "leftover release checkouts with ambiguous tickets: {}",
                reaped
                    .ambiguous_tickets
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !reaped.skipped_tickets.is_empty() {
            extras.push(format!(
                "release tickets left alone: {}",
                reaped
                    .skipped_tickets
                    .iter()
                    .map(|s| format!("{} ({})", s.ticket.display(), s.reason))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !reaped.errors.is_empty() {
            extras.push(format!(
                "release checkout reap errors: {}",
                reaped.errors.join("; ")
            ));
        }
        if !extras.is_empty() {
            let base = obj
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or_default();
            let message = if (recovered.recovered.is_empty()
                && recovered.freed.is_empty()
                && recovered.kept.is_empty())
                || base.is_empty()
            {
                extras.join("; ")
            } else {
                format!("{base}; {}", extras.join("; "))
            };
            obj.insert("message".to_string(), serde_json::Value::String(message));
        }
        obj.insert(
            "releaseCheckouts".to_string(),
            serde_json::to_value(&reaped)?,
        );
    }
    Ok(value)
}

#[cfg(not(unix))]
fn recover_with_release_reap(
    _root: &std::path::Path,
    recovered: &fgos_git::incidents::GitRecovered,
) -> Result<serde_json::Value, serde_json::Error> {
    serde_json::to_value(recovered)
}

/// The most log bytes a ticket read returns: well under the 64 KiB a head request reply may carry, which the
/// journal status shares.
const LOG_TAIL_BYTES: u64 = 16 * 1024;

/// The roots a ticket is looked for under, in order: the head's own cwd the supervisor handed this verb (a release
/// writes its tickets there), then the caller's directory and the project root; the same door `request result` uses.
fn ticket_roots(request: &GitRequest, root: &std::path::Path) -> Vec<PathBuf> {
    let head_cwd = std::env::var_os(fgos_run_supervisor::head_request::HEAD_CWD_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| request.cwd.clone());
    fgos_run_supervisor::head_request::ticket_roots(&head_cwd, root)
}

/// The head ticket `id` under `roots` (`.fgos/runtime/head-tickets/<head>/<id>.json`, whichever head holds it, named
/// in the answer), its log tail and the live processes of its runner. Reads only.
fn read_ticket(roots: &[PathBuf], id: &str) -> Result<serde_json::Value, String> {
    use fgos_run_supervisor::head_request::{find_ticket, is_ticket_id};
    use std::io::{Read, Seek, SeekFrom};
    if !is_ticket_id(id) {
        return Err(format!("{id:?} is not a ticket id"));
    }
    let (head, file, record) = find_ticket(roots, id)
        .ok_or_else(|| format!("no ticket {id} under the head tickets of this project"))?;
    // The log sits beside the ticket: `<id>.log`, which is where a release check writes it.
    let log_path = file.with_extension("log");
    let log = match std::fs::File::open(&log_path) {
        Ok(mut f) => {
            let len = f.metadata().map(|m| m.len()).unwrap_or(0);
            let start = len.saturating_sub(LOG_TAIL_BYTES);
            let mut bytes = Vec::new();
            f.seek(SeekFrom::Start(start))
                .and_then(|_| f.take(LOG_TAIL_BYTES).read_to_end(&mut bytes))
                .map_err(|e| format!("log of ticket {id} is not readable: {e}"))?;
            serde_json::json!({
                "path": log_path, "bytes": len, "truncated": start > 0,
                "tail": printable(&String::from_utf8_lossy(&bytes)),
            })
        }
        Err(_) => serde_json::json!({ "path": log_path, "absent": true }),
    };
    Ok(serde_json::json!({
        "head": head, "record": record, "log": log, "processes": live_processes(&record),
        "journal": TICKET_JOURNAL,
    }))
}

/// What a ticket has in the land journal. No head ticket records an operation id, a worktree or a branch of a land:
/// a forwarded land runs without a ticket, and release, release check, `session write` and `questions answer`
/// tickets write none of the journal's fields. So no entry is picked out for a ticket; the pending and retained
/// parts of this same answer are the whole journal, read them for a stuck land.
const TICKET_JOURNAL: &str = "none for this verb: head tickets carry no land operation link; see pendingOperations and retainedLand of this answer";

/// `text` without control characters other than newline and tab, so a log tail cannot carry escapes into a reply.
fn printable(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect()
}

/// The processes of a `running` ticket's runner, with the command names the kernel keeps: the runner while it is
/// proven alive, and the members of its session by the run supervisor's own membership rule. A ticket that is not
/// `running` has none, and a runner whose liveness cannot be judged is not guessed at.
fn live_processes(record: &serde_json::Value) -> serde_json::Value {
    use fgos_process::facts::{command_name_of, judge_here, Record, Verdict};
    if record.get("state").and_then(|s| s.as_str()) != Some("running") {
        return serde_json::json!({ "runner": "settled", "pids": [] });
    }
    let Some(runner) = record.get("runner").filter(|r| r.is_object()) else {
        return serde_json::json!({ "runner": "unrecorded", "pids": [] });
    };
    let parsed = Record::from_json(runner);
    let verdict = judge_here(&parsed);
    let state = match verdict {
        Verdict::Alive => "alive",
        Verdict::Dead => "dead",
        _ => return serde_json::json!({ "runner": "unjudged", "pids": [] }),
    };
    let mut pids: Vec<u32> = Vec::new();
    if let (Verdict::Alive, Some(pid)) = (verdict, parsed.pid) {
        pids.push(pid.0);
    }
    pids.extend(
        fgos_run_supervisor::head_request::runner_session_members(runner)
            .iter()
            .map(|t| t.pid.0),
    );
    let pids: Vec<_> = pids
        .into_iter()
        .map(|p| {
            serde_json::json!({
                "pid": p,
                "command": command_name_of(fgos_process::ProcId(p)),
            })
        })
        .collect();
    serde_json::json!({ "runner": state, "pids": pids })
}

/// The most bytes a serialised reply may carry: the forwarder's own bound, so a reply that fits is never refused.
const REPLY_MAX_BYTES: usize = fgos_session_host::forwarder::ANSWER_MAX_BYTES;

/// The status of the repository with the ticket read next to it. The log tail is shortened from its old end, whole
/// characters at a time, until the serialised reply (the escaped size, which is what the forwarder counts) fits
/// [`REPLY_MAX_BYTES`]; `log.truncated` then says so.
fn with_ticket(mut status: serde_json::Value, mut ticket: serde_json::Value) -> serde_json::Value {
    let tail = ticket["log"]["tail"].as_str().map(str::to_owned);
    if let Some(object) = status.as_object_mut() {
        object.insert("ticket".to_owned(), serde_json::Value::Null);
    }
    let rest = status.to_string().len() + ticket.to_string().len();
    if let (Some(tail), Some(log)) = (tail, ticket.get_mut("log")) {
        let room = REPLY_MAX_BYTES.saturating_sub(rest.saturating_sub(escaped_len(&tail)));
        let kept = fit_tail(&tail, room);
        if kept.len() < tail.len() {
            log["truncated"] = serde_json::Value::Bool(true);
        }
        log["tail"] = serde_json::Value::String(kept.to_owned());
    }
    if let Some(object) = status.as_object_mut() {
        object.insert("ticket".to_owned(), ticket);
    }
    status
}

/// The bytes `text` takes inside a JSON string, quotes included.
fn escaped_len(text: &str) -> usize {
    serde_json::to_string(text).map_or(text.len() + 2, |s| s.len())
}

/// The longest end of `text`, starting at a character, whose escaped size is at most `room`.
fn fit_tail(text: &str, room: usize) -> &str {
    let mut used = 2;
    let mut start = text.len();
    for (at, c) in text.char_indices().rev() {
        used += match c {
            '"' | '\\' | '\n' | '\t' => 2,
            c if c.is_control() => 6,
            c => c.len_utf8(),
        };
        if used > room {
            break;
        }
        start = at;
    }
    &text[start..]
}

/// How often a recovery that found the merge slot held looks again.
const RECOVER_SLOT_POLL: std::time::Duration = std::time::Duration::from_millis(250);

/// How long `fgos git recover` waits for a merge slot another writer holds: the land door's own ceiling, the one
/// a second land waits. A head's call runs under the request forwarder's verb budget, which
/// kills it, so it keeps the answer at once (`merge-slot-busy`, retryable) instead of a kill mid-recovery.
fn recover_slot_wait_ms() -> u64 {
    if std::env::var_os(fgos_run_supervisor::head_request::HEAD_ROLE_ENV).is_some() {
        0
    } else {
        fgos_holder_lock::BUSY_CEILING_MS
    }
}

/// Runs recovery passes until none keeps a chain for `merge-slot-busy` (another writer holds the destination's merge
/// slot) or `wait_ms` has passed; the pass after the holder released settles what it kept. What earlier passes
/// settled or freed is carried into the answer. Past the ceiling the last pass answers as it did: the chain stays
/// kept with `merge-slot-busy`.
fn recover_waiting_for_slot<E>(
    wait_ms: u64,
    mut pass: impl FnMut() -> Result<fgos_git::incidents::GitRecovered, E>,
) -> Result<fgos_git::incidents::GitRecovered, E> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(wait_ms);
    let (mut recovered, mut freed) = (Vec::new(), Vec::new());
    loop {
        let mut last = pass()?;
        let busy = last.kept.iter().any(|k| k.cause == "merge-slot-busy");
        if !busy || std::time::Instant::now() >= deadline {
            if !recovered.is_empty() || !freed.is_empty() {
                let earlier = recovered.join(", ");
                last.message =
                    if last.recovered.is_empty() && last.freed.is_empty() && last.kept.is_empty() {
                        format!("recovered interrupted Git operations: {earlier}")
                    } else {
                        format!(
                            "{}; recovered while waiting for the merge slot: {earlier}",
                            last.message
                        )
                    };
                recovered.append(&mut last.recovered);
                freed.append(&mut last.freed);
                last.recovered = recovered;
                last.freed = freed;
            }
            return Ok(last);
        }
        recovered.append(&mut last.recovered);
        freed.append(&mut last.freed);
        std::thread::sleep(RECOVER_SLOT_POLL);
    }
}

/// What a request answers: the data of the envelope, the caller's refusal, or a failure of the verb itself.
enum Answer {
    Data(serde_json::Value),
    Refused(CategorisedRefusal),
}

fn answer(request: &GitRequest) -> Result<Answer, ProviderError> {
    let root = match resolve_invocation_root(&RootRequest {
        cwd: &request.cwd,
        dir: request.dir.as_deref(),
        policy: RootPolicy::MainCheckout,
        home: request.home.as_deref(),
    }) {
        Ok(root) => root.root,
        Err(refusal) => {
            return Ok(Answer::Refused(CategorisedRefusal::new(
                "validation",
                refusal.message,
            )))
        }
    };
    let (state_root, _) = fgos_holder_lock::state_root();
    let data = match request.operation {
        GitOperation::Status => {
            let ticket = match request.ticket.as_deref() {
                None => None,
                Some(id) => match read_ticket(&ticket_roots(request, &root), id) {
                    Ok(ticket) => Some(ticket),
                    Err(message) => {
                        return Ok(Answer::Refused(CategorisedRefusal::new(
                            "validation",
                            message,
                        )))
                    }
                },
            };
            let status = serde_json::to_value(read_git_status(&state_root, &root));
            match ticket {
                None => status,
                Some(ticket) => status.map(|status| with_ticket(status, ticket)),
            }
        }
        GitOperation::Recover => {
            let own = own_writer();
            let confirmed = match confirmed_dead_writers(
                request,
                &state_root,
                &own,
                fgos_identity::os_process_tree().as_ref(),
                std::process::id(),
            ) {
                Ok(confirmed) => confirmed,
                Err(message) => {
                    return Ok(Answer::Refused(CategorisedRefusal::new(
                        "validation",
                        message,
                    )))
                }
            };
            let proof = writer_is_dead(&state_root);
            let recovered = recover_waiting_for_slot(recover_slot_wait_ms(), || {
                recover_git_operations(&state_root, &root, &|_| own.clone(), &|writer| {
                    proof(writer) || confirmed.iter().any(|id| id == writer)
                })
            })
            .map_err(|error| ProviderError::ProviderFailed(error.cause().to_owned()))?;
            recover_with_release_reap(&root, &recovered)
        }
        GitOperation::Compact => serde_json::to_value(
            compact_git_journal(
                &state_root,
                &root,
                std::time::SystemTime::now(),
                request.restore_archive,
                &fgos_git::wal::PassBound::UNBOUNDED,
            )
            .map_err(|error| ProviderError::ProviderFailed(error.cause().to_owned()))?,
        ),
    };
    data.map(Answer::Data)
        .map_err(|error| ProviderError::ProviderFailed(error.to_string()))
}

/// The provider of one of the two operations.
pub struct GitIncidentsProvider {
    descriptor: ProviderDescriptor,
}

impl GitIncidentsProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for GitIncidentsProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request.input.downcast_ref::<GitRequest>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not GitRequest".into())
            })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(request)? {
                Answer::Data(value) => {
                    ProviderOutcome::completed(contract, Box::new(JsonOutcome(value)))
                }
                Answer::Refused(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    fn pass(recovered: &[&str], busy: &[&str]) -> fgos_git::incidents::GitRecovered {
        fgos_git::incidents::GitRecovered {
            recovered: recovered.iter().map(|s| s.to_string()).collect(),
            freed: Vec::new(),
            kept: busy
                .iter()
                .map(|id| fgos_git::incidents::Kept {
                    operation_id: id.to_string(),
                    cause: "merge-slot-busy".to_owned(),
                    writer: None,
                    dead: false,
                })
                .collect(),
            message: "pass".to_owned(),
            merge_in_progress: None,
            next: None,
        }
    }

    #[test]
    fn recovery_runs_again_while_a_chain_is_kept_busy_and_carries_what_earlier_passes_settled() {
        let mut passes = vec![pass(&["a"], &["b"]), pass(&[], &["b"]), pass(&["b"], &[])];
        passes.reverse();
        let answer = recover_waiting_for_slot::<()>(30_000, || Ok(passes.pop().unwrap())).unwrap();
        assert!(
            passes.is_empty(),
            "the busy chain was retried until settled"
        );
        assert_eq!(answer.recovered, ["a", "b"]);
        assert!(answer.kept.is_empty());
    }

    #[test]
    fn recovery_past_the_wait_ceiling_keeps_the_chain_busy_as_before() {
        let mut calls = 0;
        let answer = recover_waiting_for_slot::<()>(0, || {
            calls += 1;
            Ok(pass(&[], &["b"]))
        })
        .unwrap();
        assert_eq!(calls, 1, "a zero wait is one pass, the answer at once");
        assert_eq!(answer.kept[0].cause, "merge-slot-busy");
    }

    #[test]
    fn a_call_names_its_operation_and_the_project_dir_flag_names() {
        let status = project_git_request(&os(&["git", "status", "--json"]));
        assert_eq!(status.operation_id(), STATUS_OPERATION_ID);
        assert_eq!(status.dir, None);
        let recover = project_git_request(&os(&["git", "--dir", "/work/repo", "recover"]));
        assert_eq!(recover.operation_id(), RECOVER_OPERATION_ID);
        assert_eq!(recover.dir.as_deref(), Some("/work/repo"));
        assert!(recover.confirm_dead.is_empty());
        let confirming = project_git_request(&os(&[
            "git",
            "recover",
            "--confirm-writer-dead",
            "w-1",
            "--confirm-writer-dead",
            "w-2",
        ]));
        assert_eq!(confirming.confirm_dead, ["w-1", "w-2"]);
    }

    #[test]
    fn status_with_a_ticket_id_reads_it_and_an_unclean_id_is_refused() {
        let call = project_git_request(&os(&["git", "status", "t-1"]));
        assert_eq!(call.ticket.as_deref(), Some("t-1"));
        assert_eq!(project_git_request(&os(&["git", "status"])).ticket, None);
        assert_eq!(
            project_git_request(&os(&["git", "recover", "t-1"])).ticket,
            None
        );
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ticket-read-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for bad in ["", "../x", ".hidden", "a/b"] {
            assert!(
                read_ticket(std::slice::from_ref(&root), bad).is_err(),
                "{bad:?}"
            );
        }
        assert!(read_ticket(std::slice::from_ref(&root), "t-1")
            .unwrap_err()
            .contains("no ticket t-1"));
    }

    // Head tickets are written by the head request socket, which exists on Unix only (named gap: backlog row
    // p-sxjkhfvguz).
    #[cfg(unix)]
    #[test]
    fn a_ticket_read_returns_record_log_tail_and_live_processes_and_changes_nothing() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ticket-parts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(".fgos/runtime/head-tickets/lead-x");
        std::fs::create_dir_all(&dir).unwrap();
        let me = fgos_process::facts::self_identity().expect("own identity");
        let record = serde_json::json!({
            "id": "t-1", "verb": "release check", "state": "running",
            "runner": me.to_record().to_json(),
        });
        std::fs::write(dir.join("t-1.json"), record.to_string()).unwrap();
        let mut log: String = (0..4000).map(|n| format!("line {n}\n")).collect();
        log.push_str("\u{1b}[31mred\u{1b}[0m\u{7}\n");
        std::fs::write(dir.join("t-1.log"), &log).unwrap();
        let before = (
            std::fs::read(dir.join("t-1.json")).unwrap(),
            std::fs::read(dir.join("t-1.log")).unwrap(),
        );

        let read = read_ticket(std::slice::from_ref(&root), "t-1").unwrap();
        assert_eq!(read["head"], "lead-x");
        assert_eq!(read["record"]["state"], "running");
        assert_eq!(read["log"]["truncated"], true);
        let tail = read["log"]["tail"].as_str().unwrap();
        assert!(tail.len() as u64 <= LOG_TAIL_BYTES);
        assert!(tail.ends_with("[31mred[0m\n"), "control bytes are stripped");
        assert!(!tail.contains('\u{1b}') && !tail.contains('\u{7}'));
        assert_eq!(read["processes"]["runner"], "alive");
        let own = std::process::id();
        assert!(read["processes"]["pids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["pid"] == own));
        assert!(read["journal"]
            .as_str()
            .unwrap()
            .starts_with("none for this verb"));

        // The real status shape: nothing of the journal is filtered, and the reply fits the forwarder's bound even
        // when the status is large and the log tail must give way.
        let big = "x".repeat(40_000);
        let status = serde_json::json!({
            "pendingOperations": [
                {"operationId": "o1", "kind": "land", "writer": "w-1"},
                {"operationId": "o2", "kind": "land", "writer": big},
            ],
            "retainedLand": {"candidates": [{"operationId": "o3", "worktree": "/w", "worktreePresent": true,
                "writer": "w-3", "pins": [], "updatedAtMs": 1}], "complete": true},
        });
        let joined = with_ticket(status, read);
        assert_eq!(joined["pendingOperations"].as_array().unwrap().len(), 2);
        assert_eq!(joined["ticket"]["record"]["id"], "t-1");
        assert!(joined.to_string().len() <= REPLY_MAX_BYTES);
        assert_eq!(joined["ticket"]["log"]["truncated"], true);
        assert!(joined["ticket"]["log"]["tail"]
            .as_str()
            .unwrap()
            .ends_with("red[0m\n"));

        assert_eq!(
            before,
            (
                std::fs::read(dir.join("t-1.json")).unwrap(),
                std::fs::read(dir.join("t-1.log")).unwrap()
            )
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_settled_ticket_lists_no_processes_even_when_its_runner_is_alive() {
        let me = fgos_process::facts::self_identity().expect("own identity");
        let done = serde_json::json!({
            "id": "t-2", "state": "done", "runner": me.to_record().to_json(),
        });
        let read = live_processes(&done);
        assert_eq!(read["runner"], "settled");
        assert_eq!(read["pids"].as_array().unwrap().len(), 0);
        let unrecorded = serde_json::json!({ "id": "t-3", "state": "running" });
        assert_eq!(live_processes(&unrecorded)["runner"], "unrecorded");
    }

    #[test]
    fn a_checkout_the_git_door_refuses_is_the_callers_usage_error_with_no_data() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-git-incidents-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".git"), "not a gitdir pointer\n").unwrap();
        let request = GitRequest {
            operation: GitOperation::Status,
            cwd: dir.clone(),
            dir: None,
            home: None,
            confirm_dead: Vec::new(),
            restore_archive: false,
            ticket: None,
        };
        let outcome = answer(&request);
        std::fs::remove_dir_all(&dir).unwrap();
        match outcome {
            Ok(Answer::Refused(refusal)) => {
                assert_eq!(refusal.category, "validation");
                assert_eq!(
                    refusal.exit_code(),
                    fgos_host_runtime::exit_codes::validation()
                );
            }
            _ => panic!("expected a refusal"),
        }
    }
}

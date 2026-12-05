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
            fgos_run_supervisor::head_request::remove_check_checkout(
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
            let message = if recovered.recovered.is_empty()
                && recovered.freed.is_empty()
                && recovered.kept.is_empty()
            {
                extras.join("; ")
            } else if base.is_empty() {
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

/// The head ticket `id` under `root` (`.fgos/runtime/head-tickets/<head>/<id>.json`, whichever head holds it), its
/// log tail and the live processes its runner started. Reads only.
fn read_ticket(root: &std::path::Path, id: &str) -> Result<serde_json::Value, String> {
    use std::io::{Read, Seek, SeekFrom};
    let well_formed = !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
        && !id.starts_with('.');
    if !well_formed {
        return Err(format!("{id:?} is not a ticket id"));
    }
    let tickets = root.join(".fgos/runtime/head-tickets");
    let mut heads: Vec<_> = std::fs::read_dir(&tickets)
        .map_err(|_| format!("no head tickets under {}", tickets.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    heads.sort();
    let file = heads
        .iter()
        .map(|head| head.join(format!("{id}.json")))
        .find(|file| file.is_file())
        .ok_or_else(|| format!("no ticket {id} under {}", tickets.display()))?;
    let record: serde_json::Value = std::fs::read(&file)
        .map_err(|e| format!("ticket {id} is not readable: {e}"))
        .and_then(|bytes| {
            serde_json::from_slice(&bytes).map_err(|e| format!("ticket {id} is not JSON: {e}"))
        })?;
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
                "tail": String::from_utf8_lossy(&bytes),
            })
        }
        Err(_) => serde_json::json!({ "path": log_path, "absent": true }),
    };
    Ok(serde_json::json!({
        "record": record, "log": log, "processes": live_processes(&record),
    }))
}

/// The runner of a ticket and every live process below it, with the command names the kernel keeps; none when the
/// runner is not proven alive.
fn live_processes(record: &serde_json::Value) -> serde_json::Value {
    use fgos_process::facts::{judge_here, relations, Record, Verdict};
    let runner = record
        .get("runner")
        .filter(|r| r.is_object())
        .map(Record::from_json);
    let Some((runner, pid)) = runner.and_then(|r| r.pid.map(|pid| (r, pid))) else {
        return serde_json::json!({ "runner": "unrecorded", "pids": [] });
    };
    if judge_here(&runner) != Verdict::Alive {
        return serde_json::json!({ "runner": "not-alive", "pids": [] });
    }
    let table = relations().unwrap_or_default();
    let mut found = vec![pid.0];
    let mut at = 0;
    while at < found.len() {
        let parent = found[at];
        at += 1;
        for r in table.iter().filter(|r| r.parent == parent && !r.is_gone()) {
            if !found.contains(&r.pid.0) {
                found.push(r.pid.0);
            }
        }
    }
    let pids: Vec<_> = found
        .iter()
        .map(|p| {
            serde_json::json!({
                "pid": p,
                "command": fgos_process::facts::command_name_of(fgos_process::ProcId(*p)),
            })
        })
        .collect();
    serde_json::json!({ "runner": "alive", "pids": pids })
}

/// The status of the repository with the ticket read next to it, and the journal entries that name the ticket (its
/// id or a word of its argv) singled out.
fn with_ticket(mut status: serde_json::Value, ticket: serde_json::Value) -> serde_json::Value {
    let record = &ticket["record"];
    let mut needles: Vec<String> = record["id"]
        .as_str()
        .into_iter()
        .map(String::from)
        .collect();
    needles.extend(
        record["argv"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| w.as_str())
            .filter(|w| w.len() > 3 && !w.starts_with('-'))
            .map(String::from),
    );
    let mentions = |entry: &&serde_json::Value| {
        let text = entry.to_string();
        needles.iter().any(|n| text.contains(n.as_str()))
    };
    let journal: Vec<serde_json::Value> = ["pendingOperations", "retainedLand"]
        .iter()
        .filter_map(|part| {
            let entries: Vec<&serde_json::Value> = match &status[*part] {
                serde_json::Value::Array(items) => items.iter().collect(),
                serde_json::Value::Object(map) => map
                    .values()
                    .filter_map(|v| v.as_array())
                    .flatten()
                    .collect(),
                _ => Vec::new(),
            };
            let hits: Vec<_> = entries.into_iter().filter(mentions).collect();
            (!hits.is_empty()).then(|| serde_json::json!({ "part": part, "entries": hits }))
        })
        .collect();
    if let Some(object) = status.as_object_mut() {
        object.insert("ticket".to_owned(), ticket);
        object.insert(
            "ticketJournal".to_owned(),
            serde_json::Value::Array(journal),
        );
    }
    status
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
        GitOperation::Status => match request.ticket.as_deref() {
            None => serde_json::to_value(read_git_status(&state_root, &root)),
            Some(id) => match read_ticket(&root, id) {
                Ok(ticket) => serde_json::to_value(read_git_status(&state_root, &root))
                    .map(|status| with_ticket(status, ticket)),
                Err(message) => {
                    return Ok(Answer::Refused(CategorisedRefusal::new(
                        "validation",
                        message,
                    )))
                }
            },
        },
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
            let recovered =
                recover_git_operations(&state_root, &root, &|_| own.clone(), &|writer| {
                    proof(writer) || confirmed.iter().any(|id| id == writer)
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
        let root = std::env::temp_dir().join(format!("fgos-ticket-read-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for bad in ["", "../x", ".hidden", "a/b"] {
            assert!(read_ticket(&root, bad).is_err(), "{bad:?}");
        }
        assert!(read_ticket(&root, "t-1")
            .unwrap_err()
            .contains("no head tickets"));
    }

    #[test]
    fn a_ticket_read_returns_record_log_tail_and_live_processes_and_changes_nothing() {
        let root = std::env::temp_dir().join(format!("fgos-ticket-parts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(".fgos/runtime/head-tickets/lead-x");
        std::fs::create_dir_all(&dir).unwrap();
        let me = fgos_process::facts::self_identity().expect("own identity");
        let record = serde_json::json!({
            "id": "t-1", "verb": "land", "state": "running",
            "argv": ["land", "--branch", "plan/p08"], "runner": me.to_record().to_json(),
        });
        std::fs::write(dir.join("t-1.json"), record.to_string()).unwrap();
        let log: String = (0..4000).map(|n| format!("line {n}\n")).collect();
        std::fs::write(dir.join("t-1.log"), &log).unwrap();
        let before = (
            std::fs::read(dir.join("t-1.json")).unwrap(),
            std::fs::read(dir.join("t-1.log")).unwrap(),
        );

        let read = read_ticket(&root, "t-1").unwrap();
        assert_eq!(read["record"]["state"], "running");
        assert_eq!(read["log"]["truncated"], true);
        let tail = read["log"]["tail"].as_str().unwrap();
        assert!(tail.len() as u64 <= LOG_TAIL_BYTES);
        assert!(tail.ends_with("line 3999\n"));
        assert_eq!(read["processes"]["runner"], "alive");
        let own = std::process::id();
        assert!(read["processes"]["pids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["pid"] == own));

        // The journal entry that names the ticket's branch is singled out; the others are not.
        let status = serde_json::json!({
            "pendingOperations": [
                {"operationId": "o1", "intent": {"branch": "plan/p08"}},
                {"operationId": "o2", "intent": {"branch": "other"}},
            ],
        });
        let joined = with_ticket(status, read);
        assert_eq!(joined["ticketJournal"][0]["part"], "pendingOperations");
        assert_eq!(
            joined["ticketJournal"][0]["entries"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(joined["ticket"]["record"]["id"], "t-1");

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
    fn a_checkout_the_git_door_refuses_is_the_callers_usage_error_with_no_data() {
        let dir = std::env::temp_dir().join(format!("fgos-git-incidents-{}", std::process::id()));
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

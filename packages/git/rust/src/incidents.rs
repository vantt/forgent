//! Open Git incidents of one repository: the model behind `fgos git status|recover`, `fgos init` and the doctor's
//! Git rows. Repository trust, the journal and Recovery policy stay in the driver; this module composes what the
//! driver reports into one answer and one recovery pass, so the host and the Node addon serve the same bytes.
//!
//! Reading changes nothing. Recovery settles an interrupted Land, ScopedCommit, remote transfer or main-checkout
//! catch-up through the driver's `reconcile_operation`, under each kind's own locks, and never deletes a worktree, a
//! lock or a ref.
use crate::invocation_root::{read_repo_facts, realpath_or_self, RepoFacts};
use crate::wal::{self, Wal};
use crate::worktree::CandidateReclaim;
use crate::{plain_path, GitDriver, OperationError, RepoHandle, ResolveRepo, WorktreeIssue};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The kinds of operation `recover` settles; anything else is left to its own door.
const RECOVERABLE_KINDS: [&str; 6] = [
    "Land",
    "ScopedCommit",
    "RemoteTransfer",
    "WorktreeCreate",
    "WorktreeMove",
    "WorktreeRemove",
];

/// A worktree operation carries no writer check of its own (its repair is record-only), so `recover` settles one of
/// another writer only on proof that the writer is dead; a live writer may be between two of its steps.
const WORKTREE_KINDS: [&str; 3] = ["WorktreeCreate", "WorktreeMove", "WorktreeRemove"];

/// Causes that mean a writer other than the caller started the chain.
const AUTHORITY_MISMATCH_CAUSES: [&str; 5] = [
    "land-authority-mismatch",
    "commit-authority-mismatch",
    "remote-authority-mismatch",
    "ref-authority-mismatch",
    "worktree-writer-not-proven-dead",
];

/// Why a fact could not be read: the driver's structured refusal, or the text of a plain failure.
#[derive(Debug)]
pub enum FactError {
    Operation(OperationError),
    Plain(String),
}

impl FactError {
    /// What a part that could not be read answers in place: the driver's cause, or the plain text.
    pub fn cause(&self) -> &str {
        match self {
            Self::Operation(error) => &error.cause,
            Self::Plain(text) => text,
        }
    }
}

impl From<OperationError> for FactError {
    fn from(error: OperationError) -> Self {
        Self::Operation(error)
    }
}

fn plain(error: impl std::fmt::Display) -> FactError {
    FactError::Plain(error.to_string())
}

/// What the journal of a repository holds. A repository nothing was ever journalled in has no journal to scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalFacts {
    pub initialized: bool,
    pub complete: bool,
    pub pending_count: usize,
    pub retained_bytes: u64,
    pub retained_chains: usize,
    pub oldest_retained_at_ms: Option<u64>,
    pub ledger_entries: usize,
    pub ledger_capacity_warning: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ledger_bytes: Option<u64>,
    /// When the oldest ledger entry was written, and from its growth the days left before a scan reaches its bound.
    pub ledger_oldest_at_ms: Option<u64>,
    pub ledger_days_left: Option<u64>,
    pub oldest_unresolved: Option<OldestUnresolved>,
    pub errors: Vec<String>,
    /// The newest finished chains still on disk (at most `STATUS_LIST_LIMIT`), newest first. Status lists them; the doctor row only counts them.
    #[serde(skip)]
    pub chains: Vec<RetainedChain>,
}

/// The most entries a status lists of one unbounded collection (finished chains, retained Land candidates); the
/// counts beside each list stay exact, so the whole document fits one head-request reply.
pub const STATUS_LIST_LIMIT: usize = 20;

/// How many linked worktrees a status checks at a time.
const WORKTREES_AT_ONCE: usize = 4;

/// A finished operation chain still on disk, with the journal's own reason it is still there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetainedChain {
    pub operation_id: String,
    pub kind: String,
    pub cause: String,
    pub last_written_at_ms: Option<u64>,
}

/// The name of a serde enum value: its variant, whether the value is a bare string or a tagged object.
fn variant_name(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => name,
        // An internally tagged value carries its variant as a string under its tag; an externally tagged one is
        // an object keyed by the variant.
        Ok(Value::Object(map)) => ["kind", "phase", "type"]
            .iter()
            .find_map(|tag| map.get(*tag).and_then(Value::as_str).map(str::to_owned))
            .or_else(|| map.keys().next().cloned())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Why a finished chain is still retained: what ended it, and whether its pin was released (a chain whose pin is
/// released waits only for its door's compaction).
fn retained_cause(chain: &wal::Chain) -> String {
    let phase = variant_name(chain.last_state());
    match chain.outcome() {
        Some(outcome) if matches!(chain.last_state(), wal::Phase::PinReleased) => format!(
            "finished {}, pin released, awaiting compaction",
            variant_name(outcome)
        ),
        Some(outcome) => format!(
            "finished {}, pin not released (last step {phase})",
            variant_name(outcome)
        ),
        None => format!("unfinished at {phase}"),
    }
}

/// The days left before a journal scan reaches its bound, from the ledger's own growth: entries over the age of the
/// oldest one (at least a day). None when the ledger holds nothing to measure a rate from.
pub fn ledger_days_left(
    ledger_entries: usize,
    in_flight: usize,
    oldest_at_ms: Option<u64>,
    now_ms: u64,
) -> Option<u64> {
    let age_days = (now_ms.saturating_sub(oldest_at_ms?) as f64 / 86_400_000.0).max(1.0);
    if ledger_entries == 0 {
        return None;
    }
    let per_day = ledger_entries as f64 / age_days;
    let room = wal::WAL_SCAN_BOUND.saturating_sub(ledger_entries + in_flight);
    Some((room as f64 / per_day) as u64)
}

/// The oldest operation still unresolved and when it was last written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OldestUnresolved {
    pub operation_id: String,
    pub unix_millis: String,
}

fn unix_millis(time: std::time::SystemTime) -> u128 {
    time.duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// The journal facts of `repo`, never initializing a journal and never acquiring a lock. Lists every retained
/// chain with its cause: `fgos git status` reads it.
pub fn journal_facts(repo: &RepoHandle) -> Result<JournalFacts, FactError> {
    journal_facts_with(repo, true)
}

/// The same facts as counts only (ledger entries and bytes, retained count and bytes, oldest age): no retained
/// chain is read and no ledger entry is opened, so the ledger is counted, not verified; `fgos git compact` and
/// admission verify it.
pub fn journal_counts(repo: &RepoHandle) -> Result<JournalFacts, FactError> {
    journal_facts_with(repo, false)
}

impl JournalFacts {
    /// The facts of a repository nothing was ever journalled in.
    fn absent() -> Self {
        Self {
            initialized: false,
            complete: true,
            pending_count: 0,
            retained_bytes: 0,
            retained_chains: 0,
            oldest_retained_at_ms: None,
            ledger_entries: 0,
            ledger_capacity_warning: false,
            ledger_bytes: None,
            ledger_oldest_at_ms: None,
            ledger_days_left: None,
            oldest_unresolved: None,
            errors: Vec::new(),
            chains: Vec::new(),
        }
    }
}

fn journal_present(repo: &RepoHandle) -> Result<bool, FactError> {
    match std::fs::symlink_metadata(repo.common_dir().join("fgos/git")) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(plain(error)),
    }
}

/// The one verified reading a status answers from; none when the repository has no journal.
fn status_journal(repo: &RepoHandle) -> Result<Option<(Wal, wal::Reading)>, FactError> {
    if !journal_present(repo)? {
        return Ok(None);
    }
    let journal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem).map_err(plain)?;
    let reading = journal
        .scan_keeping_chains(crate::wal::WAL_SCAN_BOUND)
        .map_err(plain)?;
    Ok(Some((journal, reading)))
}

fn journal_facts_with(repo: &RepoHandle, per_chain: bool) -> Result<JournalFacts, FactError> {
    if !journal_present(repo)? {
        return Ok(JournalFacts::absent());
    }
    let journal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem).map_err(plain)?;
    let scan = if per_chain {
        journal.scan(crate::wal::WAL_SCAN_BOUND)
    } else {
        journal.scan_counts(crate::wal::WAL_SCAN_BOUND)
    }
    .map_err(plain)?;
    let reading = wal::Reading::unkept(scan);
    Ok(journal_facts_from(&journal, &reading, per_chain))
}

fn journal_facts_from(journal: &Wal, reading: &wal::Reading, per_chain: bool) -> JournalFacts {
    let scan = &reading.backlog;
    let now_ms = unix_millis(std::time::SystemTime::now()) as u64;
    let ledger_oldest_at_ms = scan.oldest_ledger.map(|time| unix_millis(time) as u64);
    let mut chains = Vec::new();
    if per_chain && scan.retained_terminal > 0 && scan.complete {
        // Only the newest finished chains are read: a chain that will not be listed costs one directory stat,
        // not a read. A chain that cannot be read already shows in the scan's errors.
        let mut finished: Vec<(std::time::SystemTime, &str, usize)> = scan
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.terminal && entry.error.is_none())
            .filter_map(|(n, entry)| {
                let at = journal.last_change(&entry.operation_id)?;
                Some((at, entry.operation_id.as_str(), n))
            })
            .collect();
        finished.sort_by(|a, b| b.cmp(a));
        for (at, id, n) in finished {
            if chains.len() >= STATUS_LIST_LIMIT {
                break;
            }
            let read;
            let chain = match reading.found.get(n) {
                Some(wal::Found::Operation(Some(chain))) => chain,
                _ => {
                    let Ok(chain) = journal.inspect(id) else {
                        continue;
                    };
                    read = chain;
                    &read
                }
            };
            if chain.outcome().is_none() {
                continue;
            }
            chains.push(RetainedChain {
                kind: chain.intent().kind.name().to_owned(),
                cause: retained_cause(chain),
                last_written_at_ms: Some(unix_millis(at) as u64),
                operation_id: id.to_owned(),
            });
        }
    }
    JournalFacts {
        ledger_oldest_at_ms,
        ledger_days_left: ledger_days_left(
            scan.ledger_entries,
            scan.retained_terminal + scan.unresolved,
            ledger_oldest_at_ms,
            now_ms,
        ),
        chains,
        initialized: true,
        complete: scan.complete,
        pending_count: scan.unresolved,
        retained_bytes: scan.retained_bytes,
        retained_chains: scan.retained_terminal,
        oldest_retained_at_ms: scan.oldest_retained.map(|time| unix_millis(time) as u64),
        ledger_entries: scan.ledger_entries,
        ledger_capacity_warning: scan.ledger_capacity_warning,
        ledger_bytes: Some(scan.ledger_bytes),
        oldest_unresolved: scan.oldest_unresolved.as_ref().map(|(operation_id, time)| {
            OldestUnresolved {
                operation_id: operation_id.clone(),
                unix_millis: unix_millis(*time).to_string(),
            }
        }),
        errors: scan
            .entries
            .iter()
            .filter_map(|entry| entry.error.clone())
            .collect(),
    }
}

/// The native Git locks a crash left behind: the repository's own lock files, and the `candidate.lock` a crash
/// inside a reachability-pin delete leaves beside an operation's pin. Sorted.
pub fn native_lock_names(repo: &RepoHandle) -> Vec<String> {
    let mut locks = ["config.lock", "packed-refs.lock", "shallow.lock"]
        .iter()
        .filter(|name| std::fs::symlink_metadata(repo.common_dir().join(name)).is_ok())
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    if std::fs::symlink_metadata(repo.git_dir().join("index.lock")).is_ok() {
        locks.push("index.lock".to_owned());
    }
    let pins = Path::new("refs/fgos/git-operations");
    if let Ok(operations) = std::fs::read_dir(repo.common_dir().join(pins)) {
        for operation in operations.flatten() {
            let lock = pins.join(operation.file_name()).join("candidate.lock");
            if std::fs::symlink_metadata(repo.common_dir().join(&lock)).is_ok() {
                locks.push(lock.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    locks.sort();
    locks
}

/// What the worktree registrations and the worktree operations still open say.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeFacts {
    pub issues: Vec<WorktreeIssue>,
    pub pending_operations: Vec<Value>,
}

/// The worktree findings of `repo`: orphaned administrative directories and unfinished worktree operations.
/// Read-only and independent of worktree recovery, so a custody diagnostic can add a row without touching either.
pub fn worktree_recovery_facts(
    driver: &GitDriver,
    repo: &RepoHandle,
) -> Result<WorktreeFacts, FactError> {
    worktree_facts(driver, repo, 1, || {
        if !journal_present(repo)? {
            return Ok(Vec::new());
        }
        let journal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem).map_err(plain)?;
        Ok(journal
            .active(crate::wal::WAL_SCAN_BOUND)
            .map_err(plain)?
            .iter()
            .filter_map(worktree_operation)
            .collect())
    })
}

/// The registrations first, then the worktree operations still open as `open_operations` reads them.
fn worktree_facts(
    driver: &GitDriver,
    repo: &RepoHandle,
    at_once: usize,
    open_operations: impl FnOnce() -> Result<Vec<Value>, FactError>,
) -> Result<WorktreeFacts, FactError> {
    let issues = driver.inspect_worktrees(repo, at_once)?;
    Ok(WorktreeFacts {
        issues,
        pending_operations: open_operations()?,
    })
}

fn worktree_operation(chain: &wal::Chain) -> Option<Value> {
    matches!(
        chain.intent().kind,
        wal::OperationKind::WorktreeCreate { .. }
            | wal::OperationKind::WorktreeMove { .. }
            | wal::OperationKind::WorktreeRemove { .. }
    )
    .then(|| json!({"operationId": chain.last().operation_id, "kind": chain.intent().kind}))
}

/// What `Wal::active` answers, from a reading already made: only operation directories count, and the first one
/// that could not be read fails the part.
fn open_worktree_operations(reading: &wal::Reading) -> Result<Vec<Value>, FactError> {
    if !reading.operations_complete {
        return Err(plain(wal::WalError::RecoveryRequired));
    }
    let mut operations = Vec::new();
    for (entry, found) in reading.backlog.entries.iter().zip(&reading.found) {
        let wal::Found::Operation(chain) = found else {
            continue;
        };
        if let Some(error) = &entry.error {
            return Err(plain(error));
        }
        operations.extend(
            chain
                .as_ref()
                .filter(|chain| chain.outcome().is_none())
                .and_then(worktree_operation),
        );
    }
    Ok(operations)
}

/// One part of a status: what was read, or why it could not be.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Part<T> {
    Read(T),
    Failed { error: String },
}

impl<T> From<Result<T, FactError>> for Part<T> {
    fn from(result: Result<T, FactError>) -> Self {
        match result {
            Ok(read) => Self::Read(read),
            Err(error) => Self::Failed {
                error: error.cause().to_owned(),
            },
        }
    }
}

/// The repository a status describes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryFacts {
    pub not_a_repository: bool,
    pub common_dir: String,
    pub layout: String,
}

/// How long and how much the journal keeps of finished operations.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Retention {
    pub retained_chains: usize,
    pub oldest_retained_at_ms: Option<u64>,
    pub retained_bytes: u64,
    pub ledger_capacity_warning: bool,
    pub ledger_entries: usize,
    pub ledger_days_left: Option<u64>,
    /// The newest retained chains with the journal's cause, newest first, at most `STATUS_LIST_LIMIT`.
    pub chains: Vec<RetainedChain>,
    pub chains_listed: usize,
    pub chains_omitted: usize,
}

/// The journal as a status reports it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalSummary {
    pub initialized: bool,
    pub complete: bool,
    pub pending_count: usize,
    pub errors: Vec<String>,
    pub retention: Retention,
}

impl From<JournalFacts> for JournalSummary {
    fn from(journal: JournalFacts) -> Self {
        Self {
            initialized: journal.initialized,
            complete: journal.complete,
            pending_count: journal.pending_count,
            errors: journal.errors,
            retention: Retention {
                retained_chains: journal.retained_chains,
                oldest_retained_at_ms: journal.oldest_retained_at_ms,
                retained_bytes: journal.retained_bytes,
                ledger_capacity_warning: journal.ledger_capacity_warning,
                ledger_entries: journal.ledger_entries,
                ledger_days_left: journal.ledger_days_left,
                chains_listed: journal.chains.len(),
                chains_omitted: journal.retained_chains.saturating_sub(journal.chains.len()),
                chains: journal.chains,
            },
        }
    }
}

/// An operation the journal has not finished.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOperation {
    pub operation_id: Value,
    pub kind: Value,
    pub writer: Value,
}

/// Finished Land operations whose candidate worktree and pins are still held.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetainedLand {
    /// The newest candidates, newest first, at most `STATUS_LIST_LIMIT`.
    pub candidates: Value,
    pub candidates_total: usize,
    pub candidates_omitted: usize,
    pub complete: Value,
}

fn newest_candidates(listing: &Value) -> RetainedLand {
    let mut all: Vec<Value> = listing["candidates"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let total = all.len();
    let key = |v: &Value| {
        (
            v["updatedAtMs"].as_u64(),
            v["operationId"].as_str().map(str::to_owned),
        )
    };
    all.sort_by_key(|v| std::cmp::Reverse(key(v)));
    all.truncate(STATUS_LIST_LIMIT);
    RetainedLand {
        candidates_omitted: total - all.len(),
        candidates_total: total,
        candidates: Value::Array(all),
        complete: listing["complete"].clone(),
    }
}

/// A repository's open incidents, one part per kind. A part that cannot be read answers `{ error }` in place and
/// hides no other part.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusReport {
    pub repository: Part<RepositoryFacts>,
    pub journal: Part<JournalSummary>,
    pub pending_operations: Part<Vec<PendingOperation>>,
    pub retained_land: Part<RetainedLand>,
    pub worktrees: Part<WorktreeFacts>,
    pub native_locks: Part<Vec<String>>,
    pub merge_in_progress: Option<String>,
}

/// The repository of a status that found no repository.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotARepository {
    pub not_a_repository: bool,
}

/// What `status` answers.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum GitStatus {
    NotARepository { repository: NotARepository },
    Report(Box<StatusReport>),
}

/// The main checkout of the repository `cwd` sits in, or `cwd` itself when it sits in none or Git cannot say.
fn main_checkout_of(cwd: &Path) -> PathBuf {
    match read_repo_facts(cwd) {
        Ok(RepoFacts::Repository {
            trusted_main: Some(main),
            ..
        }) => realpath_or_self(&main),
        _ => cwd.to_path_buf(),
    }
}

/// Whether `open` may create an absent state root: a writer's door does, a read reports the root absent.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Door {
    Read,
    Write,
}

/// The cause a read answers when the state root is gone: its own answer, never "not a repository".
const STATE_ROOT_ABSENT: &str = "state-root-absent";

/// The driver and repository of `cwd` under `state_root`, or none when `cwd` sits in no repository. A path
/// outside any repository answers from the disk topology alone, before a driver or the state root is touched.
fn open(
    state_root: &Path,
    cwd: &Path,
    main: &Path,
    door: Door,
) -> Result<Option<(GitDriver, RepoHandle)>, FactError> {
    if GitDriver::topology_at(cwd)?.is_none() {
        return Ok(None);
    }
    let driver = match door {
        Door::Write => GitDriver::new(state_root)?,
        Door::Read => GitDriver::new_if_root_exists(state_root)?.ok_or_else(|| {
            FactError::Plain(format!("{STATE_ROOT_ABSENT}: {}", state_root.display()))
        })?,
    };
    Ok(match driver.resolve_repo(cwd, main)? {
        ResolveRepo::Repository(repo) => Some((driver, repo)),
        ResolveRepo::NotARepository => None,
    })
}

/// The commit a merge in the checkout stopped at; none when no merge is in progress or it cannot be read.
fn merge_head(driver: &GitDriver, repo: &RepoHandle) -> Option<String> {
    driver
        .resolve_commit_ref(repo, "MERGE_HEAD")
        .ok()
        .flatten()
        .map(|oid| oid.as_str().to_owned())
}

fn operations_of(listing: Value) -> Vec<Value> {
    listing["operations"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

/// The operations the journal has not finished, as the driver lists them. A repository nothing was ever
/// journalled in has no journal to list; any other listing failure is the caller's to see.
fn pending(driver: &GitDriver, repo: &RepoHandle) -> Result<Vec<Value>, FactError> {
    match driver.list_pending(repo, crate::wal::WAL_SCAN_BOUND) {
        Ok(listing) => Ok(operations_of(listing)),
        Err(error) => {
            if journal_facts(repo)?.initialized {
                Err(error.into())
            } else {
                Ok(Vec::new())
            }
        }
    }
}

/// The `(operation id, writer)` of every pending chain of the repository `cwd` sits in: the pending listing alone,
/// without the rest of a status. A directory that is no repository, or has no journal, lists none.
pub fn pending_writers(state_root: &Path, cwd: &Path) -> Result<Vec<(String, String)>, FactError> {
    let main = main_checkout_of(cwd);
    let Some((driver, repo)) = open(state_root, cwd, &main, Door::Read)? else {
        return Ok(Vec::new());
    };
    Ok(pending(&driver, &repo)?
        .iter()
        .filter_map(|operation| {
            Some((
                operation["operationId"].as_str()?.to_owned(),
                operation["intent"]["writerIdentity"].as_str()?.to_owned(),
            ))
        })
        .collect())
}

/// Every open Git incident of the repository `cwd` sits in. Read-only.
pub fn read_git_status(state_root: &Path, cwd: &Path) -> GitStatus {
    let main = main_checkout_of(cwd);
    let unreadable = |error: FactError| {
        let say = || error.cause().to_owned();
        GitStatus::Report(Box::new(StatusReport {
            repository: Part::Failed { error: say() },
            journal: Part::Failed { error: say() },
            pending_operations: Part::Failed { error: say() },
            retained_land: Part::Failed { error: say() },
            worktrees: Part::Failed { error: say() },
            native_locks: Part::Failed { error: say() },
            merge_in_progress: None,
        }))
    };
    let (driver, repo) = match open(state_root, cwd, &main, Door::Read) {
        Ok(Some(opened)) => opened,
        Ok(None) => {
            return GitStatus::NotARepository {
                repository: NotARepository {
                    not_a_repository: true,
                },
            }
        }
        Err(error) => return unreadable(error),
    };
    // Read once: every part below describes the journal at this one moment.
    let read = match status_journal(&repo) {
        Ok(read) => read,
        Err(error) => return unreadable(error),
    };
    let journal = match &read {
        Some((wal, reading)) => journal_facts_from(wal, reading, true),
        None => JournalFacts::absent(),
    };
    let pending_operations = match &read {
        Some((wal, reading)) => driver
            .pending_from(&repo, wal, reading)
            .map(operations_of)
            .map_err(FactError::from),
        None => Ok(Vec::new()),
    }
    .map(|operations| {
        operations
            .iter()
            .map(|operation| PendingOperation {
                operation_id: operation["operationId"].clone(),
                kind: operation["kind"].clone(),
                writer: operation["intent"]["writerIdentity"].clone(),
            })
            .collect()
    });
    let retained_land = match &read {
        Some((wal, reading)) => driver
            .retained_land_from(&repo, wal, reading)
            .map_err(FactError::from),
        None => Ok(json!({"candidates":[],"complete":true})),
    }
    .map(|listing| newest_candidates(&listing));
    let worktrees = worktree_facts(&driver, &repo, WORKTREES_AT_ONCE, || {
        read.as_ref().map_or_else(
            || Ok(Vec::new()),
            |(_, reading)| open_worktree_operations(reading),
        )
    });
    GitStatus::Report(Box::new(StatusReport {
        repository: Part::Read(RepositoryFacts {
            not_a_repository: false,
            common_dir: plain_path(repo.common_dir()).to_string_lossy().into_owned(),
            layout: format!("{:?}", repo.layout()),
        }),
        journal: Part::Read(journal.into()),
        pending_operations: pending_operations.into(),
        retained_land: retained_land.into(),
        worktrees: worktrees.into(),
        native_locks: Part::Read(native_lock_names(&repo)),
        merge_in_progress: merge_head(&driver, &repo),
    }))
}

/// An interrupted operation recovery left alone, with why.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub operation_id: String,
    pub cause: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    #[serde(default, skip_serializing)]
    pub dead: bool,
}

/// What one recovery pass did. `merge_in_progress` and `next` appear only when a merge is pending: the command
/// that ends it is named, never run.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRecovered {
    pub recovered: Vec<String>,
    /// Finished Land chains of the caller whose candidate worktree and pins were released.
    pub freed: Vec<String>,
    pub kept: Vec<Kept>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge_in_progress: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// How long a ledger entry stays in the scanned directory before `compact` archives it (the owner's decision).
pub const LEDGER_ARCHIVE_AFTER_DAYS: u64 = 30;
/// How long a remote-transfer receipt (`remote-*`) stays there instead (owner decision of 2026-12-13): thousands
/// arrive each day, their ids are never reused, and recovering an unfinished transfer reads its operation directory,
/// which is never archived.
pub const REMOTE_RECEIPT_ARCHIVE_AFTER_HOURS: u64 = 6;

/// The archive age of one ledger entry, by its operation id: the one place the two-row rule lives.
fn ledger_archive_age(id: &str) -> std::time::Duration {
    if id.starts_with(crate::publication::TRANSFER_ID_PREFIX) {
        std::time::Duration::from_secs(REMOTE_RECEIPT_ARCHIVE_AFTER_HOURS * 3_600)
    } else {
        std::time::Duration::from_secs(LEDGER_ARCHIVE_AFTER_DAYS * 86_400)
    }
}

/// What `compact` did. A request to restore the archive does nothing else.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCompacted {
    pub drained: wal::Drained,
    pub archived: wal::Archived,
    pub message: String,
}

/// The one housekeeping door of the journal: compacts the finished Worktree, Refs and remote-transfer chains (a worktree create
/// stays while its checkout or registration exists), then archives ledger entries older than their
/// `ledger_archive_age` out of the scanned directory. With `restore` it only moves the archive back. Run off
/// the hot path: it needs the activation fence like every WAL writer, and takes no operation's locks.
pub fn compact_git_journal(
    state_root: &Path,
    cwd: &Path,
    now: std::time::SystemTime,
    restore: bool,
    bound: &wal::PassBound,
) -> Result<GitCompacted, FactError> {
    let main = main_checkout_of(cwd);
    let Some((driver, repo)) = open(state_root, cwd, &main, Door::Write)? else {
        return Ok(GitCompacted {
            drained: wal::Drained::default(),
            archived: wal::Archived::default(),
            message: "not a repository: nothing to compact".to_owned(),
        });
    };
    let journal = Wal::open(&repo).map_err(plain)?;
    if restore {
        let archived = journal.restore_ledger_archive(now).map_err(plain)?;
        return Ok(GitCompacted {
            message: format!(
                "restored {} archived ledger entr{} to the scanned ledger",
                archived.moved,
                if archived.moved == 1 { "y" } else { "ies" }
            ),
            drained: wal::Drained::default(),
            archived,
        });
    }
    let reader = crate::driver::WalReader {
        driver: &driver,
        repo: &repo,
    };
    let drained = journal
        .compact_finished(
            &reader,
            &|chain| crate::worktree::worktree_chain_in_use(&repo, chain),
            bound,
        )
        .map_err(plain)?;
    let archived = journal
        .archive_old_ledger(now, &ledger_archive_age, bound)
        .map_err(plain)?;
    let mut message = format!(
        "compacted {} finished Worktree/Refs/transfer chain(s); kept {} (checkout or registration still exists); {} refused; archived {} ledger entr{} (remote-transfer receipts after {REMOTE_RECEIPT_ARCHIVE_AFTER_HOURS} hours, others after {LEDGER_ARCHIVE_AFTER_DAYS} days)",
        drained.compacted.len(),
        drained.kept.len(),
        drained.skipped.len(),
        archived.moved,
        if archived.moved == 1 { "y" } else { "ies" },
    );
    if archived.moved > 0 {
        message.push_str("; reverse with `fgos git compact --restore-archive`");
    }
    Ok(GitCompacted {
        drained,
        archived,
        message,
    })
}

/// The sweep's rule for a crowded journal: a pass is due when the operation directory holds more than this many
/// entries. A clean journal measured 106 retained chains after a full compaction (11 of them a checkout still
/// needs); the same journal at 1,886 took `fgos git status` about 7 minutes under load, against 8 seconds at 106.
/// 256 sits well above the clean floor, so a healthy journal never triggers, and far below the measured bad point.
pub const HOUSEKEEPING_ABOVE_CHAINS: usize = 256;

/// One bounded housekeeping pass, if one is due: the sweep's door to `compact_git_journal`. A pass is due when it is
/// `overdue` (the caller's clock: ledger entries age whether or not the directory is crowded) or when the operation
/// directory is crowded past `above` (the sweep passes `HOUSEKEEPING_ABOVE_CHAINS`), asked with one directory
/// listing and no chain read. It runs the same compaction and archive the verb runs, under `bound`, so a backlog is
/// cleared over several passes and no pass stalls its caller. `Ok(None)` means nothing was due, or there is no
/// repository or journal. Never call it from a land: the cost is fsyncs.
pub fn compact_git_journal_when_due(
    state_root: &Path,
    cwd: &Path,
    now: std::time::SystemTime,
    overdue: bool,
    above: usize,
    bound: &wal::PassBound,
) -> Result<Option<GitCompacted>, FactError> {
    let main = main_checkout_of(cwd);
    let Some((_, repo)) = open(state_root, cwd, &main, Door::Read)? else {
        return Ok(None);
    };
    let due = match std::fs::symlink_metadata(repo.common_dir().join("fgos/git")) {
        Ok(_) => {
            overdue
                || Wal::open_existing(repo.common_dir(), wal::OsFileSystem)
                    .and_then(|journal| journal.retained_entry_count())
                    .map_err(plain)?
                    > above
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(plain(error)),
    };
    if !due {
        return Ok(None);
    }
    compact_git_journal(state_root, cwd, now, false, bound).map(Some)
}

fn kept_text(kept: &Kept) -> String {
    let authority = AUTHORITY_MISMATCH_CAUSES.contains(&kept.cause.as_str());
    let writer = kept.writer.as_deref().unwrap_or("");
    let settled_by = if kept.cause == "remote-authority-mismatch" {
        ", and the next event sync settles it"
    } else {
        ""
    };
    let only = if authority {
        let writer_clause = if writer.is_empty() {
            String::new()
        } else {
            format!(" {writer}")
        };
        if kept.cause == "land-authority-mismatch" && kept.dead {
            format!("; only its writer{writer_clause} can recover an attempted Land")
        } else {
            let confirm_id = if writer.is_empty() { "<id>" } else { writer };
            format!(
                "; only its writer{writer_clause} (alive or not provably dead) or, once it is gone, `fgos git recover` can recover it{settled_by}, or the owner can confirm it dead with `fgos git recover --confirm-writer-dead {confirm_id}`"
            )
        }
    } else {
        String::new()
    };
    format!("{} ({}{only})", kept.operation_id, kept.cause)
}

/// Recovers every interrupted Land, ScopedCommit and remote transfer of the repository `cwd` sits in, under each
/// kind's own locks. A chain that was attempted is recovered only by the writer that started it, so the caller's
/// writer is asked for the main checkout's `.fgos` directory, once, and only when something is pending. Nothing is
/// merged, re-published or deleted. `writer_is_dead` is the caller's positive proof that a writer session is gone
/// and nothing live holds it; a writer it cannot prove dead (unknown included) keeps its chains.
pub fn recover_git_operations(
    state_root: &Path,
    cwd: &Path,
    writer_for: &dyn Fn(&Path) -> String,
    writer_is_dead: &dyn Fn(&str) -> bool,
) -> Result<GitRecovered, FactError> {
    let main = main_checkout_of(cwd);
    let Some((driver, repo)) = open(state_root, cwd, &main, Door::Write)? else {
        return Ok(recovered(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            None,
        ));
    };
    let operations: Vec<Value> = pending(&driver, &repo)?
        .into_iter()
        .filter(|operation| {
            operation["kind"]
                .as_str()
                .is_some_and(|kind| RECOVERABLE_KINDS.contains(&kind))
                || is_main_checkout_catch_up(operation, &repo)
        })
        .collect();
    let mut settled = Vec::new();
    let mut settled_messages = Vec::new();
    let mut kept = Vec::new();
    let writer = std::cell::OnceCell::new();
    let own_writer = || {
        writer
            .get_or_init(|| writer_for(&plain_path(repo.trusted_main_root()).join(".fgos")))
            .clone()
    };
    if !operations.is_empty() {
        let caller_writer = own_writer();
        for operation in &operations {
            let id = operation["operationId"].as_str().unwrap_or_default();
            let chain_writer = operation["intent"]["writerIdentity"]
                .as_str()
                .unwrap_or_default();
            // The worktree repair itself has no writer check, so another writer's worktree chain is
            // settled only on proof that the writer is dead.
            let other_writer = !chain_writer.is_empty() && chain_writer != caller_writer;
            if other_writer
                && operation["kind"]
                    .as_str()
                    .is_some_and(|kind| WORKTREE_KINDS.contains(&kind))
                && !writer_proven_dead(repo.common_dir(), id, chain_writer, writer_is_dead)
            {
                kept.push(Kept {
                    operation_id: id.to_owned(),
                    cause: "worktree-writer-not-proven-dead".to_owned(),
                    writer: Some(chain_writer.to_owned()),
                    dead: false,
                });
                continue;
            }
            let attempt = settle_pending_chain(
                &driver,
                &repo,
                Vec::new(),
                id,
                chain_writer,
                &caller_writer,
                writer_is_dead,
            );
            let dead = attempt.dead;
            match attempt.result {
                Ok(_) => {
                    settled.push(id.to_owned());
                    if dead {
                        settled_messages.push(format!(
                            "{id} (recovered by {caller_writer} for dead writer {chain_writer})"
                        ));
                    } else {
                        settled_messages.push(id.to_owned());
                    }
                }
                Err(error) => kept.push(Kept {
                    operation_id: id.to_owned(),
                    cause: error.cause,
                    writer: operation["intent"]["writerIdentity"]
                        .as_str()
                        .map(str::to_owned),
                    dead,
                }),
            }
        }
    }
    let (freed, _) = free_retained_land(&driver, &repo, &own_writer, writer_is_dead, &mut kept)?;
    Ok(recovered(
        settled,
        settled_messages,
        freed,
        kept,
        merge_head(&driver, &repo),
    ))
}

/// What settling one pending chain found: whether its writer is proven dead (another writer than the caller, and
/// `writer_is_dead` holds) and the driver's answer.
pub(crate) struct ChainSettle {
    pub dead: bool,
    pub result: Result<Value, OperationError>,
}

/// The one proof that the writer of chain `id` is gone: `identity_proof` holds for the writer (Identity knows the
/// session is dead), or the process facts recorded when the chain began are judged `Dead` (pid gone, start time
/// changed, other boot). An `Alive` or `Unknown` judgement, a chain with no recorded facts, and a chain that has
/// an outcome are never process proof. Every settle path of a pending chain (`recover`, a land's catch-up) takes
/// its `writer_is_dead` from here; the release of a finished (retained) Land uses the Identity proof alone.
pub fn writer_proven_dead(
    common: &Path,
    id: &str,
    writer: &str,
    identity_proof: &dyn Fn(&str) -> bool,
) -> bool {
    identity_proof(writer) || wal::writer_process_dead(common, id)
}

/// The one door that settles a pending chain on behalf of the caller: a chain of the caller's own writer is settled
/// directly, a chain of another writer proven dead by `writer_is_dead` is settled as recovered by the caller, and a
/// chain of any other writer goes to the driver as the caller's own, which refuses it by its authority code. `held`
/// lends locks the caller already holds. `recover` and a land's catch-up both settle through here.
pub(crate) fn settle_pending_chain(
    driver: &GitDriver,
    repo: &RepoHandle,
    held: Vec<fgos_holder_lock::BorrowedHandle<'_>>,
    id: &str,
    chain_writer: &str,
    caller_writer: &str,
    writer_is_dead: &dyn Fn(&str) -> bool,
) -> ChainSettle {
    let is_other_writer = !chain_writer.is_empty() && chain_writer != caller_writer;
    let dead =
        is_other_writer && writer_proven_dead(repo.common_dir(), id, chain_writer, writer_is_dead);
    let authority = if dead {
        crate::recovery::RecoveryAuthority::recovered_by(chain_writer, caller_writer)
    } else {
        crate::recovery::RecoveryAuthority::direct(caller_writer)
    };
    ChainSettle {
        dead,
        result: driver.reconcile_settled_operation(repo, held, authority, id),
    }
}

/// The refusals of a candidate's own state that `free_retained_land` judges from the checkout itself.
const REFUSED_CANDIDATE_STATES: [&str; 3] = [
    "worktree-dirty-preserved",
    "worktree-delivery-unproven",
    "resource-recovery-required",
];

/// Releases the candidate worktree and pins of every finished Land chain the caller's writer started, the same
/// acknowledgement a land's own consumer gives; a chain whose checkout still reconciles loses its worktree and keeps
/// its pins. A finished chain of another writer loses only its worktree, and only when `writer_is_dead` proves that
/// writer gone; otherwise it is named with its writer and left alone. A chain still pending never appears in the
/// listing.
pub(crate) fn free_retained_land(
    driver: &GitDriver,
    repo: &RepoHandle,
    own_writer: &dyn Fn() -> String,
    writer_is_dead: &dyn Fn(&str) -> bool,
    kept: &mut Vec<Kept>,
) -> Result<(Vec<String>, JournalScan), FactError> {
    let listing = driver.list_retained_land(repo, crate::wal::WAL_SCAN_BOUND)?;
    let scan = JournalScan {
        entries: listing["journalEntries"].as_u64().unwrap_or(0),
        ms: listing["scanMs"].as_u64().unwrap_or(0),
    };
    let mut freed = Vec::new();
    for candidate in listing["candidates"].as_array().into_iter().flatten() {
        let id = candidate["operationId"].as_str().unwrap_or_default();
        let owner = candidate["writer"].as_str().unwrap_or_default();
        let writer = own_writer();
        let own = owner == writer;
        if !own && candidate["worktreePresent"] != true {
            continue;
        }
        let result = if own {
            driver.acknowledge_land(
                repo,
                &writer,
                id,
                "git-recover-retained",
                &wal::OsFileSystem,
            )
        } else {
            driver.release_dead_writer_land(
                repo,
                &writer,
                id,
                "git-recover-retained",
                writer_is_dead,
                &wal::OsFileSystem,
            )
        };
        let (cause, named) = match result {
            Ok(deferred) if deferred.is_empty() => {
                freed.push(id.to_owned());
                continue;
            }
            Ok(deferred) => (deferred.join("; "), None),
            Err(error) => (error.cause, (!own).then(|| owner.to_owned())),
        };
        // The writer's right to settle the chain is proven by now; a refusal that names the candidate's own
        // state is judged from that state, never left as a bare code.
        let cause = if REFUSED_CANDIDATE_STATES
            .iter()
            .any(|code| cause.contains(code))
        {
            match driver.reclaim_refused_land_candidate(repo, &writer, id, &cause) {
                Ok(CandidateReclaim::Freed) => {
                    freed.push(id.to_owned());
                    continue;
                }
                Ok(CandidateReclaim::Kept(note)) => note,
                Err(error) => format!("{cause}; reclaim failed: {}", error.cause),
            }
        } else {
            cause
        };
        kept.push(Kept {
            operation_id: id.to_owned(),
            cause,
            writer: named,
            dead: false,
        });
    }
    Ok((freed, scan))
}

/// What one pass over the finished Land chains an earlier land left behind did: the operations whose candidate
/// worktree was released, and the ones kept with why.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RetainedFreed {
    pub freed: Vec<String>,
    pub kept: Vec<(String, String)>,
    /// What the journal scan behind the listing saw and how long it took.
    pub scan: JournalScan,
}

/// The journal entries one scan read and the milliseconds it took (monotonic).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct JournalScan {
    pub entries: u64,
    pub ms: u64,
}

impl GitDriver {
    /// The land door's closing step: frees every finished Land chain whose writer is `own_writer`, or another
    /// writer `writer_is_dead` proves gone, with the same rules and the same function `recover` uses. A chain of
    /// a writer not proven dead is named and left alone. `Err` is the cause the listing could not be read.
    pub fn free_retained_land_chains(
        &self,
        repo: &RepoHandle,
        own_writer: &str,
        writer_is_dead: &dyn Fn(&str) -> bool,
    ) -> Result<RetainedFreed, String> {
        let mut kept = Vec::new();
        let (freed, scan) = free_retained_land(
            self,
            repo,
            &|| own_writer.to_owned(),
            writer_is_dead,
            &mut kept,
        )
        .map_err(|error| error.cause().to_owned())?;
        Ok(RetainedFreed {
            scan,
            freed,
            kept: kept
                .into_iter()
                .map(|k| (k.operation_id, k.cause))
                .collect(),
        })
    }
}

/// A main-checkout catch-up journals as `RefUpdate` under its own binding; it is settled here too, since no other
/// door recovers it.
fn is_main_checkout_catch_up(operation: &Value, repo: &RepoHandle) -> bool {
    operation["repoIdentity"].as_str().is_some_and(|identity| {
        crate::land::catch_up_binding(identity, repo)
            .is_ok_and(|binding| operation["intent"]["authorityBinding"] == binding.as_str())
    })
}

fn recovered(
    settled: Vec<String>,
    settled_messages: Vec<String>,
    freed: Vec<String>,
    kept: Vec<Kept>,
    merge: Option<String>,
) -> GitRecovered {
    let message = if settled.is_empty() && freed.is_empty() && kept.is_empty() {
        "no interrupted Land, ScopedCommit, remote transfer or worktree operation".to_owned()
    } else {
        let mut parts = Vec::new();
        if !settled_messages.is_empty() {
            parts.push(format!(
                "recovered interrupted Git operations: {}",
                settled_messages.join(", ")
            ));
        }
        if !freed.is_empty() {
            parts.push(format!(
                "released retained Land candidates: {}",
                freed.join(", ")
            ));
        }
        if !kept.is_empty() {
            parts.push(format!(
                "warning: Git operations kept for recovery: {}",
                kept.iter().map(kept_text).collect::<Vec<_>>().join("; ")
            ));
        }
        parts.join("; ")
    };
    GitRecovered {
        recovered: settled,
        freed,
        kept,
        message,
        next: merge
            .as_ref()
            .map(|sha| format!("fgos main-checkout-reset --sha {sha} --confirm")),
        merge_in_progress: merge,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(id: &str, cause: &str, writer: &str) -> Kept {
        Kept {
            operation_id: id.to_owned(),
            cause: cause.to_owned(),
            writer: Some(writer.to_owned()),
            dead: false,
        }
    }

    #[test]
    fn nothing_to_recover_says_so_and_a_merge_names_the_command_that_ends_it() {
        let nothing = recovered(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None);
        assert_eq!(
            nothing.message,
            "no interrupted Land, ScopedCommit, remote transfer or worktree operation"
        );
        assert_eq!((nothing.merge_in_progress, nothing.next), (None, None));
        let merging = recovered(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Some("abc123".to_owned()),
        );
        assert_eq!(merging.merge_in_progress.as_deref(), Some("abc123"));
        assert_eq!(
            merging.next.as_deref(),
            Some("fgos main-checkout-reset --sha abc123 --confirm")
        );
    }

    #[test]
    fn a_kept_operation_names_its_cause_and_the_writer_only_when_authority_is_the_cause() {
        let message = recovered(
            vec!["done-1".to_owned()],
            vec!["done-1".to_owned()],
            Vec::new(),
            vec![
                kept("land-1", "land-authority-mismatch", "w-a"),
                kept("push-1", "remote-authority-mismatch", "w-b"),
                kept("commit-1", "checkout-custody-busy", "w-c"),
            ],
            None,
        )
        .message;
        assert_eq!(
            message,
            "recovered interrupted Git operations: done-1; warning: Git operations kept for recovery: \
             land-1 (land-authority-mismatch; only its writer w-a (alive or not provably dead) or, once it is gone, `fgos git recover` can recover it, or the owner can confirm it dead with `fgos git recover --confirm-writer-dead w-a`); \
             push-1 (remote-authority-mismatch; only its writer w-b (alive or not provably dead) or, once it is gone, `fgos git recover` can recover it, and the next event sync settles it, or the owner can confirm it dead with `fgos git recover --confirm-writer-dead w-b`); \
             commit-1 (checkout-custody-busy)"
        );
        assert_eq!(
            kept_text(&Kept {
                operation_id: "c-1".to_owned(),
                cause: "commit-authority-mismatch".to_owned(),
                writer: None,
                dead: false,
            }),
            "c-1 (commit-authority-mismatch; only its writer (alive or not provably dead) or, once it is gone, `fgos git recover` can recover it, or the owner can confirm it dead with `fgos git recover --confirm-writer-dead <id>`)"
        );
    }
}

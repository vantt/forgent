//! The Git rows of `fgos doctor`, the Node-and-Git floor row, the hooks row and the four Git fixes. Every fact
//! comes from `fgos-git` (`repository_facts`, `incidents`, RepositoryConfig, `common_dir_identity`) or, for the
//! store's recorded identity and the machine id, from `fgos-store`; this file only turns them into the
//! sentences a row says. Rows judge readiness: open incidents are `fgos git status` and `fgos git recover`, which
//! `git-incidents` points to.

use super::{Rows, Run};
use crate::wiring::events::resolve_message;
use crate::wiring::git_incidents::describe_operation_error as describe;
use crate::wiring::git_incidents::writer_is_dead;
use fgos_config::store::StoreConfig;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome, RowResult, Status};
use fgos_git::common_dir_identity::{self, IdentityError};
use fgos_git::incidents::{pending_writers, writer_proven_dead, FactError, JournalFacts};
use fgos_git::repository_facts::{inspect_repository, Inspection, RepositoryFacts};
use fgos_git::wal::{
    writer_process_live, OperationKind, OsFileSystem, Outcome, Wal, WAL_SCAN_BOUND,
};
use fgos_git::{
    granted_fetch_mappings, publication_fetch_mappings, GitDriver, Inspect, RepositoryConfig,
    ResolveRepo,
};
use fgos_store_core::error::{Error as StoreError, ErrorCode};
use fgos_store_open::{refspec, Layout, Record, ResolveError};
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};

/// The row and the fix of the Git common directory's identity.
const IDENTITY: &str = "git-common-dir-identity";

pub const ROW_IDS: &[&str] = &[
    "node-version-and-git",
    "main-checkout-hook-wired",
    IDENTITY,
    "git-component-compatible",
    "git-repository-config",
    "git-operation-journal",
    "git-incidents",
];
pub const FIX_IDS: &[&str] = &[
    "git-driver-directories",
    IDENTITY,
    "git-wal-dir",
    "git-publication-refspecs",
];

pub const GROUP: Rows = Rows {
    rows: ROW_IDS,
    fixes: FIX_IDS,
    judge: judge_rows,
    fix: run_fixes,
};

/// The group's rows over one run: the repository is inspected once for all of them.
fn judge_rows(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    let run = Run::new(root);
    ids.iter()
        .map(|id| {
            timed(|| RowOutcome::Judged(judge(&run, id).expect("the group asked for its own row")))
        })
        .collect()
}

fn run_fixes(root: &Path, ids: &[&str]) -> Vec<FixResult> {
    let run = Run::new(root);
    ids.iter()
        .map(|id| fix(&run, id).expect("the group asked for its own fix"))
        .collect()
}

const NO_REMOTE_FIX: &str = "git remote add origin <url> && fgos doctor --fix";
const TRANSPORT_REMEDY: &str = "For actions/checkout use persist-credentials: false, remove its repo-local http.<url>.extraheader, and configure a trusted global credential helper or GIT_CONFIG_GLOBAL-level setting. Doctor never moves credentials automatically.";
/// A project's own `.githooks/pre-commit` is fgOS's guard when it carries this name (the guard's own header).
const GUARD_MARKER: &str = "str65-worktree-isolation-enforcement";
/// The contract versions the Git row requires of the components built into this release.
const REQUIRED_CONTRACTS: [(&str, u64); 3] = [("gitPort", 1), ("receipt", 1), ("walRecord", 1)];
const RETENTION_CHAINS: u64 = 64;
const RETENTION_DAYS: f64 = 7.0;
/// The doctor warns once the ledger has this many days or fewer before a scan reaches its bound.
const LEDGER_DAYS_LEFT_WARN: u64 = 30;

/// What one run knows about the repository: the driver, the remote the project publishes to and its inspection.
pub struct Context {
    driver: GitDriver,
    root: PathBuf,
    remote: String,
    inspection: Inspection,
}

pub type Cache = OnceCell<Result<Context, String>>;

fn describe_fact(error: &FactError) -> String {
    match error {
        FactError::Operation(error) => describe(error),
        FactError::Plain(text) => text.clone(),
    }
}

/// The remote the project publishes to. A refused config file is the rows' failure (every Git fact starts here);
/// a value of the `store` section that breaks its own rules is the Store rows' business.
fn project_remote(root: &Path) -> Result<String, String> {
    use fgos_config::store::ReadError;
    if let Some(refusal) = super::project_root_refusal(root) {
        return Err(refusal.to_owned());
    }
    match StoreConfig::read_project(root, |key| std::env::var(key).ok(), true) {
        Ok(config) => Ok(config.remote),
        Err(ReadError::Invalid(_)) => Ok("origin".to_owned()),
        Err(error) => Err(super::config_read_text(error)),
    }
}

fn build_context(root: &Path, state_root: &Path) -> Result<Context, String> {
    let remote = project_remote(root)?;
    let driver = GitDriver::new(state_root).map_err(|e| describe(&e))?;
    let inspection =
        inspect_repository(&driver, root, root, &remote).map_err(|e| describe_fact(&e))?;
    Ok(Context {
        driver,
        root: root.to_path_buf(),
        remote,
        inspection,
    })
}

impl Run<'_> {
    /// The run's one inspection of the repository; a failure is remembered with its message.
    pub fn git(&self) -> Result<&Context, &str> {
        self.git
            .get_or_init(|| build_context(self.root, &self.state_root))
            .as_ref()
            .map_err(String::as_str)
    }
}

fn result(passed: bool, message: impl Into<String>, detail: Option<Value>) -> RowResult {
    RowResult {
        elapsed_ms: None,
        passed,
        status: None,
        message: Some(message.into()),
        fix_command: None,
        detail,
    }
}

/// A row is its problems joined into one sentence, or its passing text; the facts it judged go under detail.
fn row(problems: Vec<Option<String>>, ok: String, detail: Value) -> RowResult {
    let found: Vec<String> = problems.into_iter().flatten().collect();
    if found.is_empty() {
        result(true, ok, Some(detail))
    } else {
        result(false, found.join("; "), Some(detail))
    }
}

fn when(condition: bool, message: impl FnOnce() -> String) -> Option<String> {
    condition.then(message)
}

/// Whether the contract versions of the components in this release are the ones the row requires.
fn contracts_compatible(contracts: &Value) -> bool {
    REQUIRED_CONTRACTS
        .iter()
        .all(|(key, version)| contracts[key] == json!(version))
}

fn component_compatible(facts: &Inspection) -> RowResult {
    let floor = match facts {
        Inspection::NotARepository { floor } => floor,
        Inspection::Repository(found) => &found.floor,
    };
    let contracts = fgos_git::contract_versions();
    let detail = json!({
        "versions": {"git": fgos_git::VERSION, "contracts": contracts},
        "floor": floor,
    });
    let ok = match facts {
        Inspection::NotARepository { .. } => {
            "the Git addon, its contracts and the Git feature floor are compatible".to_owned()
        }
        Inspection::Repository(found) => {
            format!(
                "info: {}: {}; {}",
                found.common_dir, found.layout, found.durability
            )
        }
    };
    row(
        vec![when(
            !(contracts_compatible(&contracts) && floor.supported),
            || {
                "the Git addon, its contract versions or the Git feature floor do not match this release; upgrade the active release or its Git binary".to_owned()
            },
        )],
        ok,
        detail,
    )
}

fn repository(context: &Context) -> Option<&RepositoryFacts> {
    match &context.inspection {
        Inspection::Repository(found) => Some(found),
        Inspection::NotARepository { .. } => None,
    }
}

/// Whether `origin` carries an obsolete legacy fetch mapping, asked about `origin` itself; a configured remote that is
/// `origin` is the facts' own answer and not asked twice.
fn origin_obsolete(context: &Context) -> Result<bool, String> {
    if context.remote == "origin" {
        return Ok(false);
    }
    match inspect_repository(&context.driver, &context.root, &context.root, "origin")
        .map_err(|e| describe_fact(&e))?
    {
        Inspection::Repository(origin) => Ok(origin.obsolete_fetch_mapping),
        Inspection::NotARepository { .. } => Ok(false),
    }
}

/// What the recorded approval of a remote's mirror fetch mappings says about that remote now.
#[derive(Debug, PartialEq)]
enum MappingRecord {
    /// It names the remote's URL and every wanted mapping.
    Current,
    /// There is none, or it lacks a wanted mapping: the fix records it again.
    Incomplete,
    /// It names another URL, whatever else it lacks: a person decides, and the fix never approves it.
    RemoteChanged,
}

/// Judges the record from the Git journal and the remote as they are now. The URL is compared before the mappings,
/// so an incomplete record of another URL is never taken for one the fix may write again.
fn mapping_record(context: &Context, remote: &str) -> Result<MappingRecord, String> {
    let ResolveRepo::Repository(repo) = context
        .driver
        .resolve_repo(&context.root, &context.root)
        .map_err(|e| describe(&e))?
    else {
        return Ok(MappingRecord::Current);
    };
    let url = || {
        context
            .driver
            .remote_url(&repo, remote)
            .map_err(|e| describe(&e))
    };
    let record = match context.driver.fetch_mapping_provenance(&repo, remote) {
        // Approvals nothing can order name no current one. Recording an ordered one is the repair only while
        // every one of them names the remote's present URL.
        Err(e) if e.cause == "fetch-provenance-order-unknown" => {
            let now = url()?;
            let moved = approved_urls(repo.common_dir(), remote)?
                .iter()
                .any(|approved| *approved != now);
            return Ok(if moved {
                MappingRecord::RemoteChanged
            } else {
                MappingRecord::Incomplete
            });
        }
        other => other.map_err(|e| describe(&e))?,
    };
    let Some(record) = record else {
        return Ok(MappingRecord::Incomplete);
    };
    if record.remote_url != url()? {
        return Ok(MappingRecord::RemoteChanged);
    }
    let complete = publication_fetch_mappings(remote)
        .map_err(|e| describe(&e))?
        .iter()
        .all(|wanted| record.refspecs.contains(wanted));
    Ok(if complete {
        MappingRecord::Current
    } else {
        MappingRecord::Incomplete
    })
}

/// The URL of every approved config change of `remote` the journal retains.
fn approved_urls(common: &Path, remote: &str) -> Result<Vec<String>, String> {
    let journal = Wal::open_existing(common, OsFileSystem).map_err(|e| e.to_string())?;
    Ok(journal
        .retained(WAL_SCAN_BOUND)
        .map_err(|e| e.to_string())?
        .iter()
        .filter(|chain| {
            matches!(
                chain.outcome(),
                Some(Outcome::ConfigApproved)
                    | Some(Outcome::Transfer {
                        acknowledged: true,
                        unknown: false,
                        ..
                    })
            )
        })
        .filter_map(|chain| match &chain.intent().kind {
            OperationKind::ConfigChange(change) if change.remote == remote => {
                Some(change.url.clone())
            }
            _ => None,
        })
        .collect())
}

/// The store's own line for a moved remote, `<code>: <text>`; the row and the fix both print it.
fn remote_changed() -> String {
    StoreError::new(ErrorCode::StoreRemoteChanged, refspec::REMOTE_URL_CHANGED).to_string()
}

/// What is wrong with the Store's Git mappings: an unsafe publication refspec, a missing mapping provenance,
/// a remote that moved since setup. Facts that cannot be read are the Store rows' own failure.
fn store_mapping_problems(run: &Run) -> Vec<String> {
    let Ok(context) = run.store() else {
        return Vec::new();
    };
    let facts = context.facts();
    let strings = |key: &str| -> Vec<&str> {
        facts[key]
            .as_array()
            .map(|all| all.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    };
    let overlaps = |refspec: &str, namespaces: &[&str]| -> bool {
        if refspec.starts_with('^') {
            return false;
        }
        let source = refspec
            .trim_start_matches('+')
            .split(':')
            .next()
            .unwrap_or_default();
        namespaces.iter().any(|namespace| match source.find('*') {
            None => source == *namespace || source.starts_with(&format!("{namespace}/")),
            Some(star) => {
                let prefix = &source[..star];
                namespace.starts_with(prefix) || prefix.starts_with(&format!("{namespace}/"))
            }
        })
    };
    if strings("pushRefspecs")
        .iter()
        .any(|r| overlaps(r, &["refs/fgos"]))
        || strings("fetchRefspecs")
            .iter()
            .any(|r| overlaps(r, &["refs/fgos/local-events", "refs/fgos/branch-events"]))
    {
        return vec![
            "unsafe publication refspec: push mappings or local/branch namespace fetch".into(),
        ];
    }
    if !context.remote_configured() {
        return Vec::new();
    }
    match run
        .git()
        .map_err(str::to_owned)
        .and_then(|context| mapping_record(context, &context.remote))
    {
        Ok(MappingRecord::Current) => Vec::new(),
        Ok(MappingRecord::Incomplete) => {
            vec![
                StoreError::new(ErrorCode::StoreRefspecMissing, refspec::MAPPINGS_UNRECORDED)
                    .to_string(),
            ]
        }
        Ok(MappingRecord::RemoteChanged) => vec![remote_changed()],
        Err(message) => vec![message],
    }
}

fn repository_config(run: &Run, context: &Context, facts: &RepositoryFacts) -> RowResult {
    let keys = &facts.untrusted_transport_config;
    let obsolete =
        match origin_obsolete(context).map(|origin| facts.obsolete_fetch_mapping || origin) {
            Ok(obsolete) => obsolete,
            Err(message) => return result(false, message, None),
        };
    let has_remote = run.store().map_or(true, |store| store.remote_configured());
    let missing_mapping = has_remote
        && granted_fetch_mappings(&context.remote)
            .map(|wanted| wanted.iter().any(|w| !facts.fetch_refspecs.contains(w)))
            .unwrap_or(true);
    let mut problems = vec![
        when(!keys.is_empty(), || {
            format!(
                "repository-transport-config-untrusted: {}; Publication/Remote transfers refuse these settings. {TRANSPORT_REMEDY}",
                keys.join(", ")
            )
        }),
        when(missing_mapping, || refspec::MAPPING_MISSING.to_owned()),
        when(obsolete, || {
            "obsolete exact legacy mapping breaks plain fetch when the remote has no refs/fgos/legacy; run fgos doctor --fix (git-publication-refspecs)".to_owned()
        }),
        when(!facts.reserved_legacy_refs.is_empty(), || {
            format!(
                "reserved legacy mirror refs detected: {}; inspect and remove the foreign refs at their source and these mirrors",
                facts.reserved_legacy_refs.join(", ")
            )
        }),
    ];
    problems.extend(store_mapping_problems(run).into_iter().map(Some));
    let judged = row(
        problems,
        "repository transport settings and fetch mappings are as fgOS expects".to_owned(),
        json!({"fetchRefspecs": facts.fetch_refspecs, "untrustedTransportConfig": keys, "reservedLegacyRefs": facts.reserved_legacy_refs}),
    );
    // Nothing to fetch from: the mappings are installed once a remote exists, so a local-only project is not red for it.
    if has_remote || !judged.passed {
        return judged;
    }
    RowResult {
        elapsed_ms: None,
        status: Some(Status::Skip),
        fix_command: Some(NO_REMOTE_FIX.to_owned()),
        message: Some(format!(
            "no Git remote \"{}\" configured, so there is no fetch mapping to install; add one when the project has a remote",
            context.remote
        )),
        ..judged
    }
}

/// The pending chains nothing can decide: no operation lock is held and no recorded writer process is alive (a live
/// writer or an in-flight operation is no incident), the recorded process is not judged dead, and Identity has no
/// entry for the writer. Each is `(operation id, writer)`.
fn undecided_pending_writers(run: &Run, facts: &RepositoryFacts) -> Vec<(String, String)> {
    if facts.journal.pending_count == 0 {
        return Vec::new();
    }
    let Ok(pending) = pending_writers(&run.state_root, run.root) else {
        return Vec::new();
    };
    let identity_dead = writer_is_dead(&run.state_root);
    let held = fgos_identity::directory::list(
        &run.state_root,
        None,
        false,
        &fgos_process::facts::judge_here,
        None,
    )
    .map(|listed| listed.sessions)
    .unwrap_or_default();
    let common = Path::new(&facts.common_dir);
    pending
        .into_iter()
        .filter(|(id, writer)| {
            !held.iter().any(|session| &session.id == writer)
                && !writer_process_live(common, id)
                && !writer_proven_dead(common, id, writer, &identity_dead)
        })
        .collect()
}

/// One warning per undecided chain: it names the operation, its writer and the owner's one command.
fn undecided_writer_warnings(undecided: &[(String, String)]) -> Vec<String> {
    undecided
        .iter()
        .map(|(id, writer)| {
            format!("warning: pending Git operation {id} of writer {writer} cannot be proven dead; once that writer is gone for certain, run `fgos git recover --confirm-writer-dead {writer}`")
        })
        .collect()
}

fn operation_journal(run: &Run, facts: &RepositoryFacts) -> RowResult {
    let journal = &facts.journal;
    let fence_missing = journal.initialized && !facts.activation_fence;
    // Without the fence no `fgos` fix can help: opening a missing WAL needs it, and a WAL that exists refuses every
    // write without it. Only an activation places it, so the row's command is `fgctl upgrade` for a project that was
    // activated and already has a WAL, and `fgctl init` for one with no activation record (`upgrade` has no release
    // to move there) or no WAL.
    let activated = fgos_host_runtime::activation::ready_activation(run.root).is_some();
    let activation_command =
        (!facts.activation_fence).then_some(if journal.initialized && activated {
            "fgctl upgrade"
        } else {
            "fgctl init"
        });
    // Every WAL-writing door refuses without the controller's activation fence, so a WAL without it is a hard stop.
    let mut verdict = row(
        vec![
            when(fence_missing, || {
                if activated {
                    "git-fence-missing: the Git WAL exists but the controller activation fence does not, so every Git write refuses; run `fgctl upgrade` for the active release (it places the fence)".to_owned()
                } else {
                    "git-fence-missing: the Git WAL exists but the controller activation fence does not, so every Git write refuses, and this project has no activation yet; run `fgctl init` first (it activates a release and places the fence)".to_owned()
                }
            }),
            when(!journal.initialized, || {
                if facts.activation_fence {
                    "the Git WAL is not initialized; run `fgos doctor --fix` (git-wal-dir)"
                        .to_owned()
                } else {
                    // The fix opens the WAL, and opening it needs the fence: only an activation places it.
                    "the Git WAL is not initialized and the controller activation fence is missing, so `fgos doctor --fix` cannot create it; run `fgctl init` (or `fgctl upgrade`) in this project to place the fence".to_owned()
                }
            }),
            when(journal.initialized && !journal.complete, || {
                "the Git WAL listing is incomplete; inspect it with `fgos git status`".to_owned()
            }),
            when(!journal.errors.is_empty(), || {
                format!(
                    "{} Git WAL error(s); inspect them with `fgos git status`",
                    journal.errors.len()
                )
            }),
        ],
        "the Git WAL is readable".to_owned(),
        json!({"journal": journal}),
    );
    if let Some(command) = activation_command {
        verdict.fix_command = Some(command.to_owned());
    }
    let undecided = undecided_pending_writers(run, facts);
    if verdict.passed && !undecided.is_empty() {
        verdict.status = Some(Status::Warn);
        verdict.message = Some(undecided_writer_warnings(&undecided).join("; "));
        verdict.detail = Some(json!({
            "journal": journal,
            "undecidedWriters": undecided
                .iter()
                .map(|(id, writer)| json!({"operationId": id, "writer": writer}))
                .collect::<Vec<_>>(),
        }));
    }
    verdict
}

/// The journal row's retention sentence: pure, so the row's thresholds are testable without a repository.
/// Finished chains no door compacts yet stay on disk: their count and oldest age show one kind growing unbounded.
fn retention_note(journal: &JournalFacts, now_ms: u64) -> Option<String> {
    let chains = journal.retained_chains as u64;
    let days = journal
        .oldest_retained_at_ms
        .map(|at| now_ms.saturating_sub(at) as f64 / 86_400_000.0);
    let kib = journal.retained_bytes.div_ceil(1024);
    let age = days.map_or_else(|| "age unknown".to_owned(), |d| format!("{d:.1} days"));
    let facts = format!("{chains} finished Git operation(s) retained ({kib} KiB, oldest {age})");
    if journal.ledger_capacity_warning {
        return Some(format!(
            "warning: the Git WAL id ledger is at capacity ({}); `fgos git compact` drains finished Worktree and Refs chains and archives old ledger entries (remote-transfer receipts after 6 hours, others after 30 days)",
            ledger_sentence(journal).unwrap_or_else(|| "size unknown".to_owned())
        ));
    }
    if journal
        .ledger_days_left
        .is_some_and(|left| left <= LEDGER_DAYS_LEFT_WARN)
    {
        return Some(format!(
            "warning: {}; `fgos git compact` drains finished Worktree and Refs chains and archives old ledger entries (remote-transfer receipts after 6 hours, others after 30 days)",
            ledger_sentence(journal).unwrap_or_default()
        ));
    }
    if chains == 0 {
        return None;
    }
    Some(
        if chains > RETENTION_CHAINS || days.is_some_and(|d| d > RETENTION_DAYS) {
            format!("warning: {facts}, past {RETENTION_CHAINS} operations or {} days; `fgos git compact` drains finished Worktree and Refs chains and archives old ledger entries (remote-transfer receipts after 6 hours, others after 30 days)", RETENTION_DAYS as u64)
        } else {
            format!("info: {facts}")
        },
    )
}

/// The ledger's size and the days left before a journal scan reaches its bound, when the ledger holds entries.
fn ledger_sentence(journal: &JournalFacts) -> Option<String> {
    if journal.ledger_entries == 0 {
        return None;
    }
    let kib = journal.ledger_bytes.unwrap_or(0).div_ceil(1024);
    let left = journal.ledger_days_left.map_or_else(String::new, |days| {
        format!(", about {days} days left before a scan reaches its bound")
    });
    Some(format!(
        "Git WAL id ledger: {} entries, {kib} KiB{left}",
        journal.ledger_entries
    ))
}

/// The commit a merge in the checkout stopped at, or none when no merge is in progress or it cannot be read.
fn merge_head(context: &Context) -> Option<String> {
    let ResolveRepo::Repository(repo) = context
        .driver
        .resolve_repo(&context.root, &context.root)
        .ok()?
    else {
        return None;
    };
    context
        .driver
        .resolve_commit_ref(&repo, "MERGE_HEAD")
        .ok()
        .flatten()
        .map(|oid| oid.as_str().to_owned())
}

fn incidents(context: &Context, facts: &RepositoryFacts, now_ms: u64) -> RowResult {
    incidents_of(
        &facts.journal,
        &facts.native_locks,
        merge_head(context).as_deref(),
        now_ms,
    )
}

/// The git-incidents pointer over what it reads: the journal, the native locks and the merge head. Pure; it never fails.
fn incidents_of(
    journal: &JournalFacts,
    native_locks: &[String],
    merge: Option<&str>,
    now_ms: u64,
) -> RowResult {
    let note = retention_note(journal, now_ms);
    let mut open = Vec::new();
    if journal.pending_count > 0 {
        open.push(format!(
            "{} pending Git operation(s)",
            journal.pending_count
        ));
    }
    if !native_locks.is_empty() {
        open.push(format!("{} native lock(s)", native_locks.len()));
    }
    if merge.is_some() {
        open.push("a merge in progress".to_owned());
    }
    let ledger = ledger_sentence(journal);
    let retention = note
        .filter(|note| note.starts_with("warning:"))
        .map_or_else(String::new, |note| format!("; {note}"));
    // The ledger line is always shown; a warning already names it.
    let retention = match &ledger {
        Some(sentence) if !retention.contains("Git WAL id ledger") => {
            format!("{retention}; {sentence}")
        }
        _ => retention,
    };
    let message = if open.is_empty() {
        format!("no pending Git operation, native lock or merge in progress; worktree and retained-Land findings: `fgos git status`{retention}")
    } else {
        format!(
            "warning: {}; run `fgos git status` (`fgos git recover` settles interrupted operations){retention}",
            open.join(", ")
        )
    };
    result(
        true,
        message,
        Some(
            json!({"pendingCount": journal.pending_count, "nativeLocks": native_locks.len(), "mergeInProgress": merge}),
        ),
    )
}

/// The Git floor: the Git binary the driver runs is there and meets the floor. The Node half of the row is judged
/// by the owner that composes the report, from the version the bridge's Node reports (`NativeOwner::judge_rows`):
/// this module starts no Node process.
fn node_and_git(run: &Run) -> RowResult {
    let floor = match run.git() {
        Ok(context) => match &context.inspection {
            Inspection::NotARepository { floor } => floor,
            Inspection::Repository(found) => &found.floor,
        },
        Err(message) => return result(false, format!("git not available: {message}"), None),
    };
    if floor.version.is_empty() {
        return result(
            false,
            "git not available: fgos-git found no Git binary",
            None,
        );
    }
    result(true, "git available", None)
}

/// The row of `main-checkout-hook-wired`: it applies only to a project whose `.githooks/pre-commit` is fgOS's own
/// guard; any other project's hooks directory is its own business and never fails here.
fn hook_wired(run: &Run) -> RowResult {
    let owned = run.root.join(".githooks");
    if !owned.exists() {
        return result(
            true,
            "not applicable -- this project ships no .githooks/ directory",
            None,
        );
    }
    let ships_guard = std::fs::read_to_string(owned.join("pre-commit"))
        .is_ok_and(|text| text.contains(GUARD_MARKER));
    if !ships_guard {
        return result(
            true,
            "not applicable -- this project's .githooks/pre-commit is not fgOS's guard",
            None,
        );
    }
    let wired = run.git().ok().is_some_and(|context| {
        let Ok(ResolveRepo::Repository(repo)) =
            context.driver.resolve_repo(&context.root, &context.root)
        else {
            return false;
        };
        let owned = repo.trusted_main_root().join(".githooks");
        context
            .driver
            .inspect_hooks(&repo, &owned)
            .is_ok_and(|report| report.wired)
    });
    if wired {
        result(true, "core.hooksPath = .githooks — the hook checks the main-checkout kernel lock on every commit here (a fgOS child borrows it through its description)", None)
    } else {
        result(false, "core.hooksPath not wired to .githooks — commits here are NOT guarded against concurrent-writer clobbering (str65) — run npm run setup:hooks", None)
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// What the identity row and its fix both judge. The names are read directly, never through the repository
/// inspection, which fails on exactly the state this reports.
enum Identity {
    /// Nothing to repair: the row's passing sentence.
    Sound(String),
    /// The fix can repair it: `repair` takes these names.
    Repairable {
        problem: String,
        common: PathBuf,
        fgos_dir: PathBuf,
        names: Vec<String>,
    },
    /// The fix can change nothing: `step` is what a person does.
    Blocked { problem: String, step: String },
    /// The Git door did not open the repository, so nothing was read; the report names the repair as it does
    /// for every Git row.
    Unopened(String),
}

const IDENTITY_FIX: &str = "fgos doctor --fix --only git-common-dir-identity";
const FRESH_CLONE: &str = "make a fresh clone of this repository and work there";

fn blocked(problem: impl Into<String>, step: impl Into<String>) -> Identity {
    Identity::Blocked {
        problem: problem.into(),
        step: step.into(),
    }
}

fn unjudged(problem: String) -> Identity {
    blocked(problem, "correct what the row names, then run fgos doctor")
}

fn common_dir_identity_of(run: &Run) -> Identity {
    let resolved = fgos_store_open::resolve_repo(run.root, &run.state_root, run.root, false);
    if matches!(resolved, Err(ResolveError::NoRepository)) {
        return Identity::Sound("info: not a Git repository".to_owned());
    }
    // Only Linux keeps a record and compares these names: a macOS store records a volume UUID.
    if !cfg!(target_os = "linux") {
        return Identity::Sound("the repository identity is judged on Linux only".to_owned());
    }
    let repo = match resolved {
        Ok((_, repo)) => repo,
        Err(error) => return Identity::Unopened(resolve_message(&error)),
    };
    let common = repo.common_dir();
    let record_path = common.join("fgos/identity.json");
    let (counts, malformed) = match common_dir_identity::load(common) {
        Ok(record) => (record.is_some(), None),
        // The reader's text ends with the fix command, which does not help where the fix cannot act.
        Err(IdentityError::Malformed(text)) => {
            let why = text.split("; run:").next().unwrap_or(&text).to_owned();
            (false, Some(why))
        }
        Err(error) => {
            let path = record_path.display();
            return blocked(
                format!("the identity record {path} cannot be used: {error}"),
                format!("correct the owner, mode or link of {path} by hand"),
            );
        }
    };
    let layout = match Layout::new(common) {
        Ok(layout) => layout,
        Err(error) => return unjudged(error.to_string()),
    };
    let store = match Record::read(&layout) {
        Ok(store) => store,
        Err(error) => {
            return unjudged(format!(
                "the store identity {} cannot be read: {error}",
                layout.record().display()
            ));
        }
    };
    let journal = common_dir_identity::journal_names(common).map_err(|error| error.to_string());
    let present = match common_dir_identity::of_path(common) {
        Ok(present) => present,
        Err(error) => return unjudged(format!("{}: {error}", common.display())),
    };
    let mut names: Vec<String> = Vec::new();
    let stored = store.iter().map(|store| &store.common_dir_dev_ino);
    for name in stored.chain(journal.iter().flatten()) {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    let record_is_malformed = malformed.is_some();
    let problem = match malformed {
        Some(why) => {
            let recorded = if names.is_empty() {
                "nothing".to_owned()
            } else {
                names.join(", ")
            };
            format!("the identity record is malformed, so every write is refused: {why}; recorded {recorded}, present {present}")
        }
        None => {
            let mut refused: Vec<&str> = Vec::new();
            for name in &names {
                match common_dir_identity::accepts(common, name) {
                    Ok(true) => {}
                    Ok(false) => refused.push(name),
                    Err(error) => return unjudged(error.to_string()),
                }
            }
            if refused.is_empty() {
                return Identity::Sound(accepted(store.is_some(), counts, &journal));
            }
            format!(
                "repository identity mismatch at {}: recorded {}, present {present}",
                common.display(),
                refused.join(", ")
            )
        }
    };
    if let Err(error) = &journal {
        return blocked(
            format!("{problem}; the journal's names cannot be read: {error}"),
            format!("correct what this names: {error}; then run {IDENTITY_FIX}"),
        );
    }
    // Every name, not only a refused one: the repair refuses them all together.
    let inode = common_dir_identity::inode_of(&present);
    if names
        .iter()
        .any(|name| common_dir_identity::inode_of(name) != inode)
    {
        return blocked(
            format!("{problem}; the inode differs, so this is a copy or another filesystem, not a renumbered disk"),
            FRESH_CLONE,
        );
    }
    let Some(store) = store else {
        // A malformed record is all that is wrong when the journal's names need no record to be accepted.
        if record_is_malformed {
            let unaided = journal.iter().flatten().try_fold(true, |all, name| {
                common_dir_identity::accepts_without_record(common, name).map(|yes| all && yes)
            });
            match unaided {
                Ok(true) => {
                    return blocked(
                        problem,
                        format!("remove {}; that is enough, because the next write records the identity again (a journal that cannot show its name gets no record)", record_path.display()),
                    )
                }
                Ok(false) => {}
                Err(error) => return unjudged(error.to_string()),
            }
        }
        return blocked(
            format!("{problem}; there is no store.json to prove this is the machine that wrote these names"),
            FRESH_CLONE,
        );
    };
    let trusted_main = repo.trusted_main_root();
    let machine = match fgos_store_open::resolve(run.root, &run.state_root, trusted_main, false) {
        Ok(resolved) => resolved.machine,
        Err(error) => {
            let error = resolve_message(&error);
            return blocked(
                format!("{problem}; the present machine id cannot be read: {error}"),
                format!("correct what this names: {error}; then run {IDENTITY_FIX}"),
            );
        }
    };
    let recorded = &store.machine_id;
    if machine != *recorded {
        return blocked(
            format!("{problem}; the store belongs to machine {recorded}, and this is {machine}"),
            format!("if this is the same machine, restore its id (git config fgos.machineid {recorded}) and run {IDENTITY_FIX}; otherwise {FRESH_CLONE}"),
        );
    }
    match common_dir_identity::unfinished_name_conflict(common) {
        Ok(None) => {}
        Ok(Some(why)) => {
            let journal = common.join("fgos/git");
            let operations = journal.join("operations");
            return blocked(
                format!("{problem}; {why}"),
                format!("first copy the whole {} directory to a safe place, then move the listed operation directories of all but one name out of {} and run {IDENTITY_FIX}; fgos cannot recover a moved operation afterwards, so check by hand from the copy what each one changed", journal.display(), operations.display()),
            );
        }
        Err(error) => return unjudged(error.to_string()),
    }
    Identity::Repairable {
        problem,
        common: common.to_path_buf(),
        fgos_dir: trusted_main.join(".fgos"),
        names,
    }
}

/// The passing sentence: it says when nothing protects the repository yet, and claims no more than was read.
fn accepted(store: bool, counts: bool, journal: &Result<Vec<String>, String>) -> String {
    match journal {
        Ok(names) => {
            let read = match (store, names.is_empty()) {
                (true, _) => "the store and journal names are accepted",
                (false, false) => "there is no store.json; the journal's names are accepted",
                (false, true) => {
                    "no recorded name was read (no store.json, and no journal operation shows one)"
                }
            };
            if counts {
                format!("{read} for this repository")
            } else if !store && names.is_empty() {
                // A renumbering cannot refuse names that were never written down.
                format!("{read}; no identity record counts yet, and the next write records the identity")
            } else {
                format!("{read}, but no identity record counts yet: a disk renumbering now would refuse this repository; the next write records the identity (a journal that holds only compacted receipts gets no record)")
            }
        }
        Err(error) => {
            let read = if store {
                "the store's name is accepted, but the journal's names were not checked"
            } else {
                "there is no store.json and the journal's names were not checked, so no name was judged"
            };
            let after = if counts {
                "correct what this names"
            } else {
                "no identity record counts, and none is written until that is corrected"
            };
            format!("warning: {read}: {error}; {after}")
        }
    }
}

fn identity_row(run: &Run) -> RowResult {
    match common_dir_identity_of(run) {
        Identity::Sound(message) => result(true, message, None),
        Identity::Repairable { problem, .. } => {
            result(false, format!("{problem}; run {IDENTITY_FIX}"), None)
        }
        Identity::Blocked { problem, step } => {
            let mut row = result(false, format!("{problem}; {step}"), None);
            row.fix_command = Some(step);
            row
        }
        Identity::Unopened(message) => result(false, message, None),
    }
}

/// Repairs from the files as they are and fills none of the run's remembered facts, so a later fix of the same
/// run cannot judge what they said before the repair.
fn repair_identity(run: &Run) -> Result<(bool, String), String> {
    Ok(match common_dir_identity_of(run) {
        Identity::Sound(message) => (false, message),
        Identity::Blocked { problem, step } => (
            false,
            format!("warning: left the repository identity as it is: {problem}; {step}"),
        ),
        Identity::Unopened(message) => refused(&message),
        Identity::Repairable {
            problem,
            common,
            fgos_dir,
            names,
        } => {
            let record = common_dir_identity::repair(&common, &fgos_dir, &names)
                .map_err(|error| error.to_string())?;
            (
                true,
                format!(
                    "repaired the identity record ({problem}); {} is now recorded with the earlier names {}",
                    record.identity,
                    record.aliases.join(", ")
                ),
            )
        }
    })
}

/// Judges `id` when it is a Git row.
pub fn judge(run: &Run, id: &str) -> Option<RowResult> {
    if !ROW_IDS.contains(&id) {
        return None;
    }
    match id {
        "node-version-and-git" => return Some(node_and_git(run)),
        "main-checkout-hook-wired" => return Some(hook_wired(run)),
        IDENTITY => return Some(identity_row(run)),
        _ => {}
    }
    let context = match run.git() {
        Ok(context) => context,
        Err(message) => return Some(unreadable(id, message)),
    };
    let Some(facts) = repository(context) else {
        return Some(if id == "git-component-compatible" {
            component_compatible(&context.inspection)
        } else {
            result(true, "info: not a Git repository", None)
        });
    };
    Some(match id {
        "git-component-compatible" => component_compatible(&context.inspection),
        "git-repository-config" => repository_config(run, context, facts),
        "git-operation-journal" => operation_journal(run, facts),
        _ => incidents(context, facts, now_ms()),
    })
}

/// A Git row whose facts could not be read; an untrusted credential helper names its remedy.
fn unreadable(id: &str, message: &str) -> RowResult {
    if id == "git-repository-config"
        && message.contains("repository-config-untrusted: credential.helper")
    {
        return result(false, format!("{message}; {TRANSPORT_REMEDY}"), None);
    }
    // The incidents row is a pointer and never fails: facts it cannot read are a warning.
    if id == "git-incidents" {
        return result(true, format!("warning: {message}"), None);
    }
    result(false, message, None)
}

const NOT_A_REPOSITORY: &str = "not a Git repository";

/// A fix that refused is a warning, never a failure of the doctor.
fn refused(error: &str) -> (bool, String) {
    (false, format!("warning: Git setup refused: {error}"))
}

fn driver_directories(state_root: &Path) -> (bool, String) {
    // No config read here: the door refuses while these directories are unsafe, and this is what makes them safe.
    match GitDriver::prepare_directories(state_root) {
        Ok(changed) => (
            changed,
            "fgOS Git driver directories are current-user-owned and safely permissioned".to_owned(),
        ),
        Err(error) => refused(&describe(&error)),
    }
}

/// The repository as a fix found it, or none when there is nothing to fix.
fn read_before(run: &Run) -> Result<Option<Context>, String> {
    let context = build_context(run.root, &run.state_root)?;
    Ok(repository(&context).is_some().then_some(context))
}

fn initialize_wal(run: &Run) -> Result<(bool, String), String> {
    let Some(context) = read_before(run)? else {
        return Ok((false, NOT_A_REPOSITORY.to_owned()));
    };
    let facts = repository(&context).expect("read_before keeps a repository");
    let initialized_before = facts.journal.initialized;
    if !crate::wiring::git_incidents::open_wal(&context.driver, &context.root)
        .map_err(|error| error.to_string())?
    {
        return Ok((false, NOT_A_REPOSITORY.to_owned()));
    }
    Ok((
        !initialized_before,
        "Git WAL initialized and trusted".to_owned(),
    ))
}

fn operation_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("doctor-{nanos:x}-{:x}", std::process::id())
}

fn install_fetch_mapping(run: &Run) -> Result<(bool, String), String> {
    let Some(context) = read_before(run)? else {
        return Ok((false, NOT_A_REPOSITORY.to_owned()));
    };
    let facts = repository(&context).expect("read_before keeps a repository");
    let remote = &context.remote;
    let has_remote = build_store_remote(run);
    let mut repairs: Vec<&str> = Vec::new();
    let mapped = granted_fetch_mappings(remote)
        .map_err(|e| describe(&e))?
        .iter()
        .all(|wanted| facts.fetch_refspecs.contains(wanted));
    // Any change of the configured remote's mappings records an approval of its URL, so a moved remote gets none.
    let record = if has_remote {
        mapping_record(&context, remote)?
    } else {
        MappingRecord::Current
    };
    let moved = record == MappingRecord::RemoteChanged;
    // The targets whose recorded approval names another URL: they are left alone.
    let mut left: Vec<&str> = Vec::new();
    if moved {
        left.push(remote);
    }
    let rewrite = has_remote && (!mapped || facts.obsolete_fetch_mapping);
    let record_only = !rewrite && record == MappingRecord::Incomplete;
    if !moved && (rewrite || record_only) {
        repairs.push(remote);
    }
    if origin_obsolete(&context)? {
        if mapping_record(&context, "origin")? == MappingRecord::RemoteChanged {
            left.push("origin");
        } else {
            repairs.push("origin");
        }
    }
    let ResolveRepo::Repository(repo) = context
        .driver
        .resolve_repo(&context.root, &context.root)
        .map_err(|e| describe(&e))?
    else {
        return Ok((false, NOT_A_REPOSITORY.to_owned()));
    };
    // The mapping rewrites `.git/config`: the file as it was is kept beside it when the rewrite changed it.
    let config = repo.common_dir().join("config");
    let before = std::fs::read(&config).ok();
    let copy = match (&before, repairs.is_empty()) {
        (Some(_), false) => Some(
            fgos_config::files::copy_beside(&config)
                .map_err(|e| format!("cannot keep a copy of {}: {e}", config.display()))?,
        ),
        _ => None,
    };
    let mapped_all = repairs.iter().try_for_each(|target| {
        let mappings = granted_fetch_mappings(target).map_err(|e| describe(&e))?;
        context
            .driver
            .ensure_fetch_mapping(&repo, target, &mappings, &operation_id())
            .map(|_| ())
            .map_err(|e| describe(&e))
    });
    let kept = copy.and_then(|copy| {
        if std::fs::read(&config).ok() == before {
            let _ = std::fs::remove_file(&copy);
            None
        } else {
            Some(copy)
        }
    });
    mapped_all?;
    let installed: Vec<&str> = repairs
        .iter()
        .copied()
        .filter(|target| !(record_only && *target == remote.as_str()))
        .collect();
    let mut said = Vec::new();
    if !left.is_empty() {
        said.push(format!(
            "warning: left the fetch mappings of {} as they are; {}",
            left.join(", "),
            remote_changed()
        ));
    }
    if record_only {
        said.push(format!("recorded the fetch mappings again: {remote}"));
    }
    if !installed.is_empty() {
        let mut text = format!(
            "installed fgOS fetch mappings and repaired obsolete legacy mapping: {}",
            installed.join(", ")
        );
        if let Some(copy) = kept {
            text.push_str(&format!("; the old .git/config kept as {}", copy.display()));
        }
        said.push(text);
    }
    if said.is_empty() {
        said.push(if has_remote {
            "no fetch mapping change needed".to_owned()
        } else {
            format!(
                "no Git remote \"{remote}\" configured, so there is no fetch mapping to install"
            )
        });
    }
    Ok((!repairs.is_empty(), said.join("; ")))
}

/// Whether the configured remote exists; facts that cannot be read count as configured, so the rows keep judging.
fn build_store_remote(run: &Run) -> bool {
    run.store()
        .map_or(true, |context| context.remote_configured())
}

/// Runs `id` when it is a Git fix. Each repair first makes the driver directories safe.
pub fn fix(run: &Run, id: &str) -> Option<FixResult> {
    if !FIX_IDS.contains(&id) {
        return None;
    }
    let (prepared_changed, prepared_message) = driver_directories(&run.state_root);
    if id == "git-driver-directories" {
        return Some(FixResult::done(id, prepared_changed, prepared_message));
    }
    let repair = match id {
        IDENTITY => repair_identity(run),
        "git-wal-dir" => initialize_wal(run),
        "git-publication-refspecs" => install_fetch_mapping(run),
        other => unreachable!("{other} is listed in FIX_IDS with no repair"),
    };
    let (changed, message) = repair.unwrap_or_else(|error| refused(&error));
    Some(FixResult::done(id, prepared_changed || changed, message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_git::OperationError;

    fn journal(
        chains: usize,
        bytes: u64,
        oldest: Option<u64>,
        ledger_warning: bool,
    ) -> JournalFacts {
        JournalFacts {
            initialized: true,
            complete: true,
            pending_count: 0,
            retained_bytes: bytes,
            retained_chains: chains,
            oldest_retained_at_ms: oldest,
            ledger_entries: 0,
            ledger_capacity_warning: ledger_warning,
            ledger_bytes: None,
            ledger_oldest_at_ms: None,
            ledger_days_left: None,
            oldest_unresolved: None,
            errors: Vec::new(),
            chains: Vec::new(),
        }
    }

    const DAY: u64 = 86_400_000;

    #[test]
    fn the_retention_sentence_warns_when_finished_operations_keep_piling_up_and_only_informs_below_the_line(
    ) {
        let now = 100 * DAY;
        assert_eq!(retention_note(&journal(0, 0, None, false), now), None);
        assert_eq!(
            retention_note(&journal(3, 2048, Some(now - DAY), false), now).unwrap(),
            "info: 3 finished Git operation(s) retained (2 KiB, oldest 1.0 days)"
        );
        let many = retention_note(&journal(65, 1, Some(now), false), now).unwrap();
        assert!(
            many.starts_with("warning: 65 finished Git operation(s) retained"),
            "{many}"
        );
        let old = retention_note(&journal(1, 1, Some(now - 8 * DAY), false), now).unwrap();
        assert!(
            old.starts_with("warning: ") && old.contains("past 64 operations or 7 days"),
            "{old}"
        );
        assert!(retention_note(&journal(1, 1, None, true), now)
            .unwrap()
            .contains("ledger is at capacity"));
        assert!(retention_note(&journal(2, 1, None, false), now)
            .unwrap()
            .contains("age unknown"));
    }

    #[test]
    fn the_incidents_row_names_the_ledger_size_and_the_days_left_before_the_bound() {
        let mut facts = journal(0, 0, None, false);
        facts.ledger_entries = 2_800;
        facts.ledger_bytes = Some(2_048_000);
        facts.ledger_days_left = Some(300);
        let row = incidents_of(&facts, &[], None, 100 * DAY);
        let message = row.message.unwrap_or_default();
        assert!(
            message.contains(
                "2800 entries, 2000 KiB, about 300 days left before a scan reaches its bound"
            ),
            "{message}"
        );
        assert!(!message.contains("warning"), "{message}");
        facts.ledger_days_left = Some(12);
        let soon = incidents_of(&facts, &[], None, 100 * DAY);
        let soon = soon.message.unwrap_or_default();
        assert!(
            soon.contains("warning:")
                && soon.contains("about 12 days left")
                && soon.contains("fgos git compact"),
            "{soon}"
        );
    }

    #[test]
    fn the_contract_versions_must_equal_the_ones_the_row_requires() {
        let good = fgos_git::contract_versions();
        assert!(contracts_compatible(&good));
        assert!(!contracts_compatible(
            &json!({"gitPort": 2, "receipt": 1, "walRecord": 1})
        ));
        assert!(!contracts_compatible(&json!({"gitPort": 1, "receipt": 1})));
    }

    #[test]
    fn a_git_error_reads_as_its_cause_plus_the_decoded_stderr_text() {
        let mut error = OperationError {
            code: fgos_git::ResultCode::Failed,
            cause: "cause".into(),
            retryable: false,
            operation_id: None,
            receipt: None,
            exit_code: None,
            signal: None,
            stderr: Vec::new(),
            detail: None,
        };
        assert_eq!(describe(&error), "cause");
        error.stderr = b"fatal: nope\n".to_vec();
        assert_eq!(describe(&error), "cause: fatal: nope");
    }

    #[test]
    fn an_undecided_writer_is_a_warning_naming_the_operation_the_writer_and_the_confirm_argv() {
        let lines = undecided_writer_warnings(&[("op-1".to_owned(), "sess-a".to_owned())]);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("warning: "), "{}", lines[0]);
        assert!(lines[0].contains("op-1") && lines[0].contains("sess-a"));
        assert!(lines[0].contains("`fgos git recover --confirm-writer-dead sess-a`"));
    }

    #[test]
    fn the_incidents_pointer_never_fails_even_when_its_facts_cannot_be_read() {
        let row = unreadable("git-incidents", "git-spawn-failed");
        assert!(row.passed);
        assert_eq!(row.message.as_deref(), Some("warning: git-spawn-failed"));
    }

    #[test]
    fn an_untrusted_credential_helper_names_its_remedy_and_other_failures_do_not() {
        let named = unreadable(
            "git-repository-config",
            "x repository-config-untrusted: credential.helper y",
        );
        assert!(named.message.unwrap().ends_with(TRANSPORT_REMEDY));
        let other = unreadable("git-repository-config", "plain");
        assert_eq!(other.message.as_deref(), Some("plain"));
        assert!(!other.passed);
    }

    use crate::wiring::doctor::testkit::Fixture;

    fn row_of(f: &Fixture, id: &str) -> RowResult {
        judge(&f.run(), id).unwrap()
    }

    fn message(row: &RowResult) -> String {
        row.message.clone().unwrap_or_default()
    }

    /// The store's own line for a refusal, `<code>: <text>`, which the row and the fix print.
    #[cfg(target_os = "linux")]
    fn refusal(code: fgos_store_core::error::ErrorCode, text: &str) -> String {
        fgos_store_core::error::Error::new(code, text).to_string()
    }

    #[cfg(target_os = "linux")]
    fn unrecorded_line() -> String {
        refusal(
            fgos_store_core::error::ErrorCode::StoreRefspecMissing,
            fgos_store_open::refspec::MAPPINGS_UNRECORDED,
        )
    }

    #[cfg(target_os = "linux")]
    fn moved_line() -> String {
        refusal(
            fgos_store_core::error::ErrorCode::StoreRemoteChanged,
            fgos_store_open::refspec::REMOTE_URL_CHANGED,
        )
    }

    fn fixed(f: &Fixture, id: &str) -> FixResult {
        fix(&f.run(), id).unwrap()
    }

    // The Git door keeps its operation journal on Linux and macOS only; elsewhere it refuses by name.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn the_journal_row_fails_with_git_fence_missing_when_a_git_wal_has_lost_the_controller_activation_fence(
    ) {
        let f = Fixture::new("fence");
        assert_eq!(fixed(&f, "git-wal-dir").changed, Some(true));
        assert!(row_of(&f, "git-operation-journal").passed);
        std::fs::remove_dir_all(f.repo.join(".fgos/locks/activation.lock")).unwrap();
        // No activation record: `fgctl upgrade` has no release to move, so the row names `fgctl init`.
        let row = row_of(&f, "git-operation-journal");
        assert!(!row.passed);
        let text = message(&row);
        assert!(
            text.starts_with("git-fence-missing: ") && text.contains("fgctl init"),
            "{text}"
        );
        assert_eq!(row.fix_command.as_deref(), Some("fgctl init"));
        // An activated project that lost its fence is upgraded.
        std::fs::create_dir_all(f.repo.join(".fgos/installation")).unwrap();
        std::fs::write(
            fgos_host_runtime::activation::activation_record_path(&f.repo),
            r#"{"status":"ready"}"#,
        )
        .unwrap();
        let row = row_of(&f, "git-operation-journal");
        let text = message(&row);
        assert!(
            text.starts_with("git-fence-missing: ") && text.contains("fgctl upgrade"),
            "{text}"
        );
        // A failing row's fix command is the report's `fix` and one entry of `next` (the engine owns that rule).
        assert_eq!(row.level().as_str(), "fail");
        assert_eq!(row.fix_command.as_deref(), Some("fgctl upgrade"));
    }

    // The Git door's repository driver is Unix only; elsewhere it refuses by name.
    #[cfg(unix)]
    #[test]
    fn without_the_activation_fence_the_missing_wal_row_names_fgctl_and_not_a_fix_that_cannot_run()
    {
        let f = Fixture::new("nowal-nofence");
        std::fs::remove_dir_all(f.repo.join(".fgos/locks/activation.lock")).unwrap();
        let row = row_of(&f, "git-operation-journal");
        assert!(!row.passed);
        let text = message(&row);
        assert!(
            text.contains("fgctl init") && !text.contains("git-wal-dir"),
            "{text}"
        );
        assert_eq!(row.level().as_str(), "fail");
        assert_eq!(row.fix_command.as_deref(), Some("fgctl init"));
    }

    // The Git door's repository driver is Unix only; elsewhere it refuses by name.
    #[cfg(unix)]
    #[test]
    fn the_journal_row_fails_and_names_the_fix_while_no_git_wal_exists() {
        let f = Fixture::new("nowal");
        let row = row_of(&f, "git-operation-journal");
        assert!(!row.passed);
        let text = message(&row);
        assert!(
            text.contains("not initialized")
                && text.contains("fgos doctor --fix")
                && text.contains("git-wal-dir"),
            "{text}"
        );
        assert_eq!(row.detail.unwrap()["journal"]["initialized"], json!(false));
    }

    // The Git door keeps its operation journal on Linux only; elsewhere it refuses by name.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_wal_fix_initializes_once_and_reports_nothing_changed_the_second_time() {
        let f = Fixture::new("walfix");
        assert_eq!(fixed(&f, "git-wal-dir").changed, Some(true));
        let again = fixed(&f, "git-wal-dir");
        assert_eq!(again.changed, Some(false));
        assert_eq!(
            again.message.as_deref(),
            Some("Git WAL initialized and trusted")
        );
        assert!(row_of(&f, "git-operation-journal").passed);
    }

    #[cfg(all(unix, not(any(target_os = "linux", target_os = "macos"))))]
    #[test]
    fn without_a_git_journal_on_this_platform_the_wal_fix_refuses_by_name_once_the_directories_exist(
    ) {
        let f = Fixture::new("walfix-refused");
        fixed(&f, "git-wal-dir");
        let again = fixed(&f, "git-wal-dir");
        assert_eq!(again.changed, Some(false));
        assert_eq!(
            again.message.as_deref(),
            Some("warning: Git setup refused: git-wal-unsupported")
        );
    }

    #[test]
    fn the_driver_directories_fix_is_current_after_the_first_call() {
        let f = Fixture::new("dirs");
        fixed(&f, "git-driver-directories");
        let again = fixed(&f, "git-driver-directories");
        assert_eq!(again.changed, Some(false));
        assert!(again
            .message
            .unwrap()
            .starts_with("fgOS Git driver directories"));
    }

    #[test]
    fn the_repository_rows_report_information_not_a_failure_outside_a_git_repository() {
        let f = Fixture::plain("norepo");
        for id in [
            IDENTITY,
            "git-repository-config",
            "git-operation-journal",
            "git-incidents",
        ] {
            let row = row_of(&f, id);
            assert!(row.passed, "{id}");
            assert_eq!(message(&row), "info: not a Git repository", "{id}");
            assert!(row.detail.is_none() && row.status.is_none());
        }
        let compat = row_of(&f, "git-component-compatible");
        assert!(compat.passed);
        assert_eq!(
            message(&compat),
            "the Git addon, its contracts and the Git feature floor are compatible"
        );
    }

    #[test]
    fn pending_git_operations_make_the_incidents_pointer_warn_and_name_the_recover_command() {
        let mut pending = journal(0, 0, None, false);
        pending.pending_count = 1;
        let row = incidents_of(&pending, &[], None, 0);
        assert!(row.passed);
        assert_eq!(
            message(&row),
            "warning: 1 pending Git operation(s); run `fgos git status` (`fgos git recover` settles interrupted operations)"
        );
        assert_eq!(
            row.detail.unwrap(),
            json!({"pendingCount": 1, "nativeLocks": 0, "mergeInProgress": null})
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_incidents_row_never_fails_it_counts_native_locks_and_a_merge_in_progress_and_points_to_fgos_git_status(
    ) {
        let f = Fixture::new("incidents");
        f.git(&["commit", "-q", "--allow-empty", "-m", "seed"]);
        let clean = row_of(&f, "git-incidents");
        assert!(clean.passed);
        let text = message(&clean);
        assert!(
            text.starts_with("no pending Git operation, native lock or merge in progress; ")
                && text.ends_with("`fgos git status`"),
            "{text}"
        );
        std::fs::write(f.repo.join(".git/index.lock"), "").unwrap();
        let head = f.git(&["rev-parse", "HEAD"]);
        std::fs::write(f.repo.join(".git/MERGE_HEAD"), format!("{head}\n")).unwrap();
        let open = row_of(&f, "git-incidents");
        assert!(open.passed);
        assert_eq!(
            message(&open),
            "warning: 1 native lock(s), a merge in progress; run `fgos git status` (`fgos git recover` settles interrupted operations)"
        );
        assert_eq!(
            open.detail.unwrap(),
            json!({"pendingCount": 0, "nativeLocks": 1, "mergeInProgress": head})
        );
    }

    // The Git door keeps its operation journal on Linux only; elsewhere it refuses by name.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_repository_config_row_skips_naming_the_command_that_adds_a_remote_while_there_is_no_remote(
    ) {
        let f = Fixture::new("noremote");
        let row = row_of(&f, "git-repository-config");
        assert!(row.passed, "{}", message(&row));
        assert_eq!(row.status, Some(Status::Skip));
        assert_eq!(
            row.fix_command.as_deref(),
            Some("git remote add origin <url> && fgos doctor --fix")
        );
        assert!(message(&row).contains("no Git remote \"origin\""));
    }

    // The Git door keeps its operation journal on Linux only; elsewhere it refuses by name.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_fetch_mapping_fix_has_nothing_to_repair_and_says_so_without_a_failure_while_there_is_no_remote(
    ) {
        let f = Fixture::new("noremotefix");
        let outcome = fixed(&f, "git-publication-refspecs");
        let text = outcome.message.unwrap();
        assert!(
            !text.contains("warning") && !text.contains("refused"),
            "{text}"
        );
        assert!(text.contains("no Git remote \"origin\""), "{text}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_repository_config_row_fails_a_missing_fetch_mapping_an_unsafe_refspec_and_a_remote_that_moved_since_setup(
    ) {
        let f = Fixture::new("mapping");
        f.with_remote();
        assert!(message(&row_of(&f, "git-repository-config"))
            .contains("the required fetch mapping is missing"));
        assert!(message(&row_of(&f, "git-repository-config"))
            .contains(fgos_store_open::refspec::MAPPING_MISSING));
        // A clone set up before the mail-body mirror existed carries only the event and legacy mappings.
        f.git(&[
            "config",
            "--add",
            "remote.origin.fetch",
            "+refs/fgos/events/*:refs/fgos/remotes/origin/events/*",
        ]);
        f.git(&[
            "config",
            "--add",
            "remote.origin.fetch",
            "+refs/fgos/legacy*:refs/fgos/remotes/origin/legacy*",
        ]);
        assert!(message(&row_of(&f, "git-repository-config"))
            .contains("the required fetch mapping is missing"));
        f.git(&["config", "--unset-all", "remote.origin.fetch"]);
        let installed = fixed(&f, "git-publication-refspecs");
        assert_eq!(installed.changed, Some(true), "{:?}", installed.message);
        let row = row_of(&f, "git-repository-config");
        assert!(row.passed, "{}", message(&row));
        assert!(f
            .git(&["config", "--get-all", "remote.origin.fetch"])
            .contains("+refs/fgos/mail-bodies/*:refs/fgos/remotes/origin/mail-bodies/*"));
        assert_eq!(
            fixed(&f, "git-publication-refspecs").message.as_deref(),
            Some("no fetch mapping change needed")
        );
        f.git(&[
            "config",
            "--add",
            "remote.origin.fetch",
            "+refs/*:refs/unsafe/*",
        ]);
        assert!(
            message(&row_of(&f, "git-repository-config")).contains("unsafe publication refspec")
        );
        f.git(&["config", "--unset-all", "remote.origin.fetch"]);
        fixed(&f, "git-publication-refspecs");
        f.git(&[
            "config",
            "--add",
            "remote.origin.push",
            "refs/fgos/events/*:refs/fgos/events/*",
        ]);
        assert!(
            message(&row_of(&f, "git-repository-config")).contains("unsafe publication refspec")
        );
        f.git(&["config", "--unset-all", "remote.origin.push"]);
        f.git(&[
            "remote",
            "set-url",
            "origin",
            f.temp.join("other").to_str().unwrap(),
        ]);
        assert!(message(&row_of(&f, "git-repository-config")).contains("store-remote-changed"));
        assert!(message(&row_of(&f, "git-repository-config")).contains(&moved_line()));
    }

    /// The config's bytes and the count of copies the fix kept beside it.
    #[cfg(target_os = "linux")]
    fn config_state(f: &Fixture) -> (Vec<u8>, usize) {
        let copies = std::fs::read_dir(f.repo.join(".git"))
            .unwrap()
            .filter(|entry| {
                let name = entry.as_ref().unwrap().file_name();
                name.to_string_lossy().contains(".fgos-backup-")
            })
            .count();
        (std::fs::read(f.repo.join(".git/config")).unwrap(), copies)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn mappings_in_the_config_with_no_recorded_approval_are_recorded_again_without_touching_the_config(
    ) {
        let f = Fixture::new("unrecorded");
        f.with_remote();
        for mapping in granted_fetch_mappings("origin").unwrap() {
            f.git(&["config", "--add", "remote.origin.fetch", &mapping]);
        }
        let row = row_of(&f, "git-repository-config");
        assert!(!row.passed);
        assert!(
            message(&row).contains("store-refspec-missing"),
            "{}",
            message(&row)
        );
        assert!(
            message(&row).contains(&unrecorded_line()),
            "{}",
            message(&row)
        );
        let before = config_state(&f);
        let outcome = fixed(&f, "git-publication-refspecs");
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        assert_eq!(
            outcome.message.as_deref(),
            Some("recorded the fetch mappings again: origin")
        );
        assert_eq!(config_state(&f), before);
        let row = row_of(&f, "git-repository-config");
        assert!(row.passed, "{}", message(&row));
        let again = fixed(&f, "git-publication-refspecs");
        assert_eq!(again.changed, Some(false), "{:?}", again.message);
    }

    /// Lets a test write operations straight into the journal.
    #[cfg(target_os = "linux")]
    struct Seed;

    #[cfg(target_os = "linux")]
    impl fgos_git::wal::PublicationAuthority for Seed {
        fn validate_publication_borrow(
            &self,
            _: &fgos_git::wal::Intent,
        ) -> fgos_git::wal::WalResult<()> {
            Ok(())
        }
    }

    /// Replaces the fix's approval of `origin` with two that carry no config sequence, so nothing orders them.
    /// The first names `first_url` when one is given; otherwise both name the remote's URL.
    #[cfg(target_os = "linux")]
    fn seed_unordered_approvals(f: &Fixture, first_url: Option<&str>) {
        use fgos_git::wal::{Begin, Phase};
        {
            let run = f.run();
            let context = run.git().unwrap();
            let ResolveRepo::Repository(repo) = context
                .driver
                .resolve_repo(&context.root, &context.root)
                .unwrap()
            else {
                panic!("the fixture is a repository");
            };
            let first = context
                .driver
                .fetch_mapping_provenance(&repo, "origin")
                .unwrap()
                .unwrap()
                .operation_id;
            let journal = Wal::open(&repo).unwrap();
            let mut intent = journal.inspect(&first).unwrap().intent().clone();
            std::fs::remove_dir_all(repo.common_dir().join("fgos/git/operations").join(&first))
                .unwrap();
            let OperationKind::ConfigChange(change) = &mut intent.kind else {
                panic!("the fix records a config change");
            };
            change.config_sequence = None;
            for (id, url) in [("historical-a", first_url), ("historical-b", None)] {
                let mut intent = intent.clone();
                if let (OperationKind::ConfigChange(change), Some(url)) = (&mut intent.kind, url) {
                    change.url = url.to_owned();
                }
                let Begin::Created(chain) = journal.begin(id, intent, &Seed).unwrap() else {
                    panic!("{id} is new");
                };
                journal
                    .append(&chain, Phase::Outcome(Outcome::ConfigApproved))
                    .unwrap();
            }
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn approvals_that_predate_the_config_sequence_and_cannot_be_ordered_are_recorded_again() {
        let f = Fixture::new("unordered");
        f.with_remote();
        fixed(&f, "git-publication-refspecs");
        seed_unordered_approvals(&f, None);
        // The Store's own refusal names the repair, not Git's cause.
        {
            let run = f.run();
            let context = run.git().unwrap();
            let ResolveRepo::Repository(repo) = context
                .driver
                .resolve_repo(&context.root, &context.root)
                .unwrap()
            else {
                panic!("the fixture is a repository");
            };
            let refused = refspec::pinned_url(&context.driver, &repo, "origin").unwrap_err();
            assert_eq!(refused.code, ErrorCode::StoreRefspecMissing);
            assert!(
                refused.to_string().contains("fgos doctor --fix"),
                "{refused}"
            );
        }
        let row = row_of(&f, "git-repository-config");
        assert!(
            message(&row).contains("store-refspec-missing"),
            "{}",
            message(&row)
        );
        assert!(
            message(&row).contains(&unrecorded_line()),
            "{}",
            message(&row)
        );
        let before = config_state(&f);
        let outcome = fixed(&f, "git-publication-refspecs");
        assert_eq!(
            outcome.message.as_deref(),
            Some("recorded the fetch mappings again: origin")
        );
        assert_eq!(config_state(&f), before);
        let row = row_of(&f, "git-repository-config");
        assert!(row.passed, "{}", message(&row));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn approvals_that_cannot_be_ordered_and_name_another_url_are_never_approved_again() {
        let f = Fixture::new("unorderedmoved");
        f.with_remote();
        fixed(&f, "git-publication-refspecs");
        seed_unordered_approvals(&f, Some("/fixture/elsewhere"));
        let before = config_state(&f);
        let outcome = fixed(&f, "git-publication-refspecs");
        assert_eq!(outcome.changed, Some(false), "{:?}", outcome.message);
        let said = outcome.message.unwrap();
        assert!(said.contains("store-remote-changed"), "{said}");
        assert!(said.contains(&moved_line()), "{said}");
        assert_eq!(config_state(&f), before);
        let text = message(&row_of(&f, "git-repository-config"));
        assert!(text.contains("store-remote-changed"), "{text}");
        assert!(text.contains(&moved_line()), "{text}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_fetch_mapping_fix_never_approves_a_moved_remote_even_when_the_record_or_the_config_is_incomplete(
    ) {
        let f = Fixture::new("movedincomplete");
        f.with_remote();
        {
            let run = f.run();
            let context = run.git().unwrap();
            let ResolveRepo::Repository(repo) = context
                .driver
                .resolve_repo(&context.root, &context.root)
                .unwrap()
            else {
                panic!("the fixture is a repository");
            };
            let first = publication_fetch_mappings("origin").unwrap()[..1].to_vec();
            context
                .driver
                .ensure_fetch_mapping(&repo, "origin", &first, "partial-approval")
                .unwrap();
        }
        let moved = f.temp.join("other");
        f.git(&["remote", "set-url", "origin", moved.to_str().unwrap()]);
        // The record is incomplete and the config lacks mappings; then the config lacks all of them.
        for unset in [false, true] {
            if unset {
                f.git(&["config", "--unset-all", "remote.origin.fetch"]);
            }
            let before = config_state(&f);
            let outcome = fixed(&f, "git-publication-refspecs");
            assert_eq!(outcome.changed, Some(false), "{:?}", outcome.message);
            let said = outcome.message.unwrap();
            assert!(said.contains("store-remote-changed"), "{said}");
            assert!(said.contains(&moved_line()), "{said}");
            assert_eq!(config_state(&f), before);
            let row = row_of(&f, "git-repository-config");
            assert!(!row.passed);
            let text = message(&row);
            assert!(text.contains(&moved_line()), "{text}");
            assert!(
                text.contains("store-remote-changed") && !text.contains("store-refspec-missing"),
                "{text}"
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_repository_config_row_allows_ordinary_pushes_and_protective_negative_fetches_but_refuses_store_pushes(
    ) {
        let f = Fixture::new("pushes");
        f.with_remote();
        fixed(&f, "git-publication-refspecs");
        f.git(&[
            "config",
            "--add",
            "remote.origin.fetch",
            "^refs/fgos/local-events/*",
        ]);
        for refspec in [
            "HEAD",
            ":",
            "+:",
            "refs/heads/*:refs/heads/*",
            ":refs/fgos/events/old",
        ] {
            f.git(&["config", "remote.origin.push", refspec]);
            assert!(row_of(&f, "git-repository-config").passed, "{refspec}");
        }
        for refspec in [
            "refs/*:refs/*",
            "+refs/fgos/*:refs/fgos/*",
            "refs/fgos/events/machine",
        ] {
            f.git(&["config", "remote.origin.push", refspec]);
            assert!(!row_of(&f, "git-repository-config").passed, "{refspec}");
        }
    }

    // The Git door's repository driver is Unix only; elsewhere it refuses by name.
    #[cfg(unix)]
    #[test]
    fn the_git_half_of_the_floor_row_passes_where_git_is_available_and_starts_no_node() {
        let f = Fixture::new("floor");
        let row = row_of(&f, "node-version-and-git");
        assert!(row.passed, "{}", message(&row));
        assert_eq!(message(&row), "git available");
    }

    #[cfg(unix)]
    #[test]
    fn the_hook_row_applies_only_to_a_project_whose_pre_commit_is_the_fgos_guard() {
        let f = Fixture::new("hooks");
        assert_eq!(
            message(&row_of(&f, "main-checkout-hook-wired")),
            "not applicable -- this project ships no .githooks/ directory"
        );
        std::fs::create_dir_all(f.repo.join(".githooks")).unwrap();
        std::fs::write(f.repo.join(".githooks/pre-commit"), "#!/bin/sh\nexit 0\n").unwrap();
        let foreign = row_of(&f, "main-checkout-hook-wired");
        assert!(foreign.passed);
        assert!(message(&foreign).starts_with(
            "not applicable -- this project's .githooks/pre-commit is not fgOS's guard"
        ));
        let guard = format!("#!/bin/sh\n# {GUARD_MARKER}\nexit 0\n");
        std::fs::write(f.repo.join(".githooks/pre-commit"), guard).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(
                f.repo.join(".githooks/pre-commit"),
                std::fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
        let unwired = row_of(&f, "main-checkout-hook-wired");
        assert!(!unwired.passed);
        assert!(
            message(&unwired).ends_with("run npm run setup:hooks"),
            "{}",
            message(&unwired)
        );
        f.git(&["config", "core.hooksPath", ".githooks"]);
        let wired = row_of(&f, "main-checkout-hook-wired");
        assert!(wired.passed, "{}", message(&wired));
        assert!(message(&wired).starts_with("core.hooksPath = .githooks"));
    }

    #[cfg(unix)]
    #[test]
    fn a_group_writable_driver_directory_fails_the_compatibility_row_naming_the_fix_and_the_fix_repairs_it(
    ) {
        use std::os::unix::fs::PermissionsExt;
        let f = Fixture::new("umask");
        let old = f.temp.join("fgos");
        std::fs::create_dir_all(old.join("git-empty-hooks")).unwrap();
        std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o775)).unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        let at = || Run::with_state_root(&f.repo, old.clone());
        let before = judge(&at(), "git-component-compatible").unwrap();
        assert!(!before.passed);
        let text = message(&before);
        assert!(
            text.contains("mode 0775")
                && text.contains("fgos doctor --fix")
                && text.contains("git-driver-directories"),
            "{text}"
        );
        assert_eq!(mode(&old), 0o775, "a row never changes a mode");
        let outcome = fix(&at(), "git-driver-directories").unwrap();
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        assert_eq!(mode(&old), 0o755);
        assert_eq!(mode(&old.join("git-empty-hooks")), 0o500);
        let after = judge(&at(), "git-component-compatible").unwrap();
        assert!(after.passed, "{}", message(&after));
    }

    // The Git door keeps its operation journal on Linux only; elsewhere it refuses by name.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_repository_config_row_names_an_untrusted_transport_setting_without_echoing_its_value() {
        let f = Fixture::new("transport");
        f.git(&["remote", "add", "upstream", "/fixture/remote"]);
        f.git(&["remote", "add", "origin", "/fixture/origin"]);
        assert_eq!(fixed(&f, "git-publication-refspecs").changed, Some(true));
        f.git(&[
            "config",
            "http.https://github.com/.extraheader",
            "AUTHORIZATION: secret",
        ]);
        let row = row_of(&f, "git-repository-config");
        assert!(!row.passed);
        let text = message(&row);
        assert!(text.contains("persist-credentials: false"), "{text}");
        assert!(
            text.contains("trusted global credential helper or GIT_CONFIG_GLOBAL"),
            "{text}"
        );
        assert!(!text.contains("AUTHORIZATION: secret"), "{text}");
        assert_eq!(
            f.git(&["config", "--get", "http.https://github.com/.extraheader"]),
            "AUTHORIZATION: secret"
        );
        f.git(&["config", "--unset", "http.https://github.com/.extraheader"]);
        assert!(row_of(&f, "git-repository-config").passed);
        f.git(&["config", "credential.helper", "untrusted-helper"]);
        let helper = row_of(&f, "git-repository-config");
        assert!(!helper.passed);
        assert!(message(&helper).contains("persist-credentials: false"));
    }

    // The Git door keeps its operation journal on Linux only; elsewhere it refuses by name.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_obsolete_legacy_mapping_on_the_origin_or_the_configured_remote_fails_the_row_and_the_fix_repairs_each(
    ) {
        let f = Fixture::new("obsolete");
        f.git(&["remote", "add", "upstream", "/fixture/remote"]);
        f.git(&["remote", "add", "origin", "/fixture/origin"]);
        assert_eq!(fixed(&f, "git-publication-refspecs").changed, Some(true));
        let legacy = |remote: &str| {
            granted_fetch_mappings(remote)
                .unwrap()
                .into_iter()
                .find(|mapping| mapping.contains("legacy*"))
                .unwrap()
                .replace('*', "")
        };
        let (old_origin, obsolete) = (legacy("origin"), legacy("upstream"));
        f.git(&["config", "--add", "remote.origin.fetch", &old_origin]);
        std::fs::create_dir_all(f.repo.join(".fgos")).unwrap();
        std::fs::write(
            f.repo.join(".fgos/config.yaml"),
            "store:\n  remote: upstream\n",
        )
        .unwrap();
        f.git(&["config", "--add", "remote.upstream.fetch", &obsolete]);
        assert!(!row_of(&f, "git-repository-config").passed);
        assert_eq!(fixed(&f, "git-publication-refspecs").changed, Some(true));
        let repaired = row_of(&f, "git-repository-config");
        assert!(repaired.passed, "{}", message(&repaired));
        assert!(!f
            .git(&["config", "--get-all", "remote.origin.fetch"])
            .contains(&old_origin));
        f.git(&["config", "--add", "remote.origin.fetch", &old_origin]);
        let origin = row_of(&f, "git-repository-config");
        assert!(!origin.passed);
        assert!(
            message(&origin).contains("obsolete exact legacy mapping"),
            "{}",
            message(&origin)
        );
        assert_eq!(fixed(&f, "git-publication-refspecs").changed, Some(true));
        assert!(!f
            .git(&["config", "--get-all", "remote.upstream.fetch"])
            .lines()
            .any(|line| line == obsolete));
        assert_eq!(fixed(&f, "git-publication-refspecs").changed, Some(false));
        f.git(&["config", "--add", "remote.upstream.fetch", &obsolete]);
        assert!(!row_of(&f, "git-repository-config").passed);
        let last = fixed(&f, "git-publication-refspecs");
        assert_eq!(last.changed, Some(true));
        let text = last.message.unwrap();
        assert!(
            text.contains("upstream") && !text.contains("origin"),
            "{text}"
        );
        assert!(row_of(&f, "git-repository-config").passed);
        // `origin` moved after its approval: its obsolete mapping stays, and only the other remote is repaired.
        f.git(&["remote", "set-url", "origin", "/fixture/moved"]);
        f.git(&["config", "--add", "remote.origin.fetch", &old_origin]);
        f.git(&["config", "--add", "remote.upstream.fetch", &obsolete]);
        let origin_fetch = f.git(&["config", "--get-all", "remote.origin.fetch"]);
        let said = fixed(&f, "git-publication-refspecs").message.unwrap();
        assert!(
            said.contains("left the fetch mappings of origin as they are")
                && said.contains("store-remote-changed"),
            "{said}"
        );
        assert!(said.contains(&moved_line()), "{said}");
        assert_eq!(
            f.git(&["config", "--get-all", "remote.origin.fetch"]),
            origin_fetch
        );
        assert!(!f
            .git(&["config", "--get-all", "remote.upstream.fetch"])
            .lines()
            .any(|line| line == obsolete));
    }

    // The Git door keeps its operation journal on Linux only; elsewhere it refuses by name.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_obsolete_mapping_on_only_the_configured_remote_is_repaired_there_and_never_on_an_origin_that_does_not_exist(
    ) {
        let f = Fixture::new("obsoleteupstream");
        f.git(&["remote", "add", "upstream", "/fixture/remote"]);
        std::fs::create_dir_all(f.repo.join(".fgos")).unwrap();
        std::fs::write(
            f.repo.join(".fgos/config.yaml"),
            "store:\n  remote: upstream\n",
        )
        .unwrap();
        let obsolete = granted_fetch_mappings("upstream")
            .unwrap()
            .into_iter()
            .find(|mapping| mapping.contains("legacy*"))
            .unwrap()
            .replace('*', "");
        f.git(&["config", "--add", "remote.upstream.fetch", &obsolete]);
        let outcome = fixed(&f, "git-publication-refspecs");
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        let text = outcome.message.unwrap();
        assert!(text.contains("upstream"), "{text}");
        assert!(!text.contains("origin"), "{text}");
        assert!(!f
            .git(&["config", "--get-all", "remote.upstream.fetch"])
            .lines()
            .any(|line| line == obsolete));
    }

    // The Git door's repository driver is Unix only; elsewhere it refuses by name.
    #[cfg(unix)]
    #[test]
    fn reserved_legacy_mirror_refs_are_named_by_the_repository_config_row() {
        let f = Fixture::new("reserved");
        f.git(&["remote", "add", "origin", "/fixture/origin"]);
        fixed(&f, "git-publication-refspecs");
        f.git(&["commit", "--allow-empty", "-qm", "fixture"]);
        let bad = "refs/fgos/remotes/origin/legacy/events/m";
        f.git(&["update-ref", bad, "HEAD"]);
        let row = row_of(&f, "git-repository-config");
        assert!(!row.passed);
        assert!(message(&row).contains(bad), "{}", message(&row));
    }

    // The Git door's repository driver is Unix only; elsewhere it refuses by name.
    #[cfg(unix)]
    #[test]
    fn the_compatibility_row_keeps_its_facts_under_detail_so_its_message_stays_one_sentence() {
        let f = Fixture::new("detail");
        let row = row_of(&f, "git-component-compatible");
        assert!(row.passed, "{}", message(&row));
        let detail = row.detail.clone().unwrap();
        assert_eq!(
            detail["versions"]["contracts"],
            fgos_git::contract_versions()
        );
        assert_eq!(detail["floor"]["supported"], json!(true));
        assert!(!message(&row).contains("{\""), "a message carries no JSON");
    }

    #[test]
    fn a_git_below_the_feature_floor_fails_the_compatibility_row() {
        use fgos_git::repository_facts::{FloorFacts, ProbeFacts};
        let floor = |supported| Inspection::NotARepository {
            floor: FloorFacts {
                version: "2.30.0".into(),
                minimum: "2.40.0".into(),
                supported,
                probes: vec![ProbeFacts {
                    name: "probe".into(),
                    passed: supported,
                    evidence: String::new(),
                }],
            },
        };
        assert!(component_compatible(&floor(true)).passed);
        let below = component_compatible(&floor(false));
        assert!(!below.passed);
        assert!(message(&below).contains("do not match this release"));
    }

    /// The name a disk of another device number recorded for `dir`: the inode is the present one.
    #[cfg(target_os = "linux")]
    fn other_device(dir: &Path) -> String {
        use std::os::unix::fs::MetadataExt;
        format!("999999999:{}", std::fs::metadata(dir).unwrap().ino())
    }

    #[cfg(target_os = "linux")]
    fn record_path(f: &Fixture) -> PathBuf {
        f.repo.join(".git/fgos/identity.json")
    }

    #[cfg(target_os = "linux")]
    fn layout(f: &Fixture) -> Layout {
        Layout::new(&f.repo.join(".git")).unwrap()
    }

    /// The store write every event append starts with.
    #[cfg(target_os = "linux")]
    fn write_store(f: &Fixture, machine: &str) -> Result<(), fgos_store_core::error::Error> {
        use fgos_store_core::ports::ledger::{EventInput, Ledger};
        f.git(&["config", "fgos.machineid", machine]);
        let mut ledger = fgos_store_open::CloneLedger::open(
            &f.repo,
            Some(&f.state),
            crate::wiring::store_host::setup,
            "project",
            "doctor-test",
        )
        .map_err(fgos_store_open::open_failure)?
        .unwrap();
        ledger
            .append(&[EventInput {
                event_type: "work.add".into(),
                schema_version: 1,
                payload: serde_json::json!({"id": "fixture"}),
                ts: fgos_identity::text::iso_utc_now(),
            }])
            .map(drop)
    }

    #[cfg(target_os = "linux")]
    fn write_private(path: &Path, bytes: &[u8]) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(path, bytes).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }

    #[cfg(target_os = "linux")]
    fn set_store_name(f: &Fixture, name: &str) {
        let mut record = Record::read(&layout(f)).unwrap().unwrap();
        record.common_dir_dev_ino = name.to_owned();
        std::fs::write(layout(f).record(), serde_json::to_vec(&record).unwrap()).unwrap();
    }

    /// A store and a journal written under another device number, with no record left. Answers that name.
    #[cfg(target_os = "linux")]
    fn renumber(f: &Fixture, machine: &str) -> String {
        let common = f.repo.join(".git");
        let old = other_device(&common);
        let record = common_dir_identity::Record {
            v: 1,
            identity: common_dir_identity::of_path(&common).unwrap(),
            journal_identity: old.clone(),
            aliases: vec![old.clone()],
        };
        write_private(&record_path(f), &serde_json::to_vec(&record).unwrap());
        f.with_remote();
        let mapped = fixed(f, "git-publication-refspecs");
        assert_eq!(mapped.changed, Some(true), "{:?}", mapped.message);
        write_store(f, machine).unwrap();
        set_store_name(f, &old);
        std::fs::remove_file(record_path(f)).unwrap();
        assert_eq!(
            common_dir_identity::journal_names(&common).unwrap(),
            std::slice::from_ref(&old)
        );
        old
    }

    // Renumbering is simulated on Linux, the only platform that keeps the record.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_renumbered_repository_fails_the_identity_row_and_one_fix_repairs_it() {
        let f = Fixture::new("renumbered");
        let old = renumber(&f, "fixture-machine");
        let present = common_dir_identity::of_path(&f.repo.join(".git")).unwrap();
        assert!(write_store(&f, "fixture-machine").is_err());
        assert!(!row_of(&f, "git-operation-journal").passed);
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(!row.passed, "{text}");
        assert!(
            text.contains(&old) && text.contains(&present) && text.contains(IDENTITY_FIX),
            "{text}"
        );
        // The engine names `fgos doctor --fix` for a failing row that carries no command of its own.
        assert_eq!(row.fix_command, None);
        let outcome = fixed(&f, IDENTITY);
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        let said = outcome.message.unwrap();
        assert!(said.contains(&old) && said.contains(&present), "{said}");
        let row = row_of(&f, IDENTITY);
        assert!(row.passed, "{}", message(&row));
        assert!(row_of(&f, "git-operation-journal").passed);
        write_store(&f, "fixture-machine").unwrap();
        let record = std::fs::read(record_path(&f)).unwrap();
        let again = fixed(&f, IDENTITY);
        assert_eq!(again.changed, Some(false), "{:?}", again.message);
        assert_eq!(std::fs::read(record_path(&f)).unwrap(), record);
    }

    /// The row fails with a manual step, and the fix writes no record and says the same reason.
    #[cfg(target_os = "linux")]
    fn left_alone(f: &Fixture, old: &str, reason: &str) {
        let present = common_dir_identity::of_path(&f.repo.join(".git")).unwrap();
        let row = row_of(f, IDENTITY);
        let text = message(&row);
        assert!(!row.passed, "{text}");
        assert!(text.contains(reason), "{text}");
        let step = row.fix_command.expect("a manual step");
        assert!(!step.starts_with("fgos doctor --fix"), "{step}");
        let outcome = fixed(f, IDENTITY);
        assert_eq!(outcome.changed, Some(false), "{:?}", outcome.message);
        let said = outcome.message.unwrap();
        assert!(
            said.starts_with("warning: ")
                && said.contains(reason)
                && said.contains(old)
                && said.contains(&present),
            "{said}"
        );
        assert!(!record_path(f).exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_copied_repository_another_machine_and_a_missing_store_are_each_left_alone_with_their_reason(
    ) {
        let copy = Fixture::new("copied");
        let old = renumber(&copy, "fixture-machine");
        std::fs::rename(copy.repo.join(".git"), copy.temp.join("original")).unwrap();
        let status = std::process::Command::new("cp")
            .arg("-a")
            .args([copy.temp.join("original"), copy.repo.join(".git")])
            .status()
            .unwrap();
        assert!(status.success());
        left_alone(&copy, &old, "the inode differs");

        let machine = Fixture::new("othermachine");
        let old = renumber(&machine, "fixture-machine");
        machine.git(&["config", "fgos.machineId", "other-machine"]);
        left_alone(
            &machine,
            &old,
            "the store belongs to machine fixture-machine, and this is other-machine",
        );

        let storeless = Fixture::new("storeless");
        let old = renumber(&storeless, "fixture-machine");
        std::fs::remove_file(layout(&storeless).record()).unwrap();
        left_alone(&storeless, &old, "there is no store.json");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_identity_row_passes_without_a_record_and_says_the_repository_is_not_protected_yet() {
        let f = Fixture::new("unrecorded-identity");
        write_store(&f, "fixture-machine").unwrap();
        assert_eq!(
            message(&row_of(&f, IDENTITY)),
            "the store and journal names are accepted for this repository"
        );
        std::fs::remove_file(record_path(&f)).unwrap();
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(row.passed, "{text}");
        assert!(
            text.contains("a disk renumbering now would refuse this repository")
                && text.contains("the next write records the identity")
                && text.contains("only compacted receipts gets no record"),
            "{text}"
        );
        assert!(!record_path(&f).exists(), "a row writes nothing");

        // Without store.json no sentence speaks for the store.
        write_store(&f, "fixture-machine").unwrap();
        std::fs::remove_file(layout(&f).record()).unwrap();
        let none_read =
            "no recorded name was read (no store.json, and no journal operation shows one)";
        assert_eq!(
            message(&row_of(&f, IDENTITY)),
            format!("{none_read} for this repository")
        );
        std::fs::remove_file(record_path(&f)).unwrap();
        assert_eq!(
            message(&row_of(&f, IDENTITY)),
            format!("{none_read}; no identity record counts yet, and the next write records the identity")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unreadable_journal_names_leave_the_identity_row_to_judge_the_store_name_alone() {
        use std::os::unix::fs::PermissionsExt;
        let f = Fixture::new("journal-unread");
        write_store(&f, "fixture-machine").unwrap();
        std::fs::remove_file(record_path(&f)).unwrap();
        std::fs::create_dir_all(f.repo.join(".git/fgos/git/operations")).unwrap();
        std::fs::set_permissions(
            f.repo.join(".git/fgos"),
            std::fs::Permissions::from_mode(0o770),
        )
        .unwrap();
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(row.passed, "{text}");
        assert!(
            text.contains("the journal's names were not checked")
                && text.contains("chmod go-w")
                && text.contains("none is written until that is corrected"),
            "{text}"
        );
        let old = other_device(&f.repo.join(".git"));
        set_store_name(&f, &old);
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(!row.passed, "{text}");
        assert!(text.contains(&old), "{text}");
        let step = row.fix_command.expect("a manual step");
        assert!(
            step.contains("chmod go-w") && step.contains(IDENTITY_FIX),
            "{step}"
        );
        assert_eq!(fixed(&f, IDENTITY).changed, Some(false));
        assert!(!record_path(&f).exists());

        // Neither sentence speaks for a store.json that is not there.
        std::fs::remove_file(layout(&f).record()).unwrap();
        let unread = "warning: there is no store.json and the journal's names were not checked, so no name was judged";
        let text = message(&row_of(&f, IDENTITY));
        assert!(
            text.starts_with(unread) && text.contains("no identity record counts"),
            "{text}"
        );
        for dir in [".git/fgos", ".git/fgos/git", ".git/fgos/git/operations"] {
            std::fs::set_permissions(f.repo.join(dir), std::fs::Permissions::from_mode(0o700))
                .unwrap();
        }
        write_store(&f, "fixture-machine").unwrap();
        std::fs::remove_file(layout(&f).record()).unwrap();
        std::fs::set_permissions(
            f.repo.join(".git/fgos/git/operations"),
            std::fs::Permissions::from_mode(0o770),
        )
        .unwrap();
        let text = message(&row_of(&f, IDENTITY));
        assert!(
            text.starts_with(unread) && text.ends_with("correct what this names"),
            "{text}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_unsafe_identity_record_fails_the_row_naming_it_and_the_fix_does_not_replace_it() {
        use std::os::unix::fs::PermissionsExt;
        let f = Fixture::new("unsafe-record");
        write_store(&f, "fixture-machine").unwrap();
        let path = record_path(&f);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
        let before = std::fs::read(&path).unwrap();
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(!row.passed, "{text}");
        assert!(text.contains("identity.json cannot be used"), "{text}");
        let step = row.fix_command.expect("a manual step");
        assert!(
            step.contains("owner, mode or link") && step.contains("identity.json"),
            "{step}"
        );
        assert_eq!(fixed(&f, IDENTITY).changed, Some(false));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o666
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_malformed_identity_record_fails_the_row_and_the_fix_replaces_it_so_a_write_succeeds() {
        let f = Fixture::new("malformed-record");
        write_store(&f, "fixture-machine").unwrap();
        write_private(&record_path(&f), b"not a record");
        assert!(write_store(&f, "fixture-machine").is_err());
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(!row.passed, "{text}");
        assert!(
            text.contains("malformed") && text.contains(IDENTITY_FIX),
            "{text}"
        );
        assert_eq!(row.fix_command, None);
        let outcome = fixed(&f, IDENTITY);
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        write_store(&f, "fixture-machine").unwrap();
        assert!(row_of(&f, IDENTITY).passed);

        // With no store.json and no name that needs a record, removing the file is the whole repair.
        std::fs::remove_file(layout(&f).record()).unwrap();
        write_private(&record_path(&f), b"not a record");
        let step = row_of(&f, IDENTITY).fix_command.expect("a manual step");
        assert!(
            step.starts_with("remove ") && step.contains(&record_path(&f).display().to_string()),
            "{step}"
        );
        assert_eq!(fixed(&f, IDENTITY).changed, Some(false));
        assert_eq!(std::fs::read(record_path(&f)).unwrap(), b"not a record");
        std::fs::remove_file(record_path(&f)).unwrap();
        write_store(&f, "fixture-machine").unwrap();
        assert!(record_path(&f).exists());
        assert!(row_of(&f, IDENTITY).passed);

        // A journal name that needs a record keeps the advice to clone.
        let unproven = Fixture::new("malformed-unproven");
        renumber(&unproven, "fixture-machine");
        std::fs::remove_file(layout(&unproven).record()).unwrap();
        write_private(&record_path(&unproven), b"not a record");
        let row = row_of(&unproven, IDENTITY);
        assert_eq!(row.fix_command.as_deref(), Some(FRESH_CLONE));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unfinished_operations_under_two_names_get_a_manual_step_after_which_the_fix_repairs() {
        use fgos_git::wal::Begin;
        let f = Fixture::new("two-names");
        let old = renumber(&f, "fixture-machine");
        let common = f.repo.join(".git");
        let operations = common.join("fgos/git/operations");
        let present_device = {
            use std::os::unix::fs::MetadataExt;
            let m = std::fs::metadata(&common).unwrap();
            format!("{}:{}", m.dev(), m.ino())
        };
        {
            let run = f.run();
            let context = run.git().unwrap();
            let ResolveRepo::Repository(repo) = context
                .driver
                .resolve_repo(&context.root, &context.root)
                .unwrap()
            else {
                panic!("the fixture is a repository");
            };
            let finished = std::fs::read_dir(&operations)
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .file_name()
                .into_string()
                .unwrap();
            for (id, name) in [("left-before", &old), ("left-after", &present_device)] {
                let record = common_dir_identity::Record {
                    v: 1,
                    identity: common_dir_identity::of_path(&common).unwrap(),
                    journal_identity: name.clone(),
                    aliases: vec![old.clone()],
                };
                write_private(&record_path(&f), &serde_json::to_vec(&record).unwrap());
                let journal = Wal::open(&repo).unwrap();
                let mut intent = journal.inspect(&finished).unwrap().intent().clone();
                intent.repo_identity = name.clone();
                if let OperationKind::ConfigChange(change) = &mut intent.kind {
                    change.config_sequence = None;
                }
                let Begin::Created(_) = journal.begin(id, intent, &Seed).unwrap() else {
                    panic!("{id} is new");
                };
            }
            std::fs::remove_file(record_path(&f)).unwrap();
        }
        let row = row_of(&f, IDENTITY);
        let text = message(&row);
        assert!(!row.passed, "{text}");
        assert!(
            text.contains("two names")
                && text.contains("left-before")
                && text.contains("left-after"),
            "{text}"
        );
        let step = row.fix_command.expect("a manual step");
        let copy_first = format!(
            "first copy the whole {} ",
            common.join("fgos/git").display()
        );
        assert!(
            step.starts_with(&copy_first)
                && step.contains(&operations.display().to_string())
                && step.contains("cannot recover a moved operation"),
            "{step}"
        );
        let outcome = fixed(&f, IDENTITY);
        assert_eq!(outcome.changed, Some(false), "{:?}", outcome.message);
        assert!(!record_path(&f).exists());

        std::fs::rename(operations.join("left-after"), f.temp.join("left-after")).unwrap();
        let outcome = fixed(&f, IDENTITY);
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        assert!(row_of(&f, IDENTITY).passed);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_identity_fix_takes_the_machine_id_of_the_git_config_over_the_minted_file() {
        let f = Fixture::new("configured-machine");
        let (_, minted) = fgos_identity::machine::mint(&f.state, "minted-host").unwrap();
        assert_ne!(minted, "clone-machine");
        f.git(&["config", "fgos.machineid", "clone-machine"]);
        renumber(&f, "clone-machine");
        let outcome = fixed(&f, IDENTITY);
        assert_eq!(outcome.changed, Some(true), "{:?}", outcome.message);
        assert!(row_of(&f, IDENTITY).passed);
    }

    #[test]
    fn a_row_or_fix_is_handled_only_when_it_is_a_git_one() {
        let root = std::env::temp_dir();
        let run = Run::new(&root);
        assert!(judge(&run, "store-open-root").is_none());
        assert!(fix(&run, "store-lock-dirs").is_none());
    }
}

//! The publisher a head's `session write` goes through: the existing paths land (`fgos_supervision::land`), composed
//! here for the main checkout of the head's project. Nothing in this file commits, fetches or pushes; it only builds
//! the land's ports and reads what the land asks of its caller.
//!
//! - `catch_up` is the land's own first step alone (`fgos_supervision::land::catch_up`): under the target's merge slot
//!   the main checkout is fast-forwarded to the remote tip before anything is written. A branch with commits its
//!   remote lacks (an earlier publish committed but could not push) comes back as `BranchAhead`.
//! - `path_clean` answers whether the path has no uncommitted change in the main checkout (Git's own status read).
//! - `path_oid` is the git blob id of the file as the main checkout holds it, hashed by the Git door (never written).
//! - `publish` lands the path: only that path is committed with the subject `docs(<role>): write <path>` and the
//!   head's writer key, and the checked-out branch is pushed without force. The gates are the project's `land.gates`
//!   whose `when` matches the path; a land refusal comes back by its own name.
//!
//! The composition root hands it to the supervisor route as a parameter (`fgos_run_supervisor::route::main`).
// The land refusal is a large enum owned by the land door and a few publisher entry points are wired by a later step;
// boxing the refusal or removing the entry points here would change callers outside this file.
#![allow(clippy::result_large_err, clippy::large_enum_variant, dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fgos_config::detect::PathDetectors;
use fgos_git::{
    CommitRequest, GitDriver, HeadFact, Ignored, Inspect, RemoteGrant, RepoHandle, ResolveRepo,
    ResultCode, Submodules, Untracked,
};
use fgos_run_supervisor::route::{CatchUpRefusal, PublishRefusal, WritePublisher};
use fgos_supervision::land::{
    catch_up, land, BacklogIndexFn, BacklogPort, Checkpoint, CheckpointCaller, CheckpointFile,
    CheckpointPort, CheckpointRefusal, CheckpointRequest, Gate, LandCommand, LandConfig, LandPorts,
    LandRefusal, PlanClose, PlanRows, RefusedItem, Regenerate, RenderedBlob, RowRefusal,
    Settlement, ShellRunner, UnclosedRow,
};
use fgos_supervision::pending::PendingFileStore;
use fgos_work_item::model::event::Event;
use fgos_work_item::model::transition::TransitionCtx;
use fgos_work_item::model::view::View;
use fgos_work_item::render::{
    archive_moves, artifact_fields, artifact_fields_of_text, blob_sha, classify, diff, item_fields,
    item_fields_of_text, patch_front, render_artifact_keeping, render_index, render_item_over,
    Change, Classified, Field, Fields, Scope, Verdict,
};
use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, ItemLog};
use serde_json::Value;

use super::backlog_door::{SetItem, WriteOpts};

/// The remote a land publishes to; the same one the sequence counters use.
const REMOTE: &str = "origin";
/// How long the land waits for the main checkout while it holds the merge slot, and for the merge slot itself in the
/// publish step (whose busy refusal is not retried by a ticket).
const WAIT_MS: u64 = 30_000;
/// How long a head's `session write` catch-up waits for a merge slot held by another land before it answers
/// `lock-busy`: brief contention still answers synchronously (the head's client gives up after 70 s), and the head's
/// ticket owns the long wait.
const CATCH_UP_SLOT_WAIT_MS: u64 = 5_000;
/// How long the best-effort pull after a failed publish waits for the merge slot: it only freshens the checkout, so a
/// busy slot is not worth a long wait.
const PULL_AFTER_FAILURE_SLOT_WAIT_MS: u64 = 5_000;
/// Status entries per page (the Git door's own bound) and pages read at most: a checkout with more changed paths than
/// this is not a checkout to write into.
const STATUS_PAGE: usize = 4096;
const MAX_STATUS_PAGES: usize = 25;

/// The publisher a head's `session write` goes through: its catch-up waits `CATCH_UP_SLOT_WAIT_MS` for the merge slot.
pub fn publisher() -> WritePublisher {
    publisher_waiting(CATCH_UP_SLOT_WAIT_MS)
}

/// The publisher whose catch-up waits `catch_up_slot_wait_ms` for a merge slot another land holds. A caller not bound
/// by a head's reply deadline (a land run outside a head) passes `fgos_holder_lock::BUSY_CEILING_MS`, the land door's own
/// ceiling, so it is not refused for contention a running land would wait out.
pub fn publisher_waiting(catch_up_slot_wait_ms: u64) -> WritePublisher {
    WritePublisher {
        catch_up: std::sync::Arc::new(move |root, writer| {
            catch_up_main_within(root, writer, catch_up_slot_wait_ms)
        }),
        path_clean: std::sync::Arc::new(path_clean),
        path_oid: std::sync::Arc::new(path_oid),
        publish: std::sync::Arc::new(publish),
        save: std::sync::Arc::new(save),
        check_records: std::sync::Arc::new(StoreCheckRecords),
    }
}

/// The green `release check` records of this project, kept in its Event Store so a peer machine that synced it
/// finds them. A store that cannot be opened or read answers no record, so the check simply runs.
struct StoreCheckRecords;

impl StoreCheckRecords {
    fn queue(root: &Path) -> Option<(fgos_supervision::queue::Queue, String)> {
        let clone = super::event_store_clone::open(root).ok()??;
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let queue =
            fgos_supervision::queue::Queue::open(&clone.layout, &clone.machine, &writer).ok()?;
        Some((queue, clone.machine))
    }
}

impl fgos_run_supervisor::route::CheckRecords for StoreCheckRecords {
    fn find(&self, root: &Path, tip: &str, checks: &str, env: &str) -> Option<(String, String)> {
        let (queue, _) = Self::queue(root)?;
        let green = queue.check_green(tip, checks, env).ok()??;
        Some((green.machine, green.at))
    }

    fn record(&self, root: &Path, tip: &str, checks: &str, env: &str) {
        let Some((queue, machine)) = Self::queue(root) else {
            return;
        };
        let _ = queue.record_check_green(&fgos_supervision::queue::CheckGreen {
            tip: tip.to_owned(),
            checks: checks.to_owned(),
            env: env.to_owned(),
            machine,
            at: String::new(),
        });
    }
}

/// Edits one tracked file of the main checkout and publishes it to origin, or undoes the edit: catch up under the
/// merge slot (30 s, because a confined caller's request is killed after 60 s), refuse a dirty path or a symlink
/// anywhere along it, read the file, let `edit` turn what it holds into the bytes to publish, write them durably,
/// land that one path as `role`, and on a refusal restore the original bytes (only while they are still our
/// uncommitted edit) and catch up again so this checkout reads the winner of a lost race. Every refusal is one code.
///
/// `wait_ms` bounds every lock wait of the edit (the catch-up's merge slot and checkout waits, the land's, and the
/// catch-up after a refusal), so a caller whose request is killed at a deadline sizes the budget to fit. A wait that
/// runs out is an ordinary refusal and takes the same restore path. `edit` answers `Ok(None)` when the file already
/// says what it should: nothing is written or published and the call returns `Ok(false)`; `Ok(true)` means the edit
/// reached origin.
pub fn publish_edit(
    main: &Path,
    path: &str,
    role: &str,
    actor: &str,
    wait_ms: u64,
    edit: impl FnOnce(&str) -> Result<Option<String>, String>,
) -> Result<bool, EditRefusal> {
    catch_up_within(main, actor, wait_ms, wait_ms).map_err(|e| match e {
        CatchUpRefusal::BranchAhead(_) => "write-branch-ahead".to_owned(),
        CatchUpRefusal::Busy { code, .. } => code,
        CatchUpRefusal::Refused(why) => why.code,
    })?;
    if !path_clean(main, path).map_err(|e| e.code)? {
        return Err("admission-path-dirty".into());
    }
    // A git tree may name symlinks; never follow one into a different directory at write time.
    let mut walked = main.to_path_buf();
    for part in path.split('/') {
        walked.push(part);
        if std::fs::symlink_metadata(&walked)
            .map_err(|_| "admission-path-unreadable")?
            .file_type()
            .is_symlink()
        {
            return Err("admission-path-symlink".into());
        }
    }
    let original =
        std::fs::read_to_string(&walked).map_err(|_| "admission-path-unreadable".to_owned())?;
    let Some(edited) = edit(&original)? else {
        return Ok(false);
    };
    let dir = walked.parent().ok_or("admission-path-unreadable")?;
    let name = walked
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("admission-path-unreadable")?;
    fgos_durable_file::replace_durably(dir, name, edited.as_bytes())
        .map_err(|_| "admission-write-failed")?;
    let edit = SupervisionEdit {
        path,
        original: &original,
        edited: &edited,
    };
    if let Err(why) = publish_with_edit(main, path, role, actor, wait_ms, Some(&edit)) {
        if path_clean(main, path).is_ok_and(|clean| !clean)
            && std::fs::read_to_string(&walked).is_ok_and(|text| text == edited)
        {
            fgos_durable_file::replace_durably(dir, name, original.as_bytes()).map_err(|_| {
                EditRefusal {
                    code: format!("{}:admission-restore-failed", why.refusal.code),
                    items: why.items.clone(),
                }
            })?;
        }
        // A push that lost the race leaves this trunk behind origin: pull it now, so this checkout reads the
        // winner's bytes. Best effort; the next catch-up retries a failure.
        let _ = catch_up_within(main, actor, wait_ms, PULL_AFTER_FAILURE_SLOT_WAIT_MS);
        return Err(EditRefusal {
            code: why.refusal.code,
            items: why.items,
        });
    }
    Ok(true)
}

/// Why `publish_edit` refused: the one code, and the backlog items the index builder named with the rule each
/// broke (empty when the refusal names none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditRefusal {
    pub code: String,
    pub items: Vec<RefusedItem>,
}

impl From<String> for EditRefusal {
    fn from(code: String) -> Self {
        Self {
            code,
            items: Vec::new(),
        }
    }
}

impl From<&str> for EditRefusal {
    fn from(code: &str) -> Self {
        code.to_owned().into()
    }
}

/// Commits exactly `paths` of the linked worktree `checkout` on its checked-out branch with `message`, as `writer`:
/// one ScopedCommit over the literal paths. Nothing is fetched or pushed and no merge slot is taken. A commit that
/// changes nothing is refused `save-nothing-to-commit`.
fn save(
    checkout: &Path,
    paths: &[String],
    message: &str,
    writer: &str,
) -> Result<String, PublishRefusal> {
    let (state, _) = fgos_holder_lock::state_root();
    save_in(&state, checkout, paths, message, writer)
}

fn save_in(
    state: &Path,
    checkout: &Path,
    paths: &[String],
    message: &str,
    writer: &str,
) -> Result<String, PublishRefusal> {
    let driver = GitDriver::new(state).map_err(|e| refusal("save-git-unavailable", e.cause))?;
    let repo = match driver
        .resolve_repo(checkout, checkout)
        .map_err(|e| refusal("save-git-unavailable", e.cause))?
    {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => {
            return Err(refusal(
                "save-not-a-repository",
                checkout.display().to_string(),
            ))
        }
    };
    let custody = fgos_git::acquire_checkout_custody(&repo, checkout)
        .map_err(|e| refusal("save-custody-unavailable", e.cause))?;
    let held = || {
        fgos_holder_lock::BorrowedHandle::new(&custody)
            .map(|h| vec![h])
            .map_err(|e| refusal("save-custody-unavailable", format!("{e:?}")))
    };
    let mut baseline = driver
        .preflight_commit(&repo, held()?, None)
        .map_err(|e| refusal("save-preflight-refused", e.cause))?;
    // The head edited these files before the save: they are the changes to commit, not dirt that existed before the
    // work. Every other dirty path stays in the baseline, so it is never selected.
    baseline.dirty.retain(|(path, _)| !paths.contains(path));
    let request = CommitRequest {
        writes: paths.to_vec(),
        message: message.to_owned(),
    };
    let result = driver
        .scoped_commit(
            &repo,
            held()?,
            &baseline,
            &request,
            writer,
            &operation_id(),
            &fgos_git::wal::OsFileSystem,
        )
        .map_err(|e| refusal("save-commit-refused", e.cause))?;
    match (result.status, result.oid) {
        (ResultCode::Unchanged, _) => Err(refusal(
            "save-nothing-to-commit",
            format!("{} has no change to commit", paths.join(", ")),
        )),
        (ResultCode::Committed, Some(oid)) => Ok(oid.as_str().to_owned()),
        (status, _) => Err(refusal(
            "save-commit-refused",
            format!("the commit answered {status:?}"),
        )),
    }
}

fn refusal(code: &str, detail: impl Into<String>) -> PublishRefusal {
    PublishRefusal {
        code: code.to_owned(),
        detail: detail.into(),
    }
}

/// Keep the failing boundary and Git's own classification/cause in the reply, including structured diagnostics.
fn git_unavailable(step: &str, error: fgos_git::OperationError) -> PublishRefusal {
    let code = serde_json::to_value(error.code).expect("Git result code serializes");
    let mut detail = format!(
        "{step}: {}: {}",
        code.as_str().expect("Git result code is a token"),
        error.cause
    );
    if let Some(diagnostic) = error.detail {
        detail.push_str(&format!("; {diagnostic}"));
    }
    refusal("write-git-unavailable", detail)
}

struct Checkout {
    driver: GitDriver,
    repo: RepoHandle,
    main: PathBuf,
}

/// The main checkout `root` is, opened. A head works in the main checkout; any other directory has no land to join.
fn open(root: &Path) -> Result<Checkout, PublishRefusal> {
    let main = fgos_git::main_checkout_root(root)
        .map_err(|e| refusal("write-root-unreadable", e.cause))?
        .ok_or_else(|| refusal("write-root-not-a-repository", root.display().to_string()))?;
    let same = std::fs::canonicalize(root).is_ok_and(|real| real == main);
    if !same {
        return Err(refusal(
            "write-root-not-main-checkout",
            format!(
                "{} is not the main checkout {}",
                root.display(),
                main.display()
            ),
        ));
    }
    let (state, _) = fgos_holder_lock::state_root();
    let driver = GitDriver::new(&state).map_err(|e| git_unavailable("driver", e))?;
    let repo = match driver
        .resolve_repo(&main, &main)
        .map_err(|e| git_unavailable("resolve-repo", e))?
    {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => {
            return Err(refusal(
                "write-root-not-a-repository",
                main.display().to_string(),
            ))
        }
    };
    Ok(Checkout { driver, repo, main })
}

/// Whether `path` has no uncommitted change (tracked, staged, unmerged or untracked) in the main checkout of `root`.
fn path_clean(root: &Path, path: &str) -> Result<bool, PublishRefusal> {
    let checkout = open(root)?;
    let mut cursor = None;
    for _ in 0..MAX_STATUS_PAGES {
        let page = checkout
            .driver
            .status(
                &checkout.repo,
                Untracked::Normal,
                Submodules::IgnoreDirty,
                Ignored::Excluded,
                cursor,
                STATUS_PAGE,
            )
            .map_err(|e| refusal("write-status-unreadable", e.cause))?;
        if page
            .entries
            .iter()
            .any(|entry| entry.path == path.as_bytes())
        {
            return Ok(false);
        }
        if page.complete {
            return Ok(true);
        }
        cursor = page.next_cursor;
    }
    Err(refusal(
        "write-status-unreadable",
        "the checkout has too many changed paths to read",
    ))
}

/// The git blob id of the file `path` as the main checkout of `root` holds it, computed by the Git door without
/// installing the object. A symlink or a non-file is refused: only a regular granted file has a content to compare.
fn path_oid(root: &Path, path: &str) -> Result<String, PublishRefusal> {
    let checkout = open(root)?;
    let file = checkout.main.join(path);
    let unreadable = |e: std::io::Error| refusal("write-path-unreadable", format!("{path}: {e}"));
    if !std::fs::symlink_metadata(&file)
        .map_err(unreadable)?
        .is_file()
    {
        return Err(refusal(
            "write-path-unreadable",
            format!("{path} is not a regular file"),
        ));
    }
    let bytes = std::fs::read(&file).map_err(unreadable)?;
    checkout
        .driver
        .hash_object(&checkout.repo, fgos_git::ObjectType::Blob, &bytes)
        .map(|oid| oid.as_str().to_owned())
        .map_err(|e| git_unavailable("hash-object", e))
}

/// The project's `land.gates` and `land.regenerate` through the config door: project over global over the standard.
fn land_config(main: &Path) -> Result<LandConfig, PublishRefusal> {
    let unreadable = |detail: String| refusal("land-config-unreadable", detail);
    let detectors = PathDetectors {
        path: std::env::var_os("PATH"),
    };
    let ctx =
        fgos_config::machine::context(&detectors).map_err(|e| unreadable(e.code.to_owned()))?;
    let roots = fgos_config::provider::roots(main).map_err(|e| unreadable(e.detail))?;
    let snapshot =
        fgos_config::snapshot::snapshot(&ctx, &roots).map_err(|e| unreadable(format!("{e:?}")))?;
    land_config_of(&snapshot.value).map_err(unreadable)
}

pub fn land_config_of(config: &Value) -> Result<LandConfig, String> {
    let strings = |value: &Value| -> Result<Vec<String>, String> {
        match value {
            Value::Null => Ok(Vec::new()),
            Value::Array(items) => items
                .iter()
                .map(|v| v.as_str().map(str::to_owned))
                .collect::<Option<_>>()
                .ok_or_else(|| "a land path list holds a non-string".to_owned()),
            _ => Err("a land path list is not a list".to_owned()),
        }
    };
    let gates = match &config["land"]["gates"] {
        Value::Null => Vec::new(),
        Value::Array(items) => items
            .iter()
            .map(|gate| {
                Ok(Gate {
                    run: gate["run"]
                        .as_str()
                        .ok_or_else(|| "a land gate has no run command".to_owned())?
                        .to_owned(),
                    when: strings(&gate["when"])?,
                })
            })
            .collect::<Result<_, String>>()?,
        _ => return Err("land.gates is not a list".to_owned()),
    };
    let regenerate = match &config["land"]["regenerate"] {
        Value::Null => None,
        value => Some(Regenerate {
            run: value["run"]
                .as_str()
                .ok_or_else(|| "land.regenerate has no run command".to_owned())?
                .to_owned(),
            files: strings(&value["files"])?,
            when: strings(&value["when"])?,
        }),
    };
    Ok(LandConfig { gates, regenerate })
}

static OPERATIONS: AtomicU64 = AtomicU64::new(0);

/// A fresh operation id on every call: process, clock and a counter, in the characters the Git journal accepts.
fn operation_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "session-write-{}-{nanos}-{}",
        std::process::id(),
        OPERATIONS.fetch_add(1, Ordering::Relaxed)
    )
}

/// The branch the main checkout is on: a paths land commits that branch, so it is the target.
fn checked_out_branch(checkout: &Checkout) -> Result<String, PublishRefusal> {
    match checkout.driver.resolve_head(&checkout.repo) {
        Ok(HeadFact::Attached { target, .. }) => target
            .as_str()
            .strip_prefix("refs/heads/")
            .map(str::to_owned),
        _ => None,
    }
    .ok_or_else(|| {
        refusal(
            "land-target-not-checked-out",
            "the main checkout is not on a branch",
        )
    })
}

/// Identity's proof that a writer session is gone, the same one `wiring/git_incidents.rs` gives `fgos git recover`
/// (that module is not compiled into the test crates that include this file): Identity holds the session and its
/// agent head and CLI process are judged gone.
fn writer_is_dead(state: &Path) -> impl Fn(&str) -> bool + '_ {
    move |writer| {
        fgos_identity::directory::session_proven_dead(
            state,
            writer,
            &fgos_process::facts::judge_here,
        )
    }
}

fn grant(checkout: &Checkout) -> Result<RemoteGrant, PublishRefusal> {
    Ok(RemoteGrant {
        name: REMOTE.to_owned(),
        pinned_url: Inspect::remote_url(&checkout.driver, &checkout.repo, REMOTE)
            .map_err(|e| refusal("write-remote-unreadable", e.cause))?,
    })
}

/// One catch-up attempt before the write, waiting up to `slot_wait_ms` for the target's merge slot. The merge slot is
/// the first lock a catch-up takes and nothing else is held while it waits, so a caller that is not retried by a ticket
/// may pass the full `BUSY_CEILING_MS`. Busy returns to the caller: the publisher owns no retry budget.
pub fn catch_up_main_within(
    root: &Path,
    writer: &str,
    slot_wait_ms: u64,
) -> Result<(), CatchUpRefusal> {
    catch_up_within(root, writer, WAIT_MS, slot_wait_ms)
}

/// [`catch_up_main_within`] with the checkout wait the land holds the slot for given too.
fn catch_up_within(
    root: &Path,
    writer: &str,
    wait_ms: u64,
    slot_wait_ms: u64,
) -> Result<(), CatchUpRefusal> {
    let checkout = open(root).map_err(CatchUpRefusal::Refused)?;
    let target = checked_out_branch(&checkout).map_err(CatchUpRefusal::Refused)?;
    let grant = grant(&checkout).map_err(CatchUpRefusal::Refused)?;
    let (state, _) = fgos_holder_lock::state_root();
    let writer_is_dead = writer_is_dead(&state);
    let ports = LandPorts {
        git: &checkout.driver,
        repo: &checkout.repo,
        remote: &grant,
        writer,
        operation_id: &operation_id,
        runner: &ShellRunner,
        writer_is_dead: &writer_is_dead,
        log_dir: &checkout.main.join(".fgos").join("runtime").join("land"),
        wait_ms,
        slot_wait_ms,
        backlog_index: None,
        worktree_removal: None,
        load_1m: None,
        capacity: None,
    };
    let command = LandCommand {
        target: Some(target),
        ..LandCommand::default()
    };
    catch_up(&command, &ports).map_err(|why| match why.code.as_str() {
        "land-target-ahead" => CatchUpRefusal::BranchAhead(why.detail),
        _ if why.retryable => CatchUpRefusal::Busy {
            code: why.code,
            detail: why.detail,
        },
        _ => CatchUpRefusal::Refused(refusal(&why.code, why.detail)),
    })
}

/// The item contract and the backlog index generator live in the sibling `portfolio` module.
use super::portfolio;

/// Before a backlog item file is committed: it must hold the item frontmatter contract and sit at its convention path
/// `plans/backlog/<id>-<slug>.md` (`write-item-invalid` otherwise; the request takes back a file it created), and a
/// file Git does not track yet takes a minted id. The generated index is not written here: the land door writes and
/// commits it with the row.
fn check_backlog_item(checkout: &Checkout, path: &str) -> Result<(), PublishRefusal> {
    let invalid = |detail: String| refusal("write-item-invalid", detail);
    let text = std::fs::read_to_string(checkout.main.join(path))
        .map_err(|e| refusal("write-path-unreadable", format!("{path}: {e}")))?;
    let item =
        portfolio::read_backlog_item(Path::new(path), &text).map_err(|e| invalid(e.to_string()))?;
    let slug = item
        .filename
        .strip_prefix(&format!("{}-", item.id))
        .and_then(|rest| rest.strip_suffix(".md"))
        .filter(|slug| !slug.is_empty());
    if slug.is_none() {
        return Err(invalid(format!(
            "{path}: the file name must be {}-<slug>.md",
            item.id
        )));
    }
    let tracked = portfolio::tracked_item_paths(&checkout.driver, &checkout.repo)
        .map_err(|cause| refusal("write-status-unreadable", cause))?;
    // A file Git does not track yet is a new item: it takes a minted id, never a pre-minting shape.
    if !tracked.contains(path) && !portfolio::is_valid_backlog_id(&item.id) {
        return Err(invalid(format!(
            "{path}: a new item takes a minted id (fgos identity mint backlog), not '{}'",
            item.id
        )));
    }
    Ok(())
}

/// Lands `path` from the main checkout of `root` for the head holding `role`, written as `writer`. Returns the commit.
fn publish(root: &Path, path: &str, role: &str, writer: &str) -> Result<String, PublishRefusal> {
    publish_within(root, path, role, writer, WAIT_MS).map_err(|failed| failed.refusal)
}

/// A refused publication: the head-facing refusal, and the backlog items the index builder named with the rule
/// each broke (empty when the refusal names none).
#[derive(Debug)]
pub struct PublishFailure {
    pub refusal: PublishRefusal,
    pub items: Vec<RefusedItem>,
}

impl From<PublishRefusal> for PublishFailure {
    fn from(refusal: PublishRefusal) -> Self {
        Self {
            refusal,
            items: Vec::new(),
        }
    }
}

/// [`publish`] whose merge-slot and checkout waits are `wait_ms`.
pub fn publish_within(
    root: &Path,
    path: &str,
    role: &str,
    writer: &str,
    wait_ms: u64,
) -> Result<String, PublishFailure> {
    publish_with_edit(root, path, role, writer, wait_ms, None)
}

/// Only `publish_edit`, after catching up and checking the original path, supplies this provenance. A head's
/// ordinary publish and every branch land still reverse-load all their bytes.
struct SupervisionEdit<'a> {
    path: &'a str,
    original: &'a str,
    edited: &'a str,
}

fn publish_with_edit(
    root: &Path,
    path: &str,
    role: &str,
    writer: &str,
    wait_ms: u64,
    edit: Option<&SupervisionEdit<'_>>,
) -> Result<String, PublishFailure> {
    let checkout = open(root)?;
    if portfolio::backlog_item_name(path).is_some() {
        check_backlog_item(&checkout, path)?;
    }
    let config = land_config(&checkout.main)?;
    let grant = grant(&checkout)?;
    // The land command's own builder: the door writes the index into the row's commit.
    let index = |root: &Path, committing: &[String]| {
        portfolio::backlog_index(&checkout.driver, &checkout.repo, root, committing)
    };
    let (state, _) = fgos_holder_lock::state_root();
    let writer_is_dead = writer_is_dead(&state);
    let command = LandCommand {
        target: Some(checked_out_branch(&checkout)?),
        paths: Some(vec![path.to_owned()]),
        message: format!("docs({role}): write {path}"),
        ..LandCommand::default()
    };
    with_backlog_port_and_edit(
        &checkout.main,
        writer,
        resolve_checkpoint_caller(writer),
        &index,
        edit,
        |port| {
            let ports = LandPorts {
                git: &checkout.driver,
                repo: &checkout.repo,
                remote: &grant,
                writer,
                operation_id: &operation_id,
                runner: &ShellRunner,
                writer_is_dead: &writer_is_dead,
                log_dir: &checkout.main.join(".fgos").join("runtime").join("land"),
                wait_ms,
                slot_wait_ms: wait_ms,
                backlog_index: Some(port),
                worktree_removal: None,
                load_1m: None,
                capacity: None,
            };
            land(&command, &config, &ports)
        },
    )
    .inspect(|landed| {
        // The land is published; what settling its checkpoint could not do is the land's own warning.
        if let Some(warning) = &landed.checkpoint_warning {
            eprintln!("warning: {warning}");
        }
    })
    .map(|landed| landed.main_sha)
    .map_err(|why| {
        let detail = why.detail_with_note();
        // A row the index refuses is the request's own invalid file; any other index failure is a write failure.
        let code = match why.code.as_str() {
            "land-backlog-index-failed" if why.row_invalid => "write-item-invalid",
            "land-backlog-index-failed" => "write-index-failed",
            other => other,
        };
        PublishFailure {
            refusal: refusal(code, detail),
            items: why.items,
        }
    })
}

// ---- the portfolio checkpoint ----------------------------------------------------------------------------------

fn caller_info_of(caller: &CheckpointCaller) -> CallerInfo {
    CallerInfo {
        handle: caller.handle.clone(),
        roles: caller.roles.clone(),
        machine: caller.machine.clone(),
        is_agent: caller.is_agent,
    }
}

/// Resolves the checkpoint's caller once per land through the Identity door (`IdentityCaller`, which checks
/// `agent_in_ancestry` from this process's own PID upward and fails closed when the process table cannot be
/// read). Fails closed as an agent whenever the caller cannot be resolved.
pub fn resolve_checkpoint_caller(writer: &str) -> CheckpointCaller {
    let (state_root, _) = fgos_holder_lock::state_root();
    resolve_checkpoint_caller_at(&state_root, std::process::id(), writer)
}

/// [`resolve_checkpoint_caller`] against an explicit `state_root` and `pid`.
pub fn resolve_checkpoint_caller_at(state_root: &Path, pid: u32, writer: &str) -> CheckpointCaller {
    use fgos_questions::caller::CallerSource;
    match (super::portfolio::question_ports::IdentityCaller {
        state_root: state_root.to_path_buf(),
        pid,
        pane: None,
    })
    .caller()
    {
        Ok(caller) => CheckpointCaller {
            handle: caller.handle,
            roles: caller.roles,
            machine: caller.machine,
            is_agent: caller.is_agent,
        },
        Err(_) => CheckpointCaller {
            handle: writer.to_owned(),
            roles: Vec::new(),
            machine: fgos_identity::machine_info(state_root)
                .map(|info| info.id)
                .unwrap_or_default(),
            is_agent: true,
        },
    }
}

struct ResolvedCaller(CallerInfo);

impl Caller for ResolvedCaller {
    fn caller(&self) -> Result<CallerInfo, fgos_work_item::Refusal> {
        Ok(self.0.clone())
    }
}

/// A land writes no claim: the claim ref belongs to the claim verb.
struct NoClaims;

impl ClaimRef for NoClaims {
    fn create(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new("claims-unavailable"))
    }
    fn advance(&self, _: &str, _: &str, _: &str) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new("claims-unavailable"))
    }
    fn read_holder(&self, _: &str) -> Result<Option<ClaimHolder>, fgos_work_item::Refusal> {
        Ok(None)
    }
    fn delete(&self, _: &str, _: &str) -> Result<(), fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new("claims-unavailable"))
    }
}
//
// What a land that touches the portfolio does with the work-item record: it imports the valid hand edits of rendered
// fields (a refused one stops the land, a both-sides one asks the owner once), re-renders what changed in the store
// since the last checkpoint (items, plans, discussions, `plans/backlog.md`, the archive moves), carries the pending
// row files, and a plan turning done closes the items it cites as store events. The pure rules are the work-item
// crate's (`classify`, `render_item_over`, `render_artifact`, `render_index`, `archive_moves`); this is their wiring.

pub use super::backlog_host::RenderLedger;

/// A question for the owner about a field the store and a landed file both changed since the last render.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OwnerQuestion {
    pub reference: String,
    pub headline: String,
    pub what: String,
    pub cause: String,
    pub store_value: String,
    pub file_value: String,
}

/// What the checkpoint reads and writes: the door over the record, the main checkout (the ledger's home) and the way
/// a question reaches the owner.
pub struct CheckpointEnv<'a> {
    pub door: &'a super::backlog_door::Door<'a>,
    pub main: &'a Path,
    pub ask: &'a dyn Fn(&OwnerQuestion) -> Result<(), String>,
}

fn checkpoint_refusal(code: &str, detail: impl Into<String>) -> CheckpointRefusal {
    CheckpointRefusal {
        code: code.to_owned(),
        detail: detail.into(),
    }
}

fn from_record(refusal: &fgos_work_item::Refusal) -> CheckpointRefusal {
    checkpoint_refusal(&refusal.code, super::backlog_door::refusal_text(refusal))
}

const ITEM_DIRS: [&str; 2] = ["plans/backlog/", "plans/backlog-archive/"];

/// The id an item file names in its frontmatter.
fn item_id_of(text: &str) -> Option<String> {
    let parts = fgos_work_item::render::split(text)?;
    fgos_work_item::render::entries(parts.front)
        .into_iter()
        .find(|e| e.key == "id")
        .and_then(|e| e.field.text().map(str::to_owned))
}

/// The store target a portfolio file renders, with its scope: an item id, `plan:<dir>` or `discussion:<ds-id>`.
fn target_of(path: &str, text: &str) -> Option<(String, Scope)> {
    if ITEM_DIRS.iter().any(|dir| {
        path.strip_prefix(dir)
            .is_some_and(|name| name.ends_with(".md") && !name.contains('/'))
    }) {
        return item_id_of(text).map(|id| (id, Scope::Item));
    }
    let rest = path.strip_prefix("plans/")?;
    if let Some(dir) = rest
        .strip_prefix("discussions/")
        .and_then(|r| r.strip_suffix("/DISCUSSION.md"))
        .filter(|d| !d.contains('/'))
    {
        return portfolio::discussion_id(dir)
            .map(|id| (format!("discussion:{id}"), Scope::Discussion));
    }
    let dir = rest.strip_suffix("/plan.md").filter(|d| !d.contains('/'))?;
    (dir != "discussions").then(|| (format!("plan:{dir}"), Scope::Plan))
}

fn read_file_if_present(path: &Path, display: &str) -> Result<Option<String>, CheckpointRefusal> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(checkpoint_refusal(
            "land-checkpoint-unreadable",
            format!("{display}: {e}"),
        )),
    }
}

fn read_dir_if_present(
    path: &Path,
    display: &str,
) -> Result<Option<Vec<std::fs::DirEntry>>, CheckpointRefusal> {
    let listing = match std::fs::read_dir(path) {
        Ok(listing) => listing,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(checkpoint_refusal(
                "land-checkpoint-unreadable",
                format!("{display}: {e}"),
            ))
        }
    };
    let mut entries = Vec::new();
    for entry in listing {
        entries.push(entry.map_err(|e| {
            checkpoint_refusal("land-checkpoint-unreadable", format!("{display}: {e}"))
        })?);
    }
    Ok(Some(entries))
}

/// The repo path of an artifact's file, found under `root`.
fn artifact_path(root: &Path, address: &str) -> Result<Option<String>, CheckpointRefusal> {
    if let Some(dir) = address.strip_prefix("plan:") {
        return Ok(Some(format!("plans/{dir}/plan.md")));
    }
    let Some(id) = address.strip_prefix("discussion:") else {
        return Ok(None);
    };
    let Some(entries) = read_dir_if_present(&root.join("plans/discussions"), "plans/discussions")?
    else {
        return Ok(None);
    };
    Ok(entries
        .into_iter()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|name| portfolio::discussion_id(name).as_deref() == Some(id))
        .map(|name| format!("plans/discussions/{name}/DISCUSSION.md")))
}

/// The version a render is stamped with: the target's last accepted event, and for a plan each phase's too.
fn version_of(view: &View, address: &str) -> String {
    let mut version = view.version(address).to_owned();
    if address.starts_with("plan:") {
        let prefix = format!("{address}#phase-");
        for key in view.artifacts.keys().filter(|k| k.starts_with(&prefix)) {
            version.push_str(&format!(";{key}={}", view.version(key)));
        }
    }
    version
}

/// The file `text` with each of `reverted` put back to its last-render value.
fn with_reverted(text: &str, reverted: &[&Change]) -> String {
    let Some(parts) = fgos_work_item::render::split(text) else {
        return text.to_owned();
    };
    let order: Vec<String> = fgos_work_item::render::entries(parts.front)
        .into_iter()
        .map(|e| e.key)
        .collect();
    let order: Vec<&str> = order.iter().map(String::as_str).collect();
    let edits: Vec<(&str, Option<&Field>)> = reverted
        .iter()
        .map(|c| (c.field.as_str(), c.was.as_ref()))
        .collect();
    format!(
        "{}{}{}{}",
        parts.head,
        patch_front(parts.front, &order, &edits),
        parts.close,
        parts.body
    )
}

fn topic_of_dir(dir: &str) -> &str {
    match dir.strip_prefix("ds-") {
        Some(rest) if rest.len() > 11 && rest.as_bytes()[10] == b'-' => &rest[11..],
        _ => dir,
    }
}

fn parse_discussion_q(reference: &str) -> Option<(&str, usize)> {
    let rest = reference.strip_prefix("discussion:")?;
    let (topic, q) = rest.split_once("#Q")?;
    let n = q.parse::<usize>().ok()?;
    Some((topic, n))
}

fn store_discussion_ordinals(
    main: &Path,
) -> Result<std::collections::BTreeMap<String, usize>, CheckpointRefusal> {
    let mut ordinals = std::collections::BTreeMap::new();
    let Some(log) = super::identity_log::StoreLogDoor
        .open_store(main, "questions-reader", fgos_questions::record::STREAM)
        .map_err(|e| {
            checkpoint_refusal(
                "land-question-store-unreadable",
                format!("{}: {}", e.reason, e.detail),
            )
        })?
    else {
        return Ok(ordinals);
    };
    let (envelopes, _) = log.envelopes().map_err(|e| {
        checkpoint_refusal(
            "land-question-store-unreadable",
            format!("{}: {}", e.reason, e.detail),
        )
    })?;
    let events: Vec<_> = envelopes
        .into_iter()
        .map(|e| fgos_questions::store::LoggedEvent {
            event_type: e.event_type,
            payload: e.payload,
        })
        .collect();
    let fold = fgos_questions::store::fold(&events);
    for question in fold.questions() {
        if let Some((topic, n)) = parse_discussion_q(&question.asked.origin.value) {
            ordinals
                .entry(topic.to_owned())
                .and_modify(|max| *max = (*max).max(n))
                .or_insert(n);
        }
    }
    Ok(ordinals)
}

/// The ref an owner question about a file of this land is filed under: the land's own plan or discussion, in a form
/// the question store accepts (`discussion:<dir>#Q<n>`, `plan:<dir>`). A land of items alone has none, and the
/// checkpoint refuses it by name rather than invent one. `next_discussion_ordinal` returns the discussion's own next
/// question ordinal `n`.
fn question_ref(
    committing: &[String],
    next_discussion_ordinal: &mut dyn FnMut(&str) -> usize,
) -> Option<String> {
    for path in committing {
        let rest = path.strip_prefix("plans/").unwrap_or("");
        if let Some(dir) = rest
            .strip_prefix("discussions/")
            .and_then(|r| r.split('/').next())
        {
            return Some(format!(
                "discussion:{dir}#Q{}",
                next_discussion_ordinal(dir)
            ));
        }
        if let Some(dir) = rest.strip_suffix("/plan.md") {
            return Some(format!("plan:{dir}"));
        }
    }
    None
}

/// A store write the checkpoint's view assumed and the land's publish makes real, kept as the land's opaque
/// `after_publish` payload (JSON).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
enum Deferred {
    SupervisionClaim(PublishedClaim),
    Import {
        target: String,
        was: String,
        now: String,
    },
    SetArtifact {
        address: String,
        status: String,
    },
    Close {
        id: String,
        /// The plan whose `done` closes the row; it names itself in the status event's reason.
        #[serde(default)]
        plan: Option<String>,
    },
    SetStatus {
        id: String,
        status: Option<String>,
        status_c: Option<String>,
        /// The plan that closes a row whose file says `done` while the store does not yet.
        #[serde(default)]
        plan: Option<String>,
    },
    Ask {
        key: String,
        question: OwnerQuestion,
    },
}

/// The legacy supervision claim, backed by this invocation's exact bytes on origin rather than a work-item claim
/// ref. This adapter reuses the record door's claim event/envelope checks; it grants no claim to ordinary lands.
/// It is dry-run only at load, and recorded for real only after Git acknowledges publication.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct PublishedClaim {
    address: String,
    holder: String,
    host: String,
    base: String,
    claim_ref: String,
}

impl PublishedClaim {
    fn record(&self, door: &super::backlog_door::Door<'_>) -> Result<(), fgos_work_item::Refusal> {
        let claim_door = super::backlog_door::Door {
            claims: self,
            ..door_with(door, door.caller, door.log)
        };
        claim_door
            .claim(
                &self.address,
                &self.holder,
                Some(&self.base),
                &WriteOpts::default(),
            )
            .map(|_| ())
    }
}

impl ClaimRef for PublishedClaim {
    fn create(
        &self,
        address: &str,
        holder: &str,
        _: &str,
        base: &str,
    ) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        if address != self.address || holder != self.holder || base != self.base {
            return Err(fgos_work_item::Refusal::new("claims-unavailable"));
        }
        Ok(ClaimHolder {
            holder: self.holder.clone(),
            host: self.host.clone(),
            base: self.base.clone(),
            claim_ref: self.claim_ref.clone(),
        })
    }
    fn advance(
        &self,
        address: &str,
        holder: &str,
        base: &str,
    ) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        NoClaims.advance(address, holder, base)
    }
    fn read_holder(&self, address: &str) -> Result<Option<ClaimHolder>, fgos_work_item::Refusal> {
        NoClaims.read_holder(address)
    }
    fn delete(&self, address: &str, holder: &str) -> Result<(), fgos_work_item::Refusal> {
        NoClaims.delete(address, holder)
    }
}

/// The events the checkpoint's own view sees on top of the real stream: a dry run of the door's writes, so the render
/// reflects them while the real stream stays untouched until the land is published.
struct OverlayLog<'a> {
    base: &'a dyn ItemLog,
    last: u64,
    extra: std::sync::Mutex<Vec<(u64, Event)>>,
}

impl<'a> OverlayLog<'a> {
    fn new(base: &'a dyn ItemLog, events: &[(u64, Event)]) -> Self {
        Self {
            base,
            last: events.last().map_or(0, |(seq, _)| *seq),
            extra: std::sync::Mutex::default(),
        }
    }
}

/// The stream as one attempt already read it: what a dry run folds over, so the real stream is read once.
struct SnapshotLog<'a> {
    events: &'a [(u64, Event)],
}

impl ItemLog for SnapshotLog<'_> {
    fn append(&self, _: &Event) -> Result<(), fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new(
            "land-checkpoint-store-readonly",
        ))
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, fgos_work_item::Refusal> {
        Ok(self
            .events
            .iter()
            .filter(|(seq, _)| *seq > sequence)
            .cloned()
            .collect())
    }
}

impl ItemLog for OverlayLog<'_> {
    fn append(&self, event: &Event) -> Result<(), fgos_work_item::Refusal> {
        let mut extra = self.extra.lock().expect("overlay lock");
        let seq = self.last + extra.len() as u64 + 1;
        extra.push((seq, event.clone()));
        Ok(())
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, fgos_work_item::Refusal> {
        let mut events = self.base.read_since(sequence)?;
        events.extend(
            self.extra
                .lock()
                .expect("overlay lock")
                .iter()
                .filter(|(seq, _)| *seq > sequence)
                .cloned(),
        );
        Ok(events)
    }
}

/// `door` with another caller and stream (the other fields are shared).
fn door_with<'a>(
    door: &super::backlog_door::Door<'a>,
    caller: &'a dyn Caller,
    log: &'a dyn ItemLog,
) -> super::backlog_door::Door<'a> {
    super::backlog_door::Door {
        log,
        caller,
        registry: door.registry,
        clock: door.clock,
        claims: door.claims,
        pending: door.pending,
    }
}

/// The checkpoint of a land: reverse load, then render. See the section header. It reads the store and the files and
/// writes nothing to the store: what the land's files imply (imports, artifact facts, item closes, questions) is
/// applied to a dry-run overlay for the render and handed back as `after_publish`, for `checkpoint_settle` to replay
/// once the land is published.
pub fn checkpoint_load(
    env: &CheckpointEnv<'_>,
    request: &CheckpointRequest<'_>,
) -> Result<Checkpoint, CheckpointRefusal> {
    checkpoint_load_with_edit(env, request, None)
}

fn checkpoint_load_with_edit(
    env: &CheckpointEnv<'_>,
    request: &CheckpointRequest<'_>,
    edit: Option<&SupervisionEdit<'_>>,
) -> Result<Checkpoint, CheckpointRefusal> {
    let ledger = RenderLedger::read(env.main)
        .map_err(|detail| checkpoint_refusal("land-render-ledger-unreadable", detail))?;
    let base_events = env.door.log.read_since(0).map_err(|e| from_record(&e))?;
    let caller = ResolvedCaller(caller_info_of(request.caller));
    let overlay = OverlayLog::new(env.door.log, &base_events);
    let door = door_with(env.door, &caller, &overlay);
    let events = base_events;
    let view = View::fold_converging(events.clone());
    let who = caller.caller().map_err(|e| from_record(&e))?;
    let ctx = TransitionCtx {
        caller_is_person: !who.is_agent,
        ..TransitionCtx::default()
    };
    let mut deferred: Vec<Deferred> = Vec::new();
    let base_cache: std::cell::RefCell<std::collections::BTreeMap<String, Option<String>>> =
        Default::default();
    let base_cached = |path: &str| -> Result<Option<String>, CheckpointRefusal> {
        if let Some(hit) = base_cache.borrow().get(path) {
            return Ok(hit.clone());
        }
        let value = (request.base)(path)?;
        base_cache
            .borrow_mut()
            .insert(path.to_owned(), value.clone());
        Ok(value)
    };
    // The plan files are read at most once, and only when a row's file says `done` while the store does not.
    let working_plans: std::cell::OnceCell<Vec<fgos_work_item::render::CitingPlan>> =
        std::cell::OnceCell::new();
    // The plan that closes `target` and whether this land judged it. Only a plan this land judged and accepted (its
    // committed text) or one the target tip already says `done` closes a row: a `done` in a working file nobody
    // commits is no evidence. Each plan's `source` and `keepOpen` come from the text that gives its status.
    let closing_plan_of = |target: &str| -> Result<Option<(String, bool)>, CheckpointRefusal> {
        let plans = working_plans.get_or_init(|| portfolio::citing_of(request.root).1);
        let mut evidence = Vec::new();
        for plan in plans
            .iter()
            .filter(|plan| plan.source.iter().any(|s| s == target))
        {
            if request.judged.contains(&plan.dir) {
                evidence.push(fgos_work_item::render::CitingPlan {
                    status: "done".to_owned(),
                    ..plan.clone()
                });
                continue;
            }
            let path = format!("plans/{}/plan.md", plan.dir);
            if let Some(tip) = base_cached(&path)?
                .and_then(|text| portfolio::citing_plan_of_text(&plan.dir, &text))
                .filter(|tip| tip.status == "done")
            {
                evidence.push(tip);
            }
        }
        // A plan this land judged answers before one already done at the tip: the tip's plan cannot hide it.
        let judged_only: Vec<_> = evidence
            .iter()
            .filter(|plan| request.judged.contains(&plan.dir))
            .cloned()
            .collect();
        let pick = fgos_work_item::render::index::closing_plan(&judged_only, target)
            .or_else(|| fgos_work_item::render::index::closing_plan(&evidence, target));
        Ok(pick.map(|dir| (dir.to_owned(), request.judged.iter().any(|j| j == dir))))
    };

    // 1. Reverse load: every portfolio file this land commits (plus any store-known portfolio file on the target
    // tip whose worktree file is absent from our ledger or differs from its recorded sha) that differs from its
    // last render. Unchanged ledgered files skip `request.base` completely.
    let mut candidates: Vec<(String, String)> = Vec::new();
    let mut seen_paths: std::collections::BTreeSet<String> = Default::default();
    for path in request.committing {
        if !seen_paths.insert(path.clone()) {
            continue;
        }
        if let Some(mut text) = read_file_if_present(&request.root.join(path), path)? {
            if let Some(edit) = edit.filter(|edit| edit.path == path) {
                if text != edit.edited {
                    return Err(checkpoint_refusal("land-supervision-edit-stale", path));
                }
                // Classify the bytes the door read, not its own validated change. Any hand edit already on
                // the target tip still goes through the usual classifier, even in this same file.
                text = edit.original.to_owned();
            }
            candidates.push((path.clone(), text));
        }
    }
    let mut item_dir_files: Vec<(String, String)> = Vec::new();
    if !view.items.is_empty() {
        for dir in ITEM_DIRS {
            let Some(listing) = read_dir_if_present(&request.root.join(dir), dir)? else {
                continue;
            };
            for entry in listing {
                let path = format!("{dir}{}", entry.file_name().to_string_lossy());
                if !path.ends_with(".md") {
                    continue;
                }
                if let Some(text) = read_file_if_present(&entry.path(), &path)? {
                    item_dir_files.push((path, text));
                }
            }
        }
    }
    for (path, worktree_text) in &item_dir_files {
        if seen_paths.contains(path) {
            continue;
        }
        let Some((target, scope)) = target_of(path, worktree_text) else {
            continue;
        };
        if scope == Scope::Item && !view.items.contains_key(&target) {
            continue;
        }
        if ledger
            .renders
            .get(&target)
            .is_some_and(|last| last.path == *path && last.sha == blob_sha(worktree_text))
        {
            continue;
        }
        seen_paths.insert(path.clone());
        if let Some(tip_text) = base_cached(path)? {
            candidates.push((path.clone(), tip_text));
        }
    }
    let mut known_artifacts: std::collections::BTreeSet<String> = Default::default();
    for key in view.artifacts.keys() {
        let address = key.split('#').next().unwrap_or(key);
        if address.starts_with("plan:") || address.starts_with("discussion:") {
            known_artifacts.insert(address.to_owned());
        }
    }
    for address in known_artifacts {
        let Some(path) = artifact_path(request.root, &address)? else {
            continue;
        };
        if seen_paths.contains(&path) {
            continue;
        }
        if let Some(worktree_text) = read_file_if_present(&request.root.join(&path), &path)? {
            if ledger
                .renders
                .get(&address)
                .is_some_and(|last| last.path == path && last.sha == blob_sha(&worktree_text))
            {
                continue;
            }
        }
        seen_paths.insert(path.clone());
        if let Some(tip_text) = base_cached(&path)? {
            candidates.push((path, tip_text));
        }
    }

    let mut refusals = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut applies: Vec<(String, Scope, String, String, String, Vec<Classified>)> = Vec::new();
    let mut questions = Vec::new();
    for (path, text) in candidates {
        let Some((target, scope)) = target_of(&path, &text) else {
            continue;
        };
        if scope == Scope::Item && !view.items.contains_key(&target) {
            continue;
        }
        // The last render: this machine's record, else the store's own render over the target tip file (never the raw
        // tip text itself, which would skip a hand edit already on the tip and let step 2 overwrite it).
        let (last_text, since, tip_fields) = match ledger.renders.get(&target) {
            Some(last) => {
                if blob_sha(&text) == last.sha {
                    continue;
                }
                (
                    last.text.clone(),
                    events
                        .iter()
                        .skip(usize::try_from(last.position).unwrap_or(usize::MAX))
                        .map(|(_, e)| e.clone())
                        .collect::<Vec<Event>>(),
                    None,
                )
            }
            None => {
                let Some(tip_text) = base_cached(&path)? else {
                    continue;
                };
                let store_render = match scope {
                    Scope::Item => {
                        render_item_over(&view, &target, &tip_text)
                            .map_err(|e| from_record(&e))?
                            .text
                    }
                    _ => render_artifact_keeping(
                        &view,
                        &target,
                        &tip_text,
                        never_claimed(&events, &target),
                    )
                    .map_err(|e| from_record(&e))?,
                };
                if blob_sha(&text) == blob_sha(&store_render) {
                    continue;
                }
                let tip_fields = fields_of_text(scope, &tip_text)
                    .map_err(|e| checkpoint_refusal("invalid-field", format!("{path}: {}", e.0)))?;
                // Without a local ledger entry, any event up through the target's last `Imported` was already part
                // of that prior landed file; only store writes after it can conflict with a newer tip edit.
                let after_import = events
                    .iter()
                    .rposition(|(_, e)| e.target() == target && matches!(e, Event::Imported(_)))
                    .map_or(0, |at| at + 1);
                let since = events
                    .iter()
                    .skip(after_import)
                    .map(|(_, e)| e.clone())
                    .collect();
                (store_render, since, Some(tip_fields))
            }
        };
        let changes: Vec<Change> = diff(scope, &last_text, &text)
            .map_err(|e| checkpoint_refusal("invalid-field", format!("{path}: {}", e.0)))?
            .into_iter()
            .filter(|c| {
                // A claim fact the landing file shares with the tip was not written by this land.
                !(matches!(scope, Scope::Plan | Scope::Discussion)
                    && matches!(c.field.as_str(), "lead" | "planner" | "host" | "base")
                    && tip_fields
                        .as_ref()
                        .is_some_and(|tip| tip.get(&c.field) == c.now.as_ref()))
            })
            .filter(|c| {
                !(scope == Scope::Item
                    && c.field == "status"
                    && c.now.as_ref().and_then(Field::text) == Some("done")
                    && request.closing.iter().any(|row| row.id == target))
            })
            .collect();
        // A row whose file says `done` while this store does not (a clone behind its plan's land) is closed by the
        // plan that finished it, the same evidence the land's own close uses.
        let closing_plan = if scope == Scope::Item
            && changes.iter().any(|c| {
                c.field == "status" && c.now.as_ref().and_then(Field::text) == Some("done")
            }) {
            closing_plan_of(&target)?
        } else {
            None
        };
        let after_last_stage = if scope == Scope::Item {
            view.items.get(&target).is_some_and(|item| {
                door.registry.domain(&item.domain).is_some_and(|spec| {
                    let workflow = spec
                        .workflows
                        .get(&item.work_type)
                        .unwrap_or(&spec.default_workflow);
                    item.stage
                        .as_deref()
                        .is_some_and(|s| fgos_work_item::model::stage::is_last_stage(workflow, s))
                })
            })
        } else {
            false
        };
        let target_ctx = TransitionCtx {
            after_last_stage,
            plan_closed: closing_plan.is_some(),
            ..ctx
        };
        let mut classified = classify(&view, door.registry, &target, &changes, &since, &target_ctx)
            .map_err(|e| from_record(&e))?;
        let is_status = |field: &str| matches!(field, "status" | "statusC");
        let file_says_done = |c: &Classified| {
            c.change.field == "status"
                && c.change.now.as_ref().and_then(Field::text) == Some("done")
        };
        // `done` is final: a plan that closed this row decides it over any status the store wrote after the last
        // render, so a row recovered after a failed close is imported whatever `since` holds, provided the table
        // allows the edge.
        if closing_plan.is_some() && classified.iter().any(file_says_done) {
            let status_changes: Vec<Change> = changes
                .iter()
                .filter(|c| is_status(&c.field))
                .cloned()
                .collect();
            let settled = classify(
                &view,
                door.registry,
                &target,
                &status_changes,
                &[],
                &target_ctx,
            )
            .map_err(|e| from_record(&e))?;
            if settled
                .iter()
                .any(|c| c.change.field == "status" && c.verdict == Verdict::Import)
            {
                for c in classified.iter_mut().filter(|c| is_status(&c.change.field)) {
                    if let Some(now) = settled.iter().find(|s| s.change.field == c.change.field) {
                        c.verdict = now.verdict.clone();
                    }
                }
            }
        }
        // The table has no way from the store's status to `done`, yet a plan closes the row. A plan the target tip
        // already says `done` decided it before this land: the store keeps its value and the land says so, instead of
        // refusing every land while the row stays where it is. A plan this land judged cannot close it: the land
        // answers which plan and row, and judges again without that plan (or refuses when the plan is its own).
        let refused_close = closing_plan.as_ref().and_then(|(plan, judged)| {
            classified.iter().find_map(|c| match &c.verdict {
                Verdict::Refuse(why) if file_says_done(c) => {
                    Some((plan, *judged, why.code.clone(), why))
                }
                _ => None,
            })
        });
        if let Some((plan, true, code, why)) = &refused_close {
            return Ok(Checkpoint {
                unclosed: Some(UnclosedRow {
                    plan: plan.to_string(),
                    row: target.clone(),
                    code: code.clone(),
                    detail: super::backlog_door::refusal_text(why),
                }),
                ..Checkpoint::default()
            });
        }
        let kept_by_plan: Option<&String> = refused_close.as_ref().map(|(plan, ..)| *plan);
        // The store's status and statusC stay together: neither is refused, asked about or imported, whatever
        // verdict each has; the one note names the plan and the row.
        if let Some(plan) = kept_by_plan {
            if let Some(why) = classified.iter().find_map(|c| match &c.verdict {
                Verdict::Refuse(why) if file_says_done(c) => Some(why),
                _ => None,
            }) {
                notes.push(format!(
                    "plan {plan} closes row {target} but the store keeps it at {}: {}",
                    stored_value(&view, &target, scope, "status"),
                    super::backlog_door::refusal_text(why)
                ));
            }
            for c in classified.iter_mut().filter(|c| is_status(&c.change.field)) {
                c.verdict = Verdict::BothSides;
            }
        }
        let mut unrendered_tip_fields: std::collections::BTreeSet<String> = Default::default();
        if let Some(tip_fields) = tip_fields {
            // Intended empty-ledger limit: when this machine has no render ledger entry for `target` (e.g. a
            // second clone or cleared cache), a tip field holding an earlier stored value (not yet rendered onto
            // the tip) cannot be distinguished from an intentional hand revert to that same earlier value. It is
            // treated as an unrendered store write so the store wins (via `BothSides` + `with_reverted`) without
            // filing a false owner question; once a ledger exists, or via `fgos backlog set`, reverts are explicit.
            if classified.iter().any(|c| c.verdict == Verdict::BothSides) {
                let snapshots = prior_field_snapshots(&events, &target, scope);
                for c in &classified {
                    if c.verdict == Verdict::BothSides
                        && c.change.now.as_ref() == tip_fields.get(&c.change.field)
                        && snapshots
                            .iter()
                            .any(|snap| snap.get(&c.change.field) == c.change.now.as_ref())
                    {
                        unrendered_tip_fields.insert(c.change.field.clone());
                    }
                }
            }
        }
        for c in &classified {
            match &c.verdict {
                Verdict::BothSides if kept_by_plan.is_some() && is_status(&c.change.field) => {}
                Verdict::Refuse(why) => refusals.push(format!(
                    "{path}: {}: {}",
                    c.change.field,
                    super::backlog_door::refusal_text(why)
                )),
                Verdict::BothSides if !unrendered_tip_fields.contains(&c.change.field) => {
                    questions.push((path.clone(), OwnerQuestion {
                    reference: String::new(),
                    headline: format!("{target}: {} changed in the file and in the store", c.change.field),
                    what: format!(
                        "{path} changed `{}` by hand while the store changed it too since the last render; the land keeps the store's value.",
                        c.change.field
                    ),
                    cause: "Both sides changed the same rendered field after the last checkpoint, so neither can be taken without losing the other.".to_owned(),
                    store_value: stored_value(&view, &target, scope, &c.change.field),
                    file_value: c.change.now.as_ref().map(Field::display).unwrap_or_default(),
                    }))
                }
                Verdict::BothSides | Verdict::Import => {}
            }
        }
        applies.push((path, scope, target, last_text, text, classified));
    }
    if !refusals.is_empty() {
        return Err(checkpoint_refusal(
            "land-reverse-load-refused",
            refusals.join("; "),
        ));
    }
    // A both-sides field is asked about once (after the publish): under the land's own plan or discussion ref.
    let store_ordinals = if questions.is_empty() {
        std::collections::BTreeMap::new()
    } else {
        store_discussion_ordinals(env.main)?
    };
    let mut in_this_load: std::collections::BTreeMap<String, usize> = Default::default();
    let mut next_discussion_ordinal = |dir: &str| -> usize {
        let store_max = store_ordinals
            .get(dir)
            .copied()
            .unwrap_or(0)
            .max(store_ordinals.get(topic_of_dir(dir)).copied().unwrap_or(0));
        let ledger_max = ledger.discussion_asked.get(dir).copied().unwrap_or(0);
        let in_load = in_this_load.entry(dir.to_owned()).or_insert(0);
        *in_load += 1;
        store_max.max(ledger_max) + *in_load
    };
    for (path, mut question) in questions {
        let key = format!(
            "{}|{}|{}",
            question.headline, question.store_value, question.file_value
        );
        if ledger.asked.contains(&key) {
            continue;
        }
        question.reference =
            question_ref(request.committing, &mut next_discussion_ordinal).ok_or_else(|| {
                checkpoint_refusal(
                    "land-question-ref-missing",
                    format!(
                        "{path}: {}; land it with its plan or discussion so the question has a ref, or settle the field with `fgos backlog set`",
                        question.headline
                    ),
                )
            })?;
        deferred.push(Deferred::Ask { key, question });
    }
    for (_, scope, target, last_text, text, classified) in &applies {
        let imported = |c: &&Classified| {
            c.verdict == Verdict::Import
                && stored_value(&view, target, *scope, &c.change.field)
                    != c.change
                        .now
                        .as_ref()
                        .map(Field::display)
                        .unwrap_or_default()
        };
        if *scope == Scope::Item {
            let status_import = classified
                .iter()
                .find(|c| imported(c) && c.change.field == "status")
                .and_then(|c| {
                    c.change
                        .now
                        .as_ref()
                        .and_then(Field::text)
                        .map(str::to_owned)
                });
            let status_c_import = if status_import.is_some() {
                classified
                    .iter()
                    .find(|c| imported(c) && c.change.field == "statusC")
                    .and_then(|c| {
                        c.change
                            .now
                            .as_ref()
                            .and_then(Field::text)
                            .map(str::to_owned)
                    })
            } else {
                None
            };
            let has_non_status_import = classified.iter().any(|c| {
                imported(&c)
                    && c.change.field != "status"
                    && !(status_import.is_some() && c.change.field == "statusC")
            });
            if has_non_status_import {
                let held: Vec<&Change> = classified
                    .iter()
                    .filter(|c| {
                        c.verdict != Verdict::Import
                            || c.change.field == "status"
                            || (status_import.is_some() && c.change.field == "statusC")
                    })
                    .map(|c| &c.change)
                    .collect();
                let now = with_reverted(text, &held);
                door.import(target, last_text, &now, &WriteOpts::default())
                    .map_err(|e| from_record(&e))?;
                deferred.push(Deferred::Import {
                    target: target.clone(),
                    was: last_text.clone(),
                    now,
                });
            }
            if status_import.is_some() {
                let plan = if status_import.as_deref() == Some("done") {
                    closing_plan_of(target)?.map(|(plan, _)| plan)
                } else {
                    None
                };
                door.set(
                    target,
                    &SetItem {
                        status: status_import.clone(),
                        status_c: status_c_import.clone(),
                        closed_by_plan: plan.clone(),
                        ..SetItem::default()
                    },
                    &WriteOpts::default(),
                )
                .map_err(|e| from_record(&e))?;
                deferred.push(Deferred::SetStatus {
                    id: target.clone(),
                    status: status_import,
                    status_c: status_c_import,
                    plan,
                });
            }
            continue;
        }
        for c in classified.iter().filter(imported) {
            let Some(status) = c.change.now.as_ref().and_then(Field::text) else {
                continue;
            };
            let address = match c.change.field.strip_prefix("phase:") {
                Some(id) => format!("{target}#phase-{id}"),
                None if c.change.field == "status" => target.clone(),
                None => continue,
            };
            door.set_artifact(&address, status, None, None, &WriteOpts::default())
                .map_err(|e| from_record(&e))?;
            deferred.push(Deferred::SetArtifact {
                address,
                status: status.to_owned(),
            });
        }
    }
    // The items a plan turning done cites close in the same dry run, and the render below writes `done` into the
    // file. A row the table no longer closes (it changed after the land asked) is answered as the row of its plan the
    // checkpoint could not close: the land refuses when the plan is its own, and otherwise judges again without it.
    for row in request.closing {
        let item_view = door.view().map_err(|e| from_record(&e))?;
        if item_view
            .items
            .get(&row.id)
            .is_some_and(|item| !matches!(item.status.as_str(), "done" | "wontfix"))
        {
            let closed = door.set(
                &row.id,
                &SetItem {
                    status: Some("done".to_owned()),
                    closed_by_plan: Some(row.plan.clone()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            );
            if let Err(e) = closed {
                let refusal = from_record(&e);
                return Ok(Checkpoint {
                    unclosed: Some(UnclosedRow {
                        plan: row.plan.clone(),
                        row: row.id.clone(),
                        code: refusal.code,
                        detail: refusal.detail,
                    }),
                    ..Checkpoint::default()
                });
            }
            deferred.push(Deferred::Close {
                id: row.id.clone(),
                plan: Some(row.plan.clone()),
            });
        }
    }

    // Until supervision moves to the record in phase 17, origin's plan/discussion claim is its claim authority.
    // Import only this invocation's exact door-made delta, in the same overlay/deferred settlement as hand edits.
    if let Some(edit) = edit {
        if let Some((address, scope @ (Scope::Plan | Scope::Discussion))) =
            target_of(edit.path, edit.edited)
        {
            let changes = diff(scope, edit.original, edit.edited)
                .map_err(|e| checkpoint_refusal("invalid-field", e.0))?;
            let fields = fields_of_text(scope, edit.edited)
                .map_err(|e| checkpoint_refusal("invalid-field", e.0))?;
            let holder_key = if scope == Scope::Plan {
                "lead"
            } else {
                "planner"
            };
            if changes
                .iter()
                .any(|c| matches!(c.field.as_str(), "lead" | "planner" | "host" | "base"))
            {
                let value = |key: &str| fields.get(key).and_then(Field::text).map(str::to_owned);
                let holder = value(holder_key).ok_or_else(|| {
                    checkpoint_refusal("land-supervision-claim-invalid", &address)
                })?;
                let host = value("host").ok_or_else(|| {
                    checkpoint_refusal("land-supervision-claim-invalid", &address)
                })?;
                let claim = PublishedClaim {
                    address: address.clone(),
                    holder,
                    host,
                    base: value("base").unwrap_or_default(),
                    claim_ref: format!("origin:{}", edit.path),
                };
                claim.record(&door).map_err(|e| from_record(&e))?;
                deferred.push(Deferred::SupervisionClaim(claim));
            }
            if changes.iter().any(|c| c.field == "status") {
                let status = fields
                    .get("status")
                    .and_then(Field::text)
                    .ok_or_else(|| checkpoint_refusal("invalid-field", &address))?;
                door.set_artifact(&address, status, None, None, &WriteOpts::default())
                    .map_err(|e| from_record(&e))?;
                deferred.push(Deferred::SetArtifact {
                    address,
                    status: status.to_owned(),
                });
            }
        }
    }

    // 2. Render what changed in the store since the last checkpoint, with the dry run's writes in the view.
    let events = door.log.read_since(0).map_err(|e| from_record(&e))?;
    let view = View::fold_converging(events.clone());
    let position = events.len() as u64;
    let mut files: Vec<CheckpointFile> = Vec::new();
    let mut rendered: Vec<RenderedBlob> = Vec::new();
    let put = |files: &mut Vec<CheckpointFile>, path: &str, bytes: Option<Vec<u8>>| {
        files.retain(|f| f.path != path);
        files.push(CheckpointFile {
            path: path.to_owned(),
            bytes,
        });
    };
    let blob = |target: &str, path: &str, text: &str, version: String| RenderedBlob {
        target: target.to_owned(),
        path: path.to_owned(),
        sha: blob_sha(text),
        text: text.to_owned(),
        version,
        position,
    };

    let mut item_files: std::collections::BTreeMap<String, (String, String)> = Default::default();
    if !view.items.is_empty() {
        for (path, text) in item_dir_files {
            if let Some(id) = item_id_of(&text) {
                item_files.insert(id, (path, text));
            }
        }
        // A pending file is the row's text only until a land has committed it: once the checkout holds the item, that
        // file (the landed one) is what the store renders over, never the older pending bytes. `backlog add` writes
        // prose-only pending files without frontmatter, so fall back to matching the file's `<id>-<slug>.md` name.
        for file in request.pending {
            let text = String::from_utf8(file.bytes.clone()).map_err(|e| {
                checkpoint_refusal("invalid-field", format!("{}: not UTF-8: {e}", file.path))
            })?;
            let id = item_id_of(&text).or_else(|| {
                let name = portfolio::backlog_item_name(&file.path)?;
                view.items
                    .keys()
                    .find(|id| name == format!("{id}.md") || name.starts_with(&format!("{id}-")))
                    .cloned()
            });
            if let Some(id) = id {
                item_files
                    .entry(id)
                    .or_insert_with(|| (file.path.clone(), text));
            }
        }
    }
    let mut item_texts: std::collections::BTreeMap<String, (String, String)> = Default::default();
    for (id, (path, text)) in &item_files {
        let Some(item) = view.items.get(id) else {
            continue;
        };
        let version = view.version(&item.id).to_owned();
        // A pending row is always rendered from the store at this land: the store has moved on from the bytes the
        // pending file holds as often as not, and those bytes are never what a land commits.
        let pending_row = request.pending.iter().any(|f| &f.path == path);
        let out = render_item_over(&view, id, text).map_err(|e| from_record(&e))?;
        item_texts.insert(id.clone(), (path.clone(), out.text.clone()));
        let unchanged = ledger
            .renders
            .get(id)
            .is_some_and(|l| l.version == version && l.sha == blob_sha(&out.text));
        let commits_diff = || -> Result<bool, CheckpointRefusal> {
            Ok(request.committing.iter().any(|p| p == path)
                && base_cached(path)?.as_deref() != Some(out.text.as_str()))
        };
        if out.text != *text || pending_row || commits_diff()? {
            put(&mut files, path, Some(out.text.clone().into_bytes()));
        }
        if !unchanged || out.text != *text || pending_row {
            rendered.push(blob(id, path, &out.text, version));
        }
    }
    let paths: std::collections::BTreeMap<String, String> = item_files
        .iter()
        .map(|(id, (path, _))| (id.clone(), path.clone()))
        .collect();
    let mut index_paths = paths.clone();
    for mv in archive_moves(&view, &paths) {
        let Some((_, text)) = item_texts.get(&mv.id) else {
            continue;
        };
        put(&mut files, &mv.from, None);
        put(&mut files, &mv.to, Some(text.clone().into_bytes()));
        index_paths.insert(mv.id.clone(), mv.to.clone());
        let version = view.version(&mv.id).to_owned();
        rendered.retain(|b| b.target != mv.id);
        rendered.push(blob(&mv.id, &mv.to, text, version));
    }
    // When a branch-land candidate already applied an archive move outside the slot, keep the deletion
    // in `files` on the slotted re-check so `land` does not treat `mv.from` as a stale render.
    for path in paths.values() {
        if let Some(name) = path.strip_prefix("plans/backlog-archive/") {
            let from = format!("plans/backlog/{name}");
            if request.committing.iter().any(|p| p == &from)
                && !request.root.join(&from).exists()
                && base_cached(&from)?.is_some()
            {
                put(&mut files, &from, None);
            }
        }
    }

    let mut addresses: std::collections::BTreeSet<String> = Default::default();
    for key in view.artifacts.keys() {
        let address = key.split('#').next().unwrap_or(key);
        if address.starts_with("plan:") || address.starts_with("discussion:") {
            addresses.insert(address.to_owned());
        }
    }
    // The plans kept off `done`, with the status the target tip holds for each (the index names them by it).
    let mut withheld: Vec<(String, String)> = Vec::new();
    for address in addresses {
        let version = version_of(&view, &address);
        let Some(path) = artifact_path(request.root, &address)? else {
            continue;
        };
        let Some(text) = read_file_if_present(&request.root.join(&path), &path)? else {
            continue;
        };
        let out = render_artifact_keeping(&view, &address, &text, never_claimed(&events, &address))
            .map_err(|e| from_record(&e))?;
        let judged_here = address
            .strip_prefix("plan:")
            .is_some_and(|dir| request.judged.iter().any(|judged| judged == dir));
        // A plan reads `done` on the target only over rows somebody judged: only the target tip's own `done` counts
        // as already judged, whatever the working file says. One this land did not judge and accept (another plan's
        // row held it back, the store moved after the land asked, or a left-over `done` nobody committed) keeps its
        // file and its render record, and a later land judges it.
        if address.starts_with("plan:")
            && !judged_here
            && plan_status(&out).as_deref() == Some("done")
        {
            let last_render_kept = out == text
                && ledger
                    .renders
                    .get(&address)
                    .is_some_and(|l| l.sha == blob_sha(&text));
            if !last_render_kept {
                let tip = base_cached(&path)?;
                let tip_status = tip.as_deref().and_then(plan_status);
                if tip_status.as_deref() != Some("done") {
                    withheld.push((address, tip_status.unwrap_or_default()));
                    continue;
                }
            }
        }
        let unchanged = ledger
            .renders
            .get(&address)
            .is_some_and(|l| l.version == version && l.sha == blob_sha(&out));
        let commits_diff = || -> Result<bool, CheckpointRefusal> {
            Ok(
                (judged_here || request.committing.iter().any(|p| p == &path))
                    && base_cached(&path)?.as_deref() != Some(out.as_str()),
            )
        };
        if out != text || commits_diff()? {
            put(&mut files, &path, Some(out.clone().into_bytes()));
        }
        if !unchanged || out != text {
            rendered.push(blob(&address, &path, &out, version));
        }
    }

    // The index names a withheld plan by the status the target tip holds, never by the store's `done` or a working
    // file's left-over one.
    let index_view = if withheld.is_empty() {
        None
    } else {
        let mut shown = view.clone();
        for (address, _) in &withheld {
            if let Some(artifact) = shown.artifacts.get_mut(address) {
                artifact.status = None;
            }
        }
        Some(shown)
    };
    let tip_status: std::collections::BTreeMap<String, String> = withheld
        .iter()
        .filter_map(|(address, status)| {
            Some((address.strip_prefix("plan:")?.to_owned(), status.clone()))
        })
        .collect();
    if let Some(index) = checkpoint_index(
        index_view.as_ref().unwrap_or(&view),
        request.root,
        &index_paths,
        &tip_status,
    ) {
        put(&mut files, "plans/backlog.md", Some(index.into_bytes()));
    }
    let after_publish = deferred
        .iter()
        .map(|write| {
            serde_json::to_string(write)
                .map_err(|e| checkpoint_refusal("land-checkpoint-encode", e.to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Checkpoint {
        files,
        rendered,
        after_publish,
        notes,
        unclosed: None,
    })
}

/// Once the land is published: replays the store writes the checkpoint deferred (imports, artifact facts, item
/// closes, owner questions) attributed to the land's writer, clears the pending files the land carried and records
/// its renders as the last render. Everything is attempted; what failed comes back together as the land's warning,
/// and the next checkpoint reads the files and the store again, so none of it is lost.
pub fn checkpoint_settle(
    env: &CheckpointEnv<'_>,
    pending: &PendingFileStore,
    settlement: &Settlement<'_>,
) -> Result<(), String> {
    let mut problems = Vec::new();
    let mut unsettled_rows: Vec<String> = Vec::new();
    let caller = ResolvedCaller(caller_info_of(settlement.caller));
    let door = door_with(env.door, &caller, env.door.log);
    for raw in settlement.after_publish {
        let write: Deferred = match serde_json::from_str(raw) {
            Ok(write) => write,
            Err(e) => {
                problems.push(format!("a deferred store write could not be read: {e}"));
                continue;
            }
        };
        let done = match write {
            Deferred::SupervisionClaim(claim) => claim.record(&door).map_err(|e| {
                format!(
                    "claim {}: {}",
                    claim.address,
                    super::backlog_door::refusal_text(&e)
                )
            }),
            Deferred::Import { target, was, now } => door
                .import(&target, &was, &now, &WriteOpts::default())
                .map(|_| ())
                .map_err(|e| format!("import {target}: {}", super::backlog_door::refusal_text(&e))),
            Deferred::SetArtifact { address, status } => door
                .set_artifact(&address, &status, None, None, &WriteOpts::default())
                .map(|_| ())
                .map_err(|e| format!("set {address}: {}", super::backlog_door::refusal_text(&e))),
            // A row another writer already closed (or dropped) is settled: there is nothing left to write.
            Deferred::Close { ref id, .. }
                if door.view().is_ok_and(|view| {
                    view.items
                        .get(id)
                        .is_some_and(|item| matches!(item.status.as_str(), "done" | "wontfix"))
                }) =>
            {
                Ok(())
            }
            Deferred::Close { id, plan } => door
                .set(
                    &id,
                    &SetItem {
                        status: Some("done".to_owned()),
                        closed_by_plan: plan,
                        ..SetItem::default()
                    },
                    &WriteOpts::default(),
                )
                .map(|_| ())
                .map_err(|e| {
                    unsettled_rows.push(id.clone());
                    format!("close {id}: {}", super::backlog_door::refusal_text(&e))
                }),
            Deferred::SetStatus {
                id,
                status,
                status_c,
                plan,
            } => door
                .set(
                    &id,
                    &SetItem {
                        status,
                        status_c,
                        closed_by_plan: plan,
                        ..SetItem::default()
                    },
                    &WriteOpts::default(),
                )
                .map(|_| ())
                .map_err(|e| {
                    unsettled_rows.push(id.clone());
                    format!("set {id}: {}", super::backlog_door::refusal_text(&e))
                }),
            Deferred::Ask { key, question } => {
                let reference = question.reference.clone();
                (env.ask)(&question)
                    .map_err(|why| format!("question `{}`: {why}", question.headline))
                    .and_then(|()| {
                        let mut ledger = RenderLedger::read(env.main)?;
                        ledger.asked.insert(key);
                        if let Some((dir, n)) = parse_discussion_q(&reference) {
                            let entry = ledger.discussion_asked.entry(dir.to_owned()).or_insert(0);
                            *entry = (*entry).max(n);
                        }
                        ledger.save(env.main)
                    })
            }
        };
        if let Err(why) = done {
            problems.push(why);
        }
    }
    if let Err(why) = pending.clear(settlement.files) {
        problems.push(format!("pending files not cleared: {why}"));
    }
    // A row whose store write failed keeps no render record: its file says what the store does not, so the next land
    // reads the file again and imports the change instead of finding nothing different.
    let recorded: Vec<RenderedBlob> = settlement
        .rendered
        .iter()
        .filter(|blob| !unsettled_rows.contains(&blob.target))
        .cloned()
        .collect();
    if let Err(why) = RenderLedger::record(env.main, &recorded) {
        problems.push(format!("render record not written: {why}"));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}

/// The backlog port every land composition root passes to the land door (`fgos land --paths`, a branch land, a
/// head's publish): the caller's index generator, the backlog id classifier and, when this clone keeps the work-item
/// record, the portfolio checkpoint. A clone with no repository keeps no checkpoint; any other open error refuses
/// the land with its message.
pub fn with_backlog_port<'a, T>(
    main: &Path,
    writer: &str,
    index: &'a BacklogIndexFn<'a>,
    run: impl FnOnce(BacklogPort<'_>) -> Result<T, LandRefusal>,
) -> Result<T, LandRefusal> {
    let caller = resolve_checkpoint_caller(writer);
    with_backlog_port_as(main, writer, caller, index, run)
}

/// [`with_backlog_port`] with a caller already resolved by the composition root (or injected by a test),
/// carried unchanged into `load`, `close_items` and `settle`.
pub fn with_backlog_port_as<'a, T>(
    main: &Path,
    writer: &str,
    caller: CheckpointCaller,
    index: &'a BacklogIndexFn<'a>,
    run: impl FnOnce(BacklogPort<'_>) -> Result<T, LandRefusal>,
) -> Result<T, LandRefusal> {
    with_backlog_port_and_edit(main, writer, caller, index, None, run)
}

fn with_backlog_port_and_edit<'a, T>(
    main: &Path,
    writer: &str,
    caller: CheckpointCaller,
    index: &'a BacklogIndexFn<'a>,
    edit: Option<&SupervisionEdit<'_>>,
    run: impl FnOnce(BacklogPort<'_>) -> Result<T, LandRefusal>,
) -> Result<T, LandRefusal> {
    let log = super::backlog_host::StoreItemLog::open_if_present(main, writer).map_err(|why| {
        LandRefusal {
            code: "land-checkpoint-store-unreadable".to_owned(),
            detail: super::backlog_door::refusal_text(&why),
            gate_log: None,
            retryable: false,
            cleanup_note: None,
            items: Vec::new(),
            row_invalid: false,
        }
    })?;
    let resolved = ResolvedCaller(caller_info_of(&caller));
    let registry = super::backlog_door::CompiledRegistry {
        root: main.to_path_buf(),
    };
    let pending_store = PendingFileStore::under(main);
    let door = log.as_ref().map(|log| super::backlog_door::Door {
        log,
        caller: &resolved,
        registry: &registry,
        clock: &super::backlog_door::SystemClock,
        claims: &NoClaims,
        pending: &pending_store,
    });
    let env = door.as_ref().map(|door| CheckpointEnv {
        door,
        main,
        ask: &ask_through_cli,
    });
    let held =
        || super::backlog_host::hold_write(main).map_err(|e| checkpoint_refusal(&e.code, e.detail));
    let pending = || {
        pending_store
            .list()
            .map_err(|why| checkpoint_refusal("pending-file-unreadable", why))
    };
    let load = |request: &CheckpointRequest<'_>| {
        let env = env.as_ref().expect("a port is built only with an env");
        let _guard = held()?;
        match edit {
            Some(_) => checkpoint_load_with_edit(env, request, edit),
            None => checkpoint_load(env, request),
        }
    };
    let snapshot = StoreSnapshot::default();
    let done_plans = |root: &Path| {
        let env = env.as_ref().expect("a port is built only with an env");
        checkpoint_done_plans(env, &snapshot, root)
    };
    let close = |plans: &[PlanRows]| {
        let env = env.as_ref().expect("a port is built only with an env");
        checkpoint_close_items(env, &snapshot, plans)
    };
    let settle = |settlement: &Settlement<'_>| {
        let env = env.as_ref().expect("a port is built only with an env");
        let _guard = held().map_err(|e| e.detail)?;
        checkpoint_settle(env, &pending_store, settlement)
    };
    let checkpoint = env.as_ref().map(|_| CheckpointPort {
        caller: &caller,
        pending: &pending,
        done_plans: &done_plans,
        load: &load,
        close_items: &close,
        settle: &settle,
    });
    run(BacklogPort {
        classify: &portfolio::classify_backlog_ref,
        index,
        checkpoint,
    })
}

/// True when the record never set or released a claim for `address`: it does not own the file's claim lines yet.
fn never_claimed(events: &[(u64, Event)], address: &str) -> bool {
    !events.iter().any(|(_, e)| match e {
        Event::ArtifactClaimSet(c) => c.artifact == address,
        Event::ArtifactClaimReleased(c) => c.artifact == address,
        _ => false,
    })
}

fn fields_of_text(scope: Scope, text: &str) -> Result<Fields, fgos_work_item::render::ParseError> {
    match scope {
        Scope::Item => item_fields_of_text(text),
        _ => artifact_fields_of_text(scope, text),
    }
}

/// The frontmatter `status` of a plan file's text; `None` when it has none or cannot be read.
fn plan_status(text: &str) -> Option<String> {
    fields_of_text(Scope::Plan, text)
        .ok()?
        .get("status")
        .and_then(Field::text)
        .map(str::to_owned)
}

fn prior_field_snapshots(events: &[(u64, Event)], target: &str, scope: Scope) -> Vec<Fields> {
    let prefix = format!("{target}#phase-");
    let relevant: Vec<(u64, Event)> = events
        .iter()
        .filter(|(_, e)| {
            e.target() == target || (scope == Scope::Plan && e.target().starts_with(&prefix))
        })
        .cloned()
        .collect();
    let mut snapshots = Vec::new();
    for len in 1..relevant.len() {
        let view = View::fold_converging(relevant[..len].to_vec());
        let fields = match scope {
            Scope::Item => view.items.get(target).map(item_fields),
            _ => Some(artifact_fields(&view, target)),
        };
        if let Some(fields) = fields {
            snapshots.push(fields);
        }
    }
    snapshots
}

fn stored_value(view: &View, target: &str, scope: Scope, field: &str) -> String {
    let fields = match scope {
        Scope::Item => view.items.get(target).map(item_fields),
        _ => Some(artifact_fields(view, target)),
    };
    fields
        .and_then(|f| f.get(field).map(Field::display))
        .unwrap_or_default()
}

/// `plans/backlog.md` from the store, only when the store holds every item file of the checkout: until the initial
/// load has put every row in the store the land's own index generator stays the index's author.
fn checkpoint_index(
    view: &View,
    root: &Path,
    paths: &std::collections::BTreeMap<String, String>,
    tip_status: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    if view.items.is_empty() || paths.len() != view.items.len() {
        return None;
    }
    let mut files = 0usize;
    for dir in ITEM_DIRS {
        files += std::fs::read_dir(root.join(dir))
            .map(|l| l.filter_map(|e| e.ok()).count())
            .unwrap_or(0);
    }
    if files != view.items.len() && files != 0 {
        // A file that is not an item (or an item the store lacks) leaves the index to the generator.
        let ours = paths
            .values()
            .filter(|p| root.join(p.as_str()).is_file())
            .count();
        if ours != files {
            return None;
        }
    }
    let relative: std::collections::BTreeMap<String, String> = paths
        .iter()
        .filter_map(|(id, p)| p.strip_prefix("plans/").map(|r| (id.clone(), r.to_owned())))
        .collect();
    let (discussions, mut plans) = portfolio::citing_of(root);
    for plan in &mut plans {
        if let Some(status) = tip_status.get(&plan.dir) {
            plan.status = status.clone();
        }
    }
    render_index(view, &relative, &discussions, &plans).ok()
}

/// The stream and its fold as one land attempt read them when it asked which plans the store calls done: the
/// `close_items` question of the same attempt reuses them instead of folding the stream again. Every attempt's first
/// question refreshes it; a `close_items` asked with none reads fresh.
#[derive(Default)]
pub struct StoreSnapshot {
    read: std::cell::RefCell<Option<std::rc::Rc<StoreRead>>>,
}

struct StoreRead {
    events: Vec<(u64, Event)>,
    view: View,
}

impl StoreSnapshot {
    fn refresh(
        &self,
        env: &CheckpointEnv<'_>,
    ) -> Result<std::rc::Rc<StoreRead>, CheckpointRefusal> {
        let events = env.door.log.read_since(0).map_err(|e| from_record(&e))?;
        let view = View::fold_converging(events.clone());
        let read = std::rc::Rc::new(StoreRead { events, view });
        *self.read.borrow_mut() = Some(read.clone());
        Ok(read)
    }

    fn current(
        &self,
        env: &CheckpointEnv<'_>,
    ) -> Result<std::rc::Rc<StoreRead>, CheckpointRefusal> {
        let kept = self.read.borrow().clone();
        match kept {
            Some(read) => Ok(read),
            None => self.refresh(env),
        }
    }
}

/// The plans the store calls `done` that have a `plans/<dir>/plan.md` under `root`. Reads the store once, keeps
/// the fold in `snapshot` and answers the directories in name order.
pub fn checkpoint_done_plans(
    env: &CheckpointEnv<'_>,
    snapshot: &StoreSnapshot,
    root: &Path,
) -> Result<Vec<String>, CheckpointRefusal> {
    let read = snapshot.refresh(env)?;
    let ledger = RenderLedger::read(env.main)
        .map_err(|detail| checkpoint_refusal("land-render-ledger-unreadable", detail))?;
    let mut dirs = Vec::new();
    for (address, artifact) in &read.view.artifacts {
        let Some(dir) = address.strip_prefix("plan:") else {
            continue;
        };
        if dir.contains('#') || artifact.status.as_deref() != Some("done") {
            continue;
        }
        let path = format!("plans/{dir}/plan.md");
        // Whether the target tip already says `done` is the land's to judge; the working file's own status is not.
        let Some(text) = read_file_if_present(&root.join(&path), &path)? else {
            continue;
        };
        // A file that says `done` and is the very render this machine recorded was published: nothing to judge.
        let published = plan_status(&text).as_deref() == Some("done")
            && ledger
                .renders
                .get(address)
                .is_some_and(|last| last.sha == blob_sha(&text));
        if !published {
            dirs.push(dir.to_owned());
        }
    }
    Ok(dirs)
}

/// The plans turning done close the backlog rows they cite in the store once the land is published (the checkpoint
/// is handed them as `closing`, each with its plan); answers, per plan, the ids the store does not know (those still
/// close through their file) or the first row the table will not close. Every plan's rows are tried on a dry-run
/// overlay of their own over the one snapshot, and nothing is written: a row the table refuses is the land's to
/// report with the table's own code, never a closed file the store disagrees with.
pub fn checkpoint_close_items(
    env: &CheckpointEnv<'_>,
    snapshot: &StoreSnapshot,
    plans: &[PlanRows],
) -> Result<Vec<PlanClose>, CheckpointRefusal> {
    let read = snapshot.current(env)?;
    let mut answers = Vec::with_capacity(plans.len());
    let snapshot_log = SnapshotLog {
        events: &read.events,
    };
    for plan in plans {
        let overlay = OverlayLog::new(&snapshot_log, &read.events);
        let door = door_with(env.door, env.door.caller, &overlay);
        let mut answer = PlanClose::default();
        for id in &plan.rows {
            let Some(item) = read.view.items.get(id) else {
                answer.unknown.push(id.clone());
                continue;
            };
            if matches!(item.status.as_str(), "done" | "wontfix") {
                continue;
            }
            let closed = door.set(
                id,
                &SetItem {
                    status: Some("done".to_owned()),
                    closed_by_plan: Some(plan.plan.clone()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            );
            if let Err(e) = closed {
                answer.refused = Some(RowRefusal {
                    row: id.clone(),
                    refusal: from_record(&e),
                });
                break;
            }
        }
        answers.push(answer);
    }
    Ok(answers)
}

/// The owner question as the `fgos questions ask` input: a decision question whose recommended option keeps the
/// store's value and whose default does the same.
pub fn owner_question_input(q: &OwnerQuestion) -> Value {
    let keep = format!("keep {}", q.store_value);
    let take = format!("take {}", q.file_value);
    let clip = |text: &str, max: usize| text.chars().take(max).collect::<String>();
    serde_json::json!({
        "stage": "land",
        "ref": q.reference,
        "headline": clip(&q.headline, 120),
        "blocks": q.what,
        "parts": {
            "what": clip(&q.what, 600),
            "cause": clip(&q.cause, 600),
            "options": [
                {
                    "label": clip(&keep, 60),
                    "does": "Leaves the store's value; the next render writes it into the file.",
                    "gain": "Nothing already recorded in the store is lost.",
                    "harm": "The hand edit is overwritten.",
                    "cost": "None; this is what the land already did.",
                    "recommended": true
                },
                {
                    "label": clip(&take, 60),
                    "does": "Sets the store to the file's value with `fgos backlog set`.",
                    "gain": "The hand edit stands.",
                    "harm": "The store's change is replaced.",
                    "cost": "One command from the owner's side."
                }
            ],
            "recommendation": "Keep the store's value unless the hand edit was the later, intended change.",
            "default": "The land keeps the store's value and goes on.",
            "scope": {
                "allows": "Choosing which side's value this one field takes.",
                "forbids": "Any other field or file."
            }
        }
    })
}

/// Files `question` with `fgos questions ask` (the running executable): the question store is that verb's, so the
/// checkpoint never writes it itself.
pub fn ask_through_cli(question: &OwnerQuestion) -> Result<(), String> {
    use std::io::Write;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = std::process::Command::new(exe)
        .args([
            "questions",
            "ask",
            "--ref",
            &question.reference,
            "--input",
            "-",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(owner_question_input(question).to_string().as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

#[cfg(test)]
mod tests {
    //! The owning proof of `session save` on real git: a linked worktree on its own branch, files edited the way a
    //! head edits them, and the commit the save leaves on that branch.
    use super::*;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.test"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    #[cfg_attr(
        windows,
        ignore = "the borrow helper role is served by the fgos binary, which the unit-test binary is not"
    )]
    #[test]
    fn save_commits_only_the_requested_changed_paths_on_the_worktree_branch_and_never_moves_main() {
        let root = std::env::temp_dir().join(format!("fgos-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let main = root.join("main");
        let work = root.join("work");
        let state = root.join("state");
        std::fs::create_dir_all(&main).unwrap();
        fgos_holder_lock::state_root::create_state_root(&state).unwrap();
        // The controller's activation fence every WAL-writing Git door requires.
        let fence = main.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        git(&main, &["init", "-q", "-b", "main"]);
        // The commit the save runs must not depend on the caller HOME (another test in the same binary replaces HOME for the whole process).
        git(&main, &["config", "user.name", "t"]);
        git(&main, &["config", "user.email", "t@example.test"]);
        std::fs::write(main.join("a.md"), "a\n").unwrap();
        std::fs::write(main.join("b.md"), "b\n").unwrap();
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "base"]);
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "head/x",
                work.to_str().unwrap(),
            ],
        );
        let main_tip = git(&main, &["rev-parse", "main"]);
        let base = git(&work, &["rev-parse", "HEAD"]);

        std::fs::write(work.join("a.md"), "a edited\n").unwrap();
        std::fs::write(work.join("b.md"), "b edited\n").unwrap();
        let paths = vec!["a.md".to_owned()];
        let oid = save_in(&state, &work, &paths, "docs: save a", "head:x").expect("saved");

        assert_eq!(git(&work, &["rev-parse", "head/x"]), oid);
        assert_eq!(
            git(&work, &["rev-list", "--count", &format!("{base}..head/x")]),
            "1"
        );
        assert_eq!(
            git(&work, &["diff", "--name-only", &base, "head/x"]),
            "a.md"
        );
        assert_eq!(git(&work, &["status", "--porcelain"]), "M b.md");
        assert_eq!(
            git(&main, &["rev-parse", "main"]),
            main_tip,
            "main never moves"
        );

        let again = save_in(&state, &work, &paths, "docs: save a again", "head:x")
            .expect_err("nothing left to commit");
        assert_eq!(again.code, "save-nothing-to-commit");
        assert_eq!(git(&work, &["rev-parse", "head/x"]), oid);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg_attr(
        windows,
        ignore = "the borrow helper role is served by the fgos binary, which the unit-test binary is not"
    )]
    #[test]
    fn save_commits_a_new_discussion_file_each_round_so_the_discussion_branch_is_clean_and_lands_as_is(
    ) {
        let root = std::env::temp_dir().join(format!("fgos-save-disc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let main = root.join("main");
        let work = root.join("work");
        let state = root.join("state");
        std::fs::create_dir_all(&main).unwrap();
        fgos_holder_lock::state_root::create_state_root(&state).unwrap();
        let fence = main.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["config", "user.name", "t"]);
        git(&main, &["config", "user.email", "t@example.test"]);
        std::fs::write(main.join("a.md"), "a\n").unwrap();
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "base"]);
        let origin = root.join("origin.git");
        git(&root, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        git(
            &main,
            &["remote", "add", "origin", origin.to_str().unwrap()],
        );
        git(&main, &["push", "-q", "origin", "main"]);
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "discussion/topic",
                work.to_str().unwrap(),
            ],
        );
        let main_tip = git(&main, &["rev-parse", "main"]);

        let dir = work.join("plans/discussions/topic");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("DISCUSSION.md"), "round 1\n").unwrap();
        let paths = vec!["plans/discussions/topic/DISCUSSION.md".to_owned()];
        save_in(
            &state,
            &work,
            &paths,
            "docs(discussion): round 1",
            "head:shaper",
        )
        .expect("round saved");
        std::fs::write(dir.join("DISCUSSION.md"), "round 1\nround 2\n").unwrap();
        save_in(
            &state,
            &work,
            &paths,
            "docs(discussion): round 2",
            "head:shaper",
        )
        .expect("second round saved");

        assert_eq!(
            git(&work, &["status", "--porcelain"]),
            "",
            "nothing left uncommitted"
        );
        assert_eq!(
            git(
                &work,
                &[
                    "rev-list",
                    "--count",
                    &format!("{main_tip}..discussion/topic")
                ]
            ),
            "2"
        );
        assert_eq!(
            git(&work, &["merge-base", "main", "discussion/topic"]),
            main_tip,
            "a straight descendant of main, so landing it needs no other step"
        );
        assert_eq!(git(&main, &["rev-parse", "main"]), main_tip);

        // The land door's own entry (what `fgos land --branch` calls) lands the saved branch with no other step.
        let driver = GitDriver::new(&state).expect("git driver");
        let repo = match driver.resolve_repo(&main, &main).expect("resolve repo") {
            ResolveRepo::Repository(repo) => repo,
            ResolveRepo::NotARepository => panic!("main is a repository"),
        };
        let grant = RemoteGrant {
            name: REMOTE.to_owned(),
            pinned_url: Inspect::remote_url(&driver, &repo, REMOTE).expect("origin url"),
        };
        let dead = |_: &str| false;
        let ports = LandPorts {
            git: &driver,
            repo: &repo,
            remote: &grant,
            writer: "head:shaper",
            operation_id: &operation_id,
            runner: &ShellRunner,
            writer_is_dead: &dead,
            log_dir: &main.join(".fgos").join("runtime").join("land"),
            wait_ms: WAIT_MS,
            slot_wait_ms: WAIT_MS,
            backlog_index: None,
            worktree_removal: None,
            load_1m: None,
            capacity: None,
        };
        let config = LandConfig {
            gates: vec![Gate {
                run: "true".to_owned(),
                when: Vec::new(),
            }],
            regenerate: None,
        };
        let command = LandCommand {
            branch: Some("discussion/topic".to_owned()),
            target: Some("main".to_owned()),
            message: "land discussion/topic".to_owned(),
            ..LandCommand::default()
        };
        let landed = fgos_supervision::land::land(&command, &config, &ports)
            .expect("discussion branch lands");
        assert_eq!(git(&main, &["rev-parse", "main"]), landed.main_sha);
        assert_eq!(
            git(
                &main,
                &["show", "main:plans/discussions/topic/DISCUSSION.md"]
            ),
            "round 1\nround 2"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}

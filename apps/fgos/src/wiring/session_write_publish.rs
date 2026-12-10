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
    catch_up, land_with_checkpoint, BacklogPort, Checkpoint, CheckpointFile, CheckpointPort,
    CheckpointRefusal, CheckpointRequest, Gate, LandCommand, LandConfig, LandPorts, RefusedItem,
    Regenerate, RenderedBlob, ShellRunner,
};
use fgos_supervision::pending::PendingFileStore;
use fgos_work_item::model::event::Event;
use fgos_work_item::model::transition::TransitionCtx;
use fgos_work_item::model::view::View;
use fgos_work_item::render::{
    archive_moves, artifact_fields, blob_sha, classify, diff, item_fields, patch_front,
    render_artifact, render_index, render_item_over, Change, CitingDiscussion, CitingPlan,
    Classified, Field, Scope, Verdict,
};
use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef};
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
    if let Err(why) = publish_within(main, path, role, actor, wait_ms) {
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
struct PublishFailure {
    refusal: PublishRefusal,
    items: Vec<RefusedItem>,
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
fn publish_within(
    root: &Path,
    path: &str,
    role: &str,
    writer: &str,
    wait_ms: u64,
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
        backlog_index: Some(BacklogPort {
            classify: &portfolio::classify_backlog_ref,
            index: &index,
        }),
        worktree_removal: None,
    };
    let command = LandCommand {
        target: Some(checked_out_branch(&checkout)?),
        paths: Some(vec![path.to_owned()]),
        message: format!("docs({role}): write {path}"),
        ..LandCommand::default()
    };
    // The portfolio checkpoint, when this clone keeps the work-item record: a clone with no Event Store stream lands
    // as it always did.
    let log = super::backlog_host::StoreItemLog::open(&checkout.main, writer).ok();
    let caller = checkpoint_caller(writer);
    let registry = super::backlog_door::CompiledRegistry {
        root: checkout.main.clone(),
    };
    let pending_store = PendingFileStore::under(&checkout.main);
    let pending_files = pending_store.list().unwrap_or_default();
    let door = log.as_ref().map(|log| super::backlog_door::Door {
        log,
        caller: &caller,
        registry: &registry,
        clock: &super::backlog_door::SystemClock,
        claims: &NoClaims,
        pending: &pending_store,
    });
    let env = door.as_ref().map(|door| CheckpointEnv {
        door,
        main: &checkout.main,
        ask: &ask_through_cli,
    });
    let held = |env: &CheckpointEnv<'_>| {
        let _ = env;
        super::backlog_host::hold_write(&checkout.main)
            .map_err(|e| checkpoint_refusal(&e.code, e.detail))
    };
    let load = |request: &CheckpointRequest<'_>| {
        let env = env.as_ref().expect("a port is built only with an env");
        let _guard = held(env)?;
        checkpoint_load(env, request)
    };
    let close = |ids: &[String]| {
        let env = env.as_ref().expect("a port is built only with an env");
        let _guard = held(env)?;
        checkpoint_close_items(env, ids)
    };
    let port = env.as_ref().map(|_| CheckpointPort {
        pending_files: &pending_files,
        load: &load,
        close_items: &close,
    });
    land_with_checkpoint(&command, &config, &ports, port.as_ref())
        .inspect(|landed| {
            // Published: the pending files it carried are cleared and its renders become the last render. A failed
            // clear leaves entries the next land carries again (same bytes, nothing to commit).
            let _ = pending_store.clear(&landed.files_settled);
            let _ = RenderLedger::record(&checkout.main, &landed.checkpoint_rendered);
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

/// The caller the checkpoint's store writes are attributed to: the commit's writer, as Identity resolves this process
/// when it can, else the writer key alone.
fn checkpoint_caller(writer: &str) -> ResolvedCaller {
    ResolvedCaller(match portfolio::resolve_caller() {
        Ok(who) => CallerInfo {
            handle: who.handle,
            roles: vec![who.persona],
            machine: who.machine,
            is_agent: who.is_agent,
        },
        Err(_) => CallerInfo {
            handle: writer.to_owned(),
            roles: Vec::new(),
            machine: String::new(),
            is_agent: true,
        },
    })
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

/// The last render of one store target: what the checkpoint wrote, the target's version and the store's position then.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct LastRender {
    sha: String,
    path: String,
    text: String,
    version: String,
    position: u64,
}

/// The per-machine record of the last checkpoint render of every target, and of the both-sides questions asked.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RenderLedger {
    #[serde(default)]
    renders: std::collections::BTreeMap<String, LastRender>,
    #[serde(default)]
    asked: std::collections::BTreeSet<String>,
}

const LEDGER_NAME: &str = "work-render.json";

impl RenderLedger {
    fn dir(main: &Path) -> PathBuf {
        main.join(".fgos").join("cache")
    }

    /// The ledger of the main checkout `main`; a missing or unreadable one is empty (no baseline: nothing is imported
    /// from a file whose last render is unknown, and the next render writes the store's values).
    pub fn read(main: &Path) -> Self {
        std::fs::read(Self::dir(main).join(LEDGER_NAME))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn save(&self, main: &Path) -> Result<(), String> {
        let dir = Self::dir(main);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        fgos_durable_file::replace_durably(&dir, LEDGER_NAME, &bytes)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Records what a published land rendered as the last render of each target.
    pub fn record(main: &Path, rendered: &[RenderedBlob]) -> Result<(), String> {
        if rendered.is_empty() {
            return Ok(());
        }
        let mut ledger = Self::read(main);
        for blob in rendered {
            ledger.renders.insert(
                blob.target.clone(),
                LastRender {
                    sha: blob.sha.clone(),
                    path: blob.path.clone(),
                    text: blob.text.clone(),
                    version: blob.version.clone(),
                    position: blob.position,
                },
            );
        }
        ledger.save(main)
    }
}

/// A question for the owner about a field the store and a landed file both changed since the last render.
#[derive(Debug, Clone, PartialEq, Eq)]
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
        return discussion_id(dir).map(|id| (format!("discussion:{id}"), Scope::Discussion));
    }
    let dir = rest.strip_suffix("/plan.md").filter(|d| !d.contains('/'))?;
    (dir != "discussions").then(|| (format!("plan:{dir}"), Scope::Plan))
}

/// `ds-<id>` of a discussion directory name `ds-<id>-<slug>`.
fn discussion_id(dir: &str) -> Option<String> {
    let mut parts = dir.splitn(3, '-');
    let (ds, id) = (parts.next()?, parts.next()?);
    (ds == "ds" && !id.is_empty()).then(|| format!("ds-{id}"))
}

/// The repo path of an artifact's file, found under `root`.
fn artifact_path(root: &Path, address: &str) -> Option<String> {
    if let Some(dir) = address.strip_prefix("plan:") {
        return Some(format!("plans/{dir}/plan.md"));
    }
    let id = address.strip_prefix("discussion:")?;
    std::fs::read_dir(root.join("plans/discussions"))
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|name| discussion_id(name).as_deref() == Some(id))
        .map(|name| format!("plans/discussions/{name}/DISCUSSION.md"))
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

fn question_ref(committing: &[String]) -> String {
    for path in committing {
        let rest = path.strip_prefix("plans/").unwrap_or("");
        if let Some(dir) = rest
            .strip_prefix("discussions/")
            .and_then(|r| r.split('/').next())
        {
            return format!("discussion:{dir}#Q1");
        }
        if let Some(dir) = rest.strip_suffix("/plan.md") {
            return format!("plan:{dir}");
        }
    }
    "plan:unknown".to_owned()
}

/// The checkpoint of a land: reverse load, then render. See the section header.
pub fn checkpoint_load(
    env: &CheckpointEnv<'_>,
    request: &CheckpointRequest<'_>,
) -> Result<Checkpoint, CheckpointRefusal> {
    let door = env.door;
    let mut ledger = RenderLedger::read(env.main);
    let events = door.log.read_since(0).map_err(|e| from_record(&e))?;
    let view = View::fold_converging(events.clone());
    let who = door.caller.caller().map_err(|e| from_record(&e))?;
    let ctx = TransitionCtx {
        caller_is_person: !who.is_agent,
        ..TransitionCtx::default()
    };

    // 1. Reverse load: every portfolio file this land commits that differs from its last render.
    let mut refusals = Vec::new();
    let mut applies: Vec<(String, Scope, String, String, Vec<Classified>)> = Vec::new();
    let mut questions = Vec::new();
    for path in request.committing {
        let Ok(text) = std::fs::read_to_string(request.root.join(path)) else {
            continue;
        };
        let Some((target, scope)) = target_of(path, &text) else {
            continue;
        };
        if scope == Scope::Item && !view.items.contains_key(&target) {
            continue;
        }
        let Some(last) = ledger.renders.get(&target).cloned() else {
            continue;
        };
        if blob_sha(&text) == last.sha {
            continue;
        }
        let changes = diff(scope, &last.text, &text)
            .map_err(|e| checkpoint_refusal("invalid-field", format!("{path}: {}", e.0)))?;
        let since: Vec<Event> = events
            .iter()
            .skip(usize::try_from(last.position).unwrap_or(usize::MAX))
            .map(|(_, e)| e.clone())
            .collect();
        let classified = classify(&view, door.registry, &target, &changes, &since, &ctx)
            .map_err(|e| from_record(&e))?;
        for c in &classified {
            match &c.verdict {
                Verdict::Refuse(why) => refusals.push(format!(
                    "{path}: {}: {}",
                    c.change.field,
                    super::backlog_door::refusal_text(why)
                )),
                Verdict::BothSides => questions.push(OwnerQuestion {
                    reference: question_ref(request.committing),
                    headline: format!("{target}: {} changed in the file and in the store", c.change.field),
                    what: format!(
                        "{path} changed `{}` by hand while the store changed it too since the last render; the land keeps the store's value.",
                        c.change.field
                    ),
                    cause: "Both sides changed the same rendered field after the last checkpoint, so neither can be taken without losing the other.".to_owned(),
                    store_value: stored_value(&view, &target, scope, &c.change.field),
                    file_value: c.change.now.as_ref().map(Field::display).unwrap_or_default(),
                }),
                Verdict::Import => {}
            }
        }
        applies.push((path.clone(), scope, target, text, classified));
    }
    if !refusals.is_empty() {
        return Err(checkpoint_refusal(
            "land-reverse-load-refused",
            refusals.join("; "),
        ));
    }
    for question in &questions {
        let key = format!(
            "{}|{}|{}",
            question.headline, question.store_value, question.file_value
        );
        if ledger.asked.contains(&key) {
            continue;
        }
        (env.ask)(question).map_err(|why| checkpoint_refusal("land-question-unfiled", why))?;
        ledger.asked.insert(key);
        ledger
            .save(env.main)
            .map_err(|why| checkpoint_refusal("land-ledger-unwritable", why))?;
    }
    for (_, scope, target, text, classified) in &applies {
        let last = ledger.renders[target].clone();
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
            if classified.iter().any(|c| imported(&c)) {
                let held: Vec<&Change> = classified
                    .iter()
                    .filter(|c| c.verdict != Verdict::Import)
                    .map(|c| &c.change)
                    .collect();
                door.import(
                    target,
                    &last.text,
                    &with_reverted(text, &held),
                    &WriteOpts::default(),
                )
                .map_err(|e| from_record(&e))?;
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
        }
    }

    // 2. Render what changed in the store since the last checkpoint.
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
        for dir in ITEM_DIRS {
            let Ok(listing) = std::fs::read_dir(request.root.join(dir)) else {
                continue;
            };
            for entry in listing.filter_map(|e| e.ok()) {
                let path = format!("{dir}{}", entry.file_name().to_string_lossy());
                if !path.ends_with(".md") {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(entry.path()) {
                    if let Some(id) = item_id_of(&text) {
                        item_files.insert(id, (path, text));
                    }
                }
            }
        }
        for file in request.pending {
            if let Ok(text) = String::from_utf8(file.bytes.clone()) {
                if let Some(id) = item_id_of(&text) {
                    item_files.insert(id, (file.path.clone(), text));
                }
            }
        }
    }
    let mut item_texts: std::collections::BTreeMap<String, (String, String)> = Default::default();
    for (id, (path, text)) in &item_files {
        let Some(item) = view.items.get(id) else {
            continue;
        };
        let version = view.version(&item.id).to_owned();
        let unchanged = ledger.renders.get(id).is_some_and(|l| l.version == version);
        let out = render_item_over(&view, id, text).map_err(|e| from_record(&e))?;
        item_texts.insert(id.clone(), (path.clone(), out.text.clone()));
        if unchanged {
            continue;
        }
        if out.text != *text || request.pending.iter().any(|f| &f.path == path) {
            put(&mut files, path, Some(out.text.clone().into_bytes()));
        }
        rendered.push(blob(id, path, &out.text, version));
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

    let mut addresses: std::collections::BTreeSet<String> = Default::default();
    for key in view.artifacts.keys() {
        let address = key.split('#').next().unwrap_or(key);
        if address.starts_with("plan:") || address.starts_with("discussion:") {
            addresses.insert(address.to_owned());
        }
    }
    for address in addresses {
        let version = version_of(&view, &address);
        if ledger
            .renders
            .get(&address)
            .is_some_and(|l| l.version == version)
        {
            continue;
        }
        let Some(path) = artifact_path(request.root, &address) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(request.root.join(&path)) else {
            continue;
        };
        let out = render_artifact(&view, &address, &text).map_err(|e| from_record(&e))?;
        if out != text {
            put(&mut files, &path, Some(out.clone().into_bytes()));
        }
        rendered.push(blob(&address, &path, &out, version));
    }

    if let Some(index) = checkpoint_index(&view, request.root, &index_paths) {
        put(&mut files, "plans/backlog.md", Some(index.into_bytes()));
    }
    Ok(Checkpoint { files, rendered })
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
    let (discussions, plans) = citing_of(root);
    render_index(view, &relative, &discussions, &plans).ok()
}

/// The discussions and plans of the checkout that may cite items, as their files say.
fn citing_of(root: &Path) -> (Vec<CitingDiscussion>, Vec<CitingPlan>) {
    let front_of = |path: &Path| -> Option<Vec<fgos_work_item::render::Entry>> {
        let text = std::fs::read_to_string(path).ok()?;
        let parts = fgos_work_item::render::split(&text)?;
        Some(fgos_work_item::render::entries(parts.front))
    };
    let text_of = |entries: &[fgos_work_item::render::Entry], key: &str| {
        entries
            .iter()
            .find(|e| e.key == key)
            .and_then(|e| e.field.text().map(str::to_owned))
            .unwrap_or_default()
    };
    let list_of = |entries: &[fgos_work_item::render::Entry], key: &str| match entries
        .iter()
        .find(|e| e.key == key)
        .map(|e| &e.field)
    {
        Some(Field::List(items)) => items.clone(),
        _ => Vec::new(),
    };
    let (mut discussions, mut plans) = (Vec::new(), Vec::new());
    if let Ok(listing) = std::fs::read_dir(root.join("plans")) {
        for entry in listing.filter_map(|e| e.ok()) {
            let dir = entry.file_name().to_string_lossy().into_owned();
            if dir == "discussions" {
                if let Ok(inner) = std::fs::read_dir(entry.path()) {
                    for d in inner.filter_map(|e| e.ok()) {
                        let name = d.file_name().to_string_lossy().into_owned();
                        let Some(id) = discussion_id(&name) else {
                            continue;
                        };
                        if let Some(front) = front_of(&d.path().join("DISCUSSION.md")) {
                            discussions.push(CitingDiscussion {
                                id,
                                dir: name,
                                status: text_of(&front, "status"),
                                source: list_of(&front, "source"),
                            });
                        }
                    }
                }
            } else if let Some(front) = front_of(&entry.path().join("plan.md")) {
                plans.push(CitingPlan {
                    dir,
                    status: text_of(&front, "status"),
                    source: list_of(&front, "source"),
                });
            }
        }
    }
    (discussions, plans)
}

/// A plan turning done closes the backlog items it cites as `status set done` events; answers the ids the store does
/// not know, which still close through their file.
pub fn checkpoint_close_items(
    env: &CheckpointEnv<'_>,
    ids: &[String],
) -> Result<Vec<String>, CheckpointRefusal> {
    let view = env.door.view().map_err(|e| from_record(&e))?;
    let mut unknown = Vec::new();
    for id in ids {
        let Some(item) = view.items.get(id) else {
            unknown.push(id.clone());
            continue;
        };
        if matches!(item.status.as_str(), "done" | "wontfix") {
            continue;
        }
        // The status table owns whether `done` is reachable (only from `delivered`): an item the table will not close
        // refuses the land with the table's own code, never a closed file the store disagrees with.
        env.door
            .set(
                id,
                &SetItem {
                    status: Some("done".to_owned()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .map_err(|e| from_record(&e))?;
    }
    Ok(unknown)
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

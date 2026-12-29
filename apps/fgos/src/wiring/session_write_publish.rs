//! The publisher a head's `session write` goes through: the paths land (`fgos_land`), composed here for the main
//! checkout of the head's project. Nothing in this file commits, fetches or pushes; it only builds the land's ports
//! and reads what the land asks of its caller.
//!
//! - `catch_up` is the land's own first step alone (`fgos_land::land::catch_up`): under the target's merge slot the
//!   main checkout is fast-forwarded to the remote tip before anything is written. A branch with commits its remote
//!   lacks (an earlier publish committed but could not push) comes back as `BranchAhead`.
//! - `path_clean` answers whether the path has no uncommitted change in the main checkout (Git's own status read).
//! - `path_oid` is the git blob id of the file as the main checkout holds it, hashed by the Git door (never written).
//! - `publish` lands the path: only that path is committed with the subject `docs(<role>): write <path>` and the
//!   head's writer key, and the checked-out branch is pushed without force; a land refusal comes back by its own
//!   name. A portfolio file's hand edit is first reverse-loaded into the work-item record (attributed to the writer,
//!   applied once the land is published); its render and the index wait for the next `fgos backlog checkpoint`.
//!
//! The composition root hands it to the supervisor route as a parameter (`fgos_run_supervisor::route::main`).
// The land refusal is the land door's by-value error and a few publisher entry points are wired by a later step;
// boxing the refusal or removing the entry points here would change callers outside this file.
#![allow(clippy::result_large_err, clippy::large_enum_variant, dead_code)]

use fgos_supervision::kept::CHECKS_LEDGER;
use fgos_supervision::release_check::{CheckGreen, ReleaseChecks};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fgos_git::{
    CommitRequest, GitDriver, HeadFact, Ignored, Inspect, Oid, RefName, RemoteGrant, RepoHandle,
    ResolveRepo, ResultCode, Submodules, Untracked,
};
use fgos_land::land::{catch_up, catch_up_if_behind, LandCommand, LandPorts};
use fgos_run_supervisor::route::{CatchUpRefusal, PublishRefusal, SaveBy, WritePublisher};

use super::backlog_checkpoint::{self, SupervisionEdit};
use super::branch_refresh;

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

/// The green `release check` records of this project, kept in its Store so a peer machine that synced it
/// finds them. A store that cannot be opened or read answers no record, so the check simply runs.
struct StoreCheckRecords;

impl StoreCheckRecords {
    fn open(root: &Path) -> Option<(ReleaseChecks, String)> {
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let ledger = super::store_host::split_ledger(root, CHECKS_LEDGER, &writer).ok()??;
        let machine = super::store_host::clone_at(root).ok()??.machine;
        Some((ReleaseChecks::new(Box::new(ledger)), machine))
    }
}

impl fgos_run_supervisor::route::CheckRecords for StoreCheckRecords {
    fn find(&self, root: &Path, tip: &str, checks: &str, env: &str) -> Option<(String, String)> {
        let (records, _) = Self::open(root)?;
        let green = records.find(tip, checks, env).ok()??;
        Some((green.machine, green.at))
    }

    fn record(&self, root: &Path, tip: &str, checks: &str, env: &str) {
        let Some((records, machine)) = Self::open(root) else {
            return;
        };
        let _ = records.record(&CheckGreen {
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
                    code: format!("{}:admission-restore-failed", why.code),
                }
            })?;
        }
        // A push that lost the race leaves this trunk behind origin: pull it now, so this checkout reads the
        // winner's bytes. Best effort; the next catch-up retries a failure.
        let _ = catch_up_within(main, actor, wait_ms, PULL_AFTER_FAILURE_SLOT_WAIT_MS);
        return Err(EditRefusal { code: why.code });
    }
    Ok(true)
}

/// Why `publish_edit` refused: the one code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditRefusal {
    pub code: String,
}

impl From<String> for EditRefusal {
    fn from(code: String) -> Self {
        Self { code }
    }
}

impl From<&str> for EditRefusal {
    fn from(code: &str) -> Self {
        code.to_owned().into()
    }
}

/// A head's `session save`: commits exactly `paths` of the linked worktree `checkout`. For a session worktree it
/// first commits the merge this role left open there, and afterwards merges the trunk when the trunk changed a path the
/// branch also changed. Nothing is pushed and no merge slot is taken. The save stands whatever the refresh came to:
/// `refresh` says it. A save that changes nothing and concludes no merge is refused `save-nothing-to-commit`.
/// What can be judged without Git is refused before the merge is concluded; a commit of the named paths that fails
/// after it is `save-paths-not-committed`, naming the merge commit.
fn save(
    checkout: &Path,
    paths: &[String],
    message: &str,
    by: &SaveBy<'_>,
) -> Result<serde_json::Value, PublishRefusal> {
    let (state, _) = fgos_holder_lock::state_root();
    let head = by.session_writes.map(|writes| branch_refresh::Head {
        role: by.role,
        commit_for: by.writer,
        writes,
    });
    judge_save(paths, message)?;
    let merged = match &head {
        Some(head) => branch_refresh::conclude(checkout, head, paths)
            .map_err(|why| refusal(&why.code, why.detail))?,
        None => None,
    };
    let (commit, committed) = match save_in(&state, checkout, paths, message, by.writer) {
        Ok(saved) => saved,
        Err(why) if why.code == "save-nothing-to-commit" => match &merged {
            Some(merged) => (merged.commit.clone(), Vec::new()),
            None => return Err(why),
        },
        Err(why) => {
            return Err(match &merged {
                Some(merged) => refusal(
                    "save-paths-not-committed",
                    format!(
                        "the merge is committed as {} ({}); the other named paths are not: {}: {}",
                        merged.commit,
                        merged.paths.join(", "),
                        why.code,
                        why.detail
                    ),
                ),
                None => why,
            })
        }
    };
    let mut reply = serde_json::json!({"commit": commit, "paths": committed});
    if let Some(merged) = merged {
        reply["merged"] = serde_json::json!({"commit": merged.commit, "paths": merged.paths});
    }
    if let Some(head) = &head {
        reply["refresh"] =
            branch_refresh::refresh(checkout, head, branch_refresh::When::Overlap).reply();
    }
    Ok(reply)
}

/// The refusals of the commit that the request alone decides, by the Git door's own rules for a message and for
/// write entries: judged first, so that none of them arrives after a merge commit was made.
fn judge_save(paths: &[String], message: &str) -> Result<(), PublishRefusal> {
    if message.is_empty() || message.contains('\0') || message.len() > 1024 * 1024 {
        return Err(refusal("save-commit-refused", "invalid-commit-message"));
    }
    fgos_write_scope::canonicalize_all(paths)
        .map(drop)
        .map_err(|e| refusal("save-commit-refused", e.to_string()))
}

/// One ScopedCommit of the literal `paths` as `writer`: the commit and the files it holds.
fn save_in(
    state: &Path,
    checkout: &Path,
    paths: &[String],
    message: &str,
    writer: &str,
) -> Result<(String, Vec<String>), PublishRefusal> {
    // `session save` commits a head's edits: an agent's commit, named by the writer id the save already carries.
    let driver = GitDriver::new(state)
        .map(|driver| driver.with_commit_for(writer))
        .map_err(|e| refusal("save-git-unavailable", e.cause))?;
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
        .preflight_commit(&repo, held()?, None, None)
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
        (ResultCode::Committed, Some(oid)) => Ok((oid.as_str().to_owned(), result.files)),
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

pub(super) struct Checkout {
    pub(super) driver: GitDriver,
    pub(super) repo: RepoHandle,
    pub(super) main: PathBuf,
}

/// The main checkout `root` is, opened. A head works in the main checkout; any other directory has no land to join.
pub(super) fn open_main(root: &Path) -> Result<Checkout, PublishRefusal> {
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
    let checkout = open_main(root)?;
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
    let checkout = open_main(root)?;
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

/// What the keeper's look at origin came to, when it is no failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrunkCatchUp {
    /// The trunk holds origin's tip, or was moved to it.
    Current,
    /// The merge slot is held; the next run tries again.
    Busy,
    /// A state that needs nobody (no origin, origin not readable now, local trunk ahead, another branch checked
    /// out), by its code: nothing was moved.
    Left(String),
}

/// The keeper's [`catch_up_main_within`]: it names no target, so it only ever moves the project trunk and leaves a
/// main checkout on another branch alone; it takes no merge slot when there is nothing new and never waits for one.
pub fn catch_up_trunk_if_behind(root: &Path, writer: &str) -> Result<TrunkCatchUp, PublishRefusal> {
    let checkout = open_main(root)?;
    let caught = with_land_ports(&checkout, writer, (WAIT_MS, 0), |ports| {
        catch_up_if_behind(&LandCommand::default(), ports)
    });
    let why = match caught {
        Ok(Ok(())) => return Ok(TrunkCatchUp::Current),
        Ok(Err(why)) => why,
        Err(why) if why.code == "write-remote-unreadable" => {
            return Ok(TrunkCatchUp::Left(why.code))
        }
        Err(why) => return Err(why),
    };
    // At the look only an origin that cannot be reached is quiet: a bad origin configuration is a failure.
    let unreachable = matches!(
        why.code.as_str(),
        "remote-advertisement-failed" | "git-timeout"
    );
    let origin_unreadable = (why.at == Some("read origin") && unreachable)
        || (why.at == Some("fetch")
            && (why.code.starts_with("remote-") || why.code == "git-timeout"))
        || why.code == "land-remote-outcome-unknown";
    let needs_nobody = matches!(
        why.code.as_str(),
        "land-target-ahead" | "land-target-not-checked-out"
    );
    match () {
        () if origin_unreadable || needs_nobody => Ok(TrunkCatchUp::Left(why.code)),
        // A fetch that did not complete is refused like a rejected push; only a trunk with a commit to push
        // can have met the latter.
        () if why.code == "land-remote-diverged" && nothing_to_push(&checkout) => {
            Ok(TrunkCatchUp::Left(why.code))
        }
        () if why.retryable => Ok(TrunkCatchUp::Busy),
        () => Err(refusal(&why.code, why.detail)),
    }
}

/// Whether the checked-out branch holds no commit that origin lacks, judged by origin's tracking ref of it or,
/// while there is none yet, by the tip origin advertises now. That tip can be compared only when its commit is
/// already here. When it cannot be told (origin not readable, no such branch on origin, tip never fetched) the
/// answer is no, so the refusal stays a failure.
fn nothing_to_push(checkout: &Checkout) -> bool {
    let Ok(branch) = checked_out_branch(checkout) else {
        return false;
    };
    let tip = |name: String| {
        checkout
            .driver
            .resolve_commit_ref(&checkout.repo, &name)
            .ok()
            .flatten()
    };
    let Some(local) = tip(format!("refs/heads/{branch}")) else {
        return false;
    };
    tip(format!("refs/remotes/{REMOTE}/{branch}"))
        .or_else(|| advertised_tip(checkout, &branch))
        .is_some_and(|origin| {
            checkout
                .driver
                .ancestry(&checkout.repo, &local, &origin)
                .unwrap_or(false)
        })
}

/// The commit origin lists for `branch` now, when it can be read.
fn advertised_tip(checkout: &Checkout, branch: &str) -> Option<Oid> {
    let name = RefName::parse(&format!("refs/heads/{branch}")).ok()?;
    let grant = grant(checkout).ok()?;
    checkout
        .driver
        .inspect_remote(&checkout.repo, vec![], &grant, std::slice::from_ref(&name))
        .ok()?
        .into_iter()
        .find(|r| r.name == name)
        .map(|r| r.oid)
}

/// The land ports of the main checkout `checkout` for `writer`: the merge slot is waited for up to `slot_wait_ms` and
/// the checkout, once the slot is held, up to `wait_ms`. No consent, capacity or worktree port: a paths land asks none.
pub(super) fn with_land_ports<T>(
    checkout: &Checkout,
    writer: &str,
    (wait_ms, slot_wait_ms): (u64, u64),
    run: impl FnOnce(&LandPorts<'_>) -> T,
) -> Result<T, PublishRefusal> {
    let grant = grant(checkout)?;
    let (state, _) = fgos_holder_lock::state_root();
    let writer_is_dead = writer_is_dead(&state);
    let ports = LandPorts {
        git: &checkout.driver,
        repo: &checkout.repo,
        remote: &grant,
        writer,
        operation_id: &operation_id,
        writer_is_dead: &writer_is_dead,
        wait_ms,
        slot_wait_ms,
        load_1m: None,
        capacity: None,
        consent: None,
        sibling: None,
    };
    Ok(run(&ports))
}

/// [`catch_up_main_within`] with the checkout wait the land holds the slot for given too.
fn catch_up_within(
    root: &Path,
    writer: &str,
    wait_ms: u64,
    slot_wait_ms: u64,
) -> Result<(), CatchUpRefusal> {
    let checkout = open_main(root).map_err(CatchUpRefusal::Refused)?;
    let target = checked_out_branch(&checkout).map_err(CatchUpRefusal::Refused)?;
    let command = LandCommand {
        target: Some(target),
        ..LandCommand::default()
    };
    with_land_ports(&checkout, writer, (wait_ms, slot_wait_ms), |ports| {
        catch_up(&command, ports)
    })
    .map_err(CatchUpRefusal::Refused)?
    .map_err(|why| match why.code.as_str() {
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
/// `plans/backlog/<id>-<slug>.md` (`write-item-invalid` otherwise; the request takes back a file it created), a
/// file Git does not track yet takes a minted id, and no other tracked file holds its id. The generated index is not written here: the next
/// `fgos backlog checkpoint` renders it.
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
    // One file per id: another tracked file of the same id would make the index the checkpoint renders invalid.
    let prefix = format!("{}-", item.id);
    if let Some(other) = tracked.iter().find(|other| {
        other.as_str() != path
            && portfolio::backlog_item_name(other).is_some_and(|name| name.starts_with(&prefix))
    }) {
        return Err(invalid(format!(
            "{path}: id '{}' is already the item {other}",
            item.id
        )));
    }
    Ok(())
}

/// Lands `path` from the main checkout of `root` for the head holding `role`, written as `writer`. Returns the commit.
fn publish(root: &Path, path: &str, role: &str, writer: &str) -> Result<String, PublishRefusal> {
    publish_within(root, path, role, writer, WAIT_MS)
}

/// [`publish`] whose merge-slot and checkout waits are `wait_ms`.
pub fn publish_within(
    root: &Path,
    path: &str,
    role: &str,
    writer: &str,
    wait_ms: u64,
) -> Result<String, PublishRefusal> {
    publish_with_edit(root, path, role, writer, wait_ms, None)
}

fn publish_with_edit(
    root: &Path,
    path: &str,
    role: &str,
    writer: &str,
    wait_ms: u64,
    edit: Option<&SupervisionEdit<'_>>,
) -> Result<String, PublishRefusal> {
    let checkout = open_main(root)?;
    if portfolio::backlog_item_name(path).is_some() {
        check_backlog_item(&checkout, path)?;
    }
    let command = LandCommand {
        target: Some(checked_out_branch(&checkout)?),
        paths: Some(vec![path.to_owned()]),
        message: format!("docs({role}): write {path}"),
        ..LandCommand::default()
    };
    let refused = |why: backlog_checkpoint::CheckpointRefusal| refusal(&why.code, why.detail);
    with_land_ports(&checkout, writer, (wait_ms, wait_ms), |ports| {
        if !backlog_checkpoint::is_rendered_file(path) {
            return fgos_land::land::land(&command, ports)
                .map(|landed| landed.main_sha)
                .map_err(|why| refusal(&why.code, why.detail_with_note()));
        }
        let index = |at: &Path, committing: &[String]| {
            let (order, store) = super::backlog_host::index_inputs(&checkout.main);
            let lens = portfolio::IndexLens {
                order: &order,
                store: &store,
            };
            portfolio::backlog_index(&checkout.driver, &checkout.repo, at, committing, &lens)
        };
        backlog_checkpoint::with_record_port(
            &checkout.main,
            writer,
            backlog_checkpoint::resolve_checkpoint_caller(writer),
            &index,
            edit,
            |port, _| backlog_checkpoint::land_reverse_loaded(ports, port, &command, path),
        )
        .map_err(refused)?
        .map_err(refused)
    })?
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

    // Why no existing test proves it: the keeper's runs have a tracking ref, and only the function can be asked
    // about a checkout that has none yet.
    #[cfg_attr(
        windows,
        ignore = "the borrow helper role is served by the fgos binary, which the unit-test binary is not"
    )]
    #[test]
    fn without_a_tracking_ref_only_a_tip_origin_holds_counts_as_nothing_to_push() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-push-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (main, state) = (root.join("main"), root.join("state"));
        std::fs::create_dir_all(&main).unwrap();
        fgos_holder_lock::state_root::create_state_root(&state).unwrap();
        let origin = root.join("origin.git");
        git(&root, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["config", "user.name", "t"]);
        git(&main, &["config", "user.email", "t@example.test"]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "base"]);
        git(
            &main,
            &["remote", "add", "origin", origin.to_str().unwrap()],
        );
        git(&main, &["push", "-q", "origin", "main"]);
        git(&main, &["update-ref", "-d", "refs/remotes/origin/main"]);
        let driver = GitDriver::new(&state).expect("git driver");
        let repo = match driver.resolve_repo(&main, &main).expect("resolve repo") {
            ResolveRepo::Repository(repo) => repo,
            ResolveRepo::NotARepository => panic!("main is a repository"),
        };
        let checkout = Checkout {
            driver,
            repo,
            main: main.clone(),
        };

        assert!(nothing_to_push(&checkout));
        git(&main, &["commit", "-q", "--allow-empty", "-m", "local"]);
        assert!(!nothing_to_push(&checkout));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg_attr(
        windows,
        ignore = "the borrow helper role is served by the fgos binary, which the unit-test binary is not"
    )]
    #[test]
    fn save_commits_only_the_requested_changed_paths_on_the_worktree_branch_and_never_moves_main() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-save-{}", std::process::id()));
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
        let (oid, _) = save_in(&state, &work, &paths, "docs: save a", "head:x").expect("saved");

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

    // Why no existing test proves it: the hook of a commit can tell an agent's from a person's only when the commit
    // door names the agent, and `session save` is one of the two routes that must (the runner is the other).
    #[cfg(unix)]
    #[test]
    fn save_names_the_writer_it_commits_for_to_the_commit_hook() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-save-for-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (main, work, state) = (root.join("main"), root.join("work"), root.join("state"));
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
        let log = root.join("hook-for.log");
        std::fs::create_dir(main.join("hooks")).unwrap();
        fgos_process::test_support::install_script(
            &main.join("hooks/pre-commit"),
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"${{FGOS_COMMIT_FOR-unset}}\" >> '{}'\n",
                log.display()
            )
            .as_bytes(),
        );
        git(&main, &["config", "core.hooksPath", "hooks"]);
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
        std::fs::write(work.join("a.md"), "a edited\n").unwrap();
        save_in(
            &state,
            &work,
            &["a.md".to_owned()],
            "docs: save a",
            "head:x",
        )
        .expect("saved");
        let logged = std::fs::read_to_string(&log).unwrap();
        assert!(
            logged.lines().count() >= 1 && logged.lines().all(|line| line == "head:x"),
            "the hook of the save names the writer it commits for: {logged:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg_attr(
        windows,
        ignore = "the borrow helper role is served by the fgos binary, which the unit-test binary is not"
    )]
    #[test]
    fn save_commits_a_new_discussion_file_each_round_so_the_discussion_branch_is_clean_and_lands_as_is(
    ) {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-save-disc-{}", std::process::id()));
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
            writer_is_dead: &dead,
            wait_ms: WAIT_MS,
            slot_wait_ms: WAIT_MS,
            load_1m: None,
            capacity: None,
            consent: None,
            sibling: None,
        };
        let command = LandCommand {
            branch: Some("discussion/topic".to_owned()),
            target: Some("main".to_owned()),
            message: "land discussion/topic".to_owned(),
            ..LandCommand::default()
        };
        let landed = fgos_land::land::land(&command, &ports).expect("discussion branch lands");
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

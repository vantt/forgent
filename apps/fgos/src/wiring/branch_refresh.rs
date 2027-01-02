//! Keeps a head's own branch current with the trunk: fetch, then the Git component's operation-owned sync
//! (`start_sync`, `continue_sync`) under the checkout's custody. A leaf: it uses the Git, lock and durable-file
//! components only, so test crates include it by path.
//!
//! The sync is recorded as the head's ROLE, not as one session: the merge a rotated or crashed head left open is
//! continued by the next session of the same role, in the same worktree, and by no one else. No session's death makes
//! it recoverable by another writer, which would end the merge under the head's edits.
//!
//! What a process death leaves, at each step: before the merge, nothing (or a chain the next call closes); between
//! the merge and its commit, an open merge the next call continues, or, when the merge was not yet recorded, aborts;
//! during an abort, copies of the head's own edits under the worktree's Git directory, put back by the next call.
//! A merge commit a hook refused leaves the merge open with the head's resolution, and a later call commits it again.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fgos_git::{
    wal::{OperationKind, OsFileSystem, Outcome, Wal, WAL_SCAN_BOUND},
    DiffScope, DiffSides, GitDriver, Ignored, Inspect, Oid, OperationError, PathValue, RefName,
    RefValue, RemoteGrant, RepoHandle, ResolveRepo, Submodules, TrunkFact, Untracked,
};
use fgos_holder_lock::{BorrowedHandle, Handle};
use serde_json::{json, Value};

const REMOTE: &str = "origin";
/// The fetch of a refresh, of a head's start and of a watcher tick: a head's request ends at 60 s.
pub const FETCH_BUDGET: Duration = Duration::from_secs(15);
const FETCH_BUSY_PAUSE: Duration = Duration::from_millis(50);
const PAGE: usize = 4096;
const MAX_PAGES: usize = 250;
/// The largest blob the Git door reads for one path.
const MAX_KEPT_BYTES: usize = 32 * 1024 * 1024;
/// The directory, under the worktree's Git directory, that holds the head's edits while a merge is aborted.
const KEPT: &str = "fgos-refresh-kept";
const MANIFEST: &str = "manifest.json";

/// Why a refresh or a conclusion could not run, by code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub code: String,
    pub detail: String,
}

fn failed(code: &str, detail: impl Into<String>) -> Failed {
    Failed {
        code: code.to_owned(),
        detail: detail.into(),
    }
}

fn git_failed(step: &str, error: OperationError) -> Failed {
    let stderr = String::from_utf8_lossy(&error.stderr);
    let said = stderr.trim();
    let detail = match said.is_empty() {
        true => format!("{step}: {}", error.cause),
        false => format!("{step}: {}: {said}", error.cause),
    };
    failed("refresh-git-refused", detail)
}

/// Whose branch is refreshed and what it may write.
pub struct Head<'a> {
    /// The role the sync is recorded as (`head:<persona>-<name>`).
    pub role: &'a str,
    /// The writer the merge commit's hooks see.
    pub commit_for: &'a str,
    /// The head's granted writes, relative to the worktree.
    pub writes: &'a [String],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// A start or a land: whenever the branch is behind.
    Behind,
    /// A save: only when the trunk changed a path this branch also changed.
    Overlap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    pub commit: String,
    pub paths: Vec<String>,
}

/// What a refresh came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refresh {
    /// The branch holds the trunk.
    Current,
    Merged(Merged),
    /// The merge is left open with its markers in these files.
    Conflicted(Vec<String>),
    /// The branch stays behind: why, and the paths that are the reason.
    Behind {
        why: String,
        paths: Vec<String>,
    },
}

impl Refresh {
    pub fn reply(&self) -> Value {
        match self {
            Refresh::Current => json!({"state": "current"}),
            Refresh::Merged(m) => {
                json!({"state": "merged", "commit": m.commit, "paths": m.paths})
            }
            Refresh::Conflicted(paths) => json!({"state": "conflicted", "paths": paths}),
            Refresh::Behind { why, paths } => {
                json!({"state": "behind", "why": why, "paths": paths})
            }
        }
    }

    /// The warning of a start that goes on with this outcome; `None` when there is nothing to tell.
    pub fn warning(&self) -> Option<String> {
        match self {
            Refresh::Current | Refresh::Merged(_) => None,
            Refresh::Conflicted(paths) => Some(format!(
                "branch-conflicted: the trunk is merged with conflicts in {}; solve them and save",
                paths.join(", ")
            )),
            Refresh::Behind { why, paths } if paths.is_empty() => {
                Some(format!("branch-behind: {why}"))
            }
            Refresh::Behind { why, paths } => {
                Some(format!("branch-behind: {why}: {}", paths.join(", ")))
            }
        }
    }
}

static OPERATIONS: AtomicU64 = AtomicU64::new(0);

fn operation_id(what: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "branch-{what}-{}-{nanos}-{}",
        std::process::id(),
        OPERATIONS.fetch_add(1, Ordering::Relaxed)
    )
}

struct Checkout {
    driver: GitDriver,
    repo: RepoHandle,
    dir: PathBuf,
}

impl Checkout {
    fn open(dir: &Path, commit_for: &str) -> Result<Self, Failed> {
        let (state, _) = fgos_holder_lock::state_root();
        let driver = GitDriver::new(&state)
            .map_err(|e| git_failed("driver", e))?
            .with_commit_for(commit_for);
        let repo = match driver
            .resolve_repo(dir, dir)
            .map_err(|e| git_failed("resolve-repo", e))?
        {
            ResolveRepo::Repository(repo) => repo,
            ResolveRepo::NotARepository => {
                return Err(failed(
                    "refresh-not-a-repository",
                    dir.display().to_string(),
                ))
            }
        };
        let dir = std::fs::canonicalize(dir)
            .map_err(|e| failed("refresh-not-a-repository", format!("{e}")))?;
        Ok(Checkout { driver, repo, dir })
    }

    fn custody(&self) -> Result<Handle, Failed> {
        fgos_git::acquire_checkout_custody(&self.repo, &self.dir)
            .map_err(|e| failed("lock-busy", e.cause))
    }

    fn head(&self) -> Result<Oid, Failed> {
        match self
            .driver
            .resolve_head(&self.repo)
            .map_err(|e| git_failed("head", e))?
        {
            fgos_git::HeadFact::Attached { commit, .. } => Ok(commit),
            _ => Err(failed(
                "refresh-git-refused",
                "the worktree is on no branch",
            )),
        }
    }

    fn changed(&self, from: &Oid, to: &Oid) -> Result<BTreeSet<String>, Failed> {
        let mut out = BTreeSet::new();
        let mut cursor = None;
        for _ in 0..MAX_PAGES {
            let page = self
                .driver
                .diff(
                    &self.repo,
                    DiffSides::Objects(from, to),
                    &DiffScope {
                        prefix: None,
                        renames: false,
                    },
                    cursor,
                    PAGE,
                )
                .map_err(|e| git_failed("diff", e))?;
            out.extend(
                page.entries
                    .iter()
                    .map(|e| String::from_utf8_lossy(&e.path).into_owned()),
            );
            if page.complete {
                return Ok(out);
            }
            cursor = page.next_cursor;
        }
        Err(failed("refresh-git-refused", "too many changed paths"))
    }

    /// The entries with an uncommitted change. A path the index dropped and the worktree holds again has two.
    fn status(&self) -> Result<Vec<Change>, Failed> {
        let mut out = Vec::new();
        let mut cursor = None;
        for _ in 0..MAX_PAGES {
            let page = self
                .driver
                .status(
                    &self.repo,
                    Untracked::All,
                    Submodules::IgnoreDirty,
                    Ignored::Excluded,
                    cursor,
                    PAGE,
                )
                .map_err(|e| git_failed("status", e))?;
            out.extend(page.entries.iter().map(|entry| Change {
                path: String::from_utf8_lossy(&entry.path).into_owned(),
                untracked: entry.untracked,
            }));
            if page.complete {
                return Ok(out);
            }
            cursor = page.next_cursor;
        }
        Err(failed("refresh-git-refused", "too many changed paths"))
    }

    /// The bytes `path` has in a commit or tree; `None` when it holds no file there.
    fn blob(&self, revision: &Oid, path: &str) -> Result<Option<Vec<u8>>, Failed> {
        let read = self
            .driver
            .read_paths_at(
                &self.repo,
                revision,
                &[path.as_bytes().to_vec()],
                MAX_KEPT_BYTES,
            )
            .map_err(|e| git_failed("tree", e))?;
        match read.into_iter().next().map(|r| r.value) {
            Some(PathValue::Blob(bytes)) => Ok(Some(bytes)),
            Some(PathValue::Error(e)) => Err(git_failed("blob", e)),
            _ => Ok(None),
        }
    }

    /// The sync this worktree's journal has not finished, or else the one whose refused commit left its merge open:
    /// its id, writer and whether its merge was recorded.
    fn pending(&self) -> Option<Pending> {
        self.unfinished().or_else(|| self.refused())
    }

    /// A refused commit ends its operation in the journal while the merge stays in the worktree, so the listing of
    /// unfinished operations no longer has it.
    fn refused(&self) -> Option<Pending> {
        let target = self
            .driver
            .resolve_commit_ref(&self.repo, "MERGE_HEAD")
            .ok()??;
        let head = self.head().ok()?;
        let wal = Wal::open_existing(self.repo.common_dir(), OsFileSystem).ok()?;
        let chains = wal.retained(WAL_SCAN_BOUND).ok()?;
        chains
            .iter()
            .filter_map(|chain| {
                let OperationKind::Sync(sync) = &chain.intent().kind else {
                    return None;
                };
                let Some(Outcome::CommitRejected { cause }) = chain.outcome() else {
                    return None;
                };
                // Git's refusal can be committed again; a commit attempt nobody saw end cannot.
                let retryable = match cause.as_str() {
                    "commit-rejected" | "hook-refused" | "hook-rejected" => true,
                    "sync-commit-effect-unknown" => false,
                    _ => return None,
                };
                let here = std::fs::canonicalize(&sync.worktree).ok()? == self.dir;
                (here && sync.head == head.as_str() && sync.target == target.as_str()).then(|| {
                    let pending = Pending {
                        id: chain.last().operation_id.clone(),
                        writer: chain.intent().writer_identity.clone(),
                        recorded: true,
                    };
                    (retryable, pending)
                })
            })
            .max_by_key(|(retryable, _)| *retryable)
            .map(|(_, pending)| pending)
    }

    fn unfinished(&self) -> Option<Pending> {
        let listing = self.driver.list_pending(&self.repo, WAL_SCAN_BOUND).ok()?;
        listing["operations"].as_array()?.iter().find_map(|op| {
            let worktree = op["intent"]["kind"]["Sync"]["worktree"].as_str()?;
            if std::fs::canonicalize(worktree).ok()? != self.dir {
                return None;
            }
            Some(Pending {
                id: op["operationId"].as_str()?.to_owned(),
                writer: op["intent"]["writerIdentity"].as_str()?.to_owned(),
                recorded: !op["phase"].to_string().contains("target-attempt"),
            })
        })
    }
}

struct Change {
    path: String,
    untracked: bool,
}

fn lend(custody: &Handle) -> Result<Vec<BorrowedHandle<'_>>, Failed> {
    BorrowedHandle::new(custody)
        .map(|h| vec![h])
        .map_err(|e| failed("lock-busy", format!("{e:?}")))
}

struct Pending {
    id: String,
    writer: String,
    recorded: bool,
}

/// Fetches the trunk's remote-tracking ref of `root` through the Git door, as `writer`, and names it. Another
/// process fetching it at the same time holds the ref, so a retryable refusal is asked again: for `budget`, or for
/// the busy ceiling when the caller names none.
pub fn fetch_trunk(root: &Path, writer: &str, budget: Option<Duration>) -> Result<RefName, String> {
    fetch_trunk_answered(root, writer, budget).map(|(tracking, _)| tracking)
}

/// [`fetch_trunk`], with whether origin acknowledged the fetch: an unreachable origin may be no error here.
fn fetch_trunk_answered(
    root: &Path,
    writer: &str,
    budget: Option<Duration>,
) -> Result<(RefName, bool), String> {
    let (mut driver, repo) = GitDriver::open_at(root)
        .map_err(|e| e.cause)?
        .ok_or_else(|| "not a repository".to_owned())?;
    if let Some(budget) = budget {
        driver = driver.with_transfer_timeout(budget);
    }
    let branch = trunk_branch(&driver, &repo)?;
    let name = |text: String| RefName::parse(&text).map_err(|e| e.to_string());
    let tracking = name(format!("refs/remotes/origin/{branch}"))?;
    let mapping = fgos_git::RefMapping {
        source: name(format!("refs/heads/{branch}"))?,
        destination: tracking.clone(),
    };
    let grant = RemoteGrant {
        name: REMOTE.to_owned(),
        pinned_url: Inspect::remote_url(&driver, &repo, REMOTE).map_err(|e| e.cause)?,
    };
    let wait = budget.unwrap_or(Duration::from_millis(fgos_holder_lock::BUSY_CEILING_MS));
    let deadline = Instant::now() + wait;
    loop {
        match driver.fetch_refs(
            &repo,
            vec![],
            &grant,
            std::slice::from_ref(&mapping),
            writer,
            &operation_id("fetch"),
        ) {
            Ok(receipt) => {
                let answered = matches!(receipt.remote, fgos_git::Remote::Acknowledged);
                return Ok((tracking, answered));
            }
            Err(e) if e.retryable && Instant::now() < deadline => {
                std::thread::sleep(FETCH_BUSY_PAUSE)
            }
            Err(e) => return Err(e.cause),
        }
    }
}

/// The commit to read the trunk at: origin's tip, fetched now; else the last one fetched, saying so. A repository
/// with a remote and no known tip of origin is refused: its local commits are nobody else's. Only one with no remote
/// at all is read at its local trunk, which the answer says.
pub fn trunk_commit(
    root: &Path,
    writer: &str,
    budget: Option<Duration>,
) -> Result<(Oid, Option<String>), String> {
    let (driver, repo) = GitDriver::open_at(root)
        .map_err(|e| e.cause)?
        .ok_or_else(|| "not a repository".to_owned())?;
    let remote = driver.has_remote(&repo).map_err(|e| e.cause)?;
    let unfetched = match remote.then(|| fetch_trunk_answered(root, writer, budget)) {
        None | Some(Ok((_, true))) => None,
        Some(Ok((_, false))) => Some("origin did not answer the fetch".to_owned()),
        Some(Err(why)) => Some(why),
    };
    let branch = trunk_branch(&driver, &repo)?;
    if !remote {
        let oid = tip(&driver, &repo, &format!("refs/heads/{branch}"))
            .ok_or_else(|| "the trunk has no commit".to_owned())?;
        return Ok((oid, Some("no remote: read at the local trunk".to_owned())));
    }
    match tip(&driver, &repo, &format!("refs/remotes/origin/{branch}")) {
        Some(oid) => Ok((
            oid,
            unfetched.map(|why| {
                format!("origin could not be reached ({why}): read at the last fetched tip")
            }),
        )),
        None => {
            let why = unfetched.map_or_else(String::new, |why| format!(" ({why})"));
            Err(format!("origin's tip of {branch} is not known{why}"))
        }
    }
}

fn trunk_branch(driver: &GitDriver, repo: &RepoHandle) -> Result<String, String> {
    let TrunkFact::Known { trunk, .. } = driver.resolve_trunk(repo, None).map_err(|e| e.cause)?
    else {
        return Err("the trunk is not known".to_owned());
    };
    trunk
        .as_str()
        .strip_prefix("refs/heads/")
        .or_else(|| trunk.as_str().strip_prefix("refs/remotes/origin/"))
        .map(str::to_owned)
        .ok_or_else(|| format!("trunk {} is not a branch", trunk.as_str()))
}

fn tip(driver: &GitDriver, repo: &RepoHandle, name: &str) -> Option<Oid> {
    match driver.resolve_ref(repo, &RefName::parse(name).ok()?) {
        Ok(RefValue::Direct(oid)) => Some(oid),
        _ => None,
    }
}

/// The trunk to merge: origin's, freshly fetched; the local one of a project with no origin. `Err` says why origin
/// could not be read.
fn trunk_tip(at: &Checkout, writer: &str) -> Result<(String, Oid), String> {
    let branch = trunk_branch(&at.driver, &at.repo)?;
    let name = match Inspect::remote_url(&at.driver, &at.repo, REMOTE) {
        Ok(_) => {
            let tracking = fetch_trunk(&at.dir, writer, Some(FETCH_BUDGET))
                .map_err(|why| format!("origin could not be fetched: {why}"))?;
            tracking.as_str().to_owned()
        }
        Err(_) => format!("refs/heads/{branch}"),
    };
    let oid = tip(&at.driver, &at.repo, &name).ok_or_else(|| format!("{name} has no commit"))?;
    Ok((branch, oid))
}

/// Where a branch that does not hold `file` yet can get it from.
pub enum Start {
    /// The commit a new branch starts at.
    At(Oid),
    /// Neither the branch nor the trunk holds `file`: the commit looked at.
    Missing(Oid),
}

/// The starting commit of a head's branch: `branch`'s own tip when it exists, else the newest trunk this project
/// knows (origin fetched once, else the local trunk). A commit that must hold `file` and does not is answered
/// `Missing`, unless the trunk holds it for a later refresh to bring.
pub fn start_point(
    root: &Path,
    branch: &str,
    file: Option<&str>,
    writer: &str,
) -> Result<Start, Failed> {
    let at = Checkout::open(root, writer)?;
    let trunk = trunk_branch(&at.driver, &at.repo).map_err(|why| failed("trunk-unknown", why))?;
    let local = tip(&at.driver, &at.repo, &format!("refs/heads/{trunk}"));
    let fetched = fetch_trunk(&at.dir, writer, Some(FETCH_BUDGET))
        .ok()
        .and_then(|name| tip(&at.driver, &at.repo, name.as_str()));
    let holds = |oid: &Oid| -> Result<bool, Failed> {
        match file {
            None => Ok(true),
            Some(file) => Ok(at.blob(oid, file)?.is_some()),
        }
    };
    let newest = match (&local, &fetched) {
        (Some(local), Some(fetched))
            if at
                .driver
                .ancestry(&at.repo, local, fetched)
                .map_err(|e| git_failed("ancestry", e))? =>
        {
            fetched.clone()
        }
        (Some(local), _) => local.clone(),
        (None, Some(fetched)) => fetched.clone(),
        (None, None) => return Err(failed("trunk-unknown", format!("{trunk} has no commit"))),
    };
    let held = tip(&at.driver, &at.repo, &format!("refs/heads/{branch}")).or_else(|| {
        tip(
            &at.driver,
            &at.repo,
            &format!("refs/remotes/origin/{branch}"),
        )
    });
    let trunks = [Some(&newest), fetched.as_ref(), local.as_ref()];
    for oid in trunks.into_iter().flatten() {
        if holds(oid)? {
            return Ok(Start::At(held.unwrap_or_else(|| oid.clone())));
        }
    }
    match held {
        Some(own) if holds(&own)? => Ok(Start::At(own)),
        _ => Ok(Start::Missing(fetched.unwrap_or(newest))),
    }
}

/// Brings the branch of the worktree `dir` up to the trunk. Never refuses for a state of the branch: what it cannot
/// merge without touching an edit or a path outside the head's writes is left as it is and named.
pub fn refresh(dir: &Path, head: &Head<'_>, when: When) -> Refresh {
    let outcome = (|| {
        let at = Checkout::open(dir, head.commit_for)?;
        restore_kept(&at)?;
        if let Some(open) = settle(&at, head)? {
            return Ok(open);
        }
        merge(&at, head, when)
    })();
    outcome.unwrap_or_else(|why: Failed| Refresh::Behind {
        why: format!("{}: {}", why.code, why.detail),
        paths: vec![],
    })
}

/// What a pending operation of this worktree leaves: `None` when there is none, or it was ended and a new merge may
/// start.
fn settle(at: &Checkout, head: &Head<'_>) -> Result<Option<Refresh>, Failed> {
    let Some(pending) = at.pending() else {
        return Ok(None);
    };
    if pending.writer != head.role {
        return Ok(Some(Refresh::Behind {
            why: format!("an operation of {} is open here", pending.writer),
            paths: vec![],
        }));
    }
    let custody = at.custody()?;
    let state = at
        .driver
        .inspect_sync(&at.repo, lend(&custody)?, head.role, &pending.id)
        .map_err(|e| git_failed("sync-state", e))?;
    match state.state.as_str() {
        open @ ("in-progress" | "rejected-open") => {
            let refused = open == "rejected-open";
            let conflicts = state.resolver_grant;
            let outside = conflicts.iter().any(|p| !allowed(head.writes, p));
            if !pending.recorded || outside {
                abort(at, head, &custody, &pending)?;
                return Ok(None);
            }
            if !conflicts.is_empty() {
                return Ok(Some(Refresh::Conflicted(conflicts)));
            }
            // A clean merge whose commit never ran, or was refused.
            conclude_merge(at, head, &custody, &pending, refused).map(|m| m.map(Refresh::Merged))
        }
        _ => Ok(None),
    }
}

fn merge(at: &Checkout, head: &Head<'_>, when: When) -> Result<Refresh, Failed> {
    let behind = |why: &str, paths: Vec<String>| {
        Ok(Refresh::Behind {
            why: why.to_owned(),
            paths,
        })
    };
    let (branch, target) = match trunk_tip(at, head.role) {
        Ok(found) => found,
        Err(why) => return behind(&why, vec![]),
    };
    let own = at.head()?;
    if at
        .driver
        .ancestry(&at.repo, &target, &own)
        .map_err(|e| git_failed("ancestry", e))?
    {
        return Ok(Refresh::Current);
    }
    let compared = at
        .driver
        .compare_commits(&at.repo, &own, &target)
        .map_err(|e| git_failed("merge-base", e))?;
    let base = Oid::parse(
        compared["mergeBase"].as_str().unwrap_or_default(),
        at.repo.object_format(),
    )
    .map_err(|e| failed("refresh-git-refused", format!("merge-base: {e}")))?;
    let incoming = at.changed(&base, &target)?;
    if when == When::Overlap && incoming.is_disjoint(&at.changed(&base, &own)?) {
        return behind(
            "the trunk changed no path of this branch; a start or a land brings it",
            vec![],
        );
    }
    let dirty: Vec<String> = at
        .status()?
        .into_iter()
        .map(|change| change.path)
        .filter(|path| incoming.contains(path))
        .collect();
    if !dirty.is_empty() {
        return behind("uncommitted files the trunk also changed", dirty);
    }
    let predicted = at
        .driver
        .merge_tree(&at.repo, &own, &target)
        .map_err(|e| git_failed("merge-tree", e))?;
    let outside: Vec<String> = predicted
        .conflicted_paths
        .iter()
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .filter(|p| !p.starts_with(".fgos/") && !allowed(head.writes, p))
        .collect();
    if !outside.is_empty() {
        return behind("conflicts outside what this head may write", outside);
    }
    let custody = at.custody()?;
    let result = at
        .driver
        .start_sync(
            &at.repo,
            lend(&custody)?,
            &target,
            &format!("chore: merge {branch} into this branch"),
            head.role,
            &operation_id("sync"),
        )
        .map_err(|e| git_failed("merge", e))?;
    Ok(match result.state.as_str() {
        "done" => Refresh::Merged(merged_of(result.commit)?),
        "up-to-date" => Refresh::Current,
        "conflicted-open" => Refresh::Conflicted(result.resolver_grant),
        other => Refresh::Behind {
            why: format!("the merge answered {other}"),
            paths: vec![],
        },
    })
}

fn merged_of(commit: Option<fgos_git::CommitResult>) -> Result<Merged, Failed> {
    let commit = commit.ok_or_else(|| failed("refresh-git-refused", "no merge commit"))?;
    let oid = commit
        .oid
        .ok_or_else(|| failed("refresh-git-refused", "no merge commit"))?;
    Ok(Merged {
        commit: oid.as_str().to_owned(),
        paths: commit.files,
    })
}

/// Commits the recorded open merge, as a new attempt when a commit of it was `refused`; `Ok(None)` when it could not be
/// and was aborted. A failure that comes after the commit answers with the commit.
fn conclude_merge(
    at: &Checkout,
    head: &Head<'_>,
    custody: &Handle,
    pending: &Pending,
    refused: bool,
) -> Result<Option<Merged>, Failed> {
    let own = at.head()?;
    let target = at
        .driver
        .resolve_commit_ref(&at.repo, "MERGE_HEAD")
        .map_err(|e| git_failed("merge-head", e))?;
    let held = lend(custody)?;
    let attempt = match refused {
        true => at.driver.retry_sync_commit(
            &at.repo,
            held,
            head.role,
            &pending.id,
            &operation_id("sync"),
        ),
        false => at
            .driver
            .continue_sync(&at.repo, held, head.role, &pending.id),
    };
    if let (Err(_), Some(target)) = (&attempt, &target) {
        if let Some(merged) = committed_since(at, &own, target)? {
            return Ok(Some(merged));
        }
    }
    match attempt {
        Ok(result) if result.state == "done" => merged_of(result.commit).map(Some),
        Ok(_) => Ok(None),
        Err(e) if e.cause == "conflict-markers" => {
            let paths: Vec<&str> = e
                .detail
                .as_deref()
                .and_then(|d| d["paths"].as_array())
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            Err(failed("save-conflict-open", paths.join(", ")))
        }
        Err(e)
            if e.cause == "sync-state-recovery-required"
                || e.cause == "sync-commit-effect-unknown" =>
        {
            abort(at, head, custody, pending)?;
            Ok(None)
        }
        Err(e) => Err(git_failed("merge-commit", e)),
    }
}

/// The merge of `target` that HEAD has moved to from `own`, when it has.
fn committed_since(at: &Checkout, own: &Oid, target: &Oid) -> Result<Option<Merged>, Failed> {
    let now = at.head()?;
    let merged = now != *own
        && at
            .driver
            .ancestry(&at.repo, target, &now)
            .map_err(|e| git_failed("ancestry", e))?;
    if !merged {
        return Ok(None);
    }
    Ok(Some(Merged {
        paths: at.changed(own, &now)?.into_iter().collect(),
        commit: now.as_str().to_owned(),
    }))
}

/// Before a save commits `named`: ends the merge this role left open in `dir`. `Ok(None)` when there was none to
/// commit. `save-conflict-open` names the files while a marker is left, or a conflict Git wrote no marker for (one
/// side deleted the file, or it is binary) is not among `named`; nothing is committed then.
pub fn conclude(dir: &Path, head: &Head<'_>, named: &[String]) -> Result<Option<Merged>, Failed> {
    let at = Checkout::open(dir, head.commit_for)?;
    restore_kept(&at)?;
    let Some(pending) = at.pending().filter(|p| p.writer == head.role) else {
        return Ok(None);
    };
    let custody = at.custody()?;
    let state = at
        .driver
        .inspect_sync(&at.repo, lend(&custody)?, head.role, &pending.id)
        .map_err(|e| git_failed("sync-state", e))?;
    match state.state.as_str() {
        open @ ("in-progress" | "rejected-open") => {
            let refused = open == "rejected-open";
            let conflicts = state.resolver_grant;
            if !pending.recorded || conflicts.iter().any(|p| !allowed(head.writes, p)) {
                abort(&at, head, &custody, &pending)?;
                return Ok(None);
            }
            let own = at.head()?;
            let theirs = Oid::parse(&state.target, at.repo.object_format())
                .map_err(|e| failed("refresh-git-refused", e.to_string()))?;
            let mut unnamed = Vec::new();
            for path in conflicts.iter().filter(|p| !named.contains(p)) {
                let ours = at.blob(&own, path)?;
                let other = at.blob(&theirs, path)?;
                let binary = |b: &Option<Vec<u8>>| b.as_ref().is_some_and(|b| b.contains(&0));
                if ours.is_none() || other.is_none() || binary(&ours) || binary(&other) {
                    unnamed.push(path.clone());
                }
            }
            if !unnamed.is_empty() {
                return Err(failed("save-conflict-open", unnamed.join(", ")));
            }
            conclude_merge(&at, head, &custody, &pending, refused)
        }
        _ => Ok(None),
    }
}

/// Whether `path` is in the head's writes: an entry itself or beneath it; `<dir>/*` names one level of `<dir>`.
fn allowed(writes: &[String], path: &str) -> bool {
    writes.iter().any(|entry| {
        if let Some(dir) = entry.strip_suffix("/*") {
            return path
                .strip_prefix(dir)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_some_and(|name| !name.contains('/'));
        }
        let entry = entry.trim_end_matches('/');
        path.strip_prefix(entry)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// `path` under `root` as a place the host may read or replace: no `..`, and no symlink on the way or at it, since the
/// head writes the worktree and the host runs outside its sandbox.
fn plain_file(root: &Path, path: &str) -> Option<PathBuf> {
    let mut at = root.to_path_buf();
    for part in Path::new(path).components() {
        let Component::Normal(part) = part else {
            return None;
        };
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return None;
        }
    }
    (!at.is_dir()).then_some(at)
}

fn write_durably(file: &Path, bytes: &[u8]) -> Result<(), Failed> {
    let unwritable =
        |why: String| failed("refresh-keep-failed", format!("{}: {why}", file.display()));
    let (Some(dir), Some(name)) = (file.parent(), file.file_name().and_then(|n| n.to_str())) else {
        return Err(unwritable("no parent".into()));
    };
    std::fs::create_dir_all(dir).map_err(|e| unwritable(e.to_string()))?;
    fgos_durable_file::replace_durably(dir, name, bytes)
        .map(drop)
        .map_err(|e| unwritable(format!("{e:?}")))
}

/// What the head has at `path`, and where: the file's bytes, or `None` when there is no file. A path that cannot be
/// read as either is an error that names it.
fn held(root: &Path, path: &str) -> Result<(PathBuf, Option<Vec<u8>>), Failed> {
    let unreadable = |why: String| failed("refresh-keep-failed", format!("{path}: {why}"));
    let file = plain_file(root, path)
        .ok_or_else(|| unreadable("a link or a directory is in the way".into()))?;
    let bytes = match std::fs::symlink_metadata(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(unreadable(e.to_string())),
        Ok(m) if !m.is_file() => return Err(unreadable("not a regular file".into())),
        Ok(_) => Some(std::fs::read(&file).map_err(|e| unreadable(e.to_string()))?),
    };
    Ok((file, bytes))
}

/// Ends a merge that cannot be committed. The abort restores merged paths from HEAD, so whatever the worktree holds
/// inside the head's writes that neither HEAD nor the merge does, a deletion included and staged or not, is kept first
/// and put back after. When one cannot be kept, nothing is aborted.
fn abort(
    at: &Checkout,
    head: &Head<'_>,
    custody: &Handle,
    pending: &Pending,
) -> Result<(), Failed> {
    let store = at.repo.git_dir().join(KEPT);
    let own = at.head()?;
    let target = at
        .driver
        .resolve_commit_ref(&at.repo, "MERGE_HEAD")
        .map_err(|e| git_failed("merge-head", e))?;
    let merged = match &target {
        Some(target) => Some(
            at.driver
                .merge_tree(&at.repo, &own, target)
                .map_err(|e| git_failed("merge-tree", e))?
                .tree,
        ),
        None => None,
    };
    let changes = at.status()?;
    // The abort leaves alone an untracked file on a path neither the index nor the merged commit knows.
    let mut candidates: BTreeSet<&str> = changes
        .iter()
        .filter(|c| !c.untracked)
        .map(|c| c.path.as_str())
        .collect();
    if let Some(target) = &target {
        for change in changes.iter().filter(|c| c.untracked) {
            if at.blob(target, &change.path)?.is_some() {
                candidates.insert(&change.path);
            }
        }
    }
    let (mut kept, mut removed) = (Vec::new(), Vec::new());
    for path in candidates.into_iter().filter(|p| allowed(head.writes, p)) {
        let (_, now) = held(&at.dir, path)?;
        if now == at.blob(&own, path)? {
            continue;
        }
        if let Some(tree) = &merged {
            if merge_wrote(at, tree, path, now.as_deref())? {
                continue;
            }
        }
        match now {
            Some(bytes) => {
                write_durably(&store.join(kept.len().to_string()), &bytes)?;
                kept.push(path);
            }
            None => removed.push(path),
        }
    }
    if !kept.is_empty() || !removed.is_empty() {
        let manifest = json!({"head": own.as_str(), "paths": kept, "removed": removed}).to_string();
        write_durably(&store.join(MANIFEST), manifest.as_bytes())?;
    }
    let aborted = at
        .driver
        .abort_sync_discarding(&at.repo, lend(custody)?, head.role, &pending.id);
    // A refused abort may have restored some paths: the copies go back either way, so none outlives this call.
    restore_kept(at)?;
    aborted.map(drop).map_err(|e| git_failed("merge-abort", e))
}

/// Whether `now` is what the merged `tree` leaves at `path`, conflict markers included: then nobody edited it and
/// there is nothing of the head's to keep. Marker labels differ between Git's commands and are ignored.
fn merge_wrote(at: &Checkout, tree: &Oid, path: &str, now: Option<&[u8]>) -> Result<bool, Failed> {
    let unlabelled = |bytes: &[u8]| -> Vec<u8> {
        bytes
            .split_inclusive(|b| *b == b'\n')
            .flat_map(|line| {
                let marker = [b"<<<<<<< ", b">>>>>>> ", b"||||||| "]
                    .iter()
                    .any(|m| line.starts_with(*m));
                if marker {
                    &line[..7]
                } else {
                    line
                }
            })
            .copied()
            .collect()
    };
    let wrote = at.blob(tree, path)?;
    Ok(wrote.map(|w| unlabelled(&w)) == now.map(unlabelled))
}

/// Puts back what an abort kept. A path is changed only while it holds what the abort leaves there (HEAD's content,
/// or no file), so an edit or a deletion made since wins. The copies stay when one cannot be put back.
fn restore_kept(at: &Checkout) -> Result<(), Failed> {
    let store = at.repo.git_dir().join(KEPT);
    let Ok(manifest) = std::fs::read(store.join(MANIFEST)) else {
        return Ok(());
    };
    let manifest: Value = serde_json::from_slice(&manifest)
        .map_err(|e| failed("refresh-keep-failed", format!("{}: {e}", store.display())))?;
    let own = Oid::parse(
        manifest["head"].as_str().unwrap_or_default(),
        at.repo.object_format(),
    )
    .map_err(|e| failed("refresh-keep-failed", e.to_string()))?;
    let paths = manifest["paths"].as_array().cloned().unwrap_or_default();
    for (index, path) in paths.iter().filter_map(Value::as_str).enumerate() {
        let (file, now) = held(&at.dir, path)?;
        if now != at.blob(&own, path)? {
            continue;
        }
        let kept = std::fs::read(store.join(index.to_string()))
            .map_err(|e| failed("refresh-keep-failed", format!("{path}: {e}")))?;
        write_durably(&file, &kept)?;
    }
    let removed = manifest["removed"].as_array().cloned().unwrap_or_default();
    for path in removed.iter().filter_map(Value::as_str) {
        let (file, now) = held(&at.dir, path)?;
        if now.is_some() && now == at.blob(&own, path)? {
            std::fs::remove_file(&file)
                .map_err(|e| failed("refresh-keep-failed", format!("{path}: {e}")))?;
        }
    }
    std::fs::remove_dir_all(&store)
        .map_err(|e| failed("refresh-keep-failed", format!("{}: {e}", store.display())))
}

#[cfg(test)]
mod tests {
    use super::allowed;

    #[test]
    fn a_granted_directory_covers_every_depth_and_a_star_one_level() {
        let writes = vec!["plans/discussions".to_owned(), "plans/backlog/*".to_owned()];
        assert!(allowed(&writes, "plans/discussions/d/DISCUSSION.md"));
        assert!(allowed(&writes, "plans/backlog/p-1.md"));
        assert!(!allowed(&writes, "plans/backlog/sub/p-1.md"));
        assert!(!allowed(&writes, "plans/discussions-old/x.md"));
    }
}

//! Stand up the checkout of one Work item (`fgw/<id>`), a claim's or a dispatch attempt's, or a disposable one at
//! a commit to verify a tree in. Each is provisioned like `create`, under the worktree-admin hold only while the
//! Git port registers it.

use crate::admin::{with_admin, DEFAULT_ADMIN_WAIT_MS};
use crate::claim::{
    reattachable_checkout, refresh_unstarted_branch, resync_claim_worktree, Refresh,
};
use crate::context::Context;
use crate::orphan::relocate_orphaned_checkout;
use crate::record::realpath_or_self;
use crate::work_remove::{remove_worktree, WorkRemove};
use crate::{git, provision, Error, ErrorKind, Result};
use fgos_git::{GitDriver, RefName, RepoHandle, WorktreeCreate, WorktreeHandle};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct WorkCreate {
    pub ctx: Context,
    /// The Work item id; its branch is `fgw/<id>`.
    pub id: String,
    /// Where the checkout directory is allocated (`<tmp>/fgos-worktrees` when `None`).
    pub worktree_dir: Option<PathBuf>,
    /// Fork a new branch from this ref (ignored when the branch exists).
    pub base_ref: Option<String>,
    /// Fork a new branch from this commit instead of reading HEAD again (ignored with `base_ref`).
    pub start_sha: Option<String>,
    /// How long to wait for the worktree-admin lock ([`DEFAULT_ADMIN_WAIT_MS`] when `None`).
    pub wait_ms: Option<u64>,
}

#[derive(Debug)]
pub struct WorkCreated {
    pub path: PathBuf,
    pub branch: String,
    pub reused: bool,
    /// Only a claim that found the branch without a live checkout and was given a base ref.
    pub refresh: Option<Refresh>,
}

pub fn branch_name_for(id: &str) -> String {
    format!("fgw/{id}")
}

fn default_base_dir() -> PathBuf {
    std::env::temp_dir().join("fgos-worktrees")
}

/// A new empty directory `<base>/<prefix><random>`, the way `mkdtemp` makes one.
fn make_temp_dir(base: &Path, prefix: &str) -> Result<PathBuf> {
    fs::create_dir_all(base).map_err(|e| Error::io(format!("creating {}", base.display()), &e))?;
    for _ in 0..64 {
        let digest = Sha256::digest(git::operation_id("tmp").as_bytes());
        let suffix: String = digest.iter().take(3).map(|b| format!("{b:02x}")).collect();
        let candidate = base.join(format!("{prefix}{suffix}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(Error::io(format!("creating {}", candidate.display()), &e)),
        }
    }
    Err(Error::new(
        ErrorKind::Io,
        format!("no free directory name under {}", base.display()),
    ))
}

/// Where a new checkout's base is read from: the repository of `cwd`, and the literal `base` (its `HEAD` when
/// `None`).
pub(crate) struct BaseFrom<'a> {
    pub cwd: &'a Path,
    pub base: Option<&'a str>,
}

/// Register the checkout at `path` (an empty placeholder the caller allocated) under the admin hold. The one
/// registration path: `create` and every Work creator go through it.
pub(crate) fn register(
    ctx: &Context,
    wait_ms: u64,
    path: &Path,
    branch: Option<&str>,
    from: BaseFrom<'_>,
) -> Result<WorktreeHandle> {
    let driver = ctx.driver()?;
    let main = ctx.main(&driver)?;
    let source = git::open(&driver, from.cwd, &ctx.repo_root)?;
    let base = driver
        .resolve_worktree_base(&source, from.base)
        .map_err(Error::git)?;
    let branch = branch
        .map(|name| {
            RefName::parse(&format!("refs/heads/{name}"))
                .map_err(|e| Error::invalid(format!("invalid branch: {e:?}")))
        })
        .transpose()?;
    refuse_build_directory_place(&ctx.repo_root, path)?;
    with_admin(&main, wait_ms, |held| {
        // The native creation needs an absent destination: the caller's empty placeholder goes first.
        if fs::read_dir(path).is_ok_and(|mut d| d.next().is_none()) {
            let _ = fs::remove_dir(path);
        }
        // Read before the call: whatever already stands at `path` is not this call's.
        let absent =
            fs::symlink_metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        driver
            .create_worktree(
                &main,
                held,
                &WorktreeCreate {
                    path: path.to_path_buf(),
                    branch,
                    base,
                    session_id: None,
                },
                &ctx.writer,
                &git::operation_id("worktree"),
            )
            .map_err(|error| {
                let error = Error::git(error);
                // The failure names the path only when this call made the checkout there: absent before, and
                // now on disk and registered (a stale registration has no directory). A listing that cannot be
                // read proves nothing.
                if absent && path.is_dir() && registered(&driver, &main, path) {
                    error.at(path)
                } else {
                    error
                }
            })
    })
}

/// No checkout goes where the worktrees' build directories are: a confined writer is bound to one of them by name,
/// and cleanup removes them.
fn refuse_build_directory_place(main: &Path, path: &Path) -> Result<()> {
    let Some(builds) = fgos_git::root_dir("worktrees", Path::new(&realpath_or_self(main)))
        .map(|worktrees| worktrees.join(fgos_convention::build_directory("lane").fixed_path()))
    else {
        return Ok(());
    };
    // The destination may not exist yet: its nearest existing ancestor decides where it really is.
    let real = path
        .ancestors()
        .find_map(|at| {
            let rest = path.strip_prefix(at).ok()?;
            fs::canonicalize(at).ok().map(|real| real.join(rest))
        })
        .unwrap_or_else(|| path.to_path_buf());
    if real.starts_with(&builds) {
        return Err(Error::invalid(format!(
            "worktree-path-reserved: {} is inside {}, which holds build directories",
            path.display(),
            builds.display()
        )));
    }
    Ok(())
}

/// Whether `path` is a checkout Git has registered.
fn registered(driver: &GitDriver, main: &RepoHandle, path: &Path) -> bool {
    let wanted = realpath_or_self(path);
    git::worktrees(driver, main).is_ok_and(|rows| {
        rows.iter().any(|row| {
            realpath_or_self(Path::new(String::from_utf8_lossy(&row.path).as_ref())) == wanted
        })
    })
}

/// Node's `git worktree add failed` refusal for the checkout of `branch` at `path`.
fn add_failed(path: &Path, branch: &str, error: &Error) -> Error {
    Error::worktree(format!(
        "git worktree add failed for branch \"{branch}\": {}",
        error.message
    ))
    .detail("branch", branch)
    .detail("worktreePath", path.display().to_string())
}

/// Create (or reuse, when the branch exists) the checkout of work item `id`. An existing clean checkout of the
/// branch is moved to the new directory, never destroyed; a dirty one refuses. Returns the real path.
pub fn create_worktree(request: &WorkCreate) -> Result<WorkCreated> {
    let ctx = &request.ctx;
    let branch = branch_name_for(&request.id);
    let base_dir = request
        .worktree_dir
        .clone()
        .unwrap_or_else(default_base_dir);
    let path = make_temp_dir(&base_dir, &format!("{}-", request.id))?;
    let wait_ms = request.wait_ms.unwrap_or(DEFAULT_ADMIN_WAIT_MS);
    // The directory just made is ours: any failure from here to registration removes it.
    let fail = |error: Error| {
        let _ = fs::remove_dir(&path);
        if error.kind == ErrorKind::LockHeld {
            return error;
        }
        add_failed(&path, &branch, &error)
    };
    let driver = ctx.driver().map_err(fail)?;
    let main = ctx.main(&driver).map_err(fail)?;
    let reused = git::branch_exists(&driver, &main, &branch);
    let mut relocated = false;
    if reused {
        match relocate_orphaned_checkout(ctx, &branch, &path) {
            Ok(moved) => relocated = moved,
            Err(error) => {
                let _ = fs::remove_dir(&path);
                return Err(error);
            }
        }
    }
    if !relocated {
        let base = if reused {
            // The existing branch is checked out exactly as it stands.
            Some(
                git::resolve_commit(&driver, &main, &format!("refs/heads/{branch}"))
                    .map_err(fail)?
                    .as_str()
                    .to_owned(),
            )
        } else {
            request
                .base_ref
                .clone()
                .or_else(|| request.start_sha.clone())
        };
        register(
            ctx,
            wait_ms,
            &path,
            Some(&branch),
            BaseFrom {
                cwd: &ctx.repo_root,
                base: base.as_deref(),
            },
        )
        .map(|_| ())
        .map_err(fail)?;
    }
    if let Err(error) = provision::provision(&path, &ctx.repo_root, &ctx.state_root, false) {
        // Registered by now: only a forced removal leaves no dangling administrative entry.
        let _ = remove_worktree(&WorkRemove {
            ctx: ctx.clone(),
            path: path.clone(),
            delivered_to: None,
            retain_to: None,
        });
        return Err(if error.worktree_path.is_some() {
            error
        } else {
            error.at(&path)
        });
    }
    Ok(WorkCreated {
        path: PathBuf::from(realpath_or_self(&path)),
        branch,
        reused,
        refresh: None,
    })
}

/// The creator of a runner dispatch attempt; pair it with `remove_dispatch_worktree`.
pub fn create_dispatch_worktree(request: &WorkCreate) -> Result<WorkCreated> {
    create_worktree(request)
}

/// The checkout of a claim, which outlives the call. A standing checkout under `worktree_dir` is reattached to and
/// resynced to the branch's tip when that loses nothing; a branch minted earlier and never started is first moved
/// onto `base_ref` (`refresh` says what happened).
pub fn create_claim_worktree(request: &WorkCreate) -> Result<WorkCreated> {
    let ctx = &request.ctx;
    let branch = branch_name_for(&request.id);
    let driver = ctx.driver()?;
    let main = ctx.main(&driver)?;
    if !git::branch_exists(&driver, &main, &branch) {
        return create_worktree(request);
    }
    let base_dir = request
        .worktree_dir
        .clone()
        .unwrap_or_else(default_base_dir);
    if let Some(existing) = reattachable_checkout(ctx, &branch, &base_dir) {
        resync_claim_worktree(ctx, &existing, &branch)?;
        return Ok(WorkCreated {
            path: existing,
            branch,
            reused: true,
            refresh: None,
        });
    }
    let refresh = request
        .base_ref
        .as_deref()
        .map(|base| refresh_unstarted_branch(ctx, &branch, base, None))
        .transpose()?;
    let mut created = create_worktree(request)?;
    created.refresh = refresh;
    Ok(created)
}

/// A disposable checkout detached at `commit`, provisioned like a Land candidate with its record marked disposable,
/// for verifying a tree no checkout holds. The caller removes it with `remove_worktree`. Its path is not resolved.
pub fn create_verify_checkout(ctx: &Context, commit: &str) -> Result<PathBuf> {
    let path = make_temp_dir(&default_base_dir(), "verify-")?;
    if let Err(error) = register(
        ctx,
        DEFAULT_ADMIN_WAIT_MS,
        &path,
        None,
        BaseFrom {
            cwd: &ctx.repo_root,
            base: Some(commit),
        },
    ) {
        let _ = fs::remove_dir(&path);
        if error.kind == ErrorKind::LockHeld {
            return Err(error);
        }
        return Err(Error::worktree(format!(
            "git worktree add --detach failed at {commit}: {}",
            error.message
        ))
        .detail("worktreePath", path.display().to_string()));
    }
    if let Err(error) = provision::provision(&path, &ctx.repo_root, &ctx.state_root, true) {
        let _ = remove_worktree(&WorkRemove {
            ctx: ctx.clone(),
            path: path.clone(),
            delivered_to: None,
            retain_to: None,
        });
        return Err(if error.worktree_path.is_some() {
            error
        } else {
            error.at(&path)
        });
    }
    Ok(path)
}

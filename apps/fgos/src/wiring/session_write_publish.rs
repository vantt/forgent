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
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fgos_config::detect::PathDetectors;
use fgos_git::{
    CommitRequest, GitDriver, HeadFact, Ignored, Inspect, RemoteGrant, RepoHandle, ResolveRepo,
    ResultCode, Submodules, Untracked,
};
use fgos_run_supervisor::route::{CatchUpRefusal, PublishRefusal, WritePublisher};
use fgos_supervision::land::{
    catch_up, land, BacklogPort, Gate, LandCommand, LandConfig, LandPorts, Regenerate, ShellRunner,
};
use serde_json::Value;

/// The remote a land publishes to; the same one the sequence counters use.
const REMOTE: &str = "origin";
/// How long the land waits for the target's merge slot and the main checkout.
const WAIT_MS: u64 = 30_000;
/// How long one catch-up attempt waits for the merge slot while retrying.
const BUSY_ATTEMPT_WAIT_MS: u64 = 5_000;
/// How long the retries run in all. The last attempt may start at the end of it and itself wait a few seconds per lock
/// (worktree-admin, merge slot, main checkout), so a write answers within about 60 s: far inside the client's 180 s
/// write reply timeout. `session write` has no route child, so the 60 s verb timeout does not bound it.
const BUSY_BUDGET: Duration = Duration::from_millis(45_000);
/// Pause before the next attempt: doubles from the first up to the cap.
const BUSY_BACKOFF_FIRST: Duration = Duration::from_millis(500);
const BUSY_BACKOFF_CAP: Duration = Duration::from_millis(4_000);
/// Status entries per page (the Git door's own bound) and pages read at most: a checkout with more changed paths than
/// this is not a checkout to write into.
const STATUS_PAGE: usize = 4096;
const MAX_STATUS_PAGES: usize = 25;

/// The publisher the composition root hands the supervisor route.
pub fn publisher() -> WritePublisher {
    WritePublisher {
        catch_up: std::sync::Arc::new(catch_up_main),
        path_clean: std::sync::Arc::new(path_clean),
        path_oid: std::sync::Arc::new(path_oid),
        publish: std::sync::Arc::new(publish),
        save: std::sync::Arc::new(save),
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

fn grant(checkout: &Checkout) -> Result<RemoteGrant, PublishRefusal> {
    Ok(RemoteGrant {
        name: REMOTE.to_owned(),
        pinned_url: Inspect::remote_url(&checkout.driver, &checkout.repo, REMOTE)
            .map_err(|e| refusal("write-remote-unreadable", e.cause))?,
    })
}

/// Runs `attempt` until it does not refuse Busy (Git's retryable class, carried as [`CatchUpRefusal::Busy`]), pausing
/// with doubling backoff between tries, for at most `budget`. A Busy that outlasts the budget comes back as that last
/// Busy; any other result is returned as it is. `sleep` and `now` are parameters so the schedule is provable without
/// waiting.
pub fn retry_busy(
    budget: Duration,
    mut attempt: impl FnMut() -> Result<(), CatchUpRefusal>,
    sleep: impl Fn(Duration),
    now: impl Fn() -> Instant,
) -> Result<(), CatchUpRefusal> {
    let start = now();
    let mut pause = BUSY_BACKOFF_FIRST;
    loop {
        match attempt() {
            Err(busy @ CatchUpRefusal::Busy { .. }) => {
                if now().duration_since(start) + pause > budget {
                    return Err(busy);
                }
            }
            other => return other,
        }
        sleep(pause);
        pause = (pause * 2).min(BUSY_BACKOFF_CAP);
    }
}

/// Fast-forwards the main checkout of `root` to its remote tip as `writer`, under the target's merge slot. A Busy
/// refusal (a live writer's operation pending, a lock held) is retried within [`BUSY_BUDGET`].
fn catch_up_main(root: &Path, writer: &str) -> Result<(), CatchUpRefusal> {
    catch_up_main_within(root, writer, BUSY_BUDGET)
}

/// [`catch_up_main`] with its own retry budget, for a caller that must bound the wait.
pub fn catch_up_main_within(
    root: &Path,
    writer: &str,
    budget: Duration,
) -> Result<(), CatchUpRefusal> {
    retry_busy(
        budget,
        || catch_up_once(root, writer),
        std::thread::sleep,
        Instant::now,
    )
}

fn catch_up_once(root: &Path, writer: &str) -> Result<(), CatchUpRefusal> {
    let checkout = open(root).map_err(CatchUpRefusal::Refused)?;
    let target = checked_out_branch(&checkout).map_err(CatchUpRefusal::Refused)?;
    let grant = grant(&checkout).map_err(CatchUpRefusal::Refused)?;
    let ports = LandPorts {
        git: &checkout.driver,
        repo: &checkout.repo,
        remote: &grant,
        writer,
        operation_id: &operation_id,
        runner: &ShellRunner,
        log_dir: &checkout.main.join(".fgos").join("runtime").join("land"),
        wait_ms: BUSY_ATTEMPT_WAIT_MS,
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
    let item = portfolio::parse_backlog_item(Path::new(path), &text)
        .map_err(|e| invalid(e.to_string()))?;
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
    let ports = LandPorts {
        git: &checkout.driver,
        repo: &checkout.repo,
        remote: &grant,
        writer,
        operation_id: &operation_id,
        runner: &ShellRunner,
        log_dir: &checkout.main.join(".fgos").join("runtime").join("land"),
        wait_ms: WAIT_MS,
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
    land(&command, &config, &ports)
        .map(|landed| landed.main_sha)
        .map_err(|why| {
            let detail = why.detail_with_note();
            // A row the index refuses is the request's own invalid file; any other index failure is a write failure.
            let code = match why.code.as_str() {
                "land-backlog-index-failed"
                    if why.detail.starts_with(portfolio::INDEX_ITEM_INVALID) =>
                {
                    "write-item-invalid"
                }
                "land-backlog-index-failed" => "write-index-failed",
                other => other,
            };
            refusal(code, detail)
        })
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
}

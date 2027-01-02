//! `fgos main-checkout-reset --sha <sha> [--confirm] [--dir <mainRoot>]`: the safe path for a destructive
//! `git reset --hard` on the main checkout (`git.main-checkout-reset`), thin wiring over the Git port's SafeRestore.
//!
//! The reset runs while this process holds the main checkout mutex, taken once and never waited for: another holder
//! (a land, a scoped commit) refuses the call at once with the `lock-timeout` category, naming the holder pids, and
//! nothing is read or restored. Without `--confirm` a dirty tree (the whole repository's status, `.fgos` aside) or
//! commits the reset would discard are refused, with the whole status and the discarded commits listed so the caller
//! sees another session's work before it confirms. Without `--dir` a linked worktree's cwd is refused, so the reset is
//! never aimed at a tree the caller did not name; a `--dir` that is not the main checkout is refused by the root door.

use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_git::{
    wal, GitDriver, Ignored, InspectCursor, ObjectType, Oid, ReadObject, RepoHandle, ResolveRepo,
    RestoreRequest, Submodules, Untracked,
};
use fgos_holder_lock::{Acquire, BorrowedHandle, HoldersList, LockScope, ScopeError, Wait};
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const OPERATION_ID: &str = "git.main-checkout-reset";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("git"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("git.main-checkout-reset.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("git.main-checkout-reset.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// The verb's name, which leads every refusal it prints.
const VERB: &str = "main-checkout-reset";
/// How many discarded commits a refusal lists by subject; the rest are counted.
const LISTED_COMMITS: usize = 50;
/// The most bytes the commit listing reads; past it the short ids alone name the commits.
const LISTED_COMMIT_BYTES: usize = 8 * 1024 * 1024;
const STATUS_PAGE: usize = 4096;

/// One call as the shared parser read it. `cwd` is the caller's own directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetCall {
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub sha: String,
    pub confirmed: bool,
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// Reads a call (`args[0]` is the verb). `--sha` must carry a value; `--confirm` is given when written with any
/// value but the empty one, as the Node verb read it.
pub fn project_reset_request(args: &[OsString]) -> Result<ResetCall, CategorisedRefusal> {
    let call = crate::routing::Call::new(args);
    let sha = match call.parsed().flag("sha") {
        Some(FlagValue::One(FlagScalar::Str(text))) if !text.is_empty() => text.clone(),
        _ => {
            return Err(validation(
                "main-checkout-reset requires --sha <sha>: fgos main-checkout-reset --sha <sha> [--confirm]",
            ))
        }
    };
    let confirmed = match call.parsed().flag("confirm") {
        None => false,
        Some(FlagValue::One(FlagScalar::Str(text))) => !text.is_empty(),
        Some(_) => true,
    };
    let cwd = std::env::current_dir()
        .map_err(|error| validation(format!("the current directory cannot be read: {error}")))?;
    Ok(ResetCall {
        cwd,
        dir: call.named_dir(),
        sha,
        confirmed,
    })
}

/// The refusal of an unconfirmed reset, or `None` when it may run: a dirty tree, commits ahead of the target, or
/// both, each worded for what the caller must review before `--confirm`.
pub fn unconfirmed_refusal(dirty: bool, confirmed: bool, lost: u64, sha: &str) -> Option<String> {
    if confirmed {
        return None;
    }
    let sha = if sha.is_empty() { "<sha>" } else { sha };
    let tail = "once you are sure none of it belongs to another in-flight session.";
    match (dirty, lost > 0) {
        (true, true) => Some(format!(
            "Main checkout has uncommitted changes and reset to {sha} would discard {lost} committed commit(s) ahead of target SHA — refusing to reset --hard without --confirm. Review status output and lost commits, then re-run with --confirm {tail}"
        )),
        (true, false) => Some(format!(
            "Main checkout has uncommitted changes (full git status, not just the files you meant to touch) — refusing to reset --hard without --confirm. Review the status output, then re-run with --confirm {tail}"
        )),
        (false, true) => Some(format!(
            "Main checkout reset to {sha} would discard {lost} committed commit(s) ahead of target SHA — refusing to reset --hard without --confirm. Review the lost commits, then re-run with --confirm {tail}"
        )),
        (false, false) => None,
    }
}

/// Whether `cwd` is a main checkout (or no checkout at all), as Git's on-disk topology says.
fn is_main_checkout(cwd: &Path) -> Result<bool, CategorisedRefusal> {
    let canonical = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    match GitDriver::topology_at(cwd).map_err(|e| validation(format!("{VERB}: {}", e.cause)))? {
        None => Ok(true),
        Some(repo) => Ok(repo
            .work_tree()
            .is_some_and(|top| canonical(top) == canonical(repo.trusted_main_root()))),
    }
}

/// The main checkout mutex, taken once. Another holder is `lock-timeout`, naming its pids.
fn hold_main_checkout<'a>(main: &Path) -> Result<LockScope<'a>, CategorisedRefusal> {
    let mut scope = LockScope::seeded(Vec::new())
        .map_err(|e| CategorisedRefusal::new("precondition", format!("{VERB}: {e}")))?;
    let params = BTreeMap::from([(
        "fgosDir".to_owned(),
        main.join(".fgos").to_string_lossy().into_owned(),
    )]);
    match scope.acquire("main-checkout", &params, Wait::Try) {
        Ok(_) => Ok(scope),
        Err(ScopeError::Acquire {
            acquire, resource, ..
        }) if matches!(*acquire, Acquire::Held { .. } | Acquire::Timeout { .. }) => {
            let pids = match fgos_holder_lock::holders(&resource) {
                Ok(HoldersList::List(tuples)) => {
                    tuples.iter().map(|t| t.pid.to_string()).collect::<Vec<_>>()
                }
                _ => Vec::new(),
            };
            let named = if pids.is_empty() {
                String::new()
            } else {
                format!(" (pid {})", pids.join(", "))
            };
            Err(CategorisedRefusal::new(
                "lock-timeout",
                format!("{VERB}: main checkout (reset) is held by another process{named}"),
            ))
        }
        Err(e) => Err(CategorisedRefusal::new(
            "precondition",
            format!("{VERB}: {e}"),
        )),
    }
}

/// Every status entry of the whole repository, `XY path` as `git status --short` prints it.
fn status_lines(
    driver: &GitDriver,
    repo: &RepoHandle,
) -> Result<Vec<String>, fgos_git::OperationError> {
    let mut lines = Vec::new();
    let mut cursor: Option<InspectCursor> = None;
    loop {
        let page = driver.status(
            repo,
            Untracked::All,
            Submodules::Configured,
            Ignored::Excluded,
            cursor,
            STATUS_PAGE,
        )?;
        for entry in page.entries {
            let xy = if entry.untracked {
                "??".to_owned()
            } else if entry.ignored {
                "!!".to_owned()
            } else {
                [entry.index, entry.worktree]
                    .iter()
                    .map(|b| if *b == b'.' { ' ' } else { *b as char })
                    .collect()
            };
            lines.push(format!("{xy} {}", String::from_utf8_lossy(&entry.path)));
        }
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return Ok(lines),
        }
    }
}

/// Whether a status line names a path outside `.fgos`: the store's own files never make the tree dirty.
fn is_dirt(line: &str) -> bool {
    let path = line.get(3..).unwrap_or_default();
    !(path == ".fgos" || path.starts_with(".fgos/"))
}

/// One line per discarded commit (`<short> <author> (<email>): <subject>`), at most `LISTED_COMMITS`. The listing
/// is advisory: an unreadable commit is named by its short id alone.
fn describe_commits(driver: &GitDriver, repo: &RepoHandle, commits: &[String]) -> String {
    let shown: Vec<&String> = commits.iter().take(LISTED_COMMITS).collect();
    let oids: Vec<Oid> = shown
        .iter()
        .filter_map(|c| Oid::parse(c, repo.object_format()).ok())
        .collect();
    let objects = if oids.len() == shown.len() {
        driver
            .read_objects(repo, &oids, LISTED_COMMIT_BYTES)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut lines: Vec<String> = shown
        .iter()
        .enumerate()
        .map(|(i, oid)| {
            let short = &oid[..oid.len().min(7)];
            match objects.get(i) {
                Some(ReadObject::Present {
                    kind: ObjectType::Commit,
                    bytes,
                }) => format!(
                    "{short} {}",
                    commit_summary(&String::from_utf8_lossy(bytes))
                ),
                _ => format!("{short} (commit details unavailable)"),
            }
        })
        .collect();
    if commits.len() > shown.len() {
        lines.push(format!("... and {} more", commits.len() - shown.len()));
    }
    lines.join("\n")
}

/// `<author> (<email>): <subject>` of a raw commit object.
fn commit_summary(raw: &str) -> String {
    let (header, body) = raw.split_once("\n\n").unwrap_or((raw, ""));
    let author = header
        .lines()
        .find_map(|line| line.strip_prefix("author "))
        .and_then(|rest| {
            let (name, rest) = rest.split_once(" <")?;
            let (email, _) = rest.split_once('>')?;
            Some(format!("{name} ({email})"))
        })
        .unwrap_or_else(|| "(unknown author)".to_owned());
    format!("{author}: {}", body.lines().next().unwrap_or_default())
}

/// What the reset needs beyond the call: the machine state root the Git port journals under and the writer it
/// records.
pub struct ResetContext {
    pub state_root: PathBuf,
    pub writer: String,
    pub home: Option<PathBuf>,
}

impl ResetContext {
    fn current() -> Self {
        Self {
            state_root: fgos_holder_lock::state_root().0,
            writer: fgos_identity::resolve::resolve_current().id.to_string(),
            home: fgos_config::machine::home_dir(|key| std::env::var(key).ok()),
        }
    }
}

/// Runs one reset; the answer is the JSON `data` of the envelope.
pub fn run(call: &ResetCall, context: &ResetContext) -> Result<Value, CategorisedRefusal> {
    let main = resolve_invocation_root(&RootRequest {
        cwd: &call.cwd,
        dir: call.dir.as_deref(),
        policy: RootPolicy::MainCheckoutOnly,
        home: context.home.as_deref(),
    })
    .map_err(|refusal| validation(refusal.message))?
    .root;
    if call.dir.is_none() && !is_main_checkout(&call.cwd)? {
        return Err(validation(
            "main-checkout-reset: refusing to run without --dir <mainRoot> -- cwd is a linked worktree, and without --dir this verb would silently target it (git reset --hard) instead of the main checkout. Pass --dir <mainRoot> explicitly, e.g. `fgos main-checkout-reset --sha <sha> --dir \"$(git rev-parse --path-format=absolute --git-common-dir | xargs dirname)\"`.",
        ));
    }
    let git = |e: fgos_git::OperationError| validation(format!("{VERB}: {}", e.cause));
    let driver = GitDriver::new(&context.state_root).map_err(git)?;
    let repo = match driver.resolve_repo(&main, &main).map_err(git)? {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => {
            return Err(validation(format!(
                "{VERB}: \"{}\" is not a repository",
                main.display()
            )))
        }
    };
    let scope = hold_main_checkout(repo.trusted_main_root())?;
    let sha = &call.sha;
    let target = driver
        .resolve_commit_ref(&repo, sha)
        .map_err(git)?
        .ok_or_else(|| {
            validation(format!(
                "{VERB}: \"{sha}\" does not name a commit in \"{}\"",
                main.display()
            ))
        })?;
    let head = driver
        .resolve_commit_ref(&repo, "HEAD")
        .map_err(git)?
        .ok_or_else(|| {
            validation(format!(
                "{VERB}: \"{}\" has no commit to reset from",
                main.display()
            ))
        })?;
    let status = status_lines(&driver, &repo).map_err(git)?;
    let dirty = status.iter().any(|line| is_dirt(line));
    let lost = driver
        .count_commits(&repo, &head, Some(&target))
        .map_err(git)?;
    if let Some(reason) = unconfirmed_refusal(dirty, call.confirmed, lost, sha) {
        let mut details = format!("{VERB}: {reason}");
        if dirty {
            let shown = if status.is_empty() {
                "(empty)".to_owned()
            } else {
                status.join("\n")
            };
            details.push_str(&format!(
                "\n\nFull git status (main checkout, whole repo):\n{shown}"
            ));
        }
        if lost > 0 {
            let compared = driver.compare_commits(&repo, &target, &head).map_err(git)?;
            let commits: Vec<String> = compared["commits"]
                .as_array()
                .map(|all| {
                    all.iter()
                        .filter_map(|c| c.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            details.push_str(&format!(
                "\n\nCommits about to be discarded ({lost}):\n{}",
                describe_commits(&driver, &repo, &commits)
            ));
        }
        return Err(validation(details));
    }
    // Without --confirm only a clean forward move reaches here: a plain restore, nothing discarded.
    let request = RestoreRequest {
        expected_head: head.as_str().to_owned(),
        target: target.as_str().to_owned(),
        reason: format!("{VERB} --sha {sha}"),
        reapply_local_delta: false,
        allowed_replacements: Vec::new(),
        checkout_baseline: None,
        discard_local_delta: call.confirmed,
        require_clean_baseline: false,
        require_staged_only: false,
        confirmed_by: call.confirmed.then(|| {
            format!(
                "fgos main-checkout-reset --confirm (writer {})",
                context.writer
            )
        }),
    };
    let operation_id = wal::operation_id("reset");
    let handle = scope
        .handle("main-checkout")
        .ok_or_else(|| CategorisedRefusal::unexpected("main checkout lock not held"))?;
    let held = vec![BorrowedHandle::new(handle)
        .map_err(|e| CategorisedRefusal::new("precondition", format!("{VERB}: {e}")))?];
    let restored = driver
        .apply_restore(
            &repo,
            held,
            &request,
            &context.writer,
            &operation_id,
            &wal::OsFileSystem,
        )
        .map_err(|e| {
            validation(format!(
                "{VERB}: SafeRestore refused to reset \"{}\" to {sha}: {}",
                main.display(),
                e.cause
            ))
        })?;
    Ok(json!({
        "sha": sha,
        "wasDirty": dirty,
        "lostCommitCount": lost,
        "confirmed": call.confirmed,
        "operationId": operation_id,
        "snapshot": restored.snapshot,
    }))
}

pub struct MainCheckoutResetProvider {
    descriptor: ProviderDescriptor,
}

impl MainCheckoutResetProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for MainCheckoutResetProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for MainCheckoutResetProvider {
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
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let call = request.input.downcast_ref::<ResetCall>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not ResetCall".into())
            })?;
            let output: Box<dyn std::any::Any + Send> = match run(call, &ResetContext::current()) {
                Ok(data) => Box::new(data),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                output,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    //! The owning proof of the reset's rules on real Git (moved from the Node use case's test,
    //! `test/runner/main-checkout-reset-guard.test.mjs`): the unconfirmed refusal, the linked-worktree refusal, the
    //! listed commits, an unknown sha and a held main checkout. SafeRestore itself is owned by
    //! `packages/git/rust/tests/safe_restore.rs`; the CLI wiring by the `main-checkout-reset` cases of
    //! `test/cli/fgos-claim.test.mjs` and `test/cli/fgos-lock-fence.test.mjs`.
    use super::*;
    use std::process::Command;

    #[test]
    fn an_unconfirmed_dirty_tree_is_refused() {
        let reason = unconfirmed_refusal(true, false, 0, "").expect("refused");
        assert!(reason.contains("uncommitted changes"), "{reason}");
    }

    #[test]
    fn a_confirmed_reset_runs_whatever_it_discards() {
        assert_eq!(unconfirmed_refusal(true, true, 0, ""), None);
        assert_eq!(unconfirmed_refusal(false, true, 2, "16e9cff4"), None);
    }

    #[test]
    fn a_clean_tree_with_nothing_to_discard_runs_unconfirmed() {
        assert_eq!(unconfirmed_refusal(false, false, 0, ""), None);
    }

    #[test]
    fn unconfirmed_discarded_commits_are_refused_by_count() {
        let reason = unconfirmed_refusal(false, false, 2, "16e9cff4").expect("refused");
        assert!(
            reason.contains("would discard 2 committed commit(s)"),
            "{reason}"
        );
    }

    #[test]
    fn an_unconfirmed_dirty_tree_with_discarded_commits_names_both() {
        let reason = unconfirmed_refusal(true, false, 1, "16e9cff4").expect("refused");
        assert!(reason.contains("uncommitted changes"), "{reason}");
        assert!(
            reason.contains("would discard 1 committed commit(s)"),
            "{reason}"
        );
    }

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

    struct Fixture {
        root: PathBuf,
        main: PathBuf,
        first: String,
        context: ResetContext,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// A main checkout with two commits (the second adds `second.txt`), its state root and the activation fence
    /// every WAL-writing Git door requires.
    fn main_with_two_commits(name: &str) -> Fixture {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-reset-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let main = root.join("main");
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
        std::fs::write(main.join("README.md"), "one\n").unwrap();
        git(&main, &["add", "README.md"]);
        git(&main, &["commit", "-q", "-m", "first"]);
        let first = git(&main, &["rev-parse", "HEAD"]);
        std::fs::write(main.join("second.txt"), "two\n").unwrap();
        git(&main, &["add", "second.txt"]);
        git(&main, &["commit", "-q", "-m", "second change"]);
        let main = std::fs::canonicalize(&main).unwrap();
        Fixture {
            root,
            main,
            first,
            context: ResetContext {
                state_root: state,
                writer: "fixture".to_owned(),
                home: None,
            },
        }
    }

    fn call(cwd: &Path, sha: &str, confirmed: bool) -> ResetCall {
        ResetCall {
            cwd: cwd.to_path_buf(),
            dir: None,
            sha: sha.to_owned(),
            confirmed,
        }
    }

    #[test]
    fn a_linked_worktree_without_dir_is_refused_before_anything_is_read_or_restored() {
        let f = main_with_two_commits("linked");
        let wt = f.root.join("wt");
        git(
            &f.main,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                wt.to_str().unwrap(),
                "HEAD",
            ],
        );
        let head = git(&f.main, &["rev-parse", "HEAD"]);
        let refusal = run(&call(&wt, &f.first, true), &f.context).unwrap_err();
        assert_eq!(refusal.category, "validation");
        assert!(
            refusal.message.contains("refusing to run without --dir"),
            "{}",
            refusal.message
        );
        assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), head);
    }

    // A real reset runs a borrowed git child whose job keeper is served by the fgos binary, which this unit-test
    // harness is not on Windows (named gap: backlog row p-qsirjkysny).
    #[cfg(unix)]
    #[test]
    fn discarded_commits_are_listed_and_head_stays_until_confirmed_then_the_reset_runs() {
        let f = main_with_two_commits("listed");
        let head = git(&f.main, &["rev-parse", "HEAD"]);
        let refusal = run(&call(&f.main, &f.first, false), &f.context).unwrap_err();
        assert_eq!(refusal.category, "validation");
        assert!(
            refusal
                .message
                .contains("Commits about to be discarded (1)"),
            "{}",
            refusal.message
        );
        assert!(
            refusal
                .message
                .contains("t (t@example.test): second change"),
            "{}",
            refusal.message
        );
        assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), head);

        let done = run(&call(&f.main, &f.first, true), &f.context).expect("reset");
        assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.first);
        assert_eq!(done["lostCommitCount"], 1);
        assert_eq!(done["confirmed"], true);
    }

    // A real reset runs a borrowed git child whose job keeper is served by the fgos binary, which this unit-test
    // harness is not on Windows (named gap: backlog row p-qsirjkysny).
    #[cfg(unix)]
    #[test]
    fn a_dirty_tree_is_refused_with_the_whole_status_and_store_files_do_not_count() {
        let f = main_with_two_commits("dirty");
        std::fs::write(f.main.join(".fgos/runtime-file"), "x\n").unwrap();
        let head = git(&f.main, &["rev-parse", "HEAD"]);
        let clean =
            run(&call(&f.main, &head, false), &f.context).expect("a store file is not dirt");
        assert_eq!(clean["wasDirty"], false);

        std::fs::write(f.main.join("other-session.txt"), "in flight\n").unwrap();
        let refusal = run(&call(&f.main, &head, false), &f.context).unwrap_err();
        let (_, listed) = refusal
            .message
            .split_once("Full git status (main checkout, whole repo):\n")
            .expect("the whole status is listed");
        assert!(
            listed.lines().any(|line| line == "?? other-session.txt"),
            "{}",
            refusal.message
        );
        assert_eq!(
            std::fs::read_to_string(f.main.join("other-session.txt")).unwrap(),
            "in flight\n"
        );
    }

    #[test]
    fn a_sha_that_names_no_commit_is_refused() {
        let f = main_with_two_commits("unknown");
        let refusal = run(&call(&f.main, "no-such-ref", false), &f.context).unwrap_err();
        assert_eq!(refusal.category, "validation");
        assert!(
            refusal.message.contains("does not name a commit"),
            "{}",
            refusal.message
        );
    }

    #[test]
    fn a_held_main_checkout_refuses_at_once_as_lock_timeout_and_moves_nothing() {
        let f = main_with_two_commits("held");
        let head = git(&f.main, &["rev-parse", "HEAD"]);
        let holder = hold_main_checkout(&f.main).expect("free");
        let refusal = run(&call(&f.main, &f.first, true), &f.context).unwrap_err();
        assert_eq!(refusal.category, "lock-timeout");
        assert!(
            refusal
                .message
                .contains("main checkout (reset) is held by another process"),
            "{}",
            refusal.message
        );
        // The holders of a lock are listable on Unix only; elsewhere the refusal names the lock without a pid.
        // A sibling test's child forked while the lock was held may carry the descriptor too, so the list
        // must contain this process, not equal it.
        if cfg!(unix) {
            let listed = refusal
                .message
                .split_once("(pid ")
                .and_then(|(_, rest)| rest.split_once(')'))
                .map(|(pids, _)| pids.split(", ").map(str::to_string).collect::<Vec<_>>())
                .expect("the refusal lists the holder pids");
            assert!(
                listed.contains(&std::process::id().to_string()),
                "{}",
                refusal.message
            );
        }
        assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), head);
        drop(holder);
        // The reset behind the freed lock needs the borrow helper (named gap: backlog row p-qsirjkysny).
        #[cfg(unix)]
        {
            run(&call(&f.main, &f.first, true), &f.context).expect("free again");
            assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.first);
        }
    }
}

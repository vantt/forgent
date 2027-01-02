//! The verify command of a unit run, run as a borrower of the custody the run holds over its worktree
//! (`runVerify`, (retired Node module `src/runner/execution/custody-door.mjs`; last at `85760c6f2`), over `runCommand`, `src/runner/goal-check.mjs:51`).
//! The verdict is the engine's ([`classify`]); this module only runs the command: through the holder-lock borrow
//! when the run holds custody, through the engine's bounded shell otherwise.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fgos_execution_engine::unit_run::verify::{
    build_target_env, classify, run_verify, with_report, Ran, Verified,
};
use fgos_git::{DiffScope, DiffSides, GitDriver, Ignored, Oid, Submodules, TrunkFact, Untracked};
use fgos_holder_lock::Handle;
use fgos_host_runtime::verify_contract::{
    read_report, AFTER_UNIT_MOMENT, BASE_ENV, CHANGED_FILES_ENV, MOMENT_ENV, REPORT_ENV, SCOPE_ENV,
    UNIT_SCOPE, WAIT_FILE_ENV,
};

/// The most output a verify command keeps (`maxBuffer`, 10 MiB).
const MAX_OUTPUT_BYTES: usize = 10 * 1024 * 1024;

/// How long a verify with no timeout may run: Node set no timer at all; a bound this far out only keeps the
/// deadline arithmetic finite.
const NO_TIMEOUT: Duration = Duration::from_secs(7 * 24 * 3600);

/// Run `command` in `cwd`, bounded by `timeout_ms`, as a borrower of `custody` when given, and classify it: exit 0
/// is a pass, any other exit findings, a timeout or a command that could not run reaches no verdict. The command
/// gets the verify contract's variables, and its report of zero tests turns a pass into findings.
pub fn verify(
    command: &str,
    cwd: &Path,
    timeout_ms: Option<u64>,
    custody: Option<&Handle>,
) -> Verified {
    let timeout = timeout_ms.map_or(NO_TIMEOUT, Duration::from_millis);
    let offer = Offer::new(cwd);
    verify_progress(Some(command));
    let verified = match custody {
        None => run_verify(command, &offer.env, cwd, timeout),
        Some(custody) => {
            let started = Instant::now();
            let ran = borrowed(command, &offer.env, cwd, timeout, custody);
            classify(
                &ran,
                timeout_ms,
                u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            )
        }
    };
    verify_progress(None);
    with_report(verified, read_report(&offer.report()))
}

/// Says in the running ticket's progress that the unit is in its verify, and clears that when it is over.
fn verify_progress(command: Option<&str>) {
    let mut fields = serde_json::Map::new();
    let value = |v: Option<&str>| v.map_or(serde_json::Value::Null, serde_json::Value::from);
    fields.insert("phase".to_owned(), value(command.map(|_| "verify")));
    fields.insert("gate".to_owned(), value(command));
    fields.insert("waitingOn".to_owned(), serde_json::Value::Null);
    fgos_run_supervisor::ticket_progress::record(&fields);
}

/// What the harness hands one verify command: the variables, and the directory of their files, outside the tree
/// under test and removed with the offer. A directory that cannot be made leaves the files unwritten.
struct Offer {
    dir: PathBuf,
    env: Vec<(String, String)>,
}

impl Offer {
    fn new(cwd: &Path) -> Self {
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "fgos-verify-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(dir.join("report"));
        let (base, changed) = branch_change(cwd).unwrap_or_default();
        let list = dir.join("changed-files");
        let listed = !base.is_empty() && std::fs::write(&list, changed.join("\n") + "\n").is_ok();
        let path = |p: &Path| p.to_string_lossy().into_owned();
        let mut env = vec![
            (SCOPE_ENV.to_owned(), UNIT_SCOPE.to_owned()),
            (MOMENT_ENV.to_owned(), AFTER_UNIT_MOMENT.to_owned()),
            (BASE_ENV.to_owned(), base),
            (
                CHANGED_FILES_ENV.to_owned(),
                if listed { path(&list) } else { String::new() },
            ),
            (REPORT_ENV.to_owned(), path(&dir.join("report"))),
        ];
        // The command's own environment drops the ticket's progress path; this names it for a wait only.
        let progress = fgos_run_supervisor::head_request_names::HEAD_TICKET_PROGRESS_ENV;
        let wait_file = std::env::var_os(progress).filter(|v| !v.is_empty());
        env.push((
            WAIT_FILE_ENV.to_owned(),
            wait_file.map_or_else(String::new, |v| v.to_string_lossy().into_owned()),
        ));
        env.extend(build_target_env(cwd));
        Offer { dir, env }
    }

    fn report(&self) -> PathBuf {
        self.dir.join("report")
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// How many diff or status entries one page reads, and how many pages are read before the list is given up.
const PAGE: usize = 4096;
const MAX_PAGES: usize = 64;

/// The branch point of the checkout at `cwd` (its merge base with the trunk, or with the local branch of the
/// trunk's name when that one is nearer) and every path changed since, committed, staged, unstaged or untracked.
/// `None` when git cannot say.
fn branch_change(cwd: &Path) -> Option<(String, Vec<String>)> {
    let (driver, repo) = GitDriver::open_at(cwd).ok()??;
    let commit = |name: &str| driver.resolve_commit_ref(&repo, name).ok().flatten();
    let TrunkFact::Known { trunk, .. } = driver.resolve_trunk(&repo, None).ok()? else {
        return None;
    };
    let head = commit("HEAD")?;
    let merge_base = |other: &Oid| -> Option<Oid> {
        let facts = driver.compare_commits(&repo, other, &head).ok()?;
        commit(
            facts["mergeBase"]
                .as_str()
                .filter(|base| !base.is_empty())?,
        )
    };
    let mut base = merge_base(&commit(trunk.as_str())?)?;
    let local = trunk
        .as_str()
        .strip_prefix("refs/remotes/")
        .and_then(|rest| rest.split_once('/'))
        .and_then(|(_, branch)| commit(&format!("refs/heads/{branch}")));
    if let Some(local) = local.and_then(|tip| merge_base(&tip)) {
        if driver.ancestry(&repo, &base, &local).ok()? {
            base = local;
        }
    }
    let mut changed = std::collections::BTreeSet::new();
    let scope = DiffScope {
        prefix: None,
        renames: true,
    };
    let text = |path: &[u8]| String::from_utf8_lossy(path).into_owned();
    for sides in [
        DiffSides::Objects(&base, &head),
        DiffSides::IndexAgainst(&head),
        DiffSides::WorktreeAgainstIndex,
    ] {
        let mut cursor = None;
        let mut complete = false;
        for _ in 0..MAX_PAGES {
            let page = driver.diff(&repo, sides, &scope, cursor, PAGE).ok()?;
            for entry in &page.entries {
                changed.extend(entry.from.iter().map(|p| text(p)));
                changed.insert(text(&entry.path));
            }
            complete = page.complete;
            cursor = page.next_cursor;
            if complete {
                break;
            }
        }
        if !complete {
            return None;
        }
    }
    let mut cursor = None;
    for _ in 0..MAX_PAGES {
        let page = driver
            .status(
                &repo,
                Untracked::All,
                Submodules::Configured,
                Ignored::Excluded,
                cursor,
                PAGE,
            )
            .ok()?;
        changed.extend(
            page.entries
                .iter()
                .filter(|e| e.untracked)
                .map(|e| text(&e.path)),
        );
        if page.complete {
            return Some((base.as_str().to_owned(), changed.into_iter().collect()));
        }
        cursor = page.next_cursor;
    }
    None
}

fn borrowed(
    command: &str,
    contract: &[(String, String)],
    cwd: &Path,
    timeout: Duration,
    custody: &Handle,
) -> Ran {
    use fgos_holder_lock::{run_borrowed_io, BorrowError, BorrowIo, BorrowSpec, BorrowStdio};
    // The platform shell the engine's bounded shell uses for the same command. The borrow keeps the whole
    // environment and cannot drop a variable, so the shell drops the parent ticket's progress path itself: a nested
    // `fgos` verb the command runs must not write the progress of the ticket that started this run.
    let progress = fgos_run_supervisor::head_request_names::HEAD_TICKET_PROGRESS_ENV;
    #[cfg(windows)]
    let argv = vec![
        "cmd".into(),
        "/C".into(),
        format!("set {progress}=& {command}"),
    ];
    #[cfg(not(windows))]
    let argv = vec![
        "sh".into(),
        "-c".into(),
        format!("unset {progress}; {command}"),
    ];
    let spec = BorrowSpec {
        argv,
        cwd: Some(cwd.to_path_buf()),
        env: contract.iter().cloned().collect(),
        clear_env: false,
        stdio: BorrowStdio::Null,
    };
    let io = BorrowIo {
        stdin: Vec::new(),
        stdout_limit: MAX_OUTPUT_BYTES,
        stderr_limit: MAX_OUTPUT_BYTES,
        deadline: Instant::now()
            .checked_add(timeout)
            .unwrap_or_else(Instant::now),
    };
    let helper = match fgos_holder_lock::HelperExe::current() {
        Ok(helper) => helper,
        Err(error) => {
            return Ran {
                passed: false,
                status: None,
                timed_out: false,
                stdout: String::new(),
                stderr: error.to_string(),
            }
        }
    };
    match run_borrowed_io(custody, &spec, &io, &helper) {
        Ok(done) => Ran {
            passed: done.outcome.exit == Some(0),
            status: done.outcome.exit,
            timed_out: false,
            stdout: String::from_utf8_lossy(&done.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
        },
        // What the command wrote before the deadline ended it is kept, as Node's `runCommand` keeps it.
        Err(BorrowError::Deadline { stdout, stderr, .. }) => Ran {
            passed: false,
            status: None,
            timed_out: true,
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
        },
        // A custody that cannot be proven alone again after the run is an authority failure: it proved nothing.
        Err(other) => Ran {
            passed: false,
            status: None,
            timed_out: false,
            stdout: String::new(),
            stderr: other.to_string(),
        },
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use fgos_execution_engine::unit_run::verify::Verdict;

    #[test]
    fn a_verify_command_is_handed_the_branch_point_and_changed_files_and_zero_tests_is_not_green() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-verify-offer-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(args)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["commit", "-q", "--allow-empty", "-m", "base"]);
        let base = git(&["rev-parse", "HEAD"]);
        // As a unit runs: in a linked worktree on its own branch, beside a main checkout that stays on the trunk.
        let work = root.with_extension("work");
        let at = work.to_str().unwrap();
        git(&["worktree", "add", "-q", "-b", "work", at]);
        std::fs::write(work.join("committed"), "a").unwrap();
        git(&["-C", at, "add", "committed"]);
        git(&["-C", at, "commit", "-q", "-m", "work"]);
        std::fs::write(work.join("untracked"), "b").unwrap();

        let command = "echo \"$FGOS_VERIFY_BASE\"; cat \"$FGOS_VERIFY_CHANGED_FILES\"; \
                       echo '{\"testsRun\":0}' >> \"$FGOS_VERIFY_REPORT\"";
        let verified = verify(command, &work, Some(60_000), None);

        assert_eq!(verified.tail, format!("{base}\ncommitted\nuntracked"));
        assert_eq!(
            (verified.verdict, verified.tests_run),
            (Verdict::Findings, Some(0))
        );
        let _ = std::fs::remove_dir_all(&work);
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(all(test, unix))]
mod build_directory_wiring_tests {
    use super::verify;
    use fgos_execution_engine::unit_run::verify::Verdict;
    use std::path::Path;

    fn git(cwd: &Path, args: &[&str]) {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .current_dir(cwd)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }

    // No other test proves this: a unit's verify is handed its own worktree's build directory, and a main checkout
    // is handed none. What the directory does for cargo is the engine's proof.
    #[test]
    fn a_units_verify_builds_in_its_worktrees_own_directory() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-verify-build-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let main = root.join("main");
        std::fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "one"]);
        git(
            &main,
            &["worktree", "add", "-q", "-b", "w", "../main-worktrees/w"],
        );
        let tree = root.join("main-worktrees/w");
        let told = |at: &Path| {
            let out = root.join("told");
            let command = format!("printf %s \"$CARGO_TARGET_DIR\" > '{}'", out.display());
            assert_eq!(
                verify(&command, at, Some(60_000), None).verdict,
                Verdict::Pass
            );
            std::fs::read_to_string(out).unwrap()
        };
        let own = std::fs::canonicalize(&root)
            .unwrap()
            .join("main-worktrees/targets/w");
        assert_eq!(told(&tree), own.to_string_lossy());
        assert_ne!(told(&main), own.to_string_lossy());
        let _ = std::fs::remove_dir_all(&root);
    }
}

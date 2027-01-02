//! `fgos coding verify`: run the checks of one moment (`crate::checks`) in the branch worktree, group by group,
//! with no shell, and record evidence keyed by the tree they ran on: the tree, HEAD, the base and its merge base, the
//! digests of the check and test policy, and each check's exit and time. Every check of a group runs; a group with a
//! new red ends the run, and the answer names what did not start.
//!
//! A red check is compared with the branch point (the merge base) by the comparison `release check` uses
//! (`fgos_session_host::release::mark_origins`): only red checks run again there, in a clean checkout. A red the
//! branch point has too is trunk red and does not fail the branch; a new red, or one that cannot be compared, does.
//!
//! The evidence file is `<main checkout>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest[..12]>.json`:
//! a run against another base or another policy never replaces an earlier record of the same tree. A tree that is
//! not clean, or that a check changes, has no evidence; a verify started by one of its own checks is refused.
//!
//! After a unit or a phase a caller may verify the uncommitted tree (`--dirty`): the changed paths include what is not
//! committed, the tree must end as it started, and the evidence goes to `.fgos/runtime/coding/verify/dirty-<content>/`,
//! never under a committed tree. At those two moments evidence that cannot be written is a note, not a refusal.
//!
//! Each check gets the verify command contract (`fgos_host_runtime::verify_contract`): the merge base, a file of the
//! changed paths, and a report file of its own. Reds are judged from those files alone, by full test identity, and
//! the totals are added to the report the verify was handed, which the caller's harness alone judges.

use crate::branch_point::{BuildEnv, Place};
use crate::checks::Ladder;
use crate::settings::checks_digest;
use crate::test::changes::{
    collect_changed, collect_range, commit_and_tree, head_and_merge_base, status_clean,
};
use crate::test::fingerprint::{digest_of, file_sha};
use crate::test::run::{interrupted, ChildSpec, Refusal};
use crate::test::store;
use fgos_host_runtime::verify_contract::{
    append_check_report, read_check_report, CheckRead, CheckReport, TestIdentity, TestNames,
    AFTER_UNIT_MOMENT, BASE_ENV, BRANCH_SCOPE, CHANGED_FILES_ENV, MOMENT_ENV, SCOPE_ENV,
    UNIT_SCOPE, WAIT_FILE_ENV,
};
use fgos_run_supervisor::ticket_progress::HEAD_TICKET_PROGRESS_ENV;
use fgos_session_host::release::{
    mark_origins, only_tests_env, report_env, CheckPorts, CheckResult, CheckoutPorts, InputPorts,
    Origin, RunOptions,
};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Where the evidence lives, relative to the main checkout.
pub const EVIDENCE_DIR: &str = ".fgos/runtime/coding/verify";
/// Set on every check: a verify run inside a check is a nested call and is refused.
pub const DEPTH_ENV: &str = "FGOS_CODING_VERIFY_DEPTH";
/// The moment a phase's verify carries.
const AFTER_PHASE_MOMENT: &str = "after-phase";
/// How many dirty paths, or tests, a line of an answer names.
const DIRTY_SHOWN: usize = 20;

/// What a verify reaches outside itself.
pub struct VerifyPorts<'a> {
    pub spawn: &'a dyn Fn(&ChildSpec) -> i32,
    pub now: &'a dyn Fn() -> String,
    /// This verify runs inside a check of another (the caller's environment carries [`DEPTH_ENV`]).
    pub nested: bool,
    /// The checks print to the caller's stderr, so its stdout holds only the answer.
    pub checks_to_stderr: bool,
    /// Makes a clean checkout of a commit at a path, for the comparison of a red check.
    pub checkout: &'a dyn Fn(&Path, &str) -> Result<(), String>,
    /// Removes the checkout `checkout` made of that commit.
    pub remove_checkout: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

/// What a verify was asked.
pub struct VerifyInput<'a> {
    /// The branch worktree the checks run in.
    pub root: &'a Path,
    /// The main checkout whose runtime holds the evidence.
    pub main: &'a Path,
    pub base: &'a str,
    /// The moment the caller asked for; the ladder is that moment's.
    pub moment: &'a str,
    /// Verify the tree as it stands, uncommitted paths included; only after a unit or a phase.
    pub dirty: bool,
    /// What to run, with the advice and warnings to print with the answer (never part of the evidence).
    pub ladder: &'a Ladder,
    /// The digest of the test policy the `tests` check runs under.
    pub tests_digest: &'a str,
    /// The build variables the branch-point run overrides.
    pub build_env: &'a BuildEnv,
    /// The report the caller handed this verify: the totals of its checks' reports are added to it.
    pub report: Option<&'a Path>,
}

/// A recorded verify: its evidence and where it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Verified {
    pub evidence: Value,
    /// Advice from the default order's toolchains, empty when the project wrote its own.
    pub proposals: Vec<String>,
    /// What the project's configuration leaves out.
    pub warnings: Vec<String>,
    /// The checks of the groups after the one with a new red, in order.
    pub not_started: Vec<String>,
    /// What the comparison with the branch point could not do.
    pub notes: Vec<String>,
    /// Where the evidence was written; `None` when a unit's or a phase's verify could not write it.
    pub path: Option<PathBuf>,
}

/// The files the checks of one verify are handed, outside the tree under test and removed with it.
struct Offer {
    dir: PathBuf,
    env: Vec<(String, String)>,
}

impl Offer {
    /// A directory or file that cannot be made leaves its variable empty.
    fn new(root: &Path, merge_base: &str, head: &str, moment: &str, dirty: bool) -> Self {
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "fgos-coding-verify-env-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let text = |p: &Path| p.to_string_lossy().into_owned();
        // On a clean tree the committed range is every change.
        let list = dir.join("changed-files");
        let changes = if dirty {
            collect_changed(root, merge_base).map(|collected| collected.changes)
        } else {
            collect_range(root, merge_base, head)
        };
        let listed = changes.is_ok_and(|changes| {
            let mut paths: Vec<String> = changes.into_iter().map(|c| c.path).collect();
            paths.sort();
            paths.dedup();
            std::fs::write(&list, paths.join("\n") + "\n").is_ok()
        });
        let scope = if moment == AFTER_UNIT_MOMENT {
            UNIT_SCOPE
        } else {
            BRANCH_SCOPE
        };
        let mut env = vec![
            (MOMENT_ENV.to_owned(), moment.to_owned()),
            (SCOPE_ENV.to_owned(), scope.to_owned()),
            (BASE_ENV.to_owned(), merge_base.to_owned()),
            (
                CHANGED_FILES_ENV.to_owned(),
                if listed { text(&list) } else { String::new() },
            ),
        ];
        // Under a ticket, a check that has to wait says so in the ticket's progress.
        if let Some(progress) = std::env::var_os(HEAD_TICKET_PROGRESS_ENV) {
            env.push((
                WAIT_FILE_ENV.to_owned(),
                progress.to_string_lossy().into_owned(),
            ));
        }
        Offer { dir, env }
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The branch point's side of the comparison: the red checks run again, as on the tip, in a clean checkout of the
/// merge base.
struct BranchPoint<'a, 'p> {
    ports: &'a VerifyPorts<'p>,
    main: &'a Path,
    build_env: &'a BuildEnv,
    /// The checkout that exists now.
    place: RefCell<Option<Place>>,
    /// Whether every checkout made so far was warm; `None` when none was made.
    warm: Cell<Option<bool>>,
    notes: RefCell<Vec<String>>,
    merge_base: &'a str,
    env: &'a [(String, String)],
    checks_to_stderr: bool,
}

impl CheckoutPorts for BranchPoint<'_, '_> {
    fn make_check_checkout(&self, tip: &str) -> Result<PathBuf, String> {
        let place = crate::branch_point::open(
            self.main,
            self.build_env,
            tip,
            self.ports.checkout,
            self.ports.remove_checkout,
        )?;
        self.warm
            .set(Some(self.warm.get().unwrap_or(true) && place.warm));
        self.notes.borrow_mut().extend(place.note.clone());
        let path = place.path.clone();
        *self.place.borrow_mut() = Some(place);
        Ok(path)
    }

    fn remove_check_checkout(&self, path: &Path, tip: &str) -> Result<(), String> {
        match self.place.borrow_mut().take() {
            Some(place) => place.close(tip, self.ports.remove_checkout),
            None => (self.ports.remove_checkout)(path, tip),
        }
    }
}

// A pre-land verify reuses no release verdict, so it names no record path.
impl InputPorts for BranchPoint<'_, '_> {
    fn record_paths(&self) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }
    fn tracked_files(&self, _commit: &str) -> Result<Vec<String>, String> {
        Err("a pre-land verify reads no tree".to_string())
    }
}

impl CheckPorts for BranchPoint<'_, '_> {
    fn head_tip(&self, _worktree: &Path) -> Result<String, String> {
        Err("a comparison resolves no tip".to_owned())
    }

    fn recipe(&self) -> Result<Value, String> {
        Err("a comparison reads no recipe".to_owned())
    }

    fn branch_point(&self, _tip: &str) -> Result<String, String> {
        Ok(self.merge_base.to_owned())
    }

    fn run(
        &self,
        argv: &[String],
        dir: &Path,
        only: &[TestIdentity],
        report: &Path,
    ) -> Result<i32, String> {
        if interrupted().is_some() {
            return Err("interrupted".to_owned());
        }
        let mut env = self.env.to_vec();
        // Its own build output, so it never reads the branch's artifacts nor leaves its own to the worktree, and its
        // own report, so the caller's counts stay the branch's.
        env.extend(
            self.place
                .borrow()
                .iter()
                .flat_map(|place| place.vars.clone()),
        );
        env.push(report_env(report));
        env.extend(only_tests_env(only));
        Ok((self.ports.spawn)(&ChildSpec {
            program: argv[0].clone(),
            args: argv[1..].to_vec(),
            env,
            cwd: dir.to_path_buf(),
            scrub: false,
            stdout_copy: None,
            stderr_copy: None,
            stdout_to_stderr: self.checks_to_stderr,
        }))
    }

    fn stored_red(&self, commit: &str, tests: &[TestIdentity]) -> Vec<Option<bool>> {
        let mut red = store::or_said(self.main, store::red_at(self.main, commit, tests));
        red.resize(tests.len(), None);
        red
    }
}

/// The state of one dirty path: a link's target, a file's content and executable bit, or that it is no file.
fn path_state(path: &Path) -> String {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return "absent".to_owned();
    };
    if meta.is_symlink() {
        let target = std::fs::read_link(path).unwrap_or_default();
        return format!("link {}", target.to_string_lossy());
    }
    #[cfg(unix)]
    let executable = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
    #[cfg(not(unix))]
    let executable = false;
    match file_sha(path) {
        Some(sha) => format!("file {sha} {executable}"),
        None => "other".to_owned(),
    }
}

/// Every path of the checkout at `root` that is not its HEAD, each with its state.
fn uncommitted(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut paths = status_clean(root)?;
    paths.sort();
    paths.dedup();
    Ok(paths
        .into_iter()
        .map(|path| {
            let state = path_state(&root.join(&path));
            (path, state)
        })
        .collect())
}

fn origin_of(check: &Value) -> Option<&str> {
    check["origin"].as_str()
}

fn refusal(code: &'static str, detail: String) -> Refusal {
    Refusal { code, detail }
}

fn dirty_refusal(code: &'static str, what: &str, dirty: &[String]) -> Refusal {
    let shown: Vec<&str> = dirty.iter().take(DIRTY_SHOWN).map(String::as_str).collect();
    refusal(
        code,
        format!(
            "{what}: {}{}",
            shown.join(", "),
            if dirty.len() > DIRTY_SHOWN {
                format!(" and {} more", dirty.len() - DIRTY_SHOWN)
            } else {
                String::new()
            }
        ),
    )
}

/// What the reports of the checks of one verify add up to.
#[derive(Default)]
struct Totals {
    /// The sum of the reports read, names joined with each test once; `None` while no check wrote one.
    report: Option<CheckReport>,
    /// The checks that wrote no report.
    unreported: Vec<String>,
    /// The checks whose report cannot be read.
    invalid: Vec<String>,
    /// A red check wrote no report, so the names are not the whole failure.
    silent_red: bool,
}

impl Totals {
    fn add(&mut self, check: &str, green: bool, read: &CheckRead) {
        let line = match read {
            CheckRead::Unreported => {
                self.unreported.push(check.to_owned());
                self.silent_red |= !green;
                return;
            }
            CheckRead::Invalid(why) => {
                self.invalid.push(format!("{check}: {why}"));
                return;
            }
            CheckRead::Reported(line) => line,
        };
        let sum = self.report.get_or_insert_with(|| CheckReport {
            names_are_whole_failure: true,
            missing_judged: true,
            ..CheckReport::default()
        });
        sum.tests_run = sum.tests_run.saturating_add(line.tests_run);
        sum.names_are_whole_failure &= green || line.names_are_whole_failure;
        sum.missing_judged &= line.missing_judged;
        let join = |into: &mut Vec<TestIdentity>, from: &[TestIdentity]| {
            let mut seen: BTreeSet<TestIdentity> = from.iter().cloned().collect();
            seen.extend(into.drain(..));
            into.extend(seen);
        };
        join(&mut sum.names.failing, &line.names.failing);
        join(&mut sum.names.flaky, &line.names.flaky);
        join(&mut sum.names.deferred, &line.names.deferred);
        join(&mut sum.names.skipped, &line.names.skipped);
        join(&mut sum.names.missing, &line.names.missing);
    }

    /// Adds the totals to the report at `path`. A report that cannot be read stays one there, so it is never green.
    fn hand_on(&self, path: &Path) {
        let mut written = match &self.report {
            Some(report) => {
                let mut report = report.clone();
                report.names_are_whole_failure &= !self.silent_red;
                append_check_report(path, &report)
            }
            None => Ok(()),
        };
        if !self.invalid.is_empty() {
            written = written.and_then(|()| {
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)?;
                writeln!(file, "unreadable check report: {}", self.invalid.join("; "))
            });
        }
        if let Err(error) = written {
            eprintln!(
                "coding verify: test count not reported: {}: {error}",
                path.display()
            );
        }
    }

    /// The evidence's word on the tests that did not simply pass; `None` while no check wrote a report.
    fn evidence(&self) -> Option<Value> {
        let report = self.report.as_ref()?;
        let listed = |tests: &[TestIdentity]| json!({"count": tests.len(), "names": tests.iter().map(shown).collect::<Vec<_>>()});
        let names: &TestNames = &report.names;
        Some(json!({
            "ran": report.tests_run,
            "skipped": listed(&names.skipped),
            "deferred": listed(&names.deferred),
            "flaky": listed(&names.flaky),
            "missing": listed(&names.missing),
            "missingJudged": report.missing_judged,
            "unreportedChecks": self.unreported,
        }))
    }
}

/// A test as one line: its adapter, then its suite, group and name.
fn shown(test: &TestIdentity) -> String {
    let parts: Vec<&str> = [&test.suite, &test.classname, &test.name]
        .into_iter()
        .map(String::as_str)
        .filter(|part| !part.is_empty())
        .collect();
    format!("{} {}", test.adapter, parts.join("::"))
}

/// Runs the checks and writes the evidence; a refusal writes nothing and runs nothing it has not run yet.
pub fn verify(input: &VerifyInput<'_>, ports: &VerifyPorts<'_>) -> Result<Verified, Refusal> {
    if input.ladder.groups.is_empty() {
        return Err(refusal(
            "verify-checks-undeclared",
            "the project declares no verify.checks".to_owned(),
        ));
    }
    if ports.nested {
        return Err(refusal(
            "verify-nested",
            format!("verify runs inside a check of another verify ({DEPTH_ENV} is set)"),
        ));
    }
    let (head, merge_base) = head_and_merge_base(input.root, input.base).map_err(|why| {
        refusal(
            "verify-base-unresolvable",
            format!("base \"{}\": {why}", input.base),
        )
    })?;
    // A unit or a phase answers a worker, who may be unable to write the evidence.
    let light = [AFTER_UNIT_MOMENT, AFTER_PHASE_MOMENT].contains(&input.moment);
    if input.dirty && !light {
        return Err(refusal(
            "verify-dirty-moment",
            format!(
                "an uncommitted tree is verified at {AFTER_UNIT_MOMENT} or {AFTER_PHASE_MOMENT} only, not at {}",
                input.moment
            ),
        ));
    }
    let start = uncommitted(input.root).map_err(|why| refusal("verify-tree-dirty", why))?;
    if !input.dirty && !start.is_empty() {
        let paths: Vec<String> = start.into_iter().map(|(path, _)| path).collect();
        return Err(dirty_refusal(
            "verify-tree-dirty",
            "the worktree is not its HEAD; commit or remove",
            &paths,
        ));
    }
    // What the evidence is kept under: the committed tree, or a name of the uncommitted content's own.
    let tree = if input.dirty {
        format!(
            "dirty-{}",
            digest_of(json!([head, start]).to_string().as_bytes())
        )
    } else {
        commit_and_tree(input.root, "HEAD")
            .map_err(|why| refusal("verify-base-unresolvable", why))?
            .1
    };
    // What the comparison takes for the tip: uncommitted work is never its own branch point.
    let tip = if input.dirty && !start.is_empty() {
        &tree
    } else {
        &head
    };
    let offer = Offer::new(input.root, &merge_base, &head, input.moment, input.dirty);
    let mut env = offer.env.clone();
    env.push((DEPTH_ENV.to_owned(), "1".to_owned()));
    let point = BranchPoint {
        ports,
        main: input.main,
        build_env: input.build_env,
        place: RefCell::new(None),
        warm: Cell::new(None),
        notes: RefCell::new(Vec::new()),
        merge_base: &merge_base,
        env: &env,
        checks_to_stderr: ports.checks_to_stderr,
    };
    let mut totals = Totals::default();
    let mut ran: Vec<Value> = Vec::new();
    let mut not_started: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut passed = true;
    // The time the comparisons with the branch point took, and the red checks they did not run again there.
    let mut branch_point: Option<(f64, Vec<String>)> = None;
    for group in &input.ladder.groups {
        let passed_so_far = passed;
        let mut results: Vec<CheckResult> = Vec::new();
        let first = ran.len();
        for check in group {
            if !passed_so_far || interrupted().is_some() {
                not_started.push(check.name.clone());
                continue;
            }
            let argv: Vec<String> = check
                .run
                .iter()
                .map(|word| {
                    if word == "{base}" {
                        merge_base.clone()
                    } else {
                        word.clone()
                    }
                })
                .collect();
            let file = offer.dir.join(format!("report-{}", ran.len()));
            let mut check_env = env.clone();
            check_env.push(report_env(&file));
            let started = Instant::now();
            let exit = (ports.spawn)(&ChildSpec {
                program: argv[0].clone(),
                args: argv[1..].to_vec(),
                env: check_env,
                cwd: input.root.to_path_buf(),
                scrub: false,
                stdout_copy: None,
                stderr_copy: None,
                stdout_to_stderr: ports.checks_to_stderr,
            });
            let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
            ran.push(json!({"name": check.name, "argv": argv, "exit": exit, "seconds": seconds}));
            let report = read_check_report(&file);
            totals.add(&check.name, exit == 0, &report);
            results.push(CheckResult {
                argv,
                exit: Some(exit),
                error: None,
                log: None,
                report,
                origin: None,
            });
        }
        if results.iter().all(|result| result.exit == Some(0)) || interrupted().is_some() {
            passed &= results.iter().all(|result| result.exit == Some(0));
            continue;
        }
        let comparing = Instant::now();
        notes.extend(mark_origins(
            &point,
            tip,
            &mut results,
            None,
            RunOptions::default(),
            false,
        ));
        let (seconds, skipped) = branch_point.get_or_insert_with(Default::default);
        *seconds += comparing.elapsed().as_secs_f64();
        skipped.extend(
            ran[first..]
                .iter()
                .zip(&results)
                .filter(|(_, result)| {
                    result.origin == Some(Origin::Incomplete) && !result.names_whole_failure()
                })
                .filter_map(|(entry, _)| entry["name"].as_str().map(str::to_owned)),
        );
        for (entry, result) in ran[first..].iter_mut().zip(&results) {
            if let Some(origin) = result.origin {
                entry["origin"] = json!(origin.as_str());
                let failing = result.failing_names();
                if !failing.is_empty() {
                    entry["failing"] = json!(failing);
                }
                passed &= origin == Origin::Inherited;
            }
        }
    }
    if let Some(report) = input.report {
        totals.hand_on(report);
    }
    if let Some(code) = interrupted() {
        return Err(refusal(
            "verify-interrupted",
            format!("a signal ended the checks (exit {code}); no evidence written"),
        ));
    }
    let after = head_and_merge_base(input.root, input.base).map(|(head, _)| head);
    let end = uncommitted(input.root).unwrap_or_else(|why| vec![(why, String::new())]);
    if after.as_deref() != Ok(head.as_str()) || end != start {
        // The paths that stand otherwise than at the start, whichever side holds them.
        let mut dirty_after: Vec<String> = end
            .iter()
            .filter(|entry| !start.contains(entry))
            .chain(start.iter().filter(|entry| !end.contains(entry)))
            .map(|(path, _)| path.clone())
            .collect();
        dirty_after.sort();
        dirty_after.dedup();
        return Err(dirty_refusal(
            "verify-tree-changed",
            "a check changed the tree it verifies; no evidence written",
            &if dirty_after.is_empty() {
                vec!["HEAD moved".to_owned()]
            } else {
                dirty_after
            },
        ));
    }
    let checks_digest = checks_digest(&input.ladder.groups);
    let mut evidence = json!({
        "v": 1,
        "tree": tree,
        "head": head,
        "base": input.base,
        "mergeBase": merge_base,
        "moment": input.moment,
        "checksDigest": checks_digest,
        "testsDigest": input.tests_digest,
        "at": (ports.now)(),
        "passed": passed,
        "checks": ran,
    });
    if input.dirty {
        evidence["dirty"] = json!(start.iter().map(|(path, _)| path).collect::<Vec<_>>());
    }
    if let Some(tests) = totals.evidence() {
        evidence["tests"] = tests;
    }
    if let Some((seconds, skipped)) = branch_point {
        let seconds = (seconds * 1000.0).round() / 1000.0;
        let warm = point.warm.get() == Some(true);
        evidence["branchPoint"] = json!({"seconds": seconds, "skipped": skipped, "warm": warm});
        notes.extend(point.notes.take());
    }
    let dir = input.main.join(EVIDENCE_DIR).join(&tree);
    let name = format!("{merge_base}-{}.json", &checks_digest[..12]);
    let written = std::fs::create_dir_all(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))
        .and_then(|()| {
            fgos_durable_file::replace_durably_with_mode(
                &dir,
                &name,
                format!("{evidence}\n").as_bytes(),
                0o644,
            )
            .map_err(|e| format!("{}: {e:?}", dir.display()))
        });
    let path = match written {
        Ok(_) => Some(dir.join(name)),
        Err(why) if light => {
            notes.push(format!("no evidence written: {why}"));
            None
        }
        Err(why) => return Err(refusal("verify-evidence-unwritable", why)),
    };
    Ok(Verified {
        evidence,
        proposals: input.ladder.proposals.clone(),
        warnings: input.ladder.warnings.clone(),
        not_started,
        notes,
        path,
    })
}

/// The answer as text: one line per check run, a red one with where it came from, then the verdict.
pub fn render_text(verified: &Verified) -> String {
    let mut out = String::new();
    let point = verified.evidence["mergeBase"].as_str().unwrap_or_default();
    let point = &point[..point.len().min(12)];
    let mut trunk_red: Vec<&str> = Vec::new();
    for check in verified.evidence["checks"].as_array().into_iter().flatten() {
        let name = check["name"].as_str().unwrap_or_default();
        out.push_str(&format!(
            "{name}: exit {} ({} s)",
            check["exit"], check["seconds"]
        ));
        match origin_of(check) {
            Some("inherited") => {
                trunk_red.push(name);
                out.push_str(&format!(
                    " -- trunk red: red at the branch point {point} too"
                ));
            }
            Some("introduced") => out.push_str(" -- new red"),
            Some(_) => out.push_str(&format!(
                " -- not compared with the branch point {point}, so it counts against the branch"
            )),
            None => {}
        }
        let failing = check["failing"].as_array().into_iter().flatten();
        let failing: Vec<&str> = failing.filter_map(Value::as_str).collect();
        if !failing.is_empty() {
            out.push_str(&format!("; failing: {}", failing.join(", ")));
        }
        out.push('\n');
    }
    let tests = &verified.evidence["tests"];
    for kind in ["skipped", "deferred", "flaky", "missing"] {
        let count = tests[kind]["count"].as_u64().unwrap_or(0);
        if count == 0 {
            continue;
        }
        let names = tests[kind]["names"].as_array().into_iter().flatten();
        let names: Vec<&str> = names.filter_map(Value::as_str).take(DIRTY_SHOWN).collect();
        out.push_str(&format!("{kind}: {count}: {}", names.join(", ")));
        if count as usize > names.len() {
            out.push_str(&format!(" and {} more", count as usize - names.len()));
        }
        out.push('\n');
    }
    if tests["missingJudged"] == false {
        out.push_str("missing: not judged\n");
    }
    let compared = &verified.evidence["branchPoint"];
    if compared.is_object() {
        let skipped = compared["skipped"].as_array().into_iter().flatten();
        let skipped: Vec<&str> = skipped.filter_map(Value::as_str).collect();
        out.push_str(&format!("branch point: {} s", compared["seconds"]));
        if compared["warm"] == true {
            out.push_str(", warm");
        }
        if !skipped.is_empty() {
            out.push_str(&format!("; not run again there: {}", skipped.join(", ")));
        }
        out.push('\n');
    }
    for name in &verified.not_started {
        out.push_str(&format!("{name}: not started\n"));
    }
    for note in &verified.notes {
        out.push_str(&format!("note: {note}\n"));
    }
    for warning in &verified.warnings {
        out.push_str(&format!("warning: {warning}\n"));
    }
    for proposal in &verified.proposals {
        out.push_str(&format!("lint baseline: {proposal}\n"));
    }
    let verdict = match (verified.evidence["passed"] == true, trunk_red.is_empty()) {
        (true, true) => "passed".to_owned(),
        (true, false) => format!("passed; trunk red: {}", trunk_red.join(", ")),
        (false, _) => "failed".to_owned(),
    };
    let evidence = verified
        .path
        .as_ref()
        .map_or_else(|| "none".to_owned(), |path| path.display().to_string());
    out.push_str(&format!(
        "verified {} ({verdict}); evidence {evidence}\n",
        verified.evidence["tree"].as_str().unwrap_or_default(),
    ));
    out
}

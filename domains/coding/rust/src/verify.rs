//! `fgos coding verify`: run the checks of the land moment (`crate::checks`) in the branch worktree, group by group,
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
//! Each check gets the verify command contract (`fgos_host_runtime::verify_contract`): the merge base, a file of the
//! changed paths, and a report file. An inherited report is left to the checks, so their counts reach the caller's
//! harness, which alone judges them.

use crate::branch_point::{BuildEnv, Place};
use crate::checks::{is_pack_tests, Ladder};
use crate::reuse::{standing, Policy, ReusePorts};
use crate::settings::checks_digest;
use crate::test::changes::{collect_range, commit_and_tree, head_and_merge_base, status_clean};
use crate::test::run::{interrupted, ChildSpec, Refusal};
use fgos_host_runtime::child_env::ONLY_TESTS_VAR;
use fgos_host_runtime::verify_contract::{
    BASE_ENV, BRANCH_SCOPE, CHANGED_FILES_ENV, REPORT_ENV, SCOPE_ENV, WAIT_FILE_ENV,
};
use fgos_run_supervisor::ticket_progress::HEAD_TICKET_PROGRESS_ENV;
use fgos_session_host::release::{
    failing_tests, has_unnamed_failure, mark_origins, CheckPorts, CheckResult, CheckoutPorts,
    Origin, RunOptions,
};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Where the evidence lives, relative to the main checkout.
pub const EVIDENCE_DIR: &str = ".fgos/runtime/coding/verify";
/// Set on every check: a verify run inside a check is a nested call and is refused.
pub const DEPTH_ENV: &str = "FGOS_CODING_VERIFY_DEPTH";
/// How many dirty paths a refusal names.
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
    /// What to run, with the advice and warnings to print with the answer (never part of the evidence).
    pub ladder: &'a Ladder,
    /// The digest of the test policy the `tests` check runs under.
    pub tests_digest: &'a str,
    /// The build variables the branch-point run overrides.
    pub build_env: &'a BuildEnv,
    /// What reusing an earlier green check reads; `None` runs every check.
    pub reuse: Option<&'a ReusePorts<'a>>,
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
    pub path: PathBuf,
}

/// The files the checks of one verify are handed, outside the tree under test and removed with it.
struct Offer {
    dir: PathBuf,
    env: Vec<(String, String)>,
}

impl Offer {
    /// A directory or file that cannot be made leaves its variable empty.
    fn new(root: &Path, merge_base: &str, head: &str) -> Self {
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "fgos-coding-verify-env-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let made = std::fs::create_dir_all(&dir).is_ok();
        let text = |p: &Path| p.to_string_lossy().into_owned();
        // The tree is clean, so the committed range is every change.
        let list = dir.join("changed-files");
        let listed = collect_range(root, merge_base, head).is_ok_and(|changes| {
            let mut paths: Vec<String> = changes.into_iter().map(|c| c.path).collect();
            paths.sort();
            paths.dedup();
            std::fs::write(&list, paths.join("\n") + "\n").is_ok()
        });
        let mut env = vec![
            (SCOPE_ENV.to_owned(), BRANCH_SCOPE.to_owned()),
            (BASE_ENV.to_owned(), merge_base.to_owned()),
            (
                CHANGED_FILES_ENV.to_owned(),
                if listed { text(&list) } else { String::new() },
            ),
        ];
        if std::env::var_os(REPORT_ENV).is_none() && made {
            env.push((REPORT_ENV.to_owned(), text(&dir.join("report"))));
        }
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

/// Runs one check with its output also appended to `log`, where its failing test names are read.
fn spawn_logged(ports: &VerifyPorts<'_>, mut spec: ChildSpec, log: &Path) -> i32 {
    let (out, err) = (log.with_extension("out"), log.with_extension("err"));
    spec.stdout_copy = Some(out.clone());
    spec.stderr_copy = Some(err.clone());
    let exit = (ports.spawn)(&spec);
    for copy in [out, err] {
        let (Ok(mut from), Ok(mut to)) = (
            std::fs::File::open(&copy),
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log),
        ) else {
            continue;
        };
        let _ = std::io::copy(&mut from, &mut to);
        // The next line never runs into an unfinished one.
        let _ = std::io::Write::write_all(&mut to, b"\n");
        let _ = std::fs::remove_file(&copy);
    }
    exit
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
    log: PathBuf,
    report: String,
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

    fn log_len(&self) -> u64 {
        std::fs::metadata(&self.log).map_or(0, |meta| meta.len())
    }

    fn log_reader(&self, from: u64) -> Option<Box<dyn std::io::BufRead>> {
        use std::io::{Seek, SeekFrom};
        let mut file = std::fs::File::open(&self.log).ok()?;
        file.seek(SeekFrom::Start(from)).ok()?;
        Some(Box::new(std::io::BufReader::new(file)))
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

    fn run(&self, argv: &[String], dir: &Path, only_tests: &[String]) -> Result<i32, String> {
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
        env.push((REPORT_ENV.to_owned(), self.report.clone()));
        if !only_tests.is_empty() {
            env.push((ONLY_TESTS_VAR.to_owned(), json!(only_tests).to_string()));
        }
        Ok(spawn_logged(
            self.ports,
            ChildSpec {
                program: argv[0].clone(),
                args: argv[1..].to_vec(),
                env,
                cwd: dir.to_path_buf(),
                scrub: false,
                stdout_copy: None,
                stderr_copy: None,
                stdout_to_stderr: self.checks_to_stderr,
            },
            &self.log,
        ))
    }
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
    let dirty = status_clean(input.root).map_err(|why| refusal("verify-tree-dirty", why))?;
    if !dirty.is_empty() {
        return Err(dirty_refusal(
            "verify-tree-dirty",
            "the worktree is not its HEAD; commit or remove",
            &dirty,
        ));
    }
    let (_, tree) = commit_and_tree(input.root, "HEAD")
        .map_err(|why| refusal("verify-base-unresolvable", why))?;
    let offer = Offer::new(input.root, &merge_base, &head);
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
        log: offer.dir.join("branch-point.log"),
        report: offer
            .dir
            .join("branch-point-report")
            .to_string_lossy()
            .into_owned(),
    };
    let tip_log = offer.dir.join("tip.log");
    let mut ran: Vec<Value> = Vec::new();
    let mut not_started: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut passed = true;
    let checks_digest = checks_digest(&input.ladder.groups);
    let evidence_dir = input.main.join(EVIDENCE_DIR);
    let policy = Policy {
        moment: input.moment,
        checks_digest: &checks_digest,
        tests_digest: input.tests_digest,
        merge_base: &merge_base,
        head: &head,
    };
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
            let tests = input.reuse.is_some() && is_pack_tests(check);
            let earlier = input.reuse.and_then(|reuse| {
                standing(&evidence_dir, input.root, &policy, reuse, check, tests)
            });
            if let Some(earlier) = earlier {
                ran.push(
                    json!({"name": check.name, "argv": argv, "exit": 0, "seconds": 0,
                    "reused": earlier}),
                );
                results.push(CheckResult {
                    argv,
                    exit: Some(0),
                    error: None,
                    log: None,
                    failing: Vec::new(),
                    unnamed: false,
                    origin: None,
                });
                continue;
            }
            // Read before the run: the tree is clean, so the run selects the same.
            let selection = input
                .reuse
                .filter(|_| tests)
                .and_then(|reuse| (reuse.branch)(&merge_base));
            let from = std::fs::metadata(&tip_log).map_or(0, |meta| meta.len());
            let started = Instant::now();
            let exit = spawn_logged(
                ports,
                ChildSpec {
                    program: argv[0].clone(),
                    args: argv[1..].to_vec(),
                    env: env.clone(),
                    cwd: input.root.to_path_buf(),
                    scrub: false,
                    stdout_copy: None,
                    stderr_copy: None,
                    stdout_to_stderr: ports.checks_to_stderr,
                },
                &tip_log,
            );
            let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
            let mut entry =
                json!({"name": check.name, "argv": argv, "exit": exit, "seconds": seconds});
            if let Some(selection) = selection {
                entry["selection"] = selection.to_json();
            }
            ran.push(entry);
            let output = || {
                use std::io::{Seek, SeekFrom};
                std::fs::File::open(&tip_log)
                    .and_then(|mut file| file.seek(SeekFrom::Start(from)).map(|_| file))
                    .map(std::io::BufReader::new)
            };
            let (failing, unnamed) = if exit == 0 {
                (Vec::new(), false)
            } else {
                (
                    output().map(failing_tests).unwrap_or_default(),
                    output().is_ok_and(has_unnamed_failure),
                )
            };
            results.push(CheckResult {
                argv,
                exit: Some(exit),
                error: None,
                log: None,
                failing,
                unnamed,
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
            &head,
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
                if !result.failing.is_empty() {
                    entry["failing"] = json!(result.failing);
                }
                passed &= origin == Origin::Inherited;
            }
        }
    }
    if let Some(code) = interrupted() {
        return Err(refusal(
            "verify-interrupted",
            format!("a signal ended the checks (exit {code}); no evidence written"),
        ));
    }
    let after = head_and_merge_base(input.root, input.base).map(|(head, _)| head);
    let dirty_after = status_clean(input.root).unwrap_or_else(|why| vec![why]);
    if after.as_deref() != Ok(head.as_str()) || !dirty_after.is_empty() {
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
    if let Some(reuse) = input.reuse {
        evidence["environment"] = json!(reuse.environment);
        evidence["release"] = json!(reuse.release);
    }
    if let Some((seconds, skipped)) = branch_point {
        let seconds = (seconds * 1000.0).round() / 1000.0;
        let warm = point.warm.get() == Some(true);
        evidence["branchPoint"] = json!({"seconds": seconds, "skipped": skipped, "warm": warm});
        notes.extend(point.notes.take());
    }
    let dir = evidence_dir.join(&tree);
    let name = format!("{merge_base}-{}.json", &checks_digest[..12]);
    std::fs::create_dir_all(&dir).map_err(|e| {
        refusal(
            "verify-evidence-unwritable",
            format!("{}: {e}", dir.display()),
        )
    })?;
    fgos_durable_file::replace_durably_with_mode(
        &dir,
        &name,
        format!("{evidence}\n").as_bytes(),
        0o644,
    )
    .map_err(|e| {
        refusal(
            "verify-evidence-unwritable",
            format!("{}: {e:?}", dir.display()),
        )
    })?;
    Ok(Verified {
        evidence,
        proposals: input.ladder.proposals.clone(),
        warnings: input.ladder.warnings.clone(),
        not_started,
        notes,
        path: dir.join(name),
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
        if let Some(earlier) = check["reused"].as_str() {
            out.push_str(&format!(" -- reused: green in {earlier}"));
        }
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
    out.push_str(&format!(
        "verified {} ({verdict}); evidence {}\n",
        verified.evidence["tree"].as_str().unwrap_or_default(),
        verified.path.display()
    ));
    out
}

//! `fgos coding verify`: run the checks of the land moment (`crate::checks`) in the branch worktree, group by group,
//! with no shell, and record evidence keyed by the tree they ran on: the tree, HEAD, the base and its merge base, the
//! digests of the check and test policy, and each check's exit and time. Every check of a group runs; a group with a
//! red check ends the run, and the answer names what did not start.
//!
//! The evidence file is `<main checkout>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest[..12]>.json`:
//! a run against another base or another policy never replaces an earlier record of the same tree. A tree that is
//! not clean, or that a check changes, has no evidence; a verify started by one of its own checks is refused.
//!
//! Each check gets the verify command contract (`fgos_host_runtime::verify_contract`): the merge base, a file of the
//! changed paths, and a report file. An inherited report is left to the checks, so their counts reach the caller's
//! harness, which alone judges them.

use crate::checks::Ladder;
use crate::settings::checks_digest;
use crate::test::changes::{collect_range, commit_and_tree, head_and_merge_base, status_clean};
use crate::test::run::{interrupted, ChildSpec, Refusal};
use fgos_host_runtime::verify_contract::{BASE_ENV, CHANGED_FILES_ENV, REPORT_ENV};
use serde_json::{json, Value};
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
}

/// What a verify was asked.
pub struct VerifyInput<'a> {
    /// The branch worktree the checks run in.
    pub root: &'a Path,
    /// The main checkout whose runtime holds the evidence.
    pub main: &'a Path,
    pub base: &'a str,
    /// What to run, with the advice and warnings to print with the answer (never part of the evidence).
    pub ladder: &'a Ladder,
    /// The digest of the test policy the `tests` check runs under.
    pub tests_digest: &'a str,
}

/// A recorded verify: its evidence and where it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Verified {
    pub evidence: Value,
    /// Advice from the default order's toolchains, empty when the project wrote its own.
    pub proposals: Vec<String>,
    /// What the project's configuration leaves out.
    pub warnings: Vec<String>,
    /// The checks of the groups after the red one, in order.
    pub not_started: Vec<String>,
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
            (BASE_ENV.to_owned(), merge_base.to_owned()),
            (
                CHANGED_FILES_ENV.to_owned(),
                if listed { text(&list) } else { String::new() },
            ),
        ];
        if std::env::var_os(REPORT_ENV).is_none() && made {
            env.push((REPORT_ENV.to_owned(), text(&dir.join("report"))));
        }
        Offer { dir, env }
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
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
    let mut ran: Vec<Value> = Vec::new();
    let mut not_started: Vec<String> = Vec::new();
    let mut passed = true;
    for group in &input.ladder.groups {
        let green_so_far = passed;
        for check in group {
            if !green_so_far || interrupted().is_some() {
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
            let started = Instant::now();
            let exit = (ports.spawn)(&ChildSpec {
                program: argv[0].clone(),
                args: argv[1..].to_vec(),
                env: env.clone(),
                cwd: input.root.to_path_buf(),
                scrub: false,
                stdout_copy: None,
                stderr_copy: None,
                stdout_to_stderr: ports.checks_to_stderr,
            });
            let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
            ran.push(json!({"name": check.name, "argv": argv, "exit": exit, "seconds": seconds}));
            passed &= exit == 0;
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
    let checks_digest = checks_digest(&input.ladder.groups);
    let evidence = json!({
        "v": 1,
        "tree": tree,
        "head": head,
        "base": input.base,
        "mergeBase": merge_base,
        "checksDigest": checks_digest,
        "testsDigest": input.tests_digest,
        "at": (ports.now)(),
        "passed": passed,
        "checks": ran,
    });
    let dir = input.main.join(EVIDENCE_DIR).join(&tree);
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
        path: dir.join(name),
    })
}

/// The answer as text: one line per check run, then the verdict.
pub fn render_text(verified: &Verified) -> String {
    let mut out = String::new();
    for check in verified.evidence["checks"].as_array().into_iter().flatten() {
        out.push_str(&format!(
            "{}: exit {} ({} s)\n",
            check["name"].as_str().unwrap_or_default(),
            check["exit"],
            check["seconds"]
        ));
    }
    for name in &verified.not_started {
        out.push_str(&format!("{name}: not started\n"));
    }
    for warning in &verified.warnings {
        out.push_str(&format!("warning: {warning}\n"));
    }
    for proposal in &verified.proposals {
        out.push_str(&format!("lint baseline: {proposal}\n"));
    }
    out.push_str(&format!(
        "verified {} ({}); evidence {}\n",
        verified.evidence["tree"].as_str().unwrap_or_default(),
        if verified.evidence["passed"] == true {
            "passed"
        } else {
            "failed"
        },
        verified.path.display()
    ));
    out
}

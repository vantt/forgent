//! `fgos coding verify`: run the project's declared checks (`verify.checks`) in the branch worktree, in order, with no
//! shell, stopping at the first that fails, and record evidence keyed by the tree they ran on: the tree, HEAD, the
//! base and its merge base, the digests of the check and test policy, and each check's exit and time.
//!
//! The evidence file is `<main checkout>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest[..12]>.json`:
//! a run against another base or another policy never replaces an earlier record of the same tree. A tree that is
//! not clean, or that a check changes, has no evidence; a verify started by one of its own checks is refused.
//!
//! With no `verify.checks` the checks are the default ladder of the project's toolchains (D-ADR0099), and the
//! toolchains' lint proposals ride along as advice; with neither, `verify-checks-undeclared`.

use crate::settings::{checks_digest, VerifyCheck};
use crate::test::changes::{commit_and_tree, head_and_merge_base, status_clean};
use crate::test::run::{interrupted, ChildSpec, Refusal};
use crate::test::toolchain::{project_languages, toolchains};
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
    pub checks: &'a [VerifyCheck],
    /// Advice to print with the answer (never part of the evidence).
    pub proposals: &'a [String],
    /// The digest of the test policy the `tests` check runs under.
    pub tests_digest: &'a str,
}

/// A recorded verify: its evidence and where it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Verified {
    pub evidence: Value,
    /// Advice from the default ladder's toolchains, empty when the project declared its checks.
    pub proposals: Vec<String>,
    pub path: PathBuf,
}

/// The checks a verify runs and the advice that goes with them.
#[derive(Debug, Default, PartialEq)]
pub struct Ladder {
    pub checks: Vec<VerifyCheck>,
    pub proposals: Vec<String>,
}

/// The declared checks, or when there are none the default checks of the project's toolchains in toolchain order,
/// with their lint proposals. Nothing is written into the project.
pub fn ladder(root: &Path, declared: Vec<VerifyCheck>) -> Result<Ladder, String> {
    if !declared.is_empty() {
        return Ok(Ladder {
            checks: declared,
            proposals: Vec::new(),
        });
    }
    let tcs = toolchains(&project_languages(root)?);
    Ok(Ladder {
        checks: tcs.iter().flat_map(|t| t.default_checks()).collect(),
        proposals: tcs.iter().filter_map(|t| t.lint_proposal(root)).collect(),
    })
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
    if input.checks.is_empty() {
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
    let mut ran: Vec<Value> = Vec::new();
    let mut passed = true;
    for check in input.checks {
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
            env: vec![(DEPTH_ENV.to_owned(), "1".to_owned())],
            cwd: input.root.to_path_buf(),
            scrub: false,
            stdout_copy: None,
            stderr_copy: None,
            stdout_to_stderr: ports.checks_to_stderr,
        });
        let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
        ran.push(json!({"name": check.name, "argv": argv, "exit": exit, "seconds": seconds}));
        if exit != 0 {
            passed = false;
            break;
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
    let checks_digest = checks_digest(input.checks);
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
        proposals: input.proposals.to_vec(),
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

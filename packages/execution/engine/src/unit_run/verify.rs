//! The verify command: what one run proves, and what a loop's `verify` hook is told.
//!
//! A verdict (the check ran and passed or found something) is its own outcome; a check that did not run to an
//! end (timed out, or could not start) proves nothing and runs again, so it is `infrastructure`.

use std::time::{Duration, Instant};

use fgos_host_runtime::verify_contract::{self, Report};
#[cfg(windows)]
use fgos_process::spawn::run_bounded_command;
use fgos_process::spawn::{run_bounded, Outcome};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const TAIL_LINES: usize = 20;
/// Byte bound of one stream's tail: it is stored in `unit-summary.json`, which readers refuse over 1 MiB.
const TAIL_BYTES: usize = 4096;

/// How a verify run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Findings,
    /// `timeout` or `not-run`.
    Infrastructure(&'static str),
}

/// What one verify run proves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    pub verdict: Verdict,
    pub status: Option<i32>,
    pub how: String,
    pub tail: String,
    pub duration_ms: u64,
    pub output_digest: String,
    /// The number of tests the command reported; `None` when it reported none.
    pub tests_run: Option<u64>,
}

/// The raw end of a command, whoever ran it (the custody borrow is the caller's wiring).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub passed: bool,
    pub status: Option<i32>,
    pub timed_out: bool,
    pub stdout: String,
    /// What the command wrote to stderr, or why it did not run.
    pub stderr: String,
}

/// The last lines of one stream, at most [`TAIL_BYTES`] of them.
fn tail_of(stream: &str) -> &str {
    let text = stream.trim();
    let from_line = text
        .rmatch_indices('\n')
        .nth(TAIL_LINES - 1)
        .map_or(0, |(at, _)| at + 1);
    let mut from = from_line.max(text.len().saturating_sub(TAIL_BYTES));
    while !text.is_char_boundary(from) {
        from += 1;
    }
    &text[from..]
}

/// Classify a finished command.
pub fn classify(ran: &Ran, timeout_ms: Option<u64>, duration_ms: u64) -> Verified {
    let how = if ran.timed_out {
        format!("timed out after {}ms", timeout_ms.unwrap_or(0))
    } else if let Some(status) = ran.status {
        format!("exited {status}")
    } else {
        "could not run".to_string()
    };
    // Each stream keeps its own tail: a test runner names its failures at the end of stdout, which a long
    // stderr would otherwise push out.
    let tail = [tail_of(&ran.stdout), tail_of(&ran.stderr)]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let digest = Sha256::new()
        .chain_update(ran.stdout.as_bytes())
        .chain_update(ran.stderr.as_bytes())
        .finalize();
    let verdict = if ran.passed {
        Verdict::Pass
    } else if ran.timed_out {
        Verdict::Infrastructure("timeout")
    } else if ran.status.is_none() {
        Verdict::Infrastructure("not-run")
    } else {
        Verdict::Findings
    };
    Verified {
        verdict,
        status: ran.status,
        how,
        tail,
        duration_ms,
        tests_run: None,
        output_digest: format!(
            "sha256:{}",
            digest
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        ),
    }
}

#[cfg(windows)]
fn run_shell(
    command: &str,
    env: &[(String, String)],
    cwd: &std::path::Path,
    timeout: Duration,
) -> std::io::Result<Outcome> {
    use std::os::windows::process::CommandExt;
    // `cmd` does not read the `\"` escaping that an ordinary argument gets, so the line is appended raw; `/S`
    // strips exactly the outer quotes and leaves the command's own as written.
    let mut shell = std::process::Command::new("cmd");
    shell
        .args(["/S", "/C"])
        .raw_arg(format!("\"{command}\""))
        .env_clear()
        .envs(env.iter().map(|(name, value)| (name, value)))
        .current_dir(cwd);
    run_bounded_command(shell, None, timeout, |_| ())
}

#[cfg(not(windows))]
fn run_shell(
    command: &str,
    env: &[(String, String)],
    cwd: &std::path::Path,
    timeout: Duration,
) -> std::io::Result<Outcome> {
    run_bounded("sh", ["-c", command], env, Some(cwd), None, timeout)
}

/// The whole environment, but not the parent ticket's progress path: a nested `fgos` verb the child runs must not
/// write the progress of the ticket that started this run.
fn child_env(contract: &[(String, String)]) -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(name, _)| {
            name != fgos_run_supervisor::head_request_names::HEAD_TICKET_PROGRESS_ENV
                && !verify_contract::ENV_NAMES.contains(&name.as_str())
        })
        .chain(contract.iter().cloned())
        .collect()
}

/// A bounded run's end, classified; `started` is when the child was asked for.
fn classified(started: Instant, outcome: std::io::Result<Outcome>, timeout: Duration) -> Verified {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let ran = match outcome {
        Ok(Outcome::Exited(out)) => Ran {
            passed: out.status.success(),
            status: out.status.code(),
            timed_out: false,
            stdout: text(&out.stdout),
            stderr: text(&out.stderr),
        },
        Ok(Outcome::TimedOut { stdout, stderr }) => Ran {
            passed: false,
            status: None,
            timed_out: true,
            stdout: text(&stdout),
            stderr: text(&stderr),
        },
        Err(error) => Ran {
            passed: false,
            status: None,
            timed_out: false,
            stdout: String::new(),
            stderr: error.to_string(),
        },
    };
    classify(
        &ran,
        u64::try_from(timeout.as_millis()).ok(),
        u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    )
}

/// What the command's report adds to its exit code: the count of tests that ran. A pass that reports zero tests,
/// or a report that cannot be read, is a finding; a command that reports nothing keeps its exit code's verdict.
pub fn with_report(mut verified: Verified, report: Report) -> Verified {
    let refused = match report {
        Report::Unreported => None,
        Report::Ran(count) => {
            verified.tests_run = Some(count);
            (count == 0).then(|| "0 tests ran, which proves nothing".to_owned())
        }
        Report::Invalid(line) => Some(format!("its test report is unreadable: {line}")),
    };
    if let Some(why) = refused.filter(|_| verified.verdict == Verdict::Pass) {
        verified.verdict = Verdict::Findings;
        verified.how = format!("{} but {why}", verified.how);
    }
    verified
}

/// `CARGO_TARGET_DIR` for a command run over the checkout at `cwd`, when that is a linked worktree: the worktree's own
/// workers directory. It goes after the inherited environment, so a caller's shared directory never makes one
/// worktree's check take another's artifacts for its own. `None` in a main checkout and outside a repository, which
/// keep what they inherit. A project without Cargo never reads it.
pub fn build_target_env(cwd: &std::path::Path) -> Option<(String, String)> {
    let repo = fgos_git::GitDriver::topology_at(cwd).ok()??;
    let real = |path: &std::path::Path| std::fs::canonicalize(path).ok();
    let tree = real(repo.work_tree()?)?;
    let main = real(repo.trusted_main_root())?;
    if tree == main {
        return None;
    }
    let worktrees = fgos_git::root_dir("worktrees", &main)?;
    let directories = fgos_convention::worktree_build_directories(&worktrees, &tree)?;
    Some((
        "CARGO_TARGET_DIR".to_owned(),
        directories.workers.to_string_lossy().into_owned(),
    ))
}

/// Run `command` in `cwd` through the platform shell with the `contract` variables of
/// [`fgos_host_runtime::verify_contract`], bounded by `timeout`, and classify it. Never fails: a command that
/// cannot start is `not-run`.
pub fn run_verify(
    command: &str,
    contract: &[(String, String)],
    cwd: &std::path::Path,
    timeout: Duration,
) -> Verified {
    let started = Instant::now();
    classified(
        started,
        run_shell(command, &child_env(contract), cwd, timeout),
        timeout,
    )
}

/// Run `argv` (a program and its arguments, never a shell string) in `cwd` through the process door, bounded by
/// `timeout`, and classify it as a verify run is classified: a tool's job runs here. Never fails: an empty argv or
/// a program that cannot start is `not-run`.
pub fn run_argv(argv: &[String], cwd: &std::path::Path, timeout: Duration) -> Verified {
    let started = Instant::now();
    let outcome = match argv.split_first() {
        Some((program, args)) => {
            let target: Vec<(String, String)> = build_target_env(cwd).into_iter().collect();
            run_bounded(program, args, &child_env(&target), Some(cwd), None, timeout)
        }
        None => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the job names no program",
        )),
    };
    classified(started, outcome, timeout)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// UTF-16 code unit order, the order the workflow side sorts subject paths in.
fn utf16_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

fn walk_subject_files(
    abs: &std::path::Path,
    rel: &str,
    out: &mut Vec<String>,
) -> std::io::Result<()> {
    let meta = match std::fs::symlink_metadata(abs) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if meta.is_dir() {
        if rel == ".fgos" || rel.ends_with("/.fgos") {
            return Ok(());
        }
        let mut names: Vec<String> = std::fs::read_dir(abs)?
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<Result<_, _>>()?;
        names.sort_by(|a, b| utf16_order(a, b));
        for name in names {
            let child = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            walk_subject_files(&abs.join(&name), &child, out)?;
        }
    } else if meta.is_file() {
        out.push(rel.to_string());
    }
    Ok(())
}

/// The digest of the tree a delivery milestone's verify ran on: the files under the paths the Unit may write
/// (`.fgos` never counts; a path with nothing under it counts as empty), as `sha256:<hex>`. The same subject
/// rule as the workflow's `digestSubject({ tree })`. `None` when the scope is empty or names a pattern in the
/// middle of a path (no single subject) or a file cannot be read, so the digest stays unknown.
pub fn tested_tree_digest(write_scope: &[String], root: &std::path::Path) -> Option<String> {
    let mut paths: Vec<String> = write_scope
        .iter()
        .map(|w| {
            w.strip_suffix("/**")
                .or_else(|| w.strip_suffix("/*"))
                .unwrap_or(w)
                .to_string()
        })
        .collect();
    if paths.is_empty()
        || paths
            .iter()
            .any(|w| w.contains(['*', '?', '[', ']', '{', '}']))
    {
        return None;
    }
    paths.sort_by(|a, b| utf16_order(a, b));
    let mut entries: Vec<Value> = Vec::new();
    for entry in &paths {
        let mut found = Vec::new();
        walk_subject_files(&root.join(entry), entry.trim_end_matches('/'), &mut found).ok()?;
        for rel in &found {
            let bytes = std::fs::read(root.join(rel)).ok()?;
            entries.push(json!([rel, sha256_hex(&bytes)]));
        }
        if found.is_empty() {
            entries.push(json!([entry, Value::Null]));
        }
    }
    let text = serde_json::to_string(&entries).ok()?;
    Some(format!("sha256:{}", sha256_hex(text.as_bytes())))
}

/// The Execution outcome of a verify answer: a verdict is its own outcome, an infrastructure failure is
/// `execution-failure`, so a run that stops on it is rerun by `resume`.
pub fn outcome_of_verify(verified: &Verified) -> &'static str {
    match verified.verdict {
        Verdict::Pass => "pass",
        Verdict::Findings => "findings",
        Verdict::Infrastructure(_) => "execution-failure",
    }
}

/// What a verify answer tells a loop's `verify` hook: a pass; findings; or the infrastructure kind with the text
/// that says why.
pub fn answer_of_verify(verified: &Verified, subject: &str, command: &str) -> Value {
    if verified.verdict == Verdict::Pass {
        return json!({ "pass": true });
    }
    let tail = if verified.tail.is_empty() {
        String::new()
    } else {
        format!("\n{}", verified.tail)
    };
    let text = format!("{subject} {}: {command}{tail}", verified.how);
    match &verified.verdict {
        Verdict::Infrastructure(kind) => {
            json!({ "pass": false, "infrastructure": kind, "error": text })
        }
        _ => json!({ "pass": false, "findings": [text] }),
    }
}

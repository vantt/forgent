//! The landing use case behind `fgos land`: fetch, prepare a Land candidate under the target's
//! merge slot, gate, push the candidate, then publish (fast-forward local main).
//!
//! All Git goes through the `fgos-git` ports. This module merges, takes its gates and regeneration
//! from values its caller reads from project config, checks a branch against the caller's plan
//! footprint, and never invents a lock, a writer identity or an operation id.
//!
//! Trust boundary: gates and regeneration run through `sh -c` in the candidate worktree (or, for a
//! `paths` land, the main checkout), unconfined, as the owner, on branch code. Review is the
//! control: a lead lands only a phase its reviewer passed, and the commands come from the trusted
//! main checkout's config. Confined gates are not built here.
// LandRefusal is the public by-value error every land caller and test matches on, and refusals are rare, so boxing it buys nothing.
#![allow(clippy::result_large_err)]
use crate::pending::{PendingFile, PendingPlan, PendingWiden};
use crate::portfolio::text_with_pending;
use fgos_git::{
    wal, Checkout, CommitRequest, DiffScope, DiffSides, GitDriver, HeadFact, Ignored, Inspect,
    InspectCursor, LandCandidate, LandEvidence, LandFile, LandRequest, ObjectType, Oid,
    OperationError, ReadObject, RefMapping, RefName, RefValue, Remote, RemoteGrant, RepoHandle,
    ResolveRepo, ResultCode, Submodules, TrunkFact, TrunkSource, Untracked, LAND_CARGO_TARGET,
};
use fgos_holder_lock::BorrowedHandle;
use sha2::{Digest, Sha256};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Failed fetch/push retries after the first attempt before `land-retries-exhausted`.
const MAX_RETRIES: u32 = 3;
/// How long a branch land keeps retrying after lost races, from its first attempt; `MAX_RETRIES` and
/// `MAX_REREADS` keep their meaning inside it.
const RETRY_BUDGET: Duration = Duration::from_secs(15 * 60);
/// Reads of a moved target by the slot-first attempt, which spends no retry.
const MAX_REREADS: u32 = 16;
/// Bytes of a failing command's output kept in a refusal.
const TAIL_BYTES: usize = 4096;
/// Lines of a failing command's output that name a failure, kept in a refusal.
const FAILURE_LINES: usize = 25;
/// Longest kept line, and the most of a log's end scanned for failure lines.
const LINE_BYTES: usize = 300;
const SCAN_BYTES: u64 = 4 * 1024 * 1024;
/// The most of a failed command's output a log keeps (its end).
const LOG_BYTES: u64 = 8 * 1024 * 1024;
/// Largest object (commit, tree or declared file) read while preparing a land.
const OBJECT_LIMIT: usize = 32 * 1024 * 1024;

/// One land request. Exactly one of `branch` and `paths` is set.
#[derive(Debug, Clone, Default)]
pub struct LandCommand {
    pub branch: Option<String>,
    pub paths: Option<Vec<String>>,
    /// Test paths given to a gate that uses `{tests}`. Each one must be a relative path inside the
    /// candidate (`land-test-unknown`) and a file every `{tests}` gate's own runner accepts
    /// (`land-test-unrunnable`), both judged before any gate runs.
    ///
    /// Gates also support the `{plans}` placeholder, rendered as `--plan '<dir>'` pairs for
    /// qualifying plan directories (a directory under `plans/` containing a `plan.md` with a changed
    /// path under it, excluding `plans/backlog`, `plans/discussions`, `plans/reports` and
    /// `plans/handoffs`). A gate whose run text contains `{plans}` is skipped when the qualifying
    /// plan-dir set is empty.
    ///
    /// Gates also support `{base}`, the trunk commit the candidate is built on (the target tip the
    /// land merges onto, for a branch land and a paths land alike), shell-quoted. A gate may print a
    /// line starting with `land-report: `; those lines are collected in order into
    /// `LandOutcome.gate_reports`.
    pub tests: Vec<String>,
    /// The caller's plan footprint, given for a lead. Judges only what a branch carries
    /// (`land-outside-footprint`, not the main-checkout dirty scope); a paths land may not change
    /// the `footprint` of any `plan.md` it commits (`footprint-change-refused`).
    pub footprint: Option<Vec<String>>,
    /// Target branch name; absent resolves the project trunk.
    pub target: Option<String>,
    pub message: String,
    pub squash: bool,
    /// The pending footprint widens of every plan, as the host read them before the land. A branch land that
    /// changes anything under a plan's directory, or a paths land that names its `plan.md` (or the directory),
    /// writes that plan's widens into its `plan.md` in the same commit and names the settled ones in its
    /// outcome; the caller clears them once the land is published.
    pub pending_widens: Vec<PendingPlan>,
}

/// What one land did with the pending widens: the ones it applied to a `plan.md` (the footprint guard allows
/// exactly these), the ones it settled (applied plus dropped, for the caller to clear) and why some were dropped.
#[derive(Default)]
struct WidenLedger {
    applied: Vec<PendingPlan>,
    settled: Vec<PendingPlan>,
    dropped: Vec<String>,
    /// The pending portfolio files this land carried: settled with the widens, cleared by the caller after publish.
    files: Vec<PendingFile>,
    /// What the checkpoint rendered, for the caller to record once the land is published.
    rendered: Vec<RenderedBlob>,
    /// The store writes the checkpoint deferred to the publish.
    deferred: Vec<String>,
}

impl WidenLedger {
    fn settle(
        &mut self,
        plan: &PendingPlan,
        applied: Vec<PendingWiden>,
        refused: &[(PendingWiden, &'static str)],
    ) {
        let mut widens = applied.clone();
        for (widen, code) in refused {
            self.dropped
                .push(format!("{} phase {}: {code}", plan.dir, widen.phase));
            widens.push(widen.clone());
        }
        self.applied.push(PendingPlan {
            dir: plan.dir.clone(),
            widens: applied,
        });
        self.settled.push(PendingPlan {
            dir: plan.dir.clone(),
            widens,
        });
    }
}

/// `-p <package>` for each crate owning a changed `.rs` or `Cargo.toml` file, sorted and deduplicated.
/// The package name is read from the nearest `Cargo.toml` above the file (inside `root`), never guessed
/// from the path; a file with no such manifest, or a manifest with no package name, names no crate.
/// A crate the root manifest lists under `exclude` is not a workspace package, so `-p` cannot name it.
fn changed_crates(root: &Path, changed: &[String]) -> Vec<String> {
    let excluded = excluded_workspace_paths(root);
    let mut names = BTreeSet::new();
    for path in changed {
        if !(path.ends_with(".rs") || path.ends_with("Cargo.toml")) {
            continue;
        }
        let mut dir = Path::new(path).parent();
        while let Some(d) = dir {
            let manifest = root.join(d).join("Cargo.toml");
            if manifest.is_file() {
                if !excluded.iter().any(|e| d.starts_with(e)) {
                    if let Some(name) = std::fs::read_to_string(&manifest)
                        .ok()
                        .and_then(|t| package_name(&t))
                    {
                        names.insert(name);
                    }
                }
                break;
            }
            dir = d.parent();
        }
    }
    names
        .into_iter()
        .map(|n| format!("-p {}", shell_quote(&n)))
        .collect()
}

/// The paths the root manifest lists in its `exclude` array, relative to `root`.
fn excluded_workspace_paths(root: &Path) -> Vec<PathBuf> {
    let Ok(text) = std::fs::read_to_string(root.join("Cargo.toml")) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if !inside {
            match line.strip_prefix("exclude") {
                Some(rest) if rest.trim_start().starts_with('=') => inside = true,
                _ => continue,
            }
        }
        for part in line.split('"').skip(1).step_by(2) {
            paths.push(PathBuf::from(part));
        }
        if line.contains(']') {
            inside = false;
        }
    }
    paths
}

/// The `name` key of the `[package]` table of a manifest.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "name" {
                    let value = value.split('#').next()?.trim();
                    return Some(value.trim_matches(|c| c == '"' || c == '\'').to_string());
                }
            }
        }
    }
    None
}

/// The program a gate command runs and its argument words: the first word after any leading
/// `VAR=value` assignments and a leading `env`, with the directory and `.exe` stripped, together
/// with the remaining words of the command. `None` when the command names no word at all.
fn gate_program(run: &str) -> Option<(String, Vec<&str>)> {
    let is_assignment = |word: &str| match word.split_once('=') {
        Some((name, _)) => {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        }
        None => false,
    };
    let mut words = run.split_whitespace();
    let mut program = words.next()?;
    while program == "env" || is_assignment(program) {
        program = words.next()?;
    }
    let unquoted = program.trim_matches('\'').trim_matches('"');
    let name = Path::new(unquoted).file_name()?.to_str()?;
    Some((
        name.strip_suffix(".exe").unwrap_or(name).to_owned(),
        words.collect(),
    ))
}

/// The test-file suffixes a runner program accepts, read from the gate's own command instead of a
/// list kept anywhere else: `node` runs `.mjs`, `.js`, `.cjs`, `.ts`, `.mts` and `.cts` modules
/// (Node 22.18+/23.6+ native type stripping). A `node` command carrying a loader flag (`--import`,
/// `--loader`, `--experimental-loader`, `-r`, `--require`, in `=value` or separate-value form), or
/// any program this door does not know, names no rule, so its test paths are only checked for
/// existence.
fn program_test_suffixes(program: &str, args: &[&str]) -> Option<&'static [&'static str]> {
    const NODE_LOADER_FLAGS: &[&str] = &[
        "--import",
        "--loader",
        "--experimental-loader",
        "-r",
        "--require",
    ];
    match program {
        "node" => {
            let has_loader = args
                .iter()
                .map(|w| w.trim_matches('\'').trim_matches('"'))
                .take_while(|w| *w != "--")
                .any(|w| {
                    NODE_LOADER_FLAGS.iter().any(|flag| {
                        w.strip_prefix(flag)
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
                    })
                });
            if has_loader {
                None
            } else {
                Some(&[".mjs", ".js", ".cjs", ".ts", ".mts", ".cts"])
            }
        }
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub struct Gate {
    /// Command line to run. Supports `{tests}`, `{plans}` (`--plan '<dir>'` pairs), `{crates}`
    /// (`-p <package>` for each crate a changed `.rs` or `Cargo.toml` belongs to) and `{base}` (the
    /// trunk commit the candidate is built on); a gate using `{plans}` or `{crates}` is skipped
    /// when that list is empty. A gate's output line starting with `land-report: ` is returned in
    /// the land outcome.
    pub run: String,
    /// Path globs; empty means the gate always runs.
    pub when: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Regenerate {
    pub run: String,
    pub files: Vec<String>,
    /// Path globs; empty means the regeneration always runs.
    pub when: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct LandConfig {
    pub gates: Vec<Gate>,
    pub regenerate: Option<Regenerate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptWorktree {
    pub path: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandOutcome {
    pub main_sha: String,
    pub landed_paths: Vec<String>,
    pub retries: u32,
    pub gates_run: Vec<String>,
    /// The text after `land-report: ` of every gate output line that starts with it, in gate order.
    pub gate_reports: Vec<String>,
    pub worktrees_removed: Vec<String>,
    pub worktrees_kept: Vec<KeptWorktree>,
    pub worktree_list_error: Option<String>,
    /// Set when the land delivered but its push record stayed open; names the record and the
    /// recovery verb. The land itself is not failed.
    pub push_record_warning: Option<String>,
    /// Set when the land published but the main checkout did not end equal to the landed commit; names
    /// the repair verb. The land itself is not failed.
    pub checkout_warning: Option<String>,
    /// What the closing free of earlier lands' finished candidates did, when it freed or kept any or could
    /// not run. Never a refusal.
    pub retained_note: Option<String>,
    /// Set when the landed branch was fully merged and the door deleted it: the branch and the tip it
    /// had, so it can be recreated from that tip.
    pub branch_deleted: Option<String>,
    /// Set when the landed branch was left in place and why (commits not on the target, or the delete
    /// was refused). Never a refusal.
    pub branch_kept: Option<String>,
    /// The pending widens this land wrote into a `plan.md` (or found nothing left to write for): settled, so the
    /// caller clears them after the publish this outcome reports.
    pub widens_settled: Vec<PendingPlan>,
    /// Pending widens a `plan.md` could not take any more (`<plan> phase <id>: <code>`); settled with the rest.
    pub widens_dropped: Vec<String>,
    /// The pending portfolio files (a new row's file) this land carried into its commit: settled like the widens, so
    /// the caller clears exactly these after the publish this outcome reports. A refused or lost-race land has no
    /// outcome and so clears none.
    pub files_settled: Vec<PendingFile>,
    /// The blobs the checkpoint render wrote, for the caller to record as the last render once published.
    pub checkpoint_rendered: Vec<RenderedBlob>,
    /// The store writes the checkpoint deferred to the publish (opaque; replayed by the checkpoint's `settle`).
    pub checkpoint_deferred: Vec<String>,
    /// Set when the land published but settling its checkpoint (clearing pending files, replaying deferred store
    /// writes, recording the renders) failed; the next land's checkpoint renders from the store again.
    pub checkpoint_warning: Option<String>,
    /// Milliseconds the target's merge slot was held by the attempt that delivered: from each `prepare_land`
    /// that returned to the matching release, summed, so a re-prepare's gap (slot released) is not counted.
    /// A paths land holds the slot from its take to its end.
    pub slot_held_ms: u64,
    /// Milliseconds spent waiting for the target's merge slot, summed over the attempts: from asking for it to
    /// holding it (a branch land's ask includes the prepare's own setup before the slot is taken).
    pub slot_wait_ms: u64,
    /// Milliseconds from the merge slot's release to the end of the land call: the closing work of a delivered
    /// land (candidate and worktree removal, branch deletion, freeing earlier candidates).
    pub tail_ms: u64,
    /// Milliseconds each gate in `gates_run` took, in the same order.
    pub gate_ms: Vec<u64>,
    /// Where `tail_ms` went, in the order the steps ran; the steps are disjoint, so they sum to at most `tail_ms`.
    pub tail_steps: Vec<TailStep>,
    /// Where the time went before the merge slot was held, in run order (`sync`, `candidate`, `door-files`,
    /// `regenerate`, `gate:<command>`, `slot-wait`); the steps are disjoint, so they sum to at most the land's duration.
    pub outside_steps: Vec<TailStep>,
    /// The gates of `gates_run` that were not run again: an earlier attempt passed them on a trunk that moved only
    /// outside their `when`.
    pub gates_reused: Vec<String>,
    /// The gates this land ran under the merge slot, each with its milliseconds (a gate run outside it is an
    /// `outside_steps` entry), so every gate run of a delivered land is counted once.
    pub gates_slotted: Vec<TailStep>,
    /// Entries the land journal scan of the closing step read.
    pub journal_entries: u64,
    /// The machine's 1-minute load average at the slot's release, in hundredths.
    pub load_1m_centi: Option<u64>,
}

/// One timed step of the work after a land's merge slot is released.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailStep {
    pub name: String,
    pub ms: u64,
}

fn open_push_warning(push_id: &str, cause: &str) -> String {
    format!(
        "the land is delivered, but its push record {push_id} stayed open ({cause}); \
         run `fgos git recover` to settle it"
    )
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct LandRefusal {
    pub code: String,
    pub detail: String,
    /// The full output of the gate or regeneration that failed, when one ran.
    pub gate_log: Option<PathBuf>,
    /// Trouble releasing the door's own scratch after this refusal. Secondary: `code` and `detail`
    /// always name the primary refusal.
    pub cleanup_note: Option<String>,
    /// Git's own Busy class: the refusal came from a held lock or a live writer's pending operation, and the same
    /// request may succeed later.
    pub retryable: bool,
    /// The backlog items the index builder refused, each with the rule it broke; empty when the refusal names none.
    pub items: Vec<RefusedItem>,
    /// The index builder refused because a committed row itself is invalid (not because the portfolio was unreadable).
    pub row_invalid: bool,
}

/// One backlog item a refusal names and the rule it broke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedItem {
    pub item: String,
    pub rule: String,
}

/// Why the backlog index could not be generated: the prose, whether a committed row itself is invalid
/// (a bad field or a duplicate id, as opposed to an unreadable portfolio), and the structured `{item, rule}` pairs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexError {
    pub detail: String,
    pub row_invalid: bool,
    pub items: Vec<RefusedItem>,
}

impl From<String> for IndexError {
    fn from(detail: String) -> Self {
        Self {
            detail,
            row_invalid: false,
            items: Vec::new(),
        }
    }
}

impl LandRefusal {
    /// The primary detail first, then the cleanup note when one exists.
    pub fn detail_with_note(&self) -> String {
        match &self.cleanup_note {
            Some(note) => format!("{}\ncleanup note: {note}", self.detail),
            None => self.detail.clone(),
        }
    }
}

fn refuse(code: &str, detail: impl Into<String>) -> LandRefusal {
    LandRefusal {
        code: code.into(),
        detail: detail.into(),
        gate_log: None,
        cleanup_note: None,
        retryable: false,
        items: Vec::new(),
        row_invalid: false,
    }
}

enum RegenErr {
    Command(LandRefusal),
    Other(LandRefusal),
}

fn refuse_unsettled_conflicts(paths: &[&str]) -> LandRefusal {
    refuse(
        "land-conflict-aborted",
        format!(
            "{}: merge the target into the branch, keep both sides' edits, regenerate, land again",
            paths.join(", ")
        ),
    )
}

fn conflict_command_refusal(paths: &[&str], err: LandRefusal) -> LandRefusal {
    LandRefusal {
        code: "land-conflict-aborted".into(),
        detail: format!(
            "{}: merge the target into the branch, keep both sides' edits, regenerate, land again\n{}",
            paths.join(", "),
            err.detail
        ),
        ..err
    }
}

/// The index builder's refusal as the land's: its prose as the detail, its `{item, rule}` pairs as the list.
fn index_refusal(why: IndexError) -> LandRefusal {
    LandRefusal {
        items: why.items,
        row_invalid: why.row_invalid,
        ..refuse("land-backlog-index-failed", why.detail)
    }
}

/// A Git refusal passes through with its own code; the diagnostic, the command and run time of a child that ran out
/// of time, and bounded stderr go to the detail.
/// The Land request of a branch land: the same for the unslotted gate candidate and the slotted one.
fn branch_request(
    command: &LandCommand,
    source: &Oid,
    target: &Oid,
    dest: &str,
    files: Vec<LandFile>,
) -> LandRequest {
    LandRequest {
        source: source.as_str().into(),
        target: target.as_str().into(),
        destination: dest.into(),
        message: command.message.clone(),
        squash: command.squash,
        // Git's dirty scope for a branch land is its commit diff alone; the plan footprint
        // judges what the branch carries (`land-outside-footprint`).
        footprint: None,
        subtree: None,
        files,
    }
}

fn at(step: &'static str) -> impl Fn(OperationError) -> LandRefusal {
    move |e| {
        let mut r = from_git(e);
        r.detail = format!("{step}: {}", r.detail);
        r
    }
}

fn from_git(e: OperationError) -> LandRefusal {
    let mut detail = e.cause.clone();
    if let Some(serde_json::Value::Object(map)) = e.detail.as_deref() {
        if let Some(d) = map.get("diagnostic").and_then(|d| d.as_str()) {
            detail = format!("{detail}: {d}");
        }
        // A Git child that ran out of time: which command, and how long it ran, so the answer needs no log.
        if let (Some(command), Some(ran)) = (
            map.get("command")
                .and_then(|c| c.as_str())
                .filter(|c| !c.is_empty()),
            map.get("steps")
                .and_then(|s| s.get("run_ms"))
                .and_then(|ms| ms.as_u64()),
        ) {
            detail = format!("{detail}: git {command} ran {ran} ms");
        }
    }
    if !e.stderr.is_empty() {
        detail = format!("{detail}: {}", tail(&e.stderr));
    }
    if e.cause == "land-recovery-required" || e.cause == "land-abandoned-writer-mismatch" {
        detail = format!("{detail}; run `fgos git recover`");
    }
    LandRefusal {
        code: e.cause,
        detail,
        gate_log: None,
        cleanup_note: None,
        retryable: e.retryable,
        items: Vec::new(),
        row_invalid: false,
    }
}

fn tail(bytes: &[u8]) -> String {
    let start = bytes.len().saturating_sub(TAIL_BYTES);
    String::from_utf8_lossy(&bytes[start..]).trim().to_string()
}

/// The one door for running a gate or regeneration command. Stdout and stderr both go to `output`;
/// `true` when the command succeeded.
pub trait CommandRunner {
    fn run(&self, cwd: &Path, command: &str, output: &File) -> std::io::Result<bool>;
}

/// Variables that bind a process to the session that started it; a gate must behave the same
/// whoever started the land, so the child never inherits them. The ticket progress path is one: a nested `fgos`
/// verb a gate runs must not write the land ticket's progress.
const SESSION_ENV: [&str; 5] = [
    "CLAUDE_CONFIG_DIR",
    "CLAUDE_PROJECT_DIR",
    "FGOS_HEAD_REQUEST_SOCKET",
    "FGOS_CONFINED",
    "FGOS_HEAD_TICKET_PROGRESS",
];

/// `sh -c` in `cwd` with the caller's environment minus the session-scoped variables.
pub struct ShellRunner;

impl CommandRunner for ShellRunner {
    fn run(&self, cwd: &Path, command: &str, output: &File) -> std::io::Result<bool> {
        let mut shell = Command::new("sh");
        for name in SESSION_ENV {
            shell.env_remove(name);
        }
        let status = shell
            .arg("-c")
            .arg(command)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::from(output.try_clone()?))
            .stderr(Stdio::from(output.try_clone()?))
            .status()?;
        Ok(status.success())
    }
}

/// Cut a log that outgrew `LOG_BYTES` down to its last `LOG_BYTES`.
fn keep_log_end(path: &Path) -> std::io::Result<()> {
    let len = std::fs::metadata(path)?.len();
    if len <= LOG_BYTES {
        return Ok(());
    }
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(len - LOG_BYTES))?;
    let mut kept = Vec::with_capacity(LOG_BYTES as usize);
    file.read_to_end(&mut kept)?;
    let trimmed = path.with_extension("log.trim");
    std::fs::write(&trimmed, kept)?;
    std::fs::rename(&trimmed, path)
}

fn is_failure_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('\u{2716}')
        || t.starts_with("not ok")
        || t.starts_with("\u{2139} fail")
        || t.starts_with("failures:")
        || t.starts_with("error[")
        || t.starts_with("error:")
        || (t.starts_with("test ") && t.ends_with("FAILED"))
        || t.contains("panicked at")
}

/// What to show of a failed command's log: the lines that name failures (the last
/// `FAILURE_LINES`), else the last `TAIL_BYTES`.
fn failure_digest(log: &Path) -> String {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut file = File::open(log)?;
        let len = file.metadata()?.len();
        file.seek(SeekFrom::Start(len.saturating_sub(SCAN_BYTES)))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    };
    let Ok(bytes) = read() else {
        return String::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut hits: Vec<String> = text
        .lines()
        .filter(|l| is_failure_line(l))
        .map(|l| l.trim().chars().take(LINE_BYTES).collect())
        .collect();
    if hits.is_empty() {
        return tail(&bytes);
    }
    hits.drain(..hits.len().saturating_sub(FAILURE_LINES));
    hits.join("\n")
}

/// The progress callback of a land: `(phase, gate, attempt)`.
pub type LandProgress<'a> = dyn Fn(&str, Option<&str>, u32) + 'a;

/// Optional observers of one land, passed beside the ports: a progress callback and a clock. Both default to
/// nothing, so a caller that wants neither calls `land`.
#[derive(Clone, Copy, Default)]
pub struct LandHooks<'a> {
    /// Called as `(phase, gate, attempt)` at each step the land reaches, so a caller can show where a land is.
    pub progress: Option<&'a LandProgress<'a>>,
    /// The land's clock for its retry budget; `None` reads the system clock.
    pub now: Option<&'a dyn Fn() -> Instant>,
}

/// What `land_with` answers: the land's result and the steps it timed outside the merge slot, which a refusal
/// carries as well as an outcome.
pub struct LandRun {
    pub result: Result<LandOutcome, LandRefusal>,
    pub outside_steps: Vec<TailStep>,
}

/// Everything the use case calls out to, supplied by the composition root.
pub struct LandPorts<'a> {
    pub git: &'a GitDriver,
    /// The main checkout handle.
    pub repo: &'a RepoHandle,
    pub remote: &'a RemoteGrant,
    /// Writer identity, resolved by the caller.
    pub writer: &'a str,
    /// A fresh operation id on every call.
    pub operation_id: &'a dyn Fn() -> String,
    pub runner: &'a dyn CommandRunner,
    /// The caller's positive proof that a writer session is gone and nothing live holds it. A land's
    /// catch-up settles a pending Land chain of a writer proven dead and goes on.
    pub writer_is_dead: &'a dyn Fn(&str) -> bool,
    /// Where a gate's full output is kept, one `<operation id>.log` per failed operation.
    pub log_dir: &'a Path,
    /// Bound on waiting for the main checkout during publish, which happens while the merge slot is
    /// already held: a land that has taken something waits no longer than this.
    pub wait_ms: u64,
    /// Bound on waiting for the target's merge slot where it is the first lock the land takes and
    /// nothing else is held: the slot a prepare, a paths land or a catch-up takes. A head's land
    /// passes `BUSY_CEILING_MS` here, because another land holds that slot through its own gates for
    /// minutes.
    pub slot_wait_ms: u64,
    /// With the port, every land that commits a path the index is built from (a row file, a plan, a
    /// discussion, or the index itself) writes the generated `plans/backlog.md` in the same commit, a
    /// paths land into the main checkout and a branch land into the merge result; a paths land that
    /// commits a plan turning `done` also marks the backlog items the plan cites as done. Without it
    /// the land never touches an item or the index.
    pub backlog_index: Option<BacklogPort<'a>>,
    /// With the port, after a successful branch land, the land door removes the worktree that has the
    /// landed branch checked out through this function, passing the worktree path and the landed target ref.
    pub worktree_removal: Option<&'a WorktreeRemovalFn<'a>>,
    /// The machine's 1-minute load average, read when a delivered land releases its slot. `None` reads none.
    pub load_1m: Option<&'a dyn Fn() -> Option<f64>>,
    /// The machine's capacity hold (free disk or memory under its floor), asked at the start of every branch attempt
    /// before it builds a candidate: `Some(why)` refuses the land `capacity-held` with `why`. `None` asks nothing.
    pub capacity: Option<&'a dyn Fn() -> Option<String>>,
}

/// What the composition root supplies to remove a worktree whose branch just landed.
/// Passed the worktree path and the landed target ref (e.g. `refs/heads/main`).
/// Returns `Ok(())` if removed, or `Err(code)` with the refusal code if kept.
pub type WorktreeRemovalFn<'a> = dyn Fn(&Path, &str) -> Result<(), String> + 'a;

/// What a plan `source` entry is, as the one owner of backlog id shapes classifies it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BacklogRef {
    /// A freshly minted id (`p-<10 base32>`).
    Minted,
    /// A pre-minting id shape that rows still carry; it names an item file when one exists.
    Legacy,
    /// Starts like a backlog id (`p-`) but is neither minted nor legacy.
    Invalid,
    /// Not a backlog reference (a discussion path or any other source).
    NotBacklog,
}

/// What the composition root supplies to a land that feeds the backlog index: the id classifier and the
/// index generator, both owned by the portfolio code so the door copies neither. The door regenerates the
/// index on every feeding land and closes the items a plan turning done cites.
/// Regenerates the backlog index text for a checkout from the concrete paths a land commits.
pub type BacklogIndexFn<'a> = dyn Fn(&Path, &[String]) -> Result<String, IndexError> + 'a;

#[derive(Clone, Copy)]
pub struct BacklogPort<'a> {
    /// Classifies one plan `source` entry.
    pub classify: &'a dyn Fn(&str) -> BacklogRef,
    /// Regenerates the backlog index text for a checkout, given the concrete repo-relative paths the land
    /// is about to commit. The door writes the returned text to `plans/backlog.md`.
    pub index: &'a BacklogIndexFn<'a>,
    /// The portfolio checkpoint, for a composition root that keeps the work-item record. With it a land that touches
    /// the portfolio imports the valid hand edits, renders what changed in the store and carries the pending row
    /// files; without it the land never reads the store.
    pub checkpoint: Option<CheckpointPort<'a>>,
}

/// One file the checkpoint writes into the land's commit; `None` bytes remove the file (an archive move's source).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointFile {
    pub path: String,
    pub bytes: Option<Vec<u8>>,
}

/// A rendered file's blob: the store target it renders, its path, its text and git blob sha, the target's version
/// and the store's position (events read) at render time. The caller records these once the land is published; they
/// are the last render the next reverse load diffs against, and the position says which events came after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedBlob {
    pub target: String,
    pub path: String,
    pub sha: String,
    pub text: String,
    pub version: String,
    pub position: u64,
}

/// The resolved caller attributed to a checkpoint's store writes (`handle`, `roles`, `machine`, `is_agent`).
/// Resolved once per land by the composition root and carried to both `load` and `settle`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointCaller {
    pub handle: String,
    pub roles: Vec<String>,
    pub machine: String,
    pub is_agent: bool,
}

/// What the land hands the checkpoint: the checkout the files are read from (the main checkout for a paths land,
/// the candidate worktree for a branch land), the concrete files the land commits (the pending rows' paths
/// included), the pending portfolio files it carries with their bytes, and the resolved caller.
pub struct CheckpointRequest<'a> {
    pub root: &'a Path,
    pub committing: &'a [String],
    pub pending: &'a [PendingFile],
    /// The backlog items the plans this land turns `done` cite and the store knows, each with the plan that closes
    /// it: the checkpoint closes them in its own view, and the store write waits for the publish.
    pub closing: &'a [ClosingRow],
    /// The plans this land turns `done` whose rows the land judged and accepted. A plan the store calls `done` whose
    /// file would turn `done` in this land's render is written only when it is listed here or the target tip already
    /// says `done`; any other plan keeps its file and its render record as they are.
    pub judged: &'a [String],
    /// The land's resolved caller: the store writes of the checkpoint are attributed to it.
    pub caller: &'a CheckpointCaller,
    /// A file's text as the target tip holds it (`None`: absent): the last landed render of a portfolio
    /// file, the baseline every clone shares when its own record of the last render is empty.
    pub base: &'a dyn Fn(&str) -> Result<Option<String>, CheckpointRefusal>,
}

/// What the checkpoint answers: the files to commit beside the caller's (a file it names that a pending file or
/// the index generator also wrote takes its bytes) and the blobs it rendered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checkpoint {
    pub files: Vec<CheckpointFile>,
    pub rendered: Vec<RenderedBlob>,
    /// The store writes the land's files imply (imports, artifact facts, item closes, owner questions), opaque to the
    /// door: the port's `settle` replays them only after the land is published, so a refused land writes none.
    pub after_publish: Vec<String>,
    /// What the checkpoint kept as the store has it instead of refusing, one sentence each naming the plan and the
    /// row; the land joins them into its `checkpoint_warning`.
    pub notes: Vec<String>,
    /// A row a plan this land judged could not close, and why. The checkpoint stops there and answers no files: the
    /// land refuses when the plan is its own, and otherwise judges again without that plan.
    pub unclosed: Option<UnclosedRow>,
}

/// The row of a plan the checkpoint could not close, with the refusal it met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnclosedRow {
    pub plan: String,
    pub row: String,
    pub code: String,
    pub detail: String,
}

/// What a published land hands its checkpoint to settle: the resolved caller, the pending files it carried,
/// the blobs it rendered and the store writes it deferred.
pub struct Settlement<'a> {
    pub caller: &'a CheckpointCaller,
    pub files: &'a [PendingFile],
    pub rendered: &'a [RenderedBlob],
    pub after_publish: &'a [String],
}

/// The checkpoint's refusal: an invalid hand edit of a rendered field, or a store it could not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointRefusal {
    pub code: String,
    pub detail: String,
}

pub type CheckpointFn<'a> =
    dyn Fn(&CheckpointRequest<'_>) -> Result<Checkpoint, CheckpointRefusal> + 'a;

/// A backlog row a land closes and the plan that closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosingRow {
    pub id: String,
    pub plan: String,
}

/// The backlog rows one plan turning done cites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRows {
    pub plan: String,
    pub rows: Vec<String>,
}

/// A row the status table will not close, with the table's refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowRefusal {
    pub row: String,
    pub refusal: CheckpointRefusal,
}

/// What the store answers for one plan's rows: the ids it does not know (those close through their file; the others
/// close in the store after the publish), or the first row the table will not close.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanClose {
    pub unknown: Vec<String>,
    pub refused: Option<RowRefusal>,
}

/// The plans the store calls `done` that have a `plans/<dir>/plan.md` under the given checkout. Whether the target
/// tip already says `done` is the land's to judge, never the working file's. Reads the store once and keeps what it
/// read for the `close_items` call of the same attempt.
pub type DonePlansFn<'a> = dyn Fn(&Path) -> Result<Vec<String>, CheckpointRefusal> + 'a;

/// Answers, for every plan turning done at once, what the store says of its rows (one answer per plan, in the order
/// given). Writes nothing: each plan's rows are tried on a dry-run overlay of their own, so a plan whose row the table
/// will not close leaves no trace in the others.
pub type CloseItemsFn<'a> = dyn Fn(&[PlanRows]) -> Result<Vec<PlanClose>, CheckpointRefusal> + 'a;

/// Replays what a published land deferred and records its renders; an error is reported as the land's warning.
pub type SettleFn<'a> = dyn Fn(&Settlement<'_>) -> Result<(), String> + 'a;

/// The checkpoint of a land that touches the portfolio, supplied beside the backlog port by a composition root that
/// keeps the work-item record: before the land commits it imports the valid hand edits of rendered fields (refusing
/// an invalid one, asking once on a both-sides change), re-renders the frontmatter of every item, plan and
/// discussion changed in the store since the last checkpoint with `plans/backlog.md` and the archive moves, and a
/// pending row file rides along. Without it a land never reads the store.
#[derive(Clone, Copy)]
pub struct CheckpointPort<'a> {
    /// The resolved caller for this land's checkpoint (`load`, `close_items`, `settle`).
    pub caller: &'a CheckpointCaller,
    /// Every pending portfolio file waiting for a land, read when the land asks (under the merge slot); the land
    /// carries them when it touches the portfolio.
    pub pending: &'a dyn Fn() -> Result<Vec<PendingFile>, CheckpointRefusal>,
    /// Asked first in every attempt that runs the checkpoint: which plans the store calls `done`.
    pub done_plans: &'a DonePlansFn<'a>,
    pub load: &'a CheckpointFn<'a>,
    pub close_items: &'a CloseItemsFn<'a>,
    pub settle: &'a SettleFn<'a>,
}

/// Where backlog items and their generated index live (the convention rules' `backlog-item` and
/// `backlog-index` kinds).
const BACKLOG_ROOT: &str = "plans/backlog";
const BACKLOG_ARCHIVE_ROOT: &str = "plans/backlog-archive";
const BACKLOG_INDEX: &str = "plans/backlog.md";
/// The paths the index is built from: a row file, a plan, a discussion. A land that commits one of them
/// (or the index itself) commits the index the generator writes, never a caller's bytes.
const INDEX_FEEDERS: [&str; 4] = [
    "plans/backlog/*.md",
    "plans/backlog-archive/*.md",
    "plans/*/plan.md",
    "plans/discussions/*/DISCUSSION.md",
];

/// The one land entry. With a backlog port that carries a checkpoint, a land that touches the portfolio first runs
/// the checkpoint (reverse load of hand edits, render of what changed in the store, the pending row files); once it
/// is published the checkpoint settles (clears the pending files it carried, replays the deferred store writes and
/// records the renders), and a failure of that is the outcome's `checkpoint_warning`.
pub fn land(
    command: &LandCommand,
    config: &LandConfig,
    ports: &LandPorts<'_>,
) -> Result<LandOutcome, LandRefusal> {
    land_with(command, config, ports, LandHooks::default()).result
}

/// `land` with its observers (progress at each step, an injected clock), answering the steps timed outside the
/// merge slot beside the result.
pub fn land_with(
    command: &LandCommand,
    config: &LandConfig,
    ports: &LandPorts<'_>,
    hooks: LandHooks<'_>,
) -> LandRun {
    let early = |refusal: LandRefusal| LandRun {
        result: Err(refusal),
        outside_steps: Vec::new(),
    };
    let checkpoint = ports.backlog_index.and_then(|port| port.checkpoint);
    if config.gates.is_empty() {
        return early(refuse(
            "land-gate-missing",
            "land.gates is empty; configure at least one gate",
        ));
    }
    let regen_files = if let Some(regen) = &config.regenerate {
        match fgos_write_scope::canonicalize_all(&regen.files) {
            Ok(files) => files,
            Err(e) => return early(refuse("land-regenerate-failed", e.to_string())),
        }
    } else {
        Vec::new()
    };
    let lander = Lander {
        ports,
        config,
        checkpoint,
        judged: RefCell::default(),
        regen_files,
        hold: SlotClock::default(),
        hooks,
        target: RefCell::default(),
    };
    let result = match (&command.branch, &command.paths) {
        (Some(branch), None) => lander.land_branch(command, branch),
        (None, Some(paths)) => lander.land_paths(command, paths),
        _ => {
            return early(refuse(
                "land-request-invalid",
                "give exactly one of a branch or a set of paths",
            ))
        }
    };
    // The closing step runs after every settled land, delivered or refused: what it frees belongs to
    // earlier lands, so this land's own outcome never depends on it. Settle itself already ran under
    // the merge slot before it was released (`land_paths` before `slot` drops, and `drive` inside
    // `publish_land_with_settle` before `session.slot` drops).
    let note = free_retained_candidates(ports, &lander.hold);
    let outside_steps = lander.hold.outside.take();
    let result = result.map(|mut outcome| {
        outcome.retained_note = note;
        outcome.tail_ms = lander.hold.since_release_millis();
        outcome.tail_steps = lander.hold.steps.take();
        outcome.outside_steps = outside_steps.clone();
        outcome.journal_entries = lander.hold.journal_entries.get();
        outcome.load_1m_centi = lander.hold.load_centi.get();
        outcome
    });
    LandRun {
        result,
        outside_steps,
    }
}

/// Delete `branch` through the Git door when its tip is on `target_branch`; otherwise report why it was
/// kept in `outcome.branch_kept`. The land door calls this after every delivered branch land.
pub fn delete_merged_branch(
    ports: &LandPorts<'_>,
    config: &LandConfig,
    branch: &str,
    target_branch: &str,
    outcome: &mut LandOutcome,
) {
    Lander {
        ports,
        config,
        checkpoint: None,
        judged: RefCell::default(),
        regen_files: Vec::new(),
        hold: SlotClock::default(),
        hooks: LandHooks::default(),
        target: RefCell::default(),
    }
    .delete_merged_branch(branch, target_branch, outcome);
}

/// Frees the finished candidates earlier lands left (this writer's, or a writer proven dead), and the gate
/// candidates a crashed or killed land left behind (their builder proven dead), best-effort. A listing that
/// fails, a lock that is held or a chain kept comes back as the note, never as a refusal.
fn free_retained_candidates(ports: &LandPorts<'_>, clock: &SlotClock) -> Option<String> {
    let dead = |writer: &str| (ports.writer_is_dead)(writer);
    let mut parts = Vec::new();
    let started = Instant::now();
    let freed = ports
        .git
        .free_retained_land_chains(ports.repo, ports.writer, &dead);
    let chains_ms = millis_since(started);
    match freed {
        Err(cause) => {
            clock.push_step("free-retained-chains", chains_ms);
            parts.push(format!("freeing earlier candidates failed: {cause}"));
        }
        Ok(done) => {
            // The journal scan is part of the call just timed: report it apart and the chains by the rest.
            clock.push_step("journal-scan", done.scan.ms);
            clock.push_step(
                "free-retained-chains",
                chains_ms.saturating_sub(done.scan.ms),
            );
            clock.journal_entries.set(done.scan.entries);
            if !done.freed.is_empty() {
                parts.push(format!("freed {}", done.freed.join(", ")));
            }
            if !done.kept.is_empty() {
                let kept: Vec<String> = done
                    .kept
                    .iter()
                    .map(|(id, cause)| format!("{id}: {cause}"))
                    .collect();
                parts.push(format!("kept {}", kept.join("; ")));
            }
        }
    }
    let gates = clock.step("free-gate-candidates", || {
        ports
            .git
            .free_dead_gate_candidates(ports.repo, ports.writer)
    });
    match gates {
        Err(e) => parts.push(format!(
            "freeing earlier gate candidates failed: {}",
            e.cause
        )),
        Ok(done) => {
            if !done.freed.is_empty() {
                parts.push(format!("freed gate candidates {}", done.freed.join(", ")));
            }
            if !done.kept.is_empty() {
                let kept: Vec<String> = done
                    .kept
                    .iter()
                    .map(|(name, cause)| format!("{name}: {cause}"))
                    .collect();
                parts.push(format!("kept gate candidates {}", kept.join("; ")));
            }
        }
    }
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// The lock registry row of one slot of the land's warm Cargo target pool.
const TARGET_POOL: &str = "land-target";
/// How many slots the pool has: two lands may gate at once, each in its own target.
const TARGET_POOL_SLOTS: u64 = 2;
/// How long a full pool is swept again while a land waits for a slot.
const TARGET_POOL_STEP: Duration = Duration::from_millis(25);

/// One slot of the target pool, held by this land: its number and the kernel lock (freed on drop).
struct TargetSlot {
    k: u64,
    _scope: fgos_holder_lock::LockScope<'static>,
}

/// The Cargo target a land command builds into. A branch land holds a pool slot from before its candidate checkout
/// exists until its last gate ends and builds into that slot's target, `<land target>/pool/<k>`; a checkout made
/// after the slot is taken always has sources newer than every output in it, so cargo rebuilds what changed and
/// reuses the rest, and two lands gating at once never share a target. A paths land gates in the main checkout and
/// keeps the land target root. A caller that names its own target keeps it (the command line only exports this
/// one when `CARGO_TARGET_DIR` is empty).
fn land_cargo_target(main: &Path, slot: Option<u64>) -> PathBuf {
    let root = main.join(LAND_CARGO_TARGET);
    match slot {
        Some(k) => root.join("pool").join(k.to_string()),
        None => root,
    }
}

/// Remove any worktree that had the landed branch checked out, or record why it was kept.
/// A failure to list worktrees records `worktree_list_error` in `outcome`, never failing the land.
pub fn clean_landed_worktree(
    ports: &LandPorts<'_>,
    branch: &str,
    target_branch: &str,
    outcome: &mut LandOutcome,
) {
    let Some(remove) = ports.worktree_removal else {
        return;
    };
    let full_branch_ref = format!(
        "refs/heads/{}",
        branch.strip_prefix("refs/heads/").unwrap_or(branch)
    );
    let target_ref = format!(
        "refs/heads/{}",
        target_branch
            .strip_prefix("refs/heads/")
            .unwrap_or(target_branch)
    );
    let mut worktrees = Vec::new();
    let mut cursor = None;
    loop {
        match ports.git.list_worktrees(ports.repo, cursor, 4096) {
            Ok(page) => {
                worktrees.extend(page.entries);
                if page.complete {
                    break;
                }
                cursor = page.next_cursor;
            }
            Err(err) => {
                outcome.worktree_list_error = Some(err.cause);
                break;
            }
        }
    }
    for wt in worktrees {
        if wt.branch.as_ref().map(|b| b.as_str()) == Some(full_branch_ref.as_str()) {
            let wt_path_str = lossy(&wt.path);
            let wt_path = Path::new(&wt_path_str);
            match remove(wt_path, &target_ref) {
                Ok(()) => {
                    outcome.worktrees_removed.push(wt_path_str);
                }
                Err(code) => {
                    outcome.worktrees_kept.push(KeptWorktree {
                        path: wt_path_str,
                        code,
                    });
                }
            }
        }
    }
}

/// The first step of a paths land on its own: under the target's merge slot, fetch the target and
/// fast-forward the main checkout (on `command.target`, or the trunk) to the remote tip. Nothing is
/// committed or pushed. A local branch with commits the remote lacks is `land-target-ahead`; every
/// other refusal is the paths land's own.
pub fn catch_up(command: &LandCommand, ports: &LandPorts<'_>) -> Result<(), LandRefusal> {
    let config = LandConfig::default();
    let lander = Lander {
        ports,
        config: &config,
        checkpoint: None,
        judged: RefCell::default(),
        regen_files: Vec::new(),
        hold: SlotClock::default(),
        hooks: LandHooks::default(),
        target: RefCell::default(),
    };
    let target = lander.checked_out_target(command)?;
    let slot = ports
        .git
        .acquire_merge_slot(
            ports.repo,
            &ref_name(&format!("refs/heads/{target}"))?,
            ports.slot_wait_ms,
        )
        .map_err(at("merge slot"))?;
    let held = || slot.lend().map_err(from_git);
    lander.sync_target(&target, &held)
}

/// Whether `line` is a frontmatter fence (`---`, trailing whitespace or CR allowed).
fn is_fence(line: &str) -> bool {
    line.trim_end() == "---"
}

/// The top-level entries of the frontmatter block of the markdown file `file` with these bytes.
fn frontmatter_entries(
    file: &str,
    bytes: &[u8],
) -> Result<Vec<(String, fgos_yaml_doc::Value)>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut lines = text.lines();
    if !lines.next().is_some_and(is_fence) {
        return Err("no frontmatter block".into());
    }
    let mut front = Vec::new();
    let mut closed = false;
    for line in lines {
        if is_fence(line) {
            closed = true;
            break;
        }
        front.push(line);
    }
    if !closed {
        return Err("the frontmatter block is not closed".into());
    }
    let doc = fgos_yaml_doc::parse(
        front.join("\n").as_bytes(),
        fgos_yaml_doc::Profile::Tool,
        file,
    )
    .map_err(|e| format!("{e:?}"))?;
    let fgos_yaml_doc::Value::Map(entries) = doc.value() else {
        return Err("the frontmatter is not a mapping".into());
    };
    Ok(entries.clone())
}

/// A frontmatter list of strings; an absent or null key is empty.
fn string_list(
    entries: &[(String, fgos_yaml_doc::Value)],
    key: &str,
) -> Result<Vec<String>, String> {
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(fgos_yaml_doc::Value::Seq(items)) => items
            .iter()
            .map(|v| match v {
                fgos_yaml_doc::Value::Str(s) => Ok(s.clone()),
                _ => Err(format!("{key} holds an entry that is not a string")),
            })
            .collect(),
        None | Some(fgos_yaml_doc::Value::Null) => Ok(Vec::new()),
        Some(_) => Err(format!("{key} is not a list")),
    }
}

/// The frontmatter `status` of a markdown file; `None` when it has none or cannot be read.
fn status_in(file: &str, bytes: &[u8]) -> Option<String> {
    string_key_in(file, bytes, "status")
}

/// Whether `path` is `plans/<name>/plan.md`.
fn is_plan_file(path: &str) -> bool {
    let mut parts = path.split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("plans"), Some(name), Some("plan.md"), None) if !name.is_empty()
    )
}

/// The string value of the top-level frontmatter `key` of `file` with these bytes.
fn string_key_in(file: &str, bytes: &[u8], key: &str) -> Option<String> {
    let entries = frontmatter_entries(file, bytes).ok()?;
    match entries.into_iter().find(|(k, _)| k == key)?.1 {
        fgos_yaml_doc::Value::Str(s) => Some(s),
        _ => None,
    }
}

/// The sorted `footprint` in the frontmatter of the plan file `file` with these bytes; an absent file has none.
/// Only the frontmatter list is read: the rest of the plan contract is not this check's business.
fn footprint_in(file: &str, bytes: &Option<Vec<u8>>) -> Result<Vec<String>, String> {
    let Some(bytes) = bytes else {
        return Ok(Vec::new());
    };
    let mut footprint = string_list(&frontmatter_entries(file, bytes)?, "footprint")?;
    footprint.sort();
    Ok(footprint)
}

/// `bytes` with the frontmatter `status` line set to `done` and every other byte untouched; `None`
/// when the frontmatter has no top-level `status` line to rewrite.
fn with_status_done(bytes: &[u8]) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut out = String::with_capacity(text.len());
    let (mut in_front, mut seen_open, mut done) = (false, false, false);
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        if !seen_open {
            seen_open = true;
            in_front = is_fence(body.trim_start_matches('\u{FEFF}'));
        } else if in_front && is_fence(body) {
            in_front = false;
        } else if in_front && !done && body.starts_with("status:") {
            out.push_str("status: done");
            out.push_str(&line[body.len()..]);
            done = true;
            continue;
        }
        out.push_str(line);
    }
    done.then(|| out.into_bytes())
}

struct ModifiedPlan {
    file: String,
    trunk: Vec<u8>,
    committed: Vec<u8>,
}

/// A plan whose `done` this land does not render, because one of its rows could not be closed, and why.
#[derive(Clone)]
struct HeldPlan {
    plan: String,
    row: Option<String>,
    reason: String,
}

/// The files a checkpoint adds to a land and the paths among them it emitted.
type CheckpointFiles = (Vec<LandFile>, Vec<String>);

/// What the checkpoint of an attempt answered: its files, or the row of a plan it could not close.
enum Step<T> {
    Done(T),
    Unclosed(UnclosedRow),
}

/// What one attempt judged of the plans turning `done`: the rows the store closes after the publish (each with its
/// plan), the plans accepted, and the plans held back with the reason.
#[derive(Default)]
struct Judgement {
    closing: Vec<ClosingRow>,
    accepted: Vec<String>,
    held: Vec<HeldPlan>,
    /// What the checkpoint kept as the store has it, for the land's warning.
    notes: Vec<String>,
}

/// One cited row, resolved to its file: the id, the file's path and the bytes it has once `done`.
struct ResolvedRow {
    id: String,
    item: String,
    desired: Vec<u8>,
}

/// A plan turning `done`: its directory, its file and the text the land commits.
struct TurningPlan {
    dir: String,
    file: String,
    bytes: Vec<u8>,
}

struct Lander<'a> {
    ports: &'a LandPorts<'a>,
    config: &'a LandConfig,
    checkpoint: Option<CheckpointPort<'a>>,
    /// What the attempt in progress judged of the plans turning `done`; cleared at the start of every attempt.
    judged: RefCell<Judgement>,
    regen_files: Vec<String>,
    /// How long the current branch attempt has held the merge slot.
    hold: SlotClock,
    hooks: LandHooks<'a>,
    /// The target pool slot the current branch attempt holds, if any.
    target: RefCell<Option<TargetSlot>>,
}

/// Time the merge slot is held: `start` at the instant the prepare took the slot (so the candidate built
/// under it counts), `stop` when that session is dropped. Segments add up, so a re-prepare's gap is not counted.
#[derive(Default)]
struct SlotClock {
    total: Cell<Duration>,
    since: Cell<Option<Instant>>,
    /// Time spent asking for the slot, over every attempt; a reset keeps it.
    waited: Cell<Duration>,
    /// When the slot was last released.
    released: Cell<Option<Instant>>,
    /// The machine's load average at that release, in hundredths.
    load_centi: Cell<Option<u64>>,
    /// The timed steps that ran after the release.
    steps: RefCell<Vec<TailStep>>,
    /// The timed steps that ran before the slot was held, over every attempt.
    outside: RefCell<Vec<TailStep>>,
    /// The attempt number (from 1) the land is on, for its progress calls.
    attempt: Cell<u32>,
    journal_entries: Cell<u64>,
}

fn millis_since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

impl SlotClock {
    fn reset(&self) {
        self.total.set(Duration::ZERO);
        self.since.set(None);
    }

    fn add(&self, held: Duration) {
        self.total.set(self.total.get() + held);
    }

    fn start(&self, taken: Instant) {
        if self.since.get().is_none() {
            self.since.set(Some(taken));
        }
    }

    fn stop(&self) {
        if let Some(since) = self.since.take() {
            self.total.set(self.total.get() + since.elapsed());
        }
        self.released.set(Some(Instant::now()));
    }

    fn push_step(&self, name: &str, ms: u64) {
        self.steps.borrow_mut().push(TailStep {
            name: name.to_owned(),
            ms,
        });
    }

    /// Runs `work` and records how long it took as the step `name`.
    fn step<T>(&self, name: &str, work: impl FnOnce() -> T) -> T {
        let started = Instant::now();
        let done = work();
        self.push_step(name, millis_since(started));
        done
    }

    /// Runs `work` and records how long it took as the step `name` outside the merge slot.
    fn outside_step<T>(&self, name: &str, work: impl FnOnce() -> T) -> T {
        let started = Instant::now();
        let done = work();
        self.outside.borrow_mut().push(TailStep {
            name: name.to_owned(),
            ms: millis_since(started),
        });
        done
    }

    fn wait(&self, asked: Instant, taken: Instant) {
        self.waited
            .set(self.waited.get() + taken.saturating_duration_since(asked));
    }

    fn record_slot_wait(&self, asked: Instant, taken: Instant) {
        self.wait(asked, taken);
        self.outside.borrow_mut().push(TailStep {
            name: "slot-wait".to_owned(),
            ms: u64::try_from(taken.saturating_duration_since(asked).as_millis())
                .unwrap_or(u64::MAX),
        });
    }

    fn record_refused_prepare(
        &self,
        asked: Instant,
        ended: Instant,
        detail: Option<&serde_json::Value>,
    ) {
        let wait_end = match detail
            .and_then(|d| d.get("slotHeldMs"))
            .and_then(|m| m.as_u64())
        {
            Some(ms) => {
                let held = Duration::from_millis(ms);
                self.add(held);
                ended.checked_sub(held).unwrap_or(asked)
            }
            None => ended,
        };
        self.record_slot_wait(asked, wait_end);
    }

    fn millis(&self) -> u64 {
        u64::try_from(self.total.get().as_millis()).unwrap_or(u64::MAX)
    }

    fn wait_millis(&self) -> u64 {
        u64::try_from(self.waited.get().as_millis()).unwrap_or(u64::MAX)
    }

    /// Milliseconds since the slot's last release; 0 when it was never taken.
    fn since_release_millis(&self) -> u64 {
        self.released.get().map_or(0, |at| {
            u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX)
        })
    }
}

fn oid_of(repo: &RepoHandle, text: &str) -> Result<Oid, LandRefusal> {
    Oid::parse(text, repo.object_format())
        .map_err(|e| refuse("land-request-invalid", e.to_string()))
}

fn ref_name(text: &str) -> Result<RefName, LandRefusal> {
    RefName::parse(text).map_err(|e| refuse("land-request-invalid", format!("{text}: {e}")))
}

/// The repair for a failing check-mode gate: its configured command with the `--check` argument removed.
/// A gate without a `--check` token has none.
fn check_repair_command(run: &str) -> Option<String> {
    if !run.split_whitespace().any(|t| t == "--check") {
        return None;
    }
    Some(
        run.split_whitespace()
            .filter(|t| *t != "--check")
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn plan_dir_of(path: &str) -> Option<String> {
    let p = Path::new(path);
    let mut normals = p.components().filter_map(|c| match c {
        std::path::Component::Normal(s) => s.to_str(),
        _ => None,
    });
    if normals.next()? != "plans" {
        return None;
    }
    let name = normals.next()?;
    const EXCLUDED: &[&str] = &["backlog", "discussions", "reports", "handoffs"];
    if EXCLUDED.contains(&name) || name.is_empty() {
        return None;
    }
    Some(format!("plans/{name}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn lossy(path: &[u8]) -> String {
    String::from_utf8_lossy(path).into_owned()
}

type Held<'h> = Result<Vec<BorrowedHandle<'h>>, LandRefusal>;

/// What one read of the remote target ref says about a push whose outcome is unknown.
enum Delivery {
    Delivered,
    NotDelivered,
    Undecided,
}

/// A refusal from a push that may have reached the remote: the Git door's code for a transfer with
/// no answer, or the door's own for an unknown receipt.
fn is_unknown_outcome(refusal: &LandRefusal) -> bool {
    matches!(
        refusal.code.as_str(),
        "land-remote-outcome-unknown" | "remote-outcome-unknown"
    )
}

/// A refusal for a push or publish whose result is not settled: it names `fgos git recover`.
fn name_recovery(mut refusal: LandRefusal) -> LandRefusal {
    if !refusal.detail.contains("fgos git recover") {
        refusal.detail = format!(
            "{}; the push or publish may have happened: run `fgos git recover`",
            refusal.detail
        );
    }
    refusal
}

/// Files the land door writes into the main checkout itself, each remembered with the bytes it held so a
/// refused or unpublished land leaves the checkout as it found it.
struct DoorWrites<'r> {
    root: &'r Path,
    /// Repo-relative path and its bytes before the first write (`None`: the file did not exist).
    before: Vec<(String, Option<Vec<u8>>)>,
}

impl<'r> DoorWrites<'r> {
    fn new(root: &'r Path) -> Self {
        Self {
            root,
            before: Vec::new(),
        }
    }

    fn put(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let full = self.root.join(path);
        let was = match std::fs::read(&full) {
            Ok(old) => Some(old),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{path}: {e}")),
        };
        if was.as_deref() == Some(bytes) {
            return Ok(());
        }
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{path}: {e}"))?;
        }
        std::fs::write(&full, bytes).map_err(|e| format!("{path}: {e}"))?;
        self.before.push((path.to_owned(), was));
        Ok(())
    }

    /// Removes `path` (an archive move's source); a file already absent stays absent.
    fn remove(&mut self, path: &str) -> Result<(), String> {
        let full = self.root.join(path);
        let was = match std::fs::read(&full) {
            Ok(old) => old,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("{path}: {e}")),
        };
        std::fs::remove_file(&full).map_err(|e| format!("{path}: {e}"))?;
        self.before.push((path.to_owned(), Some(was)));
        Ok(())
    }

    /// Put every written file back; the bytes are the door's own. A file that could not be put back is
    /// named in the returned note.
    fn restore(&mut self) -> Option<String> {
        self.rollback(0)
    }

    /// How many files the door has written so far, to give back what follows with [`Self::rollback`].
    fn mark(&self) -> usize {
        self.before.len()
    }

    /// Puts back every file written after `mark`; the earlier writes stay.
    fn rollback(&mut self, mark: usize) -> Option<String> {
        let mut failed = Vec::new();
        for (path, was) in self.before.drain(mark..).rev() {
            let full = self.root.join(&path);
            let done = match was {
                Some(bytes) => {
                    if let Some(parent) = full.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    std::fs::write(&full, bytes)
                }
                None => std::fs::remove_file(&full),
            };
            if let Err(e) = done {
                failed.push(format!("{path}: {e}"));
            }
        }
        (!failed.is_empty())
            .then(|| format!("restoring the door's files failed: {}", failed.join("; ")))
    }

    /// `restore`, with its trouble attached to `refusal`.
    fn restore_into(&mut self, mut refusal: LandRefusal) -> LandRefusal {
        if let Some(note) = self.restore() {
            refusal.cleanup_note = Some(match refusal.cleanup_note.take() {
                Some(old) => format!("{old}; {note}"),
                None => note,
            });
        }
        refusal
    }
}

// Landed(LandOutcome) is the large variant; an Attempt is built once per land attempt, so boxing buys nothing.
#[allow(clippy::large_enum_variant)]
enum Attempt {
    Landed(LandOutcome),
    /// The remote moved first. `Some` when this attempt had already passed its gates: the next attempt may reuse
    /// them if the trunk moves only outside every gate and the regeneration.
    RemoteMoved(Option<Gated>),
    /// Another writer moved the target before this attempt's slotted step could build on it, so nothing was
    /// pushed and no gate was lost. `Some` carries the gates this attempt had already passed.
    TargetMoved(Option<Gated>),
    /// The slotted step settled files the outside gates never saw, so landing it would put bytes on the target
    /// that no gate ran on. Nothing was pushed and the gates passed so far are dropped: the next attempt gates the
    /// tree again.
    Regate,
}

/// The gates one attempt passed, and the trunk and branch tip it passed them on.
struct Gated {
    target: Oid,
    source: Oid,
    passed: GatesPassed,
    /// The files the regeneration changed on that trunk (a deletion has no bytes). A land that reuses these
    /// gates skips the regeneration, so it carries these into its own merge result.
    regenerated: Vec<LandFile>,
    /// Every file the merge result was built with: the conflicts the generator settles, the door's own files and
    /// the regenerated ones. A land on the same trunk and branch tip prepares with exactly these, in one prepare.
    files: Vec<LandFile>,
    /// The pre-door candidate bytes for every path in the outside pass's `door_files`, so the slotted pass can
    /// re-run the door against the raw branch merge without seeing the outside pass's own overwrites.
    raw_door: Vec<LandFile>,
}

/// What a branch attempt settles outside the merge slot, before its one slotted prepare.
enum Outside<'a> {
    /// The optimistic attempt: settle the files and run the gates, except those an earlier attempt passed that
    /// neither the trunk's move nor a change in the land's own files invalidated.
    Gate(Option<&'a Gated>),
    /// The attempt that gates under the slot still settles the files outside it.
    Files,
    /// The gates are reused on a trunk that moved outside every gate: settle the door's files and carry the files
    /// the earlier regeneration produced. With `run_gates`, an affected gate is run again outside the slot;
    /// otherwise the attempt runs only the affected gates under the slot.
    Carried {
        carried: &'a [LandFile],
        gated: &'a Gated,
        run_gates: bool,
    },
}

/// The paths whose bytes differ between two file sets of a merge result (a file in only one set differs).
fn differing_paths(before: &[LandFile], after: &[LandFile]) -> Vec<String> {
    let mut paths = Vec::new();
    for file in before {
        if !after.iter().any(|a| a == file) {
            paths.push(file.path.clone());
        }
    }
    for file in after {
        if !before.iter().any(|b| b == file) && !paths.contains(&file.path) {
            paths.push(file.path.clone());
        }
    }
    paths
}

/// The files of the merge result, the gates that passed when they were run, and the checkpoint paths carried.
struct Planned {
    files: Vec<LandFile>,
    raw_door: Vec<LandFile>,
    gated: Option<Gated>,
    checkpoint_paths: Vec<String>,
    /// The files this attempt's regeneration changed (or the carried ones), already inside `files`.
    regenerated: Vec<LandFile>,
    /// True when `Outside::Carried` kept every earlier gate intact under the shared reuse rule.
    whole_reuse: bool,
}

/// `more` laid over `files`: a file of `more` replaces the one of the same path.
fn overlay(files: &mut Vec<LandFile>, more: Vec<LandFile>) {
    for file in more {
        files.retain(|f| f.path != file.path);
        files.push(file);
    }
}

/// Whether every file of `extra` is already in `files` with the same bytes.
fn already_in(files: &[LandFile], extra: &[LandFile]) -> bool {
    extra.iter().all(|e| files.iter().any(|f| f == e))
}

/// What passing the gates produced: the gates that ran and the report lines they printed.
#[derive(Debug, Clone, Default)]
struct GatesPassed {
    /// The gates that passed, in config order.
    gates: Vec<PassedGate>,
}

/// One gate that passed: its place in the config, what it printed, and whether this attempt ran it or took the
/// result of an earlier one.
#[derive(Debug, Clone)]
struct PassedGate {
    index: usize,
    run: String,
    ms: u64,
    reports: Vec<String>,
    reused: bool,
    /// Run by this attempt under the merge slot.
    slotted: bool,
}

impl GatesPassed {
    fn runs(&self) -> Vec<String> {
        self.gates.iter().map(|g| g.run.clone()).collect()
    }

    fn ms(&self) -> Vec<u64> {
        self.gates.iter().map(|g| g.ms).collect()
    }

    fn reports(&self) -> Vec<String> {
        self.gates
            .iter()
            .flat_map(|g| g.reports.iter().cloned())
            .collect()
    }

    fn reused_runs(&self) -> Vec<String> {
        self.gates
            .iter()
            .filter(|g| g.reused)
            .map(|g| g.run.clone())
            .collect()
    }

    /// The gates this attempt ran under the merge slot, with the time each took.
    fn slotted_steps(&self) -> Vec<TailStep> {
        self.gates
            .iter()
            .filter(|g| g.slotted && !g.reused)
            .map(|g| TailStep {
                name: g.run.clone(),
                ms: g.ms,
            })
            .collect()
    }

    /// The same gates, every one marked as taken from an earlier attempt.
    fn into_reused(mut self) -> Self {
        for gate in &mut self.gates {
            gate.reused = true;
        }
        self
    }
}

/// The gates an earlier attempt passed that this one may take as they are. `complete` when none was invalidated:
/// the merge result this attempt lands is the tree they ran on.
struct Reuse {
    passed: GatesPassed,
    complete: bool,
}

const GATE_REPORT_PREFIX: &str = "land-report: ";

impl Lander<'_> {
    fn id(&self) -> String {
        (self.ports.operation_id)()
    }

    /// The machine's load at the instant the slot was released, for reading a slow tail against how busy it was.
    fn note_release_load(&self) {
        if let Some(load) = self.ports.load_1m {
            self.hold
                .load_centi
                .set(load().map(|l| (l * 100.0).round() as u64));
        }
    }

    fn resolve(&self, name: &str) -> Result<Option<Oid>, LandRefusal> {
        match self
            .ports
            .git
            .resolve_ref(self.ports.repo, &ref_name(name)?)
            .map_err(from_git)?
        {
            RefValue::Direct(oid) => Ok(Some(oid)),
            _ => Ok(None),
        }
    }

    /// The local branch name to land into.
    fn target_branch(&self, command: &LandCommand) -> Result<String, LandRefusal> {
        if let Some(name) = &command.target {
            return Ok(name.strip_prefix("refs/heads/").unwrap_or(name).to_string());
        }
        let trunk = self
            .ports
            .git
            .resolve_trunk(self.ports.repo, None)
            .map_err(from_git)?;
        // The main checkout's attached branch can be a side branch: landing into it is the hazard
        // an unknown trunk guards against, so only an explicit or remote-default trunk counts.
        let name = match trunk {
            TrunkFact::Known { trunk, source } if source != TrunkSource::AttachedHead => trunk,
            _ => {
                return Err(refuse(
                    "land-target-unknown",
                    "the project trunk is not known (no remote HEAD); pass a target, or record the remote's default branch once with `git remote set-head origin -a`",
                ))
            }
        };
        let remote_prefix = format!("refs/remotes/{}/", self.ports.remote.name);
        name.as_str()
            .strip_prefix("refs/heads/")
            .or_else(|| name.as_str().strip_prefix(&remote_prefix))
            .map(str::to_string)
            .ok_or_else(|| {
                refuse(
                    "land-target-unknown",
                    format!("trunk {} is not a branch", name.as_str()),
                )
            })
    }

    /// Fetch the target and fast-forward local main to the remote tip. Local main never holds an
    /// unpushed commit: a local tip with commits the remote lacks is `land-target-ahead`. `held`
    /// lends a lock the caller already holds (a paths land's merge slot) to every Git door called here.
    /// A catch-up that settles a dead writer's pending Land chain always does so under the merge
    /// slot: the one lent through `held`, or, when none is lent, the one the settle takes itself
    /// (without waiting). A busy slot returns the original refusal, never a settle.
    fn sync_target<'h>(
        &self,
        branch: &str,
        held: &dyn Fn() -> Held<'h>,
    ) -> Result<(), LandRefusal> {
        let p = self.ports;
        let tracking = format!("refs/remotes/{}/{}", p.remote.name, branch);
        let dest = format!("refs/heads/{branch}");
        let mapping = RefMapping {
            source: ref_name(&dest)?,
            destination: ref_name(&tracking)?,
        };
        let mut pushed_orphan = false;
        loop {
            let receipt = p
                .git
                .fetch_refs(
                    p.repo,
                    held()?,
                    p.remote,
                    std::slice::from_ref(&mapping),
                    p.writer,
                    &self.id(),
                )
                .map_err(at("fetch"))?;
            match receipt.remote {
                Remote::Acknowledged => {}
                Remote::Unknown => {
                    return Err(refuse(
                        "land-remote-outcome-unknown",
                        "the fetch outcome is unknown",
                    ))
                }
                _ => {
                    return Err(refuse(
                        "land-remote-diverged",
                        format!("the remote refused to move {tracking}"),
                    ))
                }
            }
            let remote_tip = self.resolve(&tracking)?.ok_or_else(|| {
                refuse(
                    "land-remote-diverged",
                    format!("{tracking} is absent after fetch"),
                )
            })?;
            let local_tip = self
                .resolve(&dest)?
                .ok_or_else(|| refuse("land-target-unknown", format!("local {dest} is absent")))?;
            if remote_tip == local_tip {
                return Ok(());
            }
            if p.git
                .ancestry(p.repo, &local_tip, &remote_tip)
                .map_err(from_git)?
            {
                p.git
                    .catch_up_main_checkout_settling(
                        p.repo,
                        held()?,
                        &ref_name(&dest)?,
                        &local_tip,
                        &ref_name(&tracking)?,
                        p.writer,
                        &self.id(),
                        &wal::OsFileSystem,
                        &|writer| (p.writer_is_dead)(writer),
                    )
                    .map_err(at("fast-forward main"))?;
                return Ok(());
            }
            if p.git
                .ancestry(p.repo, &remote_tip, &local_tip)
                .map_err(from_git)?
                && !pushed_orphan
            {
                let ahead = p
                    .git
                    .commits_between(p.repo, &remote_tip, &local_tip)
                    .map_err(from_git)?;
                let ours = p
                    .git
                    .main_checkout_scoped_commits(p.repo, &ahead)
                    .map_err(from_git)?;
                let foreign: Vec<&Oid> = ahead.iter().filter(|c| !ours.contains(c)).collect();
                let holds_slot = held()
                    .map(|h| {
                        h.iter()
                            .any(|handle| handle.as_ref().name() == "merge-slot")
                    })
                    .unwrap_or(false);
                if foreign.is_empty() && holds_slot {
                    if !self.push_local(branch, held()?)? {
                        return Err(refuse(
                            "land-remote-diverged",
                            format!("the remote refused to move {tracking}"),
                        ));
                    }
                    pushed_orphan = true;
                    continue;
                }
                let unpushed: Vec<&str> = if !foreign.is_empty() {
                    foreign.iter().map(|c| c.as_str()).collect()
                } else {
                    ahead.iter().map(|c| c.as_str()).collect()
                };
                return Err(refuse(
                    "land-target-ahead",
                    format!(
                        "local {dest} at {} has commits the remote tip {} lacks ({}); push or reset them first",
                        local_tip.as_str(),
                        remote_tip.as_str(),
                        unpushed.join(", ")
                    ),
                ));
            }
            return Err(refuse(
                "land-target-ahead",
                format!(
                    "local {dest} at {} has commits the remote tip {} lacks; push or reset them first",
                    local_tip.as_str(),
                    remote_tip.as_str()
                ),
            ));
        }
    }

    fn changed_paths(&self, before: &Oid, after: &Oid) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let mut paths = Vec::new();
        let mut cursor: Option<InspectCursor> = None;
        loop {
            let page = p
                .git
                .diff(
                    p.repo,
                    DiffSides::Objects(before, after),
                    &DiffScope::default(),
                    cursor,
                    4096,
                )
                .map_err(from_git)?;
            paths.extend(page.entries.iter().map(|e| lossy(&e.path)));
            if page.complete {
                return Ok(paths);
            }
            cursor = page.next_cursor;
        }
    }

    fn object(&self, id: &Oid) -> Result<Option<(ObjectType, Vec<u8>)>, LandRefusal> {
        let mut read = self
            .ports
            .git
            .read_objects(self.ports.repo, std::slice::from_ref(id), OBJECT_LIMIT)
            .map_err(from_git)?;
        Ok(match read.pop() {
            Some(ReadObject::Present { kind, bytes }) => Some((kind, bytes)),
            _ => None,
        })
    }

    /// The bytes of `path` in `commit`, or `None` when the commit has no such file.
    fn blob_at(&self, commit: &str, path: &str) -> Result<Option<Vec<u8>>, LandRefusal> {
        let repo = self.ports.repo;
        let hash_len = match repo.object_format() {
            fgos_git::ObjectFormat::Sha1 => 20,
            fgos_git::ObjectFormat::Sha256 => 32,
        };
        let bad = |what: &str| {
            refuse(
                "land-object-unreadable",
                format!("{path} at {commit}: {what}"),
            )
        };
        let Some((_, commit_bytes)) = self.object(&oid_of(repo, commit)?)? else {
            return Err(bad("commit missing"));
        };
        let tree_hex = commit_bytes
            .split(|b| *b == b'\n')
            .next()
            .and_then(|l| l.strip_prefix(b"tree "))
            .and_then(|h| std::str::from_utf8(h).ok())
            .ok_or_else(|| bad("commit has no tree"))?
            .to_string();
        let mut current = oid_of(repo, &tree_hex)?;
        let parts: Vec<&str> = path.split('/').collect();
        for (i, part) in parts.iter().enumerate() {
            let Some((_, tree)) = self.object(&current)? else {
                return Ok(None);
            };
            let mut rest = tree.as_slice();
            let mut found: Option<(Vec<u8>, Oid)> = None;
            while !rest.is_empty() {
                let space = rest
                    .iter()
                    .position(|b| *b == b' ')
                    .ok_or_else(|| bad("bad tree"))?;
                let nul = rest
                    .iter()
                    .position(|b| *b == 0)
                    .ok_or_else(|| bad("bad tree"))?;
                if nul < space || rest.len() < nul + 1 + hash_len {
                    return Err(bad("bad tree"));
                }
                let name = &rest[space + 1..nul];
                let id = hex(&rest[nul + 1..nul + 1 + hash_len]);
                if name == part.as_bytes() {
                    found = Some((rest[..space].to_vec(), oid_of(repo, &id)?));
                    break;
                }
                rest = &rest[nul + 1 + hash_len..];
            }
            let Some((mode, id)) = found else {
                return Ok(None);
            };
            if i + 1 == parts.len() {
                if mode == b"40000" {
                    return Ok(None);
                }
                return Ok(self.object(&id)?.map(|(_, bytes)| bytes));
            }
            current = id;
        }
        Ok(None)
    }

    /// The check of a lead's paths land runs on the committed tree: for every `plans/<name>/plan.md` among the
    /// commit's changed paths (added, modified or deleted; a glob in `--paths` is already expanded there) it
    /// compares the `footprint` in the commit with the one at the trunk tip the commit was made on. A deletion,
    /// a difference or a read failure refuses; the caller pushes nothing.
    ///
    /// A plan may change its footprint by exactly the widens the door applied in this land (`applied`, not every
    /// pending widen): the commit must carry the footprint the trunk tip's text takes when those widens are
    /// written into it, the same edit the door makes.
    fn require_footprint_unchanged(
        &self,
        tip: &Oid,
        commit: &Oid,
        applied: &[PendingPlan],
    ) -> Result<(), LandRefusal> {
        let is_plan = is_plan_file;
        let refused = |why: String| refuse("footprint-change-refused", why);
        for file in self
            .changed_paths(tip, commit)?
            .into_iter()
            .filter(|path| is_plan(path))
        {
            let read = |id: &Oid| {
                self.blob_at(id.as_str(), &file)
                    .map_err(|e| refused(format!("{file} cannot be read: {}", e.detail)))
            };
            let (trunk, committed) = (read(tip)?, read(commit)?);
            if trunk == committed {
                continue;
            }
            if committed.is_none() {
                return Err(refused(format!(
                    "{file} is deleted, dropping its footprint"
                )));
            }
            let after = footprint_in(&file, &committed).map_err(|why| {
                refused(format!(
                    "{file}: the committed footprint cannot be read: {why}"
                ))
            })?;
            let widened_trunk = applied
                .iter()
                .find(|plan| format!("plans/{}/plan.md", plan.dir) == file)
                .and_then(|plan| {
                    let text = String::from_utf8(trunk.clone()?).ok()?;
                    let applied = text_with_pending(&text, &plan.widens);
                    Some(Some(applied.text.into_bytes()))
                });
            let allowed = widened_trunk
                .as_ref()
                .map(|bytes| footprint_in(&file, bytes));
            if matches!(allowed, Some(Ok(ref expected)) if *expected == after) {
                continue;
            }
            match footprint_in(&file, &trunk) {
                Ok(before) if before == after => {}
                _ => {
                    return Err(refused(format!(
                        "{file} changes the footprint of its own plan"
                    )))
                }
            }
        }
        Ok(())
    }

    /// Changed `plans/<name>/plan.md` files present at both `tip` and `commit`, with their bytes.
    fn modified_plan_files(
        &self,
        tip: &Oid,
        commit: &Oid,
        code: &'static str,
    ) -> Result<Vec<ModifiedPlan>, LandRefusal> {
        let read = |id: &Oid, file: &str| {
            self.blob_at(id.as_str(), file)
                .map_err(|e| refuse(code, format!("{file} cannot be read: {}", e.detail)))
        };
        let mut out = Vec::new();
        for file in self
            .changed_paths(tip, commit)?
            .into_iter()
            .filter(|path| is_plan_file(path))
        {
            let Some(trunk) = read(tip, &file)? else {
                continue;
            };
            // A deletion is the footprint guard's business.
            let Some(committed) = read(commit, &file)? else {
                continue;
            };
            out.push(ModifiedPlan {
                file,
                trunk,
                committed,
            });
        }
        Ok(out)
    }

    /// Any paths land: a `plans/<name>/plan.md` that is `running` at the trunk tip keeps its `host`. The
    /// admission commit (tip status `ready`) passes. A difference refuses; the caller pushes nothing.
    fn require_host_unchanged(&self, tip: &Oid, commit: &Oid) -> Result<(), LandRefusal> {
        for ModifiedPlan {
            file,
            trunk,
            committed,
        } in self.modified_plan_files(tip, commit, "host-change-refused")?
        {
            if status_in(&file, &trunk).as_deref() != Some("running") {
                continue;
            }
            let host = |bytes: &[u8]| string_key_in(&file, bytes, "host");
            if host(&committed) != host(&trunk) {
                return Err(refuse(
                    "host-change-refused",
                    format!("{file} changes the host of a running plan"),
                ));
            }
        }
        Ok(())
    }

    /// Any land (paths or branch): a `plans/<name>/plan.md` whose trunk bytes carry
    /// `contract: plan-v1` must carry it in the committed bytes too. A deletion stays the footprint
    /// guard's business. Refuses before anything is pushed.
    fn require_plan_marker_kept(&self, tip: &Oid, commit: &Oid) -> Result<(), LandRefusal> {
        for ModifiedPlan {
            file,
            trunk,
            committed,
        } in self.modified_plan_files(tip, commit, "plan-contract-marker-removed")?
        {
            let is_marked = |bytes: &[u8]| {
                string_key_in(&file, bytes, "contract").as_deref() == Some("plan-v1")
            };
            if is_marked(&trunk) && !is_marked(&committed) {
                return Err(refuse(
                    "plan-contract-marker-removed",
                    format!("{file} drops `contract: plan-v1` from its frontmatter"),
                ));
            }
        }
        Ok(())
    }

    fn matches_any(&self, path: &str, globs: &[String]) -> Result<bool, LandRefusal> {
        let scope = fgos_write_scope::canonicalize_all(globs)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        fgos_write_scope::matches(path.as_bytes(), &scope)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))
    }

    /// Like `matches_any`, but a literal `.fgos/` entry in `globs` matches its store path: the commit door
    /// selects the named store files with this rule, so what it will commit must leave the baseline's dirt.
    fn matches_any_including_store(
        &self,
        path: &str,
        globs: &[String],
    ) -> Result<bool, LandRefusal> {
        let scope = fgos_write_scope::canonicalize_all(globs)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        fgos_write_scope::matches_including_store(path.as_bytes(), &scope)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))
    }

    /// Footprint judgment: a tracked `.fgos/` file passes only when the footprint lists it literally.
    /// A regenerated file is judged as before: a store path never passes.
    fn in_footprint(&self, path: &str, footprint: &[String]) -> Result<bool, LandRefusal> {
        let scope = fgos_write_scope::canonicalize_all(footprint)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        let regenerated =
            fgos_write_scope::matches_including_store(path.as_bytes(), &self.regen_files)
                .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        if regenerated {
            return self.matches_any(path, footprint);
        }
        fgos_write_scope::matches_including_store(path.as_bytes(), &scope)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))
    }

    /// Refuse a `--test` path before any gate runs: the candidate must hold it (`land-test-unknown`),
    /// and a file it holds must be one every `{tests}` gate that runs for it can hand to its runner
    /// (`land-test-unrunnable`). Each gate's own command says which suffixes those are, so a `.rs`
    /// path given to a `node` gate is named here instead of after a whole land cycle. When `changed`
    /// is given, gates whose `when` globs skip the candidate are skipped here too; on `--paths` lands
    /// `writes` is not assembled yet before door writes, so `None` judges every `{tests}` gate. A
    /// gate whose runner this door does not know, or a `node` command carrying a loader flag, names
    /// no rule, so it cannot refuse a path; a path the candidate does not hold, and a directory, are
    /// judged by existence alone.
    fn check_tests(
        &self,
        root: &Path,
        changed: Option<&[String]>,
        tests: &[String],
    ) -> Result<(), LandRefusal> {
        let mut runners = Vec::new();
        for gate in &self.config.gates {
            if !gate.run.contains("{tests}") {
                continue;
            }
            if let Some(changed) = changed {
                if !self.any_matches(changed, &gate.when)? {
                    continue;
                }
            }
            if let Some(suffixes) = gate_program(&gate.run)
                .and_then(|(program, args)| program_test_suffixes(&program, &args))
            {
                runners.push(suffixes);
            }
        }
        for t in tests {
            let p = Path::new(t);
            let plain = !p.is_absolute()
                && p.components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)));
            let at = root.join(p);
            if !plain || !at.exists() {
                return Err(refuse(
                    "land-test-unknown",
                    format!("{t} is not in {}", root.display()),
                ));
            }
            if !at.is_file() {
                continue;
            }
            for accepted in &runners {
                if !accepted.iter().any(|suffix| t.ends_with(suffix)) {
                    return Err(refuse(
                        "land-test-unrunnable",
                        format!(
                            "{t}: the gate that runs {{tests}} accepts only {}",
                            accepted.join(", ")
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Whether `when` is empty (always) or matches at least one of `changed`.
    fn any_matches(&self, changed: &[String], when: &[String]) -> Result<bool, LandRefusal> {
        if when.is_empty() {
            return Ok(true);
        }
        for path in changed {
            if self.matches_any(path, when)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Run the gates whose `when` matches a changed path, in order, stopping at the first failure. A gate already in
    /// `kept` (passed on an earlier attempt and not invalidated) is not run again and stays in the answer, marked
    /// reused. `outside` times each gate that runs as a step outside the merge slot.
    fn run_gates(
        &self,
        cwd: &Path,
        changed: &[String],
        tests: &[String],
        base: &Oid,
        (kept, outside): (Option<GatesPassed>, bool),
        id: &str,
    ) -> Result<GatesPassed, LandRefusal> {
        let kept = kept.unwrap_or_default();
        let mut passed = GatesPassed::default();
        let quoted_base = shell_quote(base.as_str());
        let quoted = tests
            .iter()
            .map(|t| shell_quote(t))
            .collect::<Vec<_>>()
            .join(" ");
        let mut plan_dirs = BTreeSet::new();
        for path in changed {
            if let Some(plan_dir) = plan_dir_of(path) {
                if cwd.join(&plan_dir).join("plan.md").is_file() {
                    plan_dirs.insert(plan_dir);
                }
            }
        }
        let quoted_plans = plan_dirs
            .iter()
            .map(|d| format!("--plan {}", shell_quote(d)))
            .collect::<Vec<_>>()
            .join(" ");
        let quoted_crates = changed_crates(cwd, changed).join(" ");
        for (index, gate) in self.config.gates.iter().enumerate() {
            if let Some(earlier) = kept.gates.iter().find(|g| g.index == index) {
                passed.gates.push(earlier.clone());
                continue;
            }
            if !self.any_matches(changed, &gate.when)? {
                continue;
            }
            if gate.run.contains("{plans}") && plan_dirs.is_empty() {
                continue;
            }
            if gate.run.contains("{crates}") && quoted_crates.is_empty() {
                continue;
            }
            let command = gate
                .run
                .replace("{tests}", &quoted)
                .replace("{plans}", &quoted_plans)
                .replace("{base}", &quoted_base)
                .replace("{crates}", &quoted_crates);
            self.progress("gate", Some(&gate.run));
            let started = Instant::now();
            let ran = || self.run_logged(cwd, &command, &gate.run, id, "land-gate-failed");
            let output = if outside {
                self.hold.outside_step(&format!("gate:{}", gate.run), ran)
            } else {
                ran()
            }
            .map_err(|mut refusal| {
                // Only a gate that ran and exited non-zero seals a log; a spawn or log-open failure has none.
                let ran_and_failed = refusal.gate_log.is_some();
                if let Some(repair) = check_repair_command(&gate.run).filter(|_| ran_and_failed) {
                    refusal.detail = format!("{}\nrepair: {repair}", refusal.detail);
                }
                refusal
            })?;
            passed.gates.push(PassedGate {
                index,
                run: gate.run.clone(),
                ms: millis_since(started),
                reports: output
                    .lines()
                    .filter_map(|l| l.strip_prefix(GATE_REPORT_PREFIX))
                    .map(str::to_owned)
                    .collect(),
                reused: false,
                slotted: !outside,
            });
        }
        Ok(passed)
    }

    /// Take a slot of the target pool for this attempt, before any candidate checkout of it exists: a free slot at
    /// once, else wait up to `BUSY_CEILING_MS` (phase and step `target-wait`), else refuse `land-target-busy` naming
    /// the holders. An attempt that already holds one keeps it.
    fn take_target_slot(&self) -> Result<(), LandRefusal> {
        use fgos_holder_lock::{Acquire, LockScope, ScopeError, Wait};
        if self.target.borrow().is_some() {
            return Ok(());
        }
        let fgos_dir = self.ports.repo.trusted_main_root().join(".fgos");
        let unavailable = |e: ScopeError| refuse("land-target-unavailable", e.to_string());
        // One sweep over the slots: the first free one, else every slot's busy answer.
        let sweep = || -> Result<Result<TargetSlot, Vec<ScopeError>>, LandRefusal> {
            let mut busy = Vec::new();
            for k in 0..TARGET_POOL_SLOTS {
                let params = std::collections::BTreeMap::from([
                    (
                        "fgosDir".to_owned(),
                        fgos_dir.to_string_lossy().into_owned(),
                    ),
                    ("k".to_owned(), k.to_string()),
                ]);
                let mut scope = LockScope::seeded(Vec::new()).map_err(unavailable)?;
                match scope.acquire(TARGET_POOL, &params, Wait::Try) {
                    Ok(_) => return Ok(Ok(TargetSlot { k, _scope: scope })),
                    Err(e) => {
                        let held = matches!(
                            &e,
                            ScopeError::Acquire { acquire, .. }
                                if matches!(acquire.as_ref(), Acquire::Held { .. } | Acquire::Timeout { .. })
                        );
                        if !held {
                            return Err(unavailable(e));
                        }
                        busy.push(e);
                    }
                }
            }
            Ok(Err(busy))
        };
        let asked = Instant::now();
        let deadline = asked + Duration::from_millis(fgos_holder_lock::BUSY_CEILING_MS);
        let mut shown = false;
        let taken = loop {
            let busy = match sweep()? {
                Ok(slot) => break slot,
                Err(busy) => busy,
            };
            if !shown {
                self.progress("target-wait", None);
                shown = true;
            }
            let now = Instant::now();
            if now >= deadline {
                self.push_target_wait(asked);
                let holders: Vec<String> = busy.iter().map(ToString::to_string).collect();
                return Err(refuse(
                    "land-target-busy",
                    format!(
                        "every slot of the land target pool stayed held for {} minutes: {}",
                        fgos_holder_lock::BUSY_CEILING_MS / 60_000,
                        holders.join("; ")
                    ),
                ));
            }
            std::thread::sleep(TARGET_POOL_STEP.min(deadline - now));
        };
        self.push_target_wait(asked);
        let root = self.ports.repo.trusted_main_root().join(LAND_CARGO_TARGET);
        if !std::fs::symlink_metadata(&root).is_ok_and(|meta| meta.file_type().is_symlink())
            && std::fs::create_dir_all(&root).is_ok()
        {
            let _ = fgos_git::write_cachedir_tag(&root);
        }
        *self.target.borrow_mut() = Some(taken);
        self.progress("target-held", None);
        Ok(())
    }

    fn push_target_wait(&self, asked: Instant) {
        self.hold.outside.borrow_mut().push(TailStep {
            name: "target-wait".to_owned(),
            ms: millis_since(asked),
        });
    }

    /// Free this attempt's target pool slot, if it holds one.
    fn release_target_slot(&self) {
        self.target.borrow_mut().take();
    }

    /// The checks that refuse a branch attempt before it takes a target slot or builds a candidate: a dirty
    /// main-checkout path the branch writes (the rule the prepare applies, read-only here) and the machine's
    /// capacity hold.
    fn refuse_early(&self, source: &Oid, target: &Oid, dest: &str) -> Result<(), LandRefusal> {
        let p = self.ports;
        if self.main_checks_out(dest)? {
            let base = self.merge_base(target, source)?;
            let paths = self.changed_paths(&base, source)?;
            if let Some(path) = p
                .git
                .main_checkout_overlap(p.repo, &paths, None, None)
                .map_err(from_git)?
            {
                return Err(refuse(
                    "main-checkout-dirty-overlap",
                    format!("dirty path {path} is written by the land"),
                ));
            }
        }
        if let Some(hold) = p.capacity.and_then(|capacity| capacity()) {
            return Err(refuse("capacity-held", hold));
        }
        Ok(())
    }

    /// Whether the main checkout (the first worktree Git lists) has `dest` checked out, so a land onto `dest` writes
    /// the main checkout's files.
    fn main_checks_out(&self, dest: &str) -> Result<bool, LandRefusal> {
        let p = self.ports;
        let page = p.git.list_worktrees(p.repo, None, 1).map_err(from_git)?;
        Ok(page
            .entries
            .first()
            .is_some_and(|main| main.branch.as_ref().map(|b| b.as_str()) == Some(dest)))
    }

    /// Tell the caller's progress callback which step the land reached.
    fn progress(&self, phase: &str, gate: Option<&str>) {
        if let Some(progress) = self.hooks.progress {
            progress(phase, gate, self.hold.attempt.get());
        }
    }

    /// The land's clock: the injected one, else the system's.
    fn now(&self) -> Instant {
        self.hooks.now.map_or_else(Instant::now, |now| now())
    }

    fn log_path(&self, id: &str, suffix: &str) -> PathBuf {
        self.ports.log_dir.join(format!("{id}.log{suffix}"))
    }

    /// Run one command with its full output in a log. A failure seals the log under `<id>.log`, and the refusal names it with the lines that show what failed.
    fn run_logged(
        &self,
        cwd: &Path,
        command: &str,
        shown: &str,
        id: &str,
        code: &str,
    ) -> Result<String, LandRefusal> {
        let partial = self.log_path(id, ".partial");
        let open = || -> std::io::Result<File> {
            std::fs::create_dir_all(self.ports.log_dir)?;
            let mut file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&partial)?;
            writeln!(file, "$ {command}")?;
            Ok(file)
        };
        let file = open().map_err(|e| refuse(code, format!("{shown}: output log: {e}")))?;
        let slot = self.target.borrow().as_ref().map(|slot| slot.k);
        let target = land_cargo_target(self.ports.repo.trusted_main_root(), slot);
        let run = format!(
            "[ -n \"$CARGO_TARGET_DIR\" ] || export CARGO_TARGET_DIR={}; {command}",
            shell_quote(&target.to_string_lossy())
        );
        let ok = self
            .ports
            .runner
            .run(cwd, &run, &file)
            .map_err(|e| refuse(code, format!("{shown}: {e}")))?;
        if ok {
            // A command that passed leaves no log; only the failing one is kept. Its output is returned.
            let output = std::fs::read(&partial)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default();
            let _ = std::fs::remove_file(&partial);
            return Ok(output);
        }
        let _ = keep_log_end(&partial);
        let sealed = self.log_path(id, "");
        let (digest, gate_log) = match std::fs::rename(&partial, &sealed) {
            Ok(()) => (failure_digest(&sealed), Some(sealed)),
            Err(_) => (failure_digest(&partial), Some(partial)),
        };
        let mut refusal = refuse(code, format!("{shown}: {digest}"));
        if let Some(path) = &gate_log {
            refusal.detail = format!("{}\nfull output: {}", refusal.detail, path.display());
        }
        refusal.gate_log = gate_log;
        Err(refusal)
    }

    fn land_branch(&self, command: &LandCommand, branch: &str) -> Result<LandOutcome, LandRefusal> {
        let target = self.target_branch(command)?;
        let mut retries = 0;
        let mut rereads = 0;
        let mut gated: Option<Gated> = None;
        let first = self.now();
        let mut attempt_ms: Vec<u64> = Vec::new();
        loop {
            let began = self.now();
            self.hold
                .attempt
                .set(u32::try_from(attempt_ms.len() + 1).unwrap_or(u32::MAX));
            let attempt = self.branch_attempt(command, branch, &target, retries, gated.as_ref());
            // Whatever the attempt answered, its target slot is free before the next one or the answer.
            self.release_target_slot();
            let attempt = attempt?;
            let ended = self.now();
            attempt_ms.push(
                u64::try_from(ended.saturating_duration_since(began).as_millis())
                    .unwrap_or(u64::MAX),
            );
            // A land that keeps losing races stops at the first retry decision past its budget.
            if !matches!(attempt, Attempt::Landed(_))
                && ended.saturating_duration_since(first) > RETRY_BUDGET
            {
                return Err(refuse(
                    "land-retries-exhausted",
                    format!(
                        "the land lost the race on {} attempts over its retry budget of {} minutes \
                         (attempt milliseconds: {})",
                        attempt_ms.len(),
                        RETRY_BUDGET.as_secs() / 60,
                        attempt_ms
                            .iter()
                            .map(u64::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ));
            }
            match attempt {
                Attempt::Landed(mut outcome) => {
                    self.hold.step("remove-worktree", || {
                        self.clean_landed_worktree(branch, &target, &mut outcome)
                    });
                    self.hold.step("delete-branch", || {
                        self.delete_merged_branch(branch, &target, &mut outcome)
                    });
                    return Ok(outcome);
                }
                // The slot-first attempt loses nothing when another writer moves the target before it holds the
                // slot: it reads the target again without spending a retry, a bounded number of times.
                Attempt::TargetMoved(_) | Attempt::Regate if retries >= MAX_RETRIES => {
                    rereads += 1;
                    if rereads > MAX_REREADS {
                        return Err(refuse(
                            "land-retries-exhausted",
                            format!(
                                "the target moved under {rereads} attempts to take the merge slot"
                            ),
                        ));
                    }
                    if matches!(attempt, Attempt::Regate) {
                        gated = None;
                    }
                }
                Attempt::RemoteMoved(_) if retries >= MAX_RETRIES => {
                    return Err(refuse(
                        "land-retries-exhausted",
                        format!("the remote moved on every one of {} attempts", retries + 1),
                    ))
                }
                Attempt::Regate => {
                    retries += 1;
                    gated = None;
                }
                Attempt::RemoteMoved(passed) | Attempt::TargetMoved(passed) => {
                    retries += 1;
                    // An attempt that lost the race before its gates keeps what an earlier one passed.
                    // From the next attempt's side, every gate it holds was passed by an earlier one.
                    if let Some(mut passed) = passed {
                        passed.passed = std::mem::take(&mut passed.passed).into_reused();
                        gated = Some(passed);
                    }
                }
            }
        }
    }

    fn clean_landed_worktree(&self, branch: &str, target_branch: &str, outcome: &mut LandOutcome) {
        clean_landed_worktree(self.ports, branch, target_branch, outcome);
    }

    /// After a branch land, delete the landed branch through the Git door when its tip is on the target;
    /// report it instead when it carries commits the target lacks or the door refuses. The deleted tip
    /// is recorded in `outcome.branch_deleted`. Never fails the land, which is already delivered.
    fn delete_merged_branch(&self, branch: &str, target_branch: &str, outcome: &mut LandOutcome) {
        let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
        if short == target_branch {
            return;
        }
        let decided = (|| -> Result<Option<(RefName, Oid)>, LandRefusal> {
            let name = ref_name(&format!("refs/heads/{short}"))?;
            let Some(tip) = self.resolve(name.as_str())? else {
                return Ok(None);
            };
            let Some(target) = self.resolve(&format!("refs/heads/{target_branch}"))? else {
                return Ok(None);
            };
            // Merged means the branch tip is the merge base of the two: every commit is on the target.
            if self.merge_base(&target, &tip)? == tip {
                Ok(Some((name, tip)))
            } else {
                Err(refuse(
                    "land-branch-unmerged",
                    "it is not an ancestor of the target (a squash land keeps its branch)",
                ))
            }
        })();
        let (name, tip) = match decided {
            Ok(Some(found)) => found,
            Ok(None) => return,
            Err(refusal) => {
                outcome.branch_kept = Some(format!("{short} kept: {}", refusal.detail));
                return;
            }
        };
        let id = self.id();
        match self.ports.git.delete_ref(
            self.ports.repo,
            vec![],
            &name,
            &tip,
            self.ports.writer,
            &id,
        ) {
            Ok(_) => outcome.branch_deleted = Some(format!("{short} at {}", tip.as_str())),
            Err(e) => outcome.branch_kept = Some(format!("{short} kept: {}", from_git(e).detail)),
        }
    }

    /// Count the time spent asking for the merge slot, and time it as the outside step `slot-wait`.
    fn record_slot_wait(&self, asked: Instant, taken: Instant) {
        self.hold.record_slot_wait(asked, taken);
    }

    fn prepare(
        &self,
        command: &LandCommand,
        source: &Oid,
        target: &Oid,
        dest: &str,
        files: Vec<LandFile>,
    ) -> Result<(fgos_git::LandSession, String), LandRefusal> {
        let id = self.id();
        let request = branch_request(command, source, target, dest, files);
        self.progress("slot-wait", None);
        let asked = Instant::now();
        let session = self
            .ports
            .git
            .prepare_land(
                self.ports.repo,
                vec![],
                &request,
                self.ports.writer,
                &id,
                &wal::OsFileSystem,
                self.ports.slot_wait_ms,
            )
            .map_err(|e| {
                // The wait ended in a refusal (a moved target, a busy ceiling): it still took the time it took,
                // minus any brief hold after the slot was taken.
                self.hold
                    .record_refused_prepare(asked, Instant::now(), e.detail.as_deref());
                at("prepare")(e)
            })?;
        let taken = session.slot_taken().unwrap_or_else(Instant::now);
        self.record_slot_wait(asked, taken);
        self.hold.start(taken);
        self.progress("slot-held", None);
        Ok((session, id))
    }

    /// Release the candidate worktree of a land that published. The land is delivered whatever this
    /// returns: a cleanup that is deferred (a lock held, a checkout still reconciling) stays for
    /// `fgos git recover`, which frees finished chains, so it never fails the land.
    fn release_delivered(&self, session: fgos_git::LandSession, id: &str) {
        drop(session);
        self.hold.stop();
        self.note_release_load();
        let _ = self.hold.step("release-candidate", || {
            self.ports.git.acknowledge_land(
                self.ports.repo,
                self.ports.writer,
                id,
                "supervision-land-delivered",
                &wal::OsFileSystem,
            )
        });
    }

    /// Drop a session that published nothing, settle its chain and release its candidate worktree
    /// and pins, so an abandoned attempt leaves no pending operation and keeps no target ref busy.
    fn abandon(&self, session: fgos_git::LandSession, id: &str) -> Result<(), LandRefusal> {
        drop(session);
        self.hold.stop();
        let (git, repo, writer) = (self.ports.git, self.ports.repo, self.ports.writer);
        let wait = fgos_holder_lock::BUSY_CEILING_MS;
        git.recover_land_within(repo, vec![], writer, id, wait)
            .map_err(at("settle abandoned attempt"))?;
        let deferred = git
            .acknowledge_land_within(
                repo,
                writer,
                id,
                "supervision-land-abandoned",
                &wal::OsFileSystem,
                wait,
            )
            .map_err(at("release abandoned attempt"))?;
        if deferred.is_empty() {
            Ok(())
        } else {
            Err(refuse(
                "land-recovery-required",
                format!(
                    "abandoned attempt {id} kept its candidate: {}; run `fgos git recover`",
                    deferred.join("; ")
                ),
            ))
        }
    }

    fn branch_attempt(
        &self,
        command: &LandCommand,
        branch: &str,
        target_branch: &str,
        retries: u32,
        gated: Option<&Gated>,
    ) -> Result<Attempt, LandRefusal> {
        let p = self.ports;
        self.hold.reset();
        let dest = format!("refs/heads/{target_branch}");
        // No merge slot is held yet, so none is lent: a dead writer's chain this catch-up settles
        // runs under the slot the settle takes itself, and a busy slot keeps the original refusal.
        self.progress("sync", None);
        self.hold
            .outside_step("sync", || self.sync_target(target_branch, &|| Ok(vec![])))?;
        let source = self
            .resolve(&format!(
                "refs/heads/{}",
                branch.strip_prefix("refs/heads/").unwrap_or(branch)
            ))?
            .ok_or_else(|| {
                refuse(
                    "land-branch-unknown",
                    format!("{branch} is not a local branch"),
                )
            })?;
        let target = self
            .resolve(&dest)?
            .ok_or_else(|| refuse("land-target-unknown", format!("{dest} is absent")))?;
        // The footprint judges what the branch itself carries (merge base to source). A regenerated
        // file is exempt only through the regeneration this land performs, never as a branch edit.
        if let Some(footprint) = &command.footprint {
            let base = self.merge_base(&target, &source)?;
            let outside: Vec<String> = self
                .changed_paths(&base, &source)?
                .into_iter()
                // With the backlog port the door writes the index itself, so the branch's own bytes for
                // it are never what lands and are not judged.
                .filter(|path| self.ports.backlog_index.is_none() || path != BACKLOG_INDEX)
                .map(|path| self.in_footprint(&path, footprint).map(|ok| (ok, path)))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .filter(|(ok, _)| !ok)
                .map(|(_, path)| path)
                .collect();
            if !outside.is_empty() {
                return Err(refuse("land-outside-footprint", outside.join(", ")));
            }
        }
        self.refuse_early(&source, &target, &dest)?;
        let merged = p
            .git
            .merge_tree(p.repo, &target, &source)
            .map_err(from_git)?;
        let conflicted: Vec<String> = merged.conflicted_paths.iter().map(|b| lossy(b)).collect();
        let mut undeclared = Vec::new();
        for c in &conflicted {
            let matched =
                fgos_write_scope::matches_including_store(c.as_bytes(), &self.regen_files)
                    .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?;
            // The index is the door's to write: a conflict in it is settled by the generator below.
            let door_index = self.ports.backlog_index.is_some() && c == BACKLOG_INDEX;
            if !matched && !door_index {
                undeclared.push(c.as_str());
            }
        }
        if !undeclared.is_empty() {
            return Err(refuse("land-conflict-aborted", undeclared.join(", ")));
        }
        let mut base_files = Vec::new();
        let mut conflicted_branch = Vec::new();
        for path in &conflicted {
            base_files.push(LandFile {
                path: path.clone(),
                bytes: self.blob_at(target.as_str(), path)?,
            });
            conflicted_branch.push(LandFile {
                path: path.clone(),
                bytes: self.blob_at(source.as_str(), path)?,
            });
        }

        // Optimistic: gate on the tip just read, outside the merge slot, unless gates already passed on
        // a trunk this one differs from only by paths no gate or regeneration names. Every attempt settles the
        // files of its merge result outside the slot too (door files, widens, regeneration), so the slotted step
        // prepares once with all of them and never releases the slot to prepare again. The slot is then taken only
        // to re-read the tip, re-merge, push and publish. The attempt after the last lost race gates under the slot
        // it takes first, so a land on one machine ends.
        let optimistic = retries < MAX_RETRIES;
        let at = (&source, &target, dest.as_str());
        let reuse = self.reusable(gated, &source, &target, None)?;
        // Whole reuse skips every gate; a partial one keeps the gates the move did not touch and runs the rest.
        let mut whole = reuse.as_ref().is_some_and(|r| r.complete);
        let mut fresh = None;
        let (files, outside_checkpoint, raw_door, regenerated) = match (gated, whole) {
            (Some(g), true) if g.target == target => {
                // Reusing gates from this exact target tip: keep `g.files` and let `drive` compare against under-slot `checkpoint_paths`.
                let ckpt = self.checkpoint_paths_from(&g.files)?;
                (
                    g.files.clone(),
                    ckpt,
                    g.raw_door.clone(),
                    g.regenerated.clone(),
                )
            }
            (Some(g), true) => {
                let planned = self.plan_outside_slot(
                    command,
                    at,
                    base_files.clone(),
                    &conflicted_branch,
                    Outside::Carried {
                        carried: &g.regenerated,
                        gated: g,
                        run_gates: optimistic,
                    },
                )?;
                whole = planned.whole_reuse;
                fresh = planned.gated;
                (
                    planned.files,
                    planned.checkpoint_paths,
                    planned.raw_door,
                    planned.regenerated,
                )
            }
            _ if optimistic => {
                let planned = self.plan_outside_slot(
                    command,
                    at,
                    base_files.clone(),
                    &conflicted_branch,
                    Outside::Gate(gated),
                )?;
                fresh = planned.gated;
                (
                    planned.files,
                    planned.checkpoint_paths,
                    planned.raw_door,
                    planned.regenerated,
                )
            }
            _ => {
                let planned = self.plan_outside_slot(
                    command,
                    at,
                    base_files.clone(),
                    &conflicted_branch,
                    Outside::Files,
                )?;
                (
                    planned.files,
                    planned.checkpoint_paths,
                    planned.raw_door,
                    planned.regenerated,
                )
            }
        };
        // Only the attempt that gates under the merge slot keeps its target slot into it; every other attempt's
        // gates have ended, so its target slot is free before it asks for the merge slot.
        if optimistic || whole {
            self.release_target_slot();
        }
        let gated = fresh.as_ref().or(gated);
        let prepared = match self.prepare(command, &source, &target, &dest, files.clone()) {
            Ok(prepared) => prepared,
            // Another land took the slot first and moved the target: start over from a fresh fetch,
            // keeping the gates this attempt passed for the retry to reuse or replace.
            Err(refusal) if refusal.code == "land-target-changed" => {
                return Ok(Attempt::TargetMoved(fresh))
            }
            Err(refusal) => return Err(refusal),
        };
        let mut live = Some(prepared);
        let attempt = self.drive(
            command,
            (&source, &target, &dest, target_branch),
            files,
            &base_files,
            &outside_checkpoint,
            &raw_door,
            &regenerated,
            &mut live,
            retries,
            gated,
        );
        // A lost race keeps the gates this attempt passed outside the slot.
        let attempt = match (attempt, fresh) {
            (Ok(Attempt::RemoteMoved(None)), Some(fresh)) => Ok(Attempt::RemoteMoved(Some(fresh))),
            (Ok(Attempt::TargetMoved(None)), Some(fresh)) => Ok(Attempt::TargetMoved(Some(fresh))),
            (attempt, _) => attempt,
        };
        if let Some((session, id)) = live.take() {
            // Nothing may stay pending after a refusal or a lost race: the door settles its own
            // operation. A crash never reaches here, and `fgos git recover` owns that case.
            if let Err(e) = self.abandon(session, &id) {
                return match attempt {
                    Err(mut refusal) => {
                        refusal.cleanup_note = Some(format!("settling it failed: {}", e.detail));
                        Err(refusal)
                    }
                    Ok(_) => Err(e),
                };
            }
        }
        attempt
    }

    /// Leave the session unsettled: the remote or main may already have moved, so only
    /// `fgos git recover` may decide what happened.
    fn unsettled(
        &self,
        live: &mut Option<(fgos_git::LandSession, String)>,
        mut refusal: LandRefusal,
    ) -> LandRefusal {
        live.take();
        self.hold.stop();
        // After a push or publish was tried the answer is recovery, never busy: a retry would only
        // meet the pending operation again.
        refusal.retryable = false;
        name_recovery(refusal)
    }

    /// Merge the branch onto `target` in an unslotted gate candidate, with no merge slot held, and settle the
    /// files of the merge result: the door's own files, the settled widens and the regeneration (or the files an
    /// earlier regeneration produced, for `Outside::Carried`). With `Outside::Gate` the gates run too, and what
    /// passes is the `Gated` the slotted step reuses when the trunk did not move under it in a path any gate or the
    /// regeneration names. The candidate is scratch: a fresh worktree is merged again under the slot, so nothing a
    /// gate leaves here reaches the landed tree.
    fn plan_outside_slot(
        &self,
        command: &LandCommand,
        (source, target, dest): (&Oid, &Oid, &str),
        mut files: Vec<LandFile>,
        conflicted_branch: &[LandFile],
        mode: Outside<'_>,
    ) -> Result<Planned, LandRefusal> {
        let p = self.ports;
        let log_id = self.id();
        // The carried files belong to the candidate the door files are computed on, as they do to the slotted one.
        if let Outside::Carried { carried, .. } = &mode {
            files.retain(|f| !carried.iter().any(|r| r.path == f.path));
            files.extend(carried.iter().cloned());
        }
        // The target slot is held before the candidate checkout exists, so every output in it is older than the
        // sources the candidate builds.
        self.take_target_slot()?;
        self.progress("candidate", None);
        let mut gate = self.hold.outside_step("candidate", || {
            let request = branch_request(command, source, target, dest, files.clone());
            p.git
                .gate_candidate(p.repo, &request, p.writer, &self.id())
                .map_err(at("prepare"))
        })?;
        // The candidate as the rest of the door reads it: a path, the commits and the tree.
        let current = |g: &fgos_git::GateCandidate<'_>| LandCandidate {
            worktree: g.worktree.clone(),
            source: g.source.clone(),
            target: g.target.clone(),
            candidate: g.candidate.clone(),
            tree: g.tree.clone(),
            tree_digest: String::new(),
        };
        let planned = (|| -> Result<Planned, LandRefusal> {
            let candidate = current(&gate);
            // The settled widens belong to the slotted candidate; this ledger only lets the same bytes be gated.
            let mut ledger = WidenLedger::default();
            self.progress("door-files", None);
            let (door_files, checkpoint_paths) = self.hold.outside_step("door-files", || {
                let (door_files, checkpoint_paths) =
                    self.candidate_door_files(command, &candidate, (source, target), &mut ledger)?;
                let door_files = self.door_or_widen_files(
                    command,
                    &candidate,
                    (source, target),
                    (door_files, &files),
                    &mut ledger,
                )?;
                Ok::<_, LandRefusal>((door_files, checkpoint_paths))
            })?;
            let mut raw_door = Vec::with_capacity(door_files.len());
            for d in &door_files {
                let bytes = match std::fs::read(candidate.worktree.join(&d.path)) {
                    Ok(b) => Some(b),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                    Err(e) => {
                        return Err(refuse(
                            "land-backlog-item-unreadable",
                            format!("{}: {e}", d.path),
                        ))
                    }
                };
                raw_door.push(LandFile {
                    path: d.path.clone(),
                    bytes,
                });
            }
            let mut carried_kept = None;
            let mut regenerated_files = Vec::new();
            if let Outside::Carried {
                carried,
                gated: earlier,
                run_gates,
            } = &mode
            {
                overlay(&mut files, door_files.clone());
                overlay(&mut files, carried.to_vec());
                // Apply the one shared reuse rule: if any configured gate's `when` matches a differing path,
                // either run only the affected gates here (`run_gates`) or hand back partial reuse for the slot.
                let reuse = self.reusable(Some(earlier), source, target, Some(&files))?;
                let whole_reuse = reuse.as_ref().is_some_and(|r| r.complete);
                if whole_reuse || !run_gates {
                    return Ok(Planned {
                        files,
                        raw_door,
                        gated: None,
                        checkpoint_paths,
                        regenerated: carried.to_vec(),
                        whole_reuse,
                    });
                }
                let apply: Vec<LandFile> = door_files
                    .into_iter()
                    .filter(|d| !carried.iter().any(|c| c.path == d.path))
                    .collect();
                if !apply.is_empty() {
                    gate.apply_files(&apply).map_err(at("door files"))?;
                }
                regenerated_files = carried.to_vec();
                carried_kept = Some(reuse.map(|r| r.passed).unwrap_or_default());
            } else {
                // The door's files are written into this one candidate, which then carries them as its commit.
                let door_paths: Vec<String> = door_files.iter().map(|d| d.path.clone()).collect();
                if !door_files.is_empty() {
                    gate.apply_files(&door_files).map_err(at("door files"))?;
                    overlay(&mut files, door_files);
                }
                let remaining_conflicts: Vec<&LandFile> = conflicted_branch
                    .iter()
                    .filter(|c| !door_paths.iter().any(|p| p == &c.path))
                    .collect();
                if let Some(regen) = &self.config.regenerate {
                    let candidate = current(&gate);
                    let regenerates = if regen.when.is_empty() {
                        true
                    } else {
                        let oid = oid_of(p.repo, &candidate.candidate)?;
                        let changed = self.changed_paths(target, &oid)?;
                        self.any_matches(&changed, &regen.when)?
                    };
                    if !regenerates {
                        if !remaining_conflicts.is_empty() {
                            let names: Vec<&str> = remaining_conflicts
                                .iter()
                                .map(|c| c.path.as_str())
                                .collect();
                            return Err(refuse_unsettled_conflicts(&names));
                        }
                    } else {
                        // Run once normally, or twice when conflicted listed paths remain so we never
                        // drop branch edits unless both sides regenerate to the same bytes.
                        self.progress("regenerate", None);
                        let regenerated = self.hold.outside_step("regenerate", || {
                            if remaining_conflicts.is_empty() {
                                self.regenerate(&candidate, regen, &log_id)
                            } else {
                                self.regenerate_and_compare(
                                    &candidate,
                                    regen,
                                    &log_id,
                                    &remaining_conflicts,
                                )
                            }
                        })?;
                        if let Some(regenerated) = regenerated {
                            gate.apply_files(&regenerated)
                                .map_err(at("regenerated files"))?;
                            overlay(&mut files, regenerated.clone());
                            regenerated_files = regenerated;
                        }
                    }
                } else if !remaining_conflicts.is_empty() {
                    let names: Vec<&str> = remaining_conflicts
                        .iter()
                        .map(|c| c.path.as_str())
                        .collect();
                    return Err(refuse_unsettled_conflicts(&names));
                }
            }
            if matches!(mode, Outside::Files) {
                return Ok(Planned {
                    files,
                    raw_door,
                    gated: None,
                    checkpoint_paths,
                    regenerated: regenerated_files,
                    whole_reuse: false,
                });
            }
            let candidate = current(&gate);
            let candidate_oid = oid_of(p.repo, &candidate.candidate)?;
            self.require_plan_marker_kept(target, &candidate_oid)?;
            let changed = self.changed_paths(target, &candidate_oid)?;
            self.check_tests(&candidate.worktree, Some(&changed), &command.tests)?;
            let kept = match mode {
                Outside::Gate(earlier) => self
                    .reusable(earlier, source, target, Some(&files))?
                    .map(|r| r.passed),
                _ => carried_kept,
            };
            let passed = self.run_gates(
                &candidate.worktree,
                &changed,
                &command.tests,
                target,
                (kept, true),
                &log_id,
            )?;
            // A gate that changed tracked or staged candidate bytes means the gated tree is not the candidate.
            self.require_clean_candidate(&candidate)?;
            Ok(Planned {
                gated: Some(Gated {
                    target: target.clone(),
                    source: source.clone(),
                    passed,
                    regenerated: regenerated_files.clone(),
                    files: files.clone(),
                    raw_door: raw_door.clone(),
                }),
                files,
                raw_door,
                checkpoint_paths,
                regenerated: regenerated_files,
                whole_reuse: false,
            })
        })();
        // Dropping the candidate removes its worktree through the Git door, untracked gate output included.
        drop(gate);
        planned
    }

    /// Everything after prepare: regenerate, gate, push, publish. `live` holds the session until
    /// it publishes; whatever is still in it when this returns is settled by the caller.
    /// Portfolio-feeding paths carried by an earlier `checkpoint_files` inside `files`.
    fn checkpoint_paths_from(&self, files: &[LandFile]) -> Result<Vec<String>, LandRefusal> {
        if self.checkpoint.is_none() {
            return Ok(Vec::new());
        }
        let globs = Self::index_feeding_globs();
        let mut paths = Vec::new();
        for f in files {
            if fgos_write_scope::matches(f.path.as_bytes(), &globs)
                .map_err(|e| refuse("land-request-invalid", e.to_string()))?
            {
                paths.push(f.path.clone());
            }
        }
        Ok(paths)
    }

    #[allow(clippy::too_many_arguments)]
    fn drive(
        &self,
        command: &LandCommand,
        (source, target, dest, target_branch): (&Oid, &Oid, &str, &str),
        mut files: Vec<LandFile>,
        base_files: &[LandFile],
        outside_checkpoint: &[String],
        raw_door: &[LandFile],
        regenerated: &[LandFile],
        live: &mut Option<(fgos_git::LandSession, String)>,
        retries: u32,
        gated: Option<&Gated>,
    ) -> Result<Attempt, LandRefusal> {
        let p = self.ports;
        // The trunk and branch tip are what the slotted step prepared, so this is what the attempt's
        // gates, passed earlier, are judged against, together with any difference in the merge-result files.
        let reuse = self.reusable(gated, source, target, Some(&files))?;
        let whole = reuse.as_ref().is_some_and(|r| r.complete);
        if retries < MAX_RETRIES && !whole {
            // Optimistic attempt (every one before the last): never gate under the slot; release it, count a lost race and gate again.
            return Ok(Attempt::RemoteMoved(None));
        }
        let no_candidate = || {
            refuse(
                "land-recovery-required",
                "no candidate; run `fgos git recover`",
            )
        };
        // The merge result carries the index the generator writes from its own rows, plans and
        // discussions whenever the merged change touches one of them.
        let candidate = live
            .as_ref()
            .and_then(|(session, _)| session.candidate().cloned())
            .ok_or_else(no_candidate)?;
        let mut ledger = WidenLedger::default();
        let (door_files, under_checkpoint) = {
            // Restore the outside pass's door/widen overwrites temporarily so the slotted pass sees
            // the raw branch merge rather than its own earlier rendered/archived bytes.
            let mut restore_raw = DoorWrites::new(&candidate.worktree);
            let out = (|| {
                for raw in raw_door {
                    match &raw.bytes {
                        Some(bytes) => restore_raw.put(&raw.path, bytes),
                        None => restore_raw.remove(&raw.path),
                    }
                    .map_err(|why| refuse("land-checkpoint-unwritable", why))?;
                }
                let (door_files, under_checkpoint) =
                    self.candidate_door_files(command, &candidate, (source, target), &mut ledger)?;
                let door_files = self.door_or_widen_files(
                    command,
                    &candidate,
                    (source, target),
                    (door_files, &files),
                    &mut ledger,
                )?;
                Ok((door_files, under_checkpoint))
            })();
            match out {
                Err(refusal) => return Err(restore_raw.restore_into(refusal)),
                Ok(v) => {
                    if let Some(note) = restore_raw.restore() {
                        return Err(refuse("land-backlog-restore-failed", note));
                    }
                    v
                }
            }
        };
        let stale_checkpoint: Vec<&String> = outside_checkpoint
            .iter()
            .filter(|path| {
                !under_checkpoint.contains(path) && !door_files.iter().any(|d| &d.path == *path)
            })
            .collect();
        // The files settled outside the slot match the slotted attempt: if a new door file is missing or an
        // outside-slot checkpoint file was skipped/settled since then, never land the stale tree.
        if (!door_files.is_empty() && !already_in(&files, &door_files))
            || !stale_checkpoint.is_empty()
        {
            // Gates that passed outside the slot ran on a tree with stale or missing bytes: never land it.
            // Release the slot and have the next attempt gate the tree again. An attempt that still has to gate
            // (no reusable gates) gates after this prepare, so it takes the clean files in.
            if reuse.is_some() {
                return Ok(Attempt::Regate);
            }
            files.retain(|f| !stale_checkpoint.contains(&&f.path));
            for path in &stale_checkpoint {
                if let Some(base) = base_files.iter().find(|b| &b.path == *path) {
                    files.push(base.clone());
                } else if let Some(raw) = raw_door.iter().find(|r| &r.path == *path) {
                    files.push(raw.clone());
                }
            }
            files.retain(|f| !door_files.iter().any(|d| d.path == f.path));
            files.extend(door_files);
            let (session, id) = live.take().ok_or_else(no_candidate)?;
            self.abandon(session, &id)?;
            *live = match self.prepare(command, source, target, dest, files.clone()) {
                Ok(prepared) => Some(prepared),
                Err(refusal) if refusal.code == "land-target-changed" => {
                    return Ok(Attempt::TargetMoved(None))
                }
                Err(refusal) => return Err(refusal),
            };
        }
        // The attempt regenerated once, outside the slot, on this same target, or carried an earlier regeneration's
        // files with reused gates: either way they are already in this merge result and never regenerate here.
        let regenerated_now = regenerated.to_vec();
        // Reused gates ran on a tree holding these files; a merge result without them was not gated.
        if whole && !already_in(&files, &regenerated_now) {
            return Ok(Attempt::Regate);
        }
        let (session, session_id) = live.as_ref().ok_or_else(no_candidate)?;
        let candidate = session.candidate().ok_or_else(no_candidate)?.clone();
        let candidate_oid = oid_of(p.repo, &candidate.candidate)?;
        self.require_plan_marker_kept(target, &candidate_oid)?;
        let changed = self.changed_paths(target, &candidate_oid)?;
        self.check_tests(&candidate.worktree, Some(&changed), &command.tests)?;
        // Under the slot only the gates the trunk's moves invalidated run; the others keep their earlier result.
        let passed = match reuse {
            Some(Reuse {
                passed,
                complete: true,
            }) => passed,
            kept => self.run_gates(
                &candidate.worktree,
                &changed,
                &command.tests,
                target,
                (kept.map(|r| r.passed), false),
                session_id,
            )?,
        };
        // The attempt's last gate has ended: its target slot is free for another land.
        self.release_target_slot();
        // A gate that changed tracked or staged candidate bytes means the gated tree is not the
        // candidate: refuse before anything reaches the remote.
        self.require_clean_candidate(&candidate)?;

        let mut push_record_warning: Option<String> = None;
        self.progress("pushing", None);
        // Once the push was attempted, only a clean rejection proves nothing was published; any
        // other outcome leaves the session unsettled for `fgos git recover`.
        match self.push_candidate(session, target_branch) {
            Ok(true) => {}
            Ok(false) => {
                return Ok(Attempt::RemoteMoved(Some(Gated {
                    target: target.clone(),
                    source: source.clone(),
                    passed,
                    regenerated: regenerated_now,
                    files,
                    raw_door: raw_door.to_vec(),
                })))
            }
            Err(refusal) if is_unknown_outcome(&refusal) => {
                // The push may or may not have landed: one read of the remote target ref decides.
                // Never a second push; a read that cannot decide keeps the recovery refusal.
                let push_id = format!("{session_id}-push");
                match self.read_delivery(vec![], target_branch, &candidate_oid, target) {
                    // The remote already holds the candidate: a push record that will not close
                    // (a concurrent recover holds its lock) must not stop the local publish.
                    Delivery::Delivered => {
                        push_record_warning = self
                            .close_push(&push_id, vec![])
                            .err()
                            .map(|e| open_push_warning(&push_id, &e.detail));
                    }
                    Delivery::NotDelivered => {
                        self.close_push(&push_id, vec![])?;
                        let (session, id) = live.take().ok_or_else(no_candidate)?;
                        self.abandon(session, &id)?;
                        return Err(LandRefusal {
                            retryable: true,
                            ..refusal
                        });
                    }
                    Delivery::Undecided => return Err(self.unsettled(live, refusal)),
                }
            }
            Err(refusal) => return Err(self.unsettled(live, refusal)),
        }
        let digest = Sha256::digest(format!(
            "{}\n{}",
            candidate.candidate,
            passed.runs().join("\n")
        ));
        let evidence = LandEvidence {
            source: candidate.source.clone(),
            target: candidate.target.clone(),
            candidate: candidate.candidate.clone(),
            tree_digest: candidate.tree_digest.clone(),
            evidence_digest: hex(&digest),
        };
        let (session, _) = live.as_mut().ok_or_else(no_candidate)?;
        let mut checkpoint_warning = None;
        let published = p.git.publish_land_with_settle(
            p.repo,
            session,
            &evidence,
            &wal::OsFileSystem,
            p.wait_ms,
            |_| {
                // Settle the checkpoint while the merge slot is still held (`publish_land_with_settle`
                // drops `main-checkout`/`worktree-admin` first, then runs this hook before releasing
                // `session.slot`) so no concurrent land can render from a store that still lacks this
                // land's deferred writes or pending clears.
                let settled =
                    self.settle_checkpoint_data(&ledger.files, &ledger.rendered, &ledger.deferred);
                checkpoint_warning = self.with_held_plans(settled);
            },
        );
        let receipt = match published {
            Ok(receipt) => receipt,
            Err(e) => return Err(self.unsettled(live, at("publish")(e))),
        };
        let checkout_warning = match receipt.checkout {
            Checkout::RecoveryRequired => Some(format!(
                "the land is delivered, but the main checkout did not end equal to {}: its index and \
                 files may still hold the landed paths staged or stale ({}); run `fgos git recover` to repair it",
                candidate.candidate,
                changed.join(", ")
            )),
            // A pending receipt says only that unrelated dirt or a store collision held the checkout
            // back: the real state decides whether a landed path was left behind.
            Checkout::Pending => match self.stale_landed_paths(&changed) {
                Ok(stale) => (!stale.is_empty()).then(|| {
                    format!(
                        "the land is delivered, but the main checkout still holds landed paths staged or stale \
                         against {}: {}; run `fgos git recover` to repair it",
                        candidate.candidate,
                        stale.join(", ")
                    )
                }),
                // The land is already delivered: a failed read never turns it into an error.
                Err(e) => Some(format!(
                    "the land is delivered, but the checkout state of the landed paths could not be read ({}: {}); \
                     run `fgos git recover` to repair the checkout if they are stale",
                    e.code, e.detail
                )),
            },
            Checkout::Reconciled | Checkout::NotApplicable => None,
        };
        let main = self.resolve(dest)?.ok_or_else(|| {
            refuse(
                "land-target-unknown",
                format!("{dest} is absent after publish"),
            )
        })?;
        let mut outcome = LandOutcome {
            main_sha: main.as_str().into(),
            landed_paths: changed,
            retries,
            gates_run: passed.runs(),
            gates_reused: passed.reused_runs(),
            gates_slotted: passed.slotted_steps(),
            gate_reports: passed.reports(),
            worktrees_removed: Vec::new(),
            worktrees_kept: Vec::new(),
            worktree_list_error: None,
            push_record_warning,
            checkout_warning,
            retained_note: None,
            branch_deleted: None,
            branch_kept: None,
            widens_settled: ledger.settled,
            widens_dropped: ledger.dropped,
            files_settled: ledger.files,
            checkpoint_rendered: ledger.rendered,
            checkpoint_deferred: ledger.deferred,
            checkpoint_warning,
            slot_held_ms: 0,
            slot_wait_ms: self.hold.wait_millis(),
            tail_ms: 0,
            gate_ms: passed.ms(),
            tail_steps: Vec::new(),
            outside_steps: Vec::new(),
            journal_entries: 0,
            load_1m_centi: None,
        };
        if let Some((session, id)) = live.take() {
            self.release_delivered(session, &id);
        }
        self.progress("tail", None);
        outcome.slot_held_ms = self.hold.millis();
        Ok(Attempt::Landed(outcome))
    }

    /// The landed paths whose index entry or working-tree file differs from the landed HEAD, read from the
    /// main checkout's real state. Unrelated dirty paths are not named.
    fn stale_landed_paths(&self, landed: &[String]) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let landed: BTreeSet<&str> = landed.iter().map(String::as_str).collect();
        let mut stale = BTreeSet::new();
        let mut cursor = None;
        loop {
            let page = p
                .git
                .status(
                    p.repo,
                    Untracked::None,
                    Submodules::Configured,
                    Ignored::Excluded,
                    cursor,
                    4096,
                )
                .map_err(from_git)?;
            for entry in page.entries {
                let path = lossy(&entry.path);
                if landed.contains(path.as_str()) {
                    stale.insert(path);
                }
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        Ok(stale.into_iter().collect())
    }

    /// The gates an earlier attempt passed that this one may take as they are, judging both the trunk's
    /// move (`gated.target` to `target`) and any difference between `gated.files` and `files` (when already
    /// settled). A gate result is reused only if neither the trunk's move nor any differing path touches its
    /// `when`; any configured gate whose `when` matches either set (even one that did not apply before) makes
    /// reuse partial (`complete: false`) so `run_gates` decides whether it now runs.
    ///
    /// This also guards skipping regeneration (`Outside::Carried` and same-target whole reuse): reuse is
    /// allowed only when `gated.source == *source` and either `gated.target == *target` (same trunk and
    /// branch tips, so this attempt already compared conflicted listed paths) or `moved` matches neither
    /// `regenerate.when` (empty `when` matches every move via `any_matches`) nor any `land.regenerate.files`
    /// glob, so the earlier conflict comparison still holds. Otherwise `Ok(None)` forces regeneration and
    /// re-comparison.
    fn reusable(
        &self,
        gated: Option<&Gated>,
        source: &Oid,
        target: &Oid,
        files: Option<&[LandFile]>,
    ) -> Result<Option<Reuse>, LandRefusal> {
        let Some(gated) = gated else { return Ok(None) };
        // Gates passed on another tip of the branch say nothing about this one.
        if gated.source != *source {
            return Ok(None);
        }
        let moved = if gated.target == *target {
            Vec::new()
        } else {
            self.changed_paths(&gated.target, target)?
        };
        if !moved.is_empty() {
            if let Some(regen) = &self.config.regenerate {
                if self.any_matches(&moved, &regen.when)? {
                    return Ok(None);
                }
                // A regenerated file the trunk moved is one only the regeneration may settle.
                for path in &moved {
                    if fgos_write_scope::matches_including_store(path.as_bytes(), &self.regen_files)
                        .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?
                    {
                        return Ok(None);
                    }
                }
            }
        }
        let differing = files.map_or_else(Vec::new, |now| differing_paths(&gated.files, now));
        if moved.is_empty() && differing.is_empty() {
            return Ok(Some(Reuse {
                passed: gated.passed.clone(),
                complete: true,
            }));
        }
        // Only a gate whose `when` names neither a moved path nor a differing merge-result path keeps
        // its result; any configured gate whose `when` matches makes reuse partial.
        let mut kept = gated.passed.clone();
        let mut complete = true;
        for (index, gate) in self.config.gates.iter().enumerate() {
            let affected = (!moved.is_empty() && self.any_matches(&moved, &gate.when)?)
                || (!differing.is_empty() && self.any_matches(&differing, &gate.when)?);
            if affected {
                kept.gates.retain(|g| g.index != index);
                complete = false;
            }
        }
        if kept.gates.is_empty() && !complete {
            return Ok(None);
        }
        Ok(Some(Reuse {
            passed: kept,
            complete,
        }))
    }

    fn merge_base(&self, target: &Oid, source: &Oid) -> Result<Oid, LandRefusal> {
        let facts = self
            .ports
            .git
            .compare_commits(self.ports.repo, target, source)
            .map_err(from_git)?;
        let base = facts
            .get("mergeBase")
            .and_then(|b| b.as_str())
            .ok_or_else(|| {
                refuse(
                    "land-branch-unknown",
                    "the branch shares no history with the target",
                )
            })?;
        oid_of(self.ports.repo, base)
    }

    /// The candidate checkout still holds exactly the candidate commit, with no tracked or staged
    /// change: the same rule publication applies, read before the push.
    fn require_clean_candidate(&self, candidate: &LandCandidate) -> Result<(), LandRefusal> {
        let p = self.ports;
        let dirty = |what: String| refuse("land-candidate-dirty", what);
        let repo = match p
            .git
            .resolve_repo(&candidate.worktree, p.repo.trusted_main_root())
            .map_err(from_git)?
        {
            ResolveRepo::Repository(repo) => repo,
            ResolveRepo::NotARepository => {
                return Err(dirty(format!(
                    "{} is no longer a checkout",
                    candidate.worktree.display()
                )))
            }
        };
        match p.git.resolve_head(&repo).map_err(from_git)? {
            HeadFact::Attached { commit, .. } | HeadFact::Detached { commit }
                if commit.as_str() == candidate.candidate => {}
            other => {
                return Err(dirty(format!(
                    "a gate moved the candidate checkout's HEAD: {other:?}"
                )))
            }
        }
        let status = p
            .git
            .status(
                &repo,
                Untracked::None,
                Submodules::Configured,
                Ignored::Excluded,
                None,
                64,
            )
            .map_err(from_git)?;
        if !status.entries.is_empty() {
            return Err(dirty(format!(
                "a gate changed tracked candidate files: {}",
                status
                    .entries
                    .iter()
                    .map(|e| lossy(&e.path))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        Ok(())
    }

    /// Run the regeneration command in the candidate worktree. `Some(files)` when a regenerated file
    /// differs from the candidate's committed bytes, and then holds only the files whose bytes differ; the
    /// worktree is restored to the committed bytes.
    fn regenerate(
        &self,
        candidate: &LandCandidate,
        regen: &Regenerate,
        id: &str,
    ) -> Result<Option<Vec<LandFile>>, LandRefusal> {
        self.regenerate_checked(candidate, regen, id)
            .map_err(|e| match e {
                RegenErr::Command(r) | RegenErr::Other(r) => r,
            })
    }

    /// Run regeneration twice — once from the candidate's target bytes and once from the branch's bytes —
    /// when conflicted listed paths remain, ensuring both sides regenerate identically before settling.
    fn regenerate_and_compare(
        &self,
        candidate: &LandCandidate,
        regen: &Regenerate,
        id: &str,
        remaining: &[&LandFile],
    ) -> Result<Option<Vec<LandFile>>, LandRefusal> {
        let conflict_names: Vec<&str> = remaining.iter().map(|c| c.path.as_str()).collect();
        let first = self
            .regenerate_checked(candidate, regen, id)
            .map_err(|e| match e {
                RegenErr::Command(err) => conflict_command_refusal(&conflict_names, err),
                RegenErr::Other(err) => err,
            })?;

        let mut written: Vec<&str> = Vec::with_capacity(remaining.len());
        let write_branch = (|| -> Result<(), LandRefusal> {
            for file in remaining {
                Self::write_candidate_file(&candidate.worktree, &file.path, file.bytes.as_deref())?;
                written.push(file.path.as_str());
            }
            Ok(())
        })();
        if let Err(err) = write_branch {
            let _ = self.restore_paths_to_commit(candidate, &written);
            return Err(err);
        }

        let second_res = self.regenerate_checked(candidate, regen, id);
        let restore_res = self.restore_paths_to_commit(candidate, &written);
        let second = match second_res {
            Ok(second) => {
                restore_res?;
                second
            }
            Err(RegenErr::Command(err)) => {
                let _ = restore_res;
                return Err(conflict_command_refusal(&conflict_names, err));
            }
            Err(RegenErr::Other(err)) => {
                let _ = restore_res;
                return Err(err);
            }
        };

        let diff = differing_paths(
            first.as_deref().unwrap_or(&[]),
            second.as_deref().unwrap_or(&[]),
        );
        if !diff.is_empty() {
            let mut differing_conflicts: Vec<&str> = remaining
                .iter()
                .map(|c| c.path.as_str())
                .filter(|p| diff.iter().any(|d| d == p))
                .collect();
            if differing_conflicts.is_empty() {
                differing_conflicts = conflict_names;
            }
            return Err(refuse_unsettled_conflicts(&differing_conflicts));
        }
        Ok(first)
    }

    fn restore_paths_to_commit(
        &self,
        candidate: &LandCandidate,
        paths: &[&str],
    ) -> Result<(), LandRefusal> {
        for path in paths {
            let committed = self.blob_at(&candidate.candidate, path)?;
            Self::write_candidate_file(&candidate.worktree, path, committed.as_deref())?;
        }
        Ok(())
    }

    fn write_candidate_file(
        worktree: &Path,
        path: &str,
        bytes: Option<&[u8]>,
    ) -> Result<(), LandRefusal> {
        Self::refuse_symlinked_components(worktree, path, false)?;
        let full = worktree.join(path);
        match std::fs::symlink_metadata(&full) {
            Ok(m) if m.file_type().is_symlink() => {
                return Err(refuse(
                    "land-regenerate-failed",
                    format!("{path}: symlinks cannot be regenerated"),
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(refuse("land-regenerate-failed", format!("{path}: {e}"))),
        }
        let written = match bytes {
            Some(bytes) => {
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| refuse("land-regenerate-failed", format!("{path}: {e}")))?;
                }
                std::fs::write(&full, bytes)
            }
            None => std::fs::remove_file(&full).or_else(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    Ok(())
                } else {
                    Err(e)
                }
            }),
        };
        written.map_err(|e| refuse("land-regenerate-failed", format!("{path}: {e}")))
    }

    fn regenerate_checked(
        &self,
        candidate: &LandCandidate,
        regen: &Regenerate,
        id: &str,
    ) -> Result<Option<Vec<LandFile>>, RegenErr> {
        self.run_logged(
            &candidate.worktree,
            &regen.run,
            &regen.run,
            id,
            "land-regenerate-failed",
        )
        .map_err(RegenErr::Command)?;
        let mut regenerated = Vec::new();
        let mut differs = false;

        let has_globs = regen.files.iter().any(|f| f.contains('*'));
        if !has_globs {
            for file in &regen.files {
                Self::refuse_symlinked_components(&candidate.worktree, file, false)
                    .map_err(RegenErr::Other)?;
                let full = candidate.worktree.join(file);
                let meta = match std::fs::symlink_metadata(&full) {
                    Ok(m) => Some(m),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                    Err(e) => {
                        return Err(RegenErr::Other(refuse(
                            "land-regenerate-failed",
                            format!("{file}: {e}"),
                        )))
                    }
                };
                if let Some(m) = &meta {
                    if m.file_type().is_symlink() {
                        return Err(RegenErr::Other(refuse(
                            "land-regenerate-failed",
                            format!("{file}: symlinks cannot be regenerated"),
                        )));
                    }
                }
                let now = match meta {
                    Some(_) => match std::fs::read(&full) {
                        Ok(bytes) => Some(bytes),
                        Err(e) => {
                            return Err(RegenErr::Other(refuse(
                                "land-regenerate-failed",
                                format!("{file}: {e}"),
                            )))
                        }
                    },
                    None => None,
                };
                let committed = self
                    .blob_at(&candidate.candidate, file)
                    .map_err(RegenErr::Other)?;
                if now != committed {
                    differs = true;
                    regenerated.push(LandFile {
                        path: file.clone(),
                        bytes: now,
                    });
                    // Leave the candidate as committed so a later publish sees a clean tree.
                    Self::write_candidate_file(&candidate.worktree, file, committed.as_deref())
                        .map_err(RegenErr::Other)?;
                }
            }
            return Ok(differs.then_some(regenerated));
        }

        let mut files_to_compare = BTreeSet::new();
        for file in &regen.files {
            if !file.contains('*') {
                files_to_compare.insert(file.clone());
            }
        }
        self.candidate_tracked_paths_matching(
            &candidate.candidate,
            &self.regen_files,
            &mut files_to_compare,
        )
        .map_err(RegenErr::Other)?;
        let prefixes = Self::literal_dir_prefixes(&self.regen_files);
        for prefix in &prefixes {
            let start = if prefix.is_empty() {
                candidate.worktree.clone()
            } else {
                Self::refuse_symlinked_components(&candidate.worktree, prefix, true)
                    .map_err(RegenErr::Other)?;
                candidate.worktree.join(prefix)
            };
            Self::walk_worktree_matching(
                &candidate.worktree,
                &start,
                &self.regen_files,
                &mut files_to_compare,
            )
            .map_err(RegenErr::Other)?;
        }

        for file in files_to_compare {
            Self::refuse_symlinked_components(&candidate.worktree, &file, false)
                .map_err(RegenErr::Other)?;
            let full = candidate.worktree.join(&file);
            let meta = match std::fs::symlink_metadata(&full) {
                Ok(m) => Some(m),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => {
                    return Err(RegenErr::Other(refuse(
                        "land-regenerate-failed",
                        format!("{file}: {e}"),
                    )))
                }
            };
            if let Some(m) = &meta {
                if m.file_type().is_symlink() {
                    return Err(RegenErr::Other(refuse(
                        "land-regenerate-failed",
                        format!("{file}: symlinks cannot be regenerated"),
                    )));
                }
            }
            if meta.as_ref().is_some_and(|m| m.is_dir()) {
                // A literal directory entry: its files are compared through the walks.
                continue;
            }
            let now = match meta {
                Some(_) => match std::fs::read(&full) {
                    Ok(bytes) => Some(bytes),
                    Err(e) => {
                        return Err(RegenErr::Other(refuse(
                            "land-regenerate-failed",
                            format!("{file}: {e}"),
                        )))
                    }
                },
                None => None,
            };
            let committed = self
                .blob_at(&candidate.candidate, &file)
                .map_err(RegenErr::Other)?;
            if now != committed {
                differs = true;
                regenerated.push(LandFile {
                    path: file.clone(),
                    bytes: now,
                });
                // Leave the candidate as committed so a later publish sees a clean tree.
                Self::write_candidate_file(&candidate.worktree, &file, committed.as_deref())
                    .map_err(RegenErr::Other)?;
            }
        }
        Ok(differs.then_some(regenerated))
    }

    fn candidate_tracked_paths_matching(
        &self,
        candidate_commit: &str,
        scope: &[String],
        out: &mut BTreeSet<String>,
    ) -> Result<(), LandRefusal> {
        let repo = self.ports.repo;
        let bad = |what: &str| {
            refuse(
                "land-object-unreadable",
                format!("{candidate_commit}: {what}"),
            )
        };
        let Some((_, commit_bytes)) = self.object(&oid_of(repo, candidate_commit)?)? else {
            return Err(bad("commit missing"));
        };
        let tree_hex = commit_bytes
            .split(|b| *b == b'\n')
            .next()
            .and_then(|l| l.strip_prefix(b"tree "))
            .and_then(|h| std::str::from_utf8(h).ok())
            .ok_or_else(|| bad("commit has no tree"))?
            .to_string();
        let hash_len = match repo.object_format() {
            fgos_git::ObjectFormat::Sha1 => 20,
            fgos_git::ObjectFormat::Sha256 => 32,
        };
        let root_oid = oid_of(repo, &tree_hex)?;
        self.walk_tree_matching(&root_oid, b"", hash_len, scope, out)
    }

    fn walk_tree_matching(
        &self,
        tree_oid: &Oid,
        prefix: &[u8],
        hash_len: usize,
        scope: &[String],
        out: &mut BTreeSet<String>,
    ) -> Result<(), LandRefusal> {
        let bad = |what: &str| refuse("land-object-unreadable", what);
        let Some((_, tree)) = self.object(tree_oid)? else {
            return Err(bad("tree missing"));
        };
        let mut rest = tree.as_slice();
        while !rest.is_empty() {
            let space = rest
                .iter()
                .position(|b| *b == b' ')
                .ok_or_else(|| bad("bad tree"))?;
            let nul = rest
                .iter()
                .position(|b| *b == 0)
                .ok_or_else(|| bad("bad tree"))?;
            if nul < space || rest.len() < nul + 1 + hash_len {
                return Err(bad("bad tree"));
            }
            let mode = &rest[..space];
            let name_bytes = &rest[space + 1..nul];
            let id = hex(&rest[nul + 1..nul + 1 + hash_len]);
            rest = &rest[nul + 1 + hash_len..];

            let mut full_path_bytes = Vec::with_capacity(prefix.len() + 1 + name_bytes.len());
            if !prefix.is_empty() {
                full_path_bytes.extend_from_slice(prefix);
                full_path_bytes.push(b'/');
            }
            full_path_bytes.extend_from_slice(name_bytes);

            if mode == b"40000" {
                if let Ok(dir_str) = std::str::from_utf8(&full_path_bytes) {
                    if Self::can_dir_intersect(dir_str, scope) {
                        let sub_oid = oid_of(self.ports.repo, &id)?;
                        self.walk_tree_matching(&sub_oid, &full_path_bytes, hash_len, scope, out)?;
                    }
                }
            } else {
                let Ok(full_path_str) = std::str::from_utf8(&full_path_bytes) else {
                    continue;
                };
                let matched =
                    fgos_write_scope::matches_including_store(full_path_str.as_bytes(), scope)
                        .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?;
                if matched {
                    if mode == b"120000" {
                        return Err(refuse(
                            "land-regenerate-failed",
                            format!("{full_path_str}: symlinks cannot be regenerated"),
                        ));
                    }
                    out.insert(full_path_str.to_string());
                }
            }
        }
        Ok(())
    }

    fn literal_dir_prefixes(scope: &[String]) -> BTreeSet<String> {
        let mut prefixes = BTreeSet::new();
        for pattern in scope {
            if !pattern.contains('*') {
                // A literal entry also matches everything beneath it, so it is its own walk origin.
                prefixes.insert(pattern.trim_matches('/').to_string());
                continue;
            }
            let mut parts = Vec::new();
            for part in pattern.split('/') {
                if part.contains('*') {
                    break;
                }
                parts.push(part);
            }
            let prefix = parts.join("/");
            prefixes.insert(prefix);
        }
        if prefixes.is_empty() || prefixes.contains("") {
            let mut root = BTreeSet::new();
            root.insert(String::new());
            return root;
        }
        let list: Vec<String> = prefixes.into_iter().collect();
        let mut pruned = BTreeSet::new();
        for p in &list {
            let has_ancestor = list.iter().any(|other| {
                other != p && (other.is_empty() || p.starts_with(&format!("{other}/")))
            });
            if !has_ancestor {
                pruned.insert(p.clone());
            }
        }
        pruned
    }

    /// Refuse when a component of `rel` under `root` is a symlink: reads and restores would follow it.
    /// The final component is checked only when `include_last` (a walk origin); a compared file's
    /// own symlink state is handled by its caller.
    fn refuse_symlinked_components(
        root: &Path,
        rel: &str,
        include_last: bool,
    ) -> Result<(), LandRefusal> {
        let parts: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
        let upto = if include_last {
            parts.len()
        } else {
            parts.len().saturating_sub(1)
        };
        let mut cur = root.to_path_buf();
        for (i, part) in parts.iter().take(upto).enumerate() {
            cur.push(part);
            match std::fs::symlink_metadata(&cur) {
                Ok(m) if m.file_type().is_symlink() => {
                    return Err(refuse(
                        "land-regenerate-failed",
                        format!("{}: symlinks cannot be regenerated", parts[..=i].join("/")),
                    ))
                }
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(e) => {
                    return Err(refuse(
                        "land-regenerate-failed",
                        format!("{}: {e}", parts[..=i].join("/")),
                    ))
                }
            }
        }
        Ok(())
    }

    fn segment_matches(pat: &str, val: &str) -> bool {
        let (p, v) = (pat.as_bytes(), val.as_bytes());
        let (mut i, mut j, mut star, mut retry) = (0, 0, None, 0);
        while j < v.len() {
            if i < p.len() && p[i] == b'*' {
                star = Some(i);
                i += 1;
                retry = j;
            } else if i < p.len() && p[i] == v[j] {
                i += 1;
                j += 1;
            } else if let Some(s) = star {
                retry += 1;
                j = retry;
                i = s + 1;
            } else {
                return false;
            }
        }
        while i < p.len() && p[i] == b'*' {
            i += 1;
        }
        i == p.len()
    }

    fn can_dir_intersect(rel_dir: &str, scope: &[String]) -> bool {
        let dir_parts: Vec<&str> = rel_dir.split('/').filter(|s| !s.is_empty()).collect();
        if dir_parts.is_empty() {
            return true;
        }
        for pattern in scope {
            let pat_parts: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
            if !pattern.contains('*') {
                // A literal entry matches its whole subtree: intersect when either is a prefix.
                let shared = dir_parts.len().min(pat_parts.len());
                if dir_parts[..shared] == pat_parts[..shared] {
                    return true;
                }
                continue;
            }
            let mut matches = true;
            for (i, dir_part) in dir_parts.iter().enumerate() {
                if i >= pat_parts.len() {
                    matches = false;
                    break;
                }
                if pat_parts[i] == "**" {
                    return true;
                }
                if !Self::segment_matches(pat_parts[i], dir_part) {
                    matches = false;
                    break;
                }
            }
            if matches {
                return true;
            }
        }
        false
    }

    fn walk_worktree_matching(
        root: &Path,
        current: &Path,
        scope: &[String],
        out: &mut BTreeSet<String>,
    ) -> Result<(), LandRefusal> {
        let meta = match std::fs::symlink_metadata(current) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                return Err(refuse(
                    "land-regenerate-failed",
                    format!("{}: {e}", current.display()),
                ))
            }
        };
        if meta.file_type().is_symlink() {
            if let Ok(rel) = current.strip_prefix(root) {
                let rel_str = rel
                    .components()
                    .map(|c| c.as_os_str().to_str())
                    .collect::<Option<Vec<_>>>()
                    .map(|parts| parts.join("/"));
                if let Some(rel_str) = rel_str {
                    let matched =
                        fgos_write_scope::matches_including_store(rel_str.as_bytes(), scope)
                            .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?;
                    if matched {
                        return Err(refuse(
                            "land-regenerate-failed",
                            format!("{rel_str}: symlinks cannot be regenerated"),
                        ));
                    }
                }
            }
            return Ok(());
        }
        if !meta.is_dir() {
            return Ok(());
        }

        let entries = match std::fs::read_dir(current) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                return Err(refuse(
                    "land-regenerate-failed",
                    format!("{}: {e}", current.display()),
                ))
            }
        };
        for entry in entries {
            let entry = entry.map_err(|e| {
                refuse(
                    "land-regenerate-failed",
                    format!("{}: {e}", current.display()),
                )
            })?;
            let name = entry.file_name();
            if name == ".git" {
                continue;
            }
            let path = entry.path();
            let file_type = entry.file_type().map_err(|e| {
                refuse("land-regenerate-failed", format!("{}: {e}", path.display()))
            })?;
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel_str = rel
                .components()
                .map(|c| c.as_os_str().to_str())
                .collect::<Option<Vec<_>>>()
                .map(|parts| parts.join("/"));
            let Some(rel_str) = rel_str else {
                continue;
            };

            if file_type.is_dir() {
                if Self::can_dir_intersect(&rel_str, scope) {
                    Self::walk_worktree_matching(root, &path, scope, out)?;
                }
            } else if file_type.is_symlink() {
                let matched = fgos_write_scope::matches_including_store(rel_str.as_bytes(), scope)
                    .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?;
                if matched {
                    return Err(refuse(
                        "land-regenerate-failed",
                        format!("{rel_str}: symlinks cannot be regenerated"),
                    ));
                }
            } else if file_type.is_file() {
                let matched = fgos_write_scope::matches_including_store(rel_str.as_bytes(), scope)
                    .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?;
                if matched {
                    out.insert(rel_str);
                }
            }
        }
        Ok(())
    }

    /// Read the remote target ref once, after a push whose outcome is unknown. The remote holds the
    /// candidate when its tip is the candidate or descends from it, checked by object id; it does not
    /// when the tip is the base the push started from, or a commit this repository knows that does
    /// not contain the candidate. Anything else (the read failed, the ref is absent, the tip is
    /// unknown here) is undecided, and the caller keeps the recovery refusal.
    fn read_delivery(
        &self,
        held: Vec<BorrowedHandle<'_>>,
        target_branch: &str,
        candidate: &Oid,
        base: &Oid,
    ) -> Delivery {
        let p = self.ports;
        let Ok(name) = ref_name(&format!("refs/heads/{target_branch}")) else {
            return Delivery::Undecided;
        };
        let Ok(advertised) =
            p.git
                .inspect_remote(p.repo, held, p.remote, std::slice::from_ref(&name))
        else {
            return Delivery::Undecided;
        };
        let Some(tip) = advertised.iter().find(|r| r.name == name).map(|r| &r.oid) else {
            return Delivery::Undecided;
        };
        if tip == candidate {
            return Delivery::Delivered;
        }
        if tip == base {
            return Delivery::NotDelivered;
        }
        let merge_base = p
            .git
            .compare_commits(p.repo, candidate, tip)
            .ok()
            .and_then(|facts| facts.get("mergeBase")?.as_str().map(str::to_owned));
        match merge_base {
            Some(base) if base == candidate.as_str() => Delivery::Delivered,
            Some(_) => Delivery::NotDelivered,
            None => Delivery::Undecided,
        }
    }

    /// Close the transfer record of a push whose answer was lost, once the remote read has settled
    /// what it did. The Git door records the unknown outcome from local state only; it sends nothing.
    fn close_push(&self, push_id: &str, held: Vec<BorrowedHandle<'_>>) -> Result<(), LandRefusal> {
        let p = self.ports;
        p.git
            .recover_transfer(p.repo, held, p.writer, push_id)
            .map(|_| ())
            .map_err(at("settle push record"))
    }

    /// Push the session's candidate to the remote target branch from inside the live session;
    /// `false` when the remote moved.
    fn push_candidate(
        &self,
        session: &fgos_git::LandSession,
        target_branch: &str,
    ) -> Result<bool, LandRefusal> {
        let p = self.ports;
        let receipt = p
            .git
            .push_land_candidate(
                p.repo,
                session,
                p.remote,
                &ref_name(&format!("refs/heads/{target_branch}"))?,
                p.writer,
                &wal::OsFileSystem,
            )
            .map_err(at("push"))?;
        match receipt.remote {
            Remote::Acknowledged => Ok(true),
            Remote::Rejected => Ok(false),
            _ => Err(refuse(
                "land-remote-outcome-unknown",
                "the push outcome is unknown",
            )),
        }
    }

    fn land_paths(
        &self,
        command: &LandCommand,
        paths: &[String],
    ) -> Result<LandOutcome, LandRefusal> {
        let p = self.ports;
        if paths.is_empty() {
            return Err(refuse("land-paths-empty", "no paths named"));
        }
        let target = self.checked_out_target(command)?;
        let dest = format!("refs/heads/{target}");
        // The target's merge slot, the one a branch Land holds, serialises this land with every
        // Land of the same target from the sync through the push.
        let dest_ref = ref_name(&dest)?;
        self.hold.attempt.set(1);
        self.progress("slot-wait", None);
        let asked = Instant::now();
        let slot = p
            .git
            .acquire_merge_slot(p.repo, &dest_ref, p.slot_wait_ms)
            .map_err(|e| {
                self.record_slot_wait(asked, Instant::now());
                at("merge slot")(e)
            })?;
        let taken = Instant::now();
        self.record_slot_wait(asked, taken);
        self.progress("slot-held", None);
        let mut retries = 0;
        let mut earlier_slotted = Vec::new();
        loop {
            let held = || slot.lend().map_err(from_git);
            match self.paths_attempt(
                command,
                paths,
                (&target, &dest),
                &held,
                retries,
                &mut earlier_slotted,
            )? {
                Some(mut outcome) => {
                    self.settle_checkpoint(&mut outcome);
                    outcome.slot_held_ms =
                        u64::try_from(taken.elapsed().as_millis()).unwrap_or(u64::MAX);
                    outcome.slot_wait_ms = self.hold.wait_millis();
                    self.hold.stop();
                    self.note_release_load();
                    self.progress("tail", None);
                    return Ok(outcome);
                }
                None if retries >= MAX_RETRIES => {
                    return Err(refuse(
                        "land-retries-exhausted",
                        format!(
                            "the remote moved on every one of {} attempts; local {target} is unchanged \
                             and the named paths hold their bytes again",
                            retries + 1
                        ),
                    ))
                }
                None => retries += 1,
            }
        }
    }

    /// One try of a paths land. `None`: the remote moved after the commit, the commit was undone and
    /// the caller starts over from a fresh sync. Whenever this returns without a landed commit, local
    /// target is where it was and the named paths hold the bytes they held on entry.
    fn paths_attempt<'h>(
        &self,
        command: &LandCommand,
        paths: &[String],
        (target, dest): (&str, &str),
        held: &dyn Fn() -> Held<'h>,
        retries: u32,
        earlier_slotted: &mut Vec<TailStep>,
    ) -> Result<Option<LandOutcome>, LandRefusal> {
        let p = self.ports;
        self.sync_target(target, held)?;
        self.check_tests(p.repo.trusted_main_root(), None, &command.tests)?;
        let tip = self
            .resolve(dest)?
            .ok_or_else(|| refuse("land-target-unknown", format!("{dest} is absent")))?;
        // The door writes the backlog items a plan turning done closes, and the regenerated index on every
        // feeding land, into this commit. They are not the caller's paths, so the footprint check (plan
        // files only) never sees them.
        let committed = if self.may_feed_index(paths)? {
            self.concrete_paths(paths, held)?
        } else {
            Vec::new()
        };
        let mut door = DoorWrites::new(p.repo.trusted_main_root());
        *self.judged.borrow_mut() = Judgement::default();
        // The widens go in first, so the judge of the plans turning done reads the same plan.md this land commits.
        let mut ledger = WidenLedger::default();
        let widened = match self.write_pending_widens(command, paths, &mut door, &mut ledger) {
            Ok(widened) => widened,
            Err(refusal) => return Err(door.restore_into(refusal)),
        };
        // The store is asked about its done plans whenever the checkpoint will run for this commit.
        let committing: Vec<String> = committed.iter().chain(widened.iter()).cloned().collect();
        let ask_store = self.checkpoint.is_some()
            && p.backlog_index.is_some()
            && Self::any_feeds_index(&committing)?;
        // A plan the checkpoint cannot close a row of is held back and the land judges again without it, so the rows
        // and files come out as if that plan had never turned `done`.
        let mut held_plans: Vec<HeldPlan> = Vec::new();
        let (mut extra, checkpoint_index) = loop {
            let mark = door.mark();
            let extra = match self.close_cited_items(
                paths,
                (&committing, ask_store),
                (&tip, &held_plans),
                &mut door,
            ) {
                Ok(closed) => closed
                    .into_iter()
                    .chain(widened.iter().cloned())
                    .collect::<Vec<_>>(),
                Err(refusal) => return Err(door.restore_into(refusal)),
            };
            // The checkpoint goes before the index: the pending rows and rendered files it writes are part of what
            // this land commits, so the generator counts them.
            let carried: Vec<String> = committed.iter().chain(extra.iter()).cloned().collect();
            match self.write_checkpoint(&tip, &carried, &mut door, &mut ledger) {
                Ok(Step::Done(rendered)) => {
                    let mut all = extra;
                    let index = rendered.iter().any(|p| p == BACKLOG_INDEX);
                    for path in rendered {
                        if !all.contains(&path) {
                            all.push(path);
                        }
                    }
                    break (all, index);
                }
                Ok(Step::Unclosed(unclosed)) => {
                    if let Err(refusal) = self.hold_unclosed(unclosed, &committing, &mut held_plans)
                    {
                        return Err(door.restore_into(refusal));
                    }
                    if let Some(note) = door.rollback(mark) {
                        return Err(door.restore_into(refuse("land-backlog-restore-failed", note)));
                    }
                }
                Err(refusal) => return Err(door.restore_into(refusal)),
            }
        };
        // The generator writes the index unless the checkpoint rendered it from the store.
        if !checkpoint_index {
            let carried: Vec<String> = committed
                .iter()
                .chain(extra.iter().filter(|w| !committed.contains(w)))
                .cloned()
                .collect();
            match self.write_index(&carried, &[], &mut door) {
                Ok(Some(index)) => extra.push(index),
                Ok(None) => {}
                Err(refusal) => return Err(door.restore_into(refusal)),
            }
        }
        let index_written = extra.iter().any(|d| d == BACKLOG_INDEX);
        let mut writes = paths.to_vec();
        // With the port the index is the door's alone: when it did not write it (nothing fed it), the
        // caller's own bytes for it are not committed. The scope is spelled out as concrete files so the
        // index can be left out of a glob that would otherwise match it.
        if self.ports.backlog_index.is_some()
            && !index_written
            && self.matches_any(BACKLOG_INDEX, paths)?
        {
            writes = match self.concrete_paths_without_index(paths, held) {
                Ok(files) => files,
                Err(refusal) => return Err(door.restore_into(refusal)),
            };
        }
        let named = writes.clone();
        writes.extend(extra.into_iter().filter(|d| !named.contains(d)));
        let kept = Cell::new(false);
        let attempt = self.paths_commit(
            command,
            (&writes, &ledger.applied),
            target,
            held,
            retries,
            (&tip, &kept),
            earlier_slotted,
        );
        // The door's bytes stay while a local commit that holds them stays: putting the tree back then
        // would leave HEAD saying done and the files saying open.
        match attempt {
            Ok(Some(mut outcome)) => {
                outcome.widens_settled = ledger.settled;
                outcome.widens_dropped = ledger.dropped;
                outcome.files_settled = ledger.files;
                outcome.checkpoint_rendered = ledger.rendered;
                outcome.checkpoint_deferred = ledger.deferred;
                Ok(Some(outcome))
            }
            _ if kept.get() => attempt,
            Err(refusal) => Err(door.restore_into(refusal)),
            Ok(None) => match door.restore() {
                None => Ok(None),
                Some(note) => Err(refuse("land-backlog-restore-failed", note)),
            },
        }
    }

    /// A paths land that names a plan's `plan.md` writes that plan's pending widens into it in the main
    /// checkout, so they ride in the same commit; committing other files under the plan's directory does not
    /// trigger it. Returns the files the door wrote.
    fn write_pending_widens(
        &self,
        command: &LandCommand,
        paths: &[String],
        door: &mut DoorWrites<'_>,
        ledger: &mut WidenLedger,
    ) -> Result<Vec<String>, LandRefusal> {
        let mut written = Vec::new();
        if command.pending_widens.is_empty() {
            return Ok(written);
        }
        for plan in &command.pending_widens {
            // Only a land that names the plan's `plan.md` (directly, by its directory or by a glob over it)
            // carries the widens; a land of another file under the directory leaves them waiting.
            let file = format!("plans/{}/plan.md", plan.dir);
            if !self.matches_any(&file, paths)? {
                continue;
            }
            let full = self.ports.repo.trusted_main_root().join(&file);
            let Ok(text) = std::fs::read_to_string(&full) else {
                continue;
            };
            let applied = text_with_pending(&text, &plan.widens);
            if applied.text != text {
                door.put(&file, applied.text.as_bytes())
                    .map_err(|why| refuse("land-plan-widen-failed", why))?;
                written.push(file);
            }
            ledger.settle(plan, applied.applied, &applied.dropped);
        }
        Ok(written)
    }

    /// A branch land: the `plan.md` of every plan with pending widens whose directory the branch itself changed
    /// (`changed`: merge base to source), with those widens written in, as files to force into the merge result.
    fn candidate_widen_files(
        &self,
        command: &LandCommand,
        candidate: &LandCandidate,
        changed: &[String],
        ledger: &mut WidenLedger,
    ) -> Result<Vec<LandFile>, LandRefusal> {
        let mut out = Vec::new();
        if command.pending_widens.is_empty() {
            return Ok(out);
        }
        for plan in &command.pending_widens {
            let prefix = format!("plans/{}/", plan.dir);
            if !changed.iter().any(|path| path.starts_with(&prefix)) {
                continue;
            }
            let file = format!("{prefix}plan.md");
            // The file as the candidate worktree holds it now: on the slotted re-check that is the raw merge the
            // outside pass's door bytes were taken off, which the committed candidate (carrying them) is not.
            let bytes = match std::fs::read(candidate.worktree.join(&file)) {
                Ok(bytes) => bytes,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    match self.blob_at(&candidate.candidate, &file)? {
                        Some(bytes) => bytes,
                        None => continue,
                    }
                }
                Err(e) => return Err(refuse("land-plan-unreadable", format!("{file}: {e}"))),
            };
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let applied = text_with_pending(&text, &plan.widens);
            if applied.text != text {
                out.push(LandFile {
                    path: file,
                    bytes: Some(applied.text.into_bytes()),
                });
            }
            ledger.settle(plan, applied.applied, &applied.dropped);
        }
        Ok(out)
    }

    fn settle_checkpoint_data(
        &self,
        files: &[PendingFile],
        rendered: &[RenderedBlob],
        after_publish: &[String],
    ) -> Option<String> {
        self.checkpoint.and_then(|port| {
            (port.settle)(&Settlement {
                caller: port.caller,
                files,
                rendered,
                after_publish,
            })
            .err()
        })
    }

    fn settle_checkpoint(&self, outcome: &mut LandOutcome) {
        let settled = self.settle_checkpoint_data(
            &outcome.files_settled,
            &outcome.checkpoint_rendered,
            &outcome.checkpoint_deferred,
        );
        outcome.checkpoint_warning = self.with_held_plans(settled);
    }

    /// `warning` (a settle failure) joined with the plans this land held back and why: the land goes on without
    /// them, so the warning is the only place that says which row kept a plan from reading `done`.
    fn with_held_plans(&self, warning: Option<String>) -> Option<String> {
        let judged = self.judged.borrow();
        let held = judged.held.iter().map(|held| match &held.row {
            Some(row) => format!(
                "plan {} was held back, its done is not rendered: row {row} could not be closed ({})",
                held.plan, held.reason
            ),
            None => format!(
                "plan {} was held back, its done is not rendered: {}",
                held.plan, held.reason
            ),
        });
        let all: Vec<String> = warning
            .into_iter()
            .chain(held)
            .chain(judged.notes.iter().cloned())
            .collect();
        (!all.is_empty()).then(|| all.join("; "))
    }

    /// The checkpoint of a land that commits `committing` (concrete repo-relative files) from the checkout at
    /// `root`: when a checkpoint port is wired and the land touches the portfolio, every pending portfolio file plus
    /// what the checkpoint's reverse load and render answer, as the files to commit beside the caller's. The ledger
    /// records the pending files carried and the blobs rendered; the caller clears and records them only after the
    /// land is published. A refusal of the checkpoint refuses the land with the checkpoint's own code.
    fn checkpoint_files(
        &self,
        root: &Path,
        base: &str,
        committing: &[String],
        ledger: &mut WidenLedger,
    ) -> Result<Step<CheckpointFiles>, LandRefusal> {
        let (Some(port), Some(_)) = (self.checkpoint, self.ports.backlog_index) else {
            return Ok(Step::Done((Vec::new(), Vec::new())));
        };
        if !Self::any_feeds_index(committing)? {
            return Ok(Step::Done((Vec::new(), Vec::new())));
        }
        // Read now, under the merge slot (a branch land's outside attempt re-reads under it): a file another land
        // carried and cleared in between is not carried again from a stale snapshot.
        let pending = (port.pending)().map_err(|why| refuse(&why.code, why.detail))?;
        let mut all: Vec<String> = committing.to_vec();
        for file in &pending {
            if !all.contains(&file.path) {
                all.push(file.path.clone());
            }
        }
        let (closing, judged) = {
            let judged = self.judged.borrow();
            (judged.closing.clone(), judged.accepted.clone())
        };
        // Read the tip's `plans/` tree once lazily (via `list_tree`) and cache decoded blobs by path so
        // checking changed/unledgered files avoids walking commit -> trees on every file.
        let tree_blobs: RefCell<Option<std::collections::BTreeMap<String, Oid>>> =
            RefCell::new(None);
        let blob_cache: RefCell<std::collections::BTreeMap<String, Option<String>>> =
            RefCell::new(std::collections::BTreeMap::new());
        let base_text = |path: &str| -> Result<Option<String>, CheckpointRefusal> {
            if let Some(cached) = blob_cache.borrow().get(path) {
                return Ok(cached.clone());
            }
            let text = if path.starts_with("plans/") {
                if tree_blobs.borrow().is_none() {
                    let rev = oid_of(self.ports.repo, base).map_err(|why| CheckpointRefusal {
                        code: why.code,
                        detail: why.detail,
                    })?;
                    let mut map = std::collections::BTreeMap::new();
                    let mut cursor = None;
                    loop {
                        let page = self
                            .ports
                            .git
                            .list_tree(self.ports.repo, &rev, b"plans/", cursor, 100_000)
                            .map_err(|e| {
                                let r = from_git(e);
                                CheckpointRefusal {
                                    code: r.code,
                                    detail: r.detail,
                                }
                            })?;
                        for entry in page.entries {
                            if entry.kind == ObjectType::Blob {
                                // Skip unrelated non-UTF-8 entries under `plans/`: the land only ever
                                // looks up UTF-8 paths and must not be stopped by a stray filename.
                                if let Ok(p) = String::from_utf8(entry.path) {
                                    map.insert(p, entry.oid);
                                }
                            }
                        }
                        if page.complete {
                            break;
                        }
                        cursor = page.next_cursor;
                    }
                    *tree_blobs.borrow_mut() = Some(map);
                }
                let oid = tree_blobs
                    .borrow()
                    .as_ref()
                    .and_then(|map| map.get(path).cloned());
                match oid {
                    None => None,
                    Some(oid) => match self.object(&oid) {
                        Ok(Some((_, bytes))) => {
                            let s = String::from_utf8(bytes).map_err(|e| CheckpointRefusal {
                                code: "invalid-field".to_owned(),
                                detail: format!("{path} at {base}: not UTF-8: {e}"),
                            })?;
                            Some(s)
                        }
                        Ok(None) => {
                            return Err(CheckpointRefusal {
                                code: "land-object-unreadable".to_owned(),
                                detail: format!(
                                    "{path} at {base}: listed blob {} missing from object store",
                                    oid.as_str()
                                ),
                            });
                        }
                        Err(why) => {
                            return Err(CheckpointRefusal {
                                code: why.code,
                                detail: why.detail,
                            });
                        }
                    },
                }
            } else {
                match self.blob_at(base, path) {
                    Ok(Some(bytes)) => {
                        let s = String::from_utf8(bytes).map_err(|e| CheckpointRefusal {
                            code: "invalid-field".to_owned(),
                            detail: format!("{path} at {base}: not UTF-8: {e}"),
                        })?;
                        Some(s)
                    }
                    Ok(None) => None,
                    Err(why) => {
                        return Err(CheckpointRefusal {
                            code: why.code,
                            detail: why.detail,
                        });
                    }
                }
            };
            blob_cache
                .borrow_mut()
                .insert(path.to_owned(), text.clone());
            Ok(text)
        };
        let request = CheckpointRequest {
            root,
            committing: &all,
            pending: &pending,
            closing: &closing,
            judged: &judged,
            caller: port.caller,
            base: &base_text,
        };
        let answer = (port.load)(&request).map_err(|why| refuse(&why.code, why.detail))?;
        if let Some(unclosed) = answer.unclosed {
            return Ok(Step::Unclosed(unclosed));
        }
        self.judged.borrow_mut().notes = answer.notes;
        // A pending file the checkpoint did not answer is one the store does not know yet (before the initial load):
        // its own bytes are the only truth. One the store knows always comes back rendered from the store.
        let mut out: Vec<LandFile> = pending
            .iter()
            .filter(|file| !answer.files.iter().any(|f| f.path == file.path))
            .map(|file| LandFile {
                path: file.path.clone(),
                bytes: Some(file.bytes.clone()),
            })
            .collect();
        for file in answer.files {
            out.retain(|f| f.path != file.path);
            out.push(LandFile {
                path: file.path,
                bytes: file.bytes,
            });
        }
        let emitted: Vec<String> = out.iter().map(|f| f.path.clone()).collect();
        ledger.files = pending;
        ledger.rendered = answer.rendered;
        ledger.deferred = answer.after_publish;
        Ok(Step::Done((out, emitted)))
    }

    /// The checkpoint answered a row of a plan it could not close. The land's own plan (it commits a file under
    /// `plans/<dir>/`) refuses with the plan and the row named; any other plan joins `held`, and the caller judges
    /// and loads again without it. Every repeat adds one plan, so the loop ends.
    fn hold_unclosed(
        &self,
        unclosed: UnclosedRow,
        committing: &[String],
        held: &mut Vec<HeldPlan>,
    ) -> Result<(), LandRefusal> {
        let prefix = format!("plans/{}/", unclosed.plan);
        if committing.iter().any(|file| file.starts_with(&prefix)) {
            return Err(refuse(
                &unclosed.code,
                format!(
                    "plan {}, row {}: {}",
                    unclosed.plan, unclosed.row, unclosed.detail
                ),
            ));
        }
        if held.iter().any(|h| h.plan == unclosed.plan) {
            return Err(refuse(
                "land-checkpoint-answer-invalid",
                format!(
                    "the checkpoint named plan {} again after it was held back",
                    unclosed.plan
                ),
            ));
        }
        held.push(HeldPlan {
            plan: unclosed.plan,
            reason: format!("{}: {}", unclosed.code, unclosed.detail),
            row: Some(unclosed.row),
        });
        Ok(())
    }

    /// A paths land: the checkpoint over the main checkout, its files written through `door`; the paths written.
    fn write_checkpoint(
        &self,
        tip: &Oid,
        committing: &[String],
        door: &mut DoorWrites<'_>,
        ledger: &mut WidenLedger,
    ) -> Result<Step<Vec<String>>, LandRefusal> {
        let root = self.ports.repo.trusted_main_root();
        let mut written = Vec::new();
        let files = match self.checkpoint_files(root, tip.as_str(), committing, ledger)? {
            Step::Done((files, _)) => files,
            Step::Unclosed(unclosed) => return Ok(Step::Unclosed(unclosed)),
        };
        for file in files {
            match &file.bytes {
                Some(bytes) => door.put(&file.path, bytes),
                None => door.remove(&file.path),
            }
            .map_err(|why| refuse("land-checkpoint-unwritable", why))?;
            written.push(file.path);
        }
        Ok(Step::Done(written))
    }

    /// Whether this land can feed the index: a backlog port is wired and the caller's scope can reach a
    /// row file, a plan, a discussion or the index itself.
    fn may_feed_index(&self, paths: &[String]) -> Result<bool, LandRefusal> {
        if self.ports.backlog_index.is_none() {
            return Ok(false);
        }
        let scope = fgos_write_scope::canonicalize_all(paths)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        fgos_write_scope::scopes_overlap(&scope, &Self::index_feeding_globs())
            .map_err(|e| refuse("land-request-invalid", e.to_string()))
    }

    /// The globs of every path that feeds the index, the index itself included.
    fn index_feeding_globs() -> Vec<String> {
        INDEX_FEEDERS
            .iter()
            .copied()
            .chain([BACKLOG_INDEX])
            .map(str::to_owned)
            .collect()
    }

    /// A branch land: the index file to force into the merge result, when the merged change set (target
    /// tip to candidate) touches a path the index is built from, or the index itself, and the generator's
    /// text over the candidate checkout differs from the candidate's committed index. The rows are read
    /// from the candidate worktree, never from the main checkout.
    ///
    /// The backlog items a plan turning done cites are closed first, through `close_cited_items_in` over
    /// the candidate worktree, exactly as a paths land closes them, so the generator and its drift check
    /// see the merge result's new state. Returns the items closed and the index, each as a file to force
    /// into the merge result. `None`: the door does not own the index in this land (no port, no backlog
    /// directory, or nothing that feeds it changed); `Some` (possibly empty): the generator ran, so the
    /// index bytes are the door's and the branch's own are never judged.
    fn candidate_door_files(
        &self,
        command: &LandCommand,
        candidate: &LandCandidate,
        (source, target): (&Oid, &Oid),
        ledger: &mut WidenLedger,
    ) -> Result<(Option<Vec<LandFile>>, Vec<String>), LandRefusal> {
        let Some(port) = self.ports.backlog_index else {
            return Ok((None, Vec::new()));
        };
        if !candidate.worktree.join(BACKLOG_ROOT).is_dir() {
            return Ok((None, Vec::new()));
        }
        let changed =
            self.changed_paths(target, &oid_of(self.ports.repo, &candidate.candidate)?)?;
        if !Self::any_feeds_index(&changed)? {
            return Ok((None, Vec::new()));
        }
        // The door's item writes only feed the generator and the bytes read back below; the candidate
        // worktree goes back as it was so abandoning the session finds it clean.
        let mut door = DoorWrites::new(&candidate.worktree);
        // The land's own plan is the one the source branch itself changes (merge base to source), never what the
        // candidate carries beyond it: the outside pass's renders already sit in the candidate.
        let own = self.changed_paths(&self.merge_base(target, source)?, source)?;
        let out = self.door_files_in(
            (command, port),
            candidate,
            (&changed, &own),
            target,
            &mut door,
            ledger,
        );
        match out {
            Err(refusal) => Err(door.restore_into(refusal)),
            Ok((files, checkpoint_paths)) => match door.restore() {
                Some(note) => Err(refuse("land-backlog-restore-failed", note)),
                None => Ok((Some(files), checkpoint_paths)),
            },
        }
    }

    /// The door's files of a branch land: those `candidate_door_files` built (the widens already in them), or,
    /// when the door owns no index in this land, the pending widens alone after the unwritten-index judge.
    fn door_or_widen_files(
        &self,
        command: &LandCommand,
        candidate: &LandCandidate,
        (source, target): (&Oid, &Oid),
        (door_files, files): (Option<Vec<LandFile>>, &[LandFile]),
        ledger: &mut WidenLedger,
    ) -> Result<Vec<LandFile>, LandRefusal> {
        if let Some(door_files) = door_files {
            return Ok(door_files);
        }
        if self.ports.backlog_index.is_some() {
            self.judge_unwritten_index(command, (source, target), files)?;
        }
        // The widens follow what the branch itself changed (merge base to source), the same list both passes see.
        let own = self.changed_paths(&self.merge_base(target, source)?, source)?;
        self.candidate_widen_files(command, candidate, &own, ledger)
    }

    fn door_files_in(
        &self,
        (command, port): (&LandCommand, BacklogPort<'_>),
        candidate: &LandCandidate,
        (changed, own): (&[String], &[String]),
        target: &Oid,
        door: &mut DoorWrites,
        ledger: &mut WidenLedger,
    ) -> Result<(Vec<LandFile>, Vec<String>), LandRefusal> {
        let mut out = Vec::new();
        *self.judged.borrow_mut() = Judgement::default();
        // The pending widens go into the candidate first, so the judge of the plans turning done, the render and
        // the commit all read the one plan file that carries them.
        for widened in self.candidate_widen_files(command, candidate, own, ledger)? {
            if let Some(bytes) = &widened.bytes {
                door.put(&widened.path, bytes)
                    .map_err(|why| refuse("land-plan-widen-failed", why))?;
            }
            out.push(widened);
        }
        // A plan the checkpoint cannot close a row of is held back and the land judges again without it.
        let widened_len = out.len();
        let mut held: Vec<HeldPlan> = Vec::new();
        let (carried, checkpoint_paths) = loop {
            let mark = door.mark();
            let closed = self.close_cited_items_in(
                &candidate.worktree,
                (changed, own),
                self.checkpoint.is_some(),
                (target, &held),
                door,
            )?;
            for item in closed {
                let bytes = std::fs::read(candidate.worktree.join(&item))
                    .map_err(|e| refuse("land-backlog-item-unreadable", format!("{item}: {e}")))?;
                out.push(LandFile {
                    path: item,
                    bytes: Some(bytes),
                });
            }
            // The checkpoint over the candidate: the pending rows and rendered files are laid into the worktree
            // (restored with the door's other writes) so the generator below counts them, and ride in the merge
            // result.
            match self.checkpoint_files(&candidate.worktree, target.as_str(), changed, ledger)? {
                Step::Done(answer) => break answer,
                Step::Unclosed(unclosed) => {
                    self.hold_unclosed(unclosed, own, &mut held)?;
                    if let Some(note) = door.rollback(mark) {
                        return Err(refuse("land-backlog-restore-failed", note));
                    }
                    out.truncate(widened_len);
                }
            }
        };
        for file in &carried {
            match &file.bytes {
                Some(bytes) => door.put(&file.path, bytes),
                None => door.remove(&file.path),
            }
            .map_err(|why| refuse("land-checkpoint-unwritable", why))?;
        }
        let index_rendered = carried.iter().any(|f| f.path == BACKLOG_INDEX);
        overlay(&mut out, carried);
        if index_rendered {
            return Ok((out, checkpoint_paths));
        }
        let unreadable = |e: std::io::Error| refuse("land-backlog-index-failed", e.to_string());
        let mut rows = Vec::new();
        for dir in [BACKLOG_ROOT, BACKLOG_ARCHIVE_ROOT] {
            let listing = match std::fs::read_dir(candidate.worktree.join(dir)) {
                Ok(listing) => listing,
                Err(e)
                    if dir == BACKLOG_ARCHIVE_ROOT && e.kind() == std::io::ErrorKind::NotFound =>
                {
                    continue
                }
                Err(e) => return Err(unreadable(e)),
            };
            for entry in listing {
                let name = entry
                    .map_err(unreadable)?
                    .file_name()
                    .to_string_lossy()
                    .into_owned();
                if name.ends_with(".md") {
                    rows.push(format!("{dir}/{name}"));
                }
            }
        }
        let text = (port.index)(&candidate.worktree, &rows).map_err(index_refusal)?;
        let committed = self.blob_at(&candidate.candidate, BACKLOG_INDEX)?;
        if committed.as_deref() != Some(text.as_bytes()) {
            out.push(LandFile {
                path: BACKLOG_INDEX.to_owned(),
                bytes: Some(text.into_bytes()),
            });
        }
        Ok((out, checkpoint_paths))
    }

    /// The branch land exempted `plans/backlog.md` from the footprint judge and from conflict settling
    /// because the door would write it. When the door did not (nothing fed it, or no backlog directory),
    /// the exemption lapses: the branch's own index edit is judged against the footprint, and a conflict
    /// in it is undeclared unless a declared regeneration owns it.
    fn judge_unwritten_index(
        &self,
        command: &LandCommand,
        (source, target): (&Oid, &Oid),
        files: &[LandFile],
    ) -> Result<(), LandRefusal> {
        if let Some(footprint) = &command.footprint {
            let base = self.merge_base(target, source)?;
            let edited = self
                .changed_paths(&base, source)?
                .iter()
                .any(|path| path == BACKLOG_INDEX);
            if edited && !self.matches_any(BACKLOG_INDEX, footprint)? {
                return Err(refuse("land-outside-footprint", BACKLOG_INDEX));
            }
        }
        let conflicted = files.iter().any(|f| f.path == BACKLOG_INDEX);
        if conflicted
            && !fgos_write_scope::matches_including_store(
                BACKLOG_INDEX.as_bytes(),
                &self.regen_files,
            )
            .map_err(|e| refuse("land-regenerate-failed", e.to_string()))?
        {
            return Err(refuse("land-conflict-aborted", BACKLOG_INDEX));
        }
        Ok(())
    }

    /// Whether any of `paths` feeds the index (or is the index).
    fn any_feeds_index(paths: &[String]) -> Result<bool, LandRefusal> {
        let globs = Self::index_feeding_globs();
        for path in paths {
            if fgos_write_scope::matches(path.as_bytes(), &globs)
                .map_err(|e| refuse("land-request-invalid", e.to_string()))?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// When the files this land commits (`committed`, plus the item files the door wrote: `writes`)
    /// include one the index is built from, or the index itself, the generator's text goes to
    /// `plans/backlog.md` through `door`, replacing whatever bytes the caller had there. Returns the
    /// index path when it is part of the commit. The caller restores `door` on a refusal.
    fn write_index(
        &self,
        committed: &[String],
        writes: &[String],
        door: &mut DoorWrites,
    ) -> Result<Option<String>, LandRefusal> {
        let Some(port) = self.ports.backlog_index else {
            return Ok(None);
        };
        let root = self.ports.repo.trusted_main_root();
        if !root.join(BACKLOG_ROOT).is_dir() {
            return Ok(None);
        }
        let committing: Vec<String> = committed
            .iter()
            .chain(writes.iter().filter(|w| !committed.contains(w)))
            .cloned()
            .collect();
        if !Self::any_feeds_index(&committing)? {
            return Ok(None);
        }
        let regenerated = (port.index)(root, &committing).map_err(index_refusal)?;
        door.put(BACKLOG_INDEX, regenerated.as_bytes())
            .map_err(|e| refuse("land-backlog-index-failed", e))?;
        Ok(Some(BACKLOG_INDEX.to_owned()))
    }

    /// The scope as concrete files with the index left out: an entry that covers the index (a directory
    /// prefix or a glob) is replaced by the changed files under it, every other entry stays as named.
    fn concrete_paths_without_index<'h>(
        &self,
        paths: &[String],
        held: &dyn Fn() -> Held<'h>,
    ) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let baseline = p
            .git
            .preflight_commit(p.repo, held()?, None)
            .map_err(from_git)?;
        let mut files: Vec<String> = Vec::new();
        for entry in paths {
            let one = std::slice::from_ref(entry);
            if !entry.contains(['*', '?', '[', '{']) && !self.matches_any(BACKLOG_INDEX, one)? {
                if !files.contains(entry) {
                    files.push(entry.clone());
                }
                continue;
            }
            for (changed, _) in &baseline.dirty {
                if changed != BACKLOG_INDEX
                    && !files.contains(changed)
                    && self.matches_any(changed, one)?
                {
                    files.push(changed.clone());
                }
            }
        }
        Ok(files)
    }

    /// The concrete files the caller's `paths` commit: every changed file in the checkout one of them
    /// matches, plus each path that names a file outright. Globs are expanded here so the index
    /// generator sees files, never patterns.
    fn concrete_paths<'h>(
        &self,
        paths: &[String],
        held: &dyn Fn() -> Held<'h>,
    ) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let baseline = p
            .git
            .preflight_commit(p.repo, held()?, None)
            .map_err(from_git)?;
        let mut files: Vec<String> = paths
            .iter()
            .filter(|path| !path.contains(['*', '?', '[', '{']))
            .cloned()
            .collect();
        for (changed, _) in &baseline.dirty {
            if !files.contains(changed) && self.matches_any(changed, paths)? {
                files.push(changed.clone());
            }
        }
        Ok(files)
    }

    /// For every plan this land turns `done`, set each cited backlog item that is not done to done, through `door`
    /// or, when the store knows the item, through the checkpoint after the publish. A plan turns `done` when the
    /// file the land commits says so and the target tip does not, or (when the checkpoint will run) when the store
    /// says so and the file does not. Every plan's rows are judged before any row file is written. A plan that
    /// cannot be judged or whose row the table will not close refuses the land when it is the land's own (the land
    /// commits a file under `plans/<dir>/`) and is held back otherwise: its `done` is not rendered and none of its
    /// rows close. The index is not written here; `write_index` regenerates it for every land that feeds it. An item
    /// the door adds itself is read at the tip, never from the working tree, so its own uncommitted edits cannot ride
    /// into the commit and a repeat after a crash writes the same bytes; an item inside the caller's own `paths` is
    /// the caller's bytes, set to done.
    /// Returns the item paths the door put in place or found already in place: the commit's extra writes.
    /// The caller restores `door` on a refusal.
    fn close_cited_items(
        &self,
        paths: &[String],
        (committing, ask_store): (&[String], bool),
        judging: (&Oid, &[HeldPlan]),
        door: &mut DoorWrites,
    ) -> Result<Vec<String>, LandRefusal> {
        self.close_cited_items_in(
            self.ports.repo.trusted_main_root(),
            (paths, committing),
            ask_store,
            judging,
            door,
        )
    }

    /// `close_cited_items` over the checkout at `root`: the main checkout for a paths land, the candidate
    /// worktree for a branch land (where `paths` and `committing` are the concrete files the merge changes).
    fn close_cited_items_in(
        &self,
        root: &Path,
        (paths, committing): (&[String], &[String]),
        ask_store: bool,
        (tip, held_before): (&Oid, &[HeldPlan]),
        door: &mut DoorWrites,
    ) -> Result<Vec<String>, LandRefusal> {
        let Some(port) = self.ports.backlog_index else {
            return Ok(Vec::new());
        };
        let scope = fgos_write_scope::canonicalize_all(paths)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        let plan_files = ["plans/*/plan.md".to_owned()];
        let reaches_plans = fgos_write_scope::scopes_overlap(&scope, &plan_files)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        let store = ask_store.then_some(self.checkpoint).flatten();
        if !reaches_plans && store.is_none() {
            return Ok(Vec::new());
        }
        // A plan held back by an earlier judging of this attempt stays out: its rows are not asked about or closed.
        let mut turning = self.plans_turning_done(root, &scope, reaches_plans, store, tip)?;
        turning.retain(|plan| !held_before.iter().any(|h| h.plan == plan.dir));
        if !root.join(BACKLOG_ROOT).is_dir() {
            let mut judged = self.judged.borrow_mut();
            judged.accepted = turning.into_iter().map(|p| p.dir).collect();
            judged.held = held_before.to_vec();
            return Ok(Vec::new());
        }
        let own = |dir: &str| {
            let prefix = format!("plans/{dir}/");
            committing.iter().any(|file| file.starts_with(&prefix))
        };
        let mut held: Vec<HeldPlan> = held_before.to_vec();
        let mut resolved: Vec<(String, Vec<ResolvedRow>)> = Vec::new();
        for plan in &turning {
            match self.resolve_plan_rows(root, port, &scope, tip, plan) {
                Ok(rows) => resolved.push((plan.dir.clone(), rows)),
                Err((_, refusal)) if own(&plan.dir) => return Err(refusal),
                Err((row, refusal)) => held.push(HeldPlan {
                    plan: plan.dir.clone(),
                    row,
                    reason: format!("{}: {}", refusal.code, refusal.detail),
                }),
            }
        }
        // One question to the store for every plan at once; without a checkpoint every row closes through its file.
        let asks: Vec<PlanRows> = resolved
            .iter()
            .map(|(dir, rows)| PlanRows {
                plan: dir.clone(),
                rows: rows.iter().map(|row| row.id.clone()).collect(),
            })
            .collect();
        let answers: Option<Vec<PlanClose>> = match self.checkpoint {
            Some(checkpoint) if asks.iter().any(|ask| !ask.rows.is_empty()) => {
                let answers =
                    (checkpoint.close_items)(&asks).map_err(|why| refuse(&why.code, why.detail))?;
                if answers.len() != asks.len() {
                    return Err(refuse(
                        "land-checkpoint-answer-invalid",
                        format!(
                            "the checkpoint answered {} plans for {} asked",
                            answers.len(),
                            asks.len()
                        ),
                    ));
                }
                Some(answers)
            }
            Some(_) => Some(vec![PlanClose::default(); asks.len()]),
            None => None,
        };
        let mut judged = Judgement::default();
        let mut by_file: Vec<(String, Vec<u8>)> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for (at, (dir, rows)) in resolved.into_iter().enumerate() {
            let verdict = answers.as_ref().map(|all| &all[at]);
            if let Some(refused) = verdict.and_then(|v| v.refused.as_ref()) {
                let detail = format!(
                    "plan {dir}, row {}: {}",
                    refused.row, refused.refusal.detail
                );
                if own(&dir) {
                    return Err(refuse(&refused.refusal.code, detail));
                }
                held.push(HeldPlan {
                    plan: dir,
                    row: Some(refused.row.clone()),
                    reason: format!("{}: {}", refused.refusal.code, refused.refusal.detail),
                });
                continue;
            }
            for row in rows {
                if seen.contains(&row.id) {
                    continue;
                }
                seen.push(row.id.clone());
                // With the checkpoint the store closes the rows it knows after the publish (the checkpoint is handed
                // them in `closing` and renders their `done` into the file); only a row the store does not know still
                // closes through its file.
                let unknown = verdict.is_none_or(|v| v.unknown.contains(&row.id));
                if unknown {
                    by_file.push((row.item, row.desired));
                } else {
                    judged.closing.push(ClosingRow {
                        id: row.id,
                        plan: dir.clone(),
                    });
                }
            }
            judged.accepted.push(dir);
        }
        judged.held = held;
        let mut writes = Vec::with_capacity(by_file.len());
        for (item, bytes) in by_file {
            door.put(&item, &bytes)
                .map_err(|e| refuse("land-backlog-item-unwritable", e))?;
            writes.push(item);
        }
        *self.judged.borrow_mut() = judged;
        Ok(writes)
    }

    /// The plans this land turns `done`, in name order: those under the land's scope whose committed file says
    /// `done` and the target tip's does not, plus those the store calls `done`, when the checkpoint will run
    /// (`store`). Only the target tip counts as already done: a working file that says `done` and is not committed
    /// here is judged like any other. A plan the target tip already says `done` is never listed.
    fn plans_turning_done(
        &self,
        root: &Path,
        scope: &[String],
        reaches_plans: bool,
        store: Option<CheckpointPort<'_>>,
        tip: &Oid,
    ) -> Result<Vec<TurningPlan>, LandRefusal> {
        let mut turning: std::collections::BTreeMap<String, TurningPlan> = Default::default();
        let tip_done = |file: &str| -> Result<bool, LandRefusal> {
            Ok(self
                .blob_at(tip.as_str(), file)?
                .is_some_and(|before| status_in(file, &before).as_deref() == Some("done")))
        };
        if reaches_plans {
            let unreadable = |e: std::io::Error| refuse("land-plan-unreadable", e.to_string());
            for entry in std::fs::read_dir(root.join("plans")).map_err(unreadable)? {
                let entry = entry.map_err(unreadable)?;
                let dir = entry.file_name().to_string_lossy().into_owned();
                let file = format!("plans/{dir}/plan.md");
                if !entry.path().join("plan.md").is_file()
                    || !fgos_write_scope::matches(file.as_bytes(), scope)
                        .map_err(|e| refuse("land-request-invalid", e.to_string()))?
                {
                    continue;
                }
                let bytes = std::fs::read(root.join(&file))
                    .map_err(|e| refuse("land-plan-unreadable", format!("{file}: {e}")))?;
                if status_in(&file, &bytes).as_deref() != Some("done") || tip_done(&file)? {
                    continue;
                }
                turning.insert(dir.clone(), TurningPlan { dir, file, bytes });
            }
        }
        if let Some(port) = store {
            let dirs = (port.done_plans)(root).map_err(|why| refuse(&why.code, why.detail))?;
            for dir in dirs {
                if dir.contains('/') || turning.contains_key(&dir) {
                    continue;
                }
                let file = format!("plans/{dir}/plan.md");
                let Ok(bytes) = std::fs::read(root.join(&file)) else {
                    continue;
                };
                if tip_done(&file)? {
                    continue;
                }
                turning.insert(dir.clone(), TurningPlan { dir, file, bytes });
            }
        }
        Ok(turning.into_values().collect())
    }

    /// The rows one plan turning `done` closes, resolved to their files: the backlog ids it cites under `source`
    /// and does not list under `keepOpen`, read from the text the land commits. A failure names the plan and, once
    /// a row is the cause, the row, and keeps the refusal code the row's failure always had.
    fn resolve_plan_rows(
        &self,
        root: &Path,
        port: BacklogPort<'_>,
        scope: &[String],
        tip: &Oid,
        plan: &TurningPlan,
    ) -> Result<Vec<ResolvedRow>, (Option<String>, LandRefusal)> {
        let (file, bytes) = (&plan.file, &plan.bytes);
        let whole = |refusal: LandRefusal| (None, refusal);
        let invalid = |why: String| refuse("land-plan-source-invalid", format!("{file}: {why}"));
        let front = frontmatter_entries(file, bytes)
            .map_err(invalid)
            .map_err(whole)?;
        let entries = string_list(&front, "source")
            .map_err(invalid)
            .map_err(whole)?;
        // A row the plan lists under `keepOpen` stays as it is: the plan says it is not done.
        // The list is this plan's own: it must name backlog ids this plan cites as source.
        let keep_open = string_list(&front, "keepOpen")
            .map_err(invalid)
            .map_err(whole)?;
        for kept in &keep_open {
            if matches!(
                (port.classify)(kept),
                BacklogRef::Invalid | BacklogRef::NotBacklog
            ) {
                return Err(whole(refuse(
                    "land-plan-keep-open-invalid",
                    format!("{file}: keepOpen entry '{kept}' is not a backlog id"),
                )));
            }
            if !entries.contains(kept) {
                return Err(whole(refuse(
                    "land-plan-keep-open-invalid",
                    format!("{file}: keepOpen entry '{kept}' is not in this plan's source"),
                )));
            }
        }
        // A `p-` entry that is neither minted nor a legacy shape is a typo, not a source to skip.
        // Entries that are not backlog references (discussion paths, other ids) stay as they are.
        let mut ids: Vec<(String, bool)> = Vec::new();
        for entry in entries {
            if keep_open.contains(&entry) {
                continue;
            }
            match (port.classify)(&entry) {
                BacklogRef::Invalid => {
                    return Err(whole(refuse(
                        "land-plan-source-invalid",
                        format!("{file}: source '{entry}' is not a backlog id"),
                    )))
                }
                BacklogRef::Minted => ids.push((entry, true)),
                BacklogRef::Legacy => ids.push((entry, false)),
                BacklogRef::NotBacklog => {}
            }
        }
        ids.sort();
        ids.dedup();
        let mut rows = Vec::new();
        for (id, minted) in &ids {
            let on_row = |refusal: LandRefusal| {
                (
                    Some(id.clone()),
                    LandRefusal {
                        detail: format!("plan {}, row {id}: {}", plan.dir, refusal.detail),
                        ..refusal
                    },
                )
            };
            if let Some(row) = self
                .resolve_row(root, scope, tip, (id, *minted))
                .map_err(on_row)?
            {
                rows.push(row);
            }
        }
        Ok(rows)
    }

    /// One cited row's file and the bytes it has once done; `None` when the row needs no closing (a legacy id with
    /// no file, or a row already `done` or `dropped`).
    fn resolve_row(
        &self,
        root: &Path,
        scope: &[String],
        tip: &Oid,
        (id, minted): (&str, bool),
    ) -> Result<Option<ResolvedRow>, LandRefusal> {
        let prefix = format!("{id}-");
        // An item lives under the backlog directory or, once archived, under the archive's.
        let mut found: Vec<String> = Vec::new();
        for dir in [BACKLOG_ROOT, BACKLOG_ARCHIVE_ROOT] {
            let Ok(listing) = std::fs::read_dir(root.join(dir)) else {
                continue;
            };
            found.extend(
                listing
                    .filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.starts_with(&prefix) && n.ends_with(".md"))
                    .map(|n| format!("{dir}/{n}"))
                    // A legacy id with dashes also prefixes longer ids' files: the frontmatter id decides.
                    .filter(|item| {
                        std::fs::read(root.join(item))
                            .ok()
                            .and_then(|b| string_key_in(item, &b, "id"))
                            .as_deref()
                            == Some(id)
                    }),
            );
        }
        found.sort();
        let item = match found.as_slice() {
            [one] => one.clone(),
            // A legacy id may name no item file at all: it is then not an item the door closes.
            [] if !minted => return Ok(None),
            [] => {
                return Err(refuse(
                    "land-backlog-item-missing",
                    format!(
                        "the plan cites {id} but neither {BACKLOG_ROOT}/{id}-*.md nor {BACKLOG_ARCHIVE_ROOT}/{id}-*.md exists"
                    ),
                ))
            }
            _ => {
                return Err(refuse(
                    "land-backlog-item-ambiguous",
                    format!("{id}-*.md matches {} files: {}", found.len(), found.join(", ")),
                ))
            }
        };
        let invalid = |why: &str| refuse("land-backlog-item-invalid", format!("{item}: {why}"));
        let working = std::fs::read(root.join(&item))
            .map_err(|e| refuse("land-backlog-item-unreadable", format!("{item}: {e}")))?;
        let in_scope = fgos_write_scope::matches(item.as_bytes(), scope)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        let base = if in_scope {
            // The caller named this item: its bytes are the caller's, set to done.
            working.clone()
        } else {
            match self.blob_at(tip.as_str(), &item)? {
                Some(at_tip) => at_tip,
                None => {
                    return Err(refuse(
                        "land-backlog-item-missing",
                        format!("the plan cites {id} but {item} is not at the target tip"),
                    ))
                }
            }
        };
        frontmatter_entries(&item, &base).map_err(|why| invalid(&why))?;
        let status = status_in(&item, &base).ok_or_else(|| invalid("no string status"))?;
        // Done stays done; a dropped item was closed on purpose and is not flipped.
        if status == "done" || status == "dropped" {
            return Ok(None);
        }
        let desired = with_status_done(&base).ok_or_else(|| invalid("no status line"))?;
        // The tip bytes (the normal case) or the desired bytes (a repeat after a crash) are the
        // door's to replace; anything else is someone's uncommitted edit.
        if !in_scope && working != base && working != desired {
            return Err(refuse(
                "land-backlog-item-dirty",
                format!("{item} has uncommitted edits; commit or revert them, then land again"),
            ));
        }
        Ok(Some(ResolvedRow {
            id: id.to_owned(),
            item,
            desired,
        }))
    }

    /// The commit, gates and push of a paths land. `writes` is what is committed: the caller's `paths`
    /// plus whatever the door wrote itself. `kept` says whether a local commit of `writes` exists when
    /// this returns without a landed outcome: true once the commit is made, false again once it is undone.
    #[allow(clippy::too_many_arguments)]
    fn paths_commit<'h>(
        &self,
        command: &LandCommand,
        (writes, applied): (&[String], &[PendingPlan]),
        target: &str,
        held: &dyn Fn() -> Held<'h>,
        retries: u32,
        (tip, kept): (&Oid, &Cell<bool>),
        earlier_slotted: &mut Vec<TailStep>,
    ) -> Result<Option<LandOutcome>, LandRefusal> {
        let p = self.ports;
        let mut baseline = p
            .git
            .preflight_commit(p.repo, held()?, None)
            .map_err(from_git)?;
        // The named paths are already modified: they are what this land commits, not pre-existing dirt.
        // The same walk names the files a directory or glob entry of `writes` stands for: the gates judge those
        // files, because a `when` glob matches a file path and never the directory that holds it.
        let mut others = Vec::new();
        let mut gated = writes.to_vec();
        for entry in std::mem::take(&mut baseline.dirty) {
            if self.matches_any_including_store(&entry.0, writes)? {
                if !gated.contains(&entry.0) {
                    gated.push(entry.0.clone());
                }
            } else {
                others.push(entry);
            }
        }
        baseline.dirty = others;
        let passed = self.run_gates(
            p.repo.trusted_main_root(),
            &gated,
            &command.tests,
            tip,
            (None, false),
            &self.id(),
        )?;
        let commit_id = self.id();
        let result = match p.git.scoped_commit(
            p.repo,
            held()?,
            &baseline,
            &CommitRequest {
                writes: writes.to_vec(),
                message: command.message.clone(),
            },
            p.writer,
            &commit_id,
            &wal::OsFileSystem,
        ) {
            Ok(result) => result,
            Err(e) if e.cause == "containment-unproven" => {
                return Err(self.settle_unproven_commit(target, &commit_id, tip, held, kept, e));
            }
            Err(e) => return Err(from_git(e)),
        };
        let Some(commit) = result.oid else {
            return Err(refuse(
                "land-paths-empty",
                "the named paths have no changes to land",
            ));
        };
        kept.set(true);
        let unpublished = |refusal: LandRefusal| -> LandRefusal {
            match self.undo_commit(target, &commit, tip, held) {
                Ok(()) => {
                    kept.set(false);
                    refusal
                }
                Err(e) => LandRefusal {
                    detail: format!(
                        "{}; undoing local commit {} failed: {}",
                        refusal.detail,
                        commit.as_str(),
                        e.detail
                    ),
                    ..refusal
                },
            }
        };
        // A hook changed the commit's tree, files or parents: it is not what was gated; push nothing.
        if result.status != ResultCode::Committed {
            return Err(unpublished(refuse(
                "land-commit-contract-violation",
                format!(
                    "local commit {} ended {:?}, not a clean commit of the named paths; nothing pushed, \
                     the commit was undone",
                    commit.as_str(),
                    result.status
                ),
            )));
        }
        let guards = [
            command
                .footprint
                .is_some()
                .then(|| self.require_footprint_unchanged(tip, &commit, applied)),
            Some(self.require_host_unchanged(tip, &commit)),
            Some(self.require_plan_marker_kept(tip, &commit)),
        ];
        for refusal in guards.into_iter().flatten() {
            if let Err(refusal) = refusal {
                return Err(unpublished(refuse(
                    &refusal.code,
                    format!(
                        "{}; local commit {} was not pushed and was undone",
                        refusal.detail,
                        commit.as_str(),
                    ),
                )));
            }
        }
        // With the slot held no Land of this machine can move the remote; a rejection is another
        // machine or an outside push. Nothing was published, so the commit is undone and the caller
        // retries from a fresh sync.
        // A push that failed without an answer may have reached the remote: one read of the remote
        // settles it as delivered or undone; only an unreadable remote leaves the commit for
        // `fgos git recover`.
        // A push the door refused before sending anything left the remote untouched: undo it too.
        let push_id = self.id();
        let mut push_record_warning: Option<String> = None;
        self.progress("pushing", None);
        let pushed = match self.push_local_door(target, held()?, &push_id) {
            Ok(pushed) => pushed,
            Err((code, refusal)) if code != ResultCode::RemoteOutcomeUnknown => {
                return Err(unpublished(refusal));
            }
            Err((_, refusal)) => match self.read_delivery(held()?, target, &commit, tip) {
                // The remote holds the commit: the land is delivered whatever the push answered.
                Delivery::Delivered => {
                    push_record_warning = match held() {
                        Ok(held) => self
                            .close_push(&push_id, held)
                            .err()
                            .map(|e| open_push_warning(&push_id, &e.detail)),
                        Err(e) => Some(open_push_warning(&push_id, &e.detail)),
                    };
                    true
                }
                Delivery::NotDelivered => {
                    self.close_push(&push_id, held()?)?;
                    return Err(unpublished(LandRefusal {
                        retryable: true,
                        ..refusal
                    }));
                }
                Delivery::Undecided => return Err(name_recovery(refusal)),
            },
        };
        if !pushed {
            let refusal = refuse(
                "land-paths-push-rejected",
                format!(
                    "local commit {} was not pushed: the remote {target} moved",
                    commit.as_str()
                ),
            );
            return match self.undo_commit(target, &commit, tip, held) {
                Ok(()) => {
                    kept.set(false);
                    earlier_slotted.extend(passed.slotted_steps());
                    Ok(None)
                }
                Err(e) => Err(LandRefusal {
                    detail: format!("{}; undoing it failed: {}", refusal.detail, e.detail),
                    ..refusal
                }),
            };
        }
        Ok(Some(LandOutcome {
            main_sha: commit.as_str().into(),
            landed_paths: result.files,
            retries,
            gates_run: passed.runs(),
            gates_reused: Vec::new(),
            gates_slotted: {
                let mut slotted = std::mem::take(earlier_slotted);
                slotted.extend(passed.slotted_steps());
                slotted
            },
            gate_reports: passed.reports(),
            worktrees_removed: Vec::new(),
            worktrees_kept: Vec::new(),
            worktree_list_error: None,
            push_record_warning,
            checkout_warning: None,
            retained_note: None,
            branch_deleted: None,
            branch_kept: None,
            widens_settled: Vec::new(),
            widens_dropped: Vec::new(),
            files_settled: Vec::new(),
            checkpoint_rendered: Vec::new(),
            checkpoint_deferred: Vec::new(),
            checkpoint_warning: None,
            slot_held_ms: 0,
            slot_wait_ms: 0,
            tail_ms: 0,
            gate_ms: passed.ms(),
            tail_steps: Vec::new(),
            outside_steps: Vec::new(),
            journal_entries: 0,
            load_1m_centi: None,
        }))
    }

    /// Undo this land's own unpublished commit through the Git door: the branch and index return
    /// to `tip` and every worktree byte stays, so the checkout is as it was before the land.
    fn undo_commit<'h>(
        &self,
        branch: &str,
        commit: &Oid,
        tip: &Oid,
        held: &dyn Fn() -> Held<'h>,
    ) -> Result<(), LandRefusal> {
        let p = self.ports;
        let branch = ref_name(&format!("refs/heads/{branch}"))?;
        p.git
            .undo_unpublished_commit(p.repo, held()?, &branch, commit, tip, p.writer, &self.id())
            .map_err(at("undo local commit"))
    }

    /// The commit call failed `containment-unproven`: its effect may already be in the branch. Settle
    /// its chain through the recovery door in this land. A commit it finds is undone (nothing was
    /// pushed, so main is not left ahead of the remote); only a settle or undo that itself fails
    /// leaves the commit, and the refusal then names `fgos git recover`.
    fn settle_unproven_commit<'h>(
        &self,
        branch: &str,
        commit_id: &str,
        tip: &Oid,
        held: &dyn Fn() -> Held<'h>,
        kept: &Cell<bool>,
        unproven: OperationError,
    ) -> LandRefusal {
        let p = self.ports;
        let mut refusal = from_git(unproven);
        refusal.retryable = true;
        let settled = held().and_then(|held| {
            p.git
                .reconcile_operation(p.repo, held, p.writer, commit_id, None)
                .map_err(at("settle local commit"))
        });
        let commit = match &settled {
            Ok(outcome) if outcome["kind"] == "commit" => outcome["observed"]
                .as_str()
                .and_then(|sha| Oid::parse(sha, p.repo.object_format()).ok()),
            _ => None,
        };
        match (settled, commit) {
            // The settle says a commit was made but names no usable sha: the commit is kept.
            (Ok(outcome), None) if outcome["kind"] == "commit" => {
                kept.set(true);
                refusal = name_recovery(LandRefusal {
                    detail: format!(
                        "{}; the settled local commit names no readable sha",
                        refusal.detail
                    ),
                    ..refusal
                });
            }
            (Ok(_), None) => {
                refusal.detail = format!("{}; no local commit was made", refusal.detail);
            }
            (Ok(_), Some(commit)) => {
                kept.set(true);
                match self.undo_commit(branch, &commit, tip, held) {
                    Ok(()) => {
                        kept.set(false);
                        refusal.detail = format!(
                            "{}; local commit {} was not pushed and was undone",
                            refusal.detail,
                            commit.as_str()
                        );
                    }
                    Err(e) => {
                        refusal = name_recovery(LandRefusal {
                            detail: format!(
                                "{}; undoing local commit {} failed: {}",
                                refusal.detail,
                                commit.as_str(),
                                e.detail
                            ),
                            ..refusal
                        });
                    }
                }
            }
            (Err(e), _) => {
                kept.set(true);
                refusal = name_recovery(LandRefusal {
                    detail: format!("{}; {}", refusal.detail, e.detail),
                    ..refusal
                });
            }
        }
        refusal
    }

    /// The target of a paths land: the branch the main checkout has checked out, since that is the
    /// branch it commits.
    fn checked_out_target(&self, command: &LandCommand) -> Result<String, LandRefusal> {
        let p = self.ports;
        let target = self.target_branch(command)?;
        let dest = format!("refs/heads/{target}");
        match p.git.resolve_head(p.repo).map_err(from_git)? {
            HeadFact::Attached { target: head, .. } if head.as_str() == dest => Ok(target),
            other => Err(refuse(
                "land-target-not-checked-out",
                format!("the main checkout is on {other:?}, not {dest}"),
            )),
        }
    }

    /// Push the local target branch itself; `false` when the remote rejected it as non-fast-forward.
    fn push_local(&self, branch: &str, held: Vec<BorrowedHandle<'_>>) -> Result<bool, LandRefusal> {
        self.push_local_door(branch, held, &self.id())
            .map_err(|(_, refusal)| refusal)
    }

    /// `push_local`, with the Git door's code kept on a refusal so a caller can tell a push refused
    /// before anything was sent from one whose outcome is unknown. The push runs under `id`, so a
    /// caller that settles an unknown outcome can close that same transfer.
    fn push_local_door(
        &self,
        branch: &str,
        held: Vec<BorrowedHandle<'_>>,
        id: &str,
    ) -> Result<bool, (ResultCode, LandRefusal)> {
        let p = self.ports;
        let name = ref_name(&format!("refs/heads/{branch}"))
            // Nothing was sent yet, so this is a pre-send refusal: the caller undoes the commit.
            .map_err(|r| (ResultCode::Refused, r))?;
        let receipt = p
            .git
            .push_refs(
                p.repo,
                held,
                p.remote,
                &[RefMapping {
                    source: name.clone(),
                    destination: name,
                }],
                p.writer,
                id,
            )
            .map_err(|e| (e.code, from_git(e)))?;
        match receipt.remote {
            Remote::Acknowledged => Ok(true),
            Remote::Rejected => Ok(false),
            _ => Err((
                ResultCode::RemoteOutcomeUnknown,
                refuse("land-remote-outcome-unknown", "the push outcome is unknown"),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_prepare_subtracts_slot_held_ms_from_wait() {
        let clock = SlotClock::default();
        let ended = Instant::now();
        let asked = ended - Duration::from_millis(100);
        let detail = serde_json::json!({ "slotHeldMs": 30 });
        clock.record_refused_prepare(asked, ended, Some(&detail));
        assert_eq!(clock.millis(), 30);
        assert_eq!(clock.wait_millis(), 70);
        assert_eq!(
            clock.outside.borrow().as_slice(),
            &[TailStep {
                name: "slot-wait".to_owned(),
                ms: 70,
            }]
        );
    }

    // A land refused `git-timeout` used to answer the bare code, so nobody could tell which Git read ran out of
    // time; no other test reads the detail a Git refusal becomes.
    #[test]
    fn a_git_timeout_refusal_names_the_command_that_ran_and_how_long_it_ran() {
        let timed_out = OperationError {
            code: fgos_git::ResultCode::Refused,
            cause: "git-timeout".into(),
            retryable: false,
            operation_id: None,
            receipt: None,
            exit_code: None,
            signal: None,
            stderr: Vec::new(),
            detail: Some(Box::new(serde_json::json!({
                "path": "contained",
                "command": "status --porcelain --no-renames",
                "steps": {"step": "run", "prepare_ms": 64, "spawn_ms": 1, "run_ms": 33169},
            }))),
        };
        let refusal = at("fast-forward main")(timed_out);
        assert_eq!(refusal.code, "git-timeout");
        assert_eq!(
            refusal.detail,
            "fast-forward main: git-timeout: git status --porcelain --no-renames ran 33169 ms"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn regenerate_and_compare_restores_candidate_worktree_on_second_run_failure_and_deletions() {
        use std::os::unix::fs::symlink;
        use std::process::Command;

        let temp = std::env::temp_dir().join(format!("fgos-land-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        std::fs::create_dir_all(&temp).unwrap();
        let main = temp.join("repo");
        let run_git = |cwd: &Path, args: &[&str]| -> String {
            let out = Command::new("git")
                .arg("-C")
                .arg(cwd)
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8(out.stdout).unwrap().trim().to_owned()
        };
        assert!(Command::new("git")
            .args(["init", "-q", "--initial-branch=trunk"])
            .arg(&main)
            .status()
            .unwrap()
            .success());
        run_git(&main, &["config", "user.name", "Unit"]);
        run_git(&main, &["config", "user.email", "unit@example.invalid"]);
        std::fs::write(main.join("kept.rs"), "fn target() {}\n").unwrap();
        std::fs::write(main.join("del.rs"), "fn deleted_in_branch() {}\n").unwrap();
        run_git(&main, &["add", "."]);
        run_git(&main, &["commit", "-qm", "base"]);
        let head = run_git(&main, &["rev-parse", "HEAD"]);

        let driver = GitDriver::new(&temp.join("state")).unwrap();
        let repo = match driver.resolve_repo(&main, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!("not a repository"),
        };
        let remote = RemoteGrant {
            name: "origin".into(),
            pinned_url: temp.join("remote.git").to_string_lossy().into_owned(),
        };
        let log_dir = temp.join("logs");
        let next = || "unit-op".to_owned();
        let ports = LandPorts {
            git: &driver,
            repo: &repo,
            remote: &remote,
            writer: "unit",
            operation_id: &next,
            runner: &ShellRunner,
            writer_is_dead: &|_| false,
            log_dir: &log_dir,
            wait_ms: 5_000,
            slot_wait_ms: 5_000,
            backlog_index: None,
            worktree_removal: None,
            load_1m: None,
            capacity: None,
        };
        let regen = Regenerate {
            run: "if [ ! -f del.rs ]; then echo missing-del >&2; exit 1; fi".into(),
            files: vec!["*.rs".into(), "newdir/*.rs".into()],
            when: Vec::new(),
        };
        let config = LandConfig {
            gates: vec![],
            regenerate: Some(regen.clone()),
        };
        let lander = Lander {
            ports: &ports,
            config: &config,
            checkpoint: None,
            judged: RefCell::default(),
            regen_files: regen.files.clone(),
            hold: SlotClock::default(),
            hooks: LandHooks::default(),
            target: RefCell::default(),
        };
        let candidate = LandCandidate {
            worktree: main.clone(),
            source: head.clone(),
            target: head.clone(),
            candidate: head.clone(),
            tree: run_git(&main, &["rev-parse", "HEAD^{tree}"]),
            tree_digest: String::new(),
        };
        let branch_kept = LandFile {
            path: "kept.rs".into(),
            bytes: Some(b"fn branch() {}\n".to_vec()),
        };
        let branch_del = LandFile {
            path: "del.rs".into(),
            bytes: None,
        };
        let branch_new = LandFile {
            path: "newdir/added.rs".into(),
            bytes: Some(b"fn added() {}\n".to_vec()),
        };

        let refusal = lander
            .regenerate_and_compare(
                &candidate,
                &regen,
                "cmp-fail",
                &[&branch_kept, &branch_del, &branch_new],
            )
            .unwrap_err();
        assert_eq!(refusal.code, "land-conflict-aborted");
        assert!(refusal.detail.contains("missing-del"), "{}", refusal.detail);
        assert_eq!(
            std::fs::read_to_string(main.join("kept.rs")).unwrap(),
            "fn target() {}\n"
        );
        assert_eq!(
            std::fs::read_to_string(main.join("del.rs")).unwrap(),
            "fn deleted_in_branch() {}\n"
        );
        assert!(!main.join("newdir/added.rs").exists());

        // Symlink at a conflicted path is refused without touching the symlink's target.
        std::fs::write(temp.join("outside.txt"), "safe\n").unwrap();
        std::fs::remove_file(main.join("kept.rs")).unwrap();
        symlink(temp.join("outside.txt"), main.join("kept.rs")).unwrap();
        let sym_err = lander
            .regenerate_and_compare(
                &candidate,
                &Regenerate {
                    run: "true".into(),
                    ..regen
                },
                "cmp-sym",
                &[&branch_kept],
            )
            .unwrap_err();
        assert_eq!(sym_err.code, "land-regenerate-failed");
        assert!(sym_err.detail.contains("kept.rs"), "{}", sym_err.detail);
        assert_eq!(
            std::fs::read_to_string(temp.join("outside.txt")).unwrap(),
            "safe\n"
        );

        let _ = std::fs::remove_dir_all(&temp);
    }
}

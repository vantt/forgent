//! The one door that cleans up after attempts nobody finished: adopt judges every attempt directory that
//! is not closed and finishes the steps a dead supervisor left, then the attempt sockets no supervisor
//! holds any more are removed. Nothing here throws. (Node: `sweepAttempts` of `client.mjs`.)
//!
//! Retention of settled unit run directories reads here and deletes elsewhere: this module decides which unit
//! runs are prunable (`unit_run_prunable`, `prunable_unit_runs`); the one place a unit run directory is deleted
//! is `fgos-execution`'s `remove_unit_run_at`, which the caller of `prunable_unit_runs` goes through.

use super::adopt_scan::adopt_scan;
use crate::adopt::Verdict;
use crate::assignment_layout::list_assignment_runs;
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// What a sweep did: the verdicts (None when no root was named) and why adopt failed, if it did.
#[derive(Debug, Default)]
pub struct Swept {
    pub adopt: Option<Vec<(PathBuf, Verdict)>>,
    pub adopt_error: Option<String>,
    /// The unit run directories the retention rule removed; the caller that owns deletion fills it.
    pub pruned: Vec<PrunedRun>,
}

/// Adopt-scan `assignments_root` (when named), then run `remove_sockets` (the caller binds
/// `runtime_dir::remove_orphan_attempt_sockets` to its environment and uid). An adopt panic or socket failure
/// never propagates; a socket that cannot be removed is harmless until an attempt reuses its name.
pub fn sweep_attempts(
    assignments_root: Option<&Path>,
    probe_only: bool,
    kill_wait_ms: Option<u64>,
    remove_sockets: impl FnOnce(),
) -> Swept {
    let mut swept = Swept::default();
    if let Some(root) = assignments_root {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            adopt_scan(root, probe_only, kill_wait_ms)
        })) {
            Ok(verdicts) => swept.adopt = Some(verdicts),
            Err(panic) => {
                swept.adopt_error = Some(
                    panic
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_else(|| "adopt-failed".into()),
                );
            }
        }
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(remove_sockets));
    swept
}

/// One unit run directory a retention sweep removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrunedRun {
    pub run_dir: PathBuf,
    pub unit_run_id: String,
    pub bytes: u64,
}

/// One attempt of a unit run as the disk shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptReading {
    /// The attempt's own run id (`run.json`, else `result.json`); `None` when neither names one.
    pub run_id: Option<String>,
    /// The `cmd_<ms>_<hex>` attempt id of its `envelope.json`; plans cite an attempt by it too.
    pub attempt_id: Option<String>,
    /// The `at` time of its `closed.json`; `None` when it is not closed or the time cannot be read.
    pub closed_at_ms: Option<i64>,
}

/// What retention needs to know of one unit run directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRunReading {
    pub unit_run_id: String,
    /// The unit state derivation says `completed` or `failed` (the caller owns that derivation).
    pub settled: bool,
    pub assignment_ids: Vec<String>,
    pub attempts: Vec<AttemptReading>,
}

impl UnitRunReading {
    /// The short `unit-run-<ms>` form of the unit run id, which plans cite without the hash.
    pub fn short_id(&self) -> Option<&str> {
        let rest = self.unit_run_id.strip_prefix("unit-run-")?;
        let ms = rest.split('-').next().filter(|ms| !ms.is_empty())?;
        Some(&self.unit_run_id[..("unit-run-".len() + ms.len())])
    }

    /// Every id a plan might cite this run by: the unit run (full and short form), each assignment and each
    /// attempt (its run id and its `cmd_` attempt id).
    pub fn citable_ids(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.unit_run_id.as_str())
            .chain(self.short_id())
            .chain(self.assignment_ids.iter().map(String::as_str))
            .chain(self.attempts.iter().filter_map(|a| a.run_id.as_deref()))
            .chain(self.attempts.iter().filter_map(|a| a.attempt_id.as_deref()))
    }
}

/// Whether a unit run directory may be pruned: settled, every attempt closed, the newest `closed.json` time at
/// least `retention` before `now_ms` (a time in the future never qualifies), and none of its ids cited. A run
/// with no attempt, or an attempt whose close time or run id cannot be read, is kept.
pub fn unit_run_prunable(
    reading: &UnitRunReading,
    now_ms: i64,
    retention: Duration,
    cited: &HashSet<String>,
) -> bool {
    if !reading.settled || reading.attempts.is_empty() {
        return false;
    }
    let mut newest = i64::MIN;
    for attempt in &reading.attempts {
        let (Some(at), Some(_)) = (attempt.closed_at_ms, attempt.run_id.as_ref()) else {
            return false;
        };
        newest = newest.max(at);
    }
    let window = i64::try_from(retention.as_millis()).unwrap_or(i64::MAX);
    if now_ms.saturating_sub(newest) < window {
        return false;
    }
    !reading.citable_ids().any(|id| cited.contains(id))
}

fn run_id_of(run_dir: &Path) -> Option<String> {
    ["run.json", "result.json"].iter().find_map(|name| {
        let doc: serde_json::Value =
            serde_json::from_slice(&std::fs::read(run_dir.join(name)).ok()?).ok()?;
        doc.get("runId")?
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from)
    })
}

fn attempt_id_of(run_dir: &Path) -> Option<String> {
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(run_dir.join("envelope.json")).ok()?).ok()?;
    doc.get("attemptId")?
        .as_str()
        .filter(|s| !s.is_empty())
        .map(String::from)
}

fn closed_at_ms(run_dir: &Path) -> Option<i64> {
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(run_dir.join("closed.json")).ok()?).ok()?;
    parse_rfc3339_millis(doc.get("at")?.as_str()?)
}

/// Every unit run directory under `<fgos_dir>/assignments`, grouped from the attempt layout walk; `settled` is
/// asked once per unit run with its id and directory.
pub fn read_unit_runs(
    fgos_dir: &Path,
    settled: impl Fn(&str, &Path) -> bool,
) -> Vec<UnitRunReading> {
    let assignments = fgos_dir.join("assignments");
    let mut by_unit: Vec<UnitRunReading> = Vec::new();
    for entry in list_assignment_runs(fgos_dir) {
        let unit = entry.assignment_id.split('/').next().unwrap_or_default();
        if unit.is_empty() {
            continue;
        }
        let at = match by_unit.iter().position(|r| r.unit_run_id == unit) {
            Some(at) => at,
            None => {
                by_unit.push(UnitRunReading {
                    unit_run_id: unit.to_string(),
                    settled: settled(unit, &assignments.join(unit)),
                    assignment_ids: Vec::new(),
                    attempts: Vec::new(),
                });
                by_unit.len() - 1
            }
        };
        let reading = &mut by_unit[at];
        if !reading.assignment_ids.contains(&entry.assignment_id) {
            reading.assignment_ids.push(entry.assignment_id.clone());
        }
        reading.attempts.push(AttemptReading {
            run_id: run_id_of(&entry.run_dir),
            attempt_id: attempt_id_of(&entry.run_dir),
            closed_at_ms: closed_at_ms(&entry.run_dir),
        });
    }
    by_unit
}

/// The subset of `wanted` ids that a git-tracked file under `plans/` of `repo_root` names, in one pass over the
/// tracked files: each id-shaped token (letters, digits, `-`, `_`, `.`, `/`) is looked up whole, per path
/// segment and per run of segments, so a path such as `.fgos/assignments/<unit>/<seat>/1/runs/01` cites the unit
/// run and the assignment. `None` when the tracked list cannot be read, so the caller keeps everything.
pub fn ids_cited_by_plans(repo_root: &Path, wanted: &HashSet<String>) -> Option<HashSet<String>> {
    let git = || {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(repo_root);
        for var in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
        ] {
            cmd.env_remove(var);
        }
        cmd
    };
    let listing = git()
        .args(["ls-files", "-s", "-z", "--", "plans"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    // `<mode> <sha> <stage>\t<path>` per NUL-terminated entry; the blob ids are enough to read the content.
    let mut shas: Vec<String> = Vec::new();
    for entry in listing.stdout.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let Ok(entry) = std::str::from_utf8(entry) else {
            continue;
        };
        let Some((meta, _path)) = entry.split_once('\t') else {
            continue;
        };
        let mut parts = meta.split(' ');
        if let (Some(mode), Some(sha)) = (parts.next(), parts.next()) {
            if mode != "160000" && !shas.iter().any(|s| s == sha) {
                shas.push(sha.to_string());
            }
        }
    }
    let mut child = git()
        .args(["cat-file", "--batch"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        for sha in shas {
            if writeln!(stdin, "{sha}").is_err() {
                break;
            }
        }
    });
    let mut reader = std::io::BufReader::new(child.stdout.take()?);
    let mut cited = HashSet::new();
    let mut clean = true;
    loop {
        use std::io::{BufRead, Read};
        let mut header = String::new();
        match reader.read_line(&mut header) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => {
                clean = false;
                break;
            }
        }
        let fields: Vec<&str> = header.split_whitespace().collect();
        let [_, kind, size] = fields[..] else {
            continue;
        };
        let Ok(size) = size.parse::<usize>() else {
            clean = false;
            break;
        };
        let mut body = vec![0u8; size + 1];
        if reader.read_exact(&mut body).is_err() {
            clean = false;
            break;
        }
        if kind == "blob" && cited.len() < wanted.len() {
            collect_cited(&String::from_utf8_lossy(&body[..size]), wanted, &mut cited);
        }
    }
    let _ = writer.join();
    let _ = child.wait();
    clean.then_some(cited)
}

const MAX_TOKEN_SEGMENTS: usize = 16;

fn collect_cited(text: &str, wanted: &HashSet<String>, cited: &mut HashSet<String>) {
    let id_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/');
    for token in text.split(|c: char| !id_char(c)).filter(|t| !t.is_empty()) {
        let mut note = |candidate: &str| {
            let candidate = candidate.trim_end_matches(['.', '/']);
            if wanted.contains(candidate) && !cited.contains(candidate) {
                cited.insert(candidate.to_string());
            }
        };
        note(token);
        if !token.contains('/') {
            continue;
        }
        let segments: Vec<&str> = token.split('/').take(MAX_TOKEN_SEGMENTS).collect();
        for start in 0..segments.len() {
            let mut joined = String::new();
            for segment in &segments[start..] {
                if !joined.is_empty() {
                    joined.push('/');
                }
                joined.push_str(segment);
                note(&joined);
            }
        }
    }
}

/// The unit runs of `fgos_dir` that retention may remove at `now_ms`, with their directory size. The plan files
/// are read once, and only when some run is already settled, closed and old enough; every run is kept when they
/// cannot be listed. Nothing is deleted here.
pub fn prunable_unit_runs(
    fgos_dir: &Path,
    repo_root: &Path,
    retention: Duration,
    now_ms: i64,
    settled: impl Fn(&str, &Path) -> bool,
) -> Vec<PrunedRun> {
    let aged: Vec<UnitRunReading> = read_unit_runs(fgos_dir, settled)
        .into_iter()
        .filter(|r| unit_run_prunable(r, now_ms, retention, &HashSet::new()))
        .collect();
    if aged.is_empty() {
        return Vec::new();
    }
    let wanted: HashSet<String> = aged
        .iter()
        .flat_map(|r| r.citable_ids().map(String::from))
        .collect();
    let Some(cited) = ids_cited_by_plans(repo_root, &wanted) else {
        return Vec::new();
    };
    aged.into_iter()
        .filter(|r| unit_run_prunable(r, now_ms, retention, &cited))
        .map(|r| {
            let run_dir = fgos_dir.join("assignments").join(&r.unit_run_id);
            PrunedRun {
                bytes: dir_bytes(&run_dir),
                run_dir,
                unit_run_id: r.unit_run_id,
            }
        })
        .collect()
}

fn dir_bytes(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => dir_bytes(&entry.path()),
            Ok(kind) if kind.is_file() => entry.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

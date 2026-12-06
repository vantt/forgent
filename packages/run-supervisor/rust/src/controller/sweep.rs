//! The one door that cleans up after attempts nobody finished: adopt judges every attempt directory that
//! is not closed and finishes the steps a dead supervisor left, then the attempt sockets no supervisor
//! holds any more are removed. Nothing here throws. (Node: `sweepAttempts` of `client.mjs`.)

use super::adopt_scan::adopt_scan;
use crate::adopt::Verdict;
use crate::assignment_layout::list_assignment_runs;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// What a sweep did: the verdicts (None when no root was named) and why adopt failed, if it did.
#[derive(Debug, Default)]
pub struct Swept {
    pub adopt: Option<Vec<(PathBuf, Verdict)>>,
    pub adopt_error: Option<String>,
    /// The settled run directories the retention rule removed, one entry each.
    pub pruned: Vec<PrunedRun>,
}

/// Adopt-scan `assignments_root` (when named), then run `remove_sockets` (the caller binds
/// `runtime_dir::remove_orphan_attempt_sockets` to its environment and uid). An adopt panic or socket failure
/// never propagates; a socket that cannot be removed is harmless until an attempt reuses its name.
/// With `retention` named, settled run directories older than it are then removed (`prune_settled_runs`; the
/// repository root is the parent of the `.fgos` directory that holds `assignments_root`).
pub fn sweep_attempts(
    assignments_root: Option<&Path>,
    probe_only: bool,
    kill_wait_ms: Option<u64>,
    retention: Option<Duration>,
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
        if let (Some(age), Some(fgos_dir)) = (retention, root.parent()) {
            if let Some(repo_root) = fgos_dir.parent() {
                swept.pruned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    prune_settled_runs(fgos_dir, repo_root, age, SystemTime::now())
                }))
                .unwrap_or_default();
            }
        }
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(remove_sockets));
    swept
}

/// One run directory a retention sweep removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrunedRun {
    pub run_dir: PathBuf,
    pub run_id: String,
    pub bytes: u64,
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

/// The subset of `ids` that some git-tracked file under `plans/` of `repo_root` names; `None` when the tracked
/// list cannot be read, so the caller keeps everything.
fn ids_cited_by_plans(repo_root: &Path, ids: &HashSet<String>) -> Option<HashSet<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["ls-files", "-z", "--", "plans"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let mut cited = HashSet::new();
    for rel in out.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        if cited.len() == ids.len() {
            break;
        }
        let Ok(rel) = std::str::from_utf8(rel) else {
            continue;
        };
        let Ok(text) = std::fs::read(repo_root.join(rel)) else {
            continue;
        };
        let text = String::from_utf8_lossy(&text);
        cited.extend(ids.iter().filter(|id| text.contains(id.as_str())).cloned());
    }
    Some(cited)
}

/// Remove run directories under `<fgos_dir>/assignments` that are settled: `closed.json` exists and was written
/// at least `retention` before `now`, the run id is known, and no tracked file under `plans/` of `repo_root`
/// names that id. Open, unreadable-id and cited runs stay, as does everything when the plan files cannot be
/// listed. Each removal is returned.
fn prune_settled_runs(
    fgos_dir: &Path,
    repo_root: &Path,
    retention: Duration,
    now: SystemTime,
) -> Vec<PrunedRun> {
    let settled: Vec<(PathBuf, String)> = list_assignment_runs(fgos_dir)
        .into_iter()
        .filter_map(|entry| {
            let closed_at = std::fs::metadata(entry.run_dir.join("closed.json"))
                .ok()?
                .modified()
                .ok()?;
            if now.duration_since(closed_at).ok()? < retention {
                return None;
            }
            let id = run_id_of(&entry.run_dir)?;
            Some((entry.run_dir, id))
        })
        .collect();
    let ids: HashSet<String> = settled.iter().map(|(_, id)| id.clone()).collect();
    if ids.is_empty() {
        return Vec::new();
    }
    let Some(cited) = ids_cited_by_plans(repo_root, &ids) else {
        return Vec::new();
    };
    let mut pruned = Vec::new();
    for (run_dir, run_id) in settled {
        if cited.contains(&run_id) {
            continue;
        }
        let bytes = dir_bytes(&run_dir);
        if std::fs::remove_dir_all(&run_dir).is_ok() {
            pruned.push(PrunedRun {
                run_dir,
                run_id,
                bytes,
            });
        }
    }
    pruned
}

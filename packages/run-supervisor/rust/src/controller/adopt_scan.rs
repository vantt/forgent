//! The attempt directories not yet closed, and one judgement of each. The judgement itself is
//! `crate::adopt::adopt_one`, called in process: this module lists and calls, never decides.
//! (Node: `listOpenAttemptDirs`, `adoptScan` of (retired Node module `src/run-supervisor/client.mjs`; last at `85760c6f2`).)

use crate::adopt::{adopt_one, AdoptArgs, Target, Verdict};
use crate::assignment_layout::list_assignment_runs;
use fgos_holder_lock::DEFAULT_KILL_WAIT_MS;
use std::path::{Path, PathBuf};

/// Attempt directories (`runs/<name>` under `assignments_root`, which is `<fgos dir>/assignments`) with no
/// `closed.json`, sorted. The walk is the assignment layout's: a symlink and the depth limit are barriers it never
/// reads past. A root not named `assignments` has no layout.
pub fn list_open_attempt_dirs(assignments_root: &Path) -> Vec<PathBuf> {
    let Some(fgos_dir) = assignments_root.parent().filter(|_| {
        assignments_root
            .file_name()
            .is_some_and(|name| name == "assignments")
    }) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = list_assignment_runs(fgos_dir)
        .into_iter()
        .map(|entry| entry.run_dir)
        .filter(|dir| !dir.join("closed.json").exists())
        .collect();
    found.sort();
    found
}

/// Judge (and adopt unless `probe_only`) every attempt directory that is not closed: one verdict per
/// directory, in listing order. No directory, no verdicts.
pub fn adopt_scan(
    assignments_root: &Path,
    probe_only: bool,
    kill_wait_ms: Option<u64>,
) -> Vec<(PathBuf, Verdict)> {
    let args = AdoptArgs {
        target: Target::Scan,
        probe_only,
        kill_wait_ms: kill_wait_ms.unwrap_or(DEFAULT_KILL_WAIT_MS),
    };
    list_open_attempt_dirs(assignments_root)
        .into_iter()
        .map(|dir| {
            let verdict = adopt_one(&dir, &args);
            (dir, verdict)
        })
        .collect()
}

//! Pending footprint widens: the one durable record of a widen that waits for its phase's land.
//!
//! A widen no longer lands a plan commit of its own. It is written here, one file per widen, under the
//! main checkout's ignored runtime directory, so every reader on the machine (the land door, admission,
//! the run door through the host) shares one copy. One file per widen means two concurrent widens never
//! read-modify-write the same bytes. The land that carries the widened footprint into `plan.md` clears
//! the entries it settled only after it is published.

use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Where the pending widens live, relative to the main checkout.
const PENDING_DIR: &str = ".fgos/runtime/pending-widens";

/// One recorded widen of a plan phase: the canonical paths it added and the criterion that asked for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingWiden {
    pub phase: String,
    pub paths: Vec<String>,
    pub criterion: u32,
}

/// The pending widens of one plan directory, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PendingPlan {
    pub dir: String,
    pub widens: Vec<PendingWiden>,
}

/// The pending-widen store of one main checkout.
#[derive(Debug, Clone)]
pub struct PendingStore {
    dir: PathBuf,
}

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn plain_dir(plan_dir: &str) -> Result<(), String> {
    if plan_dir.is_empty() || plan_dir.contains(['/', '\\']) || plan_dir == "." || plan_dir == ".."
    {
        return Err(format!("pending-widen-plan-invalid: {plan_dir:?}"));
    }
    Ok(())
}

impl PendingStore {
    /// The store under `main_root`, the main checkout every worktree of the project shares.
    pub fn under(main_root: &Path) -> Self {
        Self {
            dir: main_root.join(PENDING_DIR),
        }
    }

    /// Records one widen. Nothing is written for a widen that names no path.
    pub fn record(&self, plan_dir: &str, widen: &PendingWiden) -> Result<(), String> {
        plain_dir(plan_dir)?;
        if widen.paths.is_empty() {
            return Ok(());
        }
        let dir = self.dir.join(plan_dir);
        std::fs::create_dir_all(&dir).map_err(|e| format!("pending-widen-write-failed: {e}"))?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let seq = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let name = format!("{nanos:040}-{:08}-{seq:08}.json", std::process::id());
        let bytes = serde_json::to_vec(widen).map_err(|e| e.to_string())?;
        // The durable-file door syncs the bytes and the directory and never replaces an existing name. It keeps a
        // failed write's temporary for diagnosis; nothing reads it, so it is removed here.
        fgos_durable_file::install_once(&dir, &name, &bytes)
            .map(|_| ())
            .map_err(|e| {
                if let Some(tmp) = &e.temporary {
                    let _ = std::fs::remove_file(tmp);
                }
                format!("pending-widen-write-failed: {e}")
            })
    }

    /// The pending widens of one plan, oldest first; a plan with none (or no store yet) has an empty list.
    pub fn read(&self, plan_dir: &str) -> Result<Vec<PendingWiden>, String> {
        self.read_with_warnings(plan_dir).map(|(widens, _)| widens)
    }

    /// [`Self::read`] plus a warning for each entry that could not be read. An unreadable entry is skipped and its
    /// file left for a person: its paths are simply not in the effective footprint (fail closed).
    pub fn read_with_warnings(
        &self,
        plan_dir: &str,
    ) -> Result<(Vec<PendingWiden>, Vec<String>), String> {
        plain_dir(plan_dir)?;
        let (entries, warnings) = self.entries(plan_dir)?;
        Ok((
            entries.into_iter().map(|(_, widen)| widen).collect(),
            warnings,
        ))
    }

    /// Every plan that has a pending widen, in directory order.
    pub fn read_all(&self) -> Result<Vec<PendingPlan>, String> {
        self.read_all_with_warnings().map(|(plans, _)| plans)
    }

    /// [`Self::read_all`] plus the warnings of [`Self::read_with_warnings`].
    pub fn read_all_with_warnings(&self) -> Result<(Vec<PendingPlan>, Vec<String>), String> {
        let listing = match std::fs::read_dir(&self.dir) {
            Ok(listing) => listing,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Vec::new(), Vec::new()))
            }
            Err(e) => return Err(format!("pending-widen-unreadable: {e}")),
        };
        let mut dirs = Vec::new();
        for entry in listing {
            let entry = entry.map_err(|e| format!("pending-widen-unreadable: {e}"))?;
            if entry.path().is_dir() {
                dirs.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        dirs.sort();
        let mut plans = Vec::new();
        let mut warnings = Vec::new();
        for dir in dirs {
            let (widens, skipped) = self.read_with_warnings(&dir)?;
            warnings.extend(skipped);
            if !widens.is_empty() {
                plans.push(PendingPlan { dir, widens });
            }
        }
        Ok((plans, warnings))
    }

    /// Removes the entries equal to `settled` (each match once), keeping any widen recorded since they were read.
    pub fn clear(&self, plan_dir: &str, settled: &[PendingWiden]) -> Result<(), String> {
        plain_dir(plan_dir)?;
        let mut left: Vec<&PendingWiden> = settled.iter().collect();
        for (path, widen) in self.entries(plan_dir)?.0 {
            if let Some(at) = left.iter().position(|s| **s == widen) {
                left.remove(at);
                std::fs::remove_file(&path)
                    .map_err(|e| format!("pending-widen-clear-failed: {e}"))?;
            }
        }
        // An emptied directory goes with its last entry; another widen may have just made it, so a refusal is fine.
        let _ = std::fs::remove_dir(self.dir.join(plan_dir));
        Ok(())
    }

    #[allow(clippy::type_complexity)]
    fn entries(
        &self,
        plan_dir: &str,
    ) -> Result<(Vec<(PathBuf, PendingWiden)>, Vec<String>), String> {
        let dir = self.dir.join(plan_dir);
        let listing = match std::fs::read_dir(&dir) {
            Ok(listing) => listing,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Vec::new(), Vec::new()))
            }
            Err(e) => return Err(format!("pending-widen-unreadable: {e}")),
        };
        let mut files = Vec::new();
        for entry in listing {
            let path = entry
                .map_err(|e| format!("pending-widen-unreadable: {e}"))?
                .path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.ends_with(".json") && !name.starts_with('.') {
                files.push(path);
            }
        }
        files.sort();
        let mut entries = Vec::new();
        let mut warnings = Vec::new();
        for path in files {
            let read = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()));
            match read {
                Ok(widen) => entries.push((path, widen)),
                Err(why) => warnings.push(format!(
                    "pending-widen-skipped: {}: {why}; its paths stay out of the effective footprint until a person fixes or removes the file",
                    path.display()
                )),
            }
        }
        Ok((entries, warnings))
    }
}

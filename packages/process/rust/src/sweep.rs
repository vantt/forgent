//! The directory sweep: stop every process that runs from inside a directory, by its recorded identity.
//!
//! A caller that is about to delete a directory it owns asks [`DirSweeper::stop_inside`] first, so nothing keeps
//! running from files that are gone. [`ProcSweeper`] is the sweep of this machine over [`crate::facts::scan`] and
//! [`crate::control::signal_by_identity`].

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::control::{signal_by_identity, Signal};
use crate::facts::{identity_of, scan, ProcTuple, Scan, ScanFilter};
use crate::ProcId;

/// Stops what still runs from inside a directory that is about to be deleted: deleting the directory removes the
/// files a process runs from, not the process.
pub trait DirSweeper {
    /// Stop every process (other than this one and its parent) whose executable or working directory is inside
    /// `dir`; the pids still alive afterwards, or whose identity could not be read.
    fn stop_inside(&self, dir: &Path) -> Vec<u32>;
}

/// The sweep of this machine: the process door's scan where it can scan (Linux; elsewhere the scan answers nothing,
/// so the sweep stops nothing), signals each process by its recorded identity so a reused pid is never hit, SIGTERM
/// then SIGKILL with a grace window after each.
#[derive(Debug, Clone, Copy)]
pub struct ProcSweeper {
    pub grace: Duration,
}

impl Default for ProcSweeper {
    fn default() -> Self {
        Self {
            grace: Duration::from_secs(2),
        }
    }
}

fn without_deleted_suffix(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|s| s.strip_suffix(" (deleted)")) {
        Some(clean) => PathBuf::from(clean),
        None => path,
    }
}

/// The processes (other than this one and its parent) whose executable or working directory is inside `dir`, as
/// the process door's scan saw them; the identity is `None` where it could not be read. Nothing where the
/// platform cannot scan.
fn processes_inside(dir: &Path) -> Vec<(u32, Option<ProcTuple>)> {
    let root = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let me = std::process::id();
    #[cfg(unix)]
    let parent = Some(std::os::unix::process::parent_id());
    #[cfg(not(unix))]
    let parent: Option<u32> = None;
    let Scan::Views(views) = scan(&ScanFilter::default()) else {
        return Vec::new();
    };
    let inside = |path: &Option<PathBuf>| {
        path.clone()
            .map(without_deleted_suffix)
            .is_some_and(|p| p.starts_with(&root))
    };
    let mut found: Vec<_> = views
        .into_iter()
        .filter(|view| view.pid.0 != me && Some(view.pid.0) != parent)
        .filter(|view| inside(&view.exe) || inside(&view.cwd))
        .map(|view| (view.pid.0, view.tuple))
        .collect();
    found.sort_unstable_by_key(|(pid, _)| *pid);
    found
}

impl ProcSweeper {
    /// The recorded process still runs under its pid: a pid reused since the scan is not it.
    fn still_there(pid: u32, tuple: &ProcTuple) -> bool {
        identity_of(ProcId(pid)).as_ref() == Some(tuple)
    }

    fn signal_and_wait(&self, pids: &[(u32, ProcTuple)], sig: Signal) -> Vec<u32> {
        for (_, tuple) in pids {
            let _ = signal_by_identity(tuple, sig);
        }
        let deadline = std::time::Instant::now() + self.grace;
        while std::time::Instant::now() < deadline
            && pids
                .iter()
                .any(|(pid, tuple)| Self::still_there(*pid, tuple))
        {
            std::thread::sleep(Duration::from_millis(50));
        }
        pids.iter()
            .filter(|(pid, tuple)| Self::still_there(*pid, tuple))
            .map(|(pid, _)| *pid)
            .collect()
    }
}

impl DirSweeper for ProcSweeper {
    fn stop_inside(&self, dir: &Path) -> Vec<u32> {
        let mut left = Vec::new();
        let mut known = Vec::new();
        for (pid, tuple) in processes_inside(dir) {
            match tuple {
                Some(tuple) => known.push((pid, tuple)),
                // A process without a readable identity cannot be signalled safely.
                None => left.push(pid),
            }
        }
        if known.is_empty() {
            return left;
        }
        let alive = self.signal_and_wait(&known, Signal::Term);
        let survivors: Vec<_> = known
            .into_iter()
            .filter(|(pid, _)| alive.contains(pid))
            .collect();
        if !survivors.is_empty() {
            left.extend(self.signal_and_wait(&survivors, Signal::Kill));
        }
        left
    }
}

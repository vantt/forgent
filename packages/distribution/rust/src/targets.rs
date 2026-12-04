//! Cargo target directories this project's lanes created outside any worktree: which lane each belongs to, whether
//! a process uses it, and the one way a closed lane's target is removed (`cargo clean --target-dir`, never a hand
//! delete). The shared land target (`fgos_git::LAND_CARGO_TARGET`) is listed but never reaped.
//!
//! Where targets live: `<worktrees>/targets/<lane>` and `<worktrees>/<lane>-target`, beside the linked worktrees.
//! A lane is open while a registered worktree carries its name (one name containing the other counts: keeping a
//! target by mistake costs disk, reaping an open lane's target by mistake costs a rebuild, so doubt keeps it).
use std::path::{Path, PathBuf};

/// What a listed directory is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    /// The one target every land shares; kept.
    Land,
    /// A lane's own target.
    Lane,
}

/// One cargo target directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub dir: PathBuf,
    pub kind: TargetKind,
    /// The lane the directory is named for (none for the land target).
    pub lane: Option<String>,
    /// A registered worktree carries the lane's name.
    pub lane_open: bool,
    /// A process uses the directory (a build holds it).
    pub in_use: bool,
}

/// Where a reap left one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Reaped,
    /// Kept, with the reason: `land-target`, `lane-open` or `in-use`.
    Kept(&'static str),
    /// `cargo clean` failed; the text is its error.
    Failed(String),
}

/// A target and what a reap did with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reaped {
    pub target: Target,
    pub outcome: Outcome,
}

fn lanes_in(dir: &Path, suffix: &str) -> Vec<(PathBuf, String)> {
    // A symlinked root points outside the worktrees directory; never walk or reap through it.
    if std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Vec::new();
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, String)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let lane = if suffix.is_empty() {
                name
            } else {
                name.strip_suffix(suffix)?.to_owned()
            };
            (!lane.is_empty()).then(|| (entry.path(), lane))
        })
        .collect();
    found.sort();
    found
}

fn lane_is_open(lane: &str, registered: &[PathBuf]) -> bool {
    registered.iter().any(|worktree| {
        worktree
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.contains(lane) || lane.contains(name))
    })
}

/// The project's cargo target directories. `worktrees` is the directory holding the linked worktrees, `land_target`
/// the shared land target's path, `registered` the registered worktrees, `in_use` the process-facts question.
pub fn list(
    worktrees: &Path,
    land_target: &Path,
    registered: &[PathBuf],
    in_use: &dyn Fn(&Path) -> bool,
) -> Vec<Target> {
    let mut targets = Vec::new();
    if land_target.is_dir() {
        targets.push(Target {
            dir: land_target.to_path_buf(),
            kind: TargetKind::Land,
            lane: None,
            lane_open: false,
            in_use: in_use(land_target),
        });
    }
    let found = lanes_in(&worktrees.join("targets"), "")
        .into_iter()
        .chain(lanes_in(worktrees, "-target"));
    for (dir, lane) in found {
        targets.push(Target {
            lane_open: lane_is_open(&lane, registered),
            in_use: in_use(&dir),
            lane: Some(lane),
            kind: TargetKind::Lane,
            dir,
        });
    }
    targets
}

/// Removes the target of every closed lane no process uses, through `clean` (which runs `cargo clean --target-dir`).
pub fn reap(targets: Vec<Target>, clean: &dyn Fn(&Path) -> Result<(), String>) -> Vec<Reaped> {
    targets
        .into_iter()
        .map(|target| {
            let outcome = if target.kind == TargetKind::Land {
                Outcome::Kept("land-target")
            } else if target.lane_open {
                Outcome::Kept("lane-open")
            } else if target.in_use {
                Outcome::Kept("in-use")
            } else {
                match clean(&target.dir) {
                    Ok(()) => Outcome::Reaped,
                    Err(error) => Outcome::Failed(error),
                }
            };
            Reaped { target, outcome }
        })
        .collect()
}

/// Whether a process holds `dir`: a descriptor on the directory itself or on a cargo build lock under it. A process
/// list this platform cannot read counts as in use.
///
/// A point-in-time process snapshot may authorize the deletion because the deletion is guarded and cheap to get
/// wrong: `cargo clean` refuses a directory without `CACHEDIR.TAG`, so it cannot remove a directory that is not a
/// cargo target, and a reap that races a build that starts afterwards costs only a rebuild.
#[cfg(unix)]
pub fn in_use_by_process(dir: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let mut probes = vec![dir.to_path_buf()];
    if let Ok(profiles) = std::fs::read_dir(dir) {
        probes.extend(
            profiles
                .flatten()
                .map(|entry| entry.path().join(".cargo-lock")),
        );
    }
    probes.iter().any(|path| {
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        fgos_process::facts::file_users(meta.dev(), meta.ino())
            .is_none_or(|users| !users.is_empty())
    })
}

/// Without a process list nothing can be judged idle.
#[cfg(not(unix))]
pub fn in_use_by_process(_dir: &Path) -> bool {
    true
}

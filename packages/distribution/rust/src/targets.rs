//! Cargo target directories this project's lanes created outside any worktree: which lane each belongs to, whether
//! a process uses it, and the one way a closed lane's target is removed (`cargo clean --target-dir`, never a hand
//! delete). The shared land target (`fgos_git::LAND_CARGO_TARGET`) is listed and never reaped whole; it is trimmed to
//! a size budget instead (`trim_to_budget`), oldest build outputs first, only while no process uses it.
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
    /// The one target every release check shares; kept, trimmed to its own budget.
    Release,
    /// The one target the seat shares; kept, trimmed to its own budget. Absent until the seat creates it.
    Seat,
    /// A head's own target (`<worktrees>/targets/head-<key>`), keyed by the head's role so a rotated head finds its
    /// warm build; trimmed to its own budget, and reaped once no process uses it and nothing was built within the
    /// idle age.
    Head,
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
    /// Kept, with the reason: `land-target`, `release-target`, `seat-target`, `head-recent`, `lane-open` or `in-use`.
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

/// The directory name prefix of a head's own target under `<worktrees>/targets`.
const HEAD_TARGET_PREFIX: &str = "head-";

/// The head targets present under `<worktrees>/targets`: the directories the budget trim covers.
pub fn head_dirs(worktrees: &Path) -> Vec<PathBuf> {
    lanes_in(&worktrees.join("targets"), "")
        .into_iter()
        .filter(|(_, name)| name.starts_with(HEAD_TARGET_PREFIX))
        .map(|(dir, _)| dir)
        .collect()
}

/// The project's cargo target directories. `worktrees` is the directory holding the linked worktrees, `land_target`
/// the shared land target's path, `release_target` the shared release-check target's path, `registered` the registered worktrees, `in_use` the process-facts question.
pub fn list(
    worktrees: &Path,
    land_target: &Path,
    release_target: &Path,
    seat_target: &Path,
    registered: &[PathBuf],
    in_use: &dyn Fn(&Path) -> bool,
) -> Vec<Target> {
    let mut targets = Vec::new();
    for (kind, dir) in [
        (TargetKind::Land, land_target),
        (TargetKind::Release, release_target),
        (TargetKind::Seat, seat_target),
    ] {
        if dir.is_dir() {
            targets.push(Target {
                dir: dir.to_path_buf(),
                kind,
                lane: None,
                lane_open: false,
                in_use: in_use(dir),
            });
        }
    }
    let found = lanes_in(&worktrees.join("targets"), "")
        .into_iter()
        .map(|(dir, lane)| (dir, lane, true))
        .chain(
            lanes_in(worktrees, "-target")
                .into_iter()
                .map(|(dir, lane)| (dir, lane, false)),
        );
    for (dir, lane, under_targets) in found {
        let kind = if under_targets && lane.starts_with(HEAD_TARGET_PREFIX) {
            TargetKind::Head
        } else {
            TargetKind::Lane
        };
        targets.push(Target {
            lane_open: lane_is_open(&lane, registered),
            in_use: in_use(&dir),
            lane: Some(lane),
            kind,
            dir,
        });
    }
    targets
}

/// Whether `dir` or anything under it was modified after `cutoff` (a symlink counts as itself, never followed);
/// the walk stops at the first such entry. An entry that cannot be read counts as recent: doubt keeps the build.
fn built_since(dir: &Path, cutoff: std::time::SystemTime) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(dir) else {
        return true;
    };
    if meta.modified().is_ok_and(|modified| modified > cutoff) {
        return true;
    }
    if !meta.is_dir() {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return true;
    };
    entries
        .flatten()
        .any(|entry| built_since(&entry.path(), cutoff))
}

/// Writes the marker into a real, direct child directory of `<worktrees>/targets` named `head-*` when it has none,
/// so `cargo clean --target-dir` accepts it. A symlink or anything else is left alone.
fn mark_head_dir(dir: &Path) -> Result<(), String> {
    let real_dir = std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir());
    let named_head = dir
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(HEAD_TARGET_PREFIX));
    let under_targets = dir
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == "targets");
    if !(real_dir && named_head && under_targets) {
        return Err(format!("{}: not a head target directory", dir.display()));
    }
    fgos_git::write_cachedir_tag(dir)
        .map_err(|error| format!("{}: {error}", dir.join("CACHEDIR.TAG").display()))
}

/// Removes the target of every closed lane no process uses, through `clean` (which runs `cargo clean --target-dir`).
/// A head's directory is closed when no process uses it and nothing in it was built within `head_idle`; the marker
/// `cargo clean` requires is written first, since a directory created by hand never got one from cargo.
pub fn reap(
    targets: Vec<Target>,
    head_idle: std::time::Duration,
    clean: &dyn Fn(&Path) -> Result<(), String>,
) -> Vec<Reaped> {
    let cutoff = std::time::SystemTime::now()
        .checked_sub(head_idle)
        .unwrap_or(std::time::UNIX_EPOCH);
    targets
        .into_iter()
        .map(|target| {
            let outcome = if target.kind == TargetKind::Land {
                Outcome::Kept("land-target")
            } else if target.kind == TargetKind::Release {
                Outcome::Kept("release-target")
            } else if target.kind == TargetKind::Seat {
                Outcome::Kept("seat-target")
            } else if target.kind != TargetKind::Head && target.lane_open {
                Outcome::Kept("lane-open")
            } else if target.in_use {
                Outcome::Kept("in-use")
            } else if target.kind == TargetKind::Head && built_since(&target.dir, cutoff) {
                Outcome::Kept("head-recent")
            } else {
                let marked = if target.kind == TargetKind::Head {
                    mark_head_dir(&target.dir)
                } else {
                    Ok(())
                };
                match marked.and_then(|()| clean(&target.dir)) {
                    Ok(()) => Outcome::Reaped,
                    Err(error) => Outcome::Failed(error),
                }
            };
            Reaped { target, outcome }
        })
        .collect()
}

/// Budgets after fitting them to the disk: `bytes[i]` answers `configured[i]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveBudgets {
    pub bytes: Vec<u64>,
    /// The configured budgets plus the floor exceeded the disk total, so every budget shrank in proportion.
    pub clamped: bool,
}

/// The effective budget of every shared target. When `configured` (every shared target's budget; 0 means no
/// budget and stays 0) plus `floor` exceed `disk_total`, the budgets shrink in proportion until their sum is the
/// disk total minus the floor. An unknown disk total (`None`) clamps nothing.
pub fn effective_budgets(
    configured: &[u64],
    floor: u64,
    disk_total: Option<u64>,
) -> EffectiveBudgets {
    let sum: u128 = configured.iter().map(|b| u128::from(*b)).sum();
    let room = disk_total.map(|total| u128::from(total.saturating_sub(floor)));
    match room {
        Some(room) if sum > room => EffectiveBudgets {
            bytes: configured
                .iter()
                .map(|b| (u128::from(*b) * room / sum) as u64)
                .collect(),
            clamped: true,
        },
        _ => EffectiveBudgets {
            bytes: configured.to_vec(),
            clamped: false,
        },
    }
}

/// Like `trim_to_budget`, and also trims a target that is under its budget when `free` disk is under `floor`: the
/// target then loses its oldest outputs until the shortfall is covered or no trimmable output is left. A target a
/// process uses is kept whole either way. A `free` of `None` (unknown) never triggers the floor.
pub fn trim_to_budget_and_floor(
    dir: &Path,
    budget: u64,
    free: Option<u64>,
    floor: u64,
    in_use: &dyn Fn(&Path) -> bool,
) -> Trim {
    let shortfall = free.map_or(0, |free| floor.saturating_sub(free));
    if shortfall == 0 || !dir.join("CACHEDIR.TAG").is_file() {
        return trim_to_budget(dir, budget, in_use);
    }
    let size = match size_of(dir) {
        Ok(bytes) => bytes,
        Err(error) => return Trim::Failed(format!("{}: {error}", dir.display())),
    };
    trim_to_budget(dir, budget.min(size.saturating_sub(shortfall)), in_use)
}

/// Trims several shared targets (`(dir, budget)` each) against one free-disk reading: what an earlier trim freed
/// counts as free for the next, so the floor shortfall is covered once across the targets and not once per target.
pub fn trim_shared_to_budget_and_floor(
    shared: &[(&Path, u64)],
    free: Option<u64>,
    floor: u64,
    in_use: &dyn Fn(&Path) -> bool,
) -> Vec<Trim> {
    let mut free = free;
    shared
        .iter()
        .map(|(dir, budget)| {
            let trim = trim_to_budget_and_floor(dir, *budget, free, floor, in_use);
            if let Some(free) = free.as_mut() {
                *free = free.saturating_add(trim.freed_bytes());
            }
            trim
        })
        .collect()
}

/// Where a budget trim left a shared target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trim {
    /// The directory is absent or already within the budget; nothing was removed.
    WithinBudget { bytes: u64 },
    /// The directory exists but has no `CACHEDIR.TAG`, so nothing in it is trimmed (it is not known to be a cargo
    /// target); the size is not measured.
    Unmarked,
    /// Over budget, but a process uses the directory: kept whole, so a build in flight never loses an output.
    InUse { bytes: u64 },
    /// Oldest build outputs were removed: `before` and `after` are the sizes, `removed` the entries gone.
    Trimmed {
        before: u64,
        after: u64,
        removed: usize,
        /// Target directories (`<dir>` itself or pool slot directories `<dir>/pool/<k>`) kept whole because
        /// `in_use` reported them in use.
        kept_slots: Vec<PathBuf>,
    },
    /// The trim stopped on an error (the text); what was removed before it stays removed.
    Failed(String),
}

impl Trim {
    /// Bytes freed by this trim (zero when nothing was removed).
    pub fn freed_bytes(&self) -> u64 {
        match self {
            Self::Trimmed { before, after, .. } => before.saturating_sub(*after),
            _ => 0,
        }
    }
}

/// The build-output directories of a cargo profile whose entries are trimmed, oldest first. An entry is one unit's
/// output (a `deps` file, an `incremental` or `build` directory, a `.fingerprint` directory); cargo rebuilds any
/// unit whose output or fingerprint is missing, so a removal costs a rebuild and never correctness.
const TRIMMED_PROFILE_DIRS: [&str; 4] = ["deps", "build", "incremental", ".fingerprint"];

/// Total bytes of the regular files under `path`; a symlink counts as itself and is never followed.
fn size_of(path: &Path) -> std::io::Result<u64> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    let mut total = 0;
    for entry in std::fs::read_dir(path)? {
        total += size_of(&entry?.path())?;
    }
    Ok(total)
}

/// Removes `path` as itself: a symlink is unlinked and its target is never touched.
fn remove_entry(path: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(path)?.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

/// Trims the shared land target to `budget` bytes, removing the oldest build outputs first, when it is over budget
/// and `in_use` says no process holds it. Only entries of the profile output directories are removed, and only from
/// a directory that carries `CACHEDIR.TAG`, the same mark `cargo clean` requires, so a path that is not a cargo
/// target is never touched. The warm pool slots under `<dir>/pool/<k>` count in the size and are trimmed in the same
/// oldest-first order, each only when `in_use(slot)` is false; `in_use` is where a caller takes a slot's lock and
/// holds it until the trim returns. This function takes no lock itself. The measure is taken from the files themselves, not from a stored figure.
pub fn trim_to_budget(dir: &Path, budget: u64, in_use: &dyn Fn(&Path) -> bool) -> Trim {
    if !dir.join("CACHEDIR.TAG").is_file() {
        return if dir.is_dir() {
            Trim::Unmarked
        } else {
            Trim::WithinBudget { bytes: 0 }
        };
    }
    let before = match size_of(dir) {
        Ok(bytes) => bytes,
        Err(error) => return Trim::Failed(format!("{}: {error}", dir.display())),
    };
    if before <= budget {
        return Trim::WithinBudget { bytes: before };
    }
    if std::fs::read_dir(dir).is_err() {
        return Trim::Failed(format!("{}: cannot be listed", dir.display()));
    }
    let mut entries: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    let mut kept_slots = Vec::new();
    // The root output and every warm pool slot (`<dir>/pool/<k>`) share the one budget, oldest first across them.
    // A slot is its own cargo target directory: it is listed only when it carries `CACHEDIR.TAG` and `in_use`
    // (where a caller may also take the slot's lock) lets go of it; otherwise it is kept whole.
    let root_busy = in_use(dir);
    if root_busy {
        kept_slots.push(dir.to_path_buf());
    } else {
        collect_profile_entries(dir, &mut entries);
    }
    let mut listed = !root_busy;
    let pool = dir.join("pool");
    if std::fs::symlink_metadata(&pool).is_ok_and(|meta| meta.is_dir()) {
        if let Ok(slots) = std::fs::read_dir(&pool) {
            let mut slots: Vec<PathBuf> = slots.flatten().map(|slot| slot.path()).collect();
            slots.sort();
            for slot in slots {
                let is_dir = std::fs::symlink_metadata(&slot).is_ok_and(|meta| meta.is_dir());
                if !is_dir || !slot.join("CACHEDIR.TAG").is_file() {
                    continue;
                }
                if in_use(&slot) {
                    kept_slots.push(slot);
                } else {
                    listed = true;
                    collect_profile_entries(&slot, &mut entries);
                }
            }
        }
    }
    if !listed {
        return Trim::InUse { bytes: before };
    }
    entries.sort();
    let mut after = before;
    let mut removed = 0;
    for (_, path) in entries {
        if after <= budget {
            break;
        }
        let bytes = size_of(&path).unwrap_or(0);
        match remove_entry(&path) {
            Ok(()) => {
                after = after.saturating_sub(bytes);
                removed += 1;
            }
            Err(error) => return Trim::Failed(format!("{}: {error}", path.display())),
        }
    }
    Trim::Trimmed {
        before,
        after,
        removed,
        kept_slots,
    }
}

/// Adds every entry of the trimmed profile output directories under `base` (`<base>/<profile>/<kind>/*`) to
/// `entries` with its modification time. A symlinked profile or output directory is never followed.
fn collect_profile_entries(base: &Path, entries: &mut Vec<(std::time::SystemTime, PathBuf)>) {
    let Ok(profiles) = std::fs::read_dir(base) else {
        return;
    };
    for profile in profiles.flatten() {
        let profile = profile.path();
        if !std::fs::symlink_metadata(&profile).is_ok_and(|meta| meta.is_dir()) {
            continue;
        }
        for kind in TRIMMED_PROFILE_DIRS {
            if !std::fs::symlink_metadata(profile.join(kind)).is_ok_and(|meta| meta.is_dir()) {
                continue;
            }
            let Ok(children) = std::fs::read_dir(profile.join(kind)) else {
                continue;
            };
            for child in children.flatten() {
                if let Ok(modified) = child.metadata().and_then(|meta| meta.modified()) {
                    entries.push((modified, child.path()));
                }
            }
        }
    }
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

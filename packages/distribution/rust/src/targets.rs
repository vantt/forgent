//! Cargo target directories this project's lanes created outside any worktree: which lane each belongs to, whether
//! a process uses it, and the one way a closed lane's target is removed (`cargo clean --target-dir`, never a hand
//! delete). The shared land target (the `land` build directory) is listed and never reaped whole; it is trimmed to
//! a size budget instead (`trim_to_budget`), oldest build outputs first, only while no process uses it. Its
//! `pool/<k>` children, left by the retired land gate pool, are listed as leftovers and reaped.
//!
//! Where targets live is declared in Convention's `buildDirectories`; this module asks it and names no path of its
//! own.
//! A lane is open while a registered worktree carries its name (one name containing the other counts: keeping a
//! target by mistake costs disk, reaping an open lane's target by mistake costs a rebuild, so doubt keeps it).
use fgos_convention::{build_directory, packaged_rules, CARGO_TARGET_DIR_ENV};
use fgos_process::facts::Volume;
#[cfg(unix)]
use fgos_process::facts::{scan, ProcView, Scan, ScanFilter};
use std::path::{Path, PathBuf};

/// What a listed directory is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    /// The one target every land shares; kept.
    Land,
    /// The one target every release check shares; kept, trimmed to its own budget.
    Release,
    /// The directory of a gate seat other than the first one's release target; kept, trimmed to the release budget.
    GateSeat,
    /// A persistent directory of the branch-point run; kept, trimmed to its own budget.
    BranchPoint,
    /// The one target every seat shared before each worktree had its own directory: nothing builds into it any more,
    /// so it is reaped once unused and idle.
    Seat,
    /// A head's own target (`<worktrees>/targets/head-<key>`), keyed by the head's role so a rotated head finds its
    /// warm build; trimmed to its own budget, and reaped once no process uses it and nothing was built within the
    /// idle age.
    Head,
    /// Build output inside a linked worktree (`worktree_builds`): reaped once no process uses it and nothing in it was
    /// built within the idle age, whether or not its lane is open.
    Build,
    /// A lane's own target, or a `pool/<k>` leftover of the land target.
    Lane,
    /// A worktree's own build directory below `<worktrees>/targets/` (`<name>`, and `gate-<name>` for its pre-land
    /// verify): reaped once no process uses it and its worktree is gone, or nothing was built in it within the idle
    /// age; trimmed to its own budget.
    Worktree,
}

/// One cargo target directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub dir: PathBuf,
    pub kind: TargetKind,
    /// The lane the directory is named for (none for the shared targets and the land target's `pool/<k>` leftovers).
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
    /// Kept, with the reason: `land-target`, `release-target`, `gate-seat-target`, `branch-point-cache`, `checkout`,
    /// `head-recent`, `build-recent`, `lane-open` or `in-use`.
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

/// The directories present below `worktrees` that match the declared build directory of `kind`, each with the text
/// in place of its placeholder.
fn declared_entries(worktrees: &Path, kind: &str) -> Vec<(PathBuf, String)> {
    let Some((parent, prefix, suffix)) = build_directory(kind).entry_pattern() else {
        return Vec::new();
    };
    lanes_in(&worktrees.join(parent), suffix)
        .into_iter()
        .filter_map(|(dir, name)| Some((dir, name.strip_prefix(prefix)?.to_owned())))
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

/// Whether `name` is the directory name of a head's own target.
fn is_head_name(name: &str) -> bool {
    build_directory("head")
        .entry_pattern()
        .is_some_and(|(_, prefix, suffix)| name.starts_with(prefix) && name.ends_with(suffix))
}

/// The head targets present beside the worktrees: the directories the head budget covers.
pub fn head_dirs(worktrees: &Path) -> Vec<PathBuf> {
    declared_entries(worktrees, "head")
        .into_iter()
        .map(|(dir, _)| dir)
        .collect()
}

/// The worktrees' own build directories present beside them: the directories the per-worktree budget covers.
pub fn lane_dirs(worktrees: &Path) -> Vec<PathBuf> {
    declared_entries(worktrees, "lane")
        .into_iter()
        .filter(|(_, name)| !is_head_name(name))
        .map(|(dir, _)| dir)
        .collect()
}

/// Every build directory outside the shared targets that a cargo build refills: the lane and head targets beside the
/// worktrees and the build output inside each of `registered`. The floor trim takes these first.
pub fn rebuildable_dirs(worktrees: &Path, registered: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = ["lane", "lane-suffixed"]
        .iter()
        .flat_map(|kind| declared_entries(worktrees, kind))
        .map(|(dir, _)| dir)
        .chain(
            registered
                .iter()
                .filter(|worktree| !is_check_checkout(worktree))
                .flat_map(|worktree| worktree_builds(worktree)),
        )
        .collect();
    dirs.sort();
    dirs.dedup();
    dirs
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
    // `<land target>/pool/<k>`: the warm targets of the retired land gate pool. Nothing builds into them any more,
    // so they are leftovers no lane owns, reaped like a closed lane's target once no process uses them.
    for (dir, _) in lanes_in(&land_target.join("pool"), "") {
        let in_use = in_use(&dir);
        targets.push(Target {
            dir,
            kind: TargetKind::Lane,
            lane: None,
            lane_open: false,
            in_use,
        });
    }
    let found = declared_entries(worktrees, "lane")
        .into_iter()
        .map(|(dir, lane)| (dir, lane, true))
        .chain(
            declared_entries(worktrees, "lane-suffixed")
                .into_iter()
                .map(|(dir, lane)| (dir, lane, false)),
        );
    for (dir, lane, under_targets) in found {
        let kind = match under_targets {
            true if is_head_name(&lane) => TargetKind::Head,
            true => TargetKind::Worktree,
            false => TargetKind::Lane,
        };
        // A `gate-<name>` directory belongs to the worktree `<name>`.
        let owner = match kind {
            TargetKind::Worktree => lane.strip_prefix("gate-").unwrap_or(&lane),
            _ => &lane,
        };
        targets.push(Target {
            lane_open: lane_is_open(owner, registered),
            in_use: in_use(&dir),
            lane: Some(lane),
            kind,
            dir,
        });
    }
    for worktree in registered.iter().filter(|w| !is_check_checkout(w)) {
        for dir in worktree_builds(worktree) {
            targets.push(Target {
                in_use: in_use(&dir),
                dir,
                kind: TargetKind::Build,
                lane: None,
                lane_open: false,
            });
        }
    }
    targets
}

/// The directories present below the main checkout `checkout` that match the declared build directory of `kind`
/// (`gate-seat`, `branch-point`).
pub fn kept_dirs(checkout: &Path, kind: &str) -> Vec<PathBuf> {
    declared_entries(checkout, kind)
        .into_iter()
        .map(|(dir, _)| dir)
        .collect()
}

/// The gate-seat and branch-point directories below the main checkout: listed with the shared targets, never reaped
/// whole, and trimmed to their budgets while no process uses them.
pub fn kept_caches(checkout: &Path, in_use: &dyn Fn(&Path) -> bool) -> Vec<Target> {
    [
        (TargetKind::GateSeat, "gate-seat"),
        (TargetKind::BranchPoint, "branch-point"),
    ]
    .into_iter()
    .flat_map(|(kind, declared)| {
        kept_dirs(checkout, declared)
            .into_iter()
            .map(move |dir| (kind, dir))
    })
    .map(|(kind, dir)| Target {
        in_use: in_use(&dir),
        dir,
        kind,
        lane: None,
        lane_open: false,
    })
    .collect()
}

/// A release check's own checkout, which its runner and reaper remove whole.
fn is_check_checkout(worktree: &Path) -> bool {
    worktree
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("release-check-"))
}

/// How deep below a worktree a cargo `target` directory is looked for (`apps/<name>/rust/target`).
const BUILD_SEARCH_DEPTH: usize = 4;

/// The build output inside one worktree: every directory named `target` that cargo marked with `CACHEDIR.TAG`, and
/// fgOS's own declared build stages (the build directories under the `worktree` root). Only real directories are walked and named, so nothing is ever
/// reached through a link; hidden directories and `node_modules` are not searched.
pub fn worktree_builds(worktree: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
        for (child, name) in lanes_in(dir, "") {
            if name == "target" && child.join("CACHEDIR.TAG").is_file() {
                found.push(child);
            } else if depth > 1 && !name.starts_with('.') && name != "node_modules" {
                walk(&child, depth - 1, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(worktree, BUILD_SEARCH_DEPTH, &mut found);
    for stage in &packaged_rules().build_directories {
        if stage.root != "worktree" {
            continue;
        }
        // Real directories only, all the way down: nothing is reached through a link.
        let mut dir = worktree.to_path_buf();
        let real = stage.path.split('/').all(|part| {
            dir.push(part);
            std::fs::symlink_metadata(&dir).is_ok_and(|meta| meta.is_dir())
        });
        if real {
            found.push(dir);
        }
    }
    found
}

/// Frees the build output a role that is over left behind: its head directory `head` (when it exists), the build
/// output inside `worktrees` and each one's own directories below `worktrees_dir`. No idle age applies; a directory a
/// process uses is kept for the periodic reap.
pub fn free_builds(
    head: Option<&Path>,
    worktrees_dir: Option<&Path>,
    worktrees: &[PathBuf],
    in_use: &dyn Fn(&Path) -> bool,
    clean: &dyn Fn(&Path) -> Result<(), String>,
) -> Vec<Reaped> {
    let head = head
        .filter(|dir| std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()))
        .map(|dir| (dir.to_path_buf(), TargetKind::Head));
    let builds = worktrees
        .iter()
        .flat_map(|worktree| worktree_builds(worktree))
        .map(|dir| (dir, TargetKind::Build));
    let real = |path: &Path| std::fs::canonicalize(path).ok();
    let own = worktrees_dir
        .and_then(real)
        .into_iter()
        .flat_map(|root| {
            worktrees
                .iter()
                .filter_map(|worktree| {
                    fgos_convention::worktree_build_directories(&root, &real(worktree)?)
                })
                .flat_map(|directories| [directories.workers, directories.gate])
                .collect::<Vec<_>>()
        })
        .filter(|dir| std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()))
        .map(|dir| (dir, TargetKind::Worktree));
    let targets = head
        .into_iter()
        .chain(builds)
        .chain(own)
        .map(|(dir, kind)| Target {
            in_use: in_use(&dir),
            dir,
            kind,
            lane: None,
            lane_open: false,
        })
        .collect();
    reap(targets, std::time::Duration::ZERO, clean)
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

/// Writes the marker into a real directory that matches the declared `head` build directory when it has none, and
/// completes an incomplete one (a plain file holding only the start of the signature, or nothing), so
/// `cargo clean --target-dir` accepts the directory. A symlink or other content is left alone.
fn mark_head_dir(dir: &Path) -> Result<(), String> {
    let real_dir = std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir());
    let named_head = dir
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_head_name);
    let under_targets = dir
        .parent()
        .is_some_and(|parent| parent.ends_with(build_directory("head").fixed_path()));
    if !(real_dir && named_head && under_targets) {
        return Err(format!("{}: not a head target directory", dir.display()));
    }
    mark_real_dir(dir)
}

fn is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Writes the marker into `dir` when it is a real directory (never through a symlink, never creating it) that has
/// none, and completes an incomplete one: a plain file holding only the start of the signature, or nothing. Other
/// content is left alone.
fn mark_real_dir(dir: &Path) -> Result<(), String> {
    if !std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()) {
        return Err(format!("{}: not a real directory", dir.display()));
    }
    fgos_git::write_cachedir_tag(dir)
        .map_err(|error| format!("{}: {error}", dir.join("CACHEDIR.TAG").display()))
}

/// Whether `dir` holds nothing but the cargo marker: a directory made and never built into.
fn holds_only_the_mark(dir: &Path) -> bool {
    let Ok(mut entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let mark = |entry: std::io::Result<std::fs::DirEntry>| {
        entry.is_ok_and(|entry| {
            entry.file_name() == "CACHEDIR.TAG"
                && entry.file_type().is_ok_and(|kind| kind.is_file())
        })
    };
    !is_symlink(dir) && entries.next().is_some_and(mark) && entries.next().is_none()
}

/// Removes a build directory itself, for a project where `cargo clean` cannot run: only a real directory that carries
/// cargo's mark. The caller passes a directory at a declared place that no process uses.
pub fn remove_marked(dir: &Path) -> Result<(), String> {
    let at = |error: String| format!("{}: {error}", dir.display());
    let marked = std::fs::read(dir.join("CACHEDIR.TAG"))
        .is_ok_and(|tag| tag.starts_with(fgos_git::CACHEDIR_TAG_SIGNATURE.as_bytes()));
    if !std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()) || !marked {
        return Err(at("not a marked build directory".to_owned()));
    }
    std::fs::remove_dir_all(dir).map_err(|error| at(error.to_string()))
}

/// Removes the target of every closed lane no process uses, through `clean` (which runs `cargo clean --target-dir`);
/// a directory that holds only the cargo marker goes without it, and one that holds `.git` is a checkout and stays.
/// A head's directory, build output inside a worktree, the old shared seat directory and the directory of a worktree
/// that still exists are closed when no process uses them and nothing in them was built within `head_idle`; the marker
/// `cargo clean` requires is written first into those fgOS made, since a directory created by hand never got one from
/// cargo.
pub fn reap(
    targets: Vec<Target>,
    head_idle: std::time::Duration,
    clean: &dyn Fn(&Path) -> Result<(), String>,
) -> Vec<Reaped> {
    // With no idle age nothing counts as recent, however coarse the file times are.
    let cutoff = if head_idle.is_zero() {
        None
    } else {
        Some(
            std::time::SystemTime::now()
                .checked_sub(head_idle)
                .unwrap_or(std::time::UNIX_EPOCH),
        )
    };
    let recent = |dir: &Path| cutoff.is_some_and(|cutoff| built_since(dir, cutoff));
    targets
        .into_iter()
        .map(|target| {
            let outcome = if target.kind == TargetKind::Land {
                Outcome::Kept("land-target")
            } else if target.kind == TargetKind::Release {
                Outcome::Kept("release-target")
            } else if target.kind == TargetKind::GateSeat {
                Outcome::Kept("gate-seat-target")
            } else if target.kind == TargetKind::BranchPoint {
                Outcome::Kept("branch-point-cache")
            } else if std::fs::symlink_metadata(target.dir.join(".git")).is_ok() {
                Outcome::Kept("checkout")
            } else if target.kind == TargetKind::Lane && target.lane_open {
                Outcome::Kept("lane-open")
            } else if target.in_use {
                Outcome::Kept("in-use")
            } else if target.kind == TargetKind::Head && recent(&target.dir) {
                Outcome::Kept("head-recent")
            } else if (matches!(target.kind, TargetKind::Build | TargetKind::Seat)
                || target.lane_open && target.kind == TargetKind::Worktree)
                && recent(&target.dir)
            {
                Outcome::Kept("build-recent")
            } else {
                let marked = match target.kind {
                    TargetKind::Head => mark_head_dir(&target.dir),
                    // A stage has no marker of its own, and `cargo clean` refuses a directory without one.
                    TargetKind::Build | TargetKind::Seat => mark_real_dir(&target.dir),
                    _ => Ok(()),
                };
                let remove = || match holds_only_the_mark(&target.dir) {
                    true => remove_marked(&target.dir),
                    false => clean(&target.dir),
                };
                match marked.and_then(|()| remove()) {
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
    if shortfall == 0 || is_symlink(dir) || !dir.join("CACHEDIR.TAG").is_file() {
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
///
/// Each real directory is given `CACHEDIR.TAG` before its trim, because a cache fgOS created before cargo did has
/// none. Callers therefore pass only fgOS's own cargo caches: this function marks them as such.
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
            // A marker that cannot be written leaves the trim to answer `Unmarked`.
            let _ = mark_real_dir(dir);
            let trim = trim_to_budget_and_floor(dir, *budget, free, floor, in_use);
            if let (Trim::Trimmed { before, after, .. }, Some(free)) = (&trim, free.as_mut()) {
                *free = free.saturating_add(before.saturating_sub(*after));
            }
            trim
        })
        .collect()
}

/// A kept cache the disk trim covers, with its configured budget in bytes (`None`: no budget).
#[derive(Debug, Clone)]
pub struct KeptCache {
    pub dir: PathBuf,
    pub budget: Option<u64>,
}

/// What [`trim_by_filesystem`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesystemTrim {
    /// One answer per kept cache, in the order given.
    pub kept: Vec<Trim>,
    /// The other rebuildable directories the floor trim took something from, or failed on.
    pub others: Vec<(PathBuf, Trim)>,
    /// Some filesystem's configured budgets plus the floor exceeded its size, so those budgets shrank.
    pub clamped: bool,
}

/// The newest modification below `dir`, never through a link; an entry that cannot be read counts as just built.
fn last_built(dir: &Path) -> std::time::SystemTime {
    let now = std::time::SystemTime::now;
    let Ok(meta) = std::fs::symlink_metadata(dir) else {
        return now();
    };
    let own = meta.modified().unwrap_or_else(|_| now());
    if !meta.is_dir() {
        return own;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return now();
    };
    entries
        .flatten()
        .map(|entry| last_built(&entry.path()))
        .fold(own, std::cmp::Ord::max)
}

/// Two trims of one directory as one answer.
fn combined(first: Trim, second: Trim) -> Trim {
    match (first, second) {
        (first, Trim::WithinBudget { .. }) => first,
        (
            Trim::Trimmed {
                before, removed, ..
            },
            Trim::Trimmed {
                after,
                removed: more,
                ..
            },
        ) => Trim::Trimmed {
            before,
            after,
            removed: removed + more,
        },
        (_, second) => second,
    }
}

/// Trims the kept caches and, where a floor asks for it, the other rebuildable directories, each against the
/// filesystem that holds it as `probe` reads it. First every kept cache is brought within its budget (the budgets of
/// one filesystem fitted to its size minus `floor`). A filesystem still under `floor` then loses build outputs, only
/// from directories on it: first from the `idle` ones and the kept caches among them, the longest unbuilt first,
/// then from the remaining kept caches in the order given. A directory a process uses is kept whole, and a directory
/// without `CACHEDIR.TAG` is left alone. Only the kept caches are ever given that mark. `idle` is listed only when a
/// floor is set.
pub fn trim_by_filesystem(
    kept: &[KeptCache],
    idle: &dyn Fn() -> Vec<PathBuf>,
    floor: u64,
    probe: &dyn Fn(&Path) -> Option<Volume>,
    in_use: &dyn Fn(&Path) -> bool,
) -> FilesystemTrim {
    // Read before anything here writes: marking a kept cache for its budget trim stamps the directory as just built.
    // A trim only frees, so no filesystem becomes short later than this.
    let listed = if floor > 0 { idle() } else { Vec::new() };
    let mut oldest: Vec<(std::time::SystemTime, PathBuf)> = listed
        .into_iter()
        .filter(|dir| {
            probe(dir).is_some_and(|volume| volume.space.free_bytes < floor)
                && dir.join("CACHEDIR.TAG").is_file()
        })
        .map(|dir| (last_built(&dir), dir))
        .collect();
    oldest.sort();

    let volumes: Vec<Option<Volume>> = kept.iter().map(|cache| probe(&cache.dir)).collect();
    let mut free: std::collections::BTreeMap<u64, u64> = volumes
        .iter()
        .flatten()
        .map(|volume| (volume.id, volume.space.free_bytes))
        .collect();
    let freed = |free: &mut std::collections::BTreeMap<u64, u64>, id: Option<u64>, trim: &Trim| {
        if let (Trim::Trimmed { before, after, .. }, Some(left)) =
            (trim, id.and_then(|id| free.get_mut(&id)))
        {
            *left = left.saturating_add(before.saturating_sub(*after));
        }
    };

    let mut answers: Vec<Trim> = vec![Trim::WithinBudget { bytes: 0 }; kept.len()];
    let mut clamped = false;
    let mut ids: Vec<Option<u64>> = volumes.iter().map(|v| v.map(|v| v.id)).collect();
    ids.sort();
    ids.dedup();
    for id in ids {
        let on: Vec<usize> = (0..kept.len())
            .filter(|i| volumes[*i].map(|v| v.id) == id)
            .collect();
        let total = on
            .iter()
            .find_map(|i| volumes[*i])
            .map(|volume| volume.space.total_bytes);
        let configured: Vec<u64> = on.iter().map(|i| kept[*i].budget.unwrap_or(0)).collect();
        let budgets = effective_budgets(&configured, floor, total);
        clamped |= budgets.clamped;
        let shared: Vec<(&Path, u64)> = on
            .iter()
            .zip(&budgets.bytes)
            .map(|(i, bytes)| {
                let budget = kept[*i].budget.map_or(u64::MAX, |_| *bytes);
                (kept[*i].dir.as_path(), budget)
            })
            .collect();
        for (i, trim) in on
            .iter()
            .zip(trim_shared_to_budget_and_floor(&shared, None, 0, in_use))
        {
            freed(&mut free, id, &trim);
            answers[*i] = trim;
        }
    }

    // What a filesystem still under the floor can give up: the idle directories on it, longest unbuilt first, then
    // the kept caches.
    let short = |free: &std::collections::BTreeMap<u64, u64>, dir: &Path| {
        probe(dir)
            .is_some_and(|volume| *free.get(&volume.id).unwrap_or(&volume.space.free_bytes) < floor)
    };
    let mut order: Vec<PathBuf> = oldest
        .into_iter()
        .map(|(_, dir)| dir)
        .filter(|dir| short(&free, dir))
        .collect();
    for cache in kept {
        if !order.contains(&cache.dir) {
            order.push(cache.dir.clone());
        }
    }
    let mut others = Vec::new();
    for dir in order {
        let Some(volume) = probe(&dir) else {
            continue;
        };
        let left = *free.entry(volume.id).or_insert(volume.space.free_bytes);
        if left >= floor {
            continue;
        }
        let trim = trim_to_budget_and_floor(&dir, u64::MAX, Some(left), floor, in_use);
        freed(&mut free, Some(volume.id), &trim);
        match kept.iter().position(|cache| cache.dir == dir) {
            Some(i) => answers[i] = combined(answers[i].clone(), trim),
            None if !matches!(trim, Trim::WithinBudget { .. }) => others.push((dir, trim)),
            None => {}
        }
    }
    FilesystemTrim {
        kept: answers,
        others,
        clamped,
    }
}

/// Where a budget trim left a shared target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trim {
    /// The directory is absent or already within the budget; nothing was removed.
    WithinBudget { bytes: u64 },
    /// The directory exists but has no `CACHEDIR.TAG` (it is not known to be a cargo target) or is itself a
    /// symlink, so nothing in it is trimmed. `bytes` is its size; for a symlink, that of the directory it points to.
    Unmarked { bytes: u64 },
    /// Over budget, but a process uses the directory: kept whole, so a build in flight never loses an output.
    InUse { bytes: u64 },
    /// Oldest build outputs were removed: `before` and `after` are the sizes, `removed` the entries gone.
    Trimmed {
        before: u64,
        after: u64,
        removed: usize,
    },
    /// The trim stopped on an error (the text); what was removed before it stays removed.
    Failed(String),
}

/// The build-output directories of a cargo profile whose entries are trimmed, oldest first. An entry is one unit's
/// output (a `deps` file, an `incremental` or `build` directory, a `.fingerprint` directory); cargo rebuilds any
/// unit whose output or fingerprint is missing, so a removal costs a rebuild and never correctness.
const TRIMMED_PROFILE_DIRS: [&str; 4] = ["deps", "build", "incremental", ".fingerprint"];

/// Total bytes of the regular files under `path`; a symlink counts as itself and is never followed. `path` itself
/// must be readable; an entry below it that a running build removes during the walk counts as nothing.
fn size_of(path: &Path) -> std::io::Result<u64> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    let mut total = 0;
    for entry in std::fs::read_dir(path)? {
        total += size_of_listed(&entry?.path())?;
    }
    Ok(total)
}

/// The size of an entry found in a directory listing: one that is gone by the time it is read is 0 bytes.
fn size_of_listed(path: &Path) -> std::io::Result<u64> {
    match size_of(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        measured => measured,
    }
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
/// target is never touched. The caller serialises against builds (the land target branch's merge slot); this
/// function takes no lock. The measure is taken from the files themselves, not from a stored figure. A `dir` that
/// is itself a symlink is never trimmed.
pub fn trim_to_budget(dir: &Path, budget: u64, in_use: &dyn Fn(&Path) -> bool) -> Trim {
    let linked = is_symlink(dir);
    if linked || !dir.join("CACHEDIR.TAG").is_file() {
        if !dir.is_dir() {
            return Trim::WithinBudget { bytes: 0 };
        }
        // `size_of` on a link answers the link's own few bytes, so a linked cache is measured where it points.
        let measured = if linked {
            std::fs::canonicalize(dir).and_then(|real| size_of(&real))
        } else {
            size_of(dir)
        };
        return match measured {
            Ok(bytes) => Trim::Unmarked { bytes },
            Err(error) => Trim::Failed(format!("{}: {error}", dir.display())),
        };
    }
    let before = match size_of(dir) {
        Ok(bytes) => bytes,
        Err(error) => return Trim::Failed(format!("{}: {error}", dir.display())),
    };
    if before <= budget {
        return Trim::WithinBudget { bytes: before };
    }
    if in_use(dir) {
        return Trim::InUse { bytes: before };
    }
    let mut entries: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    let Ok(profiles) = std::fs::read_dir(dir) else {
        return Trim::Failed(format!("{}: cannot be listed", dir.display()));
    };
    for profile in profiles.flatten() {
        let profile = profile.path();
        if !std::fs::symlink_metadata(&profile).is_ok_and(|meta| meta.is_dir()) {
            continue;
        }
        for kind in TRIMMED_PROFILE_DIRS {
            // A symlinked output directory is never followed: only a real directory is listed.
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
    }
}

/// Whether a process uses `dir`: it holds a descriptor on the directory itself or on a cargo build lock under it,
/// it is a `cargo` whose target directory this is, or it runs an executable inside it. The lock is not enough on
/// its own: cargo holds it while it builds and not while it runs the test binaries, between which it still needs
/// them. A process that only has `CARGO_TARGET_DIR` set, such as an idle shell, does not count. A process list
/// this platform cannot read counts as in use.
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
    let held = probes.iter().any(|path| {
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        fgos_process::facts::file_users(meta.dev(), meta.ino())
            .is_none_or(|users| !users.is_empty())
    });
    if held {
        return true;
    }
    // A directory that does not exist is used by nothing; one that cannot be resolved for another reason may be.
    let real = match std::fs::canonicalize(dir) {
        Ok(real) => real,
        Err(error) => return error.kind() != std::io::ErrorKind::NotFound,
    };
    match scan(&ScanFilter {
        env_keys: vec![CARGO_TARGET_DIR_ENV.to_owned()],
        include_self: false,
    }) {
        Scan::Views(views) => views.iter().any(|view| process_uses(view, &real)),
        Scan::Unsupported => true,
    }
}

/// Whether the process seen as `view` uses the cache whose canonical path is `real`. An executable or environment
/// that cannot be read says nothing about the process, as in `file_users`; a `cargo` whose target directory cannot
/// be settled uses it.
#[cfg(unix)]
fn process_uses(view: &ProcView, real: &Path) -> bool {
    let Some(exe) = &view.exe else {
        return false;
    };
    if exe.starts_with(real) {
        return true;
    }
    // Linux appends " (deleted)" to the name of an executable replaced while it runs.
    if exe
        .file_name()
        .is_none_or(|name| name != "cargo" && name != "cargo (deleted)")
        || view.unreadable.iter().any(|u| u.starts_with("environ:"))
    {
        return false;
    }
    let named = match view.env_subset.get(CARGO_TARGET_DIR_ENV) {
        Some(value) if Path::new(value).is_absolute() => PathBuf::from(value),
        // Relative to the working directory of that cargo, never to this process's.
        Some(value) => match &view.cwd {
            Some(cwd) => cwd.join(value),
            None => return true,
        },
        None => match &view.cwd {
            Some(cwd) => match configured_target_dir(cwd) {
                Ok(Some(named)) => named,
                Ok(None) => return false,
                Err(_) => return true,
            },
            None => return true,
        },
    };
    match std::fs::canonicalize(named) {
        Ok(named) => named == real,
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    }
}

/// The absolute `target-dir` of the nearest `.cargo/config.toml`, from `cwd` upwards, that names one. The line is
/// read in the form fgOS writes it in a unit worktree, `target-dir = <JSON string>`. A `target-dir` value that does
/// not parse as a JSON string is an error, because the directory it names is unknown; a relative one answers
/// `None`. In both cases the files above are not read: the nearest file that sets the value hides them.
#[cfg(unix)]
fn configured_target_dir(cwd: &Path) -> std::io::Result<Option<PathBuf>> {
    for base in cwd.ancestors() {
        let text = match std::fs::read_to_string(base.join(".cargo/config.toml")) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let value = text.lines().find_map(|line| {
            let rest = line.trim().strip_prefix("target-dir")?;
            Some(rest.trim_start().strip_prefix('=')?.trim())
        });
        if let Some(value) = value {
            let path = PathBuf::from(serde_json::from_str::<String>(value)?);
            return Ok(Some(path).filter(|path| path.is_absolute()));
        }
    }
    Ok(None)
}

/// Whether a `cargo` or `rustc` is running with its working directory inside `worktree`: a build that read that
/// worktree's cargo config. One whose working directory cannot be read counts, and so does a process list this
/// platform cannot read.
#[cfg(unix)]
pub fn build_runs_in(worktree: &Path) -> bool {
    let Ok(real) = std::fs::canonicalize(worktree) else {
        return true;
    };
    match scan(&ScanFilter {
        env_keys: Vec::new(),
        include_self: false,
    }) {
        Scan::Views(views) => views.iter().any(|view| builds_in(view, &real)),
        Scan::Unsupported => true,
    }
}

#[cfg(unix)]
fn builds_in(view: &ProcView, real: &Path) -> bool {
    let builder = view
        .exe
        .as_deref()
        .and_then(Path::file_name)
        .is_some_and(|name| {
            let name = name.to_string_lossy();
            matches!(name.trim_end_matches(" (deleted)"), "cargo" | "rustc")
        });
    builder && view.cwd.as_ref().is_none_or(|cwd| cwd.starts_with(real))
}

#[cfg(not(unix))]
pub fn build_runs_in(_worktree: &Path) -> bool {
    true
}

/// Without a process list nothing can be judged idle.
#[cfg(not(unix))]
pub fn in_use_by_process(_dir: &Path) -> bool {
    true
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A `cargo` whose working directory is needed to name its cache and cannot be read keeps the cache. No
    /// process-level test can prove it: a live process cannot hide its working directory alone.
    #[test]
    fn a_cargo_whose_needed_working_directory_is_unreadable_uses_the_cache() {
        let mut view = view_of("/usr/bin/cargo", None);
        let cache = Path::new("/nowhere/cargo-target");
        assert!(process_uses(&view, cache), "no variable: config unknown");
        view.env_subset
            .insert(CARGO_TARGET_DIR_ENV.to_owned(), "cargo-target".to_owned());
        assert!(
            process_uses(&view, cache),
            "relative variable: base unknown"
        );
    }

    /// A process running `exe` with no variables set; without `cwd`, its working directory is unreadable.
    fn view_of(exe: &str, cwd: Option<PathBuf>) -> ProcView {
        let unreadable = match cwd {
            Some(_) => Vec::new(),
            None => vec!["cwd: permission denied".to_owned()],
        };
        ProcView {
            effective_uid: None,
            pid: fgos_process::ProcId(1),
            tuple: None,
            exe: Some(PathBuf::from(exe)),
            cmdline: None,
            cwd,
            env_subset: Default::default(),
            unreadable,
        }
    }

    /// A build in a worktree is a `cargo` or `rustc` working inside it; one elsewhere, or another program, is not.
    #[test]
    fn a_build_runs_in_a_worktree_only_when_a_cargo_or_rustc_works_inside_it() {
        let tree = Path::new("/nowhere/tree");
        let inside = Some(tree.join("crate"));
        assert!(builds_in(&view_of("/usr/bin/cargo", inside.clone()), tree));
        assert!(builds_in(&view_of("/usr/bin/rustc (deleted)", None), tree));
        assert!(!builds_in(&view_of("/usr/bin/bash", inside), tree));
        let elsewhere = Some(PathBuf::from("/nowhere/tree-two"));
        assert!(!builds_in(&view_of("/usr/bin/cargo", elsewhere), tree));
    }

    /// A `cargo` whose binary was replaced while it runs is still a `cargo`.
    #[test]
    fn a_cargo_whose_executable_was_replaced_still_counts_as_cargo() {
        let view = view_of("/usr/bin/cargo (deleted)", None);
        assert!(process_uses(&view, Path::new("/nowhere/cargo-target")));
    }

    /// A configured `target-dir` that cannot be read as a JSON string leaves the cargo's cache unknown, so it keeps
    /// the cache; a relative one that can be read does not.
    #[test]
    fn a_cargo_whose_configured_target_dir_cannot_be_read_uses_the_cache() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-target-dir-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".cargo")).unwrap();
        let view = view_of("/usr/bin/cargo", Some(root.clone()));
        let cache = Path::new("/nowhere/cargo-target");
        let judged = |value: &str| {
            let config = format!("[build]\ntarget-dir = {value}\n");
            std::fs::write(root.join(".cargo/config.toml"), config).unwrap();
            (
                configured_target_dir(&root).map_err(|error| error.kind()),
                process_uses(&view, cache),
            )
        };
        let single_quoted = judged("'/nowhere/cargo-target'");
        let commented = judged("\"/nowhere/cargo-target\" # seat");
        let relative = judged("\"cargo-target\"");
        std::fs::remove_dir_all(&root).unwrap();
        for (configured, used) in [single_quoted, commented] {
            assert!(configured.is_err(), "{configured:?}");
            assert!(used);
        }
        assert_eq!(relative, (Ok(None), false));
    }

    /// An entry a build removes between the listing and the read counts as nothing; the measured root does not.
    #[test]
    fn an_entry_gone_during_the_measure_counts_as_nothing() {
        let gone = Path::new("/nowhere/cargo-target/debug/deps/gone");
        assert_eq!(size_of_listed(gone).map_err(|error| error.kind()), Ok(0));
        assert!(size_of(gone).is_err(), "the root must be readable");
    }
}

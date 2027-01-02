//! Where the branch-point run of a verify checks out and builds. The run never takes the branch's build directories:
//! every variable that can name one is pointed elsewhere. While one verify holds the project's lock, its checkout is
//! at a fixed path and the variables of `verify.branchPoint.cacheEnv` name persistent directories below the main
//! checkout: the checkout is newer than every artifact there, so a toolchain rebuilds the project's own sources and
//! keeps its dependencies. Off, busy or unusable, the run is cold: a checkout of its own with its directories inside.

use crate::test::changes::is_ancestor;
use fgos_convention::{branch_point_cache_directory, build_directory};
use fgos_git::Inspect;
use fgos_holder_lock::{acquire, Acquire, Handle, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
use std::fs::File;
use std::path::{Path, PathBuf};

/// The variables the branch-point run overrides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildEnv {
    /// Named at a persistent directory when the run is warm, else at a cold one.
    pub warm: Vec<String>,
    /// Always named at a cold directory.
    pub cold: Vec<String>,
}

impl BuildEnv {
    /// `declared` is `verify.branchPoint.cacheEnv` (`None`: what the toolchains build into), `toolchain` those
    /// variables, and `gate` the ones a gate step points at the branch's build directories.
    pub fn new(
        declared: Option<Vec<String>>,
        toolchain: &[&str],
        gate: Vec<String>,
    ) -> Result<Self, String> {
        let toolchain: Vec<String> = toolchain.iter().map(|name| (*name).to_owned()).collect();
        let warm = declared.unwrap_or_else(|| toolchain.clone());
        let mut cold: Vec<String> = Vec::new();
        for name in toolchain.into_iter().chain(gate) {
            if !warm.contains(&name) && !cold.contains(&name) {
                cold.push(name);
            }
        }
        match warm
            .iter()
            .chain(&cold)
            .find(|name| branch_point_cache_directory(name).is_none())
        {
            Some(name) => Err(format!("`{name}` is not an environment variable name")),
            None => Ok(BuildEnv { warm, cold }),
        }
    }
}

/// Makes a clean checkout of a commit at a path, or removes the one made there.
pub(crate) type Checkout<'a> = dyn Fn(&Path, &str) -> Result<(), String> + 'a;

/// One branch-point checkout and the variables its checks run with.
pub(crate) struct Place {
    pub path: PathBuf,
    pub vars: Vec<(String, String)>,
    pub warm: bool,
    /// Why a run that could be warm is not.
    pub note: Option<String>,
    /// The cold directories inside the checkout, removed before it.
    scratch: Vec<PathBuf>,
    _held: Option<Held>,
}

/// The project's lock and an open handle on each persistent directory, which the cleanup reads as in use.
struct Held {
    _lock: Handle,
    _directories: Vec<File>,
    vars: Vec<(String, String)>,
}

/// Takes the project's lock and readies the persistent directories of `names`.
fn hold(main: &Path, names: &[String]) -> Result<Held, String> {
    let root = main.join(build_directory("branch-point").fixed_path());
    let failed = |path: &Path, e: std::io::Error| format!("{} is not usable: {e}", path.display());
    std::fs::create_dir_all(&root).map_err(|e| failed(&root, e))?;
    let resource = Resource::new("branch-point", root.join(".lock"));
    let lock = match acquire(&resource, Mode::Ex, Wait::Try, DEFAULT_KILL_WAIT_MS) {
        Acquire::Acquired(handle) => handle,
        _ => return Err("the branch-point lock is not free".to_owned()),
    };
    let (mut directories, mut vars) = (Vec::new(), Vec::new());
    for name in names {
        let dir = main.join(branch_point_cache_directory(name).unwrap_or_default());
        let probe = dir.join(".probe");
        let handle = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&probe, b""))
            .and_then(|()| std::fs::remove_file(&probe))
            .and_then(|()| fgos_git::write_cachedir_tag(&dir))
            .and_then(|()| File::open(&dir))
            .map_err(|e| failed(&dir, e))?;
        // Built in now: the cleanup never reads it as idle.
        let _ = handle.set_modified(std::time::SystemTime::now());
        directories.push(handle);
        vars.push((name.clone(), dir.to_string_lossy().into_owned()));
    }
    Ok(Held {
        _lock: lock,
        _directories: directories,
        vars,
    })
}

/// Removes a checkout that a run which died left at the fixed path. Only what a verify makes is taken for one: a
/// detached checkout at a commit of the trunk, the merge base `tip` or the main checkout's own history.
fn remove_stale(main: &Path, path: &Path, tip: &str, remove: &Checkout<'_>) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let kept = |why: String| {
        format!(
            "{why}; move what you need out of it, then run `fgos worktree remove {}`",
            path.display()
        )
    };
    let (driver, repo) = fgos_git::GitDriver::open_at(path)
        .ok()
        .flatten()
        .ok_or_else(|| kept(format!("{} is no checkout", path.display())))?;
    let head = match driver.resolve_head(&repo) {
        Ok(fgos_git::HeadFact::Detached { commit }) => commit.as_str().to_owned(),
        _ => {
            return Err(kept(format!(
                "{} is not a detached checkout, so no verify left it",
                path.display()
            )))
        }
    };
    // Asked of the main checkout, whose `HEAD` is the trunk.
    if !is_ancestor(main, &head, tip) && !is_ancestor(main, &head, "HEAD") {
        return Err(kept(format!(
            "{} is at a commit the trunk does not hold, so no verify left it",
            path.display()
        )));
    }
    // The removal is told the commit the checkout is at.
    remove(path, &head).map_err(kept)
}

/// Makes the checkout of `tip` for the branch-point run of the project whose main checkout is `main`.
pub(crate) fn open(
    main: &Path,
    names: &BuildEnv,
    tip: &str,
    make: &Checkout<'_>,
    remove: &Checkout<'_>,
) -> Result<Place, String> {
    let worktrees =
        fgos_git::root_dir("worktrees", main).ok_or("the project root has no parent")?;
    let mut note = None;
    if !names.warm.is_empty() {
        let path = worktrees.join(&build_directory("branch-point-checkout").path);
        let made = hold(main, &names.warm).and_then(|held| {
            remove_stale(main, &path, tip, remove)?;
            make(&path, tip)?;
            Ok(held)
        });
        match made {
            Ok(held) => {
                let mut place = Place {
                    path,
                    vars: held.vars.clone(),
                    warm: true,
                    note: None,
                    scratch: Vec::new(),
                    _held: Some(held),
                };
                place.make_scratch(&names.cold);
                return Ok(place);
            }
            Err(why) => note = Some(format!("the branch-point run was cold: {why}")),
        }
    }
    let cold = build_directory("branch-point-cold-checkout");
    let path = worktrees.join(cold.path_for(&std::process::id().to_string()));
    make(&path, tip)?;
    let mut place = Place {
        path,
        vars: Vec::new(),
        warm: false,
        note,
        scratch: Vec::new(),
        _held: None,
    };
    place.make_scratch(&names.warm);
    place.make_scratch(&names.cold);
    Ok(place)
}

impl Place {
    /// Points each of `names` at a directory of its own inside the checkout.
    fn make_scratch(&mut self, names: &[String]) {
        for name in names {
            let dir = self
                .path
                .join(branch_point_cache_directory(name).unwrap_or_default());
            // A directory that cannot be made fails the check that needs it; it never falls back to the branch's.
            let _ = std::fs::create_dir_all(&dir);
            self.vars
                .push((name.clone(), dir.to_string_lossy().into_owned()));
            self.scratch.push(dir);
        }
    }

    /// Removes the cold directories and the checkout made at `tip`; the lock is released after it.
    pub(crate) fn close(self, tip: &str, remove: &Checkout<'_>) -> Result<(), String> {
        for dir in &self.scratch {
            let _ = std::fs::remove_dir_all(dir);
        }
        remove(&self.path, tip)
    }
}

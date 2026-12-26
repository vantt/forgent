//! Where the store of a directory is, for a caller that needs the repository beside it (a status row, a ref family of
//! its own, a background child). Opening the store goes through here too, so there is one reading of the machine id.

use crate::files::{io_error, Layout};
use fgos_git::{GitDriver, Inspect, OperationError, RepoHandle, ResolveRepo};
use fgos_store_core::error::{Error, ErrorCode};
use std::{fs, io, path::Path, sync::Arc};

/// The store runs on Linux, macOS and Windows: the one answer every caller asks.
pub fn platform_supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos", windows))
}

/// The code a caller reports when this platform has no Store.
pub const UNSUPPORTED_PLATFORM: &str = "store-unsupported-platform";

/// What a detached child fails with when the state root it was started for is gone.
pub const STATE_ROOT_GONE: &str = "state-root-gone";

/// The cause Git's config door reports when another process wrote the repository's config while it was read.
pub const CONFIG_CHANGED_DURING_READ: &str = "repository-config-changed-during-read";

pub fn is_config_race(cause: &str) -> bool {
    cause == CONFIG_CHANGED_DURING_READ
}

/// Why a clone's authority could not be built.
#[derive(Debug)]
pub enum ResolveError {
    /// A detached child was started for a state root that is gone: it never rebuilds a root its owner tore down.
    StateRootGone,
    NoRepository,
    /// A Git operation refused; the driver's fields are kept whole.
    Git(OperationError),
    /// The machine id could not be read or is invalid.
    Machine(Error),
}

impl ResolveError {
    /// The closed code a caller reports.
    pub fn code(&self) -> String {
        match self {
            Self::StateRootGone => STATE_ROOT_GONE.into(),
            Self::NoRepository => ErrorCode::StoreNoRepository.to_string(),
            Self::Git(e) => serde_json::to_value(e.code)
                .ok()
                .and_then(|code| code.as_str().map(str::to_owned))
                .unwrap_or_else(|| format!("{:?}", e.code)),
            Self::Machine(e) => e.code.to_string(),
        }
    }
}

/// One resolved clone.
pub struct Resolved {
    pub driver: Arc<GitDriver>,
    pub repo: Arc<RepoHandle>,
    /// The machine id that names this clone's refs.
    pub machine: String,
}

/// The Git driver on `state_root`. A `detached` background child never creates a state root that is gone.
pub fn driver(state_root: &Path, detached: bool) -> Result<GitDriver, ResolveError> {
    if detached {
        GitDriver::new_if_root_exists(state_root)
            .map_err(ResolveError::Git)?
            .ok_or(ResolveError::StateRootGone)
    } else {
        GitDriver::new(state_root).map_err(ResolveError::Git)
    }
}

/// The driver and the repository of `cwd`; `trusted_main` is the main checkout's root.
pub fn resolve_repo(
    cwd: &Path,
    state_root: &Path,
    trusted_main: &Path,
    detached: bool,
) -> Result<(GitDriver, RepoHandle), ResolveError> {
    let driver = driver(state_root, detached)?;
    match driver
        .resolve_repo(cwd, trusted_main)
        .map_err(ResolveError::Git)?
    {
        ResolveRepo::Repository(repo) => Ok((driver, repo)),
        ResolveRepo::NotARepository => Err(ResolveError::NoRepository),
    }
}

/// [`resolve_repo`] plus the machine id.
pub fn resolve(
    cwd: &Path,
    state_root: &Path,
    trusted_main: &Path,
    detached: bool,
) -> Result<Resolved, ResolveError> {
    let (driver, repo) = resolve_repo(cwd, state_root, trusted_main, detached)?;
    let configured = driver.machine_id(&repo).map_err(ResolveError::Git)?;
    let machine =
        machine_id(configured.map(|fact| fact.value), state_root).map_err(ResolveError::Machine)?;
    Ok(Resolved {
        driver: Arc::new(driver),
        repo: Arc::new(repo),
        machine,
    })
}

/// The git-config override when set, else the machine id minted under the state root.
pub(crate) fn machine_id(configured: Option<Vec<u8>>, state_root: &Path) -> Result<String, Error> {
    let invalid = |detail: String| Error::new(ErrorCode::StoreMachineId, detail);
    let value = match configured {
        Some(bytes) => String::from_utf8(bytes).map_err(|e| invalid(e.to_string()))?,
        None => fgos_identity::machine::read(state_root).map_err(|e| match e {
            fgos_identity::Error::Io(e) => io_error(state_root, e),
            e => invalid(e.to_string()),
        })?,
    };
    if !fgos_identity::machine::valid_machine_id(&value) {
        return Err(invalid(
            "invalid machine id in the git config key fgos.machineid: correct it with git config fgos.machineid <id>, or unset it to use the machine id file".into(),
        ));
    }
    Ok(value)
}

/// Makes the store's directories real directories only the owner can write (Git's journal refuses a group- or
/// world-writable parent in the Git common directory). A link is refused, never followed. Returns whether any of
/// them was created or held another mode.
pub fn prepare_directories(layout: &Layout) -> Result<bool, Error> {
    let unsafe_dir = |dir: &Path| {
        Error::new(
            ErrorCode::StoreLockDirInvalid,
            format!("unsafe directory: {}", dir.display()),
        )
    };
    let dirs = [
        layout.root.parent().unwrap_or(&layout.root).to_path_buf(),
        layout.root.clone(),
        layout.root.join("locks"),
    ];
    let mut changed = false;
    for dir in &dirs {
        match fs::symlink_metadata(dir) {
            Ok(meta) if !meta.is_dir() || meta.file_type().is_symlink() => {
                return Err(unsafe_dir(dir))
            }
            Ok(meta) => changed |= !is_private(dir, &meta),
            Err(e) if e.kind() == io::ErrorKind::NotFound => changed = true,
            Err(e) => return Err(io_error(dir, e)),
        }
    }
    for dir in &dirs {
        match fs::create_dir(dir) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(io_error(dir, e)),
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
                .map_err(|e| io_error(dir, e))?;
        }
        #[cfg(windows)]
        crate::windows_private_dir::make_private(dir).map_err(|e| io_error(dir, e))?;
    }
    Ok(changed)
}

#[cfg(unix)]
pub(crate) fn is_private(_dir: &Path, meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o777 == 0o700
}

#[cfg(windows)]
pub(crate) fn is_private(dir: &Path, _meta: &fs::Metadata) -> bool {
    crate::windows_private_dir::is_private(dir)
}

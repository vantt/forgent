//! A binary of the machine that a release ships (`fgctl`, `fgosd`): the release's proved bytes, the folder
//! the installers use, and the steps that swap a file while keeping the one it replaces at `<path>.prev`.
//! Windows cannot rename over a running executable but can rename it away, so there a running file is moved
//! aside instead of being overwritten.

use crate::manifest::{read_manifest_from_dir, ManifestFileEntry, ReleaseManifest};
use crate::verify::{recompute_artifact_digest, verify_release_files};
use fgos_fgosd::files::previous_of;
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// One shipped binary, read and proved.
pub(crate) struct Shipped {
    pub source: PathBuf,
    pub bytes: Vec<u8>,
    pub digest: String,
    pub created_at: Option<String>,
}

pub(crate) enum ShippedError {
    Unverified(String),
    Unreadable { path: PathBuf, source: io::Error },
}

/// The binary `pick` names in the release at `release_dir`, or `None` when the release ships none. The manifest
/// must still hash to `artifact_digest`, and the bytes returned to the manifest's digest for the file.
pub(crate) fn shipped(
    release_dir: &Path,
    artifact_digest: &str,
    pick: impl FnOnce(&ReleaseManifest) -> Result<Option<&ManifestFileEntry>, &'static str>,
) -> Result<Option<Shipped>, ShippedError> {
    let unverified = ShippedError::Unverified;
    let recomputed = recompute_artifact_digest(&release_dir.join("manifest.json"))
        .map_err(|e| unverified(format!("release manifest: {e}")))?;
    if recomputed != artifact_digest {
        return Err(unverified(format!(
            "release manifest hashes to {recomputed}, the activated release is {artifact_digest}"
        )));
    }
    let manifest = read_manifest_from_dir(release_dir)
        .map_err(|e| unverified(format!("release manifest: {e}")))?;
    let Some(entry) = pick(&manifest).map_err(|e| unverified(e.to_string()))? else {
        return Ok(None);
    };
    let name = Path::new(&entry.path)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    // The existing file door refuses symlinks and escapes and checks the digest;
    // the bytes read afterwards are checked again, since they are what gets installed.
    let mut only = manifest.clone();
    only.files.retain(|file| file.path == entry.path);
    verify_release_files(release_dir, &only)
        .map_err(|e| unverified(format!("release {name}: {e}")))?;
    let source = release_dir.join(&entry.path);
    let bytes = std::fs::read(&source).map_err(|e| ShippedError::Unreadable {
        path: source.clone(),
        source: e,
    })?;
    if sha256_hex(&bytes) != entry.digest {
        return Err(unverified(format!(
            "release {name} changed while it was read: {}",
            source.display()
        )));
    }
    Ok(Some(Shipped {
        source,
        bytes,
        digest: entry.digest.clone(),
        created_at: manifest.created_at.clone(),
    }))
}

/// The folder the installers write machine binaries to: `FGCTL_INSTALL_DIR`, else `%LOCALAPPDATA%\fgos\bin`
/// on Windows, else `~/.local/bin`.
pub(crate) fn installers_bin_dir(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let dir = |name: &str| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    dir("FGCTL_INSTALL_DIR").or_else(|| {
        if cfg!(windows) {
            if let Some(local) = dir("LOCALAPPDATA") {
                return Some(local.join("fgos").join("bin"));
            }
        }
        dir("HOME")
            .or_else(|| dir("USERPROFILE"))
            .map(|home| home.join(".local").join("bin"))
    })
}

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str())) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a file name",
        ));
    };
    fgos_durable_file::replace_durably_with_mode(dir, name, bytes, 0o755)
        .map(drop)
        .map_err(|e| e.source)
}

/// Moves `path` out of the way under a name of its own, and drops earlier ones that no longer run.
#[cfg(windows)]
pub(crate) fn move_aside(path: &Path) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let prefix = format!("{name}.aside-");
    if let Some(dir) = path.parent() {
        for old in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if old.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(old.path());
            }
        }
    }
    let since = std::time::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_nanos();
    std::fs::rename(path, path.with_file_name(format!("{prefix}{since}")))
}

/// Keeps the installed file as `<installed>.prev`. On Unix its bytes are copied there durably, so `installed`
/// is replaced later by one atomic rename and is never missing. On Windows the file itself moves there.
#[cfg(not(windows))]
pub(crate) fn keep_previous(installed: &Path, old_bytes: &[u8]) -> io::Result<()> {
    write(&previous_of(installed), old_bytes)
}

#[cfg(windows)]
pub(crate) fn keep_previous(installed: &Path, _old_bytes: &[u8]) -> io::Result<()> {
    let previous = previous_of(installed);
    std::fs::rename(installed, &previous).or_else(|_| {
        move_aside(&previous)?;
        std::fs::rename(installed, &previous)
    })
}

/// Puts `bytes` at `installed` as one whole executable file.
pub(crate) fn place(installed: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = installed.parent() {
        std::fs::create_dir_all(dir)?;
    }
    #[cfg(windows)]
    if installed.exists() {
        move_aside(installed)?;
    }
    write(installed, bytes)
}

/// Undoes the Windows rename-away after a failed install; on Unix `installed`
/// was never moved, so there is nothing to undo.
#[cfg(not(windows))]
pub(crate) fn restore_previous(_previous: &Path, _installed: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(windows)]
pub(crate) fn restore_previous(previous: &Path, installed: &Path) -> io::Result<()> {
    std::fs::rename(previous, installed)
}

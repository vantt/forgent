//! Machine release store management and release staging.
//!
//! Matches `runtime-identity-and-activation.md` §3, §5, §15.2.

use crate::canonical::canonicalize_manifest_files;
use crate::extract::{extract_tar_gz, resolve_extracted_release_root, ExtractError};
use crate::manifest::{read_manifest_from_path, ManifestReadError};
use crate::verify::{
    recompute_artifact_digest, verify_legacy_node, verify_release_files, VerificationError,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("stage already in progress")]
    AlreadyInProgress,
    #[error("lock-driver-unavailable: {0}")]
    DriverUnavailable(String),
    #[error("io error acquiring lock: {0}")]
    Io(#[from] std::io::Error),
}

/// Holds the machine-wide `install.lock`: a kernel lock on
/// `<stateRoot>/locks/install.lock` taken through `fgos-holder-lock`.
///
/// One attempt, never a wait. The lock lives on an open file description, so
/// a killed holder frees it at once and there is nothing to clean up; `Drop`
/// closes the description and never unlocks explicitly.
pub struct InstallLockGuard {
    _handle: fgos_holder_lock::Handle,
}

/// `<store_root>/locks/install.lock`. `store_root` is the fgOS state root, so
/// this is the crate's `lock_root()` joined with the lock name.
pub fn install_lock_path(store_root: &Path) -> PathBuf {
    store_root.join("locks").join("install.lock")
}

impl InstallLockGuard {
    pub fn acquire(store_root: &Path) -> Result<Self, LockError> {
        let lock_path = install_lock_path(store_root);
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let resource = fgos_holder_lock::Resource::new("install", lock_path);
        match fgos_holder_lock::acquire(
            &resource,
            fgos_holder_lock::Mode::Ex,
            fgos_holder_lock::Wait::Try,
            fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
        ) {
            fgos_holder_lock::Acquire::Acquired(handle) => Ok(Self { _handle: handle }),
            // A single try never times out; treat it as held if a driver ever reports it.
            fgos_holder_lock::Acquire::Held { .. } | fgos_holder_lock::Acquire::Timeout { .. } => {
                Err(LockError::AlreadyInProgress)
            }
            fgos_holder_lock::Acquire::Unavailable { reason, detail } => Err(
                LockError::DriverUnavailable(format!("{}: {detail}", reason.as_str())),
            ),
        }
    }
}

/// Resolves the machine release store root: the fgOS state root, from the
/// one resolution in `fgos_holder_lock::state_root` (`FGOS_STATE_ROOT`
/// pinned, else `${FGOS_STATE_HOME:-${XDG_STATE_HOME:-$HOME/.local/state}/fgos}`).
pub fn resolve_machine_release_store_root() -> PathBuf {
    fgos_holder_lock::state_root::state_root().0
}

/// The machine folder of the embedding models: one copy serves every project and linked worktree.
pub fn machine_model_root() -> PathBuf {
    resolve_machine_release_store_root().join("models")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageOutcome {
    Staged { artifact_digest: String },
    NoOp { artifact_digest: String },
}

#[derive(Debug, thiserror::Error)]
pub enum StageError {
    #[error("stage already in progress")]
    Lock(#[from] LockError),
    #[error("candidate release quarantined at {quarantine_path}: {error}")]
    Quarantined {
        digest: String,
        quarantine_path: PathBuf,
        error: Box<VerificationError>,
    },
    #[error("verification error: {0}")]
    Verification(#[from] VerificationError),
    #[error("manifest read error: {0}")]
    Manifest(#[from] ManifestReadError),
    #[error("extraction error: {0}")]
    Extract(#[from] ExtractError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("source path does not exist: {0}")]
    SourceNotFound(PathBuf),
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if ty.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else if ty.is_file() {
            std::fs::copy(&src_path, &dst_path)?;
            if let Ok(metadata) = entry.metadata() {
                let permissions = metadata.permissions();
                let _ = std::fs::set_permissions(&dst_path, permissions);
            }
        }
    }
    Ok(())
}

pub fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// Stages a candidate release into the machine release store.
///
/// Implements R6 and R7:
/// - Takes the kernel `install.lock` (one attempt, never retries).
/// - If `.tar.gz`, extracts to a temp directory with pure Rust flate2+tar.
/// - Verifies manifest (R2-R4).
/// - If `releases/<digest>/` already exists, treats as no-op success.
/// - Otherwise writes candidate into temp sibling under store root and renames into place
///   ONLY after manifest digest and every file digest verify.
/// - On any mismatch, moves temp directory to `quarantine/<digest>-<timestamp>/` and returns quarantined error.
/// - Releases lock on every path.
pub fn stage_release(store_root: &Path, from_path: &Path) -> Result<StageOutcome, StageError> {
    if !from_path.exists() {
        return Err(StageError::SourceNotFound(from_path.to_path_buf()));
    }

    fgos_holder_lock::state_root::create_state_root(store_root)?;

    // 1. Take the kernel install.lock
    let _lock = InstallLockGuard::acquire(store_root)?;

    let timestamp = now_millis();
    let temp_sibling = store_root.join(format!(".stage_tmp_{}_{}", std::process::id(), timestamp));

    // 2. Prepare temp sibling from source input (extract or copy). Any failure in
    // this phase (including a refused archive entry) must not leave a partial
    // temp directory behind under the store root.
    let is_tar_gz = from_path.is_file()
        || from_path
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.ends_with(".tar.gz") || s.ends_with(".tgz"))
            .unwrap_or(false);

    let prepare_result: Result<(), StageError> = (|| {
        if is_tar_gz {
            std::fs::create_dir_all(&temp_sibling)?;
            extract_tar_gz(from_path, &temp_sibling)?;

            if !temp_sibling.join("manifest.json").exists() {
                let resolved = resolve_extracted_release_root(&temp_sibling);
                if resolved != temp_sibling {
                    let temp_mv =
                        store_root.join(format!(".stage_mv_{}_{}", std::process::id(), timestamp));
                    std::fs::rename(&resolved, &temp_mv)?;
                    let _ = std::fs::remove_dir_all(&temp_sibling);
                    std::fs::rename(&temp_mv, &temp_sibling)?;
                }
            }
        } else {
            copy_dir_all(from_path, &temp_sibling)?;
        }
        Ok(())
    })();

    if let Err(err) = prepare_result {
        let _ = std::fs::remove_dir_all(&temp_sibling);
        return Err(err);
    }

    // 3. Read manifest from temp sibling
    let manifest_path = temp_sibling.join("manifest.json");
    let manifest = match read_manifest_from_path(&manifest_path) {
        Ok(m) => m,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&temp_sibling);
            return Err(StageError::Manifest(e));
        }
    };

    let digest = manifest.artifact_digest.clone();
    let release_dir = release_dir_path(store_root, &digest);

    // 4. If releases/<digest>/ already exists, treats as no-op success
    if release_dir.exists() {
        let _ = std::fs::remove_dir_all(&temp_sibling);
        return Ok(StageOutcome::NoOp {
            artifact_digest: digest,
        });
    }

    // 5. Verification inside temp sibling (R2-R4)
    let verify_result = (|| -> Result<(), VerificationError> {
        recompute_artifact_digest(&manifest_path)?;
        canonicalize_manifest_files(&manifest)?;
        let files = verify_release_files(&temp_sibling, &manifest)?;
        verify_legacy_node(&temp_sibling, &manifest, files)?;
        Ok(())
    })();

    match verify_result {
        Ok(()) => {
            // Success: atomically rename into releases/<digest>
            std::fs::create_dir_all(store_root.join(StoreEntryKind::Release.dir()))?;
            std::fs::rename(&temp_sibling, &release_dir)?;
            Ok(StageOutcome::Staged {
                artifact_digest: digest,
            })
        }
        Err(verify_err) => {
            // Mismatch: move temp directory to quarantine/<digest>-<timestamp>/
            let quarantine_dir = quarantine_dir_path(store_root, &digest, timestamp);
            std::fs::create_dir_all(store_root.join(StoreEntryKind::Quarantine.dir()))?;
            let _ = std::fs::rename(&temp_sibling, &quarantine_dir);
            Err(StageError::Quarantined {
                digest,
                quarantine_path: quarantine_dir,
                error: Box::new(verify_err),
            })
        }
    }
}

/// The three directories of the release store, each holding entries of one kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreEntryKind {
    Release,
    Quarantine,
    Install,
}

impl StoreEntryKind {
    pub const ALL: [StoreEntryKind; 3] = [
        StoreEntryKind::Release,
        StoreEntryKind::Quarantine,
        StoreEntryKind::Install,
    ];

    /// The directory under the store root that holds this kind.
    pub fn dir(self) -> &'static str {
        match self {
            StoreEntryKind::Release => "releases",
            StoreEntryKind::Quarantine => "quarantine",
            StoreEntryKind::Install => "installs",
        }
    }
}

fn is_digest_name(name: &str) -> bool {
    let hex = name
        .strip_prefix("sha256:")
        .or_else(|| name.strip_prefix("sha256-"));
    hex.is_some_and(|h| h.len() == 64 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// Whether `name` has the shape the store gives an entry of `kind`: a release is its digest
/// ([`release_dir_name`]), a quarantine record the digest and a millisecond stamp
/// ([`quarantine_dir_name`]), an install record `act_<hex>.json`. Anything else in those
/// directories is not fgOS's.
pub fn is_store_entry_name(kind: StoreEntryKind, name: &str) -> bool {
    match kind {
        StoreEntryKind::Release => is_digest_name(name),
        StoreEntryKind::Quarantine => name.rsplit_once('-').is_some_and(|(digest, stamp)| {
            is_digest_name(digest) && !stamp.is_empty() && stamp.bytes().all(|b| b.is_ascii_digit())
        }),
        StoreEntryKind::Install => name
            .strip_prefix("act_")
            .and_then(|rest| rest.strip_suffix(".json"))
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit())),
    }
}

/// Returns the sanitized directory name for a release under `releases/`.
/// On Windows, colons are forbidden in path segments (os error 123), so `sha256:<hex>`
/// is mapped to `sha256-<hex>`.
pub fn release_dir_name(digest: &str) -> String {
    if cfg!(windows) {
        digest.replace(':', "-")
    } else {
        digest.to_string()
    }
}

/// Returns the sanitized directory name for a quarantine record under `quarantine/`.
pub fn quarantine_dir_name(digest: &str, timestamp: u128) -> String {
    format!("{}-{}", release_dir_name(digest), timestamp)
}

/// Resolves the filesystem path for a release under `store_root/releases/`.
pub fn release_dir_path(store_root: &Path, digest: &str) -> PathBuf {
    let releases = store_root.join(StoreEntryKind::Release.dir());
    if cfg!(windows) {
        releases.join(digest.replace(':', "-"))
    } else if releases.join(digest).exists() {
        releases.join(digest)
    } else if releases.join(digest.replace(':', "-")).exists() {
        releases.join(digest.replace(':', "-"))
    } else {
        releases.join(digest)
    }
}

/// Resolves the filesystem path for a quarantine directory under `store_root/quarantine/`.
pub fn quarantine_dir_path(store_root: &Path, digest: &str, timestamp: u128) -> PathBuf {
    store_root
        .join(StoreEntryKind::Quarantine.dir())
        .join(quarantine_dir_name(digest, timestamp))
}

/// Release status summary entry for `fgctl status --json` (R8).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseStatusEntry {
    pub artifact_digest: String,
    pub release_version: Option<String>,
    pub created_at: Option<String>,
}

/// Lists all releases under `releases/` as `{artifactDigest, releaseVersion, createdAt}`
/// read from each release's own `manifest.json`, sorted by `createdAt` descending.
/// An empty store reports an empty array, not an error.
pub fn list_releases(store_root: &Path) -> Result<Vec<ReleaseStatusEntry>, std::io::Error> {
    let releases_dir = store_root.join(StoreEntryKind::Release.dir());
    if !releases_dir.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();
    for entry in std::fs::read_dir(releases_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let manifest_path = entry.path().join("manifest.json");
            if manifest_path.exists() {
                if let Ok(manifest) = read_manifest_from_path(&manifest_path) {
                    entries.push(ReleaseStatusEntry {
                        artifact_digest: manifest.artifact_digest,
                        release_version: manifest.release_version,
                        created_at: manifest.created_at,
                    });
                }
            }
        }
    }

    // Sort by createdAt descending
    entries.sort_by(|a, b| match (&b.created_at, &a.created_at) {
        (Some(b_date), Some(a_date)) => b_date.cmp(a_date),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => b.artifact_digest.cmp(&a.artifact_digest),
    });

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lock_exclusive_and_release() {
        let temp_dir = std::env::temp_dir().join(format!("fgos_test_lock_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);

        {
            let lock1 =
                InstallLockGuard::acquire(&temp_dir).expect("first lock acquire must succeed");
            let lock2 = InstallLockGuard::acquire(&temp_dir);
            assert!(matches!(lock2, Err(LockError::AlreadyInProgress)));
            drop(lock1);
        }

        // After dropping lock1, acquiring should succeed again
        let lock3 = InstallLockGuard::acquire(&temp_dir);
        assert!(lock3.is_ok(), "{:?}", lock3.as_ref().err());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_release_and_quarantine_dir_paths() {
        let root = Path::new("/test/store");
        let digest = "sha256:0123456789abcdef";
        let rel_path = release_dir_path(root, digest);
        let quar_path = quarantine_dir_path(root, digest, 123456789);

        if cfg!(windows) {
            assert_eq!(
                rel_path,
                root.join("releases").join("sha256-0123456789abcdef")
            );
            assert_eq!(
                quar_path,
                root.join("quarantine")
                    .join("sha256-0123456789abcdef-123456789")
            );
        } else {
            assert_eq!(
                rel_path,
                root.join("releases").join("sha256:0123456789abcdef")
            );
            assert_eq!(
                quar_path,
                root.join("quarantine")
                    .join("sha256:0123456789abcdef-123456789")
            );
        }
    }
}

//! What activation does about the form of a clone's store. A release that can read a store in the database says so in
//! its manifest. Once such a release is activated, its own host converts the store, because only it may; a release
//! that cannot read the database is never activated over a converted clone. Nothing of the store is opened here: only
//! the version its record names is looked at.

use crate::init::InitError;
use crate::manifest::ReleaseManifest;
use fgos_git::{GitDriver, ResolveRepo};
use fgos_store_core::record::{form_of, DATABASE_FORM, RECORD_PATH};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The capability of a release whose every store door reads the database.
pub const STORE_DATABASE_CAPABILITY: &str = "store-database";

/// The exit status by which `fgos internal store convert` says that the way back's hold marker stops it.
const HELD: i32 = 3;

/// The version the record of the clone of `workspace_root` names; `None` where no store was ever written.
fn form(workspace_root: &Path, store_root: &Path) -> Result<Option<u32>, InitError> {
    let failed =
        |detail: String| InitError::Custom(format!("cannot tell the store's form: {detail}"));
    let driver = GitDriver::new(store_root).map_err(|e| failed(e.cause))?;
    let repo = match driver.resolve_repo(workspace_root, workspace_root) {
        Ok(repo) => repo,
        // The store refuses such a checkout in every release, so none was ever written there.
        Err(e) if e.cause == "trusted-main-gitfile-unsupported" => return Ok(None),
        Err(e) => return Err(failed(e.cause)),
    };
    let ResolveRepo::Repository(repo) = repo else {
        return Ok(None);
    };
    let path = repo.common_dir().join(RECORD_PATH);
    match std::fs::read(&path) {
        Ok(bytes) => form_of(&bytes)
            .map(Some)
            .map_err(|e| failed(format!("{}: {e}", path.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(failed(format!("{}: {e}", path.display()))),
    }
}

fn reads_database(manifest: &ReleaseManifest) -> bool {
    manifest
        .capabilities
        .iter()
        .any(|c| c == STORE_DATABASE_CAPABILITY)
}

const WAY_BACK: &str =
    "run `fgos events revert-conversion` first, which takes the store back to the form of files";

/// Whether this clone has a store that `manifest`'s release could not read. The release says what it reads itself, in
/// the manifest its digest covers; its version or its age says nothing.
fn cannot_read(
    workspace_root: &Path,
    store_root: &Path,
    manifest: &ReleaseManifest,
) -> Result<bool, InitError> {
    Ok(!reads_database(manifest) && form(workspace_root, store_root)? == Some(DATABASE_FORM))
}

/// Refuses a release that could not read the store this clone has.
pub(crate) fn admit(
    workspace_root: &Path,
    store_root: &Path,
    manifest: &ReleaseManifest,
) -> Result<(), InitError> {
    if !cannot_read(workspace_root, store_root, manifest)? {
        return Ok(());
    }
    Err(InitError::Custom(format!(
        "this clone's store was converted to the database and release {} cannot read it; {WAY_BACK}",
        manifest.artifact_digest
    )))
}

/// `admit` for the release a repair would bring back. A repair is run in the middle of an incident, so the refusal
/// names the way that leaves the store alone first.
pub(crate) fn admit_repair(
    workspace_root: &Path,
    store_root: &Path,
    manifest: &ReleaseManifest,
) -> Result<(), InitError> {
    if !cannot_read(workspace_root, store_root, manifest)? {
        return Ok(());
    }
    Err(InitError::Custom(format!(
        "this clone's store was converted to the database and release {}, which the repair would activate, cannot \
         read it, so nothing is changed; activate a release that does with `fgctl upgrade --from <release>`, which \
         leaves the store as it is. If only that release will do, {WAY_BACK}",
        manifest.artifact_digest
    )))
}

/// Whether the store is to be converted now that `manifest`'s release is active.
pub(crate) fn wants_conversion(
    workspace_root: &Path,
    store_root: &Path,
    manifest: &ReleaseManifest,
) -> Result<bool, InitError> {
    Ok(reads_database(manifest)
        && form(workspace_root, store_root)?.is_some_and(|v| v < DATABASE_FORM))
}

#[derive(Debug)]
pub(crate) enum ConvertFailure {
    /// The way back's marker is there. Only this release removes it, so it stays active.
    Held(String),
    Failed(String),
}

/// The mirrors the conversion left out, from what it answered.
fn skipped(answer: &[u8]) -> Vec<String> {
    serde_json::from_slice::<serde_json::Value>(answer)
        .ok()
        .and_then(|answer| serde_json::from_value(answer["skipped"].clone()).ok())
        .unwrap_or_default()
}

/// Has the activated release convert the store, and answers what it left out. The caller holds no activation lock:
/// the conversion takes `event-seal`, which ranks below it.
pub(crate) fn convert(
    workspace_root: &Path,
    release_dir: &Path,
) -> Result<Vec<String>, ConvertFailure> {
    let host: PathBuf = release_dir
        .join("bin")
        .join(format!("fgos{}", std::env::consts::EXE_SUFFIX));
    let output = Command::new(&host)
        .args(["internal", "store", "convert"])
        .current_dir(workspace_root)
        .output()
        .map_err(|e| ConvertFailure::Failed(format!("{}: {e}", host.display())))?;
    if output.status.success() {
        return Ok(skipped(&output.stdout));
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(match output.status.code() {
        Some(HELD) => ConvertFailure::Held(said),
        _ => ConvertFailure::Failed(format!("{said} ({})", output.status)),
    })
}

/// The files an activation replaces, as they were before it.
pub(crate) struct Before(Vec<(PathBuf, Option<Vec<u8>>)>);

impl Before {
    pub(crate) fn read(paths: &[&Path]) -> Result<Self, InitError> {
        paths
            .iter()
            .map(|path| match std::fs::read(path) {
                Ok(bytes) => Ok((path.to_path_buf(), Some(bytes))),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    Ok((path.to_path_buf(), None))
                }
                Err(e) => Err(InitError::Io(e)),
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// Puts every file back as it was; one that was not there is removed.
    pub(crate) fn restore(&self) -> std::io::Result<()> {
        for (path, bytes) in &self.0 {
            let (Some(dir), Some(name)) =
                (path.parent(), path.file_name().and_then(|n| n.to_str()))
            else {
                continue;
            };
            match bytes {
                Some(bytes) => {
                    fgos_durable_file::replace_durably_with_mode(dir, name, bytes, 0o666)
                        .map_err(|e| e.source)?;
                }
                None => match std::fs::remove_file(path) {
                    Ok(()) => (),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(e) => return Err(e),
                },
            }
        }
        Ok(())
    }

    /// Whether there was an activation before this one.
    pub(crate) fn had(&self, path: &Path) -> bool {
        self.0.iter().any(|(p, b)| p == path && b.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_conversion_left_out_is_read_from_its_answer() {
        let answer = br#"{"result":"converted","skipped":["refs/x: unreadable"]}"#;
        assert_eq!(skipped(answer), ["refs/x: unreadable"]);
        assert!(skipped(b"{\"result\":\"nothing-to-convert\"}\n").is_empty());
    }

    /// The store refuses a checkout whose Git directory is a file, so no store can be there; an upgrade of such a
    /// project is not for that to stop.
    #[test]
    fn a_checkout_whose_git_directory_is_a_file_has_no_store_to_convert() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("store-form-{}", std::process::id()));
        let checkout = root.join("checkout");
        std::fs::create_dir_all(&checkout).unwrap();
        let admin = format!("--separate-git-dir={}", root.join("admin").display());
        let made = Command::new("git")
            .arg("-C")
            .arg(&checkout)
            .args(["init", "-q", &admin])
            .status()
            .unwrap();
        assert!(made.success());
        let answered = form(&checkout, &root.join("state"));
        std::fs::remove_dir_all(&root).unwrap();
        assert!(matches!(answered, Ok(None)), "{answered:?}");
    }
}

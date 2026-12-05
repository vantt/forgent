//! Pure reads of a project's activation; no install, repair, PATH lookup or mutation.
use std::path::{Path, PathBuf};

/// The project's installation root `<root>/.fgos/installation` (it need not exist).
pub fn installation_root(project_root: &Path) -> PathBuf {
    project_root.join(".fgos").join("installation")
}

/// Where the project's activation record lives (it need not exist).
pub fn activation_record_path(project_root: &Path) -> PathBuf {
    installation_root(project_root).join("activation.json")
}

/// The workspace shim relative to the project root, with forward slashes.
pub const WORKSPACE_SHIM_RELATIVE: &str = ".fgos/installation/bin/fgos";

/// The workspace shim `<root>/.fgos/installation/bin/fgos`: the one stable path every caller resolves.
pub fn workspace_shim_path(project_root: &Path) -> PathBuf {
    installation_root(project_root).join("bin").join("fgos")
}

/// The ready activation, if the record exists and parses.
pub fn ready_activation(project_root: &Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(activation_record_path(project_root)).ok()?;
    let activation: serde_json::Value = serde_json::from_str(&text).ok()?;
    (activation["status"].as_str() == Some("ready")).then_some(activation)
}

/// The executable host of the project's activated release, never a shim or PATH result.
///
/// The release is chosen by the launcher's rule (`packages/distribution/rust/src/launcher.sh:118-131`): the
/// record's `artifactDigest` must be `sha256:` plus 64 lowercase hex digits (lines 118-120) and `release_root`
/// (the `<state root>/releases` store) absolute (line 129); the release is `release_root/<artifactDigest>`,
/// or `release_root/sha256-<hex>` when that directory is absent (lines 130-131). A `releasePath` in the record
/// that names any other release is refused, not followed, so this and plain `fgos` always run the same
/// release. A release or binary whose real path escapes `release_root` or the release is refused.
pub fn activated_host_bin(project_root: &Path, release_root: &Path) -> Option<PathBuf> {
    let activation = ready_activation(project_root)?;
    let hex = activation["artifactDigest"]
        .as_str()?
        .strip_prefix("sha256:")
        .filter(|hex| {
            hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })?;
    if !release_root.is_absolute() {
        return None;
    }
    let digest_dir = release_root.join(format!("sha256:{hex}"));
    let base = if digest_dir.is_dir() {
        digest_dir
    } else {
        release_root.join(format!("sha256-{hex}"))
    };
    let real_base = std::fs::canonicalize(&base).ok()?;
    let real_root = std::fs::canonicalize(release_root).ok()?;
    if real_base == real_root || !real_base.starts_with(&real_root) {
        return None;
    }
    if let Some(recorded) = activation["releasePath"].as_str().filter(|p| !p.is_empty()) {
        let recorded = std::fs::canonicalize(std::path::absolute(recorded).ok()?).ok()?;
        if recorded != real_base {
            return None;
        }
    }
    ["fgos", "fgos.exe"]
        .iter()
        .map(|name| base.join("bin").join(name))
        .find(|candidate| {
            is_executable_file(candidate)
                && std::fs::canonicalize(candidate)
                    .map(|real| real.starts_with(&real_base))
                    .unwrap_or(false)
        })
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

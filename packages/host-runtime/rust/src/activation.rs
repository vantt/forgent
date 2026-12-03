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

/// The executable host inside the project's activated release, never a shim or PATH result.
/// A release whose real path lies outside `release_root` (a symlinked escape included) is refused.
pub fn activated_host_bin(project_root: &Path, release_root: &Path) -> Option<PathBuf> {
    let activation = ready_activation(project_root)?;
    let release = activation["releasePath"]
        .as_str()
        .filter(|p| !p.is_empty())?;
    let base = std::path::absolute(release).ok()?;
    let real_base = std::fs::canonicalize(&base).ok()?;
    let real_root = std::fs::canonicalize(release_root).ok()?;
    if real_base == real_root || !real_base.starts_with(&real_root) {
        return None;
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

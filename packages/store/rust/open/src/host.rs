//! Whether this program is the host of the release a clone has activated. The store lives in the git common
//! directory, which every linked worktree shares, so a program of another release, a development one above all,
//! must not move it between forms or make it.

use crate::files::Layout;
use fgos_host_runtime::activation::{activated_host_bin, activation_record_path};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Host {
    /// The clone has activated no release.
    Unclaimed,
    /// This program is the activated release's host.
    Activated,
    /// The clone has activated a release, and this program is not its host.
    Other,
}

/// The main checkout of a clone: what holds its `.git` directory. A bare repository has none.
fn main_checkout(layout: &Layout) -> Option<PathBuf> {
    if layout.common_dir.file_name()? != ".git" {
        return None;
    }
    layout.common_dir.parent().map(Path::to_owned)
}

pub(crate) fn of(layout: &Layout, state_root: Option<&Path>) -> Host {
    let Some(main) = main_checkout(layout) else {
        return Host::Unclaimed;
    };
    // A record that cannot be looked at still claims the clone.
    if matches!(
        std::fs::symlink_metadata(activation_record_path(&main)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound
    ) {
        return Host::Unclaimed;
    }
    let releases = state_root
        .map_or_else(|| fgos_holder_lock::state_root().0, Path::to_owned)
        .join("releases");
    let activated = activated_host_bin(&main, &releases).and_then(|bin| bin.canonicalize().ok());
    let this = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.canonicalize().ok());
    match (activated, this) {
        (Some(activated), Some(this)) if activated == this => Host::Activated,
        _ => Host::Other,
    }
}

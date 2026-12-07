//! The one door to where a project keeps its component authority model: the configured `authority.modelDir`.
//!
//! A leaf module: it imports only the config door and the invocation-root door, so `authority.rs`, `portfolio.rs`,
//! `context_engine/owners.rs` and the test crates that include `portfolio.rs` by `#[path]` all reach the same rule.

use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use std::path::{Component, Path, PathBuf};

/// The config key holding the project-relative model directory.
const KEY: &str = "authority.modelDir";

/// The prefix that marks a value kept below the project's `.fgos` directory.
const FGOS_DIR_PREFIX: &str = ".fgos";

/// The directory of the model of the project at `root`. The value of `authority.modelDir` is project-relative; a
/// value under `.fgos/` is joined through the invocation-root door's `.fgos` directory (so a linked worktree of the
/// project finds the model of its main checkout), any other value is joined to the project tree.
pub fn model_dir(root: &Path) -> Result<PathBuf, String> {
    let value = fgos_config::provider::effective_value(root, KEY)
        .map_err(|refusal| format!("{KEY}: {}: {}", refusal.reason, refusal.detail))?;
    let Some(serde_json::Value::String(configured)) = value else {
        return Err(format!("{KEY} is not set to a path"));
    };
    let relative = Path::new(&configured);
    if relative.is_absolute()
        || relative
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::Prefix(_)))
    {
        return Err(format!(
            "{KEY} must be a project-relative path without `..`, got '{configured}'"
        ));
    }
    match relative.strip_prefix(FGOS_DIR_PREFIX) {
        Ok(below) => Ok(fgos_dir_of(root)?.join(below)),
        Err(_) => Ok(root.join(relative)),
    }
}

/// The `.fgos` directory of the project at `root`: that of its main checkout when `root` is a linked worktree, so
/// every worktree of a project reads the one model the main checkout keeps; `root`'s own outside a repository.
fn fgos_dir_of(root: &Path) -> Result<PathBuf, String> {
    let found = resolve_invocation_root(&RootRequest {
        cwd: root,
        dir: None,
        policy: RootPolicy::MainCheckout,
        home: None,
    })
    .map_err(|refusal| refusal.message)?;
    Ok(found.fgos_dir)
}

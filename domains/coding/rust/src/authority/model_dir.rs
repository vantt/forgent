//! The one door to where a project keeps its component authority model: the configured `authority.modelDir`.
//!
//! A leaf module: it imports only the config door and the invocation-root door.

use fgos_git::invocation_root::{resolve_invocation_root, InvocationRoot, RootPolicy, RootRequest};
use std::path::{Component, Path, PathBuf};

/// The config key holding the project-relative model directory.
const KEY: &str = "authority.modelDir";

/// The prefix that marks a value kept below the project's `.fgos` directory.
const FGOS_DIR_PREFIX: &str = ".fgos";

/// The directory of the model of the project at `root`. The value of `authority.modelDir` is project-relative; a
/// value under `.fgos/` is joined through the invocation-root door's `.fgos` directory (so a linked worktree of the
/// project finds the model of its main checkout), any other value is joined to the project tree. The value is read
/// from `root`'s own project config, or from the main checkout's when `root` carries no project config file (a
/// linked worktree the worktree door stripped; its `.fgos` may still hold runtime directories a command created).
pub fn model_dir(root: &Path) -> Result<PathBuf, String> {
    let main = main_checkout_of(root)?;
    let fgos = root.join(FGOS_DIR_PREFIX);
    let has_project_config = [fgos_config::files::YAML_NAME, fgos_config::files::JSON_NAME]
        .iter()
        .any(|name| fgos.join(name).is_file());
    let config_root = if has_project_config {
        root
    } else {
        main.root.as_path()
    };
    let value = fgos_config::provider::effective_value(config_root, KEY)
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
        Ok(below) => Ok(main.fgos_dir.join(below)),
        Err(_) => Ok(root.join(relative)),
    }
}

/// The main checkout of the project at `root` (`root` itself outside a linked worktree): it holds the project's
/// activation.
pub fn main_checkout(root: &Path) -> Result<PathBuf, String> {
    main_checkout_of(root).map(|main| main.root)
}

/// The main checkout of the project at `root` (`root` itself outside a linked worktree), with its `.fgos`
/// directory: every worktree of a project reads the one model and the one config the main checkout keeps.
fn main_checkout_of(root: &Path) -> Result<InvocationRoot, String> {
    resolve_invocation_root(&RootRequest {
        cwd: root,
        dir: None,
        policy: RootPolicy::MainCheckout,
        home: None,
    })
    .map_err(|refusal| refusal.message)
}

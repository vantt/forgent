//! The clean check checkout: one committed tip in a linked worktree of its own, made and removed through the host's
//! worktree door. The release run, `release check` and a domain pack's branch-point comparison all use it.

use std::path::Path;

/// One call of the project's host with these words, failing with why it did not succeed.
pub type HostCall<'a> = dyn Fn(&[&str]) -> Result<(), String> + 'a;

/// Makes a detached checkout of `tip` at `path`, carrying the tip's committed `.fgos` bytes. A checkout made before a
/// later step failed is removed again; a removal that fails too is named in the refusal.
pub fn make_check_checkout(run_host: &HostCall<'_>, path: &Path, tip: &str) -> Result<(), String> {
    // The worktree door takes no path whose parent is missing.
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("{} was not made: {e}", parent.display()))?;
    }
    let text = path.to_string_lossy().into_owned();
    run_host(&[
        "worktree", "create", &text, "--detach", "--base", tip, "--json",
    ])
    .map_err(|why| format!("fgos worktree create: {why}"))?;
    let materialized = (|| {
        let (driver, repo) = fgos_git::GitDriver::open_at(path)
            .map_err(|e| format!("git did not run: {e:?}"))?
            .ok_or_else(|| "the check checkout is not a git repository".to_string())?;
        driver
            .materialize_committed_state(&repo, vec![], tip)
            .map_err(|e| format!("the committed .fgos was not written: {e:?}"))
    })();
    materialized
        .map(|_| ())
        .map_err(|why| match remove_check_checkout(run_host, path, tip) {
            Ok(()) => why,
            Err(removed) => format!(
                "{why}; the checkout at {} was not removed: {removed}",
                path.display()
            ),
        })
}

/// Removes one check checkout through the worktree door's own remove verb, so its guards run. `tip` is the commit
/// the checkout was made at.
pub fn remove_check_checkout(
    run_host: &HostCall<'_>,
    path: &Path,
    tip: &str,
) -> Result<(), String> {
    let text = path.to_string_lossy().into_owned();
    run_host(&[
        "worktree",
        "remove",
        &text,
        "--delivered-to",
        tip,
        "--discard-ignored",
        "--json",
    ])
    .map_err(|why| format!("fgos worktree remove: {why}"))
}

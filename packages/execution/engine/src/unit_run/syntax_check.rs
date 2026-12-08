//! A round that wrote JavaScript the parser rejects does not settle `pass`: the runner would commit it.
//!
//! `node --check` runs on every `.mjs`, `.js` and `.cjs` file a round is about to commit, through the same bounded
//! spawn door the verify command uses. A parse failure, or a `node` that cannot run, is a refusal that names the
//! file and the first error line; it is never read as a pass.

use std::path::Path;
use std::time::Duration;

use fgos_process::spawn::{run_bounded, Outcome};
use serde_json::{json, Value};

const CHECK_TIMEOUT: Duration = Duration::from_secs(30);

fn is_script(path: &str) -> bool {
    [".mjs", ".js", ".cjs"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

/// The first line of `node --check` output that names the error, not the file position or the source excerpt.
fn first_error_line(stderr: &str) -> String {
    stderr
        .lines()
        .find(|line| line.contains("Error"))
        .or_else(|| stderr.lines().find(|line| !line.trim().is_empty()))
        .unwrap_or("node --check exited non-zero")
        .trim()
        .to_string()
}

/// The refusal for the first script among `paths` (relative to `worktree`) that does not parse, or `None` when
/// every one parses. A file that no longer exists was deleted by the round and has nothing to check.
pub fn unparsable_write(worktree: &Path, paths: &[String]) -> Option<Value> {
    let env: Vec<(String, String)> = std::env::var("PATH")
        .map(|path| vec![("PATH".to_string(), path)])
        .unwrap_or_default();
    for path in paths.iter().filter(|p| is_script(p)) {
        // Skip absent paths, directories and symlinks: git commits a symlink's target string, not its target file.
        let Ok(meta) = std::fs::symlink_metadata(worktree.join(path)) else {
            continue;
        };
        if !meta.file_type().is_file() {
            continue;
        }
        let ran = run_bounded(
            "node",
            ["--check", "--", path.as_str()],
            &env,
            Some(worktree),
            None,
            CHECK_TIMEOUT,
        );
        let (reason, detail) = match ran {
            Ok(Outcome::Exited(out)) if out.status.success() => continue,
            Ok(Outcome::Exited(out)) => (
                "writes-unparsable",
                format!(
                    "{path}: {}",
                    first_error_line(&String::from_utf8_lossy(&out.stderr))
                ),
            ),
            Ok(Outcome::TimedOut { .. }) => (
                "writes-unchecked",
                format!(
                    "{path}: node --check did not end within {}s",
                    CHECK_TIMEOUT.as_secs()
                ),
            ),
            Err(error) => (
                "writes-unchecked",
                format!(
                    "{path}: node could not run on the runner's PATH ({error}); the write was not checked"
                ),
            ),
        };
        return Some(json!({ "reason": reason, "detail": detail }));
    }
    None
}

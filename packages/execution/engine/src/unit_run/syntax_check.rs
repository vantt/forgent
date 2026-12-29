//! A round that wrote JavaScript the parser rejects does not settle `pass`: the runner would commit it.
//!
//! `node --check` runs on every `.mjs`, `.js` and `.cjs` file a round is about to commit, through the same bounded
//! spawn door the verify command uses. A parse failure is a refusal (`writes-unparsable`) that names the file and the
//! first error line. A `node` that cannot run, or a check that times out, is `writes-unchecked`: the runner's own
//! failure, not a verdict on the write, so the caller settles it as infrastructure. Neither is read as a pass.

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

/// The `reason` of a gate that the runner could not decide, as opposed to a write that does not parse.
pub const UNCHECKED: &str = "writes-unchecked";

/// The gate (`reason`, `detail`) for the first script among `paths` (relative to `worktree`) that does not parse
/// or could not be checked with `node` found on `search_path`, or `None` when every one parses. A file that no longer
/// exists was deleted by the round and has nothing to check.
pub fn unparsable_write(
    worktree: &Path,
    paths: &[String],
    search_path: Option<&str>,
) -> Option<Value> {
    let mut env: Vec<(String, String)> = search_path
        .map(|dirs| vec![("PATH".to_string(), dirs.to_string())])
        .unwrap_or_default();
    // A Windows process cannot start without its system directory in the environment (node aborts while it
    // initialises), so the one variable that names it is kept with the narrowed search path.
    if cfg!(windows) && !env.is_empty() {
        if let Ok(system_root) = std::env::var("SystemRoot") {
            env.push(("SystemRoot".to_string(), system_root));
        }
    }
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
                UNCHECKED,
                format!(
                    "{path}: node --check did not end within {}s",
                    CHECK_TIMEOUT.as_secs()
                ),
            ),
            Err(error) => (
                UNCHECKED,
                format!(
                    "{path}: node could not run on the runner's PATH ({error}); the write was not checked"
                ),
            ),
        };
        return Some(json!({ "reason": reason, "detail": detail }));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_with(name: &str, source: &str) -> std::path::PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-syntax-check-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), source).unwrap();
        dir
    }

    #[test]
    fn a_script_node_cannot_check_is_unchecked_while_a_parse_failure_stays_unparsable() {
        let ok = tree_with("ok.mjs", "export const a = 1;\n");
        // No `node` can be found: the gate is `writes-unchecked` and names the file. The search path is a real
        // directory that holds none. Windows starts a program it cannot find on that path from the parent's own
        // search, so a missing `node` cannot be staged there.
        #[cfg(unix)]
        {
            let none = ok.to_string_lossy().into_owned();
            let gate =
                unparsable_write(&ok, &["ok.mjs".into()], Some(&none)).expect("unchecked gate");
            assert_eq!(gate["reason"], UNCHECKED, "{gate:#}");
            assert!(
                gate["detail"].as_str().unwrap().starts_with("ok.mjs: "),
                "{gate:#}"
            );
        }

        // With `node` on the real PATH a parse failure is `writes-unparsable`, a good script passes.
        let real = std::env::var("PATH").ok();
        let bad = tree_with("bad.mjs", "export const a = ;\n");
        let gate =
            unparsable_write(&bad, &["bad.mjs".into()], real.as_deref()).expect("parse gate");
        assert_eq!(gate["reason"], "writes-unparsable", "{gate:#}");
        assert!(unparsable_write(&ok, &["ok.mjs".into()], real.as_deref()).is_none());
        let _ = (std::fs::remove_dir_all(ok), std::fs::remove_dir_all(bad));
    }
}

//! How the active release reads a check, copied from it unchanged: the failing names out of a check's log, and the
//! test count out of its report. A new runner and a new report must still be read right by these.
#![allow(dead_code)]

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    Unreported,
    Ran(u64),
    Invalid(String),
}

/// The most failing test names a red check carries.
pub const MAX_FAILING_TESTS: usize = 20;
/// The longest a failing test name is kept.
const MAX_TEST_NAME_CHARS: usize = 200;

/// The names of the tests a check's output reports failed, in first-seen order and without repeats, at most
/// [`MAX_FAILING_TESTS`]: `not ok <n> - <name>` lines (node TAP) and `test <name> ... FAILED` lines (cargo). A
/// `not ok` line the runner marks `# TODO` or `# SKIP` is not a failure. Read line by line; an unreadable line
/// ends the read.
///
/// Between a `running <n> test(s)` line and the next `test result:` line the output is cargo's, where a `not ok`
/// line that no `---` block follows is something a test's child printed, and is not named. A line with its block is
/// named wherever it stands, so the reader errs towards a false red. The one exception: a real failure line cut off
/// from its block inside cargo output, by another writer of the same log or a runner that prints no block, is lost;
/// [`has_unnamed_failure`] sees that loss where node's summary counts the failures.
pub fn failing_tests(output: impl std::io::BufRead) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    read_failures(output, |_, name| {
        if let Some(name) = name {
            let name: String = name.chars().take(MAX_TEST_NAME_CHARS).collect();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.len() < MAX_FAILING_TESTS
    });
    names
}

/// The one reading of a check's output: calls `on_line` with each line and the failing test it names, if any (see
/// [`failing_tests`]), until it answers `false`.
fn read_failures(
    output: impl std::io::BufRead,
    mut on_line: impl FnMut(&str, Option<&str>) -> bool,
) {
    let mut in_cargo_output = false;
    let mut lines = output.split(b'\n').map_while(Result::ok).peekable();
    while let Some(raw) = lines.next() {
        let raw = String::from_utf8_lossy(&raw);
        let line = raw.trim();
        if is_cargo_run_header(line) {
            in_cargo_output = true;
        } else if line.starts_with("test result:") {
            in_cargo_output = false;
        }
        let name = if let Some(rest) = line.strip_prefix("not ok ") {
            let bare = !lines.peek().is_some_and(|next| next.trim_ascii() == b"---");
            let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
            rest.strip_prefix(" - ")
                .filter(|_| !(in_cargo_output && bare))
                .and_then(|tail| {
                    let mut parts = tail.split(" # ");
                    let name = parts.next().unwrap_or(tail);
                    let excused = parts.any(|directive| {
                        let directive = directive.trim_start().to_ascii_uppercase();
                        directive.starts_with("TODO") || directive.starts_with("SKIP")
                    });
                    (!excused).then_some(name)
                })
        } else {
            line.strip_prefix("test ")
                .and_then(|rest| rest.strip_suffix(" ... FAILED"))
        };
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        if !on_line(raw.trim_end(), name) {
            break;
        }
    }
}

/// A check prints a line starting with this, followed by the part's name, when a part of it failed and it can name no
/// failing test for that part. Such a red is never compared with the branch point, so it can never read as trunk red.
pub const UNNAMED_FAILURE_LINE: &str = "check failure without test names:";

/// Whether a red check's output says that some part of the failure names no test, so that [`failing_tests`] is not
/// the whole of it: a [`UNNAMED_FAILURE_LINE`], a cargo compile, build-script or manifest error, a process cargo reports as killed by a
/// signal, more failures counted by the `test result:` lines than `test ... FAILED` lines, more failures counted by
/// node's `# fail` and `# cancelled` summary lines (all runs in the log together) than named `not ok` lines of tests
/// (a failure line lost from its block), more failed cargo targets
/// than failed `test result:` lines, or a failed target that no closing
/// `N target(s) failed` line counts: cargo stopped there (it runs without `--no-fail-fast`), so later targets did not
/// run. A line a test merely echoed counts too: this errs
/// towards a false red.
pub fn has_unnamed_failure(output: impl std::io::BufRead) -> bool {
    let (mut failed_targets, mut failed_results, mut closed_targets) = (0usize, 0usize, 0usize);
    let (mut counted_failures, mut named_failures) = (0usize, 0usize);
    // Node's TAP: the failures its summaries count, the `not ok` lines named for them, and whether the last result
    // line was one of those (a suite's is taken back: node counts no suite).
    let (mut node_counted, mut node_named, mut last_named) = (0usize, 0usize, false);
    let mut unnamed = false;
    read_failures(output, |raw, name| {
        // A summary stands at the line's start; a quoted or echoed one inside a block is indented.
        if let Some(count) = raw
            .strip_prefix("# fail ")
            .or_else(|| raw.strip_prefix("# cancelled "))
        {
            node_counted += count.parse::<usize>().unwrap_or(0);
        }
        let line = raw.trim_start();
        if line.starts_with("not ok ") {
            last_named = name.is_some();
            node_named += usize::from(last_named);
        } else if line.starts_with("ok ") {
            last_named = false;
        } else if line == "type: 'suite'" && std::mem::take(&mut last_named) {
            node_named -= 1;
        }
        if [
            UNNAMED_FAILURE_LINE,
            "error: could not compile ",
            "error: failed to run custom build command ",
            "error: failed to load manifest ",
            "error: failed to parse manifest ",
        ]
        .iter()
        .any(|start| line.starts_with(start))
            || (line.starts_with("process didn't exit successfully: ")
                && line.contains("(signal: "))
        {
            unnamed = true;
            return false;
        }
        if ["error: test failed, ", "error: doctest failed, "]
            .iter()
            .any(|start| line.starts_with(start))
        {
            failed_targets += 1;
        } else if line.starts_with("test result: FAILED") {
            failed_results += 1;
            counted_failures += line
                .split(';')
                .find_map(|part| part.trim().strip_suffix(" failed"))
                .and_then(|count| count.rsplit(' ').next()?.parse::<usize>().ok())
                .unwrap_or(0);
        } else if line.starts_with("test ") && line.ends_with(" ... FAILED") {
            named_failures += 1;
        } else if let Some(count) = line.strip_prefix("error: ").and_then(|rest| {
            rest.strip_suffix(" target failed:")
                .or_else(|| rest.strip_suffix(" targets failed:"))
        }) {
            closed_targets += count.parse::<usize>().unwrap_or(0);
        }
        true
    });
    unnamed
        || failed_targets > failed_results
        || failed_targets > closed_targets
        || counted_failures > named_failures
        || node_counted > node_named
}

/// Whether `line` is the `running <n> test(s)` line a cargo test binary starts its output with.
fn is_cargo_run_header(line: &str) -> bool {
    line.strip_prefix("running ")
        .and_then(|rest| {
            rest.strip_suffix(" tests")
                .or_else(|| rest.strip_suffix(" test"))
        })
        .is_some_and(|count| count.parse::<u64>().is_ok())
}

pub fn read_report(path: &Path) -> Report {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Report::Unreported,
        Err(error) => return Report::Invalid(error.to_string()),
    };
    let mut total = None;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let count = serde_json::from_str::<serde_json::Value>(line)
            .ok()
            .and_then(|v| v.get("testsRun").and_then(serde_json::Value::as_u64));
        let Some(count) = count else {
            return Report::Invalid(line.chars().take(200).collect());
        };
        total = Some(total.unwrap_or(0u64).saturating_add(count));
    }
    total.map_or(Report::Unreported, Report::Ran)
}

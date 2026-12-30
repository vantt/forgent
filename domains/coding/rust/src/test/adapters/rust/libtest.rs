//! `cargo test`'s own output as a JUnit report per test binary: cargo announces each binary on stderr, libtest
//! prints its tests and a summary on stdout, in the same order. A summary its lines do not add up to, or a binary
//! without one, is a failure without a name.

use crate::test::outcome::Status;
use std::collections::BTreeSet;
use std::path::Path;

/// What one announced binary printed.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Suite {
    pub id: String,
    pub cases: Vec<(String, Status)>,
    /// Why the names and the summary do not add up.
    pub broken: Option<&'static str>,
    /// What the summary says the binary took.
    pub millis: Option<u64>,
}

/// The line without the colour codes cargo writes when told to.
fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The ids of the binaries cargo announced, in order. `id_of` answers by the executable's file name: `Some(None)`
/// for a target that prints no libtest lines, `None` for a file it does not know (kept as `?<file>`).
pub(super) fn announced(
    stderr: &str,
    id_of: &dyn Fn(&str) -> Option<Option<String>>,
) -> Vec<String> {
    let mut out = Vec::new();
    for line in stderr.lines().map(plain) {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix("Running ") {
            let Some((_, path)) = rest.strip_suffix(')').and_then(|r| r.rsplit_once('(')) else {
                continue;
            };
            let file = Path::new(path).file_name().unwrap_or_default();
            let file = file.to_string_lossy();
            match id_of(&file) {
                Some(Some(id)) => out.push(id),
                Some(None) => {}
                None => out.push(format!("?{file}")),
            }
        } else if let Some(name) = line.strip_prefix("Doc-tests ") {
            out.push(format!("{}::doc", name.trim().replace('_', "-")));
        }
    }
    out
}

fn verdict(word: &str) -> Option<Status> {
    match word {
        "ok" => Some(Status::Passed),
        "FAILED" => Some(Status::Failed),
        w if w == "ignored" || w.starts_with("ignored,") => Some(Status::Skipped),
        _ => None,
    }
}

/// The count `what` of a summary line.
fn count(summary: &str, what: &str) -> usize {
    summary
        .split([';', '.'])
        .find_map(|part| part.trim().strip_suffix(what)?.trim().parse().ok())
        .unwrap_or(0)
}

type Block = (Vec<(String, Status)>, Option<&'static str>, Option<u64>);

/// The time of a summary line, `finished in 1.23s`.
fn finished_in(summary: &str) -> Option<u64> {
    let (_, time) = summary.rsplit_once("finished in ")?;
    let seconds: f64 = time.trim().strip_suffix('s')?.parse().ok()?;
    Some((seconds * 1000.0).round() as u64)
}

/// One block per `test result:` line.
fn blocks(stdout: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut cases: Vec<(String, Status)> = Vec::new();
    let mut open: Option<String> = None;
    let mut in_failures = false;
    let mut running = false;
    for line in stdout.lines() {
        if let Some(summary) = line.strip_prefix("test result:") {
            let of = |status| cases.iter().filter(|(_, s)| *s == status).count();
            let names: BTreeSet<&String> = cases.iter().map(|(n, _)| n).collect();
            let adds_up = of(Status::Passed) == count(summary, " passed")
                && of(Status::Failed) == count(summary, " failed")
                && of(Status::Skipped) == count(summary, " ignored")
                && names.len() == cases.len();
            let broken = (!adds_up).then_some("the test lines do not add up to the summary");
            out.push((std::mem::take(&mut cases), broken, finished_in(summary)));
            (open, in_failures, running) = (None, false, false);
        } else if !in_failures && starts_a_binary(line) {
            // The one before ended without its summary; its tests are not this one's.
            if running {
                out.push((std::mem::take(&mut cases), Some(NO_SUMMARY), None));
                open = None;
            }
            running = true;
        } else if line == "failures:" {
            // Captured output of the failed tests follows; it is not libtest's own.
            in_failures = true;
        } else if in_failures {
            continue;
        } else if let Some(rest) = line.strip_prefix("test ") {
            let Some((name, tail)) = rest.split_once(" ... ") else {
                continue;
            };
            match verdict(tail.trim_end()) {
                Some(status) => cases.push((name.to_owned(), status)),
                // Something printed between the name and the verdict.
                None => open = Some(name.to_owned()),
            }
        } else if open.is_some() {
            let status = ["ok", "FAILED"]
                .iter()
                .find(|word| line.ends_with(**word))
                .and_then(|word| verdict(word));
            if let Some(status) = status {
                cases.extend(open.take().map(|name| (name, status)));
            }
        }
    }
    if running {
        out.push((cases, Some(NO_SUMMARY), None));
    }
    out
}

const NO_SUMMARY: &str = "the binary printed no summary";

/// Whether `line` is libtest's `running N tests`.
fn starts_a_binary(line: &str) -> bool {
    line.strip_prefix("running ")
        .and_then(|rest| {
            rest.strip_suffix(" tests")
                .or_else(|| rest.strip_suffix(" test"))
        })
        .is_some_and(|n| n.parse::<u64>().is_ok())
}

/// Each announced binary with its block, in order.
pub(super) fn suites(announced: Vec<String>, stdout: &str) -> Vec<Suite> {
    let mut printed = blocks(stdout).into_iter();
    let mut out: Vec<Suite> = announced
        .into_iter()
        .map(|id| match printed.next() {
            Some((cases, broken, millis)) => Suite {
                id,
                cases,
                broken,
                millis,
            },
            None => Suite {
                id,
                cases: Vec::new(),
                broken: Some(NO_SUMMARY),
                millis: None,
            },
        })
        .collect();
    if printed.next().is_some() {
        out.push(Suite {
            id: "?".to_owned(),
            cases: Vec::new(),
            broken: Some("there are more summaries than binaries"),
            millis: None,
        });
    }
    out
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(super) fn junit(suites: &[Suite]) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites>\n");
    for suite in suites {
        let id = escaped(&suite.id);
        out.push_str(&format!("<testsuite name=\"{id}\">\n"));
        for (name, status) in &suite.cases {
            let body = match status {
                Status::Failed => "<failure/>",
                Status::Skipped => "<skipped/>",
                Status::Passed | Status::Flaky => "",
            };
            let name = escaped(name);
            out.push_str(&format!(
                "<testcase name=\"{name}\" classname=\"{id}\">{body}</testcase>\n"
            ));
        }
        out.push_str("</testsuite>\n");
    }
    out.push_str("</testsuites>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_output_reads_into_one_suite_per_binary_and_a_count_that_does_not_add_up_is_broken() {
        let stderr = "     Running unittests src/lib.rs (target/debug/deps/one-1a)\n     \
                      \u{1b}[1m\u{1b}[32mRunning\u{1b}[0m tests/all.rs (target/debug/deps/all-2b)\n   \
                      Doc-tests one_two\n";
        let id_of = |file: &str| match file {
            "one-1a" => Some(Some("one".to_owned())),
            "all-2b" => Some(Some("one::all".to_owned())),
            _ => None,
        };
        let stdout = "test a ... ok\ntest b ... child says\nok\ntest c ... ignored, slow\n\
                      test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured;\n\
                      test d ... FAILED\n\nfailures:\n\ntest forged ... ok\n\nfailures:\n    d\n\n\
                      test result: FAILED. 0 passed; 1 failed; 0 ignored;\n\
                      test e ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;\n";
        let got = suites(announced(stderr, &id_of), stdout);
        let shape: Vec<(&str, usize, bool)> = got
            .iter()
            .map(|s| (s.id.as_str(), s.cases.len(), s.broken.is_some()))
            .collect();
        assert_eq!(
            shape,
            [
                ("one", 3, false),
                ("one::all", 1, false),
                ("one-two::doc", 1, true)
            ]
        );
        let read = crate::test::junit::read(&junit(&got)).unwrap();
        assert_eq!((read.ran, read.failed), (4, vec!["d".to_owned()]));
        let short = suites(vec!["x".to_owned()], "");
        assert_eq!(short[0].broken, Some("the binary printed no summary"));
    }

    #[test]
    fn a_binary_that_died_keeps_its_slot_and_the_next_one_its_tests() {
        let stdout = "\nrunning 2 tests\ntest a ... ok\n\nrunning 1 test\ntest b ... ok\n\
                      test result: ok. 1 passed; 0 failed; 0 ignored;\n";
        let got = suites(vec!["dead".to_owned(), "alive".to_owned()], stdout);
        assert_eq!(got.len(), 2);
        assert_eq!(
            (got[0].id.as_str(), got[0].broken.is_some()),
            ("dead", true)
        );
        assert_eq!(got[1].cases, [("b".to_owned(), Status::Passed)]);
        assert_eq!(got[1].broken, None);
    }
}

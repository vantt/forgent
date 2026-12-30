//! What a run of the Node runner says of its tests: its JUnit file where the tree's runner writes one, else the list
//! of failed files an older runner writes. A red with no test name is never dropped: it stays a failure without a
//! name, and no rerun clears it.

use super::ID as NODE_SIDE;
use crate::test::adapter::{RunRequest, UnnamedFailure};
use crate::test::junit;
use crate::test::outcome::{Status, TestResult};
use std::path::Path;

/// What one run said.
pub(super) struct Said {
    /// The run's exit code, red when the report contradicts a green one.
    pub(super) status: i32,
    pub(super) results: Vec<TestResult>,
    pub(super) unnamed: Vec<UnnamedFailure>,
    /// The files with a failing test or a failure as a whole, sorted.
    pub(super) failed_files: Vec<String>,
    /// The results are not the full list of what ran.
    pub(super) partial: bool,
    /// The runner wrote a JUnit file.
    junit: bool,
}

impl Said {
    fn unnamed_of(&mut self, unit: Option<&str>, why: &str) {
        self.unnamed.push(UnnamedFailure {
            unit: unit.map(str::to_owned),
            why: why.to_owned(),
        });
    }

    /// Whether running the failed files again could turn the run green. With only a list of files every red is
    /// without a name, and one that passes the second time is flaky.
    pub(super) fn may_rerun(&self) -> bool {
        !self.junit || self.unnamed.is_empty()
    }

    /// Takes the green second run of the failed files: every test that failed is flaky, and the run green, when the
    /// report of that run shows each of them passing. With no report at all the green exit is all there is.
    pub(super) fn passed_again(&mut self, xml: &Path, request: &RunRequest<'_>) -> bool {
        if self.junit {
            let again = read(
                xml,
                Path::new(""),
                0,
                request.root,
                request.units.unwrap_or(request.listed),
            );
            let passed = |test| {
                again
                    .results
                    .iter()
                    .any(|r| r.test == test && r.status == Status::Passed)
            };
            let all = again.status == 0
                && self
                    .results
                    .iter()
                    .filter(|r| r.status == Status::Failed)
                    .all(|r| passed(r.test.clone()));
            if !all {
                return false;
            }
            for result in &mut self.results {
                if result.status == Status::Failed {
                    result.status = Status::Flaky;
                }
            }
        }
        self.status = 0;
        true
    }
}

/// The test files among `known` that the runner named as failed in its list, repo-relative.
pub(crate) fn read_failed(log: &Path, root: &Path, known: &[String]) -> Vec<String> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let mut failed: Vec<String> = text
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            Path::new(line)
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| line.to_owned())
        })
        .filter(|rel| known.contains(rel))
        .collect();
    failed.sort();
    failed.dedup();
    failed
}

/// What the run that exited `code` said, from the JUnit file `xml`, else from the failed-files list `log`.
pub(super) fn read(xml: &Path, log: &Path, code: i32, root: &Path, ran_files: &[String]) -> Said {
    let mut said = Said {
        status: code,
        results: Vec::new(),
        unnamed: Vec::new(),
        failed_files: read_failed(log, root, ran_files),
        partial: true,
        junit: false,
    };
    let text = std::fs::read_to_string(xml).ok();
    let report = text.as_deref().and_then(|text| {
        // A file cut between two tags would still read as a shorter report.
        text.trim_end()
            .ends_with("</testsuites>")
            .then(|| junit::read(text))
            .flatten()
    });
    let Some(report) = report else {
        // A runner that writes no file is an older one; a file that does not read is a red.
        if text.is_some() {
            said.status = code.max(1);
            said.unnamed_of(None, "the JUnit file is cut");
        }
        said.junit = text.is_some();
        if said.status != 0 {
            let red = said.failed_files.clone();
            if red.is_empty() {
                said.unnamed_of(None, "red without a failing file");
            }
            for file in red {
                said.unnamed_of(Some(&file), "the runner names the file only");
            }
        }
        return said;
    };
    said.junit = true;
    let mut failed = Vec::new();
    for case in report.cases {
        let status = match (case.failed, case.skipped) {
            (true, _) => Status::Failed,
            (_, true) => Status::Skipped,
            _ => Status::Passed,
        };
        if case.failed {
            failed.push(case.suite.clone());
            // A case named as its file is the file itself: a load error, an exit, a kill, a hook of the file.
            if case.name == case.suite {
                said.unnamed_of(Some(&case.suite), "the file failed or stopped as a whole");
                continue;
            }
            if !ran_files.contains(&case.suite) {
                said.unnamed_of(None, "a failing test of a file that was not run");
            }
        }
        said.results.push(TestResult::new(
            NODE_SIDE,
            &case.suite,
            "",
            &case.name,
            status,
        ));
    }
    failed.retain(|file| ran_files.contains(file));
    failed.append(&mut said.failed_files);
    failed.sort();
    failed.dedup();
    said.failed_files = failed;
    let red = report_is_red(&said);
    if code == 0 && red {
        said.status = 1;
        said.unnamed_of(None, "the runner exited 0 over a report with failures");
    } else if code != 0 && code != 1 {
        said.unnamed_of(
            None,
            "a guard of the runner or a signal, not only failing tests",
        );
    } else if code == 1 && !red {
        said.unnamed_of(None, "red without a failing test");
    }
    // A run that a guard or a signal ended may not have reached every file.
    said.partial = code != 0 && code != 1;
    said
}

fn report_is_red(said: &Said) -> bool {
    said.results.iter().any(|r| r.status == Status::Failed)
        || said.unnamed.iter().any(|u| u.unit.is_some())
}

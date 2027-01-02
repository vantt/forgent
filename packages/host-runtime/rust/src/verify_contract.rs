//! The contract between the harness and the project's verify command, whatever language the project uses. The
//! harness gives the command the branch point, the changed files and a report file in its environment; the command
//! answers pass or fail with its exit code and says how many tests ran by appending `{"testsRun": <n>}` lines to
//! the report. A reported total of zero is never green.
//!
//! A line may name tests beside its count ([`CheckReport`]):
//! `{"testsRun":<n>,"failing":[..],"flaky":[..],"deferred":[..],"skipped":[..],"missing":[..],"namesAreWholeFailure":<bool>,"missingJudged":<bool>}`,
//! each list holding [`TestIdentity`] objects. A line that holds only `testsRun` names nothing.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

/// The commit the work branched from the trunk at; empty when the harness cannot tell.
pub const BASE_ENV: &str = "FGOS_VERIFY_BASE";
/// A file naming every path changed since the branch point, committed or not, one per line.
pub const CHANGED_FILES_ENV: &str = "FGOS_VERIFY_CHANGED_FILES";
/// The file the command appends its report lines to, with or without test names.
pub const REPORT_ENV: &str = "FGOS_VERIFY_REPORT";
/// What this verify proves: [`UNIT_SCOPE`] one unit of a plan, [`BRANCH_SCOPE`] a branch before it lands. Absent:
/// a release or a run that certifies the trunk.
pub const SCOPE_ENV: &str = "FGOS_VERIFY_SCOPE";
/// The value of [`SCOPE_ENV`] a unit's verify carries. A runner that queues heavy runs does not take the machine
/// alone for a run that carries either scope.
pub const UNIT_SCOPE: &str = "unit";
/// The value of [`SCOPE_ENV`] the checks of a branch verify carry.
pub const BRANCH_SCOPE: &str = "branch";
/// The moment this verify runs at (`after-unit`, `after-phase`, `before-land`, `before-release` or a project's own).
/// [`SCOPE_ENV`] is still set beside it: a supervisor or runner of another release reads only that.
pub const MOMENT_ENV: &str = "FGOS_VERIFY_MOMENT";
/// The moment a unit's verify carries.
pub const AFTER_UNIT_MOMENT: &str = "after-unit";
/// The progress file a run that has to wait names what it waits for in; absent outside a ticket.
pub const WAIT_FILE_ENV: &str = "FGOS_VERIFY_WAIT_FILE";
/// Every name above: a harness drops inherited values, a runner keeps them from the tests it starts.
pub const ENV_NAMES: [&str; 6] = [
    BASE_ENV,
    CHANGED_FILES_ENV,
    REPORT_ENV,
    SCOPE_ENV,
    MOMENT_ENV,
    WAIT_FILE_ENV,
];

/// One test, named the same way by every runner and in every run.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TestIdentity {
    /// The adapter that owns the test.
    pub adapter: String,
    /// The unit of choice the test belongs to, as that adapter names it.
    pub suite: String,
    /// The group inside the suite; empty when the runner names none.
    pub classname: String,
    /// The test's full name inside its group.
    pub name: String,
}

/// The tests a report names, by what happened to them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TestNames {
    pub failing: Vec<TestIdentity>,
    pub flaky: Vec<TestIdentity>,
    pub deferred: Vec<TestIdentity>,
    pub skipped: Vec<TestIdentity>,
    pub missing: Vec<TestIdentity>,
}

impl TestNames {
    fn lists_mut(&mut self) -> [&mut Vec<TestIdentity>; 5] {
        [
            &mut self.failing,
            &mut self.flaky,
            &mut self.deferred,
            &mut self.skipped,
            &mut self.missing,
        ]
    }
}

/// One line of a report, and also the sum of its lines.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckReport {
    pub tests_run: u64,
    #[serde(flatten)]
    pub names: TestNames,
    /// Whether the names are the whole failure: the run is green, or every red of it has a name. It says nothing about
    /// `missing`. False when a line does not say.
    #[serde(default)]
    pub names_are_whole_failure: bool,
    /// Whether what is missing is known: the run compared its results with a full list of tests. While false, an
    /// empty `missing` does not say that nothing is missing. False when a line does not say.
    #[serde(default)]
    pub missing_judged: bool,
}

/// What a report says, names included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckRead {
    /// The command wrote no line.
    Unreported,
    /// Its lines added up: counts summed, lists joined with each identity once, and each of the two flags true only
    /// when every line says so.
    Reported(CheckReport),
    /// A line that cannot be read, or that names one test twice in one list. Never green.
    Invalid(String),
}

/// What a report says about how many tests ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// The command reported no count.
    Unreported,
    /// The sum of its counts.
    Ran(u64),
    /// A report [`CheckRead::Invalid`] refuses.
    Invalid(String),
}

fn append_line(path: &Path, line: &str) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    // One write, so the lines of runners that append at once do not mix.
    file.write_all(format!("{line}\n").as_bytes())
}

/// Appends one count to the report at `path`, so that several runners of one command add up.
pub fn append_tests_run(path: &Path, tests_run: u64) -> std::io::Result<()> {
    append_line(path, &format!("{{\"testsRun\":{tests_run}}}"))
}

/// Appends one count and its test names to the report at `path`.
pub fn append_check_report(path: &Path, report: &CheckReport) -> std::io::Result<()> {
    append_line(path, &serde_json::to_string(report)?)
}

/// One line; `None` when it cannot be read or a list names a test twice.
fn read_line(line: &str) -> Option<CheckReport> {
    let mut report: CheckReport = serde_json::from_str(line).ok()?;
    let once =
        |list: &mut Vec<TestIdentity>| list.iter().collect::<BTreeSet<_>>().len() == list.len();
    let unique = report.names.lists_mut().into_iter().all(once);
    unique.then_some(report)
}

/// Reads the report at `path` with its names; an absent or empty one is [`CheckRead::Unreported`].
pub fn read_check_report(path: &Path) -> CheckRead {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return CheckRead::Unreported,
        Err(error) => return CheckRead::Invalid(error.to_string()),
    };
    let mut total: Option<CheckReport> = None;
    let mut seen: [BTreeSet<TestIdentity>; 5] = Default::default();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Some(mut report) = read_line(line) else {
            return CheckRead::Invalid(line.chars().take(200).collect());
        };
        for (list, seen) in report.names.lists_mut().into_iter().zip(&mut seen) {
            list.retain(|test| seen.insert(test.clone()));
        }
        let Some(sum) = &mut total else {
            total = Some(report);
            continue;
        };
        sum.tests_run = sum.tests_run.saturating_add(report.tests_run);
        sum.names_are_whole_failure &= report.names_are_whole_failure;
        sum.missing_judged &= report.missing_judged;
        for (into, from) in sum
            .names
            .lists_mut()
            .into_iter()
            .zip(report.names.lists_mut())
        {
            into.append(from);
        }
    }
    total.map_or(CheckRead::Unreported, CheckRead::Reported)
}

/// Reads the count of the report at `path`; an absent or empty one is [`Report::Unreported`].
pub fn read_report(path: &Path) -> Report {
    match read_check_report(path) {
        CheckRead::Unreported => Report::Unreported,
        CheckRead::Reported(report) => Report::Ran(report.tests_run),
        CheckRead::Invalid(why) => Report::Invalid(why),
    }
}

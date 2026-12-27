//! The contract between the harness and the project's verify command, whatever language the project uses. The
//! harness gives the command the branch point, the changed files and a report file in its environment; the command
//! answers pass or fail with its exit code and says how many tests ran by appending `{"testsRun": <n>}` lines to
//! the report. A reported total of zero is never green.

use std::io::Write;
use std::path::Path;

/// The commit the work branched from the trunk at; empty when the harness cannot tell.
pub const BASE_ENV: &str = "FGOS_VERIFY_BASE";
/// A file naming every path changed since the branch point, committed or not, one per line.
pub const CHANGED_FILES_ENV: &str = "FGOS_VERIFY_CHANGED_FILES";
/// The file the command appends its `{"testsRun": <n>}` lines to.
pub const REPORT_ENV: &str = "FGOS_VERIFY_REPORT";
/// What this verify proves: [`UNIT_SCOPE`] one unit of a plan, [`BRANCH_SCOPE`] a branch before it lands. Absent:
/// a release or a run that certifies the trunk.
pub const SCOPE_ENV: &str = "FGOS_VERIFY_SCOPE";
/// The value of [`SCOPE_ENV`] a unit's verify carries. A runner that queues heavy runs does not take the machine
/// alone for a run that carries either scope.
pub const UNIT_SCOPE: &str = "unit";
/// The value of [`SCOPE_ENV`] the checks of a branch verify carry.
pub const BRANCH_SCOPE: &str = "branch";
/// The progress file a run that has to wait names what it waits for in; absent outside a ticket.
pub const WAIT_FILE_ENV: &str = "FGOS_VERIFY_WAIT_FILE";
/// Every name above: a harness drops inherited values, a runner keeps them from the tests it starts.
pub const ENV_NAMES: [&str; 5] = [
    BASE_ENV,
    CHANGED_FILES_ENV,
    REPORT_ENV,
    SCOPE_ENV,
    WAIT_FILE_ENV,
];

/// What a report says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// The command reported no count.
    Unreported,
    /// The sum of its counts.
    Ran(u64),
    /// A line that is not a count.
    Invalid(String),
}

/// Appends one count to the report at `path`, so that several runners of one command add up.
pub fn append_tests_run(path: &Path, tests_run: u64) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{{\"testsRun\":{tests_run}}}")
}

/// Reads the report at `path`; an absent or empty one is [`Report::Unreported`].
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

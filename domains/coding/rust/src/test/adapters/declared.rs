//! The adapter a project declares under `verify.tests.adapters.<name>`: its `list` command prints the tests, one per
//! line, and its `run` command runs them and writes a JUnit file. A line is the `name` of a test case in that file,
//! and each test is a unit of its own. Both commands run with no shell, in the checkout.
//!
//! In a word of `run`, `{report}` is the JUnit path and `{parallel}` the number of tests at once; the word `{tests}`
//! becomes the chosen tests, one word each, or nothing when every test runs. A command without `{tests}` always runs
//! everything. The declared `inputs` of a test (its own globs and those of `*`) are the complete list of what it
//! depends on; a test with none runs on every change.

use crate::settings::{machine_settings, AdapterSettings, TestSettings};
use crate::test::adapter::{
    Adapter, AffectedUnits, Inputs, Reach, ReachRequest, RunOutcome, RunRequest, Unit,
    UnnamedFailure,
};
use crate::test::junit;
use crate::test::outcome::{Status, TestResult};
use crate::test::run::{ChildSpec, Refusal, QUEUE_HELD_ENV};
use std::cell::OnceCell;
use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

const REPORT: &str = "{report}";
const PARALLEL: &str = "{parallel}";
const TESTS: &str = "{tests}";

/// From this exit status up the command did not end by its own verdict: not executable, not found, or a signal.
const NO_VERDICT: i32 = 126;

pub(crate) struct DeclaredAdapter {
    name: String,
    settings: AdapterSettings,
    /// The names `list` printed, asked once.
    listed: OnceCell<Result<Vec<String>, String>>,
}

impl DeclaredAdapter {
    pub(crate) fn new(name: &str, settings: &AdapterSettings) -> Self {
        DeclaredAdapter {
            name: name.to_owned(),
            settings: settings.clone(),
            listed: OnceCell::new(),
        }
    }

    fn names(&self, root: &Path) -> Result<&[String], String> {
        self.listed
            .get_or_init(|| list_tests(root, self.settings.list.as_deref().unwrap_or_default()))
            .as_deref()
            .map_err(Clone::clone)
    }

    /// The globs `unit` depends on; empty when none are declared for it.
    fn globs(&self, unit: &str) -> Vec<String> {
        [unit, "*"]
            .iter()
            .filter_map(|key| self.settings.inputs.get(*key))
            .flatten()
            .cloned()
            .collect()
    }

    /// Tests at once: the adapter's own setting, else three quarters of the machine's limit.
    fn parallel(&self, root: &Path) -> Result<u64, Refusal> {
        if let Some(parallel) = self.settings.parallel {
            return Ok(parallel);
        }
        let machine = machine_settings(root).map_err(|detail| Refusal {
            code: "settings-invalid",
            detail,
        })?;
        let limit = machine
            .tests_at_once
            .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get() as u64));
        Ok((limit.saturating_mul(3) / 4).max(1))
    }
}

/// What the `list` command prints. A command that fails or names no test gives no list, never an empty one.
fn list_tests(root: &Path, words: &[String]) -> Result<Vec<String>, String> {
    let command_line = words.join(" ");
    let (program, args) = words.split_first().ok_or("no list command is declared")?;
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit());
    fgos_host_runtime::child_env::scrub_host_set(&mut command);
    let output = command
        .output()
        .map_err(|error| format!("the list command could not start: {command_line}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "the list command failed ({}): {command_line}",
            output.status
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| format!("the list command printed bytes that are no text: {command_line}"))?;
    let names: Vec<String> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect();
    if names.is_empty() {
        return Err(format!("the list command printed no test: {command_line}"));
    }
    let mut seen = HashSet::new();
    if let Some(twice) = names.iter().find(|name| !seen.insert(name.as_str())) {
        return Err(format!(
            "the list command printed \"{twice}\" twice: {command_line}"
        ));
    }
    Ok(names)
}

/// Whether the report was written to its end: a cut file must not pass for the tests it still holds.
fn is_whole(xml: &str) -> bool {
    let mut text = xml.trim_end();
    while text.ends_with("-->") {
        let Some(at) = text.rfind("<!--") else { break };
        text = text[..at].trim_end();
    }
    if text.contains("<testsuites") {
        text.ends_with("</testsuites>")
            || (text.ends_with("/>")
                && text
                    .rfind('<')
                    .is_some_and(|at| text[at..].starts_with("<testsuites")))
    } else {
        text.ends_with("</testsuite>") || text.ends_with("/>")
    }
}

/// The words of one run: `run` with its placeholders filled, then the caller's own arguments.
fn words(run: &[String], report: &str, parallel: &str, tests: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for word in run {
        if word == TESTS {
            out.extend(tests.iter().cloned());
        } else {
            out.push(word.replace(REPORT, report).replace(PARALLEL, parallel));
        }
    }
    out
}

impl Adapter for DeclaredAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn list(&self, root: &Path, _settings: &TestSettings) -> Result<Option<Vec<Unit>>, String> {
        Ok(Some(
            self.names(root)?
                .iter()
                .map(|name| Unit {
                    name: name.clone(),
                    tests: None,
                })
                .collect(),
        ))
    }

    /// Every test has a case in the report, so a listed one without a result is missing.
    fn reports_every_unit(&self) -> bool {
        true
    }

    fn inputs(&self, _root: &Path, unit: &str, _settings: &TestSettings) -> Inputs {
        let globs = self.globs(unit);
        if globs.is_empty() {
            Inputs::Unknown
        } else {
            Inputs::Known(globs)
        }
    }

    fn reach(&self, request: &ReachRequest<'_>) -> Reach {
        if self.settings.inputs.is_empty() {
            return Reach::Unknown;
        }
        let Ok(names) = self.names(request.root) else {
            return Reach::Unknown;
        };
        let mut reached: Vec<String> = names
            .iter()
            .filter(|name| {
                let globs = self.globs(name);
                globs.is_empty()
                    || request.paths.iter().any(|path| {
                        // A glob that cannot be judged counts as reached.
                        fgos_write_scope::matches(path.as_bytes(), &globs).unwrap_or(true)
                    })
            })
            .cloned()
            .collect();
        reached.sort();
        Reach::Units {
            why: format!(
                "{} of {} tests: a changed path is in their declared inputs, or they declare none",
                reached.len(),
                names.len()
            ),
            units: Some(AffectedUnits {
                artifacts: Vec::new(),
                tests: reached,
            }),
        }
    }

    fn run(&self, request: &RunRequest<'_>) -> Result<RunOutcome, Refusal> {
        let run = self.settings.run.as_deref().unwrap_or_default();
        let scratch = request.main.join(".fgos/runtime/tmp");
        let _ = std::fs::create_dir_all(&scratch);
        let file: String = self
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let report = scratch.join(format!("test-report-{file}-{}.xml", std::process::id()));
        let _ = std::fs::remove_file(&report);
        let parallel = if run.iter().any(|word| word.contains(PARALLEL)) {
            self.parallel(request.root)?.to_string()
        } else {
            String::new()
        };
        // Narrowed to names that none of the chosen tests has, the run keeps all of them: no word would mean all.
        let chosen = request.units.unwrap_or(request.listed);
        let narrowed: Vec<String> = chosen
            .iter()
            .filter(|name| request.only_tests.contains(name))
            .cloned()
            .collect();
        let tests = if !narrowed.is_empty() {
            narrowed
        } else {
            request.units.map(<[String]>::to_vec).unwrap_or_default()
        };
        let mut args = words(run, &report.to_string_lossy(), &parallel, &tests);
        args.extend(request.rest.iter().cloned());
        let program = if args.is_empty() {
            String::new()
        } else {
            args.remove(0)
        };
        let env = if request.queued {
            vec![(QUEUE_HELD_ENV.to_owned(), "1".to_owned())]
        } else {
            Vec::new()
        };
        let started = Instant::now();
        let code = (request.spawn)(&ChildSpec {
            program,
            args,
            env,
            cwd: request.root.to_path_buf(),
            scrub: true,
            stderr_copy: None,
            stdout_copy: None,
            stdout_to_stderr: false,
        });
        let mut out = RunOutcome {
            status: code,
            seconds: started.elapsed().as_secs_f64(),
            ..RunOutcome::default()
        };
        let read = std::fs::read_to_string(&report)
            .map_err(|_| "the run wrote no report")
            .and_then(|xml| {
                junit::read(&xml)
                    .filter(|_| is_whole(&xml))
                    .ok_or("the report is cut or is no JUnit file")
            });
        let why = match read {
            Ok(read) => {
                out.counts = vec![Some(read.ran)];
                out.junit = Some(report);
                out.results = read
                    .cases
                    .iter()
                    .map(|case| {
                        let status = if case.skipped {
                            Status::Skipped
                        } else if case.failed {
                            Status::Failed
                        } else {
                            Status::Passed
                        };
                        TestResult::new(&self.name, &case.name, &case.suite, &case.name, status)
                    })
                    .collect();
                let red = !read.failed.is_empty();
                if red && code == 0 {
                    out.status = 1;
                }
                if code >= NO_VERDICT {
                    Some(format!("the run ended with status {code}"))
                } else if code != 0 && !red {
                    Some(format!(
                        "the run ended with status {code} and its report names no failing test"
                    ))
                } else {
                    None
                }
            }
            Err(why) => {
                out.counts = vec![None];
                out.partial = true;
                if code == 0 {
                    out.status = 1;
                }
                Some(format!("{why} (status {code})"))
            }
        };
        if let Some(why) = why {
            eprintln!("coding test: {}: {why}", self.name);
            crate::test::run::report_unnamed_failure(&self.name);
            out.unnamed.push(UnnamedFailure { unit: None, why });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_report_written_to_its_end_is_whole() {
        for whole in [
            "<testsuites><testsuite></testsuite></testsuites>\n",
            "<testsuite name=\"a\"><testcase name=\"t\"/></testsuite><!-- done -->",
            "<?xml version=\"1.0\"?><testsuites/>",
        ] {
            assert!(is_whole(whole), "{whole}");
        }
        for cut in [
            "<testsuites><testsuite><testcase name=\"t\"/>",
            "<testsuites><testsuite></testsuite>",
            "<testsuite><testcase name=\"t\"></testcase>",
        ] {
            assert!(!is_whole(cut), "{cut}");
        }
    }
}

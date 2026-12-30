//! The adapter a project declares under `verify.tests.adapters.<name>`: its `list` command prints the tests, one per
//! line, and its `run` command runs them and writes a JUnit file. A line is the `name` of a test case in that file,
//! and each test is a unit of its own. Both commands run with no shell, in the checkout.
//!
//! In a word of `run`, `{report}` is the JUnit path and `{parallel}` the number of tests at once; the word `{tests}`
//! becomes the chosen tests, one word each, or nothing when every test runs. A command without `{tests}` always runs
//! everything. The declared `inputs` of a test (its own globs and those of `*`) are the complete list of what it
//! depends on; a test with none runs on every change. A glob is a path, or one with `*` and `**`; anything else that
//! could never match is refused. While a key names no listed test, every test runs on every change.

use crate::settings::{machine_settings, AdapterSettings, TestSettings};
use crate::test::adapter::{
    Adapter, AffectedUnits, Inputs, Reach, ReachRequest, ReadyRequest, RunOutcome, RunRequest,
    Unit, UnnamedFailure,
};
use crate::test::junit;
use crate::test::outcome::{Status, TestResult};
use crate::test::run::{ChildSpec, Refusal, QUEUE_HELD_ENV};
use std::cell::OnceCell;
use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const REPORT: &str = "{report}";
const PARALLEL: &str = "{parallel}";
const TESTS: &str = "{tests}";

/// Reports this process has named, so no two runs of it share one.
static REPORTS: AtomicU64 = AtomicU64::new(0);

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

    /// Refuses a declared glob this adapter cannot read as written: it would silently leave a test out.
    fn check_globs(&self) -> Result<(), String> {
        for (key, globs) in &self.settings.inputs {
            if let Some(glob) = globs
                .iter()
                .find(|glob| glob.starts_with('!') || glob.contains(['?', '[', ']', '{', '}']))
            {
                return Err(format!(
                    "inputs.{key}: \"{glob}\" is not read: a glob has only * and ** as wildcards"
                ));
            }
        }
        Ok(())
    }

    /// Whether `run` takes the chosen tests, so it can run fewer than all.
    fn narrows(&self) -> bool {
        self.settings.run.iter().flatten().any(|word| word == TESTS)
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

/// Whether `path` is in `globs`. Paths of the store directory count like any other: the shared matcher leaves out
/// those that start with its name, so the path and every glob get one more first segment. A glob that cannot be judged
/// matches.
fn matches(path: &str, globs: &[String]) -> bool {
    let below = |text: &str| format!("x/{text}");
    let globs: Vec<String> = globs.iter().map(|glob| below(glob)).collect();
    fgos_write_scope::matches(below(path).as_bytes(), &globs).unwrap_or(true)
}

/// Whether the report was written to its end: every suite and case it opens is closed. A cut file must not pass for
/// the tests it still holds.
fn is_whole(xml: &str) -> bool {
    let mut open: Vec<&str> = Vec::new();
    let mut suites = false;
    let mut rest = xml;
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        let skipped = [("<!--", "-->"), ("<![CDATA[", "]]>")]
            .iter()
            .find(|(start, _)| rest.starts_with(start));
        if let Some((start, end)) = skipped {
            match junit::skip_past(rest, start, end) {
                Some(after) if rest[start.len()..].contains(end) => rest = after,
                _ => return false,
            }
            continue;
        }
        let Some(end) = junit::tag_end(rest) else {
            return false;
        };
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default();
        if !matches!(name, "testsuites" | "testsuite" | "testcase") {
            continue;
        }
        suites |= name != "testcase";
        if tag.starts_with('/') {
            if open.pop() != Some(name) {
                return false;
            }
        } else if !tag.ends_with('/') {
            open.push(name);
        }
    }
    suites && open.is_empty()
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
        let names = self.names(root)?;
        self.check_globs()?;
        Ok(Some(
            names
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
        // The keys come from the main checkout and the names from this tree, which may have renamed a test: its
        // declared globs are then under no listed name, so no narrowing is safe.
        if let Some(key) = self
            .settings
            .inputs
            .keys()
            .find(|key| *key != "*" && !names.contains(key))
        {
            return Reach::Units {
                units: None,
                why: format!("inputs: \"{key}\" names no listed test, so every test runs"),
            };
        }
        let mut reached: Vec<String> = names
            .iter()
            .filter(|name| {
                let globs = self.globs(name);
                globs.is_empty()
                    || request.paths.iter().any(|path| {
                        // A glob that cannot be judged counts as reached.
                        matches(path, &globs)
                    })
            })
            .cloned()
            .collect();
        reached.sort();
        let why = format!(
            "{} of {} tests: a changed path is in their declared inputs, or they declare none",
            reached.len(),
            names.len()
        );
        if !reached.is_empty() && !self.narrows() {
            return Reach::Units {
                why: format!("{why}; the run command takes no {TESTS}, so every test runs"),
                units: None,
            };
        }
        Reach::Units {
            why,
            units: Some(AffectedUnits {
                artifacts: Vec::new(),
                tests: reached,
            }),
        }
    }

    fn ready(&self, request: &ReadyRequest<'_>) -> Result<(), Refusal> {
        let glued = self
            .settings
            .run
            .iter()
            .flatten()
            .find(|word| *word != TESTS && word.contains(TESTS));
        match glued.filter(|_| request.selected) {
            Some(word) => Err(Refusal {
                code: "adapter-run-command",
                detail: format!(
                    "adapter {}: \"{word}\": {TESTS} must be a word of its own",
                    self.name
                ),
            }),
            None => Ok(()),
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
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let report = scratch.join(format!(
            "test-report-{file}-{}-{nanos}-{}.xml",
            std::process::id(),
            REPORTS.fetch_add(1, Ordering::Relaxed)
        ));
        // An older file there would be read as this run's.
        match std::fs::remove_file(&report) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(Refusal {
                    code: "report-not-cleared",
                    detail: format!("{}: {error}", report.display()),
                })
            }
            _ => {}
        }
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
        let program = args.first().cloned().unwrap_or_default();
        let args = args.into_iter().skip(1).collect();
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
        let _ = std::fs::remove_file(&report);
        let why = match read {
            Ok(read) => {
                out.counts = vec![Some(read.ran)];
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
    use fgos_process::test_support::Scratch;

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

    /// An adapter over a list of the tests `a` and `b`, in a scratch checkout.
    fn declared(run: &[&str], inputs: &[(&str, &str)]) -> (Scratch, DeclaredAdapter) {
        let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect();
        let settings = AdapterSettings {
            list: Some(words(&["sh", "-c", "echo a; echo b"])),
            run: Some(words(run)),
            inputs: inputs
                .iter()
                .map(|(key, glob)| ((*key).to_owned(), words(&[glob])))
                .collect(),
            ..AdapterSettings::default()
        };
        (
            Scratch::new("fgos-coding-declared-unit-"),
            DeclaredAdapter::new("shell", &settings),
        )
    }

    fn reached(run: &[&str], inputs: &[(&str, &str)], path: &str) -> Option<Vec<String>> {
        let (dir, adapter) = declared(run, inputs);
        let reach = adapter.reach(&ReachRequest {
            root: &dir,
            paths: &[path.to_owned()],
            base: None,
            since: None,
        });
        let Reach::Units { units, .. } = reach else {
            panic!("{reach:?}");
        };
        units.map(|units| units.tests)
    }

    #[test]
    fn a_declared_input_under_the_store_directory_reaches_its_test() {
        for glob in [
            ".fgos/config.yaml",
            ".fgos/*.yaml",
            "**",
            ".f*/config.yaml",
            ".*/**",
        ] {
            let inputs = [("a", glob), ("b", "other.txt")];
            let got = reached(&["x", "{tests}"], &inputs, ".fgos/config.yaml");
            assert_eq!(got, Some(vec!["a".to_owned()]), "{glob}");
        }
    }

    #[test]
    fn a_command_that_cannot_narrow_reaches_every_test_once_one_is_reached() {
        let inputs = [("a", "a.txt"), ("b", "b.txt")];
        assert_eq!(reached(&["x"], &inputs, "a.txt"), None);
        assert_eq!(reached(&["x"], &inputs, "c.txt"), Some(Vec::new()));
    }

    /// Runs `adapter` over everything with a runner that writes a green report, answering each path it was given.
    fn run_twice(
        dir: &Path,
        adapter: &DeclaredAdapter,
    ) -> Result<Vec<std::path::PathBuf>, &'static str> {
        let given = std::cell::RefCell::new(Vec::new());
        let spawn = |spec: &ChildSpec| {
            let report = std::path::PathBuf::from(&spec.args[0]);
            std::fs::write(&report, "<testsuite><testcase name=\"a\"/></testsuite>").unwrap();
            given.borrow_mut().push(report);
            0
        };
        let settings = TestSettings::default();
        for _ in 0..2 {
            adapter
                .run(&RunRequest {
                    root: dir,
                    main: dir,
                    settings: &settings,
                    units: None,
                    listed: &[],
                    only_tests: &[],
                    rest: &[],
                    record: false,
                    queued: false,
                    rerun_limit: 0,
                    spawn: &spawn,
                    pressure: &Default::default,
                    compile_cache: &|| None,
                })
                .map_err(|refusal| refusal.code)?;
        }
        Ok(given.into_inner())
    }

    #[test]
    fn each_run_has_a_report_of_its_own_and_leaves_none_behind() {
        let (dir, adapter) = declared(&["x", "{report}"], &[]);
        let given = run_twice(&dir, &adapter).unwrap();
        assert_ne!(given[0], given[1]);
        assert!(!given[0].exists() && !given[1].exists(), "{given:?}");
    }

    #[test]
    fn a_report_path_that_cannot_be_cleared_refuses_the_run() {
        let (dir, adapter) = declared(&["x", "{report}"], &[]);
        std::fs::create_dir_all(dir.join(".fgos/runtime")).unwrap();
        std::fs::write(dir.join(".fgos/runtime/tmp"), "not a directory").unwrap();
        let spawn = run_twice(&dir, &adapter);
        assert_eq!(spawn, Err("report-not-cleared"));
    }
}

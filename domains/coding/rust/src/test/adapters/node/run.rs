//! The Node half of a test run: runner child spec, the run itself and the reruns of failed test files. What the run
//! says of its tests is read in `report`, what it records in `record`.

use super::report::{self, Said};
use super::{name_filters, record, ID as NODE_SIDE};
use crate::settings::TestSettings;
use crate::test::adapter::{said_by, RunIdentity, RunOutcome, RunRequest, UnnamedFailure};
use crate::test::fingerprint;
use crate::test::outcome::Status;
use crate::test::run::{interrupted, report_unnamed_failure, ChildSpec, Refusal, QUEUE_HELD_ENV};
use fgos_host_runtime::verify_contract::{read_report, Report, REPORT_ENV};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const FAILED_FILES_ENV: &str = "FGOS_TEST_FAILED_FILES_TO";
pub const DEP_RECORD_ENV: &str = "FGOS_TEST_DEP_RECORD_TO";
pub const JUNIT_ENV: &str = "FGOS_TEST_JUNIT_TO";

/// Node test files without a declared runner, never a green run of zero files.
pub(crate) fn require_runner(settings: &TestSettings, all_tests: &[String]) -> Result<(), Refusal> {
    if settings.tools.node_run.is_none() && !all_tests.is_empty() {
        return Err(Refusal {
            code: "node-runner-undeclared",
            detail: format!(
                "{} test file(s) match verify.tests.node.files but verify.tests.node.run declares no runner",
                all_tests.len()
            ),
        });
    }
    Ok(())
}

/// The child that runs the project's declared runner over `files_then_rest` in `root`.
pub(crate) fn runner_spec(
    settings: &TestSettings,
    files_then_rest: Vec<String>,
    env: Vec<(String, String)>,
    root: &Path,
) -> ChildSpec {
    let run = settings.tools.node_run.clone().unwrap_or_default();
    let mut files_then_rest = files_then_rest;
    // A runner that is `node --test` itself reads no variable: it takes the number as its own option.
    let handed = env
        .iter()
        .find(|(name, _)| name == crate::test::seats::SEATS_ENV);
    let mut run = run;
    if let Some((_, parallel)) = handed.filter(|_| run.iter().any(|word| word == "--test")) {
        // Node takes the last number it reads, so the words keep one: the smallest.
        let seats = parallel.parse::<u64>().ok();
        let own = take_concurrency(&mut run)
            .into_iter()
            .chain(take_concurrency(&mut files_then_rest));
        if let Some(least) = own.chain(seats).min() {
            files_then_rest.insert(0, format!("--test-concurrency={least}"));
        }
    }
    ChildSpec {
        program: run.first().cloned().unwrap_or_default(),
        args: run.into_iter().skip(1).chain(files_then_rest).collect(),
        env,
        cwd: root.to_path_buf(),
        scrub: true,
        stdout_copy: None,
        stderr_copy: None,
        stdout_to_stderr: false,
    }
}

/// Removes node's `--test-concurrency` from `words`, in either spelling, and answers the numbers it named.
fn take_concurrency(words: &mut Vec<String>) -> Vec<u64> {
    let mut named = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let word = &words[at];
        if word == "--test-concurrency" {
            words.remove(at);
            if at < words.len() {
                named.extend(words.remove(at).parse::<u64>().ok());
            }
        } else if let Some(value) = word.strip_prefix("--test-concurrency=") {
            named.extend(value.parse::<u64>().ok());
            words.remove(at);
        } else {
            at += 1;
        }
    }
    named
}

/// A directory of one run's own files, outside the checkout: a run that cannot write the checkout still gets its
/// results, and the records test processes write are no write into the project.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> std::io::Result<Self> {
        static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "fgos-node-run-{}-{}-{nanos}",
            std::process::id(),
            RUNS.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ));
        std::fs::create_dir(&dir)?;
        Ok(Scratch(dir))
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What a Node run is made of: the runner's words, the runner itself and `node`. `None` when `node` does not say its
/// version or the runner is nowhere to be found.
fn identity(request: &RunRequest<'_>, modules: Option<String>) -> Option<RunIdentity> {
    let command: Vec<String> = request
        .settings
        .tools
        .node_run
        .iter()
        .flatten()
        .chain(request.rest)
        .cloned()
        .collect();
    let runner = fingerprint::program_stamp(request.root, command.first()?)?;
    Some(RunIdentity {
        tools: vec![
            runner,
            said_by(request.root, "node", &["--version"])?,
            modules?,
        ],
        env: told(),
        command,
        group: Vec::new(),
    })
}

/// What surrounds a Node run before one: the runner's words and files, `node`, its variables and the lock.
pub(super) fn surroundings(root: &Path, settings: &TestSettings) -> RunIdentity {
    let words = settings.tools.node_run.clone().unwrap_or_default();
    RunIdentity {
        tools: vec![said_by(root, "node", &["--version"]).unwrap_or_default()],
        env: told(),
        // The files among these that the checkout has are read.
        command: loaded_by(root, &words)
            .into_iter()
            .chain(words)
            .chain(
                [
                    "package.json",
                    "package-lock.json",
                    "npm-shrinkwrap.json",
                    "yarn.lock",
                    "pnpm-lock.yaml",
                ]
                .map(str::to_owned),
            )
            .collect(),
        group: Vec::new(),
    }
}

/// The scripts of the checkout that the scripts among `words` import, or name by a file name beside them or in a
/// `lib` beside them (a preload is named so, not imported), and theirs in turn.
fn loaded_by(root: &Path, words: &[String]) -> Vec<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut waiting: Vec<String> = words.iter().filter(|w| super::is_js(w)).cloned().collect();
    while let Some(file) = waiting.pop() {
        let Ok(source) = std::fs::read_to_string(root.join(&file)) else {
            continue;
        };
        let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
        let beside = [dir.to_owned(), format!("{dir}/lib")];
        let named = source
            .split(['\'', '"', '`'])
            .filter(|word| super::is_js(word) && !word.contains(char::is_whitespace))
            .flat_map(|word| beside.iter().map(move |dir| super::joined(dir, word)));
        let imported = super::import_bases(&file, &source)
            .flat_map(|base| super::EXTENSIONS.map(|ext| format!("{base}{ext}")));
        let found: Vec<String> = named.chain(imported).collect();
        for found in found {
            if super::is_js(&found) && root.join(&found).is_file() && seen.insert(found.clone()) {
                waiting.push(found);
            }
        }
    }
    seen.into_iter().collect()
}

/// The variables that shape a Node run, unset ones as empty.
fn told() -> Vec<(String, String)> {
    ["NODE_OPTIONS", "NODE_ENV"]
        .map(|name| (name.to_owned(), std::env::var(name).unwrap_or_default()))
        .to_vec()
}

/// The digest of the installed modules below `root`: the path, size and times of every file of every node_modules
/// directory, links followed. Caches the tools write while they run are left out. `None` when one cannot be read.
fn installed(root: &Path) -> Option<String> {
    const SKIP: [&str; 4] = [".git", ".fgos", "target", ".cache"];
    const CACHES: [&str; 3] = [".vite", ".vite-temp", ".vitest"];
    let mut out = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut waiting = vec![(root.to_path_buf(), false)];
    // A module is looked for in every directory above too.
    let above = std::fs::canonicalize(root).ok()?;
    let above = above
        .ancestors()
        .skip(1)
        .map(|dir| dir.join("node_modules"));
    waiting.extend(above.filter(|dir| dir.is_dir()).map(|dir| (dir, true)));
    while let Some((dir, inside)) = waiting.pop() {
        if !seen.insert(std::fs::canonicalize(&dir).ok()?) {
            continue;
        }
        for entry in std::fs::read_dir(&dir).ok()? {
            let entry = entry.ok()?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if SKIP.contains(&name.as_ref()) || inside && CACHES.contains(&name.as_ref()) {
                continue;
            }
            let path = entry.path();
            let below = inside || name == "node_modules";
            // A link that leads nowhere is nothing installed.
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                waiting.push((path, below));
            } else if below {
                let changed = fingerprint::changed_at(&meta)?
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?;
                out.insert(format!(
                    "{}:{}:{}",
                    path.strip_prefix(root).unwrap_or(&path).display(),
                    meta.len(),
                    changed.as_nanos()
                ));
            }
        }
    }
    let all: String = out.into_iter().map(|line| line + "\n").collect();
    Some(format!(
        "installed:{}",
        fingerprint::digest_of(all.as_bytes())
    ))
}

/// The variables naming where a run of the runner writes what it says of its tests.
fn report_env(request: &RunRequest<'_>, failed: &Path, junit: &Path) -> Vec<(String, String)> {
    let mut env = vec![
        (FAILED_FILES_ENV.to_owned(), failed.display().to_string()),
        (JUNIT_ENV.to_owned(), junit.display().to_string()),
    ];
    if request.queued {
        env.push((QUEUE_HELD_ENV.to_owned(), "1".to_owned()));
    }
    env.extend(request.held.and_then(crate::test::seats::Held::variable));
    env
}

/// A Node run whose tests alone are red (status 1), with every part of the red named and at most the limit of
/// failing files, runs those files once more, alone, with the same runner arguments. Green on that second run means
/// flaky, not broken: the run counts as green and the files are printed and recorded (`flaky`), and each test that
/// failed first and passed then is flaky.
fn rerun_failed(said: &mut Said, request: &RunRequest<'_>, scratch: &Scratch) -> Option<Value> {
    let failed = said.failed_files.clone();
    if failed.is_empty() || failed.len() > request.rerun_limit {
        return None;
    }
    eprintln!(
        "coding test: {} test file(s) failed; running them once more, alone: {}",
        failed.len(),
        failed.join(" ")
    );
    let junit = scratch.file("rerun.xml");
    let log = scratch.file("rerun-failed.txt");
    let started = Instant::now();
    let status = (request.spawn)(&runner_spec(
        request.settings,
        name_filters(request.only_tests)
            .into_iter()
            .chain(failed.iter().cloned())
            .chain(request.rest.iter().cloned())
            .collect(),
        report_env(request, &log, &junit),
        request.root,
    ));
    let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    let mut out = json!({"files": failed, "status": status, "seconds": seconds});
    // Green clears the red only when each test that failed is seen to pass; a report that does not say so clears
    // nothing.
    if status == 0 && said.passed_again(&junit, request) {
        eprintln!(
            "coding test: FLAKY: passed only on the second run: {}",
            failed.join(" ")
        );
        out["flaky"] = json!(failed);
    }
    Some(out)
}

/// What the Node side of a test run produced: the runner child, the dependencies it recorded, up to the limit of
/// failing files once more on status 1, and what was red without a name. Also the complete input list of each file
/// that ran whole and passed.
pub(super) fn run_node(request: &RunRequest<'_>, args: Vec<String>) -> (RunOutcome, record::Lists) {
    let ran_files = request.units.unwrap_or(request.listed);
    let scratch = match Scratch::new() {
        Ok(scratch) => scratch,
        Err(error) => {
            report_unnamed_failure(NODE_SIDE);
            let why = format!("no scratch directory for the run: {error}");
            eprintln!("coding test: {why}");
            return (
                RunOutcome {
                    status: 1,
                    unnamed: vec![UnnamedFailure { unit: None, why }],
                    partial: true,
                    ..RunOutcome::default()
                },
                record::Lists::default(),
            );
        }
    };
    let record_file = scratch.file("deps.jsonl");
    let failed_log = scratch.file("failed.txt");
    let node_report = scratch.file("count.jsonl");
    let junit = scratch.file("junit.xml");
    let mut env = report_env(request, &failed_log, &junit);
    if request.record {
        env.push((DEP_RECORD_ENV.to_owned(), record_file.display().to_string()));
    }
    env.push((REPORT_ENV.to_owned(), node_report.display().to_string()));
    let modules = installed(request.root);
    let started = Instant::now();
    let code = (request.spawn)(&runner_spec(request.settings, args, env, request.root));
    let count = match read_report(&node_report) {
        Report::Ran(count) => Some(count),
        _ => None,
    };
    let seconds = started.elapsed().as_secs_f64();
    let mut said = report::read(&junit, &failed_log, code, request.root, ran_files);
    let mut recorded = record::Lists::default();
    if request.record && interrupted().is_none() {
        recorded = record::keep(&record_file, &said, ran_files, request);
    }
    // Only status 1 says the named files are the whole red (see `test::run` module doc), and a red with a part no
    // test can name is not cleared by running files again.
    let mut rerun = None;
    if said.status == 1 && interrupted().is_none() && said.may_rerun() {
        rerun = rerun_failed(&mut said, request, &scratch);
    }
    if said.status == 0 {
        said.unnamed.clear();
    } else if !said.unnamed.is_empty() || !said.results.iter().any(|r| r.status == Status::Failed) {
        report_unnamed_failure(NODE_SIDE);
    }
    (
        RunOutcome {
            status: said.status,
            junit: None,
            counts: vec![count],
            unnamed: said.unnamed,
            results: said.results,
            partial: said.partial,
            seconds,
            rerun,
            // The same modules before and after, or what the tests loaded is not known.
            identity: identity(request, modules.clone())
                .filter(|_| installed(request.root) == modules),
            ..RunOutcome::default()
        },
        recorded,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ToolSettings;

    #[test]
    fn a_lower_number_of_test_files_at_once_of_the_project_stays() {
        let words = |line: &str| {
            line.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let said = |run: &str, rest: &str| {
            let settings = TestSettings {
                tools: ToolSettings {
                    node_run: Some(words(run)),
                    ..ToolSettings::default()
                },
                ..TestSettings::default()
            };
            let env = vec![(crate::test::seats::SEATS_ENV.to_owned(), "12".to_owned())];
            runner_spec(&settings, words(rest), env, Path::new("."))
                .args
                .join(" ")
        };
        assert_eq!(
            said("node --test --test-concurrency=2", "a.mjs"),
            "--test --test-concurrency=2 a.mjs"
        );
        assert_eq!(
            said("node --test", "a.mjs --test-concurrency 3"),
            "--test --test-concurrency=3 a.mjs"
        );
        assert_eq!(
            said("node --test --test-concurrency=64", "a.mjs"),
            "--test --test-concurrency=12 a.mjs"
        );
        assert_eq!(
            said("node run.mjs --test-concurrency=2", ""),
            "run.mjs --test-concurrency=2"
        );
    }
}

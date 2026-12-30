//! The Node half of a test run: runner child spec, failed-file log reading, dependency map merging, and
//! reruns of failed test files.

use super::{name_filters, ID as NODE_SIDE};
use crate::settings::TestSettings;
use crate::test::adapter::{RunOutcome, RunRequest, UnnamedFailure};
use crate::test::depmap::{self, DEP_MAP_PATH};
use crate::test::run::{
    interrupted, now, report_unnamed_failure, ChildSpec, Refusal, MAP_LOCK_WAIT_MS, QUEUE_HELD_ENV,
};
use fgos_host_runtime::verify_contract::{read_report, Report, REPORT_ENV};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Instant;

pub const FAILED_FILES_ENV: &str = "FGOS_TEST_FAILED_FILES_TO";
pub const DEP_RECORD_ENV: &str = "FGOS_TEST_DEP_RECORD_TO";

/// Node test files without a declared runner, never a green run of zero files.
pub(crate) fn require_runner(settings: &TestSettings, all_tests: &[String]) -> Result<(), Refusal> {
    if settings.node_run.is_none() && !all_tests.is_empty() {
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
    let run = settings.node_run.clone().unwrap_or_default();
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

/// The test files among `known` that the runner named as failed, repo-relative.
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

/// After a recorded run: each file that passed gets its map entry replaced; failed files keep their old one.
pub(crate) fn merge_recorded(
    record: &Path,
    failed_log: &Path,
    ran_files: &[String],
    status: i32,
    request: &RunRequest<'_>,
) {
    let failed = read_failed(failed_log, request.root, ran_files);
    if status != 0 && failed.is_empty() {
        eprintln!("coding test: the run failed without naming a file, so the map is unchanged");
        return;
    }
    let passed: Vec<String> = ran_files
        .iter()
        .filter(|f| !failed.contains(f))
        .cloned()
        .collect();
    let map_path = request.main.join(DEP_MAP_PATH);
    let records = depmap::read_records(record).unwrap_or_default();
    let merged = depmap::with_lock(request.main, MAP_LOCK_WAIT_MS, || {
        let map = depmap::read(&map_path)
            .map_err(|e| format!("nothing to update: {e}; run `refresh` once first"))?;
        let next = depmap::merge(
            &map,
            &records,
            &passed,
            &now(),
            &request.settings.rust_artifacts,
        );
        depmap::write_atomic(&map_path, &next)
    });
    match merged.and_then(|r| r) {
        Ok(()) => println!(
            "coding test: updated the map entries of {} passing test files{}",
            passed.len(),
            if failed.is_empty() {
                String::new()
            } else {
                format!("; kept the old entries of {} failing", failed.len())
            }
        ),
        Err(error) => eprintln!("coding test: the map was not updated: {error}"),
    }
}

/// A Node run whose tests alone are red (status 1) and that named at most the limit of failing files runs those
/// files once more, alone, with the same runner arguments. Green on that second run means flaky, not broken: the run
/// counts as green and the files are printed and recorded (`flaky`). A red run naming no file, or more than the
/// limit, is not rerun.
fn rerun_failed(failed: &[String], request: &RunRequest<'_>) -> Option<Value> {
    if failed.is_empty() || failed.len() > request.rerun_limit {
        return None;
    }
    eprintln!(
        "coding test: {} test file(s) failed; running them once more, alone: {}",
        failed.len(),
        failed.join(" ")
    );
    let env = if request.queued {
        vec![(QUEUE_HELD_ENV.to_owned(), "1".to_owned())]
    } else {
        Vec::new()
    };
    let started = Instant::now();
    let status = (request.spawn)(&runner_spec(
        request.settings,
        name_filters(request.only_tests)
            .into_iter()
            .chain(failed.iter().cloned())
            .chain(request.rest.iter().cloned())
            .collect(),
        env,
        request.root,
    ));
    let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    let mut out = json!({"files": failed, "status": status, "seconds": seconds});
    if status == 0 {
        eprintln!(
            "coding test: FLAKY: passed only on the second run: {}",
            failed.join(" ")
        );
        out["flaky"] = json!(failed);
    }
    Some(out)
}

/// What the Node side of a test run produced: the runner child, the dependencies it recorded when asked, up to the
/// limit of failing files once more on status 1, and an unnamed failure when red without files. The failed-files
/// list names files, never tests, so every red here is a failure without a name.
pub(super) fn run_node(request: &RunRequest<'_>, args: Vec<String>) -> RunOutcome {
    let recording = request.record && !(request.units.is_none() && !request.rest.is_empty());
    if request.record && !recording {
        eprintln!("coding test: --record needs the whole file set: not recording a full run with extra runner arguments");
    }
    let ran_files = request.units.unwrap_or(request.listed);
    let scratch = request.main.join(".fgos/runtime/tmp");
    let pid = std::process::id();
    let record_file = scratch.join(format!("test-deps-{pid}.jsonl"));
    let failed_log = scratch.join(format!("test-failed-{pid}.txt"));
    let node_report = scratch.join(format!("test-count-{pid}.jsonl"));
    let _ = std::fs::create_dir_all(&scratch);
    let mut env = vec![(
        FAILED_FILES_ENV.to_owned(),
        failed_log.to_string_lossy().into_owned(),
    )];
    if request.queued {
        env.push((QUEUE_HELD_ENV.to_owned(), "1".to_owned()));
    }
    if recording {
        env.push((
            DEP_RECORD_ENV.to_owned(),
            record_file.to_string_lossy().into_owned(),
        ));
    }
    let _ = std::fs::remove_file(&node_report);
    env.push((
        REPORT_ENV.to_owned(),
        node_report.to_string_lossy().into_owned(),
    ));
    let started = Instant::now();
    let mut code = (request.spawn)(&runner_spec(request.settings, args, env, request.root));
    let count = match read_report(&node_report) {
        Report::Ran(count) => Some(count),
        _ => None,
    };
    let _ = std::fs::remove_file(&node_report);
    let seconds = started.elapsed().as_secs_f64();
    if recording && interrupted().is_none() {
        merge_recorded(&record_file, &failed_log, ran_files, code, request);
    }
    // Only status 1 says the named files are the whole red (see `test::run` module doc).
    let mut rerun = None;
    if code == 1 && interrupted().is_none() {
        rerun = rerun_failed(&read_failed(&failed_log, request.root, ran_files), request);
        if rerun.as_ref().is_some_and(|r| r["status"] == 0) {
            code = 0;
        }
    }
    let mut unnamed: Vec<UnnamedFailure> = Vec::new();
    if code != 0 {
        let red = read_failed(&failed_log, request.root, ran_files);
        if red.is_empty() {
            report_unnamed_failure(NODE_SIDE);
            unnamed.push(UnnamedFailure {
                unit: None,
                why: "red without a failing file".to_owned(),
            });
        }
        unnamed.extend(red.into_iter().map(|file| UnnamedFailure {
            unit: Some(file),
            why: "the runner names the file only".to_owned(),
        }));
    }
    let _ = std::fs::remove_file(&record_file);
    let _ = std::fs::remove_file(&failed_log);
    RunOutcome {
        status: code,
        counts: vec![count],
        unnamed,
        // The failed-files list names files, never what ran.
        partial: true,
        seconds,
        rerun,
        ..RunOutcome::default()
    }
}

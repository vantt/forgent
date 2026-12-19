//! `fgos coding test run|refresh|report`: run what a plan selects (the project's Node runner over the chosen files,
//! `cargo test` over the reached crates), inside the machine-wide `full-suite` queue when the job is as big as a
//! suite; rebuild the dependency map from a recorded whole run; summarise the recorded runs.
//!
//! The pack's contract with the project's runner is an environment protocol whose names do not change: the runner
//! gets the chosen files and then the arguments after `--`, names each failing file in `FGOS_TEST_FAILED_FILES_TO`,
//! records dependencies to `FGOS_TEST_DEP_RECORD_TO` when set, and never queues under `FGOS_FULL_SUITE_QUEUE_HELD=1`.
//! Every child runs with no shell, stdin closed, in its own process group; a SIGINT or SIGTERM the pack receives is
//! forwarded to the running child's group, the pack waits for it, releases the queue only then, and exits `128+n`.

use super::changes::commit_and_tree;
use super::depmap::{self, DepMap, DEP_MAP_PATH};
use super::plan::{audit, render_audit, render_text, Graph, PlanOutcome};
use super::select::{read_json_lines, summarize_runs};
use crate::settings::TestSettings;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Instant;

/// From this many chosen test files a run is a suite-sized job.
pub const HEAVY_NODE_FILES: usize = 100;
/// From this many crates a `cargo test -p ...` is a suite-sized job of its own.
pub const HEAVY_CRATES: usize = 6;
/// A red Node run naming at most this many failing files runs them once more.
pub const RERUN_LIMIT: usize = 10;
pub const FAILED_FILES_ENV: &str = "FGOS_TEST_FAILED_FILES_TO";
pub const DEP_RECORD_ENV: &str = "FGOS_TEST_DEP_RECORD_TO";
pub const QUEUE_HELD_ENV: &str = "FGOS_FULL_SUITE_QUEUE_HELD";
pub const QUEUE_SWITCH_ENV: &str = "FGOS_FULL_SUITE_QUEUE";
/// The run metrics and audit files, relative to the main checkout (the Node selector's names, so history stays).
pub const RUN_METRICS_PATH: &str = ".fgos/runtime/test-affected-runs.jsonl";
pub const AUDIT_PATH: &str = ".fgos/runtime/test-affected-audit.jsonl";
/// The gate's cargo child builds workspace crates with line tables only (file and line in a panic backtrace, no
/// variable or type info), as `[profile.dev.package."*"]` already does for dependencies: the debug info was half of
/// every test binary's bytes, and the workspace test compile is bound by disk writes. Measured on the full workspace
/// (plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md section 6): CPU-s -36 %, bytes written -56 %.
/// A dev build without it keeps its own artifacts beside these in a shared target dir: the first gate there compiles
/// the workspace crates once more, and after that switching between the two rebuilds nothing.
const CARGO_GATE_ENV: [(&str, &str); 1] = [("CARGO_PROFILE_DEV_DEBUG", "line-tables-only")];
/// How long a finished child's stderr copy may take to drain.
const TEE_DRAIN: std::time::Duration = std::time::Duration::from_secs(5);
/// How long a map writer waits for another.
const MAP_LOCK_WAIT_MS: u64 = 15_000;

/// What `run` was asked.
#[derive(Debug, Clone, PartialEq)]
pub struct RunArgs {
    pub base: String,
    /// `node` or `rust`: run only that side.
    pub only: Option<String>,
    pub record: bool,
    /// The runner arguments after `--`.
    pub rest: Vec<String>,
}

/// One child process: no shell, the caller's environment plus `env`, without what the host set when `scrub`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildSpec {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
    pub scrub: bool,
    /// When set, the child's stderr still reaches the caller's stderr and is also copied to this file.
    pub stderr_copy: Option<PathBuf>,
}

/// A hold on the `full-suite` queue; dropping it releases the queue.
pub type Hold = Box<dyn std::any::Any>;

/// What a run reaches outside itself: children, the queue and the main checkout's run files. Production fills them
/// in the CLI; a test passes fakes.
pub struct RunPorts<'a> {
    pub spawn: &'a dyn Fn(&ChildSpec) -> i32,
    pub queue: &'a dyn Fn() -> Result<Hold, String>,
    /// The checkout the tests run in.
    pub root: PathBuf,
    /// The main checkout: its `.fgos/runtime` holds the map, the metrics and the scratch files.
    pub main: PathBuf,
}

impl RunPorts<'_> {
    fn runtime(&self) -> PathBuf {
        self.main.join(".fgos/runtime")
    }
}

/// A refusal by code: the CLI prints `fgos: error: <code>: <detail>` with the `precondition` exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub detail: String,
}

/// Node test files without a declared runner, never a green run of zero files.
pub fn require_runner(settings: &TestSettings, all_tests: &[String]) -> Result<(), Refusal> {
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

/// A recording run in a Cargo workspace without the artifact table would drop every binary edge from the map.
fn require_artifacts(settings: &TestSettings, root: &Path) -> Result<(), Refusal> {
    if root.join("Cargo.toml").is_file() && settings.rust_artifacts.is_empty() {
        return Err(Refusal {
            code: "artifacts-undeclared",
            detail: "recording needs verify.tests.rust.artifacts in a Cargo workspace: without it the map loses every built-artifact dependency".to_owned(),
        });
    }
    Ok(())
}

/// The last signal the pack received while a child ran, 0 for none.
static INTERRUPTED: AtomicI32 = AtomicI32::new(0);

/// `128 + n` when a signal ended the run.
pub fn interrupted() -> Option<i32> {
    match INTERRUPTED.load(Ordering::SeqCst) {
        0 => None,
        n => Some(128 + n),
    }
}

/// Runs one child to its end in its own process group, forwarding the interrupts the pack catches to that group
/// (the caller holds `fgos_process::interrupt::catch()`), and answers its exit code (`128+n` for a signal).
pub fn spawn_child(spec: &ChildSpec) -> i32 {
    use fgos_process::control::{signal_record_group, Signal};
    use fgos_process::interrupt::{take, Interrupt};
    use std::process::{Command, Stdio};
    let mut command = Command::new(&spec.program);
    command
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .stdin(Stdio::null());
    for (key, value) in &spec.env {
        command.env(key, value);
    }
    if spec.scrub {
        fgos_host_runtime::child_env::scrub_host_set(&mut command);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let copy = match &spec.stderr_copy {
        Some(path) => match std::fs::File::create(path) {
            Ok(file) => {
                command.stderr(Stdio::piped());
                Some(file)
            }
            Err(error) => {
                eprintln!(
                    "coding test: stderr not copied: {}: {error}",
                    path.display()
                );
                None
            }
        },
        None => None,
    };
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("coding test: {} could not start: {error}", spec.program);
            return 127;
        }
    };
    let tee = copy
        .zip(child.stderr.take())
        .map(|(file, from)| std::thread::spawn(move || tee_stderr(from, file)));
    let record = fgos_process::facts::identity_of_child(fgos_process::ProcId(child.id()))
        .map(|tuple| tuple.to_record());
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                // The copy ends when every holder of the pipe closes it; a process the child left behind may keep
                // it open, so the wait is bounded and the copy holds what the child itself wrote by then.
                let waited = Instant::now();
                while tee.as_ref().is_some_and(|t| !t.is_finished()) && waited.elapsed() < TEE_DRAIN
                {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                return exit_code(status);
            }
            Ok(None) => {}
            Err(_) => return 1,
        }
        if let Some(caught) = take() {
            let (signal, number) = match caught {
                Interrupt::Interrupt => (Signal::Int, 2),
                Interrupt::Terminate => (Signal::Term, 15),
            };
            INTERRUPTED.store(number, Ordering::SeqCst);
            if let Some(record) = &record {
                let _ = signal_record_group(record, signal);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Copies a child's stderr to the caller's stderr and to `file` until the child closes it; a failed write to the
/// file stops only the copy, never the passthrough.
fn tee_stderr(mut from: impl std::io::Read, mut file: std::fs::File) {
    use std::io::Write;
    let mut buffer = [0u8; 8192];
    let mut copying = true;
    while let Ok(n) = from.read(&mut buffer) {
        if n == 0 {
            break;
        }
        let mut out = std::io::stderr().lock();
        let _ = out.write_all(&buffer[..n]);
        let _ = out.flush();
        copying = copying && file.write_all(&buffer[..n]).is_ok();
    }
}

/// The targets cargo names in its `error: test failed, to rerun pass `<target>`` lines, first seen first, once each.
fn failed_cargo_targets(stderr: &str) -> Vec<String> {
    const MARK: &str = "to rerun pass `";
    let mut targets: Vec<String> = Vec::new();
    for line in stderr.lines() {
        let Some(at) = line.find(MARK) else { continue };
        let rest = &line[at + MARK.len()..];
        let Some(end) = rest.find('`') else { continue };
        let target = rest[..end].to_owned();
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    targets
}

fn exit_code(status: std::process::ExitStatus) -> i32 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return 128 + signal;
        }
    }
    status.code().unwrap_or(1)
}

/// The production queue: a no-op hold when the caller's run already holds it (`FGOS_FULL_SUITE_QUEUE_HELD=1`) or the
/// queue is switched off (`FGOS_FULL_SUITE_QUEUE=off`); else the `full-suite` kernel lock under the state root,
/// waited for in rounds of two seconds, saying who holds it while it waits.
pub fn full_suite_queue() -> Result<Hold, String> {
    use fgos_holder_lock::{
        acquire, holders, lock_path, Acquire, HoldersList, Mode, Resource, Wait,
    };
    if std::env::var(QUEUE_SWITCH_ENV).as_deref() == Ok("off")
        || std::env::var(QUEUE_HELD_ENV).as_deref() == Ok("1")
    {
        return Ok(Box::new(()));
    }
    let params = std::collections::BTreeMap::from([(
        "lockRoot".to_owned(),
        fgos_holder_lock::lock_root().to_string_lossy().into_owned(),
    )]);
    let path = lock_path("full-suite", &params).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let resource = Resource::new("full-suite", &path);
    let mut announced: Option<String> = None;
    loop {
        match acquire(
            &resource,
            Mode::Ex,
            Wait::Ms(2000),
            fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
        ) {
            Acquire::Acquired(handle) => return Ok(Box::new(handle)),
            Acquire::Unavailable { detail, .. } => {
                return Err(format!(
                    "lock-driver-unavailable: {detail} -- the full-suite queue needs it; set {QUEUE_SWITCH_ENV}=off to run without queuing."
                ))
            }
            _ => {
                if fgos_process::interrupt::take().is_some() {
                    return Err("interrupted while waiting for the full-suite queue".to_owned());
                }
                let holder = match holders(&resource) {
                    Ok(HoldersList::List(list)) if !list.is_empty() => format!(
                        "pid {}",
                        list.iter()
                            .map(|h| h.pid.0.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Ok(HoldersList::List(_)) => "holder just left".to_owned(),
                    _ => "holder not listable".to_owned(),
                };
                if announced.as_deref() != Some(holder.as_str()) {
                    eprintln!("coding test: another full-suite run holds the machine-wide queue ({holder}) -- waiting. Set {QUEUE_SWITCH_ENV}=off to skip the queue.");
                    announced = Some(holder);
                }
            }
        }
    }
}

/// What a plan runs, read once so the queue rule and the run cannot disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobShape {
    pub node_args: Vec<String>,
    pub ran_files: Vec<String>,
    pub runs_node: bool,
    pub runs_cargo: bool,
    pub cargo_args: Vec<String>,
    pub node_files: usize,
    /// `None` no cargo; `Some(None)` the whole workspace; `Some(Some(n))` n crates.
    pub rust_scope: Option<Option<usize>>,
}

impl JobShape {
    /// A suite-sized job: many Node files, the whole workspace, or many crates.
    pub fn heavy(&self) -> bool {
        self.node_files >= HEAVY_NODE_FILES
            || matches!(self.rust_scope, Some(None))
            || matches!(self.rust_scope, Some(Some(n)) if n >= HEAVY_CRATES)
    }
}

/// The job a plan makes. The Node side is off when the project has no test file, the cargo side when it has no
/// workspace; a whole run gives the runner no files (it runs its whole suite) and cargo `--workspace`.
pub fn job_shape(plan: &PlanOutcome, args: &RunArgs, root: &Path) -> JobShape {
    let node_args: Vec<String> = if plan.full {
        args.rest.clone()
    } else {
        plan.run.iter().chain(&args.rest).cloned().collect()
    };
    let ran_files = if plan.full {
        plan.all_tests.clone()
    } else {
        plan.run.clone()
    };
    let runs_node = args.only.as_deref() != Some("rust")
        && !plan.all_tests.is_empty()
        && (plan.full || !plan.run.is_empty());
    let rust_none = !plan.full && plan.crates.as_ref().is_some_and(|c| c.tests.is_empty());
    let runs_cargo =
        args.only.as_deref() != Some("node") && root.join("Cargo.toml").is_file() && !rust_none;
    let whole = plan.full || plan.crates.is_none();
    let cargo_args = match (&plan.crates, whole) {
        (Some(crates), false) => crates
            .tests
            .iter()
            .flat_map(|name| ["-p".to_owned(), name.clone()])
            .collect(),
        _ => vec!["--workspace".to_owned()],
    };
    JobShape {
        node_files: if runs_node { ran_files.len() } else { 0 },
        rust_scope: match (runs_cargo, whole) {
            (false, _) => None,
            (true, true) => Some(None),
            (true, false) => Some(plan.crates.as_ref().map(|c| c.tests.len())),
        },
        node_args,
        ran_files,
        runs_node,
        runs_cargo,
        cargo_args,
    }
}

fn now() -> String {
    fgos_host_runtime::civil_time::format_system_time_utc(std::time::SystemTime::now())
}

/// Appends one JSON line; a failure is one warning and never changes the outcome.
fn append_line(path: &Path, entry: &Value) {
    let write = || -> std::io::Result<()> {
        use std::io::Write;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        file.write_all(format!("{entry}\n").as_bytes())
    };
    if let Err(error) = write() {
        eprintln!(
            "coding test: run metrics not written: {}: {error}",
            path.display()
        );
    }
}

/// The test files among `known` that the runner named as failed, repo-relative.
fn read_failed(log: &Path, root: &Path, known: &[String]) -> Vec<String> {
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

/// The runner over `files` then `rest`.
fn runner_spec(
    settings: &TestSettings,
    files_then_rest: Vec<String>,
    env: Vec<(String, String)>,
    root: &Path,
) -> ChildSpec {
    let run = settings.node_run.clone().unwrap_or_default();
    ChildSpec {
        program: run.first().cloned().unwrap_or_default(),
        args: run.iter().skip(1).cloned().chain(files_then_rest).collect(),
        env,
        cwd: root.to_path_buf(),
        scrub: true,
        stderr_copy: None,
    }
}

/// After a recorded run: each file that passed gets its map entry replaced; failed files keep their old one.
fn merge_recorded(
    record: &Path,
    failed_log: &Path,
    ran_files: &[String],
    status: i32,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
) {
    let failed = read_failed(failed_log, &ports.root, ran_files);
    if status != 0 && failed.is_empty() {
        eprintln!("coding test: the run failed without naming a file, so the map is unchanged");
        return;
    }
    let passed: Vec<String> = ran_files
        .iter()
        .filter(|f| !failed.contains(f))
        .cloned()
        .collect();
    let map_path = ports.main.join(DEP_MAP_PATH);
    let records = depmap::read_records(record).unwrap_or_default();
    let merged = depmap::with_lock(&ports.main, MAP_LOCK_WAIT_MS, || {
        let map = depmap::read(&map_path)
            .map_err(|e| format!("nothing to update: {e}; run `refresh` once first"))?;
        let next = depmap::merge(&map, &records, &passed, &now(), &settings.rust_artifacts);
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

/// Runs `plan`: prints it, then (inside the queue when the job is heavy) the runner over the chosen files and cargo
/// over the reached crates, reruns at most [`RERUN_LIMIT`] failing files once, and appends one metrics line.
pub fn run(
    plan: &PlanOutcome,
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
) -> Result<i32, Refusal> {
    require_runner(settings, &plan.all_tests)?;
    if args.record {
        require_artifacts(settings, &ports.root)?;
    }
    print!("{}", render_text(plan));
    let shape = job_shape(plan, args, &ports.root);
    let hold = if shape.heavy() {
        Some((ports.queue)().map_err(|detail| Refusal {
            code: "queue-unavailable",
            detail,
        })?)
    } else {
        None
    };
    let status = run_body(plan, args, settings, ports, &shape, hold.is_some());
    drop(hold);
    Ok(interrupted().unwrap_or(status))
}

fn run_body(
    plan: &PlanOutcome,
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
    shape: &JobShape,
    queued: bool,
) -> i32 {
    let recording = args.record && shape.runs_node && !(plan.full && !args.rest.is_empty());
    if args.record && shape.runs_node && !recording {
        eprintln!("coding test: --record needs the whole file set: not recording a full run with extra runner arguments");
    }
    let scratch = ports.runtime().join("tmp");
    let pid = std::process::id();
    let record_file = scratch.join(format!("test-deps-{pid}.jsonl"));
    let failed_log = scratch.join(format!("test-failed-{pid}.txt"));
    let mut status = 0;
    let (mut node_seconds, mut node_status, mut rerun) = (None, None, None);
    if shape.runs_node {
        let _ = std::fs::create_dir_all(&scratch);
        let mut env = vec![(
            FAILED_FILES_ENV.to_owned(),
            failed_log.to_string_lossy().into_owned(),
        )];
        if queued {
            env.push((QUEUE_HELD_ENV.to_owned(), "1".to_owned()));
        }
        if recording {
            env.push((
                DEP_RECORD_ENV.to_owned(),
                record_file.to_string_lossy().into_owned(),
            ));
        }
        let started = Instant::now();
        let mut code = (ports.spawn)(&runner_spec(
            settings,
            shape.node_args.clone(),
            env,
            &ports.root,
        ));
        node_seconds = Some(started.elapsed().as_secs_f64());
        if recording && interrupted().is_none() {
            merge_recorded(
                &record_file,
                &failed_log,
                &shape.ran_files,
                code,
                settings,
                ports,
            );
        }
        if code != 0 && interrupted().is_none() {
            rerun = rerun_failed(
                &read_failed(&failed_log, &ports.root, &shape.ran_files),
                args,
                settings,
                ports,
                queued,
            );
            if rerun.as_ref().is_some_and(|r| r["status"] == 0) {
                code = 0;
            }
        }
        node_status = Some(code);
        status = code;
        let _ = std::fs::remove_file(&record_file);
        let _ = std::fs::remove_file(&failed_log);
    }
    let (mut cargo_seconds, mut cargo_cpu_seconds, mut cargo_status) = (None, None, None);
    let mut cargo_failed = None;
    if shape.runs_cargo && interrupted().is_none() {
        let _ = std::fs::create_dir_all(&scratch);
        let cargo_stderr = scratch.join(format!("cargo-stderr-{pid}.txt"));
        let started = Instant::now();
        let cpu_before = fgos_process::facts::children_cpu_seconds();
        // Every selected test binary runs even after a red one, so one red run names every red binary.
        let code = (ports.spawn)(&ChildSpec {
            program: "cargo".to_owned(),
            args: ["test".to_owned(), "--no-fail-fast".to_owned()]
                .into_iter()
                .chain(shape.cargo_args.iter().cloned())
                .collect(),
            env: CARGO_GATE_ENV
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
            cwd: ports.root.clone(),
            scrub: true,
            stderr_copy: Some(cargo_stderr.clone()),
        });
        cargo_seconds = Some(started.elapsed().as_secs_f64());
        cargo_cpu_seconds = cpu_before
            .zip(fgos_process::facts::children_cpu_seconds())
            .map(|(before, after)| (after - before).max(0.0));
        cargo_status = Some(code);
        cargo_failed = Some(failed_cargo_targets(
            &std::fs::read_to_string(&cargo_stderr).unwrap_or_default(),
        ));
        let _ = std::fs::remove_file(&cargo_stderr);
        if status == 0 {
            status = code;
        }
    }
    let rust = match &plan.crates {
        Some(crates) if !plan.full && crates.tests.is_empty() => json!("none"),
        Some(crates) if !plan.full => {
            json!({"artifacts": crates.artifacts.len(), "tests": crates.tests.len()})
        }
        _ => json!("all"),
    };
    let all = plan.all_tests.len();
    let mut line = json!({
        "at": now(),
        "sha": commit_and_tree(&ports.root, "HEAD").ok().map(|(sha, _)| sha),
        "base": args.base,
        "mode": if plan.full { "full" } else { "selected" },
    });
    if plan.full {
        line["why"] = json!(plan.why);
    }
    let rounded = |s: Option<f64>| s.map(|s| (s * 1000.0).round() / 1000.0);
    line["counts"] = json!({
        "all": all,
        "selected": if plan.full { all } else { plan.selected.len() },
        "run": if shape.runs_node { shape.ran_files.len() } else { 0 },
        "deferred": if plan.full { 0 } else { plan.deferred.len() },
        "unmapped": if plan.full { 0 } else { plan.unmapped.len() },
    });
    line["rust"] = rust;
    line["nodeSeconds"] = json!(rounded(node_seconds));
    line["cargoSeconds"] = json!(rounded(cargo_seconds));
    line["cargoCpuSeconds"] = json!(rounded(cargo_cpu_seconds));
    line["nodeStatus"] = json!(node_status);
    line["cargoStatus"] = json!(cargo_status);
    line["cargoFailedTargets"] = json!(cargo_failed);
    if let Some(rerun) = rerun {
        line["rerun"] = rerun;
    }
    append_line(&ports.main.join(RUN_METRICS_PATH), &line);
    status
}

/// A red Node run that named at most [`RERUN_LIMIT`] failing files runs those files once more, alone, with the same
/// runner arguments. Green on that second run means flaky, not broken: the run counts as green and the files are
/// printed and recorded (`flaky`). A red run naming no file, or more than the limit, is not rerun.
fn rerun_failed(
    failed: &[String],
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
    queued: bool,
) -> Option<Value> {
    if failed.is_empty() || failed.len() > RERUN_LIMIT {
        return None;
    }
    eprintln!(
        "coding test: {} test file(s) failed; running them once more, alone: {}",
        failed.len(),
        failed.join(" ")
    );
    let env = if queued {
        vec![(QUEUE_HELD_ENV.to_owned(), "1".to_owned())]
    } else {
        Vec::new()
    };
    let started = Instant::now();
    let status = (ports.spawn)(&runner_spec(
        settings,
        failed.iter().chain(&args.rest).cloned().collect(),
        env,
        &ports.root,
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

/// `refresh`: runs the whole suite with every test file recording what it touches, audits the old map against the
/// new record, then rebuilds the map from it. Heavy by definition, so it queues.
pub fn refresh(
    rest: &[String],
    all_tests: &[String],
    settings: &TestSettings,
    ports: &RunPorts<'_>,
    graph: Graph<'_>,
) -> Result<i32, Refusal> {
    require_runner(settings, all_tests)?;
    require_artifacts(settings, &ports.root)?;
    if all_tests.is_empty() {
        return Err(Refusal {
            code: "no-tests",
            detail: "no test file matches verify.tests.node.files: there is nothing to record"
                .to_owned(),
        });
    }
    let hold = (ports.queue)().map_err(|detail| Refusal {
        code: "queue-unavailable",
        detail,
    })?;
    let scratch = ports.runtime().join("tmp");
    let _ = std::fs::create_dir_all(&scratch);
    let pid = std::process::id();
    let record = scratch.join(format!("test-deps-{pid}.jsonl"));
    let failed_log = scratch.join(format!("test-failed-{pid}.txt"));
    let env = vec![
        (
            DEP_RECORD_ENV.to_owned(),
            record.to_string_lossy().into_owned(),
        ),
        (
            FAILED_FILES_ENV.to_owned(),
            failed_log.to_string_lossy().into_owned(),
        ),
        (QUEUE_HELD_ENV.to_owned(), "1".to_owned()),
    ];
    let status = (ports.spawn)(&runner_spec(settings, rest.to_vec(), env, &ports.root));
    let out = (|| {
        if let Some(code) = interrupted() {
            return code;
        }
        if !record.exists() {
            eprintln!("coding test refresh: the run recorded nothing, the map is unchanged");
            return if status == 0 { 1 } else { status };
        }
        let sha = commit_and_tree(&ports.root, "HEAD")
            .ok()
            .map(|(sha, _)| sha);
        let records = depmap::read_records(&record).unwrap_or_default();
        let stored = depmap::build(&records, sha.clone(), &now(), &settings.rust_artifacts);
        let map_path = ports.main.join(DEP_MAP_PATH);
        // The old map is read before it is replaced: it is what the audit judges.
        let old: Option<DepMap> = depmap::read(&map_path).ok();
        let new = depmap::spelled_out(&stored, "the new map").unwrap_or_default();
        let failed = read_failed(&failed_log, &ports.root, all_tests);
        let line = audit(
            old.as_ref(),
            &new,
            sha.as_deref().unwrap_or("HEAD"),
            &failed,
            all_tests,
            &ports.root,
            graph,
        );
        append_line(&ports.main.join(AUDIT_PATH), &line);
        print!("{}", render_audit(&line));
        let written = depmap::with_lock(&ports.main, MAP_LOCK_WAIT_MS, || {
            depmap::write_atomic(&map_path, &stored)
        });
        match written.and_then(|r| r) {
            Ok(()) => {
                println!(
                    "coding test refresh: wrote {}: {} test files at {}{}",
                    map_path.display(),
                    new.tests.len(),
                    sha.as_deref().unwrap_or("unknown commit"),
                    if status == 0 {
                        String::new()
                    } else {
                        format!(" (the run exited {status}: a failing file records only what it reached before failing)")
                    }
                );
                status
            }
            Err(error) => {
                eprintln!("coding test refresh: the map was not written: {error}");
                if status == 0 {
                    1
                } else {
                    status
                }
            }
        }
    })();
    let _ = std::fs::remove_file(&record);
    let _ = std::fs::remove_file(&failed_log);
    drop(hold);
    Ok(out)
}

/// `report`: what the recorded runs say, as text, and the summary.
pub fn report(main: &Path) -> (String, Value) {
    let entries = read_json_lines(&main.join(RUN_METRICS_PATH));
    let summary = summarize_runs(&entries);
    if entries.is_empty() {
        return (
            "coding test report: no recorded runs yet (a `run` writes one line each)\n".to_owned(),
            summary,
        );
    }
    let percent = |v: &Value| {
        v.as_f64()
            .map_or("n/a".to_owned(), |x| format!("{}%", (x * 100.0).round()))
    };
    let reasons: Vec<String> = summary["fullReasons"]
        .as_array()
        .into_iter()
        .flatten()
        .take(3)
        .map(|r| format!("{} x{}", r["why"].as_str().unwrap_or_default(), r["count"]))
        .collect();
    let text = format!(
        "runs: {}; ran the whole suite: {}{}\nwall seconds per run: median {}, p90 {}\nselected share of the suite (selected runs): median {}; heavy files deferred in total: {}\n",
        summary["runs"],
        percent(&summary["fullShare"]),
        if reasons.is_empty() {
            String::new()
        } else {
            format!(" ({})", reasons.join("; "))
        },
        summary["wallMedian"],
        summary["wallP90"],
        percent(&summary["selectedShareMedian"]),
        summary["deferredTotal"],
    );
    (text, summary)
}

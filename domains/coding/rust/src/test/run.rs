//! `fgos coding test run|report`: run what a plan selects (the project's Node runner over the chosen files,
//! `cargo test` over the chosen crates), inside the machine-wide `full-suite` queue when the job is as big as a
//! suite, else with its cargo child in one of the queue's build seats; keep what each unit depended on; summarise
//! the recorded runs.
//!
//! The pack's contract with the project's runner is an environment protocol whose names do not change: the runner
//! gets the chosen files and then the arguments after `--`, names each failing file in `FGOS_TEST_FAILED_FILES_TO`,
//! records dependencies to `FGOS_TEST_DEP_RECORD_TO` when set, and never queues under `FGOS_FULL_SUITE_QUEUE_HELD=1`.
//! It exits 1 when failing tests are all that is red: only that status is rerun, so any other red (a guard of the
//! runner, a signal) stands.
//! Every child runs with no shell, stdin closed, in its own process group; a SIGINT or SIGTERM the pack receives is
//! forwarded to the running child's group, the pack waits for it, releases the queue only then, and exits `128+n`.

use super::adapter::{self, Adapter, CompileCache, ReadyRequest, RunOutcome, RunRequest, Unit};
use super::adapters::node::ID as NODE_SIDE;
use super::adapters::rust::ID as CARGO_SIDE;
use super::changes::{commit_and_tree, is_ancestor};
use super::fingerprint::{Files, Stand};
use super::keep::{self, Asked};
use super::outcome;
use super::plan::{self, holds_suite, render_text, PlanInput, PlanOutcome, Scope};
use super::seats::{self, TestSeats, SEATS_ENV};
use super::select::{read_json_lines, summarize_runs};
use super::store;
use crate::settings::TestSettings;
use fgos_host_runtime::verify_contract::{
    append_check_report, CheckReport, TestIdentity, TestNames,
};
use fgos_process::facts::{MachinePressure, PressureReading};
use fgos_run_supervisor::machine_capacity::{
    drop_run, seats_held, RunAgents, RunPressure, RunRecord,
};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

/// From this many chosen test files a run is a suite-sized job.
pub const HEAVY_NODE_FILES: usize = 100;
/// From this many crates a `cargo test -p ...` is a suite-sized job of its own.
pub const HEAVY_CRATES: usize = 6;
pub const QUEUE_HELD_ENV: &str = "FGOS_FULL_SUITE_QUEUE_HELD";
pub const QUEUE_SWITCH_ENV: &str = "FGOS_FULL_SUITE_QUEUE";
/// The run metrics file, relative to the main checkout (the Node selector's name, so history stays).
pub const RUN_METRICS_PATH: &str = ".fgos/runtime/test-affected-runs.jsonl";
/// The default of `verify.machine.compilesAtOnce`: the most cargo builds the `full-suite` queue lets run at once on
/// the machine, its suite seat (a suite-sized job) plus the build seats beside it (a light run's cargo child). Each
/// build gets [`cargo_build_jobs`] jobs, so the builds the queue admits together use about the machine's cores, not a
/// multiple of them.
pub const CARGO_SLOTS: usize = 3;
/// The default of `verify.machine.compileSeatWaitSeconds`: how long a light run's cargo child waits for a build seat
/// before it builds without one (fail open: a seat that never frees must not stop every build).
pub const BUILD_SEAT_WAIT: std::time::Duration = std::time::Duration::from_secs(600);
/// How often a waiting run tries the queue again.
const QUEUE_POLL: std::time::Duration = std::time::Duration::from_secs(2);
/// How long a finished child's stderr copy may take to drain.
const TEE_DRAIN: std::time::Duration = std::time::Duration::from_secs(5);

/// What `run` was asked.
#[derive(Debug, Clone, PartialEq)]
pub struct RunArgs {
    pub base: String,
    /// An adapter's name: run only that one.
    pub only: Option<String>,
    /// The runner arguments after `--`.
    pub rest: Vec<String>,
    /// Run only the tests of these names (`FGOS_TEST_ONLY_NAMES`); empty: no narrowing.
    pub only_tests: Vec<String>,
    /// The verify report to add this run's test count to.
    pub report: Option<PathBuf>,
    /// The run proves one unit or one branch: a heavy one takes a build seat, not the machine-wide suite seat.
    pub shared: bool,
    /// `--record`: record what each test reads, which selection later narrows by. Watching costs time, so only the
    /// run that renews the lists asks for it.
    pub record: bool,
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
    /// When set, the child's stdout still reaches the caller and is also copied to this file.
    pub stdout_copy: Option<PathBuf>,
    /// Send the child's stdout to the caller's stderr, so the caller's stdout holds only its own answer.
    pub stdout_to_stderr: bool,
}

/// A hold on a seat of the `full-suite` queue; dropping it releases the seat.
pub type Hold = Box<dyn std::any::Any>;

/// Which seat of the `full-suite` queue a run asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    /// A suite-sized job: the queue lock itself (seat 0, the one the Node door takes too), waited for however long,
    /// held across the Node and cargo runs.
    Suite,
    /// A light run's cargo child: any free build seat beside the suite seat, waited for at most `wait`,
    /// then none (the build runs without a seat and says so).
    Build { wait: std::time::Duration },
}

/// Cargo's job count for one build: the machine's cores shared by the `slots` builds the queue admits at once, at
/// least 1.
pub fn cargo_build_jobs(slots: u64) -> usize {
    let slots = usize::try_from(slots).unwrap_or(usize::MAX).max(1);
    (std::thread::available_parallelism().map_or(1, |n| n.get()) / slots).max(1)
}

/// The machine's pressure totals at one moment, `at` counted from any fixed origin: two snapshots give the mean of
/// the time between them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PressureSnapshot {
    pub at: Duration,
    pub totals: MachinePressure,
}

/// The production pressure reader.
pub fn pressure_now() -> PressureSnapshot {
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    PressureSnapshot {
        at: ORIGIN.get_or_init(Instant::now).elapsed(),
        totals: fgos_process::facts::machine_pressure(),
    }
}

/// The production count of agents: the seats held on the machine, `None` when a pool cannot be read.
pub fn agents_now() -> Option<u64> {
    seats_held(&fgos_holder_lock::lock_root()).total()
}

/// The mean percent of each resource between two snapshots; an unknown one stays unknown.
pub(crate) fn mean_pressure(before: PressureSnapshot, after: PressureSnapshot) -> RunPressure {
    let mean = |from: Option<PressureReading>, to: Option<PressureReading>| {
        fgos_process::facts::mean_pressure_percent(
            from?.total_us,
            to?.total_us,
            after.at.checked_sub(before.at)?,
        )
    };
    RunPressure {
        disk: mean(before.totals.disk, after.totals.disk),
        memory: mean(before.totals.memory, after.totals.memory),
        cpu: mean(before.totals.cpu, after.totals.cpu),
    }
}

/// What a run reaches outside itself: children, the queue, the machine's facts and the main checkout's run files.
/// Production fills them in the CLI; a test passes fakes.
pub struct RunPorts<'a> {
    pub spawn: &'a dyn Fn(&ChildSpec) -> i32,
    pub queue: &'a dyn Fn(Seat) -> Result<Hold, String>,
    /// The machine's pressure totals now ([`pressure_now`]).
    pub pressure: &'a dyn Fn() -> PressureSnapshot,
    /// The seats held on the machine now ([`agents_now`]).
    pub agents: &'a dyn Fn() -> Option<u64>,
    /// The checkout the tests run in.
    pub root: PathBuf,
    /// The main checkout: its `.fgos/runtime` holds the result store, the metrics and the scratch files.
    pub main: PathBuf,
    /// The opt-in local compile cache, asked once right before the cargo child starts (`adapters::rust::compile_cache`).
    pub compile_cache: &'a dyn Fn() -> Option<CompileCache>,
    /// The project's adapters.
    pub adapters: &'a [Box<dyn Adapter>],
    /// The machine's test seats and compile limits.
    pub seats: &'a TestSeats,
}

/// A refusal by code: the CLI prints `fgos: error: <code>: <detail>` with the `precondition` exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub detail: String,
}

/// A project whose adapters give nothing to run is told so: it is never a green run of nothing. An adapter that
/// does not say what it holds is something to run.
fn require_tests(listed: &[Option<Vec<Unit>>], root: &Path) -> Result<(), Refusal> {
    if listed
        .iter()
        .all(|units| units.as_ref().is_some_and(Vec::is_empty))
    {
        return Err(Refusal {
            code: "no-tests-declared",
            detail: format!(
                "nothing to run in {}: no file matches verify.tests.node.files and there is no Cargo workspace; \
                 declare the project's own verify command (capabilities.<capability>.unitVerify) or its tests",
                root.display()
            ),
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

/// Records an interrupt the pack caught, so the run ends `128+n` once its child is waited for.
pub(crate) fn note_interrupt(caught: fgos_process::interrupt::Interrupt) {
    use fgos_process::interrupt::Interrupt;
    let number = match caught {
        Interrupt::Interrupt => 2,
        Interrupt::Terminate => 15,
    };
    INTERRUPTED.store(number, Ordering::SeqCst);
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
    if spec.stdout_to_stderr {
        command.stdout(std::io::stderr());
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let copy_of = |path: &Option<PathBuf>, stream: &str| -> Option<std::fs::File> {
        let path = path.as_ref()?;
        std::fs::File::create(path)
            .map_err(|error| {
                eprintln!(
                    "coding test: {stream} not copied: {}: {error}",
                    path.display()
                );
            })
            .ok()
    };
    let out_copy = copy_of(&spec.stdout_copy, "stdout");
    let err_copy = copy_of(&spec.stderr_copy, "stderr");
    if out_copy.is_some() {
        command.stdout(Stdio::piped());
    }
    if err_copy.is_some() {
        command.stderr(Stdio::piped());
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("coding test: {} could not start: {error}", spec.program);
            return 127;
        }
    };
    let to_stderr = spec.stdout_to_stderr;
    let tees: Vec<_> = [
        out_copy.zip(child.stdout.take()).map(|(file, from)| {
            std::thread::spawn(move || {
                if to_stderr {
                    tee(from, file, std::io::stderr())
                } else {
                    tee(from, file, std::io::stdout())
                }
            })
        }),
        err_copy
            .zip(child.stderr.take())
            .map(|(file, from)| std::thread::spawn(move || tee(from, file, std::io::stderr()))),
    ]
    .into_iter()
    .flatten()
    .collect();
    let record = fgos_process::facts::identity_of_child(fgos_process::ProcId(child.id()))
        .map(|tuple| tuple.to_record());
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                // The copy ends when every holder of the pipe closes it; a process the child left behind may keep
                // it open, so the wait is bounded and the copy holds what the child itself wrote by then.
                let waited = Instant::now();
                while tees.iter().any(|t| !t.is_finished()) && waited.elapsed() < TEE_DRAIN {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                return exit_code(status);
            }
            Ok(None) => {}
            Err(_) => return 1,
        }
        if let Some(caught) = take() {
            let signal = match caught {
                Interrupt::Interrupt => Signal::Int,
                Interrupt::Terminate => Signal::Term,
            };
            note_interrupt(caught);
            if let Some(record) = &record {
                let _ = signal_record_group(record, signal);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Copies one stream of a child to the caller's `through` and to `file` until the child closes it; a failed write
/// to the file stops only the copy, never the passthrough.
fn tee(mut from: impl std::io::Read, mut file: std::fs::File, mut through: impl std::io::Write) {
    use std::io::Write;
    let mut buffer = [0u8; 8192];
    let mut copying = true;
    while let Ok(n) = from.read(&mut buffer) {
        if n == 0 {
            break;
        }
        let _ = through.write_all(&buffer[..n]);
        let _ = through.flush();
        copying = copying && file.write_all(&buffer[..n]).is_ok();
    }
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

/// The production queue: a no-op hold when the caller's run already holds it (`FGOS_FULL_SUITE_QUEUE_HELD=1`), when
/// the run is inside one that holds test seats (`FGOS_TEST_PARALLEL`) or the
/// queue is switched off (`FGOS_FULL_SUITE_QUEUE=off`); else a seat of the `full-suite` queue under the state root:
/// the queue lock itself for [`Seat::Suite`], one of the build seats beside it (`full-suite-<k>.lock`) for
/// [`Seat::Build`], `slots` builds at once with the suite seat (a single one is the suite seat itself). Both are kernel locks, so a holder that dies frees its seat at once. A wait says who holds what.
pub fn full_suite_queue(seat: Seat, slots: u64, wait_file: Option<&Path>) -> Result<Hold, String> {
    use fgos_holder_lock::lock_path;
    if std::env::var(QUEUE_SWITCH_ENV).as_deref() == Ok("off")
        || std::env::var(QUEUE_HELD_ENV).as_deref() == Ok("1")
        || std::env::var_os(SEATS_ENV).is_some()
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
    match seat {
        Seat::Suite => suite_seat(&path, wait_file),
        Seat::Build { wait } => Ok(build_seat(&path, slots, wait, wait_file)),
    }
}

/// The pids holding `resources`, for a waiting run's message.
fn holder_pids(resources: &[fgos_holder_lock::Resource]) -> String {
    use fgos_holder_lock::{holders, HoldersList};
    let pids: Vec<String> = resources
        .iter()
        .filter_map(|resource| match holders(resource) {
            Ok(HoldersList::List(list)) => Some(list),
            _ => None,
        })
        .flatten()
        .map(|holder| holder.pid.0.to_string())
        .collect();
    if pids.is_empty() {
        "holders not listable or just left".to_owned()
    } else {
        format!("pid {}", pids.join(", "))
    }
}

/// Names in the ticket's progress file what this run waits for; `None` clears it.
pub(crate) fn note_wait(wait_file: Option<&Path>, waiting_on: Option<String>) {
    let Some(path) = wait_file else { return };
    let mut fields = serde_json::Map::new();
    fields.insert(
        "waitingOn".to_owned(),
        waiting_on.map_or(Value::Null, Value::from),
    );
    fgos_run_supervisor::ticket_progress::record_at(path, &fields);
}

/// Seat 0, the queue lock, waited for in rounds of [`QUEUE_POLL`].
fn suite_seat(path: &Path, wait_file: Option<&Path>) -> Result<Hold, String> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
    let resource = Resource::new("full-suite", path);
    let mut announced: Option<String> = None;
    loop {
        match acquire(
            &resource,
            Mode::Ex,
            Wait::Ms(QUEUE_POLL.as_millis() as u64),
            fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
        ) {
            Acquire::Acquired(handle) => {
                if announced.is_some() {
                    note_wait(wait_file, None);
                }
                return Ok(Box::new(handle));
            }
            Acquire::Unavailable { detail, .. } => {
                return Err(format!(
                    "lock-driver-unavailable: {detail} -- the full-suite queue needs it; set {QUEUE_SWITCH_ENV}=off to run without queuing."
                ))
            }
            _ => {
                if fgos_process::interrupt::take().is_some() {
                    return Err("interrupted while waiting for the full-suite queue".to_owned());
                }
                let holder = holder_pids(std::slice::from_ref(&resource));
                if announced.as_deref() != Some(holder.as_str()) {
                    eprintln!("coding test: another full-suite run holds the machine-wide queue ({holder}) -- waiting. Set {QUEUE_SWITCH_ENV}=off to skip the queue.");
                    note_wait(
                        wait_file,
                        Some(format!("queued for the full-suite lock held by {holder}")),
                    );
                    announced = Some(holder);
                }
            }
        }
    }
}

/// The first free build seat, tried every [`QUEUE_POLL`] for at most `wait`. Fails open: with no seat by then, or
/// no lock driver, the build runs without one and says so. An interrupt while waiting is recorded for the run's exit
/// and answers no seat; the run then starts no cargo child.
fn build_seat(
    suite: &Path,
    slots: u64,
    wait: std::time::Duration,
    wait_file: Option<&Path>,
) -> Hold {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
    let mut seats: Vec<Resource> = (1..slots)
        .map(|k| {
            Resource::new(
                "full-suite",
                suite.with_file_name(format!("full-suite-{k}.lock")),
            )
        })
        .collect();
    if seats.is_empty() {
        seats.push(Resource::new("full-suite", suite));
    }
    let started = Instant::now();
    let mut announced = false;
    loop {
        for seat in &seats {
            match acquire(seat, Mode::Ex, Wait::Try, 0) {
                Acquire::Acquired(handle) => {
                    if announced {
                        note_wait(wait_file, None);
                    }
                    return Box::new(handle);
                }
                Acquire::Unavailable { detail, .. } => {
                    eprintln!("coding test: no build slot (lock-driver-unavailable: {detail}) -- building without one.");
                    return Box::new(());
                }
                _ => {}
            }
        }
        if let Some(caught) = fgos_process::interrupt::take() {
            note_interrupt(caught);
            return Box::new(());
        }
        if started.elapsed() >= wait {
            eprintln!(
                "coding test: no build slot freed in {} s -- building without one.",
                wait.as_secs()
            );
            return Box::new(());
        }
        if !announced {
            eprintln!(
                "coding test: waiting for a build slot, {} running ({}). Set {QUEUE_SWITCH_ENV}=off to skip the queue.",
                seats.len(),
                holder_pids(&seats)
            );
            note_wait(
                wait_file,
                Some(format!(
                    "queued for a build seat, all held: {}",
                    holder_pids(&seats)
                )),
            );
            announced = true;
        }
        std::thread::sleep(QUEUE_POLL.min(wait.saturating_sub(started.elapsed())));
    }
}

/// What one adapter is given to run.
struct Job {
    adapter: String,
    /// The units chosen; `None` is all of them.
    units: Option<Vec<String>>,
    /// Every unit the adapter listed.
    listed: Vec<Unit>,
    /// The adapter said what it lists.
    known: bool,
    builds: bool,
    reports_every_unit: bool,
}

impl Job {
    /// How many units the job runs; `None` when it is all of a number nobody knows.
    fn size(&self) -> Option<usize> {
        match &self.units {
            Some(units) => Some(units.len()),
            None => (!self.listed.is_empty()).then_some(self.listed.len()),
        }
    }

    /// The units the job was to run, each with the tests it listed, where it did.
    fn asked(&self) -> Vec<Unit> {
        match &self.units {
            None => self.listed.clone(),
            Some(units) => units
                .iter()
                .map(|name| {
                    let listed = self.listed.iter().find(|u| u.name == *name);
                    listed.cloned().unwrap_or_else(|| Unit {
                        name: name.clone(),
                        tests: None,
                    })
                })
                .collect(),
        }
    }
}

/// What a plan runs, read once so the queue rule and the run cannot disagree. An adapter is off when `--only` names
/// another, or when it has nothing to run: no unit listed, or a selection that reaches none of them.
fn jobs(
    plan: &PlanOutcome,
    args: &RunArgs,
    adapters: &[Box<dyn Adapter>],
    listed: &[Option<Vec<Unit>>],
) -> Vec<Job> {
    let mut out = Vec::new();
    for (adapter, listed) in adapters.iter().zip(listed) {
        let name = adapter.name();
        if args.only.as_deref().is_some_and(|only| only != name)
            || listed.as_ref().is_some_and(Vec::is_empty)
        {
            continue;
        }
        let units = match plan.adapter(name).filter(|_| !plan.full) {
            None if plan.full => None,
            // The plan found no unit of it to choose from.
            None => continue,
            Some(entry) => match &entry.units {
                None => None,
                Some(units) if units.len() == entry.choices => None,
                Some(units) if units.is_empty() => continue,
                Some(units) => Some(units.clone()),
            },
        };
        out.push(Job {
            adapter: name.to_owned(),
            units,
            listed: listed.clone().unwrap_or_default(),
            known: listed.is_some(),
            builds: adapter.builds(),
            reports_every_unit: adapter.reports_every_unit(),
        });
    }
    out
}

/// A suite-sized run: an adapter whose chosen units reach its `suiteSizedFrom`, or the whole of the Cargo
/// workspace. An adapter with none is never suite-sized.
fn heavy(jobs: &[Job], settings: &TestSettings) -> bool {
    jobs.iter().any(|job| {
        let from = settings
            .adapters
            .get(&job.adapter)
            .and_then(|a| a.suite_sized_from);
        let size = match (job.adapter.as_str(), &job.units) {
            (CARGO_SIDE, None) => return from.is_some(),
            (CARGO_SIDE, Some(units)) => Some(units.len()),
            _ => job.size(),
        };
        from.zip(size)
            .is_some_and(|(from, size)| size as u64 >= from)
    })
}

pub(crate) fn now() -> String {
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

/// The run's test count: what the sides that say add up to; unknown when a side does not say and the others add to
/// nothing, so silence is never read as zero. No side run is zero.
fn total_tests(counts: &[Option<u64>]) -> Option<u64> {
    let known: u64 = counts.iter().flatten().sum();
    (known > 0 || counts.iter().all(Option::is_some)).then_some(known)
}

/// Runs `plan`: prints it, then (inside the queue when the job is heavy) each adapter over what was chosen for it,
/// appends one metrics line and puts one record in the project's capacity inbox.
pub fn run(
    plan: &PlanOutcome,
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
) -> Result<i32, Refusal> {
    // What each adapter listed for the plan, else what it says now.
    let listed = ports
        .adapters
        .iter()
        .map(|adapter| match plan.listed.get(adapter.name()) {
            Some(units) => Ok(Some(units.clone())),
            None => adapter::listed_units(adapter.as_ref(), &ports.root, settings),
        })
        .collect::<Result<Vec<_>, String>>()
        .map_err(|detail| Refusal {
            code: "tests-not-listed",
            detail,
        })?;
    require_tests(&listed, &ports.root)?;
    for (adapter, listed) in ports.adapters.iter().zip(&listed) {
        let names: Vec<String> = listed.iter().flatten().map(|u| u.name.clone()).collect();
        adapter.ready(&ReadyRequest {
            root: &ports.root,
            settings,
            listed: &names,
            selected: args
                .only
                .as_deref()
                .is_none_or(|only| only == adapter.name()),
        })?;
    }
    print!("{}", render_text(plan));
    let jobs = jobs(plan, args, ports.adapters, &listed);
    let waited = Instant::now();
    // A unit's or a branch's proof never holds the machine alone: it shares the build seats, so one plan does not
    // stop behind another's. A release and a run that certifies the trunk keep the suite seat.
    let asked = if args.shared {
        Seat::Build {
            wait: ports.seats.compile_seat_wait,
        }
    } else {
        Seat::Suite
    };
    let hold = if heavy(&jobs, settings) {
        Some((ports.queue)(asked).map_err(|detail| Refusal {
            code: "queue-unavailable",
            detail,
        })?)
    } else {
        None
    };
    let suite_wait = hold.as_ref().map(|_| waited.elapsed().as_secs_f64());
    let hold = RefCell::new(hold);
    let status = run_body(plan, args, settings, ports, jobs, suite_wait, &hold);
    drop(hold);
    let status = status?;
    Ok(interrupted().unwrap_or(status))
}

/// Whether `name` asks for the test a result calls `ran`; a printed mark after it is no part of it.
fn named_by(name: &str, ran: &str) -> bool {
    name.strip_prefix(ran).is_some_and(|mark| {
        ["", " - should panic", " - compile fail", " - compile"].contains(&mark)
    })
}

/// The listed tests of one job that its outcome does not answer, and whether that was compared with a full list. A
/// run that cannot name everything it ran calls nothing missing.
fn unanswered(job: &Job, outcome: &RunOutcome, args: &RunArgs) -> (Vec<TestIdentity>, bool) {
    // The caller's runner arguments may leave tests out.
    if !args.rest.is_empty() {
        return (Vec::new(), false);
    }
    let Ok(results) = outcome::by_identity(&outcome.results) else {
        return (Vec::new(), false);
    };
    let asked_names = |missing: &mut Vec<TestIdentity>| {
        if !args.only_tests.is_empty() {
            missing.retain(|t| args.only_tests.contains(&t.name));
        }
    };
    // What the adapter could list only once it had built: not all there is to run, so nothing is judged whole by it.
    if let Some(built) = &outcome.listed {
        let mut missing = outcome::missing(&job.adapter, built, &results);
        asked_names(&mut missing);
        return (missing, false);
    }
    if outcome.partial {
        return (Vec::new(), false);
    }
    let asked = job.asked();
    // A unit without test names is judged by its results, and a narrowing by name may leave it none.
    let by_unit = job.reports_every_unit && args.only_tests.is_empty();
    let judged = job.known && asked.iter().all(|u| u.tests.is_some() || by_unit);
    let mut missing = outcome::missing(&job.adapter, &asked, &results);
    asked_names(&mut missing);
    (missing, judged)
}

/// No outcome is green over a listed test without a result, a failing result or a failure without a name, whatever
/// its exit code said. A missing test is named by the report's `missing` list; a reader of the log has no name for
/// it, so the log says the red is not all named.
fn hold_red(adapter: &str, outcome: &mut RunOutcome, missing: &[TestIdentity]) {
    let why = if !missing.is_empty() {
        format!("{} listed test(s) have no result", missing.len())
    } else if outcome.status != 0 {
        return;
    } else if !outcome.unnamed.is_empty() {
        "a failure without a name behind a green exit".to_owned()
    } else if outcome
        .results
        .iter()
        .any(|r| r.status == outcome::Status::Failed)
    {
        "a failing test behind a green exit".to_owned()
    } else {
        return;
    };
    eprintln!("coding test: {adapter}: {why} -- the run is red.");
    report_unnamed_failure(adapter);
    if outcome.status == 0 {
        outcome.status = 1;
    }
}

/// The count and names of a run for the verify report. The names are the whole failure when every red adapter named
/// a failing test and nothing else of it is red (`unnamed`: a listed or named test gave no result); a green run has no
/// red. `by` is `None` when two results share an identity.
fn check_report(
    count: u64,
    outcomes: &[(String, RunOutcome)],
    by: Option<&BTreeMap<TestIdentity, outcome::Status>>,
    missing: Vec<TestIdentity>,
    deferred: Vec<TestIdentity>,
    judged: bool,
    unnamed: bool,
) -> CheckReport {
    let mut names = by.map_or_else(TestNames::default, outcome::names);
    let named = |o: &RunOutcome| {
        o.unnamed.is_empty()
            && (o.status == 0
                || o.results
                    .iter()
                    .any(|r| r.status == outcome::Status::Failed))
    };
    let whole = !unnamed
        && by.is_some()
        && outcomes.iter().all(|(_, o)| named(o))
        && interrupted().is_none();
    names.missing = missing;
    names.deferred = deferred;
    CheckReport {
        tests_run: count,
        names,
        names_are_whole_failure: whole,
        // An interrupted run may have left a job out.
        missing_judged: judged && by.is_some() && interrupted().is_none(),
    }
}

fn run_body(
    plan: &PlanOutcome,
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
    mut jobs: Vec<Job>,
    suite_wait: Option<f64>,
    suite: &RefCell<Option<Hold>>,
) -> Result<i32, Refusal> {
    let queued = suite_wait.is_some();
    let mut status = 0;
    // The whole run's facts, from before the first child.
    let agents_start = (ports.agents)();
    let pressure_start = (ports.pressure)();
    let ran_from = Instant::now();
    let before = Stand::read(&ports.root);
    let clean_at_start = before.as_ref().is_some_and(|b| b.dirty.is_empty());
    let build_output: Vec<&str> = ports
        .adapters
        .iter()
        .flat_map(|a| a.build_output().iter().copied())
        .collect();
    let files = Files::read(&ports.root, &build_output);
    // After a whole run: what would the selection against the last green trunk run have chosen, asked before this
    // run's lists join the store.
    let narrowed = args.only.is_some() || !args.rest.is_empty() || !args.only_tests.is_empty();
    let trunk = (plan.full && !narrowed)
        .then(|| last_green_trunk_run(ports))
        .flatten()
        .map(|sha| (selection_since(&sha, plan, settings, ports), sha));
    // What needs no build runs first, so no build seat is held over it.
    jobs.sort_by_key(|job| job.builds);
    let mut outcomes: Vec<(String, RunOutcome)> = Vec::new();
    let mut missing: Vec<TestIdentity> = Vec::new();
    let mut judged = true;
    // Something is red that no result names: a listed or named test that never answered.
    let mut unnamed_red = false;
    let seat: RefCell<Option<Hold>> = RefCell::new(None);
    // Whatever a job still does once its tests have ended needs no seat of the queue.
    let release = || {
        seat.borrow_mut().take();
        suite.borrow_mut().take();
    };
    let mut build_wait = None;
    let mut asked: Vec<Asked> = Vec::new();
    for (index, job) in jobs.iter().enumerate() {
        if job.builds && interrupted().is_some() {
            continue;
        }
        // A light run's build takes a build seat; a suite-sized run's already holds the suite seat.
        if job.builds && !queued && seat.borrow().is_none() {
            let waited = Instant::now();
            *seat.borrow_mut() = Some(
                (ports.queue)(Seat::Build {
                    wait: ports.seats.compile_seat_wait,
                })
                .unwrap_or_else(|detail| {
                    eprintln!("coding test: no build slot ({detail}) -- building without one.");
                    Box::new(())
                }),
            );
            build_wait = Some(waited.elapsed().as_secs_f64());
            if interrupted().is_some() {
                continue;
            }
        }
        let names: Vec<String> = job.listed.iter().map(|u| u.name.clone()).collect();
        asked.push(Asked {
            adapter: job.adapter.clone(),
            units: job.units.clone(),
            listed: names.clone(),
        });
        let adapter =
            adapter::named(ports.adapters, &job.adapter).expect("a job is made from an adapter");
        let run = RunOf {
            args,
            settings,
            ports,
            listed: &names,
            queued,
            release: (index + 1 == jobs.len()).then_some(&release),
        };
        let Some(mut outcome) = run.job(adapter, job)? else {
            continue;
        };
        let (gone, could) = unanswered(job, &outcome, args);
        // A listed test must answer. A unit listed without names must only where the adapter reports every unit.
        let gone_red: Vec<TestIdentity> = gone
            .iter()
            .filter(|t| !t.name.is_empty() || job.reports_every_unit)
            .cloned()
            .collect();
        unnamed_red |= !gone_red.is_empty();
        hold_red(&job.adapter, &mut outcome, &gone_red);
        if status == 0 {
            status = outcome.status;
        }
        missing.extend(gone);
        judged &= could;
        outcomes.push((job.adapter.clone(), outcome));
    }
    drop(seat.take());
    let unrun: Vec<&str> = args
        .only_tests
        .iter()
        .filter(|name| {
            !outcomes.iter().flat_map(|(_, o)| &o.results).any(|r| {
                r.status != crate::test::outcome::Status::Skipped && named_by(name, &r.test.name)
            })
        })
        .map(String::as_str)
        .collect();
    // Judged where the run says what ran: an adapter that could not count its tests answers for them itself.
    let counted: Vec<Option<u64>> = outcomes
        .iter()
        .flat_map(|(_, o)| o.counts.iter().copied())
        .collect();
    if !unrun.is_empty() && total_tests(&counted).is_some() && interrupted().is_none() {
        eprintln!(
            "coding test: {} named test(s) never ran: {}",
            unrun.len(),
            unrun.join(", ")
        );
        report_unnamed_failure("results");
        unnamed_red = true;
        if status == 0 {
            status = 1;
        }
    }
    // Two results with one identity are an error of the run: it ends red, whether or not anybody reads a report.
    let results: Vec<_> = outcomes
        .iter()
        .flat_map(|(_, o)| o.results.iter().cloned())
        .collect();
    let by = match outcome::by_identity(&results) {
        Ok(by) => Some(by),
        Err(why) => {
            eprintln!("coding test: {why} -- the run is red and no name is reported.");
            report_unnamed_failure("results");
            if status == 0 {
                status = 1;
            }
            None
        }
    };
    let counts: Vec<Option<u64>> = outcomes
        .iter()
        .flat_map(|(_, o)| o.counts.iter().copied())
        .collect();
    let tests_run = total_tests(&counts);
    match tests_run {
        Some(0) => println!("coding test: no test ran -- this proves nothing"),
        Some(count) => println!("coding test: {count} test(s) ran"),
        None => println!("coding test: the number of tests that ran is not known"),
    }
    let mut answers = Vec::new();
    // Kept once, after the last child. Two results of one name cannot be told apart, so nothing is kept of their
    // unit; an interrupted run may have left anything out, so nothing is kept of it.
    let mut seen = std::collections::BTreeSet::new();
    let ambiguous: std::collections::BTreeSet<(String, String)> = results
        .iter()
        .filter(|r| !seen.insert(&r.test))
        .map(|r| (r.test.adapter.clone(), r.test.suite.clone()))
        .collect();
    if !outcomes.is_empty() && interrupted().is_none() {
        answers = keep::keep(&keep::Ran {
            root: &ports.root,
            main: &ports.main,
            settings,
            adapters: ports.adapters,
            outcomes: &outcomes,
            asked: &asked,
            missing: &missing,
            ambiguous: &ambiguous,
            interrupted: interrupted().is_some(),
            filtered: !args.only_tests.is_empty() || !args.rest.is_empty(),
            before,
            files,
        });
    }
    if let (Some(report), Some(count)) = (&args.report, tests_run) {
        // What the plan left for a whole run: a unit each, with no test name.
        let deferred = plan
            .adapters
            .iter()
            .filter(|a| !plan.full && args.only.as_deref().is_none_or(|only| only == a.name))
            .flat_map(|a| {
                a.deferred.iter().map(|unit| TestIdentity {
                    adapter: a.name.clone(),
                    suite: unit.clone(),
                    classname: String::new(),
                    name: String::new(),
                })
            })
            .collect();
        let line = check_report(
            count,
            &outcomes,
            by.as_ref(),
            missing,
            deferred,
            judged,
            unnamed_red,
        );
        if let Err(error) = append_check_report(report, &line) {
            eprintln!(
                "coding test: test count not reported: {}: {error}",
                report.display()
            );
        }
    }
    let pressure = mean_pressure(pressure_start, (ports.pressure)());
    let ran_seconds = ran_from.elapsed().as_secs_f64();
    let agents = RunAgents {
        start: agents_start,
        end: (ports.agents)(),
    };
    let of = |name: &str| outcomes.iter().find(|(n, _)| n == name).map(|(_, o)| o);
    let (node, cargo) = (of(NODE_SIDE), of(CARGO_SIDE));
    let node_job = jobs.iter().find(|j| j.adapter == NODE_SIDE);
    let node_files = node_job.and_then(Job::size).unwrap_or(0);
    let cargo_seconds = cargo.map(|o| o.seconds);
    let cargo_cpu_seconds = cargo.and_then(|o| o.cpu_seconds);
    let cargo_status = cargo.map(|o| o.status);
    let cache = cargo.and_then(|o| o.cache.clone());
    let slot_wait = cargo.and(build_wait.or(suite_wait));
    let rust = listed_side(ports, CARGO_SIDE).then(|| {
        match jobs.iter().find(|j| j.adapter == CARGO_SIDE) {
            None => json!("none"),
            Some(job) => job
                .units
                .as_ref()
                .map_or(json!("all"), |units| json!({"tests": units.len()})),
        }
    });
    let all = plan.all_tests.len();
    let node_plan = plan.adapter(NODE_SIDE).filter(|_| !plan.full);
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
        "selected": if plan.full { all } else { node_plan.map_or(0, |a| a.reasons.len()) },
        "run": node_files,
        "deferred": node_plan.map_or(0, |a| a.deferred.len()),
    });
    line["rust"] = json!(rust);
    // Both answers for every unit the plan knows, each reason with the units it was given for.
    let mut reasons = serde_json::Map::new();
    for adapter in plan.adapters.iter().filter(|_| !plan.full) {
        let mut by_reason: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (unit, why) in &adapter.reasons {
            by_reason.entry(why).or_default().push(unit);
        }
        for unit in &adapter.left {
            by_reason.entry(NOT_CHOSEN).or_default().push(unit);
        }
        reasons.insert(adapter.name.clone(), json!(by_reason));
    }
    line["reasons"] = Value::Object(reasons);
    let mut skip_answers: BTreeMap<&str, BTreeMap<&str, Vec<&str>>> = BTreeMap::new();
    for answer in &answers {
        let of_adapter = skip_answers.entry(&answer.adapter).or_default();
        of_adapter.entry(answer.why).or_default().push(&answer.unit);
    }
    line["skipAnswers"] = json!(skip_answers);
    line["wouldSkip"] = json!({
        "units": answers.iter().filter(|a| a.skippable).count(),
        "millis": answers.iter().filter(|a| a.skippable).map(|a| a.millis).sum::<u64>(),
        "totalMillis": answers.iter().map(|a| a.millis).sum::<u64>(),
    });
    line["sameInputReruns"] = json!(answers.iter().filter(|a| a.rerun).count());
    line["contradictions"] = json!(answers.iter().filter(|a| a.contradiction).count());
    line["noList"] = json!(plan.adapters.iter().map(|a| a.want_of_list).sum::<usize>());
    let of_status = |status| {
        results
            .iter()
            .filter(|r: &&outcome::TestResult| r.status == status)
            .count()
    };
    line["results"] = json!({
        "passed": of_status(outcome::Status::Passed),
        "failed": of_status(outcome::Status::Failed),
        "flaky": of_status(outcome::Status::Flaky),
        "skipped": of_status(outcome::Status::Skipped),
        "deferred": plan.adapters.iter().map(|a| a.deferred.len()).sum::<usize>(),
    });
    // A green run of everything on a clean tree is what a later whole run's reds are judged against.
    line["green"] = json!(status == 0 && !narrowed && interrupted().is_none() && clean_at_start);
    if let Some((chosen, sha)) = &trunk {
        let reds = results
            .iter()
            .filter(|r| matches!(r.status, outcome::Status::Failed | outcome::Status::Flaky))
            .map(|r| (r.test.adapter.clone(), r.test.suite.clone()))
            .chain(outcomes.iter().flat_map(|(adapter, outcome)| {
                outcome
                    .unnamed
                    .iter()
                    .filter_map(move |u| Some((adapter.clone(), u.unit.clone()?)))
            }))
            .collect();
        let missed = left_out_reds(chosen, &reds, ports);
        for (adapter, unit) in &missed {
            println!(
                "coding test: the selection against {sha} would have left out a red: {adapter} {unit}"
            );
        }
        line["judgedAgainst"] = json!(sha);
        line["missedReds"] = json!(missed
            .iter()
            .map(|(adapter, unit)| json!({"adapter": adapter, "unit": unit}))
            .collect::<Vec<_>>());
    }
    line["nodeSeconds"] = json!(rounded(node.map(|o| o.seconds)));
    line["cargoSeconds"] = json!(rounded(cargo_seconds));
    line["cargoCpuSeconds"] = json!(rounded(cargo_cpu_seconds));
    // How long the run waited for its queue seat (the suite seat of a suite-sized run, else the cargo child's build
    // seat), and the machine's 1-minute load when the cargo child started and ended: a slow build reads against both.
    line["cargoSlotWaitSeconds"] = json!(rounded(slot_wait));
    line["cargoLoad1m"] = json!(cargo.map(|o| &o.load));
    // The sccache version when the opt-in compile cache served the cargo child, else null. The server is not a child
    // of the run, so `cargoCpuSeconds` leaves out the compiles it ran: compare cached runs with cached runs only.
    line["cargoCompileCache"] = json!(cache.as_ref().map(|c| c.version.clone()));
    line["testsRun"] = json!(tests_run);
    line["nodeStatus"] = json!(node.map(|o| o.status));
    line["cargoStatus"] = json!(cargo_status);
    line["cargoFailedTargets"] = json!(cargo.map(|o| &o.failed_targets));
    if let Some(rerun) = node.and_then(|o| o.rerun.as_ref()) {
        line["rerun"] = rerun.clone();
    }
    if let Some(rerun) = cargo.and_then(|o| o.rerun.as_ref()) {
        line["cargoRerun"] = rerun.clone();
    }
    line["pressure"] = json!(pressure);
    line["agents"] = json!(agents);
    append_line(&ports.main.join(RUN_METRICS_PATH), &line);
    // With a cargo child the record is that child's alone: the machine learns by comparing the seconds of runs of
    // like CPU seconds, which Node time or a wait for a seat would skew.
    let (seconds, pressure) = cargo
        .and_then(|o| Some((o.seconds, o.pressure?)))
        .unwrap_or((ran_seconds, pressure));
    let record = RunRecord {
        seconds,
        cpu_seconds: cargo_cpu_seconds,
        pressure,
        agents,
        standard: cargo_status == Some(0) && cache.is_none(),
    };
    if let Err(error) = drop_run(&ports.main, &record) {
        eprintln!("coding test: run not put in the capacity inbox: {error}");
    }
    Ok(status)
}

/// What every batch of a job is run with.
struct RunOf<'a> {
    args: &'a RunArgs,
    settings: &'a TestSettings,
    ports: &'a RunPorts<'a>,
    listed: &'a [String],
    queued: bool,
    release: Option<&'a dyn Fn()>,
}

impl RunOf<'_> {
    fn batch(
        &self,
        adapter: &dyn Adapter,
        units: Option<&[String]>,
        held: Option<&seats::Held>,
        rerun_limit: usize,
    ) -> Result<RunOutcome, Refusal> {
        adapter.run(&RunRequest {
            root: &self.ports.root,
            main: &self.ports.main,
            settings: self.settings,
            units,
            listed: self.listed,
            only_tests: &self.args.only_tests,
            rest: &self.args.rest,
            queued: self.queued,
            rerun_limit,
            spawn: self.ports.spawn,
            pressure: self.ports.pressure,
            compile_cache: self.ports.compile_cache,
            seats: self.ports.seats,
            held,
            record: self.args.record,
            release_queue: self.release,
        })
    }

    /// Runs one job: a build takes its own seats once built; any other holds them here, over batches of the chosen
    /// units when its adapter can run a part, giving them back between two batches to a run that waits. `None` when a
    /// signal ended the wait before anything ran.
    fn job(&self, adapter: &dyn Adapter, job: &Job) -> Result<Option<RunOutcome>, Refusal> {
        let limit = usize::try_from(self.settings.rerun_limit).unwrap_or(usize::MAX);
        if job.builds {
            return self
                .batch(adapter, job.units.as_deref(), None, limit)
                .map(Some);
        }
        let wanted = self.ports.seats.wanted(&job.adapter, self.settings);
        let mut held = self.ports.seats.take(wanted);
        // The caller's own words and names are not split: only chosen units are.
        let narrowed = !self.args.rest.is_empty() || !self.args.only_tests.is_empty();
        let batches = match &job.units {
            // Without real seats there is nothing to give back between two batches.
            Some(units) if self.ports.seats.takes() && adapter.narrows() && !narrowed => {
                let millis = store::or_said(
                    &self.ports.main,
                    store::unit_times(&self.ports.main, &job.adapter),
                );
                seats::batches(units, &millis)
                    .into_iter()
                    .map(Some)
                    .collect()
            }
            units => vec![units.clone()],
        };
        let mut whole: Option<RunOutcome> = None;
        let mut rerun = 0;
        for (index, units) in batches.iter().enumerate() {
            if index > 0 {
                held.give_way(self.ports.seats);
            }
            if held.count() == 0 || interrupted().is_some() {
                break;
            }
            let outcome = self.batch(
                adapter,
                units.as_deref(),
                Some(&held),
                limit.saturating_sub(rerun),
            )?;
            rerun += outcome
                .rerun
                .as_ref()
                .and_then(|r| r["files"].as_array())
                .map_or(0, Vec::len);
            match &mut whole {
                Some(whole) => whole.absorb(outcome),
                None => whole = Some(outcome),
            }
        }
        Ok(whole)
    }
}

/// A run prints a line starting with this, followed by the part's name, when a part of it failed and it can name no
/// failing test for that part. The active release of another machine reads it from a check's log.
const UNNAMED_FAILURE_LINE: &str = "check failure without test names:";

/// Says that a red side named no failing test or target, so the run's other failing names are not the whole of its
/// red (see [`UNNAMED_FAILURE_LINE`]).
pub(crate) fn report_unnamed_failure(side: &str) {
    println!("{UNNAMED_FAILURE_LINE} {side}");
}

/// The reason recorded for a unit the plan left out.
const NOT_CHOSEN: &str = "nothing it reads changed";

/// Whether the project has the adapter `name`.
fn listed_side(ports: &RunPorts<'_>, name: &str) -> bool {
    adapter::named(ports.adapters, name).is_some()
}

/// The commit of the last recorded green run of everything that the checkout's history holds.
fn last_green_trunk_run(ports: &RunPorts<'_>) -> Option<String> {
    let head = commit_and_tree(&ports.root, "HEAD").ok()?.0;
    read_json_lines(&ports.main.join(RUN_METRICS_PATH))
        .iter()
        .rev()
        .filter(|line| line["mode"] == "full" && line["green"] == true)
        .filter_map(|line| line["sha"].as_str())
        .find(|sha| *sha != head && is_ancestor(&ports.root, sha, &head))
        .map(str::to_owned)
}

/// The selection of the change since the commit `sha`.
fn selection_since(
    sha: &str,
    plan: &PlanOutcome,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
) -> PlanOutcome {
    plan::plan(&PlanInput {
        root: &ports.root,
        main: &ports.main,
        base: sha,
        scope: Scope::Affected,
        defer_over: f64::INFINITY,
        weights: &BTreeMap::new(),
        adapters: ports.adapters,
        settings,
        listed: &plan.listed,
        named_paths: None,
        only_names: &[],
        only_ids: &[],
    })
}

/// The red units that the selection `chosen` leaves out, as `(adapter, unit)`.
fn left_out_reds(
    chosen: &PlanOutcome,
    reds: &std::collections::BTreeSet<(String, String)>,
    ports: &RunPorts<'_>,
) -> Vec<(String, String)> {
    let mut out = std::collections::BTreeSet::new();
    for (adapter, suite) in reds {
        let Some(entry) = chosen.adapter(adapter) else {
            continue;
        };
        let choices = adapter::named(ports.adapters, adapter)
            .and_then(|a| a.choices(&ports.root, chosen.listed.get(a.name()).map(Vec::as_slice)));
        let left = choices
            .iter()
            .flatten()
            .filter(|c| entry.left.contains(&c.name))
            .find(|c| holds_suite(c, suite));
        if let Some(choice) = left {
            out.insert((adapter.to_string(), choice.name.clone()));
        }
    }
    out.into_iter().collect()
}

/// `report`: what the recorded runs say, as text, and the summary.
pub fn report(main: &Path) -> (String, Value) {
    let entries = read_json_lines(&main.join(RUN_METRICS_PATH));
    let mut summary = summarize_runs(&entries);
    let times = store::or_said(main, store::unit_millis(main));
    summary["unitMillisP50"] = json!(times.get(times.len().saturating_sub(1) / 2));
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
        "runs: {}; ran the whole suite: {}{}\nwall seconds per run: median {}, p90 {}\nselected share of the suite (selected runs): median {}; heavy files deferred in total: {}\nskipping proven tests would have saved {} of the measured time; p50 of one unit: {} ms; runs over the same inputs: {}; answers that differed: {}\nnot seen by a fingerprint: {}\n",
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
        percent(&summary["wouldSkipShare"]),
        summary["unitMillisP50"],
        summary["sameInputReruns"],
        summary["contradictions"],
        super::select::LIMITS.join("; "),
    );
    (text, summary)
}

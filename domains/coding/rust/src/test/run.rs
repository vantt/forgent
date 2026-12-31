//! `fgos coding test run|refresh|report`: run what a plan selects (the project's Node runner over the chosen files,
//! `cargo test` over the reached crates), inside the machine-wide `full-suite` queue when the job is as big as a
//! suite, else with its cargo child in one of the queue's build seats; rebuild the dependency map from a recorded
//! whole run; summarise the recorded runs.
//!
//! The pack's contract with the project's runner is an environment protocol whose names do not change: the runner
//! gets the chosen files and then the arguments after `--`, names each failing file in `FGOS_TEST_FAILED_FILES_TO`,
//! records dependencies to `FGOS_TEST_DEP_RECORD_TO` when set, and never queues under `FGOS_FULL_SUITE_QUEUE_HELD=1`.
//! It exits 1 when failing tests are all that is red: only that status is rerun, so any other red (a guard of the
//! runner, a signal) stands.
//! Every child runs with no shell, stdin closed, in its own process group; a SIGINT or SIGTERM the pack receives is
//! forwarded to the running child's group, the pack waits for it, releases the queue only then, and exits `128+n`.

use super::cargo::cargo_tests_ran;
use super::changes::commit_and_tree;
use super::depmap::{self, DepMap, DEP_MAP_PATH};
use super::plan::{audit, render_audit, render_text, Checkout, Graph, PlanOutcome};
use super::select::{read_json_lines, summarize_runs};
use super::toolchain::{side, ChildRequest, Toolchain};
use crate::settings::TestSettings;
use fgos_host_runtime::verify_contract::{append_tests_run, read_report, Report, REPORT_ENV};
use fgos_process::facts::{MachinePressure, PressureReading};
use fgos_run_supervisor::machine_capacity::{
    drop_run, seats_held, RunAgents, RunPressure, RunRecord,
};
use fgos_session_host::release::UNNAMED_FAILURE_LINE;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

/// From this many chosen test files a run is a suite-sized job.
pub const HEAVY_NODE_FILES: usize = 100;
/// From this many crates a `cargo test -p ...` is a suite-sized job of its own.
pub const HEAVY_CRATES: usize = 6;
/// A red Node run naming at most this many failing files, or a red cargo run naming at most this many failing
/// targets, runs them once more.
pub const RERUN_LIMIT: usize = 10;
pub const FAILED_FILES_ENV: &str = "FGOS_TEST_FAILED_FILES_TO";
pub const DEP_RECORD_ENV: &str = "FGOS_TEST_DEP_RECORD_TO";
pub const QUEUE_HELD_ENV: &str = "FGOS_FULL_SUITE_QUEUE_HELD";
pub const QUEUE_SWITCH_ENV: &str = "FGOS_FULL_SUITE_QUEUE";
/// The run metrics and audit files, relative to the main checkout (the Node selector's names, so history stays).
pub const RUN_METRICS_PATH: &str = ".fgos/runtime/test-affected-runs.jsonl";
pub const AUDIT_PATH: &str = ".fgos/runtime/test-affected-audit.jsonl";
/// The most cargo builds the `full-suite` queue lets run at once on the machine: its suite seat (a suite-sized job)
/// plus `CARGO_SLOTS - 1` build seats (a light run's cargo child). Each build gets [`cargo_build_jobs`] jobs, so the
/// builds the queue admits together use about the machine's cores, not a multiple of them.
pub const CARGO_SLOTS: usize = 3;
/// How long a light run's cargo child waits for a build seat before it builds without one (fail open: a seat that
/// never frees must not stop every build).
pub const BUILD_SEAT_WAIT: std::time::Duration = std::time::Duration::from_secs(600);
/// How often a waiting run tries the queue again.
const QUEUE_POLL: std::time::Duration = std::time::Duration::from_secs(2);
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
    /// Run only the tests of these names (`FGOS_TEST_ONLY_NAMES`); empty: no narrowing.
    pub only_tests: Vec<String>,
    /// The verify report to add this run's test count to.
    pub report: Option<PathBuf>,
    /// The run proves one unit or one branch: a heavy one takes a build seat, not the machine-wide suite seat.
    pub shared: bool,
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
    /// A light run's cargo child: any free build seat (seats 1 to `CARGO_SLOTS - 1`), waited for at most `wait`,
    /// then none (the build runs without a seat and says so).
    Build { wait: std::time::Duration },
}

/// Cargo's job count for one build: the machine's cores shared by the [`CARGO_SLOTS`] builds the queue admits at
/// once, at least 1.
pub fn cargo_build_jobs() -> usize {
    (std::thread::available_parallelism().map_or(1, |n| n.get()) / CARGO_SLOTS).max(1)
}

/// The switch of the opt-in local compile cache: `sccache` turns it on, anything else (the standard's `off`) leaves
/// it off. A global-only key, so it is set per machine and per user, never by a project.
pub const COMPILE_CACHE_KEY: &str = "verify.compileCache";
/// The oldest sccache the cache uses: 0.10.0 ignores `SCCACHE_BASEDIRS` and gets no hit in a second checkout
/// (plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md). An older one counts as absent.
pub const SCCACHE_MIN_VERSION: [u64; 3] = [0, 21, 0];
/// The server exits after this many idle seconds (never 0, which would keep it forever).
const SCCACHE_IDLE_SECONDS: &str = "600";
/// sccache evicts the least recently used entries above this size; a full workspace on one profile is about 0.7 GB.
const SCCACHE_CACHE_SIZE: &str = "10G";
/// How long each sccache call before the build may take; a server that does not answer in time means no cache.
const SCCACHE_PROBE: std::time::Duration = std::time::Duration::from_secs(15);

/// A usable local compile cache: the environment the cargo child gets and the sccache version for the run line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileCache {
    pub env: Vec<(String, String)>,
    pub version: String,
}

/// The version `sccache --version` printed (`sccache 0.21.0`), as three numbers.
pub fn sccache_version(text: &str) -> Option<[u64; 3]> {
    let word = text.split_whitespace().nth(1)?;
    let mut parts = word.split('.').map(|part| {
        part.chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse::<u64>()
            .ok()
    });
    Some([parts.next()??, parts.next()??, parts.next()??])
}

/// The machine's cache directory of the compile cache: `$XDG_CACHE_HOME/fgos/sccache` when that is absolute, else
/// `<home>/.cache/fgos/sccache`.
pub fn compile_cache_dir() -> Option<PathBuf> {
    let lookup = |key: &str| std::env::var(key).ok();
    lookup("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| fgos_config::machine::home_dir(lookup).map(|home| home.join(".cache")))
        .map(|cache| cache.join("fgos").join("sccache"))
}

/// The opt-in local compile cache for a cargo child in `root`, or `None` with the reason printed: the switch is
/// read from the configuration of `main`; sccache must be on the search path and answer `--version` with
/// [`SCCACHE_MIN_VERSION`] or later. Off by default, and never a shared cache: the cache directory and the server
/// socket are the user's own.
pub fn compile_cache(root: &Path, main: &Path) -> Option<CompileCache> {
    let on = fgos_config::provider::effective_value(main, COMPILE_CACHE_KEY)
        .ok()
        .flatten()
        .is_some_and(|value| value == "sccache");
    if !on {
        return None;
    }
    let found = fgos_process::spawn::resolve_program_in(
        "sccache",
        &std::env::var("PATH").unwrap_or_default(),
        &std::env::var("PATHEXT").unwrap_or_default(),
        cfg!(windows),
        true,
    );
    let usable = match (found, compile_cache_dir()) {
        (None, _) => Err("sccache is not on the search path".to_owned()),
        (_, None) => Err("no home or cache directory".to_owned()),
        (Some(sccache), Some(dir)) => compile_cache_with(&sccache, &dir, root, main),
    };
    usable
        .map_err(|why| eprintln!("coding test: no compile cache ({why}) -- building without it."))
        .ok()
}

/// [`compile_cache`] once the switch is on and `sccache` found: checks the version, makes the user-only cache
/// directory `dir`, starts the server unless one runs (with no `SCCACHE_BASEDIRS` of its own, so each build's own
/// checkout is the base it strips) and asks it for its statistics, each call bounded by [`SCCACHE_PROBE`].
pub fn compile_cache_with(
    sccache: &Path,
    dir: &Path,
    root: &Path,
    main: &Path,
) -> Result<CompileCache, String> {
    use fgos_process::spawn::{run_bounded, Outcome};
    let base: Vec<(String, String)> = ["PATH", "HOME", "SYSTEMROOT", "TMPDIR"]
        .iter()
        .filter_map(|key| std::env::var(key).ok().map(|v| ((*key).to_owned(), v)))
        .collect();
    let call = |args: &[&str], env: &[(String, String)]| match run_bounded(
        sccache,
        args,
        env,
        None,
        None,
        SCCACHE_PROBE,
    ) {
        Ok(Outcome::Exited(out)) => Ok((
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )),
        Ok(Outcome::TimedOut { .. }) => Err(format!(
            "sccache {} did not answer within {} seconds",
            args.join(" "),
            SCCACHE_PROBE.as_secs()
        )),
        Err(error) => Err(format!("sccache {}: {error}", args.join(" "))),
    };
    let (_, printed) = call(&["--version"], &base)?;
    let version = sccache_version(&printed)
        .ok_or_else(|| format!("sccache --version printed {:?}", printed.trim()))?;
    let version_text = version.map(|n| n.to_string()).join(".");
    if version < SCCACHE_MIN_VERSION {
        return Err(format!(
            "sccache {version_text} is older than {}",
            SCCACHE_MIN_VERSION.map(|n| n.to_string()).join(".")
        ));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let path = |p: PathBuf| p.to_string_lossy().into_owned();
    let mut server = vec![
        ("SCCACHE_DIR".to_owned(), path(dir.join("cache"))),
        (
            "SCCACHE_IDLE_TIMEOUT".to_owned(),
            SCCACHE_IDLE_SECONDS.to_owned(),
        ),
        (
            "SCCACHE_CACHE_SIZE".to_owned(),
            SCCACHE_CACHE_SIZE.to_owned(),
        ),
    ];
    // A socket in the user-only directory, so no other user reaches this server (unix; elsewhere sccache's port).
    if cfg!(unix) {
        server.push((
            "SCCACHE_SERVER_UDS".to_owned(),
            path(dir.join("server.sock")),
        ));
    }
    let both: Vec<(String, String)> = base.iter().chain(&server).cloned().collect();
    // Exit 0 started it; any other answer usually means one already runs, which the statistics call then proves.
    call(&["--start-server"], &both)?;
    match call(&["--show-stats"], &both)? {
        (true, _) => {}
        (false, _) => return Err("the sccache server does not answer".to_owned()),
    }
    let bases = std::env::join_paths([root, main])
        .map_err(|e| format!("SCCACHE_BASEDIRS: {e}"))?
        .to_string_lossy()
        .into_owned();
    let mut env = vec![
        ("RUSTC_WRAPPER".to_owned(), path(sccache.to_path_buf())),
        // Cargo's incremental mode makes every workspace unit uncacheable.
        ("CARGO_INCREMENTAL".to_owned(), "0".to_owned()),
        ("SCCACHE_BASEDIRS".to_owned(), bases),
        // A server that fails mid-build makes sccache compile locally instead of failing the build.
        ("SCCACHE_IGNORE_SERVER_IO_ERROR".to_owned(), "1".to_owned()),
    ];
    env.extend(server);
    Ok(CompileCache {
        env,
        version: version_text,
    })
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
fn mean_pressure(before: PressureSnapshot, after: PressureSnapshot) -> RunPressure {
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
    /// The main checkout: its `.fgos/runtime` holds the map, the metrics and the scratch files.
    pub main: PathBuf,
    /// The opt-in local compile cache, asked once right before the cargo child starts ([`compile_cache`]).
    pub compile_cache: &'a dyn Fn() -> Option<CompileCache>,
    /// The adapters of the project's languages.
    pub toolchains: &'a [Box<dyn Toolchain>],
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

/// A project whose languages give nothing to run is told so, and so is one with Node test files and no declared
/// runner: neither is ever a green run of nothing.
fn require_tests(
    all_tests: &[String],
    root: &Path,
    toolchains: &[Box<dyn Toolchain>],
) -> Result<(), Refusal> {
    let cargo = side(toolchains, CARGO_SIDE).is_some() && root.join("Cargo.toml").is_file();
    if all_tests.is_empty() && !cargo {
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

/// Records an interrupt the pack caught, so the run ends `128+n` once its child is waited for.
fn note_interrupt(caught: fgos_process::interrupt::Interrupt) {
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

/// Whether the declared runner can start: a `cargo <name>` runner needs `cargo-<name>`; any other is left to the spawn.
fn runner_installed(run: &[String]) -> bool {
    let [program, name, ..] = run else {
        return true;
    };
    if program != "cargo" || name == "test" {
        return true;
    }
    let file = format!("cargo-{name}{}", std::env::consts::EXE_SUFFIX);
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")));
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .chain(cargo_home.map(|home| home.join("bin")))
        .any(|dir| dir.join(&file).is_file())
}

/// Why the declared runner cannot serve this checkout, when it is `nextest`: the workspace's nextest config names no
/// JUnit file (the config naming the runner is the trusted main checkout's, the tree may be older), or the installed
/// nextest refuses one of the flags.
fn runner_unusable(run: &[String], root: &Path) -> Option<&'static str> {
    if run.get(1).map(String::as_str) != Some("nextest") {
        return None;
    }
    let profile = run
        .iter()
        .position(|a| a == "--profile" || a == "-P")
        .and_then(|at| run.get(at + 1))
        .map_or("default", String::as_str);
    let config = std::fs::read_to_string(root.join(".config/nextest.toml")).unwrap_or_default();
    if !run.iter().any(|a| a == "--config-file") && !writes_junit(&config, profile) {
        return Some("cannot report: .config/nextest.toml names no JUnit path");
    }
    let accepted = std::process::Command::new(&run[0])
        .args(&run[1..])
        .arg("--help")
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    (!accepted).then_some("is refused by the installed nextest")
}

/// Whether a nextest config sets a JUnit path for `profile`, which also inherits the default profile's.
fn writes_junit(config: &str, profile: &str) -> bool {
    let mut section = "";
    config.lines().map(str::trim).any(|line| {
        if line.starts_with('[') {
            section = line;
            return false;
        }
        ["default", profile].iter().any(|p| {
            (section == format!("[profile.{p}.junit]") && line.starts_with("path"))
                || (section == format!("[profile.{p}]") && line.starts_with("junit"))
        })
    })
}

/// Whether nextest said it stopped before every chosen test ran (a signal, a global timeout, a first failure): its
/// report lists only the tests that started. Its own lines start at the margin; a test's output is indented.
fn cut_short(stderr: &str) -> bool {
    stderr.lines().any(|line| {
        let line = without_colour(line);
        (line.starts_with("warning: ") || line.starts_with("error: "))
            && line.contains("not run due to")
    })
}

fn without_colour(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            out.push(c);
        }
    }
    out
}

/// Whether a failing name is a doctest's (`<file> - <item> (line <n>)`).
fn is_doctest_name(name: &str) -> bool {
    name.contains(" - ") && name.contains("(line ")
}

fn read_junit(path: &Path) -> Option<super::junit::Report> {
    super::junit::read(&std::fs::read_to_string(path).ok()?)
}

/// Prints a report the way `cargo test` says the same things, so a check's log names the failed tests and counts them
/// whichever runner ran.
fn print_junit(report: Option<&super::junit::Report>) {
    let Some(report) = report else { return };
    for name in &report.failed {
        println!("test {name} ... FAILED");
    }
    let failed = report.failed.len() as u64;
    println!(
        "test result: {}. {} passed; {failed} failed;",
        if failed == 0 { "ok" } else { "FAILED" },
        report.ran.saturating_sub(failed)
    );
}

/// [`rerun_failed_targets`] for a runner that names tests, not targets: the failed tests once more, by exact name.
/// `spawn` answers the status and the second report, `None` when it wrote none. A name is cleared only when that
/// report shows it ran and passed (a runner may exit 0 having matched nothing), so the status recorded is red while
/// any name is not.
fn rerun_failed_names(
    failed: &[String],
    cargo_args: &[String],
    spawn: &dyn Fn(Vec<String>) -> (i32, Option<super::junit::Report>),
) -> Option<Value> {
    if failed.is_empty() || failed.len() > RERUN_LIMIT {
        return None;
    }
    eprintln!(
        "coding test: {} test(s) failed; running them once more: {}",
        failed.len(),
        failed.join(", ")
    );
    let args = cargo_args
        .iter()
        .take_while(|a| *a != "--")
        .cloned()
        .chain(["--".to_owned(), "--exact".to_owned()])
        .chain(failed.iter().cloned())
        .collect();
    let started = Instant::now();
    let (mut status, again) = spawn(args);
    let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    let passed: Vec<&String> = failed
        .iter()
        .filter(|name| {
            again
                .as_ref()
                .is_some_and(|r| r.passed.contains(name) && !r.failed.contains(name))
        })
        .collect();
    if status == 0 && passed.len() < failed.len() {
        eprintln!("coding test: the second run did not show every failed test passing: still red");
        status = 1;
    }
    let mut out = json!({"targets": failed, "status": status, "seconds": seconds});
    if !passed.is_empty() {
        let names: Vec<&str> = passed.iter().map(|name| name.as_str()).collect();
        eprintln!(
            "coding test: FLAKY: passed only on the second run: {}",
            names.join(", ")
        );
        out["flaky"] = json!(passed);
    }
    Some(out)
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
/// queue is switched off (`FGOS_FULL_SUITE_QUEUE=off`); else a seat of the `full-suite` queue under the state root:
/// the queue lock itself for [`Seat::Suite`], one of the build seats beside it (`full-suite-<k>.lock`) for
/// [`Seat::Build`]. Both are kernel locks, so a holder that dies frees its seat at once. A wait says who holds what.
pub fn full_suite_queue(seat: Seat, wait_file: Option<&Path>) -> Result<Hold, String> {
    use fgos_holder_lock::lock_path;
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
    match seat {
        Seat::Suite => suite_seat(&path, wait_file),
        Seat::Build { wait } => Ok(build_seat(&path, wait, wait_file)),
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
fn note_wait(wait_file: Option<&Path>, waiting_on: Option<String>) {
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
fn build_seat(suite: &Path, wait: std::time::Duration, wait_file: Option<&Path>) -> Hold {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
    let seats: Vec<Resource> = (1..CARGO_SLOTS)
        .map(|k| {
            Resource::new(
                "full-suite",
                suite.with_file_name(format!("full-suite-{k}.lock")),
            )
        })
        .collect();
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

/// The job a plan makes. A side is off when its adapter is not among the project's languages or says it has nothing
/// to run (no test file for Node, no workspace for cargo); a whole run gives the runner no files (it runs its whole
/// suite) and cargo `--workspace`.
pub fn job_shape(
    plan: &PlanOutcome,
    args: &RunArgs,
    root: &Path,
    toolchains: &[Box<dyn Toolchain>],
) -> JobShape {
    let ran_files = if plan.full {
        plan.all_tests.clone()
    } else {
        plan.run.clone()
    };
    let node = side(toolchains, NODE_SIDE);
    let cargo = side(toolchains, CARGO_SIDE);
    let runs_node = node.is_some_and(|t| t.runs(plan, args, root));
    let runs_cargo = cargo.is_some_and(|t| t.runs(plan, args, root));
    let whole = plan.full || plan.crates.is_none();
    JobShape {
        node_files: if runs_node { ran_files.len() } else { 0 },
        rust_scope: match (runs_cargo, whole) {
            (false, _) => None,
            (true, true) => Some(None),
            (true, false) => Some(plan.crates.as_ref().map(|c| c.tests.len())),
        },
        node_args: node
            .map(|t| t.job_args(plan, args, root))
            .unwrap_or_default(),
        ran_files,
        runs_node,
        runs_cargo,
        cargo_args: cargo
            .map(|t| t.job_args(plan, args, root))
            .unwrap_or_default(),
    }
}

/// The adapter of the runner side and of the cargo side.
const NODE_SIDE: &str = "node";
const CARGO_SIDE: &str = "rust";

/// The runner over `files_then_rest`, the Node adapter's child.
fn runner_spec(
    settings: &TestSettings,
    files_then_rest: Vec<String>,
    env: Vec<(String, String)>,
    ports: &RunPorts<'_>,
) -> ChildSpec {
    side(ports.toolchains, NODE_SIDE)
        .expect("a runner side runs only with a Node adapter")
        .child_spec(ChildRequest {
            settings,
            args: files_then_rest,
            env,
            root: &ports.root,
            stderr_copy: None,
        })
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

/// The run's test count: what the sides that say add up to; unknown when a side does not say and the others add to
/// nothing, so silence is never read as zero. No side run is zero.
fn total_tests(counts: &[Option<u64>]) -> Option<u64> {
    let known: u64 = counts.iter().flatten().sum();
    (known > 0 || counts.iter().all(Option::is_some)).then_some(known)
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
/// over the reached crates, reruns at most [`RERUN_LIMIT`] failing files once, appends one metrics line and puts one
/// record in the project's capacity inbox.
pub fn run(
    plan: &PlanOutcome,
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
) -> Result<i32, Refusal> {
    require_tests(&plan.all_tests, &ports.root, ports.toolchains)?;
    require_runner(settings, &plan.all_tests)?;
    if args.record {
        require_artifacts(settings, &ports.root)?;
    }
    print!("{}", render_text(plan));
    let shape = job_shape(plan, args, &ports.root, ports.toolchains);
    let waited = Instant::now();
    // A unit's or a branch's proof never holds the machine alone: it shares the build seats, so one plan does not
    // stop behind another's. A release and a run that certifies the trunk keep the suite seat.
    let asked = if args.shared {
        Seat::Build {
            wait: BUILD_SEAT_WAIT,
        }
    } else {
        Seat::Suite
    };
    let hold = if shape.heavy() {
        Some((ports.queue)(asked).map_err(|detail| Refusal {
            code: "queue-unavailable",
            detail,
        })?)
    } else {
        None
    };
    let suite_wait = hold.as_ref().map(|_| waited.elapsed().as_secs_f64());
    let status = run_body(plan, args, settings, ports, &shape, suite_wait);
    drop(hold);
    Ok(interrupted().unwrap_or(status))
}

fn run_body(
    plan: &PlanOutcome,
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
    shape: &JobShape,
    suite_wait: Option<f64>,
) -> i32 {
    let queued = suite_wait.is_some();
    let recording = args.record && shape.runs_node && !(plan.full && !args.rest.is_empty());
    if args.record && shape.runs_node && !recording {
        eprintln!("coding test: --record needs the whole file set: not recording a full run with extra runner arguments");
    }
    let scratch = ports.runtime().join("tmp");
    let pid = std::process::id();
    let record_file = scratch.join(format!("test-deps-{pid}.jsonl"));
    let failed_log = scratch.join(format!("test-failed-{pid}.txt"));
    let node_report = scratch.join(format!("test-count-{pid}.jsonl"));
    // What each side that ran says it ran; `None` for a side that does not say.
    let mut counts: Vec<Option<u64>> = Vec::new();
    let mut status = 0;
    // The whole run's facts, from before the first child.
    let agents_start = (ports.agents)();
    let pressure_start = (ports.pressure)();
    let ran_from = Instant::now();
    // The cargo child's own seconds and pressure.
    let mut cargo_alone = None;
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
        let _ = std::fs::remove_file(&node_report);
        env.push((
            REPORT_ENV.to_owned(),
            node_report.to_string_lossy().into_owned(),
        ));
        let started = Instant::now();
        let mut code = (ports.spawn)(&runner_spec(settings, shape.node_args.clone(), env, ports));
        counts.push(match read_report(&node_report) {
            Report::Ran(count) => Some(count),
            _ => None,
        });
        let _ = std::fs::remove_file(&node_report);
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
        // Only status 1 says the named files are the whole red (see the module doc).
        if code == 1 && interrupted().is_none() {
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
        if code != 0 && read_failed(&failed_log, &ports.root, &shape.ran_files).is_empty() {
            report_unnamed_failure(NODE_SIDE);
        }
        node_status = Some(code);
        status = code;
        let _ = std::fs::remove_file(&record_file);
        let _ = std::fs::remove_file(&failed_log);
    }
    let (mut cargo_seconds, mut cargo_cpu_seconds, mut cargo_status) = (None, None, None);
    let mut cargo_rerun = None;
    let (mut cargo_failed, mut slot_wait, mut build_wait, mut load) = (None, None, None, None);
    let mut cache: Option<CompileCache> = None;
    // A light run's cargo child takes a build seat; a suite-sized run's already holds the suite seat.
    let seat = (shape.runs_cargo && !queued && interrupted().is_none()).then(|| {
        let waited = Instant::now();
        let seat = (ports.queue)(Seat::Build {
            wait: BUILD_SEAT_WAIT,
        })
        .unwrap_or_else(|detail| {
            eprintln!("coding test: no build slot ({detail}) -- building without one.");
            Box::new(())
        });
        build_wait = Some(waited.elapsed().as_secs_f64());
        seat
    });
    if shape.runs_cargo && interrupted().is_none() {
        let _ = std::fs::create_dir_all(&scratch);
        let cargo_stderr = scratch.join(format!("cargo-stderr-{pid}.txt"));
        cache = (ports.compile_cache)();
        let started = Instant::now();
        let cpu_before = fgos_process::facts::children_cpu_seconds();
        let load_before = fgos_process::facts::load_average_1m();
        slot_wait = build_wait.or(suite_wait);
        let pressure_before = (ports.pressure)();
        let env: Vec<(String, String)> = [(
            "CARGO_BUILD_JOBS".to_owned(),
            cargo_build_jobs().to_string(),
        )]
        .into_iter()
        .chain(cache.iter().flat_map(|c| c.env.iter().cloned()))
        .collect();
        let cargo_stdout = scratch.join(format!("cargo-stdout-{pid}.txt"));
        // A declared runner the machine does not have leaves the run on `cargo test`, said out loud.
        let plain = TestSettings {
            rust_junit: None,
            ..settings.clone()
        };
        let junit = settings.rust_junit.as_ref().filter(|runner| {
            let why = if runner_installed(&runner.run) {
                runner_unusable(&runner.run, &ports.root)
            } else {
                Some("is not installed")
            };
            if let Some(why) = why {
                eprintln!(
                    "coding test: {} {why} -- running cargo test instead.",
                    runner.run.join(" ")
                );
            }
            why.is_none()
        });
        let chosen = if junit.is_some() { settings } else { &plain };
        let cargo_spec_of =
            |settings: &TestSettings, args: Vec<String>, stderr_copy: Option<PathBuf>| {
                side(ports.toolchains, CARGO_SIDE)
                    .expect("a cargo side runs only with a Rust adapter")
                    .child_spec(ChildRequest {
                        settings,
                        args,
                        env: env.clone(),
                        root: &ports.root,
                        stderr_copy,
                    })
            };
        let cargo_spec = |args: Vec<String>, stderr_copy: Option<PathBuf>| {
            cargo_spec_of(chosen, args, stderr_copy)
        };
        // The doctests of the chosen packages, by `cargo test`, without name filters (see [`is_doctest_name`]):
        // status, the targets cargo names as failed, and how many ran.
        let doctests = || {
            let doc_stdout = scratch.join(format!("cargo-doc-{pid}.txt"));
            let packages = shape.cargo_args.iter().take_while(|a| *a != "--").cloned();
            let mut spec = cargo_spec_of(
                &plain,
                std::iter::once("--doc".to_owned())
                    .chain(packages)
                    .collect(),
                Some(cargo_stderr.clone()),
            );
            spec.stdout_copy = Some(doc_stdout.clone());
            let mut status = (ports.spawn)(&spec);
            let said = std::fs::read_to_string(&cargo_stderr).unwrap_or_default();
            let ran = cargo_tests_ran(&std::fs::read_to_string(&doc_stdout).unwrap_or_default());
            let _ = std::fs::remove_file(&doc_stdout);
            let _ = std::fs::remove_file(&cargo_stderr);
            if said.contains("no library targets") {
                status = 0;
            }
            (status, failed_cargo_targets(&said), ran)
        };
        let report = junit.map(|runner| ports.root.join(&runner.report));
        if let Some(path) = &report {
            let _ = std::fs::remove_file(path);
        }
        let mut spec = cargo_spec(shape.cargo_args.clone(), Some(cargo_stderr.clone()));
        spec.stdout_copy = Some(cargo_stdout.clone());
        let mut code = (ports.spawn)(&spec);
        let seconds = started.elapsed().as_secs_f64();
        cargo_alone = Some((seconds, mean_pressure(pressure_before, (ports.pressure)())));
        cargo_seconds = Some(seconds);
        cargo_cpu_seconds = cpu_before
            .zip(fgos_process::facts::children_cpu_seconds())
            .map(|(before, after)| (after - before).max(0.0));
        load = Some(json!({"start": load_before, "end": fgos_process::facts::load_average_1m()}));
        // Whether the run is red with no failing test or target to name.
        let mut unnamed;
        let failed = if let Some(path) = &report {
            let cut = cut_short(&std::fs::read_to_string(&cargo_stderr).unwrap_or_default());
            let _ = std::fs::remove_file(&cargo_stderr);
            let _ = std::fs::remove_file(&cargo_stdout);
            if cut {
                eprintln!(
                    "coding test: the run was cut short, so tests did not run: red, with no rerun."
                );
                code = code.max(1);
            }
            let read = read_junit(path);
            print_junit(read.as_ref());
            let mut failed = read.as_ref().map(|r| r.failed.clone()).unwrap_or_default();
            counts.push(read.as_ref().map(|r| r.ran));
            if read.is_none() && code == 0 {
                eprintln!(
                    "coding test: the runner wrote no report at {} -- this proves nothing.",
                    path.display()
                );
                code = 1;
            }
            if code != 0 && !cut && interrupted().is_none() {
                cargo_rerun = rerun_failed_names(&failed, &shape.cargo_args, &|args| {
                    let _ = std::fs::remove_file(path);
                    let status = (ports.spawn)(&cargo_spec(args, None));
                    let again = read_junit(path);
                    print_junit(again.as_ref());
                    (status, again)
                });
                if cargo_rerun.as_ref().is_some_and(|r| r["status"] == 0) {
                    code = 0;
                }
            }
            unnamed = cut || (code != 0 && failed.is_empty());
            // The runner builds no doctests: they run beside it.
            if interrupted().is_none() {
                let (status, targets, ran) = doctests();
                counts.extend(ran.map(Some));
                if status != 0 {
                    code = status;
                    unnamed |= targets.is_empty();
                    failed.extend(targets);
                }
            }
            failed
        } else {
            let mut failed =
                failed_cargo_targets(&std::fs::read_to_string(&cargo_stderr).unwrap_or_default());
            let _ = std::fs::remove_file(&cargo_stderr);
            counts.push(cargo_tests_ran(
                &std::fs::read_to_string(&cargo_stdout).unwrap_or_default(),
            ));
            let _ = std::fs::remove_file(&cargo_stdout);
            if code != 0 && interrupted().is_none() {
                cargo_rerun = rerun_failed_targets(&failed, &shape.cargo_args, &|args| {
                    (ports.spawn)(&cargo_spec(args, None))
                });
                if cargo_rerun.as_ref().is_some_and(|r| r["status"] == 0) {
                    code = 0;
                }
            }
            unnamed = code != 0 && failed.is_empty();
            if args.only_tests.iter().any(|n| is_doctest_name(n)) && interrupted().is_none() {
                let (status, targets, ran) = doctests();
                counts.extend(ran.map(Some));
                if status != 0 {
                    code = status;
                    unnamed |= targets.is_empty();
                    failed.extend(targets);
                }
            }
            failed
        };
        if unnamed {
            report_unnamed_failure(CARGO_SIDE);
        }
        cargo_status = Some(code);
        cargo_failed = Some(failed);
        if status == 0 {
            status = code;
        }
    }
    drop(seat);
    let tests_run = total_tests(&counts);
    match tests_run {
        Some(0) => println!("coding test: no test ran -- this proves nothing"),
        Some(count) => println!("coding test: {count} test(s) ran"),
        None => println!("coding test: the number of tests that ran is not known"),
    }
    if let (Some(report), Some(count)) = (&args.report, tests_run) {
        if let Err(error) = append_tests_run(report, count) {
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
    // How long the run waited for its queue seat (the suite seat of a suite-sized run, else the cargo child's build
    // seat), and the machine's 1-minute load when the cargo child started and ended: a slow build reads against both.
    line["cargoSlotWaitSeconds"] = json!(rounded(slot_wait));
    line["cargoLoad1m"] = json!(load);
    // The sccache version when the opt-in compile cache served the cargo child, else null. The server is not a child
    // of the run, so `cargoCpuSeconds` leaves out the compiles it ran: compare cached runs with cached runs only.
    line["cargoCompileCache"] = json!(cache.as_ref().map(|c| c.version.clone()));
    line["testsRun"] = json!(tests_run);
    line["nodeStatus"] = json!(node_status);
    line["cargoStatus"] = json!(cargo_status);
    line["cargoFailedTargets"] = json!(cargo_failed);
    if let Some(rerun) = rerun {
        line["rerun"] = rerun;
    }
    if let Some(rerun) = cargo_rerun {
        line["cargoRerun"] = rerun;
    }
    line["pressure"] = json!(pressure);
    line["agents"] = json!(agents);
    append_line(&ports.main.join(RUN_METRICS_PATH), &line);
    // With a cargo child the record is that child's alone: the machine learns by comparing the seconds of runs of
    // like CPU seconds, which Node time or a wait for a seat would skew.
    let (seconds, pressure) = cargo_alone.unwrap_or((ran_seconds, pressure));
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
    status
}

/// Says that a red side named no failing test or target, so the run's other failing names are not the whole of its
/// red (see [`UNNAMED_FAILURE_LINE`]).
fn report_unnamed_failure(side: &str) {
    println!("{UNNAMED_FAILURE_LINE} {side}");
}

/// A Node run whose tests alone are red (status 1) and that named at most [`RERUN_LIMIT`] failing files runs those files once more, alone, with the same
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
        super::node::name_filters(&args.only_tests)
            .into_iter()
            .chain(failed.iter().cloned())
            .chain(args.rest.iter().cloned())
            .collect(),
        env,
        ports,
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

/// Runs each failed cargo target once more, one at a time, with the first run's test filters (what follows `--` in
/// `cargo_args`). All green on that second run means flaky, like [`rerun_failed`]; a red run naming no target, or
/// more than the limit, is not rerun.
fn rerun_failed_targets(
    failed: &[String],
    cargo_args: &[String],
    spawn: &dyn Fn(Vec<String>) -> i32,
) -> Option<Value> {
    if failed.is_empty() || failed.len() > RERUN_LIMIT {
        return None;
    }
    eprintln!(
        "coding test: {} test target(s) failed; running them once more, alone: {}",
        failed.len(),
        failed.join(", ")
    );
    let filters = cargo_args
        .iter()
        .position(|a| a == "--")
        .map_or(&[][..], |at| &cargo_args[at..]);
    let started = Instant::now();
    let mut status = 0;
    let mut passed = Vec::new();
    for target in failed {
        if interrupted().is_some() {
            status = 1;
            break;
        }
        let args = target
            .split_whitespace()
            .map(str::to_owned)
            .chain(filters.iter().cloned())
            .collect();
        match spawn(args) {
            0 => passed.push(target.clone()),
            code => status = code,
        }
    }
    let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    let mut out = json!({"targets": failed, "status": status, "seconds": seconds});
    if !passed.is_empty() {
        eprintln!(
            "coding test: FLAKY: passed only on the second run: {}",
            passed.join(", ")
        );
        out["flaky"] = json!(passed);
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
    let hold = (ports.queue)(Seat::Suite).map_err(|detail| Refusal {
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
    let status = (ports.spawn)(&runner_spec(settings, rest.to_vec(), env, ports));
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
            &Checkout {
                root: &ports.root,
                graph,
                toolchains: ports.toolchains,
            },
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

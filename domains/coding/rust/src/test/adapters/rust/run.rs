//! The Rust half of a test run: the opt-in `sccache` compile cache, cargo/nextest child execution, JUnit and
//! libtest result reading, and reruns of failed tests or targets.

use super::{cargo_tests_ran, ID as CARGO_SIDE};
use crate::settings::TestSettings;
use crate::test::adapter::{side, ChildRequest};
use crate::test::junit;
use crate::test::run::{
    cargo_build_jobs, interrupted, mean_pressure, report_unnamed_failure, JobShape, Refusal,
    RunArgs, RunPorts, RERUN_LIMIT,
};
use fgos_run_supervisor::machine_capacity::RunPressure;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The switch of the opt-in local compile cache: `sccache` turns it on, anything else (the standard's `off`) leaves
/// it off. A global-only key, so it is set per machine and per user, never by a project.
pub(crate) const COMPILE_CACHE_KEY: &str = "verify.compileCache";
/// The oldest sccache the cache uses: 0.10.0 ignores `SCCACHE_BASEDIRS` and gets no hit in a second checkout
/// (plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md). An older one counts as absent.
pub(crate) const SCCACHE_MIN_VERSION: [u64; 3] = [0, 21, 0];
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
pub(crate) fn compile_cache_dir() -> Option<PathBuf> {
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
pub(crate) fn compile_cache(root: &Path, main: &Path) -> Option<CompileCache> {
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

/// A recording run in a Cargo workspace without the artifact table would drop every binary edge from the map.
pub(crate) fn require_artifacts(settings: &TestSettings, root: &Path) -> Result<(), Refusal> {
    if root.join("Cargo.toml").is_file() && settings.rust_artifacts.is_empty() {
        return Err(Refusal {
            code: "artifacts-undeclared",
            detail: "recording needs verify.tests.rust.artifacts in a Cargo workspace: without it the map loses every built-artifact dependency".to_owned(),
        });
    }
    Ok(())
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

/// Where the runner writes its report: under the cargo target directory of this run.
fn junit_path(root: &Path, report: &str) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root.join("target"), |dir| root.join(PathBuf::from(dir)));
    target.join(report)
}

fn read_junit(path: &Path) -> Option<junit::Report> {
    junit::read(&std::fs::read_to_string(path).ok()?)
}

/// Prints a report the way `cargo test` says the same things, so a check's log names the failed tests and counts them
/// whichever runner ran.
fn print_junit(report: Option<&junit::Report>) {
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
fn rerun_failed_names(
    failed: &[String],
    cargo_args: &[String],
    spawn: &dyn Fn(Vec<String>) -> i32,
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
    let status = spawn(args);
    let seconds = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    let mut out = json!({"targets": failed, "status": status, "seconds": seconds});
    if status == 0 {
        eprintln!(
            "coding test: FLAKY: passed only on the second run: {}",
            failed.join(", ")
        );
        out["flaky"] = json!(failed);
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

/// Runs each failed cargo target once more, one at a time, with the first run's test filters (what follows `--` in
/// `cargo_args`). All green on that second run means flaky, like [`rerun_failed_names`]; a red run naming no target,
/// or more than the limit, is not rerun.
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

/// What the Rust side of a test run produced.
pub(crate) struct CargoOutcome {
    pub status: i32,
    pub seconds: f64,
    pub cpu_seconds: Option<f64>,
    pub pressure: RunPressure,
    pub load: Value,
    pub cache: Option<CompileCache>,
    pub counts: Vec<Option<u64>>,
    pub failed: Vec<String>,
    pub rerun: Option<Value>,
}

/// Runs the cargo/JUnit child, reruns any named failures once, runs workspace doctests when using an external
/// JUnit runner, and reports an unnamed failure when red without names.
pub(crate) fn run_cargo(
    args: &RunArgs,
    settings: &TestSettings,
    ports: &RunPorts<'_>,
    shape: &JobShape,
) -> CargoOutcome {
    let scratch = ports.runtime().join("tmp");
    let pid = std::process::id();
    let _ = std::fs::create_dir_all(&scratch);
    let cargo_stderr = scratch.join(format!("cargo-stderr-{pid}.txt"));
    let cache = (ports.compile_cache)();
    let started = Instant::now();
    let cpu_before = fgos_process::facts::children_cpu_seconds();
    let load_before = fgos_process::facts::load_average_1m();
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
        let here = runner_installed(&runner.run);
        if !here {
            eprintln!(
                "coding test: {} is not installed -- running cargo test instead.",
                runner.run.join(" ")
            );
        }
        here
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
    let cargo_spec =
        |args: Vec<String>, stderr_copy: Option<PathBuf>| cargo_spec_of(chosen, args, stderr_copy);
    let report = junit.map(|runner| junit_path(&ports.root, &runner.report));
    if let Some(path) = &report {
        let _ = std::fs::remove_file(path);
    }
    let mut spec = cargo_spec(shape.cargo_args.clone(), Some(cargo_stderr.clone()));
    spec.stdout_copy = Some(cargo_stdout.clone());
    let mut code = (ports.spawn)(&spec);
    let seconds = started.elapsed().as_secs_f64();
    let pressure = mean_pressure(pressure_before, (ports.pressure)());
    let cpu_seconds = cpu_before
        .zip(fgos_process::facts::children_cpu_seconds())
        .map(|(before, after)| (after - before).max(0.0));
    let load = json!({"start": load_before, "end": fgos_process::facts::load_average_1m()});
    let mut counts = Vec::new();
    let mut rerun = None;
    let failed = if let Some(path) = &report {
        let _ = std::fs::remove_file(&cargo_stderr);
        let _ = std::fs::remove_file(&cargo_stdout);
        let read = read_junit(path);
        print_junit(read.as_ref());
        let failed = read.as_ref().map(|r| r.failed.clone()).unwrap_or_default();
        counts.push(read.as_ref().map(|r| r.ran));
        if read.is_none() && code == 0 {
            eprintln!(
                "coding test: the runner wrote no report at {} -- this proves nothing.",
                path.display()
            );
            code = 1;
        }
        if code != 0 && interrupted().is_none() {
            rerun = rerun_failed_names(&failed, &shape.cargo_args, &|args| {
                let _ = std::fs::remove_file(path);
                let status = (ports.spawn)(&cargo_spec(args, None));
                print_junit(read_junit(path).as_ref());
                status
            });
            if rerun.as_ref().is_some_and(|r| r["status"] == 0) {
                code = 0;
            }
        }
        // The runner builds no doctests: they run beside it, by `cargo test`.
        if args.only_tests.is_empty() && interrupted().is_none() {
            let doc_stdout = scratch.join(format!("cargo-doc-{pid}.txt"));
            let mut spec = cargo_spec_of(
                &plain,
                vec!["--doc".to_owned(), "--workspace".to_owned()],
                Some(cargo_stderr.clone()),
            );
            spec.stdout_copy = Some(doc_stdout.clone());
            let status = (ports.spawn)(&spec);
            let said = std::fs::read_to_string(&cargo_stderr).unwrap_or_default();
            counts.extend(
                cargo_tests_ran(&std::fs::read_to_string(&doc_stdout).unwrap_or_default())
                    .map(Some),
            );
            let _ = std::fs::remove_file(&doc_stdout);
            let _ = std::fs::remove_file(&cargo_stderr);
            if status != 0 && !said.contains("no library targets") {
                code = status;
            }
        }
        failed
    } else {
        let failed =
            failed_cargo_targets(&std::fs::read_to_string(&cargo_stderr).unwrap_or_default());
        let _ = std::fs::remove_file(&cargo_stderr);
        counts.push(cargo_tests_ran(
            &std::fs::read_to_string(&cargo_stdout).unwrap_or_default(),
        ));
        let _ = std::fs::remove_file(&cargo_stdout);
        if code != 0 && interrupted().is_none() {
            rerun = rerun_failed_targets(&failed, &shape.cargo_args, &|args| {
                (ports.spawn)(&cargo_spec(args, None))
            });
            if rerun.as_ref().is_some_and(|r| r["status"] == 0) {
                code = 0;
            }
        }
        failed
    };
    if code != 0 && failed.is_empty() {
        report_unnamed_failure(CARGO_SIDE);
    }
    CargoOutcome {
        status: code,
        seconds,
        cpu_seconds,
        pressure,
        load,
        cache,
        counts,
        failed,
        rerun,
    }
}

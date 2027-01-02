//! The Rust half of a test run: the opt-in `sccache` compile cache, cargo/nextest child execution, JUnit and
//! libtest result reading, and reruns of failed tests or targets.

use super::inputs::{Build, Recorded};
use super::{cargo_tests_ran, child_spec, libtest, Crate, ID as CARGO_SIDE};
use super::{libtest_name, trace::Tracer};
use crate::settings::{MachineSettings, TestSettings, ToolSettings, COMPILE_CACHE_KEY};
use crate::test::adapter::{
    said_by, CompileCache, ListedTest, RunIdentity, RunOutcome, RunRequest, Unit, UnnamedFailure,
};
use crate::test::fingerprint;
use crate::test::junit;
use crate::test::outcome::{Status, TestResult};
use crate::test::run::{
    compile_jobs, interrupted, mean_pressure, report_unnamed_failure, ChildSpec,
};
use crate::test::seats::{self, Held};
use crate::test::store;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The oldest sccache the cache uses: 0.10.0 ignores `SCCACHE_BASEDIRS` and gets no hit in a second checkout
/// (plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md). An older one counts as absent.
pub(crate) const SCCACHE_MIN_VERSION: [u64; 3] = [0, 21, 0];
/// The server exits after this many idle seconds (never 0, which would keep it forever).
const SCCACHE_IDLE_SECONDS: &str = "600";
/// How long each sccache call before the build may take; a server that does not answer in time means no cache.
const SCCACHE_PROBE: std::time::Duration = std::time::Duration::from_secs(15);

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

/// The local compile cache a check asked for, for a cargo child in `root`, or `None` with the reason printed: the
/// machine must allow it (`verify.compileCache` not `off`); sccache must be on the search path and answer
/// `--version` with [`SCCACHE_MIN_VERSION`] or later. Never a shared cache: the cache directory and the server socket
/// are the user's own, at the machine's size.
pub(crate) fn compile_cache(
    root: &Path,
    main: &Path,
    machine: &MachineSettings,
) -> Option<CompileCache> {
    if !machine.compile_cache_allowed {
        eprintln!(
            "coding test: no compile cache ({COMPILE_CACHE_KEY} is off on this machine) -- building without it."
        );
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
        (Some(sccache), Some(dir)) => {
            compile_cache_with(&sccache, &dir, root, main, machine.compile_cache_gb)
        }
    };
    usable
        .map_err(|why| eprintln!("coding test: no compile cache ({why}) -- building without it."))
        .ok()
}

/// `compile_cache` once the switch is on and `sccache` found: checks the version, makes the user-only cache
/// directory `dir`, starts the server unless one runs (with no `SCCACHE_BASEDIRS` of its own, so each build's own
/// checkout is the base it strips) and asks it for its statistics, each call bounded by [`SCCACHE_PROBE`].
pub fn compile_cache_with(
    sccache: &Path,
    dir: &Path,
    root: &Path,
    main: &Path,
    size_gb: u64,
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
        ("SCCACHE_CACHE_SIZE".to_owned(), format!("{size_gb}G")),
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
        let line = libtest::plain(line);
        (line.starts_with("warning: ") || line.starts_with("error: "))
            && line.contains("not run due to")
    })
}

/// Whether a failing name is a doctest's (`<file> - <item> (line <n>)`).
fn is_doctest_name(name: &str) -> bool {
    name.contains(" - ") && name.contains("(line ")
}

/// Adds the report of one more batch. Nextest runs a setup script again in every batch and reports it under one
/// name each time: it stays one case, red when it was red in any batch.
fn add_batch(all: &mut junit::Report, part: junit::Report) {
    all.stray |= part.stray;
    for case in part.cases {
        let had = all.cases.iter_mut().find(|had| {
            case.suite.starts_with("@setup-script:")
                && had.suite == case.suite
                && had.name == case.name
        });
        match had {
            Some(had) if case.failed => *had = case,
            Some(_) => {}
            None => all.cases.push(case),
        }
    }
    let ran = || all.cases.iter().filter(|case| !case.skipped);
    let names = |failed| ran().filter(move |c| c.failed == failed);
    all.ran = ran().count() as u64;
    all.failed = names(true).map(|case| case.name.clone()).collect();
    all.passed = names(false).map(|case| case.name.clone()).collect();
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
/// `spawn` answers the status and the second report, `None` when it wrote none. A name is cleared only when that
/// report shows it ran and passed (a runner may exit 0 having matched nothing), so the status recorded is red while
/// any name is not.
fn rerun_failed_names(
    failed: &[String],
    cargo_args: &[String],
    limit: usize,
    spawn: &dyn Fn(Vec<String>) -> (i32, Option<junit::Report>),
) -> Option<Value> {
    if failed.is_empty() || failed.len() > limit {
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

/// Runs each failed cargo target once more, one at a time, with the first run's test filters (what follows `--` in
/// `cargo_args`). All green on that second run means flaky, like [`rerun_failed_names`]; a red run naming no target,
/// or more than the limit, is not rerun.
fn rerun_failed_targets(
    failed: &[String],
    cargo_args: &[String],
    limit: usize,
    spawn: &dyn Fn(Vec<String>) -> i32,
) -> Option<Value> {
    if failed.is_empty() || failed.len() > limit {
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

/// A cargo target (`-p one --test all`) as the binary id the JUnit runner writes (`one::all`). Cargo names no package
/// in a workspace of one, `sole`.
fn binary_id(target: &str, sole: Option<&str>) -> String {
    let words: Vec<&str> = target.split_whitespace().collect();
    let after = |flag: &str| {
        words
            .iter()
            .position(|w| *w == flag)
            .and_then(|at| words.get(at + 1))
            .copied()
    };
    let package = after("-p").or(sole).unwrap_or_default();
    if words.contains(&"--doc") {
        return format!("{package}::doc");
    }
    if let Some(test) = after("--test") {
        return format!("{package}::{test}");
    }
    for kind in ["bin", "example", "bench"] {
        if let Some(name) = after(&format!("--{kind}")) {
            return format!("{package}::{kind}/{name}");
        }
    }
    package.to_owned()
}

/// The failed tests libtest's lines name, each with its binary: the n-th red `test result:` block of stdout belongs
/// to the n-th failed target cargo names. `None` when the two do not pair, so no name can be trusted to a binary.
fn libtest_failures(
    stdout: &str,
    targets: &[String],
    sole: Option<&str>,
) -> Option<Vec<(String, String)>> {
    let mut red_blocks: Vec<Vec<&str>> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for line in stdout.lines() {
        if let Some(name) = line
            .strip_prefix("test ")
            .and_then(|rest| rest.strip_suffix(" ... FAILED"))
        {
            names.push(name.trim());
        } else if let Some(result) = line.strip_prefix("test result:") {
            let block = std::mem::take(&mut names);
            if result.trim_start().starts_with("FAILED") {
                red_blocks.push(block);
            }
        }
    }
    (red_blocks.len() == targets.len() && names.is_empty()).then(|| {
        targets
            .iter()
            .zip(red_blocks)
            .flat_map(|(target, names)| {
                let suite = binary_id(target, sole);
                names
                    .into_iter()
                    .map(move |name| (suite.clone(), name.to_owned()))
            })
            .collect()
    })
}

fn result(suite: &str, name: &str, status: Status) -> TestResult {
    TestResult::new(CARGO_SIDE, suite, "", name, status)
}

fn unnamed(unit: Option<&str>, why: &str) -> UnnamedFailure {
    UnnamedFailure {
        unit: unit.map(str::to_owned),
        why: why.to_owned(),
    }
}

/// The exit code of `cargo test` when a test is red.
const CARGO_TEST_RED: i32 = 101;
/// The exit code of nextest when a test is red.
const NEXTEST_RED: i32 = 100;

/// Whether the declared JUnit runner may be nextest: any runner behind cargo, since an alias hides the subcommand.
/// Another one is then judged by nextest's stricter rule: that can keep a red after a green rerun, never clear one.
fn may_be_nextest(run: &[String]) -> bool {
    let Some(program) = run.first() else {
        return false;
    };
    match Path::new(program)
        .file_stem()
        .and_then(|stem| stem.to_str())
    {
        Some(stem) => stem == "cargo" || stem.starts_with("cargo-"),
        None => false,
    }
}

/// Whether a named red test explains this exit of a JUnit runner. Nextest says it with one code; another runner is
/// whatever the project configures, so only an end by signal or a code of 126 or more is never a red test.
fn a_red_test_explains(nextest: bool, code: i32) -> bool {
    if nextest {
        code == NEXTEST_RED
    } else {
        (1..=125).contains(&code)
    }
}

/// Whether cargo says a failed target's process ended other than by a red test: killed, or with another exit.
fn a_target_died(stderr: &str) -> bool {
    stderr.lines().any(|l| {
        l.trim_start()
            .starts_with("process didn't exit successfully: ")
    })
}

/// How old the file of an ended run is before it is removed: a run in another process namespace looks ended.
const LEFTOVER_AGE: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// Removes what earlier runs left in `scratch`: files named after a process that is gone.
fn remove_leftovers(scratch: &Path) {
    const NAMES: [(&str, &str); 4] = [
        ("cargo-junit-", ".xml"),
        ("nextest-", ""),
        ("strace-", ""),
        ("fgos-strace-runner-", ".sh"),
    ];
    for entry in std::fs::read_dir(scratch).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let pid = NAMES.iter().find_map(|(before, after)| {
            name.strip_prefix(before)?
                .strip_suffix(after)?
                .parse::<u32>()
                .ok()
        });
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age >= LEFTOVER_AGE));
        let gone = pid.is_some_and(|pid| {
            fgos_process::facts::identity_of(fgos_process::ProcId(pid)).is_none()
        });
        if old && gone {
            let path = entry.path();
            let _ = match path.is_dir() {
                true => std::fs::remove_dir_all(path),
                false => std::fs::remove_file(path),
            };
        }
    }
}

/// The report nextest writes into a store this run chose, and the arguments that choose it; `None` for another
/// runner, a report path that is not under nextest's store, or a project that sets the store itself.
fn nextest_store(
    root: &Path,
    scratch: &Path,
    run: &[String],
    report: &str,
) -> Option<(PathBuf, Vec<String>)> {
    let inside = report.strip_prefix("target/nextest/")?;
    let own_store = std::fs::read_to_string(root.join(".config/nextest.toml"))
        .is_ok_and(|text| text.lines().any(|l| l.trim_start().starts_with("[store]")));
    if own_store || !run.iter().any(|word| word == "nextest") {
        return None;
    }
    let dir = scratch.join(format!("nextest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let config = dir.join("store.toml");
    // A JSON string is a TOML basic string.
    let store = json!(dir.to_string_lossy());
    std::fs::write(&config, format!("[store]\ndir = {store}\n")).ok()?;
    let args = vec![
        "--tool-config-file".to_owned(),
        format!("fgos:{}", config.display()),
    ];
    Some((dir.join(inside), args))
}

/// The arguments that run the doctests of the chosen units that have a library; `None` when none has one.
fn doctest_args(units: Option<&[String]>, crates: &[Crate]) -> Option<Vec<String>> {
    let mut args = vec!["--doc".to_owned()];
    let Some(units) = units else {
        args.push("--workspace".to_owned());
        return Some(args);
    };
    for unit in units {
        if crates.iter().all(|c| c.name != *unit || c.lib) {
            args.extend(["-p".to_owned(), unit.clone()]);
        }
    }
    (args.len() > 1).then_some(args)
}

/// The targets of `crates` that bring their own harness, so they print no libtest lines, or lines of their own.
fn own_harness(root: &Path, crates: &[Crate]) -> BTreeSet<String> {
    const TABLES: [(&str, &str); 5] = [
        ("[test]]", ""),
        ("[bench]]", "bench/"),
        ("[bin]]", "bin/"),
        ("[example]]", "example/"),
        ("lib]", ""),
    ];
    let mut out = BTreeSet::new();
    for c in crates {
        let text =
            std::fs::read_to_string(root.join(&c.dir).join("Cargo.toml")).unwrap_or_default();
        for block in text.split("\n[") {
            let lines: Vec<String> = block.lines().map(|l| l.replace(' ', "")).collect();
            let Some((table, kind)) = TABLES.iter().find(|(t, _)| block.starts_with(t)) else {
                continue;
            };
            if !lines.iter().any(|l| l == "harness=false") {
                continue;
            }
            let name = lines
                .iter()
                .find_map(|l| l.strip_prefix("name=\"")?.strip_suffix('"'));
            match name {
                _ if *table == "lib]" => out.insert(c.name.clone()),
                Some(name) => out.insert(format!("{}::{kind}{name}", c.name)),
                None => continue,
            };
        }
    }
    out
}

/// `cargo test`'s output of each test binary; empty when cargo announced none. An error when a binary proved nothing
/// and the summaries leave no telling which: nothing is then told by name, and the run is not green.
fn libtest_suites(
    root: &Path,
    crates: &[Crate],
    build: &Build,
    stderr: &str,
    stdout: &str,
    apart: &BTreeMap<String, String>,
) -> Result<Vec<libtest::Suite>, &'static str> {
    let silent = own_harness(root, crates);
    let skipped = std::cell::Cell::new(false);
    let id_of = |file: &str| {
        build
            .tests
            .iter()
            .find(|t| t.executable.file_name().is_some_and(|f| f == file))
            .map(|t| match silent.contains(&t.id) {
                true => {
                    skipped.set(true);
                    None
                }
                false => Some(t.id.clone()),
            })
    };
    let announced = libtest::announced(stderr, &id_of);
    if announced.is_empty() {
        return Ok(Vec::new());
    }
    if !apart.is_empty() {
        return Ok(suites_apart(announced, build, apart, stdout));
    }
    let summaries = stdout
        .lines()
        .filter(|l| l.starts_with("test result:"))
        .count();
    let binaries = announced.len();
    let suites = libtest::suites(announced, stdout);
    // Binaries that start binaries print summaries of their own into the one stream: nothing is told by name.
    if summaries > binaries && suites.iter().any(|s| s.broken.is_some()) {
        return Err("more test summaries than binaries, and a binary whose summary is missing or does not add up");
    }
    if skipped.get() && suites.iter().any(|s| s.broken.is_some()) {
        return Err("a target with its own harness printed test lines, and a binary's summary is missing or does not add up");
    }
    Ok(suites)
}

/// Each announced binary from what it alone printed; the doctests, which no runner wraps, from the end of the one
/// stream they print into after all binaries.
fn suites_apart(
    announced: Vec<String>,
    build: &Build,
    apart: &BTreeMap<String, String>,
    stdout: &str,
) -> Vec<libtest::Suite> {
    let (docs, binaries): (Vec<String>, Vec<String>) =
        announced.into_iter().partition(|id| id.ends_with("::doc"));
    let printed = |id: &str| {
        build
            .tests
            .iter()
            .find(|t| t.id == id)
            .and_then(|t| apart.get(t.executable.file_name()?.to_str()?))
    };
    let mut out: Vec<libtest::Suite> = binaries
        .into_iter()
        .map(|id| {
            let printed = printed(&id).map_or("", String::as_str);
            libtest::captured(id, printed)
        })
        .collect();
    let blocks: Vec<&str> = stdout.split_inclusive('\n').collect();
    let starts: Vec<usize> = (0..blocks.len())
        .filter(|at| blocks[*at].starts_with("running "))
        .collect();
    if let Some(at) = starts.iter().rev().nth(docs.len().wrapping_sub(1)) {
        out.extend(libtest::suites(docs, &blocks[*at..].concat()));
    }
    out
}

/// Runs the cargo/JUnit child, traced where it can be, reruns any named failures once without the trace, runs the
/// doctests when using an external JUnit runner, and reports an unnamed failure when red without names. Answers
/// also what each test binary of the build depends on.
pub(super) fn run_cargo(
    request: &RunRequest<'_>,
    cargo_args: &[String],
    crates: &[Crate],
) -> (
    RunOutcome,
    BTreeMap<String, Recorded>,
    BTreeMap<String, Vec<String>>,
) {
    let settings = request.settings;
    let scratch = request.main.join(".fgos/runtime/tmp");
    let pid = std::process::id();
    let _ = std::fs::create_dir_all(&scratch);
    remove_leftovers(&scratch);
    let sole = match crates {
        [only] => Some(only.name.as_str()),
        _ => None,
    };
    let cargo_stderr = scratch.join(format!("cargo-stderr-{pid}.txt"));
    let cache = (request.compile_cache)();
    let started = Instant::now();
    let cpu_before = fgos_process::facts::children_cpu_seconds();
    let load_before = fgos_process::facts::load_average_1m();
    let pressure_before = (request.pressure)();
    let env: Vec<(String, String)> = [(
        "CARGO_BUILD_JOBS".to_owned(),
        compile_jobs(request.seats.compiles_at_once).to_string(),
    )]
    .into_iter()
    .chain(cache.iter().flat_map(|c| c.env.iter().cloned()))
    .collect();
    let cargo_stdout = scratch.join(format!("cargo-stdout-{pid}.txt"));
    // A declared runner the machine does not have leaves the run on `cargo test`, said out loud.
    let plain = TestSettings {
        tools: ToolSettings {
            rust_junit: None,
            ..settings.tools.clone()
        },
        ..settings.clone()
    };
    let junit = settings.tools.rust_junit.as_ref().filter(|runner| {
        let why = if runner_installed(&runner.run) {
            runner_unusable(&runner.run, request.root)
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
    // The runner watches the binaries for a run that records what they read; under `cargo test` it also keeps apart
    // what each one prints, which is how their results are told by name.
    let wanted_runner = !crates.is_empty() && (request.record || junit.is_none());
    // With a store that cannot be read, every binary is traced.
    let untraced_builds = match request.record {
        true => store::or_said(request.main, store::untraced(request.main)),
        false => BTreeSet::new(),
    };
    let tracer = wanted_runner
        .then(|| {
            Tracer::prepare(
                request.root,
                &scratch,
                &settings.tools.rust_untraced,
                &untraced_builds,
                request.record,
            )
        })
        .and_then(|prepared| {
            prepared
                .map_err(|why| match request.record {
                    true => eprintln!("coding test: runtime reads are not traced ({why})."),
                    false => eprintln!("coding test: test output is not kept apart ({why})."),
                })
                .ok()
        });
    let traced = request.record && tracer.is_some();
    // The tests get their seats only once they are built, so no seat is held over a compile.
    let runner_words = junit.map(|runner| runner.run.as_slice());
    let wanted = request
        .seats
        .wanted(CARGO_SIDE, settings)
        .min(runner_words.and_then(threads_of).unwrap_or(u64::MAX));
    if request.seats.takes() && !crates.is_empty() && interrupted().is_none() {
        if let Some(mut spec) = build_only(request.root, runner_words, cargo_args, &env) {
            spec.stdout_to_stderr = true;
            // A build that fails is reported by the run itself.
            (request.spawn)(&spec);
        }
    }
    let mut held = request.seats.take(wanted);
    // A runner that stops at the first red leaves tests unrun, and the second run of the named one would pass.
    let mut everything = settings.clone();
    let mut all_args = cargo_args.to_vec();
    if let Some(runner) = everything.tools.rust_junit.as_mut() {
        if may_be_nextest(&runner.run) {
            runner.run = never_stopping(&runner.run);
            all_args = without(cargo_args, &STOPPING, &["--max-fail"]);
        }
    }
    let cargo_args = all_args.as_slice();
    let chosen = if junit.is_some() { &everything } else { &plain };
    let mut run_env: Vec<(String, String)> = env
        .iter()
        .chain(tracer.iter().flat_map(Tracer::variables))
        .cloned()
        .collect();
    // Without a report of its own, each binary's output is what names its results.
    if junit.is_none() && tracer.is_some() {
        run_env.push(Tracer::capturing());
    }
    let store = junit.and_then(|r| nextest_store(request.root, &scratch, &r.run, &r.report));
    let (report, store_args) = match store {
        Some((path, args)) => (Some(path), args),
        None => (
            // Relative to the project root: nextest writes there, wherever cargo builds.
            junit.map(|runner| request.root.join(&runner.report)),
            Vec::new(),
        ),
    };
    let cargo_spec_of =
        |settings: &TestSettings, args: Vec<String>, stderr_copy: Option<PathBuf>| {
            child_spec(settings, args, run_env.clone(), request.root, stderr_copy)
        };
    let cargo_spec = |args: Vec<String>, stderr_copy: Option<PathBuf>| {
        let args = store_args.iter().cloned().chain(args).collect();
        cargo_spec_of(chosen, args, stderr_copy)
    };
    // The second run of a red binary is not traced, and it decides; the trace never costs a run its second chance.
    let again_spec = |args: Vec<String>, held: &Held| {
        let mut spec = cargo_spec(args, None);
        seated(&mut spec, held);
        if traced {
            spec.env.push(Tracer::plain());
        }
        spec
    };
    let rerun_limit = match traced {
        true => usize::MAX,
        false => request.rerun_limit,
    };
    let unit_args: Vec<String> = cargo_args
        .iter()
        .take_while(|a| *a != "--")
        .cloned()
        .collect();
    let build_of_run = || match crates.is_empty() || interrupted().is_some() {
        true => None,
        false => Build::of_run(request.root, crates, &unit_args, &env),
    };
    // The doctests of the chosen packages, by `cargo test`, without name filters (see [`is_doctest_name`]): its
    // status, what it said and what it printed.
    let doctests = |args: Vec<String>, held: &Held| {
        let doc_stdout = scratch.join(format!("cargo-doc-{pid}.txt"));
        let mut spec = cargo_spec_of(&plain, args, Some(cargo_stderr.clone()));
        spec.stdout_copy = Some(doc_stdout.clone());
        seated(&mut spec, held);
        let status = (request.spawn)(&spec);
        let said = std::fs::read_to_string(&cargo_stderr).unwrap_or_default();
        let printed = std::fs::read_to_string(&doc_stdout).unwrap_or_default();
        let _ = std::fs::remove_file(&doc_stdout);
        let _ = std::fs::remove_file(&cargo_stderr);
        let red = status != 0 && !said.contains("no library targets");
        (if red { status } else { 0 }, said, printed)
    };
    // Asked before the first child: what the run is made of.
    let identity = identity(
        request.root,
        chosen,
        cargo_args,
        request.rest,
        traced,
        cache.as_ref().map(|c| c.version.as_str()),
    );
    let mut build: Option<Build> = None;
    let mut listed = None;
    // The binaries a filter of the runner left tests out of; `None`: of any, for all that is known.
    let mut left_out: Option<BTreeSet<String>> = Some(BTreeSet::new());
    let mut built_nothing = false;
    let mut written = report.clone();
    if let Some(path) = &report {
        let _ = std::fs::remove_file(path);
    }
    // Chosen crates under nextest run in batches by a filter, over one and the same build, so the seats can be
    // given back between two to a run that waits. Any other run is one batch.
    let filters: Vec<Option<String>> = match request.units {
        Some(units)
            if request.seats.takes()
                && request.only_tests.is_empty()
                && request.rest.is_empty()
                && runner_words.is_some_and(|run| narrows_by_filter(run, cargo_args)) =>
        {
            let millis = store::or_said(request.main, store::unit_times(request.main, CARGO_SIDE));
            let batches = seats::batches(units, &millis, held.count());
            match batches.len() {
                0 | 1 => vec![None],
                _ => batches
                    .iter()
                    .map(|batch| Some(package_filter(batch)))
                    .collect(),
            }
        }
        _ => vec![None],
    };
    let mut code = 0;
    // What the batches of a run with a report said, and whether one of them was cut short or wrote none.
    let mut merged: Option<junit::Report> = None;
    let (mut was_cut, mut lost) = (false, false);
    for (index, filter) in filters.iter().enumerate() {
        if index > 0 {
            held.give_way(request.seats);
        }
        if interrupted().is_some() || held.count() == 0 {
            code = code.max(1);
            break;
        }
        if let Some(path) = &report {
            let _ = std::fs::remove_file(path);
        }
        let mut spec = cargo_spec(cargo_args.to_vec(), Some(cargo_stderr.clone()));
        spec.stdout_copy = Some(cargo_stdout.clone());
        seated(&mut spec, &held);
        if let Some(filter) = filter {
            filtered_to(&mut spec.args, filter);
        }
        let status = (request.spawn)(&spec);
        // Nextest's own red exit gives way to one that no red test explains.
        if code == 0 || (code == NEXTEST_RED && status != 0) {
            code = status;
        }
        if let Some(path) = &report {
            was_cut |= cut_short(&std::fs::read_to_string(&cargo_stderr).unwrap_or_default());
            match read_junit(path) {
                Some(part) => match &mut merged {
                    Some(all) => add_batch(all, part),
                    None => merged = Some(part),
                },
                None => lost = true,
            }
        }
    }
    if filters.len() > 1 {
        written = None;
    }
    // The wait for a seat is no part of what the run took.
    let seconds = started.elapsed().saturating_sub(held.waited).as_secs_f64();
    let pressure = mean_pressure(pressure_before, (request.pressure)());
    let cpu_seconds = cpu_before
        .zip(fgos_process::facts::children_cpu_seconds())
        .map(|(before, after)| (after - before).max(0.0));
    let load = json!({"start": load_before, "end": fgos_process::facts::load_average_1m()});
    let mut counts = Vec::new();
    let mut unit_millis = BTreeMap::new();
    let mut rerun = None;
    let mut results: Vec<TestResult> = Vec::new();
    let mut without_name: Vec<UnnamedFailure> = Vec::new();
    // The reds without a name that no green rerun clears: a killed child, an exit no named failure explains.
    let mut stays: Vec<UnnamedFailure> = Vec::new();
    // The units red under the trace and green on the plain second run.
    let mut broken_by_trace: BTreeSet<String> = BTreeSet::new();
    // Why no result can be told by binary although one of them proved nothing.
    let mut unmatched = None;
    // The units whose output cannot be told apart.
    let mut mixed: BTreeSet<String> = BTreeSet::new();
    let failed = if let Some(path) = &report {
        let cut = was_cut;
        let _ = std::fs::remove_file(&cargo_stderr);
        let _ = std::fs::remove_file(&cargo_stdout);
        if cut {
            eprintln!(
                "coding test: the run was cut short, so tests did not run: red, with no rerun."
            );
            code = code.max(1);
            stays.push(unnamed(None, "the run was cut short"));
        }
        // One batch without a report leaves the run without a whole one.
        let read = merged.filter(|_| !lost);
        if read.is_some() {
            build = build_of_run();
        } else if code != 0 && !crates.is_empty() && interrupted().is_none() {
            built_nothing = build_of_run().is_none();
        }
        if let Some(runner) =
            junit.filter(|r| build.is_some() && request.rest.is_empty() && may_be_nextest(&r.run))
        {
            match nextest_list(request.root, &runner.run, &unit_args, &env) {
                Some((units, filtered)) => {
                    listed = Some(units);
                    left_out = Some(filtered);
                }
                None => left_out = None,
            }
        }
        print_junit(read.as_ref());
        let mut failed = read.as_ref().map(|r| r.failed.clone()).unwrap_or_default();
        counts.push(read.as_ref().map(|r| r.ran));
        results.extend(read.iter().flat_map(|r| &r.cases).map(|case| {
            let mut out = result(&case.suite, &case.name, case.status());
            out.millis = case.millis;
            out
        }));
        let stray = read.as_ref().is_some_and(|r| r.stray);
        if stray {
            stays.push(unnamed(None, "a failure outside every test case"));
        }
        if read.is_none() && code == 0 {
            eprintln!(
                "coding test: the runner wrote no report at {} -- this proves nothing.",
                path.display()
            );
            code = 1;
        }
        // The run is known to have run everything only when the build's own list was taken and each test of it
        // answered: a runner that stops early leaves tests unrun, and a green second run of the named ones says
        // nothing of them. A run narrowed by name answers for the tests of those names.
        let asked: BTreeSet<String> = request.only_tests.iter().map(|n| libtest_name(n)).collect();
        let whole = listed.as_ref().is_some_and(|units| {
            units.iter().all(|unit| {
                let tests = unit.tests.iter().flatten().filter(|test| {
                    !test.ignored && (asked.is_empty() || asked.contains(&test.name))
                });
                tests.into_iter().all(|test| {
                    results
                        .iter()
                        .any(|r| r.test.suite == unit.name && r.test.name == test.name)
                })
            })
        });
        if code != 0 && !failed.is_empty() && !whole {
            stays.push(unnamed(
                None,
                "not every test of the build is known to have run",
            ));
        }
        if code != 0 && failed.is_empty() {
            without_name.push(unnamed(
                None,
                "the runner is red and its report names no test",
            ));
        } else if code != 0
            && !cut
            && !a_red_test_explains(junit.is_some_and(|r| may_be_nextest(&r.run)), code)
        {
            stays.push(unnamed(
                None,
                &format!("the runner exited {code}, which no red test explains"),
            ));
        }
        if code != 0 && !cut && interrupted().is_none() {
            let second: RefCell<Option<junit::Report>> = RefCell::new(None);
            rerun = rerun_failed_names(&failed, cargo_args, rerun_limit, &|args| {
                let _ = std::fs::remove_file(path);
                let status = (request.spawn)(&again_spec(args, &held));
                let again = read_junit(path);
                *second.borrow_mut() = read_junit(path);
                print_junit(again.as_ref());
                // Green clears a red only when each test that failed is seen to pass.
                if status == 0 && !passed_again(&results, again.as_ref()) {
                    eprintln!(
                        "coding test: the second run does not show each failed test passing."
                    );
                    return (1, again);
                }
                (status, again)
            });
            if let Some(again) = &rerun {
                if again["status"] == 0 && whole && stays.is_empty() {
                    code = 0;
                }
                let second = second.borrow();
                for result in &mut results {
                    if result.status == Status::Failed && passed_in(second.as_ref(), result) {
                        result.status = Status::Flaky;
                        broken_by_trace.insert(result.test.suite.clone());
                    }
                }
            }
        }
        // The runner builds no doctests: they run beside it.
        if let Some(args) = doctest_args(request.units, crates).filter(|_| interrupted().is_none())
        {
            let (status, said, printed) = doctests(args, &held);
            counts.extend(cargo_tests_ran(&printed).map(Some));
            if status != 0 {
                // A runner that is already red keeps its own code.
                if code == 0 {
                    code = status;
                }
                let targets = failed_cargo_targets(&said);
                if status != CARGO_TEST_RED || a_target_died(&said) {
                    stays.push(unnamed(
                        None,
                        &format!("the doctests ended {status}, which no red test explains"),
                    ));
                }
                match libtest_failures(&printed, &targets, sole) {
                    Some(named) if !named.is_empty() => results.extend(
                        named
                            .iter()
                            .map(|(suite, name)| result(suite, name, Status::Failed)),
                    ),
                    _ => without_name.push(unnamed(None, "the doctests are red")),
                }
                failed.extend(targets);
            }
        }
        failed
    } else {
        let said = std::fs::read_to_string(&cargo_stderr).unwrap_or_default();
        let targets = failed_cargo_targets(&said);
        let first = code;
        if code != 0 && (code != CARGO_TEST_RED || a_target_died(&said)) {
            stays.push(unnamed(
                None,
                &format!("cargo exited {code}: a child was killed or ended without a red test"),
            ));
        }
        let _ = std::fs::remove_file(&cargo_stderr);
        let printed = std::fs::read_to_string(&cargo_stdout).unwrap_or_default();
        counts.push(cargo_tests_ran(&printed));
        let _ = std::fs::remove_file(&cargo_stdout);
        if !libtest::announced(&said, &|_| None).is_empty() {
            build = build_of_run();
        } else if code != 0 && !crates.is_empty() && interrupted().is_none() {
            built_nothing = build_of_run().is_none();
        }
        let apart = tracer.as_ref().map(Tracer::printed).unwrap_or_default();
        let suites = match (&build, interrupted()) {
            (Some(build), None) => {
                libtest_suites(request.root, crates, build, &said, &printed, &apart).unwrap_or_else(
                    |why| {
                        eprintln!(
                            "coding test: {why} -- no results by binary, this proves nothing."
                        );
                        unmatched = Some(why);
                        Vec::new()
                    },
                )
            }
            _ => Vec::new(),
        };
        if !suites.is_empty() {
            let path = scratch.join(format!("cargo-junit-{pid}.xml"));
            written = std::fs::write(&path, libtest::junit(&suites))
                .is_ok()
                .then_some(path);
        }
        if code != 0 {
            let named = match apart.is_empty() || suites.is_empty() {
                true => libtest_failures(&printed, &targets, sole),
                false => Some(
                    suites
                        .iter()
                        .flat_map(|suite| {
                            suite
                                .cases
                                .iter()
                                .filter(|(_, status)| *status == Status::Failed)
                                .map(|(name, _)| (suite.id.clone(), name.clone()))
                        })
                        .collect(),
                ),
            };
            match named {
                Some(named) => {
                    results.extend(
                        named
                            .iter()
                            .map(|(suite, name)| result(suite, name, Status::Failed)),
                    );
                    // A red binary that printed no failing test died or failed on its own.
                    for target in &targets {
                        let suite = binary_id(target, sole);
                        if !named.iter().any(|(s, _)| *s == suite) {
                            stays.push(unnamed(Some(&suite), "red without a test name"));
                        }
                    }
                }
                None => without_name.push(unnamed(
                    None,
                    "the failing names do not pair with the failed targets",
                )),
            }
        }
        if code == 0
            && suites
                .iter()
                .any(|s| s.cases.iter().any(|(_, status)| *status == Status::Failed))
        {
            stays.push(unnamed(None, "a failing test line behind a green exit"));
            code = 1;
        }
        unit_millis.extend(
            suites
                .iter()
                .filter_map(|suite| Some((suite.id.clone(), suite.millis?))),
        );
        // What passed or was ignored, by name; the failed ones are above.
        for suite in &suites {
            if suite.dropped {
                eprintln!(
                    "coding test: {}: its output cannot be told apart -- nothing is kept of it.",
                    suite.id
                );
                mixed.insert(suite.id.clone());
            }
            if let Some(why) = suite.broken {
                eprintln!("coding test: {}: {why} -- this proves nothing.", suite.id);
                stays.push(unnamed(Some(&suite.id), why));
                if code == 0 {
                    code = 1;
                }
            }
            for (name, status) in &suite.cases {
                if *status != Status::Failed {
                    results.push(result(&suite.id, name, *status));
                }
            }
        }
        if code != 0 && interrupted().is_none() {
            rerun = rerun_failed_targets(&targets, cargo_args, rerun_limit, &|args| {
                (request.spawn)(&again_spec(args, &held))
            });
            if let Some(again) = &rerun {
                let passed: Vec<String> = again["flaky"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|t| t.as_str().map(|t| binary_id(t, sole)))
                    .collect();
                if first == CARGO_TEST_RED {
                    broken_by_trace.extend(passed.iter().cloned());
                }
                for result in &mut results {
                    if result.status == Status::Failed && passed.contains(&result.test.suite) {
                        result.status = Status::Flaky;
                    }
                }
                if again["status"] == 0 {
                    without_name.clear();
                    // Under a trace the plain second run decides: what the traced one died of is gone.
                    if traced && first == CARGO_TEST_RED {
                        stays.retain(|s| s.unit.as_ref().is_some_and(|u| !passed.contains(u)));
                        // A target no test of which is named still must not read as proof.
                        for suite in &passed {
                            if !results
                                .iter()
                                .any(|r| r.status == Status::Flaky && r.test.suite == *suite)
                            {
                                results.push(result(suite, "(the test binary)", Status::Flaky));
                            }
                        }
                    }
                    if stays.is_empty() {
                        code = 0;
                    }
                }
            }
        }
        let mut targets = targets;
        // `--exact` never matches a doctest's spaced name, so a run that asks for one runs the doctests unfiltered.
        let asked = request.only_tests.iter().any(|n| is_doctest_name(n));
        if let Some(args) =
            doctest_args(request.units, crates).filter(|_| asked && interrupted().is_none())
        {
            let (status, said, printed) = doctests(args, &held);
            counts.extend(cargo_tests_ran(&printed).map(Some));
            if status != 0 {
                code = status;
                let red = failed_cargo_targets(&said);
                match libtest_failures(&printed, &red, sole) {
                    Some(named) if !named.is_empty() => results.extend(
                        named
                            .iter()
                            .map(|(suite, name)| result(suite, name, Status::Failed)),
                    ),
                    _ => without_name.push(unnamed(None, "the doctests are red")),
                }
                targets.extend(red);
            }
        }
        targets
    };
    without_name.extend(stays);
    // Added after the second run, which cannot clear it.
    if let Some(why) = unmatched {
        without_name.push(unnamed(None, why));
        code = code.max(1);
    }
    let named = results.iter().any(|r| r.status == Status::Failed);
    if code != 0 && (!without_name.is_empty() || !named) {
        report_unnamed_failure(CARGO_SIDE);
        if without_name.is_empty() {
            without_name.push(unnamed(None, "red without a test name"));
        }
    }
    // Nothing runs from here on, so the seats and the queue go back before the traces are read and recorded.
    drop(held);
    if let Some(release) = request.release_queue {
        release();
    }
    let observed = tracer.as_ref().map(Tracer::collect).filter(|_| traced);
    let run_untraced: Vec<(String, String)> = build
        .iter()
        .filter(|_| traced && interrupted().is_none())
        .flat_map(|build| &build.tests)
        .filter(|binary| broken_by_trace.contains(&binary.id))
        .filter_map(|binary| {
            Some((
                binary.id.clone(),
                fingerprint::file_sha(&binary.executable)?,
            ))
        })
        .collect();
    if let (Some(build), Some(tracer), true) = (&mut build, &tracer, traced) {
        build.since = Some(tracer.since);
    }
    let mut recorded = build
        .as_ref()
        .filter(|_| request.record)
        .map(|build| build.record(request.root, crates, observed.as_ref()))
        .unwrap_or_default();
    // A filtered run proves no list, and neither does a red binary.
    let red: BTreeSet<String> = results
        .iter()
        .filter(|r| matches!(r.status, Status::Failed | Status::Flaky))
        .map(|r| r.test.suite.clone())
        .chain(failed.iter().map(|target| binary_id(target, sole)))
        .chain(without_name.iter().filter_map(|u| u.unit.clone()))
        .collect();
    let nameless = code != 0 && without_name.iter().any(|u| u.unit.is_none());
    let filtered = !request.only_tests.is_empty() || !request.rest.is_empty();
    let mut partial = BTreeMap::new();
    for (id, record) in &mut recorded {
        let why = if filtered {
            "the run was filtered"
        } else if nameless || red.contains(id) {
            "its run was not green"
        } else if mixed.contains(id) {
            "its output cannot be told apart"
        } else if left_out.as_ref().is_none_or(|out| out.contains(id)) {
            "a filter of the runner may have left tests out"
        } else {
            continue;
        };
        if let Ok(list) = std::mem::replace(record, Err(why.to_owned())) {
            partial.insert(id.clone(), list);
        }
    }
    if !recorded.is_empty() {
        let known = recorded.values().filter(|r| r.is_ok()).count();
        println!(
            "coding test: inputs recorded for {known} of {} test binaries",
            recorded.len()
        );
    }
    // What a crate compiles is known from the build alone, whatever its tests did.
    recorded.extend(build.iter().flat_map(Build::compiled));
    let outcome = RunOutcome {
        status: code,
        junit: written,
        counts,
        results,
        unnamed: without_name,
        // Passing doctests and, under libtest, every passing test are not named.
        partial: true,
        seconds,
        cpu_seconds,
        pressure: Some(pressure),
        load,
        cache,
        failed_targets: failed,
        rerun,
        identity,
        unit_millis,
        listed,
        built_nothing,
        run_untraced,
    };
    (outcome, recorded, partial)
}

/// Hands the number of tests at once to a child: libtest's threads, nextest's `--test-threads`, and the seats
/// variable a run inside reads.
fn seated(spec: &mut ChildSpec, held: &Held) {
    let count = held.count();
    if count == 0 {
        return;
    }
    // A smaller number the caller set stays.
    let own = std::env::var("RUST_TEST_THREADS")
        .ok()
        .and_then(|n| n.parse::<u64>().ok());
    spec.env.push((
        "RUST_TEST_THREADS".to_owned(),
        own.map_or(count, |own| own.min(count)).to_string(),
    ));
    spec.env.extend(held.variable());
    if after_nextest_run(&spec.args).is_some() {
        // The words win over the config file, so the config file's number is read only when they name none.
        let threads = threads_of(&spec.args)
            .or_else(|| config_threads_of(spec))
            .map_or(count, |own| own.min(count));
        let mut args = without(&spec.args, &THREAD_FLAGS, &THREAD_FLAGS);
        if let Some(at) = after_nextest_run(&args) {
            args.insert(at, format!("--test-threads={threads}"));
        }
        spec.args = args;
    }
}

/// The index right after `nextest run` in `args`.
fn after_nextest_run(args: &[String]) -> Option<usize> {
    let at = args.iter().position(|w| w == "nextest")?;
    let run = args[at..].iter().position(|w| w == "run")?;
    Some(at + run + 1)
}

/// The spellings of nextest's number of tests at once.
const THREAD_FLAGS: [&str; 3] = ["--test-threads", "--jobs", "-j"];

/// The flag a word names and the value written in the same word: `--jobs=8`, `-j8` and `-j=8` alike.
fn flag_of(word: &str) -> (&str, Option<&str>) {
    match word.strip_prefix("-j") {
        Some(value) if !value.is_empty() => ("-j", Some(value.strip_prefix('=').unwrap_or(value))),
        _ => word
            .split_once('=')
            .map_or((word, None), |(name, value)| (name, Some(value))),
    }
}

/// The number of tests at once the words name, `None` when they name none or no plain number.
fn threads_of(args: &[String]) -> Option<u64> {
    let mut words = args.iter().take_while(|w| *w != "--");
    while let Some(word) = words.next() {
        let (name, value) = flag_of(word);
        if !THREAD_FLAGS.contains(&name) {
            continue;
        }
        if let Some(value) = value.or_else(|| words.next().map(String::as_str)) {
            return value.parse().ok();
        }
    }
    None
}

/// The value the words give `option`, as `option value` or `option=value`.
fn value_of<'a>(args: &'a [String], option: &str) -> Option<&'a str> {
    let mut words = args.iter().take_while(|w| *w != "--");
    while let Some(word) = words.next() {
        let (name, value) = flag_of(word);
        if name == option {
            return value.or_else(|| words.next().map(String::as_str));
        }
    }
    None
}

/// The `test-threads` of the nextest config the child reads.
fn config_threads_of(spec: &ChildSpec) -> Option<u64> {
    let file = value_of(&spec.args, "--config-file").unwrap_or(".config/nextest.toml");
    let config = std::fs::read_to_string(spec.cwd.join(file)).ok()?;
    let profile = value_of(&spec.args, "--profile")
        .or_else(|| value_of(&spec.args, "-P"))
        .unwrap_or("default");
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    config_threads(&config, profile, cores)
}

/// The `test-threads` of `profile`, else of the default profile it inherits: a number, a negative one counted back
/// from the cores, or `num-cpus`.
fn config_threads(config: &str, profile: &str, cores: u64) -> Option<u64> {
    let of = |name: &str| {
        let wanted = format!("[profile.{name}]");
        let mut section = "";
        config.lines().map(str::trim).find_map(|line| {
            if line.starts_with('[') {
                section = line;
                return None;
            }
            let value = line.strip_prefix("test-threads")?.trim_start();
            let value = value.strip_prefix('=')?.split('#').next()?.trim();
            if section != wanted {
                return None;
            }
            match value.trim_matches(['"', '\'']) {
                "num-cpus" => Some(cores),
                number => match number.parse::<i64>().ok()? {
                    n if n < 0 => Some(cores.saturating_sub(n.unsigned_abs()).max(1)),
                    n => u64::try_from(n).ok().filter(|n| *n > 0),
                },
            }
        })
    };
    of(profile).or_else(|| of("default"))
}

/// Whether the runner is nextest and neither its words nor the run's already filter tests.
fn narrows_by_filter(run: &[String], cargo_args: &[String]) -> bool {
    after_nextest_run(run).is_some()
        && !run.iter().chain(cargo_args).any(|word| {
            ["-E", "--filterset", "--filter-expr", "--"]
                .iter()
                .any(|f| word == f || word.starts_with(&format!("{f}=")))
        })
}

/// The nextest filter of the tests of these crates.
fn package_filter(units: &[String]) -> String {
    units
        .iter()
        .map(|unit| format!("package(={unit})"))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Narrows a `nextest run` to one batch; a batch whose crates hold no test is no error.
fn filtered_to(args: &mut Vec<String>, filter: &str) {
    *args = without(args, &["--no-tests"], &["--no-tests"]);
    args.extend(["--no-tests=pass", "-E", filter].map(str::to_owned));
}

/// The child that builds what the run will test and starts none of it; `None` for a runner that cannot be asked to.
fn build_only(
    root: &Path,
    runner: Option<&[String]>,
    cargo_args: &[String],
    variables: &[(String, String)],
) -> Option<ChildSpec> {
    let units: Vec<String> = cargo_args
        .iter()
        .take_while(|w| *w != "--")
        .cloned()
        .collect();
    let (program, args) = match runner {
        None => {
            let mut args = vec!["test".to_owned(), "--no-run".to_owned()];
            args.extend(units);
            ("cargo".to_owned(), args)
        }
        Some(run) => {
            let at = after_nextest_run(run)?;
            let mut words = run.to_vec();
            words[at - 1] = "list".to_owned();
            let mut args = without(&words, &RUN_ONLY, &RUN_ONLY_VALUED);
            let program = args.remove(0);
            args.extend(without(&units, &RUN_ONLY, &RUN_ONLY_VALUED));
            args.extend(["--list-type", "binaries-only"].map(str::to_owned));
            (program, args)
        }
    };
    Some(ChildSpec {
        program,
        args,
        env: variables.to_vec(),
        cwd: root.to_path_buf(),
        scrub: true,
        stdout_copy: None,
        stderr_copy: None,
        stdout_to_stderr: false,
    })
}

/// The options of a `nextest run` that make it stop early, with a value of their own or without.
const STOPPING: [&str; 4] = ["--fail-fast", "--ff", "--no-fail-fast", "--max-fail"];

/// The words of a `nextest run`, told to run everything whatever the project or the machine say.
fn never_stopping(args: &[String]) -> Vec<String> {
    let mut out = without(args, &STOPPING, &["--max-fail"]);
    let run = out.iter().position(|w| w == "nextest").and_then(|at| {
        let run = out[at..].iter().position(|w| w == "run")?;
        Some(at + run + 1)
    });
    if let Some(at) = run {
        out.insert(at, "--no-fail-fast".to_owned());
    }
    out
}

/// `args` up to `--` without the `options`; those in `valued` take the next word unless it is joined by `=`.
fn without(args: &[String], options: &[&str], valued: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == "--" {
            out.push(word.clone());
            out.extend(words.cloned());
            break;
        }
        let (name, value) = flag_of(word);
        if options.contains(&name) {
            if valued.contains(&name) && value.is_none() {
                words.next();
            }
            continue;
        }
        out.push(word.clone());
    }
    out
}

/// What only `nextest run` takes; `nextest list` refuses it.
const RUN_ONLY: [&str; 15] = [
    "--fail-fast",
    "--ff",
    "--no-fail-fast",
    "--max-fail",
    "--test-threads",
    "--jobs",
    "-j",
    "--retries",
    "--no-capture",
    "--success-output",
    "--failure-output",
    "--status-level",
    "--final-status-level",
    "--no-tests",
    "--flaky-result",
];
const RUN_ONLY_VALUED: [&str; 11] = [
    "--max-fail",
    "--test-threads",
    "--jobs",
    "-j",
    "--retries",
    "--success-output",
    "--failure-output",
    "--status-level",
    "--final-status-level",
    "--no-tests",
    "--flaky-result",
];

/// The tests of the built binaries as `cargo nextest` lists them, with the words that ran them, and the binaries a
/// filter of the runner leaves tests out of (such a test counts as ignored). `None`, said out loud, when it cannot
/// list them.
fn nextest_list(
    root: &Path,
    run: &[String],
    unit_args: &[String],
    env: &[(String, String)],
) -> Option<(Vec<Unit>, BTreeSet<String>)> {
    let nextest = run.iter().position(|word| word == "nextest")?;
    let subcommand = nextest + run[nextest..].iter().position(|word| word == "run")?;
    let mut args = run.to_vec();
    args[subcommand] = "list".to_owned();
    let mut args = without(&args, &RUN_ONLY, &RUN_ONLY_VALUED);
    args.remove(0);
    // The run's own words carry the same options.
    let unit_args = without(unit_args, &RUN_ONLY, &RUN_ONLY_VALUED);
    let unit_args = unit_args
        .iter()
        .skip_while(|word| *word != "--workspace" && *word != "-p");
    let output = std::process::Command::new("cargo")
        .args(&args)
        .args(unit_args)
        .args(["--message-format", "json"])
        .current_dir(root)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success());
    let listed = output
        .and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok())
        .and_then(|list| {
            let suites = list["rust-suites"].as_object()?;
            let mut filtered = BTreeSet::new();
            let mut units = Vec::new();
            for (id, suite) in suites {
                let mut tests = Vec::new();
                for (name, case) in suite["testcases"].as_object()? {
                    // What is not to be run is the list's answer: an ignored test may be asked for.
                    let unrun = case["filter-match"]["status"] != "matches";
                    if unrun && case["ignored"] != true {
                        filtered.insert(id.clone());
                    }
                    tests.push(ListedTest {
                        classname: String::new(),
                        name: name.clone(),
                        ignored: unrun,
                    });
                }
                units.push(Unit {
                    name: id.clone(),
                    tests: Some(tests),
                });
            }
            Some((units, filtered))
        });
    if listed.is_none() {
        eprintln!(
            "coding test: the built tests could not be listed -- a missing one is not judged and no list is complete."
        );
    }
    listed
}

/// Whether the report of the second run shows this very test, of this suite, passing.
fn passed_in(again: Option<&junit::Report>, result: &TestResult) -> bool {
    let cases = again.into_iter().flat_map(|report| &report.cases);
    let mut own = cases
        .filter(|case| case.suite == result.test.suite && case.name == result.test.name)
        .peekable();
    own.peek().is_some() && own.all(|case| !case.failed && !case.skipped)
}

/// Whether each failed test of `results` has a passing case in the report of the second run.
fn passed_again(results: &[TestResult], again: Option<&junit::Report>) -> bool {
    again.is_some_and(|again| {
        !again.stray
            && results
                .iter()
                .filter(|r| r.status == Status::Failed)
                .all(|r| {
                    again.cases.iter().any(|case| {
                        case.suite == r.test.suite
                            && case.name == r.test.name
                            && !case.failed
                            && !case.skipped
                    })
                })
    })
}

/// What the build and the runner are told through the environment: a profile, a linker, a wrapper.
fn told_env() -> Vec<(String, String)> {
    let mut told: Vec<String> = std::env::vars_os()
        .filter_map(|(name, _)| name.into_string().ok())
        .filter(|name| {
            ["CARGO_PROFILE_", "CARGO_BUILD_", "NEXTEST_"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
                || name.starts_with("CARGO_TARGET_")
                    && (name.ends_with("_RUSTFLAGS") || name.ends_with("_LINKER"))
                || name == "RUSTC"
                || name == "RUSTC_WORKSPACE_WRAPPER"
        })
        // How many build at once and where to changes no result.
        .filter(|name| name != "CARGO_BUILD_JOBS" && !name.ends_with("_DIR"))
        .collect();
    told.sort();
    let env = [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTDOCFLAGS",
        "CARGO_BUILD_TARGET",
        "RUST_TEST_THREADS",
    ];
    env.into_iter()
        .map(str::to_owned)
        .chain(told)
        .map(|name| {
            let value = std::env::var(&name).unwrap_or_default();
            (name, value)
        })
        .collect()
}

/// What surrounds a cargo run before one: the toolchain, the declared runner and the variables. The toolchain file is
/// in each binary's list; a change of the lock file is answered by the dependency reach.
pub(super) fn surroundings(root: &Path, settings: &TestSettings) -> RunIdentity {
    let mut tools = vec![
        said_by(root, "rustc", &["-vV"]).unwrap_or_default(),
        said_by(root, "cargo", &["-V"]).unwrap_or_default(),
    ];
    let runner = settings.tools.rust_junit.as_ref().map(|r| r.run.clone());
    let runner = runner.unwrap_or_default();
    tools.extend(
        runner
            .first()
            .and_then(|program| fingerprint::program_stamp(root, program)),
    );
    RunIdentity {
        command: runner,
        group: Vec::new(),
        tools,
        env: told_env(),
    }
}

/// What a cargo run is made of: the runner's words, how the crates were chosen, the toolchain and the flags that shape
/// a build. `None` when the toolchain or the runner does not say its version.
fn identity(
    root: &Path,
    settings: &TestSettings,
    cargo_args: &[String],
    rest: &[String],
    traced: bool,
    cache: Option<&str>,
) -> Option<RunIdentity> {
    let command = child_spec(settings, Vec::new(), Vec::new(), root, None);
    let mut tools = vec![
        said_by(root, "rustc", &["-vV"])?,
        said_by(root, "cargo", &["-V"])?,
        format!("traced: {traced}"),
        format!("compile cache: {}", cache.unwrap_or("none")),
    ];
    if let Some(runner) = &settings.tools.rust_junit {
        let program = runner.run.first()?;
        tools.push(fingerprint::program_stamp(root, program)?);
        // A cargo subcommand is a program of its own and says its own version.
        if let Some(subcommand) = runner.run.get(1).filter(|_| program.ends_with("cargo")) {
            tools.push(said_by(root, "cargo", &[subcommand, "--version"])?);
        }
    }
    Some(RunIdentity {
        command: std::iter::once(command.program)
            .chain(command.args)
            .chain(rest.iter().cloned())
            .collect(),
        group: cargo_args.to_vec(),
        tools,
        env: told_env(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libtest_names_pair_with_their_binary_or_name_nothing() {
        let stdout = "test m::a ... FAILED\ntest result: FAILED. 0 passed; 1 failed;\n\
                      test ok ... ok\ntest result: ok. 1 passed;\n\
                      test m::a ... FAILED\ntest result: FAILED. 0 passed; 1 failed;\n";
        let targets = ["-p one --lib".to_owned(), "-p one --test all".to_owned()];
        assert_eq!(
            libtest_failures(stdout, &targets, None),
            Some(vec![
                ("one".to_owned(), "m::a".to_owned()),
                ("one::all".to_owned(), "m::a".to_owned()),
            ])
        );
        assert_eq!(libtest_failures(stdout, &targets[..1], None), None);
        assert_eq!(binary_id("-p one --bin x", None), "one::bin/x");
        assert_eq!(binary_id("--test all", Some("one")), "one::all");
        assert_eq!(binary_id("-p one --doc", None), "one::doc");
    }

    #[test]
    fn any_runner_behind_cargo_is_judged_as_nextest() {
        let is = |run: &str| may_be_nextest(&run.split(' ').map(str::to_owned).collect::<Vec<_>>());
        assert!(is("/opt/cargo --offline --color never nextest run"));
        assert!(is("cargo +stable nextest run"));
        assert!(is("/opt/cargo -- nextest run"));
        assert!(is("cargo-nextest nextest run"));
        assert!(is("cargo an-alias run"));
        assert!(!is("./run-tests nextest"));
    }

    #[test]
    fn a_setup_script_reported_by_every_batch_stays_one_test_and_keeps_its_red() {
        let batch = |test: &str, setup: &str| {
            junit::read(&format!(
                "<testsuites><testsuite name=\"@setup-script:prep\"><testcase name=\"prep\" \
                 classname=\"@setup-script:prep\">{setup}</testcase></testsuite><testsuite name=\"one\">\
                 <testcase name=\"{test}\" classname=\"one\"/></testsuite></testsuites>"
            ))
            .unwrap()
        };
        let mut all = batch("a", "");
        add_batch(&mut all, batch("b", "<failure/>"));
        add_batch(&mut all, batch("c", ""));
        let results: Vec<TestResult> = all
            .cases
            .iter()
            .map(|case| result(&case.suite, &case.name, case.status()))
            .collect();
        assert_eq!(
            crate::test::outcome::by_identity(&results).unwrap().len(),
            4
        );
        assert_eq!((all.ran, all.failed.len(), all.passed.len()), (4, 1, 3));
    }

    #[test]
    fn a_smaller_number_of_tests_at_once_of_the_project_stays_in_every_spelling_and_in_the_config_file(
    ) {
        let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let root = std::env::temp_dir().join(format!("fgos-threads-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".config")).unwrap();
        std::fs::write(
            root.join(".config/nextest.toml"),
            "[profile.default]\ntest-threads = 3\n[profile.ci]\ntest-threads = 5\n",
        )
        .unwrap();
        let held = crate::test::seats::TestSeats::off().take(12);
        let said = |line: &str| {
            let mut spec = ChildSpec {
                program: "cargo".to_owned(),
                args: words(line),
                env: Vec::new(),
                cwd: root.clone(),
                scrub: false,
                stdout_copy: None,
                stderr_copy: None,
                stdout_to_stderr: false,
            };
            seated(&mut spec, &held);
            spec.args.join(" ")
        };
        for own in [
            "-j8",
            "-j=8",
            "-j 8",
            "--jobs=8",
            "--jobs 8",
            "--test-threads=8",
        ] {
            assert_eq!(
                said(&format!("nextest run {own} --workspace")),
                "nextest run --test-threads=8 --workspace",
                "{own}"
            );
        }
        assert_eq!(said("nextest run"), "nextest run --test-threads=3");
        assert_eq!(
            said("nextest run -P ci"),
            "nextest run --test-threads=5 -P ci"
        );
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            config_threads("[profile.default]\ntest-threads = -2\n", "x", 16),
            Some(14)
        );
        assert_eq!(
            config_threads(
                "[profile.default]\ntest-threads = \"num-cpus\"\n",
                "default",
                16
            ),
            Some(16)
        );
    }
}

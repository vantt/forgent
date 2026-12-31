//! `fgos coding test` plan, audit and run over real repositories, with the run's children and queue as fakes that
//! record what they were asked (the ports a production run fills with real processes and the `full-suite` lock).

use fgos_coding::settings::TestSettings;
use fgos_coding::test::cargo::Affected;
use fgos_coding::test::depmap::{self, DEP_MAP_PATH};
use fgos_coding::test::plan::{audit, plan, render_text, Checkout, PlanInput, PlanOutcome};
use fgos_coding::test::run::{
    cargo_build_jobs, compile_cache_with, full_suite_queue, run, sccache_version, spawn_child,
    ChildSpec, CompileCache, Hold, PressureSnapshot, RunArgs, RunPorts, Seat, BUILD_SEAT_WAIT,
    CARGO_SLOTS, DEP_RECORD_ENV, FAILED_FILES_ENV, HEAVY_CRATES, HEAVY_NODE_FILES, QUEUE_HELD_ENV,
    QUEUE_SWITCH_ENV, RUN_METRICS_PATH,
};
use fgos_coding::test::toolchain::{toolchains, Toolchain};
use fgos_host_runtime::verify_contract::{read_report, Report};
use fgos_process::facts::{MachinePressure, PressureReading};
use fgos_run_supervisor::machine_capacity::{inbox_dir, RunRecord};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static DIRS: AtomicUsize = AtomicUsize::new(0);

fn temp(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-coding-run-{label}-{}-{}",
        std::process::id(),
        DIRS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// A repository on `main` (a module, its importer, two tests), a branch `work` that changed the module, and the
/// map of `main` under `.fgos/runtime` (ignored), or no map.
fn project(with_map: bool) -> PathBuf {
    let root = temp("project");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".gitignore", ".fgos/runtime/\n");
    write(&root, "scripts/lib/a.mjs", "export const a = 1;\n");
    write(&root, "scripts/b.mjs", "import { a } from './lib/a.mjs';\n");
    write(&root, "test/a.test.mjs", "import '../scripts/b.mjs';\n");
    write(&root, "test/c.test.mjs", "\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    if with_map {
        let stored = depmap::build(
            &[
                record("test/a.test.mjs", &["scripts/b.mjs", "scripts/lib/a.mjs"]),
                record("test/c.test.mjs", &["docs/"]),
            ],
            Some(sha),
            "T0",
            &BTreeMap::new(),
        );
        depmap::write_atomic(&root.join(DEP_MAP_PATH), &stored).unwrap();
    }
    git(&root, &["checkout", "-q", "-b", "work"]);
    root
}

fn record(owner: &str, deps: &[&str]) -> depmap::Record {
    depmap::Record {
        owner: owner.into(),
        deps: strings(deps),
    }
}

/// The adapters of a project that uses both languages.
fn both() -> Vec<Box<dyn Toolchain>> {
    toolchains(&["rust".to_owned(), "node".to_owned()])
}

fn checkout<'a>(root: &'a Path, toolchains: &'a [Box<dyn Toolchain>]) -> Checkout<'a> {
    Checkout {
        root,
        graph: &no_graph,
        toolchains,
    }
}

fn no_graph(_: &Path) -> Result<Vec<fgos_coding::test::cargo::Crate>, String> {
    Ok(Vec::new())
}

fn plan_of(root: &Path, base: &str) -> PlanOutcome {
    let weights = BTreeMap::new();
    plan(&PlanInput {
        root,
        base,
        defer_over: 20.0,
        all_tests: strings(&["test/a.test.mjs", "test/c.test.mjs"]),
        weights: &weights,
        map_path: root.join(DEP_MAP_PATH),
        graph: &no_graph,
        toolchains: &both(),
        named_paths: None,
    })
}

#[test]
fn the_plan_runs_everything_with_a_reason_for_a_bad_base_a_missing_map_or_no_change() {
    let root = project(true);
    let bad = plan_of(&root, "no-such-ref");
    assert!(bad.full);
    assert_eq!(
        bad.why.as_deref(),
        Some("invalid or unresolvable base \"no-such-ref\"")
    );
    let none = plan_of(&root, "main");
    assert_eq!(
        none.why.as_deref(),
        Some("no change against main: the trunk tip itself, so the whole suite")
    );
    assert_eq!(
        render_text(&none),
        format!("full run: {}\n", none.why.unwrap())
    );

    write(&root, "scripts/lib/a.mjs", "export const a = 2;\n");
    let selected = plan_of(&root, "main");
    assert!(!selected.full, "{selected:?}");
    assert_eq!(selected.selected, ["test/a.test.mjs"]);
    assert_eq!(
        selected.reasons["test/a.test.mjs"],
        "reads scripts/lib/a.mjs, changed: scripts/lib/a.mjs"
    );
    assert_eq!(selected.paths, ["scripts/lib/a.mjs"]);
    assert_eq!(selected.crates, Some(Affected::default()));
    assert_eq!(selected.rust_why, "no Rust workspace");
    let json = selected.to_json();
    assert_eq!(json["untouched"], 1);
    assert_eq!(json["crates"]["tests"], serde_json::json!([]));
    assert!(render_text(&selected).starts_with("changed paths: 1; map built at "));

    fs::remove_file(root.join(DEP_MAP_PATH)).unwrap();
    let missing = plan_of(&root, "main");
    let why = missing.why.unwrap();
    assert!(
        why.starts_with("no readable dependency map at ") && why.ends_with(": ENOENT"),
        "{why}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_audit_judges_the_old_map_by_paths_since_its_commit_and_skips_with_a_reason() {
    let root = project(true);
    write(&root, "scripts/lib/a.mjs", "export const a = 2;\n");
    git(&root, &["commit", "-q", "-am", "change"]);
    let old = depmap::read(&root.join(DEP_MAP_PATH)).unwrap();
    let mut new = old.clone();
    new.tests.insert(
        "test/c.test.mjs".into(),
        strings(&["test/c.test.mjs", "scripts/lib/a.mjs"]),
    );
    let all = strings(&["test/a.test.mjs", "test/c.test.mjs"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let failed = strings(&["test/c.test.mjs"]);

    let line = audit(
        Some(&old),
        &new,
        &head,
        &failed,
        &all,
        &checkout(&root, &both()),
    );
    assert_eq!(line["changedPaths"], 1, "{line}");
    assert_eq!(line["selected"], 1);
    assert_eq!(line["misses"], serde_json::json!(["test/c.test.mjs"]));
    assert_eq!(
        line["drift"],
        serde_json::json!([{"test": "test/c.test.mjs", "via": "reads scripts/lib/a.mjs, changed: scripts/lib/a.mjs"}])
    );
    let none = audit(None, &new, &head, &failed, &all, &checkout(&root, &both()));
    assert_eq!(none["skipped"], "no previous map");
    let mut nameless = old.clone();
    nameless.sha = None;
    let unnamed = audit(
        Some(&nameless),
        &new,
        &head,
        &failed,
        &all,
        &checkout(&root, &both()),
    );
    assert_eq!(unnamed["skipped"], "the previous map names no commit");
    let _ = fs::remove_dir_all(&root);
}

/// What the fake ports saw, in order.
type Log = Rc<RefCell<Vec<String>>>;

struct Release(Log);
impl Drop for Release {
    fn drop(&mut self) {
        self.0.borrow_mut().push("release".into());
    }
}

/// A machine whose pressure cannot be read.
fn no_pressure() -> PressureSnapshot {
    PressureSnapshot::default()
}

/// The records in the inbox of `root`, taken out of it.
fn take_inbox(root: &Path) -> Vec<RunRecord> {
    let Ok(entries) = fs::read_dir(inbox_dir(root)) else {
        return Vec::new();
    };
    entries
        .map(|entry| {
            let path = entry.unwrap().path();
            let record = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            fs::remove_file(path).unwrap();
            record
        })
        .collect()
}

fn settings() -> TestSettings {
    TestSettings {
        node_run: Some(strings(&["runner", "--flag"])),
        ..TestSettings::default()
    }
}

fn full_plan(tests: usize) -> PlanOutcome {
    let all: Vec<String> = (0..tests).map(|i| format!("test/t{i}.test.mjs")).collect();
    PlanOutcome {
        full: true,
        why: Some("no change against main: the trunk tip itself, so the whole suite".into()),
        all_tests: all,
        paths: vec![],
        map_sha: None,
        refreshed_entries: 0,
        selected: vec![],
        reasons: BTreeMap::new(),
        unmapped: vec![],
        untouched: 0,
        run: vec![],
        deferred: vec![],
        crates: None,
        rust_why: String::new(),
    }
}

fn light_plan(run: &[&str]) -> PlanOutcome {
    let mut plan = full_plan(3);
    plan.full = false;
    plan.why = None;
    plan.selected = strings(run);
    plan.run = strings(run);
    plan.reasons = run
        .iter()
        .map(|t| (t.to_string(), "the test file itself changed".to_owned()))
        .collect();
    plan.crates = Some(Affected {
        artifacts: strings(&["one"]),
        tests: strings(&["one"]),
    });
    plan
}

fn args(record: bool, rest: &[&str]) -> RunArgs {
    RunArgs {
        shared: false,
        base: "main".into(),
        only: None,
        record,
        rest: strings(rest),
        only_tests: Vec::new(),
        report: None,
    }
}

fn env_of<'a>(spec: &'a ChildSpec, key: &str) -> Option<&'a str> {
    spec.env
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[test]
fn a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child() {
    let root = temp("heavy");
    write(&root, "Cargo.toml", "");
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let specs: RefCell<Vec<ChildSpec>> = RefCell::new(Vec::new());
    // A scripted machine: (seconds passed, disk microseconds waited). Each step takes 10 s; the disk is waited on
    // for half of the runner's, nine tenths of a build-seat wait's and a tenth of cargo's. CPU pressure follows the
    // same totals and memory pressure cannot be read.
    let machine = Cell::new((0u64, 0u64));
    let pass = |waited_seconds: u64| {
        let (at, total) = machine.get();
        machine.set((at + 10, total + waited_seconds * 1_000_000));
    };
    let pressure = || {
        let (at, total_us) = machine.get();
        let reading = Some(PressureReading {
            avg300: 0.0,
            total_us,
        });
        PressureSnapshot {
            at: Duration::from_secs(at),
            totals: MachinePressure {
                disk: reading,
                memory: None,
                cpu: reading,
            },
        }
    };
    // Three seats held, one more at every later read.
    let held = Cell::new(3u64);
    let agents = || Some(held.replace(held.get() + 1));
    let spawn = |spec: &ChildSpec| {
        pass(if spec.program == "cargo" { 1 } else { 5 });
        log.borrow_mut().push(spec.program.clone());
        specs.borrow_mut().push(spec.clone());
        if spec.program == "cargo" && cfg!(unix) {
            // A real child that spends CPU, so the run line's `cargoCpuSeconds` has a waited tree to measure.
            let burn = "i=0; while [ $i -lt 50000 ]; do i=$((i+1)); done";
            assert!(Command::new("sh")
                .args(["-c", burn])
                .status()
                .unwrap()
                .success());
        }
        0
    };
    let queue = |seat: Seat| -> Result<Hold, String> {
        log.borrow_mut().push(match seat {
            Seat::Suite => "queue".into(),
            Seat::Build { wait } => {
                pass(9);
                assert_eq!(wait, BUILD_SEAT_WAIT);
                "build-seat".into()
            }
        });
        Ok(Box::new(Release(log.clone())))
    };
    // The opt-in compile cache: off for the first run, on for the second; asked once per cargo child.
    let cache_answer: RefCell<Option<CompileCache>> = RefCell::new(None);
    let cache_asked = RefCell::new(0);
    let compile_cache = || {
        *cache_asked.borrow_mut() += 1;
        cache_answer.borrow().clone()
    };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &pressure,
        agents: &agents,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &compile_cache,
        toolchains: &both(),
    };
    assert_eq!(
        run(&full_plan(120), &args(false, &[]), &settings(), &ports),
        Ok(0)
    );
    assert_eq!(*log.borrow(), ["queue", "runner", "cargo", "release"]);
    let taken = specs.borrow().clone();
    assert_eq!(env_of(&taken[0], QUEUE_HELD_ENV), Some("1"));
    assert_eq!(
        taken[0].args,
        ["--flag"],
        "a whole run gives the runner no files"
    );
    assert_eq!(taken[1].args, ["test", "--no-fail-fast", "--workspace"]);
    // The debug level of dev and gate builds has one source, the root Cargo.toml's dev profile: the cargo child
    // sets no profile of its own, so a gate build and a plain `cargo` build share one set of artifacts.
    assert!(
        taken
            .iter()
            .all(|s| s.env.iter().all(|(k, _)| !k.starts_with("CARGO_PROFILE_"))),
        "no child overrides a cargo profile"
    );
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cargo.toml"))
            .unwrap()
            .replace("\r\n", "\n");
    assert!(
        manifest.contains("[profile.dev]\ndebug = \"line-tables-only\"\n"),
        "the root Cargo.toml's dev profile keeps line tables only"
    );
    // The cargo child shares the machine's cores with the other builds the queue admits; a suite-sized run's cargo
    // child builds in the suite seat it holds and takes no build seat.
    let jobs = cargo_build_jobs().to_string();
    assert_eq!(env_of(&taken[1], "CARGO_BUILD_JOBS"), Some(jobs.as_str()));
    assert_eq!(
        cargo_build_jobs(),
        (std::thread::available_parallelism().unwrap().get() / CARGO_SLOTS).max(1)
    );
    assert_eq!(env_of(&taken[0], "CARGO_BUILD_JOBS"), None);
    assert!(taken.iter().all(|s| s.scrub), "every child is scrubbed");
    // With the compile cache off the cargo child gets the job bound and nothing else: the run is today's.
    assert_eq!(
        taken[1].env,
        [("CARGO_BUILD_JOBS".to_owned(), jobs.clone())],
        "no cache env when the cache is off"
    );
    assert_eq!(*cache_asked.borrow(), 1);
    // One record per run. With a cargo child, the line carries the whole run (6 s waited of 20) and the record the
    // cargo child alone (1 of 10), with its seconds.
    let first: Value = serde_json::from_str(
        fs::read_to_string(root.join(RUN_METRICS_PATH))
            .unwrap()
            .trim(),
    )
    .unwrap();
    assert_eq!(
        first["pressure"],
        serde_json::json!({"disk": 30.0, "memory": null, "cpu": 30.0})
    );
    assert_eq!(first["agents"], serde_json::json!({"start": 3, "end": 4}));
    let records = take_inbox(&root);
    assert_eq!(records.len(), 1, "{records:?}");
    let record = &records[0];
    assert_eq!(
        (record.pressure.disk, record.pressure.memory),
        (Some(10.0), None)
    );
    assert_eq!((record.agents.start, record.agents.end), (Some(3), Some(4)));
    assert!(
        (record.seconds - first["cargoSeconds"].as_f64().unwrap()).abs() < 0.001,
        "{record:?} {first}"
    );
    assert_eq!(record.cpu_seconds.is_some(), cfg!(unix));
    assert!(record.standard, "a green uncached cargo run");
    *cache_answer.borrow_mut() = Some(CompileCache {
        env: vec![
            ("RUSTC_WRAPPER".to_owned(), "/bin/sccache".to_owned()),
            ("CARGO_INCREMENTAL".to_owned(), "0".to_owned()),
        ],
        version: "0.21.0".to_owned(),
    });

    log.borrow_mut().clear();
    specs.borrow_mut().clear();
    assert_eq!(
        run(
            &light_plan(&["test/t1.test.mjs"]),
            &args(false, &["--x"]),
            &settings(),
            &ports
        ),
        Ok(0)
    );
    // A light run takes no suite seat; its cargo child holds a build seat for exactly its own run.
    assert_eq!(*log.borrow(), ["runner", "build-seat", "cargo", "release"]);
    let taken = specs.borrow().clone();
    assert_eq!(env_of(&taken[0], QUEUE_HELD_ENV), None);
    assert_eq!(taken[0].args, ["--flag", "test/t1.test.mjs", "--x"]);
    assert_eq!(taken[1].args, ["test", "--no-fail-fast", "-p", "one"]);
    assert_eq!(env_of(&taken[1], "CARGO_BUILD_JOBS"), Some(jobs.as_str()));
    // With the cache on, its env reaches the cargo child only.
    assert_eq!(env_of(&taken[1], "RUSTC_WRAPPER"), Some("/bin/sccache"));
    assert_eq!(env_of(&taken[1], "CARGO_INCREMENTAL"), Some("0"));
    assert_eq!(env_of(&taken[0], "RUSTC_WRAPPER"), None);
    assert_eq!(*cache_asked.borrow(), 2);
    *cache_answer.borrow_mut() = None;
    // The wait for a build seat before cargo is in the line's pressure, not in the record's.
    let records = take_inbox(&root);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].pressure.disk, Some(10.0));
    assert!(
        !records[0].standard,
        "the compile cache served this cargo run"
    );
    let lines: Vec<Value> = fs::read_to_string(root.join(RUN_METRICS_PATH))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["mode"], "full");
    // The cargo child's tree CPU (user+sys of the waited children around the spawn) beside its wall seconds;
    // null where the platform has no reader.
    for line in &lines {
        assert!(line["cargoSeconds"].as_f64().is_some());
        // The seat wait and the machine's load around the cargo child, to read a slow build against.
        assert!(line["cargoSlotWaitSeconds"].as_f64().is_some(), "{line}");
        assert!(line["cargoLoad1m"].is_object(), "{line}");
        if cfg!(target_os = "linux") {
            assert!(line["cargoLoad1m"]["start"].as_f64().is_some(), "{line}");
            assert!(line["cargoLoad1m"]["end"].as_f64().is_some(), "{line}");
        }
        if cfg!(unix) {
            let cpu = line["cargoCpuSeconds"]
                .as_f64()
                .expect("cargoCpuSeconds on unix");
            assert!(cpu > 0.0, "the burning child's CPU is counted: {line}");
        } else {
            assert!(line["cargoCpuSeconds"].is_null());
        }
    }
    assert_eq!(lines[1]["counts"]["run"], 1);
    // 5 s in the runner, 9 s waiting for the build seat, 1 s in cargo, of 30.
    assert_eq!(lines[1]["pressure"]["disk"], 50.0);
    // The run line names the sccache version that served the cargo child.
    assert!(lines[0]["cargoCompileCache"].is_null(), "{}", lines[0]);
    assert_eq!(lines[1]["cargoCompileCache"], "0.21.0");
    assert_eq!(
        lines[1]["rust"],
        serde_json::json!({"artifacts": 1, "tests": 1})
    );

    // A selection of HEAVY_NODE_FILES files and HEAVY_CRATES crates is suite-sized: queued, the runner gets the
    // selected files (not the whole suite) and the crates.
    let files: Vec<String> = (0..HEAVY_NODE_FILES)
        .map(|i| format!("test/t{i}.test.mjs"))
        .collect();
    let crates: Vec<String> = (0..HEAVY_CRATES).map(|i| format!("crate-{i}")).collect();
    let mut many = light_plan(&files.iter().map(String::as_str).collect::<Vec<_>>());
    many.crates = Some(Affected {
        artifacts: crates.clone(),
        tests: crates.clone(),
    });
    log.borrow_mut().clear();
    specs.borrow_mut().clear();
    assert_eq!(run(&many, &args(false, &[]), &settings(), &ports), Ok(0));
    assert_eq!(*log.borrow(), ["queue", "runner", "cargo", "release"]);
    let taken = specs.borrow().clone();
    assert_eq!(
        taken[0]
            .args
            .iter()
            .filter(|a| a.ends_with(".test.mjs"))
            .count(),
        HEAVY_NODE_FILES
    );
    assert_eq!(env_of(&taken[0], QUEUE_HELD_ENV), Some("1"));

    // A few files beside `cargo test --workspace` is the whole workspace on the Rust side: heavy.
    let mut whole = light_plan(&["test/t1.test.mjs"]);
    whole.crates = None;
    log.borrow_mut().clear();
    specs.borrow_mut().clear();
    assert_eq!(run(&whole, &args(false, &[]), &settings(), &ports), Ok(0));
    assert_eq!(*log.borrow(), ["queue", "runner", "cargo", "release"]);
    assert_eq!(
        specs.borrow()[1].args,
        ["test", "--no-fail-fast", "--workspace"]
    );

    // With no cargo child the record is the whole run's, without CPU seconds, and no standard run.
    take_inbox(&root);
    let node_only = RunArgs {
        shared: false,
        only: Some("node".into()),
        ..args(false, &[])
    };
    log.borrow_mut().clear();
    assert_eq!(run(&whole, &node_only, &settings(), &ports), Ok(0));
    assert_eq!(*log.borrow(), ["runner"]);
    let line: Value = serde_json::from_str(
        fs::read_to_string(root.join(RUN_METRICS_PATH))
            .unwrap()
            .lines()
            .last()
            .unwrap(),
    )
    .unwrap();
    let records = take_inbox(&root);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].pressure.disk, Some(50.0));
    assert!(records[0].seconds >= line["nodeSeconds"].as_f64().unwrap() - 0.001);
    assert_eq!(records[0].cpu_seconds, None);
    assert!(!records[0].standard);
    // A heavy run that proves one unit or branch takes a build seat, never the machine-wide suite seat, and its children
    // still do not queue again.
    log.borrow_mut().clear();
    specs.borrow_mut().clear();
    let shared = RunArgs {
        shared: true,
        ..args(false, &[])
    };
    assert_eq!(run(&full_plan(120), &shared, &settings(), &ports), Ok(0));
    assert_eq!(*log.borrow(), ["build-seat", "runner", "cargo", "release"]);
    assert_eq!(env_of(&specs.borrow()[0], QUEUE_HELD_ENV), Some("1"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_red_run_reruns_its_named_failing_files_once_and_a_pass_is_green_but_flaky() {
    let root = temp("rerun");
    let calls: RefCell<Vec<ChildSpec>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        calls.borrow_mut().push(spec.clone());
        if calls.borrow().len() == 1 {
            let log = env_of(spec, FAILED_FILES_ENV).unwrap();
            fs::write(
                log,
                format!("{}\n", root.join("test/t1.test.mjs").display()),
            )
            .unwrap();
            1
        } else {
            0
        }
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    let plan = light_plan(&["test/t1.test.mjs", "test/t2.test.mjs"]);
    assert_eq!(
        run(&plan, &args(false, &["--x"]), &settings(), &ports),
        Ok(0)
    );
    let calls = calls.borrow();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].args, ["--flag", "test/t1.test.mjs", "--x"]);
    let line: Value = serde_json::from_str(
        fs::read_to_string(root.join(RUN_METRICS_PATH))
            .unwrap()
            .trim(),
    )
    .unwrap();
    assert_eq!(
        line["rerun"]["flaky"],
        serde_json::json!(["test/t1.test.mjs"])
    );
    assert_eq!(line["nodeStatus"], 0);

    // Only status 1 says "tests failed". Any other red (a guard of the runner, a signal) stands for more than the
    // named files, so a green rerun of those files must not clear it.
    for red in [2, 137] {
        let ran = RefCell::new(0);
        let spawn = |spec: &ChildSpec| {
            *ran.borrow_mut() += 1;
            let Some(log) = env_of(spec, FAILED_FILES_ENV) else {
                return 0;
            };
            let named = format!("{}\n", root.join("test/t1.test.mjs").display());
            fs::write(log, named).unwrap();
            red
        };
        let ports = RunPorts {
            spawn: &spawn,
            queue: &queue,
            pressure: &no_pressure,
            agents: &|| None,
            root: root.clone(),
            main: root.clone(),
            compile_cache: &|| None,
            toolchains: &both(),
        };
        assert_eq!(run(&plan, &args(false, &[]), &settings(), &ports), Ok(red));
        assert_eq!(*ran.borrow(), 1, "status {red}");
    }

    // A cargo run is judged the same way, by the targets cargo names: each runs once more, alone, under the first
    // run's filters. Red again stays red; no name, or more than the limit, is not rerun.
    write(&root, "Cargo.toml", "");
    let cargo_run = |named: usize, again: i32| {
        let calls: RefCell<Vec<ChildSpec>> = RefCell::new(Vec::new());
        let spawn = |spec: &ChildSpec| {
            calls.borrow_mut().push(spec.clone());
            let Some(copy) = &spec.stderr_copy else {
                return again;
            };
            let text: String = (0..named)
                .map(|i| format!("error: test failed, to rerun pass `-p one --test t{i}`\n"))
                .collect();
            fs::write(copy, text).unwrap();
            101
        };
        let ports = RunPorts {
            spawn: &spawn,
            queue: &queue,
            pressure: &no_pressure,
            agents: &|| None,
            root: root.clone(),
            main: root.clone(),
            compile_cache: &|| None,
            toolchains: &both(),
        };
        let asked = RunArgs {
            shared: false,
            only: Some("rust".into()),
            only_tests: strings(&["m::t"]),
            report: None,
            ..args(false, &[])
        };
        let status = run(&plan, &asked, &settings(), &ports).unwrap();
        let line: Value = serde_json::from_str(
            fs::read_to_string(root.join(RUN_METRICS_PATH))
                .unwrap()
                .lines()
                .last()
                .unwrap(),
        )
        .unwrap();
        let ran: Vec<Vec<String>> = calls.borrow().iter().map(|c| c.args.clone()).collect();
        (status, ran, line)
    };
    let (status, ran, line) = cargo_run(1, 0);
    assert_eq!((status, ran.len()), (0, 2));
    assert_eq!(
        ran[1],
        [
            "test",
            "--no-fail-fast",
            "-p",
            "one",
            "--test",
            "t0",
            "--",
            "--exact",
            "m::t"
        ]
    );
    assert_eq!(
        line["cargoRerun"]["flaky"],
        serde_json::json!(["-p one --test t0"])
    );
    assert_eq!(line["cargoStatus"], 0);
    let (status, ran, line) = cargo_run(1, 101);
    assert_eq!((status, ran.len()), (101, 2), "once, never twice");
    assert!(line["cargoRerun"].get("flaky").is_none());
    for named in [0, 11] {
        let (status, ran, _) = cargo_run(named, 0);
        assert_eq!((status, ran.len()), (101, 1), "{named} targets named");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_recorded_run_updates_only_passing_entries_and_a_full_run_with_runner_args_records_nothing() {
    let root = temp("record");
    let stored = depmap::build(
        &[
            record("test/t1.test.mjs", &["old"]),
            record("test/t2.test.mjs", &["old"]),
        ],
        Some("s".into()),
        "T0",
        &BTreeMap::new(),
    );
    depmap::write_atomic(&root.join(DEP_MAP_PATH), &stored).unwrap();
    let recorded: RefCell<Vec<Option<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        let record_to = env_of(spec, DEP_RECORD_ENV).map(str::to_owned);
        recorded.borrow_mut().push(record_to.clone());
        if let Some(file) = record_to {
            fs::write(
                &file,
                "{\"owner\":\"test/t1.test.mjs\",\"deps\":[\"new\"]}\n{\"owner\":\"test/t2.test.mjs\",\"deps\":[\"new\"]}\n",
            )
            .unwrap();
            let log = env_of(spec, FAILED_FILES_ENV).unwrap();
            fs::write(
                log,
                format!("{}\n", root.join("test/t2.test.mjs").display()),
            )
            .unwrap();
            return 1;
        }
        1
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    let plan = light_plan(&["test/t1.test.mjs", "test/t2.test.mjs"]);
    assert_eq!(run(&plan, &args(true, &[]), &settings(), &ports), Ok(1));
    let map = depmap::read(&root.join(DEP_MAP_PATH)).unwrap();
    assert_eq!(map.tests["test/t1.test.mjs"], ["new", "test/t1.test.mjs"]);
    assert_eq!(map.tests["test/t2.test.mjs"], ["old", "test/t2.test.mjs"]);
    assert_eq!(map.sha.as_deref(), Some("s"));

    recorded.borrow_mut().clear();
    let _ = run(&full_plan(3), &args(true, &["--x"]), &settings(), &ports);
    assert_eq!(
        recorded.borrow()[0],
        None,
        "a full run with runner arguments records nothing"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_metrics_write_that_fails_only_warns() {
    let root = temp("metrics");
    fs::create_dir_all(root.join(RUN_METRICS_PATH)).unwrap();
    // The inbox cannot be made either: its parent is a file.
    write(&root, ".fgos/runtime/capacity", "");
    let spawn = |_: &ChildSpec| 0;
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    assert_eq!(
        run(
            &light_plan(&["test/t1.test.mjs"]),
            &args(false, &[]),
            &settings(),
            &ports
        ),
        Ok(0)
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_red_cargo_run_runs_every_binary_and_its_run_line_names_every_failed_target() {
    // No other test drives a red cargo child: the green tests cannot see whether the run line names red targets.
    let root = temp("cargo-red");
    write(&root, "Cargo.toml", "");
    let specs: RefCell<Vec<ChildSpec>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        specs.borrow_mut().push(spec.clone());
        if spec.program != "cargo" {
            return 0;
        }
        // The rerun of each named target stays red.
        let Some(copy) = &spec.stderr_copy else {
            return 101;
        };
        // What cargo writes to stderr when two binaries fail under --no-fail-fast.
        let stderr = "error: test failed, to rerun pass `-p one --lib`\n\
                      error: test failed, to rerun pass `-p one --test all`\n\
                      error: 2 targets failed:\n    `-p one --lib`\n    `-p one --test all`\n";
        fs::write(copy, stderr).unwrap();
        101
    };
    let queue = |seat: Seat| -> Result<Hold, String> {
        assert_ne!(seat, Seat::Suite, "a light run takes only a build seat");
        Ok(Box::new(()))
    };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    assert_eq!(
        run(&light_plan(&[]), &args(false, &[]), &settings(), &ports),
        Ok(101)
    );
    let cargo = specs.borrow()[0].clone();
    assert_eq!(cargo.program, "cargo");
    assert_eq!(cargo.args, ["test", "--no-fail-fast", "-p", "one"]);
    let line: Value = serde_json::from_str(
        fs::read_to_string(root.join(RUN_METRICS_PATH))
            .unwrap()
            .lines()
            .last()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(line["cargoStatus"], 101);
    // Facts that cannot be read are null, never 0, and a red cargo run is no standard run.
    assert_eq!(
        line["pressure"],
        serde_json::json!({"disk": null, "memory": null, "cpu": null})
    );
    assert_eq!(
        line["agents"],
        serde_json::json!({"start": null, "end": null})
    );
    let records = take_inbox(&root);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(
        (records[0].pressure.disk, records[0].agents.start),
        (None, None)
    );
    assert!(!records[0].standard);
    assert_eq!(
        line["cargoFailedTargets"],
        serde_json::json!(["-p one --lib", "-p one --test all"])
    );
    assert!(
        !cargo.stderr_copy.unwrap().exists(),
        "the stderr copy is scratch, removed after the run"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_run_reports_how_many_tests_ran_for_the_verify_contract_and_a_project_with_nothing_is_told() {
    let root = temp("counts");
    write(&root, "Cargo.toml", "");
    let report = root.join("report");
    // What the runner says it ran and what cargo prints; `None` says nothing.
    let counted = |node: Option<u64>, cargo: &str| {
        let _ = fs::remove_file(&report);
        let spawn = |spec: &ChildSpec| {
            if let (Some(path), Some(count)) = (env_of(spec, "FGOS_VERIFY_REPORT"), node) {
                fs::write(path, format!("{{\"testsRun\":{count}}}\n")).unwrap();
            }
            if let Some(out) = &spec.stdout_copy {
                fs::write(out, cargo).unwrap();
            }
            0
        };
        let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
        let ports = RunPorts {
            spawn: &spawn,
            queue: &queue,
            pressure: &no_pressure,
            agents: &|| None,
            root: root.clone(),
            main: root.clone(),
            compile_cache: &|| None,
            toolchains: &both(),
        };
        let asked = RunArgs {
            shared: false,
            report: Some(report.clone()),
            ..args(false, &[])
        };
        let plan = light_plan(&["test/t1.test.mjs"]);
        assert_eq!(run(&plan, &asked, &settings(), &ports), Ok(0));
        read_report(&report)
    };
    let cargo = "test result: ok. 2 passed; 0 failed; 4 ignored; 0 measured; 9 filtered out; finished in 0.1s\n";
    let none = "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out\n";
    assert_eq!(counted(Some(5), cargo), Report::Ran(7));
    assert_eq!(counted(Some(0), none), Report::Ran(0));
    // Silence is not zero: unknown unless another side ran something.
    assert_eq!(counted(None, none), Report::Unreported);
    assert_eq!(counted(None, cargo), Report::Ran(2));

    let empty = temp("nothing");
    let refused = run(
        &full_plan(0),
        &args(false, &[]),
        &settings(),
        &RunPorts {
            spawn: &|_| panic!("nothing is declared, so nothing runs"),
            queue: &|_| panic!("nothing is declared, so nothing queues"),
            pressure: &no_pressure,
            agents: &|| None,
            root: empty.clone(),
            main: empty.clone(),
            compile_cache: &|| None,
            toolchains: &both(),
        },
    );
    assert_eq!(refused.unwrap_err().code, "no-tests-declared");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&empty);
}

#[cfg(unix)]
#[test]
fn a_child_with_a_stderr_copy_writes_its_whole_stderr_to_the_file() {
    // The run's red-target list is read from this copy; no other test spawns a real child with one.
    let root = temp("tee");
    let copy = root.join("stderr.txt");
    let code = spawn_child(&ChildSpec {
        program: "sh".into(),
        args: strings(&["-c", "echo out; echo one >&2; echo two >&2; exit 3"]),
        env: Vec::new(),
        cwd: root.clone(),
        scrub: true,
        stdout_copy: None,
        stderr_copy: Some(copy.clone()),
        stdout_to_stderr: false,
    });
    assert_eq!(code, 3);
    assert_eq!(fs::read_to_string(&copy).unwrap(), "one\ntwo\n");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn the_cargo_child_never_receives_a_foreign_host_and_keeps_a_pinned_state_root() {
    let root = temp("scrub");
    let code = spawn_child(&ChildSpec {
        program: "sh".into(),
        args: strings(&[
            "-c",
            "printf '%s|%s' \"${FGOS_HOST_BIN-unset}\" \"${FGOS_STATE_ROOT-unset}\" > seen",
        ]),
        env: vec![
            ("FGOS_HOST_BIN".into(), "/release/bin/fgos".into()),
            ("FGOS_STATE_ROOT".into(), "/pinned".into()),
        ],
        cwd: root.clone(),
        scrub: true,
        stdout_copy: None,
        stderr_copy: None,
        stdout_to_stderr: false,
    });
    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(root.join("seen")).unwrap(),
        "unset|/pinned"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn node_test_files_without_a_declared_runner_refuse_instead_of_a_green_empty_run() {
    let root = temp("no-runner");
    let spawned = RefCell::new(0);
    let spawn = |_: &ChildSpec| {
        *spawned.borrow_mut() += 1;
        0
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    let refusal = run(
        &light_plan(&["test/t1.test.mjs"]),
        &args(false, &[]),
        &TestSettings::default(),
        &ports,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "node-runner-undeclared");
    assert_eq!(*spawned.borrow(), 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn recording_without_an_artifact_table_in_a_cargo_workspace_is_refused() {
    let root = temp("no-artifacts");
    write(&root, "Cargo.toml", "");
    let spawn = |_: &ChildSpec| -> i32 { panic!("no child may start") };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    let refusal = run(
        &light_plan(&["test/t1.test.mjs"]),
        &args(true, &[]),
        &settings(),
        &ports,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "artifacts-undeclared");
    let _ = fs::remove_dir_all(&root);
}

const QUEUE_ROLE_ENV: &str = "FGOS_CODING_TEST_QUEUE_ROLE";

/// Takes the production queue in a child of this test binary whose state root is `state`, with `env` added; the
/// child writes `taken` once it holds it and keeps it a few seconds.
fn queue_child(state: &Path, env: &[(&str, &str)]) -> std::process::Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "test_run::a_nested_heavy_run_under_a_held_or_disabled_queue_takes_no_lock",
            "--nocapture",
        ])
        .env(QUEUE_ROLE_ENV, state)
        .env("FGOS_STATE_ROOT", state)
        .env_remove(QUEUE_HELD_ENV)
        .env_remove(QUEUE_SWITCH_ENV)
        .stderr(fs::File::create(state.join("stderr")).unwrap());
    for (key, value) in env {
        command.env(key, value);
    }
    command.spawn().unwrap()
}

fn wait_for(path: &Path, seconds: u64) -> bool {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(seconds) {
        if path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn a_nested_heavy_run_under_a_held_or_disabled_queue_takes_no_lock() {
    if let Ok(state) = std::env::var(QUEUE_ROLE_ENV) {
        let _hold = full_suite_queue(Seat::Suite, None).unwrap();
        fs::write(Path::new(&state).join("taken"), "").unwrap();
        std::thread::sleep(Duration::from_secs(20));
        return;
    }
    let state = temp("queue");
    // A first run holds the machine's queue.
    let mut holder = queue_child(&state, &[]);
    assert!(
        wait_for(&state.join("taken"), 30),
        "the first run never took the queue"
    );
    fs::remove_file(state.join("taken")).unwrap();
    // A run marked as its parent's, or with the queue off, does not wait for it.
    for env in [(QUEUE_HELD_ENV, "1"), (QUEUE_SWITCH_ENV, "off")] {
        let mut nested = queue_child(&state, &[env]);
        assert!(
            wait_for(&state.join("taken"), 10),
            "{env:?} waited on the held queue"
        );
        fs::remove_file(state.join("taken")).unwrap();
        nested.kill().unwrap();
        nested.wait().unwrap();
    }
    // An unmarked run waits and says who holds it.
    let mut waiting = queue_child(&state, &[]);
    std::thread::sleep(Duration::from_millis(2500));
    assert!(
        !state.join("taken").exists(),
        "a second run took a held queue"
    );
    waiting.kill().unwrap();
    waiting.wait().unwrap();
    let said = fs::read_to_string(state.join("stderr")).unwrap();
    assert!(said.contains("holds the machine-wide queue"), "{said}");
    holder.kill().unwrap();
    holder.wait().unwrap();
    let _ = fs::remove_dir_all(&state);
}

const SEAT_ROLE_ENV: &str = "FGOS_CODING_TEST_SEAT_ROLE";
const SEAT_TEST: &str =
    "test_run::build_seats_admit_cargo_slots_minus_one_builds_beside_a_suite_run_and_a_further_one_fails_open";

/// A child of this test binary, state root `state`, that takes a queue seat (`suite`, or a build seat waited for at
/// most `seat` milliseconds), writes `taken-<tag>` once the queue answered and keeps the hold a while.
fn seat_child(state: &Path, tag: &str, seat: &str) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", SEAT_TEST, "--nocapture"])
        .env(SEAT_ROLE_ENV, format!("{}|{tag}|{seat}", state.display()))
        .env("FGOS_STATE_ROOT", state)
        .env_remove(QUEUE_HELD_ENV)
        .env_remove(QUEUE_SWITCH_ENV)
        .stderr(fs::File::create(state.join(format!("stderr-{tag}"))).unwrap())
        .spawn()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn build_seats_admit_cargo_slots_minus_one_builds_beside_a_suite_run_and_a_further_one_fails_open()
{
    // The light run's new caller of the queue: no other test takes a real build seat.
    if let Ok(role) = std::env::var(SEAT_ROLE_ENV) {
        let mut parts = role.split('|');
        let (state, tag, seat) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        );
        let seat = match seat {
            "suite" => Seat::Suite,
            ms => Seat::Build {
                wait: Duration::from_millis(ms.parse().unwrap()),
            },
        };
        let _hold = full_suite_queue(seat, None).unwrap();
        fs::write(Path::new(state).join(format!("taken-{tag}")), "").unwrap();
        std::thread::sleep(Duration::from_secs(30));
        return;
    }
    let state = temp("seats");
    let said = |tag: &str| fs::read_to_string(state.join(format!("stderr-{tag}"))).unwrap();
    let mut children = vec![seat_child(&state, "suite", "suite")];
    assert!(wait_for(&state.join("taken-suite"), 30), "no suite seat");
    // A held suite seat does not hold the build seats: CARGO_SLOTS - 1 builds start beside it.
    for k in 1..CARGO_SLOTS {
        let tag = format!("b{k}");
        children.push(seat_child(&state, &tag, "30000"));
        assert!(
            wait_for(&state.join(format!("taken-{tag}")), 30),
            "build {k} found no seat: {}",
            said(&tag)
        );
        assert!(!said(&tag).contains("without one"), "{}", said(&tag));
    }
    // One more waits, says why, and after its bounded wait builds without a seat.
    children.push(seat_child(&state, "over", "3000"));
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        !state.join("taken-over").exists(),
        "a build took a seat of a full pool"
    );
    assert!(
        said("over").contains(&format!(
            "waiting for a build slot, {} running",
            CARGO_SLOTS - 1
        )),
        "{}",
        said("over")
    );
    assert!(
        wait_for(&state.join("taken-over"), 15),
        "a full pool blocked a build past its wait"
    );
    assert!(
        said("over").contains("building without one"),
        "{}",
        said("over")
    );
    // A holder that dies frees its seat at once for the next build.
    children[1].kill().unwrap();
    children[1].wait().unwrap();
    children.push(seat_child(&state, "next", "30000"));
    assert!(
        wait_for(&state.join("taken-next"), 15),
        "the dead holder's seat was not freed"
    );
    assert!(!said("next").contains("without one"), "{}", said("next"));
    for mut child in children {
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = fs::remove_dir_all(&state);
}

/// The opt-in compile cache's gate: a missing or pre-0.21 sccache counts as absent; a usable one gets a user-only
/// cache directory, a server started without `SCCACHE_BASEDIRS` of its own (a base set on the server would win over
/// each build's own checkout, measured in phase 7), and a cargo env that strips the build's checkout.
#[cfg(unix)]
#[test]
fn the_compile_cache_needs_sccache_0_21_and_starts_a_user_only_server_without_bases() {
    assert_eq!(sccache_version("sccache 0.21.0\n"), Some([0, 21, 0]));
    assert_eq!(sccache_version("sccache 0.10.0"), Some([0, 10, 0]));
    assert_eq!(sccache_version("sccache 1.2.3-beta"), Some([1, 2, 3]));
    assert_eq!(sccache_version("sccache"), None);
    assert_eq!(sccache_version("sccache x.y"), None);

    let at = temp("sccache");
    let fake = |version: &str| {
        let bin = at.join(format!("sccache-{version}"));
        let log = at.join(format!("calls-{version}.txt"));
        let script = format!(
            "#!/bin/sh\necho \"$1 basedirs=${{SCCACHE_BASEDIRS-unset}} idle=$SCCACHE_IDLE_TIMEOUT\" >> {}\n\
             case \"$1\" in --version) echo \"sccache {version}\";; esac\nexit 0\n",
            log.display()
        );
        fgos_process::test_support::install_script(&bin, script.as_bytes());
        (bin, log)
    };
    let (root, main) = (at.join("wt"), at.join("main"));
    for old in ["0.20.9", "0.10.0"] {
        let (bin, log) = fake(old);
        let refused = compile_cache_with(&bin, &at.join("dir-old"), &root, &main).unwrap_err();
        assert!(refused.contains("older than 0.21.0"), "{refused}");
        assert_eq!(
            fs::read_to_string(&log).unwrap().lines().count(),
            1,
            "only --version ran"
        );
        assert!(!at.join("dir-old").exists());
    }

    let (bin, log) = fake("0.21.0");
    let dir = at.join("cache-dir");
    let cache = compile_cache_with(&bin, &dir, &root, &main).unwrap();
    assert_eq!(cache.version, "0.21.0");
    let env: BTreeMap<String, String> = cache.env.into_iter().collect();
    assert_eq!(env["RUSTC_WRAPPER"], bin.display().to_string());
    assert_eq!(env["CARGO_INCREMENTAL"], "0");
    assert_eq!(
        env["SCCACHE_BASEDIRS"],
        format!("{}:{}", root.display(), main.display())
    );
    assert_eq!(env["SCCACHE_DIR"], dir.join("cache").display().to_string());
    assert_eq!(
        env["SCCACHE_SERVER_UDS"],
        dir.join("server.sock").display().to_string()
    );
    assert_eq!(env["SCCACHE_IGNORE_SERVER_IO_ERROR"], "1");
    let idle: u64 = env["SCCACHE_IDLE_TIMEOUT"].parse().unwrap();
    assert!(idle > 0, "the server always exits when idle");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700,
        "the cache directory and its socket are the user's own"
    );
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        format!(
            "--version basedirs=unset idle=\n--start-server basedirs=unset idle={idle}\n\
             --show-stats basedirs=unset idle={idle}\n"
        )
    );
}

/// Owns the narrowed run of a whole plan: the files that quote a failing name, a name pattern for the runner (on the
/// rerun too) and exact filters for libtest; every file when a name is quoted nowhere, no narrowing when the failing
/// name is a test file.
#[test]
fn a_whole_run_given_failing_names_runs_only_those_tests() {
    let root = temp("only");
    write(&root, "Cargo.toml", "");
    write(&root, "test/t0.test.mjs", "test('parses (x) # one', f);\n");
    write(&root, "test/t1.test.mjs", "test('unrelated', f);\n");
    let calls: RefCell<Vec<ChildSpec>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        calls.borrow_mut().push(spec.clone());
        match env_of(spec, FAILED_FILES_ENV) {
            Some(log) => {
                let failed = root.join("test/t0.test.mjs");
                fs::write(log, format!("{}\n", failed.display())).unwrap();
                1
            }
            None => 0,
        }
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &both(),
    };
    let mut plan = full_plan(2);
    plan.crates = None;
    let narrowed = |names: &[&str]| {
        calls.borrow_mut().clear();
        let asked = RunArgs {
            shared: false,
            only_tests: strings(names),
            report: None,
            ..args(false, &[])
        };
        run(&plan, &asked, &settings(), &ports).unwrap();
        calls
            .borrow()
            .iter()
            .map(|spec| spec.args.clone())
            .collect::<Vec<_>>()
    };

    let pattern = r"--test-name-pattern=^parses \(x\) # one$";
    let ran = narrowed(&[r"parses (x) \# one"]);
    assert_eq!(ran[0], ["--flag", pattern, "test/t0.test.mjs"]);
    assert_eq!(ran[1], ["--flag", pattern, "test/t0.test.mjs"], "rerun");
    assert_eq!(
        ran[2],
        [
            "test",
            "--no-fail-fast",
            "--workspace",
            "--",
            "--exact",
            r"parses (x) \# one"
        ]
    );

    let ran = narrowed(&["m::tests::panics - should panic"]);
    assert_eq!(
        ran[0],
        [
            "--flag",
            "--test-name-pattern=^m::tests::panics - should panic$"
        ],
        "quoted by no file: every file is loaded"
    );
    assert_eq!(ran[2].last().unwrap(), "m::tests::panics");

    let ran = narrowed(&["/x/test/t1.test.mjs"]);
    assert_eq!(ran[0], ["--flag"]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_junit_runner_is_counted_from_its_report_reruns_the_failed_names_once_and_leaves_doctests_to_cargo(
) {
    let root = temp("junit-runner");
    write(&root, "Cargo.toml", "[workspace]\n");
    let report = root.join("out/junit.xml");
    fs::create_dir_all(root.join("out")).unwrap();
    let settings = TestSettings {
        rust_junit: Some(fgos_coding::settings::JunitRunner {
            run: strings(&["fake-runner", "run"]),
            // Relative to the project root, where nextest writes, wherever cargo builds.
            report: "out/junit.xml".into(),
        }),
        ..TestSettings::default()
    };
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        let mut call = vec![spec.program.clone()];
        call.extend(spec.args.clone());
        calls.borrow_mut().push(call);
        if spec.program != "fake-runner" {
            return 0;
        }
        let again = spec.args.iter().any(|a| a == "--exact");
        let red = if again { "" } else { "<failure/>" };
        fs::write(
            &report,
            format!("<testsuite><testcase name=\"m::t\">{red}</testcase></testsuite>"),
        )
        .unwrap();
        if again {
            0
        } else {
            100
        }
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &toolchains(&strings(&["rust"])),
    };
    assert_eq!(
        run(&full_plan(0), &args(false, &[]), &settings, &ports),
        Ok(0),
        "green on the second run is flaky, not red"
    );
    assert_eq!(
        *calls.borrow(),
        [
            strings(&["fake-runner", "run", "--workspace"]),
            strings(&["fake-runner", "run", "--workspace", "--", "--exact", "m::t"]),
            strings(&["cargo", "test", "--no-fail-fast", "--doc", "--workspace"]),
        ]
    );
    let _ = fs::remove_dir_all(&root);
}

/// Owns the doctest side of a junit runner: `cargo test --doc` takes the runner's own package choice but no name
/// filter (a doctest name holds spaces, which `--exact` never matches), and a red doctest is named by its own lines,
/// so it is not reported as a failure without a name.
#[test]
fn doctests_beside_a_junit_runner_follow_its_selection_and_filters() {
    let root = temp("junit-doc");
    write(&root, "Cargo.toml", "[workspace]\n");
    let settings = TestSettings {
        rust_junit: Some(fgos_coding::settings::JunitRunner {
            run: strings(&["fake-runner", "run"]),
            report: "junit.xml".into(),
        }),
        ..TestSettings::default()
    };
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        calls.borrow_mut().push(spec.args.clone());
        if spec.program == "fake-runner" {
            fs::write(root.join("junit.xml"), "<testsuite></testsuite>").unwrap();
        }
        0
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &toolchains(&strings(&["rust"])),
    };
    let mut plan = light_plan(&[]);
    plan.all_tests = Vec::new();
    let asked = RunArgs {
        only_tests: strings(&["src/lib.rs - f (line 3)"]),
        ..args(false, &[])
    };
    run(&plan, &asked, &settings, &ports).unwrap();
    assert_eq!(
        calls.borrow().last().unwrap(),
        &strings(&["test", "--no-fail-fast", "--doc", "-p", "one"])
    );

    // A red doctest is named by cargo's own lines, so the run records its target and no failure without a name.
    let red = |spec: &ChildSpec| {
        if let Some(copy) = &spec.stderr_copy {
            if spec.args.iter().any(|a| a == "--doc") {
                fs::write(
                    copy,
                    "error: doctest failed, to rerun pass `-p one --doc`\n",
                )
                .unwrap();
                return 101;
            }
        }
        spawn(spec)
    };
    let ports = RunPorts {
        spawn: &red,
        ..ports
    };
    assert_eq!(run(&plan, &asked, &settings, &ports), Ok(101));
    let lines = fs::read_to_string(root.join(RUN_METRICS_PATH)).unwrap();
    let last: serde_json::Value = serde_json::from_str(lines.lines().last().unwrap()).unwrap();
    assert_eq!(
        last["cargoFailedTargets"],
        serde_json::json!(["-p one --doc"])
    );
    let _ = fs::remove_dir_all(&root);
}

/// Owns the flaky names of a junit rerun that stays red: a name that passed the second time is still said to be flaky.
#[test]
fn a_junit_rerun_that_stays_red_still_records_the_names_that_passed_as_flaky() {
    let root = temp("junit-flaky");
    write(&root, "Cargo.toml", "[workspace]\n");
    let settings = TestSettings {
        rust_junit: Some(fgos_coding::settings::JunitRunner {
            run: strings(&["fake-runner", "run"]),
            report: "junit.xml".into(),
        }),
        ..TestSettings::default()
    };
    let spawn = |spec: &ChildSpec| {
        if spec.program != "fake-runner" {
            return 0;
        }
        let first = !spec.args.iter().any(|a| a == "--exact");
        let shaky = if first { "<failure/>" } else { "" };
        fs::write(
            root.join("junit.xml"),
            format!(
                "<testsuite><testcase name=\"m::broken\"><failure/></testcase>\
                 <testcase name=\"m::shaky\">{shaky}</testcase></testsuite>"
            ),
        )
        .unwrap();
        100
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &toolchains(&strings(&["rust"])),
    };
    assert_eq!(
        run(&full_plan(0), &args(false, &[]), &settings, &ports),
        Ok(100)
    );
    let lines = fs::read_to_string(root.join(RUN_METRICS_PATH)).unwrap();
    let last: serde_json::Value = serde_json::from_str(lines.lines().last().unwrap()).unwrap();
    assert_eq!(last["cargoRerun"]["flaky"], serde_json::json!(["m::shaky"]));
    let _ = fs::remove_dir_all(&root);
}

/// One run of a junit runner over a full plan: `first` and `again` are the report and stderr of the first run and of
/// the rerun. Answers the exit status, the runner calls (doctests left out) and the run's metrics line.
fn junit_run(
    label: &str,
    first: (&str, &str, i32),
    again: (&str, &str, i32),
) -> (i32, usize, serde_json::Value) {
    let root = temp(label);
    write(&root, "Cargo.toml", "[workspace]\n");
    let settings = TestSettings {
        rust_junit: Some(fgos_coding::settings::JunitRunner {
            run: strings(&["fake-runner", "run"]),
            report: "junit.xml".into(),
        }),
        ..TestSettings::default()
    };
    let calls = std::cell::Cell::new(0);
    let spawn = |spec: &ChildSpec| {
        if spec.program != "fake-runner" {
            return 0;
        }
        calls.set(calls.get() + 1);
        let (cases, said, status) = if calls.get() == 1 { first } else { again };
        fs::write(
            root.join("junit.xml"),
            format!("<testsuite>{cases}</testsuite>"),
        )
        .unwrap();
        if let Some(copy) = &spec.stderr_copy {
            fs::write(copy, said).unwrap();
        }
        status
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &toolchains(&strings(&["rust"])),
    };
    let status = run(&full_plan(0), &args(false, &[]), &settings, &ports).unwrap();
    let lines = fs::read_to_string(root.join(RUN_METRICS_PATH)).unwrap();
    let last = serde_json::from_str(lines.lines().last().unwrap()).unwrap();
    let _ = fs::remove_dir_all(&root);
    (status, calls.get(), last)
}

const RED: &str = "<testcase name=\"m::t\"><failure/></testcase>";
const GREEN: &str = "<testcase name=\"m::t\"/>";

/// Owns a junit run cut short: its report lists only the tests that started, so no rerun can clear its red.
#[test]
fn a_junit_run_cut_short_stays_red_and_is_not_rerun() {
    for said in [
        "warning: 94/151 tests were not run due to global timeout\n",
        "\u{1b}[33;1mwarning\u{1b}[0m: \u{1b}[1m3\u{1b}[0m/\u{1b}[1m9\u{1b}[0m tests were not run due to \u{1b}[1msignal\u{1b}[0m\n",
    ] {
        let (status, calls, line) = junit_run("junit-cut", (RED, said, 100), (GREEN, "", 0));
        assert_eq!((status, calls), (100, 1), "{said:?}");
        assert!(line["cargoRerun"].is_null(), "{line}");
    }
    // A test's own output, indented by the runner, says nothing about the run.
    let echoed = "    warning: 1/2 tests were not run due to signal\n";
    let (status, calls, _) = junit_run("junit-echo", (RED, echoed, 100), (GREEN, "", 0));
    assert_eq!((status, calls), (0, 2));
}

/// Owns what clears a junit red: the rerun's report shows every failed name ran and passed.
#[test]
fn a_junit_rerun_clears_a_red_only_for_names_it_ran_and_passed() {
    for again in ["", "<testcase name=\"m::t\"><skipped/></testcase>"] {
        let (status, _, line) = junit_run("junit-gone", (RED, "", 100), (again, "", 0));
        assert_eq!(status, 100, "{again:?}");
        assert!(line["cargoRerun"]["flaky"].is_null(), "{line}");
    }
}

/// Owns a narrowed `cargo test` run that asks for a doctest: `--exact` never matches its spaced name, so the doctests
/// of the chosen packages run without a name filter.
#[test]
fn a_narrowed_cargo_run_that_names_a_doctest_runs_the_doctests_unfiltered() {
    let root = temp("doc-narrowed");
    write(&root, "Cargo.toml", "[workspace]\n");
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        calls.borrow_mut().push(spec.args.clone());
        if spec.args.iter().any(|a| a == "--doc") {
            if let Some(copy) = &spec.stderr_copy {
                fs::write(
                    copy,
                    "error: doctest failed, to rerun pass `-p one --doc`\n",
                )
                .unwrap();
            }
            return 101;
        }
        0
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        toolchains: &toolchains(&strings(&["rust"])),
    };
    let mut plan = light_plan(&[]);
    plan.all_tests = Vec::new();
    let asked = RunArgs {
        only_tests: strings(&["src/lib.rs - f (line 3)"]),
        ..args(false, &[])
    };
    assert_eq!(
        run(&plan, &asked, &TestSettings::default(), &ports),
        Ok(101)
    );
    assert_eq!(
        calls.borrow().last().unwrap(),
        &strings(&["test", "--no-fail-fast", "--doc", "-p", "one"])
    );
    let _ = fs::remove_dir_all(&root);
}

/// Owns the fallback from a declared nextest runner the checkout cannot use: the config is read from the trusted main
/// checkout, so a branch without the junit setting, or a machine with a nextest too old for the flags, runs
/// `cargo test` instead of failing for want of a report.
#[cfg(unix)]
#[test]
fn a_nextest_runner_the_checkout_cannot_use_falls_back_to_cargo_test() {
    let root = temp("junit-unusable");
    write(&root, "Cargo.toml", "[workspace]\n");
    let runner = |status: i32| {
        let path = root.join(format!("cargo-{status}"));
        fgos_process::test_support::install_script(
            &path,
            format!("#!/bin/sh\nexit {status}\n").as_bytes(),
        );
        path.display().to_string()
    };
    let program_of = |program: String| {
        let settings = TestSettings {
            rust_junit: Some(fgos_coding::settings::JunitRunner {
                run: vec![program, "nextest".into(), "run".into()],
                report: "junit.xml".into(),
            }),
            ..TestSettings::default()
        };
        let first: RefCell<Option<String>> = RefCell::new(None);
        let spawn = |spec: &ChildSpec| {
            first.borrow_mut().get_or_insert(spec.program.clone());
            fs::write(root.join("junit.xml"), "<testsuite></testsuite>").unwrap();
            0
        };
        let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
        let ports = RunPorts {
            spawn: &spawn,
            queue: &queue,
            pressure: &no_pressure,
            agents: &|| None,
            root: root.clone(),
            main: root.clone(),
            compile_cache: &|| None,
            toolchains: &toolchains(&strings(&["rust"])),
        };
        assert_eq!(
            run(&full_plan(0), &args(false, &[]), &settings, &ports),
            Ok(0)
        );
        let program = first.borrow().clone().unwrap();
        program
    };
    let works = runner(0);
    assert_eq!(program_of(works.clone()), "cargo", "no nextest config");
    write(
        &root,
        ".config/nextest.toml",
        "[profile.default]\n# junit\n",
    );
    assert_eq!(program_of(works.clone()), "cargo", "no junit setting");
    write(
        &root,
        ".config/nextest.toml",
        "[profile.default.junit]\npath = \"junit.xml\"\n",
    );
    assert_eq!(program_of(works.clone()), works);
    assert_eq!(program_of(runner(2)), "cargo", "flags refused");
    let _ = fs::remove_dir_all(&root);
}

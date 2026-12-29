//! The Node adapter: dependency-recorded runs and missing runner refusal.

use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapters::node::{DEP_RECORD_ENV, FAILED_FILES_ENV};
use fgos_coding::test::adapters::rust::Affected;
use fgos_coding::test::depmap::{self, DEP_MAP_PATH};
use fgos_coding::test::plan::PlanOutcome;
use fgos_coding::test::run::{run, ChildSpec, Hold, PressureSnapshot, RunArgs, RunPorts, Seat};
use fgos_coding::test::toolchain::{toolchains, Toolchain};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static DIRS: AtomicUsize = AtomicUsize::new(0);

fn temp(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-coding-node-adapter-{label}-{}-{}",
        std::process::id(),
        DIRS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn record(owner: &str, deps: &[&str]) -> depmap::Record {
    depmap::Record {
        owner: owner.into(),
        deps: strings(deps),
    }
}

fn both() -> Vec<Box<dyn Toolchain>> {
    toolchains(&["rust".to_owned(), "node".to_owned()])
}

fn no_pressure() -> PressureSnapshot {
    PressureSnapshot::default()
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

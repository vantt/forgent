//! The Node adapter: dependency-recorded runs and missing runner refusal.

use crate::support::{args, both, full_plan, light_plan, no_pressure, settings, strings, temp};
use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapters::node::{DEP_RECORD_ENV, FAILED_FILES_ENV};
use fgos_coding::test::depmap::{self, DEP_MAP_PATH};
use fgos_coding::test::run::{run, ChildSpec, Hold, RunPorts, Seat};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;

fn record(owner: &str, deps: &[&str]) -> depmap::Record {
    depmap::Record {
        owner: owner.into(),
        deps: strings(deps),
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
        adapters: &both(),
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
fn a_red_known_only_by_its_file_names_no_test_and_says_so_on_the_report_line() {
    // The rerun test sees the files rerun, not what the verify report is told about them.
    let root = temp("node-report");
    let report = root.join("report");
    let spawn = |spec: &ChildSpec| {
        let log = env_of(spec, FAILED_FILES_ENV).unwrap_or_default();
        if !log.is_empty() {
            fs::write(
                log,
                format!("{}\n", root.join("test/t1.test.mjs").display()),
            )
            .unwrap();
        }
        if let Some(file) = env_of(spec, "FGOS_VERIFY_REPORT") {
            fs::write(file, "{\"testsRun\":1}\n").unwrap();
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
        adapters: &both(),
    };
    let mut asked = args(false, &[]);
    asked.report = Some(report.clone());
    let plan = light_plan(&["test/t1.test.mjs"]);
    assert_eq!(run(&plan, &asked, &settings(), &ports), Ok(1));
    let line: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(line["failing"], serde_json::json!([]));
    assert_eq!(line["namesAreWholeFailure"], false);
    assert_eq!(line["missingJudged"], false);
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
        adapters: &both(),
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

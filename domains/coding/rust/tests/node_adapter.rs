//! The Node adapter: what every run records, what it reads from the runner's report and the missing runner refusal.

use crate::support::{
    adapters, args, both, full_plan, git, keep_list, light_plan, no_pressure, recording, settings,
    strings, temp, write,
};
use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapter::{named, Adapters, Inputs};
use fgos_coding::test::adapters::node::{DEP_RECORD_ENV, FAILED_FILES_ENV, JUNIT_ENV};
use fgos_coding::test::depmap;
use fgos_coding::test::plan::PlanOutcome;
use fgos_coding::test::run::{run, ChildSpec, Hold, RunArgs, RunPorts, Seat, RUN_METRICS_PATH};
use fgos_coding::test::seats::TestSeats;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn env_of<'a>(spec: &'a ChildSpec, key: &str) -> Option<&'a str> {
    spec.env
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[test]
fn records_inputs_only_when_asked_and_a_narrowed_run_completes_no_list() {
    let root = temp("record");
    let recorded: RefCell<Vec<Option<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        let record_to = env_of(spec, DEP_RECORD_ENV).map(str::to_owned);
        recorded.borrow_mut().push(record_to.clone());
        if let Some(file) = record_to {
            fs::write(
                &file,
                "{\"owner\":\"test/t1.test.mjs\",\"deps\":[\"new\"]}\n",
            )
            .unwrap();
        }
        0
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let node = both();
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.clone(),
        main: root.clone(),
        compile_cache: &|| None,
        seats: &TestSeats::off(),
        adapters: &node,
    };
    assert_eq!(
        run(&full_plan(2), &recording(&["--x"]), &settings(), &ports),
        Ok(0)
    );
    assert!(recorded.borrow()[0].is_some(), "a recording run records");
    let inputs = named(&node, "node")
        .unwrap()
        .inputs(&root, "test/t1.test.mjs", &settings());
    assert_eq!(inputs, Inputs::Unknown, "a narrowed run completes no list");
    // A run that does not ask hands the runner no file to record into.
    recorded.borrow_mut().clear();
    assert_eq!(run(&full_plan(2), &args(&[]), &settings(), &ports), Ok(0));
    assert_eq!(recorded.borrow()[0], None, "only a run asked to records");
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
        seats: &TestSeats::off(),
        adapters: &both(),
    };
    let mut asked = args(&[]);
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
        seats: &TestSeats::off(),
        adapters: &both(),
    };
    let refusal = run(
        &light_plan(&["test/t1.test.mjs"]),
        &args(&[]),
        &TestSettings::default(),
        &ports,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "node-runner-undeclared");
    assert_eq!(*spawned.borrow(), 0);
    let _ = fs::remove_dir_all(&root);
}

/// What one fake run of the runner leaves behind.
#[derive(Clone, Default)]
struct Left {
    status: i32,
    /// `(file, name, state)`; `None`: the runner writes no JUnit file.
    cases: Option<Vec<(&'static str, &'static str, &'static str)>>,
    cut: bool,
    failed_list: Vec<&'static str>,
    records: &'static str,
}

fn junit(cases: &[(&str, &str, &str)]) -> String {
    let mut out = String::from("<testsuites>\n<testsuite name=\"s\">\n");
    for (file, name, state) in cases {
        // A suite hook that failed: an error outside every case.
        if *state == "hook" {
            out.push_str("<error message=\"after all\"/>\n");
            continue;
        }
        let body = match *state {
            "failed" => "><failure/></testcase>",
            "skipped" => "><skipped/></testcase>",
            _ => "/>",
        };
        out.push_str(&format!(
            "<testcase classname=\"{file}\" name=\"{name}\"{body}\n"
        ));
    }
    out + "</testsuite>\n</testsuites>\n"
}

/// Runs `plan` with a runner that leaves `runs` behind, one per child, and answers the exit, the report line and the
/// arguments each child got.
fn run_left(
    root: &Path,
    adapters: &Adapters,
    plan: &PlanOutcome,
    mut asked: RunArgs,
    runs: &[Left],
) -> (i32, Value, Vec<Vec<String>>) {
    let children: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
        let left = &runs[children.borrow().len()];
        children.borrow_mut().push(spec.args.clone());
        if let Some(cases) = &left.cases {
            let mut text = junit(cases);
            if left.cut {
                text.truncate(text.find("</testsuite>").unwrap());
            }
            fs::write(env_of(spec, JUNIT_ENV).unwrap(), text).unwrap();
        }
        let failed: String = left
            .failed_list
            .iter()
            .map(|f| format!("{}\n", root.join(f).display()))
            .collect();
        fs::write(env_of(spec, FAILED_FILES_ENV).unwrap(), failed).unwrap();
        if let Some(file) = env_of(spec, DEP_RECORD_ENV) {
            fs::write(file, left.records).unwrap();
        }
        if let Some(file) = env_of(spec, "FGOS_VERIFY_REPORT") {
            fs::write(file, "{\"testsRun\":1}\n").unwrap();
        }
        left.status
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.to_path_buf(),
        main: root.to_path_buf(),
        compile_cache: &|| None,
        seats: &TestSeats::off(),
        adapters,
    };
    let report = root.join("report");
    let _ = fs::remove_file(&report);
    asked.report = Some(report.clone());
    let status = run(plan, &asked, &settings(), &ports).unwrap();
    let line = serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    let asked_for = children.borrow().clone();
    (status, line, asked_for)
}

fn names_of(line: &Value, list: &str) -> Vec<(String, String)> {
    line[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["suite"].as_str().unwrap().to_owned(),
                t["name"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn pair(file: &str, name: &str) -> (String, String) {
    (file.to_owned(), name.to_owned())
}

const T1: &str = "test/t1.test.mjs";
const T2: &str = "test/t2.test.mjs";

fn two_files(label: &str) -> (PathBuf, PlanOutcome) {
    (temp(label), light_plan(&[T1, T2]))
}

#[test]
fn outcomes_of_a_junit_file_are_named_by_file_and_full_name() {
    let (root, plan) = two_files("junit-names");
    let left = Left {
        status: 1,
        cases: Some(vec![
            (T1, "suite red", "failed"),
            (T1, "green", "passed"),
            (T2, "green", "passed"),
            (T2, "off", "skipped"),
        ]),
        ..Left::default()
    };
    // The second run of the failed file is still red.
    let (status, line, asked) = run_left(
        &root,
        &adapters(&["node"]),
        &plan,
        args(&[]),
        &[left.clone(), left],
    );
    assert_eq!(status, 1);
    assert_eq!(names_of(&line, "failing"), [pair(T1, "suite red")]);
    assert_eq!(names_of(&line, "skipped"), [pair(T2, "off")]);
    assert_eq!(line["namesAreWholeFailure"], true, "{line}");
    assert_eq!(line["missingJudged"], true, "{line}");
    assert_eq!(asked[1], ["--flag", T1]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn outcomes_that_name_only_part_of_the_red_are_never_rerun_nor_called_whole() {
    let (root, plan) = two_files("junit-unnamed");
    let green: &[(&str, &str, &str)] = &[(T1, "a", "passed"), (T2, "b", "passed")];
    let cases = [
        // A file that failed or stopped as a whole.
        (1, vec![(T1, "a", "failed"), (T2, T2, "failed")], false),
        // A guard of the runner, or the runner killed, over a report that is all green.
        (2, green.to_vec(), false),
        (137, green.to_vec(), false),
        // A cut file, and a red exit no case explains.
        (0, green.to_vec(), true),
        (1, green.to_vec(), false),
        // A green exit over a failing case contradicts the file.
        (0, vec![(T1, "a", "failed")], false),
        // A failure outside every case, behind a green exit over cases that all passed.
        (0, [green, &[("", "", "hook")]].concat(), false),
    ];
    for (code, cases, cut) in cases {
        let left = Left {
            status: code,
            cases: Some(cases.clone()),
            cut,
            ..Left::default()
        };
        let (status, line, asked) =
            run_left(&root, &adapters(&["node"]), &plan, args(&[]), &[left]);
        assert_ne!(status, 0, "{code} {cases:?} {cut}");
        assert_eq!(asked.len(), 1, "no rerun: {code} {cases:?} {cut}");
        assert_eq!(
            line["namesAreWholeFailure"], false,
            "{code} {cases:?} {cut} {line}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn outcomes_are_flaky_only_when_the_second_run_shows_each_failed_test_passing() {
    let (root, plan) = two_files("junit-flaky");
    let red = Left {
        status: 1,
        cases: Some(vec![(T1, "a", "failed"), (T2, "b", "passed")]),
        ..Left::default()
    };
    let again = |cases| Left {
        status: 0,
        cases: Some(cases),
        ..Left::default()
    };
    let node = adapters(&["node"]);
    let (status, line, _) = run_left(
        &root,
        &node,
        &plan,
        args(&[]),
        &[red.clone(), again(vec![(T1, "a", "passed")])],
    );
    assert_eq!(status, 0, "{line}");
    assert_eq!(names_of(&line, "flaky"), [pair(T1, "a")]);
    assert_eq!(names_of(&line, "failing"), []);
    // Green without the failed test in the report clears nothing.
    let (status, line, _) = run_left(
        &root,
        &node,
        &plan,
        args(&[]),
        &[red, again(vec![(T1, "other", "passed")])],
    );
    assert_eq!(status, 1, "{line}");
    assert_eq!(names_of(&line, "failing"), [pair(T1, "a")]);
    let _ = fs::remove_dir_all(&root);
}

fn record_line(owner: &str, deps: &[&str], trees: &[&str]) -> String {
    format!(
        "{}\n",
        json!({"owner": owner, "deps": deps, "trees": trees})
    )
}

#[test]
fn records_inputs_every_run_answers_the_lists_of_whole_passing_files() {
    let (root, plan) = two_files("records");
    let records: &'static str = Box::leak(
        (record_line(T1, &["./", "lib/", "**/", "rust:bin:fgos"], &["lib", "."])
            + &record_line(T2, &["data/x"], &[]))
            .into_boxed_str(),
    );
    let left = Left {
        status: 1,
        cases: Some(vec![(T1, "a", "passed"), (T2, "b", "failed")]),
        records,
        ..Left::default()
    };
    let node = adapters(&["node"]);
    let mut settings = settings();
    settings.tools.rust_artifacts = BTreeMap::from([("fgos".to_owned(), "fgos".to_owned())]);
    let inputs = |unit: &str| named(&node, "node").unwrap().inputs(&root, unit, &settings);
    assert_eq!(inputs(T1), Inputs::Unknown, "nothing ran yet");
    run_left(&root, &node, &plan, recording(&[]), &[left.clone(), left]);
    assert_eq!(
        inputs(T1),
        Inputs::Known(strings(&["**", "./", "lib/**", "rust:fgos", T1]))
    );
    assert_eq!(
        inputs(T2),
        Inputs::Unknown,
        "a failing file has no whole list"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_recorded_run_writes_what_each_passing_file_touched_into_the_dependency_map() {
    let (root, plan) = two_files("records-map");
    let records: &'static str = Box::leak(
        (record_line(T1, &["lib/", "**/", "rust:bin:fgos"], &["lib", "."])
            + &record_line(T2, &["data/x"], &[]))
            .into_boxed_str(),
    );
    let left = Left {
        records,
        ..Left::default()
    };
    let node = adapters(&["node"]);
    run_left(&root, &node, &plan, recording(&[]), &[left]);
    let map = depmap::read(&root.join(depmap::DEP_MAP_PATH)).unwrap();
    assert_eq!(map.tests[T1], ["**/", "lib/", "rust:fgos", T1]);
    assert_eq!(map.tests[T2], ["data/x", T2]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_whole_clean_recorded_run_replaces_a_dependency_map_that_cannot_be_read() {
    let root = temp("records-broken-map");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".gitignore", ".fgos/\nreport\n");
    write(&root, T1, "\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "one"]);
    write(&root, depmap::DEP_MAP_PATH, "{");
    let mut plan = full_plan(1);
    plan.listed.get_mut("node").unwrap().truncate(1);
    plan.listed.get_mut("node").unwrap()[0].name = T1.to_owned();
    let records: &'static str = Box::leak(record_line(T1, &["new"], &[]).into_boxed_str());
    let left = Left {
        cases: Some(vec![(T1, "a", "passed")]),
        records,
        ..Left::default()
    };
    let mut node = settings();
    node.tools.node_files = strings(&[T1]);
    run_left(&root, &adapters(&["node"]), &plan, recording(&[]), &[left]);
    let map = depmap::read(&root.join(depmap::DEP_MAP_PATH)).unwrap();
    assert_eq!(map.tests[T1], ["new", T1]);
    assert_eq!(map.sha, Some(git(&root, &["rev-parse", "HEAD"])));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_file_that_did_not_write_all_of_its_record_keeps_its_map_entry() {
    let (root, plan) = two_files("records-unfinished-map");
    let run = |records: String| {
        let left = Left {
            records: Box::leak(records.into_boxed_str()),
            ..Left::default()
        };
        run_left(&root, &adapters(&["node"]), &plan, recording(&[]), &[left]);
        depmap::read(&root.join(depmap::DEP_MAP_PATH)).unwrap()
    };
    run(record_line(T1, &["whole"], &[]));
    let started = json!({"owner": T1, "pid": 7, "start": true, "deps": []});
    let map = run(format!("{started}\n{}", record_line(T2, &["data/x"], &[])));
    assert_eq!(map.tests[T1], [T1, "whole"]);
    assert_eq!(map.tests[T2], ["data/x", T2]);
    let _ = fs::remove_dir_all(&root);
}

// A record marked incomplete, as a file that starts a shell or a built binary writes, is still all the map can know
// of it: without an entry the file would run on every change.
#[test]
fn a_passing_file_with_an_incomplete_record_gets_a_dependency_map_entry() {
    let (root, plan) = two_files("records-incomplete-map");
    let marked = json!({"owner": T1, "pid": 7, "deps": ["lib/"], "incomplete": true});
    let left = Left {
        records: Box::leak(format!("{marked}\n").into_boxed_str()),
        ..Left::default()
    };
    run_left(&root, &adapters(&["node"]), &plan, recording(&[]), &[left]);
    let map = depmap::read(&root.join(depmap::DEP_MAP_PATH)).unwrap();
    assert_eq!(map.tests[T1], ["lib/", T1]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn records_inputs_a_guarded_run_completes_no_list() {
    let (root, plan) = two_files("records-guard");
    let records: &'static str = Box::leak(
        (record_line(T1, &["new"], &[]) + &record_line(T2, &["new"], &[])).into_boxed_str(),
    );
    let left = Left {
        status: 2,
        cases: Some(vec![(T1, "a", "passed"), (T2, "b", "passed")]),
        records,
        ..Left::default()
    };
    let node = adapters(&["node"]);
    run_left(&root, &node, &plan, recording(&[]), &[left]);
    let inputs = named(&node, "node").unwrap().inputs(&root, T1, &settings());
    assert_eq!(inputs, Inputs::Unknown);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn records_inputs_a_file_whose_record_is_not_whole_answers_no_list() {
    for (label, open) in [
        (
            "never-ended",
            json!({"owner": T1, "pid": 7, "start": true, "deps": []}),
        ),
        (
            "marked",
            json!({"owner": T1, "pid": 7, "deps": [], "incomplete": true}),
        ),
    ] {
        let (root, plan) = two_files(&format!("records-{label}"));
        let ended = json!({"owner": T2, "pid": 8, "deps": ["new"]});
        let records: &'static str = Box::leak(
            format!(
                "{}\n{open}\n{}{ended}\n",
                json!({"owner": T2, "pid": 8, "start": true, "deps": []}),
                record_line(T1, &["new"], &[]),
            )
            .into_boxed_str(),
        );
        let left = Left {
            status: 0,
            cases: Some(vec![(T1, "a", "passed"), (T2, "b", "passed")]),
            records,
            ..Left::default()
        };
        let node = adapters(&["node"]);
        run_left(&root, &node, &plan, recording(&[]), &[left]);
        let inputs = |unit: &str| {
            named(&node, "node")
                .unwrap()
                .inputs(&root, unit, &settings())
        };
        assert_eq!(inputs(T1), Inputs::Unknown, "{label}");
        assert!(matches!(inputs(T2), Inputs::Known(_)), "{label}");
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn records_inputs_a_handed_run_output_directory_is_not_an_input() {
    let (root, plan) = two_files("records-output");
    let records: &'static str = Box::leak(
        record_line(
            T1,
            &["target/debug/", ".fgos/runtime/x/", "lib/"],
            &["target/debug", ".fgos/runtime/x", "lib"],
        )
        .into_boxed_str(),
    );
    let left = Left {
        status: 0,
        cases: Some(vec![(T1, "a", "passed"), (T2, "b", "passed")]),
        records,
        ..Left::default()
    };
    let node = adapters(&["node"]);
    run_left(&root, &node, &plan, recording(&[]), &[left]);
    assert_eq!(
        named(&node, "node").unwrap().inputs(&root, T1, &settings()),
        Inputs::Known(strings(&["lib/**", T1]))
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn outcomes_of_node_are_kept_with_the_installed_modules_in_their_context() {
    let above = temp("installed-modules");
    let root = above.join("project");
    fs::create_dir_all(&root).unwrap();
    let rewrites = std::cell::Cell::new(false);
    let write = |path: &str, text: &str| {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    write(".gitignore", "node_modules/\n.fgos/\nreport\n");
    write(T1, "");
    for args in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "base"],
    ] {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success());
    }
    let spawn = |spec: &ChildSpec| {
        if rewrites.get() {
            fs::write(root.join("node_modules/dep/i.js"), "export const v = 333\n").unwrap();
        }
        let case = [(T1, "a", "passed")];
        fs::write(env_of(spec, JUNIT_ENV).unwrap(), junit(&case)).unwrap();
        let record = record_line(T1, &[T1], &[]);
        fs::write(env_of(spec, DEP_RECORD_ENV).unwrap(), record).unwrap();
        0
    };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let context = || {
        let ports = RunPorts {
            spawn: &spawn,
            queue: &queue,
            pressure: &no_pressure,
            agents: &|| None,
            root: root.clone(),
            main: root.clone(),
            compile_cache: &|| None,
            seats: &TestSeats::off(),
            adapters: &adapters(&["node"]),
        };
        let settings = TestSettings {
            tools: fgos_coding::settings::ToolSettings {
                node_run: Some(strings(&["node", "run.mjs"])),
                ..Default::default()
            },
            ..TestSettings::default()
        };
        let plan = light_plan(&[T1]);
        assert_eq!(run(&plan, &recording(&[]), &settings, &ports), Ok(0));
        let kept = fgos_coding::test::store::kept(&root, Some("node")).unwrap();
        kept.last().unwrap().context.clone()
    };
    write("node_modules/dep/i.js", "export const v = 1\n");
    let first = context();
    assert_eq!(context(), first);
    write("node_modules/dep/i.js", "export const v = 22\n");
    assert_ne!(context(), first);
}

#[test]
fn records_inputs_a_file_with_a_skipped_test_answers_no_list() {
    let (root, plan) = two_files("records-skipped");
    let records: &'static str = Box::leak(
        (record_line(T1, &["new"], &[]) + &record_line(T2, &["new"], &[])).into_boxed_str(),
    );
    let left = Left {
        cases: Some(vec![
            (T1, "a", "passed"),
            (T1, "off", "skipped"),
            (T2, "b", "passed"),
        ]),
        records,
        ..Left::default()
    };
    let node = adapters(&["node"]);
    run_left(&root, &node, &plan, recording(&[]), &[left]);
    let inputs = |file| {
        named(&node, "node")
            .unwrap()
            .inputs(&root, file, &settings())
    };
    assert_eq!(inputs(T1), Inputs::Unknown);
    assert_ne!(inputs(T2), Inputs::Unknown);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_file_that_fails_as_a_whole_is_among_the_reds_the_selection_would_have_left_out() {
    let root = temp("missed-whole");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".gitignore", ".fgos/\nreport\n");
    write(&root, T1, "\n");
    write(&root, T2, "\n");
    write(&root, "notes.txt", "1\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "green"]);
    let green = git(&root, &["rev-parse", "HEAD"]);
    write(&root, "notes.txt", "2\n");
    git(&root, &["commit", "-q", "-am", "later"]);
    for file in [T1, T2] {
        keep_list(&root, "node", file, &[file], false);
    }
    // A recorded map that names no dependency, so that a selection can be made at all.
    let empty = depmap::merge(&Default::default(), &Default::default(), "T0", None);
    depmap::write_atomic(&root.join(depmap::DEP_MAP_PATH), &empty).unwrap();
    write(
        &root,
        RUN_METRICS_PATH,
        &format!("{}\n", json!({"mode": "full", "green": true, "sha": green})),
    );
    let mut plan = full_plan(3);
    plan.listed.get_mut("node").unwrap().truncate(2);
    plan.listed.get_mut("node").unwrap()[0].name = T1.to_owned();
    plan.listed.get_mut("node").unwrap()[1].name = T2.to_owned();
    let left = Left {
        status: 1,
        cases: Some(vec![(T1, T1, "failed"), (T2, "b", "passed")]),
        failed_list: vec![T1],
        ..Left::default()
    };
    let mut node = settings();
    node.tools.node_files = strings(&[T1, T2]);
    run_left(
        &root,
        &adapters(&["node"]),
        &plan,
        args(&[]),
        &[left.clone(), left],
    );
    let kept = fs::read_to_string(root.join(RUN_METRICS_PATH)).unwrap();
    let line: Value = serde_json::from_str(kept.lines().last().unwrap()).unwrap();
    assert_eq!(
        line["missedReds"],
        json!([{"adapter": "node", "unit": T1}]),
        "{line}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn records_inputs_the_surroundings_of_a_run_hold_every_script_its_runner_loads() {
    let root = temp("runner-closure");
    write(
        &root,
        "scripts/run.mjs",
        "import './lib/a.mjs';\nconst recorder = join(root, 'scripts', 'lib', 'rec.mjs');\n",
    );
    write(&root, "scripts/lib/a.mjs", "export * from './b.mjs';\n");
    write(&root, "scripts/lib/b.mjs", "\n");
    write(&root, "scripts/lib/rec.mjs", "\n");
    write(&root, "scripts/lib/unused.mjs", "\n");
    let mut settings = settings();
    settings.tools.node_run = Some(strings(&["node", "scripts/run.mjs"]));
    let node = adapters(&["node"]);
    let told = named(&node, "node")
        .unwrap()
        .surroundings(&root, &settings)
        .unwrap();
    for script in ["run.mjs", "lib/a.mjs", "lib/b.mjs", "lib/rec.mjs"] {
        let script = format!("scripts/{script}");
        assert!(told.command.contains(&script), "{script}: {told:?}");
    }
    assert!(!told.command.contains(&"scripts/lib/unused.mjs".to_owned()));
    let _ = fs::remove_dir_all(&root);
}

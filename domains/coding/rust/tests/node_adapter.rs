//! The Node adapter: what every run records, what it reads from the runner's report and the missing runner refusal.

use crate::support::{
    adapters, args, both, full_plan, light_plan, no_pressure, settings, strings, temp,
};
use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapter::{named, Adapters, Inputs};
use fgos_coding::test::adapters::node::{DEP_RECORD_ENV, FAILED_FILES_ENV, JUNIT_ENV};
use fgos_coding::test::depmap::{self, DEP_MAP_PATH};
use fgos_coding::test::plan::{plan, PlanInput, PlanOutcome};
use fgos_coding::test::run::{run, ChildSpec, Hold, RunArgs, RunPorts, Seat};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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
fn records_inputs_a_run_updates_only_passing_entries_and_one_with_runner_args_only_adds() {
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
            // Runner arguments may leave tests out: the second run is green and records less.
            if spec.args.iter().any(|a| a == "--x") {
                return 0;
            }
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
    assert_eq!(
        run(&full_plan(2), &args(false, &["--x"]), &settings(), &ports),
        Ok(0)
    );
    assert!(recorded.borrow()[0].is_some(), "every run records");
    let map = depmap::read(&root.join(DEP_MAP_PATH)).unwrap();
    assert_eq!(
        map.tests["test/t1.test.mjs"],
        ["new", "test/t1.test.mjs"],
        "a narrowed run takes nothing from a list"
    );
    assert_eq!(
        map.tests["test/t2.test.mjs"],
        ["new", "old", "test/t2.test.mjs"]
    );
    assert!(!map.tests.contains_key("test/t0.test.mjs"));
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
        args(false, &[]),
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
        let (status, line, asked) = run_left(
            &root,
            &adapters(&["node"]),
            &plan,
            args(false, &[]),
            &[left],
        );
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
        args(false, &[]),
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
        args(false, &[]),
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
fn records_inputs_every_run_starts_the_map_and_answers_the_lists_of_whole_passing_files() {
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
    settings.rust_artifacts = BTreeMap::from([("fgos".to_owned(), "fgos".to_owned())]);
    let inputs = |unit: &str| named(&node, "node").unwrap().inputs(&root, unit, &settings);
    assert_eq!(inputs(T1), Inputs::Unknown, "nothing ran yet");
    run_left(&root, &node, &plan, args(false, &[]), &[left.clone(), left]);
    let map = depmap::read(&root.join(DEP_MAP_PATH)).unwrap();
    assert_eq!(map.tests.keys().collect::<Vec<_>>(), [T1]);
    // `rust:bin:fgos` reads as its own package where the run's settings name no artifact.
    assert_eq!(
        map.tests[T1],
        ["**/", "./", "lib/", "rust:fgos", T1],
        "the map keeps the forms an older release reads"
    );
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
fn records_inputs_a_guarded_run_replaces_no_list_and_starts_none() {
    let (root, plan) = two_files("records-guard");
    let stored = depmap::build(&[record(T1, &["old"])], None, "T0", &BTreeMap::new());
    depmap::write_atomic(&root.join(DEP_MAP_PATH), &stored).unwrap();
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
    run_left(&root, &node, &plan, args(false, &[]), &[left]);
    let map = depmap::read(&root.join(DEP_MAP_PATH)).unwrap();
    assert_eq!(map.tests.keys().collect::<Vec<_>>(), [T1]);
    assert_eq!(map.tests[T1], ["new", "old", T1]);
    let inputs = named(&node, "node").unwrap().inputs(&root, T1, &settings());
    assert_eq!(inputs, Inputs::Unknown);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn records_inputs_a_file_whose_record_is_not_whole_only_adds_and_answers_no_list() {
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
        let stored = depmap::build(&[record(T1, &["old"])], None, "T0", &BTreeMap::new());
        depmap::write_atomic(&root.join(DEP_MAP_PATH), &stored).unwrap();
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
        run_left(&root, &node, &plan, args(false, &[]), &[left]);
        let inputs = |unit: &str| {
            named(&node, "node")
                .unwrap()
                .inputs(&root, unit, &settings())
        };
        assert_eq!(inputs(T1), Inputs::Unknown, "{label}");
        assert!(matches!(inputs(T2), Inputs::Known(_)), "{label}");
        let map = depmap::read(&root.join(DEP_MAP_PATH)).unwrap();
        assert_eq!(map.tests[T1], ["new", "old", T1], "{label}");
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
    run_left(&root, &node, &plan, args(false, &[]), &[left]);
    assert_eq!(
        named(&node, "node").unwrap().inputs(&root, T1, &settings()),
        Inputs::Known(strings(&["lib/**", T1]))
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn select_inputs_a_whole_checkout_listing_is_reached_by_new_names_and_its_content_by_any_change() {
    let root = temp("root-entries");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    fs::write(root.join(".gitignore"), ".fgos/\n").unwrap();
    fs::write(root.join("source.txt"), "1").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let sha = git(&["rev-parse", "HEAD"]);
    let [names, content, listed, other] = [
        "test/names.test.mjs",
        "test/content.test.mjs",
        "test/listed.test.mjs",
        "test/other.test.mjs",
    ];
    let stored = depmap::build(
        &[
            record(names, &["./"]),
            record(content, &["**/"]),
            record(listed, &["docs/"]),
            record(other, &["elsewhere.txt"]),
        ],
        Some(sha),
        "T0",
        &BTreeMap::new(),
    );
    depmap::write_atomic(&root.join(DEP_MAP_PATH), &stored).unwrap();
    let node = adapters(&["node"]);
    let selected = || {
        plan(&PlanInput {
            root: &root,
            base: "main",
            defer_over: 0.0,
            all_tests: strings(&[names, content, listed, other]),
            weights: &BTreeMap::new(),
            map_path: root.join(DEP_MAP_PATH),
            adapters: &node,
            named_paths: None,
        })
        .selected
    };
    fs::write(root.join("source.txt"), "2").unwrap();
    assert_eq!(selected(), [content], "an edit adds no name");
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/new.md"), "n").unwrap();
    assert_eq!(selected(), [names, content, listed]);
    // A map that names no commit cannot tell an edit from a new name, so both kinds are reached.
    fs::remove_dir_all(root.join("docs")).unwrap();
    let unstamped = depmap::build(
        &[record(names, &["./"]), record(content, &["**/"])],
        None,
        "T0",
        &BTreeMap::new(),
    );
    depmap::write_atomic(&root.join(DEP_MAP_PATH), &unstamped).unwrap();
    assert_eq!(selected(), [names, content, listed, other]);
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
            adapters: &adapters(&["node"]),
        };
        let settings = TestSettings {
            node_run: Some(strings(&["node", "run.mjs"])),
            ..TestSettings::default()
        };
        let plan = light_plan(&[T1]);
        assert_eq!(run(&plan, &args(false, &[]), &settings, &ports), Ok(0));
        let kept = fgos_coding::test::store::kept(&root, Some("node")).unwrap();
        kept.last().unwrap().context.clone()
    };
    write("node_modules/dep/i.js", "export const v = 1\n");
    let first = context();
    assert_eq!(context(), first);
    write("node_modules/dep/i.js", "export const v = 22\n");
    assert_ne!(context(), first);
}

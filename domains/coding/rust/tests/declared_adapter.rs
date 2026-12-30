//! The adapter a project declares, through the pack's binary, over a project of shell scripts alone
//! (`fixtures/declared`): one green, one red and one skipped test.
#![cfg(unix)]

use fgos_coding::test::depmap::{self, DEP_MAP_PATH};
use fgos_host_runtime::verify_contract::REPORT_ENV;
use fgos_process::test_support::Scratch;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const LIST: &str = "[sh, list.sh]";
const RUN: &str = "[sh, run.sh, '{report}', '{parallel}', '{tests}']";

struct Project {
    base: Scratch,
    root: PathBuf,
}

impl Project {
    /// The fixture as a repository on `main`, its adapter `shell` declared with `list`, `run` and the further lines
    /// `more`.
    fn new(list: &str, run: &str, more: &str) -> Project {
        let base = Scratch::new("fgos-coding-declared-");
        let root = base.join("project");
        fs::create_dir_all(root.join(".fgos")).unwrap();
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/declared");
        for file in ["list.sh", "run.sh"] {
            fs::copy(fixture.join(file), root.join(file)).unwrap();
        }
        let config = format!(
            "startContext:\n  languages: []\nverify:\n  tests:\n    adapters:\n      shell:\n        list: {list}\n        run: {run}\n{more}"
        );
        fs::write(root.join(".fgos/config.yaml"), config).unwrap();
        fs::write(root.join(".gitignore"), ".fgos/runtime/\nrunner.log\n").unwrap();
        for file in ["math.txt", "input.txt", "notes.txt"] {
            fs::write(root.join(file), "1\n").unwrap();
        }
        let project = Project { base, root };
        project.git(&["init", "-q", "-b", "main"]);
        project.git(&["add", "-A"]);
        project.git(&["commit", "-q", "-m", "base"]);
        project
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&self.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn coding(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
            .args(args)
            .env_remove("FGOS_CONFINED")
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .env_remove("FGOS_RELEASE_BASE")
            .env_remove("FGOS_TEST_ONLY_NAMES")
            .env("FGOS_FULL_SUITE_QUEUE", "off")
            .env("FGOS_STATE_HOME", self.base.join("state"))
            .env(REPORT_ENV, self.base.join("report"))
            .current_dir(&self.root)
            .output()
            .unwrap()
    }

    /// The check report of the runs so far.
    fn report(&self) -> Value {
        let text = fs::read_to_string(self.base.join("report")).unwrap();
        serde_json::from_str(text.lines().last().unwrap()).unwrap()
    }

    /// What each run of the fixture's runner was given.
    fn ran(&self) -> Vec<String> {
        fs::read_to_string(self.root.join("runner.log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn test(classname: &str, name: &str) -> Value {
    json!({"adapter": "shell", "suite": name, "classname": classname, "name": name})
}

#[test]
fn a_project_of_shell_scripts_gets_a_result_per_test_from_its_declared_adapter() {
    let project = Project::new(LIST, RUN, "        parallel: 3\n");
    let output = project.coding(&["test", "run", "--only", "shell"]);
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    let line = project.report();
    assert_eq!(line["testsRun"], 2, "{line}");
    assert_eq!(
        line["failing"],
        json!([test("input", "rejects_empty_input")])
    );
    assert_eq!(line["skipped"], json!([test("net", "needs_network")]));
    assert_eq!(line["missing"], json!([]));
    assert_eq!(line["missingJudged"], true, "{line}");
    assert_eq!(line["namesAreWholeFailure"], true, "{line}");
    assert_eq!(project.ran(), ["parallel=3 tests="]);
    let unknown = project.coding(&["test", "run", "--only", "nope"]);
    assert_eq!(unknown.status.code(), Some(4), "{}", said(&unknown));
    assert!(said(&unknown).contains("(shell)"), "{}", said(&unknown));
}

#[test]
fn a_change_runs_every_test_without_inputs_and_only_the_reached_ones_with_them() {
    let inputs = "        inputs:\n          adds_numbers: [math.txt]\n          rejects_empty_input: [input.txt]\n          needs_network: ['net/**']\n";
    for (more, ran, why) in [
        (
            "",
            "tests=",
            "shell: every unit (what the change reaches is unknown)",
        ),
        (inputs, "tests=adds_numbers", "1 of 3 tests"),
    ] {
        let project = Project::new(LIST, RUN, more);
        // A selection needs the dependency map; without one every run is the whole suite.
        let map = depmap::build(&[], None, "T0", &BTreeMap::new());
        depmap::write_atomic(&project.root.join(DEP_MAP_PATH), &map).unwrap();
        fs::write(project.root.join("math.txt"), "2\n").unwrap();
        let plan = project.coding(&["test", "plan"]);
        assert!(said(&plan).contains(why), "{why}: {}", said(&plan));
        let output = project.coding(&["test", "run"]);
        assert!(project.ran()[0].ends_with(ran), "{:?}", project.ran());
        let green = if more.is_empty() { 1 } else { 0 };
        assert_eq!(output.status.code(), Some(green), "{}", said(&output));
    }
}

#[test]
fn a_command_without_the_tests_word_runs_everything_and_gets_at_least_one_test_at_once() {
    let project = Project::new(
        LIST,
        "[sh, run.sh, '{report}', '{parallel}']",
        "        inputs: {'*': [math.txt]}\n",
    );
    let output = project.coding(&["test", "run"]);
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    assert_eq!(project.report()["testsRun"], 2);
    let ran = project.ran();
    let parallel: u64 = ran[0]
        .strip_prefix("parallel=")
        .and_then(|rest| rest.split(' ').next())
        .unwrap()
        .parse()
        .unwrap();
    assert!(parallel >= 1, "{ran:?}");
}

#[test]
fn a_list_command_that_fails_prints_nothing_or_names_a_test_twice_is_refused_by_name() {
    for (list, why) in [
        ("[sh, -c, 'echo one; exit 3']", "the list command failed"),
        ("[sh, -c, 'exit 0']", "printed no test"),
        ("[sh, -c, 'echo one; echo one']", "\"one\" twice"),
        ("[./no-such-list]", "could not start"),
    ] {
        let project = Project::new(list, RUN, "");
        let output = project.coding(&["test", "run"]);
        assert_eq!(output.status.code(), Some(2), "{list}: {}", said(&output));
        let said = said(&output);
        assert!(said.contains("tests-not-listed: adapter shell"), "{said}");
        assert!(said.contains(why), "{list}: {said}");
        assert!(project.ran().is_empty());
    }
}

#[test]
fn a_run_whose_report_and_exit_status_cannot_both_be_believed_is_never_green() {
    let green = "<testsuite><testcase name=\"adds_numbers\"/></testsuite>";
    let red = "<testsuite><testcase name=\"adds_numbers\"><failure/></testcase></testsuite>";
    let cut = "<testsuites><testsuite><testcase name=\"adds_numbers\"/>";
    for (report, exit, whole, why) in [
        (None, 0, false, "wrote no report"),
        (Some(cut), 0, false, "cut or is no JUnit"),
        (
            Some("<testsuite name=\"s\"><testcase name=\"a\"/>"),
            0,
            false,
            "cut or is no JUnit",
        ),
        (
            Some("<testsuite><testcase name=\"a\"/></testsuite><testsuite><testcase name=\"b\"/>"),
            0,
            false,
            "cut or is no JUnit",
        ),
        (
            Some("<testsuite><testsuite><testcase name=\"a\"/></testsuite>"),
            0,
            false,
            "cut or is no JUnit",
        ),
        (Some("no tests here"), 0, false, "cut or is no JUnit"),
        (Some(green), 1, false, "names no failing test"),
        (Some(red), 139, false, "ended with status 139"),
        (Some(red), 0, true, ""),
    ] {
        let write = report.map_or(String::new(), |xml| format!("printf %s '{xml}' >\"$1\"; "));
        let run = format!(
            "[sh, -c, {}, sh, '{{report}}']",
            json!(format!("{write}exit {exit}"))
        );
        let project = Project::new(LIST, &run, "");
        let output = project.coding(&["test", "run"]);
        assert_ne!(output.status.code(), Some(0), "{why}: {}", said(&output));
        assert!(said(&output).contains(why), "{why}: {}", said(&output));
        // A run that says no count writes no report line.
        if report == Some(green) || report == Some(red) {
            let line = project.report();
            assert_eq!(line["namesAreWholeFailure"], whole, "{why}: {line}");
        }
    }
}

#[test]
fn a_declared_input_that_could_never_match_is_refused_by_name() {
    for (inputs, why) in [
        ("{adds_numbers: ['math.?xt']}", "\"math.?xt\""),
        ("{adds_numbers: ['[m]ath.txt']}", "\"[m]ath.txt\""),
        ("{'*': ['{math,input}.txt']}", "\"{math,input}.txt\""),
        ("{'*': ['!notes.txt']}", "\"!notes.txt\""),
    ] {
        let project = Project::new(LIST, RUN, &format!("        inputs: {inputs}\n"));
        let output = project.coding(&["test", "run"]);
        assert_eq!(output.status.code(), Some(2), "{inputs}: {}", said(&output));
        assert!(said(&output).contains(why), "{inputs}: {}", said(&output));
        assert!(project.ran().is_empty());
    }
}

/// The config comes from the main checkout and the list from the branch, which may have renamed a test.
#[test]
fn an_inputs_key_that_names_no_listed_test_runs_every_test_and_says_which_key() {
    let more = "        inputs: {'*': [notes.txt], adds_number: [math.txt]}\n";
    let project = Project::new(LIST, RUN, more);
    let map = depmap::build(&[], None, "T0", &BTreeMap::new());
    depmap::write_atomic(&project.root.join(DEP_MAP_PATH), &map).unwrap();
    fs::write(project.root.join("math.txt"), "2\n").unwrap();
    let plan = project.coding(&["test", "plan"]);
    assert!(said(&plan).contains("\"adds_number\""), "{}", said(&plan));
    let output = project.coding(&["test", "run"]);
    assert_eq!(project.ran().len(), 1, "{}", said(&output));
    assert!(project.ran()[0].ends_with("tests="), "{:?}", project.ran());
    assert_eq!(project.report()["testsRun"], 2);
}

#[test]
fn a_tests_word_inside_a_longer_word_is_refused_before_anything_runs() {
    let project = Project::new(LIST, "[sh, run.sh, '{report}', '1', '--only={tests}']", "");
    let output = project.coding(&["test", "run"]);
    assert_eq!(output.status.code(), Some(2), "{}", said(&output));
    assert!(
        said(&output).contains("--only={tests}"),
        "{}",
        said(&output)
    );
    assert!(project.ran().is_empty());
}

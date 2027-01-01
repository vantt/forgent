//! What a run says of each test, the fingerprint of each result and the result store: a red is never read as green,
//! and the store never changes the answer of a run.
#![cfg(unix)]

use crate::declared_adapter::{said, Project};
use crate::support::temp;
use fgos_coding::test::adapter::RunIdentity;
use fgos_coding::test::fingerprint::{self, Stand, WorkTree};
use fgos_coding::test::junit;
use fgos_coding::test::outcome::Status;
use fgos_coding::test::store::{self, Kept, RunRow, UnitRow, UnitStatus, STORE_PATH};
use fgos_host_runtime::verify_contract::REPORT_ENV;
use serde_json::{json, Value};
use std::fs;
use std::io::BufRead;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const LIST: &str = "[sh, list.sh]";
const RUN: &str = "[sh, run.sh, '{report}', '{parallel}', '{tests}']";
/// The fixture's runner, given its one passing test whatever is asked.
const GREEN_RUN: &str = "[sh, run.sh, '{report}', '{parallel}', adds_numbers]";
const INPUTS: &str = "        inputs:\n          adds_numbers: [math.txt]\n          rejects_empty_input: [input.txt]\n          needs_network: ['net/**']\n";

/// A runner that writes `xml` as its report and ends with `exit`.
fn writes(xml: &str, exit: i32) -> String {
    format!(
        "[sh, -c, {}, sh, '{{report}}']",
        json!(format!("printf %s '{xml}' >\"$1\"; exit {exit}"))
    )
}

fn suite(cases: &str) -> String {
    format!("<testsuite name=\"s\">{cases}</testsuite>")
}

#[test]
fn outcomes_a_report_that_cannot_be_believed_is_never_green() {
    let one = "[echo, adds_numbers]";
    let passed = "<testcase name=\"adds_numbers\"/>";
    let green = suite(passed);
    let red = suite("<testcase name=\"adds_numbers\"><failure/></testcase>");
    let both = suite("<testcase name=\"adds_numbers\"><failure/><skipped/></testcase>");
    let hook = suite(&format!("{passed}<error message=\"after all\"/>"));
    let twice = suite(&format!("{passed}{passed}"));
    let cut = "<testsuites><testsuite><testcase name=\"adds_numbers\"/>";
    let cut_case = "<testsuite name=\"s\"><testcase name=\"adds_numbers\">";
    let two_suites =
        "<testsuite><testcase name=\"a\"/></testsuite><testsuite><testcase name=\"b\"/>";
    let nested = "<testsuite><testsuite><testcase name=\"a\"/></testsuite>";
    for (list, report, exit, why) in [
        (one, None, 0, "wrote no report"),
        (one, Some(cut), 0, "cut or is no JUnit"),
        (one, Some(cut_case), 0, "cut or is no JUnit"),
        (one, Some(two_suites), 0, "cut or is no JUnit"),
        (one, Some(nested), 0, "cut or is no JUnit"),
        (one, Some("no tests here"), 0, "cut or is no JUnit"),
        (one, Some(&green), 1, "names no failing test"),
        (one, Some(&red), 139, "ended with status 139"),
        (one, Some(&red), 0, ""),
        (one, Some(&both), 0, ""),
        (one, Some(&hook), 0, "a failure outside every test case"),
        (one, Some(&twice), 0, "two results name one test"),
        (
            "[printf, 'adds_numbers\\ngone\\n']",
            Some(&green),
            0,
            "1 listed test(s) have no result",
        ),
    ] {
        let run = match report {
            Some(xml) => writes(xml, exit),
            None => "[sh, -c, 'exit 0', sh, '{report}']".to_owned(),
        };
        let project = Project::new(list, &run, "");
        let output = project.coding(&["test", "run"]);
        let said = said(&output);
        assert_ne!(output.status.code(), Some(0), "{why}: {said}");
        assert!(said.contains(why), "{why}: {said}");
    }
}

#[test]
fn outcomes_say_whether_the_failing_names_are_the_whole_failure() {
    let red = suite("<testcase name=\"adds_numbers\"><failure/></testcase>");
    for (report, exit, whole) in [
        (red.clone(), 0, true),
        (red, 139, false),
        (suite("<testcase name=\"adds_numbers\"/>"), 1, false),
    ] {
        let project = Project::new("[echo, adds_numbers]", &writes(&report, exit), "");
        let output = project.coding(&["test", "run"]);
        assert_ne!(output.status.code(), Some(0), "{}", said(&output));
        assert_eq!(project.report()["namesAreWholeFailure"], whole, "{report}");
    }
}

#[test]
fn outcomes_a_listed_test_without_a_result_keeps_the_failing_names_from_being_the_whole_failure() {
    let red = suite("<testcase name=\"adds_numbers\"><failure/></testcase>");
    let project = Project::new("[printf, 'adds_numbers\\ngone\\n']", &writes(&red, 1), "");
    let output = project.coding(&["test", "run"]);
    assert_ne!(output.status.code(), Some(0), "{}", said(&output));
    let report = project.report();
    assert_eq!(report["failing"][0]["name"], "adds_numbers", "{report}");
    assert_eq!(report["namesAreWholeFailure"], false, "{report}");
}

#[test]
fn outcomes_of_a_report_keep_the_suite_file_time_and_marks_of_each_case() {
    let read = junit::read(
        "<testsuites><testsuite name=\"s\">\
         <testcase name=\"a\" classname=\"c\" file=\"t/a.x\" time=\"0.25\"/>\
         <testcase name=\"b\"><flakyFailure message=\"first try\"/></testcase>\
         <testcase name=\"c\"><skipped/><failure/></testcase>\
         <testcase name=\"d\"><skipped/></testcase></testsuite></testsuites>",
    )
    .unwrap();
    assert!(!read.stray);
    // Totals that count a failure no case shows, and a case marked failed by its status alone.
    for red in [
        "<testsuites failures=\"1\"><testsuite><testcase name=\"a\"/></testsuite></testsuites>",
        "<testsuite errors=\"2\"><testcase name=\"a\"/></testsuite>",
    ] {
        assert!(junit::read(red).unwrap().stray, "{red}");
    }
    let marked = junit::read("<testsuite><testcase name=\"a\" status=\"failed\"/></testsuite>");
    assert_eq!(marked.unwrap().cases[0].status(), Status::Failed);
    let cases: Vec<_> = read
        .cases
        .iter()
        .map(|c| (c.suite.as_str(), c.file.as_str(), c.millis, c.status()))
        .collect();
    assert_eq!(
        cases,
        [
            ("c", "t/a.x", Some(250), Status::Passed),
            ("s", "", None, Status::Flaky),
            ("s", "", None, Status::Failed),
            ("s", "", None, Status::Skipped),
        ]
    );
    for cut in [
        "<testsuites><testsuite><testcase name=\"a\"/></testsuite>",
        "<testsuite><testcase name=\"a\"/></testsuite><!-- cut",
        "<testsuite><testcase name=\"a\"><system-out><![CDATA[</testsuite>",
        "<testsuite><testcase name=\"a\"/></testsuite",
        "<testsuite><testcase name=\"a\"/></testsuite> and more",
    ] {
        assert!(junit::read(cut).is_none(), "{cut}");
    }
}

/// What a run answers: its exit and its report line.
fn answer(project: &Project) -> (Option<i32>, Value) {
    let output = project.coding(&["test", "run"]);
    (output.status.code(), project.report())
}

/// The answer of a project that never had a store.
fn answer_with_an_empty_store() -> (Option<i32>, Value) {
    answer(&Project::new(LIST, RUN, INPUTS))
}

fn kept(root: &Path) -> Vec<Kept> {
    store::kept(root, None).unwrap()
}

fn of<'a>(kept: &'a [Kept], unit: &str) -> Vec<&'a Kept> {
    kept.iter().filter(|k| k.unit == unit).collect()
}

fn was_red(root: &Path, kept: &Kept) -> bool {
    store::was_red(root, kept.fingerprint.as_deref().unwrap()).unwrap()
}

#[test]
fn result_store_a_run_keeps_each_unit_with_its_list_fingerprint_commit_and_clean_tree() {
    let project = Project::new(LIST, RUN, INPUTS);
    let root = &project.root;
    answer(&project);
    answer(&project);
    let all = kept(root);
    let green = of(&all, "adds_numbers");
    assert_eq!(green.len(), 2, "rows are only added: {all:?}");
    assert_eq!(green[0].status, Some(UnitStatus::Passed));
    assert!(green[0].complete && green[0].clean && green[0].commit.is_some());
    assert!(green[0].list.contains(&"math.txt".to_owned()));
    assert_eq!(green[0].fingerprint, green[1].fingerprint);
    assert!(!was_red(root, green[0]));
    // A red or skipped unit keeps its list, which is not complete.
    for (unit, status) in [
        ("rejects_empty_input", UnitStatus::Failed),
        ("needs_network", UnitStatus::Skipped),
    ] {
        let kept = of(&all, unit);
        assert_eq!(kept[0].status, Some(status), "{unit}");
        assert!(!kept[0].complete, "{unit}");
    }
    assert!(was_red(root, of(&all, "rejects_empty_input")[0]));

    fs::write(root.join("math.txt"), "2\n").unwrap();
    answer(&project);
    let all = kept(root);
    let changed = of(&all, "adds_numbers")[2];
    assert!(!changed.clean);
    assert_ne!(changed.inputs_digest, green[0].inputs_digest);
    assert_ne!(changed.fingerprint, green[0].fingerprint);
}

#[test]
fn result_store_a_narrowed_run_and_inputs_changed_under_the_run_leave_no_complete_list() {
    let project = Project::new(LIST, RUN, INPUTS);
    let mut narrowed = project.command(&["test", "run"]);
    narrowed.envs([("FGOS_TEST_ONLY_NAMES", r#"["adds_numbers"]"#)]);
    let narrowed = narrowed.output().unwrap();
    assert!(narrowed.status.success(), "{}", said(&narrowed));
    let all = kept(&project.root);
    assert!(
        !all.is_empty() && all.iter().all(|k| !k.complete),
        "{all:?}"
    );

    let moves =
        "[sh, -c, 'echo 2 >math.txt; sh run.sh \"$@\"', sh, '{report}', '{parallel}', adds_numbers]";
    let project = Project::new("[echo, adds_numbers]", moves, INPUTS);
    let (status, _) = answer(&project);
    assert_eq!(status, Some(0));
    let all = kept(&project.root);
    assert_eq!(of(&all, "adds_numbers")[0].status, Some(UnitStatus::Passed));
    assert!(!of(&all, "adds_numbers")[0].complete, "{all:?}");
}

#[test]
fn result_store_a_red_or_flaky_result_marks_its_inputs_red_for_every_later_green() {
    for mark in ["failure", "flakyFailure"] {
        // Red (or passed only on a retry) the first time, green from then on, over the same inputs.
        let once = format!(
            "[sh, -c, {}, sh, '{{report}}']",
            json!(format!(
                "if [ -e .fgos/runtime/seen ]; then m=; e=0; else m='<{mark}/>'; e={}; \
                 mkdir -p .fgos/runtime; : >.fgos/runtime/seen; fi; \
                 printf '<testsuite><testcase name=\"adds_numbers\">%s</testcase></testsuite>' \"$m\" >\"$1\"; \
                 exit $e",
                i32::from(mark == "failure")
            ))
        );
        let project = Project::new("[echo, adds_numbers]", &once, INPUTS);
        answer(&project);
        let (status, _) = answer(&project);
        assert_eq!(status, Some(0), "{mark}");
        let all = kept(&project.root);
        let [first, then] = of(&all, "adds_numbers")[..] else {
            panic!("{all:?}")
        };
        assert!(!first.complete, "{mark}");
        assert_eq!(then.status, Some(UnitStatus::Passed), "{mark}");
        assert!(was_red(&project.root, then), "{mark}: {all:?}");
    }
}

#[test]
fn result_store_rows_older_than_the_kept_days_are_removed() {
    let root = temp("result-days");
    let run = |unit: &str, at: u64| {
        let row = UnitRow {
            adapter: "shell".to_owned(),
            unit: unit.to_owned(),
            status: Some(UnitStatus::Passed),
            list: Some(vec![format!("{unit}.txt")]),
            ..UnitRow::default()
        };
        let run = RunRow {
            units: vec![row],
            ..RunRow::default()
        };
        store::record(&root, &run, 2, at).unwrap();
    };
    let day = 24 * 60 * 60;
    run("old", day);
    run("young", 3 * day);
    assert_eq!(kept(&root).len(), 2);
    run("new", 4 * day);
    let units: Vec<String> = kept(&root).into_iter().map(|k| k.unit).collect();
    assert_eq!(units, ["young", "new"]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn result_store_a_result_depends_on_content_names_in_listed_directories_and_absent_paths() {
    let project = Project::new(LIST, RUN, "");
    let root = &project.root;
    fs::create_dir_all(root.join("data")).unwrap();
    fs::write(root.join("data/one.txt"), "1").unwrap();
    project.git(&["add", "-A"]);
    project.git(&["commit", "-q", "-m", "data"]);
    let digest = |entry: &str| {
        let stand = Stand::read(root).unwrap();
        let tree = WorkTree::read(root, &stand, &[]).unwrap();
        tree.digest(&[entry.to_owned()]).unwrap()
    };
    let entries = ["math.txt", "data", "data/", "later.txt", "*.txt", "./"];
    let before = entries.map(digest);
    assert_eq!(before, entries.map(digest));
    let changed = || -> Vec<&str> {
        entries
            .into_iter()
            .zip(&before)
            .filter(|(entry, was)| digest(entry) != **was)
            .map(|(entry, _)| entry)
            .collect()
    };
    // New content of a file below: the directory's names stay, everything below it does not.
    fs::write(root.join("data/one.txt"), "2").unwrap();
    assert_eq!(changed(), ["data/"]);
    // A new name, and a probed path that now exists.
    fs::write(root.join("data/two.txt"), "1").unwrap();
    fs::write(root.join("later.txt"), "1").unwrap();
    assert_eq!(changed(), ["data", "data/", "later.txt", "*.txt", "./"]);
}

const WRITER: &str = "FGOS_CODING_TEST_STORE_WRITER";

/// Also the writer it kills: with [`WRITER`] naming a checkout, it writes large runs there until it dies.
#[test]
fn result_store_a_writer_killed_in_the_middle_changes_no_answer() {
    if let Ok(root) = std::env::var(WRITER) {
        let units = (0..2000)
            .map(|i| UnitRow {
                adapter: "shell".to_owned(),
                unit: format!("u{i}"),
                status: Some(UnitStatus::Passed),
                list: Some(vec![format!("{i}.txt")]),
                ..UnitRow::default()
            })
            .collect();
        let run = RunRow {
            units,
            ..RunRow::default()
        };
        loop {
            let at = std::time::SystemTime::UNIX_EPOCH
                .elapsed()
                .unwrap()
                .as_secs();
            store::record(Path::new(&root), &run, 14, at).unwrap();
            println!("written");
        }
    }
    let project = Project::new(LIST, RUN, INPUTS);
    let expected = answer_with_an_empty_store();
    for wait in [5, 40, 150] {
        let mut writer = Command::new(std::env::current_exe().unwrap());
        writer
            .args([
                "--exact",
                "results::result_store_a_writer_killed_in_the_middle_changes_no_answer",
                "--nocapture",
            ])
            .envs([(WRITER, &project.root)])
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut writer = writer.spawn().unwrap();
        // It is writing once it has said one run is in.
        let mut lines = std::io::BufReader::new(writer.stdout.take().unwrap()).lines();
        assert!(
            lines.any(|line| line.unwrap().contains("written")),
            "the writer never wrote"
        );
        std::thread::sleep(Duration::from_millis(wait));
        writer.kill().unwrap();
        writer.wait().unwrap();
        // Each of the writer's runs is all there or not at all.
        let written = || {
            kept(&project.root)
                .iter()
                .filter(|k| k.unit.starts_with('u'))
                .count()
        };
        let before = written();
        assert!(before > 0 && before % 2000 == 0, "{before}");
        let output = project.coding(&["test", "run"]);
        assert!(!said(&output).contains("not kept"), "{}", said(&output));
        assert_eq!((output.status.code(), project.report()), expected);
        assert_eq!(written(), before, "a run drops no run of the writer");
    }
}

#[test]
fn result_store_twenty_runs_writing_at_once_all_keep_their_results_and_answer_alike() {
    let project = Project::new(LIST, RUN, INPUTS);
    let expected = answer_with_an_empty_store();
    let children: Vec<_> = (0..20)
        .map(|i| {
            let report = project.base.join(format!("report-{i}"));
            let mut command = project.command(&["test", "run"]);
            command
                .envs([(REPORT_ENV, &report)])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            (command.spawn().unwrap(), report)
        })
        .collect();
    for (child, report) in children {
        let output = child.wait_with_output().unwrap();
        assert!(!said(&output).contains("not kept"), "{}", said(&output));
        let line = serde_json::from_str::<Value>(&fs::read_to_string(report).unwrap()).unwrap();
        assert_eq!((output.status.code(), line), expected);
    }
    assert_eq!(of(&kept(&project.root), "adds_numbers").len(), 20);
}

#[test]
fn result_store_a_damaged_file_changes_no_answer_and_is_replaced() {
    let project = Project::new(LIST, RUN, INPUTS);
    let expected = answer_with_an_empty_store();
    let path = project.root.join(STORE_PATH);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        "this is no database, and longer than a header".repeat(100),
    )
    .unwrap();
    let output = project.coding(&["test", "run"]);
    let said = said(&output);
    assert_eq!((output.status.code(), project.report()), expected, "{said}");
    assert_eq!(said.matches("result store").count(), 1, "{said}");
    assert!(path.with_extension("db.damaged").exists(), "{said}");
    assert_eq!(of(&kept(&project.root), "adds_numbers").len(), 1);
}

#[test]
fn result_store_that_cannot_be_written_is_one_line_and_changes_no_answer() {
    let project = Project::new(LIST, RUN, INPUTS);
    let expected = answer_with_an_empty_store();
    fs::create_dir_all(project.root.join(STORE_PATH)).unwrap();
    let output = project.coding(&["test", "run"]);
    let said = said(&output);
    assert_eq!((output.status.code(), project.report()), expected, "{said}");
    let lines = said
        .lines()
        .filter(|line| line.contains(STORE_PATH))
        .count();
    assert_eq!(lines, 1, "{said}");
}

#[test]
fn two_branches_each_keep_their_list_and_the_later_one_replaces_nothing() {
    let project = Project::new("[echo, adds_numbers]", GREEN_RUN, INPUTS);
    let root = &project.root;
    let green = || {
        let output = project.coding(&["test", "run"]);
        assert!(output.status.success(), "{}", said(&output));
    };
    project.git(&["checkout", "-q", "-b", "a"]);
    green();
    let first = kept(root);
    let a = of(&first, "adds_numbers")[0].clone();
    assert!(a.complete);
    // Branch B reads one file more.
    project.git(&["checkout", "-q", "-b", "b", "main"]);
    let config = root.join(".fgos/config.yaml");
    let text = fs::read_to_string(&config).unwrap();
    fs::write(&config, text.replace("[math.txt]", "[math.txt, notes.txt]")).unwrap();
    project.git(&["commit", "-qam", "b"]);
    green();
    let all = kept(root);
    let [still, b] = of(&all, "adds_numbers")[..] else {
        panic!("{all:?}")
    };
    assert_eq!(*still, a);
    assert!(b.complete);
    assert_ne!(b.list, a.list);
    assert_ne!(b.commit, a.commit);
}

#[test]
fn result_store_a_run_that_leaves_the_checkout_changed_is_not_clean() {
    let writes_a_file =
        "[sh, -c, ': >made.txt; sh run.sh \"$@\"', sh, '{report}', '{parallel}', adds_numbers]";
    let project = Project::new("[echo, adds_numbers]", writes_a_file, INPUTS);
    answer(&project);
    let all = kept(&project.root);
    assert!(!of(&all, "adds_numbers")[0].clean, "{all:?}");
}

#[test]
fn result_store_a_checkout_file_named_by_its_full_path_is_part_of_the_context() {
    let project = Project::new(LIST, RUN, "");
    let root = fs::canonicalize(&project.root).unwrap();
    let context = || {
        let stand = Stand::read(&root).unwrap();
        let tree = WorkTree::read(&root, &stand, &[]).unwrap();
        let identity = RunIdentity {
            command: vec!["sh".to_owned(), root.join("run.sh").display().to_string()],
            ..RunIdentity::default()
        };
        fingerprint::context(&tree, &identity).unwrap()
    };
    let before = context();
    fs::write(root.join("run.sh"), "exit 0\n").unwrap();
    assert_ne!(context(), before);
}

#[test]
fn result_store_a_declared_program_outside_the_checkout_is_part_of_the_fingerprint() {
    use std::os::unix::fs::PermissionsExt;
    let run = "[mytool, run.sh, '{report}', '{parallel}', adds_numbers]";
    let project = Project::new("[echo, adds_numbers]", run, INPUTS);
    let tool = project.base.join("mytool");
    fs::write(&tool, "#!/bin/sh\nexec sh \"$@\"\n").unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        project.base.display(),
        std::env::var("PATH").unwrap()
    );
    let green = || {
        let mut command = project.command(&["test", "run"]);
        command.envs([("PATH", &path)]);
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", said(&output));
    };
    green();
    // Another version of the tool.
    fs::write(&tool, "#!/bin/sh\n# 2\nexec sh \"$@\"\n").unwrap();
    green();
    let all = kept(&project.root);
    let [first, second] = of(&all, "adds_numbers")[..] else {
        panic!("{all:?}")
    };
    assert_eq!(first.inputs_digest, second.inputs_digest);
    assert_ne!(first.fingerprint, second.fingerprint);
}

#[test]
fn result_store_content_has_one_state_committed_or_not() {
    let project = Project::new(LIST, RUN, "");
    let root = &project.root;
    let digest = || {
        let stand = Stand::read(root).unwrap();
        let tree = WorkTree::read(root, &stand, &[]).unwrap();
        tree.digest(&["new.txt".to_owned()]).unwrap()
    };
    fs::write(root.join("new.txt"), "same\n").unwrap();
    let untracked = digest();
    project.git(&["add", "-A"]);
    project.git(&["commit", "-q", "-m", "new"]);
    assert_eq!(digest(), untracked);
}

#[test]
fn result_store_an_ignored_input_written_during_the_run_leaves_no_complete_list() {
    let inputs = "        inputs:\n          adds_numbers: [runner.log]\n";
    // The fixture's runner appends to `runner.log`, which git ignores.
    let project = Project::new("[echo, adds_numbers]", GREEN_RUN, inputs);
    answer(&project);
    let all = kept(&project.root);
    assert!(!of(&all, "adds_numbers")[0].complete, "{all:?}");
    // Written before the run and only read by it: the list holds.
    let reads = "[sh, -c, 'printf \"<testsuite><testcase name=\\\"adds_numbers\\\"/></testsuite>\" >\"$1\"', sh, '{report}']";
    let project = Project::new("[echo, adds_numbers]", reads, inputs);
    fs::write(project.root.join("runner.log"), "seen\n").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    answer(&project);
    let all = kept(&project.root);
    assert!(of(&all, "adds_numbers")[0].complete, "{all:?}");
}

#[test]
fn result_store_a_damaged_file_found_by_a_read_is_set_aside() {
    let root = temp("damaged-read");
    let path = root.join(STORE_PATH);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "no database".repeat(200)).unwrap();
    assert_eq!(store::untraced(&root), Ok(Default::default()));
    assert!(path.with_extension("db.damaged").exists() && !path.exists());
    let _ = fs::remove_dir_all(&root);
}

/// A runner of one passing test `adds_numbers`, after the shell words `first`.
fn green_after(first: &str) -> String {
    format!(
        "[sh, -c, {}, sh, '{{report}}', '{{parallel}}', adds_numbers]",
        json!(format!("{first}sh run.sh \"$@\""))
    )
}

#[test]
fn result_store_a_red_that_names_no_test_spoils_the_green_it_could_be_of() {
    // Green, then the same inputs die with no report; and the other way round.
    for dies_when in ["-e", "! -e"] {
        let run = green_after(&format!(
            "mkdir -p .fgos/runtime; if [ {dies_when} .fgos/runtime/seen ]; then \
             : >.fgos/runtime/seen; exit 1; fi; : >.fgos/runtime/seen; "
        ));
        let project = Project::new("[echo, adds_numbers]", &run, INPUTS);
        // A run with no report writes no check report either.
        project.coding(&["test", "run"]);
        project.coding(&["test", "run"]);
        let all = kept(&project.root);
        let green: Vec<_> = of(&all, "adds_numbers")
            .into_iter()
            .filter(|k| k.status == Some(UnitStatus::Passed))
            .collect();
        assert_eq!(green.len(), 1, "{all:?}");
        assert!(was_red(&project.root, green[0]), "{dies_when}: {all:?}");
    }
}

/// The one kept row of `adds_numbers` after a green run over `entry`, `run_first` done in it, `setup` before it.
fn kept_over(run_first: &str, entry: &str, setup: impl Fn(&Project)) -> Kept {
    let inputs = format!("        inputs:\n          adds_numbers: [{entry}]\n");
    let project = Project::new("[echo, adds_numbers]", &green_after(run_first), &inputs);
    setup(&project);
    std::thread::sleep(Duration::from_millis(50));
    let (status, _) = answer(&project);
    assert_eq!(status, Some(0), "{entry}");
    let all = kept(&project.root);
    of(&all, "adds_numbers")[0].clone()
}

fn commit_data(project: &Project, at: &str) {
    let file = project.root.join(at);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, "good\n").unwrap();
    project.git(&["add", "-A"]);
    project.git(&["commit", "-q", "-m", "data"]);
}

#[test]
fn result_store_an_input_changed_during_the_run_by_any_road_leaves_no_complete_list() {
    // Through a link to a directory.
    let linked = kept_over("echo bad >real/x; ", "link/x", |project| {
        commit_data(project, "real/x");
        std::os::unix::fs::symlink("real", project.root.join("link")).unwrap();
        project.git(&["add", "-A"]);
        project.git(&["commit", "-q", "-m", "link"]);
    });
    assert!(!linked.complete, "{linked:?}");
    // Inside a repository of its own, which git shows as one path.
    let nested = kept_over("echo bad >sub/x; ", "sub/x", |project| {
        fs::create_dir_all(project.root.join("sub")).unwrap();
        fs::write(project.root.join("sub/x"), "good\n").unwrap();
        let init = Command::new("git")
            .args(["init", "-q"])
            .current_dir(project.root.join("sub"))
            .status()
            .unwrap();
        assert!(init.success());
    });
    assert!(!nested.complete, "{nested:?}");
    // The runner's own script, which no list names, changed under the run.
    let project = Project::new(
        "[echo, adds_numbers]",
        "[sh, run.sh, '{report}', '{parallel}', adds_numbers]",
        "        inputs:\n          adds_numbers: [math.txt]\n",
    );
    let script = fs::read_to_string(project.root.join("run.sh")).unwrap();
    let script = format!("echo : >>run.sh\n{script}");
    fs::write(project.root.join("run.sh"), script).unwrap();
    project.git(&["commit", "-qam", "own"]);
    let (status, _) = answer(&project);
    assert_eq!(status, Some(0));
    let all = kept(&project.root);
    let own = of(&all, "adds_numbers")[0];
    assert!(!own.complete && own.fingerprint.is_none(), "{own:?}");
}

#[test]
fn result_store_the_mode_of_a_file_and_an_edit_git_is_told_to_ignore_change_its_state() {
    use std::os::unix::fs::PermissionsExt;
    let project = Project::new(LIST, RUN, "");
    let root = &project.root;
    let digest = || {
        let stand = Stand::read(root).unwrap();
        let tree = WorkTree::read(root, &stand, &[]).unwrap();
        tree.digest(&["math.txt".to_owned()]).unwrap()
    };
    let plain = digest();
    fs::set_permissions(root.join("math.txt"), fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(digest(), plain, "the executable bit");
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        let project = Project::new("[echo, adds_numbers]", GREEN_RUN, INPUTS);
        answer(&project);
        project.git(&["update-index", flag, "math.txt"]);
        fs::write(project.root.join("math.txt"), "2222\n").unwrap();
        answer(&project);
        let all = kept(&project.root);
        let [first, then] = of(&all, "adds_numbers")[..] else {
            panic!("{all:?}")
        };
        assert_ne!(first.fingerprint, then.fingerprint, "{flag}");
    }
}

#[test]
fn outcomes_a_narrowed_run_whose_named_test_never_ran_is_red() {
    let project = Project::new(LIST, RUN, "");
    let mut command = project.command(&["test", "run"]);
    command.envs([("FGOS_TEST_ONLY_NAMES", r#"["adds_numbers","gone_by_now"]"#)]);
    let output = command.output().unwrap();
    assert_ne!(output.status.code(), Some(0), "{}", said(&output));
    assert!(said(&output).contains("gone_by_now"), "{}", said(&output));
}

#[test]
fn result_store_a_lock_that_is_never_given_up_is_waited_for_once_a_run() {
    let project = Project::new(LIST, RUN, INPUTS);
    let expected = answer_with_an_empty_store();
    answer(&project);
    let holder = rusqlite::Connection::open(project.root.join(STORE_PATH)).unwrap();
    holder
        .execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE; DELETE FROM reds;")
        .unwrap();
    let from = std::time::Instant::now();
    let (status, _) = answer(&project);
    assert_eq!(status, expected.0);
    assert!(
        from.elapsed() < Duration::from_secs(50),
        "{:?}",
        from.elapsed()
    );
}

#[test]
fn result_store_an_ignored_input_removed_replaced_or_repointed_during_the_run_leaves_no_complete_list(
) {
    let ignoring = |project: &Project, names: &str| {
        fs::write(
            project.root.join(".gitignore"),
            format!(".fgos/runtime/\nrunner.log\n{names}"),
        )
        .unwrap();
        project.git(&["commit", "-qam", "ignore"]);
    };
    let write = |project: &Project, at: &str| {
        let file = project.root.join(at);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "good\n").unwrap();
    };
    let removed = kept_over("rm local.txt; ", "local.txt", |project| {
        ignoring(project, "local.txt\n");
        write(project, "local.txt");
    });
    assert!(!removed.complete, "removed: {removed:?}");
    let replaced = kept_over("mv data old; mv new data; ", "data/x", |project| {
        ignoring(project, "data\nnew\nold\n");
        write(project, "data/x");
        write(project, "new/x");
    });
    assert!(!replaced.complete, "replaced: {replaced:?}");
    let repointed = kept_over("ln -sfn b cfg; ", "cfg", |project| {
        ignoring(project, "a\nb\ncfg\n");
        write(project, "a");
        write(project, "b");
        std::os::unix::fs::symlink("a", project.root.join("cfg")).unwrap();
    });
    assert!(!repointed.complete, "repointed: {repointed:?}");
}

#[test]
fn outcomes_a_named_test_is_not_answered_by_one_its_name_only_begins_with() {
    let project = Project::new(LIST, RUN, "");
    let mut command = project.command(&["test", "run"]);
    command.envs([(
        "FGOS_TEST_ONLY_NAMES",
        r#"["adds_numbers","adds_numbers - of two kinds"]"#,
    )]);
    let output = command.output().unwrap();
    assert_ne!(output.status.code(), Some(0), "{}", said(&output));
}

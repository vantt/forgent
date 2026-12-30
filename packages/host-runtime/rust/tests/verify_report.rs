//! The check report of the verify contract: counts and test names, one JSON line per runner.

use fgos_host_runtime::verify_contract::{
    append_check_report, append_tests_run, read_check_report, read_report, CheckRead, CheckReport,
    Report, TestIdentity, TestNames,
};
use std::path::PathBuf;

#[path = "fixtures/release_report_reader.rs"]
mod release_report_reader;

fn report_path(name: &str) -> PathBuf {
    let path = fgos_process::test_support::temp_dir()
        .join(format!("fgos-verify-report-{}-{name}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

fn test_named(name: &str) -> TestIdentity {
    TestIdentity {
        adapter: "a".into(),
        suite: "s".into(),
        classname: "c".into(),
        name: name.into(),
    }
}

fn line_with_every_list(tests_run: u64) -> CheckReport {
    CheckReport {
        tests_run,
        names: TestNames {
            failing: vec![test_named("red")],
            flaky: vec![test_named("unsteady")],
            deferred: vec![test_named("later")],
            skipped: vec![test_named("ignored")],
            missing: vec![test_named("gone")],
        },
        names_are_whole_failure: true,
        missing_judged: true,
    }
}

fn reported(path: &std::path::Path) -> CheckReport {
    match read_check_report(path) {
        CheckRead::Reported(report) => report,
        other => panic!("not read: {other:?}"),
    }
}

#[test]
fn a_report_line_keeps_its_count_and_every_list_of_names() {
    let path = report_path("round-trip");
    assert_eq!(read_check_report(&path), CheckRead::Unreported);
    let written = line_with_every_list(3);
    append_check_report(&path, &written).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.starts_with("{\"testsRun\":3,"), "{text}");
    assert_eq!(reported(&path), written);
}

#[test]
fn a_line_that_holds_only_the_count_names_nothing_and_claims_no_whole_failure() {
    let path = report_path("count-only");
    append_tests_run(&path, 4).unwrap();
    assert_eq!(
        reported(&path),
        CheckReport {
            tests_run: 4,
            ..CheckReport::default()
        }
    );
}

#[test]
fn several_runners_add_up_and_the_names_are_whole_only_when_every_line_says_so() {
    let path = report_path("several");
    append_check_report(&path, &line_with_every_list(2)).unwrap();
    let mut second = line_with_every_list(5);
    second.names.failing.push(test_named("other red"));
    append_check_report(&path, &second).unwrap();
    let sum = reported(&path);
    assert_eq!(sum.tests_run, 7);
    assert_eq!(
        sum.names.failing,
        [test_named("red"), test_named("other red")]
    );
    assert_eq!(sum.names.missing, [test_named("gone")]);
    assert!(sum.names_are_whole_failure);
    assert!(sum.missing_judged);
    let mut unjudged = line_with_every_list(0);
    unjudged.missing_judged = false;
    append_check_report(&path, &unjudged).unwrap();
    let sum = reported(&path);
    assert!(sum.names_are_whole_failure && !sum.missing_judged);
    append_tests_run(&path, 1).unwrap();
    let sum = reported(&path);
    assert_eq!(sum.tests_run, 8);
    assert!(!sum.names_are_whole_failure);
    assert!(!sum.missing_judged);
}

#[test]
fn a_test_named_twice_in_one_list_or_an_unreadable_line_is_never_read_as_a_count() {
    let mut twice = line_with_every_list(2);
    twice.names.skipped.push(test_named("ignored"));
    let twice = serde_json::to_string(&twice).unwrap();
    for bad in [
        twice.as_str(),
        "not json",
        "{\"failing\":[]}",
        "{\"testsRun\":2,\"failing\":[{\"name\":\"only\"}]}",
        "{\"testsRun\":2,\"failing\":\"red\"}",
        "{\"testsRun\":2,\"namesAreWholeFailure\":\"yes\"}",
        "{\"testsRun\":2,\"missingJudged\":\"yes\"}",
    ] {
        let path = report_path("bad");
        std::fs::write(&path, format!("{{\"testsRun\":9}}\n{bad}\n")).unwrap();
        assert!(
            matches!(read_check_report(&path), CheckRead::Invalid(_)),
            "{bad}"
        );
        assert!(matches!(read_report(&path), Report::Invalid(_)), "{bad}");
    }
}

#[test]
fn the_installed_release_reads_the_count_of_a_line_that_carries_names() {
    let path = report_path("installed-release");
    append_check_report(&path, &line_with_every_list(3)).unwrap();
    append_tests_run(&path, 2).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"missingJudged\":true"), "{text}");
    assert_eq!(
        release_report_reader::read_report(&path),
        release_report_reader::Report::Ran(5)
    );
    assert_eq!(read_report(&path), Report::Ran(5));
}

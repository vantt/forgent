//! The controller's sweep: which attempt directories are open, that adopt judges them in process, that
//! nothing a sweep does throws, and which settled unit runs retention may release.

use fgos_run_supervisor::controller::adopt_scan::{adopt_scan, list_open_attempt_dirs};
use fgos_run_supervisor::controller::sweep::{
    ids_cited_by_texts, prunable_unit_runs, sweep_attempts, unit_run_prunable, AttemptReading,
    UnitRunReading,
};
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("rs-controller-sweep-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn tree(dir: &Path) {
    for (rel, closed) in [
        ("a/producer/1/runs/02", false),
        ("a/producer/1/runs/01", false),
        ("a/producer/1/runs/00", true),
        ("b/runs/01", false),
        ("c/nothing", false),
    ] {
        std::fs::create_dir_all(dir.join(rel)).unwrap();
        if closed {
            std::fs::write(dir.join(rel).join("closed.json"), "{}").unwrap();
        }
    }
    std::fs::write(dir.join("b/runs/file.txt"), "x").unwrap();
}

#[test]
fn open_attempt_dirs_match_the_recorded_listing() {
    let v: Value = serde_json::from_slice(
        &std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contracts/controller/sweep.v1.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let root = scratch("list");
    let dir = root.join("assignments");
    tree(&dir);
    let got: Vec<String> = list_open_attempt_dirs(&dir)
        .iter()
        .map(|p| {
            p.strip_prefix(&dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    let want: Vec<String> = v["open"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().into())
        .collect();
    assert_eq!(got, want);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn adopt_scan_judges_each_open_dir_in_process_and_a_dir_without_lock_is_a_legacy_run() {
    let root = scratch("scan");
    let dir = root.join("assignments");
    tree(&dir);
    let verdicts = adopt_scan(&dir, true, None);
    assert_eq!(verdicts.len(), 3);
    assert!(verdicts.iter().all(|(_, v)| v.state == "legacy-run"));
    assert!(adopt_scan(&root.join("missing/assignments"), true, None).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn sweep_never_throws_and_always_cleans_sockets() {
    let root = scratch("sweep");
    let dir = root.join("assignments");
    tree(&dir);
    let mut cleaned = 0;
    let swept = sweep_attempts(Some(&dir), true, None, || cleaned += 1);
    assert_eq!(swept.adopt.as_ref().unwrap().len(), 3);
    assert!(swept.adopt_error.is_none());
    assert!(swept.pruned.is_empty());
    assert_eq!(cleaned, 1);
    let swept = sweep_attempts(None, true, None, || panic!("socket cleanup failed"));
    assert!(swept.adopt.is_none() && swept.adopt_error.is_none());
    let _ = std::fs::remove_dir_all(root);
}

const DAY_MS: i64 = 86_400_000;
const NOW_MS: i64 = 1_800_000_000_000;

fn reading(settled: bool, attempts: Vec<(Option<&str>, Option<i64>)>) -> UnitRunReading {
    UnitRunReading {
        unit_run_id: "unit-run-1".into(),
        settled,
        assignment_ids: vec!["unit-run-1/producer/1".into()],
        attempts: attempts
            .into_iter()
            .map(|(run_id, closed_at_ms)| AttemptReading {
                run_id: run_id.map(String::from),
                attempt_id: None,
                closed_at_ms,
            })
            .collect(),
    }
}

fn prunable(r: &UnitRunReading, cited: &[&str]) -> bool {
    let cited: HashSet<String> = cited.iter().map(|s| s.to_string()).collect();
    unit_run_prunable(r, NOW_MS, Duration::from_secs(14 * 86_400), &cited)
}

#[test]
fn a_unit_run_is_prunable_only_when_settled_closed_old_and_uncited() {
    let old = Some(NOW_MS - 15 * DAY_MS);
    let settled = reading(true, vec![(Some("run-a"), old)]);
    assert!(prunable(&settled, &[]));

    // each id a plan may cite keeps the run
    assert!(!prunable(&settled, &["unit-run-1"]));
    assert!(!prunable(&settled, &["unit-run-1/producer/1"]));
    assert!(!prunable(&settled, &["run-a"]));
    assert!(prunable(&settled, &["run-other"]));

    // not settled, or any attempt not closed, or a close time that cannot be read
    assert!(!prunable(&reading(false, vec![(Some("run-a"), old)]), &[]));
    assert!(!prunable(
        &reading(true, vec![(Some("run-a"), old), (Some("run-b"), None)]),
        &[]
    ));
    // no attempt at all, or an attempt whose run id cannot be read
    assert!(!prunable(&reading(true, vec![]), &[]));
    assert!(!prunable(&reading(true, vec![(None, old)]), &[]));
}

#[test]
fn the_newest_close_time_decides_the_window_and_a_future_time_never_qualifies() {
    let inside = Some(NOW_MS - 13 * DAY_MS);
    let old = Some(NOW_MS - 20 * DAY_MS);
    let one_new = reading(true, vec![(Some("run-a"), old), (Some("run-b"), inside)]);
    assert!(!prunable(&one_new, &[]));
    assert!(!prunable(
        &reading(true, vec![(Some("run-a"), Some(NOW_MS + DAY_MS))]),
        &[]
    ));
    assert!(prunable(
        &reading(true, vec![(Some("run-a"), Some(NOW_MS - 14 * DAY_MS))]),
        &[]
    ));
}

fn texts(items: &[&str]) -> impl FnOnce() -> Option<Vec<String>> {
    let owned: Vec<String> = items.iter().map(|s| s.to_string()).collect();
    move || Some(owned)
}

fn wanted(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

#[test]
fn ids_are_found_whole_by_segment_wrapped_in_markdown_or_followed_by_a_dash() {
    let cited = ids_cited_by_texts(
        [
            "unit run unit-cited-unit, assignment `unit-cited-asg/producer/1`, attempt run-cited-attempt;\n\
             path .fgos/assignments/unit-cited-path/producer/1/runs/01/result.json.",
            "_unit-run-123_ and unit-run-456- and **unit-run-789**",
        ],
        &wanted(&[
            "unit-cited-unit",
            "unit-cited-asg",
            "run-cited-attempt",
            "unit-cited-path",
            "unit-run-123",
            "unit-run-456",
            "unit-run-789",
            "unit-not-named",
        ]),
    );
    let mut found: Vec<&str> = cited.iter().map(String::as_str).collect();
    found.sort();
    assert_eq!(
        found,
        [
            "run-cited-attempt",
            "unit-cited-asg",
            "unit-cited-path",
            "unit-cited-unit",
            "unit-run-123",
            "unit-run-456",
            "unit-run-789",
        ]
    );
}

/// A unit run directory with one attempt at `<unit>/producer/1/runs/01`; `at` is the `closed.json` time.
fn unit_run(fgos: &Path, unit: &str, attempt_run_id: &str, at: Option<&str>) -> PathBuf {
    let unit_dir = fgos.join("assignments").join(unit);
    let attempt = unit_dir.join("producer/1/runs/01");
    std::fs::create_dir_all(&attempt).unwrap();
    std::fs::write(
        attempt.join("run.json"),
        format!("{{\"runId\":\"{attempt_run_id}\"}}"),
    )
    .unwrap();
    std::fs::write(attempt.join("payload.bin"), "0123456789").unwrap();
    if let Some(at) = at {
        std::fs::write(
            attempt.join("closed.json"),
            format!("{{\"v\":1,\"at\":\"{at}\"}}"),
        )
        .unwrap();
    }
    unit_dir
}

#[test]
fn retention_keeps_cited_unsettled_unclosed_and_recent_runs_and_reports_the_rest() {
    let repo = scratch("prune");
    let fgos = repo.join(".fgos");
    // only the tracked plan texts are handed over: a plan not in the list protects nothing
    let plans = texts(&[
        "unit run unit-cited-unit, assignment `unit-cited-asg/producer/1`, attempt run-cited-attempt;\n\
         path .fgos/assignments/unit-cited-path/producer/1/runs/01/result.json.",
    ]);

    let old = "2020-01-01T00:00:00.000Z";
    let removable = unit_run(&fgos, "unit-removable", "run-removable", Some(old));
    let untracked = unit_run(&fgos, "unit-untracked-mention", "run-untracked", Some(old));
    let by_unit = unit_run(&fgos, "unit-cited-unit", "run-1", Some(old));
    let by_assignment = unit_run(&fgos, "unit-cited-asg", "run-2", Some(old));
    let by_attempt = unit_run(&fgos, "unit-by-attempt", "run-cited-attempt", Some(old));
    let by_path = unit_run(&fgos, "unit-cited-path", "run-3", Some(old));
    let unsettled = unit_run(&fgos, "unit-unsettled", "run-4", Some(old));
    let unclosed = unit_run(&fgos, "unit-unclosed", "run-5", None);
    let recent = unit_run(
        &fgos,
        "unit-recent",
        "run-6",
        Some("2999-01-01T00:00:00.000Z"),
    );

    let settled = |unit: &str, _: &Path| unit != "unit-unsettled";
    let now_ms = 1_800_000_000_000;
    let mut pruned = prunable_unit_runs(
        &fgos,
        plans,
        Duration::from_secs(14 * 86_400),
        now_ms,
        settled,
    );
    pruned.sort_by(|a, b| a.unit_run_id.cmp(&b.unit_run_id));
    let ids: Vec<&str> = pruned.iter().map(|p| p.unit_run_id.as_str()).collect();
    assert_eq!(ids, ["unit-removable", "unit-untracked-mention"]);
    assert!(pruned.iter().all(|p| p.bytes >= 10));
    assert_eq!(pruned[0].run_dir, removable);
    // the rule only names runs: nothing is deleted here
    for dir in [
        &removable,
        &untracked,
        &by_unit,
        &by_assignment,
        &by_attempt,
        &by_path,
        &unsettled,
        &unclosed,
        &recent,
    ] {
        assert!(dir.exists());
    }
    let _ = std::fs::remove_dir_all(repo);
}

#[test]
fn retention_keeps_every_run_when_plan_files_cannot_be_listed() {
    let repo = scratch("prune-nogit");
    let fgos = repo.join(".fgos");
    unit_run(
        &fgos,
        "unit-old",
        "run-old",
        Some("2020-01-01T00:00:00.000Z"),
    );
    let pruned = prunable_unit_runs(
        &fgos,
        || None,
        Duration::from_secs(14 * 86_400),
        1_800_000_000_000,
        |_, _| true,
    );
    assert!(pruned.is_empty());
    let _ = std::fs::remove_dir_all(repo);
}

#[test]
fn a_plan_citing_the_short_unit_run_prefix_or_the_cmd_attempt_id_keeps_the_run() {
    let repo = scratch("prune-forms");
    let fgos = repo.join(".fgos");

    let old = "2020-01-01T00:00:00.000Z";
    let by_prefix = unit_run(&fgos, "unit-run-1795397475407-0a1b2c3d", "run-p", Some(old));
    let by_cmd = unit_run(&fgos, "unit-run-1795000000000-0a1b2c3d", "run-q", Some(old));
    std::fs::write(
        by_cmd.join("producer/1/runs/01/envelope.json"),
        r#"{"attemptId":"cmd_1795397999999_aabbccdd"}"#,
    )
    .unwrap();
    let free = unit_run(&fgos, "unit-run-1794000000000-0a1b2c3d", "run-r", Some(old));

    let pruned = prunable_unit_runs(
        &fgos,
        texts(&[
            "c-2053 / unit-run-1795397475407 passed",
            "attempt `cmd_1795397999999_aabbccdd` closed.",
        ]),
        Duration::from_secs(14 * 86_400),
        1_800_000_000_000,
        |_, _| true,
    );
    let ids: Vec<&str> = pruned.iter().map(|p| p.unit_run_id.as_str()).collect();
    assert_eq!(ids, ["unit-run-1794000000000-0a1b2c3d"]);
    assert!(by_prefix.exists() && by_cmd.exists() && free.exists());
    let _ = std::fs::remove_dir_all(repo);
}

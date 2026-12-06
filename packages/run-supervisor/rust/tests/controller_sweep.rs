//! The controller's sweep: which attempt directories are open, that adopt judges them in process, and that
//! nothing a sweep does throws.

use fgos_run_supervisor::controller::adopt_scan::{adopt_scan, list_open_attempt_dirs};
use fgos_run_supervisor::controller::sweep::sweep_attempts;
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("rs-controller-sweep-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn tree(dir: &std::path::Path) {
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
    let swept = sweep_attempts(Some(&dir), true, None, None, || cleaned += 1);
    assert_eq!(swept.adopt.as_ref().unwrap().len(), 3);
    assert!(swept.adopt_error.is_none());
    assert_eq!(cleaned, 1);
    let swept = sweep_attempts(None, true, None, None, || panic!("socket cleanup failed"));
    assert!(swept.adopt.is_none() && swept.adopt_error.is_none());
    let _ = std::fs::remove_dir_all(root);
}

fn git(repo: &std::path::Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn run(fgos: &std::path::Path, name: &str, id: Option<&str>, closed: bool) -> PathBuf {
    let dir = fgos.join("assignments/a/runs").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    if let Some(id) = id {
        std::fs::write(dir.join("run.json"), format!("{{\"runId\":\"{id}\"}}")).unwrap();
    }
    std::fs::write(dir.join("payload.bin"), "0123456789").unwrap();
    if closed {
        std::fs::write(dir.join("closed.json"), "{}").unwrap();
    }
    dir
}

#[test]
fn retention_removes_only_closed_old_uncited_runs_and_reports_each() {
    let repo = scratch("prune");
    let fgos = repo.join(".fgos");
    git(&repo, &["init", "-q"]);
    std::fs::create_dir_all(repo.join("plans")).unwrap();
    std::fs::write(repo.join("plans/report.md"), "evidence: run-cited").unwrap();
    git(&repo, &["add", "plans"]);
    git(&repo, &["commit", "-qm", "plans"]);
    // an untracked plan file naming a run does not protect it
    std::fs::write(repo.join("plans/draft.md"), "run-untracked-mention").unwrap();

    let old = run(&fgos, "old", Some("run-old"), true);
    let cited = run(&fgos, "cited", Some("run-cited"), true);
    let untracked = run(&fgos, "untracked", Some("run-untracked-mention"), true);
    let open = run(&fgos, "open", Some("run-open"), false);
    let anon = run(&fgos, "anon", None, true);

    let assignments = fgos.join("assignments");
    let sweep = |age: Duration| sweep_attempts(Some(&assignments), true, None, Some(age), || {});
    // inside the retention window nothing goes
    assert!(sweep(Duration::from_secs(14 * 86_400)).pruned.is_empty());
    assert!(old.exists());

    std::thread::sleep(Duration::from_millis(50));
    let mut pruned = sweep(Duration::from_millis(10)).pruned;
    pruned.sort_by(|a, b| a.run_id.cmp(&b.run_id));
    let ids: Vec<&str> = pruned.iter().map(|p| p.run_id.as_str()).collect();
    assert_eq!(ids, ["run-old", "run-untracked-mention"]);
    assert!(pruned.iter().all(|p| p.bytes >= 12));
    assert!(!old.exists() && !untracked.exists());
    assert!(cited.exists() && open.exists() && anon.exists());
    let _ = std::fs::remove_dir_all(repo);
}

#[test]
fn retention_keeps_every_run_when_plan_files_cannot_be_listed() {
    let repo = scratch("prune-nogit");
    let fgos = repo.join(".fgos");
    let old = run(&fgos, "old", Some("run-old"), true);
    std::thread::sleep(Duration::from_millis(50));
    let swept = sweep_attempts(
        Some(&fgos.join("assignments")),
        true,
        None,
        Some(Duration::from_millis(10)),
        || {},
    );
    assert!(swept.pruned.is_empty());
    assert!(old.exists());
    let _ = std::fs::remove_dir_all(repo);
}

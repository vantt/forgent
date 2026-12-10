use fgos_observe::contract::ObserveRequest;
use fgos_observe::eval_journal::{self, EvalInput};
use fgos_observe::metrics_cli::eval::dispatch_eval;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct TempRoot(PathBuf);
impl TempRoot {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "fgos-eval-{}-{}-{}",
            name,
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn input(id: &str, harness: &str, question: &str) -> EvalInput {
    EvalInput {
        eval_id: id.into(),
        harness: harness.into(),
        question: question.into(),
        setup: "setup-panel-current".into(),
        scores: BTreeMap::from([
            ("perspective-spread".into(), 0),
            ("decision-clarity".into(), 1),
            ("counterfactual-depth".into(), 1),
            ("evidence-discipline".into(), 2),
            ("execution-quality".into(), 1),
        ]),
        rubric: "discussion-quality.v1".into(),
        judge: "judge-opus-blind-1".into(),
        run_refs: vec!["unit-run-42".into(), "run_42".into()],
    }
}
fn req(root: &TempRoot, args: &[&str], stdin: Option<Value>) -> ObserveRequest {
    ObserveRequest {
        operation: "observe.metrics".into(),
        sub: "eval".into(),
        args: args.iter().map(|s| s.to_string()).collect(),
        root: root.0.clone(),
        stdin: stdin.map(|s| serde_json::to_vec(&s).unwrap()),
    }
}

#[test]
fn journal_round_trip_free_harness_and_exact_filters() {
    let root = TempRoot::new("roundtrip");
    let original = input("eval-a", "custom-council/quick", "question-1");
    let recorded = eval_journal::record(&root.0, original.clone()).unwrap();
    assert_eq!(recorded.v, 1);
    assert_eq!(recorded.kind, "eval");
    assert!(!recorded.ts.is_empty());
    assert_eq!(recorded.run_refs, original.run_refs);
    eval_journal::record(&root.0, input("eval-b", "panel", "question-1")).unwrap();
    eval_journal::record(&root.0, input("eval-c", "panel", "question-2")).unwrap();
    let all = eval_journal::list(&root.0, None, None).unwrap();
    assert_eq!(all.len(), 3);
    let one =
        eval_journal::list(&root.0, Some("custom-council/quick"), Some("question-1")).unwrap();
    assert_eq!(one, vec![recorded]);
    assert_eq!(
        eval_journal::list(&root.0, Some("panel"), Some("question-2")).unwrap()[0].eval_id,
        "eval-c"
    );
    assert!(eval_journal::list(&root.0, Some("pan"), None)
        .unwrap()
        .is_empty());
}

#[test]
fn rejects_range_empty_ids_and_noninteger_scores_without_writes() {
    let root = TempRoot::new("range");
    for score in [-1, 3, i64::MAX] {
        let mut invalid = input("bad", "plain", "q");
        invalid.scores.insert("criterion".into(), score);
        assert!(eval_journal::record(&root.0, invalid)
            .unwrap_err()
            .contains("0..2"));
    }
    for field in ["evalId", "harness", "question", "setup", "rubric", "judge"] {
        let mut invalid = serde_json::to_value(input("bad", "plain", "q")).unwrap();
        invalid[field] = json!("  ");
        assert!(dispatch_eval(&req(&root, &["record"], Some(invalid)))
            .unwrap_err()
            .contains(field));
    }
    for value in [json!(1.5), json!("2"), json!(true), json!(null)] {
        let mut invalid = serde_json::to_value(input("bad", "plain", "q")).unwrap();
        invalid["scores"]["criterion"] = value;
        assert!(dispatch_eval(&req(&root, &["record"], Some(invalid))).is_err());
    }
    for field in ["scores", "runRefs"] {
        let mut invalid = serde_json::to_value(input("bad", "plain", "q")).unwrap();
        invalid[field] = if field == "scores" {
            json!({})
        } else {
            json!([""])
        };
        assert!(dispatch_eval(&req(&root, &["record"], Some(invalid))).is_err());
    }
    assert!(!root.0.join(".fgos/observe").exists());
}

#[test]
fn known_rubric_requires_exactly_five_criteria_before_writing() {
    let root = TempRoot::new("complete-rubric");
    for key in [
        "perspective-spread",
        "decision-clarity",
        "counterfactual-depth",
        "evidence-discipline",
        "execution-quality",
    ] {
        let mut partial = input("partial", "panel", "q");
        partial.scores.remove(key);
        assert!(eval_journal::record(&root.0, partial).is_err());
    }
    let mut extra = input("extra", "panel", "q");
    extra.scores.insert("unrelated".into(), 1);
    assert!(eval_journal::record(&root.0, extra).is_err());
    assert!(!root.0.join(".fgos/observe").exists());
    let mut custom = input("custom", "panel", "q");
    custom.rubric = "custom-quality.v1".into();
    custom.scores = BTreeMap::from([("custom-axis".into(), 2)]);
    eval_journal::record(&root.0, custom).unwrap();
    assert_eq!(
        eval_journal::list(&root.0, None, None).unwrap()[0].scores["custom-axis"],
        2
    );
}

#[test]
fn cli_stdin_record_list_and_option_errors() {
    let root = TempRoot::new("cli");
    assert_eq!(
        dispatch_eval(&req(&root, &["list"], None)).unwrap(),
        json!({"ok":true,"evals":[]})
    );
    let value = serde_json::to_value(input("cli-a", "panel", "q")).unwrap();
    let output = dispatch_eval(&req(
        &root,
        &["record", "--dir", root.0.to_str().unwrap(), "--json"],
        Some(value),
    ))
    .unwrap();
    assert_eq!(output["eval"]["evalId"], "cli-a");
    assert_eq!(output["eval"]["scores"]["decision-clarity"], 1);
    let listed = dispatch_eval(&req(
        &root,
        &["list", "--harness", "panel", "--question", "q"],
        None,
    ))
    .unwrap();
    assert_eq!(listed["evals"][0], output["eval"]);
    for args in [
        vec![],
        vec!["unknown"],
        vec!["list", "--harness"],
        vec!["list", "--question="],
        vec!["list", "--bogus"],
        vec!["record", "--harness", "panel"],
    ] {
        assert!(
            dispatch_eval(&req(&root, &args, None)).is_err(),
            "args: {:?}",
            args
        );
    }
    let migrated = dispatch_eval(&req(&root, &["migrate"], None)).unwrap();
    assert_eq!(migrated["in"], 0);
    assert!(dispatch_eval(&req(&root, &["migrate", "--harness", "x"], None)).is_err());
    assert!(dispatch_eval(&req(&root, &["record"], None))
        .unwrap_err()
        .contains("stdin"));
    let mut forged = serde_json::to_value(input("forged", "panel", "q")).unwrap();
    forged["ts"] = json!("2020-01-01T00:00:00Z");
    assert!(dispatch_eval(&req(&root, &["record"], Some(forged))).is_err());
}

/// The text of every record shard under `root` (a writer's `.jsonl` file), in file-name order.
fn record_shards(root: &TempRoot) -> Vec<String> {
    let mut files: Vec<PathBuf> = fs::read_dir(root.0.join(".fgos/observe/records"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| fs::read_to_string(p).unwrap())
        .collect()
}

fn legacy_line(id: &str, ts: &str, run: &str) -> String {
    json!({
        "v": 1, "type": "eval", "ts": ts, "evalId": id, "harness": "panel", "question": "q",
        "setup": "s", "scores": {"decision-clarity": 2, "execution-quality": 1},
        "rubric": "custom.v1", "judge": "j", "runRefs": [run]
    })
    .to_string()
}

fn write_legacy(root: &TempRoot, lines: &[String]) {
    let dir = root.0.join(".fgos/observe/evals");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("old-writer.jsonl"), lines.join("\n") + "\n").unwrap();
}

#[test]
fn an_eval_id_already_stored_is_refused_and_nothing_is_appended() {
    let root = TempRoot::new("duplicate");
    eval_journal::record(&root.0, input("same", "panel", "q")).unwrap();
    let before = record_shards(&root);
    let error = eval_journal::record(&root.0, input("same", "other", "q2")).unwrap_err();
    assert!(error.contains("duplicate evalId: same"), "{error}");
    let after = record_shards(&root);
    assert_eq!(before, after);
    assert_eq!(eval_journal::list(&root.0, None, None).unwrap().len(), 1);
}

#[test]
fn an_eval_is_a_record_that_joins_to_its_runs_by_ref_and_carries_its_score_total() {
    let root = TempRoot::new("record-shape");
    eval_journal::record(&root.0, input("joined", "panel", "q")).unwrap();
    let text = record_shards(&root).concat();
    let record: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(record["kind"], "fgos.eval.recorded");
    assert_eq!(record["id"], "fgos.eval.recorded:joined");
    assert_eq!(record["subject"], json!({"kind": "eval", "id": "joined"}));
    assert_eq!(
        record["refs"],
        json!([{"kind": "run", "id": "unit-run-42"}, {"kind": "run", "id": "run_42"}])
    );
    assert_eq!(record["measures"]["fgos.eval.score_total"], 5);
}

#[test]
fn migrating_old_eval_shards_twice_stores_every_eval_once_and_blocks_a_repeat_record() {
    let root = TempRoot::new("migrate");
    write_legacy(
        &root,
        &[
            legacy_line("old-a", "2026-10-05T10:00:00.000Z", "run-1"),
            legacy_line("old-b", "2026-10-06T10:00:00.000Z", "run-2"),
            "{not json".to_owned(),
            legacy_line("old-a", "2026-10-07T10:00:00.000Z", "run-3"),
        ],
    );
    let first = dispatch_eval(&req(&root, &["migrate"], None)).unwrap();
    assert_eq!(first["written"], 2, "{first}");
    assert_eq!(first["action"], "migrate");
    let second = dispatch_eval(&req(&root, &["migrate"], None)).unwrap();
    assert_eq!(second["written"], 0, "{second}");
    assert_eq!(second["alreadyMigrated"], 3, "{second}");
    let listed = eval_journal::list(&root.0, None, None).unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|e| e.eval_id.as_str())
            .collect::<Vec<_>>(),
        ["old-a", "old-b"]
    );
    assert_eq!(
        listed[0].run_refs,
        ["run-1"],
        "the first line of an id wins"
    );
    assert!(eval_journal::record(&root.0, input("old-b", "panel", "q"))
        .unwrap_err()
        .contains("duplicate evalId"));
    assert!(root
        .0
        .join(".fgos/observe/evals/old-writer.jsonl")
        .is_file());
}

#[test]
fn an_old_eval_line_that_breaks_the_rules_is_named_and_does_not_stop_the_rest() {
    let root = TempRoot::new("migrate-bad");
    let mut bad: Value =
        serde_json::from_str(&legacy_line("bad", "2026-10-05T10:00:00.000Z", "r")).unwrap();
    bad["scores"] = json!({"decision-clarity": 9});
    write_legacy(
        &root,
        &[
            bad.to_string(),
            legacy_line("good", "2026-10-06T10:00:00.000Z", "r"),
        ],
    );
    let report = dispatch_eval(&req(&root, &["migrate"], None)).unwrap();
    assert_eq!(report["ok"], false);
    assert_eq!(report["written"], 1);
    assert!(
        report["unusable"][0].as_str().unwrap().contains("0..2"),
        "{report}"
    );
}

//! The coach's ready views (`core/coach/observe/definitions/`) are a contract: each file is held on its versioned name,
//! its exact output columns and its answer on one fixture store, and a file with no entry here fails. The definitions
//! the coach reuses run on the same store and answer or return a named `unmeasured`.

use fgos_observe::friction::UnsettledSource;
use fgos_observe::metrics_cli::query::dispatch_query;
use fgos_observe::metrics_cli::RecordEnvironment;
use fgos_observe::record::registry::EmbeddedDeclaration;
use fgos_observe::record::store::{RecordDoor, WriteOutcome};
use fgos_observe::record::types::Record;
use fgos_observe::{ObserveRequest, RecordSource};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const NOW: &str = "2026-11-18T12:00:00Z";
const VIEW_SUFFIX: &str = ".query.json";

/// The definitions the coach reuses, as `views.md` names them.
const REUSED: [&str; 14] = [
    "domains/coding/observe/definitions/failure-rate-by-account.query.json",
    "domains/coding/observe/definitions/failure-rate-by-executor.query.json",
    "domains/coding/observe/definitions/failure-rate-by-model.query.json",
    "domains/coding/observe/definitions/failure-rate-by-provider.query.json",
    "domains/coding/observe/definitions/plan-failure-rate.query.json",
    "domains/coding/observe/definitions/m7-first-pass.query.json",
    "domains/coding/observe/definitions/plan-tokens.query.json",
    "domains/coding/observe/definitions/run-tokens.query.json",
    "domains/coding/observe/definitions/phase-time.query.json",
    "domains/coding/observe/definitions/plan-lead-time.query.json",
    "domains/coding/observe/definitions/m2-owner-wait.query.json",
    "domains/coding/observe/definitions/m3-interventions.query.json",
    "domains/coding/observe/definitions/plan-owner-wait.query.json",
    "core/attention/definitions/plan-no-progress.query.json",
];

/// The declarations of the kinds the views and the reused definitions read, from the files that own them.
const OWNED_KINDS: [(&str, &str); 6] = [
    ("friction.json", "packages/observe/rust/friction-kinds.json"),
    (
        "citations.json",
        "packages/observe/rust/transcript-citation-kinds.json",
    ),
    (
        "questions.json",
        "packages/questions/rust/observe-kinds.json",
    ),
    ("heads-and-plans.json", "apps/fgos/observe-kinds.json"),
    ("runs.json", "packages/run-result/rust/observe-kinds.json"),
    (
        "transcripts.json",
        "packages/observe/rust/transcript-kinds.json",
    ),
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/coach-views")
}

/// The store's health declaration, the settle projection as the source of unsettled friction, and the one config value
/// a reused definition reads.
struct TestEnvironment;

impl RecordEnvironment for TestEnvironment {
    fn embedded_declarations(&self) -> Vec<EmbeddedDeclaration> {
        vec![fgos_observe::record::store::HEALTH_DECLARATION]
    }
    fn payload_root(&self) -> Option<PathBuf> {
        None
    }
    fn record_sources(&self) -> Vec<Box<dyn RecordSource>> {
        vec![Box::new(UnsettledSource::new())]
    }
    fn config_number(&self, _: &Path, key: &str) -> Result<Option<f64>, String> {
        Ok((key == "dispatch.attention.planNoProgressMinutes").then_some(60.0))
    }
}

/// A project root holding the owned declarations and the fixture records, written through the record door.
fn project(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgos-coach-views-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let kinds = root.join(".fgos/observe/kinds");
    std::fs::create_dir_all(&kinds).unwrap();
    for (file, owner) in OWNED_KINDS {
        std::fs::copy(repo().join(owner), kinds.join(file)).unwrap();
    }
    let door = RecordDoor::new(root.clone(), TestEnvironment.embedded_declarations(), None);
    for line in std::fs::read_to_string(fixtures().join("records.jsonl"))
        .unwrap()
        .lines()
    {
        let record: Record = serde_json::from_str(line).unwrap();
        assert_eq!(door.write(record), WriteOutcome::Written, "{line}");
    }
    root
}

/// The answer of the one definition at `path`.
fn answer(root: &Path, path: &Path) -> Value {
    let request = ObserveRequest {
        operation: "observe.metrics".to_owned(),
        sub: "query".to_owned(),
        args: vec![
            "--def".to_owned(),
            path.to_str().unwrap().to_owned(),
            "--now".to_owned(),
            NOW.to_owned(),
        ],
        root: root.to_path_buf(),
        stdin: None,
    };
    let all = dispatch_query(&request, &TestEnvironment).unwrap();
    all["definitions"][0].clone()
}

/// A row's columns: its group keys, `bucket` when bucketed, then its aggregates.
fn columns(row: &Value) -> Vec<String> {
    let mut columns: Vec<String> = row["group"].as_object().unwrap().keys().cloned().collect();
    if row.get("bucket").is_some() {
        columns.push("bucket".to_owned());
    }
    columns.extend(row["aggs"].as_object().unwrap().keys().cloned());
    columns
}

#[test]
fn every_coach_view_answers_its_expected_rows_under_its_versioned_name() {
    let root = project("views");
    let expected: Value =
        serde_json::from_str(&std::fs::read_to_string(fixtures().join("expected.json")).unwrap())
            .unwrap();
    let expected = expected.as_object().unwrap();
    let dir = repo().join("core/coach/observe/definitions");
    let mut seen = BTreeSet::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_str().unwrap().to_owned();
        let name = file
            .strip_suffix(VIEW_SUFFIX)
            .unwrap_or_else(|| panic!("{file} is not a definition file"));
        let version = name.rsplit_once(".v").map(|(_, v)| v);
        assert!(
            version.is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())),
            "{file}: the name carries its version, <view>.v<n>"
        );
        let want = expected
            .get(name)
            .unwrap_or_else(|| panic!("{file} has no entry in fixtures/coach-views/expected.json"));
        let got = answer(&root, &path);
        assert_eq!(
            got["name"], name,
            "{file}: the definition's name is its file name"
        );
        assert!(got["error"].is_null(), "{name}: {}", got["error"]);
        assert!(got["unmeasured"].is_null(), "{name}: {}", got["unmeasured"]);
        let rows = got["rows"].as_array().unwrap();
        assert!(!rows.is_empty(), "{name}: no row on the fixture");
        let want_columns: Vec<String> = serde_json::from_value(want["columns"].clone()).unwrap();
        for row in rows {
            assert_eq!(columns(row), want_columns, "{name}: output columns");
        }
        assert_eq!(got["rows"], want["rows"], "{name}: rows");
        seen.insert(name.to_owned());
    }
    let listed: BTreeSet<String> = expected.keys().cloned().collect();
    assert_eq!(seen, listed, "every expected view has its file");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn every_reused_definition_answers_or_names_why_it_is_unmeasured() {
    let root = project("reused");
    for path in REUSED {
        let got = answer(&root, &repo().join(path));
        assert!(got["error"].is_null(), "{path}: {}", got["error"]);
        if let Some(reason) = got["unmeasured"].as_str() {
            let named = ["kind-undeclared: ", "no-source: ", "config-unset: "]
                .iter()
                .any(|code| reason.starts_with(code));
            assert!(named, "{path}: unmeasured without a named reason: {reason}");
        } else {
            assert!(got["rows"].is_array(), "{path}: no rows");
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

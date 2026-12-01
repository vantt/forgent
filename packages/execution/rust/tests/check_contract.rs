//! Owning proofs for declared check contracts, eval suites, four-state verdicts,
//! three-source loading (embedded, payload, project), and preregistration freeze digests.
//! Reads the golden fixtures under `packages/execution/contracts/fixtures/check-contract/`.

use fgos_execution::check_contract::{
    freeze_digest, parse_check_contract, parse_eval_suite, validate_verdict_value,
    CaseContractRef, CheckContractError, CheckKind, CheckParams, CheckRegistry, EmbeddedSource,
    GraderFile, SuiteKind, VerdictStatus,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TMP: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "fgos-check-contract-{prefix}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/fixtures/check-contract")
}

fn read_fixture(name: &str) -> String {
    let file = fixtures_dir().join(name);
    fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

fn write_file(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn valid_check_contract_fixtures_parse_for_every_kind() {
    let expected = [
        ("valid-command.json", "fixture-command", CheckKind::Command),
        ("valid-assert.json", "fixture-assert", CheckKind::Assert),
        ("valid-trace.json", "fixture-trace", CheckKind::Trace),
        ("valid-state.json", "fixture-state", CheckKind::State),
        ("valid-judge.json", "fixture-judge", CheckKind::Judge),
        ("valid-human.json", "fixture-human", CheckKind::Human),
    ];

    for (file, expected_id, expected_kind) in expected {
        let text = read_fixture(file);
        let contract = parse_check_contract(file, &text, true)
            .unwrap_or_else(|e| panic!("{file} should parse: {e}"));
        assert_eq!(contract.id.as_deref(), Some(expected_id));
        assert_eq!(contract.checks.len(), 1);
        assert_eq!(contract.checks[0].kind, expected_kind);
    }

    let judge = parse_check_contract("valid-judge.json", &read_fixture("valid-judge.json"), true).unwrap();
    match &judge.checks[0].params {
        CheckParams::Judge { allow_unknown, rubric } => {
            assert!(*allow_unknown);
            assert_eq!(rubric.len(), 2);
        }
        other => panic!("expected judge params, got {other:?}"),
    }
}

#[test]
fn valid_eval_suite_fixture_resolves_against_loaded_contracts() {
    let command_text = read_fixture("valid-command.json");
    let suite_text = read_fixture("valid-suite.json");
    let registry = CheckRegistry::from_raw_sources(
        &[("fixture:valid-command.json".to_owned(), command_text)],
        &[("fixture:valid-suite.json".to_owned(), suite_text)],
    )
    .expect("valid suite and referenced contract should load");

    let loaded = registry.suite("fixture-suite").expect("suite present");
    assert_eq!(loaded.suite.kind, SuiteKind::Regression);
    assert_eq!(loaded.suite.k, 3);
    assert_eq!(loaded.suite.pass_k, 1.0);
    assert_eq!(loaded.suite.cases.len(), 2);
    assert_eq!(
        loaded.suite.cases[0].contract,
        CaseContractRef::Id("fixture-command".to_owned())
    );
    assert_eq!(loaded.suite.cases[1].should_trigger, Some(false));
    assert!(matches!(
        loaded.suite.cases[1].contract,
        CaseContractRef::Inline(_)
    ));

    let resolved = registry.resolve_suite_contracts(&loaded.suite).unwrap();
    assert!(resolved.contains_key("fixture-command"));
    assert_eq!(resolved.len(), 1);
}

#[test]
fn malformed_check_contract_and_suite_fixtures_refuse_with_named_codes() {
    let kind_err = parse_check_contract(
        "invalid-check-kind-unknown.json",
        &read_fixture("invalid-check-kind-unknown.json"),
        true,
    )
    .unwrap_err();
    assert_eq!(kind_err.code(), "check-kind-unknown");

    let missing_err = parse_check_contract(
        "invalid-check-field-missing.json",
        &read_fixture("invalid-check-field-missing.json"),
        true,
    )
    .unwrap_err();
    assert_eq!(missing_err.code(), "check-field-missing");

    let dup_id_err = parse_check_contract(
        "invalid-check-id-duplicate.json",
        &read_fixture("invalid-check-id-duplicate.json"),
        true,
    )
    .unwrap_err();
    assert_eq!(dup_id_err.code(), "check-id-duplicate");

    let suite_k_err = parse_eval_suite(
        "invalid-suite-k-invalid.json",
        &read_fixture("invalid-suite-k-invalid.json"),
    )
    .unwrap_err();
    assert_eq!(suite_k_err.code(), "suite-k-invalid");

    let unknown_contract_err = CheckRegistry::from_raw_sources(
        &[],
        &[(
            "invalid-suite-contract-unknown.json".to_owned(),
            read_fixture("invalid-suite-contract-unknown.json"),
        )],
    )
    .unwrap_err();
    assert_eq!(unknown_contract_err.code(), "suite-contract-unknown");

    let source_dup_err = CheckRegistry::from_raw_sources(
        &[
            (
                "payload:core/eval/checks/valid-command.json".to_owned(),
                read_fixture("valid-command.json"),
            ),
            (
                "project:.fgos/checks/invalid-source-duplicate.json".to_owned(),
                read_fixture("invalid-source-duplicate.json"),
            ),
        ],
        &[],
    )
    .unwrap_err();
    assert_eq!(source_dup_err.code(), "source-duplicate");
    let msg = source_dup_err.to_string();
    assert!(msg.contains("fixture-command"), "{msg}");
    assert!(msg.contains("payload:core/eval/checks/valid-command.json"), "{msg}");
    assert!(msg.contains("project:.fgos/checks/invalid-source-duplicate.json"), "{msg}");

    // Additional boundary refusals: passK out of [0, 1], judge allowUnknown: false, conflicting assert targets.
    let bad_pass_k = parse_eval_suite(
        "bad-pass-k",
        &json!({
            "id": "bad-pass-k",
            "kind": "capability",
            "subjects": ["core/skills/a/**"],
            "k": 1,
            "passK": 1.2,
            "cases": [{ "id": "c1", "prompt": "p", "contract": "x", "hardGate": false }]
        })
        .to_string(),
    )
    .unwrap_err();
    assert_eq!(bad_pass_k.code(), "suite-k-invalid");

    let bad_judge = parse_check_contract(
        "bad-judge",
        &json!({
            "id": "bad-judge",
            "checks": [{
                "id": "j1",
                "kind": "judge",
                "params": { "rubric": ["clarity"], "allowUnknown": false },
                "required": true,
                "severity": "low",
                "hardGate": false
            }],
            "policy": { "repairRounds": 0, "onExhausted": "fail", "onMissingEvidence": "inconclusive" }
        })
        .to_string(),
        true,
    )
    .unwrap_err();
    assert_eq!(bad_judge.code(), "check-field-missing");

    let bad_assert = parse_check_contract(
        "bad-assert",
        &json!({
            "id": "bad-assert",
            "checks": [{
                "id": "a1",
                "kind": "assert",
                "params": { "artifact": "out.json", "regex": "ok", "jsonPath": "$.ok" },
                "required": true,
                "severity": "low",
                "hardGate": false
            }],
            "policy": { "repairRounds": 0, "onExhausted": "fail", "onMissingEvidence": "inconclusive" }
        })
        .to_string(),
        true,
    )
    .unwrap_err();
    assert_eq!(bad_assert.code(), "check-field-missing");
}

#[test]
fn three_source_loader_merges_embedded_payload_and_project_and_refuses_duplicates() {
    let payload = TempDir::new("payload");
    let project = TempDir::new("project");

    write_file(
        &payload.path.join("core/eval/checks/valid-command.json"),
        &read_fixture("valid-command.json"),
    );
    write_file(
        &payload.path.join("domains/coding/checks/valid-trace.json"),
        &read_fixture("valid-trace.json"),
    );
    write_file(
        &payload.path.join("core/eval/suites/fixture-suite/suite.json"),
        &read_fixture("valid-suite.json"),
    );
    write_file(
        &project.path.join(".fgos/checks/valid-human.json"),
        &read_fixture("valid-human.json"),
    );
    write_file(
        &project
            .path
            .join(".fgos/eval/suites/project-suite/suite.json"),
        &json!({
            "id": "project-suite",
            "kind": "capability",
            "subjects": ["domains/coding/**"],
            "k": 2,
            "passK": 0.5,
            "cases": [{
                "id": "p1",
                "prompt": "Check embedded contract",
                "contract": "embedded-assert",
                "hardGate": false
            }]
        })
        .to_string(),
    );

    let embedded_assert = json!({
        "id": "embedded-assert",
        "checks": [{
            "id": "e1",
            "kind": "assert",
            "params": { "artifact": "report.md", "regex": "DONE" },
            "required": true,
            "severity": "medium",
            "hardGate": false
        }],
        "policy": { "repairRounds": 0, "onExhausted": "fail", "onMissingEvidence": "inconclusive" }
    })
    .to_string();

    let embedded = [EmbeddedSource {
        origin: "execution",
        json: &embedded_assert,
    }];

    let registry = CheckRegistry::load(&embedded, &[], Some(&payload.path), Some(&project.path))
        .expect("three non-overlapping sources should merge");

    assert_eq!(
        registry.contract("embedded-assert").unwrap().origin,
        "embedded:execution"
    );
    assert_eq!(
        registry.contract("fixture-command").unwrap().origin,
        "payload:core/eval/checks/valid-command.json"
    );
    assert_eq!(
        registry.contract("fixture-trace").unwrap().origin,
        "payload:domains/coding/checks/valid-trace.json"
    );
    assert_eq!(
        registry.contract("fixture-human").unwrap().origin,
        "project:.fgos/checks/valid-human.json"
    );
    assert!(registry.suite("fixture-suite").is_some());
    assert!(registry.suite("project-suite").is_some());

    // Duplicate contract id in project shadows nothing and refuses by name.
    write_file(
        &project.path.join(".fgos/checks/dup.json"),
        &read_fixture("invalid-source-duplicate.json"),
    );
    let err = CheckRegistry::load(&embedded, &[], Some(&payload.path), Some(&project.path))
        .unwrap_err();
    assert_eq!(err.code(), "source-duplicate");
    assert!(matches!(err, CheckContractError::SourceDuplicate { .. }));
}

#[cfg(unix)]
#[test]
fn source_walk_ignores_symlinks_and_stops_beyond_depth_twelve() {
    use std::os::unix::fs::symlink;

    let payload = TempDir::new("walk-payload");
    let outside = TempDir::new("walk-outside");

    let outside_contract = outside.path.join("escaped.json");
    write_file(&outside_contract, &read_fixture("valid-human.json"));

    let core_checks = payload.path.join("core/checks");
    fs::create_dir_all(&core_checks).unwrap();
    symlink(&outside_contract, core_checks.join("linked.json")).unwrap();
    symlink(&outside.path, payload.path.join("domains/linked-domain")).ok();
    fs::create_dir_all(payload.path.join("domains")).unwrap();
    symlink(&outside.path, payload.path.join("domains/linked-domain")).unwrap();

    // Depth 12 from core/ (12 nested dirs + checks) is allowed; depth 13 is outside MAX_DEPTH.
    let mut at_twelve = payload.path.join("core");
    for i in 0..12 {
        at_twelve = at_twelve.join(format!("d{i}"));
    }
    write_file(
        &at_twelve.join("checks/at-limit.json"),
        &read_fixture("valid-command.json"),
    );

    let mut past_twelve = payload.path.join("core");
    for i in 0..13 {
        past_twelve = past_twelve.join(format!("x{i}"));
    }
    write_file(
        &past_twelve.join("checks/too-deep.json"),
        &read_fixture("valid-trace.json"),
    );

    let registry = CheckRegistry::load(&[], &[], Some(&payload.path), None).unwrap();
    assert!(registry.contract("fixture-command").is_some());
    assert!(registry.contract("fixture-human").is_none(), "symlinked file must be ignored");
    assert!(registry.contract("fixture-trace").is_none(), "depth > 12 must be ignored");
}

#[test]
fn verdict_requires_reason_for_not_applicable_and_inconclusive_never_passes_required_check() {
    let missing_reason = validate_verdict_value(
        "verdict",
        &json!({
            "verdict": "not-applicable",
            "expected": "no UI change",
            "observed": null,
            "evidence": {},
            "severity": "low",
            "hint": null
        }),
    )
    .unwrap_err();
    assert_eq!(missing_reason.code(), "check-field-missing");

    let na_ok = validate_verdict_value(
        "verdict",
        &json!({
            "verdict": "not-applicable",
            "expected": "no UI change",
            "observed": null,
            "evidence": { "files": [] },
            "severity": "low",
            "hint": null,
            "reason": "no frontend files touched"
        }),
    )
    .unwrap();
    assert!(na_ok.counts_as_pass(true));

    let inc = validate_verdict_value(
        "verdict",
        &json!({
            "verdict": "inconclusive",
            "expected": "exit 0",
            "observed": "timed out",
            "evidence": { "timeoutMs": 1000 },
            "severity": "high",
            "hint": "increase timeout or inspect test"
        }),
    )
    .unwrap();
    assert_eq!(inc.verdict, VerdictStatus::Inconclusive);
    assert!(!inc.counts_as_pass(true));
    assert!(!inc.counts_as_pass(false));
}

#[test]
fn freeze_digest_is_order_independent_and_sensitive_to_contract_and_grader_bytes() {
    let suite_a = parse_eval_suite(
        "suite-a",
        &json!({
            "id": "s1",
            "kind": "regression",
            "subjects": ["core/skills/fgos-routing/**"],
            "k": 3,
            "passK": 1.0,
            "cases": [{
                "id": "c1",
                "prompt": "route item",
                "contract": "fixture-command",
                "hardGate": true
            }]
        })
        .to_string(),
    )
    .unwrap();

    // Same suite with fields in different JSON order.
    let suite_b = parse_eval_suite(
        "suite-b",
        r#"{
            "cases": [{
                "hardGate": true,
                "contract": "fixture-command",
                "prompt": "route item",
                "id": "c1"
            }],
            "passK": 1.0,
            "k": 3,
            "subjects": ["core/skills/fgos-routing/**"],
            "kind": "regression",
            "id": "s1"
        }"#,
    )
    .unwrap();

    let c1 = parse_check_contract("valid-command.json", &read_fixture("valid-command.json"), true)
        .unwrap();
    let mut contracts = BTreeMap::new();
    contracts.insert("fixture-command".to_owned(), c1);

    let g1 = GraderFile {
        path: "graders/a.sh",
        bytes: b"echo ok\n",
    };
    let g2 = GraderFile {
        path: "graders/b.json",
        bytes: b"{\"expected\":true}",
    };

    let d1 = freeze_digest(&suite_a, &contracts, &[g1, g2]).unwrap();
    let d2 = freeze_digest(&suite_b, &contracts, &[g2, g1]).unwrap();
    assert!(d1.starts_with("sha256:"));
    assert_eq!(d1, d2, "digest must ignore JSON key order and grader slice order");

    let g2_modified = GraderFile {
        path: "graders/b.json",
        bytes: b"{\"expected\":false}",
    };
    let d3 = freeze_digest(&suite_a, &contracts, &[g1, g2_modified]).unwrap();
    assert_ne!(d1, d3, "changing grader file bytes must change freeze digest");

    let mut mutated_suite = suite_a.clone();
    mutated_suite.k = 5;
    let d4 = freeze_digest(&mutated_suite, &contracts, &[g1, g2]).unwrap();
    assert_ne!(d1, d4, "changing suite fields must change freeze digest");
}

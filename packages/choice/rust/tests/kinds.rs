//! Behaviour: kinds are data. The shared kinds load from `core/choice/kinds.yaml`; a domain's own kind under
//! `choiceKinds:` of its registry is asked through `choose` with caller-passed options and no code change; a
//! name declared twice is refused.
use fgos_choice::kinds::Kinds;
use fgos_choice::testing::{raw, FakeModel, MemoryLog};
use fgos_choice::{choose, ChooseRequest, Outcome};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn fixture_payload(root: &Path, registry_extra: &str) {
    std::fs::create_dir_all(root.join("core/choice")).unwrap();
    std::fs::copy(
        repo().join("core/choice/kinds.yaml"),
        root.join("core/choice/kinds.yaml"),
    )
    .unwrap();
    let demo = root.join("domains/demo");
    std::fs::create_dir_all(&demo).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/domains/demo");
    std::fs::copy(fixture.join("AGENTS.md"), demo.join("AGENTS.md")).unwrap();
    let mut registry = std::fs::read_to_string(fixture.join("registry.yaml")).unwrap();
    registry.push_str(registry_extra);
    std::fs::write(demo.join("registry.yaml"), registry).unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-choice-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_shared_kinds_load_and_domain_options_come_from_the_domain_directories() {
    let kinds = Kinds::load(&repo()).unwrap();
    let domain = kinds.get("domain").unwrap();
    assert!(domain.enabled && (domain.threshold - 0.6).abs() < 1e-9);
    let options = kinds.options_for(domain).unwrap().unwrap();
    assert_eq!(
        options.keys().map(String::as_str).collect::<Vec<_>>(),
        ["coding", "council", "marketing"]
    );
    // `domains/coding/AGENTS.md` opens with a `# ` heading, so its meaning is that sentence, not the bare directory name.
    assert!(options["coding"].starts_with("Coding domain:"));
    assert_eq!(options["council"], "Council domain: deliberation workflows");
    let intent = kinds.get("intent").unwrap();
    assert_eq!(kinds.options_for(intent).unwrap().unwrap().len(), 2);
}

#[test]
fn a_domain_kind_is_asked_with_caller_passed_options_and_no_code_change() {
    let root = scratch("fixture");
    fixture_payload(&root, "");
    let kinds = Kinds::load(&root).unwrap();
    assert!(kinds.get("priority").is_some());
    // The builder reads the fixture's own domain directory: heading line, not the file name.
    let options = kinds
        .options_for(kinds.get("domain").unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(options["demo"], "Demo domain: a fixture");

    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t",
        "questions": {"p": {"kind": "priority", "options": {"high": "now", "low": "later"}}}
    }))
    .unwrap();
    let model = FakeModel::new(Ok(BTreeMap::from([(
        "p".to_owned(),
        raw("k1", &[("k1", 0.65), ("k2", 0.35)]),
    )])));
    let answered = choose(&request, &kinds, Some(&model), &MemoryLog::default()).unwrap();
    // 0.65 is under this kind's own threshold of 0.7.
    assert!(
        matches!(answered.answers["p"], Outcome::Unsure { .. }),
        "{:?}",
        answered.answers
    );

    // A kind with no builder and no options is not askable without them.
    let bare: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t", "questions": {"p": {"kind": "priority"}}
    }))
    .unwrap();
    let bare = choose(&bare, &kinds, Some(&model), &MemoryLog::default()).unwrap();
    assert_eq!(bare.answers["p"], no_decision("options-missing"));
    let _ = std::fs::remove_dir_all(&root);
}

fn no_decision(reason: &str) -> Outcome {
    Outcome::NoDecision {
        reason: reason.into(),
    }
}

#[test]
fn caller_options_win_over_the_builder_and_only_none_at_all_is_options_missing() {
    let kinds = Kinds::load(&repo()).unwrap();
    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t",
        "questions": {
            "own": {"kind": "row-tier", "options": {"now": "today", "later": "not today"}},
            "empty": {"kind": "row-tier", "options": {}},
            "one": {"kind": "row-tier", "options": {"now": "today"}}
        }
    }))
    .unwrap();
    let model = FakeModel::new(Ok(BTreeMap::from([(
        "own".to_owned(),
        raw("k2", &[("k1", 0.1), ("k2", 0.9)]),
    )])));
    let answered = choose(&request, &kinds, Some(&model), &MemoryLog::default()).unwrap();
    // `now` is an id of the caller's set only, never of the builder's.
    assert!(
        matches!(&answered.answers["own"], Outcome::Chose { choice, .. } if choice == "now"),
        "{:?}",
        answered.answers
    );
    assert_eq!(answered.answers["empty"], no_decision("options-missing"));
    assert_eq!(answered.answers["one"], no_decision("malformed"));
}

#[test]
fn a_domain_kind_named_like_a_shared_one_is_refused_and_named() {
    let root = scratch("collision");
    fixture_payload(&root, "  intent:\n    instructions: again\n");
    let error = Kinds::load(&root).unwrap_err().to_string();
    assert!(
        error.contains("kind intent") && error.contains("registry.yaml"),
        "{error}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

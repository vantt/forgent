//! `decide` from the facts of the action: the risk class comes from the paths written or deleted, from deleting
//! tracked files and from reach outside the worktree, never from words; a raised reason only turns `auto` into
//! `ask`; facts that cannot be read deny by name. The size, open-item and cost axes: `tests/decide.rs`.

use fgos_human_gate::decide::{decide, risk_class, Decision, Verdict, COST_REVERSIBLE};
use fgos_human_gate::frame::RiskClass;
use fgos_human_gate::risk::{classes_from_config, PathClass};
use fgos_human_gate::subject::{child_footprints, Facts, Hint, Subject, SubjectKind, WorkFacts};
use serde_json::json;

const CLEAN: &str = "# plan\n\n## Outstanding questions\n\nNone\n";

fn classes() -> Vec<PathClass> {
    classes_from_config(&json!({
        "riskPaths": { "classes": {
            "migrations": { "risk": "high", "patterns": ["**/migrations/**"] },
            "ci": { "risk": "medium", "patterns": [".github/workflows/**"] }
        } }
    }))
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// A context gate on a light item with a clear artifact, whose action has `facts`.
fn subject(kind: SubjectKind, facts: Facts, raise: &[&str]) -> Subject {
    Subject {
        facts,
        raise: strings(raise),
        hint: Hint {
            work: Some(WorkFacts {
                size: Some("light".into()),
                footprint: Vec::new(),
            }),
            artifact_text: Some(CLEAN.into()),
            plan_text: Some(CLEAN.into()),
            cost: Some(COST_REVERSIBLE.into()),
        },
        ..Subject::new(kind, "work:w-1")
    }
}

fn writes(list: &[&str]) -> Facts {
    Facts {
        writes: strings(list),
        ..Facts::default()
    }
}

fn decided(subject: &Subject) -> Decision {
    decide(subject, "heavy", &classes())
}

#[test]
fn the_class_comes_from_the_written_paths_and_only_a_low_class_runs_alone() {
    let rows: &[(&[&str], RiskClass, Verdict, &[&str])] = &[
        (
            &["src/a.rs", "docs/b.md"],
            RiskClass::Low,
            Verdict::Auto,
            &[],
        ),
        (
            &["src/a.rs", ".github/workflows/ci.yml"],
            RiskClass::Medium,
            Verdict::Ask,
            &["risk:medium", "risk-path:ci"],
        ),
        (
            &["db/migrations/001.sql", ".github/workflows/ci.yml"],
            RiskClass::High,
            Verdict::Ask,
            &["risk:high", "risk-path:migrations", "risk-path:ci"],
        ),
    ];
    for kind in [SubjectKind::Context, SubjectKind::Plan] {
        for (paths, class, verdict, reasons) in rows {
            let s = subject(kind, writes(paths), &[]);
            assert_eq!(risk_class(&s, &classes()), *class, "{kind:?} {paths:?}");
            let got = decided(&s);
            assert_eq!(
                (got.decision, got.reasons.clone()),
                (*verdict, strings(reasons)),
                "{kind:?} {paths:?}"
            );
        }
    }
}

#[test]
fn deleting_tracked_files_or_reaching_outside_the_worktree_is_high_whatever_the_paths() {
    let deletes = Facts {
        deletes: strings(&["docs/old.md"]),
        ..Facts::default()
    };
    let reach = Facts {
        outside_reach: strings(&["/etc/hosts"]),
        ..writes(&["docs/a.md"])
    };
    for (facts, reason) in [(deletes, "deletes-tracked-files"), (reach, "outside-reach")] {
        let s = subject(SubjectKind::Context, facts, &[]);
        assert_eq!(risk_class(&s, &[]), RiskClass::High, "{reason}");
        let got = decide(&s, "heavy", &[]);
        assert_eq!(got.decision, Verdict::Ask, "{reason}");
        assert_eq!(got.reasons, ["risk:high", reason], "{reason}");
    }
}

#[test]
fn the_items_own_words_never_change_the_decision() {
    // The hint carries no title or description any more: a risky word has nowhere to be read. The only words a
    // policy reads are the gated artifact's mechanical open-item markers (`tests/decide.rs`).
    let s = subject(SubjectKind::Context, writes(&["src/auth/payment.rs"]), &[]);
    assert_eq!(decided(&s).decision, Verdict::Auto);
}

#[test]
fn a_raised_reason_turns_auto_into_ask_and_never_into_auto() {
    let low = subject(
        SubjectKind::Plan,
        writes(&["src/a.rs"]),
        &["blast radius: 40 callers"],
    );
    let got = decided(&low);
    assert_eq!(
        (got.decision, got.reasons),
        (Verdict::Ask, strings(&["raised:blast radius: 40 callers"]))
    );
    let high = subject(
        SubjectKind::Plan,
        writes(&["db/migrations/1.sql"]),
        &["agent judgment"],
    );
    let got = decided(&high);
    assert_eq!(got.decision, Verdict::Ask);
    assert_eq!(
        got.reasons.last().map(String::as_str),
        Some("raised:agent judgment")
    );
}

#[test]
fn a_merge_asks_only_for_high_facts_of_its_real_diff_at_any_level() {
    // A merge has no Work hint: its facts are the real diff, and the level, size, artifact and cost never enter.
    let merge = |facts: Facts, raise: &[&str]| Subject {
        facts,
        raise: strings(raise),
        digest: Some("patch-1".into()),
        ..Subject::new(SubjectKind::Merge, "work:w-1")
    };
    for level in ["off", "heavy"] {
        for (facts, verdict, reasons) in [
            (writes(&["src/a.rs"]), Verdict::Auto, Vec::<&str>::new()),
            (
                writes(&[".github/workflows/ci.yml"]),
                Verdict::Auto,
                Vec::new(),
            ),
            (
                writes(&["db/migrations/1.sql"]),
                Verdict::Ask,
                vec!["risk:high", "risk-path:migrations"],
            ),
            (
                Facts {
                    deletes: strings(&["docs/old.md"]),
                    ..writes(&["src/a.rs"])
                },
                Verdict::Ask,
                vec!["risk:high", "deletes-tracked-files"],
            ),
        ] {
            let got = decide(&merge(facts.clone(), &[]), level, &classes());
            assert_eq!(
                (got.decision, got.reasons),
                (verdict, strings(&reasons)),
                "{facts:?} at {level}"
            );
        }
    }
    let raised = decide(
        &merge(writes(&["src/a.rs"]), &["owner asked"]),
        "heavy",
        &classes(),
    );
    assert_eq!(
        (raised.decision, raised.reasons),
        (Verdict::Ask, strings(&["raised:owner asked"]))
    );
}

#[test]
fn a_size_the_level_does_not_cover_asks_even_when_the_class_is_low() {
    let s = subject(SubjectKind::Context, writes(&["src/a.rs"]), &[]);
    let got = decide(&s, "off", &classes());
    assert_eq!(
        (got.decision, got.reasons),
        (Verdict::Ask, strings(&["size-not-covered"]))
    );
}

#[test]
fn missing_work_facts_deny_by_name_and_never_run_alone() {
    for kind in [SubjectKind::Context, SubjectKind::Plan] {
        let mut s = subject(kind, writes(&["src/a.rs"]), &[]);
        s.hint.work = None;
        let got = decided(&s);
        assert_eq!(
            (got.decision, got.reasons),
            (Verdict::Deny, strings(&["work-facts-missing"])),
            "{kind:?}"
        );
    }
}

#[test]
fn a_plans_children_write_their_footprints_and_malformed_children_add_nothing() {
    let children = json!([
        { "title": "one", "footprint": ["db/migrations/2.sql", "src/a.rs"] },
        { "title": "two", "footprint": "not an array" },
        null,
        42,
        { "footprint": [7, "docs/c.md"] }
    ]);
    assert_eq!(
        child_footprints(&children),
        strings(&["db/migrations/2.sql", "src/a.rs", "docs/c.md"])
    );
    for bad in [
        json!(null),
        json!("not an array"),
        json!({ "footprint": ["x"] }),
    ] {
        assert!(child_footprints(&bad).is_empty(), "{bad}");
    }
}

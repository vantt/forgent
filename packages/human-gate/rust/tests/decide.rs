//! `decide_v0`, the port of the Node deciders `canAutoApprove` (context gate) and `canAutoApproveMergedGate` (plan
//! gate). The cases are the rows of the retired `test/state/gate-bypass.test.mjs`.

use fgos_human_gate::decide::{decide_v0, Decision, Verdict, COST_REVERSIBLE};
use fgos_human_gate::subject::{ChildSpec, Hint, Subject, SubjectKind, WorkFacts};
use serde_json::json;

const CLEAR_ARTIFACT: &str = "# feature — plan\n\n## Some section\n\nBody text.\n\n## Outstanding questions\n\nNone — all decisions locked.\n";
const OPEN_ARTIFACT_TODO: &str = "# feature — plan\n\nStill need to check this. TODO: confirm with someone.\n\n## Outstanding questions\n\nNone\n";
const OPEN_ARTIFACT_FIXME_PAREN: &str = "# feature — plan\n\nFIXME(alice): handle this edge case before shipping.\n\n## Outstanding questions\n\nNone\n";
const CLEAR_ARTIFACT_TODO_WORD_IN_PROSE: &str = "# feature — plan\n\nA refused claim leaves the item at todo rather than orphaning it at doing.\nherdr-dashboard's own WorkTab::Todo enum variant and the \"TODO\" tab label are\nunrelated to this plan. A TODO-only placeholder is never acceptable here.\nThis plan discusses the TODO/FIXME marker family only as a concept.\n\n## Outstanding questions\n\nNone\n";
const OPEN_ARTIFACT_REAL_QUESTION: &str =
    "# feature — plan\n\n## Outstanding questions\n\nDoes this also need to cover the review/approve gate?\n";
const OPEN_ARTIFACT_NO_SECTION: &str =
    "# feature — plan\n\n## Some section\n\nBody text, no Outstanding questions section at all.\n";
const CLEAN_PLAN: &str = "# plan\n\n## Outstanding questions\n\nNone\n";
const OPEN_PLAN: &str = "# plan\n\n## Outstanding questions\n\n- still deciding the split\n";

fn work(title: &str, description: &str, size: &str) -> WorkFacts {
    WorkFacts {
        title: title.to_owned(),
        description: description.to_owned(),
        size: Some(size.to_owned()),
        footprint: Vec::new(),
    }
}

fn with_hint(kind: SubjectKind, hint: Hint) -> Subject {
    Subject {
        hint,
        ..Subject::new(kind, "work:w-1")
    }
}

fn toggle(size: &str) -> WorkFacts {
    work("Add a config toggle", "small ui tweak", size)
}

fn context(work: WorkFacts, artifact: Option<&str>, level: &str) -> Decision {
    decide_v0(
        &with_hint(
            SubjectKind::Context,
            Hint {
                work: Some(work),
                artifact_text: artifact.map(str::to_owned),
                ..Hint::default()
            },
        ),
        level,
    )
}

fn plan(
    work: WorkFacts,
    plan: &str,
    children: serde_json::Value,
    cost: Option<&str>,
    level: &str,
) -> Decision {
    decide_v0(
        &with_hint(
            SubjectKind::Plan,
            Hint {
                work: Some(work),
                plan_text: Some(plan.to_owned()),
                child_specs: ChildSpec::list_from(&children),
                cost: cost.map(str::to_owned),
                ..Hint::default()
            },
        ),
        level,
    )
}

fn auto(decision: &Decision) -> bool {
    decision.decision == Verdict::Auto
}

#[test]
fn a_level_covers_its_own_size_and_every_lighter_one_and_off_covers_nothing() {
    let rows = [
        ("light", "off", false),
        ("standard", "off", false),
        ("heavy", "off", false),
        ("light", "light", true),
        ("light", "standard", true),
        ("light", "heavy", true),
        ("standard", "light", false),
        ("standard", "standard", true),
        ("standard", "heavy", true),
        ("heavy", "light", false),
        ("heavy", "standard", false),
        ("heavy", "heavy", true),
        ("nonexistent", "heavy", false),
        ("light", "nonexistent", false),
    ];
    for (size, level, want) in rows {
        let got = context(toggle(size), Some(CLEAR_ARTIFACT), level);
        assert_eq!(auto(&got), want, "size={size} level={level}: {got:?}");
        assert_eq!(
            got.reasons.contains(&"size-not-covered".to_owned()),
            !want,
            "size={size} level={level}"
        );
    }
}

#[test]
fn an_artifact_with_a_real_marker_a_real_question_or_no_section_has_open_items() {
    let rows = [
        ("clear", Some(CLEAR_ARTIFACT), false),
        ("TODO: marker", Some(OPEN_ARTIFACT_TODO), true),
        ("FIXME(name): marker", Some(OPEN_ARTIFACT_FIXME_PAREN), true),
        (
            "todo as a word in prose",
            Some(CLEAR_ARTIFACT_TODO_WORD_IN_PROSE),
            false,
        ),
        ("a real question", Some(OPEN_ARTIFACT_REAL_QUESTION), true),
        ("no section", Some(OPEN_ARTIFACT_NO_SECTION), true),
        ("no text", None, true),
        (
            "heading split over lines",
            Some("##\nOutstanding questions\nNone\n"),
            false,
        ),
        (
            "empty section",
            Some("## Outstanding questions\n\n## Next\nNone\n"),
            true,
        ),
        (
            "deeper heading stays in the body",
            Some("## Outstanding questions\n### None\n"),
            true,
        ),
        (
            "None as a prefix of a word",
            Some("## Outstanding questions\nNonesuch\n"),
            true,
        ),
        (
            "lower-case none",
            Some("## outstanding QUESTIONS\nnone.\n"),
            false,
        ),
    ];
    for (case, artifact, want) in rows {
        let got = context(toggle("light"), artifact, "heavy");
        assert_eq!(
            got.reasons.contains(&"open-items".to_owned()),
            want,
            "{case}: {got:?}"
        );
        assert_eq!(auto(&got), !want, "{case}");
    }
}

#[test]
fn a_risk_keyword_in_the_items_own_words_always_asks_even_at_level_heavy() {
    let rows = [
        (
            "Add auth bypass for internal service",
            "small change",
            Some("auth"),
        ),
        (
            "Small cleanup",
            "this also touches payment processing",
            Some("payment"),
        ),
        (
            "Rename a helper function",
            "pure refactor, no behavior change",
            None,
        ),
        (
            "Verify authoring during fgos-exploring",
            "docs-only change",
            None,
        ),
        (
            "Already done",
            "already audited every other remaining caller",
            None,
        ),
        (
            "Fix false positive",
            "Citing `AUDIT.md` in description",
            None,
        ),
        ("Fix false positive", "Citing AUDIT.md in description", None),
        (
            "Security review",
            "run a security audit of the login flow",
            Some("security"),
        ),
        ("Sửa lỗi bảo mật", "nhỏ", Some("bảo mật")),
        ("Thêm bảng", "không mất dữ liệu", Some("mất dữ liệu")),
        ("Đổi tên", "bảomật viết liền không phải từ", None),
        ("Tidy", "AUTH token", Some("auth")),
        ("Tidy", "auth_token is a field", None),
    ];
    for (title, description, keyword) in rows {
        let item = work(title, description, "light");
        let want: Vec<String> = keyword
            .map(|k| format!("risk-keyword:{k}"))
            .into_iter()
            .collect();
        let got = context(item.clone(), Some(CLEAR_ARTIFACT), "heavy");
        assert_eq!(got.reasons, want, "context: {title} / {description}");
        let got = plan(item, CLEAN_PLAN, json!([]), Some(COST_REVERSIBLE), "heavy");
        assert_eq!(got.reasons, want, "plan: {title} / {description}");
    }
}

#[test]
fn the_plan_gate_reads_footprints_and_child_fields_but_never_the_plan_prose() {
    let tidy = |footprint: &[&str]| WorkFacts {
        footprint: footprint.iter().map(|s| (*s).to_owned()).collect(),
        ..work("Tidy a helper", "pure refactor", "light")
    };
    let prose_plan = "# plan\n\nThis plan touches no risky area, but its prose mentions audit, auth,\nsecurity, and migration while explaining what it deliberately avoids.\n\n## Outstanding questions\n\nNone\n";
    let rows = [
        (
            "item footprint",
            tidy(&["src/state/migration.mjs"]),
            CLEAN_PLAN,
            json!([]),
            false,
        ),
        (
            "child footprint",
            tidy(&[]),
            CLEAN_PLAN,
            json!([{ "title": "Split the reader", "verify": "npm test", "footprint": ["src/db/migration.mjs"] }]),
            false,
        ),
        (
            "child action",
            tidy(&[]),
            CLEAN_PLAN,
            json!([{ "title": "Step one", "verify": "npm test", "action": "D3: delete the stale rows" }]),
            false,
        ),
        ("plan prose", toggle("light"), prose_plan, json!([]), true),
        (
            "word boundaries on paths",
            tidy(&["src/authoring/index.mjs", "test/authoring.test.mjs"]),
            CLEAN_PLAN,
            json!([]),
            true,
        ),
    ];
    for (case, item, plan_text, children, want) in rows {
        let got = plan(item, plan_text, children, Some(COST_REVERSIBLE), "heavy");
        assert_eq!(auto(&got), want, "{case}: {got:?}");
    }
}

#[test]
fn malformed_child_specs_never_widen_the_plan_gate() {
    let item = work("Rename a helper function", "pure refactor", "heavy");
    for bad in [
        json!(null),
        json!("not an array"),
        json!([null]),
        json!([42]),
        json!([{ "footprint": "not an array" }]),
    ] {
        let got = plan(
            item.clone(),
            CLEAN_PLAN,
            bad.clone(),
            Some(COST_REVERSIBLE),
            "heavy",
        );
        assert!(auto(&got), "{bad}: {got:?}");
    }
}

#[test]
fn the_plan_gate_asks_unless_the_cost_is_exactly_reversible_and_every_other_axis_passes() {
    let rows = [
        (
            "all clear",
            toggle("light"),
            CLEAN_PLAN,
            Some(COST_REVERSIBLE),
            "standard",
            vec![],
        ),
        (
            "expensive",
            toggle("light"),
            CLEAN_PLAN,
            Some("EXPENSIVE"),
            "heavy",
            vec!["cost-not-reversible"],
        ),
        (
            "unrecognized",
            toggle("light"),
            CLEAN_PLAN,
            Some("probably fine"),
            "heavy",
            vec!["cost-not-reversible"],
        ),
        (
            "missing",
            toggle("light"),
            CLEAN_PLAN,
            None,
            "heavy",
            vec!["cost-not-reversible"],
        ),
        (
            "open plan",
            toggle("light"),
            OPEN_PLAN,
            Some(COST_REVERSIBLE),
            "heavy",
            vec!["open-items"],
        ),
        (
            "level off",
            toggle("light"),
            CLEAN_PLAN,
            Some(COST_REVERSIBLE),
            "off",
            vec!["size-not-covered"],
        ),
        (
            "size above level",
            toggle("heavy"),
            CLEAN_PLAN,
            Some(COST_REVERSIBLE),
            "light",
            vec!["size-not-covered"],
        ),
    ];
    for (case, item, plan_text, cost, level, want) in rows {
        let got = plan(item, plan_text, json!([]), cost, level);
        assert_eq!(got.reasons, want, "{case}");
        assert_eq!(auto(&got), want.is_empty(), "{case}");
    }
}

#[test]
fn the_context_gate_reads_no_cost_and_asks_without_work_facts() {
    assert!(auto(&context(
        toggle("light"),
        Some(CLEAR_ARTIFACT),
        "standard"
    )));
    let got = decide_v0(
        &with_hint(
            SubjectKind::Context,
            Hint {
                artifact_text: Some(CLEAR_ARTIFACT.to_owned()),
                ..Hint::default()
            },
        ),
        "heavy",
    );
    assert_eq!(got.reasons, ["work-facts-missing", "size-not-covered"]);
}

#[test]
fn a_merge_or_a_workflow_step_always_asks_under_v0() {
    for kind in [SubjectKind::Merge, SubjectKind::WorkflowStep] {
        let got = decide_v0(&Subject::new(kind, "work:w-1"), "heavy");
        assert_eq!(
            (got.decision, got.reasons),
            (Verdict::Ask, vec!["kind-always-asks".to_owned()])
        );
    }
}

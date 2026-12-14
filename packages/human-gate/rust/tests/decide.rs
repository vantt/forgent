//! `decide` on the axes that are not risk: the size the gate-bypass level covers, the gated artifact's open items,
//! the plan gate's cost verdict, and the kinds that always ask. The size, open-item and cost rows are those of the
//! retired `test/state/gate-bypass.test.mjs`. Risk from facts, raised reasons and missing facts: `tests/facts.rs`.

use fgos_human_gate::decide::{decide, Decision, Verdict, COST_REVERSIBLE};
use fgos_human_gate::subject::{Hint, Subject, SubjectKind, WorkFacts};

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

fn toggle(size: &str) -> WorkFacts {
    WorkFacts {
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

fn context(work: WorkFacts, artifact: Option<&str>, level: &str) -> Decision {
    decide(
        &with_hint(
            SubjectKind::Context,
            Hint {
                work: Some(work),
                artifact_text: artifact.map(str::to_owned),
                ..Hint::default()
            },
        ),
        level,
        &[],
    )
}

fn plan(work: WorkFacts, plan: &str, cost: Option<&str>, level: &str) -> Decision {
    decide(
        &with_hint(
            SubjectKind::Plan,
            Hint {
                work: Some(work),
                plan_text: Some(plan.to_owned()),
                cost: cost.map(str::to_owned),
                ..Hint::default()
            },
        ),
        level,
        &[],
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
        let got = plan(item, plan_text, cost, level);
        assert_eq!(got.reasons, want, "{case}");
        assert_eq!(auto(&got), want.is_empty(), "{case}");
    }
}

#[test]
fn the_context_gate_reads_no_cost() {
    assert!(auto(&context(
        toggle("light"),
        Some(CLEAR_ARTIFACT),
        "standard"
    )));
}

#[test]
fn a_merge_or_a_workflow_step_always_asks() {
    for kind in [SubjectKind::Merge, SubjectKind::WorkflowStep] {
        let got = decide(&Subject::new(kind, "work:w-1"), "heavy", &[]);
        assert_eq!(
            (got.decision, got.reasons),
            (Verdict::Ask, vec!["kind-always-asks".to_owned()])
        );
    }
}

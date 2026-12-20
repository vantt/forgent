//! The value facts of an item: what a write may set, and how the fold keeps and corrects them.

use fgos_work_item::model::event::FactsSet;
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::value::{check_value_facts, Fact, ValueFacts};
use fgos_work_item::model::view::View;
use fgos_work_item::Event;
use serde_json::json;

use crate::model::support::*;

#[test]
fn a_fact_outside_its_set_without_evidence_or_on_a_goal_is_refused_by_name() {
    let unknown =
        check_value_facts("p-a", "feature", None, &facts_of("tier", "urgent", "why")).unwrap_err();
    assert_eq!(unknown.code, code::VALUE_FACT_UNKNOWN);
    assert_eq!(unknown.carries["field"], json!("tier"));
    assert_eq!(unknown.carries["value"], json!("urgent"));
    let bare = check_value_facts("p-a", "feature", None, &facts_of("effort", "S", "")).unwrap_err();
    assert_eq!(bare.code, code::VALUE_FACT_EVIDENCE_REQUIRED);
    let on_goal =
        check_value_facts("g", "goal", None, &facts_of("risk", "low", "why")).unwrap_err();
    assert_eq!(on_goal.code, code::VALUE_FACT_ON_GOAL);
    check_value_facts(
        "p-a",
        "feature",
        None,
        &facts_of("mission", "workflow", "why"),
    )
    .unwrap();
    let mut decided = facts_of("risk", "high", "why");
    decided.risk.as_mut().unwrap().source = "guess".into();
    assert_eq!(
        check_value_facts("p-a", "feature", None, &decided)
            .unwrap_err()
            .carries["field"],
        json!("fact-source")
    );
}

#[test]
fn a_done_when_facet_needs_a_goal_and_an_empty_one_clears() {
    let facet = |label: Option<&str>| ValueFacts {
        done_when_facet: Some(label.map(str::to_owned)),
        ..ValueFacts::default()
    };
    let refused = check_value_facts("p-a", "feature", None, &facet(Some("proof"))).unwrap_err();
    assert_eq!(refused.code, code::FACET_NEEDS_GOAL);
    check_value_facts("p-a", "feature", Some("g"), &facet(Some("proof"))).unwrap();
    check_value_facts("p-a", "feature", None, &facet(None)).unwrap();
}

#[test]
fn a_later_fact_replaces_the_earlier_one_of_its_field_and_leaves_the_others() {
    let view = View::fold(sequenced(vec![
        created("p-a", "todo"),
        value_set("p-a", facts_of("tier", "dod", "first"), "create-p-a", "k1"),
        value_set("p-a", facts_of("effort", "S", "small"), "k1", "k2"),
        value_set(
            "p-a",
            facts_of("tier", "ship-faster", "corrected"),
            "k2",
            "k3",
        ),
        value_set(
            "p-a",
            ValueFacts {
                done_when_facet: Some(Some("proof".into())),
                ..ValueFacts::default()
            },
            "k3",
            "k4",
        ),
    ]));
    let value = &view.items["p-a"].value;
    assert_eq!(
        value.tier,
        Some(Fact {
            value: "ship-faster".into(),
            evidence: "corrected".into(),
            source: "set".into()
        })
    );
    assert_eq!(value.effort.as_ref().unwrap().value, "S");
    assert_eq!(value.done_when_facet.as_deref(), Some("proof"));
    assert!(value.mission.is_none() && value.risk.is_none());
}

#[test]
fn a_facts_event_written_before_value_facts_existed_still_folds() {
    let old = json!({
        "kind": "work-item.facts-set", "id": "p-a", "title": "t",
        "writer": {"handle": "a", "machine": "m"}, "baseVersion": "", "idempotencyKey": "k", "at": "2026-12-10T00:00:00Z"
    });
    let event: Event = serde_json::from_value(old).unwrap();
    let Event::FactsSet(FactsSet { value, .. }) = &event else {
        panic!("a facts event")
    };
    assert!(value.is_none());
    let view = View::fold(sequenced(vec![created("p-a", "todo"), event]));
    assert_eq!(view.items["p-a"].title, "t");
    assert!(view.items["p-a"].value.tier.is_none());
}

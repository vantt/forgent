//! What the load does with each changed field: import, refuse with a reason code, or both-sides.

use fgos_work_item::model::event::Links;
use fgos_work_item::model::event::{Event, FactsSet, Intent};
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::transition::TransitionCtx;
use fgos_work_item::model::view::View;
use fgos_work_item::render::{
    classify, diff, render_item, Change, Classified, Scope, Verdict, INVALID_FIELD,
};

use crate::render::support::*;

fn item_view_in(status: &str) -> fgos_work_item::model::view::View {
    item_view(created("p-a", "t", status))
}

/// Edit the rendered file with `from` -> `to` and classify the diff against the view.
fn classified(
    view: &fgos_work_item::model::view::View,
    scope: Scope,
    target: &str,
    last: &str,
    edited: &str,
    events: &[Event],
) -> Vec<Classified> {
    let changes = diff(scope, last, edited).unwrap();
    classify(
        view,
        &TestRegistry,
        target,
        &changes,
        events,
        &TransitionCtx::default(),
    )
    .unwrap()
}

/// The reason code a file edit is refused with, `None` when it is not refused.
fn refusal_of(view: &View, last: &str, edited: &str, field: &str) -> Option<String> {
    let got = classified(view, Scope::Item, "p-a", last, edited, &[]);
    match verdict_of(&got, field) {
        Verdict::Refuse(r) => Some(r.code.clone()),
        _ => None,
    }
}

fn verdict_of<'a>(all: &'a [Classified], field: &str) -> &'a Verdict {
    &all.iter()
        .find(|c| c.change.field == field)
        .unwrap()
        .verdict
}

fn facts_set(title: &str, key: &str) -> Event {
    Event::FactsSet(FactsSet {
        host: None,
        prefer_host: None,
        intent: None,
        id: "p-a".into(),
        title: Some(title.into()),
        domain: None,
        work_type: None,
        priority: None,
        area: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        value: None,
        text: None,
        note_append: None,
        copied: false,
        envelope: envelope(key),
    })
}

#[test]
fn a_valid_file_only_change_is_imported() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let edited = last.replace("status: todo", "status: awaiting-human");
    let got = classified(&view, Scope::Item, "p-a", &last, &edited, &[]);
    assert_eq!(verdict_of(&got, "status"), &Verdict::Import);
}

#[test]
fn a_status_edge_the_model_forbids_is_refused_with_its_reason_code() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let edited = last.replace("status: todo", "status: done");
    let got = classified(&view, Scope::Item, "p-a", &last, &edited, &[]);
    let Verdict::Refuse(r) = verdict_of(&got, "status") else {
        panic!("{got:?}")
    };
    assert_eq!(r.code, code::TRANSITION_NOT_ALLOWED);
}

#[test]
fn a_hand_written_stage_and_an_invalid_ceiling_are_refused() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let edited = last.replace("created:", "stage: plan\nceiling: sideways\ncreated:");
    let got = classified(&view, Scope::Item, "p-a", &last, &edited, &[]);
    let refusal = |f: &str| match verdict_of(&got, f) {
        Verdict::Refuse(r) => r.code.clone(),
        other => panic!("{f}: {other:?}"),
    };
    assert_eq!(refusal("stage"), code::HAND_WRITTEN_STAGE);
    assert_eq!(refusal("ceiling"), code::INVALID_CEILING);
}

#[test]
fn a_hand_edit_of_the_owners_intent_is_refused_and_the_store_renders_the_word() {
    let mut view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let edited = last.replace("created:", "intent: discuss\ncreated:");
    assert_eq!(
        refusal_of(&view, &last, &edited, "intent"),
        Some(code::HAND_WRITTEN_STAGE.to_owned())
    );

    view.items.get_mut("p-a").unwrap().intent = Some(Intent {
        word: "discuss".into(),
        by: "owner".into(),
    });
    let rendered = render_item(&view, "p-a", "").unwrap().text;
    assert!(rendered.contains("intent: discuss\n"), "{rendered}");
    let edited = rendered.replace("intent: discuss", "intent: plan");
    assert_eq!(
        refusal_of(&view, &rendered, &edited, "intent"),
        Some(code::HAND_WRITTEN_STAGE.to_owned())
    );
}

#[test]
fn a_field_changed_in_the_store_and_in_the_file_is_both_sides() {
    let view = view_of(vec![
        Event::Created(Box::new(created("p-a", "t", "todo"))),
        facts_set("store title", "k1"),
    ]);
    // The render the file started from still had the old title.
    let last = render_item(&item_view_in("todo"), "p-a", "").unwrap().text;
    let edited = last.replace("title: t", "title: file title");
    let since = [facts_set("store title", "k1")];
    let got = classified(&view, Scope::Item, "p-a", &last, &edited, &since);
    assert_eq!(verdict_of(&got, "title"), &Verdict::BothSides);
    // Without a store event since the render the same edit imports.
    let got = classified(&view, Scope::Item, "p-a", &last, &edited, &[]);
    assert_eq!(verdict_of(&got, "title"), &Verdict::Import);
}

#[test]
fn a_file_value_already_equal_to_the_store_imports_even_when_the_store_changed() {
    let view = view_of(vec![
        Event::Created(Box::new(created("p-a", "t", "todo"))),
        facts_set("same", "k1"),
    ]);
    let last = render_item(&item_view_in("todo"), "p-a", "").unwrap().text;
    let edited = last.replace("title: t", "title: same");
    let got = classified(
        &view,
        Scope::Item,
        "p-a",
        &last,
        &edited,
        &[facts_set("same", "k1")],
    );
    assert_eq!(verdict_of(&got, "title"), &Verdict::Import);
}

#[test]
fn events_about_another_target_do_not_make_a_change_both_sides() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let edited = last.replace("title: t", "title: new");
    let mut other = facts_set("x", "k9");
    if let Event::FactsSet(e) = &mut other {
        e.id = "p-other".into();
    }
    let got = classified(&view, Scope::Item, "p-a", &last, &edited, &[other]);
    assert_eq!(verdict_of(&got, "title"), &Verdict::Import);
}

#[test]
fn a_plan_file_cannot_start_a_run_or_write_a_claim_fact() {
    let text = "---\ntitle: p\nstatus: ready\n---\n\n| id | status |\n|---|---|\n| 1 | ready |\n";
    let view = view_of(vec![
        artifact_status("plan:alpha", "ready", "k1"),
        artifact_status("plan:alpha#phase-1", "ready", "k2"),
    ]);
    let edited = text
        .replace("status: ready", "status: running\nlead: someone")
        .replace("| 1 | ready |", "| 1 | done |");
    let got = classified(&view, Scope::Plan, "plan:alpha", text, &edited, &[]);
    let refusal = |f: &str| match verdict_of(&got, f) {
        Verdict::Refuse(r) => r.code.clone(),
        other => panic!("{f}: {other:?}"),
    };
    assert_eq!(refusal("status"), code::CLAIM_NOT_HELD);
    assert_eq!(refusal("lead"), code::CLAIM_NOT_HELD);
    assert_eq!(verdict_of(&got, "phase:1"), &Verdict::Import);
}

#[test]
fn a_plan_or_phase_status_the_file_says_nothing_about_is_no_change_at_all() {
    // The plan's status line was dropped and a phase cell was emptied. Neither says the record's own status is
    // wrong, so neither is a transition, and neither is refused for the empty `from` the record never had. The
    // store moved both statuses since the render, which is exactly when an owner question would be raised.
    let view = view_of(vec![
        artifact_status("plan:alpha", "running", "a"),
        artifact_status("plan:alpha#phase-1", "done", "b"),
    ]);
    let last =
        "---\nstatus: running\n---\n\n| id | title | status |\n|---|---|---|\n| 1 | One | done |\n";
    let edited = "---\n---\n\n| id | title | status |\n|---|---|---|\n| 1 | One |  |\n";
    let since = [
        artifact_status("plan:alpha", "running", "a"),
        artifact_status("plan:alpha#phase-1", "done", "b"),
    ];
    let got = classified(&view, Scope::Plan, "plan:alpha", last, edited, &since);
    for field in ["status", "phase:1"] {
        assert!(
            matches!(verdict_of(&got, field), Verdict::Import),
            "{field}: {:?}",
            verdict_of(&got, field)
        );
    }
}

#[test]
fn a_plan_status_the_store_also_moved_is_both_sides() {
    let text = "---\ntitle: p\nstatus: draft\n---\n";
    let view = view_of(vec![artifact_status("plan:alpha", "withdrawn", "k1")]);
    let edited = text.replace("status: draft", "status: ready");
    let since = [artifact_status("plan:alpha", "withdrawn", "k1")];
    let got = classified(&view, Scope::Plan, "plan:alpha", text, &edited, &since);
    assert_eq!(verdict_of(&got, "status"), &Verdict::BothSides);
}

#[test]
fn a_target_the_view_does_not_know_is_refused() {
    let view = view_of(vec![]);
    let change = Change {
        field: "title".into(),
        was: None,
        now: None,
    };
    let err = classify(
        &view,
        &TestRegistry,
        "p-none",
        &[change],
        &[],
        &TransitionCtx::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, code::UNKNOWN_ITEM);
}

fn two_items(a_depends_on: &[&str]) -> View {
    let mut a = created("p-a", "t", "todo");
    a.links = Some(Links {
        depends_on: a_depends_on.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    });
    view_of(vec![
        fgos_work_item::Event::Created(Box::new(a)),
        fgos_work_item::Event::Created(Box::new(created("p-b", "b", "todo"))),
    ])
}

#[test]
fn a_layer_b_status_in_the_file_is_mapped_to_layer_a_before_the_transition_check() {
    let mut c = created("p-a", "t", "todo");
    c.domain = "design".into();
    c.work_type = "asset".into();
    c.status_b = Some("drafting".into());
    let view = item_view(c);
    let last = render_item(&view, "p-a", "").unwrap().text;
    assert!(last.contains("status: drafting\n"), "{last}");
    // reviewing -> awaiting-approval is an edge out of todo; the b name itself is no layer-a status.
    let edited = last.replace("status: drafting", "status: reviewing");
    assert_eq!(refusal_of(&view, &last, &edited, "status"), None);
    let edited = last.replace("status: drafting", "status: nonsense");
    assert_eq!(
        refusal_of(&view, &last, &edited, "status").as_deref(),
        Some(code::TRANSITION_NOT_ALLOWED)
    );
}

#[test]
fn a_layer_c_that_does_not_map_to_the_status_is_refused() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let ok = last.replace("area:", "statusC: queued\narea:");
    assert_eq!(refusal_of(&view, &last, &ok, "statusC"), None);
    // in-review maps to awaiting-approval, not to the item's todo.
    let bad = last.replace("area:", "statusC: in-review\narea:");
    assert_eq!(
        refusal_of(&view, &last, &bad, "statusC").as_deref(),
        Some(code::UNKNOWN_LAYER_C)
    );
}

#[test]
fn an_unknown_domain_or_work_type_is_refused() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let domain = last.replace("area:", "domain: nowhere\narea:");
    assert_eq!(
        refusal_of(&view, &last, &domain, "domain").as_deref(),
        Some(code::UNKNOWN_DOMAIN)
    );
    let work_type = last.replace("area:", "workType: poem\narea:");
    assert_eq!(
        refusal_of(&view, &last, &work_type, "workType").as_deref(),
        Some(code::UNKNOWN_WORK_TYPE)
    );
    let fine = last.replace("area:", "workType: bug\narea:");
    assert_eq!(refusal_of(&view, &last, &fine, "workType"), None);
}

#[test]
fn an_added_dependency_that_closes_a_cycle_or_names_no_item_is_refused() {
    // p-a already depends on p-b; p-b depending on p-a would close the loop.
    let view = two_items(&["p-b"]);
    let last = render_item(&view, "p-b", "").unwrap().text;
    let cyclic = last.replace("created:", "dependsOn:\n  - p-a\ncreated:");
    let changes = diff(Scope::Item, &last, &cyclic).unwrap();
    let got = classify(
        &view,
        &TestRegistry,
        "p-b",
        &changes,
        &[],
        &TransitionCtx::default(),
    )
    .unwrap();
    let Verdict::Refuse(r) = verdict_of(&got, "dependsOn") else {
        panic!("{got:?}")
    };
    assert_eq!(r.code, code::CYCLE);

    let view = two_items(&[]);
    let last = render_item(&view, "p-a", "").unwrap().text;
    let ghost = last.replace("created:", "parent: p-ghost\ncreated:");
    assert_eq!(
        refusal_of(&view, &last, &ghost, "parent").as_deref(),
        Some(code::UNKNOWN_ITEM)
    );
    let fine = last.replace("created:", "parent: p-b\ncreated:");
    assert_eq!(refusal_of(&view, &last, &fine, "parent"), None);
}

#[test]
fn a_required_fact_dropped_or_a_value_of_the_wrong_shape_is_refused() {
    let view = item_view_in("todo");
    let last = render_item(&view, "p-a", "").unwrap().text;
    let refused = |edited: String, field: &str| refusal_of(&view, &last, &edited, field);
    for (edited, field) in [
        (last.replace("title: t\n", ""), "title"),
        (last.replace("area: work\n", ""), "area"),
        (last.replace("area:", "priority: P9\narea:"), "priority"),
        (
            last.replace("created:", "goalRank: high\ncreated:"),
            "goalRank",
        ),
        (
            last.replace("created:", "active: maybe\ncreated:"),
            "active",
        ),
        (
            last.replace("created:", "dependsOn: p-b\ncreated:"),
            "dependsOn",
        ),
    ] {
        assert_eq!(
            refused(edited, field).as_deref(),
            Some(INVALID_FIELD),
            "{field}"
        );
    }
    let fine = last
        .replace("area:", "priority: P0\narea:")
        .replace("created:", "goalRank: 3\nactive: true\ncreated:");
    assert_eq!(refusal_of(&view, &last, &fine, "priority"), None);
    assert_eq!(refusal_of(&view, &last, &fine, "goalRank"), None);
    assert_eq!(refusal_of(&view, &last, &fine, "active"), None);
}

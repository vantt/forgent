//! What the load does with each changed field: import, refuse with a reason code, or both-sides.

use fgos_work_item::model::event::{Event, FactsSet};
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::transition::TransitionCtx;
use fgos_work_item::render::{classify, diff, render_item, Change, Classified, Scope, Verdict};

use crate::support::*;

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
    classify(view, target, &changes, events, &TransitionCtx::default()).unwrap()
}

fn verdict_of<'a>(all: &'a [Classified], field: &str) -> &'a Verdict {
    &all.iter()
        .find(|c| c.change.field == field)
        .unwrap()
        .verdict
}

fn facts_set(title: &str, key: &str) -> Event {
    Event::FactsSet(FactsSet {
        id: "p-a".into(),
        title: Some(title.into()),
        domain: None,
        work_type: None,
        priority: None,
        area: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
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
    let err = classify(&view, "p-none", &[change], &[], &TransitionCtx::default()).unwrap_err();
    assert_eq!(err.code, code::UNKNOWN_ITEM);
}

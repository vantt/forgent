//! Row text and widens as facts: the body split, the text fold, and the same stream read by an older release.

use std::collections::BTreeMap;

use fgos_work_item::model::checks::check_idempotency;
use fgos_work_item::model::event::Event;
use fgos_work_item::model::kept::{apply_kept, apply_text_kept, view_from_rows};
use fgos_work_item::model::text::{
    fold_text, history, join_body, lower_headings, split_body, Section, TextRow,
};
use fgos_work_item::model::view::View;
use serde_json::{json, Value};

use crate::model::base_events::downgraded;
use crate::model::support::{artifact_status, claim, created, link, sequenced, status_set};

const ROW: &str = "p-aaaaaaaa";
const PLAN: &str = "plan:alpha";

/// An event from its wire form, with the envelope `machine`, `base` and `key` stand for.
fn wire(mut fields: Value, machine: &str, base: &str, key: &str) -> Event {
    let envelope = json!({"writer": {"handle": format!("h-{machine}"), "machine": machine},
        "baseVersion": base, "idempotencyKey": key, "at": "2026-12-31T00:00:00Z"});
    fields
        .as_object_mut()
        .unwrap()
        .extend(envelope.as_object().unwrap().clone());
    serde_json::from_value(fields).unwrap()
}

fn note(text: &str, machine: &str, key: &str) -> Event {
    wire(
        json!({"kind": "work-item.facts-set", "id": ROW, "noteAppend": text}),
        machine,
        "never",
        key,
    )
}

fn copy(why: &str, notes: &str, key: &str) -> Event {
    let text = json!({"why": {"now": why, "was": ""}, "notes": {"now": notes, "was": ""}});
    wire(
        json!({"kind": "work-item.facts-set", "id": ROW, "text": text, "copied": true}),
        "m1",
        "never",
        key,
    )
}

fn change(section: &str, now: &str, was: &str, machine: &str, base: &str, key: &str) -> Event {
    let text = json!({ section: {"now": now, "was": was} });
    wire(
        json!({"kind": "work-item.facts-set", "id": ROW, "text": text}),
        machine,
        base,
        key,
    )
}

fn widen(op: &str, paths: &[&str], base: &str, key: &str) -> Event {
    let widen = json!({"op": op, "phase": "phase-2", "paths": paths, "reason": "r"});
    wire(
        json!({"kind": "work-item.artifact-host-set", "ref": PLAN, "widen": widen}),
        "m1",
        base,
        key,
    )
}

const CREATE: &str = "create-p-aaaaaaaa";

fn row(events: &[Event]) -> TextRow {
    fold_text(events).remove(ROW).unwrap()
}

#[test]
fn an_old_body_splits_into_sections_without_reordering_its_text() {
    let body = "\n# Why\n\nbecause\n\n# Extra\n\nmore\n\n# Done when\n\n```sh\n# Notes\n```\n\n# Notes\n\n- a\n\n# Why\n\nagain\n";
    let split = split_body(body);
    assert_eq!(
        split.text.why.as_deref(),
        Some("because\n\n## Extra\n\nmore")
    );
    assert_eq!(split.text.done_when.as_deref(), Some("```sh\n# Notes\n```"));
    assert_eq!(split.text.notes.as_deref(), Some("- a\n\n## Why\n\nagain"));
    assert_eq!(split.lowered, 2);
    let joined = join_body(&split.text);
    assert_eq!(
        joined,
        body.replace("# Extra", "## Extra")
            .replace("\n# Why\n\nagain", "\n## Why\n\nagain")
    );
    assert_eq!(split_body(&joined).text, split.text);
}

#[test]
fn lowering_headings_in_new_text_leaves_fenced_blocks_alone_and_counts() {
    let (text, lowered) = lower_headings("# a\n~~~\n# b\n~~~\n#c\n# d\n");
    assert_eq!(text, "## a\n~~~\n# b\n~~~\n#c\n## d\n");
    assert_eq!(lowered, 2);
}

#[test]
fn notes_appended_on_two_machines_are_both_kept_and_never_move_the_text_version() {
    let (a, b) = (note("from a", "m1", "na"), note("from b", "m2", "nb"));
    for (first, second, notes) in [(&a, &b, "from a\n\nfrom b"), (&b, &a, "from b\n\nfrom a")] {
        let events = vec![
            created(ROW, "backlog"),
            first.clone(),
            second.clone(),
            // The same key again adds nothing.
            first.clone(),
        ];
        let held = row(&events);
        assert_eq!(held.all_notes().as_deref(), Some(notes));
        assert_eq!(held.version, CREATE);
        let view = View::fold_converging(sequenced(events));
        assert_eq!(view.version(ROW), CREATE);
        assert!(view.key_seen(ROW, "na") && view.key_seen(ROW, "nb"));
        assert!(check_idempotency(&view, ROW, "na").is_err());
        assert!(
            check_idempotency(&view, ROW, "never").is_err(),
            "no caller key may become the version `never`"
        );
    }
}

#[test]
fn a_text_copy_applies_only_to_a_row_with_no_text_and_keeps_an_earlier_append() {
    let held = row(&[
        created(ROW, "backlog"),
        note("appended", "m2", "n1"),
        copy("old why", "old notes", "c1"),
        copy("second why", "second notes", "c2"),
    ]);
    assert_eq!(held.why.as_deref(), Some("old why"));
    assert_eq!(held.all_notes().as_deref(), Some("old notes\n\nappended"));
    assert_eq!(held.version, CREATE);
}

#[test]
fn a_text_change_that_lost_is_kept_as_not_applied_and_the_previous_text_can_be_read() {
    let events = vec![
        created(ROW, "backlog"),
        change("why", "first", "", "m1", CREATE, "w1"),
        change("why", "of m1", "first", "m1", "w1", "w2"),
        change("why", "of m2", "first", "m2", "w1", "w3"),
        change("why", "of m2", "first", "m2", "w1", "w3"),
    ];
    let held = row(&events);
    assert_eq!(held.why.as_deref(), Some("of m1"));
    assert_eq!(held.version, "w2");
    let lost: Vec<_> = held
        .not_applied
        .iter()
        .map(|l| (l.section, l.now.as_str(), l.writer.as_str(), l.at.as_str()))
        .collect();
    assert_eq!(
        lost,
        [(Section::Why, "of m2", "h-m2", "2026-12-31T00:00:00Z")]
    );
    let past: Vec<_> = history(&events, ROW, Section::Why)
        .into_iter()
        .map(|p| (p.was, p.writer))
        .collect();
    assert_eq!(
        past,
        [
            (String::new(), "h-m1".into()),
            ("first".into(), "h-m1".into())
        ]
    );
}

/// A notes rewrite that names the appends its writer saw.
fn rewrite(now: &str, was: &str, seen: &[String], base: &str, key: &str) -> Event {
    let mut event = change("notes", now, was, "m1", base, key);
    if let Event::FactsSet(e) = &mut event {
        let notes = e.text.as_mut().unwrap().get_mut(&Section::Notes).unwrap();
        notes.seen = seen.to_vec();
    }
    event
}

#[test]
fn a_notes_rewrite_replaces_only_the_appends_it_names_and_never_judges_them_by_their_text() {
    // The note the writer saw, one it did not see that a reading of the texts would take for it (a part of it, or
    // equal to it), and what reads after the rewrite.
    for (seen, unseen, notes) in [
        ("x\n\ny", "x", "rewritten\n\nx\n\nlate"),
        ("same", "same", "rewritten\n\nsame\n\nlate"),
    ] {
        let mut events = vec![
            created(ROW, "backlog"),
            change("notes", "base", "", "m1", CREATE, "w1"),
            note(seen, "m1", "seen"),
        ];
        let read = row(&events);
        let (keys, was) = (read.note_keys(), read.all_notes().unwrap());
        // Before the seen one, in the store's order.
        events.insert(2, note(unseen, "m2", "unseen"));
        events.push(rewrite("rewritten", &was, &keys, "w1", "w2"));
        events.push(note("late", "m2", "late"));
        let held = row(&events);
        assert_eq!(held.all_notes().as_deref(), Some(notes));
        assert_eq!(held.note_keys(), ["unseen", "late"]);
    }
    // A rewrite that names nothing repeats a note rather than lose one.
    let held = row(&[
        created(ROW, "backlog"),
        note("kept", "m1", "n1"),
        rewrite("kept, reworded", "kept", &[], CREATE, "w1"),
    ]);
    assert_eq!(held.all_notes().as_deref(), Some("kept, reworded\n\nkept"));
}

#[test]
fn widens_of_a_plan_are_the_adds_not_withdrawn_beside_its_text_facts() {
    let view = View::fold_converging(sequenced(vec![
        widen("add", &["a.rs", "b.rs"], "", "h1"),
        widen("withdraw", &["a.rs"], "h1", "h2"),
    ]));
    let live: Vec<_> = view.artifacts[PLAN]
        .widens
        .iter()
        .map(|w| (w.phase.as_str(), w.path.as_str()))
        .collect();
    assert_eq!(live, [("phase-2", "b.rs")]);
}

/// What two releases must agree on: versions, statuses, links and claims.
fn shared(view: &View) -> Value {
    json!({
        "versions": view.versions,
        "items": view.items.values().map(|i| json!([i.id, i.status, i.links])).collect::<Vec<_>>(),
        "artifacts": view.artifacts.values()
            .map(|a| json!([a.address, a.status, a.claim])).collect::<Vec<_>>(),
    })
}

/// The view a release keeps when it folds a stream one event at a time.
fn kept_view(events: &[Event]) -> View {
    let mut rows = BTreeMap::new();
    for event in events {
        let changed = apply_kept(&mut |key| Ok(rows.get(key).cloned()), event).unwrap();
        rows.extend(changed.into_iter().map(|r| (r.key, r.value)));
    }
    view_from_rows(rows).unwrap()
}

/// The kept text rows of a stream folded one event at a time.
fn kept_text(events: &[Event]) -> BTreeMap<String, TextRow> {
    let mut rows = BTreeMap::new();
    for event in events {
        if let Some(r) = apply_text_kept(&mut |key| Ok(rows.get(key).cloned()), event).unwrap() {
            rows.insert(r.key, r.value);
        }
    }
    rows.into_iter()
        .map(|(id, value)| (id, serde_json::from_value(value).unwrap()))
        .collect()
}

#[test]
fn a_stream_with_text_facts_reads_the_same_by_an_older_release_in_both_arrival_orders() {
    let mut with_text = created(ROW, "backlog");
    if let Event::Created(c) = &mut with_text {
        c.text = serde_json::from_value(json!({"why": "born with it"})).unwrap();
    }
    let prefix = [
        with_text,
        created("p-bbbbbbbb", "backlog"),
        artifact_status(PLAN, "ready", "s1"),
    ];
    // Written after the widen, so it takes the plan's version the widen left.
    let mut taken = claim(PLAN, "c1");
    if let Event::ArtifactClaimSet(set) = &mut taken {
        set.envelope.base_version = "h1".into();
    }
    let m1 = vec![
        note("of m1", "m1", "n1"),
        change("why", "why of m1", "born with it", "m1", CREATE, "w1"),
        rewrite("of m1, reworded", "of m1", &["n1".into()], "w1", "w3"),
        widen("add", &["a.rs"], "s1", "h1"),
        taken,
        status_set(ROW, "todo", "w3", "t1"),
    ];
    let m2 = vec![
        note("of m2", "m2", "n2"),
        copy("copied why", "copied notes", "copy-m2"),
        change("why", "why of m2", "born with it", "m2", CREATE, "w2"),
        link("p-bbbbbbbb", "dependsOn", ROW, "create-p-bbbbbbbb", "l1"),
        status_set(ROW, "paused", "w2", "t2"),
    ];
    // Per arrival order: the why, the notes, and how many section changes lost.
    for (first, second, why, notes, lost) in [
        (&m1, &m2, "why of m1", "of m1, reworded\n\nof m2", 1),
        (&m2, &m1, "why of m2", "of m2\n\nof m1", 2),
    ] {
        let events: Vec<Event> = prefix.iter().chain(first).chain(second).cloned().collect();
        let older: Vec<Event> = events.iter().map(downgraded).collect();
        let new = View::fold_converging(sequenced(events.clone()));
        let old = View::fold_converging(sequenced(older.clone()));
        assert_eq!(shared(&new), shared(&old));
        assert_eq!(shared(&kept_view(&older)), shared(&old));
        assert_eq!(kept_view(&events), new);
        assert!(new.artifacts[PLAN].claim.is_some());

        let text = fold_text(&events);
        assert_eq!(kept_text(&events), text);
        let held = &text[ROW];
        assert_eq!(held.version, new.version(ROW));
        assert_eq!(held.why.as_deref(), Some(why));
        assert_eq!(held.not_applied.len(), lost);
        assert_eq!(held.all_notes().as_deref(), Some(notes));
    }
}

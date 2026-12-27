//! A view rebuilt from zero equals one folded incrementally, however the stream is cut.

use fgos_work_item::model::view::View;
use serde_json::json;

use crate::model::support::*;

fn stream() -> Vec<(u64, fgos_work_item::Event)> {
    sequenced(vec![
        created("p-aaaaaaaa", "backlog"),
        created("p-bbbbbbbb", "backlog"),
        status_set("p-aaaaaaaa", "todo", "create-p-aaaaaaaa", "k1"),
        link(
            "p-bbbbbbbb",
            "dependsOn",
            "p-aaaaaaaa",
            "create-p-bbbbbbbb",
            "k2",
        ),
        artifact_status("plan:alpha", "ready", "k3"),
        claim("plan:alpha", "k4"),
        artifact_status("plan:alpha", "running", "k5"),
        release("plan:alpha", "k6"),
        status_set("p-aaaaaaaa", "paused", "k1", "k7"),
        imported(
            "p-dddddddd",
            json!({
                "title": "a row", "status": "proposed", "statusCategory": "todo",
                "priority": "P1", "area": "platform", "created": "2026-11-20"
            }),
            Some(&"d".repeat(40)),
            "k8",
        ),
    ])
}

fn imported(
    target: &str,
    fields: serde_json::Value,
    blob: Option<&str>,
    key: &str,
) -> fgos_work_item::Event {
    fgos_work_item::Event::Imported(fgos_work_item::model::event::Imported {
        target: target.into(),
        source: "reverse-load".into(),
        fields: fields.as_object().unwrap().clone().into_iter().collect(),
        blob_sha: blob.map(str::to_string),
        legacy_id: None,
        envelope: envelope("", key),
    })
}

#[test]
fn an_import_applies_every_field_it_carries() {
    let sha = "a".repeat(40);
    let fields = json!({
        "status": "todo", "statusCategory": "todo", "statusB": "b1", "statusC": "c1",
        "goal": "g", "goalRank": 3, "strategicTheme": "GB", "ceiling": "plan",
        "dependsOn": ["p-bbbbbbbb"], "parent": "p-cccccccc"
    });
    let view = View::fold(sequenced(vec![
        created("p-aaaaaaaa", "backlog"),
        imported("p-aaaaaaaa", fields, Some(&sha), "k1"),
    ]));
    let item = &view.items["p-aaaaaaaa"];
    assert_eq!(item.status, "todo");
    assert_eq!(item.status_category, "todo");
    assert_eq!(item.status_b.as_deref(), Some("b1"));
    assert_eq!(item.status_c.as_deref(), Some("c1"));
    assert_eq!(item.goal.as_deref(), Some("g"));
    assert_eq!(item.goal_rank, Some(3));
    assert_eq!(item.strategic_theme.as_deref(), Some("GB"));
    assert_eq!(item.ceiling.as_deref(), Some("plan"));
    assert_eq!(item.links.depends_on, vec!["p-bbbbbbbb".to_string()]);
    assert_eq!(item.links.parent.as_deref(), Some("p-cccccccc"));
    assert_eq!(item.imported_blob.as_deref(), Some(sha.as_str()));
}

#[test]
fn an_import_clears_a_link_it_nulls_and_splits_a_list_written_as_one_string() {
    // An older import wrote a list relation as the one display string `a, b`, and a null says the file holds
    // no such link: keeping either would render the link back and write it again on every re-import.
    let view = View::fold(sequenced(vec![
        imported(
            "p-eeeeeeee",
            json!({"dependsOn": ["p-bbbbbbbb"], "parent": "p-aaaaaaaa", "source": "note"}),
            None,
            "k1",
        ),
        imported(
            "p-eeeeeeee",
            json!({"dependsOn": "p-bbbbbbbb, p-cccccccc", "parent": null, "source": null}),
            None,
            "k2",
        ),
    ]));
    let item = &view.items["p-eeeeeeee"];
    assert_eq!(
        item.links.depends_on,
        vec!["p-bbbbbbbb".to_string(), "p-cccccccc".to_string()],
        "the display string splits on its commas"
    );
    assert_eq!(item.links.parent, None, "a null clears the link");
    assert!(
        item.links.source.is_empty(),
        "a null clears a list relation"
    );
}

#[test]
fn an_import_of_a_row_the_record_does_not_hold_creates_the_item() {
    let sha = "c".repeat(40);
    let view = View::fold(sequenced(vec![imported(
        "p-eeeeeeee",
        json!({
            "title": "a frozen row", "status": "proposed", "statusCategory": "todo",
            "statusB": "proposed", "priority": "P2", "area": "platform",
            "domain": "coding", "workType": "feature", "created": "2026-11-20",
            "stage": "plan", "dependsOn": ["p-bbbbbbbb"]
        }),
        Some(&sha),
        "k1",
    )]));
    let item = &view.items["p-eeeeeeee"];
    assert_eq!(item.title, "a frozen row");
    assert_eq!(item.status, "proposed");
    assert_eq!(item.status_b.as_deref(), Some("proposed"));
    assert_eq!(item.status_category, "todo");
    // The frozen row names P2, a retired priority: it folds to none (VO-D10).
    assert_eq!(item.priority, "");
    assert_eq!(item.area, "platform");
    assert_eq!(item.domain, "coding");
    assert_eq!(item.work_type, "feature");
    assert_eq!(item.created, "2026-11-20");
    assert_eq!(item.stage.as_deref(), Some("plan"));
    assert_eq!(item.links.depends_on, vec!["p-bbbbbbbb".to_string()]);
    assert_eq!(item.imported_blob.as_deref(), Some(sha.as_str()));
    assert_eq!(view.version("p-eeeeeeee"), "k1");
}

#[test]
fn an_import_of_an_artifact_not_yet_in_the_view_keeps_its_blob_sha() {
    let sha = "b".repeat(40);
    let view = View::fold(sequenced(vec![imported(
        "plan:alpha",
        json!({"status": "ready"}),
        Some(&sha),
        "k1",
    )]));
    assert_eq!(
        view.artifacts["plan:alpha"].imported_blob.as_deref(),
        Some(sha.as_str())
    );
    assert_eq!(view.version("plan:alpha"), "k1");
}

#[test]
fn fold_replay_incremental_equals_from_zero_at_every_cut() {
    let events = stream();
    let whole = View::fold(events.clone());
    for cut in 0..=events.len() {
        let mut view = View::fold(events[..cut].to_vec());
        for (sequence, event) in &events[cut..] {
            view.apply(*sequence, event);
        }
        assert_eq!(view, whole, "cut at {cut}");
    }
}

#[test]
fn fold_replay_serialises_identically() {
    let events = stream();
    let a = serde_json::to_string(&View::fold(events.clone())).unwrap();
    let b = serde_json::to_string(&View::fold(events)).unwrap();
    assert_eq!(a, b);
}

#[test]
fn fold_replay_skips_an_event_already_folded() {
    let events = stream();
    let mut view = View::fold(events.clone());
    let before = view.clone();
    for (sequence, event) in &events {
        view.apply(*sequence, event);
    }
    assert_eq!(view, before);
}

#[test]
fn fold_replay_tracks_versions_keys_links_and_claims() {
    let view = View::fold(stream());
    assert_eq!(view.version("p-aaaaaaaa"), "k7", "the last status-set");
    assert_eq!(view.version("p-bbbbbbbb"), "k2", "the link");
    assert_eq!(view.version("p-none"), "", "no event yet");
    assert!(view.key_seen("p-aaaaaaaa", "k1"));
    assert!(!view.key_seen("p-bbbbbbbb", "k1"));
    assert_eq!(
        view.items["p-bbbbbbbb"].links.depends_on,
        vec!["p-aaaaaaaa".to_string()]
    );
    let plan = &view.artifacts["plan:alpha"];
    assert_eq!(plan.status.as_deref(), Some("running"));
    assert!(plan.claim.is_none(), "released");
    assert_eq!(view.sequence, 10);
}

#[test]
fn a_converging_fold_drops_the_event_that_lost_a_race_and_ignores_stream_positions() {
    let base = "create-p-aaaaaaaa";
    let winner = status_set("p-aaaaaaaa", "todo", base, "k-win");
    let loser = status_set("p-aaaaaaaa", "paused", base, "k-lose");
    let replay = status_set("p-aaaaaaaa", "paused", "k-win", "k-win");
    let events = vec![created("p-aaaaaaaa", "backlog"), winner, loser, replay];
    let view = View::fold_converging(sequenced(events.clone()));
    assert_eq!(
        view.items["p-aaaaaaaa"].status, "todo",
        "the first event on a base wins"
    );
    assert_eq!(
        view.version("p-aaaaaaaa"),
        "k-win",
        "the loser and the replayed key do not move the version"
    );
    // The same events under other positions fold to the same view: a position is no identity.
    let shifted: Vec<_> = events
        .into_iter()
        .enumerate()
        .map(|(at, e)| (at as u64 * 10 + 7, e))
        .collect();
    let moved = View::fold_converging(shifted);
    assert_eq!(
        (&moved.items, &moved.versions, &moved.keys),
        (&view.items, &view.versions, &view.keys)
    );
}

#[test]
fn a_dependent_of_a_dropped_event_is_dropped_too() {
    // Machine 1 wrote A on the created item, then B on top of A; machine 2's R, on the same base and earlier, sorts
    // first. R wins, A loses, and B (whose base is A) is dropped with it: a count would let B land on R.
    let base = "create-p-aaaaaaaa";
    let r = status_set("p-aaaaaaaa", "todo", base, "k-r");
    let a = status_set("p-aaaaaaaa", "paused", base, "k-a");
    let b = status_set("p-aaaaaaaa", "done", "k-a", "k-b");
    let view = View::fold_converging(sequenced(vec![created("p-aaaaaaaa", "backlog"), r, a, b]));
    let item = &view.items["p-aaaaaaaa"];
    assert_eq!(item.status, "todo", "only R is accepted");
    assert_eq!(view.version("p-aaaaaaaa"), "k-r");
    assert!(!view.key_seen("p-aaaaaaaa", "k-a") && !view.key_seen("p-aaaaaaaa", "k-b"));
}

#[test]
fn fold_replay_never_stores_doing() {
    let view = View::fold(sequenced(vec![created("p-aaaaaaaa", "todo")]));
    let item = &view.items["p-aaaaaaaa"];
    assert_eq!(item.status, "todo");
    assert_eq!(item.effective_status(true), "doing");
    assert_eq!(item.effective_status(false), "todo");
}

#[test]
fn fold_replay_nullable_facts_clear_only_when_null() {
    let set: fgos_work_item::Event = serde_json::from_value(json!({
        "kind": "work-item.status-set", "id": "p-aaaaaaaa", "status": "awaiting-human",
        "statusCategory": "in-progress", "waitingOn": "carol", "notBefore": null,
        "writer": {"handle": "a", "machine": "m"}, "baseVersion": "", "idempotencyKey": "w1",
        "at": "2026-12-10T00:00:00Z"
    }))
    .unwrap();
    let mut first = created("p-aaaaaaaa", "todo");
    if let fgos_work_item::Event::Created(c) = &mut first {
        c.not_before = Some("2026-12-20".into());
    }
    let view = View::fold(sequenced(vec![first, set]));
    let item = &view.items["p-aaaaaaaa"];
    assert_eq!(item.waiting_on.as_deref(), Some("carol"));
    assert_eq!(item.not_before, None, "null clears");
}

#[test]
fn a_proposed_edge_is_held_by_nothing_until_a_held_add_keeps_its_evidence() {
    let proposal = |key: &str, base: &str| {
        let mut change = fgos_work_item::model::event::LinkChange::held(
            "p-bbbbbbbb",
            "waitsFor",
            "p-aaaaaaaa",
            envelope(base, key),
        );
        change.proposed = true;
        change.evidence = Some("names p-aaaaaaaa".into());
        change.pair_digest = Some("d1".into());
        fgos_work_item::Event::LinkAdded(change)
    };
    let mut events = vec![
        created("p-aaaaaaaa", "backlog"),
        created("p-bbbbbbbb", "backlog"),
        proposal("k1", "create-p-bbbbbbbb"),
    ];
    let proposed = View::fold(sequenced(events.clone()));
    let links = &proposed.items["p-bbbbbbbb"].links;
    assert!(links.waits_for.is_empty(), "a proposal holds nothing");
    assert_eq!(links.proposed.len(), 1);
    assert_eq!(links.proposed[0].evidence, "names p-aaaaaaaa");

    events.push(link("p-bbbbbbbb", "waitsFor", "p-aaaaaaaa", "k1", "k2"));
    let accepted = View::fold(sequenced(events.clone()));
    let links = &accepted.items["p-bbbbbbbb"].links;
    assert_eq!(links.waits_for, vec!["p-aaaaaaaa"]);
    assert!(links.proposed.is_empty());
    assert_eq!(links.edge_evidence[0].evidence, "names p-aaaaaaaa");

    events.push(fgos_work_item::Event::LinkRemoved(
        fgos_work_item::model::event::LinkChange::held(
            "p-bbbbbbbb",
            "waitsFor",
            "p-aaaaaaaa",
            envelope("k2", "k3"),
        ),
    ));
    let removed = View::fold(sequenced(events));
    let links = &removed.items["p-bbbbbbbb"].links;
    assert!(links.waits_for.is_empty() && links.edge_evidence.is_empty());
}

#[test]
fn the_kept_rows_of_a_stream_are_the_view_of_a_fold_from_zero() {
    use fgos_work_item::model::kept::{apply_kept, view_from_rows};
    use std::collections::BTreeMap;

    // A discussion written under both forms of its address is one, whichever row an event names.
    let (short, long) = ("discussion:ds-abc", "discussion:ds-abc-topic");
    let events: Vec<_> = stream()
        .into_iter()
        .map(|(_, event)| event)
        .chain([
            artifact_status(short, "open", "d1"),
            artifact_status(long, "paused", "d2"),
            // The next write on the short form, after its first.
            {
                let mut next = artifact_status(short, "open", "d3");
                if let fgos_work_item::Event::ArtifactStatusSet(set) = &mut next {
                    set.envelope.base_version = "d1".into();
                }
                next
            },
        ])
        .collect();

    let mut rows = BTreeMap::new();
    for (_, event) in sequenced(events.clone()) {
        let changed = apply_kept(&mut |key| Ok(rows.get(key).cloned()), &event).unwrap();
        rows.extend(changed.into_iter().map(|row| (row.key, row.value)));
    }
    let kept = view_from_rows(rows).unwrap();

    let folded = View::fold_converging(sequenced(events));
    assert_eq!(folded.artifacts[long].status.as_deref(), Some("open"));
    assert_eq!(kept, folded);
}

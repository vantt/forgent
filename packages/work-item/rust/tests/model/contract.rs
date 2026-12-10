//! The compiled-in contracts agree with the code: vocabulary parses, every refusal code is declared, and every
//! event kind of the events contract has a typed variant that round-trips.

use fgos_work_item::model::refusal::{code, CONTRACT};
use fgos_work_item::model::vocabulary::vocabulary;
use fgos_work_item::Event;
use serde_json::{json, Value};

#[test]
fn vocabulary_declares_the_closed_lists_the_model_relies_on() {
    let v = vocabulary();
    assert_eq!(v.root_stages.len(), 7);
    assert_eq!(v.layer_a_statuses.len(), 10);
    assert!(v.layer_a_statuses["doing"].derived);
    assert_eq!(v.layer_a_statuses["paused"].category, "in-progress");
    assert_eq!(v.artifacts.len(), 3);
    for t in &v.transitions {
        assert!(v.layer_a_statuses.contains_key(&t.from) && v.layer_a_statuses.contains_key(&t.to));
    }
}

#[test]
fn every_refusal_code_the_crate_produces_is_in_the_refusal_contract() {
    let contract: Value = serde_json::from_str(CONTRACT).unwrap();
    let declared: Vec<&str> = contract["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["code"].as_str().unwrap())
        .collect();
    for c in code::ALL {
        assert!(
            declared.contains(&c),
            "{c} is not in work-item-refusals.v1.json"
        );
    }
}

#[test]
fn every_event_kind_of_the_events_contract_has_a_variant_that_round_trips() {
    let writer = json!({"handle": "a", "machine": "m"});
    let env = |mut v: Value| {
        let o = v.as_object_mut().unwrap();
        o.insert("writer".into(), writer.clone());
        o.insert("baseVersion".into(), json!(0));
        o.insert("idempotencyKey".into(), json!("k"));
        o.insert("at".into(), json!("2026-12-10T00:00:00Z"));
        v
    };
    let kinds = [
        json!({"kind": "work-item.created", "id": "p-aaaaaaaa", "title": "t", "domain": "coding", "workType": "bug",
               "priority": "P1", "area": "a", "status": "backlog", "statusCategory": "backlog", "created": "2026-12-10"}),
        json!({"kind": "work-item.status-set", "id": "p-aaaaaaaa", "status": "todo", "statusCategory": "todo"}),
        json!({"kind": "work-item.stage-set", "id": "p-aaaaaaaa", "stage": "plan"}),
        json!({"kind": "work-item.layer-c-set", "id": "p-aaaaaaaa", "statusC": "x"}),
        json!({"kind": "work-item.link-added", "id": "p-aaaaaaaa", "relation": "dependsOn", "target": "p-bbbbbbbb"}),
        json!({"kind": "work-item.link-removed", "id": "p-aaaaaaaa", "relation": "dependsOn", "target": "p-bbbbbbbb"}),
        json!({"kind": "work-item.goal-list-set", "id": "p-aaaaaaaa", "goalRank": null, "active": true}),
        json!({"kind": "work-item.ceiling-set", "id": "p-aaaaaaaa", "ceiling": null}),
        json!({"kind": "work-item.facts-set", "id": "p-aaaaaaaa", "title": "t2", "notBefore": null}),
        json!({"kind": "work-item.imported", "target": "p-aaaaaaaa", "source": "reverse-load", "fields": {"title": "x"}}),
        json!({"kind": "work-item.artifact-status-set", "ref": "plan:a", "status": "ready"}),
        json!({"kind": "work-item.artifact-claim-set", "ref": "plan:a", "holder": "lead", "host": "box-1"}),
        json!({"kind": "work-item.artifact-claim-released", "ref": "plan:a", "holder": "lead", "host": "box-1"}),
    ];
    let contract: Value =
        serde_json::from_str(include_str!("../../../contracts/work-item-events.v1.json")).unwrap();
    let declared = contract["oneOf"].as_array().unwrap().len();
    assert_eq!(
        kinds.len(),
        declared,
        "a new event kind needs a typed variant and a row here"
    );
    for kind in kinds {
        let doc = env(kind);
        let event: Event =
            serde_json::from_value(doc.clone()).unwrap_or_else(|e| panic!("{doc}: {e}"));
        assert_eq!(serde_json::to_value(&event).unwrap(), doc, "round trip");
    }
}

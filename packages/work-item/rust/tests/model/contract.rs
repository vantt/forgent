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

fn contract_refusals() -> Vec<Value> {
    let contract: Value = serde_json::from_str(CONTRACT).unwrap();
    contract["refusals"].as_array().unwrap().clone()
}

#[test]
fn the_crate_codes_are_the_contract_codes_that_are_neither_passed_through_nor_the_doors() {
    // The door decides these from the claim ref on origin, from reverse load and from the plan on the trunk, outside
    // the model.
    const DOOR_OWNED: [&str; 25] = [
        "row-file-broken",
        "text-ambiguous",
        "text-empty",
        "text-moved",
        "text-unclosed-fence",
        "plan-keep-open-invalid",
        "plan-not-on-trunk",
        "plan-rows-not-closable",
        "plan-source-invalid",
        "trunk-unreadable",
        "both-sides-changed",
        "claim-lost",
        "held-claimed",
        "held-other-machine",
        "holder-fresh",
        "host-ambiguous",
        "host-change-refused",
        "host-invalid",
        "host-unknown",
        "intent-item-only",
        "intent-needs-done-when",
        "intent-owner-only",
        "intent-unknown",
        "item-pinned",
        "presence-unavailable",
    ];
    let mut contract: Vec<String> = contract_refusals()
        .iter()
        .filter(|r| r["passThrough"] != json!(true))
        .filter(|r| !DOOR_OWNED.contains(&r["code"].as_str().unwrap()))
        .map(|r| r["code"].as_str().unwrap().to_string())
        .collect();
    let mut ours: Vec<String> = code::ALL.iter().map(|c| c.to_string()).collect();
    contract.sort();
    ours.sort();
    assert_eq!(ours, contract);
}

#[test]
fn every_refusal_the_crate_builds_carries_exactly_the_fields_its_contract_row_lists() {
    use crate::model::support::facts_of;
    use fgos_work_item::model::artifact::{
        check_artifact_status, check_claim_fact_path, WritePath,
    };
    use fgos_work_item::model::checks::*;
    use fgos_work_item::model::stage::{derive_stage, reject_hand_written, StageDecl, StageInput};
    use fgos_work_item::model::value::{check_value_facts, ValueFacts};
    use fgos_work_item::model::view::View;
    use fgos_work_item::DomainSpec;

    struct NoDomain;
    impl fgos_work_item::Registry for NoDomain {
        fn domain(&self, _: &str) -> Option<DomainSpec> {
            None
        }
    }
    struct Coding;
    impl fgos_work_item::Registry for Coding {
        fn domain(&self, _: &str) -> Option<DomainSpec> {
            Some(DomainSpec {
                work_types: vec!["bug".into()],
                ..DomainSpec::default()
            })
        }
    }
    let view = View::fold(crate::model::support::sequenced(vec![
        crate::model::support::created("p-aaaaaaaa", "todo"),
        crate::model::support::created("p-bbbbbbbb", "todo"),
        crate::model::support::link("p-aaaaaaaa", "dependsOn", "p-bbbbbbbb", "", "k1"),
    ]));
    let layer = DomainSpec {
        work_types: vec!["feature".into()],
        ..DomainSpec::default()
    };
    let stage_input = StageInput {
        step: Some("nope"),
        ..StageInput::default()
    };
    let produced = [
        check_base_version(&view, "p-aaaaaaaa", "").unwrap_err(),
        check_idempotency(&view, "p-aaaaaaaa", "k1").unwrap_err(),
        check_artifact_status(&view, "plan:a", "parked", None, None).unwrap_err(),
        check_artifact_status(&view, "plan:a#phase-1", "parked", Some("why"), Some("lead"))
            .unwrap_err(),
        check_item_exists(&view, "p-gone").unwrap_err(),
        layer.check_layer_c("feature", "x", "todo").unwrap_err(),
        derive_stage(&[StageDecl::new("execute", &["go"])], &stage_input).unwrap_err(),
        check_link(&view, "p-bbbbbbbb", "dependsOn", "p-aaaaaaaa").unwrap_err(),
        check_accept(&view, "p-aaaaaaaa", "waitsFor", "p-bbbbbbbb").unwrap_err(),
        reject_hand_written(Some("plan")).unwrap_err(),
        check_claim_fact_path("plan:a", "lead", WritePath::Other).unwrap_err(),
        check_classification(&NoDomain, "x", "bug", None).unwrap_err(),
        check_classification(&Coding, "coding", "epic", None).unwrap_err(),
        check_classification(&Coding, "coding", "bug", Some("clarify")).unwrap_err(),
        check_goal_target(&view, "p-aaaaaaaa").unwrap_err(),
        check_strategic_theme("GZ", &["GA".to_string()]).unwrap_err(),
        check_value_facts("p-a", "goal", None, &ValueFacts::default()).unwrap_err(),
        check_value_facts("p-a", "feature", None, &facts_of("tier", "x", "why")).unwrap_err(),
        check_value_facts("p-a", "feature", None, &facts_of("tier", "dod", " ")).unwrap_err(),
        check_value_facts(
            "p-a",
            "feature",
            None,
            &ValueFacts {
                done_when_facet: Some(Some("f".into())),
                ..ValueFacts::default()
            },
        )
        .unwrap_err(),
    ];
    let rows = contract_refusals();
    let mut seen = std::collections::BTreeSet::new();
    for refusal in &produced {
        let row = rows
            .iter()
            .find(|r| r["code"] == json!(refusal.code))
            .unwrap_or_else(|| panic!("{} is not in the contract", refusal.code));
        let mut want: Vec<&str> = row["carries"]
            .as_array()
            .map(|a| a.iter().map(|f| f.as_str().unwrap()).collect())
            .unwrap_or_default();
        let mut got: Vec<&str> = refusal.carries.keys().map(String::as_str).collect();
        want.sort();
        got.sort();
        assert_eq!(got, want, "fields of {}", refusal.code);
        seen.insert(refusal.code.clone());
    }
    // `writer-unresolved` is the door's refusal (no identity session); the crate holds only its code.
    for c in code::ALL {
        assert!(
            c == code::WRITER_UNRESOLVED || seen.contains(c),
            "{c} not built above"
        );
    }
}

#[test]
fn every_intent_word_reaches_a_root_stage() {
    let v = vocabulary();
    let reached: Vec<(&str, &str)> = v
        .intents
        .iter()
        .map(|(word, stage)| (word.as_str(), stage.as_str()))
        .collect();
    assert_eq!(
        reached,
        [
            ("discuss", "shape"),
            ("investigate", "discover"),
            ("plan", "plan")
        ]
    );
    assert!(reached.iter().all(|(_, s)| v.stage_index(s).is_some()));
}

#[test]
fn a_facts_event_with_an_intent_is_read_by_the_event_shape_without_the_field() {
    // The shape a release older than the field reads a facts event by.
    #[derive(serde::Deserialize)]
    struct Before {
        id: String,
        title: Option<String>,
        #[serde(flatten)]
        envelope: fgos_work_item::model::event::Envelope,
    }
    let doc = json!({"kind": "work-item.facts-set", "id": "p-aaaaaaaa", "intent": {"word": "discuss", "by": "owner"},
                     "writer": {"handle": "a", "machine": "m"}, "baseVersion": "", "idempotencyKey": "k",
                     "at": "2026-12-10T00:00:00Z"});
    let read: Before = serde_json::from_value(doc.clone()).unwrap();
    assert_eq!((read.id.as_str(), read.title), ("p-aaaaaaaa", None));
    assert_eq!(read.envelope.idempotency_key, "k");
    let event: Event = serde_json::from_value(doc.clone()).unwrap();
    assert_eq!(serde_json::to_value(&event).unwrap(), doc, "round trip");
}

#[test]
fn every_event_kind_of_the_events_contract_has_a_variant_that_round_trips() {
    let writer = json!({"handle": "a", "machine": "m"});
    let env = |mut v: Value| {
        let o = v.as_object_mut().unwrap();
        o.insert("writer".into(), writer.clone());
        o.insert("baseVersion".into(), json!(""));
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
        json!({"kind": "work-item.artifact-claim-set", "ref": "plan:a", "holder": "lead", "host": "box-1",
               "epoch": 1, "claimId": "0123456789012345678901234567890123456789"}),
        json!({"kind": "work-item.artifact-claim-released", "ref": "plan:a", "holder": "lead", "host": "box-1"}),
        json!({"kind": "work-item.artifact-host-set", "ref": "plan:a", "host": "box-1", "preferHost": null}),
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

//! The ledger fold, the case projection and the scheduling records replay the answers the Node fold gave
//! (`packages/workflow/contracts/projection/fold.v1.json`, recorded while the Workflow tests ran), and the read side
//! of a case on disk (ledger faults, status, records, bindings) is proved on real ledgers.

use std::path::{Path, PathBuf};

use fgos_workflow::bindings::inspect_case_bindings;
use fgos_workflow::ledger::{project_workflow_state, read_events};
use fgos_workflow::projection::{
    guide_of_events, project_case, read_case_projection, CaseRead, CurrentDigests,
};
use fgos_workflow::records::{records_of_case, workflow_records};
use fgos_workflow::status::status_workflow;
use serde_json::{json, Map, Value};

fn vectors() -> Value {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/projection/fold.v1.json");
    serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
}

/// Put the shared objects back where the recording named them.
fn inflate(value: &mut Value, shared: &[Value]) {
    match value {
        Value::Object(map) => {
            for marker in ["$workflow", "$guide", "$shared"] {
                if map.len() == 1 {
                    if let Some(n) = map.get(marker).and_then(Value::as_u64) {
                        *value = shared[n as usize].clone();
                        return;
                    }
                }
            }
            for v in map.values_mut() {
                inflate(v, shared);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| inflate(v, shared)),
        _ => {}
    }
}

fn digests_of(value: &Value) -> CurrentDigests {
    value
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| (k.clone(), v.as_str().map(str::to_string)))
        .collect()
}

#[test]
fn every_recorded_fold_projection_and_record_set_is_given_again() {
    let mut all = vectors();
    let shared = all["shared"].as_array().unwrap().clone();
    let mut count = 0;
    for vector in all["vectors"].as_array_mut().unwrap() {
        inflate(vector, &shared);
        let events: Vec<Value> = vector["events"].as_array().unwrap().clone();
        let mut state = project_workflow_state(&events);
        let guide = guide_of_events(&events);
        match vector["kind"].as_str().unwrap() {
            "projection" => {
                let projection = project_case(
                    &events,
                    &digests_of(&vector["currentDigests"]),
                    &state,
                    &guide,
                );
                let mut got = projection.clone();
                if vector["projection"].get("guide").is_none() {
                    got.as_object_mut().unwrap().shift_remove("guide");
                }
                assert_eq!(got, vector["projection"], "projection of vector {count}");
                state.as_object_mut().unwrap().shift_remove("workflow");
                assert_eq!(state, vector["state"], "state of vector {count}");
            }
            "records" => {
                let projection = project_case(
                    &events,
                    &digests_of(&vector["currentDigests"]),
                    &state,
                    &guide,
                );
                let read = CaseRead {
                    events,
                    state,
                    projection,
                };
                assert_eq!(
                    Value::Array(records_of_case(&read)),
                    vector["records"],
                    "records of vector {count}"
                );
            }
            other => panic!("unknown vector kind {other}"),
        }
        count += 1;
    }
    assert!(count > 100, "the recording holds {count} vectors");
}

// ---- the read side on disk ----

struct Project {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

fn project() -> Project {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    Project { _dir: dir, root }
}

fn run_dir(root: &Path, id: &str) -> PathBuf {
    root.join(".fgos/workflow-runs").join(id)
}

fn write_ledger(root: &Path, id: &str, events: &[Value], tail: &str) {
    let dir = run_dir(root, id);
    std::fs::create_dir_all(&dir).unwrap();
    let mut text = String::new();
    for (i, e) in events.iter().enumerate() {
        let mut line = Map::new();
        line.insert("seq".into(), json!(i + 1));
        line.insert("ts".into(), json!("2026-01-01T00:00:00.000Z"));
        line.insert("type".into(), e["type"].clone());
        line.insert("payload".into(), e["payload"].clone());
        text.push_str(&serde_json::to_string(&Value::Object(line)).unwrap());
        text.push('\n');
    }
    text.push_str(tail);
    std::fs::write(dir.join("events.jsonl"), text).unwrap();
}

fn conductor(id: &str) -> Vec<Value> {
    let guide = json!({
        "kind": "guide",
        "milestones": [{ "id": "request-received" }, { "id": "plan-ready" }],
        "activities": [
            { "id": "left", "entry": ["request-received"], "produces": ["plan-ready"], "effects": "none", "unit": { "capability": "review" } }
        ],
        "decisions": [], "must": [], "closure": []
    });
    vec![
        json!({ "type": "workflow.start", "payload": { "workflowRunId": id, "workflowId": "t", "workflow": { "id": "t", "steps": [], "guide": guide } } }),
        json!({ "type": "case.opened", "payload": { "kind": "guide", "requestDigest": "sha256:r", "frame": { "dispatches": 4 } } }),
    ]
}

#[test]
fn a_ledger_that_ends_without_its_newline_or_skips_a_seq_is_refused_by_name() {
    let p = project();
    write_ledger(&p.root, "wf-a", &conductor("wf-a"), "{\"seq\":3");
    let err = read_events(&p.root, "wf-a", true).unwrap_err();
    assert_eq!(err.code, "workflow-ledger-unterminated");
    write_ledger(
        &p.root,
        "wf-b",
        &conductor("wf-b"),
        "{\"seq\":9,\"type\":\"x\"}\n",
    );
    let err = read_events(&p.root, "wf-b", false).unwrap_err();
    assert_eq!(err.code, "workflow-ledger-corrupt");
    assert!(
        err.message
            .contains("at line 3: expected an event with seq 3"),
        "{}",
        err.message
    );
    assert_eq!(
        read_events(&p.root, "wf-none", false).unwrap(),
        Vec::<Value>::new()
    );
    assert_eq!(
        read_events(&p.root, "../x", false).unwrap_err().code,
        "invalid-case-id"
    );
}

#[test]
fn records_list_each_open_activity_and_name_a_closed_case_once() {
    let p = project();
    assert_eq!(
        workflow_records(&p.root, None).unwrap(),
        json!({ "records": [], "closedItems": [] })
    );
    write_ledger(&p.root, "wf-open", &conductor("wf-open"), "");
    let mut closed = conductor("wf-closed");
    closed.push(
        json!({ "type": "case.closed", "payload": { "closedAt": "2026-01-02T00:00:00.000Z" } }),
    );
    write_ledger(&p.root, "wf-closed", &closed, "");
    assert_eq!(
        workflow_records(&p.root, None).unwrap(),
        json!({
            "records": [{ "item": "wf-open", "step": "left", "hold": "case-driver:conductor" }],
            "closedItems": ["wf-closed"],
        })
    );
    write_ledger(&p.root, "wf-torn", &conductor("wf-torn"), "{");
    let err = workflow_records(&p.root, None).unwrap_err();
    assert!(err.0.contains("without its newline"), "{err}");
}

/// A Playbook run of one step `one`, its unit's template binding a capability, followed by `after`.
fn playbook(after: &[(&str, Value)]) -> Vec<Value> {
    let steps =
        json!([{ "id": "one", "units": [{ "id": "u", "template": { "capability": "review" } }] }]);
    let mut events = vec![
        json!({ "type": "workflow.start", "payload": { "workflowRunId": "wf-r", "workflowId": "t", "workflow": { "id": "t", "steps": steps } } }),
    ];
    events.extend(
        after
            .iter()
            .map(|(kind, payload)| json!({ "type": kind, "payload": payload })),
    );
    events
}

/// The records of a project whose only case is `events`.
fn records_of(events: &[Value]) -> Value {
    let p = project();
    write_ledger(&p.root, "wf-r", events, "");
    workflow_records(&p.root, None).unwrap()["records"].clone()
}

// No existing proof: the conductor ledger of the other records test has only a step that binds a capability.
#[test]
fn a_conductor_step_is_held_for_its_conductor_whether_or_not_it_binds_a_capability() {
    let mut events = conductor("wf-r");
    events[0]["payload"]["workflow"]["guide"]["activities"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "bare", "entry": ["request-received"], "produces": ["plan-ready"], "effects": "none", "unit": { "role": "lead" } }));
    assert_eq!(
        records_of(&events),
        json!([
            { "item": "wf-r", "step": "left", "hold": "case-driver:conductor" },
            { "item": "wf-r", "step": "bare", "hold": "case-driver:conductor" },
        ])
    );
}

// No existing proof: the recorded vectors and the other records tests never ask who may start a Playbook step.
#[test]
fn an_open_playbook_step_is_held_for_its_proposer_though_its_unit_binds_a_capability() {
    assert_eq!(
        records_of(&playbook(&[])),
        json!([{ "item": "wf-r", "step": "one", "hold": "case-driver:proposer" }])
    );
}

// No existing proof: no records test has a ledger that ends in `workflow.fail`, or resumes one.
#[test]
fn a_failed_case_holds_its_step_with_the_outcome_until_a_resume_returns_it_to_the_proposer() {
    let mut after = vec![
        ("step.fail", json!({ "stepId": "one", "outcome": "fail" })),
        ("workflow.fail", json!({ "outcome": "fail" })),
    ];
    assert_eq!(
        records_of(&playbook(&after)),
        json!([{ "item": "wf-r", "step": "one", "hold": "case-failed:fail" }])
    );
    after.push(("step.start", json!({ "stepId": "one" })));
    assert_eq!(
        records_of(&playbook(&after)),
        json!([{ "item": "wf-r", "step": "one", "hold": "case-driver:proposer" }])
    );
}

// No existing proof: no records test sets a hold beside what a step waits on or how it ended.
#[test]
fn a_held_step_keeps_what_it_waits_on_and_a_finished_step_keeps_only_its_outcome() {
    let asked = playbook(&[(
        "gate.park",
        json!({ "stepId": "one", "question": "Ship it?", "questionId": "q-abc1" }),
    )]);
    assert_eq!(
        records_of(&asked),
        json!([{ "item": "wf-r", "step": "one", "hold": "case-driver:proposer", "waitingOn": { "kind": "person", "ref": "q-abc1" } }])
    );
    let running = playbook(&[(
        "reservation",
        json!({ "reservationId": "r1", "activity": "one", "unitRunId": "unit-run-1" }),
    )]);
    assert_eq!(
        records_of(&running),
        json!([{ "item": "wf-r", "step": "one", "hold": "case-driver:proposer", "waitingOn": { "kind": "actor", "ref": "unit-run-1" } }])
    );
    let finished = playbook(&[("step.complete", json!({ "stepId": "one" }))]);
    assert_eq!(
        records_of(&finished),
        json!([{ "item": "wf-r", "step": "one", "outcome": "done" }])
    );
}

// No existing proof: the gate test below reads the owner questions, never the scheduling record of a prose gate.
#[test]
fn a_prose_gate_has_no_need_and_no_hold_unless_its_case_failed() {
    let mut after = vec![(
        "gate.park",
        json!({ "stepId": "one", "question": "Ship it?" }),
    )];
    assert_eq!(
        records_of(&playbook(&after)),
        json!([{ "item": "wf-r", "step": "one" }])
    );
    after.push(("step.fail", json!({ "stepId": "one", "outcome": "fail" })));
    after.push(("workflow.fail", json!({ "outcome": "fail" })));
    assert_eq!(
        records_of(&playbook(&after)),
        json!([{ "item": "wf-r", "step": "one", "hold": "case-failed:fail" }])
    );
    after.push(("step.start", json!({ "stepId": "one" })));
    assert_eq!(
        records_of(&playbook(&after)),
        json!([{ "item": "wf-r", "step": "one" }])
    );
}

#[test]
fn status_carries_the_case_block_the_advance_report_and_the_bindings_judgment() {
    let p = project();
    write_ledger(&p.root, "wf-s", &conductor("wf-s"), "");
    let status = status_workflow(&p.root, "wf-s", 0).unwrap();
    assert_eq!(status["case"]["kind"], "conductor");
    assert_eq!(
        status["case"]["milestones"]["request-received"]["state"],
        "achieved"
    );
    assert_eq!(status["case"]["eligible"], json!(["left"]));
    assert_eq!(status["advance"]["running"], false);
    assert_eq!(status["advance"]["pid"], Value::Null);
    assert!(status["advance"]["logPath"]
        .as_str()
        .unwrap()
        .ends_with("advance.log"));
    assert_eq!(
        status["bindingsJudgment"],
        json!({ "sound": true, "problems": [] })
    );
    assert_eq!(status["seatProviders"], json!([]));
    let keys: Vec<&String> = status["case"]["routes"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(keys, ["points", "unlisted"]);
    let missing = status_workflow(&p.root, "wf-missing", 0).unwrap_err();
    assert_eq!(
        (missing.code, missing.message.as_str()),
        ("case-not-found", "Workflow run \"wf-missing\" not found")
    );
}

#[test]
fn a_playbook_run_left_running_without_a_holder_is_hinted_to_resume() {
    let p = project();
    let events = vec![
        json!({ "type": "workflow.start", "payload": { "workflowRunId": "wf-p", "workflowId": "t", "workflow": { "id": "t", "steps": [{ "id": "one", "units": [] }] } } }),
    ];
    write_ledger(&p.root, "wf-p", &events, "");
    let later =
        fgos_host_runtime::civil_time::parse_rfc3339_millis("2026-01-01T00:01:00.000Z").unwrap();
    let status = status_workflow(&p.root, "wf-p", later).unwrap();
    assert_eq!(status["case"]["kind"], "playbook");
    assert!(status["advance"]["hint"]
        .as_str()
        .unwrap()
        .ends_with("fgos workflow resume wf-p"));
    let fresh = status_workflow(&p.root, "wf-p", later - 59_000).unwrap();
    assert!(fresh["advance"].get("hint").is_none());
}

#[test]
fn a_binding_record_its_ledger_does_not_hold_and_a_bound_case_without_record_are_named() {
    let p = project();
    let mut events = conductor("wf-b");
    events.push(json!({ "type": "binding", "payload": { "caseId": "wf-b", "generation": 1, "key": "k1", "worktreeRoot": "/w/one", "state": "bound" } }));
    write_ledger(&p.root, "wf-b", &events, "");
    let dir = p.root.join(".fgos/workflow-runs/.bindings");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("k2.json"),
        r#"{"state":"committed","caseId":"wf-b","generation":2,"key":"k2"}"#,
    )
    .unwrap();
    std::fs::write(dir.join("k3.json"), "{").unwrap();
    let found = inspect_case_bindings(&p.root);
    assert_eq!(found.records, 2);
    assert!(found
        .problems
        .contains(&"record k3 does not parse (binding-unsettled)".to_string()));
    assert!(found.problems.contains(
        &"record k2 names case wf-b generation 2, which its ledger does not show as bound"
            .to_string()
    ));
    assert!(found.problems.contains(&"case wf-b is bound to /w/one on its ledger but has no record; fgos workflow resume wf-b rebuilds it".to_string()));
    let status = status_workflow(&p.root, "wf-b", 0).unwrap();
    assert_eq!(status["bindingsJudgment"]["sound"], false);
    let read: CaseRead = read_case_projection(&p.root, "wf-b", false).unwrap();
    assert_eq!(read.projection["bindings"].as_array().unwrap().len(), 1);
}

#[test]
fn an_open_gate_of_a_parked_case_and_an_unreadable_case_wait_for_the_owner_and_reading_writes_nothing(
) {
    use fgos_workflow::records::open_gate_questions;
    let p = project();
    let events = vec![
        json!({ "type": "workflow.start", "payload": { "workflowRunId": "wf-g", "workflowId": "gated", "workflow": { "id": "gated", "steps": [{ "id": "approve", "units": [], "gate": { "mode": "consent", "question": "Ship it?" } }] } } }),
        json!({ "type": "gate.park", "payload": { "stepId": "approve", "question": "Ship it?" } }),
    ];
    write_ledger(&p.root, "wf-g", &events, "");
    write_ledger(&p.root, "wf-u", &[], "{not json\n");
    let files = |root: &Path| {
        let mut all: Vec<PathBuf> = walk(root);
        all.sort();
        all
    };
    let before = files(&p.root);
    let gates = open_gate_questions(&p.root);
    assert_eq!(files(&p.root), before, "reading writes nothing");
    assert_eq!(
        gates[0],
        json!({ "ref": "workflow:wf-g#approve", "question": "Ship it?", "answerDoor": "fgos workflow answer wf-g --step approve --answer \"<answer>\"" })
    );
    assert_eq!(gates[1]["ref"], "workflow:wf-u");
    assert!(gates[1]["question"]
        .as_str()
        .unwrap()
        .starts_with("unreadable workflow case: "));
    assert!(gates[1]["question"].as_str().unwrap().contains("corrupt"));
    assert_eq!(gates[1]["answerDoor"], "fgos workflow status wf-u");
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk(&path));
        }
        out.push(path);
    }
    out
}

#[test]
fn seat_providers_list_who_ran_each_seat_the_account_it_was_pinned_to_and_where_a_failover_moved_it_from(
) {
    use fgos_workflow::status::seat_providers;
    let state = json!({ "steps": { "s1": { "units": { "u1": { "results": [
        { "seat": "member-1", "role": "producer", "round": 1, "outcome": "pass", "binding": { "executor": "claude-herdr", "invocation": "i1", "family": "claude", "model": "sonnet", "persona": "p" } },
        { "seat": "member-2", "role": "producer", "round": 1, "outcome": "pass", "binding": { "executor": "glm", "invocation": "i2", "family": "z-ai", "model": "glm", "persona": "q", "provenance": { "fallbackFrom": { "executor": "xai", "kind": "next-candidate", "reason": "provider-limit" } } } },
        // A result written before Seat Binding handed the family up keeps the one its run policy named.
        { "seat": "member-3", "role": "producer", "round": 1, "outcome": "pass", "binding": { "executor": "old", "model": "glm-5" }, "runResult": { "policy": { "providerModel": "z-ai" } } },
        { "seat": "pinned", "binding": { "executor": "a", "account": { "pool": "openai", "id": "work" } } },
        { "seat": "skipped", "binding": { "executor": "b", "provenance": { "account": { "value": null, "skipped": { "reason": "account-pin-other-pool" } } } } },
        // A result written before seats existed carries only the name it was keyed by, which is its seat.
        { "role": "panelist-1", "round": 1, "outcome": "pass" }
    ] } } } } });
    let rows = seat_providers(&state);
    assert_eq!(rows.len(), 6);
    assert_eq!(
        rows[0],
        json!({ "step": "s1", "unit": "u1", "seat": "member-1", "role": "producer", "round": 1, "persona": "p", "executor": "claude-herdr", "invocation": "i1", "family": "claude", "model": "sonnet", "outcome": "pass", "account": null, "movedFrom": null })
    );
    assert_eq!(
        rows[1]["movedFrom"],
        json!({ "executor": "xai", "kind": "next-candidate", "reason": "provider-limit" })
    );
    assert_eq!(rows[2]["family"], "z-ai");
    let accounts: Vec<&Value> = rows[2..5].iter().map(|r| &r["account"]).collect();
    assert_eq!(
        accounts,
        [
            &Value::Null,
            &json!("openai/work"),
            &json!("account-pin-other-pool")
        ]
    );
    assert_eq!(rows[5]["seat"], "panelist-1");
    assert_eq!(rows[5]["family"], Value::Null);
    assert_eq!(seat_providers(&json!({})), Vec::<Value>::new());
}

// ---- the seam: one item's next workflow from the route table (DB3, DB5) -------------------------------------------

mod seam {
    use std::path::PathBuf;

    use fgos_workflow::definition::{route_table, workflow_catalog, CatalogEntry};
    use fgos_workflow::records::{
        choice_of_item, phase_of, Intent, ItemFacts, Next, NEXT_WORKFLOW,
    };

    /// The record the seam makes for an item, `None` for none (stopped or nothing to choose).
    fn records_of_item(
        facts: &ItemFacts,
        routes: &Value,
        catalog: &[CatalogEntry],
    ) -> Option<Value> {
        match fgos_workflow::records::records_of_item(facts, routes, catalog) {
            Next::Record(record) => Some(record),
            _ => None,
        }
    }
    use serde_json::{json, Value};

    fn sample() -> (Vec<CatalogEntry>, Value) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let catalog = workflow_catalog(None, &root, None).unwrap();
        let routes = route_table(&root.join("domains/sample"), &catalog).unwrap();
        (catalog, routes)
    }

    fn facts(work_type: &str, artifact: &str, status: &str, ceiling: Option<&str>) -> ItemFacts {
        ItemFacts {
            item: "x".into(),
            work_type: work_type.into(),
            artifact: artifact.into(),
            status: status.into(),
            ceiling: ceiling.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn one_route_to_a_role_run_workflow_names_its_role_and_round_cap() {
        let (catalog, routes) = sample();
        let planner = records_of_item(
            &facts("feature", "discussion", "settled", None),
            &routes,
            &catalog,
        );
        assert_eq!(
            planner,
            Some(
                json!({ "item": "x", "step": "sample/plan", "needs": { "kind": "role", "ref": "planner", "maxRounds": 1 } })
            )
        );
        let lead = records_of_item(&facts("feature", "plan", "ready", None), &routes, &catalog);
        assert_eq!(
            lead,
            Some(
                json!({ "item": "x", "step": "sample/deliver", "needs": { "kind": "role", "ref": "lead" } })
            ),
            "the lead has no round cap of its own"
        );
    }

    #[test]
    fn a_case_run_workflow_needs_its_capability_or_holds_and_several_routes_or_a_finished_hop_without_a_row_ask_for_judgement(
    ) {
        let (catalog, routes) = sample();
        let at = |artifact: &str, status: &str| {
            records_of_item(&facts("feature", artifact, status, None), &routes, &catalog)
        };
        assert_eq!(
            at("item", "init"),
            Some(json!({ "item": "x", "step": "sample/discover",
                "needs": { "kind": "capability", "ref": "sample:discover", "maxRounds": 3 } })),
            "a case runner with a round cap is started for the item"
        );
        let mut uncapped = catalog.clone();
        for entry in &mut uncapped {
            if entry.id == "sample/discover" {
                entry.workflow["runner"]
                    .as_object_mut()
                    .unwrap()
                    .remove("maxRounds");
            }
        }
        assert_eq!(
            records_of_item(&facts("feature", "item", "init", None), &routes, &uncapped),
            Some(
                json!({ "item": "x", "step": "sample/discover", "hold": "case-runner:sample/discover" })
            ),
            "a case runner with no round cap holds with the case runner named"
        );
        assert_eq!(
            at("plan", "done"),
            Some(json!({ "item": "x", "step": NEXT_WORKFLOW })),
            "retro, cleanup or none"
        );
        assert_eq!(
            at("learning", "recorded"),
            Some(json!({ "item": "x", "step": NEXT_WORKFLOW }))
        );
        let mut no_row = routes.clone();
        no_row["*"].as_object_mut().unwrap().remove("plan:ready");
        assert_eq!(
            records_of_item(&facts("feature", "plan", "ready", None), &no_row, &catalog),
            Some(json!({ "item": "x", "step": NEXT_WORKFLOW })),
            "a hop ended and no row says what comes next: judgement, never a guess"
        );
        assert_eq!(
            at("plan", "running"),
            None,
            "inside a hop nothing is chosen"
        );
    }

    #[test]
    fn a_workflow_past_the_ceiling_is_never_entered_and_makes_no_record() {
        let (catalog, routes) = sample();
        let at = |ceiling: &str| {
            records_of_item(
                &facts("feature", "discussion", "settled", Some(ceiling)),
                &routes,
                &catalog,
            )
        };
        assert_eq!(
            at("shape"),
            None,
            "sample/plan enters stage plan, past a shape ceiling"
        );
        assert_eq!(
            fgos_workflow::records::records_of_item(
                &facts("feature", "discussion", "settled", Some("shape")),
                &routes,
                &catalog
            ),
            Next::StoppedAtCeiling,
            "no error and no question: the item is shown stopped at its ceiling"
        );
        assert_eq!(
            fgos_workflow::records::records_of_item(
                &facts("feature", "discussion", "settled", Some("exploring")),
                &routes,
                &catalog
            ),
            Next::StoppedAtCeiling,
            "a ceiling recorded under the old name still holds the item back"
        );
        assert!(at("plan").is_some(), "the ceiling is inclusive");
        assert!(
            at("not-a-stage").is_some(),
            "an unknown word is not a ceiling"
        );
        assert_eq!(
            records_of_item(
                &facts("feature", "plan", "done", Some("execute")),
                &routes,
                &catalog
            ),
            None,
            "every listed route past the ceiling: nothing to choose"
        );
    }

    #[test]
    fn the_project_records_carry_each_seam_item_with_the_routers_reason_after_the_case_records() {
        use fgos_workflow::records::{workflow_records, Seam};
        let (catalog, routes) = sample();
        let tmp = tempfile::tempdir().unwrap();
        let mut capped = facts("feature", "discussion", "settled", Some("discover"));
        capped.item = "y".into();
        let items = [
            facts("feature", "plan", "ready", None),
            facts("feature", "plan", "running", None),
            capped,
        ];
        let seam = Seam {
            items: &items,
            routes: &routes,
            catalog: &catalog,
        };
        let answer = workflow_records(tmp.path(), Some(&seam)).unwrap();
        assert_eq!(
            answer,
            json!({ "records": [{ "item": "x", "step": "sample/deliver", "needs": { "kind": "role", "ref": "lead" }, "reason": "a ready plan is delivered" }], "closedItems": [], "stoppedAtCeiling": ["y"] })
        );
    }

    // Why no existing test proves it: the seam tests read what the keeper starts; this is what a head someone starts
    // directly is told it runs.
    #[test]
    fn a_direct_start_is_told_the_workflow_the_owners_intent_or_the_items_state_leads_its_head_to()
    {
        use fgos_workflow::records::{workflow_run_by, Intent};
        let (catalog, routes) = coding();
        let run_by = |f: &ItemFacts, persona: &str| {
            workflow_run_by(f, &routes, &catalog, persona).map(str::to_owned)
        };
        let row = |word: Option<&str>, by_owner: bool| ItemFacts {
            item: "p".into(),
            artifact: "item".into(),
            status: "init".into(),
            intent: word.map(|word| Intent {
                word: word.into(),
                by_owner,
            }),
            ..ItemFacts::default()
        };
        assert_eq!(run_by(&row(None, false), "planner"), None);
        assert_eq!(run_by(&row(None, false), "shaper"), None);
        assert_eq!(
            run_by(&row(Some("discuss"), true), "shaper"),
            Some("coding/shape".to_owned())
        );
        assert_eq!(run_by(&row(Some("discuss"), true), "planner"), None);
        assert_eq!(run_by(&row(Some("discuss"), false), "shaper"), None);
        assert_eq!(
            run_by(&row(Some("plan"), true), "planner"),
            Some("coding/plan".to_owned())
        );
        let unready = ItemFacts {
            missing_input: Some("no heading".into()),
            ..row(Some("plan"), true)
        };
        assert_eq!(run_by(&unready, "planner"), None);
        let capped = ItemFacts {
            ceiling: Some("discover".into()),
            ..row(Some("plan"), true)
        };
        assert_eq!(run_by(&capped, "planner"), None);
    }

    /// The coding domain's route table and workflows, compiled from their sources into a scratch root.
    fn coding() -> (Vec<CatalogEntry>, Value) {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../domains/coding");
        let root = tempfile::tempdir().unwrap();
        let domain = root.path().join("domains/coding");
        std::fs::create_dir_all(domain.join("workflows")).unwrap();
        std::fs::copy(repo.join("registry.yaml"), domain.join("registry.yaml")).unwrap();
        for file in std::fs::read_dir(repo.join("workflows")).unwrap() {
            let file = file.unwrap();
            let to = domain.join("workflows").join(file.file_name());
            std::fs::copy(file.path(), to).unwrap();
        }
        fgos_workflow::definition::compile::compile_fixture(root.path()).unwrap();
        let catalog = workflow_catalog(None, root.path(), None).unwrap();
        let routes = route_table(&domain, &catalog).unwrap();
        (catalog, routes)
    }

    fn wanted(work_type: &str, at: &str, word: &str, by_owner: bool) -> ItemFacts {
        let (artifact, status) = at.split_once(':').unwrap();
        ItemFacts {
            intent: Some(Intent {
                word: word.into(),
                by_owner,
            }),
            ..facts(work_type, artifact, status, None)
        }
    }

    fn head(step: &str, role: &str) -> Option<Value> {
        Some(json!({ "item": "x", "step": step, "needs":
            { "kind": "role", "ref": role, "maxRounds": 1 } }))
    }

    #[test]
    fn with_no_intent_every_row_of_the_coding_route_table_answers_as_before() {
        let (catalog, routes) = coding();
        let case = |step: &str, role: &str| {
            Some(json!({ "item": "x", "step": step, "needs":
                { "kind": "capability", "ref": role, "maxRounds": 3 } }))
        };
        let judgement = Some(json!({ "item": "x", "step": NEXT_WORKFLOW }));
        for (work_type, at, want) in [
            (
                "feature",
                "item:init",
                case("coding/discover", "coding:discover"),
            ),
            (
                "bug",
                "item:init",
                case("coding/investigate", "coding:investigate"),
            ),
            ("feature", "discussion:open", head("coding/shape", "shaper")),
            (
                "feature",
                "discussion:settled",
                head("coding/plan", "planner"),
            ),
            (
                "feature",
                "plan:ready",
                Some(
                    json!({ "item": "x", "step": "coding/deliver", "needs": { "kind": "role", "ref": "lead" } }),
                ),
            ),
            (
                "fast",
                "plan:ready",
                Some(
                    json!({ "item": "x", "step": "coding/fix-fast", "needs": { "kind": "role", "ref": "lead" } }),
                ),
            ),
            ("feature", "plan:done", judgement.clone()),
            ("feature", "learning:recorded", judgement),
        ] {
            let (artifact, status) = at.split_once(':').unwrap();
            let got = records_of_item(&facts(work_type, artifact, status, None), &routes, &catalog);
            assert_eq!(got, want, "{work_type} at {at}");
        }
    }

    #[test]
    fn the_owners_intent_names_the_workflow_and_nobody_elses_does() {
        let (catalog, routes) = coding();
        let chosen = |facts: &ItemFacts| records_of_item(facts, &routes, &catalog);
        for work_type in ["feature", "bug"] {
            assert_eq!(
                chosen(&wanted(work_type, "item:init", "discuss", true)),
                head("coding/shape", "shaper"),
                "{work_type}"
            );
        }
        assert_eq!(
            chosen(&wanted("feature", "item:init", "discuss", false)).unwrap()["step"],
            json!("coding/discover")
        );
        assert_eq!(
            chosen(&wanted("feature", "item:init", "plan", true)),
            head("coding/plan", "planner")
        );
        assert_eq!(
            chosen(&wanted("feature", "discussion:open", "plan", true)),
            head("coding/shape", "shaper"),
            "a state with no intent row takes its route row"
        );
        assert_eq!(
            chosen(&wanted("feature", "item:init", "sing", true)),
            Some(json!({ "item": "x", "step": NEXT_WORKFLOW })),
            "a word the row lacks is never guessed"
        );
        let read = phase_of(
            &wanted("feature", "item:init", "discuss", true),
            &routes,
            &catalog,
        );
        assert_eq!(read.phase.as_deref(), Some("coding/shape"));
    }

    #[test]
    fn the_fences_stop_the_owners_intent_and_say_why_beside_the_record() {
        let (catalog, routes) = coding();
        let mut capped = wanted("feature", "item:init", "plan", true);
        capped.ceiling = Some("shape".into());
        let choice = choice_of_item(&capped, &routes, &catalog);
        assert_eq!(choice.next, Next::StoppedAtCeiling);
        assert!(choice.reason.unwrap().contains("past the ceiling"));

        let mut unready = wanted("feature", "item:init", "plan", true);
        unready.missing_input = Some("the row has no Done when".into());
        let choice = choice_of_item(&unready, &routes, &catalog);
        assert_eq!(
            choice.next,
            Next::Record(json!({ "item": "x", "step": NEXT_WORKFLOW }))
        );
        assert_eq!(choice.reason.as_deref(), Some("the row has no Done when"));
    }

    #[test]
    fn new_items_an_output_puts_out_are_never_chained_into_and_a_bug_row_wins_over_any() {
        let (catalog, mut routes) = sample();
        assert_eq!(
            records_of_item(
                &facts("feature", "items", "discoveredFrom", None),
                &routes,
                &catalog
            ),
            None
        );
        routes["bug"]["discussion:settled"] = json!({ "should": ["sample/shape"], "reason": "r", "mayInstead": [], "listedRoutesOnly": false });
        assert_eq!(
            records_of_item(
                &facts("bug", "discussion", "settled", None),
                &routes,
                &catalog
            )
            .unwrap()["step"],
            json!("sample/shape")
        );
        assert_eq!(
            records_of_item(
                &facts("feature", "discussion", "settled", None),
                &routes,
                &catalog
            )
            .unwrap()["step"],
            json!("sample/plan")
        );
    }

    #[test]
    fn the_phase_read_answers_each_phase_of_two_unlike_chains_with_its_person_its_distance_and_what_follows(
    ) {
        use fgos_workflow::records::Person;
        let (catalog, routes) = sample();
        type Seen<'a> = (Option<&'a str>, Option<Person>, usize, &'a [&'a str], bool);
        let check = |work_type: &str, at: &str, ceiling: Option<&str>, want: Seen| {
            let (artifact, status) = at.split_once(':').unwrap();
            let read = phase_of(
                &facts(work_type, artifact, status, ceiling),
                &routes,
                &catalog,
            );
            let next: Vec<&str> = read.next.iter().map(String::as_str).collect();
            assert_eq!(
                (
                    read.phase.as_deref(),
                    read.person,
                    read.hops,
                    next.as_slice(),
                    read.to_person
                ),
                want,
                "{work_type} at {at}"
            );
            assert_eq!(read.runner.is_some(), read.phase.is_some(), "{at}");
        };
        let during = Some(Person::During);
        let after = Some(Person::After);
        #[rustfmt::skip]
        let rows: &[(&str, &str, Seen)] = &[
            // The first chain. No workflow of it says it needs a person.
            ("feature", "item:init", (Some("sample/discover"), None, 5, &["sample/plan", "sample/shape"], false)),
            ("feature", "discussion:open", (Some("sample/shape"), None, 4, &["sample/plan"], false)),
            ("feature", "discussion:settled", (Some("sample/plan"), None, 3, &["sample/deliver"], false)),
            ("feature", "plan:ready", (Some("sample/deliver"), None, 2, &["sample/retro", "sample/cleanup"], false)),
            // The second, five phases long.
            ("feature", "request:new", (Some("sample/brief"), during, 5, &["sample/draft"], false)),
            ("feature", "brief:agreed", (Some("sample/draft"), None, 4, &["sample/check"], false)),
            ("feature", "copy:drafted", (Some("sample/check"), None, 3, &["sample/edit"], true)),
            ("feature", "copy:checked", (Some("sample/edit"), during, 2, &["sample/publish"], false)),
            ("feature", "copy:final", (Some("sample/publish"), after, 1, &[], true)),
            // A work type's own row skips a phase, so the draft before it is nearer the end and goes to a person.
            ("notice", "brief:agreed", (Some("sample/draft"), None, 3, &["sample/edit"], true)),
            ("notice", "copy:drafted", (Some("sample/edit"), during, 2, &["sample/publish"], false)),
            // Left to judgement: no phase, and the listed routes are what it may be sent into.
            ("feature", "plan:done", (None, None, 0, &["sample/retro", "sample/cleanup"], false)),
            // Inside a phase there is nothing to read.
            ("feature", "plan:running", (None, None, 0, &[], false)),
        ];
        for (work_type, at, want) in rows {
            check(work_type, at, None, *want);
        }
        check(
            "feature",
            "discussion:settled",
            Some("shape"),
            (None, None, 0, &[], false),
        );
        check(
            "feature",
            "discussion:settled",
            Some("plan"),
            (Some("sample/plan"), None, 1, &[], false),
        );
    }
}

// Owns the work-type variant of a decision: which activity the engine says is next for a case of that work type.
#[test]
fn a_case_of_a_work_type_reads_the_variant_of_a_decision_and_any_other_case_the_row_itself() {
    let guide = json!({
        "milestones": [{ "id": "asked" }],
        "activities": [
            { "id": "draft", "entry": ["asked"], "produces": [] },
            { "id": "measure", "entry": ["asked"], "produces": [] }
        ],
        "decisions": [{
            "at": "asked", "should": ["draft"], "reason": "a draft first", "mayInstead": [],
            "variants": { "survey": { "should": ["measure"], "reason": "numbers first", "mayInstead": ["draft"] } }
        }]
    });
    let next = |work_type: Option<&str>| {
        let mut start = json!({ "workflow": { "id": "t/sample", "steps": [], "guide": guide } });
        if let Some(work_type) = work_type {
            start["workType"] = json!(work_type);
        }
        let events = [json!({ "seq": 1, "type": "workflow.start", "payload": start })];
        let read = project_case(&events, &Default::default(), &json!({}), &guide);
        let point = &read["routePoints"][0];
        (
            point["should"].clone(),
            point["mayInstead"].clone(),
            point["reason"].clone(),
        )
    };
    let row = (json!(["draft"]), json!([]), json!("a draft first"));
    assert_eq!(next(None), row);
    assert_eq!(next(Some("chore")), row);
    assert_eq!(
        next(Some("survey")),
        (json!(["measure"]), json!(["draft"]), json!("numbers first"))
    );
}

/// The lead's answer to a worker's wrong brief is not a gate answer: it consents to nothing and reaches no
/// milestone, while the next answer of the step's own gate still does.
#[test]
fn an_answer_to_a_wrong_brief_reaches_no_milestone() {
    let guide = json!({ "milestones": [{ "id": "built" }],
        "activities": [{ "id": "s", "produces": ["built"] }] });
    let reached = |park: serde_json::Value| {
        let events = [
            json!({ "seq": 1, "type": "gate.park", "payload": park }),
            json!({ "seq": 2, "type": "gate.answer",
                "payload": { "stepId": "s", "answer": "a", "approved": false, "mode": "input" } }),
        ];
        let read = project_case(&events, &Default::default(), &json!({}), &guide);
        read["milestones"]["built"]["state"].clone()
    };
    assert_eq!(
        reached(json!({ "stepId": "s", "reason": "wrong-brief", "mode": "input" })),
        "unreached"
    );
    assert_eq!(reached(json!({ "stepId": "s" })), "achieved");

    // Nor does it take back the approval the step's own gate already has.
    let workflow = json!({ "steps": [{ "id": "s", "gate": { "kind": "human" } }] });
    let park = json!({ "stepId": "s", "reason": "wrong-brief", "mode": "input" });
    let events = [
        json!({ "type": "workflow.start", "payload": { "workflow": workflow } }),
        json!({ "type": "gate.park", "payload": { "stepId": "s" } }),
        json!({ "type": "gate.answer", "payload": { "stepId": "s", "answer": "yes", "approved": true } }),
        json!({ "type": "gate.park", "payload": park }),
        json!({ "type": "gate.answer", "payload": { "stepId": "s", "answer": "a", "approved": false } }),
    ];
    let step = project_workflow_state(&events)["steps"]["s"].clone();
    assert_eq!(
        (step["status"].clone(), step["approved"].clone()),
        (json!("answered"), json!(true))
    );
}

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
        workflow_records(&p.root).unwrap(),
        json!({ "records": [], "closedItems": [] })
    );
    write_ledger(&p.root, "wf-open", &conductor("wf-open"), "");
    let mut closed = conductor("wf-closed");
    closed.push(
        json!({ "type": "case.closed", "payload": { "closedAt": "2026-01-02T00:00:00.000Z" } }),
    );
    write_ledger(&p.root, "wf-closed", &closed, "");
    assert_eq!(
        workflow_records(&p.root).unwrap(),
        json!({
            "records": [{ "item": "wf-open", "step": "left", "needs": { "kind": "capability", "ref": "review", "maxRounds": 4 } }],
            "closedItems": ["wf-closed"],
        })
    );
    write_ledger(&p.root, "wf-torn", &conductor("wf-torn"), "{");
    let err = workflow_records(&p.root).unwrap_err();
    assert!(err.0.contains("without its newline"), "{err}");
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

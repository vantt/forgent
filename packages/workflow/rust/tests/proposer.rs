//! The case start and the Playbook proposer over a host that runs no agent: the frame a case opens with, the run a
//! start records, a nested case's charge on its parent, and how the proposer takes a playbook's steps to their end
//! (units scheduled, started and completed in order, a passed case closed, a human gate parked, a refusal or a failed
//! verdict ending the step by name, an infrastructure failure reopened by resume). The cases are the behaviours
//! `test/workflow/case-start.test.mjs` and `playbook-proposer.test.mjs` held when the Node proposer went (phase 3j).

// A scripted unit run answers the `run-unit` error document as the engine does.
#![allow(clippy::result_large_err)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fgos_execution::run_unit_contract::RunUnitError;
use fgos_workflow::admission::consent::{ConsentPort, ConsentRefusal};
use fgos_workflow::definition::validate::{validate_workflow, Source};
use fgos_workflow::ledger::{event_type, payload, read_events};
use fgos_workflow::lock::acquire_advance;
use fgos_workflow::proposer::{advance_workflow_run, ProposerHost, UnitRunEvents};
use fgos_workflow::start::{
    charge_nested_case, create_workflow_run, failed_step_to_reopen, nested_counters_of,
    open_case_on_ledger, parse_frame_flag, refund_nested_case, resolve_frame, NewRun, Opening,
};
use serde_json::{json, Value};

// ---- the frame ------------------------------------------------------------------------------------------------------

#[test]
fn the_frame_text_is_trimmed_key_value_pairs_and_a_value_may_hold_an_equals_sign() {
    let pairs = |t: &str| parse_frame_flag(t).unwrap();
    assert_eq!(
        pairs("dispatches=3"),
        vec![("dispatches".into(), "3".into())]
    );
    assert_eq!(
        pairs(" dispatches = 3 , rigorFloor=high "),
        vec![
            ("dispatches".into(), "3".into()),
            ("rigorFloor".into(), "high".into())
        ]
    );
    assert_eq!(pairs("note=a=b"), vec![("note".into(), "a=b".into())]);
    assert_eq!(
        pairs("rigorFloor="),
        vec![("rigorFloor".into(), String::new())]
    );
    for text in ["=3", "dispatches", "dispatches=3,", ",", " =3"] {
        let refused = parse_frame_flag(text).unwrap_err();
        assert!(
            refused.message.contains("--frame takes key=value pairs"),
            "{text}"
        );
    }
}

#[test]
fn a_frame_only_narrows_the_guide_defaults_and_takes_what_the_approver_leaves_open() {
    let guide = json!({ "id": "g", "frameDefaults": { "dispatches": 5, "mutatingDispatches": 2, "fallbackPerSeat": 2, "deviationsBeforeAsk": 1, "rigorFloor": "standard" } });
    let frame = resolve_frame(&guide, Some("dispatches=3,rigorFloor=high")).unwrap();
    assert_eq!(frame["dispatches"], json!(3));
    assert_eq!(frame["rigorFloor"], json!("high"));
    let widen = resolve_frame(&guide, Some("dispatches=9")).unwrap_err();
    assert!(
        widen.message.contains("widens the guide's default 5"),
        "{}",
        widen.message
    );
    let lower = resolve_frame(&guide, Some("rigorFloor=low")).unwrap_err();
    assert!(lower.message.contains("lowers the guide's floor standard"));
    assert!(resolve_frame(&guide, Some("bogus=1"))
        .unwrap_err()
        .message
        .contains("unknown key \"bogus\""));
    assert!(resolve_frame(&guide, Some("dispatches=-1")).is_err());

    // What `workflow propose` sizes for three high-rigor code slices, against a guide that leaves counts open.
    let open = json!({ "id": "coding/feature", "frameDefaults": {
        "dispatches": "set-at-approval", "mutatingDispatches": "set-at-approval", "seatLaunchesPerDispatch": "set-at-approval",
        "fallbackPerSeat": 2, "deviationsBeforeAsk": 2, "rigorFloor": "set-at-approval" } });
    let got = resolve_frame(&open, Some("dispatches=12,mutatingDispatches=7,seatLaunchesPerDispatch=12,fallbackPerSeat=2,deviationsBeforeAsk=2,rigorFloor=high")).unwrap();
    assert_eq!(
        got,
        json!({ "dispatches": 12, "mutatingDispatches": 7, "seatLaunchesPerDispatch": 12, "fallbackPerSeat": 2, "deviationsBeforeAsk": 2, "rigorFloor": "high" })
    );

    assert_eq!(
        resolve_frame(&json!({ "id": "plain" }), None).unwrap(),
        Value::Null
    );
    assert!(
        resolve_frame(&json!({ "id": "plain" }), Some("dispatches=1"))
            .unwrap_err()
            .message
            .contains("\"plain\" states none")
    );
}

// ---- a recorded run -------------------------------------------------------------------------------------------------

fn definition(raw: Value) -> Value {
    validate_workflow(&raw, Source::Registered).unwrap()
}

fn unit(id: &str) -> Value {
    json!({ "id": id, "template": { "capability": "docs:write", "objective": format!("do {id}") } })
}

/// A run of `workflow` recorded under a fresh root, and the hold on its `advance`.
fn recorded(
    workflow: &Value,
    id: &str,
) -> (tempfile::TempDir, Arc<fgos_workflow::lock::AdvanceHold>) {
    let root = tempfile::tempdir().unwrap();
    let run = NewRun {
        workflow_id: workflow["id"].as_str().unwrap().into(),
        workflow: workflow.clone(),
        request: Some("the owner's request".into()),
        ..NewRun::default()
    };
    create_workflow_run(root.path(), id, &run).unwrap();
    let hold = acquire_advance(root.path(), id, None).unwrap();
    (root, Arc::new(hold))
}

#[test]
fn a_run_id_is_never_reused_and_its_first_line_is_the_start() {
    let wf = definition(
        json!({ "id": "t/one", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("u")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-a");
    let events = read_events(root.path(), "wf-run-a", false).unwrap();
    assert_eq!(event_type(&events[0]), "workflow.start");
    assert_eq!(payload(&events[0])["request"], json!("the owner's request"));
    drop(hold);
    let again = create_workflow_run(root.path(), "wf-run-a", &NewRun::default()).unwrap_err();
    assert_eq!(again.code, "case-exists");
}

// ---- the proposer ---------------------------------------------------------------------------------------------------

struct Consent;
impl ConsentPort for Consent {
    fn require(&self, _subject: &Value) -> Result<Value, ConsentRefusal> {
        Ok(json!({ "askId": "q-test" }))
    }
}

/// A host whose unit runs answer what the test scripted for each unit id, telling the two events a real run tells.
struct Fake {
    answers: RefCell<Vec<(String, Result<Value, RunUnitError>)>>,
    ran: RefCell<Vec<Value>>,
}

impl Fake {
    fn new(answers: Vec<(&str, Result<Value, RunUnitError>)>) -> Self {
        Self {
            answers: RefCell::new(
                answers
                    .into_iter()
                    .map(|(u, a)| (u.to_string(), a))
                    .collect(),
            ),
            ran: RefCell::new(Vec::new()),
        }
    }
}

fn passed(unit_run_id: &str) -> Result<Value, RunUnitError> {
    Ok(
        json!({ "unitRunId": unit_run_id, "outcome": "pass", "results": [{ "seat": "producer", "runResult": { "evidence": { "big": true }, "agentClaim": { "summary": "ok" } } }] }),
    )
}

impl ProposerHost for Fake {
    fn run_unit(
        &self,
        hold: &Arc<fgos_workflow::lock::AdvanceHold>,
        options: Value,
        events: UnitRunEvents,
    ) -> Result<Value, RunUnitError> {
        assert_eq!(
            options["caseRef"]["caseId"],
            json!(hold.case_id()),
            "the unit runs under the proposer's own hold"
        );
        let unit_id = options["unitData"]["id"].as_str().unwrap().to_string();
        self.ran.borrow_mut().push(options);
        let at = self
            .answers
            .borrow()
            .iter()
            .position(|(u, _)| *u == unit_id)
            .expect("an answer for every unit run");
        let (_, answer) = self.answers.borrow_mut().remove(at);
        if answer.is_ok() {
            (events.on_case_admitted)(&format!("rsv-{unit_id}"));
            (events.on_unit_run_created)(&format!("ur-{unit_id}"));
        }
        answer
    }
    fn loop_of(&self, pattern: Option<&str>) -> Option<String> {
        Some(pattern.unwrap_or("solo").to_string())
    }
    fn consent(&self) -> &dyn ConsentPort {
        &Consent
    }
    fn commit(&self, _dir: &Path, _name: &str) -> Option<String> {
        Some("0".repeat(40))
    }
    fn create_worktree(
        &self,
        _main_root: &Path,
        _branch: &str,
        _base: &str,
    ) -> Result<PathBuf, String> {
        Err("no worktrees in this test".into())
    }
    fn remove_worktree(
        &self,
        _: &Path,
        _: &Path,
        _: Option<&str>,
        _: bool,
        _: Option<&str>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn delivered_to(&self, _main_root: &Path) -> Option<String> {
        None
    }
    fn is_ancestor(&self, _: &Path, _: &str, _: &str) -> Result<bool, String> {
        Ok(false)
    }
    fn is_clean(&self, _worktree: &Path) -> Result<bool, String> {
        Ok(true)
    }
    fn persona_scope(&self, _workflow_id: &str) -> Value {
        Value::Null
    }
    fn log(&self, _line: &str) {}
}

fn types(root: &Path, id: &str) -> Vec<String> {
    read_events(root, id, false)
        .unwrap()
        .iter()
        .map(|e| event_type(e).to_string())
        .collect()
}

#[test]
fn a_playbook_runs_its_units_in_order_records_each_once_and_a_passed_case_closes_itself() {
    let wf = definition(json!({ "id": "t/two", "steps": [
        { "id": "first", "dependsOn": [], "units": [unit("a")] },
        { "id": "second", "dependsOn": ["first"], "units": [unit("b")] },
    ] }));
    let (root, hold) = recorded(&wf, "wf-run-two");
    let host = Fake::new(vec![("a", passed("ur-a")), ("b", passed("ur-b"))]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("completed"));
    let seen = types(root.path(), "wf-run-two");
    let expect = [
        "workflow.start",
        "case.opened",
        "step.start",
        "unit.scheduled",
        "unit.started",
        "unit.complete",
        "step.complete",
        "step.start",
        "unit.scheduled",
        "unit.started",
        "unit.complete",
        "step.complete",
        "workflow.complete",
        "case.closed",
    ];
    assert_eq!(seen, expect);
    let ran = host.ran.borrow();
    assert_eq!(ran[0]["accountPin"], json!("where-served"));
    assert_eq!(
        ran[0]["unitData"]["objective"],
        json!("do a\n\nOwner request:\nthe owner's request")
    );
    assert_eq!(
        ran[1]["unitData"]["inputs"],
        json!(["unit-run:ur-a/producer"]),
        "the second step is handed the first's report"
    );
    let events = read_events(root.path(), "wf-run-two", false).unwrap();
    let complete = events
        .iter()
        .find(|e| event_type(e) == "unit.complete")
        .unwrap();
    assert!(
        payload(complete)["results"][0]["runResult"]
            .get("evidence")
            .is_none(),
        "the ledger keeps no raw evidence"
    );
    let scheduled = events
        .iter()
        .find(|e| event_type(e) == "unit.scheduled")
        .unwrap();
    assert_eq!(payload(scheduled)["reservationId"], json!("rsv-a"));
}

#[test]
fn a_human_gate_parks_and_the_steps_after_it_wait() {
    let wf = definition(json!({ "id": "t/gate", "steps": [
        { "id": "ask", "dependsOn": [], "gate": { "kind": "human", "question": "Ready to proceed?" } },
        { "id": "after", "dependsOn": ["ask"], "units": [unit("a")] },
    ] }));
    let (root, hold) = recorded(&wf, "wf-run-gate");
    let host = Fake::new(vec![]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("parked"));
    let events = read_events(root.path(), "wf-run-gate", false).unwrap();
    let park = events
        .iter()
        .find(|e| event_type(e) == "gate.park")
        .unwrap();
    assert_eq!(payload(park)["question"], json!("Ready to proceed?"));
    assert!(host.ran.borrow().is_empty());
}

#[test]
fn a_refused_unit_ends_its_step_by_name_and_a_failed_verdict_is_not_resumed() {
    let wf = definition(
        json!({ "id": "t/refuse", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-refuse");
    let refusal = fgos_execution::admission::Refusal {
        code: "frame-exhausted".into(),
        condition: "no dispatches left".into(),
        violations: None,
        answer: None,
    };
    let host = Fake::new(vec![("a", Err(RunUnitError::admission_refused(&refusal)))]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("failed"));
    let events = read_events(root.path(), "wf-run-refuse", false).unwrap();
    let fail = events
        .iter()
        .find(|e| event_type(e) == "step.fail")
        .unwrap();
    assert_eq!(payload(fail)["outcome"], json!("admission-refused"));
    assert_eq!(
        payload(fail)["reason"],
        json!("unit a could not run: admission refused frame-exhausted: no dispatches left")
    );
    assert!(
        !types(root.path(), "wf-run-refuse").contains(&"case.closed".to_string()),
        "a failed case stays open"
    );

    let verdict = definition(
        json!({ "id": "t/verdict", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&verdict, "wf-run-verdict");
    let host = Fake::new(vec![(
        "a",
        Ok(
            json!({ "unitRunId": "ur-a", "outcome": "findings", "infrastructure": false, "results": [] }),
        ),
    )]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("failed"));
    assert_eq!(
        failed_step_to_reopen(&state).unwrap_err().code,
        "nothing-to-resume"
    );
}

#[test]
fn a_unit_that_could_not_run_fails_on_infrastructure_and_a_resume_reopens_its_step() {
    let wf = definition(
        json!({ "id": "t/infra", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-infra");
    let host = Fake::new(vec![(
        "a",
        Err(RunUnitError::config(
            "no executor serves docs:write",
            None,
            None,
        )),
    )]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("failed"));
    let events = read_events(root.path(), "wf-run-infra", false).unwrap();
    let fail = events
        .iter()
        .find(|e| event_type(e) == "step.fail")
        .unwrap();
    assert_eq!(
        payload(fail)["reason"],
        json!("unit a could not run: no executor serves docs:write")
    );
    assert_eq!(
        failed_step_to_reopen(&state).unwrap(),
        Some("s".to_string())
    );
}

#[test]
fn a_nested_case_charges_its_parents_frame_and_a_child_that_cannot_open_gives_it_back() {
    let wf = definition(
        json!({ "id": "t/parent", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-parent");
    let guide = json!({ "id": "g", "kind": "guide", "activities": [], "frameDefaults": { "dispatches": 2 } });
    let frame = json!({ "dispatches": 2, "mutatingDispatches": 0 });
    open_case_on_ledger(
        root.path(),
        &hold,
        Opening {
            guide: &guide,
            frame: &frame,
            request: None,
            base_commit: None,
            legacy: false,
            parent: None,
            inherits: None,
            worktree: None,
        },
    )
    .unwrap();
    drop(hold);
    let counters = nested_counters_of(&wf, &Value::Null);
    assert_eq!(
        counters,
        json!({ "dispatches": 1, "mutatingDispatches": 0 })
    );
    let charge = charge_nested_case(
        root.path(),
        "wf-run-parent",
        "rsv-nested-1",
        "child",
        &counters,
    )
    .unwrap();
    let too_much = charge_nested_case(
        root.path(),
        "wf-run-parent",
        "rsv-nested-2",
        "child",
        &json!({ "dispatches": 5 }),
    )
    .unwrap_err();
    assert_eq!(too_much.code, "frame-exhausted");
    refund_nested_case(root.path(), &charge).unwrap();
    refund_nested_case(root.path(), &charge).unwrap();
    let settles = types(root.path(), "wf-run-parent")
        .iter()
        .filter(|t| *t == "settle")
        .count();
    assert_eq!(settles, 1, "a refund is recorded once");
}

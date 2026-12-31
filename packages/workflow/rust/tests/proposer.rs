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

use fgos_execution::admission::{Admission, CaseAdmission};
use fgos_execution::run_unit_contract::RunUnitError;
use fgos_workflow::admission::consent::{ConsentPort, ConsentRefusal};
use fgos_workflow::admission::port::{reservation_id_of, AdmissionHost, CasePort};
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
    let open = json!({ "id": "coding/deliver", "frameDefaults": {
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
fn a_wrong_brief_parks_its_step_and_the_lead_s_answer_resumes_the_same_unit_run() {
    let wf = definition(
        json!({ "id": "t/wrong", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-wrong");
    let dir = root.path().join(".fgos/assignments/ur-a");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("unit.json"),
        json!({ "worktree": root.path() }).to_string(),
    )
    .unwrap();
    let host = Fake::new(vec![
        (
            "a",
            Ok(
                json!({ "unitRunId": "ur-a", "outcome": "blocked", "results": [],
                "wrongBrief": [{ "problem": "no such file", "evidence": ["ls"] }] }),
            ),
        ),
        ("a", passed("ur-a")),
    ]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("parked"), "{state:#}");
    assert!(state["questions"][0]["question"]
        .as_str()
        .unwrap()
        .contains("no such file"));

    let hold = Arc::new(acquire_advance(root.path(), "wf-run-wrong", None).unwrap());
    let events = read_events(root.path(), "wf-run-wrong", false).unwrap();
    let answer = fgos_workflow::runtime::GateAnswer {
        step_id: "s",
        answer: "use b.txt",
        approved: false,
        grant: None,
        question: state["questions"][0]["question"].clone(),
        subject_digest: None,
        mode: "input",
    };
    fgos_workflow::runtime::record_gate_answer_round(
        root.path(),
        "wf-run-wrong",
        &events,
        &answer,
        &Consent,
    )
    .unwrap();
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("completed"), "{state:#}");
    let ran = host.ran.borrow();
    assert_eq!(ran[1]["resumeUnitRunId"], json!("ur-a"));
    assert_eq!(ran[1]["briefAnswer"], json!("use b.txt"));
}

/// A playbook run parked on a wrong brief of unit `a`, answered, and ready to resume Unit run `ur-a`.
fn answered_wrong_brief<H: ProposerHost>(
    root: &Path,
    id: &str,
    hold: Arc<fgos_workflow::lock::AdvanceHold>,
    host: &H,
) {
    let dir = root.join(".fgos/assignments/ur-a");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("unit.json"),
        json!({ "worktree": root }).to_string(),
    )
    .unwrap();
    let state = advance_workflow_run(host, hold, root, root).unwrap();
    let events = read_events(root, id, false).unwrap();
    let answer = fgos_workflow::runtime::GateAnswer {
        step_id: "s",
        answer: "use b.txt",
        approved: false,
        grant: None,
        question: state["questions"][0]["question"].clone(),
        subject_digest: None,
        mode: "input",
    };
    fgos_workflow::runtime::record_gate_answer_round(root, id, &events, &answer, &Consent).unwrap();
}

fn blocked_on_a_wrong_brief() -> Result<Value, RunUnitError> {
    Ok(
        json!({ "unitRunId": "ur-a", "outcome": "blocked", "results": [],
        "wrongBrief": [{ "problem": "no such file", "evidence": ["ls"] }] }),
    )
}

fn refused_resume(code: &str) -> Result<Value, RunUnitError> {
    Err(RunUnitError::admission_refused(
        &fgos_execution::admission::Refusal {
            code: code.into(),
            condition: "as the port said".into(),
            violations: None,
            answer: None,
        },
    ))
}

#[test]
fn a_resumed_unit_refused_for_a_passing_reason_leaves_its_step_for_a_later_advance() {
    let wf = definition(
        json!({ "id": "t/wait", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-wait");
    let host = Fake::new(vec![
        ("a", blocked_on_a_wrong_brief()),
        // Asked once more because the answered step started; with nothing else going on the advance ends.
        ("a", refused_resume("writes-overlap")),
        ("a", refused_resume("writes-overlap")),
        ("a", passed("ur-a")),
    ]);
    answered_wrong_brief(root.path(), "wf-run-wait", hold, &host);
    let advance = || {
        let hold = Arc::new(acquire_advance(root.path(), "wf-run-wait", None).unwrap());
        advance_workflow_run(&host, hold, root.path(), root.path()).unwrap()
    };
    let state = advance();
    assert_eq!(state["status"], json!("running"), "{state:#}");
    assert!(!types(root.path(), "wf-run-wait").contains(&"step.fail".to_string()));
    let waiting = state["steps"]["s"]["units"]["a"]["waiting"]
        .as_str()
        .unwrap();
    assert!(waiting.contains("writes-overlap"), "{waiting}");
    let state = advance();
    assert_eq!(state["steps"]["s"]["units"]["a"].get("waiting"), None);
    assert_eq!(state["status"], json!("completed"), "{state:#}");
    let ran = host.ran.borrow();
    assert_eq!(ran.last().unwrap()["resumeUnitRunId"], json!("ur-a"));
    assert_eq!(ran.last().unwrap()["briefAnswer"], json!("use b.txt"));
}

#[test]
fn a_waiting_step_does_not_hold_back_the_step_whose_run_it_waits_for() {
    let wf = definition(json!({ "id": "t/both", "steps": [
        { "id": "s", "dependsOn": [], "units": [unit("a")] },
        { "id": "t", "dependsOn": [], "units": [unit("b")] },
    ] }));
    let (root, hold) = recorded(&wf, "wf-run-both");
    for run in ["ur-a", "ur-b"] {
        let dir = root.path().join(".fgos/assignments").join(run);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("unit.json"),
            json!({ "worktree": root.path() }).to_string(),
        )
        .unwrap();
    }
    let blocked = |run: &str| {
        Ok(
            json!({ "unitRunId": run, "outcome": "blocked", "results": [],
            "wrongBrief": [{ "problem": "no such file", "evidence": ["ls"] }] }),
        )
    };
    let host = Fake::new(vec![
        ("a", blocked("ur-a")),
        ("b", blocked("ur-b")),
        ("a", refused_resume("writes-overlap")),
        ("b", passed("ur-b")),
        ("a", passed("ur-a")),
    ]);
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    for (step, question) in ["s", "t"]
        .iter()
        .zip(state["questions"].as_array().unwrap())
    {
        let events = read_events(root.path(), "wf-run-both", false).unwrap();
        let answer = fgos_workflow::runtime::GateAnswer {
            step_id: step,
            answer: "use b.txt",
            approved: false,
            grant: None,
            question: question["question"].clone(),
            subject_digest: None,
            mode: "input",
        };
        fgos_workflow::runtime::record_gate_answer_round(
            root.path(),
            "wf-run-both",
            &events,
            &answer,
            &Consent,
        )
        .unwrap();
    }
    let hold = Arc::new(acquire_advance(root.path(), "wf-run-both", None).unwrap());
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("completed"), "{state:#}");
}

#[test]
fn a_resumed_unit_a_later_run_has_passed_by_fails_its_step() {
    let wf = definition(
        json!({ "id": "t/late", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-late");
    let host = Fake::new(vec![
        ("a", blocked_on_a_wrong_brief()),
        ("a", refused_resume("run-superseded")),
    ]);
    answered_wrong_brief(root.path(), "wf-run-late", hold, &host);
    let hold = Arc::new(acquire_advance(root.path(), "wf-run-late", None).unwrap());
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("failed"), "{state:#}");
}

#[test]
fn a_resumed_unit_no_later_advance_can_admit_fails_its_step() {
    for code in ["case-closed", "authority-context-invalid"] {
        let wf = definition(
            json!({ "id": "t/gone", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
        );
        let (root, hold) = recorded(&wf, "wf-run-gone");
        let host = Fake::new(vec![
            ("a", blocked_on_a_wrong_brief()),
            ("a", refused_resume(code)),
        ]);
        answered_wrong_brief(root.path(), "wf-run-gone", hold, &host);
        let hold = Arc::new(acquire_advance(root.path(), "wf-run-gone", None).unwrap());
        let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
        assert_eq!(state["status"], json!("failed"), "{code}: {state:#}");
    }
}

#[test]
fn a_step_ended_by_a_seat_that_cannot_be_kept_says_a_new_case_is_needed() {
    let wf = definition(
        json!({ "id": "t/kept", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-kept");
    let host = Fake::new(vec![(
        "a",
        Ok(
            json!({ "unitRunId": "ur-a", "outcome": "policy-refusal", "results": [{ "seat": "producer",
            "refused": { "reason": "seat-continuity-unavailable", "detail": "the kept model is gone",
                "resume": "then run: fgos run --resume ur-a" } }] }),
        ),
    )]);
    advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    let events = read_events(root.path(), "wf-run-kept", false).unwrap();
    let failed = events.iter().find(|e| e["type"] == "step.fail").unwrap();
    let reason = failed["payload"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("the kept model is gone") && reason.ends_with("a new case is needed"),
        "{reason}"
    );
    // Nothing the case records tells its lead to resume the run.
    let recorded = serde_json::to_string(&events).unwrap();
    assert!(!recorded.contains("--resume"), "{recorded}");
}

/// The machine the real admission port asks: no door, no dispatch above it, every directory writable.
#[derive(Default)]
struct Bench(std::cell::Cell<u8>);

impl AdmissionHost for Bench {
    fn consent(&self) -> &dyn ConsentPort {
        &Consent
    }
    fn checkout(&self, _worktree: &Path) -> Result<(Value, Value), String> {
        Ok((Value::Null, Value::Null))
    }
    fn dispatch_depth(&self) -> f64 {
        0.0
    }
    fn env(&self, _key: &str) -> Option<String> {
        None
    }
    fn reservation_id(&self) -> Result<String, String> {
        self.0.set(self.0.get() + 1);
        Ok(reservation_id_of(
            1_700_000_000_000,
            [0, 0, 0, self.0.get()],
        ))
    }
    fn writable(&self, _dir: &Path) -> bool {
        true
    }
}

/// A host whose Unit runs are admitted and settled by the real case port, as the engine does it. The first run says
/// its brief is wrong; every later one passes.
struct Admitting {
    root: PathBuf,
    bench: RefCell<Option<Bench>>,
    runs: std::cell::Cell<u8>,
    inner: Fake,
}

impl ProposerHost for Admitting {
    fn run_unit(
        &self,
        hold: &Arc<fgos_workflow::lock::AdvanceHold>,
        options: Value,
        events: UnitRunEvents,
    ) -> Result<Value, RunUnitError> {
        let run = format!("ur-{}", self.runs.get() + 1);
        let port = CasePort::held(
            &self.root,
            Arc::clone(hold),
            self.bench.borrow_mut().take().unwrap(),
        );
        let mut proposal = json!({
            "caseRef": options["caseRef"], "activity": options["caseRef"]["activity"], "writes": [],
            "worktree": options["worktree"], "blind": false, "handoffRefs": [], "seatLaunches": 1, "unitRunId": run,
        });
        if let Some(replaced) = options.get("replacesUnitRunId") {
            proposal["replaces"] = replaced.clone();
        }
        let answer = match port.admit(&proposal).unwrap() {
            Admission::Admitted { reservation_id, .. } => {
                self.runs.set(self.runs.get() + 1);
                (events.on_case_admitted)(&reservation_id);
                (events.on_unit_run_created)(&run);
                let wrong = self.runs.get() == 1;
                let outcome = if wrong { "blocked" } else { "pass" };
                let mut settle = json!({ "caseId": hold.case_id(), "outcome": outcome, "unitRunId": run,
                    "results": [], "evaluations": [] });
                if wrong {
                    settle["wrongBrief"] = json!(true);
                }
                port.settle(&reservation_id, &settle).unwrap();
                let mut answer = json!({ "unitRunId": run, "outcome": outcome, "results": [] });
                if wrong {
                    answer["wrongBrief"] =
                        json!([{ "problem": "no such file", "evidence": ["ls"] }]);
                }
                Ok(answer)
            }
            Admission::Refused(r) => Err(RunUnitError::admission_refused(
                &fgos_execution::admission::Refusal {
                    code: r.code,
                    condition: r.condition,
                    violations: None,
                    answer: None,
                },
            )),
        };
        drop(port);
        *self.bench.borrow_mut() = Some(Bench(std::cell::Cell::new(self.runs.get() * 10)));
        answer
    }
    fn loop_of(&self, pattern: Option<&str>) -> Option<String> {
        self.inner.loop_of(pattern)
    }
    fn consent(&self) -> &dyn ConsentPort {
        self.inner.consent()
    }
    fn commit(&self, dir: &Path, name: &str) -> Option<String> {
        self.inner.commit(dir, name)
    }
    fn create_worktree(&self, root: &Path, branch: &str, base: &str) -> Result<PathBuf, String> {
        self.inner.create_worktree(root, branch, base)
    }
    fn remove_worktree(
        &self,
        root: &Path,
        worktree: &Path,
        branch: Option<&str>,
        delete_branch: bool,
        delivered_to: Option<&str>,
    ) -> Result<(), String> {
        self.inner
            .remove_worktree(root, worktree, branch, delete_branch, delivered_to)
    }
    fn delivered_to(&self, root: &Path) -> Option<String> {
        self.inner.delivered_to(root)
    }
    fn is_ancestor(&self, root: &Path, a: &str, b: &str) -> Result<bool, String> {
        self.inner.is_ancestor(root, a, b)
    }
    fn is_clean(&self, worktree: &Path) -> Result<bool, String> {
        self.inner.is_clean(worktree)
    }
    fn persona_scope(&self, workflow_id: &str) -> Value {
        self.inner.persona_scope(workflow_id)
    }
    fn log(&self, _line: &str) {}
}

#[test]
fn an_answered_unit_whose_run_cannot_be_resumed_is_admitted_as_the_run_that_replaces_it() {
    let wf = definition(
        json!({ "id": "t/lost", "steps": [{ "id": "s", "dependsOn": [], "units": [unit("a")] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-lost");
    fgos_workflow::ledger::write::append_event(
        root.path(),
        &hold,
        "case.opened",
        json!({ "kind": "playbook", "requestDigest": "sha256:r", "frame": null }),
    )
    .unwrap();
    let host = Admitting {
        root: root.path().to_path_buf(),
        bench: RefCell::new(Some(Bench::default())),
        runs: std::cell::Cell::new(0),
        inner: Fake::new(vec![]),
    };
    answered_wrong_brief(root.path(), "wf-run-lost", hold, &host);
    // The run's record is gone, so there is nothing to resume.
    std::fs::remove_dir_all(root.path().join(".fgos/assignments/ur-a")).unwrap();
    let hold = Arc::new(acquire_advance(root.path(), "wf-run-lost", None).unwrap());
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("completed"), "{state:#}");
}

#[test]
fn a_recovery_run_settles_the_abandoned_reservation_and_names_the_run_it_replaces() {
    let wf = definition(
        json!({ "id": "t/recover", "steps": [{ "id": "s", "dependsOn": [], "units": [
        { "id": "a", "template": { "capability": "docs:write", "objective": "do a", "writes": ["src/a"] } }
    ] }] }),
    );
    let (root, hold) = recorded(&wf, "wf-run-recover");
    let host = WithWorktrees(Fake::new(vec![
        ("a", blocked_on_a_wrong_brief()),
        (
            "a",
            Err(RunUnitError::other(
                "custody-predecessor-unknown",
                "unknown",
            )),
        ),
        ("a", passed("ur-b")),
    ]));
    answered_wrong_brief(root.path(), "wf-run-recover", hold, &host);
    let hold = Arc::new(acquire_advance(root.path(), "wf-run-recover", None).unwrap());
    fgos_workflow::ledger::write::append_event(
        root.path(),
        &hold,
        "reservation",
        json!({ "reservationId": "rsv-dead", "activity": "s", "unitId": "a", "unitRunId": "ur-a", "writes": ["src/a"] }),
    )
    .unwrap();
    let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
    assert_eq!(state["status"], json!("completed"), "{state:#}");
    let events = read_events(root.path(), "wf-run-recover", false).unwrap();
    let settled = events.iter().find(|e| event_type(e) == "settle").unwrap();
    assert_eq!(payload(settled)["reservationId"], json!("rsv-dead"));
    assert_eq!(payload(settled)["outcome"], json!("execution-failure"));
    assert_eq!(
        host.0.ran.borrow().last().unwrap()["replacesUnitRunId"],
        json!("ur-a")
    );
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
            plan: None,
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

// ---- every shipped playbook, in the order of the committed baseline ------------------------------------------------

/// The observable order of one run (`test/helpers/playbook-observable-order.mjs`): the steps in the order they
/// entered, each with its units in scheduling order (pattern, blind, outcome), its gate and outcome, and the run's
/// last word. The roles and member seats a unit ran are left out: the Fake runs no pattern, so they are the
/// engine's to prove, not the proposer's.
fn observable_order(events: &[Value]) -> Value {
    let start = events
        .iter()
        .find(|e| event_type(e) == "workflow.start")
        .expect("a start");
    let mut declared = std::collections::HashMap::new();
    for step in payload(start)["workflow"]["steps"].as_array().unwrap() {
        for unit in step["units"].as_array().into_iter().flatten() {
            let pattern = unit["template"]["pattern"].as_str().unwrap_or("solo");
            declared.insert(
                format!(
                    "{}/{}",
                    step["id"].as_str().unwrap(),
                    unit["id"].as_str().unwrap()
                ),
                (
                    pattern.to_string(),
                    unit["template"]["blind"] == json!(true),
                ),
            );
        }
    }
    let mut steps: Vec<Value> = Vec::new();
    fn step_of<'a>(steps: &'a mut Vec<Value>, id: &Value) -> &'a mut Value {
        let at = match steps.iter().position(|s| s["step"] == *id) {
            Some(at) => at,
            None => {
                steps.push(json!({ "step": id, "units": [], "gate": null, "outcome": null }));
                steps.len() - 1
            }
        };
        &mut steps[at]
    }
    let mut status = "running".to_string();
    for event in events {
        let p = payload(event);
        match event_type(event) {
            "step.start" => {
                step_of(&mut steps, &p["stepId"]);
            }
            "unit.scheduled" => {
                let key = format!(
                    "{}/{}",
                    p["stepId"].as_str().unwrap(),
                    p["unitId"].as_str().unwrap()
                );
                let (pattern, blind) = declared.get(&key).cloned().expect("a declared unit");
                step_of(&mut steps, &p["stepId"])["units"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({ "unit": p["unitId"], "pattern": pattern, "blind": blind, "outcome": null }));
            }
            "unit.complete" => {
                let step = step_of(&mut steps, &p["stepId"]);
                let unit = step["units"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|u| u["unit"] == p["unitId"])
                    .expect("a scheduled unit");
                unit["outcome"] = p["outcome"].clone();
            }
            "gate.park" => step_of(&mut steps, &p["stepId"])["gate"] = json!("parked"),
            "gate.answer" => {
                step_of(&mut steps, &p["stepId"])["gate"] = json!(if p["approved"] == json!(true) {
                    "approved"
                } else {
                    "answered"
                })
            }
            "step.complete" => {
                let outcome = p
                    .get("outcome")
                    .filter(|o| !o.is_null())
                    .cloned()
                    .unwrap_or(json!("pass"));
                step_of(&mut steps, &p["stepId"])["outcome"] = outcome;
            }
            "step.fail" => step_of(&mut steps, &p["stepId"])["outcome"] = json!("failed"),
            "workflow.complete" => {
                status = format!("completed:{}", p["outcome"].as_str().unwrap_or("pass"))
            }
            "workflow.fail" => {
                status = format!("failed:{}", p["outcome"].as_str().unwrap_or("failed"))
            }
            _ => {}
        }
    }
    json!({ "steps": steps, "status": status })
}

/// The baseline with what [`observable_order`] leaves out removed.
fn without_roles(mut order: Value) -> Value {
    for step in order["steps"].as_array_mut().unwrap() {
        for unit in step["units"].as_array_mut().unwrap() {
            let unit = unit.as_object_mut().unwrap();
            unit.remove("roles");
            unit.remove("seats");
        }
    }
    order
}

/// The Fake, giving a writing unit a plain directory as its worktree (the Fake makes none).
struct WithWorktrees(Fake);

impl ProposerHost for WithWorktrees {
    fn run_unit(
        &self,
        hold: &Arc<fgos_workflow::lock::AdvanceHold>,
        options: Value,
        events: UnitRunEvents,
    ) -> Result<Value, RunUnitError> {
        self.0.run_unit(hold, options, events)
    }
    fn loop_of(&self, pattern: Option<&str>) -> Option<String> {
        self.0.loop_of(pattern)
    }
    fn consent(&self) -> &dyn ConsentPort {
        self.0.consent()
    }
    fn commit(&self, dir: &Path, name: &str) -> Option<String> {
        self.0.commit(dir, name)
    }
    fn create_worktree(
        &self,
        main_root: &Path,
        branch: &str,
        _base: &str,
    ) -> Result<PathBuf, String> {
        let dir = main_root.join("worktrees").join(branch.replace('/', "-"));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(dir)
    }
    fn remove_worktree(
        &self,
        main_root: &Path,
        worktree: &Path,
        branch: Option<&str>,
        delete_branch: bool,
        delivered_to: Option<&str>,
    ) -> Result<(), String> {
        self.0
            .remove_worktree(main_root, worktree, branch, delete_branch, delivered_to)
    }
    fn delivered_to(&self, main_root: &Path) -> Option<String> {
        self.0.delivered_to(main_root)
    }
    fn is_ancestor(
        &self,
        main_root: &Path,
        ancestor: &str,
        descendant: &str,
    ) -> Result<bool, String> {
        self.0.is_ancestor(main_root, ancestor, descendant)
    }
    fn is_clean(&self, worktree: &Path) -> Result<bool, String> {
        self.0.is_clean(worktree)
    }
    fn persona_scope(&self, workflow_id: &str) -> Value {
        self.0.persona_scope(workflow_id)
    }
    fn log(&self, line: &str) {
        self.0.log(line)
    }
}

/// Run `workflow` to its end with every unit passing and every gate approved once by the owner; its ledger.
fn run_to_end(workflow: &Value, run_id: &str, context_refs: Vec<Value>) -> Vec<Value> {
    use fgos_workflow::runtime::{gate_mode_of_step, record_gate_answer_round, GateAnswer};
    let root = tempfile::tempdir().unwrap();
    let run = NewRun {
        workflow_id: workflow["id"].as_str().unwrap().into(),
        workflow: workflow.clone(),
        request: Some("Compare the options and keep dissent".into()),
        context_refs,
        ..NewRun::default()
    };
    create_workflow_run(root.path(), run_id, &run).unwrap();
    let mut answers = Vec::new();
    for step in workflow["steps"].as_array().unwrap() {
        for unit in step["units"].as_array().into_iter().flatten() {
            let id = unit["id"].as_str().unwrap().to_string();
            let result = passed(&format!("ur-{id}"));
            answers.push((id, result));
        }
    }
    let host = WithWorktrees(Fake {
        answers: RefCell::new(answers),
        ran: RefCell::new(Vec::new()),
    });
    let mut answered = Vec::new();
    loop {
        let hold = Arc::new(acquire_advance(root.path(), run_id, None).unwrap());
        let state = advance_workflow_run(&host, hold, root.path(), root.path()).unwrap();
        if state["status"] != json!("parked") {
            break;
        }
        let step_id = state["questions"][0]["stepId"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            !answered.contains(&step_id),
            "{run_id}: gate {step_id} is answered once"
        );
        let events = read_events(root.path(), run_id, false).unwrap();
        let mode = gate_mode_of_step(&events, &step_id).unwrap_or("consent");
        let answer = GateAnswer {
            step_id: &step_id,
            answer: "Approved as proposed.",
            approved: true,
            grant: Some("q-test"),
            question: state["questions"][0]["question"].clone(),
            subject_digest: None,
            mode,
        };
        record_gate_answer_round(root.path(), run_id, &events, &answer, &Consent).unwrap();
        answered.push(step_id);
    }
    read_events(root.path(), run_id, false).unwrap()
}

#[test]
fn every_shipped_playbook_runs_its_steps_units_and_gates_in_the_order_of_the_committed_baseline() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let baseline: Value = serde_json::from_slice(
        &std::fs::read(repo.join("test/fixtures/workflow/playbook-observable-order.json")).unwrap(),
    )
    .unwrap();
    let catalog = fgos_workflow::definition::workflow_catalog(None, &repo, None).unwrap();
    let playbooks: Vec<_> = catalog
        .iter()
        .filter(|e| e.workflow["guide"]["kind"] == json!("playbook"))
        .collect();
    let mut named: Vec<String> = playbooks.iter().map(|e| e.id.clone()).collect();
    named.push("units/order-guard".into());
    named.sort();
    let mut keys: Vec<String> = baseline.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys, named,
        "the baseline names every shipped playbook and the units wave"
    );

    for (n, entry) in playbooks.iter().enumerate() {
        let refs = if entry.id == "architecture-advisory-reopen" {
            vec![json!("parent-report.md")]
        } else {
            vec![]
        };
        let events = run_to_end(&entry.workflow, &format!("wf-run-order-{n}"), refs);
        assert_eq!(
            observable_order(&events),
            without_roles(baseline[&entry.id].clone()),
            "{}",
            entry.id
        );
    }

    let dir = tempfile::tempdir().unwrap();
    let units = dir.path().join("order-guard-units.json");
    std::fs::write(&units, json!({ "id": "order-guard", "units": [
        { "id": "w-a", "objective": "WRITE:a.txt", "capability": "docs:write", "writes": ["a.txt"] },
        { "id": "read", "objective": "Read only", "capability": "docs:write", "dependsOn": ["w-a"] },
        { "id": "w-b", "objective": "WRITE:b.txt", "capability": "docs:write", "writes": ["b.txt"], "dependsOn": ["read"] },
    ] }).to_string()).unwrap();
    let wave = fgos_workflow::definition::units::translate_units_to_workflow(&units).unwrap();
    let events = run_to_end(&wave, "wf-run-order-units", vec![]);
    assert_eq!(
        observable_order(&events),
        without_roles(baseline["units/order-guard"].clone()),
        "units/order-guard"
    );
}

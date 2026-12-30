//! Case admission: the predicate replays the answers the Node predicate gave (`packages/workflow/contracts/admission/
//! rules.v1.json`, recorded while the Workflow tests ran), the human gate door answering each subject as it did then.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fgos_execution::admission::{Admission, CaseAdmission, Recheck};
use fgos_workflow::admission::consent::{ConsentPort, ConsentRefusal};
use fgos_workflow::admission::port::{reservation_id_of, AdmissionHost, CasePort};
use fgos_workflow::admission::rules::{admit_proposal, recheck_reservation};
use fgos_workflow::bindings::read_binding;
use fgos_workflow::definition::{validate_workflow, Source};
use fgos_workflow::ledger::read_events;
use fgos_workflow::lock::acquire_advance;
use serde_json::{json, Map, Value};

fn vectors() -> Vec<Value> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/admission/rules.v1.json");
    let all: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    all["vectors"].as_array().unwrap().clone()
}

/// The door as it answered: each subject asked, in order, with the answer it got.
struct Recorded {
    answers: Vec<Value>,
    asked: RefCell<usize>,
}

impl ConsentPort for Recorded {
    fn require(&self, subject: &Value) -> Result<Value, ConsentRefusal> {
        let mut at = self.asked.borrow_mut();
        let entry = &self.answers[*at];
        *at += 1;
        assert_eq!(
            &entry["subject"], subject,
            "the door is asked the subject Node asked"
        );
        match entry["answer"].get("refused") {
            Some(refused) => Err(ConsentRefusal {
                code: refused["code"].as_str().unwrap().to_string(),
                detail: refused["detail"].as_str().unwrap_or_default().to_string(),
            }),
            None => Ok(entry["answer"]["grant"].clone()),
        }
    }
}

#[test]
fn admission_decides_every_recorded_proposal_as_the_node_predicate_did() {
    let vectors = vectors();
    assert!(vectors.len() > 40);
    for (n, v) in vectors.iter().enumerate() {
        let door = Recorded {
            answers: v["consent"].as_array().unwrap().clone(),
            asked: RefCell::new(0),
        };
        let got = match v["kind"].as_str().unwrap() {
            "admit" => admit_proposal(
                &v["projection"],
                &v["proposal"],
                &v["bindingAnswers"],
                v["reservationId"].as_str().unwrap(),
                v["now"].as_str().unwrap_or_default(),
                &door,
            )
            .unwrap()
            .to_json(),
            _ => recheck_reservation(&v["projection"], &v["reservation"], &door)
                .unwrap()
                .map_or(Value::Null, Value::Array),
        };
        assert_eq!(got, v["result"], "vector {n} ({})", v["kind"]);
        assert_eq!(
            *door.asked.borrow(),
            door.answers.len(),
            "vector {n} asks the door as often"
        );
    }
}

// ---- the port over a real ledger ----

struct NoDoor;
impl ConsentPort for NoDoor {
    fn require(&self, _subject: &Value) -> Result<Value, ConsentRefusal> {
        Err(ConsentRefusal {
            code: "consent-missing".into(),
            detail: "none".into(),
        })
    }
}

/// The machine as a test sets it: the dispatch depth, the environment, and every directory writable.
#[derive(Default)]
struct Machine {
    depth: f64,
    env: Vec<(&'static str, String)>,
    next: RefCell<u8>,
}

impl AdmissionHost for Machine {
    fn consent(&self) -> &dyn ConsentPort {
        &NoDoor
    }
    fn checkout(&self, _worktree: &Path) -> Result<(Value, Value), String> {
        Ok((Value::Null, Value::Null))
    }
    fn dispatch_depth(&self) -> f64 {
        self.depth
    }
    fn env(&self, key: &str) -> Option<String> {
        self.env
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.clone())
    }
    fn reservation_id(&self) -> Result<String, String> {
        let mut n = self.next.borrow_mut();
        *n += 1;
        Ok(reservation_id_of(1_700_000_000_000, [0, 0, 0, *n]))
    }
    fn writable(&self, _dir: &Path) -> bool {
        true
    }
}

fn write_case(root: &Path, id: &str, kind: &str) {
    write_case_with(
        root,
        id,
        kind,
        json!({
            "kind": kind,
            "milestones": [{ "id": "request-received" }, { "id": "built" }],
            "activities": [
                { "id": "build", "entry": ["request-received"], "produces": ["built"], "effects": "writes", "unit": { "pattern": "solo", "params": { "n": 1 } } },
                { "id": "look", "entry": ["request-received"], "produces": [], "effects": "none" }
            ],
            "decisions": [], "must": [{ "id": "tested", "guard": "verify-receipt", "subject": "built" }], "closure": []
        }),
    );
}

fn write_case_with(root: &Path, id: &str, kind: &str, guide: Value) {
    let events = [
        json!({ "type": "workflow.start", "payload": { "workflowRunId": id, "workflowId": "t", "workflow": { "id": "t", "steps": [], "guide": guide } } }),
        json!({ "type": "case.opened", "payload": { "kind": kind, "requestDigest": "sha256:r", "frame": { "dispatches": 4, "mutatingDispatches": 2 } } }),
    ];
    let dir = root.join(".fgos/workflow-runs").join(id);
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
    std::fs::write(dir.join("events.jsonl"), text).unwrap();
}

fn proposal(case: &str, activity: &str, unit: &str, writes: &[&str], worktree: &Path) -> Value {
    json!({
        "caseRef": { "caseId": case, "activity": activity, "unitId": unit },
        "activity": activity, "writes": writes, "worktree": worktree.to_string_lossy(),
        "blind": false, "handoffRefs": [], "seatLaunches": 1, "unitRunId": null,
    })
}

fn types(root: &Path, case: &str) -> Vec<String> {
    read_events(root, case, false)
        .unwrap()
        .iter()
        .map(|e| e["type"].as_str().unwrap().to_string())
        .collect()
}

fn refused_code(answer: Admission) -> String {
    match answer {
        Admission::Refused(r) => r.code,
        other => panic!("refused expected, got {other:?}"),
    }
}

#[test]
fn a_writing_unit_is_admitted_once_binds_its_worktree_and_its_settle_releases_it() {
    let project = tempfile::tempdir().unwrap();
    let root: PathBuf = project.path().to_path_buf();
    let worktree = tempfile::tempdir().unwrap();
    write_case(&root, "wf-c", "guide");
    let port = CasePort::new(&root, Machine::default());

    // The same Unit asked again (its controller died before its run existed) gets its live reservation back.
    let look = proposal("wf-c", "look", "u0", &[], worktree.path());
    let Admission::Admitted {
        reservation_id: first,
        ..
    } = port.admit(&look).unwrap()
    else {
        panic!("a read-only unit is admitted");
    };
    let again = port.admit(&look).unwrap();
    assert!(matches!(again, Admission::Admitted { reservation_id: ref r, .. } if *r == first));
    assert_eq!(types(&root, "wf-c")[2..], ["route", "reservation"]);

    let Admission::Admitted {
        reservation_id,
        case_id,
        seat_launch_ceiling,
    } = port
        .admit(&proposal(
            "wf-c",
            "build",
            "u1",
            &["src/a"],
            worktree.path(),
        ))
        .unwrap()
    else {
        panic!("the free worktree is admitted");
    };
    assert_eq!((case_id.as_str(), seat_launch_ceiling), ("wf-c", None));
    assert!(reservation_id.starts_with("rsv-"));
    assert_eq!(
        types(&root, "wf-c")[4..],
        ["binding", "route", "reservation"]
    );
    assert_eq!(
        read_binding(&root, worktree.path(), Some("wf-c")).answer,
        "bound"
    );

    assert_eq!(
        port.recheck_effect(&reservation_id, "wf-c", &[]).unwrap(),
        Recheck::Ok
    );
    let settle = json!({
        "caseId": "wf-c", "outcome": "pass", "unitRunId": "ur-1", "results": [],
        "evaluations": [{ "kind": "verify", "seat": "s", "passed": true, "testedDigest": "sha256:t" }],
        "seatLaunchesUsed": 1,
    });
    port.settle(&reservation_id, &settle).unwrap();
    let events = read_events(&root, "wf-c", false).unwrap();
    let settled = events.iter().find(|e| e["type"] == "settle").unwrap();
    assert_eq!(
        settled["payload"]["achieved"],
        json!([{ "milestone": "built", "subjectDigest": "sha256:t" }])
    );
    assert_eq!(
        settled["payload"]["receipts"][0]["evaluator"],
        "harness-verify"
    );
    assert_eq!(settled["payload"]["receipts"][0]["milestone"], "built");
    assert_eq!(
        read_binding(&root, worktree.path(), Some("wf-c")).answer,
        "unbound"
    );
    assert!(matches!(
        port.recheck_effect(&reservation_id, "wf-c", &[]).unwrap(),
        Recheck::Refused { ref code, .. } if code == "reservation-not-live"
    ));
}

/// The proposal of one Unit run, by its Unit run id.
fn run_proposal(activity: &str, unit: &str, run: &str, writes: &[&str], worktree: &Path) -> Value {
    let mut p = proposal("wf-c", activity, unit, writes, worktree);
    p["unitRunId"] = json!(run);
    p
}

fn admitted(port: &CasePort<Machine>, proposal: &Value) -> String {
    match port.admit(proposal).unwrap() {
        Admission::Admitted { reservation_id, .. } => reservation_id,
        other => panic!("admitted expected, got {other:?}"),
    }
}

fn settle_as(port: &CasePort<Machine>, reservation: &str, run: &str, outcome: &str) {
    let mut settle = json!({ "caseId": "wf-c", "outcome": outcome, "unitRunId": run, "results": [], "evaluations": [] });
    if outcome == "blocked" {
        settle["wrongBrief"] = json!(true);
    }
    port.settle(reservation, &settle).unwrap();
}

fn projected(root: &Path, key: &str) -> Value {
    fgos_workflow::projection::read_case_projection(root, "wf-c", true)
        .unwrap()
        .projection[key]
        .clone()
}

fn reservation_of(root: &Path, id: &str) -> Value {
    projected(root, "reservations")
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["reservationId"] == id)
        .unwrap()
        .clone()
}

fn ledger_text(root: &Path) -> String {
    std::fs::read_to_string(root.join(".fgos/workflow-runs/wf-c/events.jsonl")).unwrap()
}

#[test]
fn a_run_that_asks_again_after_its_settle_holds_a_new_reservation_and_pays_one_dispatch_in_all() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let ask = run_proposal("build", "u1", "ur-1", &["src/a"], worktree.path());
    let first = admitted(&port, &ask);
    settle_as(&port, &first, "ur-1", "blocked");
    let spent = projected(root, "frameRemaining");

    let second = admitted(&port, &ask);
    assert_ne!(second, first);
    assert_eq!(
        port.recheck_effect(&second, "wf-c", &[]).unwrap(),
        Recheck::Ok
    );
    assert_eq!(projected(root, "frameRemaining"), spent);
    // The route was judged and recorded when the run was first admitted.
    assert_eq!(
        types(root, "wf-c").iter().filter(|t| *t == "route").count(),
        1
    );
    assert_eq!(reservation_of(root, &second)["unitId"], "u1");
    // Once the run has written its record, a reservation left live by a controller that died is handed back to it.
    write_unit_plan(root, "ur-1", "p", worktree.path());
    assert_eq!(admitted(&port, &ask), second);

    settle_as(&port, &second, "ur-1", "pass");
    assert_eq!(projected(root, "frameRemaining"), spent);
    assert_eq!(reservation_of(root, &second)["outcome"], "pass");
    assert_eq!(reservation_of(root, &first).get("wrongBrief"), None);
}

#[test]
fn a_resume_that_names_no_unit_keeps_the_unit_of_its_earlier_reservation() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let mut ask = run_proposal("look", "u1", "ur-1", &[], worktree.path());
    let first = admitted(&port, &ask);
    settle_as(&port, &first, "ur-1", "blocked");
    ask["caseRef"].as_object_mut().unwrap().remove("unitId");
    let second = admitted(&port, &ask);
    assert_eq!(reservation_of(root, &second)["unitId"], "u1");
}

#[test]
fn a_reservation_given_back_as_not_started_costs_the_run_nothing_and_answers_no_brief() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let ask = run_proposal("look", "u1", "ur-1", &[], worktree.path());
    let first = admitted(&port, &ask);
    settle_as(&port, &first, "ur-1", "blocked");
    let spent = projected(root, "frameRemaining");
    let second = admitted(&port, &ask);
    settle_as(&port, &second, "ur-1", "not-started");
    assert_eq!(projected(root, "frameRemaining"), spent);
    assert_eq!(reservation_of(root, &first)["wrongBrief"], true);
    let other = run_proposal("look", "u2", "ur-2", &[], worktree.path());
    assert_eq!(
        refused_code(port.admit(&other).unwrap()),
        "wrong-brief-unanswered"
    );
    // A run whose only reservation was given back has spent nothing, so asking again costs its dispatch.
    let answered = admitted(&port, &ask);
    settle_as(&port, &answered, "ur-1", "pass");
    let fresh = run_proposal("look", "u3", "ur-3", &[], worktree.path());
    let third = admitted(&port, &fresh);
    settle_as(&port, &third, "ur-3", "not-started");
    let fourth = admitted(&port, &fresh);
    assert_eq!(reservation_of(root, &fourth)["counters"]["dispatches"], 1);
}

#[test]
fn blocked_units_of_one_activity_are_each_resumed_and_a_resume_takes_no_sibling_s_reservation() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let one = run_proposal("look", "u1", "ur-1", &[], worktree.path());
    let two = run_proposal("look", "u1", "ur-2", &[], worktree.path());
    let first = admitted(&port, &one);
    settle_as(&port, &first, "ur-1", "blocked");
    // Before the second run is admitted, the first one's claim holds the activity.
    assert_eq!(
        refused_code(port.admit(&two).unwrap()),
        "wrong-brief-unanswered"
    );
    let resumed = admitted(&port, &one);
    settle_as(&port, &resumed, "ur-1", "blocked");
    let resumed_again = admitted(&port, &one);
    // A live sibling with the same unit id is not handed to the run that asks again.
    settle_as(&port, &resumed_again, "ur-1", "pass");
    let sibling = admitted(&port, &two);
    let back = admitted(&port, &one);
    assert_ne!(back, sibling);

    settle_as(&port, &sibling, "ur-2", "blocked");
    settle_as(&port, &back, "ur-1", "blocked");
    admitted(&port, &two);
    admitted(&port, &one);
}

#[test]
fn a_resume_is_refused_while_another_run_holds_its_paths_and_after_a_later_run_delivered_them() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let (worktree, other_tree) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    write_case(root, "wf-c", "guide");
    let ledger = root.join(".fgos/workflow-runs/wf-c/events.jsonl");
    let wide = ledger_text(root).replace("\"mutatingDispatches\":2", "\"mutatingDispatches\":4");
    std::fs::write(ledger, wide).unwrap();
    let port = CasePort::new(root, Machine::default());
    let mine = run_proposal("build", "u1", "ur-1", &["src/a"], worktree.path());
    let first = admitted(&port, &mine);
    settle_as(&port, &first, "ur-1", "execution-failure");

    let other = run_proposal("build", "u2", "ur-2", &["src/a"], other_tree.path());
    let second = admitted(&port, &other);
    write_unit_plan(root, "ur-2", "p", other_tree.path());
    let before = ledger_text(root);
    assert_eq!(refused_code(port.admit(&mine).unwrap()), "writes-overlap");
    assert_eq!(ledger_text(root), before);

    // A later run that failed, and a gate run, delivered nothing.
    settle_as(&port, &second, "ur-2", "execution-failure");
    let gate = run_proposal("build", "g", "gate-run-1", &["src/a"], other_tree.path());
    let gated = admitted(&port, &gate);
    settle_as(&port, &gated, "gate-run-1", "pass");
    let resumed = admitted(&port, &mine);
    settle_as(&port, &resumed, "ur-1", "execution-failure");

    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let first = admitted(&port, &mine);
    settle_as(&port, &first, "ur-1", "execution-failure");
    let second = admitted(&port, &other);
    settle_as(&port, &second, "ur-2", "pass");
    let before = ledger_text(root);
    assert_eq!(refused_code(port.admit(&mine).unwrap()), "run-superseded");
    assert_eq!(ledger_text(root), before);
}

#[test]
fn a_writer_that_died_before_its_record_is_given_back_and_its_next_resume_is_admitted() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let ask = run_proposal("build", "u1", "ur-1", &["src/a"], worktree.path());
    let first = admitted(&port, &ask);
    settle_as(&port, &first, "ur-1", "blocked");
    let spent = projected(root, "frameRemaining");
    let died = admitted(&port, &ask);
    let next = admitted(&port, &ask);
    assert_ne!(next, died);
    assert_eq!(reservation_of(root, &died)["outcome"], "not-started");
    assert_eq!(reservation_of(root, &first)["wrongBrief"], true);
    assert_eq!(projected(root, "frameRemaining"), spent);
    assert_eq!(
        port.recheck_effect(&next, "wf-c", &[]).unwrap(),
        Recheck::Ok
    );
}

#[test]
fn a_resume_folds_the_pending_settle_of_the_run_first_and_a_closed_case_admits_none() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let ask = run_proposal("look", "u1", "ur-1", &[], worktree.path());
    let first = admitted(&port, &ask);
    let pending = json!({ "reservationId": first, "activity": "look", "unitId": "u1", "unitRunId": "ur-1", "outcome": "blocked", "receipts": [], "achieved": [] });
    fgos_workflow::runtime::write_settle_pending(root, "wf-c", &pending).unwrap();
    assert_ne!(admitted(&port, &ask), first);

    let text = ledger_text(root);
    let seq = text.lines().count() + 1;
    std::fs::write(
        root.join(".fgos/workflow-runs/wf-c/events.jsonl"),
        format!("{text}{{\"seq\":{seq},\"ts\":\"2026-01-02T00:00:00.000Z\",\"type\":\"case.closed\",\"payload\":{{\"reason\":\"done\"}}}}\n"),
    )
    .unwrap();
    assert_eq!(
        refused_code(port.admit(&ask).unwrap()),
        "authority-context-invalid"
    );
}

#[test]
fn a_recovery_run_is_not_held_back_by_the_claim_of_the_run_it_replaces_and_clears_it() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let first = admitted(
        &port,
        &run_proposal("look", "u1", "ur-1", &[], worktree.path()),
    );
    settle_as(&port, &first, "ur-1", "blocked");
    let mut recovery = run_proposal("look", "u1", "ur-2", &[], worktree.path());
    recovery["replaces"] = json!("ur-1");
    let second = admitted(&port, &recovery);
    settle_as(&port, &second, "ur-2", "pass");
    assert_eq!(reservation_of(root, &first).get("wrongBrief"), None);
}

#[test]
fn a_settle_that_cannot_take_advance_is_left_pending_and_an_admit_is_told_to_ask_again() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    let port = CasePort::new(root, Machine::default());
    let Admission::Admitted { reservation_id, .. } = port
        .admit(&proposal("wf-c", "look", "u1", &[], worktree.path()))
        .unwrap()
    else {
        panic!("a read-only unit is admitted");
    };
    let other = std::thread::spawn({
        let root = root.to_path_buf();
        move || {
            let hold = acquire_advance(&root, "wf-c", None).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(600));
            drop(hold);
        }
    });
    std::thread::sleep(std::time::Duration::from_millis(200));
    let busy = port
        .admit(&proposal("wf-c", "look", "u2", &[], worktree.path()))
        .unwrap();
    let settle = json!({ "caseId": "wf-c", "outcome": "pass", "unitRunId": null, "results": [], "evaluations": [] });
    port.settle(&reservation_id, &settle).unwrap();
    other.join().unwrap();
    assert_eq!(refused_code(busy), "case-admission-busy");
    let pending = root
        .join(".fgos/workflow-runs/wf-c/settle-pending")
        .join(format!("{reservation_id}.json"));
    assert!(pending.exists(), "the settle waits beside the ledger");
    assert!(!types(root, "wf-c").contains(&"settle".to_string()));
    // The next admission drains it first.
    port.admit(&proposal("wf-c", "look", "u3", &[], worktree.path()))
        .unwrap();
    assert!(types(root, "wf-c").contains(&"settle".to_string()));
    assert!(!pending.exists());
}

#[test]
fn authority_is_one_case_a_playbook_admits_only_through_its_proposer_and_a_confined_writer_is_refused(
) {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case(root, "wf-c", "guide");
    write_case(root, "wf-p", "playbook");

    let port = CasePort::new(root, Machine::default());
    assert_eq!(
        refused_code(
            port.admit(&proposal("wf-none", "look", "u", &[], worktree.path()))
                .unwrap()
        ),
        "authority-context-invalid"
    );
    assert_eq!(
        refused_code(
            port.admit(&proposal("wf-p", "look", "u", &[], worktree.path()))
                .unwrap()
        ),
        "playbook-case-admits-via-proposer-only"
    );
    assert_eq!(
        port.nested_start_refusal("wf-p").unwrap().unwrap()["code"],
        "playbook-case-admits-via-proposer-only"
    );
    assert_eq!(port.nested_start_refusal("wf-c").unwrap(), None);

    // The proposer's own port holds advance and admits; a Unit of another case is refused.
    let hold = Arc::new(acquire_advance(root, "wf-p", None).unwrap());
    let proposer = CasePort::held(root, Arc::clone(&hold), Machine::default());
    assert!(matches!(
        proposer
            .admit(&proposal("wf-p", "look", "u", &[], worktree.path()))
            .unwrap(),
        Admission::Admitted { .. }
    ));
    assert_eq!(
        refused_code(
            proposer
                .admit(&proposal("wf-c", "look", "u", &[], worktree.path()))
                .unwrap()
        ),
        "authority-context-conflict"
    );
    drop(proposer);

    // Case variables that name half a case, or a case the call does not name, are refused.
    let half = CasePort::new(
        root,
        Machine {
            env: vec![("FGOS_CASE_ID", "wf-c".into())],
            ..Machine::default()
        },
    );
    assert_eq!(
        refused_code(
            half.admit(&proposal("wf-c", "look", "u", &[], worktree.path()))
                .unwrap()
        ),
        "authority-context-invalid"
    );
    assert_eq!(
        half.resolve_binding(&json!({ "worktree": worktree.path() }))
            .unwrap()["answer"],
        "authority-context-invalid"
    );

    // A worker inside a dispatch whose view hides the bindings is refused by name before anything is read.
    let masked = tempfile::tempdir().unwrap();
    let host = Machine {
        depth: 1.0,
        ..Machine::default()
    };
    assert_eq!(
        fgos_workflow::admission::port::confined_write_refusal(&host, masked.path(), None)
            .as_deref(),
        Some("it cannot see the real bindings directory")
    );
}

#[test]
fn an_activity_s_unit_pattern_is_read_from_the_case_s_pinned_guide() {
    let project = tempfile::tempdir().unwrap();
    write_case(project.path(), "wf-c", "guide");
    let read = |activity: &str| {
        fgos_workflow::admission::port::activity_unit_of(project.path(), "wf-c", activity).unwrap()
    };
    assert_eq!(
        read("build"),
        Some(json!({ "pattern": "solo", "params": { "n": 1 } }))
    );
    assert_eq!(read("look"), None);
    assert_eq!(
        fgos_workflow::admission::port::activity_unit_of(project.path(), "wf-gone", "build")
            .unwrap(),
        None
    );
    assert_eq!(
        reservation_id_of(35, [0xde, 0xad, 0xbe, 0xef]),
        "rsv-z-deadbeef"
    );
}

// ---- the evidence shape of review and validate verdicts (RUL-WF-43) ----

/// A case whose `validate` activity owes a gate verdict and produces `plan-validated`, whose `review` activity owes a
/// review verdict and produces nothing, and whose `follow` activity needs `plan-validated`.
fn write_review_case(root: &Path, id: &str) {
    write_case_with(
        root,
        id,
        "guide",
        json!({
            "kind": "guide",
            "milestones": [{ "id": "request-received" }, { "id": "plan-validated" }],
            "activities": [
                { "id": "validate", "proof": "gate-verdict", "entry": ["request-received"], "produces": ["plan-validated"], "effects": "none", "unit": { "pattern": "reviewed" } },
                { "id": "review", "proof": "review-verdict", "entry": ["request-received"], "produces": [], "effects": "none" },
                { "id": "follow", "entry": ["plan-validated"], "produces": [], "effects": "none" }
            ],
            "decisions": [], "must": [], "closure": []
        }),
    );
}

/// A Unit run record naming the plan its Unit serves and the worktree it ran in, in the shape a run records it:
/// `plans/<name>` (`normalize_plan_ref`).
fn write_unit_plan(root: &Path, unit_run_id: &str, name: &str, worktree: &Path) {
    let dir = root.join(".fgos/assignments").join(unit_run_id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("unit.json"),
        json!({ "unitRunId": unit_run_id, "worktree": worktree, "unit": { "plan": { "dir": format!("plans/{name}") } } })
            .to_string(),
    )
    .unwrap();
}

fn admit_reservation(
    port: &CasePort<Machine>,
    case: &str,
    activity: &str,
    unit: &str,
    worktree: &Path,
) -> String {
    match port
        .admit(&proposal(case, activity, unit, &[], worktree))
        .unwrap()
    {
        Admission::Admitted { reservation_id, .. } => reservation_id,
        other => panic!("{activity} is admitted, got {other:?}"),
    }
}

fn verdict_settle(case: &str, unit_run_id: &str, run_result: Value) -> Value {
    json!({
        "caseId": case, "outcome": "pass", "unitRunId": unit_run_id,
        "results": [{ "seat": "reviewer", "round": 0, "outcome": "pass", "runResult": run_result }],
        "evaluations": [{ "kind": "verdict", "seat": "reviewer", "passed": true }],
        "seatLaunchesUsed": 1,
    })
}

fn last_settle(root: &Path, case: &str) -> Value {
    read_events(root, case, false)
        .unwrap()
        .into_iter()
        .rfind(|e| e["type"] == "settle")
        .unwrap()["payload"]
        .clone()
}

/// A review verdict whose claim names no candidate diff or verify result, or a validation verdict whose claim and
/// report skip the reality gate or a medium+ risk of the plan, is no receipt: its verdict receipt is marked failed
/// with the gaps, and a milestone it produces is refused `receipt-evidence-missing`. A claim or report with the shape
/// counts as before. A review that passes with only P2/P3 findings is a passing receipt (a nit does not block), and a
/// blocked review yields no verdict receipt at all.
#[test]
fn a_review_or_validate_verdict_without_its_evidence_shape_is_no_receipt() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_review_case(root, "wf-e");
    let port = CasePort::new(root, Machine::default());

    let review = admit_reservation(&port, "wf-e", "review", "u1", worktree.path());
    port.settle(
        &review,
        &verdict_settle(
            "wf-e",
            "ur-r",
            json!({ "agentClaim": { "evidenceRefs": ["looks fine"] } }),
        ),
    )
    .unwrap();
    let settled = last_settle(root, "wf-e");
    assert_eq!(settled["receipts"][0]["passed"], json!(false), "{settled}");
    let gaps = settled["receipts"][0]["evidenceGaps"].to_string();
    assert!(
        gaps.contains("candidate diff")
            && gaps.contains("verify result")
            && gaps.contains("finding table"),
        "{gaps}"
    );
    // Refs, a pass and a table holding only a P3 nit: the nit rides the pass.
    let review = admit_reservation(&port, "wf-e", "review", "u2", worktree.path());
    port.settle(
        &review,
        &verdict_settle(
            "wf-e",
            "ur-r2",
            json!({ "agentClaim": {
                "evidenceRefs": ["evidence:candidate-diff", "verify:cargo-test"],
                "assessment": { "verdict": "pass" },
                "findings": [{ "id": "F1", "severity": "P3", "route": "defer",
                               "evidence": "src/a.rs:3 names a variable x", "disposition": "open" }],
            } }),
        ),
    )
    .unwrap();
    let settled = last_settle(root, "wf-e");
    assert_eq!(settled["receipts"][0]["passed"], json!(true), "{settled}");
    assert!(settled["receipts"][0].get("evidenceGaps").is_none());

    // A blocked review judged nothing: the run's evaluations hold no verdict, so the settle carries no receipt.
    write_review_case(root, "wf-b");
    let review = admit_reservation(&port, "wf-b", "review", "u1", worktree.path());
    let results = vec![
        json!({ "seat": "reviewer", "round": 0, "outcome": "blocked",
                               "runResult": { "agentClaim": { "summary": "no diff to read" } } }),
    ];
    port.settle(
        &review,
        &json!({
            "caseId": "wf-b", "outcome": "blocked", "unitRunId": "ur-b", "results": results,
            "evaluations": fgos_execution::outcome::evaluations_of(&results), "seatLaunchesUsed": 1,
        }),
    )
    .unwrap();
    let settled = last_settle(root, "wf-b");
    assert_eq!(settled["receipts"], json!([]), "{settled}");

    // The validation reads the plan its Unit names, in the worktree its Unit run worked in.
    let plan_dir = worktree.path().join("plans/261217-0000-p");
    std::fs::create_dir_all(&plan_dir).unwrap();
    std::fs::write(
        plan_dir.join("plan.md"),
        "# p\n\n| Risk | Level |\n|---|---|\n| Lock loss | high |\n",
    )
    .unwrap();
    write_unit_plan(root, "ur-v", "261217-0000-p", worktree.path());
    let validate = admit_reservation(&port, "wf-e", "validate", "u3", worktree.path());
    let thin = json!({ "realityGate": { "mode fit": "PASS plans/261217-0000-p/plan.md" } });
    port.settle(
        &validate,
        &verdict_settle("wf-e", "ur-v", json!({ "agentClaim": thin })),
    )
    .unwrap();
    let settled = last_settle(root, "wf-e");
    assert_eq!(settled["achieved"], json!([]), "{settled}");
    assert_eq!(settled["refused"][0]["reason"], "receipt-evidence-missing");
    let gaps = settled["refused"][0]["evidenceGaps"].to_string();
    assert!(
        gaps.contains("repo fit") && gaps.contains("Lock loss"),
        "{gaps}"
    );

    // The same facts as report lines, the report left as the run's artifact, are the shape.
    std::fs::write(
        root.join("report.md"),
        "- Mode fit: PASS plans/261217-0000-p/plan.md\n- Repo fit: PASS cargo test -p a\n\
         - Assumptions: PASS evidence:read-plan\n- Smaller path: FAIL https://example.invalid/x\n\
         - Proof surface: PASS verify:unit\n- Impact-analysis posture: PASS fgos dispatch decide\n\
         - Lock loss: held by the record lock, see plans/261217-0000-p/plan.md\n",
    )
    .unwrap();
    write_unit_plan(root, "ur-v2", "261217-0000-p", worktree.path());
    let validate = admit_reservation(&port, "wf-e", "validate", "u4", worktree.path());
    let with_report =
        json!({ "agentClaim": { "summary": "ok" }, "evidence": { "artifacts": ["report.md"] } });
    port.settle(&validate, &verdict_settle("wf-e", "ur-v2", with_report))
        .unwrap();
    let settled = last_settle(root, "wf-e");
    // The verdict stands; the milestone's subject (the seat's reports) is digested as before (RUL-WF-13).
    assert_eq!(settled["receipts"][0]["passed"], json!(true), "{settled}");
    assert!(settled.get("refused").is_none(), "{settled}");

    // A validation that ends `findings` with the same evidence form is a receipt too: its milestone is reached.
    write_review_case(root, "wf-f");
    write_unit_plan(root, "ur-v3", "261217-0000-p", worktree.path());
    let validate = admit_reservation(&port, "wf-f", "validate", "u1", worktree.path());
    let findings = json!({
        "agentClaim": { "summary": "one gap", "assessment": { "verdict": "findings" } },
        "evidence": { "artifacts": ["report.md"] },
    });
    let mut settle = verdict_settle("wf-f", "ur-v3", findings);
    settle["outcome"] = json!("findings");
    settle["results"][0]["outcome"] = json!("findings");
    settle["evaluations"][0]["passed"] = json!(false);
    port.settle(&validate, &settle).unwrap();
    let settled = last_settle(root, "wf-f");
    assert!(settled.get("refused").is_none(), "{settled}");
    assert_eq!(
        settled["achieved"][0]["milestone"], "plan-validated",
        "{settled}"
    );
}

/// The proof comes from the activity, not from a known operation name: an operation no code names is held to the shape
/// its `proof` declares, and under a writing role with no write effect it is given no writes.
#[test]
fn an_operation_no_code_names_owes_its_declared_proof_and_takes_no_write_without_the_effect() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    let built = validate_workflow(
        &json!({
            "id": "t/yard",
            "steps": [{ "id": "yard", "operations": [{ "id": "count-pallets", "taskSpec": "count-pallets", "role": "implementer" }] }],
            "milestones": [{ "id": "request-received" }],
            "activities": [{ "id": "count", "operation": "yard/count-pallets", "proof": "review-verdict", "entry": ["request-received"], "produces": [], "effects": "none" }],
        }),
        Source::Registered,
    )
    .unwrap();
    write_case_with(root, "wf-y", "guide", built["guide"].clone());
    let port = CasePort::new(root, Machine::default());

    let writing = port
        .admit(&proposal(
            "wf-y",
            "count",
            "u0",
            &["a.txt"],
            worktree.path(),
        ))
        .unwrap();
    assert_eq!(refused_code(writing), "activity-has-no-write-effect");

    let count = admit_reservation(&port, "wf-y", "count", "u1", worktree.path());
    port.settle(
        &count,
        &verdict_settle("wf-y", "ur-y", json!({ "agentClaim": { "summary": "ok" } })),
    )
    .unwrap();
    let settled = last_settle(root, "wf-y");
    assert_eq!(settled["receipts"][0]["passed"], json!(false), "{settled}");
    assert!(settled["receipts"][0]["evidenceGaps"]
        .to_string()
        .contains("finding table"));
}

/// A case opened before activities declared `proof` keeps the check its operation name owed.
#[test]
fn a_stored_guide_without_proof_is_still_checked_by_its_old_operation_name() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_case_with(
        root,
        "wf-o",
        "guide",
        json!({
            "kind": "guide",
            "milestones": [{ "id": "request-received" }],
            "activities": [{ "id": "review", "operation": "executing/review-item", "entry": ["request-received"], "produces": [], "effects": "none" }],
            "decisions": [], "must": [], "closure": []
        }),
    );
    let port = CasePort::new(root, Machine::default());
    let review = admit_reservation(&port, "wf-o", "review", "u1", worktree.path());
    port.settle(
        &review,
        &verdict_settle("wf-o", "ur-o", json!({ "agentClaim": { "summary": "ok" } })),
    )
    .unwrap();
    let settled = last_settle(root, "wf-o");
    assert_eq!(settled["receipts"][0]["passed"], json!(false), "{settled}");
}

// ---- a validation is pinned to the plan it judged (RUL-WF-44) ----

/// The host installs the reading of the door that writes plans; here the two lines it would write are dropped. The
/// reading is process-wide, so every test that needs it installs this one.
fn install_door_reading() {
    fgos_workflow::digests::install_authored_content(|text| {
        text.lines()
            .filter(|l| !l.starts_with("status:") && !l.starts_with("| 1 |"))
            .collect()
    });
}

/// A validation's milestone takes the authored content of the plan its Unit serves as its subject: the status and phase
/// table the work-item door writes leave it standing, an edit by the author makes it stale and an activity that needs it
/// is refused `entry-milestone-stale`, until a new validation pins the new content.
#[test]
fn a_validation_is_pinned_to_the_authored_plan_it_judged_and_only_an_authored_edit_makes_it_stale()
{
    install_door_reading();
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    write_review_case(root, "wf-p");
    let port = CasePort::new(root, Machine::default());
    let plan = worktree.path().join("plans/261217-0000-p/plan.md");
    std::fs::create_dir_all(plan.parent().unwrap()).unwrap();
    let written = |status: &str, phase: &str, title: &str| {
        format!("---\nstatus: {status}\n---\n# {title}\n\n| id | status |\n|---|---|\n| 1 | {phase} |\n")
    };
    std::fs::write(&plan, written("draft", "todo", "p")).unwrap();
    let claim = json!({ "agentClaim": {
        "realityGate": {
            "mode fit": "PASS plans/261217-0000-p/plan.md", "repo fit": "PASS cargo test -p a",
            "assumptions": "PASS evidence:read", "smaller path": "FAIL https://example.invalid",
            "proof surface": "PASS verify:unit", "impact-analysis posture": "PASS fgos dispatch decide",
        },
    } });
    let validate = |unit: &str, unit_run_id: &str| {
        write_unit_plan(root, unit_run_id, "261217-0000-p", worktree.path());
        let reservation = admit_reservation(&port, "wf-p", "validate", unit, worktree.path());
        port.settle(
            &reservation,
            &verdict_settle("wf-p", unit_run_id, claim.clone()),
        )
        .unwrap();
    };
    validate("u1", "ur-1");
    let settled = last_settle(root, "wf-p");
    assert_eq!(
        settled["achieved"][0]["subjectPlan"],
        json!("261217-0000-p"),
        "{settled}"
    );
    // The door's writes are not an edit of the plan.
    std::fs::write(&plan, written("ready", "done", "p")).unwrap();
    admit_reservation(&port, "wf-p", "follow", "u2", worktree.path());

    std::fs::write(
        &plan,
        written("ready", "done", "p, edited after validation"),
    )
    .unwrap();
    let refused = port
        .admit(&proposal("wf-p", "follow", "u3", &[], worktree.path()))
        .unwrap();
    assert_eq!(refused_code(refused), "entry-milestone-stale");

    validate("u4", "ur-4");
    admit_reservation(&port, "wf-p", "follow", "u5", worktree.path());
}

#[test]
fn an_activity_s_task_spec_and_skills_and_the_review_activity_s_are_read_from_the_pinned_workflow_not_the_step_skill(
) {
    let project = tempfile::tempdir().unwrap();
    let built = validate_workflow(
        &json!({
            "id": "t/named",
            "steps": [
                { "id": "s", "skill": "conducting", "operations": [{ "id": "make", "role": "implementer", "skills": ["making"] }] },
                { "id": "r", "skill": "conducting", "operations": [{ "id": "review", "taskSpec": "review-item", "role": "reviewer" }] },
            ],
            "milestones": [{ "id": "request-received" }],
            "activities": [
                { "id": "make", "operation": "s/make", "proof": "none", "entry": ["request-received"], "produces": [], "effects": "writes" },
                { "id": "review", "operation": "r/review", "proof": "review-verdict", "entry": ["request-received"], "produces": [], "effects": "none" },
            ],
        }),
        Source::Registered,
    )
    .unwrap();
    let dir = project.path().join(".fgos/workflow-runs/wf-n");
    std::fs::create_dir_all(&dir).unwrap();
    let start = json!({ "seq": 1, "ts": "2026-01-01T00:00:00.000Z", "type": "workflow.start",
        "payload": { "workflowRunId": "wf-n", "workflowId": "t/named", "workflow": built } });
    std::fs::write(dir.join("events.jsonl"), format!("{start}\n")).unwrap();
    let read = fgos_workflow::admission::port::activity_unit_of(project.path(), "wf-n", "make")
        .unwrap()
        .unwrap();
    assert_eq!(
        read["instructions"],
        json!({ "domain": "t", "taskSpec": "make", "taskSpecDefaulted": true, "skills": ["making"] })
    );
    assert_eq!(
        read["checkerInstructions"],
        json!({ "domain": "t", "taskSpec": "review-item", "taskSpecDefaulted": false, "skills": [] })
    );
}

/// A ready plan's short check is the milestone the writing activity waits for: a `blocked` claim leaves it unreached,
/// a claim without both cited answers is no receipt, a cited `done` reaches it, and an edit of plan.md makes it
/// stale.
#[test]
fn a_plan_check_reaches_its_milestone_only_on_two_cited_answers_and_an_edit_of_the_plan_makes_it_stale(
) {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let worktree = tempfile::tempdir().unwrap();
    let built = validate_workflow(
        &json!({
            "id": "t/short",
            "steps": [{ "id": "s", "operations": [
                { "id": "check", "taskSpec": "check-plan", "role": "reviewer" },
                { "id": "build", "taskSpec": "build", "role": "implementer" },
            ] }],
            "milestones": [{ "id": "request-received" }, { "id": "plan-validated" }],
            "activities": [
                { "id": "check", "operation": "s/check", "proof": "plan-check", "entry": ["request-received"], "produces": ["plan-validated"], "effects": "none" },
                { "id": "build", "operation": "s/build", "proof": "none", "entry": ["plan-validated"], "produces": [], "effects": "writes" },
            ],
        }),
        Source::Registered,
    )
    .unwrap();
    write_case_with(root, "wf-s", "guide", built["guide"].clone());
    let port = CasePort::new(root, Machine::default());
    let plan = worktree.path().join("plans/261217-0000-p/plan.md");
    std::fs::create_dir_all(plan.parent().unwrap()).unwrap();
    std::fs::write(&plan, "# p\n").unwrap();
    let check = |unit: &str, unit_run_id: &str, claim: Value, outcome: &str| {
        write_unit_plan(root, unit_run_id, "261217-0000-p", worktree.path());
        let reservation = admit_reservation(&port, "wf-s", "check", unit, worktree.path());
        let mut settle = verdict_settle("wf-s", unit_run_id, json!({ "agentClaim": claim }));
        if outcome == "blocked" {
            settle["outcome"] = json!("blocked");
            settle["results"][0]["outcome"] = json!("blocked");
            settle["evaluations"] = json!([]);
        }
        port.settle(&reservation, &settle).unwrap();
        last_settle(root, "wf-s")
    };
    let build = |unit: &str| {
        port.admit(&proposal(
            "wf-s",
            "build",
            unit,
            &["a.txt"],
            worktree.path(),
        ))
        .unwrap()
    };

    let settled = check(
        "u1",
        "ur-1",
        json!({ "summary": "the file it names is gone" }),
        "blocked",
    );
    assert_eq!(settled["achieved"], json!([]), "{settled}");
    assert_eq!(refused_code(build("b1")), "entry-milestone-unmet");

    let one = json!({ "planCheck": {
        "stillNeeded": "yes, verify:the-row-is-open", "stillTrue": "yes, looks fine",
    } });
    let settled = check("u2", "ur-2", one, "pass");
    assert_eq!(
        settled["refused"][0]["reason"], "receipt-evidence-missing",
        "{settled}"
    );
    let gaps = settled["refused"][0]["evidenceGaps"].to_string();
    assert!(
        gaps.contains("still true") && !gaps.contains("still needed"),
        "{gaps}"
    );

    let both = json!({ "planCheck": {
        "stillNeeded": "yes, verify:the-row-is-open", "stillTrue": "yes, plans/261217-0000-p/plan.md",
    } });
    let settled = check("u3", "ur-3", both, "pass");
    assert_eq!(
        settled["achieved"][0]["milestone"], "plan-validated",
        "{settled}"
    );
    std::fs::write(&plan, "# p, edited\n").unwrap();
    assert_eq!(refused_code(build("b2")), "entry-milestone-stale");
}

#[test]
fn an_activity_s_persona_and_the_review_activity_s_persona_are_read_from_the_pinned_guide() {
    let project = tempfile::tempdir().unwrap();
    write_case_with(
        project.path(),
        "wf-p",
        "guide",
        json!({
            "kind": "guide",
            "milestones": [{ "id": "request-received" }],
            "activities": [
                { "id": "build", "entry": ["request-received"], "produces": [], "effects": "writes", "unit": { "pattern": "reviewed", "persona": "maker" } },
                { "id": "review", "entry": ["request-received"], "produces": [], "effects": "none", "proof": "review-verdict", "unit": { "persona": "critic", "seatPersonas": { "red-team": "breaker" } } },
                { "id": "look", "entry": ["request-received"], "produces": [], "effects": "none" }
            ],
            "decisions": [], "must": [], "closure": []
        }),
    );
    let read = |activity: &str| {
        fgos_workflow::admission::port::activity_unit_of(project.path(), "wf-p", activity).unwrap()
    };
    assert_eq!(
        read("build"),
        Some(
            json!({ "pattern": "reviewed", "params": {}, "persona": "maker", "checkerPersona": "critic", "seatPersonas": { "red-team": "breaker" } })
        )
    );
    assert_eq!(
        read("review"),
        Some(
            json!({ "persona": "critic", "checkerPersona": "critic", "seatPersonas": { "red-team": "breaker" } })
        )
    );
    assert_eq!(
        read("look"),
        Some(json!({ "checkerPersona": "critic", "seatPersonas": { "red-team": "breaker" } }))
    );
}

/// A check scoped to the plan is made once: a later case of the same plan, open source and other worktree included,
/// takes the milestone over while the plan says what was checked (the status and phase table the work-item door writes
/// apart) and main changed no file the plan names.
#[test]
fn a_plan_scoped_check_is_taken_over_until_the_plan_or_a_file_it_names_moves() {
    install_door_reading();
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let plan = |worktree: &Path, status: &str, phase: &str, scope: &str| {
        let dir = worktree.join("plans/261217-0000-p");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("plan.md"),
            format!(
                "---\nstatus: {status}\n---\n# p\n\n{scope} `src/a.rs` and `packages/b/`.\n\n\
                 | id | status |\n|---|---|\n| 1 | {phase} |\n"
            ),
        )
        .unwrap();
    };
    let guide = json!({
        "id": "t/deliver", "kind": "guide",
        "milestones": [{ "id": "request-received" }, { "id": "plan-validated" }],
        "activities": [{ "id": "check-plan", "proof": "plan-check", "scope": "plan",
            "entry": ["request-received"], "produces": ["plan-validated"], "effects": "none" }],
        "decisions": [], "must": [], "closure": []
    });
    write_case_with(root, "wf-first", "guide", guide.clone());
    let ledger = root.join(".fgos/workflow-runs/wf-first/events.jsonl");
    let text = std::fs::read_to_string(&ledger).unwrap().replace(
        "\"requestDigest\"",
        "\"guide\":{\"id\":\"t/deliver\"},\"plan\":{\"dir\":\"261217-0000-p\",\"mainCommit\":\"c1\"},\"requestDigest\"",
    );
    std::fs::write(&ledger, text).unwrap();
    let first = tempfile::tempdir().unwrap();
    plan(first.path(), "ready", "todo", "Change");
    write_unit_plan(root, "ur-c", "261217-0000-p", first.path());
    let port = CasePort::new(root, Machine::default());
    let check = admit_reservation(&port, "wf-first", "check-plan", "u1", first.path());
    let claim = json!({ "agentClaim": { "planCheck": {
        "stillNeeded": "evidence:row-open", "stillTrue": "verify:paths-read" } } });
    port.settle(&check, &verdict_settle("wf-first", "ur-c", claim))
        .unwrap();
    let settled = last_settle(root, "wf-first");
    assert_eq!(
        settled["achieved"][0]["subjectPlan"], "261217-0000-p",
        "{settled}"
    );

    let second = tempfile::tempdir().unwrap();
    let take = |changed: Option<Vec<&str>>| {
        let changed: Option<Vec<String>> =
            changed.map(|c| c.into_iter().map(str::to_string).collect());
        fgos_workflow::inherit::find_plan_inherit(
            root,
            &guide,
            "261217-0000-p",
            second.path(),
            &|since| {
                assert_eq!(
                    since, "c1",
                    "main is compared from the checked case's commit"
                );
                changed.clone()
            },
        )
    };
    // The door's writes are not a change of the plan.
    plan(second.path(), "in-progress", "done", "Change");
    let found = take(Some(vec!["docs/other.md", "plans/261217-0000-p/plan.md"])).unwrap();
    assert_eq!(found["fromCase"], "wf-first");
    assert_eq!(found["milestones"][0]["milestone"], "plan-validated");
    assert_eq!(found["milestones"][0]["checkedCommit"], "c1");
    // A named file, a file under a named directory, or history that cannot be read asks for a new check.
    for changed in [Some(vec!["src/a.rs"]), Some(vec!["packages/b/x.rs"]), None] {
        assert_eq!(take(changed.clone()), None, "{changed:?}");
    }
    plan(second.path(), "ready", "todo", "Rewrite");
    assert_eq!(take(Some(vec![])), None, "the plan's content changed");
}

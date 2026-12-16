//! The case ledger's write side against the bytes the Node writers produced (vectors recorded from
//! `src/workflow/{store,case-lock,case-runtime}.mjs` before they go): the append line, a gate-answer round and its
//! rendered answer file, the drain's `gate.answer`, tail recovery and the settle record. Timestamps are the only bytes
//! that differ between two runs, so both sides are compared with every ISO instant replaced.

use std::path::{Path, PathBuf};

use fgos_workflow::admission::consent::{ConsentPort, ConsentRefusal};
use fgos_workflow::close::{close_case_under_hold, prune_finished_cases, Closed, DAY_MS};
use fgos_workflow::ledger::read_events;
use fgos_workflow::ledger::write::{append_event, line_of};
use fgos_workflow::lock::{acquire_advance, try_acquire_advance};
use fgos_workflow::runtime::{
    drain_case_inbox, record_gate_answer_round, settle_record, GateAnswer,
};
use serde_json::{json, Value};

const CASE: &str = "wf-run-vec";

// Recorded from Node on 2026-12-15 (the first two ledger lines, the round, the answer file, the drain's line).
const START_LINE: &str = r#"{"seq":1,"ts":"2026-12-15T07:13:28.946Z","type":"workflow.start","payload":{"workflowRunId":"wf-run-vec","workflowId":"vec","workflow":{"id":"vec","steps":[{"id":"ask","dependsOn":[],"gate":{"kind":"human","mode":"input","question":"Which one?"}}]},"configSnapshot":null,"request":null,"stanceOptions":[],"contextRefs":[]}}"#;
const PARK_LINE: &str = r#"{"seq":2,"ts":"2026-12-15T07:13:29.408Z","type":"gate.park","payload":{"stepId":"ask","question":"Which one?","header":"H"}}"#;
const ROUND_FILE: &str = r#"{"stepId":"ask","occurrence":1,"round":1,"answer":"The second — \"β\"","approved":false,"settles":true,"mode":"input","question":"Which one?","subjectDigest":null,"answeredAt":"2026-12-15T07:13:29.481Z"}"#;
const ANSWER_LINE: &str = r#"{"seq":3,"ts":"2026-12-15T07:13:29.849Z","type":"gate.answer","payload":{"stepId":"ask","answer":"The second — \"β\"","approved":false,"answeredAt":"2026-12-15T07:13:29.481Z","occurrence":1,"round":1,"mode":"input","subjectDigest":null}}"#;
const RECOVERED_LINE: &str = r#"{"seq":4,"ts":"2026-12-15T07:13:30.545Z","type":"ledger.recovered","payload":{"droppedBytes":21}}"#;
const ANSWER_FILE: &str = "---\napproved: no\noccurrence: 1\nround: 1\nsubjectDigest: none\n---\n\n# Owner's answer at the \"ask\" gate\n\nThis is input from the owner of the Workflow run, given at a human gate; it is not output of another agent.\n\n- Workflow run: wf-run-vec\n- Step: ask\n- Answered by: the owner, through \"fgos workflow answer\"\n\n## Question\n\nWhich one?\n\n## Rounds\n\n### Round at 2026-12-15T07:13:29.481Z (Clarification)\n\n- Approved: no\n\n#### Answer\n\nThe second — \"β\"\n";
const SETTLE: &str = r#"{"reservationId":"r-1","activity":"build","unitId":null,"unitRunId":"u-1","outcome":"pass","receipts":[],"achieved":["m"],"seatLaunchesUsed":2,"frameExhausted":true,"gate":{"kind":"g"},"blind":false,"settledAt":"2026-12-15T07:13:30.592Z"}"#;

/// `text` with every `YYYY-MM-DDTHH:MM:SS.mmmZ` replaced by `<ts>`.
fn untimed(text: &str) -> String {
    let shape = b"dddd-dd-ddTdd:dd:dd.dddZ";
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        let fits = bytes.len() - i >= shape.len()
            && shape.iter().zip(&bytes[i..]).all(|(s, b)| {
                if *s == b'd' {
                    b.is_ascii_digit()
                } else {
                    s == b
                }
            });
        if fits {
            out.extend_from_slice(b"<ts>");
            i += shape.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

struct NoDoor;
impl ConsentPort for NoDoor {
    fn require(&self, _subject: &Value) -> Result<Value, ConsentRefusal> {
        Err(ConsentRefusal {
            code: "consent-missing".into(),
            detail: "none".into(),
        })
    }
}

struct Granted;
impl ConsentPort for Granted {
    fn require(&self, _subject: &Value) -> Result<Value, ConsentRefusal> {
        Ok(json!({ "askId": "q-granted" }))
    }
}

/// A project whose case `CASE` holds the recorded start and park lines.
fn parked_case() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let run = tmp.path().join(".fgos/workflow-runs").join(CASE);
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(
        run.join("events.jsonl"),
        format!("{START_LINE}\n{PARK_LINE}\n"),
    )
    .unwrap();
    (tmp, run)
}

fn ledger(run: &Path) -> String {
    std::fs::read_to_string(run.join("events.jsonl")).unwrap()
}

fn input_answer(answer: &str) -> GateAnswer<'_> {
    GateAnswer {
        step_id: "ask",
        answer,
        approved: false,
        grant: None,
        question: json!("Which one?"),
        subject_digest: None,
        mode: "input",
    }
}

#[test]
fn an_append_line_is_the_bytes_node_writes() {
    let payload: Value =
        serde_json::from_str(r#"{"stepId":"ask","question":"Which one?","header":"H"}"#).unwrap();
    assert_eq!(
        line_of(2, "2026-12-15T07:13:29.408Z", "gate.park", payload),
        format!("{PARK_LINE}\n")
    );
}

#[test]
fn an_answer_is_kept_as_a_round_and_the_next_hold_folds_it_into_the_ledger_as_node_does() {
    let (tmp, run) = parked_case();
    let events = read_events(tmp.path(), CASE, false).unwrap();
    let kept = record_gate_answer_round(
        tmp.path(),
        CASE,
        &events,
        &input_answer("The second — \"β\""),
        &NoDoor,
    )
    .unwrap();
    assert_eq!(
        kept,
        json!({ "stepId": "ask", "occurrence": 1, "round": 1, "settles": true })
    );
    let round = std::fs::read_to_string(run.join("gate-answers/ask.rounds/1-1.json")).unwrap();
    assert_eq!(untimed(&round), untimed(ROUND_FILE));
    assert_eq!(
        untimed(&std::fs::read_to_string(run.join("gate-answers/ask.md")).unwrap()),
        untimed(ANSWER_FILE)
    );
    assert_eq!(
        ledger(&run),
        format!("{START_LINE}\n{PARK_LINE}\n"),
        "an answer never writes the ledger itself"
    );

    // A settling answer closes the occurrence until the gate parks again.
    let again =
        record_gate_answer_round(tmp.path(), CASE, &events, &input_answer("other"), &NoDoor)
            .unwrap_err();
    assert_eq!(again.code, "gate-already-answered");

    let hold = acquire_advance(tmp.path(), CASE, None).unwrap();
    let drained = drain_case_inbox(tmp.path(), &hold, &NoDoor).unwrap();
    assert_eq!(
        drained,
        json!({ "settles": 0, "answers": 1, "refused": [], "skipped": [] })
    );
    assert_eq!(
        untimed(&ledger(&run)),
        untimed(&format!("{START_LINE}\n{PARK_LINE}\n{ANSWER_LINE}\n"))
    );
    // Idempotent: the round is on the ledger now.
    assert_eq!(
        drain_case_inbox(tmp.path(), &hold, &NoDoor).unwrap()["answers"],
        json!(0)
    );
    hold.release();
}

#[test]
fn a_hold_drops_an_unterminated_tail_and_records_how_many_bytes_went() {
    let (tmp, run) = parked_case();
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(run.join("events.jsonl"))
        .unwrap();
    std::io::Write::write_all(&mut file, br#"{"seq":3,"ts":"x","ty"#).unwrap();
    assert_eq!(
        read_events(tmp.path(), CASE, false).unwrap_err().code,
        "workflow-ledger-unterminated"
    );
    let hold = try_acquire_advance(tmp.path(), CASE, None)
        .unwrap()
        .expect("the lock is free");
    let recovered = RECOVERED_LINE.replace("\"seq\":4", "\"seq\":3");
    assert_eq!(
        untimed(&ledger(&run)),
        untimed(&format!("{START_LINE}\n{PARK_LINE}\n{recovered}\n"))
    );
    // While it is held, a second taker is refused by name.
    assert!(try_acquire_advance(tmp.path(), CASE, None)
        .unwrap()
        .is_none());
    assert_eq!(
        acquire_advance(tmp.path(), CASE, None).unwrap_err().code,
        "case-advance-busy"
    );
    append_event(
        tmp.path(),
        &hold,
        "step.complete",
        json!({ "stepId": "ask" }),
    )
    .unwrap();
    assert_eq!(read_events(tmp.path(), CASE, false).unwrap().len(), 4);
    drop(hold);
    assert!(
        try_acquire_advance(tmp.path(), CASE, None)
            .unwrap()
            .is_some(),
        "dropping the hold lets go"
    );
}

#[test]
fn a_case_that_does_not_exist_is_never_brought_back_by_taking_its_lock() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(
        try_acquire_advance(tmp.path(), "wf-run-none", None)
            .unwrap_err()
            .code,
        "case-not-found"
    );
    assert!(!tmp.path().join(".fgos/workflow-runs/wf-run-none").exists());
}

#[test]
fn the_settle_record_has_node_s_fields_in_node_s_order() {
    let settle = settle_record(
        &json!({ "reservationId": "r-1", "activity": "build", "blind": false }),
        &json!({ "unitRunId": "u-1", "outcome": "pass", "seatLaunchesUsed": 2, "frameExhausted": true, "gate": { "kind": "g" } }),
        json!(["m"]),
        json!([]),
    );
    assert_eq!(untimed(&settle.to_string()), untimed(SETTLE));
}

#[test]
fn an_approval_needs_the_door_s_grant_and_a_round_the_door_does_not_hold_stays_refused() {
    let (tmp, run) = parked_case();
    // A consent gate: the same case with the gate's mode changed.
    let consent_start = START_LINE.replace("\"mode\":\"input\"", "\"mode\":\"consent\"");
    std::fs::write(
        run.join("events.jsonl"),
        format!("{consent_start}\n{PARK_LINE}\n"),
    )
    .unwrap();
    let events = read_events(tmp.path(), CASE, false).unwrap();
    let approval = GateAnswer {
        approved: true,
        mode: "consent",
        ..input_answer("yes")
    };
    assert_eq!(
        record_gate_answer_round(tmp.path(), CASE, &events, &approval, &NoDoor)
            .unwrap_err()
            .code,
        "consent-missing"
    );
    let granted = GateAnswer {
        grant: Some("q-abc"),
        ..approval
    };
    record_gate_answer_round(tmp.path(), CASE, &events, &granted, &NoDoor).unwrap();
    let hold = acquire_advance(tmp.path(), CASE, None).unwrap();
    let drained = drain_case_inbox(tmp.path(), &hold, &NoDoor).unwrap();
    assert_eq!(drained["answers"], json!(0));
    assert!(drained["refused"][0]["problem"]
        .as_str()
        .unwrap()
        .contains("holds no grant for its approval (consent-missing)"));
    let drained = drain_case_inbox(tmp.path(), &hold, &Granted).unwrap();
    assert_eq!(drained["answers"], json!(1));
    let last = read_events(tmp.path(), CASE, false).unwrap().pop().unwrap();
    assert_eq!(last["payload"]["grant"], json!("q-abc"));
}

#[test]
fn a_settle_pending_file_naming_no_reservation_and_one_that_is_no_file_are_skipped_and_named() {
    let (tmp, run) = parked_case();
    let pending = run.join("settle-pending");
    std::fs::create_dir_all(pending.join("dir.json")).unwrap();
    std::fs::write(pending.join("r-x.json"), r#"{"reservationId":"r-x"}"#).unwrap();
    let hold = acquire_advance(tmp.path(), CASE, None).unwrap();
    let drained = drain_case_inbox(tmp.path(), &hold, &NoDoor).unwrap();
    assert_eq!(
        drained["skipped"],
        json!([
            { "file": "settle-pending/dir.json", "problem": "it is not a regular file (a pipe, a link or a directory)" },
            { "file": "settle-pending/r-x.json", "problem": "it settles a reservation this case never made" },
        ])
    );
}

#[test]
fn a_finished_case_closes_once_and_a_prune_past_its_age_removes_it_whole() {
    let (tmp, run) = parked_case();
    let events = read_events(tmp.path(), CASE, false).unwrap();
    record_gate_answer_round(tmp.path(), CASE, &events, &input_answer("one"), &NoDoor).unwrap();
    let hold = acquire_advance(tmp.path(), CASE, Some(&NoDoor)).unwrap();
    assert_eq!(
        close_case_under_hold(tmp.path(), &hold, Some("done")).unwrap(),
        Closed::Done {
            unbound: vec![],
            kept: vec![]
        }
    );
    assert_eq!(
        close_case_under_hold(tmp.path(), &hold, None).unwrap(),
        Closed::AlreadyClosed
    );
    hold.release();
    let closed = read_events(tmp.path(), CASE, false).unwrap().pop().unwrap();
    assert_eq!(closed["type"], json!("case.closed"));
    assert_eq!(closed["payload"]["reason"], json!("done"));

    let now = fgos_host_runtime::civil_time::parse_rfc3339_millis(
        closed["payload"]["closedAt"].as_str().unwrap(),
    )
    .unwrap();
    let young = prune_finished_cases(tmp.path(), 14 * DAY_MS, true, now, &NoDoor).unwrap();
    assert_eq!(
        young.kept,
        vec![json!({ "id": CASE, "reason": "too-recent" })]
    );
    let dry = prune_finished_cases(tmp.path(), DAY_MS, false, now + 2 * DAY_MS, &NoDoor).unwrap();
    assert_eq!(dry.cases, vec![CASE.to_string()]);
    assert!(run.exists(), "a dry run removes nothing");
    let applied =
        prune_finished_cases(tmp.path(), DAY_MS, true, now + 2 * DAY_MS, &NoDoor).unwrap();
    assert_eq!(applied.cases, vec![CASE.to_string()]);
    assert!(applied.bytes > 0);
    assert!(!run.exists());
    let leftovers: Vec<_> = std::fs::read_dir(tmp.path().join(".fgos/workflow-runs"))
        .unwrap()
        .collect();
    assert!(leftovers.is_empty(), "nothing of the case is left");
}

#[test]
fn a_worktree_binds_under_the_hold_unbinds_by_generation_and_a_crash_s_pending_record_is_settled() {
    use fgos_workflow::bindings::{
        bind_worktree, create_pending_binding, read_binding, repair_case_bindings, unbind_worktree,
        Bound, Pending,
    };
    let (tmp, _) = parked_case();
    let worktree = tempfile::tempdir().unwrap();
    let hold = acquire_advance(tmp.path(), CASE, None).unwrap();
    let Bound::Held {
        key,
        generation,
        already: false,
    } = bind_worktree(tmp.path(), &hold, worktree.path(), None, None).unwrap()
    else {
        panic!("the free worktree binds");
    };
    assert_eq!(generation, 1);
    assert_eq!(
        read_binding(tmp.path(), worktree.path(), Some(CASE)).answer,
        "bound"
    );
    assert_eq!(
        read_binding(tmp.path(), worktree.path(), Some("wf-run-other")).answer,
        "worktree-already-bound"
    );
    assert!(matches!(
        bind_worktree(tmp.path(), &hold, worktree.path(), None, None).unwrap(),
        Bound::Held { already: true, .. }
    ));
    assert_eq!(
        unbind_worktree(tmp.path(), &hold, &json!(2), &key, None).unwrap(),
        Some("generation-mismatch")
    );
    assert_eq!(
        unbind_worktree(tmp.path(), &hold, &json!(1), &key, None).unwrap(),
        None
    );
    assert_eq!(
        read_binding(tmp.path(), worktree.path(), Some(CASE)).answer,
        "unbound"
    );
    let bindings: Vec<Value> = read_events(tmp.path(), CASE, false)
        .unwrap()
        .into_iter()
        .filter(|e| e["type"] == "binding")
        .collect();
    assert_eq!(
        bindings
            .iter()
            .map(|e| e["payload"]["state"].clone())
            .collect::<Vec<_>>(),
        vec![json!("bound"), json!("unbound")]
    );

    // A pending record no `binding` event ever followed reached nothing: the case's next hold removes it.
    let Pending::Created { key, .. } =
        create_pending_binding(tmp.path(), CASE, 5, worktree.path(), None, None).unwrap()
    else {
        panic!("the record is made");
    };
    let events = read_events(tmp.path(), CASE, false).unwrap();
    assert_eq!(
        repair_case_bindings(tmp.path(), &hold, &events).unwrap(),
        vec![(key, "removed")]
    );
    assert_eq!(
        read_binding(tmp.path(), worktree.path(), Some(CASE)).answer,
        "unbound"
    );
}

//! The case state the Node Workflow tests owned before `src/workflow` went: why a prune keeps a case, gate-answer
//! rounds and the release of a dead controller's reservation, worktree binding records, the inherit refusals, subject
//! digests, a ledger read meeting an append in flight, the `advance` lock against a deleted, killed or merely read
//! holder, the legacy `refused` step outcome, a debate's judge ruling and the `acceptOutcomes` refusal. Each test names
//! the Node test it replaces in its doc line.
//!
//! A few proofs need a second process (a killed holder, a confined reader): the test binary runs itself with one
//! `#[ignore]`d child test selected and the inputs in the environment.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Barrier;
use std::time::{Duration, Instant, UNIX_EPOCH};

use fgos_holder_lock::{Acquire, Handle, Mode, Resource, Wait};
use fgos_workflow::admission::consent::{ConsentPort, ConsentRefusal};
use fgos_workflow::bindings::{
    bind_worktree, bindings_dir, commit_binding, create_pending_binding, read_binding,
    repair_case_bindings, unbind_worktree, Bound, Pending, SENTINEL_NAME,
};
use fgos_workflow::close::{prune_finished_cases, Pruned, DAY_MS};
use fgos_workflow::digests::{digest_subject, Subject};
use fgos_workflow::handoff::{
    accept_outcomes_refusal, assert_workflow_accept_outcomes, build_unit_handoff,
};
use fgos_workflow::inherit::inherit_from;
use fgos_workflow::ledger::write::{append_event, line_of};
use fgos_workflow::ledger::{events_file, project_workflow_state, read_events};
use fgos_workflow::lock::{
    acquire_advance, advance_report, live_advance_holder, try_acquire_advance,
};
use fgos_workflow::projection::read_case_projection;
use fgos_workflow::runtime::{
    apply_settle, drain_case_inbox, record_gate_answer_round, unconsumed_gate_rounds, GateAnswer,
};
use serde_json::{json, Value};

// ---- fixtures -----------------------------------------------------------------------------------------------------

const TS: &str = "2026-01-01T00:00:00.000Z";
const GRANT: &str = "q-owner-grant";
const CHILD_ENV: &str = "FGOS_CASE_STATE_CHILD";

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
        Ok(json!({ "askId": GRANT }))
    }
}

fn ev(kind: &str, payload: Value) -> Value {
    json!({ "type": kind, "payload": payload })
}

fn run_dir(root: &Path, id: &str) -> PathBuf {
    root.join(".fgos/workflow-runs").join(id)
}

/// A ledger of `events`, each stamped with its own `ts` or [`TS`].
fn write_ledger(root: &Path, id: &str, events: &[Value]) {
    let dir = run_dir(root, id);
    std::fs::create_dir_all(&dir).unwrap();
    let text: String = events
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let ts = e.get("ts").and_then(Value::as_str).unwrap_or(TS);
            line_of(i + 1, ts, e["type"].as_str().unwrap(), e["payload"].clone())
        })
        .collect();
    std::fs::write(dir.join("events.jsonl"), text).unwrap();
}

fn events_of(root: &Path, id: &str) -> Vec<Value> {
    read_events(root, id, false).unwrap()
}

fn guide() -> Value {
    json!({
        "id": "case-fixture", "kind": "guide",
        "milestones": [{ "id": "request-received" }, { "id": "decisions-locked" }, { "id": "plan-validated" }, { "id": "child-built", "subject": "the tested paths" }],
        "activities": [
            { "id": "judge", "entry": ["request-received"], "produces": ["decisions-locked"], "effects": "none", "unit": { "pattern": "solo" } },
            { "id": "validate", "entry": ["decisions-locked"], "produces": ["plan-validated"], "effects": "none", "unit": { "pattern": "solo" } },
            { "id": "build-a", "entry": ["plan-validated"], "produces": ["child-built"], "effects": "writes", "unit": { "pattern": "solo" } }
        ],
        "decisions": [], "must": [], "closure": []
    })
}

fn sha256_text(text: &str) -> String {
    use sha2::Digest;
    let hex: String = sha2::Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

/// The start and `case.opened` lines of a guide case.
fn case_head(id: &str, request: &str) -> Vec<Value> {
    let guide = guide();
    let sha = fgos_workflow::definition::json_sha256(&guide);
    vec![
        ev(
            "workflow.start",
            json!({ "workflowRunId": id, "workflowId": "case-fixture", "workflow": { "id": "case-fixture", "steps": [], "guide": guide } }),
        ),
        ev(
            "case.opened",
            json!({ "caseId": id, "kind": "guide", "guide": { "id": "case-fixture", "sha256": sha }, "frame": { "dispatches": 8 }, "requestDigest": sha256_text(request), "baseCommit": "c0ffee" }),
        ),
    ]
}

fn open_case(root: &Path, id: &str) {
    write_ledger(root, id, &case_head(id, "Ship the change"));
}

fn kept_of(pruned: &Pruned) -> BTreeMap<String, String> {
    pruned
        .kept
        .iter()
        .map(|k| {
            (
                k["id"].as_str().unwrap().to_string(),
                k["reason"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

// ---- 1. close.rs: why a prune keeps a case ----------------------------------------------------------------------

/// 2026-06-01T00:00:00.000Z, the clock every prune below reads.
const NOW: i64 = 1_780_272_000_000;

fn iso_days_ago(days: i64) -> String {
    let at = UNIX_EPOCH + Duration::from_millis((NOW - days * DAY_MS) as u64);
    fgos_host_runtime::civil_time::format_system_time_utc(at)
}

/// A case whose ledger names `units` by settles and, given `closed_days_ago`, was closed then.
fn case_naming(root: &Path, id: &str, units: &[&str], closed_days_ago: Option<i64>) {
    let mut events = case_head(id, "Ship the change");
    for (i, unit) in units.iter().enumerate() {
        events.push(ev(
            "settle",
            json!({ "reservationId": format!("r{i}"), "outcome": "pass", "unitRunId": unit }),
        ));
    }
    if let Some(days) = closed_days_ago {
        events.push(ev("case.closed", json!({ "closedAt": iso_days_ago(days) })));
    }
    write_ledger(root, id, &events);
}

/// A Unit run of `case_id` on disk: a record naming the case, a 1000-byte report, and a summary unless unsettled.
fn unit_run(root: &Path, id: &str, case_id: &str, settled: bool) -> PathBuf {
    let dir = root.join(".fgos/assignments").join(id);
    std::fs::create_dir_all(dir.join("outbox")).unwrap();
    std::fs::write(dir.join("outbox/report.md"), "x".repeat(1000)).unwrap();
    std::fs::write(
        dir.join("unit.json"),
        json!({ "workflow": { "caseId": case_id, "activity": "scout", "reservationId": "r1" } })
            .to_string(),
    )
    .unwrap();
    if settled {
        std::fs::write(dir.join("unit-summary.json"), r#"{"outcome":"pass"}"#).unwrap();
    }
    dir
}

/// A ledger that stays never names a Unit run directory that is gone: a case goes whole or keeps every run it names.
fn assert_ledgers_name_only_present_runs(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root.join(".fgos/workflow-runs")) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let id = entry.file_name().to_string_lossy().into_owned();
        let Ok(events) = read_events(root, &id, false) else {
            continue;
        };
        for e in events {
            if let Some(unit) = e["payload"]["unitRunId"].as_str() {
                assert!(
                    root.join(".fgos/assignments").join(unit).exists(),
                    "ledger of {id} names the removed Unit run {unit}"
                );
            }
        }
    }
}

fn prune(root: &Path, apply: bool, now: i64) -> Pruned {
    let pruned = prune_finished_cases(root, 14 * DAY_MS, apply, now, &NoDoor).unwrap();
    assert_ledgers_name_only_present_runs(root);
    pruned
}

/// case-close.test.mjs: "a case closed long ago goes with the Unit runs it names, and a recent or open one stays",
/// "a dry run reports what would go and removes nothing", "a failed run that was never closed stays".
#[test]
fn a_prune_takes_an_old_closed_case_whole_and_keeps_an_open_or_failed_case_not_finished_and_a_recent_one_too_recent(
) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-old", &["u-old-1", "u-old-2"], Some(30));
    let old_units = ["u-old-1", "u-old-2"].map(|id| unit_run(root, id, "wf-old", true));
    case_naming(root, "wf-recent", &["u-recent"], Some(2));
    let recent_unit = unit_run(root, "u-recent", "wf-recent", true);
    case_naming(root, "wf-open", &["u-open"], None);
    let open_unit = unit_run(root, "u-open", "wf-open", true);
    let mut failed = case_head("wf-failed", "x");
    failed.push(ev("workflow.fail", json!({ "reason": "x" })));
    write_ledger(root, "wf-failed", &failed);
    let plain = unit_run(root, "plain-run", "no-case", true);

    let dry = prune(root, false, NOW);
    assert_eq!(dry.cases, ["wf-old"]);
    assert_eq!(dry.unit_runs, ["u-old-1", "u-old-2"]);
    assert!(dry.bytes >= 2000);
    assert!(
        run_dir(root, "wf-old").exists() && old_units.iter().all(|d| d.exists()),
        "a dry run removes nothing"
    );

    let applied = prune(root, true, NOW);
    assert_eq!(applied.cases, ["wf-old"]);
    let mut runs = applied.unit_runs.clone();
    runs.sort();
    assert_eq!(runs, ["u-old-1", "u-old-2"]);
    assert!(applied.bytes >= 2000);
    assert!(!run_dir(root, "wf-old").exists());
    assert!(old_units.iter().all(|d| !d.exists()));
    for dir in [&recent_unit, &open_unit, &plain] {
        assert!(dir.exists(), "{}", dir.display());
    }
    let kept = kept_of(&applied);
    assert_eq!(kept["wf-recent"], "too-recent");
    assert_eq!(kept["wf-open"], "not-finished");
    assert_eq!(
        kept["wf-failed"], "not-finished",
        "a failed case may be reopened"
    );
    assert!(run_dir(root, "wf-failed").exists());
}

/// case-close.test.mjs: "a Unit run an open case names stays while the closed case that also names it goes", "a closed
/// case an open case inherits from or reads an answer of stays".
#[test]
fn a_run_or_a_case_another_ledger_names_stays_named_by_other_case() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-old", &["shared", "mine"], Some(30));
    let shared = unit_run(root, "shared", "wf-old", true);
    let mine = unit_run(root, "mine", "wf-old", true);
    case_naming(root, "wf-sharer", &["shared"], None);
    case_naming(root, "wf-source", &[], Some(30));
    case_naming(root, "wf-answered", &[], Some(30));
    let mut heir = case_head("wf-heir", "Ship the change");
    heir.push(ev(
        "case.opened.note",
        json!({ "inherits": { "fromCase": "wf-source" } }),
    ));
    heir.push(ev(
        "route",
        json!({ "refs": ["gate-answer:wf-answered/step-a"] }),
    ));
    write_ledger(root, "wf-heir", &heir);

    let result = prune(root, true, NOW);
    assert_eq!(result.cases, ["wf-old"]);
    assert_eq!(result.unit_runs, ["mine"]);
    assert!(shared.exists() && !mine.exists());
    let kept = kept_of(&result);
    assert_eq!(kept["shared"], "named-by-other-case");
    assert_eq!(kept["wf-source"], "named-by-other-case");
    assert_eq!(kept["wf-answered"], "named-by-other-case");
}

/// case-close.test.mjs: "a case a worktree binding names stays".
#[test]
fn a_case_a_binding_record_names_stays_binding_held() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-old", &[], Some(30));
    std::fs::create_dir_all(bindings_dir(root)).unwrap();
    std::fs::write(
        bindings_dir(root).join("k1.json"),
        r#"{"caseId":"wf-old","generation":1,"state":"committed"}"#,
    )
    .unwrap();
    let result = prune(root, true, NOW);
    assert!(result.cases.is_empty());
    assert_eq!(kept_of(&result)["wf-old"], "binding-held");
}

/// case-close.test.mjs: "a Unit run Execution keeps holds back its whole case: the ledger and its sibling runs stay"
/// (here kept because it is unsettled; every keep reason of a run is Execution's own proof).
#[test]
fn a_run_execution_keeps_holds_back_its_case_unit_run_kept_and_its_siblings_case_kept_in_a_dry_run_too(
) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-held", &["u-unsettled", "u-sibling"], Some(30));
    unit_run(root, "u-unsettled", "wf-held", false);
    let sibling = unit_run(root, "u-sibling", "wf-held", true);
    let dry = prune(root, false, NOW);
    let applied = prune(root, true, NOW);
    assert!(applied.cases.is_empty() && applied.unit_runs.is_empty() && dry.unit_runs.is_empty());
    assert_eq!(
        dry.kept, applied.kept,
        "a dry run and an apply say the same"
    );
    let kept = kept_of(&applied);
    assert_eq!(kept["u-unsettled"], "unsettled");
    assert_eq!(kept["u-sibling"], "case-kept");
    assert_eq!(kept["wf-held"], "unit-run-kept");
    assert!(sibling.exists() && run_dir(root, "wf-held").exists());
}

/// case-close.test.mjs: "a case whose advance is held stays".
#[test]
fn a_case_whose_advance_another_holder_has_stays_advance_held() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-old", &[], Some(30));
    let hold = acquire_advance(root, "wf-old", None).unwrap();
    let result = prune(root, true, NOW);
    assert!(result.cases.is_empty());
    assert_eq!(kept_of(&result)["wf-old"], "advance-held");
    assert!(run_dir(root, "wf-old").exists());
    drop(hold);
}

/// case-close.test.mjs: "a ledger that names a Unit run whose record names another case does not delete it", "a
/// ledger that does not fold cleanly stays even when its close time is old", "a run that finished without any case
/// events goes once it is old enough".
#[test]
fn a_run_of_another_case_stays_names_other_case_a_corrupt_ledger_stays_unreadable_and_an_old_playbook_run_goes(
) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-old", &["theirs", "mine"], Some(30));
    let theirs = unit_run(root, "theirs", "some-other-case", true);
    let mine = unit_run(root, "mine", "wf-old", true);
    case_naming(root, "wf-corrupt", &[], Some(30));
    let corrupt = events_file(root, "wf-corrupt").unwrap();
    let mut text = std::fs::read_to_string(&corrupt).unwrap();
    text.push_str("{\"not\":\"an event\"}\n");
    std::fs::write(&corrupt, text).unwrap();
    write_ledger(
        root,
        "wf-playbook",
        &[
            ev(
                "workflow.start",
                json!({ "workflowRunId": "wf-playbook", "workflowId": "p", "workflow": { "id": "p", "steps": [] } }),
            ),
            json!({ "type": "workflow.complete", "ts": iso_days_ago(0), "payload": { "outcome": "pass" } }),
        ],
    );

    let result = prune(root, true, NOW);
    assert_eq!(result.cases, ["wf-old"]);
    assert_eq!(result.unit_runs, ["mine"]);
    let kept = kept_of(&result);
    assert_eq!(kept["theirs"], "names-other-case");
    assert_eq!(kept["wf-corrupt"], "unreadable");
    assert_eq!(kept["wf-playbook"], "too-recent");
    assert!(theirs.exists() && !mine.exists() && run_dir(root, "wf-corrupt").exists());

    let later = prune(root, true, NOW + 15 * DAY_MS);
    assert_eq!(later.cases, ["wf-playbook"]);
    assert!(!run_dir(root, "wf-playbook").exists());
}

/// Whether this process may write into a directory it made read-only (root may).
fn writes_through_read_only(dir: &Path) -> bool {
    let probe = dir.join(".probe");
    let wrote = std::fs::write(&probe, "x").is_ok();
    let _ = std::fs::remove_file(&probe);
    wrote
}

/// case-close.test.mjs: "a Unit run that cannot be removed leaves the ledger to name what is still there".
#[cfg(unix)]
#[test]
fn a_run_that_cannot_be_removed_stays_delete_failed_and_its_ledger_stays_to_name_it() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-old", &["first", "second"], Some(30));
    let first = unit_run(root, "first", "wf-old", true);
    let second = unit_run(root, "second", "wf-old", true);
    std::fs::set_permissions(&second, std::fs::Permissions::from_mode(0o500)).unwrap();
    if writes_through_read_only(&second) {
        std::fs::set_permissions(&second, std::fs::Permissions::from_mode(0o700)).unwrap();
        eprintln!("skipped: this process writes through a read-only directory (root)");
        return;
    }
    let result = prune_finished_cases(root, 14 * DAY_MS, true, NOW, &NoDoor).unwrap();
    std::fs::set_permissions(&second, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(result.cases.is_empty());
    let kept = kept_of(&result);
    assert_eq!(kept["second"], "delete-failed");
    assert_eq!(kept["wf-old"], "unit-run-kept");
    assert!(!first.exists() && second.exists() && run_dir(root, "wf-old").exists());

    // A failed removal that took the run's record with it: the run stays, and so does the ledger.
    std::fs::remove_file(second.join("unit.json")).unwrap();
    let retry = prune_finished_cases(root, 14 * DAY_MS, true, NOW, &NoDoor).unwrap();
    assert!(retry.cases.is_empty());
    let kept = kept_of(&retry);
    assert_eq!(kept["second"], "unit-record-missing");
    assert_eq!(kept["wf-old"], "unit-run-kept");
    assert!(second.exists());
}

/// case-close.test.mjs: "concurrent prunes remove each directory once, finish, and report no failure".
#[test]
fn concurrent_prunes_remove_each_case_once_and_report_nothing_but_advance_held() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let ids: Vec<String> = (0..24).map(|i| format!("wf-c{i}")).collect();
    for (i, id) in ids.iter().enumerate() {
        let unit = format!("c{i}");
        case_naming(root, id, &[&unit], Some(30));
        unit_run(root, &unit, id, true);
    }
    let barrier = Barrier::new(4);
    let results: Vec<Pruned> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    barrier.wait();
                    prune_finished_cases(root, 14 * DAY_MS, true, NOW, &NoDoor).unwrap()
                })
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).collect()
    });
    let mut removed: Vec<String> = results.iter().flat_map(|r| r.cases.clone()).collect();
    removed.sort();
    let mut expected = ids.clone();
    expected.sort();
    assert_eq!(removed, expected, "each case is removed exactly once");
    let reasons: Vec<&Value> = results
        .iter()
        .flat_map(|r| r.kept.iter())
        .filter(|k| k["reason"] != "advance-held")
        .collect();
    assert!(reasons.is_empty(), "{reasons:?}");
    assert!(ids.iter().all(|id| !run_dir(root, id).exists()));
    assert_eq!(
        std::fs::read_dir(root.join(".fgos/assignments"))
            .unwrap()
            .count(),
        0
    );
}

/// case-close.test.mjs: "what a stopped prune left off the case path goes with the next applied prune, never with a dry
/// run", "an age that is not a non-negative number is refused".
#[test]
fn what_a_stopped_prune_left_goes_with_the_next_applied_prune_only_and_a_negative_age_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    case_naming(root, "wf-recent", &[], Some(1));
    let leftover = root.join(".fgos/workflow-runs/.wf-recent.removing-4242-abc123");
    std::fs::create_dir_all(leftover.join("locks")).unwrap();
    std::fs::write(leftover.join("events.jsonl"), "").unwrap();
    let only_recent = vec![json!({ "id": "wf-recent", "reason": "too-recent" })];
    let dry = prune(root, false, NOW);
    assert_eq!(
        (dry.cases.len(), &dry.kept),
        (0, &only_recent),
        "the renamed directory is no case"
    );
    assert!(leftover.exists());
    let applied = prune(root, true, NOW);
    assert_eq!((applied.cases.len(), &applied.kept), (0, &only_recent));
    assert!(!leftover.exists());
    assert!(
        run_dir(root, "wf-recent").exists(),
        "a live case next to it is untouched"
    );
    assert_eq!(
        prune_finished_cases(root, -1, false, NOW, &NoDoor)
            .unwrap_err()
            .code,
        "invalid-prune-age"
    );
}

// ---- 2. runtime.rs: gate rounds and dead reservations -----------------------------------------------------------

/// A playbook run whose consent gate `ok` is parked after step `a` completed.
fn gated_run(root: &Path, id: &str) {
    write_ledger(
        root,
        id,
        &[
            ev(
                "workflow.start",
                json!({ "workflowRunId": id, "workflowId": "gate-rounds", "workflow": { "id": "gate-rounds", "steps": [
                    { "id": "a", "dependsOn": [] },
                    { "id": "ok", "dependsOn": ["a"], "gate": { "kind": "human", "question": "Approve the copy?" } }
                ] } }),
            ),
            ev("step.complete", json!({ "stepId": "a", "outcome": "pass" })),
            ev(
                "gate.park",
                json!({ "stepId": "ok", "question": "Approve the copy?" }),
            ),
        ],
    );
}

fn answer_of<'a>(
    step_id: &'a str,
    answer: &'a str,
    approved: bool,
    digest: Option<&'a str>,
) -> GateAnswer<'a> {
    GateAnswer {
        step_id,
        answer,
        approved,
        grant: approved.then_some(GRANT),
        question: json!("Approve the copy?"),
        subject_digest: digest,
        mode: "consent",
    }
}

fn answer(root: &Path, id: &str, given: &GateAnswer<'_>) -> Result<Value, String> {
    record_gate_answer_round(root, id, &events_of(root, id), given, &Granted)
        .map_err(|e| e.code.to_string())
}

fn drain(root: &Path, id: &str) -> Value {
    let hold = acquire_advance(root, id, None).unwrap();
    drain_case_inbox(root, &hold, &Granted).unwrap()
}

fn answers_on_ledger(root: &Path, id: &str) -> Vec<Value> {
    events_of(root, id)
        .into_iter()
        .filter(|e| e["type"] == "gate.answer")
        .collect()
}

/// case-runtime.test.mjs: "two processes answering one gate at once: exactly one round file is made, the other is
/// refused by name" (threads of one process: the round file's exclusive create is the mutex either way).
#[test]
fn concurrent_answers_to_one_gate_keep_exactly_one_round_and_refuse_the_rest_gate_already_answered()
{
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    gated_run(root, "wf-gate");
    let events = events_of(root, "wf-gate");
    let barrier = Barrier::new(3);
    let outcomes: Vec<Result<Value, String>> = std::thread::scope(|s| {
        let answerers: Vec<_> = (0..3)
            .map(|_| {
                s.spawn(|| {
                    barrier.wait();
                    let given = answer_of("ok", "looks right", true, Some("sha256:copy"));
                    record_gate_answer_round(root, "wf-gate", &events, &given, &Granted)
                        .map_err(|e| e.code.to_string())
                })
            })
            .collect();
        answerers.into_iter().map(|a| a.join().unwrap()).collect()
    });
    assert_eq!(
        outcomes.iter().filter(|o| o.is_ok()).count(),
        1,
        "{outcomes:?}"
    );
    assert!(
        outcomes
            .iter()
            .filter_map(|o| o.as_ref().err())
            .all(|code| code == "gate-already-answered"),
        "{outcomes:?}"
    );
    let rounds = run_dir(root, "wf-gate").join("gate-answers/ok.rounds");
    assert_eq!(std::fs::read_dir(rounds).unwrap().count(), 1);
}

/// case-runtime.test.mjs: "a clarification does not settle the gate: rounds accumulate in one file until an approval,
/// then it is immutable".
#[test]
fn clarifications_accumulate_as_rounds_until_an_approval_settles_the_gate() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    gated_run(root, "wf-gate");
    let first = answer(
        root,
        "wf-gate",
        &answer_of("ok", "what budget?", false, Some("sha256:copy")),
    )
    .unwrap();
    assert_eq!(first["settles"], json!(false));
    assert_eq!(
        answer(
            root,
            "wf-gate",
            &answer_of(
                "ok",
                "second before the first is recorded",
                true,
                Some("sha256:copy")
            )
        ),
        Err("gate-already-answered".to_string()),
        "an unrecorded round blocks the next"
    );
    assert_eq!(drain(root, "wf-gate")["answers"], json!(1));
    let second = answer(
        root,
        "wf-gate",
        &answer_of("ok", "yes, 5k", true, Some("sha256:copy")),
    )
    .unwrap();
    assert_eq!(second["round"], json!(2));
    assert_eq!(drain(root, "wf-gate")["answers"], json!(1));
    let text =
        std::fs::read_to_string(run_dir(root, "wf-gate").join("gate-answers/ok.md")).unwrap();
    for part in ["(Clarification)", "(Approved)", "what budget?", "yes, 5k"] {
        assert!(text.contains(part), "{part} in {text}");
    }
    assert_eq!(
        answer(
            root,
            "wf-gate",
            &answer_of("ok", "again", true, Some("sha256:copy"))
        ),
        Err("gate-already-answered".to_string())
    );
}

/// case-runtime.test.mjs: "a gate that parks again is a new occurrence and can be answered again".
#[test]
fn a_gate_that_parks_again_takes_an_answer_to_its_new_occurrence() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    gated_run(root, "wf-gate");
    answer(
        root,
        "wf-gate",
        &answer_of("ok", "looks right", true, Some("sha256:copy")),
    )
    .unwrap();
    let hold = acquire_advance(root, "wf-gate", Some(&Granted)).unwrap();
    append_event(
        root,
        &hold,
        "gate.park",
        json!({ "stepId": "ok", "question": "Approve the new copy?" }),
    )
    .unwrap();
    hold.release();
    assert_eq!(
        answers_on_ledger(root, "wf-gate").len(),
        1,
        "the first answer was folded by the hold"
    );
    let again = answer(
        root,
        "wf-gate",
        &answer_of("ok", "the second copy is fine", true, Some("sha256:copy-2")),
    )
    .unwrap();
    assert_eq!(
        (again["occurrence"].clone(), again["round"].clone()),
        (json!(2), json!(1))
    );
}

/// case-runtime.test.mjs: "a gate that has not parked yet is refused by name and keeps no round".
#[test]
fn a_gate_that_has_not_parked_is_refused_gate_not_parked_and_keeps_no_round() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write_ledger(
        root,
        "wf-two",
        &[
            ev(
                "workflow.start",
                json!({ "workflowRunId": "wf-two", "workflowId": "two-gates", "workflow": { "id": "two-gates", "steps": [
                    { "id": "g1", "gate": { "kind": "human", "question": "one?" } },
                    { "id": "g2", "dependsOn": ["g1"], "gate": { "kind": "human", "question": "two?" } }
                ] } }),
            ),
            ev("gate.park", json!({ "stepId": "g1", "question": "one?" })),
        ],
    );
    let events = events_of(root, "wf-two");
    let refused = record_gate_answer_round(
        root,
        "wf-two",
        &events,
        &answer_of("g2", "yes", true, None),
        &Granted,
    )
    .unwrap_err();
    assert_eq!(refused.code, "gate-not-parked");
    assert!(refused.message.contains("g2"), "{}", refused.message);
    assert!(
        unconsumed_gate_rounds(root, "wf-two", &events, &mut Vec::new())
            .unwrap()
            .is_empty(),
        "no round was kept"
    );
    assert_eq!(
        record_gate_answer_round(
            root,
            "wf-two",
            &events,
            &answer_of("g1", "yes", true, None),
            &Granted
        )
        .unwrap(),
        json!({ "stepId": "g1", "occurrence": 1, "round": 1, "settles": true })
    );
}

enum Wt {
    Dir,
    Gone,
    ReadOnly,
}

/// Reservations on the open case `id`, each with its own worktree, under one hold so nothing releases them yet.
fn reserve(
    root: &Path,
    id: &str,
    specs: &[(&str, Wt, Option<&str>)],
) -> BTreeMap<String, Option<PathBuf>> {
    let hold = acquire_advance(root, id, None).unwrap();
    let mut planted = BTreeMap::new();
    for (rid, wt, unit_run_id) in specs {
        let real = match wt {
            Wt::ReadOnly => None,
            Wt::Dir | Wt::Gone => {
                let dir = root.join("wt").join(rid);
                std::fs::create_dir_all(&dir).unwrap();
                let real = std::fs::canonicalize(&dir).unwrap();
                if matches!(wt, Wt::Dir) {
                    assert!(matches!(
                        bind_worktree(root, &hold, &real, None, None).unwrap(),
                        Bound::Held { .. }
                    ));
                } else {
                    std::fs::remove_dir_all(&dir).unwrap();
                }
                Some(real)
            }
        };
        let unit = unit_run_id.map_or_else(|| format!("unit-run-{rid}"), str::to_string);
        append_event(
            root,
            &hold,
            "reservation",
            json!({ "reservationId": rid, "activity": "build-a", "writes": if real.is_some() { json!(["src/a"]) } else { json!([]) },
                    "worktree": real.as_ref().map(|r| r.to_string_lossy().into_owned()),
                    "counters": { "dispatches": 1, "mutatingDispatches": i32::from(real.is_some()) }, "unitRunId": unit }),
        )
        .unwrap();
        planted.insert(rid.to_string(), real);
    }
    planted
}

fn unit_record(root: &Path, unit_run_id: &str, text: &str) {
    let dir = root.join(".fgos/assignments").join(unit_run_id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("unit.json"), text).unwrap();
}

fn settled_as(root: &Path, id: &str) -> BTreeMap<String, String> {
    events_of(root, id)
        .into_iter()
        .filter(|e| e["type"] == "settle")
        .map(|e| {
            (
                e["payload"]["reservationId"].as_str().unwrap().to_string(),
                e["payload"]["outcome"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn live_reservations(root: &Path, id: &str) -> Vec<String> {
    let read = read_case_projection(root, id, false).unwrap();
    let mut ids: Vec<String> = read.projection["liveReservations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["reservationId"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

/// The dispatch custody lease of `worktree`, the lock `custody_held` reads.
fn hold_custody(root: &Path, worktree: &Path) -> Handle {
    let key = fgos_execution::custody::worktree_key(worktree).unwrap();
    let locks = root.join(".fgos/locks");
    std::fs::create_dir_all(&locks).unwrap();
    let resource = Resource::new(
        "dispatch-cwd",
        locks.join(format!("dispatch-cwd--{key}.lock")),
    );
    match fgos_holder_lock::acquire(
        &resource,
        Mode::Ex,
        Wait::Try,
        fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
    ) {
        Acquire::Acquired(handle) => handle,
        _ => panic!("the custody lease is free"),
    }
}

/// case-runtime.test.mjs: "a hold releases the writing reservation of a dead controller as not-started, with no inbox
/// directory present, and frees its binding".
#[test]
fn a_hold_releases_a_dead_controllers_writing_reservation_as_not_started_and_frees_its_binding() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    open_case(root, "wf-case");
    let planted = reserve(root, "wf-case", &[("dead", Wt::Dir, None)]);
    let dead = planted["dead"].clone().unwrap();
    let case_dir = run_dir(root, "wf-case");
    assert!(!case_dir.join("settle-pending").exists() && !case_dir.join("gate-answers").exists());
    assert_eq!(read_binding(root, &dead, Some("wf-case")).answer, "bound");

    acquire_advance(root, "wf-case", Some(&Granted))
        .unwrap()
        .release();
    assert_eq!(
        settled_as(root, "wf-case"),
        BTreeMap::from([("dead".to_string(), "not-started".to_string())])
    );
    assert!(live_reservations(root, "wf-case").is_empty());
    assert_eq!(read_binding(root, &dead, Some("wf-case")).answer, "unbound");
}

/// case-runtime.test.mjs: "only a reservation proven dead is released: read-only, held custody, a resumable Unit run, a
/// gone worktree and an unreadable record all stay".
#[test]
fn only_a_reservation_proven_dead_is_released() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    open_case(root, "wf-case");
    let planted = reserve(
        root,
        "wf-case",
        &[
            ("no-record", Wt::Dir, None),
            ("settled-record", Wt::Dir, None),
            ("gate", Wt::Dir, Some("gate-run-1")),
            ("read-only", Wt::ReadOnly, None),
            ("held", Wt::Dir, None),
            ("resumable", Wt::Dir, None),
            ("gone", Wt::Gone, None),
            ("garbled", Wt::Dir, None),
        ],
    );
    unit_record(
        root,
        "unit-run-settled-record",
        r#"{"execution":{"status":"settled"}}"#,
    );
    unit_record(
        root,
        "unit-run-resumable",
        r#"{"execution":{"status":"running"}}"#,
    );
    unit_record(root, "unit-run-garbled", r#"{"execution": "#);
    let custody = hold_custody(root, planted["held"].as_ref().unwrap());
    acquire_advance(root, "wf-case", Some(&Granted))
        .unwrap()
        .release();
    fgos_holder_lock::release(custody);

    let released: BTreeMap<String, String> = ["no-record", "settled-record", "gate"]
        .iter()
        .map(|id| (id.to_string(), "not-started".to_string()))
        .collect();
    assert_eq!(settled_as(root, "wf-case"), released);
    assert_eq!(
        live_reservations(root, "wf-case"),
        ["garbled", "gone", "held", "read-only", "resumable"]
    );
    for stays in ["held", "resumable", "garbled"] {
        assert_eq!(
            read_binding(root, planted[stays].as_ref().unwrap(), Some("wf-case")).answer,
            "bound",
            "{stays} keeps its binding"
        );
    }
}

/// case-runtime.test.mjs: "a reservation released as not-started by a hold and then settled for real ends settled
/// with the real outcome", "a real settle on the ledger is never followed by a release or by a second real settle".
#[test]
fn a_real_settle_follows_a_not_started_release_once_and_never_a_real_one() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    open_case(root, "wf-case");
    reserve(root, "wf-case", &[("r1", Wt::Dir, None)]);
    unit_record(root, "unit-run-r1", r#"{"execution":{"status":"settled"}}"#);
    acquire_advance(root, "wf-case", Some(&Granted))
        .unwrap()
        .release();
    assert_eq!(settled_as(root, "wf-case")["r1"], "not-started");

    let real = |outcome: &str| {
        json!({ "reservationId": "r1", "outcome": outcome, "receipts": [], "achieved": [{ "milestone": "plan-validated", "subjectDigest": "sha256:plan" }],
                "seatLaunchesUsed": 1, "activity": "build-a", "blind": false, "unitRunId": "unit-run-r1", "settledAt": "now" })
    };
    let hold = acquire_advance(root, "wf-case", None).unwrap();
    assert!(
        apply_settle(root, &hold, &real("pass"), None).unwrap(),
        "the real settle supersedes the release"
    );
    assert!(
        !apply_settle(root, &hold, &real("fail"), None).unwrap(),
        "a second real settle is not appended"
    );
    drop(hold);
    assert_eq!(
        settled_as(root, "wf-case")["r1"],
        "pass",
        "the later settle stands"
    );
    assert_eq!(
        events_of(root, "wf-case")
            .iter()
            .filter(|e| e["type"] == "settle")
            .count(),
        2
    );
    let read = read_case_projection(root, "wf-case", false).unwrap();
    assert_eq!(
        read.projection["milestones"]["plan-validated"]["state"],
        json!("achieved")
    );
}

// ---- 3. bindings.rs ---------------------------------------------------------------------------------------------

fn worktree_dir(root: &Path, name: &str) -> PathBuf {
    let dir = root.join("worktrees").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn record_file(root: &Path, worktree: &Path) -> PathBuf {
    let key = fgos_execution::custody::worktree_key(worktree).unwrap();
    bindings_dir(root).join(format!("{key}.json"))
}

fn two_cases() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    open_case(tmp.path(), "wf-a");
    open_case(tmp.path(), "wf-b");
    tmp
}

/// case-bindings.test.mjs: "two cases bind one worktree reached by two spellings of its path: the second is refused as
/// already bound".
#[cfg(unix)]
#[test]
fn a_worktree_bound_by_one_spelling_refuses_another_case_by_any_other_spelling() {
    let tmp = two_cases();
    let root = tmp.path();
    let real = worktree_dir(root, "wt");
    let link = root.join("worktrees/alias");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    assert_eq!(
        fgos_execution::custody::worktree_key(&real),
        fgos_execution::custody::worktree_key(&link),
        "one identity for every spelling"
    );
    let a = acquire_advance(root, "wf-a", None).unwrap();
    assert!(matches!(
        bind_worktree(root, &a, &real, None, None).unwrap(),
        Bound::Held { already: false, .. }
    ));
    drop(a);
    let b = acquire_advance(root, "wf-b", None).unwrap();
    let Bound::Refused(read) = bind_worktree(root, &b, &link, None, None).unwrap() else {
        panic!("the second case is refused");
    };
    drop(b);
    assert_eq!(read.answer, "worktree-already-bound");
    assert_eq!(read.record.unwrap()["caseId"], json!("wf-a"));
    assert_eq!(
        read_binding(root, &link, Some("wf-a")).answer,
        "bound",
        "the owner reaches it by either spelling"
    );
    assert!(
        events_of(root, "wf-b")
            .iter()
            .all(|e| e["type"] != "binding"),
        "the refused case recorded nothing"
    );
}

/// case-bindings.test.mjs: "a binding is one file: concurrent creators leave exactly one winner, and a never-bound
/// worktree is unbound without opening a ledger".
#[cfg(unix)]
#[test]
fn concurrent_creators_leave_one_pending_record_and_the_losers_read_binding_unsettled() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = two_cases();
    let root = tmp.path();
    let wt = worktree_dir(root, "race");
    let bad = run_dir(root, "wf-unreadable");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("events.jsonl"), r#"{"seq": 7, garbage"#).unwrap();
    std::fs::set_permissions(
        bad.join("events.jsonl"),
        std::fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    assert_eq!(read_binding(root, &wt, Some("wf-a")).answer, "unbound");
    assert!(
        bindings_dir(root).join(SENTINEL_NAME).exists(),
        "the host marked the directory before answering"
    );
    std::fs::set_permissions(
        bad.join("events.jsonl"),
        std::fs::Permissions::from_mode(0o600),
    )
    .unwrap();

    let barrier = Barrier::new(4);
    let outcomes: Vec<Pending> = std::thread::scope(|s| {
        let creators: Vec<_> = ["case-one", "case-two", "case-three", "case-four"]
            .into_iter()
            .map(|case_id| {
                let (barrier, wt) = (&barrier, &wt);
                s.spawn(move || {
                    barrier.wait();
                    create_pending_binding(root, case_id, 1, wt, None, None).unwrap()
                })
            })
            .collect();
        creators.into_iter().map(|c| c.join().unwrap()).collect()
    });
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| matches!(o, Pending::Created { .. }))
            .count(),
        1
    );
    for outcome in &outcomes {
        if let Pending::NotCreated(read) = outcome {
            assert_eq!(
                read.answer, "binding-unsettled",
                "a loser sees a pending record, never unbound"
            );
        }
    }
}

/// The confined reader of the test below, run in its own process with a nested dispatch depth.
#[test]
#[ignore = "child process of a_confined_reader_answers_binding_view_unavailable_never_unbound"]
fn child_reads_bindings_while_confined() {
    let (Ok(root), Ok(wt)) = (
        std::env::var(CHILD_ENV),
        std::env::var("FGOS_CASE_STATE_WORKTREE"),
    ) else {
        return;
    };
    let (root, wt) = (Path::new(&root), Path::new(&wt));
    assert_eq!(
        read_binding(root, wt, Some("wf-a")).answer,
        "binding-view-unavailable"
    );
    let Pending::NotCreated(read) =
        create_pending_binding(root, "wf-a", 1, wt, None, None).unwrap()
    else {
        panic!("a confined creator makes no record");
    };
    assert_eq!(read.answer, "binding-view-unavailable");
    std::fs::create_dir_all(bindings_dir(root)).unwrap();
    assert_eq!(
        read_binding(root, wt, Some("wf-a")).answer,
        "binding-view-unavailable",
        "the directory exists but carries no sentinel"
    );
}

fn child(test: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            test,
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    command
}

/// case-bindings.test.mjs: "masked or unmarked views answer binding-view-unavailable, never unbound".
#[test]
fn a_confined_reader_answers_binding_view_unavailable_never_unbound() {
    let tmp = two_cases();
    let root = tmp.path();
    let wt = worktree_dir(root, "masked");
    let out = child("child_reads_bindings_while_confined")
        .env(CHILD_ENV, root)
        .env("FGOS_CASE_STATE_WORKTREE", &wt)
        .env("FGOS_DISPATCH_DEPTH", "2")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(bindings_dir(root).exists() && !bindings_dir(root).join(SENTINEL_NAME).exists());
    assert_eq!(
        read_binding(root, &wt, Some("wf-a")).answer,
        "unbound",
        "the host marks it, and then an absent file means unbound"
    );
}

/// case-bindings.test.mjs: "a crash at any step of binding never reads as unbound; the case's own hold settles it from
/// the ledger".
#[test]
fn a_binding_a_crash_left_half_made_reads_unsettled_until_the_cases_own_hold_settles_it() {
    let tmp = two_cases();
    let root = tmp.path();
    let after_pending = worktree_dir(root, "after-pending");
    let after_event = worktree_dir(root, "after-event");
    // 1. stopped right after the pending record was made.
    create_pending_binding(root, "wf-a", 1, &after_pending, None, None).unwrap();
    assert_eq!(
        read_binding(root, &after_pending, Some("wf-a")).answer,
        "binding-unsettled"
    );
    // 2. stopped after the `binding` event, before the record became committed.
    let hold = acquire_advance(root, "wf-a", None).unwrap();
    let Pending::Created { key, record } =
        create_pending_binding(root, "wf-a", 2, &after_event, None, None).unwrap()
    else {
        panic!("the record is made");
    };
    append_event(
        root,
        &hold,
        "binding",
        json!({ "caseId": "wf-a", "generation": 2, "key": key, "worktreeRoot": record["worktreeRoot"], "state": "bound" }),
    )
    .unwrap();
    drop(hold);
    for answerer in ["wf-a", "another-case"] {
        assert_eq!(
            read_binding(root, &after_event, Some(answerer)).answer,
            "binding-unsettled",
            "as {answerer}"
        );
    }
    // A record that does not parse is unsettled too.
    let garbled = worktree_dir(root, "garbled");
    std::fs::write(record_file(root, &garbled), r#"{"state": "comm"#).unwrap();
    assert_eq!(
        read_binding(root, &garbled, Some("wf-a")).answer,
        "binding-unsettled"
    );
    std::fs::remove_file(record_file(root, &garbled)).unwrap();

    let hold = acquire_advance(root, "wf-a", Some(&NoDoor)).unwrap();
    assert!(
        repair_case_bindings(root, &hold, &events_of(root, "wf-a"))
            .unwrap()
            .is_empty(),
        "the hold had already settled them"
    );
    drop(hold);
    assert_eq!(
        read_binding(root, &after_event, Some("wf-a")).answer,
        "bound",
        "the event was on the ledger"
    );
    assert_eq!(
        read_binding(root, &after_pending, Some("wf-a")).answer,
        "unbound",
        "no event: it never reached anything"
    );
}

/// case-bindings.test.mjs: "a late cleanup with an old generation leaves the new binding in place; unbinding waits for
/// a quiet attempt" (the generation half is ledger_write.rs's; this is the quiet half).
#[test]
fn unbinding_waits_while_the_worktrees_custody_lease_is_held() {
    let tmp = two_cases();
    let root = tmp.path();
    let wt = worktree_dir(root, "reused");
    let hold = acquire_advance(root, "wf-a", None).unwrap();
    let Bound::Held {
        key, generation, ..
    } = bind_worktree(root, &hold, &wt, None, None).unwrap()
    else {
        panic!("the free worktree binds");
    };
    let custody = hold_custody(root, &wt);
    assert_eq!(
        unbind_worktree(root, &hold, &json!(generation), &key, None).unwrap(),
        Some("attempt-not-quiet")
    );
    fgos_holder_lock::release(custody);
    assert_eq!(
        unbind_worktree(root, &hold, &json!(generation), &key, None).unwrap(),
        None
    );
    drop(hold);
    assert_eq!(read_binding(root, &wt, Some("wf-a")).answer, "unbound");
}

/// case-bindings.test.mjs: "only the owner of a pending record commits it".
#[test]
fn only_the_owner_case_and_generation_commit_a_pending_record() {
    let tmp = two_cases();
    let root = tmp.path();
    let wt = worktree_dir(root, "owned");
    let Pending::Created { key, .. } =
        create_pending_binding(root, "wf-a", 1, &wt, None, None).unwrap()
    else {
        panic!("the record is made");
    };
    assert!(!commit_binding(root, &key, "wf-b", 1).unwrap());
    assert!(!commit_binding(root, &key, "wf-a", 9).unwrap());
    assert!(commit_binding(root, &key, "wf-a", 1).unwrap());
    assert_eq!(read_binding(root, &wt, Some("wf-a")).answer, "bound");
}

/// case-bindings.test.mjs: "a record whose case never recorded it is removed by that case's next hold, not by a sweep of
/// cases with a binding event", "a committed record whose ledger already says unbound is removed by the case's next
/// hold".
#[test]
fn a_record_its_ledger_never_bound_or_already_unbound_goes_with_its_own_cases_next_hold_only() {
    let tmp = two_cases();
    let root = tmp.path();
    let never = worktree_dir(root, "never-recorded");
    create_pending_binding(root, "wf-a", 1, &never, None, None).unwrap();
    acquire_advance(root, "wf-b", Some(&NoDoor))
        .unwrap()
        .release();
    assert!(
        record_file(root, &never).exists(),
        "another case's hold leaves it alone"
    );
    acquire_advance(root, "wf-a", Some(&NoDoor))
        .unwrap()
        .release();
    assert!(!record_file(root, &never).exists());

    let unbound = worktree_dir(root, "unbound-on-ledger");
    let hold = acquire_advance(root, "wf-a", None).unwrap();
    let Bound::Held {
        key, generation, ..
    } = bind_worktree(root, &hold, &unbound, None, None).unwrap()
    else {
        panic!("the free worktree binds");
    };
    // The crash: `unbound` reached the ledger, the record file was not yet unlinked.
    let worktree_root = std::fs::canonicalize(&unbound).unwrap();
    append_event(
        root,
        &hold,
        "binding",
        json!({ "caseId": "wf-a", "generation": generation, "key": key, "worktreeRoot": worktree_root.to_string_lossy(), "state": "unbound" }),
    )
    .unwrap();
    drop(hold);
    assert!(record_file(root, &unbound).exists());
    acquire_advance(root, "wf-a", Some(&NoDoor))
        .unwrap()
        .release();
    assert!(!record_file(root, &unbound).exists());
    assert_eq!(read_binding(root, &unbound, Some("wf-a")).answer, "unbound");
}

/// case-bindings.test.mjs: "a record the ledger shows as bound but that is missing is rebuilt by the open case's hold".
#[test]
fn a_missing_record_the_open_ledger_shows_bound_is_rebuilt_by_its_hold() {
    let tmp = two_cases();
    let root = tmp.path();
    let wt = worktree_dir(root, "lost-record");
    let hold = acquire_advance(root, "wf-a", None).unwrap();
    let Bound::Held { generation, .. } = bind_worktree(root, &hold, &wt, None, None).unwrap()
    else {
        panic!("the free worktree binds");
    };
    drop(hold);
    std::fs::remove_file(record_file(root, &wt)).unwrap();
    assert_eq!(
        read_binding(root, &wt, Some("wf-a")).answer,
        "unbound",
        "without the record it reads free"
    );
    let hold = acquire_advance(root, "wf-a", Some(&NoDoor)).unwrap();
    assert!(
        repair_case_bindings(root, &hold, &events_of(root, "wf-a"))
            .unwrap()
            .is_empty(),
        "the hold rebuilt it"
    );
    drop(hold);
    let read = read_binding(root, &wt, Some("wf-a"));
    assert_eq!(
        (read.answer, read.record.unwrap()["generation"].clone()),
        ("bound", json!(generation))
    );
}

// ---- 4. inherit.rs refusals and take-over ---------------------------------------------------------------------

/// A case of `request` that locked its decisions and validated its plan (`decisions-locked` at `sha256:decisions`,
/// `plan-validated` at `sha256:plan`) unless `planned` is false, closed when `closed`.
fn inherit_source(root: &Path, id: &str, request: &str, planned: bool, closed: bool) {
    let mut events = case_head(id, request);
    if planned {
        for (rid, activity, milestone, digest) in [
            ("r-judge", "judge", "decisions-locked", "sha256:decisions"),
            ("r-validate", "validate", "plan-validated", "sha256:plan"),
        ] {
            events.push(ev("reservation", json!({ "reservationId": rid, "activity": activity, "writes": [], "counters": { "dispatches": 1, "mutatingDispatches": 0 } })));
            events.push(ev("settle", json!({ "reservationId": rid, "outcome": "pass", "receipts": [], "achieved": [{ "milestone": milestone, "subjectDigest": digest }], "seatLaunchesUsed": 1, "activity": activity, "blind": false })));
        }
    }
    if closed {
        events.push(ev("case.closed", json!({ "closedAt": TS })));
    }
    write_ledger(root, id, &events);
}

/// The milestones a projection shows achieved, each with the case it was taken over from (`None` when reached here).
fn achieved_of(root: &Path, id: &str) -> BTreeMap<String, Option<String>> {
    let read = read_case_projection(root, id, false).unwrap();
    read.projection["milestones"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, m)| m["state"] == json!("achieved"))
        .map(|(id, m)| {
            let from = m["inherited"]["fromCase"].as_str().map(str::to_string);
            (id.clone(), from)
        })
        .collect()
}

/// case-verbs.test.mjs: "inherit: each condition that has moved is refused by name and creates no case"; the
/// milestones taken over are only the non-delivery ones the source reached. Extended for the lead's parallel phases
/// (plan `261218-2315-lead-case-followups` phase 2): two successor cases, each opened in its own phase worktree of one
/// plan (`<plan dir>-p01`, `<plan dir>-p02`) on the source's base commit, both take over `decisions-locked` and
/// `plan-validated` from one closed source; the worktree path plays no part, and a source still open is refused.
#[test]
fn inherit_from_refuses_each_moved_condition_by_name_and_takes_over_only_what_may_be() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let guide = guide();
    let sha = fgos_workflow::definition::json_sha256(&guide);
    let request = sha256_text("Ship the change");
    inherit_source(root, "wf-from", "Ship the change", true, true);
    inherit_source(root, "wf-open", "Ship the change", true, false);
    inherit_source(root, "wf-bare", "Ship the change", false, true);
    let code = |from: &str, sha: &str, request: &str, base: Option<&str>| {
        inherit_from(root, from, &guide, sha, request, base)
            .unwrap_err()
            .code
    };
    assert_eq!(
        code("no-such-case", &sha, &request, Some("c0ffee")),
        "inherit-source-unknown"
    );
    assert_eq!(
        code("wf-open", &sha, &request, Some("c0ffee")),
        "inherit-source-open"
    );
    assert_eq!(
        code(
            "wf-from",
            "sha256:another-version",
            &request,
            Some("c0ffee")
        ),
        "inherit-guide-differs"
    );
    assert_eq!(
        code(
            "wf-from",
            &sha,
            &sha256_text("A different request"),
            Some("c0ffee")
        ),
        "inherit-request-differs"
    );
    assert_eq!(
        code("wf-from", &sha, &request, Some("beef")),
        "inherit-base-differs"
    );
    assert_eq!(
        code("wf-from", &sha, &request, None),
        "inherit-base-differs"
    );
    assert_eq!(
        code("wf-bare", &sha, &request, Some("c0ffee")),
        "inherit-nothing"
    );
    let runs = std::fs::read_dir(root.join(".fgos/workflow-runs"))
        .unwrap()
        .count();
    assert_eq!(runs, 3, "no refusal created a run");

    let taken = inherit_from(root, "wf-from", &guide, &sha, &request, Some("c0ffee")).unwrap();
    assert_eq!(taken["fromCase"], json!("wf-from"));
    assert_eq!(taken["baseCommit"], json!("c0ffee"));
    let names: Vec<&Value> = taken["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| &m["milestone"])
        .collect();
    assert_eq!(
        names,
        [&json!("decisions-locked"), &json!("plan-validated")],
        "only the milestones of the activities that write nothing"
    );
    assert_eq!(
        taken["milestones"][1]["subjectDigest"],
        json!("sha256:plan")
    );

    // Two phase cases of one plan, each in its own worktree, continue the one closed source the same way.
    let frame = json!({ "dispatches": 8 });
    for phase in ["p01", "p02"] {
        let id = format!("wf-{phase}");
        let worktree = worktree_dir(root, &format!("261218-2315-lead-case-followups-{phase}"));
        let inherits =
            inherit_from(root, "wf-from", &guide, &sha, &request, Some("c0ffee")).unwrap();
        write_ledger(root, &id, &case_head(&id, "Ship the change")[..1]);
        let hold = acquire_advance(root, &id, None).unwrap();
        let opening = fgos_workflow::start::Opening {
            plan: None,
            guide: &guide,
            frame: &frame,
            request: Some("Ship the change"),
            base_commit: Some("c0ffee".into()),
            legacy: false,
            parent: None,
            inherits: Some(&inherits),
            worktree: Some((&worktree, Value::Null, Value::Null)),
        };
        assert!(fgos_workflow::start::open_case_on_ledger(root, &hold, opening).unwrap());
        drop(hold);
        assert_eq!(
            achieved_of(root, &id),
            BTreeMap::from([
                ("request-received".to_string(), None),
                ("decisions-locked".to_string(), Some("wf-from".to_string())),
                ("plan-validated".to_string(), Some("wf-from".to_string())),
            ]),
            "the {phase} case starts past the lock and the validation"
        );
        assert_eq!(read_binding(root, &worktree, Some(&id)).answer, "bound");
    }
    // A sibling case of the same wave that is still open is no source: inheritance waits for its close.
    assert_eq!(
        code("wf-p01", &sha, &request, Some("c0ffee")),
        "inherit-source-open"
    );
}

// ---- 5. digests.rs ----------------------------------------------------------------------------------------------

/// case-runtime.test.mjs: "subject digests: files, trees and named subjects; an unknown subject is null, never a guess"
/// (named subjects are not part of the port).
#[test]
fn a_subject_digest_follows_file_bytes_and_tree_contents_and_a_missing_file_has_none() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("src/a")).unwrap();
    std::fs::write(root.join("src/a/one.txt"), "one").unwrap();
    std::fs::write(root.join("plan.md"), "plan v1").unwrap();
    let files = |names: &[&str]| Subject::Files(names.iter().map(|n| n.to_string()).collect());
    let tree = |paths: &[&str]| Subject::Tree(paths.iter().map(|p| p.to_string()).collect());

    let file = digest_subject(&files(&["plan.md"]), root).unwrap();
    let hex = file.strip_prefix("sha256:").unwrap();
    assert!(hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(digest_subject(&files(&["plan.md"]), root).unwrap(), file);
    std::fs::write(root.join("plan.md"), "plan v2").unwrap();
    assert_ne!(digest_subject(&files(&["plan.md"]), root).unwrap(), file);
    assert_eq!(
        digest_subject(&files(&["missing.md"]), root),
        None,
        "a declared file that is gone cannot be digested"
    );

    let before = digest_subject(&tree(&["src/a"]), root).unwrap();
    std::fs::write(root.join("src/a/two.txt"), "two").unwrap();
    assert_ne!(
        digest_subject(&tree(&["src/a"]), root).unwrap(),
        before,
        "a file that appears changes the digest"
    );
    assert!(
        digest_subject(&tree(&["src/b"]), root).is_some(),
        "a path with nothing under it is an empty tree"
    );
    std::fs::create_dir_all(root.join("src/a/.fgos")).unwrap();
    let with_runtime = digest_subject(&tree(&["src/a"]), root).unwrap();
    std::fs::write(root.join("src/a/.fgos/state.json"), "{}").unwrap();
    assert_eq!(
        digest_subject(&tree(&["src/a"]), root).unwrap(),
        with_runtime,
        ".fgos is never part of a subject"
    );
}

// ---- 6. ledger reads and the advance lock -----------------------------------------------------------------------

/// Replace a file whole, so a concurrent reader sees the old bytes or the new ones, never a truncated file.
fn replace(file: &Path, text: &str) {
    let next = file.with_extension("next");
    std::fs::write(&next, text).unwrap();
    std::fs::rename(&next, file).unwrap();
}

/// case-projection.test.mjs: "a reader without the hold meets an append in flight once and reads whole the next time;
/// the others see it at once".
#[test]
fn a_reader_without_the_hold_waits_out_an_append_in_flight_and_a_holder_does_not() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    open_case(root, "wf-case");
    let file = events_file(root, "wf-case").unwrap();
    let whole = std::fs::read_to_string(&file).unwrap();
    let count = events_of(root, "wf-case").len();
    let tail = line_of(count + 1, TS, "route", json!({}));
    replace(&file, &format!("{whole}{}", &tail[..20]));
    assert_eq!(
        read_events(root, "wf-case", false).unwrap_err().code,
        "workflow-ledger-unterminated"
    );

    let events = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(5));
            replace(&file, &format!("{whole}{tail}"));
        });
        read_events(root, "wf-case", true).unwrap()
    });
    assert_eq!(events.len(), count + 1);
}

/// case-projection.test.mjs: "a tail that never finishes is given up on after three reads, and a corrupt middle line is
/// not retried".
#[test]
fn a_tail_that_never_finishes_is_given_up_after_three_reads_and_a_corrupt_line_is_not_retried() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    open_case(root, "wf-case");
    let file = events_file(root, "wf-case").unwrap();
    let whole = std::fs::read_to_string(&file).unwrap();
    replace(&file, &format!("{whole}{{\"seq\":"));
    let started = Instant::now();
    assert_eq!(
        read_events(root, "wf-case", true).unwrap_err().code,
        "workflow-ledger-unterminated"
    );
    assert!(
        started.elapsed() >= Duration::from_millis(50),
        "two waits between three reads"
    );

    // A corrupt line is answered at once: a fix that lands while a retry would still wait is never read.
    replace(&file, &format!("not json\n{whole}"));
    let code = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(15));
            replace(&file, &whole);
        });
        read_events(root, "wf-case", true).unwrap_err().code
    });
    assert_eq!(code, "workflow-ledger-corrupt");
}

/// workflow-runner-lock-status.test.mjs: "a run directory deleted while a process holds its advance lock gives the next
/// advance a fresh lock".
#[test]
fn a_run_directory_recreated_under_a_live_holder_takes_a_fresh_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    gated_run(root, "wf-gate");
    let run = run_dir(root, "wf-gate");
    let old = acquire_advance(root, "wf-gate", None).unwrap();
    let events = std::fs::read(run.join("events.jsonl")).unwrap();
    std::fs::remove_dir_all(&run).unwrap();
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(run.join("events.jsonl"), events).unwrap();
    assert_eq!(
        live_advance_holder(&run),
        None,
        "the old holder holds a file that is gone"
    );
    let fresh = try_acquire_advance(root, "wf-gate", None).unwrap();
    assert!(
        fresh.is_some(),
        "the old holder's lock on the deleted inode does not hold the new run"
    );
    drop(fresh);
    drop(old);
}

/// The holder of the test below: takes the case's advance and waits to be killed.
#[test]
#[ignore = "child process of an_advance_holder_killed_after_it_took_the_lock_does_not_block_the_next_advance"]
fn child_holds_advance_until_killed() {
    let Ok(root) = std::env::var(CHILD_ENV) else {
        return;
    };
    let _hold = acquire_advance(Path::new(&root), "wf-gate", None).unwrap();
    std::thread::sleep(Duration::from_secs(120));
}

/// workflow-runner-lock-status.test.mjs: "an advance holder killed right after it took the lock does not block the next
/// advance".
#[test]
fn an_advance_holder_killed_after_it_took_the_lock_does_not_block_the_next_advance() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    gated_run(root, "wf-gate");
    let run = run_dir(root, "wf-gate");
    let mut holder = child("child_holds_advance_until_killed")
        .env(CHILD_ENV, root)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while live_advance_holder(&run).is_none() {
        assert!(
            holder.try_wait().unwrap().is_none(),
            "the holder exited before it held the lock"
        );
        assert!(Instant::now() < deadline, "the holder never took the lock");
        std::thread::sleep(Duration::from_millis(10));
    }
    let busy = acquire_advance(root, "wf-gate", None).unwrap_err();
    assert_eq!(busy.code, "case-advance-busy");
    // Windows has no API that lists byte-range lock holders (the holder-lock driver says so), so the busy answer
    // there cannot name the holder's pid and says "another process"; elsewhere it names the pid.
    let named = if cfg!(windows) {
        "another process".to_string()
    } else {
        format!("process {}", holder.id())
    };
    assert!(busy.message.contains(&named), "{}", busy.message);
    holder.kill().unwrap();
    holder.wait().unwrap();
    // Windows releases a killed process's file locks a moment after the process is reaped.
    let started = Instant::now();
    let acquired = loop {
        match try_acquire_advance(root, "wf-gate", None) {
            Ok(held) => break held,
            Err(_) if cfg!(windows) && started.elapsed() < Duration::from_secs(8) => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => panic!("{}", error.message),
        }
    };
    assert!(acquired.is_some(), "no stale lock to clear");
    assert!(started.elapsed() < Duration::from_secs(10));
}

/// workflow-runner-lock-status.test.mjs: "reading status while another process advances never makes the advance see
/// the lock held".
// Where the OS cannot list a lock's holders (Windows has no API for byte-range lock holders), a status read falls
// back to a try-lock probe, which takes the lock for an instant; the guarantee this test proves needs the listing.
#[cfg_attr(
    windows,
    ignore = "windows cannot list byte-range lock holders, so a status read probes by try-lock and briefly holds it"
)]
#[test]
fn reading_the_advance_status_never_makes_an_advance_see_the_lock_held() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    gated_run(root, "wf-gate");
    let run = run_dir(root, "wf-gate");
    acquire_advance(root, "wf-gate", None).unwrap().release();
    let events = events_of(root, "wf-gate");
    let state = project_workflow_state(&events);
    let stop = std::sync::atomic::AtomicBool::new(false);
    // Stops the reader when this loop ends by a panic too, so a failed assertion fails the test, not hangs it.
    struct StopOnDrop<'a>(&'a std::sync::atomic::AtomicBool);
    impl Drop for StopOnDrop<'_> {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let reads = std::sync::atomic::AtomicUsize::new(0);
    let takes = std::thread::scope(|s| {
        let _stop_reader = StopOnDrop(&stop);
        let reader = s.spawn(|| {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                live_advance_holder(&run);
                advance_report(&run, "wf-gate", &state, &events, 0);
                reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        });
        // A status read lists the holders of every process on the host, so it is far slower than a take and its pace
        // depends on the host: keep taking until enough reads ran beside the takes, not for a fixed time only.
        let started = Instant::now();
        let mut takes = 0;
        while started.elapsed() < Duration::from_millis(300)
            || (reads.load(std::sync::atomic::Ordering::Relaxed) <= 10
                && started.elapsed() < Duration::from_secs(60))
        {
            let hold = try_acquire_advance(root, "wf-gate", None).unwrap();
            assert!(
                hold.is_some(),
                "a status read must never hold the advance lock"
            );
            takes += 1;
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        reader.join().unwrap();
        takes
    });
    let reads = reads.into_inner();
    assert!(
        reads > 10 && takes > 10,
        "both loops overlapped ({reads} reads, {takes} takes)"
    );
}

// ---- 7. the legacy `refused` outcome ----------------------------------------------------------------------------

/// legacy-ledger-read.test.mjs: "an old step.fail or workflow.fail outcome `refused` reads under its new name, and every
/// other outcome is unchanged".
#[test]
fn an_old_refused_step_or_run_outcome_reads_as_admission_refused_and_others_are_unchanged() {
    let fold = |outcome: Option<&str>| {
        let mut fail = json!({ "stepId": "s" });
        if let Some(outcome) = outcome {
            fail["outcome"] = json!(outcome);
        }
        let run = fail
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, _)| *k != "stepId")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let events = vec![
            json!({ "seq": 1, "ts": TS, "type": "workflow.start", "payload": { "workflowRunId": "wf", "workflowId": "w", "workflow": { "id": "w", "steps": [{ "id": "s" }] } } }),
            json!({ "seq": 2, "ts": TS, "type": "step.fail", "payload": fail }),
            json!({ "seq": 3, "ts": TS, "type": "workflow.fail", "payload": Value::Object(run) }),
        ];
        let state = project_workflow_state(&events);
        (
            state["steps"]["s"]["outcome"].clone(),
            state["outcome"].clone(),
        )
    };
    assert_eq!(
        fold(Some("refused")),
        (json!("admission-refused"), json!("admission-refused"))
    );
    for outcome in [
        "admission-refused",
        "findings",
        "execution-failure",
        "failed",
    ] {
        assert_eq!(
            fold(Some(outcome)),
            (json!(outcome), json!(outcome)),
            "{outcome}"
        );
    }
    assert_eq!(
        fold(None),
        (json!("failed"), json!("failed")),
        "no outcome reads as failed"
    );
}

// ---- 8. handoff -------------------------------------------------------------------------------------------------

/// unit-handoff.test.mjs: "a debate step hands the judge ruling on to the step that builds on it".
#[test]
fn a_debate_step_hands_every_debater_and_the_judges_ruling_once_to_the_step_after_it() {
    let workflow = json!({ "id": "wf", "steps": [
        { "id": "dialectic", "dependsOn": [], "units": [] },
        { "id": "synthesis", "dependsOn": ["dialectic"], "units": [] }
    ] });
    let results: Vec<Value> = [("thesis", "for", 1), ("antithesis", "against", 1), ("thesis", "rebuttal", 2), ("antithesis", "rebuttal", 2), ("judge", "ruling", 1)]
        .iter()
        .map(|(seat, summary, round)| json!({ "seat": seat, "round": round, "runResult": { "agentClaim": { "summary": summary } } }))
        .collect();
    let state = json!({ "workflowRunId": "wf-run-1", "request": null, "contextRefs": [], "steps": { "dialectic": { "units": { "d": { "status": "completed", "unitRunId": "unit-run-debate", "results": results } } } } });
    let template = json!({ "capability": "docs:write", "objective": "Do the task" });
    let handoff = build_unit_handoff(&template, &state, &workflow["steps"][1], &workflow);
    assert_eq!(
        handoff.inputs,
        ["thesis", "antithesis", "judge"].map(|seat| format!("unit-run:unit-run-debate/{seat}"))
    );
}

/// workflow-runner-flow.test.mjs: "workflow start enforces acceptOutcomes requires reviewed loop at execution boundary
/// without seats or account" (the refusal itself; the start verb's wiring is the host's).
#[test]
fn accept_outcomes_stands_only_on_a_known_reviewed_pattern() {
    let loops = |pattern: Option<&str>| match pattern {
        Some("solo") | Some("custom-solo") => Some("solo".to_string()),
        Some("reviewed") | Some("custom-reviewed") => Some("reviewed".to_string()),
        _ => None,
    };
    let workflow = |pattern: &str, accept: Option<Value>| {
        let mut template = json!({ "capability": "docs:write", "pattern": pattern });
        if let Some(accept) = accept {
            template["acceptOutcomes"] = accept;
        }
        json!({ "id": format!("wf-{pattern}"), "steps": [{ "id": "root", "units": [{ "id": "u1", "template": template }] }] })
    };
    for pattern in ["solo", "custom-solo"] {
        let refused = accept_outcomes_refusal(
            &workflow(pattern, Some(json!(["pass"]))),
            "root",
            "u1",
            &loops,
        )
        .unwrap();
        assert!(
            refused
                .message
                .contains("acceptOutcomes requires a reviewed template"),
            "{}",
            refused.message
        );
        assert_eq!(refused.code, None);
    }
    let typo = accept_outcomes_refusal(
        &workflow("reviwed", Some(json!(["pass"]))),
        "root",
        "u1",
        &loops,
    )
    .unwrap();
    assert_eq!(typo.code.as_deref(), Some("unknown-pattern"));
    assert_eq!(typo.error_class, "runner-config");
    assert!(accept_outcomes_refusal(
        &workflow("custom-reviewed", Some(json!(["pass", "findings"]))),
        "root",
        "u1",
        &loops
    )
    .is_none());
    assert!(
        accept_outcomes_refusal(&workflow("solo", None), "root", "u1", &loops).is_none(),
        "no acceptOutcomes, nothing to refuse"
    );
    assert_eq!(
        assert_workflow_accept_outcomes(&workflow("reviwed", Some(json!(["pass"]))), &loops)
            .unwrap_err()
            .code
            .as_deref(),
        Some("unknown-pattern")
    );
    assert!(
        assert_workflow_accept_outcomes(&workflow("reviewed", Some(json!(["pass"]))), &loops)
            .is_ok()
    );
}

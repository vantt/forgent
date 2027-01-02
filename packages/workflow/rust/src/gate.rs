//! `workflow gate`: the case's whole-worktree gate. The runner, not a seat, runs the command the workflow declares on
//! its integrate activity (`verify`) over a case worktree and settles the result as the receipt of an activity. The
//! command comes from the registered definition only, never from the worktree it tests.
//!
//! A checker seat runs in a read-only sandbox and cannot run the whole suite, so a regression only the whole suite
//! sees would surface at the last gate. The gate runs that check where it can run: it admits the activity like any
//! dispatch (frame, binding, write scope), runs the one bounded command in the worktree under its custody, and settles
//! through the same port a Unit does, so the receipt and its subject digest come from the one place that builds them.
//! Only a passing run can achieve a delivery milestone. This module holds the gate's documents; the host runs it.

use fgos_execution::loops::verify_seat_result;
use fgos_execution::outcome::evaluations_of;
use serde_json::{json, Value};

/// The activity a gate settles when none is named and the guide has no integrate activity.
pub const GATE_ACTIVITY: &str = "integrate";

/// The id of the guide's integrate activity (`unit.kind: integrate`), which produces the integrated tree's receipt.
pub fn integrate_activity(guide: &Value) -> Option<&str> {
    guide
        .get("activities")
        .and_then(Value::as_array)?
        .iter()
        .find(|a| a.pointer("/unit/kind").and_then(Value::as_str) == Some("integrate"))?
        .get("id")
        .and_then(Value::as_str)
}

/// The gate command `activity` of the guide declares (`verify`).
pub fn declared_command<'a>(guide: &'a Value, activity: &str) -> Option<&'a str> {
    guide
        .get("activities")
        .and_then(Value::as_array)?
        .iter()
        .find(|a| a.get("id").and_then(Value::as_str) == Some(activity))?
        .get("verify")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|c| !c.is_empty())
}

/// The proposal a gate is admitted with: the tested paths are its writes, its run never launches a seat.
pub fn gate_proposal(
    case_id: &str,
    activity: &str,
    writes: &[String],
    worktree: &str,
    unit_run_id: &str,
    reason: Option<&str>,
) -> Value {
    let mut case_ref = json!({ "caseId": case_id, "activity": activity });
    if let Some(reason) = reason {
        case_ref["reason"] = json!(reason);
    }
    json!({
        "unitRunId": unit_run_id,
        "caseRef": case_ref,
        "activity": activity,
        "writes": writes,
        "worktree": worktree,
        "readOnly": false,
        "seatLaunches": 0,
        "blind": false,
        "handoffRefs": [],
        "reason": reason,
    })
}

/// What a gate ran and how it ended, from the verify run (`status`, `durationMs`, `outputDigest`, `infrastructure`).
pub fn gate_record(command: &str, outcome: &str, verified: &Value) -> Value {
    json!({
        "command": command,
        "passed": outcome == "pass",
        "status": verified.get("status").cloned().unwrap_or(Value::Null),
        "timedOut": verified.get("infrastructure") == Some(&json!("timeout")),
        "durationMs": verified.get("durationMs").cloned().unwrap_or(Value::Null),
        "outputDigest": verified.get("outputDigest").cloned().unwrap_or(Value::Null),
        "testsRun": verified.get("testsRun").cloned().unwrap_or(Value::Null),
    })
}

/// The settle of a gate's reservation: its outcome, the verify seat's result (what the verify hook answered) and the
/// evaluation it makes, and the gate record.
pub fn gate_settle(
    case_id: &str,
    outcome: &str,
    unit_run_id: &str,
    answer: &Value,
    gate: &Value,
) -> Value {
    let seat = verify_seat_result(Some(answer), 1);
    let evaluations = evaluations_of(std::slice::from_ref(&seat));
    json!({
        "caseId": case_id,
        "outcome": outcome,
        "unitRunId": unit_run_id,
        "results": [seat],
        "evaluations": evaluations,
        "seatLaunchesUsed": 0,
        "gate": gate,
    })
}

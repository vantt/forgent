//! `workflow status <id>`: a case's run state with the projection as one `case` block, the process that advances it,
//! whether the bindings of its worktrees agree with its ledger, and who served each finished seat.

use std::path::Path;

use fgos_execution::js::truthy;
use fgos_execution::seat_resolver::{legacy_family_of, seat_key_of};
use serde_json::{json, Map, Value};

use crate::bindings::inspect_case_bindings;
use crate::ledger::{run_dir, LedgerError};
use crate::lock::advance_report;
use crate::projection::{items, read_case_projection};

/// The refusal every verb gives for an id that names no case.
pub fn case_not_found(case_id: &str) -> LedgerError {
    LedgerError {
        code: "case-not-found",
        message: format!("Workflow run \"{case_id}\" not found"),
    }
}

/// What `status` adds to a run's own fields: the projection, as one block.
pub fn case_block(p: &Value) -> Value {
    let get = |key: &str| p.get(key).cloned().unwrap_or(Value::Null);
    let live: Vec<Value> = items(p.get("liveReservations"))
        .iter()
        .map(|r| {
            let mut row = Map::new();
            for key in [
                "reservationId",
                "activity",
                "unitId",
                "writes",
                "worktree",
                "counters",
            ] {
                if let Some(v) = r.get(key) {
                    row.insert(key.into(), v.clone());
                }
            }
            Value::Object(row)
        })
        .collect();
    json!({
        "caseId": get("caseId"),
        "kind": if p.get("kind") == Some(&json!("guide")) { "conductor" } else { "playbook" },
        "open": get("open"),
        "closed": get("closed"),
        "frame": get("frame"),
        "frameRemaining": get("frameRemaining"),
        "frameExhausted": get("frameExhausted"),
        "deviations": get("deviations"),
        "milestones": get("milestones"),
        "eligible": get("eligible"),
        "routes": { "points": get("routePoints"), "unlisted": get("unlistedPath") },
        "openGates": get("openGates"),
        "liveReservations": live,
        "bindings": get("bindings"),
        "closable": get("closable"),
    })
}

fn account_of(binding: &Value) -> Value {
    if let Some(account) = binding.get("account").filter(|a| truthy(Some(a))) {
        let part = |k: &str| fgos_execution::js::text(account.get(k));
        return json!(format!("{}/{}", part("pool"), part("id")));
    }
    binding
        .get("provenance")
        .and_then(|p| p.get("account"))
        .and_then(|a| a.get("skipped"))
        .and_then(|s| s.get("reason"))
        .filter(|r| !r.is_null())
        .cloned()
        .unwrap_or(Value::Null)
}

fn or_null(value: Option<&Value>) -> Value {
    value
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or(Value::Null)
}

/// Which executor and provider actually served each seat of a run, per step, unit and seat. The binding a seat was
/// planned with can differ from the one that settled it (a provider limit moves it to another account or candidate).
pub fn seat_providers(state: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    for (step_id, step) in state
        .get("steps")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        for (unit_id, unit) in step
            .get("units")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            for result in items(unit.get("results")) {
                let empty = json!({});
                let binding = result
                    .get("binding")
                    .filter(|b| !b.is_null())
                    .unwrap_or(&empty);
                let fallback = binding
                    .get("provenance")
                    .and_then(|p| p.get("fallbackFrom"))
                    .filter(|v| !v.is_null())
                    .or_else(|| binding.get("fallbackFrom").filter(|v| !v.is_null()));
                let executor = binding
                    .get("executor")
                    .filter(|v| !v.is_null())
                    .or_else(|| result.get("runResult").and_then(|r| r.get("executorId")));
                let family = binding
                    .get("family")
                    .filter(|v| !v.is_null())
                    .or_else(|| legacy_family_of(result));
                let moved = match fallback.filter(|f| truthy(Some(f))) {
                    Some(f) => {
                        let mut m = Map::new();
                        for key in ["executor", "kind", "reason"] {
                            if let Some(v) = f.get(key) {
                                m.insert(key.into(), v.clone());
                            }
                        }
                        Value::Object(m)
                    }
                    None => Value::Null,
                };
                rows.push(json!({
                    "step": step_id,
                    "unit": unit_id,
                    "seat": or_null(seat_key_of(result)),
                    "role": or_null(result.get("role")),
                    "round": or_null(result.get("round")),
                    "persona": or_null(binding.get("persona")),
                    "executor": or_null(executor),
                    "invocation": or_null(binding.get("invocation")),
                    "family": or_null(family),
                    "model": or_null(binding.get("model")),
                    "outcome": or_null(result.get("outcome")),
                    "account": account_of(binding),
                    "movedFrom": moved,
                }));
            }
        }
    }
    rows
}

/// The status of one case: its run state's own fields, then `seatProviders`, `advance`, `case` and
/// `bindingsJudgment`. A playbook case is `running` while someone holds `advance`; a conductor case while an attempt
/// of its is still alive, and it never suggests a resume.
pub fn status_workflow(main_root: &Path, case_id: &str, now_ms: i64) -> Result<Value, LedgerError> {
    let dir = run_dir(main_root, case_id)?;
    let read = read_case_projection(main_root, case_id, false)?;
    if read.events.is_empty() {
        return Err(case_not_found(case_id));
    }
    let projection = &read.projection;
    let mut advance = advance_report(&dir, case_id, &read.state, &read.events, now_ms);
    if projection.get("kind") == Some(&json!("guide")) {
        if let Some(a) = advance.as_object_mut() {
            a.shift_remove("hint");
            a.insert(
                "running".into(),
                json!(!items(projection.get("liveReservations")).is_empty()),
            );
            a.insert("pid".into(), Value::Null);
        }
    }
    let marker = format!("case {case_id} ");
    let problems: Vec<String> = inspect_case_bindings(main_root)
        .problems
        .into_iter()
        .filter(|p| p.contains(&marker))
        .collect();
    let mut out = read.state.as_object().cloned().unwrap_or_default();
    out.insert(
        "seatProviders".into(),
        Value::Array(seat_providers(&read.state)),
    );
    out.insert("advance".into(), advance);
    out.insert("case".into(), case_block(projection));
    out.insert(
        "bindingsJudgment".into(),
        json!({ "sound": problems.is_empty(), "problems": problems }),
    );
    Ok(Value::Object(out))
}

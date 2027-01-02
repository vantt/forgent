//! How a Workflow case begins and how a resume reads it: the frame a case opens with (the guide's defaults, narrowed
//! by `--frame`), the run directory and its first ledger line, the opening events, the charge a nested case puts on
//! its parent's frame (and its refund), and what a resume of a failed run reopens. The roots, the definition and the
//! run-level checks a start needs are resolved by the host wiring, which calls these in order.

use std::path::{Path, PathBuf};

use fgos_execution::handoff::sha256_hex;
use fgos_execution::js::{self, truthy};
use serde_json::{json, Map, Value};

use crate::bindings::{bind_worktree, Bound};
use crate::definition::guide::RIGOR_ORDER;
use crate::definition::json_sha256;
use crate::ledger::write::{append_event, now_iso};
use crate::ledger::{self, event_type, payload, LedgerError};
use crate::lock::{try_acquire_advance, AdvanceHold};
use crate::projection::{items, project_case, CurrentDigests};
use crate::runtime::write_settle_pending;

fn refused(code: &'static str, message: impl Into<String>) -> LedgerError {
    LedgerError {
        code,
        message: message.into(),
    }
}

const FRAME_COUNT_KEYS: [&str; 5] = [
    "dispatches",
    "mutatingDispatches",
    "fallbackPerSeat",
    "deviationsBeforeAsk",
    "seatLaunchesPerDispatch",
];

/// The pairs of a `--frame key=value,key=value` text, in order. A value may hold `=`; a pair with no key or no `=`
/// is refused.
pub fn parse_frame_flag(text: &str) -> Result<Vec<(String, String)>, LedgerError> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for pair in text.split(',') {
        let (key, value) = match pair.find('=') {
            Some(at) => (js::trim(&pair[..at]), js::trim(&pair[at + 1..])),
            None => ("", ""),
        };
        if key.is_empty() {
            return Err(refused(
                "invalid-frame",
                format!(
                    "--frame takes key=value pairs, e.g. dispatches=3,rigorFloor=high; \"{}\" has no key",
                    js::trim(pair)
                ),
            ));
        }
        match pairs.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value.to_string(),
            None => pairs.push((key.to_string(), value.to_string())),
        }
    }
    Ok(pairs)
}

/// The frame a case opens with: the guide's defaults narrowed by `given` (the `--frame` text) and never widened. A
/// count may only go down and the rigor floor only up; a count the guide leaves to the approver takes what is given.
/// A guide with no frame defaults has none (`null`), and refuses any `--frame`.
pub fn resolve_frame(guide: &Value, given: Option<&str>) -> Result<Value, LedgerError> {
    let asked = match given {
        Some(text) => parse_frame_flag(text)?,
        None => Vec::new(),
    };
    let Some(defaults) = guide.get("frameDefaults").filter(|d| !d.is_null()) else {
        if !asked.is_empty() {
            let id = guide
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("this workflow");
            return Err(refused(
                "invalid-frame",
                format!("--frame narrows the frame defaults of a guide, and \"{id}\" states none"),
            ));
        }
        return Ok(Value::Null);
    };
    let mut frame = defaults.as_object().cloned().unwrap_or_default();
    let rank = |r: &str| RIGOR_ORDER.iter().position(|o| *o == r);
    for (key, raw) in asked {
        if key == "rigorFloor" {
            let Some(asked_rank) = rank(&raw) else {
                return Err(refused(
                    "invalid-frame",
                    format!(
                        "--frame rigorFloor must be one of [{}], got \"{raw}\"",
                        RIGOR_ORDER.join(", ")
                    ),
                ));
            };
            let floor = frame
                .get("rigorFloor")
                .and_then(Value::as_str)
                .unwrap_or("");
            if rank(floor).is_some_and(|f| asked_rank < f) {
                return Err(refused(
                    "invalid-frame",
                    format!("--frame rigorFloor={raw} lowers the guide's floor {floor}; a case may only raise it"),
                ));
            }
            frame.insert(key, json!(raw));
            continue;
        }
        if !FRAME_COUNT_KEYS.contains(&key.as_str()) {
            let mut allowed: Vec<&str> = FRAME_COUNT_KEYS.to_vec();
            allowed.push("rigorFloor");
            return Err(refused(
                "invalid-frame",
                format!(
                    "--frame has unknown key \"{key}\" (allowed: {})",
                    allowed.join(", ")
                ),
            ));
        }
        // `Number(raw)`: an empty value is 0, a whole float counts.
        let number = if raw.is_empty() {
            Some(0.0)
        } else {
            raw.parse::<f64>().ok()
        };
        let value = number
            .filter(|v| v.fract() == 0.0 && *v >= 0.0 && *v <= 9_007_199_254_740_991.0)
            .map(|v| v as i64);
        let Some(value) = value else {
            return Err(refused(
                "invalid-frame",
                format!("--frame {key} must be a non-negative integer, got \"{raw}\""),
            ));
        };
        if let Some(default) = frame.get(&key).and_then(Value::as_i64) {
            if value > default {
                return Err(refused(
                    "invalid-frame",
                    format!("--frame {key}={value} widens the guide's default {default}; a case may only narrow its frame"),
                ));
            }
        }
        frame.insert(key, json!(value));
    }
    Ok(Value::Object(frame))
}

/// `sha256` + hex of the text an owner's request is: what `request-received` stands for.
pub fn digest_text(text: &str) -> String {
    format!("sha256:{}", sha256_hex(text.as_bytes()))
}

/// What the first ledger line of a new run records besides its id.
#[derive(Debug, Clone, Default)]
pub struct NewRun {
    pub workflow_id: String,
    pub workflow: Value,
    pub config_snapshot: Value,
    pub request: Option<String>,
    pub stance_options: Vec<Value>,
    pub context_refs: Vec<Value>,
    /// The work type of the item the case is opened for, which picks a decision's variant; `None` for a case of
    /// no item.
    pub work_type: Option<String>,
    pub seats: Option<Value>,
    pub effort: Option<String>,
    pub timeout_ms: Option<u64>,
    pub account: Option<String>,
}

/// Record a new run: its directory, made exclusively (a run id is never reused), and the `workflow.start` line as
/// the first thing in it. Answers the run directory.
pub fn create_workflow_run(
    main_root: &Path,
    run_id: &str,
    run: &NewRun,
) -> Result<PathBuf, LedgerError> {
    let run_dir = ledger::run_dir(main_root, run_id)?;
    let runs = run_dir.parent().map(Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(&runs).map_err(|e| {
        refused(
            "ledger-io",
            format!("{} cannot be made: {e}", runs.display()),
        )
    })?;
    match std::fs::create_dir(&run_dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(refused(
                "case-exists",
                format!("Workflow run \"{run_id}\" already exists"),
            ))
        }
        Err(e) => {
            return Err(refused(
                "ledger-io",
                format!("{} cannot be made: {e}", run_dir.display()),
            ))
        }
    }
    let mut p = Map::new();
    p.insert("workflowRunId".into(), json!(run_id));
    p.insert("workflowId".into(), json!(run.workflow_id));
    p.insert("workflow".into(), run.workflow.clone());
    p.insert(
        "configSnapshot".into(),
        if truthy(Some(&run.config_snapshot)) {
            run.config_snapshot.clone()
        } else {
            Value::Null
        },
    );
    let request = run.request.as_deref().filter(|r| !js::trim(r).is_empty());
    p.insert("request".into(), request.map_or(Value::Null, |r| json!(r)));
    p.insert(
        "stanceOptions".into(),
        Value::Array(run.stance_options.clone()),
    );
    p.insert("contextRefs".into(), Value::Array(run.context_refs.clone()));
    if let Some(work_type) = run.work_type.as_ref().filter(|t| !t.is_empty()) {
        p.insert("workType".into(), json!(work_type));
    }
    if let Some(seats) = run.seats.as_ref().filter(|s| truthy(Some(s))) {
        p.insert("seats".into(), seats.clone());
    }
    if let Some(effort) = run.effort.as_ref().filter(|e| !e.is_empty()) {
        p.insert("effort".into(), json!(effort));
    }
    if let Some(timeout) = run.timeout_ms.filter(|t| *t > 0) {
        p.insert("timeoutMs".into(), json!(timeout));
    }
    if let Some(account) = run.account.as_ref().filter(|a| !a.is_empty()) {
        p.insert("account".into(), json!(account));
    }
    let line = ledger::write::line_of(1, &now_iso(), "workflow.start", Value::Object(p));
    let file = run_dir.join("events.jsonl");
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .and_then(|mut f| {
            use std::io::Write;
            f.write_all(line.as_bytes())?;
            f.sync_all()
        });
    match written {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(refused(
                "case-exists",
                format!("Workflow run \"{run_id}\" already has a ledger"),
            ))
        }
        Err(e) => {
            return Err(refused(
                "ledger-io",
                format!("{} cannot be written: {e}", file.display()),
            ))
        }
    }
    if let Ok(dir) = std::fs::File::open(&runs) {
        let _ = dir.sync_all();
    }
    Ok(run_dir)
}

/// A nested case's charge on its parent's frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentCharge {
    pub parent_case_id: String,
    pub reservation_id: String,
}

/// What `case.opened` records beyond the guide: the frame, the request, the commit it starts from, the milestones
/// it takes over and the parent it is charged to.
pub struct Opening<'a> {
    pub guide: &'a Value,
    pub frame: &'a Value,
    pub request: Option<&'a str>,
    /// The commit `HEAD` of the case's worktree is; an inherited case's base wins.
    pub base_commit: Option<String>,
    pub legacy: bool,
    pub parent: Option<&'a ParentCharge>,
    pub inherits: Option<&'a Value>,
    /// The plan the case serves, `{ dir, mainCommit }`: its plan-scoped checks are kept per plan.
    pub plan: Option<&'a Value>,
    /// The worktree a conductor case is going to write in, with its `(commonDir, ref)`.
    pub worktree: Option<(&'a Path, Value, Value)>,
}

/// Open the case on its ledger, under `hold`: `case.opened` with the guide's snapshot reference, the frame and the
/// request digest, and, for a conductor case with writing activities, the binding of its worktree (a worktree that
/// cannot be bound closes the case at once and refuses the start). A ledger that carries `case.opened` already is
/// left alone (`false`).
pub fn open_case_on_ledger(
    main_root: &Path,
    hold: &AdvanceHold,
    opening: Opening<'_>,
) -> Result<bool, LedgerError> {
    let case_id = hold.case_id().to_string();
    let events = ledger::read_events(main_root, &case_id, false)?;
    if events.iter().any(|e| event_type(e) == "case.opened") {
        return Ok(false);
    }
    let guide = opening.guide;
    let mut p = Map::new();
    p.insert("caseId".into(), json!(case_id));
    p.insert(
        "kind".into(),
        guide.get("kind").cloned().unwrap_or(Value::Null),
    );
    p.insert(
        "guide".into(),
        json!({ "id": guide.get("id"), "sha256": json_sha256(guide) }),
    );
    p.insert("frame".into(), opening.frame.clone());
    p.insert(
        "requestDigest".into(),
        json!(digest_text(opening.request.unwrap_or(""))),
    );
    let base = opening
        .inherits
        .and_then(|i| i.get("baseCommit"))
        .filter(|b| !b.is_null())
        .cloned()
        .unwrap_or_else(|| {
            opening
                .base_commit
                .clone()
                .map_or(Value::Null, Value::String)
        });
    p.insert("baseCommit".into(), base);
    p.insert("openedAt".into(), json!(now_iso()));
    if let Some(inherits) = opening.inherits {
        p.insert("inherits".into(), inherits.clone());
    }
    if let Some(plan) = opening.plan {
        p.insert("plan".into(), plan.clone());
    }
    if let Some(parent) = opening.parent {
        p.insert(
            "parent".into(),
            json!({ "caseId": parent.parent_case_id, "reservationId": parent.reservation_id }),
        );
    }
    if opening.legacy {
        p.insert("legacy".into(), json!(true));
    }
    append_event(main_root, hold, "case.opened", Value::Object(p))?;
    let writes = items(guide.get("activities"))
        .iter()
        .any(|a| a.get("effects").and_then(Value::as_str) == Some("writes"));
    if guide.get("kind").and_then(Value::as_str) == Some("guide") && writes {
        if let Some((worktree, common_dir, reference)) = opening.worktree {
            if let Bound::Refused(read) = bind_worktree(
                main_root,
                hold,
                worktree,
                Some(&common_dir),
                Some(&reference),
            )? {
                append_event(
                    main_root,
                    hold,
                    "case.closed",
                    json!({ "closedAt": now_iso(), "reason": read.answer }),
                )?;
                let held = read
                    .record
                    .as_ref()
                    .and_then(|r| r.get("caseId"))
                    .and_then(Value::as_str)
                    .map_or(String::new(), |c| format!(", held by case {c}"));
                return Err(refused(
                    read.answer,
                    format!(
                        "Workflow case \"{case_id}\" was not opened: worktree {} cannot be bound ({}{held})",
                        worktree.display(),
                        read.answer
                    ),
                ));
            }
        }
    }
    Ok(true)
}

/// What a nested case or wave spends of its parent's frame: the dispatches and writing dispatches its own frame
/// grants, or, with no frame to say, one dispatch per Unit it declares (writing ones counted apart).
pub fn nested_counters_of(workflow: &Value, frame: &Value) -> Value {
    let units: Vec<&Value> = items(workflow.get("steps"))
        .iter()
        .flat_map(|s| items(s.get("units")))
        .collect();
    let writing = units
        .iter()
        .filter(|u| !items(u.get("template").and_then(|t| t.get("writes"))).is_empty())
        .count();
    let count = |key: &str, fallback: usize| {
        frame
            .get(key)
            .and_then(Value::as_i64)
            .map_or(json!(fallback), |v| json!(v))
    };
    json!({
        "dispatches": count("dispatches", units.len()),
        "mutatingDispatches": count("mutatingDispatches", writing),
    })
}

/// Charge `counters` to the frame of the parent case `hold` holds, as reservation `reservation_id`. A second call
/// with the same id changes nothing. Refused `case-closed`, `frame-remaining-unknown` or `frame-exhausted`.
pub fn reserve_parent_frame(
    main_root: &Path,
    hold: &AdvanceHold,
    reservation_id: &str,
    child_ref: &str,
    counters: &Value,
) -> Result<(), LedgerError> {
    let events = ledger::read_events(main_root, hold.case_id(), false)?;
    let has = |kind: &str| {
        events.iter().any(|e| {
            event_type(e) == kind
                && payload(e).get("reservationId").and_then(Value::as_str) == Some(reservation_id)
        })
    };
    if has("reservation") {
        return Ok(());
    }
    let state = crate::ledger::state::project_workflow_state(&events);
    let guide = crate::projection::guide_of_events(&events);
    let projection = project_case(&events, &CurrentDigests::new(), &state, &guide);
    if projection.get("open") != Some(&Value::Bool(true)) {
        return Err(refused(
            "case-closed",
            "the nested case was not opened: the parent case is closed",
        ));
    }
    let need_d = counters
        .get("dispatches")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let need_m = counters
        .get("mutatingDispatches")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if truthy(projection.get("frame")) {
        let left = &projection["frameRemaining"];
        let (left_d, left_m) = (
            left.get("dispatches").and_then(Value::as_i64),
            left.get("mutatingDispatches").and_then(Value::as_i64),
        );
        if left_d.is_none() || (need_m > 0 && left_m.is_none()) {
            return Err(refused(
                "frame-remaining-unknown",
                "the nested case was not opened: what is left of the parent frame is not known",
            ));
        }
        let left_d = left_d.unwrap_or(0);
        if left_d < need_d || (need_m > 0 && left_m.unwrap_or(0) < need_m) {
            return Err(refused(
                "frame-exhausted",
                format!("the nested case was not opened: the parent frame has {left_d} dispatches left, the nested case needs {need_d}"),
            ));
        }
    }
    append_event(
        main_root,
        hold,
        "reservation",
        json!({
            "reservationId": reservation_id, "activity": null, "unitId": null, "nested": { "childRef": child_ref },
            "writes": [], "worktree": null, "counters": { "dispatches": need_d, "mutatingDispatches": need_m },
            "seatLaunchCeiling": null, "unitRunId": null,
        }),
    )?;
    Ok(())
}

/// Charge a nested case to its parent before the child opens, in a short section of the parent's `advance` released
/// before anything else happens. Refused `case-admission-busy` while the parent is held (ask again).
pub fn charge_nested_case(
    main_root: &Path,
    parent_case_id: &str,
    reservation_id: &str,
    child_ref: &str,
    counters: &Value,
) -> Result<ParentCharge, LedgerError> {
    let Some(hold) = try_acquire_advance(main_root, parent_case_id, None)? else {
        return Err(refused(
            "case-admission-busy",
            format!("case {parent_case_id} is being advanced by another process; its frame cannot be charged now, ask again"),
        ));
    };
    reserve_parent_frame(main_root, &hold, reservation_id, child_ref, counters)?;
    hold.release();
    Ok(ParentCharge {
        parent_case_id: parent_case_id.to_string(),
        reservation_id: reservation_id.to_string(),
    })
}

fn refund_settle(reservation_id: &str) -> Value {
    json!({ "reservationId": reservation_id, "outcome": "refunded", "receipts": [], "achieved": [], "seatLaunchesUsed": 0 })
}

/// Give a nested case's charge back after the child could not open. A parent that is held keeps the refund as a
/// settle-pending file the next holder of its `advance` folds in; both ways are idempotent on the reservation id.
pub fn refund_nested_case(main_root: &Path, charge: &ParentCharge) -> Result<(), LedgerError> {
    let Some(hold) = try_acquire_advance(main_root, &charge.parent_case_id, None)? else {
        return write_settle_pending(
            main_root,
            &charge.parent_case_id,
            &refund_settle(&charge.reservation_id),
        );
    };
    let events = ledger::read_events(main_root, hold.case_id(), false)?;
    let has = |kind: &str| {
        events.iter().any(|e| {
            event_type(e) == kind
                && payload(e).get("reservationId").and_then(Value::as_str)
                    == Some(charge.reservation_id.as_str())
        })
    };
    if !has("reservation") {
        return Err(refused(
            "reservation-unknown",
            format!(
                "parent case \"{}\" has no reservation \"{}\" to refund",
                charge.parent_case_id, charge.reservation_id
            ),
        ));
    }
    if !has("settle") {
        append_event(
            main_root,
            &hold,
            "settle",
            refund_settle(&charge.reservation_id),
        )?;
    }
    Ok(())
}

/// Whether a run of `workflow` can stop at a human gate: a step gated `human`, or a guide row guarded
/// `human-consent`.
pub fn has_human_gate(workflow: &Value) -> bool {
    items(workflow.get("steps")).iter().any(|s| {
        s.get("gate")
            .and_then(|g| g.get("kind"))
            .and_then(Value::as_str)
            == Some("human")
    }) || items(workflow.get("guide").and_then(|g| g.get("must")))
        .iter()
        .any(|r| r.get("guard").and_then(Value::as_str) == Some("human-consent"))
}

/// The failed step a resume runs again, `None` when the run did not fail. A step that failed on infrastructure (a
/// unit marked `rerunnable`) reopens; one a verdict ended is refused `nothing-to-resume`.
pub fn failed_step_to_reopen(state: &Value) -> Result<Option<String>, LedgerError> {
    if state.get("status").and_then(Value::as_str) != Some("failed") {
        return Ok(None);
    }
    let failed = state
        .get("steps")
        .and_then(Value::as_object)
        .and_then(|steps| {
            steps
                .values()
                .find(|s| s.get("status").and_then(Value::as_str) == Some("failed"))
        });
    let Some(failed) = failed else {
        return Ok(None);
    };
    let rerunnable = failed
        .get("units")
        .and_then(Value::as_object)
        .is_some_and(|units| units.values().any(|u| truthy(u.get("rerunnable"))));
    if rerunnable {
        return Ok(Some(js::text(failed.get("id"))));
    }
    Err(refused(
        "nothing-to-resume",
        format!(
            "nothing-to-resume: step {} ended {}",
            js::text(failed.get("id")),
            js::text(failed.get("outcome"))
        ),
    ))
}

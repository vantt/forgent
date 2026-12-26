//! Runtime state beside a case's ledger, and the one drain that folds it in. None of these files is a ledger line. A
//! settle-pending file is a settle that could not take `advance`. A gate-answer round is one answer, made once and
//! never rewritten: its file is created exclusively, and the `gate.answer` event that consumes it is appended by
//! whoever holds `advance` next ([`drain_case_inbox`]), so an answer never writes the ledger itself. Both are written by
//! processes other than the one that folds them, so they are read as agent-written input. Everything here is folded
//! into the ledger; the ledger is the truth.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fgos_execution::case_paths::gate_answer_file;
use fgos_execution::custody::worktree_key;
use fgos_execution::js;
use fgos_execution::outcome::NOT_STARTED_OUTCOME;
use serde_json::{json, Map, Value};

use crate::admission::consent::{workflow_step_subject, ConsentPort};
use crate::bindings::{repair_case_bindings, unbind_worktree};
use crate::ledger::state::{assign, key_of};
use crate::ledger::write::{append_event, now_iso};
use crate::ledger::{event_type, fgos_dir, payload, read_events, run_dir, LedgerError};
use crate::lock::AdvanceHold;
use crate::projection::{
    decision_for, guide_of_events, items, project_case, work_type_of, CurrentDigests,
};

/// The id prefix of the Unit run a case gate makes; a gate has no unit record to resume.
pub const GATE_RUN_PREFIX: &str = "gate-run-";

// The largest real inbox file seen was 763 bytes (an answer round); a settle carries a few receipts.
const INBOX_FILE_MAX_BYTES: u64 = 256 * 1024;

fn refusal(code: &'static str, message: String) -> LedgerError {
    LedgerError { code, message }
}

fn io_error(what: String, e: std::io::Error) -> LedgerError {
    refusal("runtime-io", format!("{what}: {e}"))
}

/// Write a runtime file whole (temporary file, fsync, rename), making its directory.
fn write_text(file: &Path, text: &str) -> Result<(), LedgerError> {
    let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
        return Err(refusal(
            "runtime-io",
            format!("{} names no file", file.display()),
        ));
    };
    std::fs::create_dir_all(dir)
        .map_err(|e| io_error(format!("{} cannot be made", dir.display()), e))?;
    fgos_durable_file::replace_durably_with_mode(
        dir,
        &name.to_string_lossy(),
        text.as_bytes(),
        0o644,
    )
    .map(|_| ())
    .map_err(|e| {
        refusal(
            "runtime-io",
            format!("{} cannot be written: {e}", file.display()),
        )
    })
}

/// A file another process may have written, or why it cannot be read: never follows a link, never waits on a pipe.
fn read_inbox(file: &Path) -> Result<Value, String> {
    let not_regular = "it is not a regular file (a pipe, a link or a directory)".to_string();
    let meta = std::fs::symlink_metadata(file).map_err(|e| format!("it cannot be read ({e})"))?;
    if !meta.is_file() {
        return Err(not_regular);
    }
    let bytes =
        fgos_durable_file::read_capped(file, INBOX_FILE_MAX_BYTES).map_err(|e| match e {
            fgos_durable_file::ReadCappedError::TooLarge => {
                format!("it is larger than {INBOX_FILE_MAX_BYTES} bytes")
            }
            fgos_durable_file::ReadCappedError::Io(e) => format!("it cannot be read ({e})"),
        })?;
    serde_json::from_slice(&bytes).map_err(|e| format!("it cannot be read ({e})"))
}

/// The path of an inbox file relative to its case directory, with `/` separators.
fn inbox_name(case_dir: &Path, file: &Path) -> String {
    let relative = file.strip_prefix(case_dir).unwrap_or(file);
    relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// The `.json` names of a directory, sorted; none when it is not a directory.
fn list_json(dir: &Path) -> Vec<String> {
    if !std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Vec::new();
    }
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".json"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// JavaScript's `===` between two JSON values: numbers by value, the rest as JSON.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::Object(_) | Value::Array(_)), _)
        | (_, Some(Value::Object(_) | Value::Array(_))) => false,
        _ => a == b,
    }
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

// ---- settles ----------------------------------------------------------------------------------------------------

/// Whether nothing can still be running or resumed for a live reservation. Only positive evidence counts: a writing
/// worktree that exists, whose custody lease nobody holds, and a Unit run that is not resumable (no record, or one
/// settled with no controller left); a gate's run never has a record.
fn reservation_dead(main_root: &Path, reservation: &Value) -> bool {
    let fgos = fgos_dir(main_root);
    let Some(worktree) = str_of(reservation, "worktree").filter(|w| !w.is_empty()) else {
        return false;
    };
    if !Path::new(worktree).exists()
        || fgos_execution::custody::custody_held(&fgos, Path::new(worktree))
    {
        return false;
    }
    let unit_run_id = str_of(reservation, "unitRunId");
    if unit_run_id.is_some_and(|id| id.starts_with(GATE_RUN_PREFIX)) {
        return true;
    }
    let run =
        fgos_execution::record_facts::unit_run_facts_at(&fgos, unit_run_id.unwrap_or_default());
    !run.exists || (run.settled && !run.controller_held)
}

/// Leave a settle beside the ledger when `advance` could not be taken: the next holder folds it in before anything
/// else ([`drain_case_inbox`]), so a receipt is never lost.
pub fn write_settle_pending(
    main_root: &Path,
    case_id: &str,
    settle: &Value,
) -> Result<(), LedgerError> {
    let name = format!("{}.json", js::text(settle.get("reservationId")));
    let file = run_dir(main_root, case_id)?
        .join("settle-pending")
        .join(name);
    let text = serde_json::to_string_pretty(settle).unwrap_or_default();
    write_text(&file, &format!("{text}\n"))
}

/// The ledger's settle record: what the Unit shape of a Unit run's end (`result`) and the achievements the Workflow
/// accepted for it (`achieved`, `receipts`) become on the case's ledger.
pub fn settle_record(
    reservation: &Value,
    result: &Value,
    achieved: Value,
    receipts: Value,
) -> Value {
    let or_null = |v: Option<&Value>| v.filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
    let mut settle = Map::new();
    settle.insert(
        "reservationId".into(),
        or_null(reservation.get("reservationId")),
    );
    assign(
        &mut settle,
        "activity",
        reservation.get("activity").cloned(),
    );
    settle.insert("unitId".into(), or_null(reservation.get("unitId")));
    settle.insert("unitRunId".into(), or_null(result.get("unitRunId")));
    assign(&mut settle, "outcome", result.get("outcome").cloned());
    settle.insert("receipts".into(), receipts);
    settle.insert("achieved".into(), achieved);
    settle.insert(
        "seatLaunchesUsed".into(),
        result
            .get("seatLaunchesUsed")
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or(json!(0)),
    );
    // The case waits for the lead's answer to this run before the activity runs again.
    if js::truthy(result.get("wrongBrief")) {
        settle.insert("wrongBrief".into(), json!(true));
    }
    if js::truthy(result.get("frameExhausted")) {
        settle.insert("frameExhausted".into(), json!(true));
    }
    if js::truthy(result.get("gate")) {
        settle.insert("gate".into(), result["gate"].clone());
    }
    settle.insert(
        "blind".into(),
        json!(reservation.get("blind") == Some(&Value::Bool(true))),
    );
    settle.insert("settledAt".into(), json!(now_iso()));
    Value::Object(settle)
}

/// Record a settle on the ledger of the case `hold` holds, once, and let go of the binding the ledger shows for the
/// reservation's worktree (the unbind waits for a quiet attempt). A settle already on the ledger is not appended again,
/// except that a real settle follows a `not-started` release: the projection reads the later settle, and only the
/// first one unbinds. Whether the settle was appended now.
pub fn apply_settle(
    main_root: &Path,
    hold: &AdvanceHold,
    settle: &Value,
    events: Option<&[Value]>,
) -> Result<bool, LedgerError> {
    let read;
    let known = match events {
        Some(events) => events,
        None => {
            read = read_events(main_root, hold.case_id(), false)?;
            &read
        }
    };
    let id = settle.get("reservationId");
    let earlier: Vec<&Value> = known
        .iter()
        .filter(|e| event_type(e) == "settle" && same(payload(e).get("reservationId"), id))
        .collect();
    let not_started = |v: Option<&Value>| v.and_then(Value::as_str) == Some(NOT_STARTED_OUTCOME);
    // A settle that left a claim of a wrong brief is followed by the settle of the answered resume.
    let fresh = earlier.iter().all(|e| {
        not_started(payload(e).get("outcome")) || js::truthy(payload(e).get("wrongBrief"))
    }) && (earlier.is_empty() || !not_started(settle.get("outcome")));
    if fresh {
        append_event(main_root, hold, "settle", settle.clone())?;
    }
    let worktree = known
        .iter()
        .find(|e| event_type(e) == "reservation" && same(payload(e).get("reservationId"), id))
        .and_then(|e| payload(e).get("worktree"))
        .and_then(Value::as_str)
        .filter(|w| !w.is_empty());
    if let (Some(worktree), true) = (worktree, earlier.is_empty()) {
        // The binding records the resolved root of the worktree, the reservation the path it was asked with; the
        // identity key is the same for every spelling of one worktree (on Windows the resolved form is `\\?\`-prefixed).
        let wanted = worktree_key(Path::new(worktree));
        let held = known
            .iter()
            .rev()
            .find(|e| {
                event_type(e) == "binding"
                    && (str_of(payload(e), "worktreeRoot") == Some(worktree)
                        || (wanted.is_some() && str_of(payload(e), "key") == wanted.as_deref()))
            })
            .map(payload);
        if let Some(held) = held.filter(|h| str_of(h, "state") == Some("bound")) {
            let generation = held.get("generation").cloned().unwrap_or(Value::Null);
            unbind_worktree(
                main_root,
                hold,
                &generation,
                &key_of(held.get("key")),
                Some(worktree),
            )?;
        }
    }
    Ok(fresh)
}

/// Give back, with Execution's settle for a run that never started, each live reservation proven dead; whether any was.
fn release_dead_reservations(
    main_root: &Path,
    hold: &AdvanceHold,
    events: &[Value],
) -> Result<bool, LedgerError> {
    if !events.iter().any(|e| event_type(e) == "reservation") {
        return Ok(false);
    }
    let state = crate::ledger::project_workflow_state(events);
    let projection = project_case(
        events,
        &CurrentDigests::new(),
        &state,
        &guide_of_events(events),
    );
    let dead: Vec<&Value> = items(projection.get("liveReservations"))
        .iter()
        .filter(|r| reservation_dead(main_root, r))
        .collect();
    let released = fgos_execution::admission::released_unit_run_settle(hold.case_id());
    for reservation in &dead {
        let settle = settle_record(reservation, &released, json!([]), json!([]));
        apply_settle(main_root, hold, &settle, Some(events))?;
    }
    Ok(!dead.is_empty())
}

// ---- gate-answer rounds -----------------------------------------------------------------------------------------

/// The answer file of a gate and the directory its rounds are kept in.
fn rounds_dir(
    main_root: &Path,
    case_id: &str,
    step_id: &str,
) -> Result<(PathBuf, PathBuf), LedgerError> {
    let file = gate_answer_file(&fgos_dir(main_root), case_id, step_id).ok_or_else(|| {
        refusal(
            "invalid-step-id",
            format!(
                "gate answer refused: \"{step_id}\" is not a step id that can name an answer file"
            ),
        )
    })?;
    let dir = file.with_extension("rounds");
    Ok((file, dir))
}

fn by_occurrence_then_round(a: &Value, b: &Value) -> Ordering {
    let diff = |key: &str| {
        let (x, y) = (
            a.get(key).and_then(Value::as_f64),
            b.get(key).and_then(Value::as_f64),
        );
        match (x, y) {
            (Some(x), Some(y)) if x != y => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
            _ => Ordering::Equal,
        }
    };
    diff("occurrence").then_with(|| diff("round"))
}

/// The rounds kept under the gate directory of `step_id`, each with `source`: the gate and file it was read from. A
/// file that cannot be read as input is left out and named in `skipped`.
fn rounds_of(
    main_root: &Path,
    case_id: &str,
    step_id: &str,
    skipped: &mut Vec<Value>,
) -> Result<Vec<Value>, LedgerError> {
    let (_, dir) = rounds_dir(main_root, case_id, step_id)?;
    let case_dir = run_dir(main_root, case_id)?;
    let mut rounds = Vec::new();
    for name in list_json(&dir) {
        let file = dir.join(&name);
        match read_inbox(&file) {
            Err(problem) => {
                skipped.push(json!({ "file": inbox_name(&case_dir, &file), "problem": problem }))
            }
            Ok(Value::Object(mut round)) => {
                round.insert("source".into(), json!({ "stepId": step_id, "file": name }));
                rounds.push(Value::Object(round));
            }
            Ok(_) => {}
        }
    }
    rounds.sort_by(by_occurrence_then_round);
    Ok(rounds)
}

/// The mode of the gate a step is, `None` when it is no gate: the step's own gate, else a guide decision point gated
/// at it.
pub fn gate_mode_of_step(events: &[Value], step_id: &str) -> Option<&'static str> {
    let mode = |text: Option<&str>| {
        if text == Some("input") {
            "input"
        } else {
            "consent"
        }
    };
    // A step parked on a worker's wrong-brief claim is answered in input mode, gate of the guide or not.
    if let Some(mode) = parks_of(events, step_id)
        .last()
        .and_then(|e| str_of(payload(e), "mode"))
    {
        return Some(if mode == "input" { "input" } else { "consent" });
    }
    let state = crate::ledger::project_workflow_state(events);
    let gate = state
        .get("steps")
        .and_then(|s| s.get(step_id))
        .and_then(|s| s.get("gate"));
    if let Some(gate) = gate.filter(|g| js::truthy(Some(g))) {
        return Some(mode(gate.get("mode").and_then(Value::as_str)));
    }
    let guide = guide_of_events(events);
    let work_type = work_type_of(events);
    items(guide.get("decisions"))
        .iter()
        .map(|d| decision_for(d, work_type))
        .find(|d| {
            js::truthy(d.get("gate"))
                && items(d.get("should"))
                    .iter()
                    .chain(items(d.get("mayInstead")))
                    .any(|s| s.as_str() == Some(step_id))
        })
        .map(|d| mode(d.get("gate").and_then(Value::as_str)))
}

fn parks_of<'a>(events: &'a [Value], step_id: &str) -> Vec<&'a Value> {
    events
        .iter()
        .filter(|e| event_type(e) == "gate.park" && str_of(payload(e), "stepId") == Some(step_id))
        .collect()
}

const NO_GRANT_PROBLEM: &str = "it says approved without the human gate door's grant (a q- id); only \"fgos workflow answer --approve\" records an approval";

fn approved(round: &Value) -> bool {
    round.get("approved") == Some(&Value::Bool(true))
}

/// An approval that names no grant of the human gate door (a `q-` id).
fn names_no_grant(round: &Value) -> bool {
    let grant = match round.get("grant") {
        None | Some(Value::Null) => String::new(),
        other => js::text(other),
    };
    let is_grant = grant.strip_prefix("q-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    });
    approved(round) && !is_grant
}

/// Whether a gate already has a settling answer on the ledger since it last parked.
fn settled_since_park(
    events: &[Value],
    step_id: &str,
    last_park_seq: f64,
    mode: &str,
    fallback_mode: bool,
) -> bool {
    events.iter().any(|e| {
        let p = payload(e);
        event_type(e) == "gate.answer"
            && str_of(p, "stepId") == Some(step_id)
            && e.get("seq")
                .and_then(Value::as_f64)
                .is_some_and(|s| s > last_park_seq)
            && {
                let answered_mode = if fallback_mode {
                    str_of(p, "mode").unwrap_or(mode)
                } else {
                    mode
                };
                answered_mode == "input" || approved(p)
            }
    })
}

/// Why a round cannot be folded into the ledger now, or `None`. The one predicate the answer verb and the drain
/// share: the round is a file of its own gate (directory and name agree with what it says), the step is a gate of the
/// guide, the round answers the gate's open occurrence, it has the gate's mode, and an approval names the human gate
/// door's grant it was recorded under and the door holds a grant for the step at the digest the round approved. The
/// door is asked last, so only a round that is otherwise foldable costs a call.
fn round_problem(
    events: &[Value],
    round: &Value,
    case_id: &str,
    consent: &dyn ConsentPort,
) -> Option<String> {
    let step_id = js::text(round.get("stepId"));
    let source = round.get("source").cloned().unwrap_or(Value::Null);
    let source_step = js::text(source.get("stepId"));
    if source_step != step_id {
        return Some(format!(
            "its file is kept under gate \"{source_step}\", not \"{step_id}\""
        ));
    }
    let occurrence = js::text(round.get("occurrence"));
    let number = js::text(round.get("round"));
    let file = js::text(source.get("file"));
    if file != format!("{occurrence}-{number}.json") {
        return Some(format!(
            "its file name {file} disagrees with occurrence {occurrence} round {number}"
        ));
    }
    let Some(mode) = gate_mode_of_step(events, &step_id) else {
        return Some(format!("\"{step_id}\" is no gate of the guide"));
    };
    let round_mode = round.get("mode").filter(|m| !m.is_null());
    if round_mode
        .and_then(Value::as_str)
        .unwrap_or(if round_mode.is_some() { "" } else { "consent" })
        != mode
    {
        return Some(format!(
            "it was given in {} mode to a {mode} gate",
            js::text(round.get("mode"))
        ));
    }
    let parks = parks_of(events, &step_id);
    if parks.is_empty()
        || round.get("occurrence").and_then(Value::as_f64) != Some(parks.len() as f64)
    {
        return Some(format!(
            "it answers occurrence {occurrence}, not the gate's open one ({})",
            parks.len()
        ));
    }
    let last_park_seq = parks
        .last()
        .and_then(|e| e.get("seq"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if settled_since_park(events, &step_id, last_park_seq, mode, false) {
        return Some("the gate is already answered and has not been asked again".into());
    }
    if names_no_grant(round) {
        return Some(NO_GRANT_PROBLEM.into());
    }
    if !approved(round) {
        return None;
    }
    let digest = round.get("subjectDigest").and_then(Value::as_str);
    consent
        .require(&workflow_step_subject(case_id, &step_id, digest))
        .err()
        .map(|r| {
            format!(
                "the human gate door holds no grant for its approval ({}): {}",
                r.code, r.detail
            )
        })
}

/// The text of an answer file, drawn from its rounds. A view: deleting it loses nothing. Coercion keeps it from failing
/// on a malformed round; the only refusals left are the YAML door's own limits.
fn render_answer_file(
    case_id: &str,
    step_id: &str,
    rounds: &[Value],
    file: &Path,
) -> Result<String, LedgerError> {
    let entries: Vec<String> = rounds
        .iter()
        .map(|r| {
            let yes = js::truthy(r.get("approved"));
            [
                format!(
                    "### Round at {} ({})",
                    js::text(r.get("answeredAt")),
                    if yes { "Approved" } else { "Clarification" }
                ),
                String::new(),
                format!(
                    "- Approved: {}",
                    if yes {
                        format!("yes (grant {})", js::text(r.get("grant")))
                    } else {
                        "no".into()
                    }
                ),
                String::new(),
                "#### Answer".into(),
                String::new(),
                js::text(r.get("answer")),
                String::new(),
            ]
            .join("\n")
        })
        .collect();
    let latest = rounds.last().cloned().unwrap_or(Value::Null);
    // The rounds are agent-written input, so each field is coerced to the plain value the door can round-trip.
    let plain = |value: Option<&Value>| match value.and_then(js::integer) {
        Some(n) => fgos_yaml_doc::model::Value::Int(n as i64),
        None => fgos_yaml_doc::model::Value::Str(js::text(value)),
    };
    let digest = match latest.get("subjectDigest") {
        None | Some(Value::Null) => "none".to_string(),
        other => js::text(other),
    };
    let meta = vec![
        (
            "approved".to_string(),
            fgos_yaml_doc::model::Value::Str(
                if js::truthy(latest.get("approved")) {
                    "yes"
                } else {
                    "no"
                }
                .into(),
            ),
        ),
        ("occurrence".to_string(), plain(latest.get("occurrence"))),
        ("round".to_string(), plain(latest.get("round"))),
        (
            "subjectDigest".to_string(),
            fgos_yaml_doc::model::Value::Str(digest),
        ),
    ];
    let mut lines = vec![
        String::new(),
        format!("# Owner's answer at the \"{step_id}\" gate"),
        String::new(),
        "This is input from the owner of the Workflow run, given at a human gate; it is not output of another agent."
            .into(),
        String::new(),
        format!("- Workflow run: {case_id}"),
        format!("- Step: {step_id}"),
        "- Answered by: the owner, through \"fgos workflow answer\"".into(),
        String::new(),
        "## Question".into(),
        String::new(),
        js::text(rounds.first().and_then(|r| r.get("question"))),
        String::new(),
        "## Rounds".into(),
        String::new(),
    ];
    lines.extend(entries);
    let shown = file.to_string_lossy();
    fgos_yaml_doc::write_frontmatter(meta, &lines.join("\n"), &shown).map_err(|r| {
        refusal(
            "yaml-refused",
            format!("{} cannot be written: {}", shown, r.rule),
        )
    })
}

fn render_gate_answer_file(
    main_root: &Path,
    case_id: &str,
    step_id: &str,
) -> Result<(), LedgerError> {
    let (file, _) = rounds_dir(main_root, case_id, step_id)?;
    let rounds = rounds_of(main_root, case_id, step_id, &mut Vec::new())?;
    if rounds.is_empty() {
        return Ok(());
    }
    write_text(
        &file,
        &render_answer_file(case_id, step_id, &rounds, &file)?,
    )
}

fn round_consumed(events: &[Value], round: &Value) -> bool {
    events.iter().any(|e| {
        let p = payload(e);
        event_type(e) == "gate.answer"
            && same(p.get("stepId"), round.get("stepId"))
            && same(p.get("occurrence"), round.get("occurrence"))
            && same(p.get("round"), round.get("round"))
    })
}

/// One answer to a gate, as the answer verb gives it.
#[derive(Debug, Clone)]
pub struct GateAnswer<'a> {
    pub step_id: &'a str,
    pub answer: &'a str,
    pub approved: bool,
    /// The human gate door's grant (q- id) an approval was recorded under.
    pub grant: Option<&'a str>,
    pub question: Value,
    /// The digest of what is being approved, as it is at answer time.
    pub subject_digest: Option<&'a str>,
    /// `consent` or `input`.
    pub mode: &'a str,
}

/// Keep an answer as a round of the gate's current occurrence: `{ stepId, occurrence, round, settles }`. Created
/// exclusively and never rewritten: a settling answer (an approval of a consent gate, or any answer to an input gate)
/// closes the occurrence, and a further answer to it is refused by name until the gate parks again.
pub fn record_gate_answer_round(
    main_root: &Path,
    case_id: &str,
    events: &[Value],
    given: &GateAnswer<'_>,
    consent: &dyn ConsentPort,
) -> Result<Value, LedgerError> {
    let step_id = given.step_id;
    let (_, dir) = rounds_dir(main_root, case_id, step_id)?;
    let parks = parks_of(events, step_id);
    if parks.is_empty() {
        return Err(refusal(
            "gate-not-parked",
            format!("gate \"{step_id}\" of \"{case_id}\" has not been asked yet; it can be answered only after it parks"),
        ));
    }
    let occurrence = parks.len();
    let last_park_seq = parks
        .last()
        .and_then(|e| e.get("seq"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let settles = given.mode == "input" || given.approved;
    let kept: Vec<Value> = rounds_of(main_root, case_id, step_id, &mut Vec::new())?
        .into_iter()
        .filter(|r| r.get("occurrence").and_then(Value::as_f64) == Some(occurrence as f64))
        .collect();
    // A round the drain would refuse never reaches the ledger, so it neither settles the gate nor blocks the next one.
    let live: Vec<&Value> = kept
        .iter()
        .filter(|r| {
            round_consumed(events, r) || round_problem(events, r, case_id, consent).is_none()
        })
        .collect();
    let already = || {
        refusal(
            "gate-already-answered",
            format!("gate \"{step_id}\" of \"{case_id}\" is already answered (an approval is never replaced); it can be answered again only when it parks again"),
        )
    };
    if settled_since_park(events, step_id, last_park_seq, given.mode, true)
        || live.iter().any(|r| js::truthy(r.get("settles")))
    {
        return Err(already());
    }
    let last = kept.last();
    if last.is_some_and(|l| live.iter().any(|r| std::ptr::eq(*r, l)) && !round_consumed(events, l))
    {
        return Err(refusal(
            "gate-already-answered",
            format!("an earlier answer to gate \"{step_id}\" is not yet recorded on the ledger; wait for it before answering again"),
        ));
    }
    let number = last
        .and_then(|l| l.get("round"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0) as i64
        + 1;
    let mut record = Map::new();
    record.insert("stepId".into(), json!(step_id));
    record.insert("occurrence".into(), json!(occurrence));
    record.insert("round".into(), json!(number));
    record.insert("answer".into(), json!(given.answer));
    record.insert("approved".into(), json!(given.approved));
    if given.approved {
        record.insert("grant".into(), json!(given.grant));
    }
    record.insert("settles".into(), json!(settles));
    record.insert("mode".into(), json!(given.mode));
    record.insert("question".into(), given.question.clone());
    record.insert("subjectDigest".into(), json!(given.subject_digest));
    record.insert("answeredAt".into(), json!(now_iso()));
    let record = Value::Object(record);
    if names_no_grant(&record) {
        return Err(refusal(
            "consent-missing",
            format!("gate answer refused: {NO_GRANT_PROBLEM}"),
        ));
    }
    std::fs::create_dir_all(&dir)
        .map_err(|e| io_error(format!("{} cannot be made", dir.display()), e))?;
    let name = format!("{occurrence}-{number}.json");
    match fgos_durable_file::install_once_with_mode(
        &dir,
        &name,
        record.to_string().as_bytes(),
        0o644,
    ) {
        Ok(fgos_durable_file::Installed::Created) => {}
        Ok(_) => {
            return Err(refusal(
                "gate-already-answered",
                format!("gate \"{step_id}\" was answered at the same moment by another process"),
            ))
        }
        Err(e) => {
            return Err(refusal(
                "runtime-io",
                format!("the round {name} cannot be kept: {e}"),
            ))
        }
    }
    render_gate_answer_file(main_root, case_id, step_id)?;
    Ok(json!({ "stepId": step_id, "occurrence": occurrence, "round": number, "settles": settles }))
}

/// Rounds of any gate of the case whose `gate.answer` event is not on the ledger yet, oldest answer first.
pub fn unconsumed_gate_rounds(
    main_root: &Path,
    case_id: &str,
    events: &[Value],
    skipped: &mut Vec<Value>,
) -> Result<Vec<Value>, LedgerError> {
    let dir = run_dir(main_root, case_id)?.join("gate-answers");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut gates: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            e.file_name()
                .to_string_lossy()
                .strip_suffix(".rounds")
                .map(str::to_string)
        })
        .collect();
    gates.sort();
    let mut rounds = Vec::new();
    for step_id in gates {
        rounds.extend(rounds_of(main_root, case_id, &step_id, skipped)?);
    }
    rounds.retain(|r| !round_consumed(events, r));
    rounds.sort_by_key(|r| js::text(r.get("answeredAt")));
    Ok(rounds)
}

// ---- the drain --------------------------------------------------------------------------------------------------

/// What every hold of `advance` does first, in this order: settle the binding records a crash left of this case, fold
/// in the settles that could not take `advance`, give back the reservations of dead controllers (after the settles,
/// so a result already on its way is never replaced), then fold in the gate-answer rounds nobody recorded yet.
/// Idempotent: a settle or round already on the ledger is skipped. A round that fails [`round_problem`], a settle that
/// names no reservation of the case and an inbox file that cannot be read stay where they are and are listed: rounds
/// in `refused`, the rest in `skipped`. This is the one place a round becomes a `gate.answer`, so an approval is
/// folded only when the human gate door holds its grant. Answers `{ settles, answers, refused, skipped }`.
pub fn drain_case_inbox(
    main_root: &Path,
    hold: &AdvanceHold,
    consent: &dyn ConsentPort,
) -> Result<Value, LedgerError> {
    let case_id = hold.case_id();
    let read = || read_events(main_root, case_id, false);
    let mut events = read()?;
    repair_case_bindings(main_root, hold, &events)?;
    let case_dir = run_dir(main_root, case_id)?;
    let (mut settles, mut answers) = (0, 0);
    let (mut refused, mut skipped) = (Vec::new(), Vec::new());

    let pending_dir = case_dir.join("settle-pending");
    for name in list_json(&pending_dir) {
        let file = pending_dir.join(&name);
        let settle = match read_inbox(&file) {
            Ok(settle) => settle,
            Err(problem) => {
                skipped.push(json!({ "file": inbox_name(&case_dir, &file), "problem": problem }));
                continue;
            }
        };
        let known = events.iter().any(|e| {
            event_type(e) == "reservation"
                && same(payload(e).get("reservationId"), settle.get("reservationId"))
        });
        if !known {
            skipped.push(json!({ "file": inbox_name(&case_dir, &file), "problem": "it settles a reservation this case never made" }));
            continue;
        }
        if apply_settle(main_root, hold, &settle, Some(&events))? {
            settles += 1;
        }
        events = read()?;
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_error(format!("{} cannot be removed", file.display()), e)),
        }
    }
    if release_dead_reservations(main_root, hold, &events)? {
        events = read()?;
    }

    let mut steps = BTreeSet::new();
    for round in unconsumed_gate_rounds(main_root, case_id, &events, &mut skipped)? {
        if let Some(problem) = round_problem(&events, &round, case_id, consent) {
            refused.push(json!({
                "stepId": round.get("stepId"),
                "occurrence": round.get("occurrence"),
                "round": round.get("round"),
                "problem": problem,
            }));
            continue;
        }
        let mut answer = Map::new();
        assign(&mut answer, "stepId", round.get("stepId").cloned());
        assign(&mut answer, "answer", round.get("answer").cloned());
        assign(&mut answer, "approved", round.get("approved").cloned());
        if approved(&round) {
            assign(&mut answer, "grant", round.get("grant").cloned());
        }
        for key in ["answeredAt", "occurrence", "round", "mode", "subjectDigest"] {
            assign(&mut answer, key, round.get(key).cloned());
        }
        let stored = append_event(main_root, hold, "gate.answer", Value::Object(answer))?;
        events.push(stored);
        steps.insert(js::text(round.get("stepId")));
        answers += 1;
    }
    for step_id in steps {
        render_gate_answer_file(main_root, case_id, &step_id)?;
    }
    Ok(json!({ "settles": settles, "answers": answers, "refused": refused, "skipped": skipped }))
}

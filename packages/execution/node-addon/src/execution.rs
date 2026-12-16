//! The `execution` namespace: the Node door to the Execution Core helpers a layer above the Execution tier calls
//! (the Workflow, setup, the session host, the runner loop). Every entry takes one request object and answers one
//! JSON value. A refusal is a `napi::Error` whose message is the JSON of a `run-unit` error document (`tag`,
//! `errorClass`, `code`, `message`, `phase`, `fields`), which `src/native/execution-door.mjs` rethrows as the class
//! Node threw (`RunnerConfigError`, ...). What each answer means lives in `fgos-execution` (the pure rules and the
//! unit-run reads of the disk, over the run supervisor's `lease` part); this file marshals. The addon never links
//! `fgos-execution-engine` (its supervisor, terminal and secret stores stay out of the Node process).
use crate::check;
use fgos_execution::hosts::CrateUnitHost;
use fgos_execution::run_unit_contract::{ErrorTag, RunUnitError};
use fgos_execution::runner_config::fgos_dir_from_root;
use fgos_execution::unit::Refusal;
use napi::{Error, Result, Status};
use napi_derive::napi;
use serde_json::{json, Value};
use std::path::PathBuf;

/// The contract version `versions().execution` answers: 1 is the first with the Execution Core helpers, 2 the first
/// with the outcome, seat, run result, hand-off and Work reads, 3 the first with the seat session folder and the head
/// a launch environment names (`seatSessionDir`, `headOf`). Phase 3k of harden-next-round removed the helpers no
/// Node caller asks any more; a removal keeps the version, as the payload and the addon ship in one release.
pub const CONTRACT_VERSION: u32 = 3;

fn refused(error: RunUnitError) -> Error {
    Error::from_reason(error.to_json().to_string())
}

fn invalid(what: &str) -> Error {
    Error::new(
        Status::InvalidArg,
        format!("execution-request-invalid: {what}"),
    )
}

/// A refusal named by its Node class: a `RunnerConfigError` keeps its tag, any other class rides along as `name`.
fn named(
    name: &str,
    message: impl Into<String>,
    code: Option<&str>,
    phase: Option<&str>,
) -> RunUnitError {
    let mut error = RunUnitError::config(message, code, phase);
    if name != "RunnerConfigError" {
        error.tag = ErrorTag::parse(name).unwrap_or(ErrorTag::Error);
        if error.tag == ErrorTag::Error {
            error.error_class = "error".into();
            error = error.with("name", json!(name));
        }
    }
    error
}

fn from_refusal(r: Refusal) -> Error {
    refused(named(
        r.name,
        r.message,
        r.code.as_deref(),
        r.phase.as_deref(),
    ))
}

fn text<'a>(request: &'a Value, key: &str) -> Result<&'a str> {
    request
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(&format!("{key} must be a string")))
}

fn path_of(request: &Value, key: &str) -> Result<PathBuf> {
    text(request, key).map(PathBuf::from)
}

fn present<'a>(request: &'a Value, key: &str) -> Option<&'a Value> {
    request.get(key).filter(|v| !v.is_null())
}

fn fgos_dir_of(main_root: &str) -> PathBuf {
    PathBuf::from(fgos_dir_from_root(main_root))
}

// ---- the case run paths -----------------------------------------------------------------------------------

/// `runDirOf(mainRoot, caseId)`: the directory of one case; an id that is no case id is refused `invalid-case-id`.
#[napi(namespace = "execution", js_name = "runDirOf")]
pub fn run_dir_of(request: Value) -> Result<String> {
    check()?;
    let fgos = fgos_dir_of(text(&request, "mainRoot")?);
    let case_id = request.get("caseId").cloned().unwrap_or(Value::Null);
    let shown = match &case_id {
        Value::String(s) => s.clone(),
        Value::Null => "undefined".into(),
        other => other.to_string(),
    };
    case_id
        .as_str()
        .and_then(|id| fgos_execution::case_paths::run_dir_of(&fgos, id).ok())
        .map(|dir| dir.to_string_lossy().into_owned())
        .ok_or_else(|| {
            refused(RunUnitError::config(
                format!("\"{shown}\" is not a case id (invalid-case-id)"),
                Some("invalid-case-id"),
                None,
            ))
        })
}

// ---- the runner config ------------------------------------------------------------------------------------

/// `loadRunnerConfigForDir(dir)`: `{ config, origins, warnings }` of the project's checked runner section, or the
/// refusal (a `RunnerConfigError` with the door's code, or the class of the rule that refused with its `path`,
/// `paths` and `detail`).
#[napi(namespace = "execution", js_name = "loadRunnerConfig")]
pub fn load_runner_config(request: Value) -> Result<Value> {
    check()?;
    let dir = text(&request, "dir")?;
    let door = crate::config::runner_door_read(dir);
    match fgos_execution::runner_config::load_runner_config(dir, door) {
        Ok(loaded) => Ok(
            json!({ "config": loaded.config, "origins": loaded.origins, "warnings": loaded.warnings }),
        ),
        Err(refusal) => {
            let doc = refusal.to_json();
            let str_at = |key: &str| doc.get(key).and_then(Value::as_str);
            let mut error = named(
                str_at("name").unwrap_or("Error"),
                str_at("message").unwrap_or_default(),
                str_at("code"),
                None,
            );
            for key in ["path", "paths", "detail"] {
                if let Some(value) = present(&doc, key) {
                    error = error.with(key, value.clone());
                }
            }
            Err(refused(error))
        }
    }
}

// ---- patterns, the unit and the plan ----------------------------------------------------------------------

/// `loopOf(name, options)`: the loop a pattern name runs, or null.
#[napi(namespace = "execution", js_name = "loopOf")]
pub fn loop_of(request: Value) -> Result<Value> {
    check()?;
    Ok(json!(fgos_execution::patterns::loop_of(
        request.get("name"),
        request.get("options")
    )))
}

/// `validateUnit(raw)`: the normalized unit, or the refusal that names what is wrong with it.
#[napi(namespace = "execution", js_name = "validateUnit")]
pub fn validate_unit(request: Value) -> Result<Value> {
    check()?;
    let raw = request.get("unit").cloned().unwrap_or(Value::Null);
    fgos_execution::unit::validate_unit(&raw, &CrateUnitHost)
        .map(|unit| unit.to_json())
        .map_err(from_refusal)
}

/// `parseAccountPin(value)`: `{ pool, id }`, or `{ refused: { reason, detail } }`.
#[napi(namespace = "execution", js_name = "parseAccountPin")]
pub fn parse_account_pin(request: Value) -> Result<Value> {
    check()?;
    // A value that is not text reads as the empty pin, named in the refusal as Node printed it.
    let value = request.get("value");
    let given = value.and_then(Value::as_str).unwrap_or_default();
    Ok(
        match fgos_execution::account_pin::parse_account_pin(given) {
            Ok(pin) => json!({ "pool": pin.pool, "id": pin.id }),
            Err(refusal) => {
                let detail = match value {
                Some(Value::String(_)) => refusal.detail,
                other => format!(
                    "a pinned account must be written pool/account (for example openai/work), got {}",
                    other.map_or("undefined".into(), Value::to_string)
                ),
            };
                json!({ "refused": { "reason": refusal.reason, "detail": detail } })
            }
        },
    )
}

// ---- outcomes, seats and the loop checks ------------------------------------------------------------------

/// The named values a caller above the tier compares with: `{ NOT_STARTED_OUTCOME, RESERVED_PATTERN_NAMES,
/// SEAT_BINDING_MARKER_PATH, MODEL_POLICY_TIERS, CASE_ID_ENV, CASE_RESERVATION_ENV, SEAT_PLACEHOLDER,
/// OWN_PREVIOUS_NAME }`.
#[napi(namespace = "execution", js_name = "vocabulary")]
pub fn vocabulary() -> Result<Value> {
    check()?;
    Ok(json!({
        "NOT_STARTED_OUTCOME": fgos_execution::outcome::NOT_STARTED_OUTCOME,
        "RESERVED_PATTERN_NAMES": fgos_execution::patterns::RESERVED_PATTERN_NAMES,
        "SEAT_BINDING_MARKER_PATH": fgos_execution::patterns::SEAT_BINDING_MARKER_PATH,
        "MODEL_POLICY_TIERS": fgos_execution::hosts::tiers(),
        "CASE_ID_ENV": fgos_execution::dispatch_env::CASE_ID_ENV,
        "CASE_RESERVATION_ENV": fgos_execution::dispatch_env::CASE_RESERVATION_ENV,
        "SEAT_PLACEHOLDER": fgos_execution::handoff::SEAT_PLACEHOLDER,
        "OWN_PREVIOUS_NAME": fgos_execution::handoff::OWN_PREVIOUS_NAME,
    }))
}

/// `exitCodeForOutcome(outcome)`: the process exit code of an execution outcome (1 for a value that is no text).
#[napi(namespace = "execution", js_name = "exitCodeForOutcome")]
pub fn exit_code_for_outcome(request: Value) -> Result<i32> {
    check()?;
    Ok(match request.get("outcome").and_then(Value::as_str) {
        Some(outcome) => fgos_execution::outcome::exit_code_for_outcome(outcome),
        None => 1,
    })
}

// ---- the runner config rules ------------------------------------------------------------------------------

/// `parseRunTimeout(text, label)`: `90m`, `5400s`, `2h` or `600000ms` as milliseconds, or a `RunnerConfigError`.
#[napi(namespace = "execution", js_name = "parseRunTimeout")]
pub fn parse_run_timeout(request: Value) -> Result<f64> {
    check()?;
    let label = text(&request, "label")?;
    // A value that is not text is refused with the sentence that names it, as Node printed it.
    fgos_execution::bind::parse_run_timeout_value(request.get("text"), label)
        .map(|ms| ms as f64)
        .map_err(|message| refused(RunUnitError::config(message, None, None)))
}

// ---- the run result, the worker's claim and the assignment stamp -------------------------------------------

/// `interpretRunResult(input, { expectedRunId })`: `{ record, status, confidence, corrupt }`, the deterministic
/// reading of a Run Result of any version (a record that cannot be read soundly reads as `contract-corrupt`).
#[napi(namespace = "execution", js_name = "interpretRunResult")]
pub fn interpret_run_result(request: Value) -> Result<Value> {
    check()?;
    let null = Value::Null;
    let read = fgos_execution::run_result::interpret_run_result(
        request.get("input").unwrap_or(&null),
        request.get("expectedRunId").and_then(Value::as_str),
    );
    Ok(
        json!({ "record": read.record, "status": read.status, "confidence": read.confidence, "corrupt": read.corrupt }),
    )
}

/// `runOutcome(result, { evidenceFloor })`: the one outcome every dispatch, loop and legality decision reads.
#[napi(namespace = "execution", js_name = "runOutcome")]
pub fn run_outcome(request: Value) -> Result<Value> {
    check()?;
    let null = Value::Null;
    Ok(fgos_execution::run_result::run_outcome(
        request.get("result").unwrap_or(&null),
        present(&request, "evidenceFloor").filter(|floor| floor.is_object()),
    )
    .to_json())
}

/// `validateAgentResultClaim(value, { role, operation, posture })`: `{ valid, reason? }` of an untrusted claim.
#[napi(namespace = "execution", js_name = "validateAgentResultClaim")]
pub fn validate_agent_result_claim(request: Value) -> Result<Value> {
    check()?;
    let null = Value::Null;
    let context = fgos_execution::run_result::claim::claim_context_of(
        request.get("context").unwrap_or(&null),
    );
    let checked = fgos_execution::run_result::validate_agent_result_claim_contract(
        request.get("value").unwrap_or(&null),
        &context,
    );
    Ok(match checked.reason {
        Some(reason) => json!({ "valid": checked.valid, "reason": reason }),
        None => json!({ "valid": checked.valid }),
    })
}

/// `isSubstantiveReportText(text)`: whether a report says something beyond placeholders and headings.
#[napi(namespace = "execution", js_name = "isSubstantiveReportText")]
pub fn is_substantive_report_text(request: Value) -> Result<bool> {
    check()?;
    Ok(request
        .get("text")
        .and_then(Value::as_str)
        .is_some_and(fgos_execution::run_result::claim::is_substantive_report_text))
}

/// `isReadOnlyAssignment(assignment)`: read-only or mutating, from the `mutation` stamped at build time.
#[napi(namespace = "execution", js_name = "isReadOnlyAssignment")]
pub fn is_read_only_assignment(request: Value) -> Result<bool> {
    check()?;
    let null = Value::Null;
    Ok(fgos_execution::dispatch_policy::is_read_only_assignment(
        request.get("assignment").unwrap_or(&null),
    ))
}

/// `stampDeclaredAssignment({ role, operation })`: `{ mutation, evidence: { required }, resultKind, onAdvance? }`.
#[napi(namespace = "execution", js_name = "stampDeclaredAssignment")]
pub fn stamp_declared_assignment(request: Value) -> Result<Value> {
    check()?;
    Ok(fgos_execution::declared_stamp::stamp_declared_assignment(
        request.get("role").and_then(Value::as_str),
        request
            .get("operation")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    )
    .to_json())
}

/// `resolveWorkerArtifactPath(runDir, roundPrefix, roundSuffix, legacyName)`: where a worker's claim or report is,
/// outbox first and the highest round winning; the legacy flat path when no directory holds one.
#[napi(namespace = "execution", js_name = "resolveWorkerArtifactPath")]
pub fn resolve_worker_artifact_path(request: Value) -> Result<String> {
    check()?;
    Ok(
        fgos_execution::worker_artifacts::resolve_worker_artifact_path(
            &path_of(&request, "runDir")?,
            text(&request, "roundPrefix")?,
            text(&request, "roundSuffix")?,
            text(&request, "legacyName")?,
        )
        .to_string_lossy()
        .into_owned(),
    )
}

/// `assignmentDir(fgosDir, assignmentId)`: the directory of an assignment, or null for an id that is no safe nested
/// path under `assignments/`.
#[napi(namespace = "execution", js_name = "assignmentDir")]
pub fn assignment_dir(request: Value) -> Result<Value> {
    check()?;
    let fgos = path_of(&request, "fgosDir")?;
    Ok(request
        .get("assignmentId")
        .and_then(Value::as_str)
        .and_then(|id| fgos_run_supervisor::assignment_layout::assignment_dir(&fgos, id))
        .map_or(Value::Null, |dir| json!(dir.to_string_lossy())))
}

/// `listAssignmentRuns(fgosDir)`: every attempt directory under `assignments/`, `{ assignmentId, attempt, runDir,
/// hasAssignmentJson }`, a symlink or a too-deep directory never followed.
#[napi(namespace = "execution", js_name = "listAssignmentRuns")]
pub fn list_assignment_runs(request: Value) -> Result<Value> {
    check()?;
    Ok(json!(
        fgos_run_supervisor::assignment_layout::list_assignment_runs(&path_of(
            &request, "fgosDir"
        )?)
        .iter()
        .map(|run| json!({
            "assignmentId": run.assignment_id,
            "attempt": run.attempt,
            "runDir": run.run_dir.to_string_lossy(),
            "hasAssignmentJson": run.has_assignment_json,
        }))
        .collect::<Vec<_>>()
    ))
}

/// `shippedCatalog()`: the bundled standard's `{ patterns, loops }` (the Config crate's shipped catalog).
#[napi(namespace = "execution", js_name = "shippedCatalog")]
pub fn shipped_catalog() -> Result<Value> {
    check()?;
    Ok(fgos_config::standard::shipped_runner_catalog())
}

// ---- the hand-off -------------------------------------------------------------------------------------------

/// `handoffRef(input, mainRoot, { accept })`: the path one input names (a `unit-run:` input the report it hands
/// over, only while it keeps the bytes settlement recorded unless `accept` covers the revision; a `gate-answer:`
/// input the owner's answer file; any other input itself). One that cannot be handed over is refused (`reason`).
#[napi(namespace = "execution", js_name = "handoffRef")]
pub fn handoff_ref(request: Value) -> Result<String> {
    check()?;
    use fgos_execution::handoff_reports;
    handoff_reports::resolve_ref(
        text(&request, "input")?,
        &path_of(&request, "mainRoot")?,
        &handoff_reports::accept_of(request.get("accept")),
    )
    .map(|file| file.to_string_lossy().into_owned())
    .map_err(|e| refused(handoff_reports::refusal(e)))
}

// ---- executor facts a Work caller reads ---------------------------------------------------------------------

/// `resolveExecutorConfig(runnerConfig, executorId, { contentCarries, resolvedAgentType, invocationId })`: the
/// executor block a name resolves to (`command`, `provider`, `governance`, ...), or the refusal.
#[napi(namespace = "execution", js_name = "resolveExecutorConfig")]
pub fn resolve_executor_config(request: Value) -> Result<Value> {
    check()?;
    let null = Value::Null;
    let str_at = |key: &str| request.get(key).and_then(Value::as_str);
    fgos_execution::executor_config::resolve_executor_config(
        request.get("runnerConfig").unwrap_or(&null),
        str_at("executorId"),
        str_at("contentCarries"),
        str_at("resolvedAgentType"),
        str_at("invocationId"),
    )
    .map_err(|e| refused(named(e.name, e.message, e.code, None)))
}

/// `resolveCapabilityDetailsFromHints({ runnerConfig, executorId, resolvedExecutor, purpose, hints })`:
/// `{ capability, anchorCapability }`, the canonical capability of a dispatch independent of any Work item.
#[napi(namespace = "execution", js_name = "resolveCapabilityDetailsFromHints")]
pub fn resolve_capability_details_from_hints(request: Value) -> Result<Value> {
    check()?;
    let null = Value::Null;
    let hints = request.get("hints").unwrap_or(&null);
    let strings = |key: &str| -> Vec<String> {
        hints
            .get(key)
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    let text_of = |key: &str| hints.get(key).and_then(Value::as_str).map(str::to_string);
    let asked = fgos_execution::capability_resolve::CapabilityHints {
        candidates: strings("candidates"),
        preferred: text_of("preferred"),
        fallback_label: text_of("fallbackLabel"),
    };
    Ok(
        fgos_execution::capability_resolve::resolve_capability_details_from_hints(
            request.get("runnerConfig").unwrap_or(&null),
            request.get("executorId").and_then(Value::as_str),
            present(&request, "resolvedExecutor"),
            request.get("purpose").and_then(Value::as_str),
            &asked,
        )
        .to_json(),
    )
}

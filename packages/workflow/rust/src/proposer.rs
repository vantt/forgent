//! The Playbook proposer: the harness's own proposer for a guide whose every decision point lists its routes. It
//! holds the case's `advance` for the whole advance. Each cycle it folds the runtime inbox into the ledger, reads the
//! case, takes the ready steps in the order the playbook declares them, and runs each Unit through the host's unit
//! run, which asks the case admission port (under this same hold) whether it may run. A refusal ends the step by
//! name or, when the approval a later step stands on went stale, parks that gate again.
//!
//! Workflow owns no git mutation and no unit execution: both are the [`ProposerHost`]'s, which the host wiring
//! implements over the Git driver and the in-process `HostUnitRun`.

// A unit run's refusal is the `run-unit` error document the engine answers, carried as it stands.
#![allow(clippy::result_large_err)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use fgos_execution::admission::{unit_run_settle, UnitFacts};
use fgos_execution::js::{self, truthy};
use fgos_execution::run_unit_contract::{ErrorTag, RunUnitError};
use serde_json::{json, Map, Value};

use crate::admission::consent::ConsentPort;
use crate::close::close_case_under_hold;
use crate::definition::steps::unit_fields_of_template;
use crate::digests::step_subject_digest;
use crate::handoff::{
    accept_outcomes_refusal, approved_report_digests, build_unit_handoff, gate_question_of,
    single_write_base_of, unit_overrides_of, unit_pattern_of, RunSettings, WriteBase,
};
use crate::ledger::state::{key_of, project_workflow_state};
use crate::ledger::write::append_event;
use crate::ledger::{self, event_type, payload, LedgerError};
use crate::lock::AdvanceHold;
use crate::projection::{guide_of_events, items, read_case_projection};
use crate::runtime::{apply_settle, drain_case_inbox, settle_record};
use crate::start::{open_case_on_ledger, resolve_frame, Opening};

/// How long one progress line of the detached advance's log may be.
pub const PROGRESS_LINE_LIMIT: usize = 300;
/// The environment variable that marks the detached advance process, the only one that prints progress.
pub const ADVANCE_DETACHED_ENV: &str = "FGOS_WORKFLOW_ADVANCE_DETACHED";

/// A refusal that means "the approval this step stands on is not valid for what is there now".
const APPROVAL_REFUSALS: [&str; 4] = [
    "consent-stale",
    "consent-missing",
    "consent-subject-unknown",
    "entry-milestone-stale",
];

/// The admission refusals of a resumed unit that no later advance can pass.
const FINAL_RESUME_REFUSALS: [&str; 3] =
    ["run-superseded", "case-closed", "authority-context-invalid"];

/// The callbacks a unit run tells its caller: the Unit run it created, and the reservation it was admitted under.
pub struct UnitRunEvents {
    pub on_unit_run_created: Box<dyn Fn(&str) + Send + Sync>,
    pub on_case_admitted: Box<dyn Fn(&str) + Send + Sync>,
}

/// What the proposer asks of the host: unit runs, the checkouts writing Units run in, the runner config's loop of a
/// pattern, and the owner's consent the inbox drain records answers under.
pub trait ProposerHost {
    /// Run one unit in this process to its end. `options` is the `run-unit-request` options; the run asks the case
    /// admission port of `hold`'s case under `hold`, and tells `events`.
    fn run_unit(
        &self,
        hold: &Arc<AdvanceHold>,
        options: Value,
        events: UnitRunEvents,
    ) -> Result<Value, RunUnitError>;
    /// The loop (`solo`, `reviewed`, `panel`, ...) the runner config gives `pattern`, `None` for an unknown one.
    fn loop_of(&self, pattern: Option<&str>) -> Option<String>;
    /// The consent port a gate answer folded in from the inbox is recorded under.
    fn consent(&self) -> &dyn ConsentPort;
    /// The commit `name` resolves to in the repository at `dir`.
    fn commit(&self, dir: &Path, name: &str) -> Option<String>;
    /// A new worktree on a new (or existing) `branch` started from `base`; answers its real path.
    fn create_worktree(
        &self,
        main_root: &Path,
        branch: &str,
        base: &str,
    ) -> Result<PathBuf, String>;
    /// Remove a worktree (refused when it holds work `delivered_to` does not carry) and, when asked, its branch.
    fn remove_worktree(
        &self,
        main_root: &Path,
        worktree: &Path,
        branch: Option<&str>,
        delete_branch: bool,
        delivered_to: Option<&str>,
    ) -> Result<(), String>;
    /// The commit of the repository's integration target (its trunk), `None` when it has none known.
    fn delivered_to(&self, main_root: &Path) -> Option<String>;
    /// Whether `ancestor` is an ancestor of `descendant`.
    fn is_ancestor(
        &self,
        main_root: &Path,
        ancestor: &str,
        descendant: &str,
    ) -> Result<bool, String>;
    /// Whether the worktree holds nothing uncommitted (untracked files count).
    fn is_clean(&self, worktree: &Path) -> Result<bool, String>;
    /// Where the persona lookup of the run's Units starts (`{ workflowDir, owningDomain }`), `null` for none.
    fn persona_scope(&self, workflow_id: &str) -> Value;
    /// One line of the run's log; the detached advance prints it, a foreground one drops it.
    fn log(&self, line: &str);
}

/// One log line for the events that mark a step's progress.
fn progress_line(stored: &Value) -> Option<String> {
    let p = payload(stored);
    let step = js::text(p.get("stepId"));
    let what = match event_type(stored) {
        "step.start" => "started".to_string(),
        "step.complete" => "completed".to_string(),
        "step.fail" => format!(
            "failed: {}",
            js::text(
                p.get("reason")
                    .filter(|r| !r.is_null())
                    .or(p.get("outcome"))
            )
        ),
        "gate.park" => "parked, waiting for an answer".to_string(),
        "unit.waiting" => format!("waits: {}", js::text(p.get("reason"))),
        _ => return None,
    };
    let line = format!("[{}] step {step} {what}", js::text(stored.get("ts")));
    Some(line.chars().take(PROGRESS_LINE_LIMIT).collect())
}

struct Run<'a, H: ProposerHost> {
    host: &'a H,
    hold: Arc<AdvanceHold>,
    main_root: PathBuf,
    worktree: PathBuf,
    workflow: Value,
    persona_scope: Value,
}

impl<H: ProposerHost> Run<'_, H> {
    fn case_id(&self) -> &str {
        self.hold.case_id()
    }

    fn emit(&self, kind: &str, p: Value) -> Result<Value, LedgerError> {
        let stored = append_event(&self.main_root, &self.hold, kind, p)?;
        if let Some(line) = progress_line(&stored) {
            self.host.log(&line);
        }
        Ok(stored)
    }

    /// The inbox folded in first, so an answer that arrived while a Unit ran is on the ledger before anything acts.
    fn reread(&self) -> Result<(crate::projection::CaseRead, u64), LedgerError> {
        let drained = drain_case_inbox(&self.main_root, &self.hold, self.host.consent())?;
        let answers = drained.get("answers").and_then(Value::as_u64).unwrap_or(0);
        Ok((
            read_case_projection(&self.main_root, self.case_id(), false)?,
            answers,
        ))
    }

    fn fail_step(
        &self,
        step_id: &str,
        outcome: &str,
        reason: &str,
        unit_id: Option<&str>,
    ) -> Result<(), LedgerError> {
        let mut p = Map::new();
        p.insert("stepId".into(), json!(step_id));
        p.insert("outcome".into(), json!(outcome));
        if let Some(unit) = unit_id {
            p.insert("unitId".into(), json!(unit));
        }
        p.insert("reason".into(), json!(reason));
        self.emit("step.fail", Value::Object(p))?;
        self.emit(
            "workflow.fail",
            json!({ "outcome": outcome, "stepId": step_id, "reason": reason }),
        )?;
        Ok(())
    }

    fn park_gate(
        &self,
        step: &Value,
        question: &str,
        reason: Option<&str>,
    ) -> Result<(), LedgerError> {
        let mut p = Map::new();
        p.insert(
            "stepId".into(),
            step.get("id").cloned().unwrap_or(Value::Null),
        );
        p.insert("question".into(), json!(question));
        p.insert(
            "header".into(),
            step.get("gate")
                .and_then(|g| g.get("header"))
                .cloned()
                .unwrap_or(Value::Null),
        );
        if let Some(reason) = reason {
            p.insert("reason".into(), json!(reason));
        }
        if p.get("header") == Some(&Value::Null) {
            p.remove("header");
        }
        self.emit("gate.park", Value::Object(p))?;
        Ok(())
    }
}

/// How a step's run ended when it did not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    Parked,
    Failed,
    Completed,
    /// A resumed unit was refused for a reason that can pass: the step stays as it was, for a later advance.
    Waiting,
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn status_of<'a>(state: &'a Value, step_id: &str) -> Option<&'a str> {
    state
        .get("steps")
        .and_then(|s| s.get(step_id))
        .and_then(|s| str_of(s, "status"))
}

/// A step is ready when it has not ended or parked and every step it depends on completed.
fn is_ready(step: &Value, state: &Value) -> bool {
    let id = str_of(step, "id").unwrap_or_default();
    match status_of(state, id) {
        None | Some("completed" | "parked" | "failed") => return false,
        _ => {}
    }
    items(step.get("dependsOn"))
        .iter()
        .all(|d| status_of(state, &key_of(Some(d))) == Some("completed"))
}

/// Whether a running unit's Unit run can still be continued: its record is on disk and its worktree still exists.
fn can_resume_unit_run(main_root: &Path, u_state: &Value) -> bool {
    if !truthy(u_state.get("unitRunId")) {
        return false;
    }
    if let Some(worktree) = str_of(u_state, "worktreePath") {
        if !Path::new(worktree).exists() {
            return false;
        }
    }
    let fgos = fgos_execution::handoff_reports::fgos_dir(main_root);
    fgos_execution::record_facts::unit_run_facts_at(&fgos, &key_of(u_state.get("unitRunId")))
        .resumable
}

/// Where a unit runs.
#[derive(Debug, Clone, Default)]
struct Prep {
    worktree: PathBuf,
    branch: Option<String>,
    base_ref: Option<String>,
    base_sha: Option<String>,
    /// The worktree is this unit's own.
    owned: bool,
    /// It was made just now.
    created: bool,
    error: Option<String>,
}

/// Where a unit runs: a resumed Unit run keeps its recorded worktree; a read-only unit shares the run's; a writing
/// unit goes on in the worktree and branch an earlier attempt recorded while both exist, else gets a new branch and
/// worktree from the writing unit it builds on, or from HEAD. A writing unit never falls back to the shared checkout:
/// `error` says why it has none.
fn prepare_unit_worktree<H: ProposerHost>(
    run: &Run<'_, H>,
    state: &Value,
    unit_id: &str,
    writes: bool,
    base: Option<&WriteBase>,
    u_state: &Value,
    resuming: bool,
) -> Prep {
    let text = |key: &str| str_of(u_state, key).map(str::to_string);
    let recorded = |owned: bool| Prep {
        worktree: text("worktreePath").map_or_else(|| run.worktree.clone(), PathBuf::from),
        branch: text("branch"),
        base_ref: text("baseRef"),
        base_sha: text("baseSha"),
        owned,
        ..Prep::default()
    };
    if resuming {
        return recorded(false);
    }
    if !writes {
        return Prep {
            worktree: run.worktree.clone(),
            ..Prep::default()
        };
    }
    if let (Some(path), Some(branch)) = (text("worktreePath"), text("branch")) {
        if Path::new(&path).exists() && run.host.commit(&run.main_root, &branch).is_some() {
            return recorded(true);
        }
    }
    let branch = format!("wf/{}/{unit_id}", run.case_id());
    let base_ref = match base {
        Some(b) => state
            .get("steps")
            .and_then(|s| s.get(&b.step_id))
            .and_then(|s| s.get("units"))
            .and_then(|u| u.get(&b.unit_id))
            .and_then(|u| str_of(u, "branch"))
            .map(str::to_string),
        None => Some("HEAD".to_string()),
    };
    let base_sha = base_ref
        .as_deref()
        .and_then(|r| run.host.commit(&run.main_root, r));
    let unprepared = |error: String| Prep {
        worktree: run.worktree.clone(),
        branch: Some(branch.clone()),
        base_ref: base_ref.clone(),
        base_sha: base_sha.clone(),
        error: Some(error),
        ..Prep::default()
    };
    let Some(sha) = base_sha.clone() else {
        return unprepared(match base {
            Some(b) => format!(
                "base branch \"{}\" of writing unit {} is gone; it cannot start from the work it builds on",
                base_ref.clone().unwrap_or_else(|| format!("of unit {}", b.unit_id)),
                b.unit_id
            ),
            None => format!("cannot resolve {} to start the unit's worktree from", base_ref.clone().unwrap_or_default()),
        });
    };
    match run.host.create_worktree(&run.main_root, &branch, &sha) {
        Ok(worktree) => Prep {
            worktree,
            branch: Some(branch),
            base_ref,
            base_sha: Some(sha),
            owned: true,
            created: true,
            error: None,
        },
        Err(e) => unprepared(format!(
            "could not create the unit's worktree on {branch}: {e}"
        )),
    }
}

/// One attempt at a unit: where it runs and what the ledger has been told of it.
#[derive(Debug, Default)]
struct Attempt {
    prep: Prep,
    resume_unit_run_id: Option<String>,
    unit_run_id: Option<String>,
    scheduled: bool,
}

/// `unit.scheduled` with the reservation and the unit's own checkout, once per attempt.
fn scheduled_payload(
    step_id: &str,
    unit_id: &str,
    prep: &Prep,
    reservation_id: Option<&str>,
) -> Value {
    let mut p = Map::new();
    p.insert("stepId".into(), json!(step_id));
    p.insert("unitId".into(), json!(unit_id));
    if let Some(r) = reservation_id {
        p.insert("reservationId".into(), json!(r));
    }
    if prep.owned {
        p.insert(
            "worktreePath".into(),
            json!(prep.worktree.to_string_lossy()),
        );
        p.insert("branch".into(), json!(prep.branch));
        p.insert("baseRef".into(), json!(prep.base_ref));
        p.insert("baseSha".into(), json!(prep.base_sha));
    }
    Value::Object(p)
}

/// The ledger keeps what a reader of a result uses; a seat's raw evidence stays with its Unit run on disk.
fn without_evidence(results: &[Value]) -> Vec<Value> {
    results
        .iter()
        .map(|r| {
            let mut r = r.clone();
            if let Some(run_result) = r.get_mut("runResult").and_then(Value::as_object_mut) {
                run_result.remove("evidence");
            }
            // A case takes no resume by hand: its record carries no command for one.
            if let Some(refused) = r.get_mut("refused").and_then(Value::as_object_mut) {
                refused.remove("resume");
            }
            r
        })
        .collect()
}

/// Why a unit's step ended: a refusal names its reason, out-of-scope writes their paths, else the error or outcome.
fn unit_failure_reason(
    unit_id: &str,
    outcome: &str,
    results: &[Value],
    error: Option<&str>,
    out_of_scope: &[Value],
) -> String {
    if let Some(refused) = results
        .iter()
        .find_map(|r| r.get("refused").filter(|v| truthy(Some(v))))
    {
        let ended = if str_of(refused, "reason") == Some("seat-continuity-unavailable") {
            ". The step ends with this run, so it is not resumed: a new case is needed"
        } else {
            ""
        };
        return format!(
            "{}: {}{ended}",
            js::text(refused.get("reason")),
            js::text(refused.get("detail"))
        );
    }
    if !out_of_scope.is_empty() {
        let paths: Vec<String> = out_of_scope.iter().map(|p| key_of(Some(p))).collect();
        return format!(
            "unit {unit_id} ended {outcome}: out-of-scope-writes: {}",
            paths.join(", ")
        );
    }
    match error {
        Some(error) => format!("unit {unit_id} could not run: {error}"),
        None => format!("unit {unit_id} ended {outcome}"),
    }
}

/// Run one unit of a step to its recorded end: `None` when it passed and the step goes on.
fn run_step_unit<H: ProposerHost>(
    run: &Run<'_, H>,
    step: &Value,
    unit: &Value,
    state: &Value,
) -> Result<Option<Ended>, LedgerError> {
    let step_id = str_of(step, "id").unwrap_or_default().to_string();
    let unit_id = str_of(unit, "id").unwrap_or_default().to_string();
    let template = unit.get("template").cloned().unwrap_or(Value::Null);
    let handoff = build_unit_handoff(&template, state, step, &run.workflow);
    let mut unit_data = Map::new();
    unit_data.insert("id".into(), json!(unit_id));
    let objective = if handoff.objective.is_empty() {
        format!("Execute unit {unit_id} in step {step_id}")
    } else {
        handoff.objective.clone()
    };
    unit_data.insert("objective".into(), json!(objective));
    unit_data.extend(unit_fields_of_template(&template));
    if let Some(skill) = str_of(step, "skill") {
        unit_data.insert("skill".into(), json!(skill));
    }
    unit_data.insert(
        "dependsOn".into(),
        unit.get("dependsOn")
            .filter(|d| truthy(Some(d)))
            .cloned()
            .unwrap_or(json!([])),
    );
    unit_data.insert("inputs".into(), json!(handoff.inputs));
    let stance = if items(state.get("stanceOptions")).is_empty() {
        template.get("stanceOptions").cloned()
    } else {
        state.get("stanceOptions").cloned()
    };
    if let Some(stance) = stance {
        unit_data.insert("stanceOptions".into(), stance);
    }
    let writes = !items(unit_data.get("writes")).is_empty();

    let u_state = state
        .get("steps")
        .and_then(|s| s.get(&step_id))
        .and_then(|s| s.get("units"))
        .and_then(|u| u.get(&unit_id))
        .cloned()
        .unwrap_or(Value::Null);
    // A unit left `running` with a recorded Unit run was started by a controller that died: continue that run while
    // what it needs is still there.
    let resume_id = (str_of(&u_state, "status") == Some("running")
        && can_resume_unit_run(&run.main_root, &u_state))
    .then(|| key_of(u_state.get("unitRunId")));
    let base = if writes {
        single_write_base_of(&run.workflow, &step_id)
    } else {
        None
    };
    let prep = prepare_unit_worktree(
        run,
        state,
        &unit_id,
        writes,
        base.as_ref(),
        &u_state,
        resume_id.is_some(),
    );
    let attempt = Arc::new(Mutex::new(Attempt {
        scheduled: resume_id.is_some(),
        resume_unit_run_id: resume_id,
        prep,
        unit_run_id: None,
    }));
    let record_scheduled = |reservation: Option<&str>| -> Result<(), LedgerError> {
        let payload = {
            let mut a = attempt.lock().unwrap_or_else(|p| p.into_inner());
            if a.scheduled {
                return Ok(());
            }
            a.scheduled = true;
            scheduled_payload(&step_id, &unit_id, &a.prep, reservation)
        };
        run.emit("unit.scheduled", payload).map(|_| ())
    };

    let prep_error = attempt
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .prep
        .error
        .clone();
    let outcome = match prep_error {
        Some(error) => {
            record_scheduled(None)?;
            Err(RunUnitError::config(error, None, None))
        }
        None => run_unit_with_recovery(
            run,
            &step_id,
            &unit_id,
            unit_data,
            state,
            base.as_ref(),
            &attempt,
        ),
    };
    let result = match outcome {
        Ok(result) => result,
        Err(error) if error.tag == ErrorTag::CaseAdmissionRefusedError => {
            return refuse_unit(run, &step_id, &unit_id, &error, &attempt).map(Some)
        }
        Err(error) => {
            record_scheduled(None)?;
            let a = attempt.lock().unwrap_or_else(|p| p.into_inner());
            json!({
                "unitRunId": a.resume_unit_run_id.clone().or_else(|| a.unit_run_id.clone()),
                "outcome": "execution-failure", "infrastructure": true, "results": [], "error": error.message,
            })
        }
    };

    // A worker said the brief or a premise is wrong: the step waits for the lead's answer, and the unit is not
    // ended, so the answered step resumes its Unit run.
    let wrong_briefs = items(result.get("wrongBrief"));
    if !wrong_briefs.is_empty() {
        // One answer goes to every claim, so the question shows every claim.
        let claims = wrong_briefs
            .iter()
            .map(|wrong| {
                let evidence: Vec<String> = items(wrong.get("evidence"))
                    .iter()
                    .map(|e| js::text(Some(e)))
                    .collect();
                format!(
                    "{} Evidence: {}",
                    js::text(wrong.get("problem")),
                    evidence.join("; ")
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let question =
            format!("Unit {unit_id}: a worker says the brief or a premise is wrong: {claims}");
        run.emit(
            "gate.park",
            json!({ "stepId": step_id, "unitId": unit_id, "question": question, "reason": "wrong-brief", "mode": "input" }),
        )?;
        return Ok(Some(Ended::Parked));
    }

    let outcome = js::text(result.get("outcome"));
    let results: Vec<Value> = items(result.get("results")).to_vec();
    let out_of_scope: Vec<Value> = items(result.get("outOfScope")).to_vec();
    let on_branch: Vec<Value> = items(result.get("outOfScopeOnBranch")).to_vec();
    let mut p = Map::new();
    p.insert("stepId".into(), json!(step_id));
    p.insert("unitId".into(), json!(unit_id));
    p.insert(
        "unitRunId".into(),
        result.get("unitRunId").cloned().unwrap_or(Value::Null),
    );
    p.insert("outcome".into(), json!(outcome));
    if let Some(infra) = result.get("infrastructure").filter(|v| !v.is_null()) {
        p.insert("infrastructure".into(), infra.clone());
    }
    p.insert("results".into(), Value::Array(without_evidence(&results)));
    if !out_of_scope.is_empty() {
        p.insert("outOfScope".into(), Value::Array(out_of_scope.clone()));
    }
    if !on_branch.is_empty() {
        p.insert("outOfScopeOnBranch".into(), Value::Array(on_branch));
    }
    run.emit("unit.complete", Value::Object(p))?;
    run.reread()?;

    let accepted: Vec<String> = match template.get("acceptOutcomes") {
        Some(list) if !list.is_null() => {
            items(Some(list)).iter().map(|o| key_of(Some(o))).collect()
        }
        _ => vec!["pass".to_string()],
    };
    if accepted.contains(&outcome) {
        return Ok(None);
    }
    let reason = unit_failure_reason(
        &unit_id,
        &outcome,
        &results,
        result.get("error").and_then(Value::as_str),
        &out_of_scope,
    );
    run.fail_step(&step_id, &outcome, &reason, Some(&unit_id))?;
    Ok(Some(Ended::Failed))
}

/// Run one Unit through the host. A writing Unit whose predecessor's custody cannot be proven is run again in a new
/// worktree and branch from the trusted base; the predecessor's checkout and branch are kept.
#[allow(clippy::too_many_arguments)]
fn run_unit_with_recovery<H: ProposerHost>(
    run: &Run<'_, H>,
    step_id: &str,
    unit_id: &str,
    unit_data: Map<String, Value>,
    state: &Value,
    base: Option<&WriteBase>,
    attempt: &Arc<Mutex<Attempt>>,
) -> Result<Value, RunUnitError> {
    let writes = !items(unit_data.get("writes")).is_empty();
    if let Some(refused) =
        accept_outcomes_refusal(&run.workflow, step_id, unit_id, &|p| run.host.loop_of(p))
    {
        return Err(refused);
    }
    let (fresh, _) = run
        .reread()
        .map_err(|e| RunUnitError::config(e.message, Some(e.code), None))?;
    let template = state
        .get("workflow")
        .and_then(|w| {
            items(w.get("steps"))
                .iter()
                .find(|s| str_of(s, "id") == Some(step_id))
                .cloned()
        })
        .and_then(|s| {
            items(s.get("units"))
                .iter()
                .find(|u| str_of(u, "id") == Some(unit_id))
                .cloned()
        })
        .unwrap_or(Value::Null);
    let unit_template = template.get("template").cloned().unwrap_or(Value::Null);
    let inherited = base
        .and_then(|b| {
            state
                .get("steps")
                .and_then(|s| s.get(&b.step_id))
                .and_then(|s| s.get("units"))
                .and_then(|u| u.get(&b.unit_id))
                .and_then(|u| u.get("outOfScopeOnBranch"))
                .cloned()
        })
        .unwrap_or(json!([]));
    let branch_base = |prep: &Prep| match (&prep.branch, &prep.base_sha) {
        (Some(b), Some(s)) => json!({ "branch": b, "baseSha": s, "outOfScopeOnBranch": inherited }),
        _ => json!({ "branch": null, "baseSha": null, "outOfScopeOnBranch": inherited }),
    };
    let seat_personas = items(state.get("seats").and_then(|s| s.get("personas"))).to_vec();
    let loop_of = |p: Option<&str>| run.host.loop_of(p);
    let overrides = unit_overrides_of(
        &template,
        &seat_personas,
        RunSettings {
            effort: state.get("effort"),
            timeout_ms: state.get("timeoutMs"),
            account: state.get("account"),
        },
        &loop_of,
    );
    let (prep, resume) = {
        let a = attempt.lock().unwrap_or_else(|p| p.into_inner());
        (a.prep.clone(), a.resume_unit_run_id.clone())
    };
    let mut options = Map::new();
    options.insert("unitData".into(), Value::Object(unit_data));
    if writes {
        options.insert("branchBase".into(), branch_base(&prep));
    }
    options.insert(
        "acceptedReports".into(),
        json!(approved_report_digests(
            &fresh.events,
            &fresh.state,
            &run.main_root
        )),
    );
    options.insert("repoRoot".into(), json!(run.main_root.to_string_lossy()));
    options.insert("cwd".into(), json!(prep.worktree.to_string_lossy()));
    options.insert("worktree".into(), json!(prep.worktree.to_string_lossy()));
    options.insert("pattern".into(), unit_pattern_of(&unit_template));
    if !run.persona_scope.is_null() {
        options.insert("personaScope".into(), run.persona_scope.clone());
    }
    options.insert(
        "workflowId".into(),
        run.workflow.get("id").cloned().unwrap_or(Value::Null),
    );
    options.insert("overrides".into(), Value::Array(overrides));
    options.insert("accountPin".into(), json!("where-served"));
    options.insert(
        "caseRef".into(),
        json!({ "caseId": run.case_id(), "activity": step_id, "unitId": unit_id }),
    );
    if let Some(resume) = &resume {
        options.insert("resumeUnitRunId".into(), json!(resume));
        // The answer of a step parked on a wrong-brief claim is what this resume goes on with.
        if let Some(answer) = state
            .get("steps")
            .and_then(|s| s.get(step_id))
            .filter(|s| str_of(s, "parkMode").is_some())
            .and_then(|s| s.get("answer"))
        {
            options.insert("briefAnswer".into(), answer.clone());
        }
    } else if let Some(predecessor) = state
        .get("steps")
        .and_then(|s| s.get(step_id))
        .and_then(|s| s.get("units"))
        .and_then(|u| u.get(unit_id))
        .and_then(|u| str_of(u, "unitRunId"))
    {
        // A new run of a unit that already ran takes its place, so a claim the old run left does not refuse it.
        options.insert("replacesUnitRunId".into(), json!(predecessor));
    }

    let events = |admitted: bool| {
        let created = {
            let attempt = Arc::clone(attempt);
            let hold = Arc::clone(&run.hold);
            let root = run.main_root.clone();
            let (step, unit) = (step_id.to_string(), unit_id.to_string());
            Box::new(move |unit_run_id: &str| {
                attempt
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .unit_run_id = Some(unit_run_id.to_string());
                let _ = append_event(
                    &root,
                    &hold,
                    "unit.started",
                    json!({ "stepId": step, "unitId": unit, "unitRunId": unit_run_id }),
                );
            }) as Box<dyn Fn(&str) + Send + Sync>
        };
        let on_admitted = {
            let attempt = Arc::clone(attempt);
            let hold = Arc::clone(&run.hold);
            let root = run.main_root.clone();
            let (step, unit) = (step_id.to_string(), unit_id.to_string());
            Box::new(move |reservation_id: &str| {
                if !admitted {
                    return;
                }
                let payload = {
                    let mut a = attempt.lock().unwrap_or_else(|p| p.into_inner());
                    if a.scheduled {
                        return;
                    }
                    a.scheduled = true;
                    scheduled_payload(&step, &unit, &a.prep, Some(reservation_id))
                };
                let _ = append_event(&root, &hold, "unit.scheduled", payload);
            }) as Box<dyn Fn(&str) + Send + Sync>
        };
        UnitRunEvents {
            // A resumed Unit run already carries its id on the ledger.
            on_unit_run_created: if resume.is_some() {
                Box::new(|_: &str| {})
            } else {
                created
            },
            on_case_admitted: on_admitted,
        }
    };
    let first = run
        .host
        .run_unit(&run.hold, Value::Object(options.clone()), events(true));
    let error = match first {
        Err(e) if e.error_class == "custody-predecessor-unknown" && writes => e,
        other => return other,
    };
    let base_ref = prep.base_ref.clone().or_else(|| match base {
        Some(b) => state
            .get("steps")
            .and_then(|s| s.get(&b.step_id))
            .and_then(|s| s.get("units"))
            .and_then(|u| u.get(&b.unit_id))
            .and_then(|u| str_of(u, "branch"))
            .map(str::to_string),
        None => Some("HEAD".into()),
    });
    let base_sha = prep.base_sha.clone().or_else(|| {
        base_ref
            .as_deref()
            .and_then(|r| run.host.commit(&run.main_root, r))
    });
    let Some(base_sha) = base_sha else {
        return Err(error);
    };
    let branch = format!("wf/{}/{unit_id}-recovery-{}", run.case_id(), random_hex());
    let worktree = run
        .host
        .create_worktree(&run.main_root, &branch, &base_sha)
        .map_err(|e| RunUnitError::config(e, None, None))?;
    let recovery = json!({
        "reason": error.error_class, "preservedWorktree": prep.worktree.to_string_lossy(), "preservedBranch": prep.branch,
    });
    let new_prep = Prep {
        worktree: worktree.clone(),
        branch: Some(branch.clone()),
        base_ref: base_ref.clone(),
        base_sha: Some(base_sha.clone()),
        owned: true,
        created: true,
        error: None,
    };
    {
        let mut a = attempt.lock().unwrap_or_else(|p| p.into_inner());
        a.prep = new_prep.clone();
        a.resume_unit_run_id = None;
        a.unit_run_id = None;
    }
    abandon_reservations(run, step_id, unit_id).map_err(ledger_failure)?;
    let replaced = resume.clone().or_else(|| {
        state
            .get("steps")
            .and_then(|s| s.get(step_id))
            .and_then(|s| s.get("units"))
            .and_then(|u| u.get(unit_id))
            .and_then(|u| str_of(u, "unitRunId"))
            .map(str::to_string)
    });
    // The recovery checkout is admitted and bound by the run that starts in it.
    run.emit(
        "unit.scheduled",
        json!({
            "stepId": step_id, "unitId": unit_id, "worktreePath": worktree.to_string_lossy(), "branch": branch,
            "baseRef": base_ref, "baseSha": base_sha, "recovery": recovery,
        }),
    )
    .map_err(ledger_failure)?;
    if let Some(replaced) = replaced {
        options.insert("replacesUnitRunId".into(), json!(replaced));
    }
    options.insert("cwd".into(), json!(worktree.to_string_lossy()));
    options.insert("worktree".into(), json!(worktree.to_string_lossy()));
    options.insert("branchBase".into(), branch_base(&new_prep));
    options.remove("resumeUnitRunId");
    let mut retry = events(false);
    // The recovery run always reports the Unit run it creates.
    retry.on_unit_run_created = {
        let attempt = Arc::clone(attempt);
        let hold = Arc::clone(&run.hold);
        let root = run.main_root.clone();
        let (step, unit) = (step_id.to_string(), unit_id.to_string());
        Box::new(move |unit_run_id: &str| {
            attempt
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .unit_run_id = Some(unit_run_id.to_string());
            let _ = append_event(
                &root,
                &hold,
                "unit.started",
                json!({ "stepId": step, "unitId": unit, "unitRunId": unit_run_id }),
            );
        })
    };
    run.host.run_unit(&run.hold, Value::Object(options), retry)
}

fn ledger_failure(e: LedgerError) -> RunUnitError {
    RunUnitError::config(e.message, Some(e.code), None)
}

/// Settle the live reservations a run left behind that the recovery run replaces: its dispatch was spent, and a
/// reservation still live would be handed to the recovery run as its own.
fn abandon_reservations<H: ProposerHost>(
    run: &Run<'_, H>,
    step_id: &str,
    unit_id: &str,
) -> Result<(), LedgerError> {
    let (read, _) = run.reread()?;
    for reservation in items(read.projection.get("liveReservations"))
        .iter()
        .filter(|r| str_of(r, "activity") == Some(step_id) && str_of(r, "unitId") == Some(unit_id))
    {
        let result = unit_run_settle(
            run.case_id(),
            str_of(reservation, "unitRunId"),
            &UnitFacts {
                outcome: "execution-failure".to_string(),
                infrastructure: true,
                out_of_scope: Vec::new(),
                out_of_scope_on_branch: Vec::new(),
                evaluations: Vec::new(),
                started: json!({ "value": true, "reason": Value::Null }),
                launches: json!({ "ceiling": Value::Null, "used": 0, "ceilingHit": false }),
                results: Vec::new(),
            },
        );
        let settle = settle_record(reservation, &result, json!([]), json!([]));
        apply_settle(&run.main_root, &run.hold, &settle, None)?;
    }
    Ok(())
}

fn random_hex() -> String {
    let mut bytes = [0u8; 16];
    if fgos_process::random::fill(&mut bytes).is_err() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        bytes.copy_from_slice(&nanos.to_le_bytes());
    }
    fgos_execution::handoff::hex(&bytes)
}

/// A Unit refused at admission was refused before anything existed: the worktree made for it goes, and the step ends
/// by name, or, when the approval it stands on went stale, the gate that approved it asks again.
fn refuse_unit<H: ProposerHost>(
    run: &Run<'_, H>,
    step_id: &str,
    unit_id: &str,
    error: &RunUnitError,
    attempt: &Arc<Mutex<Attempt>>,
) -> Result<Ended, LedgerError> {
    let refused = error
        .refusal
        .clone()
        .unwrap_or_else(|| json!({ "code": error.code, "condition": error.message }));
    let (prep, resumed) = {
        let a = attempt.lock().unwrap_or_else(|p| p.into_inner());
        (a.prep.clone(), a.resume_unit_run_id.is_some())
    };
    let mut cleanup_failure: Option<String> = None;
    if prep.created {
        if let Err(e) = run.host.remove_worktree(
            &run.main_root,
            &prep.worktree,
            prep.branch.as_deref(),
            true,
            None,
        ) {
            cleanup_failure = Some(e);
        }
    }
    let approval = items(refused.get("violations")).iter().find(|v| {
        str_of(v, "code").is_some_and(|c| APPROVAL_REFUSALS.contains(&c))
            && truthy(v.get("milestone"))
    });
    let events = ledger::read_events(&run.main_root, run.case_id(), false)?;
    let guide = guide_of_events(&events);
    let gated = approval.and_then(|a| {
        let milestone = a.get("milestone");
        items(run.workflow.get("steps")).iter().find(|s| {
            truthy(s.get("gate"))
                && items(guide.get("activities"))
                    .iter()
                    .find(|act| act.get("id") == s.get("id"))
                    .is_some_and(|act| {
                        items(act.get("produces"))
                            .iter()
                            .any(|m| Some(m) == milestone)
                    })
        })
    });
    if let (Some(gated), Some(approval), None) = (gated, approval, &cleanup_failure) {
        let question = str_of(gated.get("gate").unwrap_or(&Value::Null), "question")
            .filter(|q| !q.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("Approve step \"{}\"?", js::text(gated.get("id"))));
        let asked = format!(
            "{question}\n\n(Asked again: {})",
            js::text(approval.get("condition"))
        );
        run.park_gate(gated, &asked, str_of(approval, "code"))?;
        return Ok(Ended::Parked);
    }
    if resumed && str_of(&refused, "code").is_some_and(|c| !FINAL_RESUME_REFUSALS.contains(&c)) {
        let reason = format!(
            "unit {unit_id} could not go on: {}: {}",
            js::text(refused.get("code")),
            js::text(refused.get("condition"))
        );
        // Said once per reason, so the step's status shows why it has not gone on.
        let (read, _) = run.reread()?;
        if read.state["steps"][step_id]["units"][unit_id]["waiting"] != json!(reason) {
            run.emit(
                "unit.waiting",
                json!({ "stepId": step_id, "unitId": unit_id, "reason": reason }),
            )?;
        }
        return Ok(Ended::Waiting);
    }
    let note = cleanup_failure.map_or(String::new(), |e| {
        format!("; its worktree could not be removed: {e}")
    });
    run.fail_step(
        step_id,
        "admission-refused",
        &format!(
            "unit {unit_id} could not run: admission refused {}: {}{note}",
            js::text(refused.get("code")),
            js::text(refused.get("condition"))
        ),
        Some(unit_id),
    )?;
    Ok(Ended::Failed)
}

/// Take one ready step as far as it goes: park at its human gate, or run its units in the order declared.
fn advance_step<H: ProposerHost>(
    run: &Run<'_, H>,
    step: &Value,
    state: &Value,
) -> Result<Ended, LedgerError> {
    let id = str_of(step, "id").unwrap_or_default();
    let step_state = state
        .get("steps")
        .and_then(|s| s.get(id))
        .cloned()
        .unwrap_or(Value::Null);
    let status = str_of(&step_state, "status");
    let human = step.get("gate").and_then(|g| str_of(g, "kind")) == Some("human");
    if human && status != Some("answered") {
        run.park_gate(step, &gate_question_of(step, state, &run.main_root), None)?;
        return Ok(Ended::Parked);
    }
    if matches!(status, Some("pending" | "answered")) {
        run.emit("step.start", json!({ "stepId": id }))?;
    }
    for unit in items(step.get("units")) {
        let unit_id = str_of(unit, "id").unwrap_or_default();
        if step_state
            .get("units")
            .and_then(|u| u.get(unit_id))
            .and_then(|u| str_of(u, "status"))
            == Some("completed")
        {
            continue;
        }
        if let Some(ended) = run_step_unit(run, step, unit, state)? {
            return Ok(ended);
        }
    }
    let (read, _) = run.reread()?;
    let mut p = Map::new();
    p.insert("stepId".into(), json!(id));
    p.insert("outcome".into(), json!("pass"));
    if let Some(digest) = step_subject_digest(&read.state, id, &run.main_root) {
        p.insert("subjectDigest".into(), json!(digest));
    }
    run.emit("step.complete", Value::Object(p))?;
    Ok(Ended::Completed)
}

/// Remove the worktrees of Units whose work reached the integration target; keep the rest and say why.
fn settle_unit_worktrees<H: ProposerHost>(
    host: &H,
    main_root: &Path,
    state: &Value,
) -> (Vec<Value>, Vec<Value>) {
    let mut removed = Vec::new();
    let mut kept = Vec::new();
    let steps: Vec<&Value> = state
        .get("steps")
        .and_then(Value::as_object)
        .map(|s| s.values().collect())
        .unwrap_or_default();
    let units = |step: &Value| -> Vec<Value> {
        step.get("units")
            .and_then(Value::as_object)
            .map(|u| u.values().cloned().collect())
            .unwrap_or_default()
    };
    if !steps
        .iter()
        .any(|s| units(s).iter().any(|u| truthy(u.get("worktreePath"))))
    {
        return (removed, kept);
    }
    let delivered_to = host.delivered_to(main_root);
    for step in steps {
        for unit in units(step) {
            let Some(worktree) = str_of(&unit, "worktreePath").filter(|w| !w.is_empty()) else {
                continue;
            };
            let branch = str_of(&unit, "branch").filter(|b| !b.is_empty());
            let entry = json!({ "stepId": step.get("id"), "unitId": unit.get("unitId"), "worktreePath": worktree, "branch": unit.get("branch") });
            let keep = |reason: String, kept: &mut Vec<Value>| {
                let mut e = entry.clone();
                e["reason"] = json!(reason);
                kept.push(e);
            };
            if str_of(&unit, "status") != Some("completed")
                || str_of(&unit, "outcome") != Some("pass")
            {
                let outcome = str_of(&unit, "outcome")
                    .filter(|o| !o.is_empty())
                    .unwrap_or("unfinished");
                keep(format!("unit ended {outcome}"), &mut kept);
                continue;
            }
            if !Path::new(worktree).exists() {
                removed.push(entry);
                continue;
            }
            let reason = (|| -> Result<Option<String>, String> {
                if let Some(branch) = branch {
                    let source = host.commit(main_root, branch);
                    let integrated = match (source, delivered_to.as_deref()) {
                        (Some(source), Some(target)) => {
                            host.is_ancestor(main_root, &source, target)?
                        }
                        _ => false,
                    };
                    if !integrated {
                        return Ok(Some("branch not integrated".into()));
                    }
                }
                if !host.is_clean(Path::new(worktree))? {
                    return Ok(Some("worktree has uncommitted changes".into()));
                }
                Ok(None)
            })()
            .unwrap_or_else(|e| Some(format!("worktree inspection refused: {e}")));
            if let Some(reason) = reason {
                keep(reason, &mut kept);
                continue;
            }
            if let Err(e) = host.remove_worktree(
                main_root,
                Path::new(worktree),
                branch,
                branch.is_some(),
                delivered_to.as_deref(),
            ) {
                keep(format!("cleanup refused: {e}"), &mut kept);
                continue;
            }
            removed.push(entry);
        }
    }
    (removed, kept)
}

/// The events that took the run somewhere: a note that a Unit waits is not one.
fn went_on(events: &[Value]) -> usize {
    events
        .iter()
        .filter(|e| event_type(e) != "unit.waiting")
        .count()
}

/// Advance the ready steps of a playbook case until it completes, fails or parks, under `hold` the caller took.
/// A case recorded before cases existed is opened on its first advance with its guide's defaults; a case that ran to
/// a pass closes itself by the rules of `fgos workflow close`. Answers the run's state.
pub fn advance_workflow_run<H: ProposerHost>(
    host: &H,
    hold: Arc<AdvanceHold>,
    main_root: &Path,
    worktree: &Path,
) -> Result<Value, LedgerError> {
    let events = ledger::read_events(main_root, hold.case_id(), false)?;
    let state0 = project_workflow_state(&events);
    let workflow = state0.get("workflow").cloned().unwrap_or(Value::Null);
    let guide = guide_of_events(&events);
    let frame = resolve_frame(&guide, None)?;
    open_case_on_ledger(
        main_root,
        &hold,
        Opening {
            guide: &guide,
            frame: &frame,
            request: state0.get("request").and_then(Value::as_str),
            base_commit: host.commit(worktree, "HEAD"),
            legacy: true,
            parent: None,
            inherits: None,
            plan: None,
            // A playbook binds its worktrees when it admits a writing Unit.
            worktree: None,
        },
    )?;
    let run = Run {
        host,
        persona_scope: host.persona_scope(&js::text(workflow.get("id"))),
        hold,
        main_root: main_root.to_path_buf(),
        worktree: worktree.to_path_buf(),
        workflow,
    };
    let steps: Vec<Value> = items(run.workflow.get("steps")).to_vec();

    let (mut read, _) = run.reread()?;
    loop {
        while str_of(&read.state, "status") == Some("running") {
            let ready: Vec<&Value> = steps.iter().filter(|s| is_ready(s, &read.state)).collect();
            if ready.is_empty() {
                if steps.iter().all(|s| {
                    status_of(&read.state, str_of(s, "id").unwrap_or_default()) == Some("completed")
                }) {
                    run.emit("workflow.complete", json!({ "outcome": "pass" }))?;
                    close_case_under_hold(main_root, &run.hold, Some("completed"))?;
                    run.reread()?;
                }
                break;
            }
            // A waiting step holds back none of the others: one of them may be what it waits for.
            for step in ready {
                if advance_step(&run, step, &read.state)? == Ended::Failed {
                    break;
                }
            }
            let (next, _) = run.reread()?;
            let progressed = went_on(&next.events) > went_on(&read.events);
            read = next;
            if !progressed {
                break;
            }
        }
        // One last look, bounded to a single read: an answer that arrived while finishing may release a gate.
        let (last, answers) = run.reread()?;
        read = last;
        if answers == 0 || str_of(&read.state, "status") != Some("running") {
            break;
        }
    }

    let mut state = read.state;
    let ended = matches!(str_of(&state, "status"), Some("completed" | "failed"));
    if ended && !truthy(state.get("worktrees")) {
        let (removed, kept) = settle_unit_worktrees(host, main_root, &state);
        if !removed.is_empty() || !kept.is_empty() {
            run.emit(
                "workflow.worktrees",
                json!({ "removed": removed, "kept": kept }),
            )?;
            state = project_workflow_state(&ledger::read_events(main_root, run.case_id(), false)?);
        }
    }
    Ok(state)
}

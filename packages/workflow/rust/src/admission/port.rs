//! The Workflow's implementation of the Execution Core's admission port ([`CaseAdmission`]).
//!
//! The Execution Core owns the interface and asks it before it runs a Unit for a case; the host builds this port and
//! injects it, so the core never imports the Workflow. Every operation is a short section under the case's `advance`:
//!
//! * a Playbook proposer holds `advance` for its whole life and passes the hold ([`CasePort::held`]); the port never
//!   acquires then, so the proposer's own admit and settle cannot refuse themselves;
//! * anyone else (a conductor, a standalone run) is tried once per operation: `admit` that finds the lock held
//!   answers `case-admission-busy` (retryable), `settle` leaves a settle-pending file the next holder of `advance`
//!   folds in before anything else, so a receipt is never lost.
//!
//! What the port asks of the machine around it (the human gate door, the checkout a worktree belongs to, the dispatch
//! depth, the caller's environment, randomness, whether a directory is writable) is the [`AdmissionHost`] the host
//! wires; a test passes a fake.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fgos_execution::admission::{Admission, CaseAdmission, Recheck, Refusal};
use fgos_execution::dispatch_env::{CASE_ID_ENV, CASE_RESERVATION_ENV};
use fgos_execution::handoff::Accept;
use fgos_execution::handoff_reports::report_ref_of;
use fgos_execution::record_facts::unit_plan_at;
use fgos_execution::run_result::evidence::{
    evidence_gaps, EvidenceInput, GATE_VERDICT, PLAN_CHECK, REVIEW_VERDICT,
};
use fgos_execution::{case_paths, js, outcome, seat_resolver};
use serde_json::{json, Map, Value};

use super::consent::ConsentPort;
use super::rules::{admit_proposal, recheck_reservation, Verdict};
use crate::bindings::{
    bind_worktree, bindings_dir, ensure_bindings_sentinel, read_binding, BindingRead, Bound,
    SENTINEL_NAME,
};
use crate::digests::plan_content_digest;
use crate::digests::{digest_subject, digest_unit_run_reports, Subject};
use crate::inherit::PLAN_SCOPE;
use crate::ledger::write::append_event;
use crate::ledger::{self, event_type, payload, LedgerError};
use crate::lock::{try_acquire_advance, AdvanceHold};
use crate::projection::{
    guide_of_events, is_delivery_milestone, items, project_case, read_case_projection,
    CurrentDigests,
};
use crate::runtime::{apply_settle, settle_record, write_settle_pending};

/// The refusal code of a write from a confined worker.
pub use fgos_execution::admission::CONFINED_WRITE_CODE;

/// What the port asks of the machine around it.
pub trait AdmissionHost {
    /// The human gate door's `require`.
    fn consent(&self) -> &dyn ConsentPort;
    /// `(commonDir, ref)` of the checkout `worktree` is: the Git common directory and its branch (`HEAD` when
    /// detached); both null outside a repository.
    fn checkout(&self, worktree: &Path) -> Result<(Value, Value), String>;
    /// How deep in a chain of dispatches this process runs (0 outside any).
    fn dispatch_depth(&self) -> f64;
    /// A variable of the caller's environment.
    fn env(&self, key: &str) -> Option<String>;
    /// A fresh reservation id: `rsv-<ms base 36>-<8 hex>`.
    fn reservation_id(&self) -> Result<String, String>;
    /// Whether this process may write into `dir` (a masked or read-only view may not).
    fn writable(&self, dir: &Path) -> bool;
}

/// The id a reservation takes: the time in base 36 and eight random hex digits.
pub fn reservation_id_of(now_ms: u64, random: [u8; 4]) -> String {
    let mut base36 = String::new();
    let mut n = now_ms;
    loop {
        let digit = (n % 36) as u32;
        base36.insert(0, char::from_digit(digit, 36).unwrap_or('0'));
        n /= 36;
        if n == 0 {
            break;
        }
    }
    let hex: String = random.iter().map(|b| format!("{b:02x}")).collect();
    format!("rsv-{base36}-{hex}")
}

/// Why the port could not answer: the ledger, the bindings, the write scope or the machine failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortError {
    pub code: String,
    pub message: String,
}

impl std::fmt::Display for PortError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PortError {}

impl From<LedgerError> for PortError {
    fn from(e: LedgerError) -> Self {
        Self {
            code: e.code.to_string(),
            message: e.message,
        }
    }
}

fn failed(code: &str, message: impl Into<String>) -> PortError {
    PortError {
        code: code.to_string(),
        message: message.into(),
    }
}

/// `{ code, condition }`, the refusal an operation answers.
fn refusal(code: &str, condition: String) -> Value {
    json!({ "code": code, "condition": condition })
}

fn admission_refused(refused: Value) -> Admission {
    let text = |k: &str| js::text(refused.get(k));
    Admission::Refused(Refusal {
        code: text("code"),
        condition: text("condition"),
        violations: refused.get("violations").and_then(Value::as_array).cloned(),
        answer: Some(refused),
    })
}

/// The sentence a write from a confined worker is refused with.
pub fn confined_write_text(why: &str) -> String {
    format!("a writing dispatch from inside a confined worker is refused: {why}; a confined worker may dispatch read-only work only")
}

/// The run directory of a case, or `None` for an id that is no case id.
fn run_dir_of(main_root: &Path, case_id: &str) -> Option<PathBuf> {
    case_paths::run_dir_of(&ledger::fgos_dir(main_root), case_id).ok()
}

/// Why this process may not write a case's ledger and bindings (a masked or read-only view cannot), or `None`.
pub fn confined_write_refusal(
    host: &dyn AdmissionHost,
    main_root: &Path,
    case_id: Option<&str>,
) -> Option<String> {
    if host.dispatch_depth() == 0.0 {
        return None;
    }
    let dir = case_id.and_then(|id| run_dir_of(main_root, id));
    if dir
        .as_ref()
        .is_some_and(|d| d.exists() && !host.writable(d))
    {
        return Some("its view of the case ledger is read-only".into());
    }
    let bindings = bindings_dir(main_root);
    if !bindings.join(SENTINEL_NAME).exists() {
        return Some("it cannot see the real bindings directory".into());
    }
    if !host.writable(&bindings) {
        return Some("its view of the bindings is read-only".into());
    }
    None
}

/// The id of the workflow a case was started with; `None` for an unknown case or one that records none.
pub fn workflow_id_of(main_root: &Path, case_id: &str) -> Result<Option<String>, PortError> {
    if main_root.as_os_str().is_empty() || !case_paths::is_case_id(case_id) {
        return Ok(None);
    }
    if !run_dir_of(main_root, case_id).is_some_and(|d| d.exists()) {
        return Ok(None);
    }
    let read = read_case_projection(main_root, case_id, true)?;
    Ok(read
        .events
        .iter()
        .find(|e| e.get("type").and_then(Value::as_str) == Some("workflow.start"))
        .and_then(|e| e.pointer("/payload/workflowId"))
        .and_then(Value::as_str)
        .map(str::to_string))
}

/// What a case's pinned workflow says about an activity's Unit pattern and params, read without `advance`; `None`
/// when the case or the activity has no Unit pattern.
pub fn activity_unit_of(
    main_root: &Path,
    case_id: &str,
    activity: &str,
) -> Result<Option<Value>, PortError> {
    if main_root.as_os_str().is_empty() || !case_paths::is_case_id(case_id) {
        return Ok(None);
    }
    if !run_dir_of(main_root, case_id).is_some_and(|d| d.exists()) {
        return Ok(None);
    }
    let read = read_case_projection(main_root, case_id, true)?;
    let activities = items(read.projection["guide"].get("activities"));
    let Some(found) = activities
        .iter()
        .find(|a| a.get("id").and_then(Value::as_str) == Some(activity))
    else {
        return Ok(None);
    };
    let unit = found.get("unit").filter(|u| u.is_object());
    if unit.is_some_and(|u| u.get("step").is_some() && u.get("units").is_some()) {
        return Ok(None);
    }
    let text_of_unit = |unit: Option<&Value>, key: &str| {
        unit.and_then(|u| u.get(key))
            .and_then(Value::as_str)
            .filter(|t| !js::trim(t).is_empty())
            .map(str::to_string)
    };
    let mut out = Map::new();
    if let Some(pattern) = text_of_unit(unit, "pattern") {
        let params = unit
            .and_then(|u| u.get("params"))
            .filter(|p| !p.is_null())
            .cloned()
            .unwrap_or_else(|| json!({}));
        out.insert("pattern".into(), json!(pattern));
        out.insert("params".into(), params);
    }
    if let Some(persona) = text_of_unit(unit, "persona") {
        out.insert("persona".into(), json!(persona));
    }
    // A checker seat of any activity's run takes the stance of the guide's review activity.
    let review = activities
        .iter()
        .find(|a| a.get("proof").and_then(Value::as_str) == Some(REVIEW_VERDICT));
    if let Some(persona) = text_of_unit(review.and_then(|a| a.get("unit")), "persona") {
        out.insert("checkerPersona".into(), json!(persona));
    }
    if let Some(seats) = review
        .and_then(|a| a.pointer("/unit/seatPersonas"))
        .filter(|s| s.is_object())
    {
        out.insert("seatPersonas".into(), seats.clone());
    }
    let pinned = read
        .events
        .iter()
        .find(|e| e.get("type").and_then(Value::as_str) == Some("workflow.start"))
        .and_then(|e| e.pointer("/payload/workflow"));
    if let Some(workflow) = pinned {
        if let Some(named) = instructions_of(workflow, Some(found)) {
            out.insert("instructions".into(), named);
        }
        if let Some(named) = instructions_of(workflow, review) {
            out.insert("checkerInstructions".into(), named);
        }
    }
    Ok((!out.is_empty()).then_some(Value::Object(out)))
}

/// What the step operation of `activity` names for its worker: `{ domain, taskSpec, taskSpecDefaulted, skills }`.
/// The step's own `skill` is the procedure of who conducts the step, so a worker is not told it.
/// A task-spec named as the operation itself is what validation fills in when the file names none, so it is marked
/// and may name no file.
fn instructions_of(workflow: &Value, activity: Option<&Value>) -> Option<Value> {
    let (step_id, operation_id) = activity?.get("operation")?.as_str()?.split_once('/')?;
    let step = items(workflow.get("steps"))
        .iter()
        .find(|s| s.get("id").and_then(Value::as_str) == Some(step_id))?;
    let operation = items(step.get("operations"))
        .iter()
        .find(|o| o.get("id").and_then(Value::as_str) == Some(operation_id))?;
    let task_spec = operation.get("taskSpec").and_then(Value::as_str);
    let skills = items(operation.get("skills"));
    if task_spec.is_none() && skills.is_empty() {
        return None;
    }
    let domain = workflow
        .get("id")
        .and_then(Value::as_str)
        .and_then(|id| id.split_once('/'))
        .map_or("core", |(domain, _)| domain);
    Some(json!({
        "domain": domain,
        "taskSpec": task_spec,
        "taskSpecDefaulted": task_spec == Some(operation_id),
        "skills": skills,
    }))
}

/// Receipts of a Unit run's evaluations: a passing verify, and every verdict.
fn receipts_from_evaluations(
    unit_run_id: &Value,
    evaluations: &[Value],
    milestone: &Value,
    subject_digest: &Value,
) -> Vec<Value> {
    let mut receipts = Vec::new();
    for e in evaluations {
        let role = match e.get("seat") {
            None | Some(Value::Null) => String::new(),
            other => js::text(other),
        };
        let kind = e.get("kind").and_then(Value::as_str);
        let passed = e.get("passed");
        let (kind, evaluator, passed) = match kind {
            Some("verify") if js::truthy(passed) => ("verify", "harness-verify", Some(json!(true))),
            Some("verdict") => ("verdict", "reviewer-verdict", passed.cloned()),
            _ => continue,
        };
        let mut r = Map::new();
        r.insert("kind".into(), json!(kind));
        r.insert("evaluator".into(), json!(evaluator));
        if let Some(passed) = passed {
            r.insert("passed".into(), passed);
        }
        r.insert("unitRunId".into(), unit_run_id.clone());
        r.insert("role".into(), json!(role));
        r.insert("milestone".into(), milestone.clone());
        r.insert("subjectDigest".into(), subject_digest.clone());
        receipts.push(Value::Object(r));
    }
    receipts
}

/// The digest the harness verify recorded for the tree it tested, from the last passing verify that has one.
fn tested_paths_digest(evaluations: &[Value]) -> Option<String> {
    evaluations
        .iter()
        .rev()
        .filter(|e| {
            e.get("kind").and_then(Value::as_str) == Some("verify") && js::truthy(e.get("passed"))
        })
        .find_map(|e| e.get("testedDigest").and_then(Value::as_str))
        .map(str::to_string)
}

/// The most of a report or plan an evidence check reads; a longer file is read up to here.
const EVIDENCE_TEXT_BYTES: u64 = 1024 * 1024;

fn read_text_within(file: &Path) -> Option<String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(file)
        .ok()?
        .take(EVIDENCE_TEXT_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// The tree a settle's relative paths are read in: the worktree the Unit run's record names when it exists, else the
/// reservation's worktree (a writing activity's), else the main checkout.
fn settle_root(main_root: &Path, reservation: &Value, unit_run_id: &Value) -> PathBuf {
    let unit = unit_run_id
        .as_str()
        .filter(|id| !id.is_empty())
        .and_then(|id| unit_plan_at(&ledger::fgos_dir(main_root), id))
        .and_then(|plan| plan.worktree);
    let reserved = reservation
        .get("worktree")
        .and_then(Value::as_str)
        .filter(|w| !w.is_empty())
        .map(PathBuf::from);
    unit.into_iter()
        .chain(reserved)
        .find(|w| w.is_dir())
        .unwrap_or_else(|| main_root.to_path_buf())
}

/// `(repo-relative path, absolute path)` of the `plan.md` the Unit run of a settle serves (`unit.plan.dir` of its
/// record), read in the settle's tree ([`settle_root`]); `None` when the Unit names no plan or the file is not there.
fn unit_plan_file(
    main_root: &Path,
    reservation: &Value,
    unit_run_id: &Value,
) -> Option<(String, PathBuf)> {
    let id = unit_run_id.as_str().filter(|id| !id.is_empty())?;
    let plan = unit_plan_at(&ledger::fgos_dir(main_root), id)?;
    let relative = format!("plans/{}/plan.md", plan.dir);
    let file = settle_root(main_root, reservation, unit_run_id).join(&relative);
    file.is_file().then_some((relative, file))
}

/// The evidence shape the activity of a reservation owes, from its `proof` in the case's stored guide.
fn activity_result_kind(guide: &Value, reservation: &Value) -> Option<&'static str> {
    let activity = items(guide.get("activities"))
        .iter()
        .find(|a| a.get("id") == reservation.get("activity"))?;
    match activity.get("proof") {
        Some(proof) => [REVIEW_VERDICT, GATE_VERDICT, PLAN_CHECK]
            .into_iter()
            .find(|kind| proof.as_str() == Some(kind)),
        None => result_kind_by_old_name(activity.get("operation")?.as_str()?),
    }
}

/// A stored guide without `proof` comes from a case opened by a build that did not read the key, so its kind is read
/// from the two operation names that owed one then. This can go once no such case is open.
fn result_kind_by_old_name(operation: &str) -> Option<&'static str> {
    match operation.rsplit('/').next().unwrap_or(operation) {
        "validate-plan" => Some(GATE_VERDICT),
        "review-item" => Some(REVIEW_VERDICT),
        _ => None,
    }
}

/// What the claims of a review, validate or plan-check settle lack (RUL-WF-43): `None` when the activity's operation asks for no
/// evidence shape or at least one seat's claim and report carry it, else the gaps of the first seat that left a run
/// result (or one sentence when none did). Claims and reports are untrusted data and are only matched, never run.
fn evidence_gaps_of(
    main_root: &Path,
    guide: &Value,
    reservation: &Value,
    result: &Value,
) -> Option<Vec<String>> {
    let kind = activity_result_kind(guide, reservation)?;
    let unit_run_id = result.get("unitRunId").cloned().unwrap_or(Value::Null);
    let root = settle_root(main_root, reservation, &unit_run_id);
    let plan = unit_plan_file(main_root, reservation, &unit_run_id)
        .and_then(|(_, f)| read_text_within(&f));
    let exists = |path: &str| {
        let path = Path::new(path);
        !path.is_absolute() && (root.join(path).exists() || main_root.join(path).exists())
    };
    let mut first: Option<Vec<String>> = None;
    for r in items(result.get("results")) {
        let Some(run_result) = r.get("runResult").filter(|v| js::truthy(Some(v))) else {
            continue;
        };
        let report = report_ref_of(r, main_root, &Accept::Any)
            .ok()
            .and_then(|file| read_text_within(&file));
        let gaps = evidence_gaps(
            kind,
            &EvidenceInput {
                claim: run_result.get("agentClaim").filter(|c| c.is_object()),
                report: report.as_deref(),
                plan: plan.as_deref(),
                exists: &exists,
            },
        );
        if gaps.is_empty() {
            return None;
        }
        first.get_or_insert(gaps);
    }
    Some(first.unwrap_or_else(|| vec!["no seat left a run result with a claim".to_string()]))
}

/// A receipt list where every verdict receipt is marked failed with the gaps that failed it.
fn fail_verdicts(receipts: Vec<Value>, gaps: &[String]) -> Vec<Value> {
    receipts
        .into_iter()
        .map(|mut r| {
            if r.get("kind").and_then(Value::as_str) == Some("verdict") {
                r["passed"] = json!(false);
                r["evidenceGaps"] = json!(gaps);
            }
            r
        })
        .collect()
}

/// What a conductor case's settle proposes as achieved: each milestone the reservation's activity declares it produces,
/// with the digest of its subject as it is now, and the receipts that back it. A delivery milestone's subject is the
/// paths the Unit was allowed to write (the digest the harness verify recorded for the tree it tested, copied, never
/// computed here); any other milestone's subject is the reports the Unit run left. Only a pass or a findings outcome
/// proposes anything, and a digest that cannot be read proposes nothing. A Playbook case proposes none here.
fn proposed_achievements(
    main_root: &Path,
    projection: &Value,
    reservation: &Value,
    result: &Value,
    case_plan: Option<&str>,
) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    let unit_run_id = result
        .get("unitRunId")
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or(Value::Null);
    let evaluations = items(result.get("evaluations"));
    let guide = &projection["guide"];
    let verdict = result
        .get("outcome")
        .and_then(Value::as_str)
        .is_some_and(outcome::is_verdict);
    // A review or validate verdict whose claim lacks its evidence shape is no receipt and reaches nothing (RUL-WF-43).
    let gaps = if projection["kind"] == "playbook" || !verdict {
        None
    } else {
        evidence_gaps_of(main_root, guide, reservation, result)
    };
    let mut base = receipts_from_evaluations(&unit_run_id, evaluations, &Value::Null, &Value::Null);
    if let Some(gaps) = &gaps {
        base = fail_verdicts(base, gaps);
    }
    let produces: Vec<Value> = if projection["kind"] == "playbook" || !verdict {
        Vec::new()
    } else {
        items(guide.get("activities"))
            .iter()
            .find(|a| a.get("id") == reservation.get("activity"))
            .map(|a| items(a.get("produces")).to_vec())
            .unwrap_or_default()
    };
    if produces.is_empty() {
        return (Vec::new(), Vec::new(), base);
    }
    if let Some(gaps) = &gaps {
        let refused = produces
            .iter()
            .map(|m| json!({ "milestone": m, "reason": "receipt-evidence-missing", "evidenceGaps": gaps }))
            .collect();
        return (Vec::new(), refused, base);
    }
    let reports = || {
        let mut seats: Vec<String> = Vec::new();
        for r in items(result.get("results")) {
            if !js::truthy(r.get("runResult")) {
                continue;
            }
            let seat = js::text(seat_resolver::seat_key_of(r));
            if !seats.contains(&seat) {
                seats.push(seat);
            }
        }
        match unit_run_id.as_str() {
            Some(id) if !id.is_empty() && !seats.is_empty() => {
                digest_unit_run_reports(&[(id.to_string(), seats)], main_root)
            }
            _ => None,
        }
    };
    // The milestone of a validation or a plan check has the plan it judged as its subject, so an edit to the plan
    // makes it stale (RUL-WF-44); a plan that cannot be read leaves the reports as the subject.
    let pinned_plan = matches!(
        activity_result_kind(guide, reservation),
        Some(GATE_VERDICT | PLAN_CHECK)
    )
    .then(|| unit_plan_file(main_root, reservation, &unit_run_id))
    .flatten()
    .and_then(|(relative, _)| {
        let root = settle_root(main_root, reservation, &unit_run_id);
        let digest = digest_subject(&Subject::Files(vec![relative.clone()]), &root)?;
        Some((relative, root, digest))
    });
    // A check scoped to the plan is kept for the plan's authored content, so a later case of the plan can take it.
    let plan_scoped = items(guide.get("activities")).iter().any(|a| {
        a.get("id") == reservation.get("activity")
            && a.get("scope").and_then(Value::as_str) == Some(PLAN_SCOPE)
    });
    let scoped_plan = plan_scoped
        .then(|| {
            let dir = case_plan.map(str::to_string).or_else(|| {
                let id = unit_run_id.as_str().filter(|id| !id.is_empty())?;
                Some(unit_plan_at(&ledger::fgos_dir(main_root), id)?.dir)
            })?;
            // A Unit record names `plans/<name>`; the milestone keeps the name.
            let dir = dir.strip_prefix("plans/").unwrap_or(&dir).to_string();
            let root = settle_root(main_root, reservation, &unit_run_id);
            let digest = plan_content_digest(&root, &dir)?;
            Some((dir, root, digest))
        })
        .flatten();
    let (mut achieved, mut refused, mut receipts) = (Vec::new(), Vec::new(), Vec::new());
    for milestone in produces {
        let id = js::text(Some(&milestone));
        let delivery = is_delivery_milestone(guide, &id);
        if let (false, Some((dir, root, digest))) = (delivery, &scoped_plan) {
            achieved.push(json!({
                "milestone": milestone, "subjectDigest": digest,
                "subjectPlan": dir, "subjectRoot": root.to_string_lossy(),
            }));
            continue;
        }
        if let (false, Some((relative, root, digest))) = (delivery, &pinned_plan) {
            achieved.push(json!({
                "milestone": milestone, "subjectDigest": digest,
                "subjectFiles": [relative], "subjectRoot": root.to_string_lossy(),
            }));
            continue;
        }
        let digest = if delivery {
            tested_paths_digest(evaluations)
        } else {
            reports()
        };
        let Some(digest) = digest else {
            // A delivery milestone whose tested digest is unknown stays unreached, and the ledger names why.
            if delivery && result.get("outcome").and_then(Value::as_str) == Some("pass") {
                refused.push(json!({ "milestone": milestone, "reason": "receipt-missing" }));
            }
            continue;
        };
        achieved.push(json!({ "milestone": milestone, "subjectDigest": digest }));
        if delivery {
            receipts.extend(receipts_from_evaluations(
                &unit_run_id,
                evaluations,
                &milestone,
                &json!(digest),
            ));
        }
    }
    // A receipt that names its milestone replaces the unnamed one it was made from.
    let receipts = if receipts.is_empty() { base } else { receipts };
    (achieved, refused, receipts)
}

/// The case port for the project at a main checkout: the case admission port the engine asks, and the checks a
/// nested case start and a gate answer ask before they write.
pub struct CasePort<H: AdmissionHost> {
    main_root: PathBuf,
    case_id: Option<String>,
    held: Option<Arc<AdvanceHold>>,
    host: H,
}

impl<H: AdmissionHost> CasePort<H> {
    /// A port for the project at `main_root`. A host-side sentinel tells a later reader that an empty bindings
    /// directory is the real one.
    pub fn new(main_root: &Path, host: H) -> Self {
        ensure_bindings_sentinel(main_root);
        Self {
            main_root: main_root.to_path_buf(),
            case_id: None,
            held: None,
            host,
        }
    }

    /// The port of one case's proposer, which holds its `advance` for its whole life: the port never acquires.
    pub fn held(main_root: &Path, hold: Arc<AdvanceHold>, host: H) -> Self {
        let mut port = Self::new(main_root, host);
        port.case_id = Some(hold.case_id().to_string());
        port.held = Some(hold);
        port
    }

    /// What the port asks of the machine.
    pub fn host(&self) -> &H {
        &self.host
    }

    /// Run `section` under the case's `advance`: the held one, else one taken now; `None` when another process holds
    /// it.
    fn under_advance<T>(
        &self,
        id: &str,
        section: impl FnOnce(&AdvanceHold) -> Result<T, PortError>,
    ) -> Result<Option<T>, PortError> {
        if let Some(hold) = &self.held {
            return section(hold).map(Some);
        }
        match try_acquire_advance(&self.main_root, id, None)? {
            Some(hold) => {
                let out = section(&hold);
                hold.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    /// The case the caller's environment names: `None` when it names none, `Err(())` when it names half of one or
    /// something that is no id. The door is the only writer of these variables; they are a claim to check.
    fn case_env(&self) -> Option<Result<(String, String), ()>> {
        let case_id = self.host.env(CASE_ID_ENV);
        let reservation = self.host.env(CASE_RESERVATION_ENV);
        if case_id.is_none() && reservation.is_none() {
            return None;
        }
        match (case_id, reservation) {
            (Some(c), Some(r)) if case_paths::is_case_id(&c) && case_paths::is_case_id(&r) => {
                Some(Ok((c, r)))
            }
            _ => Some(Err(())),
        }
    }

    /// The case `id` as it is now, or why it cannot be named: unknown and closed are both `authority-context-invalid`.
    fn open_case(&self, id: &str, what: &str) -> Result<Result<Value, Value>, PortError> {
        if !run_dir_of(&self.main_root, id).is_some_and(|d| d.exists()) {
            return Ok(Err(refusal(
                "authority-context-invalid",
                format!("{what} names case {id}, which does not exist"),
            )));
        }
        let read = read_case_projection(&self.main_root, id, true)?;
        if !js::truthy(read.projection.get("open")) {
            return Ok(Err(refusal(
                "authority-context-invalid",
                format!("{what} names case {id}, which is closed"),
            )));
        }
        Ok(Ok(read.projection))
    }

    /// Whether `child` was opened under a reservation of `parent` (its `case.opened` names the parent).
    fn is_child_of(&self, child: &str, parent: &str) -> Result<bool, PortError> {
        if !run_dir_of(&self.main_root, child).is_some_and(|d| d.exists()) {
            return Ok(false);
        }
        let events = ledger::read_events(&self.main_root, child, true)?;
        Ok(events
            .iter()
            .find(|e| event_type(e) == "case.opened")
            .and_then(|e| payload(e).get("parent"))
            .and_then(|p| p.get("caseId"))
            .and_then(Value::as_str)
            == Some(parent))
    }

    /// Every signal a caller gives must name one open case: the explicit reference, the case variables its door set,
    /// and the binding of the worktree it writes. The only way two cases may both appear is a case that was opened
    /// under a live reservation of the other (a nested case).
    fn authority_refusal(
        &self,
        ref_case: &str,
        bound: Option<&Value>,
    ) -> Result<Option<Value>, PortError> {
        match self.case_env() {
            Some(Err(())) => {
                return Ok(Some(refusal(
                    "authority-context-invalid",
                    format!("{CASE_ID_ENV} and {CASE_RESERVATION_ENV} must both name a case and a reservation; the environment carries something else"),
                )))
            }
            Some(Ok((case_id, reservation))) => {
                let projection =
                    match self.open_case(&case_id, &format!("the environment ({CASE_ID_ENV})"))? {
                        Ok(p) => p,
                        Err(refused) => return Ok(Some(refused)),
                    };
                let live = items(projection.get("liveReservations"))
                    .iter()
                    .any(|r| r.get("reservationId").and_then(Value::as_str) == Some(&reservation));
                if !live {
                    return Ok(Some(refusal(
                        "authority-context-invalid",
                        format!("the environment names reservation {reservation} of case {case_id}, which is not live"),
                    )));
                }
                if case_id != ref_case && !self.is_child_of(ref_case, &case_id)? {
                    return Ok(Some(refusal(
                        "authority-context-conflict",
                        format!("the environment names case {case_id} and the call names case {ref_case}, which was not opened under a reservation of it"),
                    )));
                }
            }
            None => {}
        }
        if let Some(owner) = bound
            .and_then(|b| b.get("caseId"))
            .filter(|c| js::truthy(Some(c)))
            .map(|c| js::text(Some(c)))
        {
            if owner != ref_case {
                return Ok(Some(refusal(
                    "authority-context-conflict",
                    format!("the worktree is bound to case {owner} and the call names case {ref_case}; a case needs its own reservation to write another case's worktree"),
                )));
            }
        }
        Ok(None)
    }

    /// What stops `fgos workflow start --case <parent>` before it charges the parent frame: the parent must be an open
    /// conductor case (a Playbook case admits through its own proposer only) and the caller's environment must agree
    /// with it. `None` when the start may go on.
    pub fn nested_start_refusal(&self, parent: &str) -> Result<Option<Value>, PortError> {
        let projection = match self.open_case(parent, "the call")? {
            Ok(p) => p,
            Err(refused) => return Ok(Some(refused)),
        };
        if projection["kind"] == "playbook" {
            return Ok(Some(refusal(
                "playbook-case-admits-via-proposer-only",
                format!("case {parent} is a Playbook case: it opens nothing but through its own proposer; a call from outside it is refused, not queued"),
            )));
        }
        self.authority_refusal(parent, None)
    }

    fn binding_json(read: &BindingRead) -> Value {
        let mut out = Map::new();
        out.insert("answer".into(), json!(read.answer));
        if let Some(record) = &read.record {
            out.insert("record".into(), record.clone());
        }
        Value::Object(out)
    }

    /// Why a worktree cannot be bound for a case; a record a crash left unsettled names the case that owns it and the
    /// verbs that settle it.
    fn bind_refusal(read: &BindingRead, worktree: &str, id: &str) -> Value {
        let owner = read
            .record
            .as_ref()
            .and_then(|r| r.get("caseId"))
            .filter(|c| js::truthy(Some(c)))
            .map(|c| js::text(Some(c)));
        match owner {
            Some(owner) if read.answer == "binding-unsettled" => refusal(
                read.answer,
                format!("worktree {worktree} has a binding record of case {owner} that a crash left unsettled; fgos workflow resume {owner} or fgos workflow close {owner} settles it"),
            ),
            _ => refusal(
                read.answer,
                format!("worktree {worktree} cannot be bound to case {id}: {}", read.answer),
            ),
        }
    }

    /// The admission itself, under the case's `advance`: the inbox and the crash leftovers first, then either the live
    /// reservation of the same Unit asked again (its controller died before its run existed) or a new one. A writing
    /// Unit's worktree is bound before anything is appended, so a refusal leaves nothing behind.
    fn admit_under_hold(
        &self,
        hold: &AdvanceHold,
        id: &str,
        proposal: &Value,
        writing: bool,
    ) -> Result<Admission, PortError> {
        let root = &self.main_root;
        crate::runtime::drain_case_inbox(root, hold, self.host.consent())?;
        let projection = read_case_projection(root, id, true)?.projection;
        let case_ref = &proposal["caseRef"];
        let unit_id = case_ref.get("unitId").filter(|v| !v.is_null());
        let live = unit_id.and_then(|unit| {
            items(projection.get("liveReservations"))
                .iter()
                .find(|r| {
                    r.get("activity") == proposal.get("activity") && r.get("unitId") == Some(unit)
                })
                .cloned()
        });
        let worktree = js::text(proposal.get("worktree"));
        let target = writing.then(|| read_binding(root, Path::new(&worktree), Some(id)));
        if let Some(t) = target.as_ref().filter(|t| t.answer == "binding-unsettled") {
            return Ok(admission_refused(Self::bind_refusal(t, &worktree, id)));
        }
        let mut verdict = None;
        if live.is_none() {
            let mut p = Map::new();
            let mut put = |key: &str, value: Option<&Value>| {
                if let Some(v) = value {
                    p.insert(key.into(), v.clone());
                }
            };
            put("activity", proposal.get("activity"));
            put("unitId", case_ref.get("unitId"));
            put("writes", proposal.get("writes"));
            if writing {
                put("worktree", proposal.get("worktree"));
            }
            for key in [
                "blind",
                "handoffRefs",
                "rigor",
                "pattern",
                "seatLaunches",
                "unitRunId",
            ] {
                put(key, proposal.get(key));
            }
            put("reason", case_ref.get("reason"));
            put("claimedRoute", case_ref.get("route"));
            let proposer = if projection["kind"] == "playbook" {
                "playbook"
            } else {
                "agent"
            };
            p.insert("proposer".into(), json!(proposer));
            let mut answers = Map::new();
            if let Some(t) = &target {
                answers.insert(worktree.clone(), Self::binding_json(t));
            }
            let reservation_id = self
                .host
                .reservation_id()
                .map_err(|e| failed("random-unavailable", e))?;
            let now = crate::ledger::write::now_iso();
            match admit_proposal(
                &projection,
                &Value::Object(p),
                &Value::Object(answers),
                &reservation_id,
                &now,
                self.host.consent(),
            )
            .map_err(|e| failed("write-scope-invalid", e.to_string()))?
            {
                Verdict::Refused(refused) => return Ok(admission_refused(refused)),
                admitted => verdict = Some(admitted),
            }
        }
        if writing {
            let (common_dir, reference) = self
                .host
                .checkout(Path::new(&worktree))
                .map_err(|e| failed("checkout-unreadable", e))?;
            let bound = bind_worktree(
                root,
                hold,
                Path::new(&worktree),
                Some(&common_dir),
                Some(&reference),
            )?;
            if let Bound::Refused(read) = bound {
                return Ok(admission_refused(Self::bind_refusal(&read, &worktree, id)));
            }
        }
        let reservation = match (live, verdict) {
            (Some(live), _) => live,
            (
                None,
                Some(Verdict::Admitted {
                    reservation,
                    events,
                }),
            ) => {
                for event in events {
                    append_event(
                        root,
                        hold,
                        &js::text(event.get("type")),
                        event["payload"].clone(),
                    )?;
                }
                reservation
            }
            _ => unreachable!("a refused verdict returned above"),
        };
        Ok(Admission::Admitted {
            reservation_id: js::text(reservation.get("reservationId")),
            case_id: id.to_string(),
            seat_launch_ceiling: reservation.get("seatLaunchCeiling").and_then(Value::as_u64),
        })
    }
}

impl<H: AdmissionHost> CaseAdmission for CasePort<H> {
    type Error = PortError;

    fn resolve_binding(&self, ask: &Value) -> Result<Value, PortError> {
        let worktree = js::text(ask.get("worktree"));
        let asked = ask.get("caseId").and_then(Value::as_str);
        let standalone = asked.is_none() && self.case_id.is_none();
        // No case is named. A call that carries case variables, or a masked view, is not standalone.
        if standalone {
            if let Some(why) = confined_write_refusal(&self.host, &self.main_root, None) {
                return Ok(
                    json!({ "answer": CONFINED_WRITE_CODE, "condition": confined_write_text(&why) }),
                );
            }
            if let Some(claimed) = self.case_env() {
                let condition = match claimed {
                    Err(()) => format!("{CASE_ID_ENV} and {CASE_RESERVATION_ENV} must both name a case and a reservation"),
                    Ok((case_id, _)) => format!("the environment names case {case_id}, so a writing dispatch must name it: --case {case_id} --activity <id>"),
                };
                return Ok(
                    json!({ "answer": "authority-context-invalid", "condition": condition }),
                );
            }
        }
        let binding = read_binding(
            &self.main_root,
            Path::new(&worktree),
            asked.or(self.case_id.as_deref()),
        );
        if standalone && (binding.answer == "worktree-already-bound" || binding.answer == "bound") {
            let owner = js::text(binding.record.as_ref().and_then(|r| r.get("caseId")));
            let mut out = Map::new();
            out.insert(
                "answer".into(),
                json!("bound-worktree-requires-case-authority"),
            );
            if let Some(record) = &binding.record {
                out.insert("record".into(), record.clone());
            }
            out.insert("condition".into(), json!(format!("worktree {worktree} is bound to case {owner}; a writing run there must name it: --case {owner} --activity <id>")));
            return Ok(Value::Object(out));
        }
        if binding.answer == "binding-view-unavailable" && self.host.dispatch_depth() > 0.0 {
            return Ok(json!({
                "answer": CONFINED_WRITE_CODE,
                "condition": confined_write_text("it cannot see the real bindings directory"),
            }));
        }
        Ok(Self::binding_json(&binding))
    }

    fn admit(&self, proposal: &Value) -> Result<Admission, PortError> {
        let id = js::text(proposal.get("caseRef").and_then(|c| c.get("caseId")));
        let refuse =
            |code: &str, condition: String| Ok(admission_refused(refusal(code, condition)));
        if let Some(own) = self.case_id.as_deref().filter(|own| *own != id) {
            return refuse(
                "authority-context-conflict",
                format!("this port serves case {own}, the Unit names case {id}"),
            );
        }
        if let Some(hold) = self.held.as_ref().filter(|h| h.case_id() != id) {
            return refuse(
                "authority-context-conflict",
                format!(
                    "advance of case {} is held; a scope never holds two",
                    hold.case_id()
                ),
            );
        }
        let writing = !items(proposal.get("writes")).is_empty();
        // A confined caller is refused by name before anything else is looked at, whatever it names.
        if writing {
            if let Some(why) = confined_write_refusal(&self.host, &self.main_root, Some(&id)) {
                return refuse(CONFINED_WRITE_CODE, confined_write_text(&why));
            }
        }
        let projection = match self.open_case(&id, "the call")? {
            Ok(p) => p,
            Err(refused) => return Ok(admission_refused(refused)),
        };
        // A Playbook case admits through its own proposer and nobody else: no waiting, no negotiation.
        let own_proposer = self.held.as_ref().is_some_and(|h| h.case_id() == id);
        if projection["kind"] == "playbook" && !own_proposer {
            return refuse(
                "playbook-case-admits-via-proposer-only",
                format!("case {id} is a Playbook case: its Units are admitted by its own proposer, in order; a call from outside it is refused, not queued"),
            );
        }
        let worktree = js::text(proposal.get("worktree"));
        let target =
            writing.then(|| read_binding(&self.main_root, Path::new(&worktree), Some(&id)));
        let bound = target
            .as_ref()
            .filter(|t| t.answer == "worktree-already-bound")
            .and_then(|t| t.record.as_ref());
        if let Some(conflict) = self.authority_refusal(&id, bound)? {
            return Ok(admission_refused(conflict));
        }
        match self.under_advance(&id, |hold| {
            self.admit_under_hold(hold, &id, proposal, writing)
        })? {
            Some(answer) => Ok(answer),
            None => refuse(
                "case-admission-busy",
                format!("case {id} is being advanced by another process; ask again"),
            ),
        }
    }

    fn recheck_effect(
        &self,
        reservation_id: &str,
        case_id: &str,
        _paths: &[String],
    ) -> Result<Recheck, PortError> {
        let projection = read_case_projection(&self.main_root, case_id, true)?.projection;
        let Some(reservation) = items(projection.get("liveReservations"))
            .iter()
            .find(|r| r.get("reservationId").and_then(Value::as_str) == Some(reservation_id))
        else {
            return Ok(Recheck::Refused {
                code: "reservation-not-live".into(),
                condition: format!("reservation {reservation_id} of case {case_id} is not live"),
            });
        };
        let broken = recheck_reservation(&projection, reservation, self.host.consent())
            .map_err(|e| failed("write-scope-invalid", e.to_string()))?;
        Ok(match broken {
            None => Recheck::Ok,
            Some(broken) => Recheck::Refused {
                code: js::text(broken[0].get("code")),
                condition: broken
                    .iter()
                    .map(|v| js::text(v.get("condition")))
                    .collect::<Vec<_>>()
                    .join("; "),
            },
        })
    }

    fn settle(&self, reservation_id: &str, result: &Value) -> Result<(), PortError> {
        let id = js::text(result.get("caseId"));
        let root = &self.main_root;
        let events = ledger::read_events(root, &id, true)?;
        let Some(reservation) = events
            .iter()
            .find(|e| {
                event_type(e) == "reservation"
                    && payload(e).get("reservationId").and_then(Value::as_str)
                        == Some(reservation_id)
            })
            .map(payload)
            .cloned()
        else {
            return Ok(());
        };
        let state = ledger::project_workflow_state(&events);
        let guide = guide_of_events(&events);
        let projection = project_case(&events, &CurrentDigests::new(), &state, &guide);
        let (achieved, refused, receipts) = proposed_achievements(
            root,
            &projection,
            &reservation,
            result,
            events
                .iter()
                .find(|e| event_type(e) == "case.opened")
                .and_then(|e| payload(e).get("plan")?.get("dir")?.as_str()),
        );
        let mut settle = settle_record(&reservation, result, json!(achieved), json!(receipts));
        if !refused.is_empty() {
            settle["refused"] = json!(refused);
        }
        let done = match &self.held {
            Some(hold) => Some(apply_settle(root, hold, &settle, None)?),
            None => match try_acquire_advance(root, &id, None)? {
                Some(hold) => {
                    let out = apply_settle(root, &hold, &settle, None);
                    hold.release();
                    Some(out?)
                }
                None => None,
            },
        };
        if done.is_none() {
            write_settle_pending(root, &id, &settle)?;
        }
        Ok(())
    }

    fn activity_unit_of(
        &self,
        main_root: &str,
        case_id: &str,
        activity: &str,
    ) -> Result<Option<Value>, PortError> {
        activity_unit_of(Path::new(main_root), case_id, activity)
    }

    fn confined_write_refusal(
        &self,
        main_root: &str,
        case_id: Option<&str>,
    ) -> Result<Option<String>, PortError> {
        Ok(confined_write_refusal(
            &self.host,
            Path::new(main_root),
            case_id,
        ))
    }
}

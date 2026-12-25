//! `fgos workflow propose`: a plan's slices become one proposal for the owner to approve.
//!
//! Judgment stays with the agent that read the plan and the code: it writes the slices (what each writes, how to
//! verify it, what really depends on what). Everything after that is arithmetic and lookup, done here and never by
//! hand: classify each slice by its write paths ([`classify`]), size the frame ([`frame`]), check the proposal
//! against the repository ([`validate`]), then state the owner's question and the commands that follow an approval.
//! It only proposes: it writes nothing, opens no case and runs nothing, so a refused or unapproved proposal costs no
//! dispatch. [`propose_from_slices`] and [`propose_from_request`] are pure over the [`ProposePorts`] reads.
//!
//! A plan taken over is first judged by the plan check of the pack covering it ([`PlanContract`]): a plan that breaks
//! its contract is refused `plan-contract-broken` with each rule the check named, and a kept plan's intended outcome
//! and non-goals go into the proposal (`intent`) and the owner's question. A plan no pack covers is not checked.

pub mod classify;
pub mod frame;
pub mod validate;

use std::fmt;

use fgos_execution::run_request::slug_of;
use fgos_execution::run_result::evidence::REVIEW_VERDICT;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::definition::guide::RIGOR_ORDER;
use crate::definition::route_for;
use crate::definition::steps::dependency_order;
use crate::projection::is_delivery_milestone;
use classify::{classify_slice, SliceTable};
use frame::{propose_frame, PatternCatalog};
use validate::{validate_proposal, RepoReads, Stat};

/// A refusal by name: the code a caller branches on and the sentence a person reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub code: String,
    pub message: String,
}

impl Refused {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refused {}

/// A route table's row for the hop that delivers a ready plan, as `workType` reads it.
fn delivery_row<'a>(table: &'a Value, work_type: &str) -> Option<&'a Value> {
    route_for(table, work_type, "plan", "ready")
}

fn guide_not_named(why: String) -> Refused {
    Refused::new(
        "guide-not-named",
        format!("{why}: name the guide with --guide (with --slices)"),
    )
}

/// The domain of a proposal whose caller names no guide. `tables` is every domain's route table by domain name and
/// `row_domains` the `domain` fact of each source row of the plan: the rows' domain, or with no row the only domain
/// whose table routes a ready plan. More than one, or none, is refused.
pub fn routed_domain(tables: &[(String, Value)], row_domains: &[&str]) -> Result<String, Refused> {
    let mut found: Vec<&str> = if row_domains.is_empty() {
        tables
            .iter()
            .filter(|(_, table)| delivery_row(table, "*").is_some())
            .map(|(domain, _)| domain.as_str())
            .collect()
    } else {
        row_domains.to_vec()
    };
    found.sort_unstable();
    found.dedup();
    match found.as_slice() {
        [domain] => Ok(domain.to_string()),
        [] => Err(guide_not_named(
            "no domain's route table has a plan:ready row".into(),
        )),
        many => Err(guide_not_named(format!(
            "more than one domain could run this plan ({})",
            many.join(", ")
        ))),
    }
}

/// The guide `domain` runs a ready plan of `work_type` under: the one `should` route of its `plan:ready` row.
pub fn routed_guide(
    tables: &[(String, Value)],
    domain: &str,
    work_type: &str,
) -> Result<String, Refused> {
    let row = tables
        .iter()
        .find(|(name, _)| name == domain)
        .and_then(|(_, table)| delivery_row(table, work_type));
    let should: Vec<&str> = row
        .and_then(|row| row.get("should"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|route| *route != "none")
        .collect();
    match should.as_slice() {
        [guide] => Ok(guide.to_string()),
        [] => Err(guide_not_named(format!(
            "domain \"{domain}\" routes a ready plan to no workflow"
        ))),
        many => Err(guide_not_named(format!(
            "domain \"{domain}\" routes a ready plan to more than one workflow ({})",
            many.join(", ")
        ))),
    }
}

/// Text with something other than whitespace in it.
pub(crate) fn has_text(value: &str) -> bool {
    !value.trim().is_empty()
}

pub(crate) fn is_text(value: Option<&Value>) -> bool {
    value.and_then(Value::as_str).is_some_and(has_text)
}

/// The place of a rigor in [`RIGOR_ORDER`], -1 for none.
pub(crate) fn rank(rigor: Option<&str>) -> i64 {
    rigor
        .and_then(|r| RIGOR_ORDER.iter().position(|known| *known == r))
        .map_or(-1, |at| at as i64)
}

/// What the plan check of the pack covering a plan said when a proposal takes the plan over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanContract {
    /// No shipped pack covers the plan: nothing was checked.
    Unchecked,
    /// The plan keeps its contract; its intent `{ outcome, nonGoals }` as the check read it (null when it read none).
    Kept(Value),
    /// The rules it breaks as the check named them, or why the check could not judge it.
    Broken(Vec<String>),
}

/// The reads a proposal needs: the checkout, its HEAD, the closed case it may continue, the domain's slice table,
/// whether a capability is a tool ability whose tool is not present, and the plan check of a plan it takes over.
pub trait ProposePorts {
    fn repo(&self) -> &dyn RepoReads;
    fn head_commit(&self) -> Option<String>;
    fn find_inherit(
        &self,
        guide: &Value,
        request: &str,
        base_commit: Option<&str>,
    ) -> Option<Value>;
    fn slice_table(&self, domain: &str) -> Result<SliceTable, Refused>;
    fn unserved(&self, capability: &str) -> bool;
    /// The contract verdict on `plan`, a file of the checkout.
    fn plan_contract(&self, plan: &str) -> PlanContract;
}

const SLICE_KEYS: [&str; 13] = [
    "id",
    "objective",
    "writes",
    "verify",
    "dependsOn",
    "raise",
    "followUp",
    "earlyReview",
    "inputs",
    "capability",
    "pattern",
    "rigor",
    "activity",
];
const MANIFEST_KEYS: [&str; 2] = ["request", "slices"];
const CASE_PLACEHOLDER: &str = "$CASE";

/// A value `fgos`'s argument parser reads as one argument: no leading `--`, which it takes for a flag.
fn argument_safe(value: &str) -> bool {
    !value.trim_start().starts_with("--")
}

fn safe_text(value: Option<&Value>) -> bool {
    is_text(value) && value.and_then(Value::as_str).is_some_and(argument_safe)
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ---- posix paths, as `node:path`'s posix half reads them ------------------------------------------------------

fn posix_normalize(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let absolute = p.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for segment in p.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let mut out = parts.join("/");
    if absolute {
        out.insert(0, '/');
    }
    if out.is_empty() {
        out = ".".into();
    }
    if p.ends_with('/') && !out.ends_with('/') {
        out.push('/');
    }
    out
}

fn posix_dirname(p: &str) -> String {
    let trimmed = p.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(0) => "/".into(),
        Some(at) => trimmed[..at].to_string(),
        None if p.starts_with('/') => "/".into(),
        None => ".".into(),
    }
}

fn posix_basename(p: &str) -> &str {
    let trimmed = p.trim_end_matches('/');
    trimmed.rsplit('/').next().unwrap_or(trimmed)
}

fn posix_extname(p: &str) -> &str {
    let base = posix_basename(p);
    match base.rfind('.') {
        Some(at) if at > 0 => &base[at..],
        _ => "",
    }
}

/// What a plan's case is called when the person names no worktree or branch. Every plan file is called plan.md, so
/// the plan's own directory tells two plans apart; two directories with the same leaf name (or the same first forty
/// letters) are told apart by a short hash of the plan's directory path, added after the name is cut.
pub fn plan_case_slug(plan: &str) -> String {
    let posix = posix_normalize(&plan.replace(std::path::MAIN_SEPARATOR, "/"));
    let dir = posix_dirname(&posix);
    let base = posix_basename(&posix);
    let ext = posix_extname(&posix);
    let stem = if !ext.is_empty() && base != ext {
        &base[..base.len() - ext.len()]
    } else {
        base
    };
    let source = if stem.to_lowercase() == "plan" {
        posix_basename(&dir).to_string()
    } else {
        stem.to_string()
    };
    format!("{}-{}", slug_of(&source, "case"), &sha256_hex(&dir)[..6])
}

/// The rigor the case's own read passes (ambiguity, plan validation) run at: the frame's floor, never below standard.
pub fn read_pass_rigor(floor: &str) -> String {
    if rank(Some(floor)) >= rank(Some("standard")) {
        floor.to_string()
    } else {
        "standard".to_string()
    }
}

// ---- the commands that follow an approval ----------------------------------------------------------------------

fn shell_quote(arg: &str) -> String {
    let flag = arg.strip_prefix("--").is_some_and(|rest| {
        rest.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && rest.chars().all(|c| c.is_ascii_lowercase() || c == '-')
    });
    if flag {
        return arg.to_string();
    }
    let plain = !arg.is_empty()
        && arg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c));
    if plain && !arg.starts_with("--") {
        arg.to_string()
    } else {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

/// The shell line of an argv; only the slots named in `case_slots` become the case variable.
fn line_of(argv: &[String], case_slots: &[usize]) -> String {
    std::iter::once("fgos".to_string())
        .chain(argv.iter().enumerate().map(|(i, arg)| {
            if case_slots.contains(&i) {
                "\"$CASE\"".to_string()
            } else {
                shell_quote(arg)
            }
        }))
        .collect::<Vec<_>>()
        .join(" ")
}

fn command(id: &str, purpose: &str, argv: Vec<String>, extra: Map<String, Value>) -> Value {
    let slots: Vec<usize> = extra
        .get("caseSlots")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .map(|n| n as usize)
        .collect();
    let mut out = Map::new();
    out.insert("id".into(), json!(id));
    out.insert("purpose".into(), json!(purpose));
    out.insert("line".into(), json!(line_of(&argv, &slots)));
    out.insert("argv".into(), json!(argv));
    out.extend(extra);
    Value::Object(out)
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// The four activities propose knows besides the slices, found in the guide by what each one is, not by name:
/// the writing activity that runs a pattern and produces a milestone (implement), the read-only reviewed one that
/// produces a milestone (validate), and the read-only solo one that produces a milestone from the guide's first
/// milestone (judge), narrowed by the guide's own decision at that milestone when it names exactly one; and the one
/// whose proof is a review verdict (review).
pub fn activity_roles_of(guide: &Value) -> [(&'static str, Vec<String>); 4] {
    let activities: Vec<&Value> = guide
        .get("activities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .collect();
    let first = guide
        .get("milestones")
        .and_then(|m| m.get(0))
        .and_then(|m| m.get("id"))
        .and_then(Value::as_str);
    let produces = |a: &Value| {
        a.get("produces")
            .and_then(Value::as_array)
            .is_some_and(|p| !p.is_empty())
    };
    let pattern = |a: &Value| {
        a.get("unit")
            .and_then(|u| u.get("pattern"))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let effects = |a: &Value| str_of(a, "effects").map(str::to_string);
    let mut named: Vec<String> = Vec::new();
    for decision in guide
        .get("decisions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if first.is_none() || str_of(decision, "at") != first {
            continue;
        }
        match decision.get("should") {
            Some(Value::Array(items)) => {
                named.extend(items.iter().filter_map(Value::as_str).map(str::to_string))
            }
            Some(Value::String(s)) => named.push(s.clone()),
            _ => {}
        }
    }
    let enters_first = |a: &Value| match (a.get("entry"), first) {
        (Some(Value::Array(items)), Some(f)) => items.iter().any(|i| i.as_str() == Some(f)),
        (Some(Value::String(s)), Some(f)) => s.contains(f),
        _ => false,
    };
    let id = |a: &&Value| str_of(a, "id").unwrap_or_default().to_string();
    let judges: Vec<&Value> = activities
        .iter()
        .copied()
        .filter(|a| {
            effects(a).as_deref() == Some("none")
                && pattern(a).as_deref() == Some("solo")
                && produces(a)
                && enters_first(a)
        })
        .collect();
    let decided: Vec<&Value> = judges
        .iter()
        .copied()
        .filter(|a| named.contains(&id(a)))
        .collect();
    let judge = if decided.len() == 1 { decided } else { judges };
    let validate = activities.iter().copied().filter(|a| {
        effects(a).as_deref() == Some("none")
            && pattern(a).as_deref() == Some("reviewed")
            && produces(a)
    });
    let implement = activities.iter().copied().filter(|a| {
        effects(a).as_deref() == Some("writes")
            && a.get("unit").is_some_and(|u| u.get("pattern").is_some())
            && produces(a)
    });
    let review = activities
        .iter()
        .copied()
        .filter(|a| str_of(a, "proof") == Some(REVIEW_VERDICT));
    [
        ("judge", judge.iter().map(id).collect()),
        ("validate", validate.map(|a| id(&a)).collect()),
        ("implement", implement.map(|a| id(&a)).collect()),
        ("review", review.map(|a| id(&a)).collect()),
    ]
}

/// The milestones `activity_id` of the guide produces.
fn produced_by<'a>(guide: &'a Value, activity_id: &str) -> Vec<&'a str> {
    guide
        .get("activities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|a| str_of(a, "id") == Some(activity_id))
        .flat_map(|a| a.get("produces").and_then(Value::as_array))
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// The pattern of `activity_id` in the guide: `None` when the guide has no such activity, `Some(None)` when it runs
/// no pattern.
fn activity_pattern_of(guide: &Value, activity_id: &str) -> Option<Option<String>> {
    guide
        .get("activities")
        .and_then(Value::as_array)?
        .iter()
        .find(|a| str_of(a, "id") == Some(activity_id))
        .map(|a| {
            a.get("unit")
                .and_then(|u| u.get("pattern"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

/// The read-only activities a guide has are launched before the slices; one it does not declare is not launched.
struct Roles {
    judge: Option<String>,
    validate: Option<String>,
    implement: String,
    review: String,
}

/// The capability `activity_id` declares for the run that launches it (`unit.capability`). Which seat does a read is
/// the pack's choice, so an activity propose launches without a slice naming one must declare it.
fn activity_capability_of<'a>(guide: &'a Value, activity_id: &str) -> Option<&'a str> {
    guide
        .get("activities")
        .and_then(Value::as_array)?
        .iter()
        .find(|a| str_of(a, "id") == Some(activity_id))?
        .pointer("/unit/capability")
        .and_then(Value::as_str)
        .filter(|c| has_text(c))
}

/// Whether the guide demands a verify receipt for a milestone `activity_id` produces.
fn receipt_demanded(guide: &Value, activity_id: &str) -> bool {
    produced_by(guide, activity_id)
        .iter()
        .any(|milestone| is_delivery_milestone(guide, milestone))
}

/// Whether a writing slice must carry its own narrow `verify`: the guide demands a receipt for what the slice
/// produces and no head role runs it (a head's units are checked by what the project declares).
fn slices_need_verify(guide: &Value) -> bool {
    !run_by_role(guide)
        && activity_roles_of(guide)
            .iter()
            .filter(|(role, _)| *role == "implement")
            .flat_map(|(_, ids)| ids)
            .any(|id| receipt_demanded(guide, id))
}

/// The task-spec and role of the operation `activity_id` names. An operation the definition does not describe is
/// known by its own name, and a reviewed activity by the reviewer's role.
fn operation_of(guide: &Value, steps: &Value, activity_id: &str) -> (String, String) {
    let operation = guide
        .get("activities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|a| str_of(a, "id") == Some(activity_id))
        .and_then(|a| str_of(a, "operation"))
        .unwrap_or_default();
    let (step, id) = operation.split_once('/').unwrap_or(("", activity_id));
    let described = steps
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| str_of(s, "id") == Some(step))
        .flat_map(|s| s.get("operations").and_then(Value::as_array))
        .flatten()
        .find(|o| str_of(o, "id") == Some(id));
    let task_spec = described.and_then(|o| str_of(o, "taskSpec")).unwrap_or(id);
    let reviewed = activity_pattern_of(guide, activity_id).flatten().as_deref() == Some("reviewed");
    let role = described
        .and_then(|o| str_of(o, "role"))
        .unwrap_or(if reviewed { "reviewer" } else { "" });
    (task_spec.to_string(), role.to_string())
}

/// What a launched read-only activity is told, by the task-spec its operation names.
fn read_objective(task_spec: &str, plan: &str) -> (String, String) {
    match task_spec {
        "judge-ambiguity" => (
            "one machine pass over the request: clear or unclear".to_string(),
            format!("Judge whether the request is clear enough to plan from, for the plan at {plan}; name every decision still open."),
        ),
        "validate-plan" => (
            "a reviewed read-only pass over the plan against the code as it is".to_string(),
            format!("Validate the plan at {plan} against the code as it stands: say what the slices rest on and what would not hold."),
        ),
        other => (
            format!("a read-only pass: {other}"),
            format!("Do the task-spec {other} for the plan at {plan}: give what it asks for."),
        ),
    }
}

fn commands_for(
    proposal: &Map<String, Value>,
    ask: &SliceProposal<'_>,
    roles: &Roles,
    request: &str,
    base_commit: Option<&str>,
    inherit: Option<&Value>,
) -> Vec<Value> {
    let (guide, steps, plan) = (ask.guide, ask.steps, ask.plan);
    let worktree = proposal["worktree"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let branch = proposal["branch"].as_str().unwrap_or_default().to_string();
    let frame = &proposal["frame"];
    let slices: Vec<&Value> = proposal["slices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s.get("dispatch") == Some(&Value::Bool(true)))
        .collect();
    let mut commands = Vec::new();

    let mut worktree_argv = args(&["worktree", "create", &worktree, "--branch", &branch]);
    if let Some(base) = base_commit {
        worktree_argv.extend(args(&["--base", base]));
    }
    commands.push(command(
        "worktree",
        "one linked worktree and branch carry the whole case; slices run one after another in it",
        worktree_argv,
        Map::new(),
    ));
    let number = |key: &str| frame.get(key).map(Value::to_string).unwrap_or_default();
    let frame_flag = format!(
        "dispatches={},mutatingDispatches={},seatLaunchesPerDispatch={},rigorFloor={}",
        number("dispatches"),
        number("mutatingDispatches"),
        number("seatLaunchesPerDispatch"),
        frame["rigorFloor"].as_str().unwrap_or_default()
    );
    let floor = read_pass_rigor(frame["rigorFloor"].as_str().unwrap_or_default());
    let guide_id = str_of(guide, "id").unwrap_or_default();
    let mut start = args(&[
        "workflow",
        "start",
        guide_id,
        "--request",
        request,
        "--frame",
        &frame_flag,
    ]);
    if let Some(found) = inherit {
        start.extend(args(&[
            "--inherit",
            str_of(found, "fromCase").unwrap_or_default(),
        ]));
    }
    start.extend(args(&["--worktree", &worktree, "--json"]));
    let mut yields = Map::new();
    yields.insert("yields".into(), json!({ "caseId": "data.workflowRunId" }));
    commands.push(command(
        "start",
        "open the case inside the approved frame; the result's workflowRunId is the case id every later line names",
        start,
        yields,
    ));

    let mut run = |id: &str, purpose: &str, objective: &str, flags: Vec<String>| {
        let mut argv = args(&["run", objective, "--case", CASE_PLACEHOLDER]);
        argv.extend(flags);
        argv.push("--json".into());
        let mut extra = Map::new();
        extra.insert("caseSlots".into(), json!([3]));
        commands.push(command(id, purpose, argv, extra));
    };
    let plan_input: Vec<String> = plan.map(|p| args(&["--input", p])).unwrap_or_default();
    let shown_plan = plan.unwrap_or("the request");
    if inherit.is_none() {
        for (command_id, activity) in [("judge", &roles.judge), ("validate", &roles.validate)] {
            let Some(activity) = activity else { continue };
            let (task_spec, _) = operation_of(guide, steps, activity);
            let capability = activity_capability_of(guide, activity).unwrap_or_default();
            let pattern = activity_pattern_of(guide, activity)
                .flatten()
                .unwrap_or_default();
            let mut flags = args(&[
                "--activity",
                activity,
                "--capability",
                capability,
                "--rigor",
                &floor,
                "--pattern",
                &pattern,
            ]);
            flags.extend(plan_input.clone());
            let (purpose, objective) = read_objective(&task_spec, shown_plan);
            run(command_id, &purpose, &objective, flags);
        }
    }
    let implement_pattern = activity_pattern_of(guide, &roles.implement);
    let review_capability = activity_capability_of(guide, &roles.review).unwrap_or_default();
    for slice in &slices {
        let id = str_of(slice, "id").unwrap_or_default();
        let text = |key: &str| str_of(slice, key).unwrap_or_default().to_string();
        let mut inputs: Vec<String> = plan.map(|p| vec![p.to_string()]).unwrap_or_default();
        for input in strings(slice.get("inputs")) {
            if !inputs.contains(&input) {
                inputs.push(input);
            }
        }
        let input_flag = if inputs.is_empty() {
            Vec::new()
        } else {
            args(&["--input", &inputs.join(",")])
        };
        let writes = strings(slice.get("writes"));
        let final_writes = strings(slice.get("finalWrites"));
        let read_only = writes.is_empty();
        let (kind, rigor, pattern) = (text("kind"), text("rigor"), text("pattern"));
        if read_only {
            let activity = text("activity");
            let mut flags = args(&[
                "--activity",
                &activity,
                "--capability",
                &text("capability"),
                "--rigor",
                &rigor,
                "--pattern",
                &pattern,
                "--worktree",
                &worktree,
            ]);
            flags.extend(input_flag.clone());
            if activity == roles.review {
                flags.extend(args(&[
                    "--route",
                    "may-instead",
                    "--reason",
                    "the slice reads work and writes nothing",
                ]));
            }
            run(
                &format!("slice-{id}"),
                &format!("read-only slice \"{id}\""),
                &text("objective"),
                flags,
            );
        } else {
            let swap = implement_pattern
                .as_ref()
                .is_some_and(|p| p.as_deref() != Some(pattern.as_str()));
            let mut flags = args(&[
                "--activity",
                &roles.implement,
                "--capability",
                &text("capability"),
                "--rigor",
                &rigor,
                "--pattern",
                &pattern,
            ]);
            if swap {
                let why = if kind == "docs" {
                    "a document is written once and read by a reviewer afterwards"
                } else {
                    "the table names this pattern for the kind"
                };
                flags.extend(args(&[
                    "--reason",
                    &format!("{kind} slices are {pattern}: {why}"),
                ]));
            }
            flags.extend(args(&[
                "--writes",
                &final_writes.join(","),
                "--worktree",
                &worktree,
            ]));
            if !run_by_role(guide) {
                flags.extend(args(&["--verify", &text("verify")]));
            }
            flags.extend(input_flag.clone());
            run(
                &format!("slice-{id}"),
                &format!("writing slice \"{id}\" ({kind}, {rigor})"),
                &text("objective"),
                flags,
            );
        }
        let subject = if read_only {
            format!("the findings of read-only slice \"{id}\"")
        } else {
            format!("the change of slice \"{id}\" ({})", final_writes.join(", "))
        };
        let them = if read_only { "them" } else { "it" };
        let mut review = |rid: String, capability: &str, pattern: &str, why: String| {
            let flags = args(&[
                "--activity",
                &roles.review,
                "--route",
                "may-instead",
                "--reason",
                &why,
                "--capability",
                capability,
                "--pattern",
                pattern,
                "--rigor",
                &rigor,
                "--worktree",
                &worktree,
            ]);
            run(
                &rid,
                &why,
                &format!("Review {subject}: say what is wrong with {them}, or that nothing is."),
                flags,
            );
        };
        if slice.get("earlyReview") == Some(&Value::Bool(true)) {
            review(
                format!("early-review-{id}"),
                review_capability,
                "solo",
                format!("an early read of slice \"{id}\" before the rest is built on it"),
            );
        }
        if let Some(follow_up) = slice.get("followUp").filter(|f| !f.is_null()) {
            let why = if read_only {
                format!("the findings of slice \"{id}\" are read by a reviewer after it ran")
            } else {
                format!("{kind} slices are read by a reviewer after they are written")
            };
            review(
                format!("follow-up-{id}"),
                str_of(follow_up, "capability").unwrap_or_default(),
                str_of(follow_up, "pattern").unwrap_or_default(),
                why,
            );
        }
    }
    let mut tested: Vec<String> = Vec::new();
    for slice in slices
        .iter()
        .filter(|s| !strings(s.get("writes")).is_empty())
    {
        for path in strings(slice.get("finalWrites")) {
            if !tested.contains(&path) {
                tested.push(path);
            }
        }
    }
    if slices.iter().any(|s| !strings(s.get("writes")).is_empty()) {
        let mut extra = Map::new();
        extra.insert("caseSlots".into(), json!([2]));
        commands.push(command(
            "gate",
            "the runner, not a seat, runs the whole-worktree check and settles the integrated receipt",
            args(&["workflow", "gate", CASE_PLACEHOLDER, "--worktree", &worktree, "--writes", &tested.join(","), "--capability", "code:implement", "--json"]),
            extra,
        ));
    }
    commands
}

// ---- the owner's question, generated from the proposal ---------------------------------------------------------

fn question(
    id: &str,
    what: String,
    cause: String,
    options: &[(&str, String)],
    recommendation: &str,
    scope: String,
) -> Value {
    let options: Vec<Value> = options
        .iter()
        .map(|(label, cost)| json!({ "label": label, "cost": cost }))
        .collect();
    json!({ "id": id, "what": what, "cause": cause, "options": options, "recommendation": recommendation, "scope": scope })
}

/// The slice and the test count of each expansion that is a wide scan.
fn wide_scans(expansions: &Value) -> impl Iterator<Item = (&str, i64)> {
    expansions
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["wide"] == Value::Bool(true))
        .map(|e| {
            (
                str_of(e, "slice").unwrap_or_default(),
                e["count"].as_i64().unwrap_or_default(),
            )
        })
}

/// What the owner is told about the tests of a wide scan.
fn wide_note(count: i64) -> String {
    format!(
        "{count} file test gọi tới: quá {} file nên em không ghi chúng vào phạm vi; các test đó được chạy, không được sửa",
        validate::TEST_ADD_MAX
    )
}

fn questions_for(proposal: &Map<String, Value>) -> Vec<Value> {
    let mut questions = Vec::new();
    let plan = proposal["plan"]
        .as_str()
        .unwrap_or("yêu cầu này")
        .to_string();
    let refusals = proposal["refusals"].as_array().cloned().unwrap_or_default();
    if !refusals.is_empty() {
        let named: Vec<String> = refusals
            .iter()
            .map(|r| match str_of(r, "slice") {
                Some(slice) if !slice.is_empty() => {
                    format!("{} (mảnh {slice})", str_of(r, "code").unwrap_or_default())
                }
                _ => str_of(r, "code").unwrap_or_default().to_string(),
            })
            .collect();
        let causes: Vec<String> = refusals
            .iter()
            .map(|r| {
                let note = str_of(r, "ownerNote")
                    .filter(|n| !n.is_empty())
                    .map(|n| format!(" {n}"))
                    .unwrap_or_default();
                format!(
                    "{}: {}{note}",
                    str_of(r, "code").unwrap_or_default(),
                    str_of(r, "detail").unwrap_or_default()
                )
            })
            .collect();
        questions.push(question(
            "refusals",
            format!("Đề xuất cho {plan} bị từ chối vì {} lỗi, nên chưa có khung nào để anh duyệt: {}.", refusals.len(), named.join(", ")),
            causes.join(" | "),
            &[
                ("Sửa bản kê mảnh theo từng lỗi rồi đề xuất lại", "mất một vòng đề xuất, không tốn lượt chạy nào".into()),
                ("Bỏ mảnh bị từ chối khỏi case này", "phần việc đó phải làm riêng sau".into()),
            ],
            "Sửa bản kê rồi đề xuất lại: các lỗi đều là chỗ bản kê khác với repo thật, sửa rẻ hơn chạy sai.",
            "Chỉ áp cho bản kê này; chưa mở case, chưa tốn lượt nào.".into(),
        ));
        return questions;
    }
    let slices = proposal["slices"].as_array().cloned().unwrap_or_default();
    let owner_first = proposal["ownerFirst"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if !owner_first.is_empty() {
        let named: Vec<String> = slices
            .iter()
            .filter(|s| s.get("askOwnerFirst") == Some(&Value::Bool(true)))
            .map(|s| {
                format!(
                    "{} ({})",
                    str_of(s, "id").unwrap_or_default(),
                    strings(s.get("writes")).join(", ")
                )
            })
            .collect();
        let parked = proposal["parked"].as_array().cloned().unwrap_or_default();
        let parked_note = if parked.is_empty() {
            String::new()
        } else {
            let list: Vec<String> = parked
                .iter()
                .map(|p| {
                    format!(
                        "{} (chờ {})",
                        str_of(p, "slice").unwrap_or_default(),
                        str_of(p, "behind").unwrap_or_default()
                    )
                })
                .collect();
            format!(
                " Các mảnh phụ thuộc vào chúng cũng chưa chạy: {}.",
                list.join(", ")
            )
        };
        questions.push(question(
            "owner-first",
            format!("{} mảnh chạm dữ liệu, di trú hoặc thứ không đảo được, nên em không giao cho ghế nào chạy: {}.", named.len(), named.join("; ")),
            format!("Bảng loại mảnh xếp các đường này vào loại phải hỏi chủ trước (rigor critical), vì một lượt ghi sai ở đó không quay lại được.{parked_note}"),
            &[
                ("Anh tự làm, hoặc cho phép riêng từng mảnh sau khi đọc nội dung", "tốn thời gian của anh, nhưng không có gì chạy ngoài ý anh".into()),
                ("Bỏ các mảnh này khỏi case, xử lý thành việc riêng", "case xong sớm hơn, phần dữ liệu còn nguyên đó".into()),
                ("Đổi cách làm để không chạm các đường này", "phải sửa lại cách chia mảnh".into()),
            ],
            "Bỏ khỏi case này và xử lý riêng: case còn lại vẫn chạy được, mảnh không đảo được thì anh duyệt từng mảnh.",
            "Chỉ áp cho các mảnh này; không đổi khung của phần còn lại.".into(),
        ));
    }
    let dispatching: Vec<&Value> = slices
        .iter()
        .filter(|s| s.get("dispatch") == Some(&Value::Bool(true)))
        .collect();
    let frame = &proposal["frame"];
    if !frame.is_null() && !dispatching.is_empty() {
        let n = |v: &Value, key: &str| v.get(key).and_then(Value::as_i64).unwrap_or_default();
        let b = &proposal["breakdown"];
        let writing: Vec<&&Value> = dispatching
            .iter()
            .filter(|s| !strings(s.get("writes")).is_empty())
            .collect();
        let mut kinds: Vec<(String, usize)> = Vec::new();
        for slice in &writing {
            let kind = str_of(slice, "kind").unwrap_or("undefined").to_string();
            match kinds.iter_mut().find(|(k, _)| *k == kind) {
                Some(entry) => entry.1 += 1,
                None => kinds.push((kind, 1)),
            }
        }
        let kinds: Vec<String> = kinds.iter().map(|(k, c)| format!("{c} {k}")).collect();
        let kinds = kinds.join(", ");
        let mut notes = Vec::new();
        let raised: Vec<String> = dispatching
            .iter()
            .filter(|s| s.get("raised").is_some_and(|r| !r.is_null()))
            .map(|s| {
                format!(
                    "{} lên {} ({})",
                    str_of(s, "id").unwrap_or_default(),
                    s["raised"]["rigor"].as_str().unwrap_or_default(),
                    s["raised"]["reason"].as_str().unwrap_or_default()
                )
            })
            .collect();
        if !raised.is_empty() {
            notes.push(format!("Mảnh được nâng rigor: {}.", raised.join("; ")));
        }
        let added: Vec<String> = proposal["expansions"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|e| strings(e.get("add")))
            .collect();
        if !added.is_empty() {
            notes.push(format!(
                "Em thêm {} file test vào phạm vi ghi vì chúng gọi tới code các mảnh đổi: {}.",
                added.len(),
                added.join(", ")
            ));
        }
        for (slice, count) in wide_scans(&proposal["expansions"]) {
            notes.push(format!("Mảnh {slice} đổi code mà {}.", wide_note(count)));
        }
        if let Some(from) = proposal["inherit"].get("fromCase").and_then(Value::as_str) {
            notes.push(format!("Case này nối tiếp {from} (cùng kế hoạch, cùng commit gốc): bỏ lượt khoá quyết định và validate, vì case đó đã làm."));
        }
        let (dispatches, mutating, seats) = (
            n(frame, "dispatches"),
            n(frame, "mutatingDispatches"),
            n(frame, "seatLaunchesPerDispatch"),
        );
        let floor = frame["rigorFloor"].as_str().unwrap_or_default();
        let kinds_shown = if kinds.is_empty() {
            String::new()
        } else {
            format!(": {kinds}")
        };
        let mut intent = String::new();
        for (key, label) in [
            ("outcome", "Kết quả dự định"),
            ("nonGoals", "Ngoài phạm vi"),
        ] {
            let text = proposal.get("intent").and_then(|i| i.get(key));
            if let Some(text) = text.and_then(Value::as_str).filter(|t| has_text(t)) {
                intent.push_str(&format!(" {label}: {text}"));
            }
        }
        questions.push(question(
            "frame",
            format!(
                "{plan} được chia thành {} mảnh ({} mảnh ghi{kinds_shown}, {} mảnh chỉ đọc). Em cần anh duyệt khung chạy trước khi mở case: tối đa {dispatches} lượt, {mutating} lượt ghi, {seats} lần khởi động ghế mỗi lượt, rigor tối thiểu {floor}.{intent}",
                dispatching.len(),
                writing.len(),
                dispatching.len() - writing.len()
            ),
            format!(
                "Khung tính từ số mảnh, không đoán: {mutating} lượt ghi = {} mảnh ghi + {} lượt sửa (chỉ mảnh rigor high/critical) + {} dự phòng; lượt đọc = {} (validate, khoá quyết định, chẩn đoán, review, bước gate, dự phòng). Số lần khởi động ghế lấy từ pattern ở mảnh nặng nhất. {}",
                n(b, "writingSlices"),
                n(b, "fixes"),
                n(b, "spareWrites"),
                dispatches - mutating,
                notes.join(" ")
            )
            .trim()
            .to_string(),
            &[
                ("Duyệt khung như đề xuất", format!("tốn tối đa {dispatches} lượt ({mutating} lượt ghi); sắp vượt thì em dừng và hỏi lại")),
                ("Thu hẹp khung", "rẻ hơn, nhưng khung chỉ thu hẹp được sau khi duyệt: hết lượt giữa chừng thì phải mở case mới và hỏi lại".into()),
                ("Đổi cách chia mảnh", "mất một vòng đề xuất lại, không tốn lượt chạy nào".into()),
            ],
            "Duyệt khung như đề xuất: số đã được thử lại trên các vòng thật trước đó (không nhỏ hơn mức đã dùng, không quá 1,5 lần), và có lượt dự phòng để không phải hỏi lại giữa chừng.",
            format!(
                "Duyệt nghĩa là em được mở case và chạy {} mảnh này trong đúng khung trên, ghi trong worktree {}. Không bao gồm: merge (anh vẫn duyệt riêng), mở rộng khung, hay mảnh phải hỏi chủ trước.",
                dispatching.len(),
                proposal["worktree"].as_str().unwrap_or("null")
            ),
        ));
    }
    questions
}

fn render_question(q: &Value, index: usize, total: usize) -> String {
    let text = |key: &str| str_of(q, key).unwrap_or_default();
    let mut lines = vec![
        format!("Câu hỏi {}/{total}", index + 1),
        format!("1. Việc đang xảy ra: {}", text("what")),
        format!("2. Nguyên nhân: {}", text("cause")),
        "3. Các lựa chọn và chi phí:".to_string(),
    ];
    for (i, option) in q
        .get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let letter = char::from(b'a' + i as u8);
        lines.push(format!(
            "   {letter}) {} — chi phí: {}",
            str_of(option, "label").unwrap_or_default(),
            str_of(option, "cost").unwrap_or_default()
        ));
    }
    lines.push(format!("4. Em khuyến nghị: {}", text("recommendation")));
    lines.push(format!("5. Phạm vi của câu trả lời: {}", text("scope")));
    lines.join("\n")
}

/// The proposal as the text a person reads: the question or questions first, then what runs after a yes.
pub fn render_proposal_text(proposal: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    let questions = proposal["questions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if questions.is_empty() {
        out.push(proposal["summary"].as_str().unwrap_or_default().to_string());
    }
    for (i, q) in questions.iter().enumerate() {
        out.push(render_question(q, i, questions.len()));
        out.push(String::new());
    }
    let commands = proposal["commands"].as_array().cloned().unwrap_or_default();
    if !commands.is_empty() {
        out.push("Sau khi anh duyệt, chạy lần lượt (đặt CASE bằng data.workflowRunId trong kết quả của lệnh `workflow start`):".into());
        for c in &commands {
            out.push(format!("  {}", str_of(c, "line").unwrap_or_default()));
        }
    }
    format!("{}\n", out.join("\n").trim_end())
}

// ---- the proposal ------------------------------------------------------------------------------------------------

fn empty_proposal() -> Map<String, Value> {
    let Value::Object(map) = json!({
        "ok": false, "kind": "case", "plan": null, "guide": null, "request": null, "frame": null, "breakdown": null,
        "inherit": null, "slices": [], "order": [], "ownerFirst": [], "parked": [], "expansions": [], "refusals": [],
        "questions": [], "commands": [], "worktree": null, "branch": null, "summary": "",
    }) else {
        unreachable!()
    };
    map
}

fn refusal(code: &str, detail: String, slice: Option<&str>) -> Value {
    let mut out = Map::new();
    out.insert("code".into(), json!(code));
    if let Some(slice) = slice {
        out.insert("slice".into(), json!(slice));
    }
    out.insert("detail".into(), json!(detail));
    Value::Object(out)
}

fn whole_repo(path: &str) -> bool {
    let p = path.trim();
    let p = p.strip_suffix('/').unwrap_or(p);
    matches!(p, "." | "**" | ".*" | ".**" | "./*" | "./**")
}

const WHOLE_REPO_NOTE: &str = "Một mảnh không được ghi cả repo (\".\" hay \"**\"): hãy nêu từng thư mục. Nếu thật sự cần ghi cả repo thì đó là quyết định riêng của anh, không nằm trong đề xuất này.";

fn finish(mut proposal: Map<String, Value>) -> Value {
    let slices = proposal["slices"].as_array().cloned().unwrap_or_default();
    let refusals: Vec<Value> = proposal["refusals"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|mut r| {
            let slice = slices
                .iter()
                .find(|s| s.get("id").is_some() && s.get("id") == r.get("slice"));
            let mut named: Vec<String> = r
                .get("path")
                .and_then(Value::as_str)
                .map(|p| vec![p.to_string()])
                .unwrap_or_default();
            named.extend(slice.map(|s| strings(s.get("writes"))).unwrap_or_default());
            let code = str_of(&r, "code").unwrap_or_default();
            if named.iter().any(|p| whole_repo(p))
                && [
                    "write-path-forbidden",
                    "write-path-invalid",
                    "unresolved-scope",
                ]
                .contains(&code)
            {
                r["ownerNote"] = json!(WHOLE_REPO_NOTE);
            }
            r
        })
        .collect();
    let ok = refusals.is_empty();
    proposal.insert("refusals".into(), Value::Array(refusals));
    proposal.insert("ok".into(), json!(ok));
    if !ok {
        proposal.insert("frame".into(), Value::Null);
        proposal.insert("breakdown".into(), Value::Null);
        proposal.insert("commands".into(), json!([]));
    }
    if !ok || proposal["questions"].as_array().is_none_or(Vec::is_empty) {
        let questions = questions_for(&proposal);
        proposal.insert("questions".into(), Value::Array(questions));
    }
    Value::Object(proposal)
}

/// The slice list as the agent wrote it, checked: the refusals and the slices, each with `writes`, `dependsOn` and
/// `inputs` as lists.
/// Whether the guide is run by a head role. A head passes no shell command to its workers (the host would run it
/// outside the head's cage), so each unit is checked by the command the project declares for its capability.
fn run_by_role(guide: &Value) -> bool {
    guide.pointer("/runner/kind").and_then(Value::as_str) == Some("role")
}

fn check_manifest(
    manifest: &Value,
    repo: &dyn RepoReads,
    needs_verify: bool,
) -> (Vec<Value>, Vec<Value>) {
    let mut refusals = Vec::new();
    let Some(map) = manifest.as_object() else {
        refusals.push(refusal(
            "manifest-invalid",
            "the slice list must be a JSON object with \"slices\"".into(),
            None,
        ));
        return (refusals, Vec::new());
    };
    for key in map.keys() {
        if !MANIFEST_KEYS.contains(&key.as_str()) {
            refusals.push(refusal(
                "manifest-invalid",
                format!(
                    "unknown key \"{key}\" (allowed: {})",
                    MANIFEST_KEYS.join(", ")
                ),
                None,
            ));
        }
    }
    if map.contains_key("request") && !safe_text(map.get("request")) {
        refusals.push(refusal(
            "manifest-invalid",
            "\"request\" must be text that does not start with \"--\"".into(),
            None,
        ));
    }
    let Some(raws) = map
        .get("slices")
        .and_then(Value::as_array)
        .filter(|s| !s.is_empty())
    else {
        refusals.push(refusal(
            "manifest-invalid",
            "\"slices\" must be a non-empty list".into(),
            None,
        ));
        return (refusals, Vec::new());
    };
    let mut ids: Vec<String> = Vec::new();
    let mut slices: Vec<Value> = Vec::new();
    for (index, raw) in raws.iter().enumerate() {
        let place = if is_text(raw.get("id")) {
            raw["id"].as_str().unwrap_or_default().to_string()
        } else {
            format!("#{}", index + 1)
        };
        let Some(obj) = raw.as_object() else {
            refusals.push(refusal(
                "slice-invalid",
                format!("slice {place} must be an object"),
                Some(&place),
            ));
            continue;
        };
        let mut refuse = |code: &str, detail: String, slice: &str| {
            refusals.push(refusal(code, detail, Some(slice)))
        };
        for key in obj.keys() {
            if !SLICE_KEYS.contains(&key.as_str()) {
                refuse("slice-invalid", format!("unknown key \"{key}\""), &place);
            }
        }
        let id = str_of(raw, "id").unwrap_or_default().to_string();
        let id_ok = is_text(raw.get("id"))
            && id
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !id_ok {
            refuse(
                "slice-invalid",
                "id must be lowercase letters, digits and dashes".into(),
                &place,
            );
            continue;
        }
        if ids.contains(&id) {
            refuse(
                "slice-invalid",
                format!("id \"{id}\" appears twice"),
                &place,
            );
            continue;
        }
        ids.push(id.clone());
        if !safe_text(raw.get("objective")) {
            refuse("slice-invalid", "objective is required: what the slice does and the plan phase and decisions it rests on (text that does not start with \"--\")".into(), &id);
        }
        let writes = raw
            .get("writes")
            .filter(|w| !w.is_null())
            .cloned()
            .unwrap_or_else(|| json!([]));
        let writes_list = writes.as_array();
        if !writes_list.is_some_and(|w| {
            w.iter()
                .all(|p| is_text(Some(p)) && !p.as_str().unwrap_or_default().contains(','))
        }) {
            refuse(
                "slice-invalid",
                "\"writes\" must be a list of paths without commas (empty for a read-only slice)"
                    .into(),
                &id,
            );
        }
        if obj.contains_key("verify") && !safe_text(raw.get("verify")) {
            refuse(
                "slice-invalid",
                "\"verify\" must be a command that does not start with \"--\"".into(),
                &id,
            );
        }
        if needs_verify && writes_list.is_some_and(|w| !w.is_empty()) && !is_text(raw.get("verify")) {
            refuse("slice-verify-missing", "a writing slice needs a narrow pass/fail \"verify\" command: a reviewed run without one verifies nothing".into(), &id);
        }
        if obj.contains_key("dependsOn")
            && !raw["dependsOn"]
                .as_array()
                .is_some_and(|d| d.iter().all(|x| is_text(Some(x))))
        {
            refuse(
                "slice-invalid",
                "\"dependsOn\" must be a list of slice ids".into(),
                &id,
            );
        }
        if obj.contains_key("inputs")
            && !raw["inputs"].as_array().is_some_and(|d| {
                d.iter()
                    .all(|p| is_text(Some(p)) && !p.as_str().unwrap_or_default().contains(','))
            })
        {
            refuse(
                "slice-invalid",
                "\"inputs\" must be a list of repository paths without commas".into(),
                &id,
            );
        }
        for input in raw
            .get("inputs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if repo.stat(input) != Some(Stat::File) {
                refuse(
                    "input-missing",
                    format!("input \"{input}\" is not a file of this checkout"),
                    &id,
                );
            }
        }
        if obj.contains_key("earlyReview") && !raw["earlyReview"].is_boolean() {
            refuse(
                "slice-invalid",
                "\"earlyReview\" must be true or false".into(),
                &id,
            );
        }
        if obj.contains_key("followUp")
            && !(is_text(raw["followUp"].get("capability"))
                && is_text(raw["followUp"].get("pattern")))
        {
            refuse(
                "slice-invalid",
                "\"followUp\" needs a capability and a pattern".into(),
                &id,
            );
        }
        if writes_list.is_some_and(Vec::is_empty) {
            if obj.contains_key("raise") {
                refuse(
                    "slice-invalid",
                    "a read-only slice has no paths to raise a rigor from; give it \"rigor\""
                        .into(),
                    &id,
                );
            }
            if obj.contains_key("rigor")
                && !raw["rigor"]
                    .as_str()
                    .is_some_and(|r| RIGOR_ORDER.contains(&r))
            {
                refuse(
                    "slice-invalid",
                    format!("\"rigor\" must be one of {}", RIGOR_ORDER.join(", ")),
                    &id,
                );
            }
            for key in ["capability", "pattern"] {
                if obj.contains_key(key) && !is_text(raw.get(key)) {
                    refuse("slice-invalid", format!("\"{key}\" must be text"), &id);
                }
            }
        } else if obj.contains_key("capability")
            || obj.contains_key("pattern")
            || obj.contains_key("rigor")
        {
            refuse("slice-invalid", "a writing slice takes its capability, pattern and rigor from the table; raise it with \"raise\" and a reason".into(), &id);
        }
        let mut slice = obj.clone();
        slice.insert(
            "writes".into(),
            if writes.is_array() {
                writes.clone()
            } else {
                json!([])
            },
        );
        let texts = |key: &str| -> Value {
            Value::Array(
                raw.get(key)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|v| is_text(Some(v)))
                    .cloned()
                    .collect(),
            )
        };
        slice.insert("dependsOn".into(), texts("dependsOn"));
        slice.insert("inputs".into(), texts("inputs"));
        slices.push(Value::Object(slice));
    }
    for slice in &slices {
        let id = str_of(slice, "id").unwrap_or_default();
        for dep in strings(slice.get("dependsOn")) {
            if !ids.contains(&dep) {
                refusals.push(refusal(
                    "slice-invalid",
                    format!("depends on \"{dep}\", which is not a slice"),
                    Some(id),
                ));
            }
        }
    }
    (refusals, slices)
}

/// What a proposal from a plan's slices is asked about.
pub struct SliceProposal<'a> {
    /// `{ request?, slices: [{ id, objective, writes, verify, dependsOn?, raise?, followUp?, earlyReview?, inputs?,
    /// capability?, pattern?, rigor?, activity? }] }`
    pub manifest: &'a Value,
    /// The plan file, a repository path.
    pub plan: Option<&'a str>,
    /// The guide the case runs, with its `id`.
    pub guide: &'a Value,
    /// The `steps` of the guide's definition, whose operations name the task-spec and role of each activity.
    pub steps: &'a Value,
    pub worktree: Option<&'a str>,
    pub branch: Option<&'a str>,
    /// A slice table given instead of the guide domain's own.
    pub table: Option<&'a SliceTable>,
}

fn add_refusals(proposal: &mut Map<String, Value>, more: impl IntoIterator<Item = Value>) {
    if let Some(list) = proposal.get_mut("refusals").and_then(Value::as_array_mut) {
        list.extend(more);
    }
}

fn refusal_count(proposal: &Map<String, Value>) -> usize {
    proposal["refusals"].as_array().map_or(0, Vec::len)
}

/// Propose how a list of slices is run as one case. `ok` is false when anything was refused, and then the proposal
/// holds no frame and no commands. A failure of the catalog or the checks is a refusal in the proposal; `Err` is a
/// programming error of the caller.
pub fn propose_from_slices(
    ask: &SliceProposal<'_>,
    catalog: &PatternCatalog<'_>,
    ports: &dyn ProposePorts,
) -> Result<Value, Refused> {
    let guide = ask.guide;
    let guide_id = str_of(guide, "id").unwrap_or_default();
    let mut proposal = empty_proposal();
    proposal.insert("plan".into(), json!(ask.plan));
    proposal.insert("guide".into(), json!({ "id": guide_id }));
    let repo = ports.repo();
    let mut refusals: Vec<Value> = Vec::new();
    for (name, value) in [("worktree", ask.worktree), ("branch", ask.branch)] {
        if value.is_some_and(|v| !(has_text(v) && argument_safe(v))) {
            refusals.push(refusal(
                "option-invalid",
                format!("{name} must be text that does not start with \"--\""),
                None,
            ));
        }
    }
    if let Some(plan) = ask.plan {
        if repo.stat(plan) != Some(Stat::File) {
            refusals.push(refusal(
                "plan-missing",
                format!("the plan \"{plan}\" is not a file of this checkout"),
                None,
            ));
        } else {
            match ports.plan_contract(plan) {
                PlanContract::Unchecked => {}
                PlanContract::Kept(intent) => {
                    if !intent.is_null() {
                        proposal.insert("intent".into(), intent);
                    }
                }
                PlanContract::Broken(rules) => refusals.push(refusal(
                    "plan-contract-broken",
                    format!(
                        "the plan \"{plan}\" breaks its contract: {}",
                        rules.join("; ")
                    ),
                    None,
                )),
            }
        }
    }
    let (manifest_refusals, checked) = check_manifest(ask.manifest, repo, slices_need_verify(guide));
    refusals.extend(manifest_refusals);
    let mut roles: Vec<Option<String>> = Vec::new();
    for (role, activities) in activity_roles_of(guide) {
        roles.push(activities.first().cloned());
        if activities.is_empty() && !matches!(role, "judge" | "validate") {
            refusals.push(refusal(
                "guide-activity-missing",
                format!(
                    "guide \"{guide_id}\" declares no {role} activity, which the commands need"
                ),
                None,
            ));
        }
        if activities.len() > 1 {
            refusals.push(refusal(
                "guide-activity-ambiguous",
                format!("guide \"{guide_id}\" declares more than one {role} activity ({}), so the commands cannot tell which to launch", activities.join(", ")),
                None,
            ));
        }
    }
    for (i, id) in roles.iter().enumerate() {
        // judge, validate, review; the implement activity takes its capability from the slice table.
        if i == 2 {
            continue;
        }
        if let Some(id) = id {
            if activity_capability_of(guide, id).is_none() {
                refusals.push(refusal(
                    "guide-capability-missing",
                    format!("guide \"{guide_id}\" activity \"{id}\" declares no unit.capability, which its run needs"),
                    None,
                ));
            }
        }
    }
    let owned_table;
    let table = match ask.table {
        Some(table) => Some(table),
        None => match ports.slice_table(guide_id.split('/').next().unwrap_or_default()) {
            Ok(table) => {
                owned_table = table;
                Some(&owned_table)
            }
            Err(e) => {
                refusals.push(refusal(&e.code, e.message, None));
                None
            }
        },
    };
    add_refusals(&mut proposal, refusals);
    let (Some(table), 0) = (table, refusal_count(&proposal)) else {
        return Ok(finish(proposal));
    };
    let role = |i: usize| roles[i].clone().unwrap_or_default();
    let roles = Roles {
        judge: roles[0].clone(),
        validate: roles[1].clone(),
        implement: role(2),
        review: role(3),
    };

    let request = match ask.manifest.get("request").and_then(Value::as_str) {
        Some(request) => request.to_string(),
        None => match ask.plan {
            Some(plan) => format!("Deliver the plan at {plan}."),
            None => "Deliver the slices listed in the proposal.".to_string(),
        },
    };
    // Slices in an order that respects `dependsOn`, the list's own order otherwise; a cycle is refused.
    let ordered: Vec<Value> = {
        let (ordered, stuck) = dependency_order(&checked);
        if stuck.is_empty() {
            ordered.into_iter().cloned().collect()
        } else {
            let names: Vec<String> = stuck
                .iter()
                .map(|s| format!("\"{}\"", str_of(s, "id").unwrap_or_default()))
                .collect();
            add_refusals(
                &mut proposal,
                [refusal(
                    "slice-cycle",
                    format!("slices {} wait on each other", names.join(", ")),
                    None,
                )],
            );
            checked.clone()
        }
    };

    let list_files = |scope: &str| repo.list_files(scope);
    let mut classified: Vec<Map<String, Value>> = Vec::new();
    let mut classify_refusals = Vec::new();
    for slice in &ordered {
        let mut out = slice.as_object().cloned().unwrap_or_default();
        let writes = strings(slice.get("writes"));
        let or = |key: &str, default: &str| {
            slice
                .get(key)
                .filter(|v| !v.is_null())
                .cloned()
                .unwrap_or_else(|| json!(default))
        };
        if writes.is_empty() {
            out.insert("kind".into(), json!("read-only"));
            out.insert("ruleId".into(), Value::Null);
            out.insert(
                "capability".into(),
                or(
                    "capability",
                    activity_capability_of(guide, &roles.review).unwrap_or_default(),
                ),
            );
            out.insert("pattern".into(), or("pattern", "solo"));
            out.insert("rigor".into(), or("rigor", "standard"));
            out.insert("tableRigor".into(), or("rigor", "standard"));
            out.insert("raised".into(), Value::Null);
            out.insert(
                "followUp".into(),
                slice
                    .get("followUp")
                    .cloned()
                    .filter(|f| !f.is_null())
                    .unwrap_or(Value::Null),
            );
            out.insert("askOwnerFirst".into(), json!(false));
            out.insert("dispatch".into(), json!(true));
            out.insert("unresolvedScopes".into(), json!([]));
            out.insert("activity".into(), or("activity", &roles.review));
            classified.push(out);
            continue;
        }
        match classify_slice(&writes, slice.get("raise"), Some(&list_files), table) {
            Ok(Value::Object(judged)) => {
                let follow_up = slice
                    .get("followUp")
                    .filter(|f| !f.is_null())
                    .cloned()
                    .unwrap_or_else(|| judged["followUp"].clone());
                out.extend(judged);
                out.insert("followUp".into(), follow_up);
                out.insert("activity".into(), json!(roles.implement));
                classified.push(out);
            }
            Ok(_) => unreachable!("a classification is an object"),
            Err(e) => classify_refusals.push(refusal(
                &e.code,
                e.message,
                Some(str_of(slice, "id").unwrap_or_default()),
            )),
        }
    }
    add_refusals(&mut proposal, classify_refusals);
    if refusal_count(&proposal) > 0 {
        let slices: Vec<Value> = ordered
            .iter()
            .map(|s| {
                let mut s = s.clone();
                s["dispatch"] = json!(false);
                s
            })
            .collect();
        proposal.insert("slices".into(), Value::Array(slices));
        return Ok(finish(proposal));
    }
    for slice in &mut classified {
        let writes = slice["writes"].clone();
        slice.insert("finalWrites".into(), writes);
    }
    let id = |s: &Map<String, Value>| {
        s.get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let owner_first: Vec<String> = classified
        .iter()
        .filter(|s| s.get("askOwnerFirst") == Some(&Value::Bool(true)))
        .map(id)
        .collect();
    // A slice that waits on one the owner must decide first cannot run before that answer, so it is parked behind it
    // (transitively) rather than offered as runnable work whose prerequisite has not happened.
    let mut parked: Vec<(String, String)> = Vec::new();
    for slice in &mut classified {
        let parked_behind = |dep: &String| {
            parked
                .iter()
                .find(|(id, _)| id == dep)
                .map(|(_, b)| b.clone())
        };
        let behind = strings(slice.get("dependsOn"))
            .into_iter()
            .find(|dep| owner_first.contains(dep) || parked_behind(dep).is_some());
        if let Some(behind) = behind {
            if slice.get("askOwnerFirst") != Some(&Value::Bool(true)) {
                let root = if owner_first.contains(&behind) {
                    behind
                } else {
                    parked_behind(&behind).unwrap_or_default()
                };
                slice.insert("dispatch".into(), json!(false));
                slice.insert("parkedBehind".into(), json!(root));
                parked.push((id(slice), root));
            }
        }
    }
    proposal.insert(
        "order".into(),
        json!(classified.iter().map(id).collect::<Vec<_>>()),
    );
    proposal.insert("request".into(), json!(request));
    proposal.insert("ownerFirst".into(), json!(owner_first));
    proposal.insert(
        "parked".into(),
        Value::Array(
            parked
                .iter()
                .map(|(s, b)| json!({ "slice": s, "behind": b }))
                .collect(),
        ),
    );

    let dispatching: Vec<&Map<String, Value>> = classified
        .iter()
        .filter(|s| s.get("dispatch") == Some(&Value::Bool(true)))
        .collect();
    let base_commit = ports.head_commit();
    let found = ports.find_inherit(guide, &request, base_commit.as_deref());
    // The read-only activities are dropped together, so a case is continued only when it reached what all of
    // them produce, and there is something to drop.
    let read_passes: Vec<&str> = [&roles.judge, &roles.validate]
        .into_iter()
        .flatten()
        .flat_map(|id| produced_by(guide, id))
        .collect();
    let inherit = found.filter(|_| !read_passes.is_empty()).filter(|f| {
        read_passes.iter().all(|m| {
            f.get("milestones")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .any(|reached| str_of(reached, "milestone") == Some(*m))
        })
    });
    proposal.insert(
        "inherit".into(),
        match &inherit {
            Some(f) => json!({
                "fromCase": f.get("fromCase"),
                "milestones": f["milestones"].as_array().into_iter().flatten().map(|m| m.get("milestone").cloned().unwrap_or(Value::Null)).collect::<Vec<_>>(),
            }),
            None => Value::Null,
        },
    );

    if !dispatching.is_empty() {
        let frame_slices: Vec<Value> = dispatching
            .iter()
            .map(|s| {
                json!({
                    "id": s.get("id"), "writes": s.get("writes"), "pattern": s.get("pattern"), "rigor": s.get("rigor"),
                    "kind": s.get("kind"), "capability": s.get("capability"),
                    "earlyReview": s.get("earlyReview") == Some(&Value::Bool(true)),
                    "followUp": s.get("followUp").cloned().unwrap_or(Value::Null),
                })
            })
            .collect();
        let floor = dispatching
            .iter()
            .fold("critical".to_string(), |lowest, s| {
                let rigor = s.get("rigor").and_then(Value::as_str);
                if rank(rigor) < rank(Some(&lowest)) {
                    rigor.unwrap_or("undefined").to_string()
                } else {
                    lowest
                }
            });
        let pass_rigor = read_pass_rigor(&floor);
        let mut passes = Vec::new();
        if inherit.is_none() {
            for id in [&roles.judge, &roles.validate].into_iter().flatten() {
                passes.push(json!({ "id": id, "pattern": activity_pattern_of(guide, id).flatten(), "rigor": pass_rigor }));
            }
        }
        for s in &dispatching {
            if let Some(follow_up) = s.get("followUp").filter(|f| !f.is_null()) {
                passes.push(json!({ "id": format!("follow-up-{}", id(s)), "pattern": follow_up.get("pattern"), "rigor": s.get("rigor") }));
            }
        }
        let defaults = guide.get("frameDefaults").cloned().unwrap_or(Value::Null);
        match propose_frame(
            &frame_slices,
            catalog,
            &defaults,
            inherit.is_some(),
            &passes,
        ) {
            Ok(sized) => {
                proposal.insert("frame".into(), sized["frame"].clone());
                proposal.insert("breakdown".into(), sized["breakdown"].clone());
            }
            Err(e) => add_refusals(&mut proposal, [refusal(&e.code, e.message, None)]),
        }
    }

    // The proposal is compared with the repository before anyone is asked: a frame sized on slices that do not match
    // what is there is a guess.
    let checked_slices: Vec<Value> = classified
        .iter()
        .map(|s| {
            json!({
                "id": s.get("id"), "writes": s.get("writes"), "rigor": s.get("rigor"), "capability": s.get("capability"),
                "followUp": s.get("followUp"), "askOwnerFirst": s.get("askOwnerFirst"), "unresolvedScopes": s.get("unresolvedScopes"),
            })
        })
        .collect();
    let writing = dispatching
        .iter()
        .any(|s| !strings(s.get("writes")).is_empty());
    let floor = proposal["frame"]
        .get("rigorFloor")
        .and_then(Value::as_str)
        .map(str::to_string);
    let verdict = validate_proposal(&checked_slices, floor.as_deref(), repo, &|c| {
        ports.unserved(c)
    })?;
    add_refusals(
        &mut proposal,
        verdict["refusals"].as_array().cloned().unwrap_or_default(),
    );
    proposal.insert("expansions".into(), verdict["expansions"].clone());
    for slice in &mut classified {
        let sid = id(slice);
        if let Some(grown) = verdict["expansions"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|e| str_of(e, "slice") == Some(sid.as_str()))
        {
            let mut writes = strings(slice.get("writes"));
            writes.extend(strings(grown.get("add")));
            slice.insert("finalWrites".into(), json!(writes));
        }
    }
    let gate = fgos_execution::seat_resolver::capability_verify_of(
        catalog.runner_config,
        Some("code:implement"),
    );
    let declared = gate.is_some_and(|v| match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        _ => true,
    });
    if writing && !declared {
        add_refusals(&mut proposal, [refusal("gate-command-missing", "the whole-worktree gate runs the command declared as capabilities.code:implement.verify: declare it".into(), None)]);
    }
    let slug = match ask.plan {
        Some(plan) => plan_case_slug(plan),
        None => slug_of(&request, "case"),
    };
    proposal.insert(
        "worktree".into(),
        json!(ask
            .worktree
            .map_or_else(|| format!("../{slug}-worktree"), str::to_string)),
    );
    proposal.insert(
        "branch".into(),
        json!(ask
            .branch
            .map_or_else(|| format!("case/{slug}"), str::to_string)),
    );
    proposal.insert(
        "slices".into(),
        Value::Array(classified.into_iter().map(Value::Object).collect()),
    );
    if refusal_count(&proposal) > 0 || proposal["frame"].is_null() {
        if refusal_count(&proposal) == 0 {
            proposal.insert(
                "summary".into(),
                json!("Mọi mảnh đều phải hỏi chủ trước: không có gì để chạy."),
            );
        }
        return Ok(finish(proposal));
    }
    let commands = commands_for(
        &proposal,
        ask,
        &roles,
        &request,
        base_commit.as_deref(),
        inherit.as_ref(),
    );
    proposal.insert("commands".into(), Value::Array(commands));
    Ok(finish(proposal))
}

/// Size a request that comes without a plan, from the paths it names, and say what to do next: shape the plan first
/// (nothing named), one `fgos run` (a few paths, none risky), or write the slice list (anything bigger). The
/// thresholds are the slice table's `request` section.
pub fn propose_from_request(
    request: &str,
    writes: &[String],
    verify: Option<&str>,
    guide: Option<&Value>,
    worktree: Option<&str>,
    table: &SliceTable,
    ports: &dyn ProposePorts,
) -> Result<Value, Refused> {
    let mut proposal = empty_proposal();
    proposal.insert("kind".into(), json!("shape-plan-first"));
    proposal.insert("request".into(), json!(request));
    let refused = |mut proposal: Map<String, Value>, code: &str, detail: &str| {
        add_refusals(&mut proposal, [refusal(code, detail.to_string(), None)]);
        Ok(finish(proposal))
    };
    if worktree.is_some_and(|w| !(has_text(w) && argument_safe(w))) {
        return refused(
            proposal,
            "option-invalid",
            "worktree must be text that does not start with \"--\"",
        );
    }
    if !(has_text(request) && argument_safe(request)) {
        return refused(
            proposal,
            "request-invalid",
            "the request must be text that does not start with \"--\"",
        );
    }
    let (max_paths, max_rigor) = (
        table.single_run_max_paths,
        table.single_run_max_rigor.clone(),
    );
    let answered = |mut proposal: Map<String, Value>, question: Value| {
        proposal.insert("ok".into(), json!(true));
        proposal.insert("questions".into(), json!([question]));
        Ok(finish(proposal))
    };
    if writes.is_empty() {
        proposal.insert(
            "summary".into(),
            json!("Yêu cầu chưa nêu đường nào sẽ đổi, nên chưa đủ để chia mảnh."),
        );
        let q = question(
            "size",
            "Yêu cầu này chưa nêu file hay thư mục nào sẽ đổi, nên em chưa thể chia mảnh hay tính khung.".into(),
            format!("Bảng loại mảnh chỉ coi là việc nhỏ khi yêu cầu nêu từ 1 đến {max_paths} đường cụ thể."),
            &[
                ("Lập kế hoạch trước (shape-plan) rồi đề xuất lại từ kế hoạch", "một lượt đọc, không ghi gì".into()),
                ("Anh nêu đường cần đổi để em đề xuất lại", "không tốn lượt chạy nào".into()),
            ],
            "Lập kế hoạch trước: việc chưa rõ phạm vi thì chia mảnh sẽ là đoán.",
            "Chỉ áp cho yêu cầu này; chưa mở case.".into(),
        );
        return answered(proposal, q);
    }
    if writes.iter().any(|w| !has_text(w) || w.contains(',')) {
        return refused(
            proposal,
            "request-invalid",
            "the paths must be non-empty and contain no commas",
        );
    }
    let repo = ports.repo();
    let list_files = |scope: &str| repo.list_files(scope);
    let judged = match classify_slice(writes, None, Some(&list_files), table) {
        Ok(judged) => judged,
        Err(e) => return refused(proposal, &e.code, &e.message),
    };
    let text = |key: &str| str_of(&judged, key).unwrap_or_default().to_string();
    let ask_first = judged["askOwnerFirst"] == Value::Bool(true);
    let slice = json!({
        "id": "request", "writes": writes, "rigor": judged["rigor"], "capability": judged["capability"],
        "followUp": judged["followUp"], "askOwnerFirst": ask_first, "unresolvedScopes": judged["unresolvedScopes"],
    });
    let verdict = validate_proposal(&[slice], None, repo, &|c| ports.unserved(c))?;
    add_refusals(
        &mut proposal,
        verdict["refusals"].as_array().cloned().unwrap_or_default(),
    );
    proposal.insert("expansions".into(), verdict["expansions"].clone());
    if refusal_count(&proposal) > 0 {
        return Ok(finish(proposal));
    }
    let (kind, rigor) = (text("kind"), text("rigor"));
    let single = !ask_first
        && writes.len() as u64 <= max_paths
        && rank(Some(&rigor)) <= rank(Some(&max_rigor));
    if !single {
        proposal.insert("kind".into(), json!("manifest-needed"));
        proposal.insert(
            "ownerFirst".into(),
            if ask_first {
                json!(["request"])
            } else {
                json!([])
            },
        );
        proposal.insert(
            "summary".into(),
            json!("Việc này lớn hoặc rủi ro hơn một lượt chạy: cần bản kê các mảnh."),
        );
        let q = question(
            "size",
            format!(
                "Yêu cầu nêu {} đường, xếp loại {kind} với rigor {rigor}{}; quá một lượt chạy đơn.",
                writes.len(),
                if ask_first { " và phải hỏi chủ trước" } else { "" }
            ),
            format!("Một lượt chạy đơn chỉ dành cho tối đa {max_paths} đường và rigor không quá {max_rigor}."),
            &[
                ("Viết bản kê các mảnh (slices) rồi đề xuất bằng --slices", "một lượt chia mảnh của agent, không ghi gì".into()),
                ("Thu nhỏ yêu cầu về một việc đơn", "phần còn lại làm sau".into()),
            ],
            if ask_first { "Tách phần chạm dữ liệu ra hỏi riêng, phần còn lại chia mảnh." } else { "Viết bản kê các mảnh: khung được tính từ các mảnh thay vì đoán." },
            "Chỉ áp cho yêu cầu này; chưa mở case.".into(),
        );
        return answered(proposal, q);
    }
    // With no guide to read, nothing says the run needs no check of its own.
    let role_run = guide.is_some_and(run_by_role);
    let needs_verify = guide.is_none_or(slices_need_verify);
    let verify = verify.filter(|v| !role_run && has_text(v) && argument_safe(v));
    if needs_verify && verify.is_none() {
        return refused(
            proposal,
            "slice-verify-missing",
            "a single run that writes needs a narrow pass/fail --verify command",
        );
    }
    let added: Vec<String> = verdict["expansions"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| strings(e.get("add")))
        .collect();
    let mut final_writes = writes.to_vec();
    final_writes.extend(added.iter().cloned());
    let slug = slug_of(request, "case");
    let worktree = worktree.map_or_else(|| format!("../{slug}-worktree"), str::to_string);
    let branch = format!("case/{slug}");
    let (capability, pattern) = (text("capability"), text("pattern"));
    proposal.insert("kind".into(), json!("single-run"));
    proposal.insert("worktree".into(), json!(worktree));
    proposal.insert("branch".into(), json!(branch));
    let mut slice = json!({
        "id": "request", "objective": request, "writes": writes, "finalWrites": final_writes, "kind": kind,
        "ruleId": judged["ruleId"], "capability": judged["capability"], "pattern": judged["pattern"], "rigor": rigor, "dispatch": true,
    });
    let mut run_argv = args(&[
        "run",
        request,
        "--capability",
        &capability,
        "--rigor",
        &rigor,
        "--pattern",
        &pattern,
        "--writes",
        &final_writes.join(","),
        "--worktree",
        &worktree,
    ]);
    if let Some(verify) = verify {
        slice["verify"] = json!(verify);
        run_argv.extend(args(&["--verify", verify]));
    }
    run_argv.push("--json".into());
    let checked_by = if role_run {
        "lệnh kiểm dự án khai cho capability này (unitVerify, không có thì verify)"
    } else {
        "lệnh anh đưa"
    };
    proposal.insert("slices".into(), json!([slice]));
    proposal.insert(
        "commands".into(),
        json!([
            command(
                "worktree",
                "a writing run needs a linked worktree",
                args(&["worktree", "create", &worktree, "--branch", &branch]),
                Map::new()
            ),
            command(
                "run",
                if role_run {
                    "one reviewed run, checked by the command the project declares"
                } else {
                    "one reviewed run, verified by the command given"
                },
                run_argv,
                Map::new(),
            ),
        ]),
    );
    proposal.insert(
        "summary".into(),
        json!("Việc nhỏ: một lượt `fgos run` là đủ."),
    );
    let mut added_note = if added.is_empty() {
        String::new()
    } else {
        format!("em thêm {} file test gọi tới code đổi; ", added.len())
    };
    for (_, count) in wide_scans(&verdict["expansions"]) {
        added_note.push_str(&format!("code đổi mà {}; ", wide_note(count)));
    }
    let q = question(
        "size",
        format!("Yêu cầu nêu {} đường ({kind}, rigor {rigor}), nhỏ đủ để chạy bằng một lượt `fgos run` mà không cần mở case.", writes.len()),
        format!("Bảng loại mảnh cho phép một lượt chạy đơn tới {max_paths} đường và rigor tới {max_rigor}; {added_note}lượt chạy được kiểm bằng {checked_by}."),
        &[
            ("Chạy một lượt đơn như dưới đây", format!("1 lượt ghi với {pattern}, rigor {rigor}; không có khung case nên không có lượt dự phòng")),
            ("Mở case đầy đủ", "khung có lượt dự phòng và gate, nhưng tốn thêm lượt đọc".into()),
        ],
        "Chạy một lượt đơn: việc nhỏ không đáng khung case.",
        "Chỉ áp cho lượt chạy này; sai thì chạy lại là một lượt mới.".into(),
    );
    answered(proposal, q)
}

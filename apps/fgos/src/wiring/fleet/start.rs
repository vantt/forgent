//! The two session commands: the argv of each, and the facts a remote start is judged on, asked of the same doors
//! `session start` and the automatic start use.

use crate::wiring::{allocator, head_relay, supervision};
use fgos_fleet_coordination::judge::{BoundTask, PlanStatus, StartFacts, START};
use std::collections::BTreeMap;
use std::path::Path;

const STOP: &str = "session-host.stop";

/// The `session` sub-verb of a command operation.
pub(super) fn session_verb(op: &str) -> Option<&'static str> {
    match op {
        START => Some("start"),
        STOP => Some("stop"),
        _ => None,
    }
}

/// Built from the named fields only; `judge::admit` has checked their shapes.
pub(super) fn argv(verb: &str, args: &BTreeMap<String, String>) -> Vec<String> {
    let field = |name: &str| args.get(name).cloned().unwrap_or_default();
    [
        "session".to_owned(),
        verb.to_owned(),
        field("persona"),
        "--name".to_owned(),
        field("name"),
        "--json".to_owned(),
    ]
    .into()
}

/// Whether a hold bars a new head on `address`; `None` when the holds cannot be read.
fn held(main: &Path, address: &str, role: &str) -> Option<bool> {
    match allocator::holds::machine_start(main, address, role) {
        None => Some(false),
        Some(why) if why.starts_with("held-holds-unreadable") => None,
        Some(_) => Some(true),
    }
}

/// The status of the plan `dir` as admission reads it.
fn status_of(main: &Path, dir: &str) -> Option<PlanStatus> {
    let (plans, _, _) = supervision::plans_and_work(main).ok()?;
    match plans.iter().find(|plan| plan.dir == dir)?.status.as_str() {
        "draft" => Some(PlanStatus::Draft),
        "ready" => Some(PlanStatus::Ready),
        "running" => Some(PlanStatus::Running),
        "done" | "withdrawn" => Some(PlanStatus::Done),
        _ => None,
    }
}

/// The facts of a start of `persona`-`name` in the checkout `main`, read now.
pub(super) fn facts(main: &Path, args: &BTreeMap<String, String>) -> StartFacts {
    let mut facts = StartFacts::default();
    let (Some(persona), Some(name)) = (args.get("persona"), args.get("name")) else {
        return facts;
    };
    if !matches!(persona.as_str(), "lead" | "planner" | "shaper") {
        return facts;
    }
    let role = format!("head:{persona}-{name}");
    // The resolver `session start` binds the head with.
    let Ok(task) = head_relay::task_of_head(main, persona, name) else {
        return facts;
    };
    // A start that carries no task still asks the holds on the whole machine and on every head.
    let Some(task) = task else {
        facts.held = held(main, "discussion:none", &role);
        return facts;
    };
    let kind = if task.kind == "plan" {
        "plan"
    } else {
        "discussion"
    };
    facts.held = held(main, &format!("{kind}:{}", task.dir), &role);
    if task.kind != "plan" {
        facts.bound_task = Some(BoundTask::Other);
        return facts;
    }
    facts.bound_task = Some(BoundTask::Plan);
    facts.plan_status = status_of(main, &task.dir);
    let approved = matches!(
        facts.plan_status,
        Some(PlanStatus::Ready | PlanStatus::Running)
    );
    if persona == "lead" && approved {
        facts.auto_start_admitted = supervision::lead_start_admitted(main, &task.dir, &role);
    }
    facts
}

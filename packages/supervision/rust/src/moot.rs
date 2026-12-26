//! Open events the machine can prove ask nobody for anything, closed by the keeper with the reason.
//! Every rule reads a fact of its own; a fact that cannot be read closes nothing.
use crate::{
    discussion_source::{discussion_dir, named_by_plan, topic_of_dir},
    portfolio::Plan,
    queue::{QueueError, RaisedEvent},
    wake::Drain,
};
use std::collections::BTreeMap;

/// One Unit run as its records say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRun {
    /// The unit's own id: the same for a later run of the same work.
    pub unit: String,
    pub capability: String,
    /// The plan directory name the run served, when its record names one.
    pub plan: Option<String>,
    /// The workflow case and activity the run served, when its record names them.
    pub workflow: Option<(String, String)>,
    /// The run settled with a result (`pass` or `findings`).
    pub settled_with_result: bool,
}

pub trait Facts {
    /// The project routes `kind` somewhere of its own (`notify`, `start-review`): the keeper leaves it to that route.
    fn routed(&self, kind: &str) -> bool;
    /// The question was acknowledged or withdrawn by its asker.
    fn question_closed(&self, id: &str) -> bool;
    fn coach_live(&self) -> bool;
    /// A coach head was placed at or after the instant `ts`.
    fn coach_started_since(&self, ts: &str) -> bool;
    /// The trunk's plans; `None` when they cannot be read.
    fn plans(&self) -> Option<&[Plan]>;
    /// The discussion directories whose topic is `topic`.
    fn discussion_dirs(&self, topic: &str) -> Vec<String>;
    /// A planner head for `item` (a plan directory, discussion directory or backlog row) is live here.
    fn planner_live(&self, item: &str) -> bool;
    /// The Unit run `run` is an attempt of; `None` for a run of no Unit or an unreadable record.
    fn unit_run(&self, run: &str) -> Option<UnitRun>;
    /// The Unit runs started after the one `run` is an attempt of that settled with a result.
    fn later_results(&self, run: &str) -> Vec<UnitRun>;
}

/// Closes the open events that ask nobody to do anything any more, each recorded as `keeper-moot:<reason>`.
/// Answers how many it closed.
pub fn close_moot(queue: &dyn Drain, facts: &dyn Facts) -> Result<usize, QueueError> {
    let mut moot: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for event in queue.unhandled()? {
        if facts.routed(&event.kind) {
            continue;
        }
        if let Some(reason) = reason(&event, facts) {
            moot.entry(reason).or_default().push(event.id);
        }
    }
    let mut closed = 0;
    for (reason, ids) in moot {
        closed += queue.mark_handled(&ids, &format!("keeper-moot:{reason}"))?;
    }
    Ok(closed)
}

/// Why nothing is left to do about `event`; `None` leaves it for the supervisor.
fn reason(event: &RaisedEvent, facts: &dyn Facts) -> Option<&'static str> {
    let subject = event.subject.as_str();
    match event.kind.as_str() {
        "question-answered" => facts.question_closed(subject).then_some("question-closed"),
        "coach-due" if facts.coach_live() => Some("coach-live"),
        "coach-due" => facts.coach_started_since(&event.ts).then_some("coach-ran"),
        // A report of an hour that is over: nothing changes its commits.
        "main-notes-outrun-code" => Some("past-hour"),
        "discussion-settled" => discussion_taken(subject, facts),
        "plan-drafted" => draft_taken(subject, facts),
        "session-no-result" => result_not_missing(subject, facts),
        _ => None,
    }
}

/// A settled discussion is taken care of once a plan names it or its planner is live.
fn discussion_taken(subject: &str, facts: &dyn Facts) -> Option<&'static str> {
    let kept: Vec<Plan> = facts
        .plans()?
        .iter()
        .filter(|p| p.status != "withdrawn")
        .cloned()
        .collect();
    if named_by_plan(subject, &kept) {
        return Some("plan-names-discussion");
    }
    facts
        .discussion_dirs(topic_of_dir(subject))
        .iter()
        .any(|dir| facts.planner_live(dir))
        .then_some("planner-live")
}

/// A drafted plan is taken care of once it left `draft` or a planner for it is live.
fn draft_taken(subject: &str, facts: &dyn Facts) -> Option<&'static str> {
    let dir = subject.strip_prefix("plans/").unwrap_or(subject);
    let plan = facts.plans()?.iter().find(|p| p.dir == dir)?;
    if plan.status != "draft" {
        return Some("plan-left-draft");
    }
    // A planner is named for the plan, or for the discussion or backlog row the plan came from.
    std::iter::once(plan.dir.as_str())
        .chain(
            plan.source
                .iter()
                .map(|s| discussion_dir(s).unwrap_or(s.as_str())),
        )
        .any(|item| facts.planner_live(item))
        .then_some("planner-live")
}

/// A run without a result asks nothing once its Unit has one anyway, its plan is done, or a later run of the
/// same work settled with a result.
fn result_not_missing(run: &str, facts: &dyn Facts) -> Option<&'static str> {
    let unit = facts.unit_run(run)?;
    if unit.settled_with_result {
        return Some("unit-has-result");
    }
    if let Some(dir) = &unit.plan {
        if facts
            .plans()
            .is_some_and(|plans| plans.iter().any(|p| p.dir == *dir && p.status == "done"))
        {
            return Some("plan-done");
        }
    }
    facts
        .later_results(run)
        .iter()
        .any(|later| {
            later.settled_with_result
                && later.unit == unit.unit
                && later.capability == unit.capability
                && later.plan == unit.plan
                && later.workflow == unit.workflow
        })
        .then_some("replaced-by-later-run")
}

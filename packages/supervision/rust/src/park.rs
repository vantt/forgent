//! Parked waits that are over, judged from recorded facts alone: a parked phase whose `lifts` names only questions,
//! plans and backlog rows raises one [`PARK_LIFTED_KIND`] event once all of them are over.
pub use fgos_work_item::model::lifts::{lift_conditions, Lift};

use crate::{
    portfolio::Plan,
    queue::{event_id, QueueError, Raised, RaisedEvent},
    wake::Drain,
};

/// The event kind of a parked phase whose wait is over.
pub const PARK_LIFTED_KIND: &str = "park-lifted";

/// What the host knows about the things a phase waits on. A source that cannot tell answers `false`.
pub trait LiftFacts {
    /// The owner question was answered, acknowledged or took its default.
    fn question_answered(&self, id: &str) -> bool;
    /// The backlog row is `done`.
    fn row_done(&self, id: &str) -> bool;
}

/// A parked phase whose every condition is met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lifted {
    /// `plan:<dir>#phase-<id>`.
    pub address: String,
    pub lifts: String,
    /// The plan's recorded lead role.
    pub lead: Option<String>,
}

/// The parked phases of the running plans among `plans` whose wait is over. A plan counts as done by its own status
/// in `plans`, which the record decides.
pub fn lifted_phases(plans: &[Plan], facts: &dyn LiftFacts) -> Vec<Lifted> {
    let met = |lift: &Lift| match lift {
        Lift::Question(id) => facts.question_answered(id),
        Lift::Row(id) => facts.row_done(id),
        Lift::Plan(dir) => plans.iter().any(|p| p.dir == *dir && p.status == "done"),
    };
    let mut lifted = Vec::new();
    for plan in plans.iter().filter(|p| p.status == "running") {
        for phase in plan.phases.iter().filter(|p| p.status == "parked") {
            let Some(parked) = &phase.parked else {
                continue;
            };
            if lift_conditions(&parked.lifts).is_some_and(|c| c.iter().all(met)) {
                lifted.push(Lifted {
                    address: format!("plan:{}#phase-{}", plan.dir, phase.id),
                    lifts: parked.lifts.clone(),
                    lead: plan.lead.clone(),
                });
            }
        }
    }
    lifted
}

/// Raises each lifted wait once per who has to act, and wakes exactly that one: the plan's live lead is mailed by
/// `mail` and the event closed at once, so no supervisor wake rides on it; with no live lead (or a mail that failed)
/// the event stays open for the supervisor. `ts` is the instant of this pass.
pub fn wake_lifted(
    lifted: &[Lifted],
    queue: &dyn Drain,
    live: &dyn Fn(&str) -> bool,
    mail: &dyn Fn(&str, &str) -> bool,
    ts: &str,
) -> Result<(), QueueError> {
    for wait in lifted {
        let lead = wait.lead.as_deref().filter(|role| live(role));
        let actor = lead.unwrap_or("supervisor");
        let id = event_id(
            PARK_LIFTED_KIND,
            &wait.address,
            &format!("{}|{actor}", wait.lifts),
        );
        let reason = format!(
            "what {} waited on is over ({}); read the outcome, then set the phase ready or park it again",
            wait.address, wait.lifts
        );
        let event = RaisedEvent {
            id: id.clone(),
            kind: PARK_LIFTED_KIND.to_owned(),
            subject: wait.address.clone(),
            ts: ts.to_owned(),
            reason: reason.clone(),
            next_command: format!("fgos backlog show {}", wait.address),
        };
        if queue.raise(vec![event])? != [Raised::New] {
            continue;
        }
        if lead.is_some_and(|role| mail(role, &format!("keeper: {reason}."))) {
            queue.mark_handled(&[id], "keeper-park")?;
        }
    }
    Ok(())
}

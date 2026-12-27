//! The owner reminders of the pull (ds-ipvis4jkpc D18, D19 "remind, not override"): pure conditions turned into
//! `owner-notice` queue events, one per condition, each with a stable id so the queue raises it once. The pull never
//! edits the goal list and never waits on an answer: it goes on with the goal-less slot. The supervisor asks the owner
//! from each notice (`fgos questions ask`, with the notice's subject as the question's `ref`, five-part form), skipping
//! a ref with an open question.

use crate::allocator::{Decisions, Reason};
use crate::ledger::Body;
use fgos_work_item::model::view::View;
use fgos_work_item::query::{goal_scope, goals};

use crate::pull_order::{is_open, Pull};
use crate::queue::RaisedEvent;

/// The kind of every reminder event.
pub const OWNER_NOTICE: &str = "owner-notice";
/// The kind of a jump report, and of the first sight of a waiting flow-blocker: recorded, closed by the watcher.
pub const PULL_JUMP: &str = "pull-jump";
/// The ref of the goal-list question: the list is no item, so it takes a fixed name under `work:`.
pub const GOAL_LIST_REF: &str = "work:goal-list#pull-goal-list";

/// The goal-list limits, from `supervisor.goalListMinActive` and `supervisor.goalListReviewDays`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoalLimits {
    pub min_active: usize,
    pub review_days: u64,
}

/// One reminder: the question's ref, what to tell the owner, and the key its event id is derived from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub subject: String,
    pub reason: String,
    pub key: String,
}

impl Notice {
    /// The queue event: its id comes from the kind, the subject and the key, never the time, so a condition still
    /// true on a later wake is the same event and the queue does not raise it twice.
    pub fn event(&self, ts: &str) -> RaisedEvent {
        RaisedEvent {
            id: crate::queue::event_id(OWNER_NOTICE, &self.subject, &self.key),
            kind: OWNER_NOTICE.to_owned(),
            subject: self.subject.clone(),
            ts: ts.to_owned(),
            reason: self.reason.clone(),
            next_command: "fgos questions ask".to_owned(),
        }
    }
}

/// The reports of one allocator decision on the items that go ahead of the goal order (D19): a `pull-jump` event for
/// each one listed now, and one for each held only for want of room, whose items are answered too, so that one that
/// waits past a run is told to the owner.
pub fn decision_jumps(
    order: &Pull,
    decisions: &Decisions,
    now: &str,
) -> (Vec<RaisedEvent>, Vec<String>) {
    let why = |item: &str| order.get(item).map(|o| &o.bucket).filter(|w| w.is_jump());
    let mut reports = Vec::new();
    for body in &decisions.bodies {
        let Body::Assigned(assigned) = body else {
            continue;
        };
        let item = &assigned.phase.item;
        if let Some(why) = why(item) {
            let text = format!(
                "{} listed for {} ahead of the goal order: {}",
                assigned.phase.artifact,
                assigned.machine,
                why.detail()
            );
            reports.push(jump_event(item, why.code(), &text, now));
        }
    }
    let mut waiting = Vec::new();
    for held in &decisions.held {
        let room = matches!(
            held.reason,
            Reason::NoRoom | Reason::PinnedFull | Reason::PlannerCap
        );
        if let Some(why) = why(&held.item).filter(|_| room && !waiting.contains(&held.item)) {
            let text = format!(
                "{} {} waits for room: {}",
                held.item,
                why.detail(),
                held.reason.code()
            );
            reports.push(jump_event(&held.item, "waiting", &text, now));
            waiting.push(held.item.clone());
        }
    }
    (reports, waiting)
}

/// A jump report or a waiting mark (`key` names which), as a closed-by-the-watcher event on `work:<item>`.
pub fn jump_event(item: &str, key: &str, reason: &str, ts: &str) -> RaisedEvent {
    let subject = format!("work:{item}");
    RaisedEvent {
        id: crate::queue::event_id(PULL_JUMP, &subject, key),
        kind: PULL_JUMP.to_owned(),
        subject,
        ts: ts.to_owned(),
        reason: reason.to_owned(),
        next_command: String::new(),
    }
}

/// Days from the civil date `date` (`YYYY-MM-DD`, or a timestamp it prefixes) to `now`; `None` when unreadable.
fn days_since(date: &str, now: &str) -> Option<u64> {
    let day =
        |text: &str| fgos_identity::text::iso_utc_secs(&format!("{}T00:00:00Z", text.get(..10)?));
    Some(day(now)?.saturating_sub(day(date)?) / 86_400)
}

/// The goal-list conditions (ds-3in4yb5thk D5): fewer active goals than the limit, an active goal whose `reviewed`
/// date is missing or older than the review period, or active goals none of which has an open item left. One
/// notice for all of them, keyed by the conditions, so a new condition is a new question and a lasting one is not.
fn goal_list(view: &View, now: &str, limits: &GoalLimits) -> Option<Notice> {
    let active: Vec<_> = goals(view).into_iter().filter(|g| g.active).collect();
    let mut found: Vec<String> = Vec::new();
    if active.len() < limits.min_active {
        found.push(format!(
            "below-n: {} active goal(s), at least {} wanted",
            active.len(),
            limits.min_active
        ));
    }
    let stale: Vec<&str> = active
        .iter()
        .filter(|g| {
            g.reviewed
                .as_deref()
                .and_then(|r| days_since(r, now))
                .is_none_or(|days| days > limits.review_days)
        })
        .map(|g| g.id.as_str())
        .collect();
    if !stale.is_empty() {
        found.push(format!(
            "review-expired: {} (older than {} days)",
            stale.join(","),
            limits.review_days
        ));
    }
    let drained = !active.is_empty()
        && active.iter().all(|g| {
            goal_scope(view, &g.id)
                .iter()
                .all(|id| !view.items.get(id).is_some_and(is_open))
        });
    if drained {
        found.push("drained: no active goal has an open item".to_owned());
    }
    if found.is_empty() {
        return None;
    }
    let codes: Vec<&str> = found
        .iter()
        .map(|f| f.split(':').next().unwrap_or_default())
        .collect();
    Some(Notice {
        subject: GOAL_LIST_REF.to_owned(),
        reason: format!(
            "the goal list needs the owner: {}; the pull goes on through the goal-less slot",
            found.join("; ")
        ),
        key: format!("goal-list:{}", codes.join(",")),
    })
}

/// Every reminder this pull calls for: the goal list (D18); a P0 pulled while a flow-blocker waits; a goal order that
/// puts an item before what it depends on; and each flow-blocker `waiting` across wakes (D19).
pub fn notices(
    view: &View,
    pull: &Pull,
    now: &str,
    limits: &GoalLimits,
    waiting: &[String],
) -> Vec<Notice> {
    let mut out: Vec<Notice> = goal_list(view, now, limits).into_iter().collect();
    for (p0, blocker) in &pull.p0_over_flow_blockers {
        out.push(Notice {
            subject: format!("work:{p0}#pull-p0-over-flow-blocker"),
            reason: format!(
                "the P0 {p0} is pulled while the flow-blocker {blocker} waits behind it"
            ),
            key: blocker.clone(),
        });
    }
    for (item, dependency) in &pull.order_fights_graph {
        out.push(Notice {
            subject: format!("work:{item}#pull-order-fights-graph"),
            reason: format!(
                "the goal order puts {item} before {dependency}, which it depends on and which is not ahead of it"
            ),
            key: dependency.clone(),
        });
    }
    for item in waiting {
        out.push(Notice {
            subject: format!("work:{item}#pull-flow-blocker-waiting"),
            reason: format!("the flow-blocker {item} has waited for room across wakes"),
            key: "waiting".to_owned(),
        });
    }
    out
}

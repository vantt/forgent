//! The pull order (ds-ipvis4jkpc D19, D20): the one order in which the supervisor admits `ready` plans and prepares
//! committed items. Pure over the work-item view and computed at pull time; nothing here is stored and there is no
//! numeric score (ds-3in4yb5thk D4). The keys, in order:
//!
//! 1. owner P0, each with its open `dependsOn` closure placed just before it;
//! 2. flow-blockers, derived from the graph: an open item that a `ready` or running plan's item waits on, or that an
//!    open incident names; ties by how much blocked work it frees (`top_unblock`);
//! 3. one slot for the oldest goal-less item (ds-3in4yb5thk D6);
//! 4. the owner's goal order (active goals by `goalRank`), inside a goal unblockers first (`what_if` count);
//! 5. the rest by `created`, then id.
//!
//! Only open items whose `ceiling` reaches the stage being pulled for are pulled (D14): no ceiling, no pull.

use std::collections::{BTreeMap, BTreeSet};

use fgos_work_item::model::item::Item;
use fgos_work_item::model::view::View;
use fgos_work_item::model::vocabulary::vocabulary;
use fgos_work_item::query::{goals, top_unblock, what_if};

use crate::discussion_source::discussion_dir;
use crate::portfolio::{admission_hold, Plan, Verdict};

/// The root stage admission pulls for: a plan runs only under an item whose ceiling reaches it.
pub const EXECUTE: &str = "execute";
/// The root stage preparation pulls for.
pub const PLAN: &str = "plan";

/// What the pull reads besides the view.
#[derive(Debug, Clone, Copy)]
pub struct PullFacts<'a> {
    /// A full UTC timestamp, for `what_if`.
    pub now: &'a str,
    /// The items of `ready` and running plans: what they wait on is a flow-blocker.
    pub flow_targets: &'a [String],
    /// The items open incidents on the supervision queue name.
    pub incidents: &'a [String],
}

/// Why an item stands where it does in the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    P0,
    /// An open item the P0 `of` waits on.
    P0Dependency {
        of: String,
    },
    /// What it blocks: the waiting items, and `incident` when an open incident names it.
    FlowBlocker {
        blocks: Vec<String>,
    },
    GoalLessSlot,
    Goal {
        goal: String,
        rank: usize,
    },
    TieBreak,
}

impl Why {
    pub fn code(&self) -> &'static str {
        match self {
            Why::P0 => "p0",
            Why::P0Dependency { .. } => "p0-dependency",
            Why::FlowBlocker { .. } => "flow-blocker",
            Why::GoalLessSlot => "goal-less-slot",
            Why::Goal { .. } => "goal",
            Why::TieBreak => "tie-break",
        }
    }

    /// A jump ahead of the owner's goal order: decided and reported, never asked (D19).
    pub fn is_jump(&self) -> bool {
        matches!(
            self,
            Why::P0 | Why::P0Dependency { .. } | Why::FlowBlocker { .. }
        )
    }

    /// One line for a report: the code and what it names.
    pub fn detail(&self) -> String {
        match self {
            Why::P0Dependency { of } => format!("p0-dependency of {of}"),
            Why::FlowBlocker { blocks } => format!("flow-blocker of {}", blocks.join(",")),
            Why::Goal { goal, rank } => format!("goal {goal} (rank {rank})"),
            other => other.code().to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pulled {
    pub item: String,
    pub why: Why,
}

/// The order, and the facts the owner reminders are raised from (none raised here).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pull {
    pub pulled: Vec<Pulled>,
    /// `(p0, flow-blocker)`: a P0 placed while a flow-blocker waits behind it.
    pub p0_over_flow_blockers: Vec<(String, String)>,
    /// `(item, dependency)`: the goal order puts `item` before an open item it depends on.
    pub order_fights_graph: Vec<(String, String)>,
}

impl Pull {
    /// The position of `item` in the order, `None` when it is not pulled.
    pub fn position(&self, item: &str) -> Option<usize> {
        self.pulled.iter().position(|p| p.item == item)
    }

    pub fn why(&self, item: &str) -> Option<&Why> {
        self.pulled.iter().find(|p| p.item == item).map(|p| &p.why)
    }
}

/// Whether the item is still open: not done, delivered or won't-fix.
pub fn is_open(item: &Item) -> bool {
    !matches!(
        vocabulary().category(&item.status).as_str(),
        "completed" | "canceled"
    )
}

/// Whether the item's `ceiling` reaches `stage` (inclusive). No ceiling, or a word the vocabulary does not hold,
/// reaches nothing.
pub fn reaches(item: &Item, stage: &str) -> bool {
    let vocab = vocabulary();
    match (
        item.ceiling.as_deref().and_then(|c| vocab.stage_index(c)),
        vocab.stage_index(stage),
    ) {
        (Some(ceiling), Some(stage)) => ceiling >= stage,
        _ => false,
    }
}

/// The open items `id` waits on, deepest first (a dependency before what depends on it), each once.
fn open_closure(view: &View, id: &str) -> Vec<String> {
    fn visit(view: &View, id: &str, seen: &mut BTreeSet<String>, out: &mut Vec<String>) {
        let Some(item) = view.items.get(id) else {
            return;
        };
        let mut deps: Vec<&String> = item.links.depends_on.iter().collect();
        deps.sort();
        for dep in deps {
            if view.items.get(dep).is_some_and(is_open) && seen.insert(dep.clone()) {
                visit(view, dep, seen, out);
                out.push(dep.clone());
            }
        }
    }
    let mut seen = BTreeSet::from([id.to_owned()]);
    let mut out = Vec::new();
    visit(view, id, &mut seen, &mut out);
    out
}

/// The order of the view's open items that reach `stage`.
pub fn pull_order(view: &View, facts: &PullFacts, stage: &str) -> Pull {
    let pullable = |item: &Item| is_open(item) && item.work_type != "goal" && reaches(item, stage);
    let by_age =
        |ids: &mut Vec<&Item>| ids.sort_by(|a, b| (&a.created, &a.id).cmp(&(&b.created, &b.id)));
    let mut eligible: Vec<&Item> = view.items.values().filter(|i| pullable(i)).collect();
    by_age(&mut eligible);

    let mut pull = Pull::default();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let place = |pull: &mut Pull, taken: &mut BTreeSet<String>, id: &str, why: Why| {
        if view.items.get(id).is_some_and(pullable) && taken.insert(id.to_owned()) {
            pull.pulled.push(Pulled {
                item: id.to_owned(),
                why,
            });
        }
    };

    // 1. Owner P0, its dependencies inherited just before it.
    let p0s: Vec<&Item> = eligible
        .iter()
        .copied()
        .filter(|i| i.priority == "P0")
        .collect();
    for p0 in &p0s {
        for dep in open_closure(view, &p0.id) {
            place(
                &mut pull,
                &mut taken,
                &dep,
                Why::P0Dependency { of: p0.id.clone() },
            );
        }
        place(&mut pull, &mut taken, &p0.id, Why::P0);
    }

    // 2. Flow-blockers: what running, landing or ready work waits on, and what an open incident names.
    let mut blocks: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for target in facts.flow_targets {
        for dep in open_closure(view, target) {
            blocks.entry(dep).or_default().push(target.clone());
        }
    }
    for named in facts.incidents {
        if view.items.get(named).is_some_and(is_open) {
            blocks
                .entry(named.clone())
                .or_default()
                .push("incident".to_owned());
        }
    }
    let mut blockers: Vec<&Item> = blocks
        .keys()
        .filter_map(|id| view.items.get(id))
        .filter(|i| pullable(i))
        .collect();
    if !blockers.is_empty() {
        let freed: BTreeMap<String, usize> = top_unblock(view, None, view.items.len())
            .into_iter()
            .enumerate()
            .map(|(rank, pick)| (pick.id, rank))
            .collect();
        blockers.sort_by(|a, b| {
            let rank = |i: &Item| freed.get(&i.id).copied().unwrap_or(usize::MAX);
            (rank(a), &a.created, &a.id).cmp(&(rank(b), &b.created, &b.id))
        });
    }
    let blocker_ids: Vec<String> = blockers.iter().map(|i| i.id.clone()).collect();
    for item in blockers {
        let mut on = blocks[&item.id].clone();
        on.sort();
        on.dedup();
        place(
            &mut pull,
            &mut taken,
            &item.id,
            Why::FlowBlocker { blocks: on },
        );
    }
    for p0 in &p0s {
        for blocker in &blocker_ids {
            if pull
                .why(blocker)
                .is_some_and(|w| matches!(w, Why::FlowBlocker { .. }))
            {
                pull.p0_over_flow_blockers
                    .push((p0.id.clone(), blocker.clone()));
            }
        }
    }

    // 3. One slot for the oldest goal-less item; 4. the owner's goal order.
    let active: Vec<String> = goals(view)
        .into_iter()
        .filter(|g| g.active)
        .map(|g| g.id)
        .collect();
    let goal_less = |i: &Item| i.goal.as_ref().is_none_or(|g| !active.contains(g));
    if let Some(oldest) = eligible
        .iter()
        .find(|i| goal_less(i) && !taken.contains(&i.id))
    {
        place(&mut pull, &mut taken, &oldest.id, Why::GoalLessSlot);
    }
    for (n, goal) in active.iter().enumerate() {
        let mut members: Vec<(usize, &Item)> = eligible
            .iter()
            .filter(|i| i.goal.as_deref() == Some(goal.as_str()) && !taken.contains(&i.id))
            .map(|i| (what_if(view, facts.now, &i.id).len(), *i))
            .collect();
        members.sort_by(|(fa, a), (fb, b)| {
            (std::cmp::Reverse(*fa), &a.created, &a.id).cmp(&(
                std::cmp::Reverse(*fb),
                &b.created,
                &b.id,
            ))
        });
        let start = pull.pulled.len();
        for (_, item) in members {
            place(
                &mut pull,
                &mut taken,
                &item.id,
                Why::Goal {
                    goal: goal.clone(),
                    rank: n + 1,
                },
            );
        }
        for at in start..pull.pulled.len() {
            let item = &pull.pulled[at].item;
            for dep in &view.items[item].links.depends_on {
                let ahead = pull.position(dep).is_some_and(|p| p < at);
                if view.items.get(dep).is_some_and(is_open) && !ahead {
                    pull.order_fights_graph.push((item.clone(), dep.clone()));
                }
            }
        }
    }

    // 5. The rest, by age.
    for item in &eligible {
        place(&mut pull, &mut taken, &item.id, Why::TieBreak);
    }
    pull
}

/// What admission and preparation read of the work-item record, once per wake.
#[derive(Debug, Clone, Default)]
pub struct Work {
    pub view: View,
    /// The `source` entries of each discussion directory, read by the host from its `DISCUSSION.md`.
    pub discussions: BTreeMap<String, Vec<String>>,
    /// Each discussion directory's status on the work-item record (`open`, `settled`, ...).
    pub discussion_status: BTreeMap<String, String>,
    /// A full UTC timestamp.
    pub now: String,
}

/// The open items a plan answers (D17): the items its `source` names directly or through a discussion it names;
/// when none of those is open, the open items whose own `source` names the plan. Goal items are containers, never
/// answers.
pub fn plan_items<'a>(plan: &Plan, work: &'a Work) -> Vec<&'a Item> {
    let open = |id: &str| {
        work.view
            .items
            .get(id)
            .filter(|i| is_open(i) && i.work_type != "goal")
    };
    let mut found: Vec<&Item> = Vec::new();
    let push = |item: &'a Item, found: &mut Vec<&'a Item>| {
        if !found.iter().any(|f| f.id == item.id) {
            found.push(item);
        }
    };
    for entry in &plan.source {
        if let Some(item) = open(entry) {
            push(item, &mut found);
        } else if let Some(ids) = discussion_dir(entry).and_then(|d| work.discussions.get(d)) {
            for item in ids.iter().filter_map(|id| open(id)) {
                push(item, &mut found);
            }
        }
    }
    if found.is_empty() {
        let names = [
            plan.dir.clone(),
            format!("plan:{}", plan.dir),
            format!("plans/{}", plan.dir),
            format!("plans/{}/plan.md", plan.dir),
        ];
        for item in work.view.items.values() {
            if item.links.source.iter().any(|s| names.contains(s)) {
                if let Some(item) = open(&item.id) {
                    push(item, &mut found);
                }
            }
        }
    }
    found
}

/// Plans a supervisor may start now, in input order: status `ready`, a commitment that reaches `execute` (`work`)
/// and no admission hold under `verdict`. Overlaps are advice only.
pub fn admissible<'a>(
    plans: &'a [Plan],
    done_dirs: &[String],
    machine: &str,
    verdict: &Verdict,
    work: &Work,
) -> Vec<&'a Plan> {
    plans
        .iter()
        .filter(|p| {
            p.status == "ready"
                && commitment_hold(p, work).is_none()
                && admission_hold(p, done_dirs, machine, verdict).is_none()
        })
        .collect()
}

/// Why admission holds a normal ready plan on its commitment (D14, D17): `held-no-ceiling` when no open item answers
/// it or none carries a ceiling, `held-ceiling:<stage>` when the ceiling stops before `execute`. A `lane: fast` plan
/// is the owner's own call through the fast-lane door and is never held here.
pub fn commitment_hold(plan: &Plan, work: &Work) -> Option<String> {
    if plan.is_fast() {
        return None;
    }
    let items = plan_items(plan, work);
    if items.iter().any(|i| reaches(i, EXECUTE)) {
        return None;
    }
    Some(match items.iter().find_map(|i| i.ceiling.as_deref()) {
        Some(ceiling) => format!("held-ceiling:{ceiling}"),
        None => "held-no-ceiling".to_owned(),
    })
}

/// The item a plan stands for in the order: of the items it answers, the earliest pulled.
pub fn plan_item(plan: &Plan, work: &Work, pull: &Pull) -> Option<String> {
    plan_items(plan, work)
        .into_iter()
        .filter_map(|i| pull.position(&i.id).map(|at| (at, i.id.clone())))
        .min()
        .map(|(_, id)| id)
}

/// The items `ready` and running plans answer: what they wait on is a flow-blocker.
pub fn flow_targets(plans: &[Plan], work: &Work) -> Vec<String> {
    let mut targets: Vec<String> = plans
        .iter()
        .filter(|p| p.status == "ready" || p.status == "running")
        .flat_map(|p| plan_items(p, work).into_iter().map(|i| i.id.clone()))
        .collect();
    targets.sort();
    targets.dedup();
    targets
}

/// Admission order (D20): `lane: fast` plans first (their own reserve), then each plan at its item's place in the
/// pull, then `created`, then directory. A plan no pulled item answers comes last.
pub fn admission_order(plans: &mut [Plan], work: &Work, pull: &Pull) {
    let key = |p: &Plan| {
        let at = plan_item(p, work, pull)
            .and_then(|i| pull.position(&i))
            .unwrap_or(usize::MAX);
        (!p.is_fast(), at, p.created.clone(), p.dir.clone())
    };
    plans.sort_by_cached_key(key);
}

/// One record the preparation pull feeds the workflow seam with (D16): `key` names the record (a discussion directory,
/// or the bare item's id), `artifact` and `status` are what the seam routes on, `item` is the pulled item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub key: String,
    pub artifact: &'static str,
    pub status: String,
    pub item: String,
    pub why: Why,
}

/// The preparation pull (D16), in the order of `pull` (computed at stage `plan`): every pulled item no `draft`,
/// `ready` or running plan answers, at its latest artifact. A settled discussion naming it that no plan names yet goes
/// to its planner, an open one to its shaper; an item no discussion names is a bare item at `item:init`. A discussion
/// in any other state (paused) holds its items. Each discussion is fed once, at its first pulled item.
pub fn preparation(plans: &[Plan], work: &Work, pull: &Pull) -> Vec<Prepared> {
    let answered: BTreeSet<String> = plans
        .iter()
        .filter(|p| matches!(p.status.as_str(), "draft" | "ready" | "running"))
        .flat_map(|p| plan_items(p, work).into_iter().map(|i| i.id.clone()))
        .collect();
    let mut fed: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for pulled in &pull.pulled {
        if answered.contains(&pulled.item) {
            continue;
        }
        let naming: Vec<&String> = work
            .discussions
            .iter()
            .filter(|(_, ids)| ids.contains(&pulled.item))
            .map(|(dir, _)| dir)
            .collect();
        let status = |dir: &str| work.discussion_status.get(dir).map(String::as_str);
        let next = if naming.is_empty() {
            Some((pulled.item.clone(), "item", "init"))
        } else if let Some(dir) = naming.iter().find(|d| {
            status(d) == Some("settled") && !crate::discussion_source::named_by_plan(d, plans)
        }) {
            Some(((*dir).clone(), "discussion", "settled"))
        } else {
            naming
                .iter()
                .find(|d| status(d) == Some("open"))
                .map(|dir| ((*dir).clone(), "discussion", "open"))
        };
        if let Some((key, artifact, status)) = next {
            if fed.insert(key.clone()) {
                out.push(Prepared {
                    key,
                    artifact,
                    status: status.to_owned(),
                    item: pulled.item.clone(),
                    why: pulled.why.clone(),
                });
            }
        }
    }
    out
}

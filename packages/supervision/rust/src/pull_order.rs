//! The pull order (ds-ipvis4jkpc D19, D20; ds-sknrxghtdg VO-D2): the one order in which the supervisor admits `ready`
//! plans and prepares committed items is the owner lens of `fgos-work-item`, filtered to the items whose `ceiling`
//! reaches the stage being pulled for (D14): no ceiling, no pull. Nothing here orders; it asks the lens, and what
//! admission and preparation do with the answer lives below.

use std::collections::{BTreeMap, BTreeSet};

use fgos_work_item::model::item::Item;
use fgos_work_item::model::view::View;
use fgos_work_item::model::vocabulary::vocabulary;
use fgos_work_item::query::{owner_lens, Filter, LensFacts, OwnerOrder, Signal, ValueProjection};

pub use fgos_work_item::query::{reaches, Bucket as Why};

use crate::discussion_source::discussion_dir;
use crate::portfolio::{admission_hold, Plan, Verdict};

/// The root stage admission pulls for: a plan runs only under an item whose ceiling reaches it.
pub const EXECUTE: &str = "execute";
/// The root stage preparation pulls for.
pub const PLAN: &str = "plan";

/// What the pull reads besides the view.
#[derive(Debug, Clone, Copy)]
pub struct PullFacts<'a> {
    /// A full UTC timestamp.
    pub now: &'a str,
    /// The items of `ready` and running plans: what they wait on is a flow-blocker.
    pub flow_targets: &'a [String],
    /// The items open incidents on the supervision queue name.
    pub incidents: &'a [String],
    /// The open owner questions and unsettled friction, resolved to rows by the host.
    pub signals: &'a [Signal],
}

/// The order: the owner lens over the items that reach the stage, with its reasons and the facts the owner
/// reminders are raised from (none raised here).
pub type Pull = OwnerOrder;

/// Whether the item is still open: not done, delivered or won't-fix.
pub fn is_open(item: &Item) -> bool {
    !matches!(
        vocabulary().category(&item.status).as_str(),
        "completed" | "canceled"
    )
}

/// The order of the view's open items that reach `stage`.
pub fn pull_order(view: &View, facts: &PullFacts, stage: &str) -> Pull {
    let projection = ValueProjection::from_view(view.clone(), facts.signals.iter().cloned());
    owner_lens(
        &projection,
        &LensFacts {
            now: facts.now,
            flow_targets: facts.flow_targets,
            incidents: facts.incidents,
        },
        &Filter {
            reaches: Some(stage),
            ..Filter::default()
        },
    )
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
    /// The open owner questions and unsettled friction, each resolved to the rows it touches.
    pub signals: Vec<Signal>,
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
    for pulled in &pull.ordered {
        if answered.contains(&pulled.id) {
            continue;
        }
        let naming: Vec<&String> = work
            .discussions
            .iter()
            .filter(|(_, ids)| ids.contains(&pulled.id))
            .map(|(dir, _)| dir)
            .collect();
        let status = |dir: &str| work.discussion_status.get(dir).map(String::as_str);
        let next = if naming.is_empty() {
            Some((pulled.id.clone(), "item", "init"))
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
                    item: pulled.id.clone(),
                    why: pulled.bucket.clone(),
                });
            }
        }
    }
    out
}

//! The one value order (ds-sknrxghtdg VO-D1, VO-D2, VO-D7): a vector of intrinsic criteria per open non-goal item,
//! folded incrementally from three streams (work-item events, owner questions, friction) through one `apply`, and
//! two lenses that order the vectors at read time. Nothing here is stored, scored or ranked by hand; the rank of a
//! goal and the threshold of a judged criterion are applied when a lens sorts. The crate knows no other component:
//! the host resolves questions and friction to item ids and passes them as [`Signal`]s.

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{goals, is_resolved, ready::ready_set, top_unblock};
use crate::model::event::Event;
use crate::model::item::Item;
use crate::model::value::{EFFORTS, MISSIONS, RISKS, TIERS};
use crate::model::view::View;
use crate::model::vocabulary::vocabulary;

/// A judged criterion is on when at least this share of the items being ordered carries its fact (plan decision c).
const THRESHOLD_PERCENT: usize = 80;

/// An owner question or a friction record, already resolved by the caller to the items it touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    pub id: String,
    pub kind: SignalKind,
    /// An open question or unsettled friction waits on its items; a settled one waits on nothing.
    pub open: bool,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalKind {
    Question,
    Friction,
}

/// One input of the projection: a work-item event with its sequence, or a signal. A later signal of the same id
/// replaces the earlier one (a question closed after it opened).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueInput {
    Event(u64, Box<Event>),
    Signal(Signal),
}

/// The intrinsic values of one open non-goal item.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Vector {
    pub id: String,
    pub created: String,
    pub p0: bool,
    pub goal: Option<String>,
    pub mission: Option<String>,
    pub tier: Option<String>,
    pub facet: Option<String>,
    /// Open items that wait on this one, directly or through other open items.
    pub unblocks: usize,
    pub questions: usize,
    pub friction: usize,
    pub effort: Option<String>,
    pub risk: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Waiting {
    questions: BTreeSet<String>,
    friction: BTreeSet<String>,
}

/// The value projection: the view, the reverse wait index, the open signals per item and one vector per open
/// non-goal item. `fold` is `default` plus `apply` for each input; there is no second way to compute it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValueProjection {
    view: View,
    /// Prerequisite id -> items that hold a `dependsOn` or `waitsFor` edge to it.
    dependents: BTreeMap<String, BTreeSet<String>>,
    signals: BTreeMap<String, Signal>,
    waiting: BTreeMap<String, Waiting>,
    vectors: BTreeMap<String, Vector>,
}

fn waits_on(item: &Item) -> impl Iterator<Item = &String> {
    item.links.depends_on.iter().chain(&item.links.waits_for)
}

impl ValueProjection {
    /// A projection rebuilt from zero: every input goes through the same ingest step as [`Self::apply`], and every
    /// item is recomputed once at the end, which gives the vectors an input-by-input fold ends on.
    pub fn fold<I: IntoIterator<Item = ValueInput>>(inputs: I) -> Self {
        let mut projection = Self::default();
        for input in inputs {
            projection.ingest(input);
        }
        projection.recompute_everything();
        projection
    }

    /// A projection over a view the caller already folded (the host folds the converging stream once per read),
    /// with the signals it resolved: the reverse index is read off the held links and every vector is computed by
    /// the same step a fold ends on, so this equals the fold of the events the view came from.
    pub fn from_view(view: View, signals: impl IntoIterator<Item = Signal>) -> Self {
        let mut projection = Self {
            view,
            ..Self::default()
        };
        for (id, item) in &projection.view.items {
            for prerequisite in waits_on(item) {
                projection
                    .dependents
                    .entry(prerequisite.clone())
                    .or_default()
                    .insert(id.clone());
            }
        }
        for signal in signals {
            projection.apply_signal(signal);
        }
        projection.recompute_everything();
        projection
    }

    fn recompute_everything(&mut self) {
        let everything: BTreeSet<String> = self.view.items.keys().cloned().collect();
        self.recompute_all(everything);
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn vector(&self, id: &str) -> Option<&Vector> {
        self.vectors.get(id)
    }

    pub fn vectors(&self) -> impl Iterator<Item = &Vector> {
        self.vectors.values()
    }

    /// The one step: marks dirty exactly the items the input can change, then recomputes those. A work-item event
    /// touches its item and every prerequisite the item reaches before or after it (their `unblocks`); a signal
    /// touches the items it names.
    pub fn apply(&mut self, input: ValueInput) {
        let mut dirty = BTreeSet::new();
        if let ValueInput::Event(_, event) = &input {
            self.mark_with_prerequisites(event.target(), &mut dirty);
        }
        for id in self.ingest(input) {
            self.mark_with_prerequisites(&id, &mut dirty);
        }
        self.recompute_all(dirty);
    }

    /// Takes one input into the view, the reverse index and the signal sets; answers the ids it touched.
    fn ingest(&mut self, input: ValueInput) -> Vec<String> {
        match input {
            ValueInput::Event(sequence, event) => {
                self.apply_event(sequence, &event);
                vec![event.target().to_owned()]
            }
            ValueInput::Signal(signal) => self.apply_signal(signal),
        }
    }

    /// An item and every item it waits on: its `unblocks` and each prerequisite's change with it.
    fn mark_with_prerequisites(&self, id: &str, into: &mut BTreeSet<String>) {
        if self.view.items.contains_key(id) {
            into.insert(id.to_owned());
            self.prerequisites(id, into);
        }
    }

    fn apply_event(&mut self, sequence: u64, event: &Event) {
        let target = event.target().to_owned();
        let waits = |p: &Self| -> BTreeSet<String> {
            p.view
                .items
                .get(&target)
                .map(|i| waits_on(i).cloned().collect())
                .unwrap_or_default()
        };
        let before = waits(self);
        self.view.apply_converging(sequence, event);
        let after = waits(self);
        for gone in before.difference(&after) {
            if let Some(set) = self.dependents.get_mut(gone) {
                set.remove(&target);
                if set.is_empty() {
                    self.dependents.remove(gone);
                }
            }
        }
        for added in after.difference(&before) {
            self.dependents
                .entry(added.clone())
                .or_default()
                .insert(target.clone());
        }
    }

    /// Adds every item `id` waits on, transitively.
    fn prerequisites(&self, id: &str, into: &mut BTreeSet<String>) {
        let mut seen: HashSet<&str> = HashSet::from([id]);
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            let Some(item) = self.view.items.get(at) else {
                continue;
            };
            for dep in waits_on(item) {
                if seen.insert(dep) {
                    into.insert(dep.clone());
                    stack.push(dep);
                }
            }
        }
    }

    fn apply_signal(&mut self, signal: Signal) -> Vec<String> {
        let mut dirty: Vec<String> = signal.items.clone();
        if let Some(old) = self.signals.get(&signal.id).cloned() {
            dirty.extend(old.items.iter().cloned());
            self.settle(&old);
        }
        if signal.open {
            for item in &signal.items {
                let w = self.waiting.entry(item.clone()).or_default();
                match signal.kind {
                    SignalKind::Question => w.questions.insert(signal.id.clone()),
                    SignalKind::Friction => w.friction.insert(signal.id.clone()),
                };
            }
        }
        self.signals.insert(signal.id.clone(), signal);
        dirty
    }

    /// Takes an earlier version of a signal out of the per-item sets.
    fn settle(&mut self, old: &Signal) {
        for item in &old.items {
            if let Some(w) = self.waiting.get_mut(item) {
                w.questions.remove(&old.id);
                w.friction.remove(&old.id);
                if *w == Waiting::default() {
                    self.waiting.remove(item);
                }
            }
        }
    }

    fn recompute_all(&mut self, dirty: BTreeSet<String>) {
        let counts = self.unblock_counts(&dirty);
        for id in dirty {
            let unblocks = counts.get(&id).copied().unwrap_or(0);
            self.recompute(&id, unblocks);
        }
    }

    fn recompute(&mut self, id: &str, unblocks: usize) {
        let Some(item) = self.view.items.get(id) else {
            self.vectors.remove(id);
            return;
        };
        if is_resolved(&item.status) || item.work_type == "goal" {
            self.vectors.remove(id);
            return;
        }
        let waiting = self.waiting.get(id).cloned().unwrap_or_default();
        let fact = |f: &Option<crate::model::value::Fact>| f.as_ref().map(|f| f.value.clone());
        let vector = Vector {
            id: id.to_owned(),
            created: item.created.clone(),
            p0: item.priority == "P0",
            goal: item.goal.clone(),
            mission: fact(&item.value.mission),
            tier: fact(&item.value.tier),
            facet: item.value.done_when_facet.clone(),
            unblocks,
            questions: waiting.questions.len(),
            friction: waiting.friction.len(),
            effort: fact(&item.value.effort),
            risk: fact(&item.value.risk),
        };
        self.vectors.insert(id.to_owned(), vector);
    }

    /// For each of `ids`, the open non-goal items that wait on it, directly or through other open items, by the
    /// reverse index (read over item positions, so a cold start over every item stays cheap).
    fn unblock_counts(&self, ids: &BTreeSet<String>) -> BTreeMap<String, usize> {
        let position: HashMap<&str, usize> = self
            .view
            .items
            .keys()
            .enumerate()
            .map(|(n, id)| (id.as_str(), n))
            .collect();
        let items: Vec<&Item> = self.view.items.values().collect();
        let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
        for (prerequisite, waiters) in &self.dependents {
            if let Some(&at) = position.get(prerequisite.as_str()) {
                dependents[at] = waiters
                    .iter()
                    .filter_map(|w| position.get(w.as_str()).copied())
                    .filter(|&w| !is_resolved(&items[w].status))
                    .collect();
            }
        }
        let mut stamp = vec![0usize; items.len()];
        let mut counts = BTreeMap::new();
        for (round, id) in ids.iter().enumerate() {
            let Some(&start) = position.get(id.as_str()) else {
                continue;
            };
            let round = round + 1;
            stamp[start] = round;
            let mut stack = vec![start];
            let mut count = 0;
            while let Some(at) = stack.pop() {
                for &next in &dependents[at] {
                    if stamp[next] != round {
                        stamp[next] = round;
                        count += usize::from(items[next].work_type != "goal");
                        stack.push(next);
                    }
                }
            }
            counts.insert(id.clone(), count);
        }
        counts
    }
}

/// The criteria a lens orders by, with the code a reason carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Criterion {
    Goal,
    Mission,
    Tier,
    DoneWhen,
    Unblocks,
    Waiting,
    EffortRisk,
    Age,
}

impl Criterion {
    pub fn code(self) -> &'static str {
        match self {
            Criterion::Goal => "goal",
            Criterion::Mission => "mission",
            Criterion::Tier => "tier",
            Criterion::DoneWhen => "done-when",
            Criterion::Unblocks => "unblocks",
            Criterion::Waiting => "waiting",
            Criterion::EffortRisk => "effort-risk",
            Criterion::Age => "age",
        }
    }

    pub fn parse(code: &str) -> Option<Criterion> {
        [
            Criterion::Goal,
            Criterion::Mission,
            Criterion::Tier,
            Criterion::DoneWhen,
            Criterion::Unblocks,
            Criterion::Waiting,
            Criterion::EffortRisk,
            Criterion::Age,
        ]
        .into_iter()
        .find(|c| c.code() == code)
    }
}

/// The owner lens inside a goal and inside the tail (VO-D8).
pub const OWNER_CRITERIA: [Criterion; 7] = [
    Criterion::Mission,
    Criterion::Tier,
    Criterion::DoneWhen,
    Criterion::Unblocks,
    Criterion::Waiting,
    Criterion::EffortRisk,
    Criterion::Age,
];

/// Where an item stands in the owner lens (the decided tiers first, then the vector).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bucket {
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
    /// The goal-less tail, or a lens with no buckets.
    Tail,
}

impl Bucket {
    /// A jump ahead of the owner's goal order: decided and reported, never asked (ds-ipvis4jkpc D19).
    pub fn is_jump(&self) -> bool {
        matches!(
            self,
            Bucket::P0 | Bucket::P0Dependency { .. } | Bucket::FlowBlocker { .. }
        )
    }

    pub fn code(&self) -> &'static str {
        match self {
            Bucket::P0 => "p0",
            Bucket::P0Dependency { .. } => "p0-dependency",
            Bucket::FlowBlocker { .. } => "flow-blocker",
            Bucket::GoalLessSlot => "goal-less-slot",
            Bucket::Goal { .. } => "goal",
            Bucket::Tail => "tail",
        }
    }

    /// One line for a report: the code and what it names.
    pub fn detail(&self) -> String {
        match self {
            Bucket::P0Dependency { of } => format!("p0-dependency of {of}"),
            Bucket::FlowBlocker { blocks } => format!("flow-blocker of {}", blocks.join(",")),
            Bucket::Goal { goal, rank } => format!("goal {goal} (rank {rank})"),
            other => other.code().to_owned(),
        }
    }

    fn reason(&self) -> Option<Reason> {
        if *self == Bucket::Tail {
            return None;
        }
        let code = self.code();
        let detail = self.detail();
        Some(Reason {
            code,
            detail: detail[code.len()..].trim().to_owned(),
        })
    }
}

/// One line of an explanation: a criterion code and what it says of the item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub code: &'static str,
    pub detail: String,
}

impl Reason {
    pub fn text(&self) -> String {
        if self.detail.is_empty() {
            self.code.to_owned()
        } else {
            format!("{} {}", self.code, self.detail)
        }
    }
}

/// One ordered item with its place and every reason that put it there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ordered {
    pub id: String,
    pub bucket: Bucket,
    pub reasons: Vec<Reason>,
}

impl Ordered {
    /// The reasons on one line, each led by its criterion code.
    pub fn line(&self) -> String {
        self.reasons
            .iter()
            .map(Reason::text)
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn why(&self, code: &str) -> Option<&Reason> {
        self.reasons.iter().find(|r| r.code == code)
    }
}

/// What a lens reads besides the projection.
#[derive(Debug, Clone, Copy)]
pub struct LensFacts<'a> {
    /// A full UTC timestamp, for the `ready` filter.
    pub now: &'a str,
    /// The items of `ready` and running plans: what they wait on is a flow-blocker.
    pub flow_targets: &'a [String],
    /// The items open incidents on the supervision queue name.
    pub incidents: &'a [String],
}

/// Which open items a reader sees; a lens only filters, never reorders.
#[derive(Debug, Clone, Copy, Default)]
pub struct Filter<'a> {
    /// The item's `ceiling` must reach this root stage (inclusive); no ceiling reaches nothing.
    pub reaches: Option<&'a str>,
    /// Only items `ready` answers: `todo`, every wait done, `notBefore` passed, not past the ceiling.
    pub ready: bool,
    pub area: Option<&'a str>,
    pub domain: Option<&'a str>,
    /// The item's current root stage.
    pub stage: Option<&'a str>,
}

/// An open item's ceiling reaches `stage` (inclusive). No ceiling, or a word the vocabulary does not hold, reaches
/// nothing.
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

/// A take is advised when one of the items the claimed artifact answers is the owner lens's first item for the take's
/// stage (VO-D5). Otherwise the advice is that first item and the choice is the best-placed item the artifact answers
/// (the first named when the lens holds none of them). No advice (an empty lens) or no answered item is no deviation.
pub fn deviation_of(ordered: &[Ordered], answered: &[String]) -> Option<(String, String)> {
    let advised = &ordered.first()?.id;
    if answered.is_empty() || answered.contains(advised) {
        return None;
    }
    let chosen = ordered
        .iter()
        .map(|o| &o.id)
        .find(|id| answered.contains(id))
        .unwrap_or(&answered[0]);
    Some((advised.clone(), chosen.clone()))
}

/// The result of the owner lens: the order and the facts the owner reminders are raised from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnerOrder {
    pub ordered: Vec<Ordered>,
    /// `(p0, flow-blocker)`: a P0 placed while a flow-blocker waits behind it.
    pub p0_over_flow_blockers: Vec<(String, String)>,
    /// `(item, dependency)`: the goal order puts `item` before an open item it depends on.
    pub order_fights_graph: Vec<(String, String)>,
}

impl OwnerOrder {
    pub fn position(&self, id: &str) -> Option<usize> {
        self.ordered.iter().position(|o| o.id == id)
    }

    pub fn get(&self, id: &str) -> Option<&Ordered> {
        self.ordered.iter().find(|o| o.id == id)
    }
}

/// The per-call context of the comparators: which judged criteria are on, and the facet sizes.
struct Context {
    off: BTreeMap<Criterion, usize>,
    facet_rows: BTreeMap<(String, String), usize>,
    goal_rank: BTreeMap<String, usize>,
}

impl Context {
    fn new(projection: &ValueProjection, shown: &[&Vector]) -> Context {
        let share = |have: &dyn Fn(&Vector) -> bool, of: &[&Vector]| {
            (!of.is_empty()).then(|| of.iter().filter(|v| have(v)).count() * 100 / of.len())
        };
        let members: Vec<&Vector> = shown.iter().copied().filter(|v| v.goal.is_some()).collect();
        let mut off = BTreeMap::new();
        for (criterion, percent) in [
            (Criterion::Mission, share(&|v| v.mission.is_some(), shown)),
            (Criterion::Tier, share(&|v| v.tier.is_some(), shown)),
            (Criterion::DoneWhen, share(&|v| v.facet.is_some(), &members)),
            (Criterion::EffortRisk, share(&|v| v.effort.is_some(), shown)),
        ] {
            if let Some(p) = percent.filter(|p| *p < THRESHOLD_PERCENT) {
                off.insert(criterion, p);
            }
        }
        let mut facet_rows: BTreeMap<(String, String), usize> = BTreeMap::new();
        for v in projection.vectors() {
            if let (Some(g), Some(f)) = (&v.goal, &v.facet) {
                *facet_rows.entry((g.clone(), f.clone())).or_default() += 1;
            }
        }
        let goal_rank = goals(&projection.view)
            .into_iter()
            .filter(|g| g.active)
            .enumerate()
            .map(|(n, g)| (g.id, n + 1))
            .collect();
        Context {
            off,
            facet_rows,
            goal_rank,
        }
    }

    fn rows_of_facet(&self, v: &Vector) -> usize {
        match (&v.goal, &v.facet) {
            (Some(g), Some(f)) => self
                .facet_rows
                .get(&(g.clone(), f.clone()))
                .copied()
                .unwrap_or(0),
            _ => 0,
        }
    }

    /// Smaller sorts first; a missing fact sorts after every known one.
    fn rank(set: &[&str], value: &Option<String>) -> usize {
        value
            .as_deref()
            .and_then(|v| set.iter().position(|s| *s == v))
            .unwrap_or(set.len())
    }

    fn compare(&self, criterion: Criterion, a: &Vector, b: &Vector) -> Ordering {
        if self.off.contains_key(&criterion) {
            return Ordering::Equal;
        }
        // `workflow` serves the same as `project`: a mission outside fgOS.
        let mission = |v: &Vector| match v.mission.as_deref() {
            Some("workflow") => Self::rank(&MISSIONS, &Some("project".to_owned())),
            _ => Self::rank(&MISSIONS, &v.mission),
        };
        match criterion {
            Criterion::Goal => self
                .goal_rank
                .get(a.goal.as_deref().unwrap_or(""))
                .copied()
                .unwrap_or(usize::MAX)
                .cmp(
                    &self
                        .goal_rank
                        .get(b.goal.as_deref().unwrap_or(""))
                        .copied()
                        .unwrap_or(usize::MAX),
                ),
            Criterion::Mission => mission(a).cmp(&mission(b)),
            Criterion::Tier => Self::rank(&TIERS, &a.tier).cmp(&Self::rank(&TIERS, &b.tier)),
            Criterion::DoneWhen => Reverse(self.rows_of_facet(a))
                .cmp(&Reverse(self.rows_of_facet(b)))
                .then_with(|| a.facet.cmp(&b.facet)),
            Criterion::Unblocks => b.unblocks.cmp(&a.unblocks),
            Criterion::Waiting => (b.questions, b.friction).cmp(&(a.questions, a.friction)),
            Criterion::EffortRisk => (Self::rank(&EFFORTS, &a.effort), Self::rank(&RISKS, &a.risk))
                .cmp(&(Self::rank(&EFFORTS, &b.effort), Self::rank(&RISKS, &b.risk))),
            Criterion::Age => a.created.cmp(&b.created),
        }
    }

    fn sort(&self, items: &mut [&Vector], criteria: &[Criterion]) {
        items.sort_by(|a, b| {
            criteria
                .iter()
                .map(|c| self.compare(*c, a, b))
                .find(|o| o.is_ne())
                .unwrap_or(Ordering::Equal)
                .then_with(|| (&a.created, &a.id).cmp(&(&b.created, &b.id)))
        });
    }

    /// The reasons of one item: what each criterion says of it, a switched-off one by name, and always its age.
    fn reasons(&self, v: &Vector, criteria: &[Criterion], bucket: &Bucket) -> Vec<Reason> {
        let mut out: Vec<Reason> = bucket.reason().into_iter().collect();
        for &criterion in criteria {
            let code = criterion.code();
            if let Some(percent) = self.off.get(&criterion) {
                out.push(Reason {
                    code,
                    detail: format!("off ({percent}%)"),
                });
                continue;
            }
            let detail = match criterion {
                Criterion::Goal => v.goal.as_ref().and_then(|g| {
                    self.goal_rank
                        .get(g)
                        .map(|rank| format!("{g} (rank {rank})"))
                }),
                Criterion::Mission => v.mission.clone(),
                Criterion::Tier => v.tier.clone(),
                Criterion::DoneWhen => v
                    .facet
                    .as_ref()
                    .map(|f| format!("{f} ({} open)", self.rows_of_facet(v))),
                Criterion::Unblocks => (v.unblocks > 0).then(|| v.unblocks.to_string()),
                Criterion::Waiting => (v.questions + v.friction > 0)
                    .then(|| format!("{} questions, {} friction", v.questions, v.friction)),
                Criterion::EffortRisk => v.effort.as_ref().map(|e| match &v.risk {
                    Some(r) => format!("{e} {r}"),
                    None => e.clone(),
                }),
                Criterion::Age => Some(v.created.clone()),
            };
            if let Some(detail) = detail {
                if !(criterion == Criterion::Goal && matches!(bucket, Bucket::Goal { .. })) {
                    out.push(Reason { code, detail });
                }
            }
        }
        if !criteria.contains(&Criterion::Age) {
            out.push(Reason {
                code: "age",
                detail: v.created.clone(),
            });
        }
        out
    }
}

/// The items a reader sees, as vectors.
fn shown<'a>(
    projection: &'a ValueProjection,
    facts: &LensFacts,
    filter: &Filter,
) -> Vec<&'a Vector> {
    let ready = filter.ready.then(|| ready_set(&projection.view, facts.now));
    projection
        .vectors()
        .filter(|v| {
            let item = &projection.view.items[&v.id];
            filter.reaches.is_none_or(|s| reaches(item, s))
                && ready.as_ref().is_none_or(|r| r.contains(&v.id))
                && filter.area.is_none_or(|a| item.area == a)
                && filter.domain.is_none_or(|d| item.domain == d)
                && filter
                    .stage
                    .is_none_or(|s| item.stage.as_deref() == Some(s))
        })
        .collect()
}

/// The open items `id` waits on, deepest first (a dependency before what depends on it), each once.
fn open_closure(view: &View, id: &str) -> Vec<String> {
    fn visit(view: &View, id: &str, seen: &mut BTreeSet<String>, out: &mut Vec<String>) {
        let Some(item) = view.items.get(id) else {
            return;
        };
        let mut deps: Vec<&String> = waits_on(item).collect();
        deps.sort();
        for dep in deps {
            if view.items.get(dep).is_some_and(|d| !is_resolved(&d.status))
                && seen.insert(dep.clone())
            {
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

/// The owner lens: P0 with its open waits, flow-blockers, one goal-less slot (the head of the goal-less tail), the
/// active goals by rank, then the goal-less tail; inside a goal and the tail the owner criteria order the vectors.
pub fn owner_lens(projection: &ValueProjection, facts: &LensFacts, filter: &Filter) -> OwnerOrder {
    let view = &projection.view;
    let visible = shown(projection, facts, filter);
    let ctx = Context::new(projection, &visible);
    let by_id: BTreeMap<&str, &Vector> = visible.iter().map(|v| (v.id.as_str(), *v)).collect();
    let mut by_age = visible.clone();
    by_age.sort_by(|a, b| (&a.created, &a.id).cmp(&(&b.created, &b.id)));

    let mut out = OwnerOrder::default();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let place = |out: &mut OwnerOrder, taken: &mut BTreeSet<String>, id: &str, bucket: Bucket| {
        if let Some(v) = by_id.get(id) {
            if taken.insert(id.to_owned()) {
                let reasons = ctx.reasons(v, &OWNER_CRITERIA, &bucket);
                out.ordered.push(Ordered {
                    id: id.to_owned(),
                    bucket,
                    reasons,
                });
            }
        }
    };

    // 1. Owner P0, its open waits just before it.
    let p0s: Vec<&Vector> = by_age.iter().copied().filter(|v| v.p0).collect();
    for p0 in &p0s {
        for dep in open_closure(view, &p0.id) {
            place(
                &mut out,
                &mut taken,
                &dep,
                Bucket::P0Dependency { of: p0.id.clone() },
            );
        }
        place(&mut out, &mut taken, &p0.id, Bucket::P0);
    }

    // 2. Flow-blockers: what running, landing or ready work waits on, and what an open incident names.
    let mut blocks: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for target in facts.flow_targets {
        for dep in open_closure(view, target) {
            blocks.entry(dep).or_default().push(target.clone());
        }
    }
    for named in facts.incidents {
        if view
            .items
            .get(named)
            .is_some_and(|i| !is_resolved(&i.status))
        {
            blocks
                .entry(named.clone())
                .or_default()
                .push("incident".to_owned());
        }
    }
    let mut blockers: Vec<&Vector> = blocks
        .keys()
        .filter_map(|id| by_id.get(id.as_str()).copied())
        .collect();
    if !blockers.is_empty() {
        let freed: BTreeMap<String, usize> = top_unblock(view, None, view.items.len())
            .into_iter()
            .enumerate()
            .map(|(rank, pick)| (pick.id, rank))
            .collect();
        blockers.sort_by(|a, b| {
            let rank = |v: &Vector| freed.get(&v.id).copied().unwrap_or(usize::MAX);
            (rank(a), &a.created, &a.id).cmp(&(rank(b), &b.created, &b.id))
        });
    }
    let blocker_ids: Vec<String> = blockers.iter().map(|v| v.id.clone()).collect();
    for v in blockers {
        let mut on = blocks[&v.id].clone();
        on.sort();
        on.dedup();
        place(
            &mut out,
            &mut taken,
            &v.id,
            Bucket::FlowBlocker { blocks: on },
        );
    }
    for p0 in &p0s {
        for blocker in &blocker_ids {
            if out
                .get(blocker)
                .is_some_and(|o| matches!(o.bucket, Bucket::FlowBlocker { .. }))
            {
                out.p0_over_flow_blockers
                    .push((p0.id.clone(), blocker.clone()));
            }
        }
    }

    // 3. One slot for the head of the goal-less tail; 4. the active goals by rank; 5. the tail.
    let active: Vec<String> = goals(view)
        .into_iter()
        .filter(|g| g.active)
        .map(|g| g.id)
        .collect();
    let goal_less = |v: &Vector| v.goal.as_ref().is_none_or(|g| !active.contains(g));
    let mut tail: Vec<&Vector> = visible
        .iter()
        .copied()
        .filter(|v| goal_less(v) && !taken.contains(&v.id))
        .collect();
    ctx.sort(&mut tail, &OWNER_CRITERIA);
    if let Some(head) = tail.first() {
        place(&mut out, &mut taken, &head.id, Bucket::GoalLessSlot);
    }
    for (n, goal) in active.iter().enumerate() {
        let mut members: Vec<&Vector> = visible
            .iter()
            .copied()
            .filter(|v| v.goal.as_deref() == Some(goal.as_str()) && !taken.contains(&v.id))
            .collect();
        ctx.sort(&mut members, &OWNER_CRITERIA);
        let start = out.ordered.len();
        for v in members {
            place(
                &mut out,
                &mut taken,
                &v.id,
                Bucket::Goal {
                    goal: goal.clone(),
                    rank: n + 1,
                },
            );
        }
        for at in start..out.ordered.len() {
            let id = out.ordered[at].id.clone();
            for dep in waits_on(&view.items[&id]) {
                let ahead = out.position(dep).is_some_and(|p| p < at);
                if view.items.get(dep).is_some_and(|d| !is_resolved(&d.status)) && !ahead {
                    out.order_fights_graph.push((id.clone(), dep.clone()));
                }
            }
        }
    }
    for v in tail {
        place(&mut out, &mut taken, &v.id, Bucket::Tail);
    }
    out
}

/// The agent lens: the same vectors sorted by the criteria the caller names, in that order, with no buckets. Read
/// only; the owner lens stays the named default.
pub fn agent_lens(
    projection: &ValueProjection,
    facts: &LensFacts,
    filter: &Filter,
    criteria: &[Criterion],
) -> Vec<Ordered> {
    let mut visible = shown(projection, facts, filter);
    let ctx = Context::new(projection, &visible);
    ctx.sort(&mut visible, criteria);
    visible
        .into_iter()
        .map(|v| Ordered {
            id: v.id.clone(),
            bucket: Bucket::Tail,
            reasons: ctx.reasons(v, criteria, &Bucket::Tail),
        })
        .collect()
}

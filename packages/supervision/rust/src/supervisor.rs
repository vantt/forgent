//! The supervisor's read and drain verbs as library functions the host calls: `plans`,
//! `successor`, `queue`, `handled` and `done`.
use crate::{
    allocator::PLAN_CAP,
    portfolio::{
        admission_verdict, all_parked, head_name, lead_head_name, placement, plan_overlaps, Halt,
        Placement, Plan,
    },
    queue::{for_supervisor, QueueError, RaisedEvent},
    wake::{Drain, Holder},
};

/// One portfolio row as the supervisor sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRow {
    pub dir: String,
    pub status: String,
    pub priority: String,
    pub admissible: bool,
    /// Why a ready plan is not admissible, when something names it.
    pub held: Option<String>,
    /// Advice for ready plans: running plan directories and the ready plan's shared entries.
    pub overlaps: Vec<(String, Vec<String>)>,
    pub head_name: String,
    /// For a `running` plan that names its lead: whether that role is held by a live session of
    /// this project. `false` is what the supervisor restarts; `None` also when Identity cannot say.
    pub lead_live: Option<bool>,
    /// A `running` plan that names no lead: held, never restarted.
    pub lead_unnamed: bool,
    /// The plan's `host`, when it names one.
    pub host: Option<String>,
    /// A `running` plan on another machine: shown, never counted or restarted here.
    pub running_elsewhere: bool,
    /// A `running` plan with no `host` whose named lead is not live here: held, never restarted.
    pub host_unnamed: bool,
    /// A `running` plan whose remaining phases are all `parked`: each phase with its reason and
    /// lifter (empty strings when the record holds no park). Never restarted.
    pub parked: Option<Vec<ParkedPhase>>,
    /// The parked phases of a running plan that still has other work, so no park is invisible.
    pub parked_some: Vec<ParkedPhase>,
}

/// One parked phase of an all-parked plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParkedPhase {
    pub phase: String,
    pub reason: String,
    pub lifts: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlansView {
    pub rows: Vec<PlanRow>,
    /// What counts against `max_leads`: see [`lead_load`].
    pub leads_live: usize,
    /// The running fast-lane plans of `leads_live`: see [`fast_lead_load`].
    pub fast_leads_live: usize,
    pub max_leads: usize,
}

/// Whether a running plan takes a lead slot: not one paused, nor one queued behind another at a heavy step.
fn holds_slot(plan: &Plan) -> bool {
    !matches!(plan.halt, Some(Halt::Paused | Halt::Queued))
}

/// The one count `supervisor.maxLeads` caps, for admission, the keeper's lead-slot check and the plans view: each
/// `running` plan on this machine counts once, with or without a live lead and whether or not it waits on the owner,
/// unless it gave its slot up ([`Halt::Paused`], [`Halt::Queued`]). The live lead of a queued plan counts nowhere; a
/// paused plan has none, so a live one there is a resume under way and counts.
/// A live (or unknown: never free) lead of this project adds one more only when no running plan accounts for it:
/// a role is accounted for when a running plan names it as its `lead`, or when it is the lead role of that plan's own
/// head name. A lead whose plan is done or absent therefore counts once as unknown, never twice for one plan.
pub fn lead_load(
    plans: &[Plan],
    roles: &[String],
    project_handle: &str,
    project_id: &str,
    holder: &dyn Fn(&str) -> Holder,
    machine: &str,
) -> usize {
    let every = |_: &Plan| true;
    lead_load_of(
        plans,
        roles,
        project_handle,
        project_id,
        holder,
        machine,
        &every,
    )
}

/// [`lead_load`] over the running plans `counts` takes. A plan it leaves out still accounts for its lead, so that
/// lead is not counted as one nothing accounts for.
fn lead_load_of(
    plans: &[Plan],
    roles: &[String],
    project_handle: &str,
    project_id: &str,
    holder: &dyn Fn(&str) -> Holder,
    machine: &str,
    counts: &dyn Fn(&Plan) -> bool,
) -> usize {
    let running: Vec<&Plan> = plans.iter().filter(|p| p.status == "running").collect();
    let accounted = |role: &str| {
        running
            .iter()
            .filter(|p| p.halt != Some(Halt::Paused))
            .any(|p| {
                p.lead.as_deref() == Some(role)
                    || role == format!("head:lead-{}", head_name(project_handle, &p.dir))
            })
    };
    let here = running
        .iter()
        .filter(|p| counts(p) && holds_slot(p))
        .filter(|p| !matches!(placement(p, machine), Placement::Elsewhere(_)))
        .count();
    let mut unaccounted: Vec<&String> = roles.iter().filter(|r| !accounted(r)).collect();
    unaccounted.sort();
    unaccounted.dedup();
    here + unaccounted
        .into_iter()
        .filter(|role| match holder(role) {
            Holder::Live { project_id: id } => id == project_id,
            Holder::Unknown => true,
            Holder::NotLive => false,
        })
        .count()
}

/// The running `lane: fast` plans on this machine: the part of [`lead_load`] the `supervisor.fastLaneLeads` reserve
/// may hold outside `supervisor.maxLeads`.
pub fn fast_lead_load(plans: &[Plan], machine: &str) -> usize {
    fast_lead_load_of(plans, machine, &|_| true)
}

fn fast_lead_load_of(plans: &[Plan], machine: &str, counts: &dyn Fn(&Plan) -> bool) -> usize {
    plans
        .iter()
        .filter(|p| counts(p))
        .filter(|p| p.status == "running" && p.is_fast() && holds_slot(p))
        .filter(|p| !matches!(placement(p, machine), Placement::Elsewhere(_)))
        .count()
}

/// The load `supervisor.maxLeads` caps, for admission, the keeper's lead and planner slots and the standing-order
/// planner cap: [`lead_load`] less the running fast plans the `supervisor.fastLaneLeads` reserve holds. A fast plan
/// beyond the reserve stays in the load, as any plan does.
pub fn capped_lead_load(load: usize, fast_load: usize, fast_lane_leads: usize) -> usize {
    load.saturating_sub(fast_load.min(fast_lane_leads))
}

/// The leads the planner cap ([`PLAN_CAP`]) counts: [`capped_lead_load`] as if no running plan whose unfinished
/// phases are all parked ([`all_parked`]) held a place, its live lead included. Every other count keeps such a plan.
/// The keeper's planner slot and the allocator's `planners_and_leads` both add their planners to this.
pub fn planner_cap_lead_load(
    plans: &[Plan],
    roles: &[String],
    project_handle: &str,
    project_id: &str,
    holder: &dyn Fn(&str) -> Holder,
    machine: &str,
    fast_lane_leads: usize,
) -> usize {
    let counts = |p: &Plan| !all_parked(p);
    let load = lead_load_of(
        plans,
        roles,
        project_handle,
        project_id,
        holder,
        machine,
        &counts,
    );
    let fast = fast_lead_load_of(plans, machine, &counts);
    capped_lead_load(load, fast, fast_lane_leads)
}

/// Whether one more planner fits: under [`PLAN_CAP`] by what it counts (`under_cap`), and under
/// `supervisor.maxLeads` by every planner and lead, the all-parked plans among them (`all`), so a parked plan that
/// goes on never lacks its lead slot.
pub fn planner_slot_free(under_cap: usize, all: usize, max_leads: usize) -> bool {
    under_cap < PLAN_CAP && all < max_leads
}

/// Whether a lead slot is free for a ready plan: a fast plan takes a reserved slot while the running fast plans are
/// below `fast_lane_leads`; otherwise [`capped_lead_load`] must be below `max_leads`.
pub fn lead_slot_free(
    fast: bool,
    load: usize,
    fast_load: usize,
    max_leads: usize,
    fast_lane_leads: usize,
) -> bool {
    (fast && fast_load < fast_lane_leads)
        || capped_lead_load(load, fast_load, fast_lane_leads) < max_leads
}

/// The portfolio rows in the order given (the caller orders them); `unreadable` names the plan directories
/// that could not be read, kept as read-only verdict nodes. With `holder` answering who
/// holds a role now and `project_id` this project's id. `roles` are the project's lead roles, so
/// `leads_live` is the count admission holds on: running plans plus live leads no running plan
/// accounts for. A ready plan is admissible when `listed`, this machine's list by plan directory, names it and no
/// hold stands. Lane freedom is not read here; `fgos slots` owns it.
#[allow(clippy::too_many_arguments)]
pub fn plans(
    plans: &[Plan],
    unreadable: &[String],
    holds: &std::collections::BTreeMap<String, String>,
    roles: &[String],
    project_handle: &str,
    project_id: &str,
    holder: &dyn Fn(&str) -> Holder,
    max_leads: usize,
    machine: &str,
    listed: &[String],
) -> PlansView {
    // One verdict for the whole view, over the same nodes the wake reads, so the two agree.
    let verdict = admission_verdict(plans, unreadable);
    let leads_live = lead_load(plans, roles, project_handle, project_id, holder, machine);
    let fast_leads_live = fast_lead_load(plans, machine);
    let rows = plans
        .iter()
        .map(|p| {
            let name = lead_head_name(p, project_handle);
            let running = p.status == "running";
            let place = placement(p, machine);
            let elsewhere = running && matches!(place, Placement::Elsewhere(_));
            let lead_live = match (running && !elsewhere, p.lead.as_deref()) {
                (true, Some(role)) => match holder(role) {
                    Holder::Live { project_id: id } => Some(id == project_id),
                    Holder::NotLive => Some(false),
                    Holder::Unknown => None,
                },
                _ => None,
            };
            // No `host` and the named lead is not live here: held, not restarted.
            let host_unnamed = running && place == Placement::Unnamed && lead_live == Some(false);
            let phases: Vec<ParkedPhase> = p
                .phases
                .iter()
                .filter(|ph| running && !elsewhere && ph.status == "parked")
                .map(|ph| {
                    let (reason, lifts) = ph
                        .parked
                        .as_ref()
                        .map_or((String::new(), String::new()), |k| {
                            (k.reason.clone(), k.lifts.clone())
                        });
                    ParkedPhase {
                        phase: ph.id.clone(),
                        reason,
                        lifts,
                    }
                })
                .collect();
            let (parked, parked_some) = if running && !elsewhere && all_parked(p) {
                (Some(phases), Vec::new())
            } else {
                (None, phases)
            };
            // An all-parked plan keeps `leadLive` (who lifts the park depends on it); the
            // `parked` field, not a hidden `leadLive`, keeps it out of restart.
            let lead_live = lead_live.filter(|_| !host_unnamed);
            PlanRow {
                dir: p.dir.clone(),
                status: p.status.clone(),
                priority: p.priority.clone(),
                admissible: p.status == "ready"
                    && listed.contains(&p.dir)
                    && !holds.contains_key(&p.dir),
                held: holds.get(&p.dir).filter(|_| p.status == "ready").cloned(),
                overlaps: if p.status == "ready" {
                    plan_overlaps(&verdict, p, plans, &|o| o.status == "running")
                } else {
                    Vec::new()
                },
                head_name: name,
                lead_live,
                lead_unnamed: running && !elsewhere && p.lead.is_none(),
                host: p.host.clone(),
                running_elsewhere: elsewhere,
                host_unnamed,
                parked,
                parked_some,
            }
        })
        .collect();
    PlansView {
        rows,
        leads_live,
        fast_leads_live,
        max_leads,
    }
}

/// The asker of an answered question, from the question store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asker {
    /// `head:<persona>-<name>`.
    pub role: String,
    pub persona: String,
    /// The machine the asker's session runs on; `None` when the question's record names none.
    pub machine: Option<String>,
}
pub trait Askers {
    fn asker(&self, question_id: &str) -> Option<Asker>;
    /// This machine's id, to tell a local asker from another machine's.
    fn here(&self) -> Option<String>;
}

/// The session the supervisor starts for an answered question: the asker's own persona and name,
/// so it runs under the asker's role (which lets it ack or cancel) and its opening names the
/// question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Successor {
    pub persona: String,
    pub name: String,
    pub for_question: String,
}

pub fn successor(askers: &dyn Askers, event: &RaisedEvent) -> Option<Successor> {
    if event.kind != "question-answered" {
        return None;
    }
    let asker = askers.asker(&event.subject)?;
    // An answered question of another machine's asker is that machine's supervisor's to continue: this one has no
    // session of that head to start in its place.
    if let (Some(there), Some(here)) = (&asker.machine, askers.here()) {
        if *there != here {
            return None;
        }
    }
    let rest = asker.role.strip_prefix("head:")?;
    let name = rest
        .strip_prefix(asker.persona.as_str())?
        .strip_prefix('-')?;
    if name.is_empty() {
        return None;
    }
    Some(Successor {
        persona: asker.persona,
        name: name.to_owned(),
        for_question: event.subject.clone(),
    })
}

/// An unhandled event, with its successor when it is an answered question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedEvent {
    pub event: RaisedEvent,
    pub successor: Option<Successor>,
}

pub fn queue(queue: &dyn Drain, askers: &dyn Askers) -> Result<Vec<QueuedEvent>, QueueError> {
    Ok(for_supervisor(queue.unhandled()?, queue.cleanup_digested())
        .into_iter()
        .map(|event| QueuedEvent {
            successor: successor(askers, &event),
            event,
        })
        .collect())
}

/// Close `ids` as handled by `by`; returns how many this call closed.
pub fn handled(queue: &dyn Drain, ids: &[String], by: &str) -> Result<usize, QueueError> {
    queue.mark_handled(ids, by)
}

/// `Ok` when the queue is empty (the request route then stops the caller); refuses
/// `events-unhandled` with the count otherwise.
pub fn done(queue: &dyn Drain) -> Result<(), QueueError> {
    let left = for_supervisor(queue.unhandled()?, queue.cleanup_digested()).len();
    if left > 0 {
        return Err(QueueError {
            code: "events-unhandled",
            detail: format!("{left} unhandled"),
        });
    }
    Ok(())
}

impl QueuedEvent {
    /// The verb's JSON shape.
    pub fn to_json(&self) -> serde_json::Value {
        let e = &self.event;
        let mut v = serde_json::json!({
            "id": e.id, "kind": e.kind, "ref": e.subject, "ts": e.ts,
            "reason": e.reason, "nextCommand": e.next_command,
        });
        if let Some(s) = &self.successor {
            v["successor"] = serde_json::json!({
                "persona": s.persona, "name": s.name, "forQuestion": s.for_question,
            });
        }
        v
    }
}

impl PlansView {
    pub fn to_json(&self) -> serde_json::Value {
        let rows: Vec<_> = self
            .rows
            .iter()
            .map(|r| {
                let mut v = serde_json::json!({
                    "dir": r.dir, "status": r.status, "priority": r.priority,
                    "admissible": r.admissible, "headName": r.head_name,
                });
                if let Some(held) = &r.held {
                    v["held"] = held.clone().into();
                }
                if !r.overlaps.is_empty() {
                    v["overlaps"] = r
                        .overlaps
                        .iter()
                        .map(|(plan, paths)| serde_json::json!({"plan": plan, "paths": paths}))
                        .collect();
                }
                if let Some(live) = r.lead_live {
                    v["leadLive"] = live.into();
                }
                if r.lead_unnamed {
                    v["leadUnnamed"] = true.into();
                }
                if let Some(host) = &r.host {
                    v["host"] = host.clone().into();
                }
                if r.running_elsewhere {
                    v["runningElsewhere"] = true.into();
                }
                if r.host_unnamed {
                    v["hostUnnamed"] = true.into();
                }
                let phases = |list: &[ParkedPhase]| {
                    list.iter()
                        .map(|k| {
                            serde_json::json!({"phase": k.phase, "reason": k.reason, "lifts": k.lifts})
                        })
                        .collect()
                };
                if let Some(parked) = &r.parked {
                    v["parked"] = phases(parked);
                }
                if !r.parked_some.is_empty() {
                    v["parkedSome"] = phases(&r.parked_some);
                }
                v
            })
            .collect();
        serde_json::json!({
            "plans": rows,
            "leadsLive": self.leads_live,
            "fastLeadsLive": self.fast_leads_live,
            "maxLeads": self.max_leads,
        })
    }
}

/// `done`'s answer.
pub fn done_json() -> serde_json::Value {
    serde_json::json!({"done": true})
}

//! The wake door admits ready plans within caps, then starts the project's supervisor only for
//! events that still need judgement. Unknown Identity never means free. Every call and each
//! admission decision records an `fgos.supervisor.wake` span.
use crate::{
    keeper::{self, Action, Decision, Raise},
    portfolio::RefusedItem,
    portfolio::{
        admission_hold, admission_verdict, collisions, head_name, supervisor_name, Plan, Verdict,
    },
    pull_notice::{notices, GoalLimits, PULL_JUMP},
    pull_order::{commitment_hold, flow_targets, pull_order, Pull, PullFacts, Work, PLAN},
    queue::{for_supervisor, Queue, QueueError, Raised, RaisedEvent},
    supervisor::{fast_lead_load, lead_load, lead_slot_free},
};
use std::collections::BTreeSet;

/// The event kinds that only mean "capacity changed": they matter only when a plan can start.
pub const CAPACITY_KINDS: [&str; 1] = ["lane-freed"];

/// The queue as the wake door and the supervisor verbs see it; `Queue` is the real one.
pub trait Drain {
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError>;
    fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError>;
    /// Raise `events`; an id the queue already holds (handled or not) answers `Duplicate` and is not raised again.
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError>;
    /// Whether the daily digest has a recipient, so cleanup findings are not the supervisor's.
    fn cleanup_digested(&self) -> bool {
        false
    }
}
impl Drain for Queue {
    fn cleanup_digested(&self) -> bool {
        Queue::cleanup_digested(self)
    }
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        Queue::unhandled(self)
    }
    fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError> {
        Queue::mark_handled(self, ids, by)
    }
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        Queue::raise(self, events)
    }
}

/// This project's id and handle, as the identity crate's project read answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfo {
    pub id: String,
    pub handle: String,
}
pub trait Project {
    /// `None` when the project has no id.
    fn project(&self) -> Option<ProjectInfo>;
}

/// Who holds a role right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holder {
    Live { project_id: String },
    NotLive,
    Unknown,
}
pub trait Identity {
    fn holder(&self, role: &str) -> Holder;
    /// All lead head roles in this project, including holders whose liveness is unknown.
    /// A directory that cannot be read refuses rather than reporting no leads.
    fn lead_roles(&self, project_id: &str) -> Result<Vec<String>, String>;
}

/// Starts a session. The adapter runs `<host> session start <persona> --name <name>` with the
/// environment a timer start needs. `Err` carries the host's code.
pub trait StartSession {
    fn start(&self, persona: &str, name: &str) -> Result<(), String>;
}

/// Whether a head is between turns. Anything the host cannot tell is `Unknown`, never `Idle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Idle,
    /// Mid-turn, or waiting on a running request ticket.
    Busy,
    /// The head's login is expired: the agent CLI's pane shows its dead-login wording. Such a head
    /// can neither work nor write a handoff, so it is not live for a wake.
    LoggedOut,
    Unknown,
}

/// Stops a session. The adapter runs `<host> session stop supervisor --name <name>`, which writes
/// `retiredAt`; `activity` reads the head's agent status and its request tickets, never screen text.
pub trait StopSession {
    fn activity(&self, persona: &str, name: &str) -> Activity;
    /// `Err` carries the host's code.
    fn stop(&self, persona: &str, name: &str) -> Result<(), String>;
    /// Whether the host confirmed the head's request socket dead (or its host scope gone): it can never answer a
    /// request again. `false` when the host cannot tell; an adapter that cannot confirm keeps the default.
    fn socket_confirmed_dead(&self, _persona: &str, _name: &str) -> bool {
        false
    }
}

/// A head the wake may stop: between turns, or one whose socket the host confirmed dead while its activity could not
/// be read (a dead socket leaves no pane to read). A `Busy` head is never stopped, dead socket or not: an in-progress
/// land must finish.
fn stoppable(stop: &dyn StopSession, persona: &str, name: &str) -> bool {
    stoppable_from(stop, stop.activity(persona, name), persona, name)
}

fn stoppable_from(stop: &dyn StopSession, activity: Activity, persona: &str, name: &str) -> bool {
    match activity {
        Activity::Idle => true,
        Activity::Unknown => stop.socket_confirmed_dead(persona, name),
        Activity::Busy | Activity::LoggedOut => false,
    }
}

/// The plans the supervisor could start, over the portfolio reader.
pub trait Portfolio {
    /// One trunk snapshot: readable plans and refused ready-plan directories requiring judgement.
    fn read(&self) -> Result<(Vec<Plan>, Vec<String>), String>;
    /// The same snapshot with every unreadable plan directory (kept as read-only verdict nodes) apart from the
    /// subset requiring judgement. A reader that cannot tell them apart reports its refused directories as both.
    fn read_all(&self) -> Result<PortfolioSnapshot, String> {
        self.read()
            .map(|(plans, refused)| (plans, refused.clone(), refused))
    }
}

/// `(plans, unreadable directories, unreadable directories requiring judgement)`.
pub type PortfolioSnapshot = (Vec<Plan>, Vec<String>, Vec<String>);

/// Admission's config and machine seat snapshot, read only through their owning doors.
#[derive(Debug, Clone)]
pub struct Capacity {
    pub max_leads: usize,
    /// `supervisor.fastLaneLeads`: lead slots reserved for `lane: fast` plans, outside `max_leads`.
    pub fast_lane_leads: usize,
    /// Head seats this project would get now; while the machine has no level, its free worker seats.
    pub head_seats: usize,
    /// Lead roles of running plans that are due but have no seat yet ([`crate::sources::due_unseated`]); empty while
    /// the machine has no level.
    pub due_leads: BTreeSet<String>,
}

/// What keeps a held lead or planner from starting, as far as room goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatWait {
    /// No seat or start budget.
    Seat,
    /// The machine is below a memory or disk floor.
    Floor,
}

/// A lead or planner role held for room in this run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldHead {
    pub role: String,
    pub wait: SeatWait,
}

/// What one run learned about the heads waiting for room: the input of the host's head markers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeatPass {
    pub held: Vec<HeldHead>,
    /// Roles whose start failed for a reason other than a full pool.
    pub failed: Vec<String>,
    /// Every ready plan was judged and the keeper pass ended without an error: a head not in `held` waits no more.
    pub complete: bool,
}

/// The room a hold reason says is missing; `None` for a hold that is no matter of room.
fn seat_wait(reason: &str) -> Option<SeatWait> {
    if reason.starts_with("held-low-") {
        return Some(SeatWait::Floor);
    }
    [
        "held-no-lane",
        keeper::RESOURCE_HELD,
        keeper::START_CAP,
        keeper::POOL_FULL,
    ]
    .contains(&reason)
    .then_some(SeatWait::Seat)
}

/// Why an admission publication was refused: the door's code, and the backlog items it refused with the rule each
/// broke (empty when the refusal names none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmitRefusal {
    pub code: String,
    pub items: Vec<RefusedItem>,
}

impl From<String> for AdmitRefusal {
    fn from(code: String) -> Self {
        Self {
            code,
            items: Vec::new(),
        }
    }
}

impl From<&str> for AdmitRefusal {
    fn from(code: &str) -> Self {
        code.to_owned().into()
    }
}

/// The plan directories the allocator listed for this machine, top first, and why a plan it does not name is held.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MachineList {
    pub plans: Vec<String>,
    pub unlisted: String,
}

/// Why a start is not on this machine's list: the allocator has not listed it, or the list cannot be trusted to be
/// current. A machine whose seat holder is silent goes on with the list it has.
pub const NOT_LISTED: &str = "held-not-listed";
pub const NO_SEAT_HOLDER: &str = "held-no-seat-holder";
pub const LIST_STALE: &str = "held-list-older-than-takeover";
pub const STORE_BEHIND: &str = "held-store-behind";
pub const ORIGIN_UNREACHABLE: &str = "held-origin-unreachable";

pub trait Admission {
    fn capacity(&self) -> Result<Capacity, String>;
    /// This machine's Identity id (never a hostname); a plan's `host` is compared with it.
    fn machine(&self) -> Result<String, String>;
    /// Publish running status and the lead role through the existing paths land door. A stale
    /// plan or failed publication refuses. The wake starts no lead: the keeper's plans source
    /// starts the lead of a plan this made `running`.
    fn admit(&self, plan: &Plan, role: &str) -> Result<(), AdmitRefusal>;
    /// The work-item record as admission and the pull read it, with the discussion sources of the discussions
    /// `plans` name. Unreadable refuses: an unread record never means "no commitment".
    fn work(&self, plans: &[Plan]) -> Result<Work, String>;
    /// This machine's list as the ledger holds it: admission takes plans from it only.
    fn list(&self) -> Result<MachineList, String>;
    /// The goal-list limits the pull's reminder reads (`supervisor.goalListMinActive`, `supervisor.goalListReviewDays`).
    fn goal_limits(&self) -> Result<GoalLimits, String>;
    /// Why this machine has no room for another lead now: the measured free memory or disk against its floor,
    /// naming both; `None` when both floors are met or a fact is unknown.
    fn capacity_hold(&self) -> Option<String> {
        None
    }
    /// Sets this project's waiting head markers to what `pass` learned.
    fn mark_held(&self, _pass: &SeatPass) {}
}

/// Admits `plan` as `role` through the record: the plan must still be `ready` there (`admission-plan-stale`
/// otherwise), the claim `plan:<dir>` is taken at `base` (refusals keep the door's text, `held-other-machine:<host>`
/// or `held-claimed:<role>`), and only then `running` is written. No file is written and nothing is committed; a
/// refusal means the caller starts no session. `why` is recorded with the claim when the admission differs from the
/// owner lens's advice (`admitted-order:<code>`, so a supervisor take never needs a person).
pub fn admit_on_record(
    record: &dyn crate::portfolio::ArtifactRecord,
    plan: &Plan,
    role: &str,
    base: &str,
    why: &str,
) -> Result<(), AdmitRefusal> {
    let address = format!("plan:{}", plan.dir);
    let facts = record.artifacts()?.remove(&address).unwrap_or_default();
    if facts.status.as_deref() != Some("ready") {
        return Err("admission-plan-stale".into());
    }
    match record.claim(&address, role, Some(base), why) {
        Ok(()) => {}
        // A claim this role already holds (an earlier wake claimed, then failed to write `running`) is ours.
        Err(refusal) if refusal == format!("held-claimed:{role}") => {}
        Err(refusal) => return Err(refusal.into()),
    }
    record.set_status(&address, "running")?;
    Ok(())
}

/// The last start attempt and the consecutive failures since the last success.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WakeState {
    pub last_attempt: Option<i64>,
    pub failures: u32,
}
/// `.fgos/runtime/supervision/wake.json`, written atomically by the adapter.
pub trait WakeLog {
    /// Missing or unreadable reads as the default (no attempt yet).
    fn load(&self) -> WakeState;
    fn save(&self, state: WakeState) -> Result<(), String>;
}

pub trait Clock {
    fn now(&self) -> i64;
}

/// The `fgos.supervisor.wake` span: `trigger` and `outcome` attrs on the trigger's `event` subject (a queue event or row id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WakeSpan {
    pub name: &'static str,
    pub subject: String,
    pub trigger: String,
    pub outcome: &'static str,
    /// The refusal code, or admission's reason code (including `start-failed:<host code>`).
    /// Admission reuses this string attribute so the span stays inside its registered vocabulary.
    pub error: String,
}
pub trait Telemetry {
    fn emit(&self, span: &WakeSpan);
}

pub struct Ports<'a> {
    pub project: &'a dyn Project,
    pub identity: &'a dyn Identity,
    pub start: &'a dyn StartSession,
    pub stop: &'a dyn StopSession,
    pub portfolio: &'a dyn Portfolio,
    pub admission: &'a dyn Admission,
    pub queue: &'a dyn Drain,
    pub log: &'a dyn WakeLog,
    pub clock: &'a dyn Clock,
    pub telemetry: &'a dyn Telemetry,
}

/// The wake door's composition seam. Existing callers supply admission ports alone; the source
/// adapters supply `ScheduledPorts` to run the keeper through the same door, after admission.
pub trait WakeContext {
    fn admission_ports(&self) -> &Ports<'_>;
    fn keeper_ports(&self) -> Option<&crate::keeper::Ports<'_>> {
        None
    }
    /// Closes the events nobody has to act on ([`crate::moot`]), after admission and the keeper ran and before the
    /// supervisor is considered.
    fn close_moot(&self) {}
}
impl WakeContext for Ports<'_> {
    fn admission_ports(&self) -> &Ports<'_> {
        self
    }
}

pub struct ScheduledPorts<'a> {
    pub admission: &'a Ports<'a>,
    pub keeper: crate::keeper::Ports<'a>,
    pub moot: &'a dyn Fn(),
}
impl WakeContext for ScheduledPorts<'_> {
    fn admission_ports(&self) -> &Ports<'_> {
        self.admission
    }
    fn keeper_ports(&self) -> Option<&crate::keeper::Ports<'_>> {
        Some(&self.keeper)
    }
    fn close_moot(&self) {
        (self.moot)()
    }
}

impl Raise for Queue {
    fn raise(&self, decision: &Decision, now: i64) -> Result<(), String> {
        let Action::Raise { event, id } = &decision.action else {
            return Err("keeper-not-a-raise".into());
        };
        let seconds = u64::try_from(now).map_err(|_| "keeper-invalid-now")?;
        Queue::raise(
            self,
            vec![RaisedEvent {
                // Keep domain IDs containing ':' distinct even when their logical display keys match.
                id: crate::queue::event_id(
                    "keeper",
                    &serde_json::to_string(&(&decision.item, &decision.step))
                        .map_err(|e| e.to_string())?,
                    id,
                ),
                kind: event.clone(),
                subject: format!("{}:{}", decision.item, decision.step),
                ts: fgos_identity::text::iso_utc(seconds, 0),
                reason: decision.reason.clone(),
                next_command: String::new(),
            }],
        )
        .map(|_| ())
        .map_err(|e| format!("{}: {}", e.code, e.detail))
    }
}

/// Execute the pure keeper's decisions through the wake door's ports. Any unreadable history,
/// failed raise, failed journal write or failed player effect refuses rather than guessing
/// capacity or losing an alarm.
pub fn run_keeper(ports: &keeper::Ports, now: i64) -> Result<Vec<Decision>, String> {
    keeper_pass(ports, now, &mut SeatPass::default())
}

/// [`run_keeper`], adding to `seats` the heads it held for room and the head starts that failed.
fn keeper_pass(
    ports: &keeper::Ports,
    now: i64,
    seats: &mut SeatPass,
) -> Result<Vec<Decision>, String> {
    let (records, caps) = ports.snapshot.read()?;
    let past = ports.history.read()?;
    let head_of = |d: &Decision| match caps.takes.get(&(d.item.clone(), d.step.clone())) {
        Some(keeper::Seat::Head(role)) => Some(role.clone()),
        _ => None,
    };
    let judged = keeper::judge(&records, &past, &caps);
    // Every hold in force is read, the unchanged ones too.
    for d in judged.iter().filter(|d| d.action == Action::Hold) {
        if let (Some(role), Some(wait)) = (head_of(d), seat_wait(&d.reason)) {
            seats.held.push(HeldHead { role, wait });
        }
    }
    let decisions = keeper::changed(judged, &past);
    for d in &decisions {
        if matches!(d.action, Action::Raise { .. }) {
            ports.raise.raise(d, now)?;
            ports.history.record(d)?;
        } else {
            let need = matches!(d.action, Action::Start | Action::Wake)
                .then(|| {
                    records
                        .iter()
                        .find(|r| {
                            r.record.outcome.is_none()
                                && r.record.item == d.item
                                && r.record.step == d.step
                        })
                        .and_then(|r| r.record.needs.as_ref())
                        .ok_or("keeper-needs-missing")
                })
                .transpose()?;
            if let (Action::Start, Some(need)) = (&d.action, need) {
                // A start refused its claim is a hold, written once per reason.
                if let Err(reason) = ports.players.claim(d, need) {
                    let hold = Decision {
                        action: Action::Hold,
                        reason,
                        ..d.clone()
                    };
                    let last = past
                        .iter()
                        .rev()
                        .find(|p| p.item == d.item && p.step == d.step);
                    if last != Some(&hold) {
                        ports.history.record(&hold)?;
                    }
                    continue;
                }
            }
            ports.history.record(d)?;
            if let Some(need) = need {
                match d.action {
                    Action::Start => match ports.players.start(d, need) {
                        Ok(()) => {}
                        // A full pool is a wait, not a broken pass: the hold gives the round back, go on.
                        Err(e) if is_pool_full(&e) => {
                            ports.history.record(&Decision {
                                action: Action::Hold,
                                reason: keeper::POOL_FULL.to_owned(),
                                ..d.clone()
                            })?;
                            if let Some(role) = head_of(d) {
                                seats.held.push(HeldHead {
                                    role,
                                    wait: SeatWait::Seat,
                                });
                            }
                        }
                        Err(e) => {
                            seats.failed.extend(head_of(d));
                            return Err(e);
                        }
                    },
                    Action::Wake => match ports.players.wake(d, need) {
                        Ok(()) => {}
                        // A full share is the recipient's backlog, not a broken pass: record the hold, go on.
                        Err(e) if e.contains("sender-share-full") => {
                            ports.history.record(&Decision {
                                action: Action::Hold,
                                reason: format!("mail-full:{}", need.reference),
                                ..d.clone()
                            })?;
                        }
                        Err(e) => return Err(e),
                    },
                    _ => unreachable!(),
                }
            }
        }
    }
    Ok(decisions)
}

/// Whether a start's refusal is the seat pool's: the code alone, or followed by `: <why>`.
fn is_pool_full(refusal: &str) -> bool {
    refusal
        .strip_prefix(keeper::POOL_FULL)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
}

/// The wake settings, from `watcher.*` config.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub active_interval_sec: i64,
    pub idle_interval_sec: i64,
    pub overdue_factor: i64,
    pub wake_failure_limit: u32,
}

/// What a call to `wake` decided: the vocabulary of `observe-kinds.json` `fgos.supervisor.outcome`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WakeOutcome {
    Started,
    AlreadyLive,
    Starting,
    NothingUnhandled,
    NothingAdmissible,
    IdentityUnknown,
    RoleHeldOtherProject,
    ProjectIdMissing,
    /// The refusal code of the port that failed: the host's start, or the queue or wake log that
    /// blocked a start. The outcome vocabulary has no value for a failed queue read or close.
    StartFailed(String),
    Backoff,
}

/// What `stop_stuck` decided about a supervisor that left events unhandled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StuckOutcome {
    /// The idle live supervisor was stopped; the next tick starts a fresh one.
    Stopped,
    /// Live but busy or unknown: left alone, the notification already went out.
    Kept,
    /// No live supervisor of this project: nothing to stop.
    NotLive,
    /// The host's refusal code.
    Failed(String),
}
impl WakeOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            WakeOutcome::Started => "started",
            WakeOutcome::AlreadyLive => "already-live",
            WakeOutcome::Starting => "starting",
            WakeOutcome::NothingUnhandled => "nothing-unhandled",
            WakeOutcome::NothingAdmissible => "nothing-admissible",
            WakeOutcome::IdentityUnknown => "identity-unknown",
            WakeOutcome::RoleHeldOtherProject => "role-held-other-project",
            WakeOutcome::ProjectIdMissing => "project-id-missing",
            WakeOutcome::StartFailed(_) => "start-failed",
            WakeOutcome::Backoff => "backoff",
        }
    }
}

/// The role the project's supervisor head holds.
pub fn supervisor_role(handle: &str) -> String {
    format!("head:supervisor-{}", supervisor_name(handle))
}

/// What `wake` was asked about: the watcher's trigger and the row it came from.
#[derive(Debug, Clone, Copy)]
pub struct Trigger<'a> {
    pub trigger: &'a str,
    pub subject: &'a str,
}

/// Stop this project's supervisor when it is live and idle yet its queue is not shrinking.
/// A busy or unknown head is never stopped: an in-progress land must finish.
pub fn stop_stuck(ports: &Ports, trigger: Trigger) -> StuckOutcome {
    let Some(project) = ports.project.project() else {
        return StuckOutcome::NotLive;
    };
    match ports.identity.holder(&supervisor_role(&project.handle)) {
        Holder::Live { project_id } if project_id == project.id => {}
        _ => return StuckOutcome::NotLive,
    }
    let name = supervisor_name(&project.handle);
    if !stoppable(ports.stop, "supervisor", &name) {
        return StuckOutcome::Kept;
    }
    if let Err(code) = ports.stop.stop("supervisor", &name) {
        return StuckOutcome::Failed(code);
    }
    ports.telemetry.emit(&WakeSpan {
        name: "fgos.supervisor.wake",
        subject: trigger.subject.to_owned(),
        trigger: trigger.trigger.to_owned(),
        outcome: "stopped-stuck",
        error: String::new(),
    });
    StuckOutcome::Stopped
}

/// The persona and name a finished lead is stopped under: a `head:lead-<name>` role is the head
/// `lead` `<name>`; a short `lead:<LANE>` role has no head name, so the role itself is the name
/// (the host's `session stop` resolves it through Identity).
fn lead_target(role: &str) -> Option<(&str, &str)> {
    match role.strip_prefix("head:lead-") {
        Some(name) if !name.is_empty() => Some(("lead", name)),
        _ if is_short_lead_role(role) => Some(("lead", role)),
        _ => None,
    }
}

/// A hand-started lead's short role: `lead:` and 1-64 of `[A-Za-z0-9_-]`. The host's `session stop` accepts the same
/// pattern (`is_short_lead_role` in `apps/fgos/src/wiring/head_session/stop.rs`).
pub fn is_short_lead_role(role: &str) -> bool {
    role.strip_prefix("lead:").is_some_and(|lane| {
        (1..=64).contains(&lane.len())
            && lane
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}

/// Stop the leads whose work is finished: the lead of a `done` plan. A planner is never stopped here, since a landed
/// plan may still wait for the owner's approval; it ends itself or a coordinator stops it. Only a live head of this
/// project that is `Idle` (or whose socket the host confirmed dead) is stopped; `Busy`, `Unknown` and a failed stop
/// leave it for the next wake. Never blocks the start decision.
fn close_finished(ports: &Ports, trigger: Trigger, plans: &[Plan], done: &[String]) {
    let Some(project) = ports.project.project() else {
        return;
    };
    let is_done = |plan: &Plan| plan.status == "done" || done.contains(&plan.dir);
    // A lane session that moved on to another plan keeps its role: a role that leads any plan not yet done is not finished.
    let still_leading: Vec<&String> = plans
        .iter()
        .filter(|p| !is_done(p))
        .filter_map(|p| p.lead.as_ref())
        .collect();
    let mut targets: Vec<(String, String, String)> = Vec::new();
    for plan in plans {
        if is_done(plan) {
            if let Some(role) = plan.lead.as_ref().filter(|r| !still_leading.contains(r)) {
                if let Some((persona, name)) = lead_target(role) {
                    targets.push((role.clone(), persona.to_owned(), name.to_owned()));
                }
            }
        }
    }
    let mut seen: Vec<String> = Vec::new();
    for (role, persona, name) in targets {
        if seen.contains(&role) {
            continue;
        }
        seen.push(role.clone());
        match ports.identity.holder(&role) {
            Holder::Live { project_id } if project_id == project.id => {}
            _ => continue,
        }
        if !stoppable(ports.stop, &persona, &name) {
            continue;
        }
        // The span names the stopped head, not the trigger row; a refusal is recorded with its code.
        let (outcome, error) = match ports.stop.stop(&persona, &name) {
            Ok(()) => ("stopped-finished", String::new()),
            Err(code) => ("stop-failed", code),
        };
        ports.telemetry.emit(&WakeSpan {
            name: "fgos.supervisor.wake",
            subject: role,
            trigger: trigger.trigger.to_owned(),
            outcome,
            error,
        });
    }
}

/// What the admission and keeper pass of one run left for the wake's own decision.
struct Pass {
    needs_judgement: bool,
    held_full: bool,
    keeper_error: Option<String>,
}

/// Admission and the keeper without the supervisor decision, for a run that woke nobody: it starts and replaces no
/// supervisor, so a head waiting for a seat is started when one frees without an event. A refused publication is in
/// the telemetry and is tried again on the next run.
pub fn admit_waiting(context: &impl WakeContext, trigger: Trigger) {
    let pass = admit_and_keep(context, trigger);
    if let Some(code) = pass.keeper_error {
        context.admission_ports().telemetry.emit(&WakeSpan {
            name: "fgos.supervisor.wake",
            subject: trigger.subject.to_owned(),
            trigger: trigger.trigger.to_owned(),
            outcome: "nothing-admissible",
            error: code,
        });
    }
}

fn admit_and_keep(context: &impl WakeContext, trigger: Trigger) -> Pass {
    let ports = context.admission_ports();
    let mut held_full = false;
    let mut seats = SeatPass::default();
    let needs_judgement = match ports.portfolio.read_all() {
        Ok((plans, unreadable, refused)) => {
            let done: Vec<String> = plans
                .iter()
                .filter(|p| p.status == "done")
                .map(|p| p.dir.clone())
                .collect();
            close_finished(ports, trigger, &plans, &done);
            let skippable = only_capacity_events(ports);
            let (judgement, held) = admit_ready(
                ports,
                trigger,
                plans,
                &done,
                &unreadable,
                &refused,
                skippable,
                &mut seats,
            );
            held_full = held;
            judgement
        }
        Err(_) => true,
    };
    let keeper_result = context
        .keeper_ports()
        .map(|keeper| keeper_pass(keeper, ports.clock.now(), &mut seats))
        .transpose();
    seats.complete &= matches!(keeper_result, Ok(Some(_)));
    ports.admission.mark_held(&seats);
    let keeper_error = keeper_result.err();
    if let (Some(code), Some(keeper)) = (&keeper_error, context.keeper_ports()) {
        let failure = Decision {
            item: "keeper".into(),
            step: trigger.subject.into(),
            action: Action::Raise {
                event: "needs-judgement".into(),
                id: format!("keeper-failed:{}:{code}", trigger.subject),
            },
            reason: format!("keeper-failed:{code}"),
        };
        let already_recorded = keeper.history.read().is_ok_and(|past| {
            past.iter()
                .rev()
                .find(|d| d.item == failure.item && d.step == failure.step)
                == Some(&failure)
        });
        // Even a broken raise/history port must not bypass judgement of the existing queue.
        if !already_recorded && keeper.raise.raise(&failure, ports.clock.now()).is_ok() {
            let _ = keeper.history.record(&failure);
        }
    }
    Pass {
        needs_judgement,
        held_full,
        keeper_error,
    }
}

/// Start the supervisor if there is work for it and none is live.
pub fn wake(context: &impl WakeContext, settings: &Settings, trigger: Trigger) -> WakeOutcome {
    let ports = context.admission_ports();
    let Pass {
        needs_judgement,
        held_full,
        keeper_error,
    } = admit_and_keep(context, trigger);
    context.close_moot();
    let outcome = decide(ports, settings, needs_judgement || keeper_error.is_some());
    // One hold for the wake, never one per held plan: admission was skipped and nothing else was left to do.
    let span_outcome = if held_full && outcome == WakeOutcome::NothingAdmissible {
        "held-max-leads"
    } else {
        outcome.as_str()
    };
    ports.telemetry.emit(&WakeSpan {
        name: "fgos.supervisor.wake",
        subject: trigger.subject.to_owned(),
        trigger: trigger.trigger.to_owned(),
        outcome: span_outcome,
        error: match &outcome {
            WakeOutcome::StartFailed(code) => code.clone(),
            _ => keeper_error.unwrap_or_default(),
        },
    });
    outcome
}

/// Whether every unhandled event is a capacity kind the watcher closes without judgement (and there is one).
fn only_capacity_events(ports: &Ports) -> bool {
    ports.queue.unhandled().is_ok_and(|events| {
        let events = for_supervisor(events, ports.queue.cleanup_digested());
        !events.is_empty()
            && events.iter().all(|e| {
                CAPACITY_KINDS.contains(&e.kind.as_str())
                    || e.kind == "plan-became-ready"
                    || e.kind == PULL_JUMP
            })
    })
}

/// Admit in portfolio order before considering an LLM wake. Holds are final capacity decisions;
/// an unreadable or unclassifiable plan and a failed side effect leave the event for judgement.
///
/// Answers `(judgement, held_full)`. With `skippable` (the wake holds capacity events only) and every lead slot taken,
/// the first ready plan's own facts end admission: no per-plan hold is written, the wake records one `held-max-leads`.
/// The slot count comes from the record, so a plan closed in this wake's portfolio read has freed its slot.
#[allow(clippy::too_many_arguments)]
fn admit_ready(
    ports: &Ports,
    trigger: Trigger,
    mut plans: Vec<Plan>,
    done: &[String],
    unreadable: &[String],
    refused: &[String],
    skippable: bool,
    seats: &mut SeatPass,
) -> (bool, bool) {
    // Judgement comes from the refused ready plans only; every unreadable directory is still a verdict node.
    let mut judgement = !refused.is_empty();
    // One portfolio verdict per wake: unreadable directories stay read-only nodes, so a `blockedBy` on one is
    // not dangling.
    let verdict = admission_verdict(&plans, unreadable);
    let Some(project) = ports.project.project() else {
        return (false, false);
    };
    let work = match ports.admission.work(&plans) {
        Ok(work) => work,
        Err(code) => {
            ports.telemetry.emit(&WakeSpan {
                name: "fgos.supervisor.wake",
                subject: format!("plan:{}", plans.first().map_or("", |p| p.dir.as_str())),
                trigger: trigger.trigger.to_owned(),
                outcome: "nothing-admissible",
                error: code,
            });
            return (true, false);
        }
    };
    let incidents = incident_items(ports.queue, &work);
    let targets = flow_targets(&plans, &work);
    let list = match ports.admission.list() {
        Ok(list) => list,
        Err(code) => {
            ports.telemetry.emit(&WakeSpan {
                name: "fgos.supervisor.wake",
                subject: trigger.subject.to_owned(),
                trigger: trigger.trigger.to_owned(),
                outcome: "nothing-admissible",
                error: code,
            });
            return (true, false);
        }
    };
    // This machine's list, top first; a plan it does not name is judged after, and starts nothing.
    let place = |p: &Plan| {
        list.plans
            .iter()
            .position(|dir| *dir == p.dir)
            .unwrap_or(usize::MAX)
    };
    plans.sort_by_cached_key(|p| (place(p), p.created.clone(), p.dir.clone()));
    let mut admitted = BTreeSet::new();
    let mut complete = true;
    for i in 0..plans.len() {
        if plans[i].status != "ready" {
            continue;
        }
        let name = head_name(&project.handle, &plans[i].dir);
        let role = format!("head:lead-{name}");
        // Publication can wait on the land door. Re-read machine facts before every admission,
        // retaining this wake's reservations until the newly started heads acquire Identity roles.
        let facts = ports.admission.capacity().and_then(|capacity| {
            let machine = ports.admission.machine()?;
            // Identity must be readable: an unreadable directory never means free.
            let roles = ports.identity.lead_roles(&project.id)?;
            Ok((capacity, machine, roles))
        });
        let (capacity, machine, roles) = match facts {
            Ok(facts) => facts,
            Err(code) => {
                ports.telemetry.emit(&WakeSpan {
                    name: "fgos.supervisor.wake",
                    subject: format!("plan:{}", plans[i].dir),
                    trigger: trigger.trigger.to_owned(),
                    outcome: "nothing-admissible",
                    error: code,
                });
                judgement = true;
                complete = false;
                break;
            }
        };
        if skippable
            && admitted.is_empty()
            && no_lead_slot_free(&plans, &project, &machine, &roles, &capacity, ports)
        {
            // Every ready plan waits for a lead slot, which is no matter of room.
            seats.complete = true;
            return (judgement, true);
        }
        let mut outcome = "nothing-admissible";
        let mut publication_failed = false;
        let hold = commitment_hold(&plans[i], &work)
            .map(|reason| (reason, false))
            .or_else(|| {
                (!list.plans.contains(&plans[i].dir)).then(|| (list.unlisted.clone(), false))
            })
            .or_else(|| {
                ready_plan_hold(
                    ports.identity,
                    ports.admission,
                    &project,
                    &plans,
                    i,
                    done,
                    &verdict,
                    &AdmissionFacts {
                        capacity,
                        machine: &machine,
                        roles: &roles,
                        admitted: &admitted,
                    },
                )
            });
        let reason = if let Some((reason, needs_judgement)) = hold {
            judgement |= needs_judgement;
            if let Some(wait) = seat_wait(&reason) {
                seats.held.push(HeldHead {
                    role: role.clone(),
                    wait,
                });
            }
            reason
        } else {
            match ports.admission.admit(&plans[i], &role) {
                // The list is older than a claim or a pin made since: the door's own refusal, nothing to judge.
                Err(refused)
                    if refused.code.starts_with("held-") || refused.code == "item-pinned" =>
                {
                    refused.code
                }
                Err(refused) => {
                    judgement = true;
                    publication_failed = true;
                    // The door's code leads. When the door named backlog items, one `item=<id> rule=<rule>`
                    // pair for each follows alone; with none named, the plan file stands in as the item.
                    let code = &refused.code;
                    if refused.items.is_empty() {
                        format!(
                            "admission-claim-refused:{code} plan=plans/{}/plan.md source=[{}]",
                            plans[i].dir,
                            plans[i].source.join(",")
                        )
                    } else {
                        let mut record = format!("admission-claim-refused:{code}");
                        for named in &refused.items {
                            record.push_str(&format!(" item={} rule={}", named.item, named.rule));
                        }
                        record
                    }
                }
                Ok(()) => {
                    // Admission reserves the footprint, both budgets and a lane; it starts no lead. The keeper starts
                    // the lead of a running plan from the plans source (DB6 cut 1), after this admission.
                    plans[i].status = "running".to_owned();
                    plans[i].lead = Some(role.clone());
                    admitted.insert(role.clone());
                    outcome = "admitted";
                    "admitted".to_owned()
                }
            }
        };
        ports.telemetry.emit(&WakeSpan {
            name: "fgos.supervisor.wake",
            subject: format!("plan:{}", plans[i].dir),
            trigger: trigger.trigger.to_owned(),
            outcome,
            error: reason,
        });
        if publication_failed {
            complete = false;
            break;
        }
    }
    judgement |= match ports.admission.goal_limits() {
        Ok(limits) => !report_pull(
            ports.queue,
            &limits,
            &work,
            &targets,
            &incidents,
            Vec::new(),
            &[],
        ),
        Err(_) => true,
    };
    seats.complete = complete;
    (judgement, false)
}

/// Whether neither a normal nor a fast-lane lead slot is free, by the same count `ready_plan_hold` holds on.
fn no_lead_slot_free(
    plans: &[Plan],
    project: &ProjectInfo,
    machine: &str,
    roles: &[String],
    capacity: &Capacity,
    ports: &Ports,
) -> bool {
    let load = lead_load(
        plans,
        roles,
        &project.handle,
        &project.id,
        &|role| ports.identity.holder(role),
        machine,
    );
    let fast_load = fast_lead_load(plans, machine);
    [false, true].into_iter().all(|fast| {
        !lead_slot_free(
            fast,
            load,
            fast_load,
            capacity.max_leads,
            capacity.fast_lane_leads,
        )
    })
}

/// Raises `reports`, the jump reports of an allocator decision, then the owner reminders (D18, D19) over the pull at
/// stage `plan`: a jump held for room is "waiting across runs" once its first-sight mark was already raised by an
/// earlier one (`held_jumps` names the items held now). Answers whether every raise went through; a failed raise is
/// left for judgement, never a lost reminder.
pub fn report_pull(
    queue: &dyn Drain,
    limits: &GoalLimits,
    work: &Work,
    targets: &[String],
    incidents: &[String],
    reports: Vec<RaisedEvent>,
    held_jumps: &[String],
) -> bool {
    let marks: Vec<String> = reports.iter().map(|e| e.subject.clone()).collect();
    let Ok(answers) = queue.raise(reports) else {
        return false;
    };
    let waiting: Vec<String> = held_jumps
        .iter()
        .filter(|item| {
            marks.iter().zip(&answers).any(|(subject, answer)| {
                *subject == format!("work:{item}") && *answer == Raised::Duplicate
            })
        })
        .cloned()
        .collect();
    let pull: Pull = pull_order(
        &work.view,
        &PullFacts {
            now: &work.now,
            flow_targets: targets,
            incidents,
            signals: &work.signals,
        },
        PLAN,
    );
    let events: Vec<RaisedEvent> = notices(&work.view, &pull, &work.now, limits, &waiting)
        .iter()
        .map(|n| n.event(&work.now))
        .collect();
    queue.raise(events).is_ok()
}

/// The event kinds the pull raises itself; they name items but are no incident.
pub const PULL_KINDS: [&str; 2] = [PULL_JUMP, crate::pull_notice::OWNER_NOTICE];

/// The items open incidents on the queue name: an unhandled event (not one the pull raised) whose subject is an item
/// id, alone or as `work:<id>[#<gate>]`. An unreadable queue names none: incidents only move items up the order.
pub fn incident_items(queue: &dyn Drain, work: &Work) -> Vec<String> {
    let mut items: Vec<String> = queue
        .unhandled()
        .unwrap_or_default()
        .into_iter()
        .filter(|e| !PULL_KINDS.contains(&e.kind.as_str()))
        .filter_map(|e| {
            let subject = e.subject.strip_prefix("work:").unwrap_or(&e.subject);
            let id = subject.split('#').next().unwrap_or_default();
            work.view.items.contains_key(id).then(|| id.to_owned())
        })
        .collect();
    items.sort();
    items.dedup();
    items
}

/// The machine facts one admission decision reads, fresh before each plan, and the leads this wake already admitted.
pub struct AdmissionFacts<'a> {
    pub capacity: Capacity,
    pub machine: &'a str,
    pub roles: &'a [String],
    pub admitted: &'a BTreeSet<String>,
}

/// Why the ready plan `plans[i]` is held now, and whether that hold needs the supervisor's judgement; `None` when it
/// may be published. The one decision admission and the fast-lane door (`fgos supervisor fast-lane`) share: the
/// portfolio hold, the lead slot (`supervisor.fastLaneLeads` reserve before `supervisor.maxLeads`), a free seat,
/// the machine's capacity floors, then a collision or an unavailable lead role.
#[allow(clippy::too_many_arguments)]
pub fn ready_plan_hold(
    identity: &dyn Identity,
    admission: &dyn Admission,
    project: &ProjectInfo,
    plans: &[Plan],
    i: usize,
    done: &[String],
    verdict: &Verdict,
    facts: &AdmissionFacts,
) -> Option<(String, bool)> {
    let plan = &plans[i];
    let role = format!("head:lead-{}", head_name(&project.handle, &plan.dir));
    if let Some(reason) = admission_hold(plan, done, verdict) {
        let judgement = reason != "held-blocked";
        return Some((reason, judgement));
    }
    let load = lead_load(
        plans,
        facts.roles,
        &project.handle,
        &project.id,
        &|role| identity.holder(role),
        facts.machine,
    );
    let fast_load = fast_lead_load(plans, facts.machine);
    if !lead_slot_free(
        plan.is_fast(),
        load,
        fast_load,
        facts.capacity.max_leads,
        facts.capacity.fast_lane_leads,
    ) {
        return Some(("held-max-leads".to_owned(), false));
    }
    // Each lead that will sit down is counted once: due already, or admitted in this wake.
    let claimed = facts
        .capacity
        .due_leads
        .union(facts.admitted)
        .filter(|claimed| **claimed != role)
        .count();
    if facts.capacity.head_seats <= claimed {
        return Some(("held-no-lane".to_owned(), false));
    }
    if let Some(hold) = admission.capacity_hold() {
        return Some((hold, false));
    }
    if collisions(plans, &project.handle)
        .iter()
        .any(|(a, b)| a == &plan.dir || b == &plan.dir)
        || identity.holder(&role) != Holder::NotLive
    {
        return Some(("lead-role-unavailable".to_owned(), true));
    }
    None
}

fn decide(ports: &Ports, s: &Settings, needs_judgement: bool) -> WakeOutcome {
    let Some(project) = ports.project.project() else {
        return WakeOutcome::ProjectIdMissing;
    };
    let unhandled = match ports.queue.unhandled() {
        Ok(events) => for_supervisor(events, ports.queue.cleanup_digested()),
        Err(e) => return WakeOutcome::StartFailed(e.code.to_owned()),
    };
    if unhandled.is_empty() {
        return WakeOutcome::NothingUnhandled;
    }
    // With judgement left, a capacity event is closed only when another event carries the wake: alone, it is
    // what brings the supervisor to the judgement.
    let capacity_only = |e: &RaisedEvent| {
        CAPACITY_KINDS.contains(&e.kind.as_str())
            || e.kind == "plan-became-ready"
            || e.kind == PULL_JUMP
    };
    let carried = unhandled.iter().any(|e| !capacity_only(e));
    let ids: Vec<String> = unhandled
        .iter()
        .filter(|e| {
            if needs_judgement {
                carried && CAPACITY_KINDS.contains(&e.kind.as_str())
            } else {
                capacity_only(e)
            }
        })
        .map(|e| e.id.clone())
        .collect();
    if !ids.is_empty() {
        // A failed close only means the next tick looks again.
        if let Err(e) = ports.queue.mark_handled(&ids, "watcher") {
            return WakeOutcome::StartFailed(e.code.to_owned());
        }
        if ids.len() == unhandled.len() {
            return WakeOutcome::NothingAdmissible;
        }
    }
    let now = ports.clock.now();
    let state = ports.log.load();
    match ports.identity.holder(&supervisor_role(&project.handle)) {
        Holder::Live { project_id } if project_id == project.id => {
            // A supervisor between turns, or one whose login is gone, will never read the events that
            // arrived after its drain: replace it. A just-started head gets the start grace first.
            let name = supervisor_name(&project.handle);
            let activity = ports.stop.activity("supervisor", &name);
            let finished = activity == Activity::LoggedOut
                || stoppable_from(ports.stop, activity, "supervisor", &name);
            let starting = state
                .last_attempt
                .is_some_and(|last| now - last < s.active_interval_sec * s.overdue_factor);
            if !finished || starting {
                return WakeOutcome::AlreadyLive;
            }
            // Never stop it unless a replacement may start now: a start held back by backoff leaves it running.
            let backed_off = state.last_attempt.is_some_and(|last| {
                state.failures >= s.wake_failure_limit && now - last < s.idle_interval_sec
            });
            if backed_off {
                return WakeOutcome::Backoff;
            }
            if let Err(code) = ports.stop.stop("supervisor", &name) {
                return WakeOutcome::StartFailed(code);
            }
        }
        Holder::Live { .. } => return WakeOutcome::RoleHeldOtherProject,
        Holder::Unknown => return WakeOutcome::IdentityUnknown,
        Holder::NotLive => {}
    }
    if let Some(last) = state.last_attempt {
        if now - last < s.active_interval_sec * s.overdue_factor {
            return WakeOutcome::Starting;
        }
        if state.failures >= s.wake_failure_limit && now - last < s.idle_interval_sec {
            return WakeOutcome::Backoff;
        }
    }
    let failed = |failures: u32| WakeState {
        last_attempt: Some(now),
        failures,
    };
    // The attempt is recorded before the start so a slow start is not doubled.
    if ports.log.save(failed(state.failures)).is_err() {
        return WakeOutcome::StartFailed("wake-log-unwritable".to_owned());
    }
    match ports
        .start
        .start("supervisor", &supervisor_name(&project.handle))
    {
        Ok(()) => {
            let _ = ports.log.save(WakeState {
                last_attempt: Some(now),
                failures: 0,
            });
            WakeOutcome::Started
        }
        Err(code) => {
            let _ = ports.log.save(failed(state.failures + 1));
            WakeOutcome::StartFailed(code)
        }
    }
}

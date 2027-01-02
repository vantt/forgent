//! The wake door and the supervisor verbs over fake ports, one behaviour per test.
use fgos_supervision::pull_notice::GoalLimits;
use fgos_supervision::pull_order::plan_holds;
use fgos_supervision::pull_order::Work;
use fgos_supervision::queue::Raised;
use fgos_supervision::{
    allocator::{Decisions, Held, Reason},
    keeper::{self, Action, Caps, Decision, History, Input, Need, Players, Raise, Snapshot},
    portfolio::RefusedItem,
    portfolio::{head_name, read_plan, supervisor_name, Halt, Plan},
    pull_notice::decision_jumps,
    pull_order::{pull_order, PullFacts, PLAN},
    queue::{QueueError, RaisedEvent},
    supervisor::{self, Asker, Askers},
    wake::{
        admit_waiting, report_pull, stop_stuck, wake, Activity, Admission, AdmitRefusal, Capacity,
        Clock, Drain, HeldHead, Holder, Identity, MachineList, Portfolio, Ports, Project,
        ProjectInfo, ScheduledPorts, SeatPass, SeatWait, Settings, StartSession, StopSession,
        StuckOutcome, Telemetry, Trigger, WakeLog, WakeOutcome, WakeSpan, WakeState, LIST_STALE,
        NOT_LISTED,
    },
};
use fgos_work_item::model::item::Item;
use std::cell::{Cell, RefCell};

const HANDLE: &str = "forgent";

/// Every plan directory on this machine's list, for the read view.
fn listed(plans: &[Plan]) -> Vec<String> {
    plans.iter().map(|p| p.dir.clone()).collect()
}
/// The machine the fakes run on.
const M: &str = "m1";

#[derive(Default)]
struct Fake {
    project: Option<ProjectInfo>,
    holder: RefCell<Option<Holder>>,
    holder_roles: RefCell<Vec<String>>,
    unknown_roles: Vec<String>,
    identity_error: Option<String>,
    later_identity_error: Option<String>,
    portfolio_reads: Cell<usize>,
    plans_unreadable: bool,
    cleanup_digested: bool,
    plan_unclassified: bool,
    /// Unreadable plan directories that are not ready plans: verdict nodes, never judgement.
    unreadable_dirs: Vec<String>,
    mark_error: Cell<Option<&'static str>>,
    events: RefCell<Vec<RaisedEvent>>,
    handled: RefCell<Vec<(String, String)>>,
    plans: Vec<Plan>,
    capacity: Option<Capacity>,
    later_capacity: Option<Capacity>,
    capacity_reads: Cell<usize>,
    capacity_error: Option<String>,
    later_capacity_error: Option<String>,
    /// What the machine-room check answers: the hold naming the measured value and the floor.
    capacity_hold: Option<String>,
    publication_attempts: Cell<usize>,
    admission_error: Option<AdmitRefusal>,
    admitted: RefCell<Vec<(String, String)>>,
    published: RefCell<Vec<Plan>>,
    started: RefCell<Vec<(String, String)>>,
    start_error: RefCell<Option<String>>,
    activity: Cell<Option<Activity>>,
    /// Roles that are live in this project whatever `holder` says; `activity_by_name` overrides `activity` per head name.
    live_roles: RefCell<Vec<String>>,
    activity_by_name: RefCell<Vec<(String, Activity)>>,
    /// The host's confirmation that every head's request socket is dead.
    socket_dead: Cell<bool>,
    stop_error: RefCell<Option<String>>,
    stopped: RefCell<Vec<(String, String)>>,
    state: Cell<WakeState>,
    now: Cell<i64>,
    spans: RefCell<Vec<WakeSpan>>,
    /// The work-item record: each plan is answered by an item `it-<dir>` (its plan's priority and `created`) with
    /// ceiling `execute`, unless `ceilings` names another (`None`: no ceiling); `items` are added over them.
    ceilings: Vec<(String, Option<String>)>,
    items: Vec<Item>,
    work_error: Option<String>,
    /// This machine's list; none set lists every plan by name. `unlisted` says why another is
    /// held.
    listed: Option<Vec<String>>,
    unlisted: Option<&'static str>,
    /// Every id the fake queue ever raised (a handled one still answers `Duplicate`), and the goal-list limits.
    raised: RefCell<Vec<RaisedEvent>>,
    goal_limits: Option<GoalLimits>,
    /// What each run told the head markers.
    passes: RefCell<Vec<SeatPass>>,
}

/// A work item as the record folds it.
fn item(
    id: &str,
    priority: &str,
    created: &str,
    ceiling: Option<&str>,
    source: &[&str],
    depends: &[&str],
) -> Item {
    serde_json::from_value(serde_json::json!({
        "id": id, "title": id, "domain": "coding", "work_type": "feature", "priority": priority, "area": "work",
        "status": "todo", "status_category": "todo", "created": created, "ceiling": ceiling,
        "links": { "source": source, "dependsOn": depends },
    }))
    .unwrap()
}

impl Fake {
    fn new() -> Self {
        Fake {
            project: Some(ProjectInfo {
                id: "p1".into(),
                handle: HANDLE.into(),
            }),
            holder: RefCell::new(Some(Holder::NotLive)),
            now: Cell::new(1_000_000),
            ..Fake::default()
        }
    }
    fn with_event(self, kind: &str) -> Self {
        let n = self.events.borrow().len();
        self.events
            .borrow_mut()
            .push(event(&format!("{n:016x}"), kind, "x"));
        self
    }
    fn ports(&self) -> Ports<'_> {
        Ports {
            project: self,
            identity: self,
            start: self,
            stop: self,
            portfolio: self,
            admission: self,
            queue: self,
            log: self,
            clock: self,
            telemetry: self,
        }
    }
    fn wake(&self) -> WakeOutcome {
        wake(
            &self.ports(),
            &SETTINGS,
            Trigger {
                trigger: "tick",
                subject: "r1",
            },
        )
    }
}
const SETTINGS: Settings = Settings {
    active_interval_sec: 60,
    idle_interval_sec: 600,
    overdue_factor: 3,
    wake_failure_limit: 3,
};
fn event(id: &str, kind: &str, subject: &str) -> RaisedEvent {
    RaisedEvent {
        id: id.into(),
        kind: kind.into(),
        subject: subject.into(),
        ts: "2026-11-19T00:00:00Z".into(),
        reason: String::new(),
        next_command: String::new(),
    }
}
impl Project for Fake {
    fn project(&self) -> Option<ProjectInfo> {
        self.project.clone()
    }
}
impl Identity for Fake {
    fn holder(&self, role: &str) -> Holder {
        self.holder_roles.borrow_mut().push(role.into());
        if self.unknown_roles.iter().any(|r| r == role) {
            return Holder::Unknown;
        }
        if self.live_roles.borrow().iter().any(|r| r == role) {
            return Holder::Live {
                project_id: "p1".into(),
            };
        }
        self.holder.borrow().clone().unwrap()
    }
    fn lead_roles(&self, _: &str) -> Result<Vec<String>, String> {
        let error = if self.capacity_reads.get() > 1 {
            self.later_identity_error
                .as_ref()
                .or(self.identity_error.as_ref())
        } else {
            self.identity_error.as_ref()
        };
        if let Some(code) = error {
            return Err(code.clone());
        }
        Ok(self
            .live_roles
            .borrow()
            .iter()
            .chain(&self.unknown_roles)
            .filter(|r| r.starts_with("head:lead-"))
            .cloned()
            .collect())
    }
}
impl Admission for Fake {
    fn machine(&self) -> Result<String, String> {
        Ok(M.to_owned())
    }
    fn goal_limits(&self) -> Result<GoalLimits, String> {
        // Off unless a test sets them: most tests have no goal list.
        Ok(self.goal_limits.unwrap_or(GoalLimits {
            min_active: 0,
            review_days: 3650,
        }))
    }
    fn work(&self, plans: &[Plan]) -> Result<Work, String> {
        if let Some(code) = &self.work_error {
            return Err(code.clone());
        }
        let mut work = Work {
            now: "2026-12-17T00:00:00Z".into(),
            ..Work::default()
        };
        for p in plans {
            let ceiling = self
                .ceilings
                .iter()
                .find(|(dir, _)| *dir == p.dir)
                .map_or(Some("execute".to_owned()), |(_, c)| c.clone());
            let source = format!("plans/{}/plan.md", p.dir);
            let it = item(
                &format!("it-{}", p.dir),
                &p.priority,
                &p.created,
                ceiling.as_deref(),
                &[&source],
                &[],
            );
            work.view.items.insert(it.id.clone(), it);
        }
        for it in &self.items {
            work.view.items.insert(it.id.clone(), it.clone());
        }
        Ok(work)
    }
    fn list(&self) -> Result<MachineList, String> {
        let mut by_name = listed(&self.plans);
        by_name.sort();
        Ok(MachineList {
            plans: self.listed.clone().unwrap_or(by_name),
            unlisted: self.unlisted.unwrap_or(NOT_LISTED).to_owned(),
        })
    }
    fn capacity(&self) -> Result<Capacity, String> {
        let reads = self.capacity_reads.get();
        self.capacity_reads.set(reads + 1);
        let error = if reads > 0 {
            self.later_capacity_error
                .as_ref()
                .or(self.capacity_error.as_ref())
        } else {
            self.capacity_error.as_ref()
        };
        if let Some(code) = error {
            return Err(code.clone());
        }
        let capacity = if reads > 0 {
            self.later_capacity.as_ref().or(self.capacity.as_ref())
        } else {
            self.capacity.as_ref()
        };
        Ok(capacity.cloned().unwrap_or(Capacity {
            max_leads: 4,
            fast_lane_leads: 0,
            head_seats: 4,
            due_leads: Default::default(),
        }))
    }
    fn capacity_hold(&self) -> Option<String> {
        self.capacity_hold.clone()
    }
    fn mark_held(&self, pass: &SeatPass) {
        self.passes.borrow_mut().push(pass.clone());
    }
    fn admit(&self, plan: &Plan, role: &str) -> Result<(), AdmitRefusal> {
        self.publication_attempts
            .set(self.publication_attempts.get() + 1);
        if let Some(refused) = &self.admission_error {
            return Err(refused.clone());
        }
        self.admitted
            .borrow_mut()
            .push((plan.dir.clone(), role.to_owned()));
        let mut published = plan.clone();
        published.status = "running".to_owned();
        published.lead = Some(role.to_owned());
        self.published.borrow_mut().push(published);
        Ok(())
    }
}
impl StartSession for Fake {
    fn start(&self, persona: &str, name: &str) -> Result<(), String> {
        self.started
            .borrow_mut()
            .push((persona.into(), name.into()));
        self.start_error.borrow().clone().map_or(Ok(()), Err)
    }
}
impl StopSession for Fake {
    fn activity(&self, _persona: &str, name: &str) -> Activity {
        let by_name = self.activity_by_name.borrow();
        if let Some((_, a)) = by_name.iter().find(|(n, _)| n == name) {
            return *a;
        }
        self.activity.get().unwrap_or(Activity::Unknown)
    }
    fn stop(&self, persona: &str, name: &str) -> Result<(), String> {
        self.stopped
            .borrow_mut()
            .push((persona.into(), name.into()));
        self.stop_error.borrow().clone().map_or(Ok(()), Err)
    }
    fn socket_confirmed_dead(&self, _persona: &str, _name: &str) -> bool {
        self.socket_dead.get()
    }
}
impl Portfolio for Fake {
    fn read(&self) -> Result<(Vec<Plan>, Vec<String>), String> {
        self.portfolio_reads.set(self.portfolio_reads.get() + 1);
        if self.plans_unreadable {
            return Err("plans-unreadable".into());
        }
        let refused = if self.plan_unclassified {
            vec!["unclassified-ready".into()]
        } else {
            Vec::new()
        };
        Ok((self.plans.clone(), refused))
    }
    fn read_all(&self) -> Result<fgos_supervision::wake::PortfolioSnapshot, String> {
        let (plans, judgement) = self.read()?;
        let mut unreadable = judgement.clone();
        unreadable.extend(self.unreadable_dirs.clone());
        Ok((plans, unreadable, judgement))
    }
}
impl Drain for Fake {
    fn cleanup_digested(&self) -> bool {
        self.cleanup_digested
    }
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        Ok(self.events.borrow().clone())
    }
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        Ok(events
            .into_iter()
            .map(|e| {
                if self.raised.borrow().iter().any(|r| r.id == e.id) {
                    return Raised::Duplicate;
                }
                self.raised.borrow_mut().push(e.clone());
                self.events.borrow_mut().push(e);
                Raised::New
            })
            .collect())
    }
    fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError> {
        if let Some(code) = self.mark_error.get() {
            return Err(QueueError {
                code,
                detail: String::new(),
            });
        }
        self.events.borrow_mut().retain(|e| !ids.contains(&e.id));
        for id in ids {
            self.handled.borrow_mut().push((id.clone(), by.into()));
        }
        Ok(ids.len())
    }
}
impl WakeLog for Fake {
    fn load(&self) -> WakeState {
        self.state.get()
    }
    fn save(&self, state: WakeState) -> Result<(), String> {
        self.state.set(state);
        Ok(())
    }
}
impl Clock for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
}
impl Telemetry for Fake {
    fn emit(&self, span: &WakeSpan) {
        self.spans.borrow_mut().push(span.clone());
    }
}

fn plan(dir: &str, status: &str) -> Plan {
    let text = format!(
        "---\ntitle: {dir}\nstatus: {status}\npriority: P2\ncreated: 2026-11-01\nfootprint:\n  - {dir}/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | t | - | `{dir}/` | 1 | todo |\n"
    );
    read_plan(dir, &text).unwrap()
}

#[test]
fn no_unhandled_event_starts_nothing() {
    let f = Fake::new();
    assert_eq!(f.wake(), WakeOutcome::NothingUnhandled);
    assert!(f.started.borrow().is_empty());
}

#[test]
fn capacity_events_with_nothing_admissible_are_handled_by_the_watcher() {
    let f = Fake::new().with_event("lane-freed");
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.started.borrow().is_empty());
    assert!(f.events.borrow().is_empty());
    assert!(f.handled.borrow().iter().all(|(_, by)| by == "watcher"));
}

#[test]
fn an_unreadable_portfolio_is_never_read_as_nothing_admissible() {
    let mut f = Fake::new().with_event("lane-freed");
    f.plans_unreadable = true;
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(f.events.borrow().len(), 1);
    assert!(f.handled.borrow().is_empty());
}

#[test]
fn capacity_events_mixed_with_other_events_leave_judgement_to_the_supervisor() {
    let f = Fake::new().with_event("lane-freed").with_event("plan-done");
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(f.events.borrow().len(), 1);
    assert_eq!(f.events.borrow()[0].kind, "plan-done");
    assert_eq!(
        *f.handled.borrow(),
        vec![("0000000000000000".into(), "watcher".into())]
    );
}

#[test]
fn a_capacity_event_under_judgement_is_closed_only_when_another_event_carries_the_wake() {
    for (other, closed) in [(None, 0), (Some("plan-done"), 1)] {
        let mut f = Fake::new().with_event("lane-freed");
        if let Some(kind) = other {
            f = f.with_event(kind);
        }
        // An unreadable portfolio is one judgement the wake always carries.
        f.plans_unreadable = true;
        assert_eq!(f.wake(), WakeOutcome::Started);
        assert_eq!(f.handled.borrow().len(), closed, "{other:?}");
    }
}

#[test]
fn a_failed_close_keeps_the_ports_refusal_code() {
    let f = Fake::new().with_event("lane-freed");
    f.mark_error.set(Some("event-unknown"));
    assert_eq!(f.wake(), WakeOutcome::StartFailed("event-unknown".into()));
    assert!(f.started.borrow().is_empty());
}

#[test]
fn a_live_holder_of_this_project_is_never_started() {
    let f = Fake::new().with_event("plan-done");
    *f.holder.borrow_mut() = Some(Holder::Live {
        project_id: "p1".into(),
    });
    assert_eq!(f.wake(), WakeOutcome::AlreadyLive);
    assert!(f.started.borrow().is_empty());
}

#[test]
fn a_live_holder_of_another_project_is_refused() {
    let f = Fake::new().with_event("plan-done");
    *f.holder.borrow_mut() = Some(Holder::Live {
        project_id: "p2".into(),
    });
    assert_eq!(f.wake(), WakeOutcome::RoleHeldOtherProject);
    assert!(f.started.borrow().is_empty());
}

#[test]
fn an_unknown_holder_is_not_read_as_not_live() {
    let f = Fake::new().with_event("plan-done");
    *f.holder.borrow_mut() = Some(Holder::Unknown);
    assert_eq!(f.wake(), WakeOutcome::IdentityUnknown);
    assert!(f.started.borrow().is_empty());
}

#[test]
fn no_project_id_refuses() {
    let mut f = Fake::new().with_event("plan-done");
    f.project = None;
    assert_eq!(f.wake(), WakeOutcome::ProjectIdMissing);
}

#[test]
fn not_live_starts_once_and_a_second_wake_in_the_grace_is_starting() {
    let f = Fake::new().with_event("plan-done");
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(
        *f.started.borrow(),
        vec![("supervisor".to_owned(), supervisor_name(HANDLE))]
    );
    assert_eq!(
        *f.holder_roles.borrow(),
        vec![format!("head:supervisor-{}", supervisor_name(HANDLE))]
    );
    f.now.set(f.now.get() + 60);
    assert_eq!(f.wake(), WakeOutcome::Starting);
    assert_eq!(f.started.borrow().len(), 1);
}

#[test]
fn failures_up_to_the_limit_then_backoff_until_the_idle_interval() {
    let f = Fake::new().with_event("plan-done");
    *f.start_error.borrow_mut() = Some("start-refused".into());
    for _ in 0..3 {
        assert_eq!(f.wake(), WakeOutcome::StartFailed("start-refused".into()));
        f.now.set(f.now.get() + 200);
    }
    assert_eq!(f.wake(), WakeOutcome::Backoff);
    assert_eq!(f.started.borrow().len(), 3);
    f.now.set(f.now.get() + 600);
    assert_eq!(f.wake(), WakeOutcome::StartFailed("start-refused".into()));
}

#[test]
fn every_wake_emits_one_span_with_trigger_and_outcome() {
    let f = Fake::new();
    f.wake();
    let spans = f.spans.borrow();
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].name, "fgos.supervisor.wake");
    assert_eq!(spans[0].trigger, "tick");
    assert_eq!(spans[0].subject, "r1");
    assert_eq!(spans[0].outcome, "nothing-unhandled");
}

#[test]
fn done_refuses_while_an_event_is_unhandled_and_passes_after_handled() {
    let f = Fake::new().with_event("plan-done");
    let err = supervisor::done(&f).unwrap_err();
    assert_eq!(err.code, "events-unhandled");
    assert!(err.detail.starts_with('1'));
    supervisor::handled(&f, &["0000000000000000".to_owned()], "supervisor").unwrap();
    assert!(supervisor::done(&f).is_ok());
}

fn running(dir: &str, lead: Option<&str>) -> Plan {
    let key = lead.map(|l| format!("lead: {l}\n")).unwrap_or_default();
    let text = format!(
        "---\ntitle: {dir}\nstatus: running\npriority: P2\ncreated: 2026-11-01\n{key}footprint:\n  - {dir}/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | t | - | `{dir}/` | 1 | todo |\n"
    );
    read_plan(dir, &text).unwrap()
}

/// The record answering every plan with a committed item (ceiling `execute`).
fn committed(plans: &[Plan]) -> Work {
    Fake::new().work(plans).unwrap()
}

fn holders(role: &str) -> Holder {
    match role {
        "lead:S1" => Holder::Live {
            project_id: "p1".into(),
        },
        "lead:OTHER" => Holder::Live {
            project_id: "p2".into(),
        },
        _ => Holder::NotLive,
    }
}

#[test]
fn a_running_plan_reads_its_named_leads_liveness_in_this_project() {
    let plans = vec![
        hosted(running("alpha", Some("lead:S1")), Some(M)),
        hosted(running("beta", Some("lead:GONE")), Some(M)),
        hosted(running("gamma", Some("lead:OTHER")), Some(M)),
        plan("delta", "ready"),
    ];
    let view = supervisor::plans(
        &plans,
        &[],
        &plan_holds(&plans, &[], &committed(&plans)),
        &[],
        HANDLE,
        "p1",
        &holders,
        4,
        M,
        &listed(&plans),
    );
    assert_eq!((view.leads_live, view.max_leads), (3, 4));
    let live: Vec<_> = view.rows.iter().map(|r| r.lead_live).collect();
    assert_eq!(live, [Some(true), Some(false), Some(false), None]);
    assert!(view.rows.iter().all(|r| !r.lead_unnamed));
}

fn two_phase_running(dir: &str, lead: &str, second: &str) -> Plan {
    let text = format!(
        "---\ntitle: {dir}\nstatus: running\npriority: P2\ncreated: 2026-11-01\nlead: {lead}\nfootprint:\n  - {dir}/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | t | - | `{dir}/` | 1 | done |\n| 2 | t | 1 | `{dir}/` | 2 | {second} |\n"
    );
    read_plan(dir, &text).unwrap()
}

fn live_here(_: &str) -> Holder {
    Holder::Live {
        project_id: "p1".into(),
    }
}

#[test]
fn two_running_plans_with_live_leads_count_two_and_the_view_has_no_waiting_count() {
    let plans = vec![
        two_phase_running("alpha", "lead:A", "todo"),
        two_phase_running("beta", "lead:B", "todo"),
    ];
    let view = supervisor::plans(
        &plans,
        &[],
        &plan_holds(&plans, &[], &committed(&plans)),
        &[],
        HANDLE,
        "p1",
        &live_here,
        1,
        M,
        &listed(&plans),
    );
    assert_eq!(view.leads_live, 2);
    assert!(view.to_json().get("leadsWaiting").is_none());
}

#[test]
fn one_lead_per_running_plan_counts_once_whether_named_by_the_plan_or_by_its_head_name() {
    let plans = vec![running("alpha", None), running("beta", Some("lead:B"))];
    let alpha_role = format!("head:lead-{}", head_name(HANDLE, "alpha"));
    let roles = vec![alpha_role, "lead:B".to_owned()];
    let load = supervisor::lead_load(&plans, &roles, HANDLE, "p1", &live_here, M);
    assert_eq!(
        load, 2,
        "two running plans, each lead accounted for by its plan"
    );
}

#[test]
fn a_live_lead_of_a_done_or_absent_plan_counts_once_never_twice() {
    let plans = vec![running("alpha", Some("lead:A"))];
    let roles = vec![
        "lead:A".to_owned(),
        "head:lead-gone".to_owned(),
        "head:lead-gone".to_owned(),
    ];
    let load = supervisor::lead_load(&plans, &roles, HANDLE, "p1", &live_here, M);
    assert_eq!(load, 2);
}

#[test]
fn the_view_counts_a_live_lead_of_a_done_plan_exactly_as_admission_does() {
    let plans = vec![running("alpha", Some("lead:A"))];
    let roles = vec!["lead:A".to_owned(), "head:lead-gone".to_owned()];
    let view = supervisor::plans(
        &plans,
        &[],
        &plan_holds(&plans, &[], &committed(&plans)),
        &roles,
        HANDLE,
        "p1",
        &live_here,
        4,
        M,
        &listed(&plans),
    );
    let load = supervisor::lead_load(&plans, &roles, HANDLE, "p1", &live_here, M);
    assert_eq!(view.leads_live, 2);
    assert_eq!(view.leads_live, load);
}

#[test]
fn a_running_plan_naming_no_lead_is_held_and_never_a_restart_candidate() {
    let plans = vec![running("alpha", None)];
    let view = supervisor::plans(
        &plans,
        &[],
        &plan_holds(&plans, &[], &committed(&plans)),
        &[],
        HANDLE,
        "p1",
        &holders,
        4,
        M,
        &listed(&plans),
    );
    assert_eq!(view.rows[0].lead_live, None);
    assert!(view.rows[0].lead_unnamed && !view.rows[0].admissible);
    let json = view.to_json();
    assert_eq!(json["plans"][0]["leadUnnamed"], true);
    assert!(json["plans"][0].get("overlaps").is_none());
}

fn hosted(mut p: Plan, host: Option<&str>) -> Plan {
    p.host = host.map(str::to_owned);
    p
}

#[test]
fn running_plans_split_by_host_into_watched_elsewhere_and_unnamed() {
    let plans = vec![
        hosted(running("here", Some("lead:GONE")), Some(M)),
        hosted(running("away", Some("lead:S1")), Some("m2")),
        hosted(running("alive", Some("lead:S1")), None),
        hosted(running("dead", Some("lead:GONE")), None),
    ];
    let view = supervisor::plans(
        &plans,
        &[],
        &plan_holds(&plans, &[], &committed(&plans)),
        &[],
        HANDLE,
        "p1",
        &holders,
        4,
        M,
        &listed(&plans),
    );
    // The plan on another machine holds no slot even though its role reads live here.
    assert_eq!(view.leads_live, 3);
    let rows = &view.rows;
    assert_eq!(
        (rows[0].lead_live, rows[0].host_unnamed),
        (Some(false), false)
    );
    assert!(rows[1].running_elsewhere && rows[1].lead_live.is_none() && !rows[1].lead_unnamed);
    assert_eq!(
        (rows[2].lead_live, rows[2].host_unnamed),
        (Some(true), false)
    );
    assert_eq!((rows[3].lead_live, rows[3].host_unnamed), (None, true));
    let json = view.to_json();
    assert_eq!(json["plans"][1]["runningElsewhere"], true);
    assert_eq!(json["plans"][1]["host"], "m2");
    assert_eq!(json["plans"][3]["hostUnnamed"], true);
    assert!(json["plans"][3].get("leadLive").is_none());
    assert!(json["plans"][0].get("hostUnnamed").is_none());
}

#[test]
fn a_plan_reads_its_lead_role_from_frontmatter() {
    assert_eq!(
        running("alpha", Some("lead:S1")).lead.as_deref(),
        Some("lead:S1")
    );
    assert_eq!(plan("beta", "ready").lead, None);
}

struct Roles;
impl Askers for Roles {
    fn asker(&self, id: &str) -> Option<Asker> {
        (id == "q1").then(|| Asker {
            role: "head:fgos-placeholder-forgent-p12".into(),
            persona: "fgos-placeholder".into(),
            machine: None,
        })
    }
    fn here(&self) -> Option<String> {
        None
    }
}

/// The asker of `q1` runs on machine `.0`, and this machine is m1.
struct RolesOn(&'static str);
impl Askers for RolesOn {
    fn asker(&self, id: &str) -> Option<Asker> {
        Roles.asker(id).map(|asker| Asker {
            machine: Some(self.0.into()),
            ..asker
        })
    }
    fn here(&self) -> Option<String> {
        Some("m1".into())
    }
}

#[test]
fn an_answered_question_of_another_machines_asker_has_no_successor_here() {
    let answered = event("0000000000000001", "question-answered", "q1");
    assert!(supervisor::successor(&RolesOn("m1"), &answered).is_some());
    assert!(
        supervisor::successor(&RolesOn("m2"), &answered).is_none(),
        "that asker's own machine continues it"
    );
}

#[test]
fn successor_of_an_answered_event_is_the_askers_persona_name_and_question() {
    let s = supervisor::successor(
        &Roles,
        &event("0000000000000001", "question-answered", "q1"),
    )
    .unwrap();
    assert_eq!(
        (s.persona.as_str(), s.name.as_str(), s.for_question.as_str()),
        ("fgos-placeholder", "forgent-p12", "q1")
    );
    assert!(supervisor::successor(&Roles, &event("0000000000000002", "plan-done", "q1")).is_none());
}

fn stuck(f: &Fake) -> StuckOutcome {
    stop_stuck(
        &f.ports(),
        Trigger {
            trigger: "supervisor-stuck",
            subject: "r1",
        },
    )
}

fn live_with(activity: Activity) -> Fake {
    let f = Fake::new();
    *f.holder.borrow_mut() = Some(Holder::Live {
        project_id: "p1".into(),
    });
    f.activity.set(Some(activity));
    f
}

#[test]
fn an_idle_live_supervisor_is_stopped_and_the_wake_span_says_stopped_stuck() {
    let f = live_with(Activity::Idle);
    assert_eq!(stuck(&f), StuckOutcome::Stopped);
    assert_eq!(
        *f.stopped.borrow(),
        vec![("supervisor".to_owned(), supervisor_name(HANDLE))]
    );
    assert_eq!(f.spans.borrow()[0].outcome, "stopped-stuck");
}

#[test]
fn a_busy_or_unknown_supervisor_is_never_stopped() {
    for activity in [Activity::Busy, Activity::Unknown] {
        let f = live_with(activity);
        assert_eq!(stuck(&f), StuckOutcome::Kept);
        assert!(f.stopped.borrow().is_empty() && f.spans.borrow().is_empty());
    }
}

#[test]
fn no_live_supervisor_of_this_project_means_nothing_to_stop() {
    let f = live_with(Activity::Idle);
    *f.holder.borrow_mut() = Some(Holder::NotLive);
    assert_eq!(stuck(&f), StuckOutcome::NotLive);
    *f.holder.borrow_mut() = Some(Holder::Live {
        project_id: "other".into(),
    });
    assert_eq!(stuck(&f), StuckOutcome::NotLive);
    assert!(f.stopped.borrow().is_empty());
}

#[test]
fn a_refused_stop_reports_the_hosts_code_and_records_no_span() {
    let f = live_with(Activity::Idle);
    *f.stop_error.borrow_mut() = Some("stop-refused".into());
    assert_eq!(stuck(&f), StuckOutcome::Failed("stop-refused".into()));
    assert!(f.spans.borrow().is_empty());
}

fn finished(dir: &str, status: &str, lead: Option<&str>, source: Option<&str>) -> Plan {
    let lead = lead.map(|l| format!("lead: {l}\n")).unwrap_or_default();
    let source = source
        .map(|s| format!("source:\n  - {s}\n"))
        .unwrap_or_default();
    let text = format!(
        "---\ntitle: {dir}\nstatus: {status}\npriority: P2\ncreated: 2026-11-01\n{lead}{source}footprint:\n  - {dir}/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | t | - | `{dir}/` | 1 | todo |\n"
    );
    read_plan(dir, &text).unwrap()
}

/// A project whose leads below are all live; the lead named `busy` is mid-turn.
fn closing_fixture() -> Fake {
    let mut f = Fake::new();
    f.plans = vec![
        finished("done-a", "done", Some("head:lead-alpha"), None),
        finished("done-b", "done", Some("lead:S1"), None),
        finished("done-c", "done", Some("head:lead-busy"), None),
        // The same lane role leads a done plan and a working one: the session moved on, so it is not stopped.
        finished("done-d", "done", Some("lead:WORKING"), None),
        finished("working", "running", Some("lead:WORKING"), None),
    ];
    *f.live_roles.borrow_mut() = vec![
        "head:lead-alpha".into(),
        "lead:S1".into(),
        "head:lead-busy".into(),
        "lead:WORKING".into(),
    ];
    f.activity_by_name
        .borrow_mut()
        .push(("busy".to_owned(), Activity::Busy));
    f.activity.set(Some(Activity::Idle));
    f
}

// A landed plan may still wait for the owner's approval, so its planner is not the wake's to close.
#[test]
fn a_wake_leaves_the_planner_of_a_plan_that_landed_as_draft_or_ready() {
    for status in ["draft", "ready"] {
        let mut f = Fake::new();
        f.plans = vec![finished(
            "landed",
            status,
            None,
            Some("plans/discussions/ds-1-topic/DISCUSSION.md"),
        )];
        let planner = head_name(HANDLE, "ds-1-topic");
        *f.live_roles.borrow_mut() = vec![format!("head:planner-{planner}")];
        f.activity.set(Some(Activity::Idle));
        f.wake();
        assert!(f.stopped.borrow().is_empty(), "{status}");
    }
}

#[test]
fn one_wake_stops_the_idle_leads_of_done_work_and_leaves_a_busy_one_and_a_lead_of_another_plan() {
    let f = closing_fixture();
    assert_eq!(f.wake(), WakeOutcome::NothingUnhandled);
    assert_eq!(
        *f.stopped.borrow(),
        vec![
            ("lead".to_owned(), "alpha".to_owned()),
            ("lead".to_owned(), "lead:S1".to_owned()),
        ]
    );
    let outcomes: Vec<_> = f.spans.borrow().iter().map(|s| s.outcome).collect();
    assert_eq!(
        outcomes,
        ["stopped-finished", "stopped-finished", "nothing-unhandled"]
    );
}

#[test]
fn a_head_of_finished_work_with_a_dead_socket_is_closed_and_one_with_a_busy_pane_is_left() {
    let f = closing_fixture();
    f.activity.set(Some(Activity::Unknown));
    f.socket_dead.set(true);
    f.wake();
    assert_eq!(
        *f.stopped.borrow(),
        vec![
            ("lead".to_owned(), "alpha".to_owned()),
            ("lead".to_owned(), "lead:S1".to_owned()),
        ]
    );
    // A dead socket under a busy pane is reported `Busy` by the host and is never stopped.
    let g = closing_fixture();
    g.activity.set(Some(Activity::Busy));
    g.socket_dead.set(true);
    g.wake();
    assert!(g.stopped.borrow().is_empty());
}

#[test]
fn a_head_of_finished_work_whose_activity_is_unknown_is_left_alone() {
    let f = closing_fixture();
    f.activity.set(Some(Activity::Unknown));
    f.wake();
    assert!(f.stopped.borrow().is_empty());
}

#[test]
fn a_failed_close_never_blocks_the_start_decision() {
    let f = closing_fixture();
    let f = f.with_event("plan-done");
    *f.stop_error.borrow_mut() = Some("stop-refused".into());
    assert_eq!(f.wake(), WakeOutcome::Started);
    let spans = f.spans.borrow();
    assert!(spans.iter().all(|s| s.outcome != "stopped-finished"));
    let failed: Vec<_> = spans
        .iter()
        .filter(|s| s.outcome == "stop-failed")
        .map(|s| (s.subject.as_str(), s.error.as_str()))
        .collect();
    assert_eq!(
        failed,
        [
            ("head:lead-alpha", "stop-refused"),
            ("lead:S1", "stop-refused"),
        ]
    );
}

#[test]
fn a_stopped_head_is_the_subject_of_its_span() {
    let f = closing_fixture();
    f.wake();
    let subjects: Vec<_> = f
        .spans
        .borrow()
        .iter()
        .filter(|s| s.outcome == "stopped-finished")
        .map(|s| s.subject.clone())
        .collect();
    assert_eq!(subjects, ["head:lead-alpha", "lead:S1"]);
}

#[test]
fn a_short_lead_role_is_one_to_sixty_four_safe_characters() {
    use fgos_supervision::wake::is_short_lead_role;
    assert!(is_short_lead_role("lead:S1"));
    assert!(is_short_lead_role(&format!("lead:{}", "a".repeat(64))));
    assert!(!is_short_lead_role(&format!("lead:{}", "a".repeat(65))));
    assert!(!is_short_lead_role("lead:"));
    assert!(!is_short_lead_role("lead:a b"));
    assert!(!is_short_lead_role("lead:a;b"));
}

fn admission_fixture(max_leads: usize, free_lanes: usize) -> Fake {
    let mut f = Fake::new().with_event("plan-became-ready");
    f.capacity = Some(Capacity {
        max_leads,
        fast_lane_leads: 0,
        head_seats: free_lanes,
        due_leads: Default::default(),
    });
    // Reverse input order: admission follows the list, never the adapter's order.
    f.plans = vec![plan("beta", "ready"), plan("alpha", "ready")];
    f
}

fn decisions(f: &Fake) -> Vec<(String, String)> {
    f.spans
        .borrow()
        .iter()
        .filter(|s| s.subject.starts_with("plan:"))
        .map(|s| (s.subject.clone(), s.error.clone()))
        .collect()
}

/// The outcome of every span the wake wrote for itself (not for a plan).
fn wake_outcomes(f: &Fake) -> Vec<&'static str> {
    f.spans
        .borrow()
        .iter()
        .filter(|s| !s.subject.starts_with("plan:"))
        .map(|s| s.outcome)
        .collect()
}

#[test]
fn a_lane_freed_wake_with_every_lead_slot_full_records_one_hold_for_all_held_plans() {
    let mut f = admission_fixture(1, 4);
    f.events = RefCell::new(vec![event("0000000000000000", "lane-freed", "x")]);
    f.plans.push(running("working", Some("head:lead-working")));
    f.live_roles.borrow_mut().push("head:lead-working".into());
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.admitted.borrow().is_empty() && f.started.borrow().is_empty());
    assert_eq!(f.spans.borrow().len(), 1);
    assert_eq!(wake_outcomes(&f), vec!["held-max-leads"]);
    assert!(f.handled.borrow().iter().all(|(_, by)| by == "watcher"));
}

#[test]
fn a_lead_slot_freed_by_a_closed_plan_admits_the_held_plan_with_no_lane_freed_event() {
    let mut f = admission_fixture(1, 4);
    f.plans = vec![plan("held", "ready"), plan("closed", "done")];
    f.plans[1].lead = Some("head:lead-closed".into());
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.admitted.borrow().len(), 1);
    assert_eq!(f.admitted.borrow()[0].0, "held");
    assert_eq!(decisions(&f), vec![("plan:held".into(), "admitted".into())]);
}

// No existing proof exercises admission: it previously belonged to the LLM skill.
#[test]
fn ready_plans_are_published_in_order_under_the_cap_and_admission_starts_no_lead() {
    let f = admission_fixture(2, 2);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(
        *f.admitted.borrow(),
        vec![
            (
                "alpha".to_owned(),
                format!("head:lead-{}", head_name(HANDLE, "alpha"))
            ),
            (
                "beta".to_owned(),
                format!("head:lead-{}", head_name(HANDLE, "beta"))
            ),
        ]
    );
    // DB6 cut 1: the keeper's plans source starts each admitted plan's lead, never admission.
    assert!(f.started.borrow().is_empty());
    assert_eq!(
        decisions(&f),
        vec![
            ("plan:alpha".into(), "admitted".into()),
            ("plan:beta".into(), "admitted".into()),
        ]
    );
    assert!(f.events.borrow().is_empty());
}

// Which plan goes first is the allocator's to say: admission takes this machine's list in its order.
#[test]
fn admission_takes_the_lists_order_and_holds_a_plan_the_list_does_not_name_with_the_lists_reason() {
    let mut f = admission_fixture(1, 1);
    f.listed = Some(vec!["beta".into(), "alpha".into()]);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.admitted.borrow()[0].0, "beta");
    assert_eq!(f.admitted.borrow().len(), 1);

    let mut g = admission_fixture(4, 4);
    g.listed = Some(vec!["beta".into()]);
    g.unlisted = Some(LIST_STALE);
    assert_eq!(g.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(
        decisions(&g),
        vec![
            ("plan:beta".into(), "admitted".into()),
            ("plan:alpha".into(), LIST_STALE.into()),
        ]
    );
    assert!(
        g.events.borrow().is_empty(),
        "no list entry is no judgement"
    );
}

#[test]
fn a_ready_plan_over_the_live_lead_cap_is_held_with_a_reason() {
    let mut f = admission_fixture(1, 2);
    f.plans.push(running("working", Some("head:lead-working")));
    f.live_roles.borrow_mut().push("head:lead-working".into());
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.admitted.borrow().is_empty());
    assert!(decisions(&f)
        .iter()
        .all(|(_, reason)| reason == "held-max-leads"));
}

#[test]
fn two_running_plans_one_without_a_live_lead_hold_a_third_ready_plan_and_edit_no_plan() {
    let mut f = admission_fixture(2, 4);
    f.plans = vec![
        running("working", Some("head:lead-working")),
        running("leadless", None),
        plan("third", "ready"),
    ];
    f.live_roles.borrow_mut().push("head:lead-working".into());
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.admitted.borrow().is_empty() && f.started.borrow().is_empty());
    assert!(decisions(&f).is_empty());
    assert_eq!(wake_outcomes(&f), vec!["held-max-leads"]);
}

fn fast(mut p: Plan) -> Plan {
    p.lane = Some("fast".into());
    p
}

fn fast_lane_fixture(max_leads: usize, fast_lane_leads: usize, running: Vec<Plan>) -> Fake {
    let mut f = admission_fixture(max_leads, 4);
    f.capacity = Some(Capacity {
        max_leads,
        fast_lane_leads,
        head_seats: 4,
        due_leads: Default::default(),
    });
    for p in &running {
        if let Some(lead) = &p.lead {
            f.live_roles.borrow_mut().push(lead.clone());
        }
    }
    f.plans = running;
    // Input order puts the normal plan first: admission order, not input order, puts the fast plan ahead.
    f.plans.push(plan("normal", "ready"));
    f.plans.push(fast(plan("quick", "ready")));
    // A list names fast-lane leads ahead of normal ones.
    f.listed = Some(vec!["quick".into(), "normal".into()]);
    f
}

// No existing proof covers the fast-lane reserve: `supervisor.fastLaneLeads` and the fast-first order are new
// (plan 261213-0816-fast-lane-and-unblocking, criterion 3).
#[test]
fn at_max_leads_a_free_fast_lane_slot_admits_a_ready_fast_plan_and_holds_a_normal_one() {
    let f = fast_lane_fixture(1, 1, vec![running("working", Some("head:lead-working"))]);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(
        decisions(&f),
        vec![
            ("plan:quick".into(), "admitted".into()),
            ("plan:normal".into(), "held-max-leads".into()),
        ]
    );
    assert_eq!(
        *f.admitted.borrow(),
        vec![(
            "quick".to_owned(),
            format!("head:lead-{}", head_name(HANDLE, "quick"))
        )]
    );
}

#[test]
fn with_max_leads_and_the_fast_lane_reserve_both_full_a_ready_fast_plan_is_held() {
    let busy = fast(running("hurry", Some("head:lead-hurry")));
    let f = fast_lane_fixture(
        1,
        1,
        vec![running("working", Some("head:lead-working")), busy],
    );
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.admitted.borrow().is_empty() && f.started.borrow().is_empty());
    assert!(decisions(&f).is_empty());
    assert_eq!(wake_outcomes(&f), vec!["held-max-leads"]);
}

#[test]
fn a_supervisor_between_turns_is_stopped_and_replaced_by_the_next_wake() {
    let f = live_with(Activity::Idle).with_event("plan-done");
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(
        *f.stopped.borrow(),
        vec![("supervisor".to_owned(), supervisor_name(HANDLE))]
    );
    assert_eq!(f.started.borrow().len(), 1);
}

#[test]
fn a_logged_out_supervisor_is_not_live_for_the_wake() {
    let f = live_with(Activity::LoggedOut).with_event("plan-done");
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(f.stopped.borrow().len(), 1);
    assert_eq!(f.started.borrow().len(), 1);
}

#[test]
fn a_supervisor_whose_socket_is_dead_is_replaced_and_a_stuck_one_is_stopped() {
    let f = live_with(Activity::Unknown).with_event("plan-done");
    f.socket_dead.set(true);
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(
        *f.stopped.borrow(),
        vec![("supervisor".to_owned(), supervisor_name(HANDLE))]
    );
    assert_eq!(f.started.borrow().len(), 1);
    let g = live_with(Activity::Unknown);
    g.socket_dead.set(true);
    assert_eq!(stuck(&g), StuckOutcome::Stopped);
    // A busy supervisor with a dead socket is never replaced or stopped.
    let b = live_with(Activity::Busy).with_event("plan-done");
    b.socket_dead.set(true);
    assert_eq!(b.wake(), WakeOutcome::AlreadyLive);
    assert_eq!(stuck(&b), StuckOutcome::Kept);
    assert!(b.stopped.borrow().is_empty());
    // An unknown activity without the host's confirmation stays untouched.
    let u = live_with(Activity::Unknown);
    assert_eq!(stuck(&u), StuckOutcome::Kept);
}

#[test]
fn a_finished_supervisor_is_left_running_while_a_start_is_backed_off() {
    let f = live_with(Activity::Idle).with_event("plan-done");
    f.state.set(WakeState {
        last_attempt: Some(f.now.get() - 300),
        failures: 99,
    });
    let outcome = f.wake();
    assert_eq!(outcome, WakeOutcome::Backoff);
    assert!(f.stopped.borrow().is_empty() && f.started.borrow().is_empty());
}

#[test]
fn a_working_or_just_started_supervisor_is_never_replaced() {
    let f = live_with(Activity::Busy).with_event("plan-done");
    assert_eq!(f.wake(), WakeOutcome::AlreadyLive);
    let g = live_with(Activity::Idle).with_event("plan-done");
    g.state.set(WakeState {
        last_attempt: Some(g.now.get() - 10),
        failures: 0,
    });
    assert_eq!(g.wake(), WakeOutcome::AlreadyLive);
    assert!(f.stopped.borrow().is_empty() && g.stopped.borrow().is_empty());
}

#[test]
fn no_free_lane_holds_ready_plans_without_starting_the_supervisor() {
    let f = admission_fixture(2, 0);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.started.borrow().is_empty());
    assert!(decisions(&f)
        .iter()
        .all(|(_, reason)| reason == "held-no-lane"));
}

#[test]
fn a_machine_below_its_memory_or_disk_floor_holds_every_ready_plan_and_admits_once_above_it() {
    let mut f = admission_fixture(4, 4);
    f.capacity_hold = Some("held-low-memory: 512 MiB available, floor 2048 MiB".into());
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.admitted.borrow().is_empty() && f.started.borrow().is_empty());
    let held = decisions(&f);
    assert_eq!(held.len(), 2);
    assert!(held
        .iter()
        .all(|(_, reason)| reason == "held-low-memory: 512 MiB available, floor 2048 MiB"));

    // The same fixture with the measured value above the floor: the lead admission goes through.
    let mut f = admission_fixture(4, 4);
    f.capacity_hold = None;
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.admitted.borrow().len(), 2);
}

#[test]
fn admissions_reserve_a_lane_before_the_new_lead_can_take_its_worker_seat() {
    let f = admission_fixture(2, 1);
    f.wake();
    assert_eq!(f.admitted.borrow().len(), 1);
    assert_eq!(decisions(&f)[1].1, "held-no-lane");
}

fn with_priority(dir: &str, priority: &str) -> Plan {
    let mut p = plan(dir, "ready");
    p.priority = priority.to_owned();
    p
}

/// Admission only ever starts a fresh lead for a plan; it never hands a plan to a lead that exists, so a busy lead is
/// neither typed into nor stopped for an urgent plan. Every lead-holding fake has the working lead live and busy.
fn urgent_fixture(max_leads: usize, free_lanes: usize, activity: Activity) -> Fake {
    let mut f = admission_fixture(max_leads, free_lanes);
    f.plans = vec![
        with_priority("alpha", "P2"),
        with_priority("zeta", "P0"),
        running("working", Some("head:lead-working")),
    ];
    f.live_roles.borrow_mut().push("head:lead-working".into());
    f.activity.set(Some(activity));
    f.listed = Some(vec!["zeta".into(), "alpha".into()]);
    f
}

#[test]
fn an_urgent_plan_takes_the_free_lane_before_an_older_plan_and_leaves_the_busy_lead_alone() {
    let f = urgent_fixture(3, 1, Activity::Busy);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.admitted.borrow()[0].0, "zeta");
    assert_eq!(f.admitted.borrow().len(), 1);
    assert_eq!(
        decisions(&f),
        vec![
            ("plan:zeta".into(), "admitted".into()),
            ("plan:alpha".into(), "held-no-lane".into()),
        ]
    );
    assert!(f.stopped.borrow().is_empty());
}

#[test]
fn an_urgent_plan_with_no_free_lane_waits_by_name_and_the_freed_lane_takes_it() {
    let f = urgent_fixture(3, 0, Activity::Busy);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.admitted.borrow().is_empty() && f.stopped.borrow().is_empty());
    assert_eq!(
        decisions(&f),
        vec![
            ("plan:zeta".into(), "held-no-lane".into()),
            ("plan:alpha".into(), "held-no-lane".into()),
        ]
    );
    // The lane-freed tick: same portfolio, one lane free.
    let mut g = urgent_fixture(3, 1, Activity::Busy);
    g.events = RefCell::new(vec![event("0000000000000000", "lane-freed", "x")]);
    assert_eq!(g.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(g.admitted.borrow()[0].0, "zeta");
    assert_eq!(g.admitted.borrow().len(), 1);
    assert!(g.stopped.borrow().is_empty());
}

// Criterion 1 (D14): the owner's commitment is the item's ceiling; no new proof covered it.
#[test]
fn a_ready_plan_whose_item_has_no_ceiling_or_stops_before_execute_is_never_admitted_and_one_at_execute_is(
) {
    let mut f = admission_fixture(4, 4);
    f.plans = vec![
        plan("none", "ready"),
        plan("planned", "ready"),
        plan("orphan", "ready"),
        plan("go", "ready"),
    ];
    f.ceilings = vec![
        ("none".into(), None),
        ("planned".into(), Some("plan".into())),
    ];
    // `orphan` is answered by no open item: its only item is done.
    f.items = vec![{
        let mut done = item(
            "it-orphan",
            "P2",
            "2026-11-01",
            Some("execute"),
            &["plans/orphan/plan.md"],
            &[],
        );
        done.status = "done".into();
        done
    }];
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    let mut got = decisions(&f);
    got.sort();
    assert_eq!(
        got,
        vec![
            ("plan:go".into(), "admitted".into()),
            ("plan:none".into(), "held-no-ceiling".into()),
            ("plan:orphan".into(), "held-no-ceiling".into()),
            ("plan:planned".into(), "held-ceiling:plan".into()),
        ]
    );
    // The read view agrees with the wake.
    let view = supervisor::plans(
        &f.plans,
        &[],
        &plan_holds(&f.plans, &[], &f.work(&f.plans).unwrap()),
        &[],
        HANDLE,
        "p1",
        &|_| Holder::NotLive,
        4,
        M,
        &listed(&f.plans),
    );
    let open: Vec<&str> = view
        .rows
        .iter()
        .filter(|r| r.admissible)
        .map(|r| r.dir.as_str())
        .collect();
    assert_eq!(open, vec!["go"]);
}

// Criterion 11 at admission (D19, D20): a ready plan whose item a running plan's item waits on goes first.
#[test]
fn a_ready_plan_whose_item_blocks_running_work_is_admitted_before_an_older_plan() {
    let mut f = admission_fixture(4, 1);
    f.plans = vec![
        plan("older", "ready"),
        plan("fixer", "ready"),
        running("working", Some("head:lead-working")),
    ];
    f.plans[1].created = "2026-12-01".into();
    f.live_roles.borrow_mut().push("head:lead-working".into());
    f.activity.set(Some(Activity::Busy));
    f.items = vec![item(
        "it-working",
        "P2",
        "2026-11-01",
        Some("execute"),
        &["plans/working/plan.md"],
        &["it-fixer"],
    )];
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(
        decisions(&f),
        vec![
            ("plan:fixer".into(), "admitted".into()),
            ("plan:older".into(), "held-no-lane".into()),
        ]
    );
}

// The work-item record is read through a door: an unreadable one never reads as "no commitment".
#[test]
fn an_unreadable_work_item_record_admits_nothing_and_leaves_judgement() {
    let mut f = admission_fixture(4, 4);
    f.work_error = Some("work-item-unreadable:store-open-failed".into());
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert!(f.admitted.borrow().is_empty());
}

#[test]
fn an_urgent_plan_beside_a_lead_of_unknown_activity_never_counts_that_lead_as_free() {
    let f = urgent_fixture(1, 2, Activity::Unknown);
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.started.borrow().is_empty() && f.stopped.borrow().is_empty());
    assert!(decisions(&f).is_empty());
    assert_eq!(wake_outcomes(&f), vec!["held-max-leads"]);
}

#[test]
fn an_unknown_lead_identity_holds_a_slot_whether_or_not_a_running_plan_names_it() {
    for named in [false, true] {
        let mut f = admission_fixture(1, 2);
        if named {
            f.plans.push(running("working", Some("head:lead-working")));
        }
        f.unknown_roles.push("head:lead-working".into());
        assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
        assert!(f.started.borrow().is_empty());
        assert!(f.admitted.borrow().is_empty());
    }
}

#[test]
fn admission_uses_identity_leads_not_only_the_ones_named_by_running_plans() {
    let f = admission_fixture(1, 2);
    f.live_roles.borrow_mut().push("head:lead-orphan".into());
    f.wake();
    assert!(f.started.borrow().is_empty());
    assert!(f.admitted.borrow().is_empty());
}

// The static cap cases cannot observe machine facts changing during a paths land.
#[test]
fn admission_rechecks_caps_and_lane_availability_after_each_publication() {
    for (max_leads, free_lanes) in [(1, 2), (2, 0)] {
        let mut f = admission_fixture(2, 2);
        f.later_capacity = Some(Capacity {
            max_leads,
            fast_lane_leads: 0,
            head_seats: free_lanes,
            due_leads: Default::default(),
        });
        assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
        assert_eq!(f.admitted.borrow().len(), 1);
    }
}

#[test]
fn an_unreadable_identity_directory_refuses_admission_without_consuming_the_event() {
    let mut f = admission_fixture(2, 2);
    f.identity_error = Some("identity-unreadable".into());
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert!(f.admitted.borrow().is_empty());
    assert_eq!(
        decisions(&f),
        vec![("plan:alpha".into(), "identity-unreadable".into())]
    );
    assert_eq!(f.events.borrow().len(), 1);
}

#[test]
fn a_failed_publication_never_starts_a_lead() {
    let mut f = admission_fixture(2, 2);
    f.admission_error = Some("land-gate-failed".into());
    f.wake();
    assert!(f.admitted.borrow().is_empty());
    assert!(f
        .started
        .borrow()
        .iter()
        .all(|(persona, _)| persona == "supervisor"));
    assert_eq!(
        decisions(&f),
        vec![(
            "plan:alpha".into(),
            "admission-claim-refused:land-gate-failed plan=plans/alpha/plan.md source=[]".into()
        )]
    );
    assert_eq!(
        f.publication_attempts.get(),
        1,
        "lower-priority plans must wait"
    );
    assert_eq!(f.events.borrow().len(), 1);
}

#[test]
fn a_publication_refused_over_backlog_items_records_each_item_and_rule_after_the_code() {
    let mut f = admission_fixture(2, 2);
    f.admission_error = Some(AdmitRefusal {
        code: "write-item-invalid".into(),
        items: vec![
            RefusedItem {
                item: "p-aaaaaaaaaa".into(),
                rule: "drift-done-item-plan-running".into(),
            },
            RefusedItem {
                item: "p-bbbbbbbbbb".into(),
                rule: "duplicate-id".into(),
            },
        ],
    });
    f.wake();
    assert_eq!(
        decisions(&f),
        vec![(
            "plan:alpha".into(),
            "admission-claim-refused:write-item-invalid \
             item=p-aaaaaaaaaa rule=drift-done-item-plan-running item=p-bbbbbbbbbb rule=duplicate-id"
                .into()
        )]
    );
}

#[test]
fn two_overlapping_ready_plans_are_both_admitted_in_one_wake() {
    let mut f = admission_fixture(2, 2);
    f.plans[0].footprint = f.plans[1].footprint.clone();
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.admitted.borrow().len(), 2);
    assert_eq!(
        decisions(&f),
        vec![
            ("plan:alpha".into(), "admitted".into()),
            ("plan:beta".into(), "admitted".into()),
        ]
    );
}

#[test]
fn a_dependency_hold_is_recorded_and_never_needs_an_llm() {
    let mut f = admission_fixture(2, 2);
    f.plans.push(plan("unfinished", "draft"));
    for p in f.plans.iter_mut().filter(|p| p.status == "ready") {
        p.blocked_by.push("unfinished".into());
    }
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert!(f.started.borrow().is_empty());
    assert!(decisions(&f)
        .iter()
        .all(|(_, reason)| reason == "held-blocked"));
}

#[test]
fn an_unclassifiable_ready_plan_keeps_the_event_for_judgement_without_blocking_readable_plans() {
    let mut f = admission_fixture(2, 2);
    f.plan_unclassified = true;
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(f.admitted.borrow().len(), 2);
    assert_eq!(f.events.borrow().len(), 1);
}

#[test]
fn a_blocked_by_on_an_unreadable_non_ready_plan_directory_is_not_dangling_and_raises_no_judgement()
{
    let mut f = admission_fixture(2, 2);
    f.unreadable_dirs = vec!["old-broken".into()];
    f.plans[0].blocked_by.push("old-broken".into());
    // No judgement is raised, so the wake does not start the supervisor: beta waits on a plan that is not
    // done (not on a dangling edge) and alpha is admitted.
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(decisions(&f)[1].1, "held-blocked");
    assert_eq!(f.admitted.borrow().len(), 1);
}

#[test]
fn a_ready_plan_with_an_invalid_footprint_goes_to_judgement() {
    let mut f = admission_fixture(2, 2);
    f.plans[0].footprint.clear();
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(decisions(&f)[1].1, "held-footprint-empty");
    assert_eq!(f.admitted.borrow().len(), 1);
}

#[test]
fn a_ready_plan_in_a_blocked_by_cycle_is_held_by_name_and_goes_to_judgement() {
    let mut f = admission_fixture(2, 2);
    // alpha and beta wait on each other: neither can ever be done, so this is a conflict, not a wait.
    f.plans[0].blocked_by.push("alpha".into());
    f.plans[1].blocked_by.push("beta".into());
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert!(f.admitted.borrow().is_empty());
    assert!(decisions(&f)
        .iter()
        .all(|(_, reason)| reason == "held-cycle"));
    assert_eq!(
        f.events.borrow().len(),
        1,
        "the event is kept for judgement"
    );
}

#[test]
fn a_blocked_by_naming_no_plan_is_held_as_a_dangling_edge_and_goes_to_judgement() {
    let mut f = admission_fixture(2, 2);
    f.plans[0].blocked_by.push("renamed-away".into());
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert_eq!(decisions(&f)[0].1, "admitted");
    assert_eq!(decisions(&f)[1].1, "held-dangling-edge");
}

#[test]
fn a_ready_plan_overlapping_a_running_plan_is_admitted_and_the_overlap_is_reported() {
    let mut f = admission_fixture(3, 2);
    f.plans.push(plan("gamma", "running"));
    f.plans[1].footprint = vec!["gamma/".into()];
    f.plans[0].footprint = vec!["beta/".into()];
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.admitted.borrow().len(), 2, "overlap never holds a plan");
    let view = supervisor::plans(
        &f.plans,
        &[],
        &plan_holds(&f.plans, &[], &committed(&f.plans)),
        &[],
        HANDLE,
        "p1",
        &|_| Holder::NotLive,
        3,
        M,
        &listed(&f.plans),
    );
    let row = view.rows.iter().find(|r| r.dir == "alpha").unwrap();
    assert_eq!(
        row.overlaps,
        vec![("gamma".to_owned(), vec!["gamma/".to_owned()])]
    );
}

#[test]
fn admission_fact_errors_preserve_judgement_events_even_after_a_lead_started() {
    // Static config/Identity tests cannot observe a refusal on a later admission iteration.
    struct BrokenKeeper<'a> {
        fake: &'a Fake,
        failure: &'static str,
        raised: RefCell<Vec<Decision>>,
    }
    impl Snapshot for BrokenKeeper<'_> {
        fn read(&self) -> Result<(Vec<Input>, Caps), String> {
            if self.failure == "source" {
                return Err("source-failed".into());
            }
            Ok((
                vec![Input {
                    record: serde_json::from_value(serde_json::json!({"item": "a", "step": "b"}))
                        .unwrap(),
                    item_closed: false,
                    actor: keeper::ActorState::Unknown,
                }],
                Caps {
                    starts: 0.into(),
                    takes: Default::default(),
                    held: Default::default(),
                    due: Default::default(),
                },
            ))
        }
    }
    impl History for BrokenKeeper<'_> {
        fn read(&self) -> Result<Vec<Decision>, String> {
            Ok(vec![])
        }
        fn record(&self, _: &Decision) -> Result<(), String> {
            Ok(())
        }
    }
    impl Players for BrokenKeeper<'_> {
        fn start(&self, _: &Decision, _: &Need) -> Result<(), String> {
            panic!("no player")
        }
        fn wake(&self, _: &Decision, _: &Need) -> Result<(), String> {
            panic!("no player")
        }
    }
    impl Raise for BrokenKeeper<'_> {
        fn raise(&self, decision: &Decision, _: i64) -> Result<(), String> {
            self.raised.borrow_mut().push(decision.clone());
            if decision.item != "keeper" || self.failure == "all-raises" {
                return Err("raise-failed".into());
            }
            let Action::Raise { event: kind, .. } = &decision.action else {
                panic!("not a raise")
            };
            self.fake
                .events
                .borrow_mut()
                .push(event("keeper-error", kind, &decision.item));
            Ok(())
        }
    }
    // Keeper source/raise failures must fall through too, even if reporting the failure fails.
    for failure in ["source", "raise", "all-raises"] {
        let f = admission_fixture(2, 2);
        let admission = f.ports();
        let broken = BrokenKeeper {
            fake: &f,
            failure,
            raised: RefCell::new(vec![]),
        };
        let ports = fgos_supervision::wake::ScheduledPorts {
            admission: &admission,
            keeper: keeper::Ports {
                snapshot: &broken,
                history: &broken,
                players: &broken,
                raise: &broken,
            },
            moot: &|| {},
        };
        assert_eq!(
            wake(
                &ports,
                &SETTINGS,
                Trigger {
                    trigger: "tick",
                    subject: "r1"
                }
            ),
            WakeOutcome::Started
        );
        assert_eq!(f.admitted.borrow().len(), 2);
        assert_eq!(f.started.borrow().last().unwrap().0, "supervisor");
        assert!(
            f.handled.borrow().is_empty(),
            "capacity event stays open for judgement"
        );
        let raised = broken.raised.borrow();
        let last = raised.last().unwrap();
        assert!(matches!(&last.action, Action::Raise { event, .. } if event == "needs-judgement"));
        assert_eq!(
            last.reason,
            if failure == "source" {
                "keeper-failed:source-failed"
            } else {
                "keeper-failed:raise-failed"
            }
        );
        assert_eq!(
            f.spans.borrow().last().unwrap().error,
            if failure == "source" {
                "source-failed"
            } else {
                "raise-failed"
            }
        );
    }
    for kind in [
        "plan-done",
        "question-answered",
        "lead-ended",
        "discussion-settled",
    ] {
        for after_start in [false, true] {
            for identity in [false, true] {
                let mut f = admission_fixture(2, 2).with_event(kind);
                let error = Some("facts-unreadable".into());
                match (identity, after_start) {
                    (false, false) => f.capacity_error = error,
                    (false, true) => f.later_capacity_error = error,
                    (true, false) => f.identity_error = error,
                    (true, true) => f.later_identity_error = error,
                }
                assert_eq!(f.wake(), WakeOutcome::Started);
                assert_eq!(f.admitted.borrow().len(), usize::from(after_start));
                assert_eq!(f.started.borrow().last().unwrap().0, "supervisor");
                let decisions = decisions(&f);
                assert_eq!(
                    decisions.last().unwrap(),
                    &(
                        format!("plan:{}", if after_start { "beta" } else { "alpha" }),
                        "facts-unreadable".into(),
                    )
                );
                assert_eq!(f.events.borrow().len(), 2);
            }
        }
    }
}

#[test]
fn one_portfolio_snapshot_serves_finished_head_closure_and_admission() {
    // Admission-only tests do not prove that closure shares the same trunk snapshot.
    let mut f = admission_fixture(3, 2);
    let mut done = running("finished", Some("head:lead-finished"));
    done.status = "done".into();
    f.plans.push(done);
    f.live_roles.borrow_mut().push("head:lead-finished".into());
    f.activity.set(Some(Activity::Idle));
    assert_eq!(f.wake(), WakeOutcome::NothingAdmissible);
    assert_eq!(f.portfolio_reads.get(), 1);
    assert_eq!(
        f.stopped.borrow().as_slice(),
        &[("lead".into(), "finished".into())]
    );
    assert_eq!(f.admitted.borrow().len(), 2);
}

#[test]
fn unreadable_admission_config_refuses_instead_of_falling_back_to_a_cap() {
    let mut f = admission_fixture(2, 2);
    f.capacity_error = Some("config-invalid:supervisor.maxLeads".into());
    assert_eq!(f.wake(), WakeOutcome::Started);
    assert!(f.admitted.borrow().is_empty());
    assert_eq!(
        f.spans.borrow()[0].error,
        "config-invalid:supervisor.maxLeads"
    );
    assert_eq!(f.events.borrow().len(), 1);
}

/// A fake work-item record for admission: one plan's status and a scripted claim answer.
struct AdmissionRecord {
    status: &'static str,
    claim_answer: Result<(), &'static str>,
    log: RefCell<Vec<String>>,
}

impl fgos_supervision::portfolio::ArtifactRecord for AdmissionRecord {
    fn holder_on_origin(&self, _: &str) -> Result<Option<(String, String)>, String> {
        Ok(None)
    }
    fn artifacts(
        &self,
    ) -> Result<
        std::collections::BTreeMap<String, fgos_supervision::portfolio::ArtifactFacts>,
        String,
    > {
        let facts = fgos_supervision::portfolio::ArtifactFacts {
            status: Some(self.status.to_owned()),
            ..Default::default()
        };
        Ok([("plan:ready-plan".to_owned(), facts)].into())
    }
    fn item_status(&self, _: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn claim(
        &self,
        address: &str,
        holder: &str,
        base: Option<&str>,
        why: &str,
    ) -> Result<(), String> {
        self.log.borrow_mut().push(format!(
            "claim {address} {holder} {} why={why}",
            base.unwrap_or("-")
        ));
        self.claim_answer.map_err(str::to_owned)
    }
    fn claim_reopening(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        unreachable!("admission reopens nothing")
    }
    fn set_status(&self, address: &str, status: &str) -> Result<(), String> {
        self.log
            .borrow_mut()
            .push(format!("set {address} {status}"));
        Ok(())
    }
    fn release(&self, address: &str, holder: &str, _: &str) -> Result<(), String> {
        self.log
            .borrow_mut()
            .push(format!("release {address} {holder}"));
        Ok(())
    }
}

fn plan_file_says_draft() -> Plan {
    let mut plan = running("ready-plan", None);
    plan.status = "draft".into();
    plan
}

#[test]
fn admission_reads_ready_from_the_record() {
    // The file says draft and the record says ready: the plan is admitted, claimed at the trunk tip, then running.
    let record = AdmissionRecord {
        status: "ready",
        claim_answer: Ok(()),
        log: RefCell::default(),
    };
    fgos_supervision::wake::admit_on_record(
        &record,
        &plan_file_says_draft(),
        "head:lead-a",
        "tip1",
        "admitted-order:tier",
    )
    .unwrap();
    assert_eq!(
        *record.log.borrow(),
        [
            // Admission gives its own reason, so a take that differs from the advice never waits for a person (VO-D5).
            "claim plan:ready-plan head:lead-a tip1 why=admitted-order:tier",
            "set plan:ready-plan running"
        ]
    );
    // A plan the record no longer holds as ready is stale, whatever the file says.
    let stale = AdmissionRecord {
        status: "running",
        claim_answer: Ok(()),
        log: RefCell::default(),
    };
    let refused = fgos_supervision::wake::admit_on_record(
        &stale,
        &plan_file_says_draft(),
        "head:lead-a",
        "tip1",
        "admitted-order:tier",
    )
    .unwrap_err();
    assert_eq!(refused.code, "admission-plan-stale");
    assert!(stale.log.borrow().is_empty());
}

#[test]
fn a_claim_this_role_already_holds_is_ours_and_admission_goes_on_to_running() {
    // An earlier wake claimed, then failed to write `running`: the next wake finds its own claim and finishes.
    let own = AdmissionRecord {
        status: "ready",
        claim_answer: Err("held-claimed:head:lead-a"),
        log: RefCell::default(),
    };
    fgos_supervision::wake::admit_on_record(
        &own,
        &plan_file_says_draft(),
        "head:lead-a",
        "tip1",
        "admitted-order:tier",
    )
    .unwrap();
    assert_eq!(
        *own.log.borrow(),
        [
            // Admission gives its own reason, so a take that differs from the advice never waits for a person (VO-D5).
            "claim plan:ready-plan head:lead-a tip1 why=admitted-order:tier",
            "set plan:ready-plan running"
        ]
    );
    // Another role's claim is still a refusal that writes no status.
    let other = AdmissionRecord {
        status: "ready",
        claim_answer: Err("held-claimed:head:lead-b"),
        log: RefCell::default(),
    };
    let refused = fgos_supervision::wake::admit_on_record(
        &other,
        &plan_file_says_draft(),
        "head:lead-a",
        "tip1",
        "admitted-order:tier",
    )
    .unwrap_err();
    assert_eq!(refused.code, "held-claimed:head:lead-b");
    assert_eq!(
        *other.log.borrow(),
        ["claim plan:ready-plan head:lead-a tip1 why=admitted-order:tier"]
    );
}

#[test]
fn admission_starts_nothing_without_the_claim() {
    // A claim refused held-other-machine writes no running status; the wake starts no session on an Err.
    let record = AdmissionRecord {
        status: "ready",
        claim_answer: Err("held-other-machine:m2"),
        log: RefCell::default(),
    };
    let refused = fgos_supervision::wake::admit_on_record(
        &record,
        &plan_file_says_draft(),
        "head:lead-a",
        "tip1",
        "admitted-order:tier",
    )
    .unwrap_err();
    assert_eq!(refused.code, "held-other-machine:m2");
    assert_eq!(
        *record.log.borrow(),
        ["claim plan:ready-plan head:lead-a tip1 why=admitted-order:tier"]
    );
}

/// Every event of `kind` the fake queue ever raised, handled or not.
fn raised_of(f: &Fake, kind: &str) -> Vec<RaisedEvent> {
    f.raised
        .borrow()
        .iter()
        .filter(|e| e.kind == kind)
        .cloned()
        .collect()
}

fn p0(mut p: Plan) -> Plan {
    p.priority = "P0".into();
    p
}

// Criterion 7 (D18): no other test raises the goal-list reminder.
#[test]
fn an_unhealthy_goal_list_raises_one_owner_notice_across_wakes_and_admission_goes_on() {
    let mut f = admission_fixture(4, 4);
    f.goal_limits = Some(GoalLimits {
        min_active: 1,
        review_days: 30,
    });
    f.wake();
    f.wake();
    let notices = raised_of(&f, "owner-notice");
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(notices[0].subject, "work:goal-list#pull-goal-list");
    assert!(
        notices[0].reason.contains("below-n"),
        "{}",
        notices[0].reason
    );
    assert!(
        !f.admitted.borrow().is_empty(),
        "the pull goes on without goals"
    );
    // The notice is left for the supervisor, never closed by the watcher.
    assert!(f
        .handled
        .borrow()
        .iter()
        .all(|(id, _)| *id != notices[0].id));
}

// Criterion 13 (D19): the P0-over-a-waiting-flow-blocker and goal-order-fights-graph reminders, each once.
#[test]
fn a_p0_over_a_waiting_flow_blocker_and_a_goal_order_that_fights_the_graph_each_raise_one_notice() {
    let mut f = admission_fixture(4, 4);
    f.plans = vec![
        p0(plan("urgent", "ready")),
        running("working", Some("head:lead-working")),
    ];
    f.live_roles.borrow_mut().push("head:lead-working".into());
    f.activity.set(Some(Activity::Busy));
    let mut goal = item("g1", "P2", "2026-11-01", None, &[], &[]);
    goal.work_type = "goal".into();
    goal.goal_rank = Some(1);
    goal.active = Some(true);
    goal.reviewed = Some("2026-12-16".into());
    let mut first = item("first", "P2", "2026-11-01", Some("plan"), &[], &["later"]);
    first.goal = Some("g1".into());
    // `later` serves a lower-ranked goal: a goal-less unblocker would take the goal-less slot, ahead of `first`,
    // and no longer fight the graph.
    let mut g2 = item("g2", "P2", "2026-11-01", None, &[], &[]);
    g2.work_type = "goal".into();
    g2.goal_rank = Some(2);
    g2.active = Some(true);
    g2.reviewed = Some("2026-12-16".into());
    let mut later = item("later", "P2", "2026-12-01", Some("plan"), &[], &[]);
    later.goal = Some("g2".into());
    f.items = vec![
        item(
            "it-working",
            "P2",
            "2026-11-01",
            Some("execute"),
            &["plans/working/plan.md"],
            &["blocker"],
        ),
        item("blocker", "P2", "2026-11-02", Some("plan"), &[], &[]),
        goal,
        g2,
        first,
        later,
    ];
    f.wake();
    f.wake();
    let mut subjects: Vec<String> = raised_of(&f, "owner-notice")
        .into_iter()
        .map(|e| e.subject)
        .collect();
    subjects.sort();
    assert_eq!(
        subjects,
        vec![
            "work:first#pull-order-fights-graph".to_owned(),
            "work:it-urgent#pull-p0-over-flow-blocker".to_owned(),
        ]
    );
}

// Criterion 13 (D19, D21): a flow-blocker no machine has room for is recorded on the first run and named to the
// owner once from the second; the queue holds both records.
#[test]
fn a_flow_blocker_listed_for_no_machine_for_want_of_room_across_runs_raises_one_notice() {
    let mut f = Fake::new();
    f.items = vec![
        item(
            "it-working",
            "P2",
            "2026-11-01",
            Some("execute"),
            &[],
            &["it-fixer"],
        ),
        item("it-fixer", "P2", "2026-11-02", Some("execute"), &[], &[]),
    ];
    let work = f.work(&[]).unwrap();
    let targets = vec!["it-working".to_owned()];
    let order = pull_order(
        &work.view,
        &PullFacts {
            now: &work.now,
            flow_targets: &targets,
            incidents: &[],
            signals: &[],
        },
        PLAN,
    );
    let decided = Decisions {
        held: vec![Held {
            item: "it-fixer".into(),
            phase: None,
            reason: Reason::NoRoom,
        }],
        ..Decisions::default()
    };
    let limits = GoalLimits {
        min_active: 0,
        review_days: 30,
    };
    let run = || {
        let (reports, held) = decision_jumps(&order, &decided, &work.now);
        report_pull(&f, &limits, &work, &targets, &[], reports, &held);
    };
    run();
    f.wake();
    assert!(
        raised_of(&f, "owner-notice").is_empty(),
        "one run is no wait yet"
    );
    let marks = raised_of(&f, "pull-jump");
    assert_eq!(marks.len(), 1);
    assert!(
        f.handled
            .borrow()
            .iter()
            .any(|(id, by)| *id == marks[0].id && by == "watcher"),
        "a jump record is closed by the watcher, never asked"
    );
    run();
    run();
    let notices = raised_of(&f, "owner-notice");
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(
        notices[0].subject,
        "work:it-fixer#pull-flow-blocker-waiting"
    );
}

#[test]
fn an_all_parked_running_plan_leaves_the_planner_cap_and_stays_in_every_other_count() {
    let parked = |dir: &str, lead: &str| {
        let mut plan = running(dir, Some(lead));
        plan.phases[0].status = "parked".to_owned();
        plan
    };
    let mut fast = parked("q", "lead:S2");
    fast.lane = Some("fast".to_owned());
    let mut plans = [parked("p", "lead:S1"), fast];
    // The plans' own leads live: neither they nor their plans take a planner's place.
    let roles = ["lead:S1".to_owned(), "lead:S2".to_owned()];
    let live = |_: &str| Holder::Live {
        project_id: "p1".into(),
    };
    let counted = |plans: &[Plan]| {
        supervisor::planner_cap_lead_load(plans, &roles, HANDLE, "p1", &live, M, 1)
    };
    assert_eq!(counted(&plans), 0);
    assert!(supervisor::planner_slot_free(0, 1, 2));
    // `maxLeads` still counts them, so a parked plan that goes on has its lead slot.
    assert_eq!(
        supervisor::lead_load(&plans, &roles, HANDLE, "p1", &live, M),
        2
    );
    assert_eq!(supervisor::fast_lead_load(&plans, M), 1);
    assert!(!supervisor::planner_slot_free(0, 2, 2));
    // One unfinished phase that is not parked, beside the parked one, and the plan counts again.
    let mut open = plans[0].phases[0].clone();
    open.status = "todo".to_owned();
    plans[0].phases.push(open);
    assert_eq!(counted(&plans), 1);
}

#[test]
fn running_fast_plans_inside_the_reserve_do_not_count_against_max_leads() {
    let mut fast = plan("fast-one", "running");
    fast.lane = Some("fast".to_owned());
    let normal = plan("normal-one", "running");
    let plans = [fast, normal];
    let fast_load = supervisor::fast_lead_load(&plans, M);
    assert_eq!(fast_load, 1);
    // Two running plans, one of them fast inside a reserve of 1: the cap sees one lead, so `maxLeads` 1 still holds
    // a planner start and a lead start for a plan not yet running.
    assert_eq!(supervisor::capped_lead_load(2, fast_load, 1), 1);
    // A fast plan beyond the reserve counts as any plan does.
    assert_eq!(supervisor::capped_lead_load(3, 2, 1), 2);
    // Admission and the keeper share this arithmetic.
    assert!(supervisor::lead_slot_free(false, 2, fast_load, 2, 1));
    assert!(!supervisor::lead_slot_free(false, 3, fast_load, 2, 1));
}

// No other test proves it: `run_keeper` used to fail the whole pass on any wake error, so one mail refused for
// a full share raised `keeper-failed` and starved the other records.
#[test]
fn a_keeper_mail_refused_for_a_full_share_is_a_recorded_hold_and_the_pass_goes_on() {
    use fgos_supervision::wake::run_keeper;
    struct Mail {
        refuse: &'static str,
        history: RefCell<Vec<Decision>>,
        woken: RefCell<Vec<String>>,
    }
    impl Snapshot for Mail {
        fn read(&self) -> Result<(Vec<Input>, Caps), String> {
            let record = |item: &str| {
                Input {
                record: serde_json::from_value(serde_json::json!({
                    "item": item, "step": "s", "needs": {"kind": "actor", "ref": format!("{item}-session")}
                }))
                .unwrap(),
                item_closed: false,
                actor: keeper::ActorState::Live,
            }
            };
            Ok((
                vec![record("a"), record("b")],
                Caps {
                    starts: 0.into(),
                    takes: Default::default(),
                    held: Default::default(),
                    due: Default::default(),
                },
            ))
        }
    }
    impl History for Mail {
        fn read(&self) -> Result<Vec<Decision>, String> {
            Ok(vec![])
        }
        fn record(&self, d: &Decision) -> Result<(), String> {
            self.history.borrow_mut().push(d.clone());
            Ok(())
        }
    }
    impl Players for Mail {
        fn start(&self, _: &Decision, _: &Need) -> Result<(), String> {
            panic!("no start")
        }
        fn wake(&self, d: &Decision, _: &Need) -> Result<(), String> {
            self.woken.borrow_mut().push(d.item.clone());
            if d.item == "a" {
                Err(format!(
                    "keeper-door-exit-1: {}: share is full",
                    self.refuse
                ))
            } else {
                Ok(())
            }
        }
    }
    impl Raise for Mail {
        fn raise(&self, _: &Decision, _: i64) -> Result<(), String> {
            panic!("no raise")
        }
    }
    let run = |refuse| {
        let mail = Mail {
            refuse,
            history: RefCell::new(vec![]),
            woken: RefCell::new(vec![]),
        };
        let ports = keeper::Ports {
            snapshot: &mail,
            history: &mail,
            players: &mail,
            raise: &mail,
        };
        let result = run_keeper(&ports, 0);
        (result, mail)
    };
    let (result, mail) = run("sender-share-full");
    assert!(result.is_ok());
    assert_eq!(
        *mail.woken.borrow(),
        ["a", "b"],
        "the next record is still decided"
    );
    assert!(mail
        .history
        .borrow()
        .iter()
        .any(|d| d.item == "a" && d.action == Action::Hold && d.reason == "mail-full:a-session"));
    let (result, _) = run("mailbox-unreadable");
    assert!(result.is_err(), "any other refusal still fails the pass");
}

/// A keeper over one planner step that needs a head seat; `refusal` is what its start answers.
struct HeadKeeper {
    starts: usize,
    refusal: Option<&'static str>,
    history: RefCell<Vec<Decision>>,
}

const PLANNER: &str = "head:planner-forgent-topic";

impl HeadKeeper {
    fn new(starts: usize, refusal: Option<&'static str>) -> Self {
        Self {
            starts,
            refusal,
            history: Default::default(),
        }
    }
    fn run(&self, f: &Fake) {
        let admission = f.ports();
        admit_waiting(
            &ScheduledPorts {
                admission: &admission,
                keeper: keeper::Ports {
                    snapshot: self,
                    history: self,
                    players: self,
                    raise: self,
                },
                moot: &|| {},
            },
            Trigger {
                trigger: "seat-waiting",
                subject: "keeper-run",
            },
        );
    }
}

impl Snapshot for HeadKeeper {
    fn read(&self) -> Result<(Vec<Input>, Caps), String> {
        let input = Input {
            record: serde_json::from_value(serde_json::json!({
                "item": "topic", "step": "plan", "needs": {"kind": "role", "ref": PLANNER}
            }))
            .unwrap(),
            item_closed: false,
            actor: keeper::ActorState::NotLive,
        };
        let takes = [(input.record.key(), keeper::Seat::Head(PLANNER.into()))];
        let caps = Caps {
            starts: keeper::Starts::Seats {
                heads: self.starts,
                workers: 0,
            },
            takes: takes.into(),
            held: Default::default(),
            due: Default::default(),
        };
        Ok((vec![input], caps))
    }
}
impl History for HeadKeeper {
    fn read(&self) -> Result<Vec<Decision>, String> {
        Ok(self.history.borrow().clone())
    }
    fn record(&self, d: &Decision) -> Result<(), String> {
        self.history.borrow_mut().push(d.clone());
        Ok(())
    }
}
impl Players for HeadKeeper {
    fn start(&self, _: &Decision, _: &Need) -> Result<(), String> {
        self.refusal.map_or(Ok(()), |why| Err(why.into()))
    }
    fn wake(&self, _: &Decision, _: &Need) -> Result<(), String> {
        panic!("no live head")
    }
}
impl Raise for HeadKeeper {
    fn raise(&self, _: &Decision, _: i64) -> Result<(), String> {
        Ok(())
    }
}

fn lead_of(dir: &str) -> String {
    format!("head:lead-{}", head_name(HANDLE, dir))
}

fn held(role: String, wait: SeatWait) -> HeldHead {
    HeldHead { role, wait }
}

#[test]
fn two_free_head_seats_admit_two_ready_plans_and_the_third_is_held_for_a_seat() {
    let mut f = admission_fixture(5, 2);
    f.plans = vec![
        plan("gamma", "ready"),
        plan("beta", "ready"),
        plan("alpha", "ready"),
    ];
    f.wake();
    assert_eq!(f.admitted.borrow().len(), 2);
    assert_eq!(
        f.passes.borrow()[0].held,
        [held(lead_of("gamma"), SeatWait::Seat)]
    );
    // Without a keeper pass nothing may be given up.
    assert!(!f.passes.borrow()[0].complete);
}

#[test]
fn a_due_lead_without_a_seat_is_counted_before_a_new_plan_and_only_once() {
    let due = |role: String| {
        Some(Capacity {
            max_leads: 5,
            fast_lane_leads: 0,
            head_seats: 2,
            due_leads: [role].into(),
        })
    };
    let mut f = admission_fixture(5, 2);
    f.capacity = due("head:lead-forgent-running".into());
    f.wake();
    assert_eq!(f.admitted.borrow().len(), 1);
    // A lead admitted in this wake shows as due at the next read; it takes one seat, not two.
    let mut f = admission_fixture(5, 2);
    f.later_capacity = due(lead_of("alpha"));
    f.wake();
    assert_eq!(f.admitted.borrow().len(), 2);
}

#[test]
fn a_floor_hold_is_reported_for_a_marker_and_a_lead_cap_hold_is_not() {
    let mut f = admission_fixture(5, 2);
    f.plans = vec![plan("alpha", "ready")];
    f.capacity_hold = Some("held-low-memory: 1 MiB available, floor 2 MiB".into());
    f.wake();
    assert_eq!(
        f.passes.borrow()[0].held,
        [held(lead_of("alpha"), SeatWait::Floor)]
    );
    let f = admission_fixture(0, 2);
    f.wake();
    assert!(f.passes.borrow()[0].held.is_empty());
}

#[test]
fn a_run_that_woke_nobody_admits_once_room_is_back_and_never_starts_the_supervisor() {
    let mut f = Fake::new().with_event("review-due");
    f.plans = vec![plan("alpha", "ready")];
    f.capacity_hold = Some("held-low-disk: 1 GiB free, floor 2 GiB".into());
    let keeper = HeadKeeper::new(0, None);
    keeper.run(&f);
    assert!(f.admitted.borrow().is_empty());
    f.capacity_hold = None;
    keeper.run(&f);
    assert_eq!(f.admitted.borrow().len(), 1);
    assert!(f.started.borrow().is_empty(), "no supervisor");
    assert_eq!(f.events.borrow().len(), 1, "no event is closed");
}

#[test]
fn every_keeper_run_reports_the_heads_still_held_and_the_starts_that_failed() {
    // An unchanged hold writes no new decision, yet the head still waits.
    let f = Fake::new();
    let keeper = HeadKeeper::new(0, None);
    keeper.run(&f);
    keeper.run(&f);
    assert_eq!(keeper.history.borrow().len(), 1);
    assert_eq!(f.passes.borrow().len(), 2);
    for pass in f.passes.borrow().iter() {
        assert_eq!(pass.held, [held(PLANNER.into(), SeatWait::Seat)]);
        assert!(pass.complete);
    }
    // A start the pool refused leaves a hold; any other refusal gives the turn up.
    let f = Fake::new();
    HeadKeeper::new(1, Some("lane-pool-full: no seat")).run(&f);
    assert_eq!(
        f.passes.borrow()[0].held,
        [held(PLANNER.into(), SeatWait::Seat)]
    );
    assert!(f.passes.borrow()[0].failed.is_empty());
    let f = Fake::new();
    HeadKeeper::new(1, Some("lease-refused")).run(&f);
    assert_eq!(f.passes.borrow()[0].failed, [PLANNER]);
    assert!(!f.passes.borrow()[0].complete);
    // A withdrawn plan is in no pass: a complete one clears its marker.
    let mut f = Fake::new();
    f.plans = vec![plan("alpha", "withdrawn")];
    HeadKeeper::new(1, None).run(&f);
    assert!(f.passes.borrow()[0].held.is_empty() && f.passes.borrow()[0].complete);
}

/// A release request is the keeper's alone: no supervisor queue lists it, `done` passes over it and no wake
/// starts a supervisor for it.
#[test]
fn a_cleanup_finding_is_hidden_only_when_the_digest_has_a_recipient() {
    for kind in ["worktree-delivered", "branch-merged", "branch-unmerged"] {
        for recipient in [false, true] {
            let mut f = Fake::new().with_event(kind);
            f.cleanup_digested = recipient;
            let shown = supervisor::queue(&f, &Roles).unwrap().len();
            assert_eq!(shown, usize::from(!recipient), "{kind} {recipient}");
            assert_eq!(
                supervisor::done(&f).is_ok(),
                recipient,
                "{kind} {recipient}"
            );
            assert_eq!(f.events.borrow().len(), 1, "{kind} stays open");
        }
    }
}

#[test]
fn a_release_request_is_never_the_supervisors() {
    let f = Fake::new().with_event("release-requested");
    assert!(supervisor::queue(&f, &Roles).unwrap().is_empty());
    assert!(supervisor::done(&f).is_ok());
    assert_eq!(f.wake(), WakeOutcome::NothingUnhandled);
    assert_eq!(f.events.borrow().len(), 1);
}

/// A keeper whose start cannot have its claim.
struct Unclaimable(HeadKeeper);

impl Players for Unclaimable {
    fn claim(&self, _: &Decision, _: &Need) -> Result<(), String> {
        Err("held-other-machine:m2".into())
    }
    fn start(&self, _: &Decision, _: &Need) -> Result<(), String> {
        panic!("a start refused its claim is never made")
    }
    fn wake(&self, _: &Decision, _: &Need) -> Result<(), String> {
        panic!("no live head")
    }
}

// Why no existing test proves it: a pool refusal is recorded after its start; this one records no start at all.
#[test]
fn a_start_refused_its_claim_is_one_hold_and_no_start() {
    use fgos_supervision::wake::run_keeper;
    let keeper = Unclaimable(HeadKeeper::new(1, None));
    let ports = keeper::Ports {
        snapshot: &keeper.0,
        history: &keeper.0,
        players: &keeper,
        raise: &keeper.0,
    };
    run_keeper(&ports, 0).unwrap();
    run_keeper(&ports, 0).unwrap();
    let history = keeper.0.history.borrow();
    assert_eq!(history.len(), 1, "{history:?}");
    assert_eq!(history[0].action, Action::Hold);
    assert_eq!(history[0].reason, "held-other-machine:m2");
}

#[test]
fn a_paused_or_queued_plan_holds_no_lead_slot_and_one_only_told_to_pause_still_does() {
    let halted = |halt| {
        let mut plan = running("alpha", Some("lead:A"));
        plan.halt = halt;
        let fast = {
            let mut fast = plan.clone();
            fast.lane = Some("fast".to_owned());
            fast
        };
        let live = vec!["lead:A".to_owned()];
        (
            supervisor::lead_load(&[plan.clone()], &[], HANDLE, "p1", &live_here, M),
            supervisor::lead_load(&[plan], &live, HANDLE, "p1", &live_here, M),
            supervisor::fast_lead_load(&[fast], M),
        )
    };
    assert_eq!(halted(None), (1, 1, 1));
    assert_eq!(halted(Some(Halt::Told)), (1, 1, 1));
    // Asleep it takes nothing; a session that is up again is room taken like any other.
    assert_eq!(halted(Some(Halt::Paused)), (0, 1, 0));
    // Behind another at a heavy step the plan gives no room, and its live lead is not counted back as a stray.
    assert_eq!(halted(Some(Halt::Queued)), (0, 0, 0));
}

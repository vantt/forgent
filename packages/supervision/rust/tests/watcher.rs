//! The watcher tick over fake ports: one behaviour per test.
use fgos_supervision::{
    notify::{MailboxNotifier, Notifier, NotifyOutcome},
    queue::{QueueError, Raised, RaisedEvent},
    watcher::{
        event_id, tick, Action, ClaimWatch, Clock, DeadHeadSocket, Definitions, EventSink, Fetch,
        HeldClaim, Mode, Outcome, Portfolio, Ports, QuestionsView, ReviewFinding, ReviewSettlement,
        Row, Settings, Span, Standing, State, StopOutcome, Telemetry, TickLock, TickState, Wake,
        WakeOutcome,
    },
};
use std::{any::Any, cell::RefCell, collections::BTreeMap};

const PACE: &str = "pace.json";
const DEF: &str = "def.json";

#[derive(Default)]
struct World {
    now: RefCell<i64>,
    rows: RefCell<Vec<Row>>,
    pace_rows: RefCell<Vec<Row>>,
    /// Whether a plan or discussion status commit reached the trunk since the last tick.
    status_changed: RefCell<bool>,
    /// The `since` instants the status check was asked about, in order.
    status_since: RefCell<Vec<i64>>,
    run_fails: RefCell<bool>,
    runs: RefCell<Vec<(Vec<String>, Option<i64>)>>,
    missing: RefCell<Vec<String>>,
    raised: RefCell<BTreeMap<String, RaisedEvent>>,
    /// Every `raise` call the tick made, with the events it carried: the batch shape is the point.
    raise_calls: RefCell<Vec<Vec<String>>>,
    wakes: RefCell<Vec<String>>,
    handled: RefCell<Vec<String>>,
    notified: RefCell<Vec<String>>,
    fetches: RefCell<u32>,
    refreshes: RefCell<u32>,
    refresh_fails: RefCell<bool>,
    state: RefCell<Option<State>>,
    busy: RefCell<bool>,
    spans: RefCell<Vec<Span>>,
    notifier_refuses: RefCell<bool>,
    /// What the supervisor looks like to the stop door: `None` is no live supervisor.
    supervisor_idle: RefCell<Option<bool>>,
    stops: RefCell<u32>,
    reviews: RefCell<u32>,
    review_fails: RefCell<bool>,
    /// Why no executor in the review pool can bind; `None` while one can.
    review_unbindable: RefCell<Option<String>>,
    review_settled: RefCell<bool>,
    /// The findings the settled review's claim listed.
    review_findings: RefCell<Vec<ReviewFinding>>,
    /// The queue refuses a raise of findings while set.
    raise_refused: RefCell<bool>,
    reviews_done: RefCell<Vec<String>>,
    /// The start instants the review port was given, in order.
    review_starts: RefCell<Vec<i64>>,
    /// The review answer ended without a usable result: the next read says `Failed`.
    review_failed: RefCell<bool>,
    /// The wake door refuses while set.
    wake_refuses: RefCell<bool>,
    /// How many `done` calls fail before one succeeds.
    review_done_failures: RefCell<u32>,
    /// The live heads whose request socket the fake kernel table does not hold.
    dead_sockets: RefCell<Vec<DeadHeadSocket>>,
    /// Whether any head is alive.
    head_alive: RefCell<bool>,
    /// The episode instant while the fake user manager is gone; `None` while it answers.
    manager_gone: RefCell<Option<String>>,
    /// The claim sweep's world: this machine, the claims of the record, how each machine's presence stands, the
    /// take-overs made, and what origin answers a taker (`false`: another taker won).
    me: RefCell<String>,
    held: RefCell<Vec<HeldClaim>>,
    standings: RefCell<BTreeMap<String, Standing>>,
    taken: RefCell<Vec<String>>,
    lost_race: RefCell<bool>,
    heartbeats: RefCell<Vec<i64>>,
}

/// The in-flight bound the fake review port reports, in seconds.
const REVIEW_BOUND: i64 = 600;

impl fgos_supervision::watcher::Review for World {
    fn unbindable_cause(&self) -> Option<String> {
        self.review_unbindable.borrow().clone()
    }
    fn start(&self, started_at: i64) -> Result<(), String> {
        *self.reviews.borrow_mut() += 1;
        self.review_starts.borrow_mut().push(started_at);
        if *self.review_fails.borrow() {
            Err("failed Unit".into())
        } else {
            Ok(())
        }
    }
    fn settled(&self, _started_at: i64, expired: bool) -> Result<ReviewSettlement, String> {
        if *self.review_settled.borrow() {
            // A settled answer stays readable until done is recorded.
            Ok(ReviewSettlement::Settled {
                unit_run_id: "unit-review-1".into(),
                findings: self.review_findings.borrow().clone(),
            })
        } else if std::mem::take(&mut *self.review_failed.borrow_mut()) || expired {
            Ok(ReviewSettlement::Failed)
        } else {
            Ok(ReviewSettlement::Running)
        }
    }
    fn done(&self, _started_at: i64, id: &str) -> Result<(), String> {
        if *self.review_done_failures.borrow() > 0 {
            *self.review_done_failures.borrow_mut() -= 1;
            return Err("record write failed".into());
        }
        *self.review_settled.borrow_mut() = false;
        self.reviews_done.borrow_mut().push(id.into());
        Ok(())
    }
    fn in_flight_bound_sec(&self) -> i64 {
        REVIEW_BOUND
    }
}

impl ClaimWatch for World {
    fn heartbeat(&self, interval_sec: i64) -> Result<(), String> {
        self.heartbeats.borrow_mut().push(interval_sec);
        Ok(())
    }
    fn machine(&self) -> Result<String, String> {
        Ok(self.me.borrow().clone())
    }
    fn claims(&self) -> Result<Vec<HeldClaim>, String> {
        Ok(self.held.borrow().clone())
    }
    fn standings(&self) -> Result<BTreeMap<String, Standing>, String> {
        Ok(self.standings.borrow().clone())
    }
    fn take_over(&self, claim: &HeldClaim, _reason: &str) -> Result<bool, String> {
        if *self.lost_race.borrow() {
            return Ok(false);
        }
        self.taken.borrow_mut().push(claim.address.clone());
        Ok(true)
    }
}
impl Clock for World {
    fn now(&self) -> i64 {
        *self.now.borrow()
    }
}
impl Fetch for World {
    fn fetch(&self) -> Result<(), String> {
        *self.fetches.borrow_mut() += 1;
        Ok(())
    }
}
impl Definitions for World {
    fn exists(&self, path: &str) -> bool {
        !self.missing.borrow().iter().any(|m| m == path)
    }
    fn run(&self, defs: &[String], since: Option<i64>) -> Result<Vec<Row>, String> {
        self.runs.borrow_mut().push((defs.to_vec(), since));
        if defs == [PACE.to_owned()] {
            return Ok(self.pace_rows.borrow().clone());
        }
        if *self.run_fails.borrow() {
            return Err("runner failed".into());
        }
        Ok(self.rows.borrow().clone())
    }
    fn dead_head_sockets(&self) -> Result<Vec<DeadHeadSocket>, String> {
        Ok(self.dead_sockets.borrow().clone())
    }
    fn head_alive(&self) -> Result<bool, String> {
        Ok(*self.head_alive.borrow())
    }
    fn user_manager_gone_since(&self) -> Result<Option<String>, String> {
        Ok(self.manager_gone.borrow().clone())
    }
    fn status_changed_since(&self, since: i64) -> Result<bool, String> {
        self.status_since.borrow_mut().push(since);
        Ok(*self.status_changed.borrow())
    }
}
impl Wake for World {
    fn wake(&self, kind: &str, subject: &str) -> WakeOutcome {
        self.wakes.borrow_mut().push(format!("{kind} {subject}"));
        if *self.wake_refuses.borrow() {
            return WakeOutcome::Refused;
        }
        WakeOutcome::Woken
    }
    fn stop_stuck(&self, _subject: &str) -> StopOutcome {
        let idle = *self.supervisor_idle.borrow();
        match idle {
            Some(true) => {
                *self.stops.borrow_mut() += 1;
                *self.supervisor_idle.borrow_mut() = None;
                StopOutcome::Stopped
            }
            _ => StopOutcome::Kept,
        }
    }
}
impl Notifier for World {
    fn notify(&self, event: &RaisedEvent) -> NotifyOutcome {
        if *self.notifier_refuses.borrow() {
            return NotifyOutcome::Refused("no".into());
        }
        self.notified.borrow_mut().push(event.kind.clone());
        NotifyOutcome::Sent
    }
}
impl Portfolio for World {
    fn counts(&self) -> Result<(u64, u64), String> {
        Ok((2, 1))
    }
}
impl QuestionsView for World {
    fn refresh(&self) -> Result<(), String> {
        *self.refreshes.borrow_mut() += 1;
        if *self.refresh_fails.borrow() {
            Err("down".into())
        } else {
            Ok(())
        }
    }
}
impl TickState for World {
    fn load(&self) -> Result<State, String> {
        self.state.borrow().ok_or_else(|| "missing".to_owned())
    }
    fn save(&self, state: State) -> Result<(), String> {
        *self.state.borrow_mut() = Some(state);
        Ok(())
    }
}
impl Telemetry for World {
    fn emit(&self, span: &Span) {
        self.spans.borrow_mut().push(span.clone());
    }
}
impl TickLock for World {
    fn try_take(&self) -> Result<Option<Box<dyn Any>>, String> {
        Ok(if *self.busy.borrow() {
            None
        } else {
            Some(Box::new(()))
        })
    }
}
impl EventSink for World {
    fn review_handled(&self, id: &str) -> Result<(), QueueError> {
        self.handled.borrow_mut().push(id.into());
        Ok(())
    }
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        if *self.raise_refused.borrow() && events.iter().any(|e| e.kind == "coordination-help") {
            return Err(QueueError {
                code: "store-unavailable",
                detail: "refused".into(),
            });
        }
        self.raise_calls
            .borrow_mut()
            .push(events.iter().map(|e| e.id.clone()).collect());
        let mut all = self.raised.borrow_mut();
        Ok(events
            .into_iter()
            .map(|event| {
                if all.contains_key(&event.id) {
                    Raised::Duplicate
                } else {
                    all.insert(event.id.clone(), event);
                    Raised::New
                }
            })
            .collect())
    }
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        let handled = self.handled.borrow();
        let mut open: Vec<RaisedEvent> = self
            .raised
            .borrow()
            .values()
            .filter(|e| !handled.contains(&e.id))
            .cloned()
            .collect();
        open.sort_by(|a, b| a.ts.cmp(&b.ts));
        Ok(open)
    }
}

fn row(kind: &str, subject: &str, ts: &str) -> Row {
    Row {
        kind: kind.into(),
        reason: "why".into(),
        next_command: "do".into(),
        subject: Some(subject.into()),
        ts: Some(ts.into()),
        unmeasured: false,
    }
}

fn settings(default_action: Action) -> Settings {
    Settings {
        active_interval_sec: 60,
        idle_interval_sec: 600,
        lookback_sec: 300,
        definitions: vec![DEF.into()],
        pace_definition: PACE.into(),
        default_action,
        actions: BTreeMap::new(),
    }
}

fn run(
    w: &World,
    notifier: Option<&dyn Notifier>,
    s: &Settings,
) -> fgos_supervision::watcher::TickReport {
    let ports = Ports {
        fetch: w,
        definitions: w,
        wake: w,
        review: w,
        notifier: notifier.unwrap_or(w),
        portfolio: w,
        questions: w,
        clock: w,
        state: w,
        telemetry: w,
        lock: w,
        queue: w,
        claims: w,
    };
    tick(&ports, s)
}

fn at(w: &World, now: i64) {
    *w.now.borrow_mut() = now;
}

#[test]
fn a_live_head_whose_socket_is_unbound_raises_one_head_socket_dead_event_per_episode() {
    let w = World::default();
    at(&w, 1000);
    w.dead_sockets.borrow_mut().push(DeadHeadSocket {
        head: "head:lead-x".into(),
        socket: "/run/x.sock".into(),
        since: "2026-12-02T10:00:00Z".into(),
    });
    let s = settings(Action::None);
    let first = run(&w, None, &s);
    assert_eq!(first.raised, 1);
    {
        let raised = w.raised.borrow();
        let event = raised.values().next().unwrap();
        assert_eq!(event.kind, "head-socket-dead");
        assert_eq!(event.subject, "head:lead-x");
    }
    at(&w, 1700);
    let second = run(&w, None, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(w.raised.borrow().len(), 1);

    // A new episode (the head lost its socket again after a restart) is a new event.
    w.dead_sockets.borrow_mut()[0].since = "2026-12-02T11:00:00Z".into();
    at(&w, 2400);
    assert_eq!(run(&w, None, &s).raised, 1);
    assert_eq!(w.raised.borrow().len(), 2);
}

#[test]
fn a_gone_user_manager_with_a_live_head_raises_one_waking_event_until_it_returns() {
    let w = World::default();
    at(&w, 1000);
    *w.head_alive.borrow_mut() = true;
    *w.manager_gone.borrow_mut() = Some("2026-12-05T10:00:00Z".into());
    let s = settings(Action::WakeSupervisor);
    let first = run(&w, None, &s);
    assert_eq!((first.raised, first.wakes), (1, 1));
    {
        let raised = w.raised.borrow();
        let event = raised.values().next().unwrap();
        assert_eq!(event.kind, "user-manager-gone");
        assert!(event.reason.contains("user manager"));
    }
    at(&w, 1700);
    let second = run(&w, None, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(w.raised.borrow().len(), 1);

    // Back clears it: nothing is raised while it answers, and the next outage is a new episode.
    *w.manager_gone.borrow_mut() = None;
    at(&w, 2400);
    assert_eq!(run(&w, None, &s).raised, 0);
    *w.manager_gone.borrow_mut() = Some("2026-12-05T11:00:00Z".into());
    at(&w, 3100);
    assert_eq!(run(&w, None, &s).raised, 1);
    assert_eq!(w.raised.borrow().len(), 2);
}

#[test]
fn a_gone_user_manager_with_no_live_head_raises_nothing() {
    let w = World::default();
    at(&w, 1000);
    *w.manager_gone.borrow_mut() = Some("2026-12-05T10:00:00Z".into());
    let r = run(&w, None, &settings(Action::WakeSupervisor));
    assert_eq!((r.raised, r.wakes), (0, 0));
    assert!(w.raised.borrow().is_empty());
}

#[test]
fn a_row_raises_once_and_a_second_tick_runs_no_second_action() {
    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    let s = settings(Action::WakeSupervisor);
    let first = run(&w, None, &s);
    assert_eq!((first.raised, first.wakes), (1, 1));
    at(&w, 1700);
    let second = run(&w, None, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(second.wakes, 1, "only the recovery wake, no second action");
    assert_eq!(w.wakes.borrow().len(), 2);
}

#[test]
fn an_unhandled_event_from_an_earlier_tick_gets_one_recovery_wake_with_the_oldest() {
    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().push(row("late", "p2", "t2"));
    let first = run(&w, None, &settings(Action::WakeSupervisor));
    assert_eq!((first.raised, first.wakes), (1, 1));
    // The wake did not mark the event handled; an older event arrives on tick 2.
    let mut s = settings(Action::None);
    s.actions.insert("late".into(), Action::WakeSupervisor);
    s.actions.insert("old".into(), Action::WakeSupervisor);
    w.rows.borrow_mut().push(row("old", "p1", "t1"));
    at(&w, 1700);
    let second = run(&w, None, &s);
    assert_eq!((second.raised, second.wakes), (1, 1));
    assert_eq!(
        *w.wakes.borrow(),
        vec!["late p2".to_owned(), "old p1".to_owned()]
    );
    w.handled.borrow_mut().extend(
        w.raised
            .borrow()
            .values()
            .map(|e| e.id.clone())
            .collect::<Vec<_>>(),
    );
    at(&w, 2400);
    assert_eq!(run(&w, None, &s).wakes, 0);
}

#[test]
fn an_unhandled_session_idle_event_with_action_none_makes_no_recovery_wake_but_a_wake_kind_still_does(
) {
    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().push(row("session-idle", "s1", "t1"));
    let mut s = settings(Action::WakeSupervisor);
    s.actions.insert("session-idle".into(), Action::None);
    let first = run(&w, None, &s);
    assert_eq!((first.raised, first.wakes), (1, 0));
    // The row stays unhandled; a later tick finds it a duplicate and must still not wake.
    at(&w, 1700);
    assert_eq!(run(&w, None, &s).wakes, 0);
    assert!(w.wakes.borrow().is_empty());
    // A plan with no progress raises a kind on the default wake route, with no explicit action entry: it reaches the supervisor, and a
    // later tick's recovery wake names it, not the older none-action row.
    w.rows
        .borrow_mut()
        .push(row("plan-no-progress", "plans/p1", "t2"));
    at(&w, 2400);
    assert_eq!(run(&w, None, &s).wakes, 1);
    at(&w, 3100);
    assert_eq!(run(&w, None, &s).wakes, 1);
    assert_eq!(
        *w.wakes.borrow(),
        vec![
            "plan-no-progress plans/p1".to_owned(),
            "plan-no-progress plans/p1".to_owned()
        ]
    );
}

#[test]
fn a_status_commit_makes_the_next_idle_tick_a_full_one_and_the_idle_interval_holds_otherwise() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
        review_started: None,
        review_failed: None,
    });
    at(&w, 1100);
    let quiet = run(&w, None, &settings(Action::None));
    assert_eq!((quiet.mode, quiet.outcome), (Mode::Idle, Outcome::Noop));
    assert_eq!(*w.fetches.borrow(), 0);

    *w.status_changed.borrow_mut() = true;
    at(&w, 1160);
    let changed = run(&w, None, &settings(Action::None));
    assert_eq!(changed.mode, Mode::Active);
    assert_eq!(*w.fetches.borrow(), 1);
    assert!(w.runs.borrow().iter().any(|(d, _)| d == &[DEF.to_owned()]));
    // Each check asks about the instant of the previous tick, so a commit between ticks is not missed.
    assert_eq!(*w.status_since.borrow(), vec![1000, 1100]);
}

#[test]
fn the_same_projection_row_over_three_ticks_raises_one_event_and_one_action() {
    let w = World::default();
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    let s = settings(Action::Notify);
    for now in [1000, 1100, 1200] {
        at(&w, now);
        assert_eq!(run(&w, None, &s).mode, Mode::Active);
    }
    let def_runs = w
        .runs
        .borrow()
        .iter()
        .filter(|(d, _)| d == &[DEF.to_owned()])
        .count();
    assert_eq!(def_runs, 3);
    assert_eq!(w.raised.borrow().len(), 1);
    assert_eq!(w.notified.borrow().len(), 1);
}

#[test]
fn a_late_commit_inside_the_lookback_is_asked_for() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1600),
        last_full_tick: Some(1000),
        review_started: None,
        review_failed: None,
    });
    at(&w, 1700);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t-old"));
    run(&w, None, &settings(Action::None));
    let runs = w.runs.borrow();
    let (_, since) = runs.iter().find(|(d, _)| d == &[DEF.to_owned()]).unwrap();
    assert_eq!(*since, Some(1000 - 300));
    assert_eq!(w.raised.borrow().len(), 1);
}

#[test]
fn an_ended_lead_over_an_empty_queue_records_one_lead_ended_event_and_the_next_tick_nothing_new() {
    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().push(row(
        "lead-ended",
        "head:lead-ops",
        "2026-11-18T02:30:00.000Z",
    ));
    let s = settings(Action::None);
    assert!(w.raised.borrow().is_empty());
    let first = run(&w, None, &s);
    assert_eq!((first.raised, first.duplicate), (1, 0));
    assert_eq!(w.raised.borrow().len(), 1);
    assert!(w.raised.borrow().values().all(|e| e.kind == "lead-ended"));
    // An open event keeps the supervisor busy, so the next tick runs the definitions again.
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    at(&w, 1060);
    let second = run(&w, None, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(w.raised.borrow().len(), 1);
}

#[test]
fn a_missing_state_raises_rows_in_the_window_once_and_the_next_tick_nothing_new() {
    let w = World::default();
    at(&w, 5000);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    let s = settings(Action::None);
    let first = run(&w, None, &s);
    assert_eq!(first.raised, 1);
    let runs = w
        .runs
        .borrow()
        .iter()
        .find(|(d, _)| d == &[DEF.to_owned()])
        .cloned()
        .unwrap();
    assert_eq!(runs.1, Some(5000 - 300));
    drop(runs);
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    at(&w, 5060);
    let second = run(&w, None, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    let def_runs = w
        .runs
        .borrow()
        .iter()
        .filter(|(d, _)| d == &[DEF.to_owned()])
        .count();
    assert_eq!(def_runs, 2);
}

#[test]
fn a_tick_with_many_answered_rows_raises_them_in_one_queue_call() {
    // The one owning proof of the one-read property: a tick with N > 1 answered rows folds the
    // queue's stream once, because it raises the whole tick in one call and answers it per event.
    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().extend([
        row("late", "p3", "t3"),
        row("early", "p1", "t1"),
        row("early", "p1", "t1"),
        row("middle", "p2", "t2"),
    ]);
    let report = run(&w, None, &settings(Action::WakeSupervisor));
    let calls = w.raise_calls.borrow();
    assert_eq!(calls.len(), 1, "the tick raises the queue once: {calls:?}");
    assert_eq!(calls[0].len(), 4, "with every answered row in the batch");
    assert_eq!(w.raised.borrow().len(), 3, "the repeated row is one event");
    assert_eq!(
        (report.raised, report.duplicate),
        (3, 1),
        "the counts equal the batch's answers"
    );
    assert_eq!(
        *w.wakes.borrow(),
        vec!["early p1".to_owned()],
        "one wake, with the oldest event that routed to a wake"
    );
}

#[test]
fn three_new_wake_events_in_one_tick_make_one_wake_with_the_oldest() {
    let w = World::default();
    at(&w, 1000);
    for (k, s, t) in [("b", "2", "t2"), ("a", "1", "t1"), ("c", "3", "t3")] {
        w.rows.borrow_mut().push(row(k, s, t));
    }
    let report = run(&w, None, &settings(Action::WakeSupervisor));
    assert_eq!(*w.wakes.borrow(), vec!["a 1".to_owned()]);
    assert_eq!((report.raised, report.wakes), (3, 1));
}

#[test]
fn new_wake_events_with_older_unhandled_ones_still_make_one_wake() {
    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().push(row("old", "p0", "t0"));
    run(&w, None, &settings(Action::None));
    let before = w.wakes.borrow().len();
    w.rows.borrow_mut().push(row("n1", "p1", "t1"));
    w.rows.borrow_mut().push(row("n2", "p2", "t2"));
    at(&w, 1700);
    let report = run(&w, None, &settings(Action::WakeSupervisor));
    assert_eq!(w.wakes.borrow().len() - before, 1);
    assert_eq!((report.raised, report.wakes), (2, 1));
}

#[test]
fn the_action_table_routes_by_kind_and_a_null_notify_to_counts_an_error() {
    let w = World::default();
    at(&w, 1000);
    for (k, s) in [("a", "1"), ("b", "2"), ("c", "3")] {
        w.rows.borrow_mut().push(row(k, s, "t"));
    }
    let mut s = settings(Action::None);
    s.actions.insert("a".into(), Action::WakeSupervisor);
    s.actions.insert("b".into(), Action::Notify);
    let report = run(&w, None, &s);
    assert_eq!(*w.wakes.borrow(), vec!["a 1".to_owned()]);
    assert_eq!(*w.notified.borrow(), vec!["b".to_owned()]);
    assert_eq!(
        (report.raised, report.wakes, report.notifies, report.errors),
        (3, 1, 1, 0)
    );

    let w = World::default();
    at(&w, 1000);
    w.rows.borrow_mut().push(row("b", "2", "t"));
    let unset = MailboxNotifier::new("fgos-not-a-real-host", None);
    let report = run(&w, Some(&unset), &s);
    assert_eq!((report.notifies, report.errors), (0, 1));
}

#[test]
fn an_idle_tick_runs_no_definition_and_an_active_one_fetches_and_runs_them() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
        review_started: None,
        review_failed: None,
    });
    at(&w, 1100);
    let idle = run(&w, None, &settings(Action::None));
    assert_eq!((idle.mode, idle.outcome), (Mode::Idle, Outcome::Noop));
    assert_eq!(*w.fetches.borrow(), 0);
    assert!(w.runs.borrow().iter().all(|(d, _)| d == &[PACE.to_owned()]));

    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    at(&w, 1160);
    let active = run(&w, None, &settings(Action::None));
    assert_eq!(active.mode, Mode::Active);
    assert_eq!(*w.fetches.borrow(), 1);
    assert!(w.runs.borrow().iter().any(|(d, _)| d == &[DEF.to_owned()]));
}

#[test]
fn every_tick_holding_the_lock_refreshes_questions_once_and_a_busy_one_does_not() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
        review_started: None,
        review_failed: None,
    });
    at(&w, 1100);
    run(&w, None, &settings(Action::None)); // idle
    assert_eq!(*w.refreshes.borrow(), 1);
    at(&w, 2000);
    *w.refresh_fails.borrow_mut() = true;
    let full = run(&w, None, &settings(Action::None));
    assert_eq!(*w.refreshes.borrow(), 2);
    assert_eq!(full.errors, 1);
    assert_eq!(
        *w.fetches.borrow(),
        1,
        "a refresh failure does not stop the tick"
    );
    *w.busy.borrow_mut() = true;
    run(&w, None, &settings(Action::None));
    assert_eq!(*w.refreshes.borrow(), 2);
}

#[test]
fn a_runner_failure_leaves_last_tick_unchanged_and_the_next_tick_raises_the_event() {
    let w = World::default();
    let before = State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
        review_started: None,
        review_failed: None,
    };
    *w.state.borrow_mut() = Some(before);
    at(&w, 2000);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    *w.run_fails.borrow_mut() = true;
    let failed = run(&w, None, &settings(Action::None));
    assert_eq!(failed.outcome, Outcome::Error);
    assert_eq!(*w.state.borrow(), Some(before));
    *w.run_fails.borrow_mut() = false;
    at(&w, 2060);
    assert_eq!(run(&w, None, &settings(Action::None)).raised, 1);
}

#[test]
fn a_busy_lock_skips_without_running_anything() {
    let w = World::default();
    *w.busy.borrow_mut() = true;
    let report = run(&w, None, &settings(Action::WakeSupervisor));
    assert_eq!(report.outcome, Outcome::SkippedBusy);
    assert!(w.runs.borrow().is_empty());
    assert_eq!(*w.fetches.borrow(), 0);
}

#[test]
fn a_notifier_refusal_is_counted_and_the_other_rows_still_run() {
    let w = World::default();
    at(&w, 1000);
    *w.notifier_refuses.borrow_mut() = true;
    w.rows.borrow_mut().push(row("a", "1", "t"));
    w.rows.borrow_mut().push(row("b", "2", "t"));
    let report = run(&w, None, &settings(Action::Notify));
    assert_eq!((report.raised, report.errors), (2, 2));
}

#[test]
fn malformed_unmeasured_and_missing_definition_rows_are_counted_not_raised() {
    let w = World::default();
    at(&w, 1000);
    let mut no_ts = row("a", "1", "t");
    no_ts.ts = None;
    let mut unmeasured = row("b", "2", "t");
    unmeasured.unmeasured = true;
    // A row the queue itself would refuse (an empty subject) is dropped here on its own too, so one
    // broken definition cannot refuse the whole tick's batch and silence every other wake.
    let refused = row("c", "", "tc");
    w.rows
        .borrow_mut()
        .extend([no_ts, unmeasured, refused, row("good", "p9", "t9")]);
    w.missing.borrow_mut().push("absent.json".into());
    let mut s = settings(Action::WakeSupervisor);
    s.definitions.push("absent.json".into());
    let report = run(&w, None, &s);
    assert_eq!((report.raised, report.errors, report.unmeasured), (1, 2, 2));
    assert_eq!(
        report.problems,
        vec![
            "definition a answered a row with no ts; the row was dropped".to_owned(),
            "definition c answered a row the queue refuses (ref is empty); the row was dropped"
                .to_owned(),
        ],
        "a dropped row is named, with the definition and the reason it was dropped"
    );
    assert_eq!(
        *w.raise_calls.borrow(),
        vec![vec![event_id("good", "p9", "t9")]],
        "the dropped rows never reach the queue; the good row goes in the same one raise"
    );
    assert_eq!(
        *w.wakes.borrow(),
        vec!["good p9".to_owned()],
        "the good row still raises and wakes despite the broken rows beside it"
    );
    let spans = w.spans.borrow();
    let problem = spans
        .last()
        .unwrap()
        .attrs
        .iter()
        .find(|(k, _)| *k == "fgos.watcher.problem");
    assert_eq!(problem.unwrap().1, report.problems.join("; "));
    assert_eq!(w.runs.borrow().last().unwrap().0, vec![DEF.to_owned()]);
}

#[test]
fn the_event_id_is_sixteen_hex_characters_of_kind_subject_ts() {
    let id = event_id("k", "s", "t");
    assert_eq!(id.len(), 16);
    assert!(id.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(id, event_id("k", "s", "t"));
    assert_ne!(id, event_id("k", "s", "t2"));
}

#[test]
fn the_span_carries_exactly_the_declared_attr_and_measure_names() {
    let w = World::default();
    at(&w, 1000);
    run(&w, None, &settings(Action::None));
    let kinds: serde_json::Value =
        serde_json::from_str(include_str!("../observe-kinds.json")).unwrap();
    let decl = &kinds["kinds"]["fgos.watcher.tick"];
    let names = |key: &str| -> Vec<String> {
        decl[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    };
    let spans = w.spans.borrow();
    let span = spans.last().unwrap();
    assert_eq!(span.name, "fgos.watcher.tick");
    let attrs: Vec<String> = span.attrs.iter().map(|(k, _)| (*k).to_owned()).collect();
    let measures: Vec<String> = span.measures.iter().map(|(k, _)| (*k).to_owned()).collect();
    assert_eq!(attrs, names("attrs"));
    assert_eq!(measures, names("measures"));
}

#[test]
fn an_edge_between_an_idle_tick_and_the_next_full_tick_is_raised_with_no_lookback() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
        review_started: None,
        review_failed: None,
    });
    let mut s = settings(Action::None);
    s.lookback_sec = 0;
    at(&w, 1100);
    assert_eq!(run(&w, None, &s).mode, Mode::Idle);
    w.rows
        .borrow_mut()
        .push(row("plan-ready", "p1", "t-between"));
    at(&w, 1700);
    let full = run(&w, None, &s);
    assert_eq!((full.mode, full.raised), (Mode::Active, 1));
    let runs = w.runs.borrow();
    let (_, since) = runs.iter().find(|(d, _)| d == &[DEF.to_owned()]).unwrap();
    assert_eq!(*since, Some(1000));
}

// Existing action proofs cover wakes and notifications, not the review's settle/retry watermark.
#[test]
fn review_starts_at_once_second_tick_in_flight_starts_nothing_and_done_is_recorded_after_settle() {
    let w = World::default();
    w.rows
        .borrow_mut()
        .push(row("review-due", "periodic-review", "epoch"));
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    let mut s = settings(Action::WakeSupervisor);
    s.actions.insert("review-due".into(), Action::StartReview);

    // 1. First tick: start returns at once, in-flight marker is set.
    at(&w, 1000);
    let first = run(&w, None, &s);
    assert_eq!((first.raised, first.errors, first.wakes), (1, 0, 0));
    assert_eq!(*w.reviews.borrow(), 1);
    assert!(w.reviews_done.borrow().is_empty());
    assert!(w.handled.borrow().is_empty());

    // 2. Second tick while in flight (younger than bound): starts nothing.
    at(&w, 1060);
    let in_flight = run(&w, None, &s);
    assert_eq!(
        (in_flight.duplicate, in_flight.errors, in_flight.wakes),
        (1, 0, 0)
    );
    assert_eq!(*w.reviews.borrow(), 1, "in flight review starts nothing");
    assert!(w.reviews_done.borrow().is_empty());

    // 3. Unit settles: third tick records done and closes trigger.
    *w.review_settled.borrow_mut() = true;
    at(&w, 1120);
    let settled = run(&w, None, &s);
    assert_eq!(
        (settled.duplicate, settled.errors, settled.wakes),
        (1, 0, 0)
    );
    assert_eq!(*w.reviews.borrow(), 1);
    assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
    assert_eq!(w.handled.borrow().len(), 1);

    // 4. Later tick once quiet: starts nothing.
    w.rows.borrow_mut().clear();
    at(&w, 1180);
    assert_eq!(run(&w, None, &s).wakes, 0);
    assert_eq!(*w.reviews.borrow(), 1);
}

#[test]
fn a_failing_or_stale_review_retries_after_the_in_flight_bound() {
    let w = World::default();
    w.rows
        .borrow_mut()
        .push(row("review-due", "periodic-review", "epoch"));
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    let mut s = settings(Action::WakeSupervisor);
    s.actions.insert("review-due".into(), Action::StartReview);

    at(&w, 1000);
    run(&w, None, &s);
    assert_eq!(*w.reviews.borrow(), 1);

    // Still within idle interval bound (600s in test settings): starts nothing
    at(&w, 1500);
    run(&w, None, &s);
    assert_eq!(*w.reviews.borrow(), 1);

    // Past the bound (1000 + 600 = 1600): retries!
    at(&w, 1601);
    let retried = run(&w, None, &s);
    assert_eq!((retried.duplicate, retried.errors), (1, 0));
    assert_eq!(*w.reviews.borrow(), 2);
}

#[test]
fn a_failed_start_counts_an_error_and_retries_next_tick() {
    let w = World::default();
    w.rows
        .borrow_mut()
        .push(row("review-due", "periodic-review", "epoch"));
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    let mut s = settings(Action::WakeSupervisor);
    s.actions.insert("review-due".into(), Action::StartReview);

    *w.review_fails.borrow_mut() = true;
    at(&w, 1000);
    let failed = run(&w, None, &s);
    assert_eq!((failed.raised, failed.errors, failed.wakes), (1, 1, 0));
    assert_eq!(*w.reviews.borrow(), 1);

    *w.review_fails.borrow_mut() = false;
    at(&w, 1060);
    let ok = run(&w, None, &s);
    assert_eq!((ok.duplicate, ok.errors, ok.wakes), (1, 0, 0));
    assert_eq!(*w.reviews.borrow(), 2);
}

fn review_due_world() -> (World, Settings) {
    let w = World::default();
    w.rows
        .borrow_mut()
        .push(row("review-due", "periodic-review", "epoch"));
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    let mut s = settings(Action::WakeSupervisor);
    s.actions.insert("review-due".into(), Action::StartReview);
    (w, s)
}

#[test]
fn a_review_with_no_bindable_executor_starts_none_and_raises_one_event_per_cause() {
    let (w, s) = review_due_world();
    *w.review_unbindable.borrow_mut() = Some("quarantined-account".into());
    for t in [1000, 1060, 5000] {
        at(&w, t);
        run(&w, None, &s);
    }
    assert_eq!(
        *w.reviews.borrow(),
        0,
        "nothing starts while no executor can bind"
    );
    let count = |w: &World| {
        w.raised
            .borrow()
            .values()
            .filter(|e| e.kind == "review-unbindable")
            .count()
    };
    assert_eq!(count(&w), 1, "one event for the cause, not one per tick");

    *w.review_unbindable.borrow_mut() = Some("invalid-model".into());
    at(&w, 5060);
    run(&w, None, &s);
    assert_eq!(count(&w), 2);
    *w.review_unbindable.borrow_mut() = None;
    at(&w, 5120);
    run(&w, None, &s);
    assert_eq!(*w.reviews.borrow(), 1);
}

#[test]
fn a_review_that_ended_without_a_usable_answer_waits_one_bound_then_starts_afresh() {
    let (w, s) = review_due_world();
    at(&w, 1000);
    run(&w, None, &s);
    assert_eq!(
        *w.review_starts.borrow(),
        [1000],
        "the start names its instant"
    );

    // The run crashed with no answer, inside the bound: the marker clears, and the level row waits
    // one bound from the failure instead of restarting on every tick.
    *w.review_failed.borrow_mut() = true;
    for t in [1060, 1120, 1659] {
        at(&w, t);
        let paced = run(&w, None, &s);
        assert_eq!(paced.errors, 0);
        assert_eq!(*w.review_starts.borrow(), [1000], "tick {t}");
    }
    assert_eq!(w.state.borrow().unwrap().review_started, None);
    at(&w, 1660);
    let afresh = run(&w, None, &s);
    assert_eq!(afresh.errors, 0);
    assert_eq!(*w.review_starts.borrow(), [1000, 1660]);
    assert_eq!(w.state.borrow().unwrap().review_failed, None);
    assert!(w.reviews_done.borrow().is_empty());
}

#[test]
fn a_failed_done_keeps_the_review_settled_and_is_retried_on_the_next_tick() {
    let (w, s) = review_due_world();
    at(&w, 1000);
    run(&w, None, &s);

    *w.review_settled.borrow_mut() = true;
    *w.review_done_failures.borrow_mut() = 1;
    at(&w, 1060);
    let failed = run(&w, None, &s);
    assert_eq!(failed.errors, 1);
    assert!(failed.problems.iter().any(|p| p.starts_with("review-done")));
    assert!(w.reviews_done.borrow().is_empty());
    assert!(w.handled.borrow().is_empty(), "the trigger stays open");

    at(&w, 1120);
    let retried = run(&w, None, &s);
    assert_eq!(retried.errors, 0);
    assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
    assert_eq!(
        *w.reviews.borrow(),
        1,
        "no second start while retrying done"
    );
}

fn stuck_world() -> (World, Settings) {
    let w = World::default();
    at(&w, 1000);
    w.rows
        .borrow_mut()
        .push(row("supervisor-stuck", "supervisor", "t1"));
    (w, settings(Action::WakeSupervisor))
}

#[test]
fn a_stuck_row_stops_an_idle_supervisor_and_leaves_the_wake_to_the_next_tick() {
    let (w, mut s) = stuck_world();
    s.actions.insert("supervisor-stuck".into(), Action::Notify);
    *w.supervisor_idle.borrow_mut() = Some(true);
    let r = run(&w, None, &s);
    assert_eq!((*w.stops.borrow(), r.wakes), (1, 0));
    assert_eq!(*w.notified.borrow(), ["supervisor-stuck"]);
}

#[test]
fn a_stuck_row_leaves_a_busy_supervisor_running_and_asks_again_once_it_is_idle() {
    let (w, mut s) = stuck_world();
    s.actions.insert("supervisor-stuck".into(), Action::Notify);
    *w.supervisor_idle.borrow_mut() = Some(false);
    let busy = run(&w, None, &s);
    assert_eq!((*w.stops.borrow(), busy.notifies), (0, 1));
    at(&w, 1700);
    *w.supervisor_idle.borrow_mut() = Some(true);
    let idle = run(&w, None, &s);
    assert_eq!((*w.stops.borrow(), idle.duplicate), (1, 1));
}

#[test]
fn after_a_stuck_stop_the_next_tick_wakes_a_fresh_supervisor_for_the_waiting_event() {
    let (w, mut s) = stuck_world();
    s.actions.insert("supervisor-stuck".into(), Action::Notify);
    w.raised.borrow_mut().insert(
        "e2".into(),
        RaisedEvent {
            id: "e2".into(),
            kind: "plan-ready".into(),
            subject: "p2".into(),
            ts: "t0".into(),
            reason: String::new(),
            next_command: String::new(),
        },
    );
    *w.supervisor_idle.borrow_mut() = Some(true);
    run(&w, None, &s);
    assert!(w.wakes.borrow().is_empty());
    w.rows.borrow_mut().clear();
    at(&w, 1700);
    let next = run(&w, None, &s);
    assert_eq!(next.wakes, 1);
    assert_eq!(w.wakes.borrow().len(), 1);
}

fn finding(subject: &str, reason: &str) -> ReviewFinding {
    ReviewFinding {
        subject: subject.into(),
        reason: reason.into(),
    }
}

fn coordination_help_events(w: &World) -> Vec<RaisedEvent> {
    w.raised
        .borrow()
        .values()
        .filter(|e| e.kind == "coordination-help")
        .cloned()
        .collect()
}

#[test]
fn a_settled_review_raises_each_listed_finding_once_as_data_and_repeats_are_duplicates() {
    let (w, s) = review_due_world();
    at(&w, 1000);
    run(&w, None, &s);
    let hostile = "$(rm -rf /); `fgos land`";
    *w.review_findings.borrow_mut() = vec![
        finding("plan-a", hostile),
        finding("plan-b", "stale hold"),
        finding("plan-a", hostile),
    ];
    *w.review_settled.borrow_mut() = true;
    // The first `done` fails, so the same claim is read and raised again on the next tick.
    *w.review_done_failures.borrow_mut() = 1;
    at(&w, 1060);
    run(&w, None, &s);
    at(&w, 1120);
    let settled = run(&w, None, &s);
    assert_eq!(settled.errors, 0);
    let events = coordination_help_events(&w);
    assert_eq!(events.len(), 2, "a repeat of one finding is one event");
    assert!(events
        .iter()
        .any(|e| e.subject == "plan-a" && e.reason == hostile));
    assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
}

#[test]
fn a_review_listing_more_findings_than_the_cap_raises_only_the_cap_and_names_the_rest() {
    let (w, s) = review_due_world();
    at(&w, 1000);
    run(&w, None, &s);
    *w.review_findings.borrow_mut() = (0..30)
        .map(|n| finding(&format!("subject-{n}"), "reason"))
        .collect();
    *w.review_settled.borrow_mut() = true;
    at(&w, 1060);
    let settled = run(&w, None, &s);
    assert_eq!(
        coordination_help_events(&w).len(),
        fgos_supervision::watcher::MAX_REVIEW_FINDINGS
    );
    assert!(settled
        .problems
        .iter()
        .any(|p| p.starts_with("review-findings-capped")));
    assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
}

#[test]
fn an_undeliverable_finding_settles_the_review_blocked_and_lets_the_next_review_start() {
    let (w, s) = review_due_world();
    at(&w, 1000);
    run(&w, None, &s);
    *w.review_findings.borrow_mut() = vec![finding("plan-a", "stale hold")];
    *w.review_settled.borrow_mut() = true;
    *w.raise_refused.borrow_mut() = true;
    at(&w, 1060);
    let refused = run(&w, None, &s);
    assert_eq!(refused.errors, 1);
    assert!(refused
        .problems
        .iter()
        .any(|p| p.starts_with("review-findings")));
    assert!(
        w.reviews_done.borrow().is_empty(),
        "no done without delivery"
    );
    assert!(coordination_help_events(&w).is_empty());
    assert!(w.handled.borrow().is_empty(), "the trigger stays open");
    assert_eq!(
        *w.review_starts.borrow(),
        [1000, 1060],
        "clearing the blocked review lets the next periodic review start"
    );
    assert_eq!(w.state.borrow().unwrap().review_started, Some(1060));

    // When the next periodic review settles and the queue answers, its findings are raised and done is recorded.
    *w.raise_refused.borrow_mut() = false;
    at(&w, 1120);
    let recovered = run(&w, None, &s);
    assert_eq!(recovered.errors, 0);
    assert_eq!(coordination_help_events(&w).len(), 1);
    assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
}

#[test]
fn the_findings_block_of_a_claim_parses_to_findings_and_a_malformed_one_is_refused() {
    use fgos_supervision::watcher::parse_review_findings as parse;
    assert_eq!(parse("# Review\nNothing found.").unwrap(), vec![]);
    let claim =
        "# Review\n```findings\n[{\"subject\":\"plan-a\",\"reason\":\"stuck: evidence\"}]\n```\n";
    assert_eq!(
        parse(claim).unwrap(),
        vec![finding("plan-a", "stuck: evidence")]
    );
    assert!(parse("```findings\nnot json\n```").is_err());
    assert!(parse("```findings\n[{\"subject\":\"x\"}]\n```").is_err());
    assert!(
        parse("```findings\n[]").is_err(),
        "an unclosed block is refused"
    );
}

#[test]
fn an_idle_head_with_old_unread_mail_is_nudged_once_then_once_more_then_raised_and_a_busy_or_unknown_one_is_left(
) {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::{idle_nudge_step, IdleNudge, IdleNudgeStep};
    const LIMIT: i64 = 900;
    // Mail that is not old enough, or no mail at all, is left; no mail forgets the history.
    assert_eq!(
        idle_nudge_step(None, Activity::Idle, Some(LIMIT - 1), 1000, LIMIT),
        (IdleNudgeStep::Leave, None)
    );
    let kept = Some(IdleNudge {
        tries: 1,
        last: 900,
    });
    assert_eq!(
        idle_nudge_step(kept, Activity::Idle, None, 1000, LIMIT),
        (IdleNudgeStep::Leave, None)
    );
    // A head the host cannot call idle is never woken, whatever the age, and its history stays.
    for activity in [Activity::Busy, Activity::Unknown, Activity::LoggedOut] {
        assert_eq!(
            idle_nudge_step(None, activity, Some(5 * LIMIT), 1000, LIMIT),
            (IdleNudgeStep::Leave, None),
            "{activity:?}"
        );
        assert_eq!(
            idle_nudge_step(kept, activity, Some(5 * LIMIT), 5000, LIMIT),
            (IdleNudgeStep::Leave, kept),
            "{activity:?}"
        );
    }
    // The first tick that finds an idle head with old mail nudges it; the next tick, while that nudge is
    // outstanding, adds none.
    let (step, first) = idle_nudge_step(None, Activity::Idle, Some(LIMIT), 1000, LIMIT);
    assert_eq!(step, IdleNudgeStep::Nudge);
    assert_eq!(
        first,
        Some(IdleNudge {
            tries: 1,
            last: 1000
        })
    );
    assert_eq!(
        idle_nudge_step(first, Activity::Idle, Some(LIMIT + 60), 1060, LIMIT),
        (IdleNudgeStep::Leave, first)
    );
    // A nudge outstanding for the whole limit is retried once.
    let (step, second) =
        idle_nudge_step(first, Activity::Idle, Some(2 * LIMIT), 1000 + LIMIT, LIMIT);
    assert_eq!(step, IdleNudgeStep::Nudge);
    assert_eq!(
        second,
        Some(IdleNudge {
            tries: 2,
            last: 1000 + LIMIT
        })
    );
    // The retry outstanding for a full limit raises once and the head is then left.
    let (step, spent) = idle_nudge_step(
        second,
        Activity::Idle,
        Some(3 * LIMIT),
        1000 + 2 * LIMIT,
        LIMIT,
    );
    assert_eq!(step, IdleNudgeStep::Raise);
    assert_eq!(
        idle_nudge_step(
            spent,
            Activity::Idle,
            Some(9 * LIMIT),
            1000 + 9 * LIMIT,
            LIMIT
        ),
        (IdleNudgeStep::Leave, spent)
    );
}

fn plan_with_phases(status: &str, phase_statuses: &[&str]) -> fgos_supervision::portfolio::Plan {
    use fgos_supervision::portfolio::{Phase, Plan};
    Plan {
        dir: "261213-0000-demo".into(),
        title: "demo".into(),
        status: status.into(),
        priority: "P1".into(),
        created: "2026-12-13".into(),
        blocked_by: vec![],
        footprint: vec![],
        source: vec![],
        lead: Some("head:lead-demo".into()),
        host: None,
        prefer_host: None,
        lane: None,
        phases: phase_statuses
            .iter()
            .enumerate()
            .map(|(i, s)| Phase {
                id: (i + 1).to_string(),
                title: format!("phase {}", i + 1),
                depends_on: vec![],
                footprint: vec![],
                wave: Some(1),
                status: (*s).into(),
                file: None,
                parked: None,
            })
            .collect(),
    }
}

#[test]
fn lead_turn_ended_raises_for_idle_pane_no_ticket_and_running_plan_with_unfinished_phase() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::{lead_turn_ended, LEAD_TURN_ENDED_KIND};
    for unfinished in ["ready", "running", "draft"] {
        let plan = plan_with_phases("running", &["done", unfinished]);
        let decision = lead_turn_ended(Activity::Idle, None, &plan)
            .unwrap_or_else(|| panic!("expected raise for {unfinished} phase"));
        let event = decision.into_event("head:lead-demo", "2026-12-13T10:00:00.000Z");
        assert_eq!(event.kind, LEAD_TURN_ENDED_KIND);
        assert_eq!(event.subject, "head:lead-demo");
        assert_eq!(event.next_command, "fgos session read head:lead-demo");
        assert_eq!(event.ts, "2026-12-13T10:00:00.000Z");
        event.validate().unwrap();
    }
}

#[test]
fn lead_turn_ended_raises_nothing_for_busy_logged_out_or_unknown_pane() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::lead_turn_ended;
    let plan = plan_with_phases("running", &["ready"]);
    for activity in [Activity::Busy, Activity::Unknown, Activity::LoggedOut] {
        assert_eq!(lead_turn_ended(activity, None, &plan), None, "{activity:?}");
    }
}

#[test]
fn lead_turn_ended_raises_nothing_when_a_request_ticket_is_running_or_unreadable() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::lead_turn_ended;
    let plan = plan_with_phases("running", &["ready"]);
    for ticket in [Some(Activity::Busy), Some(Activity::Unknown)] {
        assert_eq!(
            lead_turn_ended(Activity::Idle, ticket, &plan),
            None,
            "{ticket:?}"
        );
    }
}

#[test]
fn lead_turn_ended_raises_nothing_for_an_all_parked_or_all_ended_plan() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::lead_turn_ended;
    for phases in [
        vec!["parked"],
        vec!["done", "parked"],
        vec!["withdrawn", "parked"],
        vec!["done", "withdrawn"],
        vec![],
    ] {
        let plan = plan_with_phases("running", &phases);
        assert_eq!(
            lead_turn_ended(Activity::Idle, None, &plan),
            None,
            "{phases:?}"
        );
    }
}

#[test]
fn lead_turn_ended_raises_nothing_when_the_plan_is_not_running() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::lead_turn_ended;
    for status in ["draft", "ready", "done", "withdrawn"] {
        let plan = plan_with_phases(status, &["ready"]);
        assert_eq!(
            lead_turn_ended(Activity::Idle, None, &plan),
            None,
            "{status}"
        );
    }
}

#[test]
fn lead_turn_ended_id_is_stable_for_one_idle_period_and_routes_through_configured_action() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::{action, lead_turn_ended, LEAD_TURN_ENDED_KIND};
    let plan = plan_with_phases("running", &["ready"]);
    let first = lead_turn_ended(Activity::Idle, None, &plan)
        .unwrap()
        .into_event("head:lead-demo", "2026-12-13T10:00:00.000Z");
    let repeat = lead_turn_ended(Activity::Idle, None, &plan)
        .unwrap()
        .into_event("head:lead-demo", "2026-12-13T10:00:00.000Z");
    let next_idle = lead_turn_ended(Activity::Idle, None, &plan)
        .unwrap()
        .into_event("head:lead-demo", "2026-12-13T10:05:00.000Z");
    assert_eq!(first.id, repeat.id);
    assert_eq!(
        first.id,
        event_id(
            LEAD_TURN_ENDED_KIND,
            "head:lead-demo",
            "2026-12-13T10:00:00.000Z"
        )
    );
    assert_ne!(first.id, next_idle.id);

    let mut s = settings(Action::WakeSupervisor);
    assert_eq!(action(&s, LEAD_TURN_ENDED_KIND), Action::WakeSupervisor);
    s.actions.insert(LEAD_TURN_ENDED_KIND.into(), Action::None);
    assert_eq!(action(&s, LEAD_TURN_ENDED_KIND), Action::None);
}

// No other test proves it: 290 error rows reached the metrics with an empty `fgos.watcher.problem`, because
// most `errors += 1` sites named nothing.
#[test]
fn every_failing_port_counts_an_error_that_names_its_source() {
    let problem = |w: &World, s: &Settings, source: &str| {
        let report = run(w, None, s);
        assert!(report.errors > 0, "{source}");
        assert!(
            report.problems.iter().any(|p| p.starts_with(source)),
            "{source}: {:?}",
            report.problems
        );
    };
    let s = settings(Action::WakeSupervisor);
    let busy_world = || {
        let w = World::default();
        w.pace_rows.borrow_mut().push(row("active", "x", "t"));
        at(&w, 1000);
        w
    };

    let w = busy_world();
    *w.refresh_fails.borrow_mut() = true;
    problem(&w, &s, "questions: down");

    let w = busy_world();
    *w.run_fails.borrow_mut() = true;
    problem(&w, &s, "definitions: runner failed");

    let w = busy_world();
    *w.raise_refused.borrow_mut() = true;
    w.rows
        .borrow_mut()
        .push(row("coordination-help", "x", "2026-12-02T10:00:00Z"));
    problem(&w, &s, "raise: store-unavailable: refused");

    let w = busy_world();
    w.rows
        .borrow_mut()
        .push(row("session-no-result", "x", "2026-12-02T10:00:00Z"));
    let mut notify = settings(Action::Notify);
    notify.default_action = Action::Notify;
    *w.notifier_refuses.borrow_mut() = true;
    problem(&w, &notify, "notify: refused: no");
}

// No other test proves it: a wake the door refused used to count as `woke-supervisor`.
#[test]
fn a_refused_wake_is_an_error_with_its_problem_and_not_woke_supervisor() {
    let w = World::default();
    *w.wake_refuses.borrow_mut() = true;
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    w.rows
        .borrow_mut()
        .push(row("plan-no-result", "x", "2026-12-02T10:00:00Z"));
    at(&w, 1000);
    let report = run(&w, None, &settings(Action::WakeSupervisor));
    assert_eq!(report.wakes, 0);
    assert_eq!(report.outcome, Outcome::Error);
    assert!(report
        .problems
        .iter()
        .any(|p| p.starts_with("wake: refused")));
}

/// A claim sweep scene: this machine is m1, plan:a is held by m2 (with the given pin and preference).
fn claim_scene(pin: Option<&str>, prefer: Option<&str>, m2: Standing) -> World {
    let w = World::default();
    at(&w, 1000);
    *w.me.borrow_mut() = "m1".into();
    w.held.borrow_mut().push(HeldClaim {
        address: "plan:a".into(),
        holder: "lead".into(),
        host: "m2".into(),
        pin: pin.map(Into::into),
        prefer: prefer.map(Into::into),
    });
    w.standings.borrow_mut().insert("m2".into(), m2);
    w
}

fn kinds(w: &World) -> Vec<String> {
    w.raised.borrow().values().map(|e| e.kind.clone()).collect()
}

#[test]
fn a_stale_or_retired_holders_unpinned_claim_is_taken_over_and_the_owner_is_told_once() {
    for gone in [
        Standing::Stale {
            since: "2026-12-21T01:00:00Z".into(),
        },
        Standing::Retired {
            since: "2026-12-21T01:00:00Z".into(),
        },
    ] {
        let w = claim_scene(None, None, gone);
        let s = settings(Action::None);
        run(&w, None, &s);
        assert_eq!(*w.taken.borrow(), ["plan:a"]);
        assert_eq!(kinds(&w), ["claim-taken-over"]);
        // The claim is now this machine's in the record; and even if it were read again, the event id of the
        // episode is the same, so the owner hears of it once.
        at(&w, 5000);
        run(&w, None, &s);
        assert_eq!(kinds(&w), ["claim-taken-over"]);
    }
}

#[test]
fn a_fresh_holder_a_claim_of_this_machine_and_a_lost_race_take_nothing_and_raise_nothing() {
    let fresh = claim_scene(None, None, Standing::Fresh);
    run(&fresh, None, &settings(Action::None));
    assert!(fresh.taken.borrow().is_empty() && kinds(&fresh).is_empty());

    let own = claim_scene(None, None, Standing::Stale { since: "x".into() });
    own.held.borrow_mut()[0].host = "m1".into();
    run(&own, None, &settings(Action::None));
    assert!(own.taken.borrow().is_empty() && kinds(&own).is_empty());

    let race = claim_scene(None, None, Standing::Stale { since: "x".into() });
    *race.lost_race.borrow_mut() = true;
    let report = run(&race, None, &settings(Action::None));
    assert!(race.taken.borrow().is_empty() && kinds(&race).is_empty());
    assert_eq!(
        report.errors, 0,
        "losing the race to another taker is not an error"
    );
}

#[test]
fn a_pinned_claim_of_a_silent_machine_is_never_taken_and_raises_one_owner_event_per_episode() {
    let w = claim_scene(
        Some("m2"),
        None,
        Standing::Stale {
            since: "2026-12-21T01:00:00Z".into(),
        },
    );
    let s = settings(Action::None);
    run(&w, None, &s);
    at(&w, 5000);
    let second = run(&w, None, &s);
    assert!(w.taken.borrow().is_empty());
    assert_eq!(kinds(&w), ["pinned-host-silent"]);
    assert_eq!(second.duplicate, 1);
}

#[test]
fn a_holder_that_never_published_a_presence_is_never_taken_over_and_the_owner_hears_of_it_once() {
    let w = claim_scene(None, None, Standing::Unknown);
    w.standings.borrow_mut().clear();
    let s = settings(Action::None);
    run(&w, None, &s);
    at(&w, 5000);
    run(&w, None, &s);
    assert!(w.taken.borrow().is_empty());
    assert_eq!(kinds(&w), ["holder-presence-unknown"]);
}

#[test]
fn a_claim_hinted_to_a_fresh_other_machine_is_left_to_it_and_taken_when_that_machine_is_not_fresh()
{
    let gone = || Standing::Stale {
        since: "2026-12-21T01:00:00Z".into(),
    };
    let left = claim_scene(None, Some("m3"), gone());
    left.standings
        .borrow_mut()
        .insert("m3".into(), Standing::Fresh);
    run(&left, None, &settings(Action::None));
    assert!(
        left.taken.borrow().is_empty(),
        "m3 is fresh and takes it on its own tick"
    );

    let stale_pref = claim_scene(None, Some("m3"), gone());
    stale_pref
        .standings
        .borrow_mut()
        .insert("m3".into(), gone());
    run(&stale_pref, None, &settings(Action::None));
    assert_eq!(*stale_pref.taken.borrow(), ["plan:a"]);

    let me_pref = claim_scene(None, Some("m1"), gone());
    run(&me_pref, None, &settings(Action::None));
    assert_eq!(*me_pref.taken.borrow(), ["plan:a"]);
}

#[test]
fn every_tick_publishes_presence_even_one_that_does_nothing_else() {
    let w = World::default();
    at(&w, 1000);
    run(&w, None, &settings(Action::None));
    // An idle tick returns early, but the heartbeat is asked for first.
    at(&w, 1010);
    run(&w, None, &settings(Action::None));
    assert_eq!(w.heartbeats.borrow().len(), 2);
}

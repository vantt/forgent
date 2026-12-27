//! The watcher tick over fake ports: one behaviour per test.
use fgos_supervision::{
    portfolio::HeldClaim,
    queue::{event_id, QueueError, Raised, RaisedEvent},
    watcher::{
        arrived, tick, ClaimWatch, CleanupFinding, Clock, DeadHeadSocket, Definitions, EventSink,
        Fetch, Mode, Outcome, Portfolio, Ports, QuestionsView, Row, Settings, Span, Standing,
        State, Telemetry, TickLock, TickState,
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
    fetches: RefCell<u32>,
    refreshes: RefCell<u32>,
    refresh_fails: RefCell<bool>,
    state: RefCell<Option<State>>,
    busy: RefCell<bool>,
    spans: RefCell<Vec<Span>>,
    /// The queue refuses a raise of findings while set.
    raise_refused: RefCell<bool>,
    /// What the fake source judges delivered, abandoned, merged or leftover.
    cleanup: RefCell<Vec<CleanupFinding>>,
    /// The live heads whose request socket the fake kernel table does not hold.
    dead_sockets: RefCell<Vec<DeadHeadSocket>>,
    /// Whether any head is alive.
    head_alive: RefCell<bool>,
    /// The episode instant while the fake user manager is gone; `None` while it answers.
    manager_gone: RefCell<Option<String>>,
    /// The claim sweep's world: this machine, the claims of the record, and how each machine's presence stands.
    me: RefCell<String>,
    held: RefCell<Vec<HeldClaim>>,
    standings: RefCell<BTreeMap<String, Standing>>,
    presence_busy: std::cell::Cell<bool>,
}

impl ClaimWatch for World {
    fn machine(&self) -> Result<String, String> {
        Ok(self.me.borrow().clone())
    }
    fn claims(&self) -> Result<Vec<HeldClaim>, String> {
        Ok(self.held.borrow().clone())
    }
    fn standings(&self) -> Result<Option<BTreeMap<String, Standing>>, String> {
        Ok((!self.presence_busy.get()).then(|| self.standings.borrow().clone()))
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
    fn cleanup_findings(&self) -> Result<Vec<CleanupFinding>, String> {
        Ok(self.cleanup.borrow().clone())
    }
    fn status_changed_since(&self, since: i64) -> Result<bool, String> {
        self.status_since.borrow_mut().push(since);
        Ok(*self.status_changed.borrow())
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

fn settings() -> Settings {
    Settings {
        active_interval_sec: 60,
        idle_interval_sec: 600,
        lookback_sec: 300,
        definitions: vec![DEF.into()],
        pace_definition: PACE.into(),
    }
}

fn run(w: &World, s: &Settings) -> fgos_supervision::watcher::TickReport {
    let ports = Ports {
        fetch: w,
        definitions: w,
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
    let s = settings();
    let first = run(&w, &s);
    assert_eq!(first.raised, 1);
    {
        let raised = w.raised.borrow();
        let event = raised.values().next().unwrap();
        assert_eq!(event.kind, "head-socket-dead");
        assert_eq!(event.subject, "head:lead-x");
    }
    at(&w, 1700);
    let second = run(&w, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(w.raised.borrow().len(), 1);

    // A new episode (the head lost its socket again after a restart) is a new event.
    w.dead_sockets.borrow_mut()[0].since = "2026-12-02T11:00:00Z".into();
    at(&w, 2400);
    assert_eq!(run(&w, &s).raised, 1);
    assert_eq!(w.raised.borrow().len(), 2);
}

#[test]
fn a_gone_user_manager_with_a_live_head_raises_one_waking_event_until_it_returns() {
    let w = World::default();
    at(&w, 1000);
    *w.head_alive.borrow_mut() = true;
    *w.manager_gone.borrow_mut() = Some("2026-12-05T10:00:00Z".into());
    let s = settings();
    let first = run(&w, &s);
    assert_eq!(first.raised, 1);
    {
        let raised = w.raised.borrow();
        let event = raised.values().next().unwrap();
        assert_eq!(event.kind, "user-manager-gone");
        assert!(event.reason.contains("user manager"));
    }
    at(&w, 1700);
    let second = run(&w, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(w.raised.borrow().len(), 1);

    // Back clears it: nothing is raised while it answers, and the next outage is a new episode.
    *w.manager_gone.borrow_mut() = None;
    at(&w, 2400);
    assert_eq!(run(&w, &s).raised, 0);
    *w.manager_gone.borrow_mut() = Some("2026-12-05T11:00:00Z".into());
    at(&w, 3100);
    assert_eq!(run(&w, &s).raised, 1);
    assert_eq!(w.raised.borrow().len(), 2);
}

#[test]
fn a_gone_user_manager_with_no_live_head_raises_nothing() {
    let w = World::default();
    at(&w, 1000);
    *w.manager_gone.borrow_mut() = Some("2026-12-05T10:00:00Z".into());
    let r = run(&w, &settings());
    assert_eq!(r.raised, 0);
    assert!(w.raised.borrow().is_empty());
}

#[test]
fn a_status_commit_makes_the_next_idle_tick_a_full_one_and_the_idle_interval_holds_otherwise() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
    });
    at(&w, 1100);
    let quiet = run(&w, &settings());
    assert_eq!((quiet.mode, quiet.outcome), (Mode::Idle, Outcome::Noop));
    assert_eq!(*w.fetches.borrow(), 0);

    *w.status_changed.borrow_mut() = true;
    at(&w, 1160);
    let changed = run(&w, &settings());
    assert_eq!(changed.mode, Mode::Active);
    assert_eq!(*w.fetches.borrow(), 1);
    assert!(w.runs.borrow().iter().any(|(d, _)| d == &[DEF.to_owned()]));
    // Each check asks about the instant of the previous tick, so a commit between ticks is not missed.
    assert_eq!(*w.status_since.borrow(), vec![1000, 1100]);
}

#[test]
fn the_same_projection_row_over_three_ticks_raises_one_event() {
    let w = World::default();
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    let s = settings();
    for now in [1000, 1100, 1200] {
        at(&w, now);
        assert_eq!(run(&w, &s).mode, Mode::Active);
    }
    let def_runs = w
        .runs
        .borrow()
        .iter()
        .filter(|(d, _)| d == &[DEF.to_owned()])
        .count();
    assert_eq!(def_runs, 3);
    assert_eq!(w.raised.borrow().len(), 1);
}

#[test]
fn a_late_commit_inside_the_lookback_is_asked_for() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1600),
        last_full_tick: Some(1000),
    });
    at(&w, 1700);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t-old"));
    run(&w, &settings());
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
    let s = settings();
    assert!(w.raised.borrow().is_empty());
    let first = run(&w, &s);
    assert_eq!((first.raised, first.duplicate), (1, 0));
    assert_eq!(w.raised.borrow().len(), 1);
    assert!(w.raised.borrow().values().all(|e| e.kind == "lead-ended"));
    // An open event keeps the supervisor busy, so the next tick runs the definitions again.
    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    at(&w, 1060);
    let second = run(&w, &s);
    assert_eq!((second.raised, second.duplicate), (0, 1));
    assert_eq!(w.raised.borrow().len(), 1);
}

#[test]
fn a_missing_state_raises_rows_in_the_window_once_and_the_next_tick_nothing_new() {
    let w = World::default();
    at(&w, 5000);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    let s = settings();
    let first = run(&w, &s);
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
    let second = run(&w, &s);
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
    let report = run(&w, &settings());
    let calls = w.raise_calls.borrow();
    assert_eq!(calls.len(), 1, "the tick raises the queue once: {calls:?}");
    assert_eq!(calls[0].len(), 4, "with every answered row in the batch");
    assert_eq!(w.raised.borrow().len(), 3, "the repeated row is one event");
    assert_eq!(
        (report.raised, report.duplicate),
        (3, 1),
        "the counts equal the batch's answers"
    );
}

#[test]
fn an_idle_tick_runs_no_definition_and_an_active_one_fetches_and_runs_them() {
    let w = World::default();
    *w.state.borrow_mut() = Some(State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
    });
    at(&w, 1100);
    let idle = run(&w, &settings());
    assert_eq!((idle.mode, idle.outcome), (Mode::Idle, Outcome::Noop));
    assert_eq!(*w.fetches.borrow(), 0);
    assert!(w.runs.borrow().iter().all(|(d, _)| d == &[PACE.to_owned()]));

    w.pace_rows.borrow_mut().push(row("active", "x", "t"));
    at(&w, 1160);
    let active = run(&w, &settings());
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
    });
    at(&w, 1100);
    run(&w, &settings()); // idle
    assert_eq!(*w.refreshes.borrow(), 1);
    at(&w, 2000);
    *w.refresh_fails.borrow_mut() = true;
    let full = run(&w, &settings());
    assert_eq!(*w.refreshes.borrow(), 2);
    assert_eq!(full.errors, 1);
    assert_eq!(
        *w.fetches.borrow(),
        1,
        "a refresh failure does not stop the tick"
    );
    *w.busy.borrow_mut() = true;
    run(&w, &settings());
    assert_eq!(*w.refreshes.borrow(), 2);
}

#[test]
fn an_error_tick_names_its_problem_as_one_masked_capped_log_line() {
    let w = World::default();
    at(&w, 2000);
    let quiet = run(&w, &settings());
    assert_eq!(
        quiet.problem_line(),
        None,
        "a clean tick has no problem tail"
    );
    // The log line is the one place a tick's problem was invisible; the tick record's attribute already held it.
    let mut failed = quiet.clone();
    failed.problems = vec![
        "claims: lock-busy:\n  fetch https://user:pw@host/x?token=abc123 failed".into(),
        "x".repeat(400),
    ];
    let line = failed.problem_line().unwrap();
    assert!(
        line.starts_with("claims: lock-busy: fetch https://"),
        "{line}"
    );
    assert!(!line.contains("pw@") && !line.contains("abc123"), "{line}");
    assert!(
        !line.contains('\n') && line.chars().count() <= 301,
        "{line}"
    );
}

#[test]
fn a_runner_failure_leaves_last_tick_unchanged_and_the_next_tick_raises_the_event() {
    let w = World::default();
    let before = State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
    };
    *w.state.borrow_mut() = Some(before);
    at(&w, 2000);
    w.rows.borrow_mut().push(row("plan-ready", "p1", "t1"));
    *w.run_fails.borrow_mut() = true;
    let failed = run(&w, &settings());
    assert_eq!(failed.outcome, Outcome::Error);
    assert_eq!(*w.state.borrow(), Some(before));
    *w.run_fails.borrow_mut() = false;
    at(&w, 2060);
    assert_eq!(run(&w, &settings()).raised, 1);
}

#[test]
fn a_busy_lock_skips_without_running_anything() {
    let w = World::default();
    *w.busy.borrow_mut() = true;
    let report = run(&w, &settings());
    assert_eq!(report.outcome, Outcome::SkippedBusy);
    assert!(w.runs.borrow().is_empty());
    assert_eq!(*w.fetches.borrow(), 0);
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
    let mut s = settings();
    s.definitions.push("absent.json".into());
    let report = run(&w, &s);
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
    run(&w, &settings());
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
    });
    let mut s = settings();
    s.lookback_sec = 0;
    at(&w, 1100);
    assert_eq!(run(&w, &s).mode, Mode::Idle);
    w.rows
        .borrow_mut()
        .push(row("plan-ready", "p1", "t-between"));
    at(&w, 1700);
    let full = run(&w, &s);
    assert_eq!((full.mode, full.raised), (Mode::Active, 1));
    let runs = w.runs.borrow();
    let (_, since) = runs.iter().find(|(d, _)| d == &[DEF.to_owned()]).unwrap();
    assert_eq!(*since, Some(1000));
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

// No other test proves it: 290 error rows reached the metrics with an empty `fgos.watcher.problem`, because
// most `errors += 1` sites named nothing.
#[test]
fn every_failing_port_counts_an_error_that_names_its_source() {
    let problem = |w: &World, s: &Settings, source: &str| {
        let report = run(w, s);
        assert!(report.errors > 0, "{source}");
        assert!(
            report.problems.iter().any(|p| p.starts_with(source)),
            "{source}: {:?}",
            report.problems
        );
    };
    let s = settings();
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
fn a_stale_or_retired_holders_unpinned_claim_raises_one_claim_holder_stale_event_per_episode() {
    for gone in [
        Standing::Stale {
            since: "2026-12-21T01:00:00Z".into(),
        },
        Standing::Retired {
            since: "2026-12-21T01:00:00Z".into(),
        },
    ] {
        let w = claim_scene(None, None, gone);
        let s = settings();
        run(&w, &s);
        assert_eq!(kinds(&w), ["claim-holder-stale"]);
        {
            let raised = w.raised.borrow();
            let event = raised.values().next().unwrap();
            assert_eq!(
                (event.subject.as_str(), event.ts.as_str()),
                ("plan:a", "2026-12-21T01:00:00Z"),
                "the event names the claim and the episode of silence"
            );
        }
        // The same episode is the same event: the keeper acts on it once.
        at(&w, 5000);
        let second = run(&w, &s);
        assert_eq!((second.raised, second.duplicate), (0, 1));
    }
}

#[test]
fn presence_behind_a_held_lock_leaves_claims_to_the_next_tick_without_an_error() {
    let w = claim_scene(
        None,
        None,
        Standing::Stale {
            since: "2026-12-21T01:00:00Z".into(),
        },
    );
    w.presence_busy.set(true);
    let busy = run(&w, &settings());
    assert_eq!((busy.errors, busy.raised), (0, 0));

    w.presence_busy.set(false);
    at(&w, 5000);
    run(&w, &settings());
    assert_eq!(kinds(&w), ["claim-holder-stale"]);
}

#[test]
fn an_arrived_record_runs_the_definitions_without_a_fetch_and_leaves_the_tick_cadence_alone() {
    let w = World::default();
    let before = State {
        last_tick: Some(1000),
        last_full_tick: Some(1000),
    };
    *w.state.borrow_mut() = Some(before);
    w.rows.borrow_mut().push(row("plan-ready", "plan:a", "t"));
    at(&w, 1100);
    let ports = Ports {
        fetch: &w,
        definitions: &w,
        portfolio: &w,
        questions: &w,
        clock: &w,
        state: &w,
        telemetry: &w,
        lock: &w,
        queue: &w,
        claims: &w,
    };

    let report = arrived(&ports, &settings(), &["fgos.plan.status".to_owned()]);

    assert_eq!((report.raised, report.errors), (1, 0));
    assert_eq!(*w.runs.borrow(), [(vec![DEF.to_owned()], Some(700))]);
    assert_eq!((*w.fetches.borrow(), *w.refreshes.borrow()), (0, 0));
    assert_eq!(w.state.borrow().map(|s| s.last_full_tick), Some(Some(1000)));
}

#[test]
fn a_fresh_holder_and_a_claim_of_this_machine_raise_nothing() {
    // A full machine keeps its own claims.
    let fresh = claim_scene(None, None, Standing::Fresh { takes_lead: false });
    run(&fresh, &settings());
    assert!(kinds(&fresh).is_empty());

    let own = claim_scene(None, None, Standing::Stale { since: "x".into() });
    own.held.borrow_mut()[0].host = "m1".into();
    run(&own, &settings());
    assert!(kinds(&own).is_empty());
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
    let s = settings();
    run(&w, &s);
    at(&w, 5000);
    let second = run(&w, &s);
    assert_eq!(kinds(&w), ["pinned-host-silent"]);
    assert_eq!(second.duplicate, 1);
}

#[test]
fn a_holder_that_never_published_a_presence_is_never_taken_over_and_the_owner_hears_of_it_once() {
    let w = claim_scene(None, None, Standing::Unknown);
    w.standings.borrow_mut().clear();
    let s = settings();
    run(&w, &s);
    at(&w, 5000);
    run(&w, &s);
    assert_eq!(kinds(&w), ["holder-presence-unknown"]);
}

#[test]
fn a_claim_hinted_to_another_machine_is_left_to_it_only_while_that_machine_takes_a_lead() {
    let gone = || Standing::Stale {
        since: "2026-12-21T01:00:00Z".into(),
    };
    let left = claim_scene(None, Some("m3"), gone());
    left.standings
        .borrow_mut()
        .insert("m3".into(), Standing::Fresh { takes_lead: true });
    run(&left, &settings());
    assert!(
        kinds(&left).is_empty(),
        "m3 takes a lead and takes it on its own tick"
    );

    // Fresh but with no number above 0: the hint is passed over.
    let full_pref = claim_scene(None, Some("m3"), gone());
    full_pref
        .standings
        .borrow_mut()
        .insert("m3".into(), Standing::Fresh { takes_lead: false });
    run(&full_pref, &settings());
    assert_eq!(kinds(&full_pref), ["claim-holder-stale"]);

    let stale_pref = claim_scene(None, Some("m3"), gone());
    stale_pref
        .standings
        .borrow_mut()
        .insert("m3".into(), gone());
    run(&stale_pref, &settings());
    assert_eq!(kinds(&stale_pref), ["claim-holder-stale"]);

    let me_pref = claim_scene(None, Some("m1"), gone());
    run(&me_pref, &settings());
    assert_eq!(kinds(&me_pref), ["claim-holder-stale"]);
}

#[test]
fn the_lead_turn_ended_event_id_is_stable_for_one_idle_period() {
    use fgos_supervision::wake::Activity;
    use fgos_supervision::watcher::{lead_turn_ended, LEAD_TURN_ENDED_KIND};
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
}

#[test]
fn a_cleanup_finding_becomes_one_event_per_tip_and_a_moved_tip_is_a_new_one() {
    // Why no existing test proves it: only the keeper's rules and the host adapter know the kinds; this owns the
    // stable id `kind:subject:tip` the plan fixes, so a repeated scan raises nothing and a moved branch raises again.
    let found = |tip: &str| CleanupFinding {
        kind: "branch-merged",
        subject: "fix/x".into(),
        tip: tip.into(),
        reason: "merged into trunk".into(),
    };
    let w = World::default();
    *w.cleanup.borrow_mut() = vec![found("aaa")];
    *w.now.borrow_mut() = 1000;
    let first = run(&w, &settings());
    assert_eq!((first.raised, first.duplicate), (1, 0));
    *w.now.borrow_mut() = 1700;
    let again = run(&w, &settings());
    assert_eq!((again.raised, again.duplicate), (0, 1));
    *w.cleanup.borrow_mut() = vec![found("bbb")];
    *w.now.borrow_mut() = 2400;
    assert_eq!(run(&w, &settings()).raised, 1);
    assert_eq!(w.raised.borrow().len(), 2);
}

#[test]
fn an_idle_lead_is_mailed_once_per_idle_period_and_not_before_the_period_is_old_enough() {
    use fgos_supervision::watcher::lead_wake_due;
    assert!(!lead_wake_due(100, 999, 900, None));
    assert!(lead_wake_due(100, 1000, 900, None));
    assert!(!lead_wake_due(100, 2000, 900, Some(100)));
    assert!(lead_wake_due(1500, 2500, 900, Some(100)));
    assert!(!lead_wake_due(100, 9000, 0, None));
}

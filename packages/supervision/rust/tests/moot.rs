//! Open events that ask nobody for anything.
use fgos_supervision::{
    moot::{close_moot, Facts, UnitRun},
    portfolio::Plan,
    queue::{event_id, QueueError, Raised, RaisedEvent},
    wake::Drain,
};
use std::{cell::RefCell, collections::BTreeMap};

#[derive(Default)]
struct Queue {
    raised: RefCell<Vec<RaisedEvent>>,
    handled: RefCell<Vec<(String, String)>>,
}
impl Drain for Queue {
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        let handled = self.handled.borrow();
        Ok(self
            .raised
            .borrow()
            .iter()
            .filter(|e| handled.iter().all(|(id, _)| *id != e.id))
            .cloned()
            .collect())
    }
    fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError> {
        for id in ids {
            self.handled.borrow_mut().push((id.clone(), by.to_owned()));
        }
        Ok(ids.len())
    }
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        Ok(events
            .into_iter()
            .map(|event| {
                if self.raised.borrow().iter().any(|r| r.id == event.id) {
                    return Raised::Duplicate;
                }
                self.raised.borrow_mut().push(event);
                Raised::New
            })
            .collect())
    }
}

/// Facts as given; what is not named is unreadable or absent.
#[derive(Default)]
struct World {
    routed: Vec<&'static str>,
    closed_questions: Vec<&'static str>,
    coach_live: bool,
    coach_started: Option<&'static str>,
    plans: Option<Vec<Plan>>,
    discussions: Vec<&'static str>,
    planners: Vec<&'static str>,
    units: BTreeMap<&'static str, UnitRun>,
    later: BTreeMap<&'static str, Vec<UnitRun>>,
}
impl Facts for World {
    fn routed(&self, kind: &str) -> bool {
        self.routed.contains(&kind)
    }
    fn question_closed(&self, id: &str) -> bool {
        self.closed_questions.contains(&id)
    }
    fn coach_live(&self) -> bool {
        self.coach_live
    }
    fn coach_started_since(&self, ts: &str) -> bool {
        self.coach_started.is_some_and(|at| at >= ts)
    }
    fn plans(&self) -> Option<&[Plan]> {
        self.plans.as_deref()
    }
    fn discussion_dirs(&self, topic: &str) -> Vec<String> {
        self.discussions
            .iter()
            .filter(|d| d.ends_with(topic))
            .map(|d| (*d).to_owned())
            .collect()
    }
    fn planner_live(&self, item: &str) -> bool {
        self.planners.contains(&item)
    }
    fn unit_run(&self, run: &str) -> Option<UnitRun> {
        self.units.get(run).cloned()
    }
    fn later_results(&self, run: &str) -> Vec<UnitRun> {
        self.later.get(run).cloned().unwrap_or_default()
    }
}

fn plan(dir: &str, status: &str, source: &str) -> Plan {
    Plan {
        dir: dir.to_owned(),
        title: dir.to_owned(),
        status: status.to_owned(),
        priority: "P2".to_owned(),
        created: "2026-01-01".to_owned(),
        blocked_by: Vec::new(),
        footprint: Vec::new(),
        source: (!source.is_empty())
            .then(|| source.to_owned())
            .into_iter()
            .collect(),
        lead: None,
        host: None,
        prefer_host: None,
        lane: None,
        phases: Vec::new(),
    }
}

/// The `kind subject` of each event still open after one pass over `events`.
fn left(world: &World, events: &[(&str, &str)]) -> Vec<String> {
    let queue = Queue::default();
    let ts = "2026-02-01T00:00:00Z";
    let raised = events.iter().map(|(kind, subject)| RaisedEvent {
        id: event_id(kind, subject, ts),
        kind: (*kind).to_owned(),
        subject: (*subject).to_owned(),
        ts: ts.to_owned(),
        reason: String::new(),
        next_command: String::new(),
    });
    queue.raise(raised.collect()).unwrap();
    let closed = close_moot(&queue, world).unwrap();
    let handled = queue.handled.borrow().clone();
    assert_eq!(closed, handled.len());
    assert!(handled.iter().all(|(_, by)| by.starts_with("keeper-moot:")));
    let mut open: Vec<String> = queue
        .unhandled()
        .unwrap()
        .into_iter()
        .map(|e| format!("{} {}", e.kind, e.subject))
        .collect();
    open.sort();
    open
}

#[test]
fn an_event_nobody_has_to_act_on_is_closed_with_its_reason() {
    let held = "plans/discussions/ds-0000000000-held/DISCUSSION.md";
    let planned = "plans/discussions/ds-0000000000-planned/DISCUSSION.md";
    let world = World {
        closed_questions: vec!["q-acked"],
        coach_live: true,
        plans: Some(vec![
            plan("p-moved", "ready", ""),
            plan("p-drafted", "draft", held),
            plan("p-from", "ready", planned),
        ]),
        discussions: vec!["ds-1111111111-shaped"],
        planners: vec!["ds-0000000000-held", "ds-1111111111-shaped"],
        ..World::default()
    };
    let events = [
        ("question-answered", "q-acked"),
        ("coach-due", "friction"),
        ("main-notes-outrun-code", "forgent"),
        ("plan-drafted", "plans/p-moved"),
        ("plan-drafted", "plans/p-drafted"),
        ("discussion-settled", "planned"),
        ("discussion-settled", "shaped"),
    ];
    assert_eq!(left(&world, &events), Vec::<String>::new());
}

#[test]
fn an_event_stays_when_somebody_may_have_to_act_or_a_fact_cannot_be_read() {
    let events = [
        ("coach-due", "friction"),
        ("coordination-help", "q-waiting"),
        ("discussion-settled", "unplanned"),
        ("plan-drafted", "plans/p-alone"),
        ("question-answered", "q-waiting"),
        ("session-no-result", "run_x"),
    ];
    let all: Vec<String> = events.iter().map(|(k, s)| format!("{k} {s}")).collect();
    let gone = "plans/discussions/ds-0000000000-unplanned/DISCUSSION.md";
    // A coach placed before the event, a draft with no planner, a discussion only a withdrawn plan names.
    let mut world = World {
        coach_started: Some("2026-01-01T00:00:00Z"),
        plans: Some(vec![
            plan("p-alone", "draft", ""),
            plan("p-gone", "withdrawn", gone),
        ]),
        ..World::default()
    };
    assert_eq!(left(&world, &events), all);
    world.plans = None;
    assert_eq!(left(&world, &events), all);
    world.coach_started = Some("2026-02-01T00:00:01Z");
    assert_eq!(left(&world, &events), all[1..]);
}

#[test]
fn a_kind_the_project_routes_itself_is_left_to_its_route() {
    let world = World {
        routed: vec!["main-notes-outrun-code"],
        ..World::default()
    };
    assert_eq!(
        left(&world, &[("main-notes-outrun-code", "forgent")]),
        ["main-notes-outrun-code forgent"]
    );
}

#[test]
fn a_run_without_a_result_is_closed_only_when_its_work_no_longer_misses_one() {
    let unit = |work: &str, plan_dir: &str, passed: bool| UnitRun {
        unit: work.to_owned(),
        capability: "code".to_owned(),
        plan: Some(plan_dir.to_owned()),
        workflow: None,
        settled_with_result: passed,
    };
    let world = World {
        plans: Some(vec![plan("done", "done", ""), plan("open", "running", "")]),
        units: BTreeMap::from([
            ("fell-back", unit("a", "open", true)),
            ("finished", unit("b", "done", false)),
            ("retried", unit("c", "open", false)),
            ("other-work", unit("d", "open", false)),
            ("still-failing", unit("e", "open", false)),
        ]),
        later: BTreeMap::from([
            ("retried", vec![unit("c", "open", true)]),
            ("other-work", vec![unit("c", "open", true)]),
            ("still-failing", vec![unit("e", "open", false)]),
        ]),
        ..World::default()
    };
    let events = [
        "fell-back",
        "finished",
        "retried",
        "other-work",
        "still-failing",
        "unrecorded",
    ]
    .map(|run| ("session-no-result", run));
    assert_eq!(
        left(&world, &events),
        [
            "session-no-result other-work",
            "session-no-result still-failing",
            "session-no-result unrecorded",
        ]
    );
}

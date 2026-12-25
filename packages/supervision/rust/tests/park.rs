//! Parked waits that are over.
use fgos_supervision::{
    park::{lift_conditions, lifted_phases, wake_lifted, Lift, LiftFacts, Lifted},
    portfolio::{plan_on_record, read_plan, ArtifactFacts, Parked, Plan},
    queue::{QueueError, Raised, RaisedEvent},
    wake::Drain,
};
use std::{cell::RefCell, collections::BTreeMap};

#[test]
fn a_lifts_line_is_checkable_only_when_every_part_names_a_question_a_plan_or_a_row() {
    let q = |id: &str| Lift::Question(id.to_owned());
    let plan = |dir: &str| Lift::Plan(dir.to_owned());
    assert_eq!(
        lift_conditions("q-abc123, q-def456 (both default to A). Report: x.md"),
        Some(vec![q("q-abc123"), q("q-def456")])
    );
    assert_eq!(
        lift_conditions("plan plans/261203-0930-tier-3 reaching done"),
        Some(vec![plan("261203-0930-tier-3")])
    );
    assert_eq!(
        lift_conditions("p-abc123 and q-abc123"),
        Some(vec![Lift::Row("p-abc123".into()), q("q-abc123")])
    );
    for free in [
        "supervisor",
        "lead:SUPERVISOR",
        "q-abc123 and supervisor",
        "that plan reaching done",
        "owner answer to q-abc123",
        "phase 1 report",
        "",
    ] {
        assert_eq!(lift_conditions(free), None, "{free}");
    }
}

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

struct Over;
impl LiftFacts for Over {
    fn question_answered(&self, id: &str) -> bool {
        id == "q-answered"
    }
    fn row_done(&self, id: &str) -> bool {
        id == "p-done"
    }
}

fn running(lifts: &str) -> Plan {
    let text = "---\ntitle: t\nstatus: running\npriority: P2\ncreated: 2026-11-01\nlead: head:lead-x\nfootprint:\n  - x/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `x/` | 1 | ready |\n";
    let facts = ArtifactFacts {
        status: Some("parked".to_owned()),
        parked: Some(Parked {
            reason: "r".to_owned(),
            lifts: lifts.to_owned(),
        }),
        ..ArtifactFacts::default()
    };
    plan_on_record(
        read_plan("waiting", text).unwrap(),
        &BTreeMap::from([("plan:waiting#phase-1".to_owned(), facts)]),
    )
}

#[test]
fn a_parked_phase_is_lifted_only_once_every_condition_is_over() {
    let lifted = |lifts: &str, others: &[Plan]| {
        let mut plans = vec![running(lifts)];
        plans.extend_from_slice(others);
        lifted_phases(&plans, &Over).len()
    };
    assert_eq!(lifted("q-answered, p-done", &[]), 1);
    assert_eq!(lifted("q-answered, q-open", &[]), 0);
    assert_eq!(lifted("supervisor", &[]), 0);
    let mut other = running("q-open");
    other.dir = "261203-0930-other".to_owned();
    other.status = "running".to_owned();
    assert_eq!(lifted("261203-0930-other", &[other.clone()]), 0);
    other.status = "done".to_owned();
    assert_eq!(lifted("261203-0930-other", &[other]), 1);
}

#[test]
fn a_lifted_wait_wakes_the_live_lead_alone_and_the_supervisor_only_without_one() {
    let wait = [Lifted {
        address: "plan:waiting#phase-1".to_owned(),
        lifts: "q-answered".to_owned(),
        lead: Some("head:lead-x".to_owned()),
    }];
    let mails = RefCell::new(Vec::new());
    let mail = |role: &str, _: &str| {
        mails.borrow_mut().push(role.to_owned());
        true
    };
    let queue = Queue::default();
    for _ in 0..2 {
        wake_lifted(&wait, &queue, &|_| true, &mail, "2026-12-01T00:00:00Z").unwrap();
    }
    assert_eq!(*mails.borrow(), ["head:lead-x"], "mailed once");
    assert!(queue.unhandled().unwrap().is_empty(), "no supervisor wake");

    // The lead is gone later: the same wait now asks the supervisor, once.
    for _ in 0..2 {
        wake_lifted(&wait, &queue, &|_| false, &mail, "2026-12-01T01:00:00Z").unwrap();
    }
    let open = queue.unhandled().unwrap();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].kind, "park-lifted");
    assert_eq!(mails.borrow().len(), 1);

    // A mail that fails leaves the event for the supervisor.
    let queue = Queue::default();
    wake_lifted(&wait, &queue, &|_| true, &|_, _| false, "t").unwrap();
    assert_eq!(queue.unhandled().unwrap().len(), 1);
}

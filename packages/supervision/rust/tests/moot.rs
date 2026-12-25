//! Open events that ask nobody for anything.
use fgos_supervision::{
    moot::close_moot,
    queue::{QueueError, Raised, RaisedEvent},
    wake::Drain,
};
use std::cell::RefCell;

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

#[test]
fn an_event_nobody_has_to_act_on_is_closed_before_any_wake() {
    let queue = Queue::default();
    let event = |kind: &str, subject: &str| RaisedEvent {
        id: fgos_supervision::queue::event_id(kind, subject, "t"),
        kind: kind.to_owned(),
        subject: subject.to_owned(),
        ts: "t".to_owned(),
        reason: String::new(),
        next_command: String::new(),
    };
    queue
        .raise(vec![
            event("question-answered", "q-acked"),
            event("question-answered", "q-waiting"),
            event("coach-due", "friction"),
            event("coordination-help", "q-acked"),
        ])
        .unwrap();
    assert_eq!(
        close_moot(&queue, &|id| id == "q-acked", &|| true).unwrap(),
        2
    );
    let left: Vec<_> = queue
        .unhandled()
        .unwrap()
        .into_iter()
        .map(|e| (e.kind, e.subject))
        .collect();
    assert_eq!(
        left,
        [
            ("question-answered".into(), "q-waiting".into()),
            ("coordination-help".into(), "q-acked".into())
        ]
    );
}

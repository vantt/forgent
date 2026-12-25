//! Open events whose cause is gone, closed before the supervisor is woken for them.
use crate::{queue::QueueError, wake::Drain};

/// Closes the open events that ask nobody to do anything any more: an answered question its asker already
/// acknowledged or withdrew, and a `coach-due` while a coach is live. Answers how many it closed.
pub fn close_moot(
    queue: &dyn Drain,
    question_closed: &dyn Fn(&str) -> bool,
    coach_live: &dyn Fn() -> bool,
) -> Result<usize, QueueError> {
    let moot: Vec<String> = queue
        .unhandled()?
        .into_iter()
        .filter(|e| match e.kind.as_str() {
            "question-answered" => question_closed(&e.subject),
            "coach-due" => coach_live(),
            _ => false,
        })
        .map(|e| e.id)
        .collect();
    if moot.is_empty() {
        return Ok(0);
    }
    queue.mark_handled(&moot, "keeper-moot")
}

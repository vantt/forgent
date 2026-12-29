//! An `event` reaches every subscriber of its channel. Each takes the whole batch in turn, and one that fails, or
//! panics, takes nothing from the others. Each item is answered once: `done` when any subscriber took it, else what
//! the last one said; one nobody answered is left to the bus, which says `not-ready`.

use crate::item::{Answer, Item};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// What one subscriber does with a batch.
pub type Take<'a> = dyn Fn(&[&Item], &mut dyn FnMut(Answer)) + 'a;

/// One subscriber of a channel, as the channel table names it.
pub struct Subscriber<'a> {
    pub name: &'a str,
    pub take: &'a Take<'a>,
}

/// Hands `items` to every subscriber. `began` goes out as soon as the first one says it.
pub fn fan_out(subscribers: &[Subscriber<'_>], items: &[&Item], emit: &mut dyn FnMut(Answer)) {
    let mut answers: BTreeMap<String, Answer> = BTreeMap::new();
    let mut began = Vec::new();
    for subscriber in subscribers {
        let took = catch_unwind(AssertUnwindSafe(|| {
            (subscriber.take)(items, &mut |answer| {
                if answer.answer == "began" {
                    if !began.contains(&answer.id) {
                        began.push(answer.id.clone());
                        emit(answer);
                    }
                } else if answers
                    .get(&answer.id)
                    .is_none_or(|held| held.answer != "done")
                {
                    answers.insert(answer.id.clone(), answer);
                }
            });
        }));
        if took.is_err() {
            eprintln!("message-bus: subscriber {} failed", subscriber.name);
        }
    }
    for item in items {
        if let Some(answer) = answers.remove(&item.id) {
            emit(answer);
        }
    }
}

//! An `event` reaches every subscriber of its channel that wants its name; an item without a name reaches all of
//! them. Each takes its items in turn, and one that fails, or panics, takes nothing from the others. Each item is
//! answered once: `done` when any subscriber took it (with code `subscriber-failed` when another failed), else what
//! the last one said; one nobody wants is `done` with code `filtered`; one nobody answered is left to the bus, which
//! says `not-ready`.

use crate::item::{Answer, Item};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// What one subscriber does with a batch.
pub type Take<'a> = dyn Fn(&[&Item], &mut dyn FnMut(Answer)) + 'a;

/// One subscriber of a channel, as the channel table names it.
pub struct Subscriber<'a> {
    pub name: &'a str,
    /// The names it wants; none declared means all.
    pub names: &'a [String],
    pub take: &'a Take<'a>,
}

impl Subscriber<'_> {
    fn wants(&self, item: &Item) -> bool {
        item.name
            .as_ref()
            .is_none_or(|name| self.names.is_empty() || self.names.contains(name))
    }
}

/// Hands `items` to every subscriber. `began` goes out as soon as the first one says it.
pub fn fan_out(subscribers: &[Subscriber<'_>], items: &[&Item], emit: &mut dyn FnMut(Answer)) {
    let mut answers: BTreeMap<String, Answer> = BTreeMap::new();
    let mut began = Vec::new();
    let mut failed = false;
    for subscriber in subscribers {
        let wanted: Vec<&Item> = items
            .iter()
            .copied()
            .filter(|item| subscriber.wants(item))
            .collect();
        if wanted.is_empty() {
            continue;
        }
        let took = catch_unwind(AssertUnwindSafe(|| {
            (subscriber.take)(&wanted, &mut |answer| {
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
            failed = true;
            eprintln!("message-bus: subscriber {} failed", subscriber.name);
        }
    }
    for item in items {
        if !subscribers.iter().any(|subscriber| subscriber.wants(item)) {
            emit(Answer {
                id: item.id.clone(),
                answer: "done".to_owned(),
                code: Some("filtered".to_owned()),
            });
        } else if let Some(mut answer) = answers.remove(&item.id) {
            if failed && answer.answer == "done" {
                answer.code = Some("subscriber-failed".to_owned());
            }
            emit(answer);
        }
    }
}

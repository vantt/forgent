//! The `notice` channel's receiver (watcher). Nothing is taken yet, so the sender's usual way carries it.

use fgos_message_bus::item::{Answer, Item, Refusal};
use std::path::Path;

pub(super) fn deliver(_project: &Path, items: &[&Item]) -> Vec<Answer> {
    items
        .iter()
        .map(|item| Answer::refusal(&item.id, Refusal::NotReady))
        .collect()
}

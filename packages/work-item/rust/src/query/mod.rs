//! The read side of the item set: each query reads a [`View`] and returns only the rows asked for (ids, and
//! the fields the query names), never the view itself. Queries do not write, and keep no state between calls.

mod goals;
mod order;
mod ready;
mod stale;
mod unblock;

pub use goals::{goals, GoalRow};
pub use order::{order, Order};
pub use ready::{ready, what_if};
pub use stale::{stale_blocked, StaleRow};
pub use unblock::{goal_scope, top_unblock, Pick};

use std::collections::BTreeMap;

use crate::model::item::Item;
use crate::model::view::View;

/// A dependency that no longer holds its dependents back.
pub(crate) fn satisfies_dependents(status: &str) -> bool {
    matches!(status, "done" | "delivered")
}

/// An item that needs no more work: it is out of the open set.
pub(crate) fn is_resolved(status: &str) -> bool {
    matches!(status, "done" | "delivered" | "wontfix")
}

/// The `dependsOn` targets of an item that exist in the view.
pub(crate) fn known_deps<'a>(view: &'a View, item: &'a Item) -> impl Iterator<Item = &'a str> {
    item.links
        .depends_on
        .iter()
        .map(String::as_str)
        .filter(|d| view.items.contains_key(*d))
}

/// Item id -> the open items that depend on it, in id order. Only edges between open items count.
pub(crate) fn open_dependents(view: &View) -> BTreeMap<&str, Vec<&str>> {
    let mut map: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for item in view.items.values().filter(|i| !is_resolved(&i.status)) {
        for dep in known_deps(view, item) {
            if view.items.get(dep).is_some_and(|d| !is_resolved(&d.status)) {
                map.entry(dep).or_default().push(item.id.as_str());
            }
        }
    }
    map
}

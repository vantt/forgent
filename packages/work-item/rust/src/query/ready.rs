//! Which items can be picked up now, and which would become so.

use std::collections::BTreeSet;

use super::satisfies_dependents;
use crate::model::item::Item;
use crate::model::view::View;
use crate::model::vocabulary::vocabulary;

/// Ids of the `todo` items every held `dependsOn` and `waitsFor` of which is `done` or `delivered`, whose `notBefore` has passed
/// at `now` (a full UTC timestamp) and which are not past their `ceiling`. The order is stated and plain: `created`, then id.
pub fn ready(view: &View, now: &str) -> Vec<String> {
    ready_assuming(view, now, None)
}

/// Ids that would be in [`ready`] if `id` were `done` and are not in it now, in the same order.
pub fn what_if(view: &View, now: &str, id: &str) -> Vec<String> {
    if !view.items.contains_key(id) {
        return Vec::new();
    }
    let now_ready: BTreeSet<String> = ready(view, now).into_iter().collect();
    ready_assuming(view, now, Some(id))
        .into_iter()
        .filter(|r| !now_ready.contains(r))
        .collect()
}

/// The ids [`ready`] answers, unordered: the filter the value order reads.
pub(crate) fn ready_set(view: &View, now: &str) -> BTreeSet<String> {
    ready_assuming(view, now, None).into_iter().collect()
}

fn ready_assuming(view: &View, now: &str, done: Option<&str>) -> Vec<String> {
    let mut rows: Vec<&Item> = view
        .items
        .values()
        .filter(|item| item.status == "todo" && eligible(item, now) && deps_met(view, item, done))
        .collect();
    rows.sort_by(|a, b| (&a.created, &a.id).cmp(&(&b.created, &b.id)));
    rows.into_iter().map(|i| i.id.clone()).collect()
}

fn deps_met(view: &View, item: &Item, assumed_done: Option<&str>) -> bool {
    let held = item.links.depends_on.iter().chain(&item.links.waits_for);
    held.into_iter().all(|dep| {
        Some(dep.as_str()) == assumed_done
            || view
                .items
                .get(dep)
                .is_some_and(|d| satisfies_dependents(&d.status))
    })
}

/// `notBefore` is a date or a full timestamp (a date is a prefix of a timestamp on the same day, so a plain
/// string compare orders both; a bare date means the start of that day); `ceiling` is a root stage, inclusive.
fn eligible(item: &Item, now: &str) -> bool {
    if item.not_before.as_deref().is_some_and(|nb| nb > now) {
        return false;
    }
    !past_ceiling(item)
}

fn past_ceiling(item: &Item) -> bool {
    let vocab = vocabulary();
    match (
        item.stage.as_deref().and_then(|s| vocab.stage_index(s)),
        item.ceiling.as_deref().and_then(|c| vocab.stage_index(c)),
    ) {
        (Some(stage), Some(ceiling)) => stage > ceiling,
        _ => false,
    }
}

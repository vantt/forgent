//! Which open item, once done, frees the most work; and the goal scope that ranking can be limited to.

use std::collections::{BTreeMap, BTreeSet};

use super::{is_resolved, known_deps, open_dependents};
use crate::model::view::View;

/// One pick: finishing `id` frees `unblocks` open items (its transitive dependents), of which
/// `newly_unblocks` (counting `id` itself) were not already freed by an earlier pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub id: String,
    pub unblocks: usize,
    pub newly_unblocks: usize,
}

/// Ids of the items whose `goal` is `goal_id`, plus everything they wait on (the `dependsOn` closure), in id
/// order. Empty for a goal no item names.
pub fn goal_scope(view: &View, goal_id: &str) -> Vec<String> {
    let mut scope: BTreeSet<&str> = view
        .items
        .values()
        .filter(|i| i.goal.as_deref() == Some(goal_id))
        .map(|i| i.id.as_str())
        .collect();
    let mut stack: Vec<&str> = scope.iter().copied().collect();
    while let Some(id) = stack.pop() {
        if let Some(item) = view.items.get(id) {
            for dep in known_deps(view, item) {
                if scope.insert(dep) {
                    stack.push(dep);
                }
            }
        }
    }
    scope.into_iter().map(str::to_string).collect()
}

/// Greedy cover: take the open item with the largest marginal gain, then the next over what is left, up to
/// `k` picks or until nothing adds coverage; ties go to the smaller id. With `goal` the candidates and the
/// counted dependents are limited to that goal's scope.
pub fn top_unblock(view: &View, goal: Option<&str>, k: usize) -> Vec<Pick> {
    let scope: Option<BTreeSet<String>> = goal.map(|g| goal_scope(view, g).into_iter().collect());
    let in_scope = |id: &str| scope.as_ref().is_none_or(|s| s.contains(id));
    let candidates: Vec<&str> = view
        .items
        .values()
        .filter(|i| !is_resolved(&i.status) && in_scope(&i.id))
        .map(|i| i.id.as_str())
        .collect();
    let dependents = open_dependents(view);
    let mut downstream: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &id in &candidates {
        downstream.insert(id, reach(id, &dependents, &in_scope));
    }
    let mut covered: BTreeSet<&str> = BTreeSet::new();
    let mut picks = Vec::new();
    for _ in 0..k {
        let mut best: Option<(&str, usize)> = None;
        for &id in &candidates {
            if covered.contains(id) {
                continue;
            }
            let gain = 1 + downstream[id]
                .iter()
                .filter(|d| !covered.contains(*d))
                .count();
            if best.is_none_or(|(_, g)| gain > g) {
                best = Some((id, gain));
            }
        }
        let Some((id, gain)) = best else { break };
        picks.push(Pick {
            id: id.to_string(),
            unblocks: downstream[id].len(),
            newly_unblocks: gain,
        });
        covered.insert(id);
        covered.extend(downstream[id].iter().copied());
    }
    picks
}

/// The open items that transitively depend on `id`, limited by `keep`.
fn reach<'a>(
    id: &'a str,
    dependents: &BTreeMap<&'a str, Vec<&'a str>>,
    keep: &dyn Fn(&str) -> bool,
) -> Vec<&'a str> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut stack: Vec<&str> = dependents.get(id).cloned().unwrap_or_default();
    while let Some(next) = stack.pop() {
        if next == id || !keep(next) || !seen.insert(next) {
            continue;
        }
        stack.extend(dependents.get(next).into_iter().flatten().copied());
    }
    seen.into_iter().collect()
}

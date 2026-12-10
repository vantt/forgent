//! Which open item, once done, frees the most work; and the goal scope that ranking can be limited to.
//! Both walk the view over dense integer indices (ids mapped once, adjacency as `Vec<Vec<usize>>`) so a
//! query over a thousand items stays well inside a few milliseconds.

use std::collections::BTreeMap;

use super::is_resolved;
use crate::model::view::View;

/// One pick: finishing `id` frees `unblocks` open items (its transitive dependents), of which
/// `newly_unblocks` (counting `id` itself) were not already freed by an earlier pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub id: String,
    pub unblocks: usize,
    pub newly_unblocks: usize,
}

/// The view's items as dense indices in id order, with the `dependsOn` edges that land on a known item.
struct Dense<'a> {
    ids: Vec<&'a str>,
    deps: Vec<Vec<usize>>,
}

impl<'a> Dense<'a> {
    fn new(view: &'a View) -> Self {
        let ids: Vec<&str> = view.items.keys().map(String::as_str).collect();
        let index: BTreeMap<&str, usize> = ids.iter().enumerate().map(|(n, id)| (*id, n)).collect();
        let deps = view
            .items
            .values()
            .map(|item| {
                item.links
                    .depends_on
                    .iter()
                    .filter_map(|d| index.get(d.as_str()).copied())
                    .collect()
            })
            .collect();
        Dense { ids, deps }
    }

    /// Items naming `goal_id` plus the closure of what they wait on, as a membership mask.
    fn goal_mask(&self, view: &View, goal_id: &str) -> Vec<bool> {
        let mut scope: Vec<bool> = view
            .items
            .values()
            .map(|i| i.goal.as_deref() == Some(goal_id))
            .collect();
        let mut stack: Vec<usize> = (0..scope.len()).filter(|&n| scope[n]).collect();
        while let Some(n) = stack.pop() {
            for &d in &self.deps[n] {
                if !scope[d] {
                    scope[d] = true;
                    stack.push(d);
                }
            }
        }
        scope
    }
}

/// Ids of the items whose `goal` is `goal_id`, plus everything they wait on (the `dependsOn` closure), in id
/// order. Empty for a goal no item names. The goal item itself is not in the scope: it is the container, not
/// a member, unless an item in the scope depends on it.
pub fn goal_scope(view: &View, goal_id: &str) -> Vec<String> {
    let dense = Dense::new(view);
    let mask = dense.goal_mask(view, goal_id);
    (0..mask.len())
        .filter(|&n| mask[n])
        .map(|n| dense.ids[n].to_string())
        .collect()
}

/// Greedy cover: take the open item with the largest marginal gain, then the next over what is left, up to
/// `k` picks or until nothing adds coverage; ties go to the smaller id. With `goal` the candidates and the
/// counted dependents are limited to that goal's scope.
pub fn top_unblock(view: &View, goal: Option<&str>, k: usize) -> Vec<Pick> {
    let dense = Dense::new(view);
    let n = dense.ids.len();
    let open: Vec<bool> = view
        .items
        .values()
        .map(|i| !is_resolved(&i.status))
        .collect();
    let keep: Vec<bool> = match goal {
        Some(g) => dense.goal_mask(view, g),
        None => vec![true; n],
    };
    let live: Vec<bool> = (0..n).map(|i| open[i] && keep[i]).collect();

    // dependents[d] = the open items that wait on open item d.
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in (0..n).filter(|&i| open[i]) {
        for &d in &dense.deps[i] {
            if open[d] {
                dependents[d].push(i);
            }
        }
    }

    let candidates: Vec<usize> = (0..n).filter(|&i| live[i]).collect();
    let mut downstream: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut seen = vec![usize::MAX; n];
    let mut stack = Vec::new();
    for &c in &candidates {
        seen[c] = c;
        stack.extend(dependents[c].iter().copied());
        while let Some(next) = stack.pop() {
            if !live[next] || seen[next] == c {
                continue;
            }
            seen[next] = c;
            downstream[c].push(next);
            stack.extend(dependents[next].iter().copied());
        }
    }

    let mut covered = vec![false; n];
    let mut picks = Vec::new();
    for _ in 0..k {
        let mut best: Option<(usize, usize)> = None;
        for &c in &candidates {
            if covered[c] {
                continue;
            }
            let gain = 1 + downstream[c].iter().filter(|&&d| !covered[d]).count();
            if best.is_none_or(|(_, g)| gain > g) {
                best = Some((c, gain));
            }
        }
        let Some((c, gain)) = best else { break };
        picks.push(Pick {
            id: dense.ids[c].to_string(),
            unblocks: downstream[c].len(),
            newly_unblocks: gain,
        });
        covered[c] = true;
        for &d in &downstream[c] {
            covered[d] = true;
        }
    }
    picks
}

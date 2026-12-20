//! Which open item, once done, frees the most work; and the goal scope that ranking can be limited to.
//! Both ask `fgos-graph` (`closure`, `descendant_counts`) over the one ordering-edge builder of `model::edges`,
//! so every held ordering kind (`dependsOn`, `parent`, `waitsFor`) counts and a proposed edge does not.

use std::collections::BTreeSet;

use fgos_graph::{Direction, Graph};

use super::is_resolved;
use crate::model::edges::ordering_graph;
use crate::model::view::View;

/// One pick: finishing `id` frees `unblocks` open items (its transitive dependents), of which
/// `newly_unblocks` (counting `id` itself) were not already freed by an earlier pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub id: String,
    pub unblocks: usize,
    pub newly_unblocks: usize,
}

/// Ids of the items whose `goal` is `goal_id`, plus everything they wait on (the ordering closure), in id
/// order. Empty for a goal no item names. The goal item itself is not in the scope: it is the container, not
/// a member, unless an item in the scope waits for it. An answer is empty too when the graph cannot hold the
/// record (over its size limits).
pub fn goal_scope(view: &View, goal_id: &str) -> Vec<String> {
    let Ok(graph) = ordering_graph(view, &[]) else {
        return Vec::new();
    };
    scope_over(view, &graph, goal_id).into_iter().collect()
}

fn scope_over(view: &View, graph: &Graph, goal_id: &str) -> BTreeSet<String> {
    let members: Vec<&str> = view
        .items
        .values()
        .filter(|i| i.goal.as_deref() == Some(goal_id))
        .map(|i| i.id.as_str())
        .collect();
    let waited_on = graph
        .closure(&members, Direction::Ancestors, None)
        .unwrap_or_default();
    members
        .into_iter()
        .map(str::to_string)
        .chain(waited_on)
        .collect()
}

/// Greedy cover: take the open item with the largest marginal gain, then the next over what is left, up to
/// `k` picks or until nothing adds coverage; ties go to the smaller id. With `goal` the candidates and the
/// counted dependents are limited to that goal's scope.
pub fn top_unblock(view: &View, goal: Option<&str>, k: usize) -> Vec<Pick> {
    let Ok(graph) = ordering_graph(view, &[]) else {
        return Vec::new();
    };
    let scope = goal.map(|g| scope_over(view, &graph, g));
    let live: Vec<&str> = view
        .items
        .values()
        .filter(|i| !is_resolved(&i.status))
        .filter(|i| scope.as_ref().is_none_or(|s| s.contains(&i.id)))
        .map(|i| i.id.as_str())
        .collect();
    // Positions in `live`, which is the order the graph answers in (both are id order).
    let Ok(sets) = graph.descendant_positions(Some(&live)) else {
        return Vec::new();
    };
    // On a cycle a node waits for itself: it never counts among what finishing it frees.
    let downstream: Vec<Vec<usize>> = sets
        .into_iter()
        .enumerate()
        .map(|(n, set)| set.into_iter().filter(|&d| d != n).collect())
        .collect();

    let mut covered = vec![false; live.len()];
    let mut picks = Vec::new();
    for _ in 0..k {
        let mut best: Option<(usize, usize)> = None;
        for c in (0..live.len()).filter(|&c| !covered[c]) {
            let gain = 1 + downstream[c].iter().filter(|&&d| !covered[d]).count();
            if best.is_none_or(|(_, g)| gain > g) {
                best = Some((c, gain));
            }
        }
        let Some((c, gain)) = best else { break };
        picks.push(Pick {
            id: live[c].to_string(),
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

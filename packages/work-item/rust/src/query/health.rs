//! How sound the edge graph is: the numbers `backlog query health` prints. Reads the view; writes nothing.

use std::collections::BTreeSet;

use super::{is_resolved, ready};
use crate::model::edges::ordering_graph;
use crate::model::event::ProposedEdge;
use crate::model::item::Item;
use crate::model::view::View;

/// The quality numbers of the graph. Open rows are those not `done`, `delivered` or `wontfix`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Health {
    pub open_rows: usize,
    /// Open rows that hold no edge and that no other row's edge names.
    pub rows_with_no_edge: usize,
    /// `ready` rows with an open `related` neighbour (either direction): work that may collide.
    pub ready_with_open_neighbour: usize,
    pub proposed_waiting: usize,
    /// Proposed edges whose rows' text moved since they were written.
    pub stale_proposed: usize,
    /// Held ordering edges a longer path already implies, as `from -> to`; empty when the graph has a cycle.
    pub redundant_edges: Vec<String>,
    /// Rows whose `supersedes`, or whose proposed `mergedInto`, names a row still open: split or merge candidates.
    pub supersedes_open: Vec<String>,
}

/// The health of `view` at `now`. `is_stale` says whether a proposed edge of an item has gone stale (the digest of
/// the rows' text belongs to the host, which holds the hash).
pub fn health(view: &View, now: &str, is_stale: &dyn Fn(&Item, &ProposedEdge) -> bool) -> Health {
    let open = |id: &str| view.items.get(id).is_some_and(|i| !is_resolved(&i.status));
    let mut touched: BTreeSet<&str> = BTreeSet::new();
    let mut neighbours: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut out = Health::default();
    for item in view.items.values() {
        let l = &item.links;
        let named = l
            .depends_on
            .iter()
            .chain(&l.waits_for)
            .chain(&l.related)
            .chain(l.parent.iter())
            .chain(l.supersedes.iter())
            .chain(l.merged_into.iter());
        for to in named {
            touched.insert(&item.id);
            touched.insert(to);
        }
        for to in &l.related {
            neighbours.insert((&item.id, to));
            neighbours.insert((to, &item.id));
        }
        out.proposed_waiting += l.proposed.len();
        out.stale_proposed += l.proposed.iter().filter(|p| is_stale(item, p)).count();
        let merge_proposed = l
            .proposed
            .iter()
            .any(|p| p.relation == "mergedInto" && open(&p.to));
        if l.supersedes.as_deref().is_some_and(open) || merge_proposed {
            out.supersedes_open.push(item.id.clone());
        }
    }
    let open_ids: Vec<&str> = view
        .items
        .values()
        .filter(|i| !is_resolved(&i.status))
        .map(|i| i.id.as_str())
        .collect();
    out.open_rows = open_ids.len();
    out.rows_with_no_edge = open_ids.iter().filter(|id| !touched.contains(*id)).count();
    let ready_ids = ready(view, now);
    out.ready_with_open_neighbour = ready_ids
        .iter()
        .filter(|id| {
            neighbours
                .range((id.as_str(), "")..)
                .take_while(|(from, _)| *from == id.as_str())
                .any(|(_, to)| open(to))
        })
        .count();
    if let Some(edges) = ordering_graph(view, &[])
        .ok()
        .and_then(|graph| graph.redundant_edges())
    {
        out.redundant_edges = edges
            .into_iter()
            .map(|e| format!("{} -> {}", e.from, e.to))
            .collect();
    }
    out
}

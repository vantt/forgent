//! The one builder of the work-item edge lists the graph is asked about: the cycle check before a write, `order`
//! and (through `fgos-graph`) every query that walks the record. Held edges only: a proposed edge is never read here.

use serde_json::{json, Value};

use super::view::View;

/// One edge as the graph contract states it: `from` waits for `to` (`related` groups and orders nothing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: &'static str,
}

impl Edge {
    pub fn new(from: &str, to: &str, kind: &'static str) -> Self {
        Self {
            from: from.to_string(),
            to: to.to_string(),
            kind,
        }
    }

    pub fn to_value(&self) -> Value {
        json!({ "from": self.from, "to": self.to, "kind": self.kind })
    }
}

/// The graph kind a work-item relation orders under, or `None` for a relation that orders nothing.
pub fn ordering_kind(relation: &str) -> Option<&'static str> {
    match relation {
        "dependsOn" => Some("depends-on"),
        "parent" => Some("parent-child"),
        "waitsFor" => Some("waits-for"),
        _ => None,
    }
}

/// Every held ordering edge of the view, in item id order: `dependsOn`, `parent` (the parent waits for its child, as
/// `graph.v1.json` states it) and `waitsFor`.
pub fn ordering_edges(view: &View) -> Vec<Edge> {
    let mut edges = Vec::new();
    for item in view.items.values() {
        for dep in &item.links.depends_on {
            edges.push(Edge::new(&item.id, dep, "depends-on"));
        }
        if let Some(parent) = &item.links.parent {
            // As the graph contract states it: the parent waits for its child.
            edges.push(Edge::new(parent, &item.id, "parent-child"));
        }
        for target in &item.links.waits_for {
            edges.push(Edge::new(&item.id, target, "waits-for"));
        }
    }
    edges
}

/// The graph of the view's held ordering edges plus `extra`: every item is a node, an edge to an id the view does not
/// hold is left out. The one door the checks and the queries ask `fgos-graph` through.
pub fn ordering_graph(
    view: &View,
    extra: &[Edge],
) -> Result<fgos_graph::Graph, fgos_graph::Refusal> {
    let nodes: Vec<Value> = view.items.keys().map(|id| json!({ "id": id })).collect();
    let edges: Vec<Value> = ordering_edges(view)
        .iter()
        .chain(extra)
        .filter(|e| view.items.contains_key(&e.from) && view.items.contains_key(&e.to))
        .map(Edge::to_value)
        .collect();
    fgos_graph::Graph::from_value(&json!({ "nodes": nodes, "edges": edges }))
}

/// Every held `related` edge of the view.
pub fn related_edges(view: &View) -> Vec<Edge> {
    view.items
        .values()
        .flat_map(|item| {
            item.links
                .related
                .iter()
                .map(|t| Edge::new(&item.id, t, "related"))
        })
        .collect()
}

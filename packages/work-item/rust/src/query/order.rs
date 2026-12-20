//! Dependency layers of the open items, asked of `fgos-graph`.

use serde_json::{json, Value};

use super::is_resolved;
use crate::model::edges::ordering_edges;
use crate::model::view::View;

/// Layers of open item ids: layer 0 waits on no open item, each later layer waits on an earlier one.
/// When the `dependsOn` links of the open items form a cycle there is no order: `cyclic` is set, `layers`
/// is empty and `cycle_members` names every item on a cycle (sorted by id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub layers: Vec<Vec<String>>,
    pub cyclic: bool,
    pub cycle_members: Vec<String>,
}

pub fn order(view: &View) -> Result<Order, fgos_graph::Refusal> {
    let open = |id: &str| view.items.get(id).is_some_and(|i| !is_resolved(&i.status));
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for item in view.items.values().filter(|i| !is_resolved(&i.status)) {
        nodes.push(json!({ "id": item.id }));
    }
    // `parent` is not a wait of the open order, so only the blocking kinds are drawn.
    for edge in ordering_edges(view)
        .iter()
        .filter(|e| e.kind != "parent-child" && open(&e.from) && open(&e.to))
    {
        edges.push(edge.to_value());
    }
    let input = json!({ "nodes": Value::Array(nodes), "edges": Value::Array(edges) });
    let analysis = fgos_graph::analyze_value(&input)?;
    Ok(match analysis.layers {
        Some(layers) => Order {
            layers: layers.into_iter().map(|l| l.nodes).collect(),
            cyclic: false,
            cycle_members: Vec::new(),
        },
        None => {
            let mut cycle_members: Vec<String> = analysis
                .cycles
                .into_iter()
                .flat_map(|c| c.members)
                .collect();
            cycle_members.sort();
            cycle_members.dedup();
            Order {
                layers: Vec::new(),
                cyclic: true,
                cycle_members,
            }
        }
    })
}

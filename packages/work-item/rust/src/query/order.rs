//! Dependency layers of the open items, asked of `fgos-graph`.

use serde_json::{json, Value};

use super::{is_resolved, known_deps};
use crate::model::view::View;

/// Layers of open item ids: layer 0 waits on no open item, each later layer waits on an earlier one.
/// When the `dependsOn` links of the open items form a cycle there is no order: `cyclic` is set and `layers`
/// is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub layers: Vec<Vec<String>>,
    pub cyclic: bool,
}

pub fn order(view: &View) -> Result<Order, fgos_graph::Refusal> {
    let open = |id: &str| view.items.get(id).is_some_and(|i| !is_resolved(&i.status));
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for item in view.items.values().filter(|i| !is_resolved(&i.status)) {
        nodes.push(json!({ "id": item.id }));
        for dep in known_deps(view, item).filter(|d| open(d)) {
            edges.push(json!({ "from": item.id, "to": dep, "kind": "depends-on" }));
        }
    }
    let input = json!({ "nodes": Value::Array(nodes), "edges": Value::Array(edges) });
    let analysis = fgos_graph::analyze_value(&input)?;
    Ok(match analysis.layers {
        Some(layers) => Order {
            layers: layers.into_iter().map(|l| l.nodes).collect(),
            cyclic: false,
        },
        None => Order {
            layers: Vec::new(),
            cyclic: true,
        },
    })
}

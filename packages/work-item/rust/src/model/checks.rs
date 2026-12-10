//! Write-time checks against the folded view: base version, idempotency key, link targets and cycles, and the
//! domain, workType and ceiling of a new or edited item. Each refusal uses a code of `work-item-refusals.v1.json`.

use serde_json::{json, Value};

use super::refusal::{code, Refusal};
use super::stage::check_ceiling;
use super::view::View;
use crate::Registry;

/// The writer's base version must be the key of the last event the fold accepted on the target.
pub fn check_base_version(view: &View, target: &str, base_version: &str) -> Result<(), Refusal> {
    let actual = view.version(target);
    if actual == base_version {
        Ok(())
    } else {
        Err(Refusal::new(code::STALE_BASE_VERSION)
            .with("expected", base_version)
            .with("actual", actual))
    }
}

/// An idempotency key already recorded for the target is a replay.
pub fn check_idempotency(view: &View, target: &str, key: &str) -> Result<(), Refusal> {
    if view.key_seen(target, key) {
        Err(Refusal::new(code::REPLAYED_KEY).with("idempotencyKey", key))
    } else {
        Ok(())
    }
}

pub fn check_item_exists(view: &View, id: &str) -> Result<(), Refusal> {
    if view.items.contains_key(id) {
        Ok(())
    } else {
        Err(Refusal::new(code::UNKNOWN_ITEM).with("id", id))
    }
}

/// Domain known, workType in its classification, ceiling a root stage.
pub fn check_classification(
    registry: &dyn Registry,
    domain: &str,
    work_type: &str,
    ceiling: Option<&str>,
) -> Result<(), Refusal> {
    let spec = registry
        .domain(domain)
        .ok_or_else(|| Refusal::new(code::UNKNOWN_DOMAIN).with("domain", domain))?;
    if !spec.work_types.iter().any(|w| w == work_type) {
        return Err(Refusal::new(code::UNKNOWN_WORK_TYPE)
            .with("domain", domain)
            .with("workType", work_type));
    }
    ceiling.map_or(Ok(()), check_ceiling)
}

/// Check adding `relation` from item `id` to `target`: the target of `dependsOn`, `parent`, `mergedInto` and
/// `discoveredFrom` must be an item in the view; `dependsOn` and `parent` stay acyclic (graph facts come from
/// `fgos-graph`). `source` holds free text and is not checked.
pub fn check_link(view: &View, id: &str, relation: &str, target: &str) -> Result<(), Refusal> {
    check_item_exists(view, id)?;
    if relation == "source" {
        return Ok(());
    }
    check_item_exists(view, target)?;
    let kind = match relation {
        "dependsOn" => "depends-on",
        "parent" => "parent-child",
        "mergedInto" => return check_merged_into(view, id, target),
        "discoveredFrom" => return check_not_self(relation, id, target),
        _ => return Ok(()),
    };
    // An edge points from the item to what it waits for: `id` depends on `target`; `id` is the child of `target`.
    let mut edges: Vec<Value> = Vec::new();
    for item in view.items.values() {
        for dep in &item.links.depends_on {
            edges.push(json!({"from": item.id, "to": dep, "kind": "depends-on"}));
        }
        if let Some(parent) = &item.links.parent {
            edges.push(json!({"from": item.id, "to": parent, "kind": "parent-child"}));
        }
    }
    edges.push(json!({"from": id, "to": target, "kind": kind}));
    let nodes: Vec<Value> = view.items.keys().map(|k| json!({ "id": k })).collect();
    // The graph refuses only when it cannot hold the link's items (a size limit, an id it does not know); no
    // contract code names that, and the nearest fact is that the link's target cannot be resolved in it.
    let unresolved = |_| Refusal::new(code::UNKNOWN_ITEM).with("id", target);
    let graph = fgos_graph::Graph::from_value(&json!({"nodes": nodes, "edges": edges}))
        .map_err(unresolved)?;
    match graph.cycle_through(id).map_err(unresolved)? {
        Some(steps) => Err(Refusal::new(code::CYCLE)
            .with("relation", relation)
            .with("target", target)
            .with("cycle", steps.into_iter().map(|s| s.id).collect::<Vec<_>>())),
        None => Ok(()),
    }
}

/// `mergedInto` points at an item that exists and is not the item itself.
pub fn check_merged_into(view: &View, id: &str, target: &str) -> Result<(), Refusal> {
    check_item_exists(view, target)?;
    check_not_self("mergedInto", id, target)
}

/// A relation that points an item at itself is a one-step cycle.
fn check_not_self(relation: &str, id: &str, target: &str) -> Result<(), Refusal> {
    if id == target {
        return Err(Refusal::new(code::CYCLE)
            .with("relation", relation)
            .with("target", target)
            .with("cycle", vec![id.to_string()]));
    }
    Ok(())
}

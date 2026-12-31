//! Write-time checks against the folded view: base version, idempotency key, link targets and cycles, and the
//! domain, workType and ceiling of a new or edited item. Each refusal uses a code of `work-item-refusals.v1.json`.

use super::edges::{ordering_graph, ordering_kind, Edge};
use super::event::NEVER_BASE;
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

/// An idempotency key already recorded for the target is a replay. The word `never` is taken on every target: a key
/// becomes the version, and no version may equal the base of the appends.
pub fn check_idempotency(view: &View, target: &str, key: &str) -> Result<(), Refusal> {
    if key == NEVER_BASE || view.key_seen(target, key) {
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

/// An id a goal fact points at, or an item a strategic theme is set on, must be an item of `workType: goal`.
pub fn check_goal_target(view: &View, id: &str) -> Result<(), Refusal> {
    check_item_exists(view, id)?;
    check_is_goal(id, &view.items[id].work_type)
}

/// `work_type` is `goal`; `id` names the item for the refusal.
pub fn check_is_goal(id: &str, work_type: &str) -> Result<(), Refusal> {
    if work_type == "goal" {
        Ok(())
    } else {
        Err(Refusal::new(code::NOT_A_GOAL).with("id", id))
    }
}

/// A strategic theme must be one of the ids on the project's list (read by the host; this check reads no file).
/// The list is the one `docs/platform/project-direction/contracts/strategic-themes.v1.json` describes.
pub fn check_strategic_theme(theme: &str, known_ids: &[String]) -> Result<(), Refusal> {
    if known_ids.iter().any(|k| k == theme) {
        Ok(())
    } else {
        Err(Refusal::new(code::STRATEGIC_THEME_UNKNOWN).with("strategicTheme", theme))
    }
}

/// Check adding `relation` from item `id` to `target`: the target of every relation but `source` must be an item
/// in the view; `dependsOn`, `parent` and `waitsFor` stay acyclic (graph facts come from `fgos-graph`);
/// `discoveredFrom`, `related` and `supersedes` refuse only a self-reference. `source` holds free text and is
/// not checked. A proposed edge is checked like a held one, so accepting it later cannot fail on the check.
pub fn check_link(view: &View, id: &str, relation: &str, target: &str) -> Result<(), Refusal> {
    check_item_exists(view, id)?;
    if relation == "source" {
        return Ok(());
    }
    check_item_exists(view, target)?;
    let kind = match relation {
        "mergedInto" => return check_merged_into(view, id, target),
        "discoveredFrom" | "related" | "supersedes" => return check_not_self(relation, id, target),
        other => match ordering_kind(other) {
            Some(kind) => kind,
            None => return Ok(()),
        },
    };
    // An edge points from what waits to what it waits for: `id` depends on `target`; the parent waits for its child.
    let new = match kind {
        "parent-child" => Edge::new(target, id, kind),
        _ => Edge::new(id, target, kind),
    };
    // The graph refuses only when it cannot hold the link's items (a size limit); no contract code names that, and
    // the nearest fact is that the link's target cannot be resolved in it.
    let unresolved = |_| Refusal::new(code::UNKNOWN_ITEM).with("id", target);
    let graph = ordering_graph(view, &[new]).map_err(unresolved)?;
    match graph.cycle_through(id).map_err(unresolved)? {
        Some(steps) => Err(Refusal::new(code::CYCLE)
            .with("relation", relation)
            .with("target", target)
            .with("cycle", steps.into_iter().map(|s| s.id).collect::<Vec<_>>())),
        None => Ok(()),
    }
}

/// `--accept` turns an edge the item proposed into a held one: an edge that is not proposed is refused.
pub fn check_accept(view: &View, id: &str, relation: &str, target: &str) -> Result<(), Refusal> {
    check_item_exists(view, id)?;
    let proposed = view.items[id]
        .links
        .proposed
        .iter()
        .any(|p| p.relation == relation && p.to == target);
    if proposed {
        Ok(())
    } else {
        Err(Refusal::new(code::NOT_PROPOSED)
            .with("relation", relation)
            .with("target", target))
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

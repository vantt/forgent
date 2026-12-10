//! The reverse load: which rendered fields a file changed since the last render, and what to do with each.

use std::collections::BTreeSet;

use super::artifact::{
    artifact_fields, artifact_fields_of_text, scope_of_target, Scope, PHASE_PREFIX,
};
use super::frontmatter::{Field, ParseError};
use super::item::{
    item_fields, item_fields_of_text, priorities, Fields, DEFAULT_DOMAIN, DEFAULT_WORK_TYPE,
    DERIVED_KEYS,
};
use crate::model::artifact::{check_artifact_status, check_claim_fact_path, WritePath};
use crate::model::checks::{check_classification, check_link};
use crate::model::event::Event;
use crate::model::item::Item;
use crate::model::refusal::{code, Refusal};
use crate::model::stage::check_ceiling;
use crate::model::transition::{check_status_transition, TransitionCtx};
use crate::model::view::View;
use crate::Registry;

/// One rendered field that differs between the last render and the file now. `None` is a field the file lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub field: String,
    pub was: Option<Field>,
    pub now: Option<Field>,
}

fn fields_of(scope: Scope, text: &str) -> Result<Fields, ParseError> {
    match scope {
        Scope::Item => item_fields_of_text(text),
        _ => artifact_fields_of_text(scope, text),
    }
}

/// The rendered fields that differ between `last_render` and `current_file`, by field name. Prose is not
/// compared: it is never imported. A file without frontmatter is an error.
pub fn diff(
    scope: Scope,
    last_render: &str,
    current_file: &str,
) -> Result<Vec<Change>, ParseError> {
    let was = fields_of(scope, last_render)?;
    let now = fields_of(scope, current_file)?;
    let names: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    Ok(names
        .into_iter()
        .filter(|name| was.get(*name) != now.get(*name))
        .map(|name| Change {
            field: name.clone(),
            was: was.get(name).cloned(),
            now: now.get(name).cloned(),
        })
        .collect())
}

/// What the load does with a changed field.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Valid, and only the file changed: import it.
    Import,
    /// A model check fails: leave the field, with the reason code.
    Refuse(Refusal),
    /// The store and the file both changed it since the render.
    BothSides,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Classified {
    pub change: Change,
    pub verdict: Verdict,
}

/// The rendered fields an event changes.
fn touched(event: &Event, target: &str, scope: Scope) -> Vec<String> {
    let holder = if scope == Scope::Plan {
        "lead"
    } else {
        "planner"
    };
    let own = event.target() == target;
    let list = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
    match event {
        Event::Created(_) => Vec::new(),
        Event::StatusSet(e) => {
            let mut v: Vec<String> = list(&["status", "statusC"]);
            for (name, set) in [
                ("parkReason", e.park_reason.is_some()),
                ("notBefore", e.not_before.is_some()),
                ("waitingOn", e.waiting_on.is_some()),
            ] {
                if set {
                    v.push(name.into());
                }
            }
            v
        }
        Event::StageSet(_) => list(&["stage", "step", "workflow", "workflowDigest"]),
        Event::LayerCSet(e) => {
            let mut v: Vec<String> = list(&["statusC"]);
            if e.status_b.is_some() || e.status.is_some() {
                v.push("status".into());
            }
            v
        }
        Event::LinkAdded(e) | Event::LinkRemoved(e) => vec![e.relation.clone()],
        Event::GoalListSet(e) => {
            let mut v = Vec::new();
            for (name, set) in [
                ("goal", e.goal.is_some()),
                ("goalRank", e.goal_rank.is_some()),
                ("reviewed", e.reviewed.is_some()),
                ("active", e.active.is_some()),
            ] {
                if set {
                    v.push(name.to_string());
                }
            }
            v
        }
        Event::CeilingSet(_) => list(&["ceiling"]),
        Event::FactsSet(e) => {
            let mut v = Vec::new();
            for (name, set) in [
                ("title", e.title.is_some()),
                ("domain", e.domain.is_some()),
                ("workType", e.work_type.is_some()),
                ("priority", e.priority.is_some()),
                ("area", e.area.is_some()),
                ("parkReason", e.park_reason.is_some()),
                ("notBefore", e.not_before.is_some()),
                ("waitingOn", e.waiting_on.is_some()),
            ] {
                if set {
                    v.push(name.to_string());
                }
            }
            v
        }
        Event::Imported(e) => e.fields.keys().cloned().collect(),
        Event::ArtifactStatusSet(_) if own => list(&["status"]),
        Event::ArtifactStatusSet(_) => event
            .target()
            .strip_prefix(&format!("{target}#phase-"))
            .map(|id| vec![format!("{PHASE_PREFIX}{id}")])
            .unwrap_or_default(),
        Event::ArtifactClaimSet(_) | Event::ArtifactClaimReleased(_) if own => {
            list(&[holder, "host", "base"])
        }
        Event::ArtifactClaimSet(_) | Event::ArtifactClaimReleased(_) => Vec::new(),
    }
}

fn belongs(event: &Event, target: &str, scope: Scope) -> bool {
    event.target() == target
        || (scope == Scope::Plan && event.target().starts_with(&format!("{target}#phase-")))
}

fn refuse_by_hand(field: &str) -> Refusal {
    Refusal::new(code::HAND_WRITTEN_STAGE)
        .with("stage", field)
        .with("field", field)
}

/// The reason code of a field a file wrote in a shape the item cannot hold (a required fact dropped, a
/// priority outside the vocabulary, a value of the wrong type). The refusal contract has no code for it yet.
pub const INVALID_FIELD: &str = "invalid-field";

fn invalid(field: &str, reason: &str) -> Refusal {
    Refusal::new(INVALID_FIELD)
        .with("field", field)
        .with("reason", reason)
}

/// A file's value must be a value the item's field can hold.
fn check_shape(change: &Change) -> Result<(), Refusal> {
    let field = change.field.as_str();
    let now = change.now.as_ref();
    match field {
        "title" | "priority" | "area" => {
            let text = now.and_then(Field::text).map(str::trim);
            match text {
                None | Some("") => return Err(invalid(field, "required")),
                Some(p) if field == "priority" && !priorities().iter().any(|x| x == p) => {
                    return Err(invalid(field, "not-in-vocabulary"))
                }
                _ => {}
            }
        }
        "goalRank" if now.is_some_and(|f| !matches!(f, Field::Int(i) if *i >= 0)) => {
            return Err(invalid(field, "not-an-integer"))
        }
        "active" if now.is_some_and(|f| !matches!(f, Field::Bool(_))) => {
            return Err(invalid(field, "not-a-boolean"))
        }
        "source" | "dependsOn" if now.is_some_and(|f| !matches!(f, Field::List(_))) => {
            return Err(invalid(field, "not-a-list"))
        }
        _ => {}
    }
    Ok(())
}

/// The domain or workType the item has once the file's changes land: the file's value (the default when its
/// line is gone), else the item's own.
fn effective<'a>(item: &'a Item, changes: &'a [Change], field: &str) -> &'a str {
    match changes.iter().find(|c| c.field == field) {
        Some(c) => c
            .now
            .as_ref()
            .and_then(Field::text)
            .unwrap_or(if field == "domain" {
                DEFAULT_DOMAIN
            } else {
                DEFAULT_WORK_TYPE
            }),
        None if field == "domain" => &item.domain,
        None => &item.work_type,
    }
}

/// Targets a file adds to a link relation: those the item does not already link.
fn added_links(item: &Item, change: &Change) -> Vec<String> {
    let have: Vec<&String> = match change.field.as_str() {
        "dependsOn" => item.links.depends_on.iter().collect(),
        "parent" => item.links.parent.iter().collect(),
        "mergedInto" => item.links.merged_into.iter().collect(),
        _ => item.links.discovered_from.iter().collect(),
    };
    let now: Vec<String> = match change.now.as_ref() {
        Some(Field::List(l)) => l.clone(),
        Some(f) => f.text().map(str::to_string).into_iter().collect(),
        None => Vec::new(),
    };
    now.into_iter().filter(|t| !have.contains(&t)).collect()
}

/// The model check a changed field must pass; `Ok` when it has none.
fn check(
    view: &View,
    registry: &dyn Registry,
    target: &str,
    scope: Scope,
    changes: &[Change],
    change: &Change,
    ctx: &TransitionCtx<'_>,
) -> Result<(), Refusal> {
    let now = change.now.as_ref().and_then(Field::text);
    if DERIVED_KEYS.contains(&change.field.as_str()) && scope == Scope::Item {
        return Err(refuse_by_hand(&change.field));
    }
    if scope == Scope::Item {
        check_shape(change)?;
    }
    match (scope, change.field.as_str()) {
        (Scope::Item, "id" | "created" | "createdBy" | "workflow" | "workflowDigest") => {
            Err(refuse_by_hand(&change.field))
        }
        (Scope::Item, "status") => {
            // The file shows the layer-b name when the item has one; the table is over layer a.
            let item = &view.items[target];
            let to = now.unwrap_or("");
            let to = registry
                .domain(effective(item, changes, "domain"))
                .and_then(|spec| spec.a_of_b(to))
                .unwrap_or_else(|| to.to_string());
            if to == item.status {
                Ok(())
            } else {
                check_status_transition(&item.status, &to, ctx)
            }
        }
        (Scope::Item, "statusC") => {
            let Some(c) = now else { return Ok(()) };
            let item = &view.items[target];
            let domain = effective(item, changes, "domain");
            let spec = registry
                .domain(domain)
                .ok_or_else(|| Refusal::new(code::UNKNOWN_DOMAIN).with("domain", domain))?;
            let status = changes
                .iter()
                .find(|c| c.field == "status")
                .and_then(|c| c.now.as_ref().and_then(Field::text))
                .map_or_else(
                    || item.status.clone(),
                    |b| spec.a_of_b(b).unwrap_or_else(|| b.to_string()),
                );
            spec.check_layer_c(effective(item, changes, "workType"), c, &status)
        }
        (Scope::Item, "domain" | "workType") => {
            let item = &view.items[target];
            check_classification(
                registry,
                effective(item, changes, "domain"),
                effective(item, changes, "workType"),
                None,
            )
        }
        (Scope::Item, "dependsOn" | "parent" | "mergedInto" | "discoveredFrom") => {
            for link in added_links(&view.items[target], change) {
                check_link(view, target, &change.field, &link)?;
            }
            Ok(())
        }
        (Scope::Item, "ceiling") => now.map_or(Ok(()), check_ceiling),
        (Scope::Plan | Scope::Discussion, "status") => {
            check_artifact_status(view, target, now.unwrap_or(""), None, None)
        }
        (Scope::Plan, field) if field.starts_with(PHASE_PREFIX) => {
            let address = format!("{target}#phase-{}", &field[PHASE_PREFIX.len()..]);
            check_artifact_status(view, &address, now.unwrap_or(""), None, None)
        }
        (Scope::Plan | Scope::Discussion, _) => {
            // A claim fact (lead, planner, host, base) is written only on the claim path.
            check_claim_fact_path(target, now.unwrap_or(""), WritePath::Other)
        }
        _ => Ok(()),
    }
}

/// Sort each changed field into import, refuse or both-sides. `target` is an item id or a plan or discussion
/// address the view knows; `events_since_render` are the store's events after the render the diff starts from
/// (events about other targets are ignored). A field whose file value already equals the store's is an
/// import with nothing to do; a derived or door-owned field the file wrote, or one failing its model check
/// (`ctx` supplies the transition conditions, `registry` the domain's layers and work types), is refused; one
/// the store also changed is both-sides. An item's checks: the status moves layer a by the table (a layer-b
/// name in the file maps to its layer a first), `statusC` and `domain`/`workType` against the registry, each
/// added `dependsOn`, `parent`, `mergedInto` or `discoveredFrom` target through the link check (unknown item,
/// cycle), the ceiling, and the shape of each value ([`INVALID_FIELD`]).
pub fn classify(
    view: &View,
    registry: &dyn Registry,
    target: &str,
    changes: &[Change],
    events_since_render: &[Event],
    ctx: &TransitionCtx<'_>,
) -> Result<Vec<Classified>, Refusal> {
    let scope = scope_of_target(view, target)
        .ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", target))?;
    let store = match scope {
        Scope::Item => item_fields(&view.items[target]),
        _ => artifact_fields(view, target),
    };
    let store_changed: BTreeSet<String> = events_since_render
        .iter()
        .filter(|e| belongs(e, target, scope))
        .flat_map(|e| touched(e, target, scope))
        .collect();
    Ok(changes
        .iter()
        .map(|change| {
            let derived = scope == Scope::Item && DERIVED_KEYS.contains(&change.field.as_str());
            let verdict = if !derived && store.get(&change.field) == change.now.as_ref() {
                Verdict::Import
            } else if let Err(refusal) = check(view, registry, target, scope, changes, change, ctx)
            {
                Verdict::Refuse(refusal)
            } else if store_changed.contains(&change.field) {
                Verdict::BothSides
            } else {
                Verdict::Import
            };
            Classified {
                change: change.clone(),
                verdict,
            }
        })
        .collect())
}

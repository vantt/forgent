//! The two laws a workflow states about the head that runs it: whether it needs the owner, and what its branch may
//! land. Both are read from the definitions alone and name no persona; on any doubt they give the strict answer.

use std::collections::BTreeSet;

use serde_json::Value;

use super::compile::{rows, text};
use super::CatalogEntry;

/// The loosening of a persona that needed the owner and no longer does.
pub const APPROVER_LOST: &str = "approver-lost";
/// The land entry for the directory the head is bound to.
pub const OWN: &str = "own";
/// The land entry prefix for directories the branch makes under one directory.
pub const NEW_UNDER: &str = "new:";
/// The end states only the owner's approval may let a head set.
const END_STATES: [(&str, &str); 2] = [("discussion", "settled"), ("plan", "ready")];
/// The word of `acceptedBy` that names the owner.
const OWNER: &str = "owner";

/// Whether `acceptedBy` needs the owner: words joined by `and`, each a choice of words joined by `or`; some `and` part
/// is the owner alone. Text that does not parse this way needs the owner.
fn accepted_by_needs_owner(accepted_by: &str) -> bool {
    let words: Vec<&str> = accepted_by.split_whitespace().collect();
    let operator = |w: &str| w == "and" || w == "or";
    let name = |w: &str| {
        !operator(w)
            && w.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    let parses = words.len() % 2 == 1
        && words.iter().enumerate().all(|(i, w)| match i % 2 {
            0 => name(w),
            _ => operator(w),
        });
    !parses
        || words
            .split(|w| *w == "and")
            .any(|part| part.iter().all(|w| *w == OWNER || *w == "or"))
}

/// The persona that runs `workflow`, when it puts out an end state and its closing milestone needs the owner. Reads
/// a definition as written or normalized.
pub(super) fn owner_bound_runner(workflow: &Value) -> Option<&str> {
    let runner = &workflow["runner"];
    let persona = text(runner, "ref").trim();
    let ends = rows(workflow, "output")
        .iter()
        .any(|o| END_STATES.contains(&(text(o, "artifact").trim(), text(o, "status").trim())));
    if text(runner, "kind") != "role" || !ends {
        return None;
    }
    let milestones = rows(workflow, "milestones");
    rows(workflow, "closure")
        .iter()
        .any(|closing| {
            let closing = closing.as_str().unwrap_or_default().trim();
            milestones
                .iter()
                .find(|m| text(m, "id").trim() == closing)
                .is_none_or(|m| accepted_by_needs_owner(text(m, "acceptedBy")))
        })
        .then_some(persona)
}

fn any_refused(catalog: &[CatalogEntry]) -> bool {
    catalog.iter().any(|entry| entry.refusal.is_some())
}

/// The definitions of one form as `(id, definition)`.
pub(super) type Form<'a> = [(&'a str, &'a Value)];

fn form(catalog: &[CatalogEntry]) -> Vec<(&str, &Value)> {
    catalog
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.workflow))
        .collect()
}

/// Whether the form in force binds `persona`: the project's definitions, and each shipped one whose id the project
/// does not define.
fn bound_in_force(project: &Form, shipped: &Form, persona: &str) -> bool {
    let binds = |workflow: &Value| owner_bound_runner(workflow) == Some(persona);
    project.iter().any(|(_, workflow)| binds(workflow))
        || shipped
            .iter()
            .any(|(id, workflow)| binds(workflow) && !project.iter().any(|(own, _)| own == id))
}

/// `(id, persona)` of each shipped workflow whose approval the project's form takes away: the persona it binds is bound
/// nowhere in force, or the project's form of that workflow binds nobody. [`needs_owner`] is strict on each, and the
/// compile asks the owner about each.
pub(super) fn weakenings<'a>(project: &Form, shipped: &Form<'a>) -> Vec<(&'a str, &'a str)> {
    shipped
        .iter()
        .filter_map(|&(id, workflow)| {
            let persona = owner_bound_runner(workflow)?;
            let opened = project
                .iter()
                .any(|&(own, form)| own == id && owner_bound_runner(form).is_none());
            (opened || !bound_in_force(project, shipped, persona)).then_some((id, persona))
        })
        .collect()
}

/// Whether a head of `persona` needs the owner's approval to end its work: the form in force says so (`project`, and
/// the `shipped` form for every id the project does not define). A project form weaker than the shipped one is a
/// doubt, so every head needs the owner, unless `approved` holds the persona it took the approval from: the personas
/// whose recorded [`APPROVER_LOST`] loosening names a question the owner answered `Approve`. A definition that cannot
/// be used makes every head need the owner too.
pub fn needs_owner(
    project: &[CatalogEntry],
    shipped: &[CatalogEntry],
    persona: &str,
    approved: &BTreeSet<String>,
) -> bool {
    if any_refused(project) || any_refused(shipped) {
        return true;
    }
    let (project, shipped) = (form(project), form(shipped));
    bound_in_force(&project, &shipped, persona)
        || weakenings(&project, &shipped)
            .iter()
            .any(|(_, lost)| !approved.contains(*lost))
}

/// `(persona, question)` of each [`APPROVER_LOST`] loosening a compiled document records; the host asks whether the
/// owner answered each question `Approve`.
pub fn approver_lost_records(compiled: &Value) -> Vec<(String, String)> {
    compiled["loosened"]
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(_, list)| list.as_array().into_iter().flatten())
        .filter(|entry| text(entry, "change") == APPROVER_LOST)
        .map(|entry| {
            (
                text(entry, "activity").to_string(),
                text(entry, "question").to_string(),
            )
        })
        .collect()
}

/// What a head's branch may land.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LandScope {
    /// The directory the head is bound to.
    pub own: bool,
    /// The directories under which the branch may make new directories.
    pub new_under: BTreeSet<String>,
}

/// The land scope of `persona`: what the workflows it runs declare together, a workflow with no `land` declaring
/// [`OWN`]. No such workflow, or a definition that cannot be used, leaves [`OWN`] alone.
pub fn land_scope(catalog: &[CatalogEntry], persona: &str) -> LandScope {
    let own_only = LandScope {
        own: true,
        new_under: BTreeSet::new(),
    };
    let mut scope = LandScope::default();
    let mut runs = false;
    for entry in catalog {
        let runner = &entry.workflow["runner"];
        if text(runner, "kind") != "role" || text(runner, "ref") != persona {
            continue;
        }
        runs = true;
        let Some(declared) = entry.workflow["land"]["scope"].as_array() else {
            scope.own = true;
            continue;
        };
        for word in declared.iter().filter_map(Value::as_str) {
            if word == OWN {
                scope.own = true;
            } else if let Some(directory) = word.strip_prefix(NEW_UNDER) {
                scope.new_under.insert(directory.to_string());
            }
        }
    }
    if !runs || any_refused(catalog) {
        return own_only;
    }
    scope
}

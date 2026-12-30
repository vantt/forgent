//! The host side of the two laws a workflow states about the head that runs it (`fgos_workflow::definition::laws`):
//! whether it needs the owner, and what its branch may land. Both are read from the main checkout, never from the
//! branch being landed, and only from compiled files that are what their sources give. On any doubt the answer is the
//! strict one: the owner is needed, and a branch lands the head's own directory alone.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fgos_workflow::definition::compile::{
    read_compiled, source_units, verified_unit, CompiledFile,
};
use fgos_workflow::definition::laws::{self, LandScope};
use fgos_workflow::definition::{
    intent_for, route_table, workflow_catalog, CatalogEntry, ON_INTENT,
};

/// Whether every unit of `main` has the compiled file its source gives.
fn verified(main: &Path, payload: Option<&Path>) -> bool {
    let source_checkout = fgos_distribution::launcher::source_checkout(main);
    source_units(main)
        .iter()
        .all(|unit| verified_unit(main, payload, source_checkout, unit))
}

/// The definitions of one root alone; `None` when they cannot be read.
fn form(root: &Path) -> Option<Vec<CatalogEntry>> {
    workflow_catalog(None, root, None).ok()
}

/// The personas the units of `main` record as released from the owner, each by a question the owner answered
/// `Approve`.
fn approved(main: &Path) -> BTreeSet<String> {
    let records: Vec<(String, String)> = source_units(main)
        .iter()
        .filter_map(|unit| match read_compiled(&unit.dir) {
            CompiledFile::Compiled(doc) => Some(laws::approver_lost_records(&doc)),
            _ => None,
        })
        .flatten()
        .collect();
    if records.is_empty() {
        return BTreeSet::new();
    }
    let Ok(questions) = super::backlog_host::owner_questions(main) else {
        return BTreeSet::new();
    };
    records
        .into_iter()
        .filter(|(_, id)| {
            questions.questions().any(|q| {
                q.asked.id == *id
                    && q.state != fgos_questions::store::State::Cancelled
                    && super::backlog_host::approves(q)
            })
        })
        .map(|(persona, _)| persona)
        .collect()
}

/// Whether the head of `persona` needs the owner's approval to end its work in the project of `main`. A payload that
/// cannot be resolved, a catalog that cannot be read and a unit that is not verified are doubts, and a doubt needs
/// the owner, whatever the persona.
pub(super) fn needs_owner(
    main: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    persona: &str,
) -> bool {
    let Ok(payload) = payload_root() else {
        return true;
    };
    if !verified(main, Some(&payload)) {
        return true;
    }
    match (form(main), form(&payload)) {
        (Some(project), Some(shipped)) => {
            laws::needs_owner(&project, &shipped, persona, &approved(main))
        }
        _ => true,
    }
}

/// How a backlog row leads to the head of a persona: the intent words whose workflow that persona runs.
// The test crates that mount the backlog door include this file without the heads that ask.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RowOpening {
    words: BTreeSet<String>,
}

impl RowOpening {
    /// The one word that leads there; `None` when several do, so none can be recorded for the owner.
    #[allow(dead_code)]
    pub(super) fn word(&self) -> Option<&str> {
        match self.words.len() {
            1 => self.words.first().map(String::as_str),
            _ => None,
        }
    }
}

/// The route table of `domain` and the catalog it routes into: the project's definitions over the running payload's.
pub(super) fn domain_routes(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    domain: &str,
) -> Result<(serde_json::Value, Vec<CatalogEntry>), String> {
    let payload = payload_root().unwrap_or_else(|_| root.to_path_buf());
    let catalog = workflow_catalog(Some(root), &payload, None).map_err(|e| e.message)?;
    let dir = [root, payload.as_path()]
        .iter()
        .map(|r| r.join("domains").join(domain))
        .find(|d| d.join("registry.yaml").is_file())
        .ok_or_else(|| format!("{domain}-registry-missing"))?;
    let routes = route_table(&dir, &catalog).map_err(|e| e.message)?;
    Ok((routes, catalog))
}

/// Whether `workflow` is run by the head of `persona` and takes an open discussion.
fn takes_open_discussion(workflow: &serde_json::Value, persona: &str) -> bool {
    workflow["runner"]["kind"] == "role"
        && workflow["runner"]["ref"] == persona
        && workflow["input"]["artifact"] == "discussion"
        && workflow["input"]["status"] == "open"
}

/// Whether the head of `persona` shapes a discussion of `domain`: it runs a workflow of that domain that takes an open
/// one. A domain with no workflow that takes an open discussion, the empty one included, is shaped as the default
/// domain's. A payload or catalog that cannot be read answers no.
// The test crates that mount the backlog door include this file without the heads that ask.
#[allow(dead_code)]
pub(super) fn runs_open_discussion(
    main: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    persona: &str,
    domain: &str,
) -> bool {
    let Some(catalog) = payload_root()
        .ok()
        .and_then(|payload| workflow_catalog(Some(main), &payload, None).ok())
    else {
        return false;
    };
    let open_of = |domain: &str| {
        catalog
            .iter()
            .filter(|e| {
                e.refusal.is_none()
                    && e.source.owning_domain.as_deref() == Some(domain)
                    && e.workflow["input"]["artifact"] == "discussion"
                    && e.workflow["input"]["status"] == "open"
            })
            .collect::<Vec<_>>()
    };
    let mut shaped = open_of(domain);
    if shaped.is_empty() {
        shaped = open_of(fgos_work_item::render::DEFAULT_DOMAIN);
    }
    shaped
        .iter()
        .any(|e| takes_open_discussion(&e.workflow, persona))
}

/// Whether the head of `persona` opens on a backlog row whose discussion it makes itself: the route table's `onIntent`
/// sends a bare row (`item:init`) to a workflow `persona` runs, and that workflow takes an open discussion, which the
/// row does not have yet. With `row`, only the routes of that row's own domain and work type count, looked up as the
/// router looks them up; without it, those of any domain and work type. Any doubt answers `None`.
#[allow(dead_code)]
pub(super) fn row_opening(
    main: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    persona: &str,
    row: Option<&str>,
) -> Option<RowOpening> {
    let payload = payload_root().ok()?;
    if !verified(main, Some(&payload)) {
        return None;
    }
    let catalog = workflow_catalog(Some(main), &payload, None).ok()?;
    let opens = |id: &str, domain: &str| {
        catalog.iter().any(|entry| {
            entry.id == id
                && entry.refusal.is_none()
                && entry.source.owning_domain.as_deref() == Some(domain)
                && takes_open_discussion(&entry.workflow, persona)
        })
    };
    let routes_of = |domain: &str| {
        let dir = [main, payload.as_path()]
            .iter()
            .map(|root| root.join("domains").join(domain))
            .find(|dir| dir.join("registry.yaml").is_file())?;
        route_table(&dir, &catalog).ok()
    };
    let mut words = BTreeSet::new();
    let mut take = |domain: &str, rows: &serde_json::Value| {
        for (word, id) in rows.as_object().into_iter().flatten() {
            if id.as_str().is_some_and(|id| opens(id, domain)) {
                words.insert(word.clone());
            }
        }
    };
    match row {
        Some(row) => {
            let view = super::backlog_host::view(main, "row-opening").ok()?;
            let item = view.items.get(row)?;
            let domain = match item.domain.as_str() {
                "" => fgos_work_item::render::DEFAULT_DOMAIN,
                domain => domain,
            };
            let routes = routes_of(domain)?;
            if let Some(rows) = intent_for(&routes, &item.work_type, "item", "init") {
                take(domain, rows);
            }
        }
        None => {
            let domains: BTreeSet<&str> = catalog
                .iter()
                .filter_map(|entry| entry.source.owning_domain.as_deref())
                .collect();
            for domain in domains {
                let Some(routes) = routes_of(domain) else {
                    continue;
                };
                for rows in routes[ON_INTENT]
                    .as_object()
                    .into_iter()
                    .flat_map(|types| types.values())
                {
                    take(domain, &rows["item:init"]);
                }
            }
        }
    }
    (!words.is_empty()).then_some(RowOpening { words })
}

/// What the branch of the head of `persona` may land in the project of `main`: what the workflows in force declare,
/// and its own directory alone on any doubt.
// The test crates that mount the backlog door include this file without the relay that asks.
#[allow(dead_code)]
pub(super) fn land_scope(
    main: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    persona: &str,
) -> LandScope {
    let own_only = || LandScope {
        own: true,
        new_under: BTreeSet::new(),
    };
    let Ok(payload) = payload_root() else {
        return own_only();
    };
    if !verified(main, Some(&payload)) {
        return own_only();
    }
    match workflow_catalog(Some(main), &payload, None) {
        Ok(catalog) => laws::land_scope(&catalog, persona),
        Err(_) => own_only(),
    }
}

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
use fgos_workflow::definition::{workflow_catalog, CatalogEntry};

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

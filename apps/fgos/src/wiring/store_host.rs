//! What this program hands the store it opens: the declarations each owner keeps beside its component, and the one
//! command the installer runs after it activated this release.

#[path = "kept_rules.rs"]
pub mod kept_rules;

use fgos_git::{GitDriver, RepoHandle};
use fgos_store_core::{
    declaration::Declarations, error::Error, ports::ledger::Ledger, split::Split, state::Query,
};
use fgos_store_open::{
    convert, open_failure, store_status, CloneLedger, Conversion, Layout, OpenError, OpenStore,
    ResolveError, Setup, StoreForm, Writer,
};
use serde_json::json;
use std::path::Path;

/// The declaration documents, each kept by the component whose events it declares.
const DECLARATIONS: &[&str] = &[
    include_str!("../../../../packages/documentation/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/work-state/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/identity/contracts/identity-event-streams.v1.json"),
    include_str!("../../../../packages/choice/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/mailbox/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/supervision/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/component-authority/contracts/event-streams.v1.json"),
    fgos_fleet_coordination::record::DECLARATION,
    include_str!("../../../../packages/questions/contracts/question-event-streams.v1.json"),
    include_str!("../../../../packages/human-gate/contracts/human-gate-event-streams.v1.json"),
    include_str!("../../../../packages/work-item/contracts/work-item-event-streams.v1.json"),
];

pub fn setup() -> Result<Setup, Error> {
    let mut declarations = Declarations::new();
    for document in DECLARATIONS {
        declarations.add_document(document)?;
    }
    Ok(Setup {
        declarations,
        rules: kept_rules::rules()?,
        // Where the machine's bus says it takes items; what the store writes goes over the link while it does.
        link: fgos_process::facts::account_home().map(|home| {
            fgos_fgosd::files::Machine::of_home(&home)
                .lock_root()
                .join("message-bus-open.lock")
        }),
        ..Setup::default()
    })
}

/// Folds every kept state once, so the first command that reads one does not fold its whole ledger. A failure is
/// not the caller's: the state is folded by the first write of its ledger.
fn fold_kept_state(dir: &Path) {
    let Ok(Some(mut store)) = open_for_writing(dir, "fgos") else {
        return;
    };
    let none = Query {
        limit: Some(0),
        ..Query::default()
    };
    for rule in kept_rules::rules().into_iter().flatten() {
        if let Ok(mut ledger) = store.ledger(rule.ledger().as_str()) {
            if let Err(e) = ledger.select(rule.name(), &none) {
                eprintln!("store: {} is folded at its next write: {e}", rule.ledger());
            }
        }
    }
}

/// What a caller that keeps refs of its own beside the store needs of the clone a directory is in.
pub struct StoreClone {
    pub driver: GitDriver,
    pub repo: RepoHandle,
    pub layout: Layout,
    pub machine: String,
}

/// The clone `dir` is in, converted or not; `None` outside a repository.
pub fn clone_at(dir: &Path) -> Result<Option<StoreClone>, String> {
    let state = fgos_holder_lock::state_root().0;
    let failed = |e: ResolveError| format!("store-open-failed: {e:?}");
    let resolved = match fgos_store_open::resolve(dir, &state, dir, false) {
        Ok(resolved) => resolved,
        Err(ResolveError::NoRepository) => return Ok(None),
        Err(e) => return Err(failed(e)),
    };
    let layout = Layout::new(resolved.repo.common_dir()).map_err(|e| e.to_string())?;
    Ok(Some(StoreClone {
        driver: std::sync::Arc::into_inner(resolved.driver).expect("one holder of a fresh driver"),
        repo: std::sync::Arc::into_inner(resolved.repo).expect("one holder of a fresh handle"),
        layout,
        machine: resolved.machine,
    }))
}

/// One ledger of the clone `dir` is in, written as `writer`; `None` outside a repository.
pub fn ledger(dir: &Path, name: &str, writer: &str) -> Result<Option<CloneLedger>, Error> {
    CloneLedger::open(dir, None, setup, name, writer).map_err(open_failure)
}

/// Whether components write ledgers of their own (`store.splitLedgers`). Off until every machine that shares the
/// store reads them, so a config that cannot be read keeps the ledger older releases read.
fn moved(dir: &Path) -> bool {
    fgos_config::provider::effective_value(dir, "store.splitLedgers")
        .ok()
        .flatten()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// The ledger `new` of a component, read as one with `project`, where older releases wrote its events.
pub fn split_ledger(dir: &Path, new: &str, writer: &str) -> Result<Option<Split>, Error> {
    fgos_store_open::split_ledger(dir, None, setup, "project", new, writer, moved(dir))
        .map_err(open_failure)
}

/// The store of the clone `dir` is in, for a verb that reads it: nothing is written.
pub fn open_for_reading(dir: &Path) -> Result<Option<OpenStore>, OpenError> {
    fgos_store_open::open_for_reading(dir, setup()?)
}

/// The store of the clone `dir` is in, for a verb that writes it (a seal, a sync).
pub fn open_for_writing(dir: &Path, writer: &str) -> Result<Option<OpenStore>, OpenError> {
    fgos_store_open::open_for_writing(dir, setup()?, Writer::named(writer))
}

/// The exit status of a conversion the way back's hold marker stops. The installer keeps this release active on it,
/// because only this release can remove the marker.
const HELD: i32 = 3;

/// `fgos internal store convert`: the store of the clone of the working directory into the database. Exit 0 also
/// where there is nothing to convert.
pub fn convert_main(args: &[String]) -> i32 {
    if !args.is_empty() {
        eprintln!("usage: fgos internal store convert");
        return 2;
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(e) => {
            eprintln!("store convert: {e}");
            return 1;
        }
    };
    match convert(&cwd, None, &mut |_| ()) {
        Ok(done) => {
            if matches!(done, Conversion::Converted(_)) {
                fold_kept_state(&cwd);
            }
            println!("{}", answer(done));
            0
        }
        Err(e) => {
            eprintln!("{e}");
            let held = matches!(
                store_status(&cwd, None),
                Ok(Some(status)) if status.held && status.form == StoreForm::Files
            );
            if held {
                HELD
            } else {
                1
            }
        }
    }
}

fn answer(done: Conversion) -> serde_json::Value {
    match done {
        Conversion::Converted(made) => json!({
            "result": "converted",
            "cloneId": made.clone_id,
            "events": made.events,
            "skipped": made.skipped,
        }),
        Conversion::AlreadyConverted => json!({"result": "already-converted"}),
        Conversion::NothingToConvert => json!({"result": "nothing-to-convert"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declarations_of_every_component_load_together() {
        setup().unwrap();
    }
}

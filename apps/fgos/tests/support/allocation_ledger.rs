//! The allocation ledger of one test clone, read through the store's own door.

use std::path::Path;

use fgos_store_core::ports::ledger::Ledger;
use fgos_supervision::ledger::{Entry, Event, Filters, State};

/// What the store folds `project:allocation` with.
fn setup() -> Result<fgos_store_open::Setup, fgos_store_core::error::Error> {
    let mut declarations = fgos_store_core::declaration::Declarations::new();
    declarations.add_document(include_str!(
        "../../../../packages/supervision/contracts/event-streams.v1.json"
    ))?;
    Ok(fgos_store_open::Setup {
        declarations,
        rules: vec![Box::new(
            fgos_supervision::ledger_rule::AllocationRule::new()?,
        )],
        ..Default::default()
    })
}

/// The clone at `root` of the machine whose state root is `state`.
pub fn open(root: &Path, state: &Path) -> fgos_store_open::CloneLedger {
    fgos_store_open::CloneLedger::open(
        root,
        Some(state),
        setup,
        fgos_supervision::ledger::STREAM,
        "test",
    )
    .unwrap()
    .expect("a repository")
}

/// The same ledger opened without its fold rule, to store what the rule would refuse.
#[allow(dead_code)]
pub fn open_unfolded(root: &Path, state: &Path) -> fgos_store_open::CloneLedger {
    fn bare() -> Result<fgos_store_open::Setup, fgos_store_core::error::Error> {
        let mut given = setup()?;
        given.rules.clear();
        Ok(given)
    }
    fgos_store_open::CloneLedger::open(
        root,
        Some(state),
        bare,
        fgos_supervision::ledger::STREAM,
        "test",
    )
    .unwrap()
    .expect("a repository")
}

#[allow(dead_code)]
pub fn events(root: &Path, state: &Path) -> Vec<Event> {
    open(root, state)
        .read(&Default::default())
        .unwrap()
        .events
        .iter()
        .filter_map(|e| fgos_supervision::ledger_rule::event_of(e).unwrap())
        .collect()
}

/// The entries of the ledger, ended ones included.
pub fn entries(root: &Path, state: &Path) -> Vec<Entry> {
    let state = State::fold(&events(root, state));
    let claims = state
        .started()
        .into_iter()
        .filter_map(|e| Some((e.phase.artifact, e.claim?)))
        .collect();
    state
        .view(&Filters {
            seat_epoch: state.highest_seat_epoch(),
            claims: &claims,
            now: 0,
            keep_secs: u64::MAX,
        })
        .entries
}

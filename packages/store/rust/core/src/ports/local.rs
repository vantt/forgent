//! Local storage: the events and kept state of one store on this machine's disk.
//!
//! Events are addressed by writer key (`<clone>:<ledger>`) and number. An implementation may hold a number above a
//! gap; [`LocalStorage::held`] counts only the unbroken run from 1, a floor included.
use crate::{
    declaration::LedgerPolicy,
    envelope::Envelope,
    error::Error,
    floor::Floor,
    ledger::LedgerId,
    order::Positions,
    state::{Query, Row},
};
use serde_json::Value;

/// The kept state of one fold as it is on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    Absent,
    /// Damaged or half written; the store rebuilds it from the events.
    Damaged,
    Present {
        rule_version: u32,
        /// The highest number of each writer the rows include.
        covers: Positions,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct StateChange {
    pub ledger: LedgerId,
    pub fold: String,
    pub rule_version: u32,
    pub covers: Positions,
    /// Drop every row of this fold before `put`.
    pub reset: bool,
    pub put: Vec<Row>,
    pub remove: Vec<String>,
}

/// Everything one commit writes: all of it or none.
#[derive(Debug, Clone, Default)]
pub struct Group {
    /// The clone id, set by the first write of a store.
    pub clone_id: Option<String>,
    /// Events withdrawn, by writer key and number. Removed before `events` are written.
    pub remove: Vec<(String, u64)>,
    /// New events. One already held with the same hash is ignored; another hash at a held number refuses the whole
    /// group with `store-seq-conflict`.
    pub events: Vec<Envelope>,
    /// Events that lost a number to another hash, kept beside the ledger.
    pub set_aside: Vec<Envelope>,
    pub states: Vec<StateChange>,
    /// Replaces the ledger's floor and deletes the events it covers.
    pub floor: Option<Floor>,
    pub declarations: Vec<(LedgerId, LedgerPolicy)>,
    /// Small records of the store itself under its own names; `None` deletes one.
    pub notes: Vec<(String, Option<Value>)>,
}

/// The `(ts, clone, number)` an event of one ledger is ordered by.
pub type Stamped = (String, String, u64);

pub trait LocalStorage {
    /// The id of this clone; `None` before the first write.
    fn clone_id(&self) -> Result<Option<String>, Error>;
    /// Every ledger with an event or a floor.
    fn ledgers(&self) -> Result<Vec<LedgerId>, Error>;
    /// The highest number held without a gap, per writer of `ledger`; a writer with none is left out.
    fn held(&self, ledger: &LedgerId) -> Result<Positions, Error>;
    /// Every event of `ledger` above its floor, in no particular order.
    fn events(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error>;
    /// The unbroken run of `writer`'s events that starts at number `from`, ascending, at most `limit`; empty when
    /// `from` is not held.
    fn events_from(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error>;
    fn set_aside(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error>;
    /// The held events of `ledger` that are statements of the store itself ([`crate::lost::is_statement`]), found
    /// without reading the others.
    fn statements(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error>;
    /// The held events of `ledger` above `covers`, numbers above a gap too, found without reading the others.
    fn events_above(&self, ledger: &LedgerId, covers: &Positions) -> Result<Vec<Envelope>, Error>;
    /// The last in `(ts, clone, number)` order of the held events of `ledger` at or below `covers`.
    fn latest_within(
        &self,
        ledger: &LedgerId,
        covers: &Positions,
    ) -> Result<Option<Stamped>, Error>;
    fn kept(&self, ledger: &LedgerId, fold: &str) -> Result<Kept, Error>;
    fn row(&self, ledger: &LedgerId, fold: &str, key: &str) -> Result<Option<Row>, Error>;
    /// The rows [`Query::answer`] would give, read by the declared fields.
    fn rows(&self, ledger: &LedgerId, fold: &str, query: &Query) -> Result<Vec<Row>, Error>;
    fn floor(&self, ledger: &LedgerId) -> Result<Option<Floor>, Error>;
    /// The policy recorded for `ledger`.
    fn policy(&self, ledger: &LedgerId) -> Result<Option<LedgerPolicy>, Error>;
    fn note(&self, name: &str) -> Result<Option<Value>, Error>;
    /// Every note whose name starts with `prefix`, by name.
    fn notes(&self, prefix: &str) -> Result<Vec<(String, Value)>, Error>;
    /// One transaction, on disk before this returns.
    fn commit(&mut self, group: Group) -> Result<(), Error>;
}

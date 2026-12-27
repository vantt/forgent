//! The ledger port: what a component is handed. It appends events, reads them from a number, and asks its kept
//! state; it never opens a store, takes a lock or says where anything is kept.
use crate::{
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    order::{Position, Positions},
    state::{Query, Row},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct EventInput {
    pub event_type: String,
    pub schema_version: u64,
    pub payload: Value,
    pub ts: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ack {
    pub origin: String,
    pub stream: String,
    pub first_seq: u64,
    pub last_seq: u64,
    pub h: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Reading {
    /// In the order every clone gives them.
    pub events: Vec<Envelope>,
    /// Held back because something they were written after is not there.
    pub deferred: Vec<Envelope>,
    /// What the deferred events wait for.
    pub missing: BTreeSet<Position>,
    /// The position read up to, per writer; what a later [`Ledger::read`] or [`Ledger::append_after`] takes.
    pub positions: Positions,
}

#[derive(Debug)]
pub struct State {
    pub rows: Vec<Row>,
    /// The positions the rows include.
    pub covers: Positions,
    /// The rows could not be brought up to date: a newer rule wrote them, or no rule was given to this program.
    pub behind: bool,
    /// Events are held back because something they were written after is not here.
    pub incomplete: bool,
}

/// The answer of the check of a conditional write.
#[derive(Debug)]
pub enum Decision {
    Write(Vec<EventInput>),
    /// The condition no longer holds; the text says why.
    Changed(String),
}

#[derive(Debug)]
pub enum Written {
    Appended(Ack),
    Changed(String),
}

pub trait Ledger {
    fn id(&self) -> &LedgerId;
    /// Writes the events as one group; on disk when this returns.
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error>;
    /// Read-then-write. `read_to` is what the caller's read gave; under the short lock `check` is handed the events
    /// that came after it and answers what to write, or that its condition changed. There is nothing to retry.
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error>;
    /// The events above `after`, ordered, with what is missing.
    fn read(&self, after: &Positions) -> Result<Reading, Error>;
    /// The whole kept state of `fold`.
    fn state(&mut self, fold: &str) -> Result<State, Error> {
        self.select(fold, &Query::default())
    }
    /// One row by its key.
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error>;
    /// The rows a query on declared fields gives.
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error>;
}

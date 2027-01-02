//! The Store behind Identity's shared directory: the adapter of the
//! `EntryLog` port for stream `project:identity` of the clone a verb runs in.
//! The host opens the store (Identity cannot: the store depends on Identity) and hands it the declarations in
//! [`super::store_host`].

use fgos_identity::shared::{self, EntryLog, LogDoor, RawEvent};
use fgos_identity::text::{iso_utc, iso_utc_now};
use fgos_identity::Refusal;
use fgos_store_core::{
    envelope::Envelope,
    error::{Error as StoreError, ErrorCode},
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, State, Written},
    state::{Query, Row},
};
use fgos_store_open::{CloneLedger, SyncRequest};
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::store_host;

fn store_fault(reason: &'static str, error: impl std::fmt::Display) -> Refusal {
    Refusal {
        reason,
        detail: error.to_string(),
        candidates: Vec::new(),
    }
}

/// The reason of a failed store call: a clone that is not converted and a lock that was not obtained keep their own,
/// so a caller can tell the step that finishes, or wait and retry.
fn reason_of(error: &StoreError, other: &'static str) -> &'static str {
    match error.code {
        ErrorCode::StoreNotConverted => "store-not-converted",
        ErrorCode::StoreLockTimeout => "store-lock-timeout",
        _ => other,
    }
}

/// The remote the clone `dir` is in syncs its events with (`store.remote`).
pub fn events_remote(dir: &Path) -> Result<String, Refusal> {
    match fgos_config::provider::effective_value(dir, "store.remote")? {
        Some(value) => value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| store_fault("store-config", "store.remote is not text")),
        None => Ok("origin".to_owned()),
    }
}

/// One Store sync of the clone `dir` is in. An `opportunistic` one gives up when another process holds the
/// publication lock, else it waits for it. Whether it ran to its end: false for a directory in no repository and for
/// one given up.
pub fn sync_events(
    dir: &Path,
    remote: &str,
    no_push: bool,
    opportunistic: bool,
) -> Result<bool, String> {
    let Some(mut store) = store_host::open_for_writing(dir, "fgos").map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    store
        .sync(SyncRequest {
            remote,
            no_push,
            opportunistic,
        })
        .map(|synced| !synced.busy)
        .map_err(|e| e.to_string())
}

#[derive(Debug)]
pub struct StoreLogDoor;

/// One ledger of a clone's Store, opened for appends and reads.
pub struct StoreLog {
    ledger: RefCell<CloneLedger>,
    /// Where the log was opened: the project whose `store.remote` the write admission asks about.
    dir: PathBuf,
}

impl LogDoor for StoreLogDoor {
    fn open(&self, dir: &Path, writer: &str) -> Result<Option<Box<dyn EntryLog>>, Refusal> {
        self.open_stream(dir, writer, shared::STREAM)
    }
}

impl StoreLogDoor {
    /// The log of `stream` (a declared ledger id) of the clone `dir` is in, written as `writer`:
    /// the same admission and ordering Identity's directory uses, for another ledger.
    pub fn open_stream(
        &self,
        dir: &Path,
        writer: &str,
        stream: &str,
    ) -> Result<Option<Box<dyn EntryLog>>, Refusal> {
        Ok(self
            .open_store(dir, writer, stream)?
            .map(|log| Box::new(log) as Box<dyn EntryLog>))
    }

    /// [`StoreLogDoor::open_stream`] as the concrete log, whose whole envelopes a reader that needs
    /// positions (a cursor) and store timestamps can read.
    pub fn open_store(
        &self,
        dir: &Path,
        writer: &str,
        stream: &str,
    ) -> Result<Option<StoreLog>, Refusal> {
        let ledger = store_host::ledger(dir, stream, writer)
            .map_err(|e| store_fault(reason_of(&e, "store-open-failed"), e))?;
        Ok(ledger.map(|ledger| StoreLog {
            ledger: RefCell::new(ledger),
            dir: dir.to_owned(),
        }))
    }
}

impl StoreLog {
    /// Every envelope of this ledger the clone holds, in the store's order, and this store's own
    /// origin id (empty while the clone has no store yet). An incomplete history is refused.
    pub fn envelopes(&self) -> Result<(Vec<Envelope>, String), Refusal> {
        let fault = |e: StoreError| store_fault(reason_of(&e, "store-read-failed"), e);
        let ledger = self.ledger.borrow();
        let reading = ledger.read(&Positions::new()).map_err(fault)?;
        if !reading.deferred.is_empty() || !reading.missing.is_empty() {
            return Err(store_fault(
                "store-incomplete-history",
                "run `fgos store sync` and retry",
            ));
        }
        let origin = ledger.clone_id().map_err(fault)?.unwrap_or_default();
        Ok((reading.events, origin))
    }

    /// The kept rows of `fold` that answer `query`; `None` when a newer rule wrote them, so the caller folds the
    /// events itself. An incomplete history is refused, as [`Self::envelopes`] refuses it.
    pub fn kept(&self, fold: &str, query: &Query) -> Result<Option<State>, Refusal> {
        let state = self
            .ledger
            .borrow_mut()
            .select(fold, query)
            .map_err(|e| store_fault(reason_of(&e, "store-read-failed"), e))?;
        if state.incomplete {
            return Err(store_fault(
                "store-incomplete-history",
                "run `fgos store sync` and retry",
            ));
        }
        Ok((!state.behind).then_some(state))
    }

    /// The events of this ledger the consumer `name` has not taken yet, whatever order they arrived in and whether
    /// or not the history is whole, with whether it ever took one.
    pub fn untaken(&self, name: &str) -> Result<(Vec<Envelope>, bool), Refusal> {
        self.ledger
            .borrow()
            .untaken(name)
            .map_err(|e| store_fault(reason_of(&e, "store-read-failed"), e))
    }

    /// Records that the consumer `name` took `events`, after their effect is on disk.
    pub fn take(&self, name: &str, events: &[Envelope]) -> Result<(), Refusal> {
        self.ledger
            .borrow_mut()
            .take(name, events)
            .map_err(|e| store_fault(reason_of(&e, "store-append-failed"), e))
    }

    /// This store's own origin id; empty while the clone has no store yet.
    pub fn own_origin(&self) -> Result<String, Refusal> {
        Ok(self
            .ledger
            .borrow()
            .clone_id()
            .map_err(|e| store_fault(reason_of(&e, "store-read-failed"), e))?
            .unwrap_or_default())
    }

    /// The kept row of `fold` under `key`, of a fold that [`Self::kept`] found current.
    pub fn kept_row(&self, fold: &str, key: &str) -> Result<Option<Row>, Refusal> {
        self.ledger
            .borrow_mut()
            .get(fold, key)
            .map_err(|e| store_fault(reason_of(&e, "store-read-failed"), e))
    }

    /// How far [`Self::envelopes`] read, per writer: what a conditional write starts from.
    pub fn read_to(&self) -> Result<Positions, Refusal> {
        self.ledger
            .borrow()
            .read(&Positions::new())
            .map(|reading| reading.positions)
            .map_err(|e| store_fault(reason_of(&e, "store-read-failed"), e))
    }

    /// One event written only if `check`, handed what arrived after `read_to`, says so. Under the store's lock
    /// nothing else is read. `None` when the condition no longer held.
    pub fn append_after(
        &self,
        read_to: &Positions,
        event_type: &str,
        payload: Value,
        check: &mut dyn FnMut(&[Envelope]) -> bool,
    ) -> Result<Option<(String, u64)>, Refusal> {
        self.append_all_after(read_to, vec![(event_type.to_owned(), payload)], check)
    }

    /// [`Self::append_after`] for a list of `(type, payload)`: one commit of the store writes all of them or none.
    /// Answers the writer and the number of the last one.
    pub fn append_all_after(
        &self,
        read_to: &Positions,
        events: Vec<(String, Value)>,
        check: &mut dyn FnMut(&[Envelope]) -> bool,
    ) -> Result<Option<(String, u64)>, Refusal> {
        self.admit_write()?;
        let inputs: Vec<EventInput> = events
            .into_iter()
            .map(|(event_type, payload)| EventInput {
                event_type,
                schema_version: 1,
                payload,
                ts: iso_utc_now(),
            })
            .collect();
        let written = self
            .ledger
            .borrow_mut()
            .append_after(read_to, &mut |newer| {
                Ok(if check(newer) {
                    Decision::Write(inputs.clone())
                } else {
                    Decision::Changed("the record changed".to_owned())
                })
            })
            .map_err(|e| store_fault(reason_of(&e, "store-append-failed"), e))?;
        Ok(match written {
            Written::Appended(ack) => {
                Some((format!("{}:{}", ack.origin, ack.stream), ack.last_seq))
            }
            Written::Changed(_) => None,
        })
    }

    /// The write admission every writer of the Store passes before it appends: a clone whose
    /// pinned legacy ref or fetch mapping is missing is refused.
    fn admit_write(&self) -> Result<(), Refusal> {
        let remote = events_remote(&self.dir)?;
        fgos_store_open::admit_write(&self.dir, None, &remote)
            .map_err(|e| store_fault("store-write-refused", e))
    }
}

impl EntryLog for StoreLog {
    /// A lock not obtained in time is refused under the store's own code rather than as a generic append
    /// failure, before anything is appended, so a caller may wait and retry. The event says it was written after
    /// everything this clone holds of the ledger, so a later take orders after the entries it replaces.
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.admit_write()?;
        self.ledger
            .borrow_mut()
            .append(&[EventInput {
                event_type: event_type.to_owned(),
                schema_version: 1,
                payload,
                ts: iso_utc_now(),
            }])
            .map(drop)
            .map_err(|e| store_fault(reason_of(&e, "store-append-failed"), e))
    }

    fn read(&self) -> Result<(Vec<RawEvent>, Option<String>), Refusal> {
        let (envelopes, _) = self.envelopes()?;
        let events = envelopes
            .into_iter()
            .map(|event| RawEvent {
                event_type: event.event_type,
                payload: event.payload,
            })
            .collect();
        let fetched_at = self
            .ledger
            .borrow()
            .sync_record()
            .map_err(|e| store_fault("store-read-failed", e))?
            .last_fetch
            .filter(|fetch| fetch.error.is_none())
            .map(|fetch| iso_utc(fetch.time, 0));
        Ok((events, fetched_at))
    }
}

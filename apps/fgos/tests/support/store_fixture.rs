//! What a test writes to and reads from a scene's store, through the one door and with the declarations the host
//! hands it: the way another writer or reader on that machine would.
#![allow(dead_code)]

use fgos_store_core::{
    envelope::Envelope,
    order::Positions,
    ports::ledger::{EventInput, Ledger, Reading},
};
use fgos_store_open::{open_for_reading, open_for_writing, PeerSeen, Setup, SyncRequest, Writer};
use serde_json::Value;
use std::path::Path;

#[path = "../../src/wiring/store_host.rs"]
pub mod host;

fn setup(state: &Path) -> Setup {
    Setup {
        state_root: Some(state.to_owned()),
        link: None,
        ..host::setup().unwrap()
    }
}

/// Appends `events` (type and payload) to `ledger` as one batch, stamped now.
pub fn append(state: &Path, dir: &Path, ledger: &str, writer: &str, events: Vec<(&str, Value)>) {
    write(setup(state), dir, ledger, writer, events);
}

/// [`append`] by a program that hands what it writes to the bus holding `link`.
pub fn append_linked(
    state: &Path,
    dir: &Path,
    link: &Path,
    ledger: &str,
    writer: &str,
    events: Vec<(&str, Value)>,
) {
    let linked = Setup {
        link: Some(link.to_owned()),
        ..setup(state)
    };
    write(linked, dir, ledger, writer, events);
}

fn write(setup: Setup, dir: &Path, ledger: &str, writer: &str, events: Vec<(&str, Value)>) {
    let events: Vec<EventInput> = events
        .into_iter()
        .map(|(event_type, payload)| EventInput {
            event_type: event_type.to_owned(),
            schema_version: 1,
            payload,
            ts: fgos_identity::text::iso_utc_now(),
        })
        .collect();
    open_for_writing(dir, setup, Writer::named(writer))
        .unwrap()
        .expect("a repository")
        .ledger(ledger)
        .unwrap()
        .append(&events)
        .unwrap();
}

/// Every event of `ledger` the clone holds, in the store's order.
pub fn events(state: &Path, dir: &Path, ledger: &str) -> Vec<Envelope> {
    open_for_reading(dir, setup(state))
        .unwrap()
        .expect("a repository")
        .ledger(ledger)
        .unwrap()
        .read(&Positions::new())
        .unwrap()
        .events
}

/// What reading `ledger` gives, events held back included.
pub fn reading(state: &Path, dir: &Path, ledger: &str) -> Reading {
    open_for_reading(dir, setup(state))
        .unwrap()
        .expect("a repository")
        .ledger(ledger)
        .unwrap()
        .read(&Positions::new())
        .unwrap()
}

/// The other clones heard over the link, as of `now_ms`.
pub fn peers(state: &Path, dir: &Path, now_ms: u64) -> Vec<PeerSeen> {
    open_for_reading(dir, setup(state))
        .unwrap()
        .expect("a repository")
        .peers(now_ms)
        .unwrap()
}

/// The events of `ledger` the consumer `name` has not taken yet, and how many it has.
pub fn taken(state: &Path, dir: &Path, ledger: &str, name: &str) -> (Vec<Envelope>, usize) {
    let id = fgos_store_core::ledger::LedgerId::parse(ledger).unwrap();
    let left = open_for_reading(dir, setup(state))
        .unwrap()
        .expect("a repository")
        .untaken(name, &id)
        .unwrap();
    let taken = events(state, dir, ledger).len() - left.len();
    (left, taken)
}

/// The writer of this clone's own events.
pub fn clone_id(state: &Path, dir: &Path) -> String {
    open_for_reading(dir, setup(state))
        .unwrap()
        .expect("a repository")
        .clone_id()
        .unwrap()
        .expect("the clone has written")
}

/// One whole sync with `remote`, waiting for another publisher.
pub fn sync(state: &Path, dir: &Path, remote: &str) -> Result<(), fgos_store_core::error::Error> {
    open_for_writing(dir, setup(state), Writer::named("fixture"))
        .unwrap()
        .expect("a repository")
        .sync(SyncRequest {
            remote,
            no_push: false,
            opportunistic: false,
        })
        .map(drop)
}

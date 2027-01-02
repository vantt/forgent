//! The rules of exchange between clones, as pure functions: what to send and ask for, what to accept or set aside,
//! and how a clone id is closed. The messages those rules speak are [`crate::ports::peers::Message`].
//!
//! The rules work on a [`LedgerCopy`], one clone's copy of one ledger, and report what they did as a [`Change`] that
//! a caller commits in one transaction. Nothing here reads a clock or mints an id: both are handed in.
//!
//! - [`exchange`]: what one clone tells another and what it answers.
//! - [`intake`]: what is accepted, set aside, withdrawn or written again.
//! - [`closing`]: the statement that closes a clone id, or takes single events of it back.
//! - [`reading`]: the order of a copy and the events that count.
use crate::{
    declaration::EventType,
    envelope::Envelope,
    floor::Floor,
    ledger::{stream_key, writer_key, LedgerId},
};
use std::collections::{BTreeMap, BTreeSet};

pub mod closing;
pub mod exchange;
pub mod intake;
pub mod reading;

/// The event types the store itself writes, in its own `store` domain. Every [`crate::declaration::Declarations`]
/// holds them.
pub fn event_types() -> Vec<EventType> {
    vec![EventType {
        event_type: closing::WRITER_CLOSED.to_owned(),
        domain: "store".to_owned(),
        schema_version: 1,
        scope: None,
        seal_on_write: true,
    }]
}

/// One clone's copy of one ledger.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LedgerCopy {
    pub floor: Option<Floor>,
    /// Held events by writer key and number, above the floor.
    pub events: BTreeMap<(String, u64), Envelope>,
    /// Events whose number is held by another hash, by hash. Only ever added to.
    pub set_aside: BTreeMap<String, Envelope>,
}

impl LedgerCopy {
    /// The hash that stands for a number: of the held event, else of the floor.
    pub fn hash_at(&self, writer: &str, number: u64) -> Option<&str> {
        if let Some(event) = self.events.get(&(writer.to_owned(), number)) {
            return Some(&event.h);
        }
        let floor = self.floor.as_ref()?;
        floor.hashes.get(writer)?.get(&number).map(String::as_str)
    }
    /// Whether this copy already holds the event of `hash` at a number, as an event or in its floor's states.
    pub fn holds(&self, writer: &str, number: u64, hash: &str) -> bool {
        self.hash_at(writer, number)
            .is_some_and(|entry| crate::floor::stands_for(entry, hash))
    }
    pub fn covered(&self, writer: &str) -> u64 {
        self.floor
            .as_ref()
            .and_then(|floor| floor.covers.get(writer))
            .copied()
            .unwrap_or(0)
    }
    /// The number up to which the floor counts every event of `writer` and ignores one that still arrives.
    pub fn dropped(&self, writer: &str) -> u64 {
        self.floor.as_ref().map_or(0, |floor| floor.dropped(writer))
    }
    /// The highest number of `writer` held in any way, gaps or not.
    pub fn highest(&self, writer: &str) -> u64 {
        self.events
            .range((writer.to_owned(), 0)..=(writer.to_owned(), u64::MAX))
            .next_back()
            .map_or(0, |((_, number), _)| *number)
            .max(self.covered(writer))
    }
    pub fn writers(&self) -> BTreeSet<String> {
        self.events
            .keys()
            .map(|(writer, _)| writer.clone())
            .chain(self.floor.iter().flat_map(|f| f.covers.keys().cloned()))
            .collect()
    }
}

/// The ids this clone writes and has written under. Kept on the same disk as the copy.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct CloneIds {
    pub current: Option<String>,
    /// Ids this clone closed. It answers for what still turns up under them.
    pub former: BTreeSet<String>,
}

impl CloneIds {
    pub fn writer(&self, ledger: &LedgerId) -> Option<String> {
        Some(writer_key(self.current.as_deref()?, ledger.as_str()))
    }
}

/// What a rule did to a copy, in the terms of [`crate::ports::local::Group`]: `remove` first, then `events` and
/// `set_aside` are added and `floor` replaces the floor and deletes what it covers.
#[derive(Debug, Clone, Default)]
pub struct Change {
    pub remove: Vec<(String, u64)>,
    pub events: Vec<Envelope>,
    pub set_aside: Vec<Envelope>,
    pub floor: Option<Floor>,
    /// The clone id was changed to the one in the copy's [`CloneIds`].
    pub new_clone_id: bool,
}

impl Change {
    pub fn is_empty(&self) -> bool {
        self.remove.is_empty()
            && self.events.is_empty()
            && self.set_aside.is_empty()
            && self.floor.is_none()
            && !self.new_clone_id
    }

    pub(crate) fn remove(&mut self, copy: &mut LedgerCopy, position: (String, u64)) {
        if copy.events.remove(&position).is_some() {
            self.events
                .retain(|e| (stream_key(e), e.seq) != (position.0.clone(), position.1));
            self.remove.push(position);
        }
    }
    pub(crate) fn hold(&mut self, copy: &mut LedgerCopy, event: Envelope) {
        copy.events
            .insert((stream_key(&event), event.seq), event.clone());
        self.events.push(event);
    }
    pub(crate) fn set_aside(&mut self, copy: &mut LedgerCopy, event: Envelope) {
        if copy.set_aside.contains_key(&event.h) {
            return;
        }
        copy.set_aside.insert(event.h.clone(), event.clone());
        self.set_aside.push(event);
    }
    pub(crate) fn set_floor(&mut self, copy: &mut LedgerCopy, floor: Floor) {
        let covered: Vec<(String, u64)> = copy
            .events
            .keys()
            .filter(|(writer, number)| *number <= floor.covers.get(writer).copied().unwrap_or(0))
            .cloned()
            .collect();
        for position in covered {
            copy.events.remove(&position);
        }
        self.events
            .retain(|e| e.seq > floor.covers.get(&stream_key(e)).copied().unwrap_or(0));
        copy.floor = Some(floor.clone());
        self.floor = Some(floor);
    }
}

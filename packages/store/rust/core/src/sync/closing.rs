//! Closing a clone id. A clone that finds another copy of its own events (more than it wrote, or other ones) stops
//! using its id, writes what it holds from the place the copies part again under a new id, and says in the first
//! event there which hashes it withdrew. Only those hashes are dropped: a number above the highest known, or another
//! hash at a withdrawn number, is still taken. A closed id takes further closings and their lists add up.
//!
//! An event written again counts as the event it was first, so two clones that each wrote it again count it once.
use crate::{
    envelope::{Envelope, Scope},
    error::{invalid, Error},
    ledger::{stream_key, writer_key, LedgerId},
    lost::{Lost, WRITER_LOST},
    state::Row,
    sync::{exchange::reach, LedgerCopy},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const WRITER_CLOSED: &str = "store.writer-closed";
/// The floor state that keeps closings once their events are pruned. No component can declare this name.
pub const CLOSINGS_FOLD: &str = "store:closings";

/// Where an event that was written again came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Original {
    pub clone: String,
    pub seq: u64,
    pub hash: String,
}

/// An event written again, at its new place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rewritten {
    pub writer: String,
    pub seq: u64,
    pub original: Original,
}

/// The payload of a closing event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closing {
    /// The writer key that is closed.
    pub closes: String,
    /// The first number at which the copies part.
    pub fork: u64,
    /// The highest number any copy was known to hold.
    pub highest: u64,
    pub withdrawn: Vec<String>,
    pub rewritten: Vec<Rewritten>,
}

#[derive(Debug, Clone, Default)]
struct Closed {
    /// The ranges of numbers the closings name.
    ranges: Vec<(u64, u64)>,
}

/// Every closing a copy knows of, from its events, the set aside ones and its floor. It only grows.
#[derive(Debug, Clone, Default)]
pub struct Closings {
    stated: BTreeMap<String, Closing>,
    /// The declarations of lost writers, by their event hash.
    lost: BTreeMap<String, Lost>,
    closed: BTreeMap<String, Closed>,
    /// Each withdrawn hash and the event it was when first written.
    withdrawn: BTreeMap<String, String>,
    /// Where each first event was written again.
    places: BTreeMap<String, BTreeSet<(String, u64)>>,
    originals: BTreeMap<(String, u64), Original>,
}

impl Closings {
    pub fn of(copy: &LedgerCopy) -> Self {
        let mut closings = Self::default();
        for event in copy.events.values().chain(copy.set_aside.values()) {
            closings.add_event(event);
        }
        if let Some(floor) = &copy.floor {
            closings.add_floor(floor);
        }
        closings
    }

    pub fn add_event(&mut self, event: &Envelope) {
        if event.event_type == WRITER_CLOSED {
            if let Ok(closing) = serde_json::from_value(event.payload.clone()) {
                self.add(event.h.clone(), closing);
            }
        } else if event.event_type == WRITER_LOST {
            if let Ok(lost) = serde_json::from_value(event.payload.clone()) {
                self.lost.insert(event.h.clone(), lost);
            }
        }
    }

    /// The declarations of lost writers known here.
    pub fn declared_lost(&self) -> impl Iterator<Item = &Lost> {
        self.lost.values()
    }

    /// The runs of numbers that need not be waited for, by writer.
    pub fn waived_ranges(&self) -> impl Iterator<Item = (&str, u64, u64)> {
        let closed = self.closed.iter().flat_map(|(writer, closed)| {
            closed
                .ranges
                .iter()
                .map(|(from, to)| (writer.as_str(), *from, *to))
        });
        closed.chain(
            self.lost
                .values()
                .map(|l| (l.writer.as_str(), l.from, l.highest)),
        )
    }

    pub fn add_floor(&mut self, floor: &crate::floor::Floor) {
        for state in floor.states.iter().filter(|s| s.fold == CLOSINGS_FOLD) {
            for row in &state.rows {
                if let Ok(closing) = serde_json::from_value(row.value.clone()) {
                    self.add(row.key.clone(), closing);
                } else if let Ok(lost) = serde_json::from_value(row.value.clone()) {
                    self.lost.insert(row.key.clone(), lost);
                }
            }
        }
    }

    fn add(&mut self, hash: String, closing: Closing) {
        if self.stated.contains_key(&hash) {
            return;
        }
        self.closed
            .entry(closing.closes.clone())
            .or_default()
            .ranges
            .push((closing.fork, closing.highest));
        for (hash, item) in closing.withdrawn.iter().zip(&closing.rewritten) {
            self.withdrawn
                .insert(hash.clone(), item.original.hash.clone());
            self.places
                .entry(item.original.hash.clone())
                .or_default()
                .insert((item.writer.clone(), item.seq));
        }
        for item in &closing.rewritten {
            self.originals
                .insert((item.writer.clone(), item.seq), item.original.clone());
        }
        self.stated.insert(hash, closing);
    }

    pub fn rows(&self) -> Vec<Row> {
        let row = |hash: &String, value: serde_json::Result<serde_json::Value>| Row {
            key: hash.clone(),
            value: value.unwrap_or_default(),
            fields: BTreeMap::new(),
        };
        self.stated
            .iter()
            .map(|(hash, closing)| row(hash, serde_json::to_value(closing)))
            .chain(
                self.lost
                    .iter()
                    .map(|(hash, lost)| row(hash, serde_json::to_value(lost))),
            )
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.stated.is_empty() && self.lost.is_empty()
    }
    pub fn withdrawn(&self, hash: &str) -> bool {
        self.withdrawn.contains_key(hash)
    }
    /// Whether a withdrawn event may be dropped from `copy`: the same first event is held in order at another
    /// place. Until then it still counts, so nothing it finished opens again while the copy of it is on its way.
    pub fn retired(&self, copy: &LedgerCopy, hash: &str) -> bool {
        self.withdrawn
            .get(hash)
            .and_then(|first| self.places.get(first))
            .is_some_and(|places| {
                places.iter().any(|(writer, seq)| {
                    !copy.holds(writer, *seq, hash) && reach(copy, self, writer) >= *seq
                })
            })
    }
    /// Where the first event behind a withdrawn `hash` was written again, by writer and number.
    pub fn places_of_withdrawn(&self, hash: &str) -> impl Iterator<Item = &(String, u64)> {
        self.withdrawn
            .get(hash)
            .and_then(|first| self.places.get(first))
            .into_iter()
            .flatten()
    }
    /// Whether some event was written again as a number of `writer` above `above`.
    pub fn rewritten_above(&self, writer: &str, above: u64) -> bool {
        self.originals
            .range((writer.to_owned(), above.saturating_add(1))..=(writer.to_owned(), u64::MAX))
            .next()
            .is_some()
    }
    pub fn is_closed(&self, writer: &str) -> bool {
        self.closed.contains_key(writer)
    }
    /// The lowest fork and the highest number any closing of `writer` names.
    pub fn span(&self, writer: &str) -> Option<(u64, u64)> {
        let ranges = &self.closed.get(writer)?.ranges;
        Some((
            ranges.iter().map(|r| r.0).min()?,
            ranges.iter().map(|r| r.1).max()?,
        ))
    }
    /// Whether what was written after this number need not wait for it: a closing names it, or its writer is declared
    /// lost, so it may be that nobody holds it any more. A held event at the number is still waited for by the order.
    pub fn waives(&self, writer: &str, number: u64) -> bool {
        self.closed
            .get(writer)
            .is_some_and(|c| c.ranges.iter().any(|(a, b)| (*a..=*b).contains(&number)))
            || self
                .lost
                .values()
                .any(|l| l.writer == writer && (l.from..=l.highest).contains(&number))
    }
    pub fn writers(&self) -> impl Iterator<Item = &String> {
        self.closed.keys()
    }
    pub fn original(&self, writer: &str, number: u64) -> Option<&Original> {
        self.originals.get(&(writer.to_owned(), number))
    }
    /// What an event was when it was first written.
    pub fn original_of(&self, event: &Envelope) -> Original {
        self.original(&stream_key(event), event.seq)
            .cloned()
            .unwrap_or_else(|| Original {
                clone: event.origin.clone(),
                seq: event.seq,
                hash: event.h.clone(),
            })
    }
}

/// Who writes a closing, and when.
pub struct Author<'a> {
    /// The clone id it is written under.
    pub clone: &'a str,
    /// The name events carry in `src`.
    pub src: &'a str,
    pub ts: &'a str,
}

/// The events of one closing: the statement first, then `again` written under the author's id, in the order given.
/// `after` is the highest number the author has under that id in this ledger.
#[allow(clippy::too_many_arguments)]
pub fn write(
    author: &Author<'_>,
    ledger: &LedgerId,
    after: u64,
    closes: &str,
    fork: u64,
    highest: u64,
    again: &[Envelope],
    known: &Closings,
) -> Result<Vec<Envelope>, Error> {
    let own = writer_key(author.clone, ledger.as_str());
    let first = after + 1;
    let mut rewritten = Vec::with_capacity(again.len());
    let mut copies = Vec::with_capacity(again.len());
    for (index, event) in again.iter().enumerate() {
        let seq = first + 1 + index as u64;
        rewritten.push(Rewritten {
            writer: own.clone(),
            seq,
            original: known.original_of(event),
        });
        let mut copy = event.clone();
        copy.origin = author.clone.to_owned();
        copy.seq = seq;
        copy.seen.remove(&own);
        // What it followed on its old line, as far as that line is shared.
        let old = stream_key(event);
        let shared = event.seq.min(fork).saturating_sub(1);
        if shared > 0 {
            copy.seen.insert(old, shared);
        }
        copy.h = copy.compute_hash()?;
        copies.push(copy);
    }
    let closing = Closing {
        closes: closes.to_owned(),
        fork,
        highest,
        withdrawn: again.iter().map(|e| e.h.clone()).collect(),
        rewritten,
    };
    let mut statement = Envelope {
        v: 4,
        event_type: WRITER_CLOSED.to_owned(),
        scope: Scope::Project,
        origin: author.clone.to_owned(),
        stream: ledger.as_str().to_owned(),
        seq: first,
        seen: BTreeMap::new(),
        ts: author.ts.to_owned(),
        src: author.src.to_owned(),
        schema_version: 1,
        payload: serde_json::to_value(&closing).map_err(|e| invalid(e.to_string()))?,
        h: String::new(),
    };
    statement.h = statement.compute_hash()?;
    let mut events = vec![statement];
    events.append(&mut copies);
    Ok(events)
}

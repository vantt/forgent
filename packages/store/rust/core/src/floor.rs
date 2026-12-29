//! A floor: the point below which one clone has replaced a ledger's events by state. Every clone places its own and
//! asks nobody; two floors merge. Only a mergeable ledger has one: the same events give the same state in any order
//! and one applied twice changes nothing, so no covered event is ever needed again to fold another.
//!
//! "Latest" is ordered here too, by a step counter carried in the payload and never by the machine's clock alone.
use crate::{
    envelope::Envelope,
    error::Error,
    ledger::{stream_key, LedgerId},
    order::Positions,
    state::{FoldRule, Row, Rows},
    sync::{
        closing::{Closings, CLOSINGS_FOLD},
        reading::{self, Folded},
        LedgerCopy,
    },
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FloorState {
    pub fold: String,
    pub rule_version: u32,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Floor {
    pub ledger: LedgerId,
    /// The highest number of each writer the states include.
    pub covers: Positions,
    /// The hash of every number covered, by writer. A covered number without a hash was withdrawn; an event that
    /// still arrives for it is folded into the states. Where two floors held another event at one number, both are
    /// in the states and both hashes stand there, joined by `+`: no single event matches it, so a clone that has
    /// only one of them keeps asking until it has the states of both.
    #[serde(deserialize_with = "numbered")]
    pub hashes: BTreeMap<String, BTreeMap<u64, String>>,
    /// The states of the component's folds, and the closings of clone ids under [`CLOSINGS_FOLD`].
    pub states: Vec<FloorState>,
    /// The highest step counter seen below the floor.
    pub step: u64,
    /// By writer, the number up to which every event is counted and its hash given up: one that still arrives there
    /// is ignored. Only a window ledger's floor has any.
    #[serde(default, skip_serializing_if = "Positions::is_empty")]
    pub dropped: Positions,
}

impl Floor {
    pub fn dropped(&self, writer: &str) -> u64 {
        self.dropped.get(writer).copied().unwrap_or(0)
    }

    /// Gives up the hashes of each writer's unbroken run of them, and raises [`Self::dropped`] over it. A number
    /// covered without a hash was never folded here, so the run ends below it.
    pub(crate) fn drop_hashes(&mut self) {
        for (writer, high) in &self.covers {
            let mut upto = self.dropped(writer);
            if let Some(hashes) = self.hashes.get_mut(writer) {
                while upto < *high && hashes.contains_key(&(upto + 1)) {
                    upto += 1;
                }
                hashes.retain(|number, _| *number > upto);
            }
            if upto > 0 {
                self.dropped.insert(writer.clone(), upto);
            }
        }
        self.hashes.retain(|_, hashes| !hashes.is_empty());
    }
}

/// Reads the numbers back from the text keys of JSON. Inside a tagged message they arrive as text, which a number
/// key does not take by itself.
fn numbered<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, BTreeMap<u64, String>>, D::Error> {
    BTreeMap::<String, BTreeMap<String, String>>::deserialize(deserializer)?
        .into_iter()
        .map(|(writer, hashes)| {
            let hashes = hashes
                .into_iter()
                .map(|(n, hash)| Ok((n.parse().map_err(serde::de::Error::custom)?, hash)))
                .collect::<Result<_, D::Error>>()?;
            Ok((writer, hashes))
        })
        .collect()
}

const BOTH: char = '+';

/// Whether the states of a floor whose entry for a number is `entry` already hold the event of `hash`.
pub(crate) fn stands_for(entry: &str, hash: &str) -> bool {
    entry.split(BOTH).any(|held| held == hash)
}

fn join(a: &str, b: &str) -> String {
    let all: std::collections::BTreeSet<&str> = a.split(BOTH).chain(b.split(BOTH)).collect();
    all.into_iter().collect::<Vec<_>>().join(&BOTH.to_string())
}

/// A fold whose states merge: rows of one key from two clones combine to the same row in either order, and a row
/// combined with itself is unchanged.
pub trait MergeRule: FoldRule {
    fn merge(&self, ours: &mut Row, theirs: Row);
    /// What rows merged one by one do not yet say of each other.
    fn finish(&self, _rows: &mut BTreeMap<String, Row>) {}
    /// The rows of another rule version as this version keeps them; `None` when this rule cannot tell.
    fn convert(&self, _from_version: u32, _rows: &[Row]) -> Option<Vec<Row>> {
        None
    }
}

/// Where one write stands among all writes: the step counter, then the clone id, the number and the hash of the
/// event. The last two tie two copies of a disk that gave one number to two events.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Stamp {
    pub step: u64,
    pub clone: String,
    pub seq: u64,
    pub hash: String,
}

/// The step of an event; 0 when its payload carries none.
pub fn step_of(event: &Envelope) -> u64 {
    event
        .payload
        .get("step")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0)
}

pub fn stamp(event: &Envelope) -> Stamp {
    Stamp {
        step: step_of(event),
        clone: event.origin.clone(),
        seq: event.seq,
        hash: event.h.clone(),
    }
}

/// The step of the next write: the machine's clock in milliseconds, or one past the highest step seen when that is
/// later. A clock that runs ahead wins only until another clone has seen its step. It is never used as a time.
pub fn next_step(clock_ms: u64, highest_seen: u64) -> u64 {
    clock_ms.max(highest_seen.saturating_add(1))
}

/// The highest step seen in a clone's copy of a ledger, floor included.
pub fn highest_step(copy: &LedgerCopy) -> u64 {
    copy.events
        .values()
        .map(step_of)
        .chain(copy.floor.as_ref().map(|floor| floor.step))
        .max()
        .unwrap_or(0)
}

/// The floor's rows of every fold, ready to fold more events into.
pub(crate) fn rows_of(floor: Option<&Floor>, rules: &[&dyn MergeRule]) -> Result<Folded, Error> {
    let mut folded = Folded::default();
    for state in floor.into_iter().flat_map(|floor| &floor.states) {
        if state.fold == CLOSINGS_FOLD {
            continue;
        }
        let converted = match rules.iter().find(|r| r.name() == state.fold) {
            Some(rule) if rule.rule_version() != state.rule_version => Some(
                rule.convert(state.rule_version, &state.rows)
                    .ok_or_else(|| {
                        crate::error::invalid(format!(
                            "floor state {} was written by another rule version",
                            state.fold
                        ))
                    })?,
            ),
            _ => None,
        };
        let rows = folded.0.entry(state.fold.clone()).or_default();
        for row in converted.as_ref().unwrap_or(&state.rows) {
            rows.insert(row.key.clone(), row.clone());
        }
    }
    Ok(folded)
}

fn states_of(
    folded: Folded,
    rules: &[&dyn MergeRule],
    carried: Option<&Floor>,
    closings: &Closings,
) -> Vec<FloorState> {
    let mut states: Vec<FloorState> = folded
        .0
        .into_iter()
        .map(|(fold, rows)| FloorState {
            rule_version: rules
                .iter()
                .find(|r| r.name() == fold)
                .map(|r| r.rule_version())
                .or_else(|| {
                    carried?
                        .states
                        .iter()
                        .find(|s| s.fold == fold)
                        .map(|s| s.rule_version)
                })
                .unwrap_or(1),
            fold,
            rows: rows.into_values().collect(),
        })
        .collect();
    let rows = closings.rows();
    if !rows.is_empty() {
        states.push(FloorState {
            fold: CLOSINGS_FOLD.to_owned(),
            rule_version: 1,
            rows,
        });
    }
    states
}

/// The floor that covers the events of `copy` up to `upto`, on top of the floor it has. A writer is covered only as
/// far as its events are in order; what is deferred stays an event.
pub fn place(
    copy: &LedgerCopy,
    ledger: &LedgerId,
    upto: &Positions,
    rules: &[&dyn MergeRule],
) -> Result<Floor, Error> {
    let closings = Closings::of(copy);
    let read = reading::order_of(copy, &closings)?;
    let mut floor = copy.floor.clone().unwrap_or_else(|| Floor {
        ledger: ledger.clone(),
        covers: Positions::new(),
        hashes: BTreeMap::new(),
        states: Vec::new(),
        step: 0,
        dropped: Positions::new(),
    });
    let mut cut = floor.covers.clone();
    for (writer, limit) in upto {
        let mut high = cut.get(writer).copied().unwrap_or(0);
        while high < *limit {
            let next = (writer.clone(), high + 1);
            let waived = closings.waives(writer, high + 1) && !copy.events.contains_key(&next);
            if !waived && !read.events.iter().any(|e| is_at(e, &next)) {
                break;
            }
            high += 1;
        }
        // A number that is only waived is covered when a held event follows it, not for its own sake.
        while high > 0
            && !copy.events.contains_key(&(writer.clone(), high))
            && floor.covers.get(writer).copied().unwrap_or(0) < high
        {
            high -= 1;
        }
        if high > 0 {
            cut.insert(writer.clone(), high);
        }
    }
    let covered: Vec<&Envelope> = read
        .events
        .iter()
        .filter(|e| e.seq <= cut.get(&stream_key(e)).copied().unwrap_or(0))
        .collect();
    let mut folded = rows_of(copy.floor.as_ref(), rules)?;
    reading::fold_into(
        &mut folded,
        rules,
        &reading::counted(covered.iter().copied(), &closings),
    )?;
    for event in &covered {
        floor.step = floor.step.max(step_of(event));
        floor
            .hashes
            .entry(stream_key(event))
            .or_default()
            .insert(event.seq, event.h.clone());
    }
    floor.covers = cut;
    floor.states = states_of(folded, rules, copy.floor.as_ref(), &closings);
    Ok(floor)
}

fn is_at(event: &Envelope, position: &(String, u64)) -> bool {
    event.seq == position.1 && stream_key(event) == position.0
}

/// Takes the hashes a closing withdrew out of a floor. What the states hold of them stays: every withdrawn event is
/// written again and counts once, and the number stays covered so that nothing else folded here stops travelling.
pub fn withdraw(floor: &mut Floor, closings: &Closings) -> bool {
    let mut changed = false;
    for hashes in floor.hashes.values_mut() {
        hashes.retain(|_, entry| {
            let left: Vec<&str> = entry
                .split(BOTH)
                .filter(|hash| !closings.withdrawn(hash))
                .collect();
            let left = left.join(&BOTH.to_string());
            changed |= left != *entry;
            *entry = left;
            !entry.is_empty()
        });
    }
    changed
}

/// One floor out of two: the states merged row by row, the highest number of each writer, every hash. Where the two
/// hold another hash for one number both effects are already in the merged states, and both hashes stand for it.
pub fn merge(
    ours: Option<&Floor>,
    theirs: &Floor,
    rules: &[&dyn MergeRule],
    closings: &Closings,
) -> Result<Floor, Error> {
    let mut floor = ours.cloned().unwrap_or_else(|| Floor {
        ledger: theirs.ledger.clone(),
        covers: Positions::new(),
        hashes: BTreeMap::new(),
        states: Vec::new(),
        step: 0,
        dropped: Positions::new(),
    });
    let mut folded = rows_of(ours, rules)?;
    for (fold, rows) in rows_of(Some(theirs), rules)?.0 {
        let into = folded.0.entry(fold.clone()).or_default();
        let rule = rules.iter().find(|r| r.name() == fold);
        for (key, row) in rows {
            match (into.get_mut(&key), rule) {
                (Some(held), Some(rule)) => rule.merge(held, row),
                (Some(_), None) => (),
                (None, _) => {
                    into.insert(key, row);
                }
            }
        }
    }
    for rule in rules {
        if let Some(rows) = folded.0.get_mut(rule.name()) {
            rule.finish(rows);
        }
    }
    for (writer, high) in &theirs.covers {
        let covered = floor.covers.entry(writer.clone()).or_default();
        *covered = (*covered).max(*high);
    }
    for (writer, hashes) in &theirs.hashes {
        let into = floor.hashes.entry(writer.clone()).or_default();
        for (number, hash) in hashes {
            let held = into.entry(*number).or_insert_with(|| hash.clone());
            *held = join(held, hash);
        }
    }
    floor.step = floor.step.max(theirs.step);
    for (writer, upto) in &theirs.dropped {
        let dropped = floor.dropped.entry(writer.clone()).or_default();
        *dropped = (*dropped).max(*upto);
    }
    for (writer, upto) in &floor.dropped {
        if let Some(hashes) = floor.hashes.get_mut(writer) {
            hashes.retain(|number, _| number > upto);
        }
    }
    floor.hashes.retain(|_, hashes| !hashes.is_empty());
    floor.states = states_of(folded, rules, ours.or(Some(theirs)), closings);
    withdraw(&mut floor, closings);
    Ok(floor)
}

impl Rows for BTreeMap<String, Row> {
    fn get(&mut self, key: &str) -> Result<Option<Row>, Error> {
        Ok(BTreeMap::get(self, key).cloned())
    }
    fn put(&mut self, row: Row) {
        self.insert(row.key.clone(), row);
    }
    fn remove(&mut self, key: &str) {
        BTreeMap::remove(self, key);
    }
}

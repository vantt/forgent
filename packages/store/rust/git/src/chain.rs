//! The index of the verified commits behind one tip: what each is, which numbers it holds, and the few events whose
//! content is needed without reading it. The bodies of all other events stay in git and are read when asked for.
use crate::walk::{Identity, Verified, Walked};
use fgos_store_core::{
    envelope::{Envelope, Scope},
    ledger::stream_key,
    lost::WRITER_LOST,
    order::Positions,
    sync::closing::WRITER_CLOSED,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What the index keeps of one commit.
#[derive(Debug, Clone)]
pub(crate) struct Commit {
    pub parents: Vec<String>,
    pub sealed_by: String,
    pub scope: Scope,
    pub run: Option<(String, u64, u64)>,
}

/// The numbers of one writer.
#[derive(Debug, Default, Clone)]
struct Writer {
    /// Runs by first number and commit, to the last number.
    runs: BTreeMap<(u64, String), u64>,
    /// The held numbers as disjoint ranges, by first number.
    ranges: BTreeMap<u64, u64>,
    /// The most numbers one run holds, which bounds the search for the runs that hold a number.
    longest: u64,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Chain {
    commits: HashMap<String, Commit>,
    writers: BTreeMap<String, Writer>,
    /// The closings and declarations of lost writers, whole.
    special: BTreeMap<(String, u64), Envelope>,
    /// The latest event time.
    newest: String,
}

/// Adds `from..=to` to disjoint ranges, joining what touches.
pub(crate) fn join(ranges: &mut BTreeMap<u64, u64>, mut from: u64, mut to: u64) {
    if let Some((&start, &end)) = ranges.range(..=from).next_back() {
        if end.saturating_add(1) >= from {
            from = start;
            to = to.max(end);
        }
    }
    while let Some((&start, &end)) = ranges.range(from..=to.saturating_add(1)).next() {
        ranges.remove(&start);
        to = to.max(end);
    }
    ranges.insert(from, to);
}

impl Chain {
    pub fn add_commit(&mut self, oid: String, commit: Commit) {
        if let Some((writer, first, last)) = &commit.run {
            let held = self.writers.entry(writer.clone()).or_default();
            held.runs.insert((*first, oid.clone()), *last);
            held.longest = held.longest.max(last - first + 1);
            join(&mut held.ranges, *first, *last);
        }
        self.commits.insert(oid, commit);
    }

    pub fn add_special(&mut self, event: Envelope) {
        self.special.insert((stream_key(&event), event.seq), event);
    }

    pub fn note_time(&mut self, ts: &str) {
        if ts > self.newest.as_str() {
            self.newest = ts.into();
        }
    }

    /// Takes in what a walk verified.
    pub fn take(&mut self, walked: Walked) {
        for event in walked.events.into_values() {
            self.note_time(&event.ts);
            if is_special(&event) {
                self.add_special(event);
            }
        }
        for Verified {
            oid,
            parents,
            sealed_by,
            scope,
            run,
        } in walked.commits
        {
            self.add_commit(
                oid,
                Commit {
                    parents,
                    sealed_by,
                    scope,
                    run,
                },
            );
        }
    }

    pub fn commits(&self) -> &HashMap<String, Commit> {
        &self.commits
    }

    pub fn identity(&self, oid: &str) -> Option<Identity> {
        self.commits
            .get(oid)
            .map(|c| (c.sealed_by.clone(), c.scope))
    }

    pub fn special(&self) -> impl Iterator<Item = &Envelope> {
        self.special.values()
    }

    pub fn newest(&self) -> &str {
        &self.newest
    }

    pub fn writers(&self) -> impl Iterator<Item = &String> {
        self.writers.keys()
    }

    /// The highest number of `writer`, 0 when it has none.
    pub fn last(&self, writer: &str) -> u64 {
        self.writers
            .get(writer)
            .and_then(|w| w.ranges.values().next_back().copied())
            .unwrap_or(0)
    }

    /// The end of the held range that holds `number`.
    pub fn held_to(&self, writer: &str, number: u64) -> Option<u64> {
        let (_, &to) = self
            .writers
            .get(writer)?
            .ranges
            .range(..=number)
            .next_back()?;
        (to >= number).then_some(to)
    }

    pub fn ranges(&self, writer: &str) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.writers
            .get(writer)
            .into_iter()
            .flat_map(|w| w.ranges.iter().map(|(a, b)| (*a, *b)))
    }

    /// The commits whose run holds a number of `from..=to`.
    pub fn holding<'a>(
        &'a self,
        writer: &str,
        from: u64,
        to: u64,
    ) -> impl Iterator<Item = &'a str> {
        self.writers.get(writer).into_iter().flat_map(move |w| {
            let low = from.saturating_sub(w.longest.saturating_sub(1));
            w.runs
                .range((low, String::new())..)
                .take_while(move |((first, _), _)| *first <= to)
                .filter(move |(_, last)| **last >= from)
                .map(|((_, oid), _)| oid.as_str())
        })
    }

    /// The highest number of each writer behind `oid`, a commit of this index.
    pub fn highs_behind(&self, oid: &str, high: &mut Positions) {
        let mut seen = BTreeSet::new();
        let mut next = vec![oid];
        while let Some(oid) = next.pop() {
            let Some(commit) = self.commits.get(oid) else {
                continue;
            };
            if !seen.insert(oid) {
                continue;
            }
            if let Some((writer, _, last)) = &commit.run {
                let entry = high.entry(writer.clone()).or_default();
                *entry = (*entry).max(*last);
            }
            next.extend(commit.parents.iter().map(String::as_str));
        }
    }

    /// The highest number of each writer.
    pub fn highs(&self) -> Positions {
        self.writers
            .keys()
            .map(|writer| (writer.clone(), self.last(writer)))
            .collect()
    }
}

pub(crate) fn is_special(event: &Envelope) -> bool {
    event.event_type == WRITER_LOST || event.event_type == WRITER_CLOSED
}

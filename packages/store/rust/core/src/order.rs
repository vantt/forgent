//! Causal closure and deterministic Kahn ordering. No I/O.
//!
//! [`order`] is the whole rule for the events of a ledger. The parts it is made of are public for a caller that has
//! to keep some events together as one block.
use crate::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::stream_key,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The highest number covered per writer, keyed as `<clone>:<ledger>`.
pub type Positions = BTreeMap<String, u64>;
/// One event position: writer key and number.
pub type Position = (String, u64);
type Key = (String, String, String, u64);

fn key(e: &Envelope) -> Key {
    (e.ts.clone(), e.origin.clone(), e.stream.clone(), e.seq)
}

#[derive(Debug, Default)]
pub struct Ordered {
    pub events: Vec<Envelope>,
    /// Held back because something they were written after is not there.
    pub deferred: Vec<Envelope>,
    /// The positions the deferred events wait for.
    pub missing: BTreeSet<Position>,
    /// Pairs of hashes whose writers did not see each other.
    pub concurrent: Vec<(String, String)>,
}

/// Events that are emitted together, in this order.
#[derive(Debug, Clone, Default)]
pub struct Block {
    /// Indices into the events given to [`sort_blocks`].
    pub members: Vec<usize>,
    /// Further positions that must be there before the block is emitted.
    pub requires: Vec<Position>,
}

#[derive(Debug, Default)]
pub struct Sorted {
    pub ready: Vec<usize>,
    pub deferred: Vec<usize>,
    pub missing: BTreeSet<Position>,
}

impl Sorted {
    /// The answer, every event moved into it. The blocks partition the events, so each is taken once.
    pub fn take(self, events: Vec<Envelope>) -> Ordered {
        let mut slots: Vec<Option<Envelope>> = events.into_iter().map(Some).collect();
        let mut take = |i: &usize| slots[*i].take().expect("an event is in one block");
        Ordered {
            events: self.ready.iter().map(&mut take).collect(),
            deferred: self.deferred.iter().map(&mut take).collect(),
            missing: self.missing,
            concurrent: Vec::new(),
        }
    }
}

/// The order of `input` above `base`, trusted coverage that was already emitted.
pub fn order(input: &[Envelope], base: &Positions) -> Result<Ordered, Error> {
    let events = dedupe(input.to_vec(), base, |_| false)?;
    let blocks = singles(events.len());
    let mut result = sort_blocks(&events, &blocks, base)?.take(events);
    result.concurrent = concurrent_pairs(&result.events);
    Ok(result)
}

pub fn singles(count: usize) -> Vec<Block> {
    (0..count)
        .map(|i| Block {
            members: vec![i],
            requires: Vec::new(),
        })
        .collect()
}

/// Validates every event `verified` does not vouch for, keeps one per position and drops what `base` covers.
pub fn dedupe(
    input: Vec<Envelope>,
    base: &Positions,
    verified: impl Fn(&Envelope) -> bool,
) -> Result<Vec<Envelope>, Error> {
    let mut unique = BTreeMap::new();
    for e in input {
        if !verified(&e) {
            e.validate()?;
        }
        let pos = (stream_key(&e), e.seq);
        let h = e.h.clone();
        if let Some(old) = unique.insert(pos, e) {
            if old.h != h {
                return Err(Error::new(
                    ErrorCode::StoreSeqConflict,
                    "two hashes at one stream position",
                ));
            }
        }
    }
    Ok(unique
        .into_values()
        .filter(|e| e.seq > *base.get(&stream_key(e)).unwrap_or(&0))
        .collect())
}

fn dependencies(e: &Envelope) -> Vec<Position> {
    let mut out: Vec<_> = e.seen.iter().map(|(s, n)| (s.clone(), *n)).collect();
    if e.seq > 1 {
        out.push((stream_key(e), e.seq - 1));
    }
    out
}

/// Kahn's order over blocks: a block waits for every block that holds something one of its events was written after,
/// and among the ready ones the smallest `(ts, clone, ledger, number)` goes first.
pub fn sort_blocks(
    events: &[Envelope],
    blocks: &[Block],
    base: &Positions,
) -> Result<Sorted, Error> {
    let positions: BTreeMap<_, _> = events
        .iter()
        .enumerate()
        .map(|(i, e)| ((stream_key(e), e.seq), i))
        .collect();
    let owners: BTreeMap<_, _> = blocks
        .iter()
        .enumerate()
        .flat_map(|(n, b)| b.members.iter().map(move |i| (*i, n)))
        .collect();
    let mut deps = vec![BTreeSet::new(); blocks.len()];
    let mut next = vec![BTreeSet::new(); blocks.len()];
    let mut missing = BTreeSet::new();
    let mut deferred = BTreeSet::new();
    let covered = |p: &Position| p.1 <= base.get(&p.0).copied().unwrap_or(0);
    for (n, block) in blocks.iter().enumerate() {
        for i in &block.members {
            for p in dependencies(&events[*i]) {
                if covered(&p) {
                    continue;
                }
                match positions.get(&p).and_then(|i| owners.get(i)) {
                    Some(&other) if other != n => {
                        deps[n].insert(other);
                        next[other].insert(n);
                    }
                    Some(_) => (),
                    None => {
                        missing.insert(p);
                        deferred.insert(n);
                    }
                }
            }
        }
        for p in &block.requires {
            if !covered(p) && !positions.contains_key(p) {
                missing.insert(p.clone());
                deferred.insert(n);
            }
        }
    }
    let mut queue: VecDeque<_> = deferred.iter().copied().collect();
    while let Some(n) = queue.pop_front() {
        for &child in &next[n] {
            if deferred.insert(child) {
                queue.push_back(child);
            }
        }
    }
    let mut degree: Vec<_> = deps.iter().map(BTreeSet::len).collect();
    let mut ready = BTreeSet::new();
    for (n, b) in blocks.iter().enumerate() {
        if degree[n] == 0 {
            ready.insert((key(&events[b.members[0]]), n));
        }
    }
    let mut result = Sorted {
        missing,
        ..Sorted::default()
    };
    let mut visited = 0;
    while let Some((_, n)) = ready.pop_first() {
        visited += 1;
        if deferred.contains(&n) {
            result.deferred.extend(&blocks[n].members);
        } else {
            result.ready.extend(&blocks[n].members);
        }
        for &child in &next[n] {
            degree[child] -= 1;
            if degree[child] == 0 {
                ready.insert((key(&events[blocks[child].members[0]]), child));
            }
        }
    }
    if visited != blocks.len() {
        return Err(Error::new(
            ErrorCode::StoreOrderCycle,
            "causal graph contains a cycle",
        ));
    }
    Ok(result)
}

/// The pairs of an ordered list that did not see each other. Quadratic in the events, so only for a caller that
/// reads them.
pub fn concurrent_pairs(ordered: &[Envelope]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut prior: BTreeMap<String, BTreeMap<u64, &Envelope>> = BTreeMap::new();
    for b in ordered {
        let own = stream_key(b);
        for (stream, events) in prior.iter().filter(|(s, _)| **s != own) {
            let through = b.seen.get(stream).copied().unwrap_or(0);
            for a in events
                .range((
                    std::ops::Bound::Excluded(through),
                    std::ops::Bound::Unbounded,
                ))
                .map(|(_, e)| e)
            {
                if a.seen.get(&own).copied().unwrap_or(0) < b.seq {
                    pairs.push((a.h.clone(), b.h.clone()));
                }
            }
        }
        prior.entry(own).or_default().insert(b.seq, b);
    }
    pairs
}

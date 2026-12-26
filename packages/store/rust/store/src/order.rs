//! Placement of branch events behind their promote, on top of the core's causal ordering. No I/O.
use crate::{
    append::Positions,
    envelope::{Envelope, Scope},
    errors::{invalid, Error},
};
pub use fgos_store_core::ledger::stream_key;
pub use fgos_store_core::order::Ordered;
use fgos_store_core::order::{concurrent_pairs, dedupe, singles, sort_blocks, Block};
use std::collections::{BTreeMap, BTreeSet};
/// Opaque proof of envelope validation, owned by a consumer's retained view.
/// Contains no Git observations; every read still observes refs and HEAD anew.
#[derive(Debug)]
pub struct VerifiedView {
    pub(crate) events: Vec<Envelope>,
}
/// `base` is trusted previously emitted coverage. Project placement contracts
/// promoted events into their promote node; other branch events stay hidden.
pub fn order(input: &[Envelope], base: &Positions, project: bool) -> Result<Ordered, Error> {
    order_retained(input.to_vec(), base, project, None, true)
}
/// Orders `input`, which it takes by value: every event is moved into the answer, never copied.
pub(crate) fn order_retained(
    input: Vec<Envelope>,
    base: &Positions,
    project: bool,
    view: Option<&VerifiedView>,
    concurrent_pairs_wanted: bool,
) -> Result<Ordered, Error> {
    let verified: BTreeMap<_, _> = view
        .into_iter()
        .flat_map(|v| &v.events)
        .map(|e| (e.h.as_str(), e))
        .collect();
    let events = dedupe(input, base, |e| {
        verified.get(e.h.as_str()).copied() == Some(e)
    })?;
    let mut claims: BTreeMap<(String, String), u64> = BTreeMap::new();
    if project {
        for e in &events {
            if e.event_type == "store.promote" {
                if let (Some(s), Some(n)) = (
                    e.payload["stream"].as_str(),
                    e.payload["throughSeq"].as_u64(),
                ) {
                    claims
                        .entry((e.origin.clone(), s.into()))
                        .and_modify(|high| *high = (*high).max(n))
                        .or_insert(n);
                }
            }
        }
    }
    let events: Vec<_> = events
        .into_iter()
        .filter(|e| {
            !project
                || e.scope == Scope::Project
                || claims
                    .get(&(e.origin.clone(), e.stream.clone()))
                    .is_some_and(|n| e.seq <= *n)
        })
        .collect();
    // Without a promote every retained event is project scoped and its own
    // block, so the order of the singles is the answer: it is sorted once.
    let promoted = project && events.iter().any(|e| e.event_type == "store.promote");
    let blocks = if promoted {
        promote_blocks(&events, base)?
    } else {
        singles(events.len())
    };
    let mut result = sort_blocks(&events, &blocks, base)?.take(events);
    // The pair list is quadratic in the events; a caller that never reads it
    // (store status) asks for none and `concurrent` stays empty.
    if concurrent_pairs_wanted {
        result.concurrent = concurrent_pairs(&result.events);
    }
    Ok(result)
}
/// A promote and the branch events it brings in are one block; it waits for
/// every named branch position.
fn promote_blocks(events: &[Envelope], base: &Positions) -> Result<Vec<Block>, Error> {
    // A promote must wait for all named branch positions, even if the missing
    // tail has no event from which to infer a predecessor.
    let requires = |e: &Envelope| -> Vec<(String, u64)> {
        match (
            e.event_type == "store.promote",
            e.payload["stream"].as_str(),
            e.payload["throughSeq"].as_u64(),
        ) {
            (true, Some(s), Some(seq)) => vec![(format!("{}:{s}", e.origin), seq)],
            _ => Vec::new(),
        }
    };
    // First obtain a causal ordering of promote claims, independent of input
    // enumeration, before assigning each branch position to its first claim.
    let mut singles = singles(events.len());
    for block in &mut singles {
        block.requires = requires(&events[block.members[0]]);
    }
    let preliminary = sort_blocks(events, &singles, base)?;
    let mut blocks = Vec::new();
    let mut assigned = BTreeSet::new();
    for &i in preliminary.ready.iter().chain(&preliminary.deferred) {
        let e = &events[i];
        if e.event_type != "store.promote" {
            continue;
        }
        if e.scope != Scope::Project {
            return Err(invalid("promote must be project scoped"));
        }
        let stream = e.payload["stream"]
            .as_str()
            .ok_or_else(|| invalid("promote stream missing"))?;
        if !stream.starts_with("branch:") || crate::layout::StreamId::parse(stream).is_err() {
            return Err(invalid("promote requires branch stream"));
        }
        let through = e.payload["throughSeq"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("invalid promote sequence"))?;
        if !e.payload["tip"]
            .as_str()
            .is_some_and(crate::validation::valid_object_id)
        {
            return Err(invalid("invalid promote tip"));
        }
        let mut members: Vec<_> = events
            .iter()
            .enumerate()
            .filter(|(j, b)| {
                b.origin == e.origin
                    && b.stream == stream
                    && b.seq <= through
                    && !assigned.contains(j)
            })
            .map(|(j, _)| j)
            .collect();
        members.sort_by_key(|j| events[*j].seq);
        let mut block = vec![i];
        block.extend(members);
        assigned.extend(block.iter().copied());
        blocks.push(Block {
            members: block,
            requires: requires(e),
        });
    }
    for (i, e) in events.iter().enumerate() {
        if e.scope == Scope::Project && !assigned.contains(&i) {
            blocks.push(Block {
                members: vec![i],
                requires: requires(e),
            });
        }
    }
    Ok(blocks)
}

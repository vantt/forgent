//! The order of a copy, and the events that count in it.
use crate::{
    envelope::Envelope,
    error::Error,
    floor::{self, MergeRule},
    ledger::{stream_key, writer_key},
    order::{singles, sort_blocks, Ordered, Positions},
    state::Row,
    sync::{
        closing::{Closings, WRITER_CLOSED},
        LedgerCopy,
    },
};
use std::collections::{BTreeMap, BTreeSet};

/// The rows of every fold of a ledger, by fold name and key.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Folded(pub BTreeMap<String, BTreeMap<String, Row>>);

/// The order of the copy's events above its floor. Nothing waits for a number a closing waives and nobody here
/// holds; every other absent number defers what was written after it and is named in `missing`. A position in
/// another ledger is not judged here: it counts as there.
pub fn order_of(copy: &LedgerCopy, closings: &Closings) -> Result<Ordered, Error> {
    let events = live(copy, closings);
    let mut base = copy
        .floor
        .as_ref()
        .map(|floor| floor.covers.clone())
        .unwrap_or_default();
    for event in &events {
        for (writer, number) in &event.seen {
            if writer.split_once(':').map(|(_, l)| l) != Some(event.stream.as_str()) {
                let covered = base.entry(writer.clone()).or_default();
                *covered = (*covered).max(*number);
            }
        }
    }
    order_above(events, closings, base)
}

/// The copy's events that still count at their place: a withdrawn one is left out once its rewrite is here.
pub fn live(copy: &LedgerCopy, closings: &Closings) -> Vec<Envelope> {
    copy.events
        .values()
        .filter(|e| !closings.retired(copy, &e.h))
        .cloned()
        .collect()
}

/// [`order_of`] over `events` with the positions taken as held given by the caller.
pub fn order_above(
    mut events: Vec<Envelope>,
    closings: &Closings,
    base: Positions,
) -> Result<Ordered, Error> {
    let real = events.len();
    // A waived number stands in the order as an empty place that follows the one before it.
    let present: BTreeSet<(String, u64)> = events.iter().map(|e| (stream_key(e), e.seq)).collect();
    let empty: Vec<(String, u64)> = closings
        .writers()
        .filter_map(|w| Some((w, closings.span(w)?)))
        .flat_map(|(w, (fork, highest))| (fork..=highest).map(move |n| (w.clone(), n)))
        .filter(|(w, n)| {
            closings.waives(w, *n)
                && *n > base.get(w).copied().unwrap_or(0)
                && !present.contains(&(w.clone(), *n))
        })
        .collect();
    if let Some(first) = events.first().cloned() {
        for (writer, number) in empty {
            if let Some((origin, stream)) = writer.split_once(':') {
                if stream == first.stream {
                    let mut place = first.clone();
                    place.origin = origin.to_owned();
                    place.seq = number;
                    place.seen.clear();
                    place.ts.clear();
                    place.h.clear();
                    events.push(place);
                }
            }
        }
    }
    let places: BTreeSet<(String, u64)> = events[real..]
        .iter()
        .map(|e| (writer_key(&e.origin, &e.stream), e.seq))
        .collect();
    let blocks = singles(events.len());
    let mut ordered = sort_blocks(&events, &blocks, &base)?.take(events);
    let is_real = |e: &Envelope| !places.contains(&(stream_key(e), e.seq));
    ordered.events.retain(is_real);
    ordered.deferred.retain(is_real);
    Ok(ordered)
}

/// The events a fold is given: the store's own left out, one written again shown as it was first and given once.
pub fn counted<'a>(
    ordered: impl IntoIterator<Item = &'a Envelope>,
    closings: &Closings,
) -> Vec<Envelope> {
    let mut seen = BTreeSet::new();
    let mut counted = Vec::new();
    for event in ordered {
        if event.event_type == WRITER_CLOSED {
            continue;
        }
        let original = closings.original_of(event);
        if seen.insert(original.hash.clone()) {
            let mut event = event.clone();
            event.origin = original.clone;
            event.seq = original.seq;
            event.h = original.hash;
            counted.push(event);
        }
    }
    counted
}

pub fn fold_into(
    folded: &mut Folded,
    rules: &[&dyn MergeRule],
    events: &[Envelope],
) -> Result<(), Error> {
    for rule in rules {
        let rows = folded.0.entry(rule.name().to_owned()).or_default();
        for event in events {
            rule.apply(rows, event)?;
        }
    }
    Ok(())
}

/// The state of a copy: its floor, and the events in order on top.
pub fn state_of(copy: &LedgerCopy, rules: &[&dyn MergeRule]) -> Result<Folded, Error> {
    let closings = Closings::of(copy);
    let ordered = order_of(copy, &closings)?;
    let mut folded = floor::rows_of(copy.floor.as_ref(), rules)?;
    fold_into(&mut folded, rules, &counted(&ordered.events, &closings))?;
    Ok(folded)
}

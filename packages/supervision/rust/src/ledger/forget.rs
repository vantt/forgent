//! What the seat forgets: the records of an entry, wait or hold that ended more than the window ago, one thing whole
//! or not at all, and the old records of an open one that say nothing the others do not. The clock is the seat's
//! and decides only what the seat names; folding the forgetting reads none.

use std::collections::{BTreeMap, BTreeSet};

use super::{Body, Forgotten, Joined, Name, Record, Slot, Span, State};

/// The window of the ledger (`keep` of its declaration): the shortest time an ended thing is kept.
pub const FORGET_AFTER_SECS: u64 = 7 * 86_400;
/// How many entries, waits and holds one forgetting names at most.
pub const FORGET_THINGS: usize = 200;
/// How many records one forgetting names before it takes no further thing, so the event stays small.
const FORGET_RECORDS: usize = 2_000;
/// Half of what a snapshot of a window ledger may weigh: a state over it is raised.
pub const STATE_WARN_BYTES: usize = 16 << 20;

/// What the seat judges by.
#[derive(Debug, Clone, Copy)]
pub struct Forgetting {
    /// The seat's clock, in seconds.
    pub now: u64,
    /// `supervisor.ledgerKeepHours` in seconds; the window when that is shorter.
    pub keep_secs: u64,
    /// The seat's present epoch.
    pub seat_epoch: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Entry,
    Wait,
    Hold,
}

fn thing(body: &Body) -> Option<(Kind, &str)> {
    Some(match body {
        Body::Assigned(x) => (Kind::Entry, &x.entry),
        Body::Directed(x) => (Kind::Entry, &x.entry),
        Body::Report(x) => (Kind::Entry, &x.entry),
        Body::Wait(x) => (Kind::Wait, &x.wait.wait),
        Body::WaitEnded(x) => (Kind::Wait, &x.wait),
        Body::Hold(x) => (Kind::Hold, &x.hold.hold),
        Body::HoldEnded(x) => (Kind::Hold, &x.hold),
        Body::PlaceRequested(_) | Body::Forgotten(_) => return None,
    })
}

fn is_end(body: &Body) -> bool {
    match body {
        Body::Report(r) => r.status.is_ended(),
        Body::WaitEnded(_) | Body::HoldEnded(_) => true,
        _ => false,
    }
}

/// Whether every thing the open record `one` says is said at least as late by another of `held`. Of two records that
/// say a thing alike, only the one with the lower name is covered. The record that says it latest under the greatest
/// name is covered by none, so no seat names it, whatever part of the records it holds and whatever its clock: all
/// seats' forgettings together leave what the thing reads as.
fn covered((name, one): &(&Name, Joined), held: &[(&Name, Joined)]) -> bool {
    fn said<'a, T: Ord + 'a>(
        name: &Name,
        mine: Option<&T>,
        held: &'a [(&Name, Joined)],
        theirs: impl Fn(&'a Joined) -> Option<&'a T>,
    ) -> bool {
        mine.is_none_or(|mine| {
            held.iter().any(|(other, joined)| {
                *other != name
                    && theirs(joined).is_some_and(|t| t > mine || (t == mine && *other > name))
            })
        })
    }
    fn open<'a>(joined: &'a Joined, id: &str) -> Option<&'a super::Open> {
        match joined.entries.get(id) {
            Some(Slot::Open(open)) => Some(open),
            _ => None,
        }
    }
    let entries = one.entries.iter().all(|(id, slot)| {
        let Slot::Open(mine) = slot else { return false };
        said(name, mine.phase.as_ref(), held, |j| {
            open(j, id)?.phase.as_ref()
        }) && said(name, mine.placement.as_ref(), held, |j| {
            open(j, id)?.placement.as_ref()
        }) && said(name, mine.direction.as_ref(), held, |j| {
            open(j, id)?.direction.as_ref()
        }) && mine.reports.iter().all(|(claim, report)| {
            said(name, Some(report), held, |j| {
                open(j, id)?.reports.get(claim)
            })
        })
    });
    entries
        && one
            .waits
            .iter()
            .all(|(id, span)| said(name, Some(span), held, |j| j.waits.get(id)))
        && one
            .holds
            .iter()
            .all(|(id, span)| said(name, Some(span), held, |j| j.holds.get(id)))
}

impl State {
    /// The forgetting the seat writes now, if it has anything to name.
    pub fn forgetting(&self, rules: &Forgetting) -> Option<Body> {
        let window = rules.keep_secs.max(FORGET_AFTER_SECS);
        let old = |record: &Record| rules.now.saturating_sub(record.at) > window;
        // An entry whose item an open wait names, on either side, keeps its records.
        let named: BTreeSet<String> = self
            .joined()
            .waits
            .into_values()
            .filter_map(|wait| match wait {
                Span::Open(w) => Some([w.value.item, w.value.on]),
                Span::Ended => None,
            })
            .flatten()
            .collect();

        let mut things: BTreeMap<(Kind, &str), Vec<(&Name, &Record)>> = BTreeMap::new();
        for (name, record) in &self.records {
            if let Some(thing) = thing(&record.body) {
                things.entry(thing).or_default().push((name, record));
            }
        }

        let mut records: Vec<Name> = Vec::new();
        let mut taken = 0;
        for ((kind, id), held) in things {
            if taken == FORGET_THINGS || records.len() >= FORGET_RECORDS {
                break;
            }
            let whole = || held.iter().map(|(name, _)| (*name).clone()).collect();
            // The latest end; a thing no record ends is open.
            let ended = held.iter().filter(|(_, r)| is_end(&r.body));
            let gone: Vec<Name> = match ended.map(|(_, r)| r.at).max() {
                Some(at) => {
                    // Without its opening record here, a late one would open the thing again.
                    let opened = held.iter().any(|(_, r)| !is_end(&r.body));
                    let waited = kind == Kind::Entry
                        && matches!(
                            Joined::of(held.iter().map(|(_, r)| *r)).entries.get(id),
                            Some(Slot::Ended(fact)) if named.contains(&fact.value.phase.item)
                        );
                    match opened && !waited && rules.now.saturating_sub(at) > window {
                        true => whole(),
                        false => Vec::new(),
                    }
                }
                // A direction with no other record, of a seat that is gone, directs nothing.
                None if held.iter().all(|(_, r)| {
                    old(r)
                        && matches!(&r.body, Body::Directed(d) if d.seat_epoch < rules.seat_epoch)
                }) =>
                {
                    whole()
                }
                None => {
                    let said: Vec<(&Name, Joined)> = held
                        .iter()
                        .map(|(name, r)| (*name, Joined::of([*r])))
                        .collect();
                    held.iter()
                        .zip(&said)
                        .filter(|((_, r), one)| old(r) && covered(one, &said))
                        .map(|((name, _), _)| (*name).clone())
                        .take(FORGET_RECORDS)
                        .collect()
                }
            };
            if !gone.is_empty() {
                taken += 1;
                records.extend(gone);
            }
        }
        (!records.is_empty()).then(|| {
            Body::Forgotten(Forgotten {
                step: self.next_step(),
                records,
            })
        })
    }

    /// The bytes of the state as a store keeps it: what a snapshot of the ledger weighs.
    pub fn size(&self) -> usize {
        self.parts()
            .iter()
            .map(|(key, value)| key.len() + value.to_string().len())
            .sum()
    }
}

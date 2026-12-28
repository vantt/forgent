//! The rules of a window ledger over [`crate::ports::window::WindowPlace`].
//!
//! One pass takes in every window ref, appends what the far side lacks of this clone to the ref of the current
//! period, and deletes refs past the window. A ref is deleted only when all of it is counted here and a snapshot
//! this machine pushed, in a ref that stays, counts all of it too: every published event is always inside some live
//! ref, as itself or inside a snapshot. Clocks say when a ref is old, never whether deleting it is safe.
use crate::{
    declaration::Window,
    envelope::Envelope,
    error::{invalid, Error},
    floor::{self, Floor, MergeRule},
    ledger::{stream_key, writer_key, LedgerId},
    order::Positions,
    ports::window::{
        day_of, deletable, end_day, WindowContent, WindowName, WindowPlace, WindowRef,
    },
    store::{Accepted, Store, FORMER_IDS},
    sync::{
        closing::{Closings, CLOSINGS_FOLD},
        exchange, LedgerCopy,
    },
};
use std::collections::{BTreeMap, BTreeSet};

/// What one [`Store::window_pass`] did.
#[derive(Debug, Default)]
pub struct WindowPassed {
    /// What was taken in from the refs.
    pub taken: Accepted,
    /// The events of this clone appended to the far side.
    pub published: usize,
    pub deleted: Vec<WindowName>,
    /// Refs that cannot be used, and why something was left undone.
    pub warnings: Vec<String>,
}

/// The note that keeps, by writer, the number up to which this clone saw everything it holds on the far side.
fn published_note(ledger: &LedgerId) -> String {
    format!("window:{ledger}")
}

/// Whether `snapshot` counts the event of `hash` at a number.
fn counts(snapshot: &Floor, closings: &Closings, writer: &str, number: u64, hash: &str) -> bool {
    let covered = |writer: &str| snapshot.covers.get(writer).copied().unwrap_or(0);
    number <= covered(writer)
        && (number <= snapshot.dropped(writer)
            || snapshot
                .hashes
                .get(writer)
                .and_then(|hashes| hashes.get(&number))
                .is_some_and(|entry| floor::stands_for(entry, hash))
            || closings
                .places_of_withdrawn(hash)
                .any(|(writer, place)| *place <= covered(writer)))
}

/// Every hash a snapshot holds above what it dropped, with its place.
fn hashed(snapshot: &Floor) -> impl Iterator<Item = (&str, u64, &str)> {
    snapshot.hashes.iter().flat_map(|(writer, hashes)| {
        hashes.iter().flat_map(move |(number, entry)| {
            entry
                .split('+')
                .map(move |hash| (writer.as_str(), *number, hash))
        })
    })
}

/// Whether taking `snapshot` in would give `copy` something it has not counted. A current clone takes none, so it
/// keeps its events for its consumers.
fn adds(copy: &LedgerCopy, snapshot: &Floor) -> bool {
    let closings = Closings::of(copy);
    let further = snapshot
        .covers
        .iter()
        .any(|(writer, high)| *high > exchange::reach(copy, &closings, writer));
    let unseen = hashed(snapshot).any(|(writer, number, hash)| {
        number > copy.dropped(writer)
            && !copy.holds(writer, number, hash)
            && !closings.withdrawn(hash)
    });
    // A number covered here without a hash was never folded here; the snapshot may hold its event.
    let fills = copy.floor.iter().any(|floor| {
        floor.covers.iter().any(|(writer, high)| {
            (floor.dropped(writer) + 1..=snapshot.dropped(writer).min(*high))
                .any(|number| copy.hash_at(writer, number).is_none())
        })
    });
    further || unseen || fills
}

/// Whether the rules here can fold everything `snapshot` holds.
fn foldable(snapshot: &Floor, ledger: &LedgerId, rules: &[&dyn MergeRule]) -> bool {
    &snapshot.ledger == ledger
        && snapshot.states.iter().all(|state| {
            state.fold == CLOSINGS_FOLD
                || rules.iter().any(|rule| {
                    rule.name() == state.fold
                        && (rule.rule_version() == state.rule_version
                            || rule.convert(state.rule_version, &state.rows).is_some())
                })
        })
}

/// Whether all of `content` is counted in `copy`: no event of it is set aside here, and no snapshot of it holds
/// anything this copy lacks.
fn taken_in(
    copy: &LedgerCopy,
    content: &WindowContent,
    ledger: &LedgerId,
    rules: &[&dyn MergeRule],
) -> bool {
    let closings = Closings::of(copy);
    content.events.iter().all(|event| {
        let writer = stream_key(event);
        event.stream == ledger.as_str()
            && (event.seq <= copy.dropped(&writer)
                || copy.holds(&writer, event.seq, &event.h)
                || closings.retired(copy, &event.h))
    }) && content
        .snapshots
        .iter()
        .all(|snapshot| foldable(snapshot, ledger, rules) && !adds(copy, snapshot))
}

/// Whether `snapshot` counts all of `content`, so that the ref that holds it can go.
fn covering(snapshot: &Floor, closings: &Closings, content: &WindowContent) -> bool {
    content
        .events
        .iter()
        .all(|event| counts(snapshot, closings, &stream_key(event), event.seq, &event.h))
        && content.snapshots.iter().all(|held| {
            held.covers
                .iter()
                .all(|(writer, high)| snapshot.covers.get(writer).is_some_and(|ours| ours >= high))
                && hashed(held)
                    .all(|(writer, number, hash)| counts(snapshot, closings, writer, number, hash))
                && held.dropped.iter().all(|(writer, upto)| {
                    (snapshot.dropped(writer) + 1..=*upto).all(|number| {
                        snapshot
                            .hashes
                            .get(writer)
                            .is_some_and(|hashes| hashes.contains_key(&number))
                    })
                })
        })
}

impl Store {
    /// The window ledgers this program declares, each with its days and period.
    pub fn windows(&self) -> Vec<(LedgerId, Window)> {
        self.declarations
            .windows()
            .filter_map(|ledger| Some((ledger.clone(), self.declarations.window(ledger)?)))
            .collect()
    }

    /// The merge rules of a window ledger, when every declared fold has one here. Without them no snapshot is made:
    /// it would give up events whose effect it does not hold.
    pub(crate) fn window_rules(&self, ledger: &LedgerId) -> Option<Vec<&dyn MergeRule>> {
        let (rules, all) = self.merge_rules(ledger);
        let declared = self.declarations.folds(ledger);
        let complete = declared
            .iter()
            .all(|fold| rules.iter().any(|rule| rule.name() == fold.name));
        (all && complete && !declared.is_empty()).then_some(rules)
    }

    /// By writer, how far the last pass saw what this clone holds on the far side; nothing before the first one.
    pub(crate) fn window_published(&self, ledger: &LedgerId) -> Result<Positions, Error> {
        self.ports.local.note(&published_note(ledger))?.map_or_else(
            || Ok(Positions::new()),
            |note| serde_json::from_value(note).map_err(|e| invalid(e.to_string())),
        )
    }

    /// The writers whose events this clone has to publish itself: its own ids and the lost writers it knows of.
    fn publishers(&self, ledger: &LedgerId, copy: &LedgerCopy) -> Result<BTreeSet<String>, Error> {
        let mut ids = self.ids_noted(FORMER_IDS)?;
        ids.extend(self.ports.local.clone_id()?);
        Ok(ids
            .iter()
            .map(|id| writer_key(id, ledger.as_str()))
            .chain(
                Closings::of(copy)
                    .declared_lost()
                    .map(|lost| lost.writer.clone()),
            )
            .collect())
    }

    /// The events of a window ledger this clone has to publish and has not seen on the far side. Contacts nobody.
    pub fn window_unpublished(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        if self.declarations.window(ledger).is_none() {
            return Ok(Vec::new());
        }
        let copy = self.copy_of(ledger)?;
        let own = self.publishers(ledger, &copy)?;
        let published = self.window_published(ledger)?;
        Ok(copy
            .events
            .into_iter()
            .filter(|((writer, number), _)| {
                own.contains(writer) && *number > published.get(writer).copied().unwrap_or(0)
            })
            .map(|(_, event)| event)
            .collect())
    }

    /// The state of everything counted here, as a ref starts with it: a floor over all events in order, without
    /// their hashes. The database is not touched; `None` without the rules.
    fn window_snapshot(&self, ledger: &LedgerId) -> Result<Option<Floor>, Error> {
        let Some(rules) = self.window_rules(ledger) else {
            return Ok(None);
        };
        let _guard = self.ports.lock.acquire()?;
        let copy = self.copy_of(ledger)?;
        let upto = copy
            .writers()
            .into_iter()
            .map(|writer| {
                let high = copy.highest(&writer);
                (writer, high)
            })
            .collect();
        let mut snapshot = floor::place(&copy, ledger, &upto, &rules)?;
        snapshot.drop_hashes();
        Ok(Some(snapshot))
    }

    /// Notes how far what is held here is on the far side, which holds `far`.
    fn note_published(
        &mut self,
        ledger: &LedgerId,
        far: &[(WindowRef, WindowContent)],
    ) -> Result<(), Error> {
        let _guard = self.ports.lock.acquire()?;
        let copy = self.copy_of(ledger)?;
        let closings = Closings::of(&copy);
        let mut published = Positions::new();
        let mut raise = |writer: String, number: u64| {
            let high = published.entry(writer).or_default();
            *high = (*high).max(number);
        };
        for (_, content) in far {
            for event in &content.events {
                raise(stream_key(event), event.seq);
            }
            for snapshot in &content.snapshots {
                for (writer, high) in &snapshot.covers {
                    raise(writer.clone(), *high);
                }
            }
        }
        // The note stops below the first event that is not there.
        for event in missing_on(&copy, &closings, far) {
            if let Some(high) = published.get_mut(&stream_key(event)) {
                *high = (*high).min(event.seq - 1);
            }
        }
        published.retain(|_, high| *high > 0);
        let note = serde_json::to_value(&published).map_err(|e| invalid(e.to_string()))?;
        let name = published_note(ledger);
        if self.ports.local.note(&name)?.as_ref() != Some(&note) {
            self.ports.local.commit(crate::ports::local::Group {
                notes: vec![(name, Some(note))],
                ..Default::default()
            })?;
        }
        Ok(())
    }

    /// One pass over the window refs of `ledger`: take in, and with `publish` append and delete. Does nothing for a
    /// ledger this program declares no window for. No port call is made under the store's lock. An `Err` of the
    /// place leaves what was taken in already, and the next pass goes on from there.
    pub fn window_pass(
        &mut self,
        ledger: &LedgerId,
        place: &mut dyn WindowPlace,
        publish: bool,
    ) -> Result<WindowPassed, Error> {
        let mut passed = WindowPassed::default();
        let Some(window) = self.declarations.window(ledger) else {
            return Ok(passed);
        };
        let listing = place.refresh(ledger)?;
        passed.warnings.extend(
            listing
                .refused
                .iter()
                .map(|r| format!("{}: {}: {}", r.code.as_str(), r.reference, r.detail)),
        );
        let mut far = Vec::new();
        for reference in &listing.refs {
            match place.read(reference) {
                Ok(content) => far.push((reference.clone(), content)),
                Err(error) => passed
                    .warnings
                    .push(format!("{ledger}: {}: {error}", reference.name)),
            }
        }

        // Events first: what is still there as an event reaches the consumers, and a snapshot is taken only for
        // what no event gives.
        let events: Vec<Envelope> = far
            .iter()
            .flat_map(|(_, content)| &content.events)
            .filter(|event| event.stream == ledger.as_str())
            .cloned()
            .collect();
        passed.taken.add(self.receive(&events)?);
        let Some(rules) = self.window_rules(ledger) else {
            passed.warnings.push(format!(
                "{ledger}: not every fold has a merge rule here, so no snapshot is taken in or published"
            ));
            return Ok(passed);
        };
        let mut wanted = Vec::new();
        for snapshot in far.iter().flat_map(|(_, content)| &content.snapshots) {
            if foldable(snapshot, ledger, &rules) {
                wanted.push(snapshot.clone());
            } else {
                passed.warnings.push(format!(
                    "{ledger}: a snapshot holds state no rule here can fold; its ref is kept"
                ));
            }
        }
        drop(rules);
        for snapshot in &wanted {
            if adds(&self.copy_of(ledger)?, snapshot) {
                passed.taken.add(self.receive_floor(snapshot)?);
            }
        }
        if !publish {
            self.note_published(ledger, &far)?;
            return Ok(passed);
        }

        let today = day_of(&self.ports.clock.timestamp())?;
        let end = end_day(today, window.period);
        let machine = place.machine().to_owned();
        let copy = self.copy_of(ledger)?;
        let own = self.publishers(ledger, &copy)?;
        let unpublished: Vec<Envelope> = missing_on(&copy, &Closings::of(&copy), &far)
            .into_iter()
            .filter(|event| own.contains(&stream_key(event)))
            .cloned()
            .collect();
        if !unpublished.is_empty() {
            let current = listing
                .refs
                .iter()
                .any(|r| r.name.end_day == end && r.name.machine == machine);
            let snapshot = if current {
                None
            } else {
                self.window_snapshot(ledger)?
            };
            let reference = place.append(ledger, end, snapshot.as_ref(), &unpublished)?;
            passed.published = unpublished.len();
            appended(&mut far, reference, snapshot, unpublished);
        }

        let mut old: Vec<WindowRef> = far
            .iter()
            .map(|(reference, _)| reference.clone())
            .filter(|r| deletable(today, r.name.end_day, window.days))
            .collect();
        old.sort_by(|a, b| a.name.cmp(&b.name));
        for reference in old {
            let Some(at) = far.iter().position(|(r, _)| r.name == reference.name) else {
                continue;
            };
            let copy = self.copy_of(ledger)?;
            let rules = self.window_rules(ledger).unwrap_or_default();
            if !taken_in(&copy, &far[at].1, ledger, &rules) {
                passed.warnings.push(format!(
                    "{ledger}: {} is kept: not all of it is taken in here",
                    reference.name
                ));
                continue;
            }
            let closings = Closings::of(&copy);
            let held = far
                .iter()
                .filter(|(r, _)| {
                    r.name.machine == machine && !deletable(today, r.name.end_day, window.days)
                })
                .flat_map(|(_, content)| &content.snapshots)
                .any(|snapshot| covering(snapshot, &closings, &far[at].1));
            if !held {
                let Some(snapshot) = self.window_snapshot(ledger)? else {
                    continue;
                };
                if !covering(&snapshot, &closings, &far[at].1) {
                    passed.warnings.push(format!(
                        "{ledger}: {} is kept: a snapshot made here does not count all of it",
                        reference.name
                    ));
                    continue;
                }
                let current = place.append(ledger, end, Some(&snapshot), &[])?;
                appended(&mut far, current, Some(snapshot), Vec::new());
            }
            if place.delete(&reference)? {
                far.retain(|(r, _)| r.name != reference.name);
                passed.deleted.push(reference.name);
            }
        }
        self.note_published(ledger, &far)?;
        Ok(passed)
    }
}

/// The events held in `copy` that are in none of the refs, neither as events nor inside a snapshot.
fn missing_on<'a>(
    copy: &'a LedgerCopy,
    closings: &Closings,
    far: &[(WindowRef, WindowContent)],
) -> Vec<&'a Envelope> {
    let listed: BTreeSet<&str> = far
        .iter()
        .flat_map(|(_, content)| &content.events)
        .map(|event| event.h.as_str())
        .collect();
    let by_writer: &BTreeMap<(String, u64), Envelope> = &copy.events;
    by_writer
        .iter()
        .filter(|((writer, number), event)| {
            !listed.contains(event.h.as_str())
                && !far
                    .iter()
                    .flat_map(|(_, content)| &content.snapshots)
                    .any(|snapshot| counts(snapshot, closings, writer, *number, &event.h))
        })
        .map(|(_, event)| event)
        .collect()
}

/// What the far side holds after an append that answered `reference`.
fn appended(
    far: &mut Vec<(WindowRef, WindowContent)>,
    reference: WindowRef,
    snapshot: Option<Floor>,
    events: Vec<Envelope>,
) {
    let at = far
        .iter()
        .position(|(r, _)| r.name == reference.name)
        .unwrap_or_else(|| {
            let empty = WindowContent {
                snapshots: Vec::new(),
                events: Vec::new(),
            };
            far.push((reference.clone(), empty));
            far.len() - 1
        });
    far[at].0 = reference;
    far[at].1.snapshots.extend(snapshot);
    far[at].1.events.extend(events);
}

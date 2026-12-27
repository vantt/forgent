//! Everything a clone of the older form holds: its open files and every event ref, joined by writer and number.
//! Read once without any lock and then again under the locks for what arrived since.

use super::old_files;
use crate::door::Clone;
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    ledger::{ledger_of, stream_key, writer_key, LedgerId},
    order::Positions,
};
use fgos_store_git::{EventRefs, SkippedRef};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Source {
    refs: EventRefs,
    pub(crate) events: BTreeMap<(String, u64), Envelope>,
    /// By writer: the highest number the open files hold.
    files_hold: Positions,
    /// By writer: the highest number the open files say was given out.
    given: Positions,
    pub(crate) skipped: Vec<SkippedRef>,
}

fn position(event: &Envelope) -> (String, u64) {
    (stream_key(event), event.seq)
}

fn project(writer: &str) -> bool {
    ledger_of(writer)
        .and_then(|name| LedgerId::parse(name).ok())
        .is_some_and(|ledger| ledger.is_project())
}

impl Source {
    fn add(&mut self, event: Envelope, added: &mut Vec<Envelope>) -> Result<(), Error> {
        // The new store keeps project ledgers; old branch and local events stay where they are.
        if !LedgerId::parse(&event.stream)?.is_project() {
            return Ok(());
        }
        match self.events.get(&position(&event)) {
            Some(held) if held.h == event.h => Ok(()),
            Some(_) => Err(Error::new(
                ErrorCode::StoreSeqConflict,
                format!("two events for {} at {}", stream_key(&event), event.seq),
            )),
            None => {
                added.push(event.clone());
                self.events.insert(position(&event), event);
                Ok(())
            }
        }
    }

    /// Reads what is there now and answers what was not there before.
    pub(crate) fn advance(&mut self, clone: &Clone, origin: &str) -> Result<Vec<Envelope>, Error> {
        let mut added = Vec::new();
        // The files first: what a seal takes out of them meanwhile is in the refs read after.
        for (ledger, dir) in old_files::ledger_dirs(&clone.layout)? {
            let files = old_files::read(&ledger, &dir)?;
            let own = writer_key(origin, ledger.as_str());
            for event in files.events {
                if event.origin != origin {
                    return Err(invalid(format!(
                        "{} holds an event of another clone",
                        dir.display()
                    )));
                }
                let high = self.files_hold.entry(own.clone()).or_default();
                *high = (*high).max(event.seq);
                self.add(event, &mut added)?;
            }
            if files.given > 0 {
                let given = self.given.entry(own).or_default();
                *given = (*given).max(files.given);
            }
        }
        let advance = self
            .refs
            .advance(&clone.driver, &clone.repo, &clone.machine)?;
        for event in advance.added {
            self.add(event, &mut added)?;
        }
        // A ref that cannot be read is met again by every pass.
        for skipped in advance.skipped {
            if self.skipped.iter().all(|known| known.name != skipped.name) {
                self.skipped.push(skipped);
            }
        }
        Ok(added)
    }

    /// The highest number held of each writer.
    pub(crate) fn highs(&self) -> Positions {
        let mut highs = Positions::new();
        for (writer, seq) in self.events.keys() {
            highs.insert(writer.clone(), *seq);
        }
        highs
    }

    pub(crate) fn skipped_text(&self) -> Vec<String> {
        self.skipped
            .iter()
            .map(|s| format!("{}: {}", s.name, s.error))
            .collect()
    }

    /// Refuses a source from which a whole store cannot be made: a hole in a writer's line, an acknowledged event of
    /// this clone that is nowhere, or an event the new store would hold back for ever.
    pub(crate) fn require_whole(&self, origin: &str) -> Result<(), Error> {
        let mut last: Option<(&str, u64)> = None;
        for (writer, seq) in self.events.keys() {
            let expected = match last {
                Some((held, n)) if held == writer => n + 1,
                _ => 1,
            };
            if *seq != expected {
                return Err(Error::new(
                    ErrorCode::StoreGap,
                    format!("{writer} lacks number {expected}"),
                ));
            }
            last = Some((writer, *seq));
        }
        let highs = self.highs();
        let at = |positions: &Positions, writer: &str| positions.get(writer).copied().unwrap_or(0);
        for (writer, given) in &self.given {
            let held = at(&highs, writer);
            if *given > held {
                return Err(Error::new(
                    ErrorCode::StoreGap,
                    format!(
                        "{writer} was given numbers up to {given} and only {held} are here; fetch this machine's event ref"
                    ),
                ));
            }
        }
        let own = format!("{origin}:");
        let written: BTreeSet<&String> = highs.keys().filter(|w| w.starts_with(&own)).collect();
        for writer in written {
            let proven = at(&self.given, writer)
                .max(at(&self.files_hold, writer))
                .max(self.refs.own_high(writer));
            if at(&highs, writer) > proven {
                return Err(Error::new(
                    ErrorCode::StoreRefTampered,
                    format!(
                        "a mirror holds {writer} up to {}, above what this clone wrote",
                        at(&highs, writer)
                    ),
                ));
            }
        }
        for event in self.events.values() {
            if let Some((writer, seq)) = event
                .seen
                .iter()
                .find(|(writer, seq)| project(writer) && at(&highs, writer) < **seq)
            {
                let skipped = match self.skipped_text().join("; ") {
                    text if text.is_empty() => "no ref was skipped".to_owned(),
                    text => format!("skipped: {text}"),
                };
                return Err(Error::new(
                    ErrorCode::StoreGap,
                    format!(
                        "event {} of {} was written after {writer} {seq}, which is nowhere here ({skipped})",
                        event.seq,
                        stream_key(event)
                    ),
                ));
            }
            if let Some(writer) = event.seen.keys().find(|writer| !project(writer)) {
                return Err(invalid(format!(
                    "event {} of {} was written after {writer}, which the new store does not keep",
                    event.seq,
                    stream_key(event)
                )));
            }
        }
        Ok(())
    }
}

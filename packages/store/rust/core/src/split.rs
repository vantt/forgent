//! A component whose events moved from one ledger to a ledger of its own reads both as one, for good: a machine on
//! a release from before the move may still write the old one. It is the [`Ledger`] port over the two, so the
//! component's use of it does not change. One of them takes the writes.
use crate::{
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    order::Positions,
    ports::ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
    state::{Query, Row},
};

pub struct Split {
    write: Box<dyn Ledger>,
    other: Box<dyn Ledger>,
}

impl Split {
    /// `old` is the ledger the events were in and `new` the component's own. Writes go to `new` once `moved`.
    pub fn new(old: Box<dyn Ledger>, new: Box<dyn Ledger>, moved: bool) -> Self {
        let (write, other) = if moved { (new, old) } else { (old, new) };
        Self { write, other }
    }
}

/// Each ledger's order kept, the two interleaved by the time the writer gave.
pub fn interleave(left: Vec<Envelope>, right: Vec<Envelope>) -> Vec<Envelope> {
    let mut out = Vec::with_capacity(left.len() + right.len());
    let mut right = right.into_iter().peekable();
    for event in left {
        while let Some(earlier) =
            right.next_if(|other| (&other.ts, &other.stream) < (&event.ts, &event.stream))
        {
            out.push(earlier);
        }
        out.push(event);
    }
    out.extend(right);
    out
}

impl Ledger for Split {
    /// The ledger that takes the writes.
    fn id(&self) -> &LedgerId {
        self.write.id()
    }

    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        self.write.append(events)
    }

    /// `check` is handed what arrived in either ledger. The write ledger is checked under the lock. The other is
    /// read just before it: only a release from before the move or a sync writes it.
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        let arrived = self.other.read(read_to)?.events;
        self.write.append_after(read_to, &mut |newer| {
            check(&interleave(newer.to_vec(), arrived.clone()))
        })
    }

    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        let mut reading = self.write.read(after)?;
        let other = self.other.read(after)?;
        reading.events = interleave(reading.events, other.events);
        reading.deferred.extend(other.deferred);
        reading.missing.extend(other.missing);
        reading.positions.extend(other.positions);
        Ok(reading)
    }

    /// The row of the write ledger, else of the other.
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        match self.write.get(fold, key)? {
            Some(row) => Ok(Some(row)),
            None => self.other.get(fold, key),
        }
    }

    /// The rows of both ledgers, one after the other. A key may be in both; the component's own merge says what
    /// that means.
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        let mut state = self.write.select(fold, query)?;
        let other = self.other.select(fold, query)?;
        state.rows.extend(other.rows);
        state.covers.extend(other.covers);
        state.behind |= other.behind;
        state.incomplete |= other.incomplete;
        Ok(state)
    }
}

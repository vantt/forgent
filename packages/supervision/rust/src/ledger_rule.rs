//! The allocation ledger's fold as the store keeps it: one row per part of [`crate::ledger::State`], brought up to
//! date by each event and merged row by row between clones. [`crate::kept::rules`] hands it to the store, under the
//! name the ledger's declaration gives.

use std::collections::BTreeMap;

use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    floor::MergeRule,
    ledger::LedgerId,
    state::{FoldRule, Row, Rows},
};

use crate::ledger::{Body, Event, State};

/// The kept state's name, as the ledger's declaration names it.
pub const FOLD: &str = "allocation";

fn refused(detail: impl Into<String>) -> Error {
    Error::new(ErrorCode::StoreIntegrity, detail)
}

/// The ledger's record of one stored event; `None` for an event of another type.
pub fn event_of(envelope: &Envelope) -> Result<Option<Event>, Error> {
    let body = Body::decode(&envelope.event_type, &envelope.payload).map_err(refused)?;
    let Some(body) = body else {
        return Ok(None);
    };
    let name = Event::name_of(&envelope.payload)
        .map_err(|why| refused(format!("{}: {why}", envelope.event_type)))?;
    let at = fgos_identity::text::iso_utc_secs(&envelope.ts);
    Ok(Some(Event {
        origin: envelope.origin.clone(),
        seq: envelope.seq,
        at: at.unwrap_or(0),
        name,
        body,
    }))
}

/// The allocation ledger's kept state, as a fold and as a merge of two clones' rows. A rule of its own: its rows
/// are records and counts, not latest values.
pub(crate) struct AllocationRule {
    pub(crate) ledger: LedgerId,
}

impl FoldRule for AllocationRule {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }
    fn name(&self) -> &str {
        FOLD
    }
    /// 2: the rows are one per record and one count per line. Rows kept under 1 are folded again from the events.
    fn rule_version(&self) -> u32 {
        2
    }

    /// Folds one event over the parts it touches, by [`State::apply`].
    fn apply(&self, rows: &mut dyn Rows, envelope: &Envelope) -> Result<(), Error> {
        let Some(event) = event_of(envelope)? else {
            return Ok(());
        };
        let mut state = State::default();
        let mut kept = Vec::new();
        for key in State::touched(&event) {
            let held = rows.get(&key)?;
            if let Some(held) = &held {
                state.load(&key, &held.value).map_err(refused)?;
            }
            kept.push((key, held.is_some()));
        }
        state.apply(&event);
        for (key, held) in kept {
            match state.part_of(&key) {
                Some(value) => rows.put(Row {
                    key,
                    value,
                    fields: Default::default(),
                }),
                None if held => rows.remove(&key),
                None => {}
            }
        }
        Ok(())
    }

    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}

impl MergeRule for AllocationRule {
    /// The head, the request for a place, a line's count and two records of one name join as two states do. A row
    /// that does not read is left as it is.
    fn merge(&self, ours: &mut Row, theirs: Row) {
        let part = |row: &Row| State::part(&row.key, &row.value);
        if let (Ok(mut mine), Ok(other)) = (part(ours), part(&theirs)) {
            mine.merge(&other);
            if let Some(value) = mine.part_of(&ours.key) {
                ours.value = value;
            }
        }
    }

    /// Drops the records a line's merged count no longer holds live: one side forgot them.
    fn finish(&self, rows: &mut BTreeMap<String, Row>) {
        let part = |key: &str| BTreeMap::get(rows, key).map(|row| row.value.clone());
        let dead: Vec<String> = rows
            .keys()
            .filter(|key| State::is_dead(key, part))
            .cloned()
            .collect();
        for key in dead {
            rows.remove(&key);
        }
    }
}

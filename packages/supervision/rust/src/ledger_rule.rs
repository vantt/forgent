//! The allocation ledger's fold as the store keeps it: one row per record of [`crate::ledger::State`], brought up to
//! date by each event. The host hands the rule to the store it opens, under the name and version the ledger's
//! declaration gives.

use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::LedgerId,
    state::{FoldRule, Row, Rows},
};

use crate::ledger::{Body, Event, State, STREAM};

/// The kept state's name and rule version, as the ledger's declaration names them.
pub const FOLD: &str = "allocation";
const RULE_VERSION: u32 = 1;

fn refused(detail: impl Into<String>) -> Error {
    Error::new(ErrorCode::StoreIntegrity, detail)
}

/// The ledger's record of one stored event; `None` for an event of another type.
pub fn event_of(envelope: &Envelope) -> Result<Option<Event>, Error> {
    let body = Body::decode(&envelope.event_type, &envelope.payload).map_err(refused)?;
    let at = fgos_identity::text::iso_utc_secs(&envelope.ts);
    Ok(body.map(|body| Event {
        origin: envelope.origin.clone(),
        seq: envelope.seq,
        at: at.unwrap_or(0),
        body,
    }))
}

/// The fold as the Store keeps it.
pub struct AllocationRule {
    ledger: LedgerId,
}

impl AllocationRule {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            ledger: LedgerId::parse(STREAM)?,
        })
    }
}

impl FoldRule for AllocationRule {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }

    fn name(&self) -> &str {
        FOLD
    }

    fn rule_version(&self) -> u32 {
        RULE_VERSION
    }

    fn apply(&self, rows: &mut dyn Rows, envelope: &Envelope) -> Result<(), Error> {
        let Some(event) = event_of(envelope)? else {
            return Ok(());
        };
        for (key, value) in State::fold([&event]).parts() {
            let mut state = State::part(&key, &value).map_err(refused)?;
            if let Some(row) = rows.get(&key)? {
                state.merge(&State::part(&key, &row.value).map_err(refused)?);
            }
            if let Some((_, value)) = state.parts().into_iter().find(|(k, _)| *k == key) {
                rows.put(Row {
                    key,
                    value,
                    fields: Default::default(),
                });
            }
        }
        Ok(())
    }
}

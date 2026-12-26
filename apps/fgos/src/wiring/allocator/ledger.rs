//! The ledger port over the Store: one ledger of its own, `project:allocation`, whose kept state is the fold rule
//! supervision hands in. A decision is appended with the conditional write, so it is taken again on whatever arrived
//! after its read.

use std::cell::RefCell;
use std::path::Path;

use fgos_store_core::error::{Error, ErrorCode};
use fgos_store_core::order::Positions;
use fgos_store_core::ports::ledger::{Decision, EventInput, Ledger as _};
use fgos_store_core::state::Query;
use fgos_store_open::{open_failure, CloneLedger};
use fgos_supervision::allocator::ports::{Ledger, PortError};
use fgos_supervision::ledger::{Body, State, STREAM};
use fgos_supervision::ledger_rule::{event_of, FOLD};

fn refused(detail: impl Into<String>) -> Error {
    Error::new(ErrorCode::StoreIntegrity, detail)
}

fn failed(detail: impl ToString) -> PortError {
    PortError {
        port: "ledger",
        detail: detail.to_string(),
    }
}

/// The allocation ledger of one clone.
pub struct AllocationLedger {
    ledger: RefCell<CloneLedger>,
}

impl AllocationLedger {
    /// `None` outside a repository.
    pub fn open(
        dir: &Path,
        state: &Path,
        writer: &str,
    ) -> Result<Option<AllocationLedger>, PortError> {
        let setup = super::super::store_host::setup;
        let ledger = CloneLedger::open(dir, Some(state), setup, STREAM, writer)
            .map_err(|e| failed(open_failure(e)))?;
        Ok(ledger.map(|ledger| AllocationLedger {
            ledger: RefCell::new(ledger),
        }))
    }

    /// The state and the positions it covers. A history with a hole is no state to decide on.
    fn whole(&self) -> Result<(State, Positions), PortError> {
        let mut ledger = self.ledger.borrow_mut();
        let reading = ledger.read(&Positions::new()).map_err(failed)?;
        if !reading.deferred.is_empty() || !reading.missing.is_empty() {
            return Err(failed("allocation-history-incomplete"));
        }
        let kept = ledger.select(FOLD, &Query::default()).map_err(failed)?;
        if kept.behind {
            return Err(failed("allocation-state-behind"));
        }
        let mut state = State::default();
        for row in kept.rows {
            state.merge(&State::part(&row.key, &row.value).map_err(failed)?);
        }
        Ok((state, kept.covers))
    }
}

impl Ledger for AllocationLedger {
    fn read(&self) -> Result<State, PortError> {
        self.whole().map(|(state, _)| state)
    }

    fn append(&self, decide: &mut dyn FnMut(&State) -> Vec<Body>) -> Result<Vec<Body>, PortError> {
        let (mut state, covers) = self.whole()?;
        let mut appended = Vec::new();
        self.ledger
            .borrow_mut()
            .append_after(&covers, &mut |newer| {
                for envelope in newer {
                    if let Some(event) = event_of(envelope)? {
                        state.apply(&event);
                    }
                }
                let bodies = decide(&state);
                if bodies.is_empty() {
                    return Ok(Decision::Changed("nothing to write".to_owned()));
                }
                let ts = fgos_identity::text::iso_utc_now();
                let mut inputs = Vec::with_capacity(bodies.len());
                for body in &bodies {
                    body.validate().map_err(refused)?;
                    inputs.push(EventInput {
                        event_type: body.event_type().to_owned(),
                        schema_version: 1,
                        payload: serde_json::to_value(body).map_err(|e| refused(e.to_string()))?,
                        ts: ts.clone(),
                    });
                }
                appended = bodies;
                Ok(Decision::Write(inputs))
            })
            .map_err(failed)?;
        Ok(appended)
    }
}

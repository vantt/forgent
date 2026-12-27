//! What the store knows about the age of its data and who holds a copy of it. It decides nothing: when to seal and
//! when to publish is the caller's policy. Nothing here contacts anybody, walks history or takes a lock, so a command
//! may ask at its end.

use crate::{
    door::OpenStore,
    durable::{note, HELD_NOTE},
    transfer::{now, TransferRecord, LOCAL_REF_NOTE},
};
use fgos_store_core::{error::Error, order::Positions, ports::local::LocalStorage};
use serde::Serialize;

/// The events of one ledger that only the database holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unsealed {
    pub stream: String,
    pub unsealed_count: u64,
    pub oldest_unsealed_age_sec: u64,
}

/// How far each place was seen to hold one of this clone's own writers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Holders {
    pub writer: String,
    /// The database of this clone.
    pub database: u64,
    /// This machine's event ref, on the same disk.
    pub local_ref: u64,
    /// The durable place, as the last transfer saw it: the one copy on another machine.
    pub durable_place: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lifecycle {
    pub streams: Vec<Unsealed>,
    pub last_push: Option<TransferRecord>,
    /// Time and remote of the last sync, whether it reached its push or failed before it.
    pub last_attempt: Option<Attempt>,
    pub holders: Vec<Holders>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attempt {
    pub time: u64,
    pub remote: String,
}

impl OpenStore {
    /// The age of the own events that only the database holds, above `sealed`.
    pub(crate) fn unsealed(
        &self,
        writers: &[(fgos_store_core::ledger::LedgerId, String)],
        sealed: &Positions,
    ) -> Result<Vec<Unsealed>, Error> {
        let Some(db) = self.local.database()? else {
            return Ok(Vec::new());
        };
        let mut rows: Vec<Unsealed> = Vec::new();
        for (ledger, writer) in writers {
            let held = db.held(ledger)?.get(writer).copied().unwrap_or(0);
            let above = sealed.get(writer).copied().unwrap_or(0).min(held);
            let oldest = db
                .events_from(writer, above + 1, 1)?
                .first()
                .and_then(|e| fgos_identity::text::iso_utc_secs(&e.ts));
            let unsealed_count = held - above;
            let age = oldest.map_or(0, |then| now().saturating_sub(then));
            match rows.iter_mut().find(|row| row.stream == ledger.as_str()) {
                Some(row) => {
                    row.unsealed_count += unsealed_count;
                    row.oldest_unsealed_age_sec = row.oldest_unsealed_age_sec.max(age);
                }
                None => rows.push(Unsealed {
                    stream: ledger.as_str().into(),
                    unsealed_count,
                    oldest_unsealed_age_sec: age,
                }),
            }
        }
        Ok(rows)
    }

    pub fn lifecycle(&self) -> Result<Lifecycle, Error> {
        let record = self.sync_record()?;
        let (sealed, durable): (Positions, Positions) = match self.local.database()? {
            Some(db) => (note(&*db, LOCAL_REF_NOTE)?, note(&*db, HELD_NOTE)?),
            None => Default::default(),
        };
        let writers = self.own_writers()?;
        let mut holders = Vec::new();
        if let Some(db) = self.local.database()? {
            for (ledger, writer) in &writers {
                let of = |positions: &Positions| positions.get(writer).copied().unwrap_or(0);
                holders.push(Holders {
                    writer: writer.clone(),
                    database: of(&db.held(ledger)?),
                    local_ref: of(&sealed),
                    durable_place: of(&durable),
                });
            }
        }
        Ok(Lifecycle {
            streams: self.unsealed(&writers, &sealed)?,
            last_push: record.last_push,
            last_attempt: (record.time > 0).then_some(Attempt {
                time: record.time,
                remote: record.remote,
            }),
            holders,
        })
    }
}

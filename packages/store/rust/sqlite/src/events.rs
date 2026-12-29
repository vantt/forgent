//! Events as rows: the envelope as columns and the payload as its canonical bytes, so that the stored line of an
//! event comes back byte for byte.

use fgos_store_core::{
    envelope::{line, Envelope},
    error::{invalid, Error},
};
use rusqlite::{params, types::Type, Row, Statement};
use serde::{de::DeserializeOwned, Serialize};

pub const COLUMNS: &str =
    "stream, origin, seq, type, scope, v, schema_version, ts, src, seen, h, payload";

fn decoded<T: DeserializeOwned>(column: usize, text: &[u8]) -> rusqlite::Result<T> {
    serde_json::from_slice(text)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(e)))
}

pub fn encoded<T: Serialize>(value: &T) -> Result<String, Error> {
    serde_json::to_string(value).map_err(|e| invalid(e.to_string()))
}

/// A row of [`COLUMNS`].
pub fn event(row: &Row) -> rusqlite::Result<Envelope> {
    let scope: String = row.get(4)?;
    let seen: String = row.get(9)?;
    let payload: Vec<u8> = row.get(11)?;
    Ok(Envelope {
        stream: row.get(0)?,
        origin: row.get(1)?,
        seq: row.get(2)?,
        event_type: row.get(3)?,
        scope: decoded(4, format!("\"{scope}\"").as_bytes())?,
        v: row.get(5)?,
        schema_version: row.get(6)?,
        ts: row.get(7)?,
        src: row.get(8)?,
        seen: decoded(9, seen.as_bytes())?,
        h: row.get(10)?,
        payload: decoded(11, &payload)?,
    })
}

/// What an insert of an event binds, in the order of [`COLUMNS`].
pub struct Columns {
    scope: String,
    seen: String,
    payload: Vec<u8>,
}

impl Columns {
    pub fn of(event: &Envelope) -> Result<Self, Error> {
        let mut payload = line(&event.payload)?;
        payload.pop(); // the framing newline
        Ok(Self {
            scope: encoded(&event.scope)?.trim_matches('"').to_owned(),
            seen: encoded(&event.seen)?,
            payload,
        })
    }

    pub fn insert(&self, into: &mut Statement, event: &Envelope) -> rusqlite::Result<usize> {
        into.execute(params![
            event.stream,
            event.origin,
            event.seq,
            event.event_type,
            self.scope,
            event.v,
            event.schema_version,
            event.ts,
            event.src,
            self.seen,
            event.h,
            self.payload,
        ])
    }
}

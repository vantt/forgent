//! One group in one transaction.

use crate::{
    events::{encoded, Columns, COLUMNS},
    state::field_columns,
};
use fgos_store_core::{
    error::{Error, ErrorCode},
    floor::Floor,
    ledger::writer_key,
    ports::local::{Group, StateChange},
};
use rusqlite::{params, OptionalExtension, Transaction};
use std::collections::{BTreeMap, BTreeSet};

pub enum Refused {
    Store(Error),
    Sql(rusqlite::Error),
}

impl From<Error> for Refused {
    fn from(error: Error) -> Self {
        Self::Store(error)
    }
}

impl From<rusqlite::Error> for Refused {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// The writers whose held number may have changed, with the lowest number removed from each.
#[derive(Default)]
struct Touched(BTreeMap<(String, String), u64>);

impl Touched {
    fn added(&mut self, stream: &str, origin: &str) {
        self.0
            .entry((stream.to_owned(), origin.to_owned()))
            .or_insert(u64::MAX);
    }

    fn removed(&mut self, stream: &str, origin: &str, seq: u64) {
        let lowest = self
            .0
            .entry((stream.to_owned(), origin.to_owned()))
            .or_insert(u64::MAX);
        *lowest = (*lowest).min(seq);
    }
}

pub fn apply(tx: &Transaction, group: &Group) -> Result<(), Refused> {
    let mut touched = Touched::default();
    if let Some(id) = &group.clone_id {
        tx.execute(
            "INSERT OR REPLACE INTO meta VALUES ('cloneId', ?1)",
            [id.as_str()],
        )?;
    }
    for (writer, seq) in &group.remove {
        let Some((origin, stream)) = writer.split_once(':') else {
            continue;
        };
        tx.prepare_cached("DELETE FROM events WHERE stream = ?1 AND origin = ?2 AND seq = ?3")?
            .execute(params![stream, origin, seq])?;
        touched.removed(stream, origin, *seq);
    }
    insert_events(tx, group, &mut touched)?;
    for change in &group.states {
        state(tx, change)?;
    }
    if let Some(floor) = &group.floor {
        place_floor(tx, floor, &mut touched)?;
    }
    for ((stream, origin), lowest_removed) in touched.0 {
        recount(tx, &stream, &origin, lowest_removed)?;
    }
    for (ledger, policy) in &group.declarations {
        tx.execute(
            "INSERT OR REPLACE INTO policies VALUES (?1, ?2)",
            params![ledger.as_str(), encoded(policy)?],
        )?;
    }
    for (name, value) in &group.notes {
        match value {
            Some(value) => tx.execute(
                "INSERT OR REPLACE INTO notes VALUES (?1, ?2)",
                params![name, encoded(value)?],
            )?,
            None => tx.execute("DELETE FROM notes WHERE name = ?1", [name])?,
        };
    }
    Ok(())
}

fn insert_events(tx: &Transaction, group: &Group, touched: &mut Touched) -> Result<(), Refused> {
    let mut held =
        tx.prepare_cached("SELECT h FROM events WHERE stream = ?1 AND origin = ?2 AND seq = ?3")?;
    let values = "VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
    let mut insert = tx.prepare_cached(&format!("INSERT INTO events ({COLUMNS}) {values}"))?;
    for event in &group.events {
        let found: Option<String> = held
            .query_row(params![event.stream, event.origin, event.seq], |r| r.get(0))
            .optional()?;
        match found {
            Some(h) if h == event.h => (),
            Some(_) => {
                return Err(Refused::Store(Error::new(
                    ErrorCode::StoreSeqConflict,
                    "two hashes at one stream position",
                )))
            }
            None => {
                Columns::of(event)?.insert(&mut insert, event)?;
                touched.added(&event.stream, &event.origin);
            }
        }
    }
    let mut aside = tx.prepare_cached(&format!(
        "INSERT OR IGNORE INTO set_aside ({COLUMNS}) {values}"
    ))?;
    for event in &group.set_aside {
        Columns::of(event)?.insert(&mut aside, event)?;
    }
    Ok(())
}

fn state(tx: &Transaction, change: &StateChange) -> Result<(), Refused> {
    let (ledger, fold) = (change.ledger.as_str(), change.fold.as_str());
    if change.reset {
        for table in ["state_rows", "state_fields"] {
            tx.execute(
                &format!("DELETE FROM {table} WHERE ledger = ?1 AND fold = ?2"),
                [ledger, fold],
            )?;
        }
    }
    tx.prepare_cached("INSERT OR REPLACE INTO folds VALUES (?1, ?2, ?3, ?4)")?
        .execute(params![
            ledger,
            fold,
            change.rule_version,
            encoded(&change.covers)?
        ])?;
    let mut drop_fields =
        tx.prepare_cached("DELETE FROM state_fields WHERE ledger = ?1 AND fold = ?2 AND key = ?3")?;
    let mut drop_row =
        tx.prepare_cached("DELETE FROM state_rows WHERE ledger = ?1 AND fold = ?2 AND key = ?3")?;
    for key in &change.remove {
        drop_fields.execute([ledger, fold, key])?;
        drop_row.execute([ledger, fold, key])?;
    }
    let mut put =
        tx.prepare_cached("INSERT OR REPLACE INTO state_rows VALUES (?1, ?2, ?3, ?4, ?5)")?;
    let mut put_field =
        tx.prepare_cached("INSERT OR REPLACE INTO state_fields VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
    for row in &change.put {
        drop_fields.execute([ledger, fold, &row.key])?;
        put.execute(params![
            ledger,
            fold,
            row.key,
            encoded(&row.value)?,
            encoded(&row.fields)?
        ])?;
        for (name, value) in &row.fields {
            let (kind, value) = field_columns(value);
            put_field.execute(params![ledger, fold, name, kind, value, row.key])?;
        }
    }
    Ok(())
}

fn place_floor(tx: &Transaction, floor: &Floor, touched: &mut Touched) -> Result<(), Refused> {
    for (writer, covered) in &floor.covers {
        let Some((origin, stream)) = writer.split_once(':') else {
            continue;
        };
        tx.execute(
            "DELETE FROM events WHERE stream = ?1 AND origin = ?2 AND seq <= ?3",
            params![stream, origin, covered],
        )?;
        touched.added(stream, origin);
    }
    tx.execute(
        "INSERT OR REPLACE INTO floors VALUES (?1, ?2)",
        params![floor.ledger.as_str(), encoded(floor)?],
    )?;
    Ok(())
}

/// The unbroken run of one writer: from what is known to be unbroken (and from the floor), over the numbers that
/// follow.
fn recount(
    tx: &Transaction,
    stream: &str,
    origin: &str,
    lowest_removed: u64,
) -> Result<(), Refused> {
    let before: u64 = tx
        .prepare_cached("SELECT held FROM writers WHERE stream = ?1 AND origin = ?2")?
        .query_row([stream, origin], |r| r.get(0))
        .optional()?
        .unwrap_or(0);
    let floor: Option<String> = tx
        .prepare_cached("SELECT record FROM floors WHERE ledger = ?1")?
        .query_row([stream], |r| r.get(0))
        .optional()?;
    let covered = match floor {
        Some(record) => {
            let floor: Floor = serde_json::from_str(&record).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            floor
                .covers
                .get(&writer_key(origin, stream))
                .copied()
                .unwrap_or(0)
        }
        None => 0,
    };
    let mut held = before.min(lowest_removed.saturating_sub(1)).max(covered);
    let mut above = tx.prepare_cached(
        "SELECT seq FROM events WHERE stream = ?1 AND origin = ?2 AND seq > ?3 ORDER BY seq",
    )?;
    let mut numbers = above.query(params![stream, origin, held])?;
    while let Some(row) = numbers.next()? {
        if row.get::<_, u64>(0)? != held + 1 {
            break;
        }
        held += 1;
    }
    if held == 0 {
        tx.execute(
            "DELETE FROM writers WHERE stream = ?1 AND origin = ?2",
            [stream, origin],
        )?;
    } else if held != before {
        tx.prepare_cached("INSERT OR REPLACE INTO writers VALUES (?1, ?2, ?3)")?
            .execute(params![stream, origin, held])?;
    }
    Ok(())
}

/// The folds a group drops and fills again.
pub fn reset_folds(group: &Group) -> BTreeSet<(&str, &str)> {
    group
        .states
        .iter()
        .filter(|change| change.reset)
        .map(|change| (change.ledger.as_str(), change.fold.as_str()))
        .collect()
}

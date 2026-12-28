//! The local-storage port of the store over SQLite: one database file in WAL mode with `synchronous=FULL`, one
//! connection per open. Events, the store's records and kept state are written in one transaction.
//!
//! Writers are not queued here. Whoever commits holds the store's short lock, which it was given to
//! [`SqliteStorage::open`] as well; SQLite's own lock does not serve waiters in order.
//!
//! A damaged event table is an error that says where the events can be refilled from. Damaged kept state reads as
//! [`Kept::Damaged`], or as an error the first time when only reading the rows shows it, and the store folds it
//! again.

mod commit;
mod error;
mod events;
mod open;
#[macro_use]
mod schema;
mod state;

#[cfg(feature = "test-support")]
pub use rusqlite;

use commit::Refused;
use error::{is_damage, Failure};
use fgos_store_core::{
    declaration::LedgerPolicy,
    envelope::Envelope,
    error::Error,
    floor::Floor,
    ledger::{writer_key, LedgerId},
    order::Positions,
    ports::{
        local::{Group, Kept, LocalStorage, Stamped},
        lock::Lock,
    },
    state::{Query, Row},
};
use rusqlite::{params, Connection, OptionalExtension, Params, TransactionBehavior};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

/// The version of the SQLite library this adapter links.
pub fn sqlite_version() -> &'static str {
    rusqlite::version()
}

pub struct SqliteStorage {
    db: Connection,
    path: PathBuf,
    refill: Vec<String>,
    created: bool,
    damaged: state::Damaged,
}

impl SqliteStorage {
    fn new(db: Connection, path: &Path, refill: Vec<String>, created: bool) -> Self {
        Self {
            db,
            path: path.to_owned(),
            refill,
            created,
            damaged: state::Damaged::new(path),
        }
    }

    /// Whether this open made the database: there was none.
    pub fn created(&self) -> bool {
        self.created
    }

    /// When the store's data was converted into this database, if it was.
    pub fn converted_at(&self) -> Result<Option<String>, Error> {
        self.one(
            "SELECT value FROM meta WHERE name = 'convertedAt'",
            [],
            |r| r.get(0),
        )
    }

    pub fn mark_converted(&mut self, lock: &dyn Lock, at: &str) -> Result<(), Error> {
        let _guard = lock.acquire()?;
        self.db
            .execute(
                "INSERT OR REPLACE INTO meta VALUES ('convertedAt', ?1)",
                [at],
            )
            .map(|_| ())
            .map_err(|e| self.failure().sql(e))
    }

    fn failure(&self) -> Failure<'_> {
        Failure::new(&self.path, &self.refill)
    }

    /// At most one row.
    fn one<T>(
        &self,
        sql: &str,
        params: impl Params,
        read: impl FnOnce(&rusqlite::Row) -> rusqlite::Result<T>,
    ) -> Result<Option<T>, Error> {
        self.db
            .prepare_cached(sql)
            .and_then(|mut statement| statement.query_row(params, read).optional())
            .map_err(|e| self.failure().sql(e))
    }

    fn many<T>(
        &self,
        sql: &str,
        params: impl Params,
        read: impl FnMut(&rusqlite::Row) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, Error> {
        self.db
            .prepare_cached(sql)
            .and_then(|mut statement| statement.query_map(params, read)?.collect())
            .map_err(|e| self.failure().sql(e))
    }

    fn record<T: DeserializeOwned>(&self, sql: &str, name: &str) -> Result<Option<T>, Error> {
        self.one(sql, [name], |r| r.get::<_, String>(0))?
            .map(|text| serde_json::from_str(&text).map_err(|e| self.failure().damaged(e)))
            .transpose()
    }

    /// The events a `WHERE` over [`events::COLUMNS`] gives.
    fn select_events(
        &self,
        table: &str,
        rest: &str,
        params: impl Params,
    ) -> Result<Vec<Envelope>, Error> {
        let sql = format!("SELECT {} FROM {table} {rest}", events::COLUMNS);
        self.many(&sql, params, events::event)
    }

    /// Reading kept rows: what cannot be read marks the fold for a rebuild.
    fn kept_rows(
        &self,
        ledger: &LedgerId,
        fold: &str,
        read: rusqlite::Result<Vec<Row>>,
    ) -> Result<Vec<Row>, Error> {
        read.map_err(|e| {
            if is_damage(&e) || lacks_table(&e) {
                self.damaged.found(ledger, fold, e)
            } else {
                self.failure().sql(e)
            }
        })
    }

    fn transaction(&mut self, group: &Group) -> Result<(), Refused> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        commit::apply(&tx, group)?;
        tx.commit()?;
        Ok(())
    }
}

fn lacks_table(error: &rusqlite::Error) -> bool {
    error.to_string().contains("no such table")
}

impl LocalStorage for SqliteStorage {
    fn clone_id(&self) -> Result<Option<String>, Error> {
        self.one("SELECT value FROM meta WHERE name = 'cloneId'", [], |r| {
            r.get(0)
        })
    }

    fn ledgers(&self) -> Result<Vec<LedgerId>, Error> {
        // Steps from one ledger to the next over the index instead of reading every event.
        let names = self.many(
            "WITH RECURSIVE of_events(name) AS (
               SELECT min(stream) FROM events
               UNION ALL
               SELECT (SELECT min(stream) FROM events WHERE stream > name) FROM of_events WHERE name IS NOT NULL)
             SELECT name FROM of_events WHERE name IS NOT NULL
             UNION SELECT ledger FROM floors",
            [],
            |r| r.get::<_, String>(0),
        )?;
        let ledgers = names
            .iter()
            .map(|name| LedgerId::parse(name))
            .collect::<Result<BTreeSet<_>, _>>()?;
        Ok(ledgers.into_iter().collect())
    }

    fn held(&self, ledger: &LedgerId) -> Result<Positions, Error> {
        let held = self.many(
            "SELECT origin, held FROM writers WHERE stream = ?1",
            [ledger.as_str()],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, u64>(1)?)),
        )?;
        Ok(held
            .into_iter()
            .map(|(origin, high)| (writer_key(&origin, ledger.as_str()), high))
            .collect())
    }

    fn events(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.select_events("events", "WHERE stream = ?1", [ledger.as_str()])
    }

    fn events_from(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error> {
        let Some((origin, stream)) = writer.split_once(':') else {
            return Ok(Vec::new());
        };
        let Ok(start) = i64::try_from(from) else {
            return Ok(Vec::new());
        };
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut events = self.select_events(
            "events",
            "WHERE stream = ?1 AND origin = ?2 AND seq >= ?3 ORDER BY seq LIMIT ?4",
            params![stream, origin, start, limit],
        )?;
        let run = events
            .iter()
            .zip(from..)
            .take_while(|(event, number)| event.seq == *number)
            .count();
        events.truncate(run);
        Ok(events)
    }

    fn set_aside(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.select_events(
            "set_aside",
            "WHERE stream = ?1 ORDER BY rowid",
            [ledger.as_str()],
        )
    }

    fn statements(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.select_events(
            "events",
            concat!("WHERE stream = ?1 AND ", statement_types!()),
            [ledger.as_str()],
        )
    }

    fn events_above(&self, ledger: &LedgerId, covers: &Positions) -> Result<Vec<Envelope>, Error> {
        // Steps from one writer to the next over the index instead of reading every event.
        let origins = self.many(
            "WITH RECURSIVE of_stream(name) AS (
               SELECT min(origin) FROM events WHERE stream = ?1
               UNION ALL
               SELECT (SELECT min(origin) FROM events WHERE stream = ?1 AND origin > name)
                 FROM of_stream WHERE name IS NOT NULL)
             SELECT name FROM of_stream WHERE name IS NOT NULL",
            [ledger.as_str()],
            |r| r.get::<_, String>(0),
        )?;
        let mut events = Vec::new();
        for origin in origins {
            let writer = writer_key(&origin, ledger.as_str());
            let covered = covers.get(&writer).copied().unwrap_or(0);
            events.extend(self.select_events(
                "events",
                "WHERE stream = ?1 AND origin = ?2 AND seq > ?3",
                params![ledger.as_str(), origin, covered],
            )?);
        }
        Ok(events)
    }

    fn latest_within(
        &self,
        ledger: &LedgerId,
        covers: &Positions,
    ) -> Result<Option<Stamped>, Error> {
        let mut statement = self
            .db
            .prepare_cached(
                "SELECT ts, origin, seq FROM events WHERE stream = ?1 \
                 ORDER BY ts DESC, origin DESC, seq DESC",
            )
            .map_err(|e| self.failure().sql(e))?;
        let mut rows = statement
            .query([ledger.as_str()])
            .map_err(|e| self.failure().sql(e))?;
        while let Some(row) = rows.next().map_err(|e| self.failure().sql(e))? {
            let origin: String = row.get(1).map_err(|e| self.failure().sql(e))?;
            let seq: u64 = row.get(2).map_err(|e| self.failure().sql(e))?;
            let writer = writer_key(&origin, ledger.as_str());
            if seq <= covers.get(&writer).copied().unwrap_or(0) {
                let ts = row.get(0).map_err(|e| self.failure().sql(e))?;
                return Ok(Some((ts, origin, seq)));
            }
        }
        Ok(None)
    }

    fn kept(&self, ledger: &LedgerId, fold: &str) -> Result<Kept, Error> {
        if self.damaged.holds(ledger.as_str(), fold) {
            return Ok(Kept::Damaged);
        }
        let read = self
            .db
            .prepare_cached(
                "SELECT rule_version, covers FROM folds WHERE ledger = ?1 AND fold = ?2",
            )
            .and_then(|mut statement| {
                statement
                    .query_row([ledger.as_str(), fold], |r| {
                        Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?))
                    })
                    .optional()
            });
        match read {
            Ok(None) => Ok(Kept::Absent),
            Ok(Some((rule_version, covers))) => Ok(match serde_json::from_str(&covers) {
                Ok(covers) => Kept::Present {
                    rule_version,
                    covers,
                },
                Err(_) => Kept::Damaged,
            }),
            Err(e) if is_damage(&e) || lacks_table(&e) => Ok(Kept::Damaged),
            Err(e) => Err(self.failure().sql(e)),
        }
    }

    fn row(&self, ledger: &LedgerId, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        let read = state::rows(
            &self.db,
            "SELECT key, value, fields FROM state_rows WHERE ledger = ?1 AND fold = ?2 AND key = ?3",
            [ledger.as_str(), fold, key]
                .map(|text| rusqlite::types::Value::Text(text.to_owned()))
                .to_vec(),
        );
        Ok(self.kept_rows(ledger, fold, read)?.pop())
    }

    fn rows(&self, ledger: &LedgerId, fold: &str, query: &Query) -> Result<Vec<Row>, Error> {
        let (sql, values) = state::select(ledger, fold, query);
        let read = state::rows(&self.db, &sql, values);
        self.kept_rows(ledger, fold, read)
    }

    fn floor(&self, ledger: &LedgerId) -> Result<Option<Floor>, Error> {
        self.record(
            "SELECT record FROM floors WHERE ledger = ?1",
            ledger.as_str(),
        )
    }

    fn policy(&self, ledger: &LedgerId) -> Result<Option<LedgerPolicy>, Error> {
        self.record(
            "SELECT policy FROM policies WHERE ledger = ?1",
            ledger.as_str(),
        )
    }

    fn note(&self, name: &str) -> Result<Option<Value>, Error> {
        self.record("SELECT value FROM notes WHERE name = ?1", name)
    }

    fn notes(&self, prefix: &str) -> Result<Vec<(String, Value)>, Error> {
        let mut found = Vec::new();
        let mut statement = self
            .db
            .prepare_cached("SELECT name, value FROM notes WHERE name >= ?1 ORDER BY name")
            .map_err(|e| self.failure().sql(e))?;
        let mut rows = statement
            .query([prefix])
            .map_err(|e| self.failure().sql(e))?;
        while let Some(row) = rows.next().map_err(|e| self.failure().sql(e))? {
            let name: String = row.get(0).map_err(|e| self.failure().sql(e))?;
            if !name.starts_with(prefix) {
                break;
            }
            if let Some(value) = self.note(&name)? {
                found.push((name, value));
            }
        }
        Ok(found)
    }

    fn commit(&mut self, group: Group) -> Result<(), Error> {
        let mut done = self.transaction(&group);
        // Kept state that is damaged in the file itself cannot be deleted row by row. It is all derived, so its
        // tables are made again; a fold this group does not fill then reads as absent.
        let rebuilds = !commit::reset_folds(&group).is_empty();
        if rebuilds
            && matches!(&done, Err(Refused::Sql(e)) if is_damage(e))
            && schema::remake_state(&self.db).is_ok()
        {
            done = self.transaction(&group);
        }
        match done {
            Ok(()) => {
                for (ledger, fold) in commit::reset_folds(&group) {
                    self.damaged.rebuilt(ledger, fold);
                }
                Ok(())
            }
            Err(Refused::Store(error)) => Err(error),
            // The damage may sit in kept state this write was adding to: it is folded again by the next write.
            Err(Refused::Sql(error)) if is_damage(&error) && !rebuilds => {
                for change in &group.states {
                    self.damaged.found(&change.ledger, &change.fold, &error);
                }
                Err(self.failure().sql(error))
            }
            Err(Refused::Sql(error)) => Err(self.failure().sql(error)),
        }
    }
}

//! The new database while it is made: filled from the source, compared with it event by event, and closed into
//! one file.

use super::source::Source;
use crate::{
    files::io_error,
    local::refill,
    rebuild::{beside, Alone},
};
use fgos_store_core::{
    declaration::LedgerPolicy,
    envelope::{line, Envelope},
    error::{invalid, Error, ErrorCode},
    ledger::{stream_key, LedgerId},
    order::Positions,
    ports::local::{Group, LocalStorage},
};
use fgos_store_sqlite::SqliteStorage;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

fn differs(detail: String) -> Error {
    Error::new(
        ErrorCode::StoreIntegrity,
        format!("the new database differs from the files: {detail}"),
    )
}

pub(crate) struct Staging {
    db: SqliteStorage,
    path: PathBuf,
}

impl Staging {
    /// A new database at `path`, where there must be nothing.
    pub(crate) fn create(path: &Path, clone_id: &str) -> Result<Self, Error> {
        if path.try_exists().map_err(|e| io_error(path, e))? {
            return Err(invalid(format!("{} exists", path.display())));
        }
        let mut db = SqliteStorage::open(path, &Alone, refill())?;
        db.commit(Group {
            clone_id: Some(clone_id.to_owned()),
            ..Group::default()
        })?;
        Ok(Self {
            db,
            path: path.to_owned(),
        })
    }

    /// Writes the events. Their ledgers were in git, so they are recorded as staying there; what a program declares
    /// goes before that record.
    pub(crate) fn add(&mut self, events: Vec<Envelope>) -> Result<(), Error> {
        let ledgers = events
            .iter()
            .map(|e| LedgerId::parse(&e.stream))
            .collect::<Result<BTreeSet<_>, _>>()?;
        self.db.commit(Group {
            declarations: ledgers
                .into_iter()
                .map(|ledger| (ledger, LedgerPolicy::TODAY))
                .collect(),
            events,
            ..Group::default()
        })
    }

    /// Compares hash and bytes of each of `events` with the database.
    pub(crate) fn require_events<'a>(
        &self,
        events: impl IntoIterator<Item = &'a Envelope>,
    ) -> Result<(), Error> {
        let mut by_ledger: BTreeMap<&str, Vec<&Envelope>> = BTreeMap::new();
        for event in events {
            by_ledger.entry(&event.stream).or_default().push(event);
        }
        for (ledger, wanted) in by_ledger {
            let held: BTreeMap<(String, u64), Envelope> = self
                .db
                .events(&LedgerId::parse(ledger)?)?
                .into_iter()
                .map(|e| ((stream_key(&e), e.seq), e))
                .collect();
            for event in wanted {
                let same = match held.get(&(stream_key(event), event.seq)) {
                    Some(found) => found.h == event.h && line(found)? == line(event)?,
                    None => false,
                };
                if !same {
                    return Err(differs(format!("{} {}", stream_key(event), event.seq)));
                }
            }
        }
        Ok(())
    }

    /// Compares the numbers: every writer is held without a gap up to what the source holds, and no other writer is.
    pub(crate) fn require_numbers(&self, source: &Source) -> Result<(), Error> {
        let mut held = Positions::new();
        for ledger in self.db.ledgers()? {
            held.extend(self.db.held(&ledger)?);
        }
        let highs = source.highs();
        if held != highs {
            return Err(differs(format!(
                "numbers: the files hold {highs:?}, the database {held:?}"
            )));
        }
        Ok(())
    }

    /// Records the instant of the conversion, from which the old files are kept for a while.
    pub(crate) fn mark_converted(&mut self, at: &str) -> Result<(), Error> {
        self.db.mark_converted(&Alone, at)
    }

    /// Closes the database, which then is all in one file.
    pub(crate) fn close(self) -> Result<(), Error> {
        let Self { db, path } = self;
        drop(db);
        if fs::metadata(beside(&path, "-wal")).is_ok_and(|m| m.len() > 0) {
            return Err(invalid("the new database was not closed into one file"));
        }
        Ok(())
    }
}

/// Removes what there is of a database being made.
pub(crate) fn remove(path: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(beside(path, suffix));
    }
}

/// Removes every database a killed run was making in `root`.
pub(crate) fn remove_stale(root: &Path) -> Result<(), Error> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(root, e)),
    };
    for entry in entries {
        let name = entry.map_err(|e| io_error(root, e))?.file_name();
        if name.to_str().is_some_and(|n| n.starts_with("convert-")) {
            let _ = fs::remove_file(root.join(name));
        }
    }
    Ok(())
}

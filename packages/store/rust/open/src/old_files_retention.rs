//! Deleting the files of the older form, and what was moved aside, once the database has held their events long
//! enough.

use crate::{
    convert::old_files,
    door::{clone_of, OpenError},
    files::{io_error, Layout, Record, DATABASE_FORM},
    hold,
    host::{self, Host},
    local::refill,
    lock::QueueLock,
};
use fgos_store_core::{
    envelope::{line, Envelope},
    error::{invalid, Error},
    ledger::{stream_key, LedgerId},
    ports::{local::LocalStorage, lock::Lock},
};
use fgos_store_sqlite::SqliteStorage;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// How long after the conversion the old files are kept.
pub const OLD_FILES_KEPT: Duration = Duration::from_secs(30 * 24 * 60 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OldFiles {
    Deleted {
        events: usize,
    },
    /// None are left, or the store is not converted or is held by the way back.
    Nothing,
    /// The 30 days are not over.
    NotDue,
    /// They hold something the database does not hold in the same bytes; all are kept.
    Kept(String),
}

/// Deletes the old files of the clone of `dir` when the conversion is 30 days old at `now` and every event they hold
/// is in the database with the same bytes. Files of old branch and local ledgers are never touched.
pub fn delete_old_files(
    dir: &Path,
    state_root: Option<&Path>,
    now: SystemTime,
) -> Result<OldFiles, OpenError> {
    let clone = clone_of(dir, state_root)?.ok_or_else(|| invalid("not in a repository"))?;
    let layout = clone.layout;
    if host::of(&layout, state_root) == Host::Other {
        return Err(invalid(
            "only the host of the clone's activated release may delete its old files",
        )
        .into());
    }
    let converted = |record: Option<Record>| record.is_some_and(|r| r.v == DATABASE_FORM);
    if !converted(Record::read(&layout)?) {
        return Ok(OldFiles::Nothing);
    }
    let _operation = hold::operation(&layout)?;
    let lock = QueueLock::plain(&layout);
    let _short = lock.acquire()?;
    if !converted(Record::read(&layout)?) || hold::held(&layout)? {
        return Ok(OldFiles::Nothing);
    }
    let Some(db) = SqliteStorage::open_read_only(&layout.database(), refill())? else {
        return Ok(OldFiles::Nothing);
    };
    let Some(at) = db
        .converted_at()?
        .and_then(|at| fgos_identity::text::iso_utc_secs(&at))
    else {
        return Ok(OldFiles::Nothing);
    };
    let age = now
        .duration_since(UNIX_EPOCH + Duration::from_secs(at))
        .unwrap_or_default();
    if age < OLD_FILES_KEPT {
        return Ok(OldFiles::NotDue);
    }
    // Everything is compared before anything is deleted.
    let mut events = 0;
    let mut due = Vec::new();
    for (ledger, ledger_dir) in old_files::ledger_dirs(&layout)? {
        let files = match old_files::read(&ledger, &ledger_dir) {
            Ok(files) => files,
            Err(error) => return Ok(OldFiles::Kept(error.to_string())),
        };
        if let Some(why) = differs(&db, &ledger, &files.events)? {
            return Ok(OldFiles::Kept(why));
        }
        events += files.events.len();
        due.push(ledger_dir);
    }
    let mut deleted = false;
    for ledger_dir in due {
        deleted |= delete(&ledger_dir)?;
    }
    deleted |= delete_replaced(&layout, &db)?;
    if !deleted {
        return Ok(OldFiles::Nothing);
    }
    hold::sync_dir(&layout.root)?;
    Ok(OldFiles::Deleted { events })
}

/// Why `db` does not hold `events` in the same bytes, `None` when it does.
fn differs(
    db: &SqliteStorage,
    ledger: &LedgerId,
    events: &[Envelope],
) -> Result<Option<String>, Error> {
    let kept: BTreeMap<(String, u64), _> = db
        .events(ledger)?
        .into_iter()
        .map(|e| ((stream_key(&e), e.seq), e))
        .collect();
    for event in events {
        let same = match kept.get(&(stream_key(event), event.seq)) {
            Some(found) => found.h == event.h && line(found)? == line(event)?,
            None => false,
        };
        if !same {
            return Ok(Some(format!(
                "the database does not hold {} {} as the files do",
                stream_key(event),
                event.seq
            )));
        }
    }
    Ok(None)
}

/// Deletes what a conversion or the way back moved aside, each entry only when `db` holds every event of it. One
/// that cannot be read, or holds something else, is kept.
fn delete_replaced(layout: &Layout, db: &SqliteStorage) -> Result<bool, Error> {
    let replaced = layout.root.join(old_files::REPLACED);
    let entries = match fs::read_dir(&replaced) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(io_error(&replaced, e)),
    };
    let mut deleted = false;
    for entry in entries {
        let path = entry.map_err(|e| io_error(&replaced, e))?.path();
        if path.extension().is_some_and(|e| e == "db") {
            if database_held(db, &path).unwrap_or(false) {
                for suffix in ["-wal", "-shm", ""] {
                    let mut file = path.clone().into_os_string();
                    file.push(suffix);
                    deleted |= remove_file(Path::new(&file))?;
                }
            }
        } else if path.is_dir() {
            deleted |= delete_moved(db, &path)?;
        }
    }
    let _ = fs::remove_dir(&replaced);
    Ok(deleted)
}

fn database_held(db: &SqliteStorage, path: &Path) -> Result<bool, Error> {
    let Some(old) = SqliteStorage::open_read_only(path, refill())? else {
        return Ok(false);
    };
    for ledger in old.ledgers()? {
        let mut events = old.events(&ledger)?;
        events.extend(old.set_aside(&ledger)?);
        if differs(db, &ledger, &events)?.is_some() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The ledger files one way back moved aside, compared whole before any is deleted.
fn delete_moved(db: &SqliteStorage, dir: &Path) -> Result<bool, Error> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io_error(dir, e))? {
        let path = entry.map_err(|e| io_error(dir, e))?.path();
        let ledger = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.replacen('+', ":", 1))
            .and_then(|name| LedgerId::parse(&name).ok());
        let Some(ledger) = ledger else {
            return Ok(false);
        };
        let Ok(files) = old_files::read(&ledger, &path) else {
            return Ok(false);
        };
        if differs(db, &ledger, &files.events)?.is_some() {
            return Ok(false);
        }
        dirs.push(path);
    }
    let mut deleted = false;
    for path in dirs {
        deleted |= delete(&path)?;
    }
    let _ = fs::remove_dir(dir);
    Ok(deleted)
}

fn remove_file(path: &Path) -> Result<bool, Error> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(path, e)),
    }
}

/// Removes the files the older releases made, and then the directories when nothing else is in them.
fn delete(dir: &Path) -> Result<bool, Error> {
    let closed = dir.join("closed");
    let mut files: Vec<PathBuf> = ["active.jsonl", "sealed.json", "hwm.json", "integrity.json"]
        .iter()
        .map(|name| dir.join(name))
        .collect();
    if let Ok(entries) = fs::read_dir(&closed) {
        for entry in entries {
            let path = entry.map_err(|e| io_error(&closed, e))?.path();
            if path.extension().is_some_and(|e| e == "jsonl") {
                files.push(path);
            }
        }
    }
    let mut deleted = false;
    for file in files {
        deleted |= remove_file(&file)?;
    }
    let _ = fs::remove_dir(&closed);
    let _ = fs::remove_dir(dir);
    Ok(deleted)
}

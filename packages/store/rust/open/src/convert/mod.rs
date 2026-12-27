//! Converting a clone's store from the older form of files into the database. An explicit operation, run once by the
//! host of the clone's activated release; opening and reading never do it.
//!
//! The events of git and of the open files are copied without any lock. Then `event-seal`, `event-append` and the
//! store's short lock are taken for what arrived since, and the write of `v: 2` into `store.json` puts the database
//! in use. Killed before that write, the files are the truth and the next run starts again; after it, done.

pub(crate) mod old_files;
mod source;
mod staging;

use crate::{
    door::{clone_of, Clone, OpenError},
    files::{io_error, Layout, Record, DATABASE_FORM},
    hold,
    host::{self, Host},
    identity,
    lock::QueueLock,
    rebuild::beside,
    runtime::new_clone_id,
};
use fgos_store_core::{
    error::{invalid, Error, ErrorCode},
    ports::lock::Lock,
};
use source::Source;
use staging::Staging;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Where a conversion is, for progress and for a test that stops it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertStep {
    /// Everything was read, without a lock.
    Read,
    /// It is in the new database and was compared.
    Copied,
    /// Writers are stopped from here.
    Locked,
    /// What arrived meanwhile is in the database too.
    Tail,
    /// The database is in its place; `store.json` still says the files.
    Installed,
    /// `store.json` says `v: 2`: converted.
    Recorded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converted {
    pub clone_id: String,
    pub events: usize,
    /// Mirrors of other machines that could not be read and are not in the database, with why.
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conversion {
    Converted(Converted),
    AlreadyConverted,
    /// No store was ever written here.
    NothingToConvert,
}

fn refused(detail: impl Into<String>) -> OpenError {
    OpenError::Failed(Error::new(ErrorCode::StoreNotConverted, detail))
}

/// The record of a clone that may be converted by this program now; `Err` inside says why there is nothing to do.
fn convertible(
    clone: &Clone,
    state_root: Option<&Path>,
) -> Result<Result<Record, Conversion>, OpenError> {
    let Some(record) = Record::read(&clone.layout)? else {
        return Ok(Err(Conversion::NothingToConvert));
    };
    if record.v == DATABASE_FORM {
        return Ok(Err(Conversion::AlreadyConverted));
    }
    if host::of(&clone.layout, state_root) != Host::Activated {
        return Err(OpenError::NotConverted(clone.layout.root.clone()));
    }
    if hold::held(&clone.layout)? {
        return Err(refused(
            "the way back holds this clone; `fgos events revert-conversion --release-hold` allows converting it again",
        ));
    }
    identity::require(&clone.layout, &record, &clone.machine)?;
    Ok(Ok(record))
}

/// Converts the store of the clone `dir` is in. `on_step` is told each step as it is reached.
pub fn convert(
    dir: &Path,
    state_root: Option<&Path>,
    on_step: &mut dyn FnMut(ConvertStep),
) -> Result<Conversion, OpenError> {
    let Some(clone) = clone_of(dir, state_root)? else {
        return Ok(Conversion::NothingToConvert);
    };
    // Looked at before anything is made, so that a program that may not convert changes nothing.
    if let Err(answer) = convertible(&clone, state_root)? {
        return Ok(answer);
    }
    let _operation = hold::operation(&clone.layout)?;
    let record = match convertible(&clone, state_root)? {
        Ok(record) => record,
        Err(answer) => return Ok(answer),
    };
    identity::remember(&clone.layout)?;
    staging::remove_stale(&clone.layout.root)?;
    let path = clone
        .layout
        .root
        .join(format!("convert-{}.db", new_clone_id()?));
    let done = copy_and_install(&clone, &record, state_root, &path, on_step);
    if done.is_err() {
        staging::remove(&path);
    }
    done.map(Conversion::Converted)
}

fn copy_and_install(
    clone: &Clone,
    record: &Record,
    state_root: Option<&Path>,
    path: &Path,
    on_step: &mut dyn FnMut(ConvertStep),
) -> Result<Converted, OpenError> {
    let mut source = Source::default();
    let events = source.advance(clone, &record.store_id)?;
    on_step(ConvertStep::Read);
    let mut staging = Staging::create(path, &record.store_id)?;
    staging.add(events)?;
    staging.require_events(source.events.values())?;
    on_step(ConvertStep::Copied);

    let _old = hold::old_locks(&clone.layout)?;
    let lock = QueueLock::plain(&clone.layout);
    let _short = lock.acquire()?;
    on_step(ConvertStep::Locked);
    // Another release may have been activated while the copy was made; it could not read what follows.
    if host::of(&clone.layout, state_root) != Host::Activated {
        return Err(OpenError::NotConverted(clone.layout.root.clone()));
    }
    if Record::read(&clone.layout)?.as_ref() != Some(record) {
        return Err(refused(
            "store.json changed while the store was being copied",
        ));
    }
    let tail = source.advance(clone, &record.store_id)?;
    source.require_whole(&record.store_id)?;
    staging.add(tail.clone())?;
    staging.require_events(&tail)?;
    staging.require_numbers(&source)?;
    staging.mark_converted(&fgos_identity::text::iso_utc_now())?;
    staging.close()?;
    on_step(ConvertStep::Tail);
    install(&clone.layout, path)?;
    on_step(ConvertStep::Installed);
    Record {
        v: DATABASE_FORM,
        ..record.clone()
    }
    .replace(&clone.layout)?;
    on_step(ConvertStep::Recorded);
    Ok(Converted {
        clone_id: record.store_id.clone(),
        events: source.events.len(),
        skipped: source.skipped_text(),
    })
}

/// Moves the new database into its place. A database already there, left by a race with an older release or by the
/// way back, is not of this conversion: it is moved aside with its log, the database before the log.
fn install(layout: &Layout, made: &Path) -> Result<(), Error> {
    let database = layout.database();
    let aside = layout.root.join(old_files::REPLACED);
    let name = format!("store-{}.db", new_clone_id()?);
    hold::private_dir(&aside)?;
    for suffix in ["", "-wal", "-shm"] {
        let from = beside(&database, suffix);
        match fs::rename(&from, beside(&aside.join(&name), suffix)) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(io_error(&from, e)),
        }
    }
    hold::sync_dir(&aside)?;
    hold::sync_dir(&layout.root)?;
    fs::rename(made, &database).map_err(|e| io_error(&database, e))?;
    staging::remove(made);
    hold::sync_dir(&layout.root)
}

/// What [`import_copy`] made.
#[derive(Debug)]
pub struct Imported {
    pub database: PathBuf,
    pub events: usize,
    pub skipped: Vec<String>,
}

/// Reads the store of the older form of the clone `dir` is in into a new database at `database`, exactly as a
/// conversion would, and changes nothing of the store. For comparing a copy of real data.
pub fn import_copy(
    dir: &Path,
    database: &Path,
    state_root: Option<&Path>,
) -> Result<Imported, OpenError> {
    let clone = clone_of(dir, state_root)?.ok_or_else(|| invalid("not in a repository"))?;
    // A copy of fetched refs alone has no record and no events of its own.
    let clone_id = match Record::read(&clone.layout)? {
        Some(record) => record.store_id,
        None => new_clone_id()?,
    };
    let mut source = Source::default();
    let events = source.advance(&clone, &clone_id)?;
    source.require_whole(&clone_id)?;
    let mut staging = Staging::create(database, &clone_id)?;
    staging.add(events)?;
    staging.require_events(source.events.values())?;
    staging.require_numbers(&source)?;
    staging.close()?;
    Ok(Imported {
        database: database.to_owned(),
        events: source.events.len(),
        skipped: source.skipped_text(),
    })
}

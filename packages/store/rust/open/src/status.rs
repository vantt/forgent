//! Which form the store of a clone is in, for a status answer and for whoever has to decide to convert.

use crate::{
    door::{clone_of, OpenError},
    files::{Record, DATABASE_FORM},
    hold,
    local::refill,
};
use fgos_store_sqlite::SqliteStorage;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreForm {
    /// No store was ever written here.
    None,
    /// The form of files of the older releases.
    Files,
    Database,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreStatus {
    pub form: StoreForm,
    /// The way back holds the clone: it is not converted again and takes no event of another clone in. In the form
    /// of the database, a way back was stopped there; the same command finishes it.
    pub held: bool,
    pub converted_at: Option<String>,
}

/// `None` outside a repository. Writes nothing.
pub fn store_status(
    dir: &Path,
    state_root: Option<&Path>,
) -> Result<Option<StoreStatus>, OpenError> {
    let Some(clone) = clone_of(dir, state_root)? else {
        return Ok(None);
    };
    let form = match Record::read(&clone.layout)? {
        None => StoreForm::None,
        Some(record) if record.v == DATABASE_FORM => StoreForm::Database,
        Some(_) => StoreForm::Files,
    };
    let mut converted_at = None;
    if form == StoreForm::Database {
        if let Some(db) = SqliteStorage::open_read_only(&clone.layout.database(), refill())? {
            converted_at = db.converted_at()?;
        }
    }
    Ok(Some(StoreStatus {
        form,
        held: hold::held(&clone.layout)?,
        converted_at,
    }))
}

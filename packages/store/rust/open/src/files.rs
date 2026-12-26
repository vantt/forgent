//! Where the files of one store are, and the record (`store.json`) that says which form the store is in.

use crate::identity;
use fgos_store_core::{
    error::{invalid, Error, ErrorCode},
    ids::valid_store_id,
};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The version of a store whose events are in the database. Version 1 is the form of files the older releases write.
pub const DATABASE_FORM: u32 = 2;

/// The store of one clone. It lives in the git common directory, which every linked worktree shares.
#[derive(Debug, Clone)]
pub struct Layout {
    pub common_dir: PathBuf,
    pub root: PathBuf,
}

impl Layout {
    pub fn new(common_dir: &Path) -> Result<Self, Error> {
        let dir = common_dir
            .canonicalize()
            .map_err(|e| Error::new(ErrorCode::StoreNoRepository, e.to_string()))?;
        Ok(Self {
            root: dir.join("fgos/events"),
            common_dir: dir,
        })
    }
    pub fn database(&self) -> PathBuf {
        self.root.join("store.db")
    }
    pub fn record(&self) -> PathBuf {
        self.root.join("store.json")
    }
    pub fn queue(&self) -> PathBuf {
        self.root.join("locks/queue")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    pub v: u32,
    /// The clone id: the writer of this clone's own events.
    pub store_id: String,
    pub machine_id: String,
    pub created_at: String,
    pub common_dir: String,
    /// The file identity of the common directory, so that a copied clone is told from a moved one.
    pub common_dir_dev_ino: String,
}

pub(crate) fn io_error(path: &Path, error: io::Error) -> Error {
    Error::new(ErrorCode::StoreIo, format!("{}: {error}", path.display()))
}

impl Record {
    /// A record for a store that is being made now.
    pub(crate) fn new(layout: &Layout, store_id: &str, machine_id: &str) -> Result<Self, Error> {
        Ok(Self {
            v: DATABASE_FORM,
            store_id: store_id.into(),
            machine_id: machine_id.into(),
            created_at: fgos_identity::text::iso_utc_now(),
            common_dir: layout
                .common_dir
                .to_str()
                .ok_or_else(|| invalid("common directory must be UTF-8"))?
                .into(),
            common_dir_dev_ino: identity::of(&layout.common_dir)?,
        })
    }

    /// `None` where there is no store.
    pub fn read(layout: &Layout) -> Result<Option<Self>, Error> {
        let path = layout.record();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io_error(&path, e)),
        };
        let record: Self = serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
        if record.v == 0 || record.v > DATABASE_FORM || !valid_store_id(&record.store_id) {
            return Err(invalid("malformed store record"));
        }
        Ok(Some(record))
    }

    fn line(&self) -> Result<Vec<u8>, Error> {
        fgos_store_core::envelope::line(self)
    }

    /// Writes the record where there is none; another process's record stays.
    pub(crate) fn install(&self, layout: &Layout) -> Result<(), Error> {
        fgos_durable_file::install_once(&layout.root, "store.json", &self.line()?)
            .map(|_| ())
            .map_err(|e| io_error(&layout.record(), e.source))
    }

    /// Writes the record over the one there. The caller holds the store's short lock.
    pub fn replace(&self, layout: &Layout) -> Result<(), Error> {
        fgos_durable_file::replace_durably(&layout.root, "store.json", &self.line()?)
            .map(|_| ())
            .map_err(|e| io_error(&layout.record(), e.source))
    }
}

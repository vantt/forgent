//! The local-storage port of an opened store. A clone that never wrote has no files: it reads as empty, and the
//! first event makes the database and the record. A record without its database is never read as empty.

use crate::{
    files::{io_error, Layout, Record},
    host::{self, Host},
    identity,
    lock::QueueLock,
    runtime::new_clone_id,
};
use fgos_store_core::{
    declaration::LedgerPolicy,
    envelope::Envelope,
    error::{Error, ErrorCode},
    floor::Floor,
    ledger::LedgerId,
    order::Positions,
    ports::{
        local::{Group, Kept, LocalStorage, Stamped},
        lock::Lock,
    },
    state::{Query, Row},
};
use fgos_store_sqlite::SqliteStorage;
use serde_json::Value;
use std::{
    cell::{Ref, RefCell, RefMut},
    fs,
    path::PathBuf,
    rc::Rc,
};

/// Where a damaged or missing database can be filled from, for its error.
pub(crate) fn refill() -> Vec<String> {
    vec!["refs/fgos/events/* of this clone and of its remote (store.remote), by `fgos events rebuild`".to_owned()]
}

pub(crate) fn needs_rebuild() -> Error {
    Error::new(
        ErrorCode::StoreIntegrity,
        format!(
            "store.json names a database that is not there, which is never read as empty; `fgos events rebuild` fills a new one from {}",
            refill().join(", ")
        ),
    )
}

pub(crate) struct Local {
    pub(crate) layout: Layout,
    state_root: Option<PathBuf>,
    writable: bool,
    pub(crate) machine: String,
    lock: Rc<QueueLock>,
    db: RefCell<Option<SqliteStorage>>,
    /// Declarations recorded before there was a database.
    declarations: RefCell<Vec<(LedgerId, LedgerPolicy)>>,
}

impl Local {
    pub(crate) fn new(
        layout: Layout,
        state_root: Option<PathBuf>,
        writable: bool,
        machine: String,
        lock: Rc<QueueLock>,
    ) -> Self {
        Self {
            layout,
            state_root,
            writable,
            machine,
            lock,
            db: RefCell::new(None),
            declarations: RefCell::default(),
        }
    }

    fn exists(&self) -> Result<bool, Error> {
        let path = self.layout.database();
        match fs::metadata(&path) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(io_error(&path, e)),
        }
    }

    /// Opens the database for this program. `create` makes one where there is none; else one that is gone by now
    /// is an error, looked at under the lock so that no empty database takes the place of a lost one.
    fn connect(&self, create: bool) -> Result<(), Error> {
        let path = self.layout.database();
        let db = if self.writable {
            let _guard = self.lock.acquire()?;
            if !create && !self.exists()? {
                return Err(needs_rebuild());
            }
            Some(SqliteStorage::open(&path, self.lock.as_ref(), refill())?)
        } else {
            SqliteStorage::open_read_only(&path, refill())?
        };
        *self.db.borrow_mut() = db;
        self.lock.opened_database();
        Ok(())
    }

    /// The database, once there is one; another process may have made it since this one opened.
    pub(crate) fn database(&self) -> Result<Option<Ref<'_, SqliteStorage>>, Error> {
        if self.db.borrow().is_none() {
            if self.exists()? {
                self.connect(false)?;
            } else if Record::read(&self.layout)?.is_some() {
                return Err(needs_rebuild());
            }
        }
        Ok(Ref::filter_map(self.db.borrow(), Option::as_ref).ok())
    }

    fn read<T: Default>(
        &self,
        read: impl FnOnce(&SqliteStorage) -> Result<T, Error>,
    ) -> Result<T, Error> {
        match self.database()? {
            Some(db) => read(&db),
            None => Ok(T::default()),
        }
    }

    pub(crate) fn database_mut(&self) -> Result<Option<RefMut<'_, SqliteStorage>>, Error> {
        drop(self.database()?);
        Ok(RefMut::filter_map(self.db.borrow_mut(), Option::as_mut).ok())
    }

    fn clone_id(&self) -> Result<Option<String>, Error> {
        // The record is the id of a store whose first commit did not happen.
        match self.read(|db| db.clone_id())? {
            Some(id) => Ok(Some(id)),
            None => Ok(Record::read(&self.layout)?.map(|record| record.store_id)),
        }
    }

    /// Called under the store's lock.
    fn commit(&self, mut group: Group) -> Result<(), Error> {
        if self.database()?.is_none() {
            // A floor is another clone's history: a new clone has nothing else of what is under it.
            if group.events.is_empty() && group.set_aside.is_empty() && group.floor.is_none() {
                // Nothing to keep yet; the declarations go with the first event.
                self.declarations
                    .borrow_mut()
                    .append(&mut group.declarations);
                return Ok(());
            }
            // A store made by another release's program is one the activated release refuses.
            if Record::read(&self.layout)?.is_none()
                && host::of(&self.layout, self.state_root.as_deref()) == Host::Other
            {
                return Err(Error::new(
                    ErrorCode::StoreNotConverted,
                    "this clone's activated release is another program; only it makes the store here",
                ));
            }
            fs::create_dir_all(&self.layout.root).map_err(|e| io_error(&self.layout.root, e))?;
            // The entries of the new directories have to be on disk as well as what is in them.
            let above = self.layout.root.parent();
            for dir in above.into_iter().chain([self.layout.common_dir.as_path()]) {
                fgos_durable_file::sync_directory(dir).map_err(|e| io_error(dir, e))?;
            }
            self.connect(true)?;
        }
        let kept = self.read(|db| db.clone_id())?;
        let record = Record::read(&self.layout)?;
        let clone = match kept
            .clone()
            .or_else(|| record.as_ref().map(|r| r.store_id.clone()))
            .or_else(|| group.clone_id.clone())
        {
            Some(clone) => clone,
            None => new_clone_id()?,
        };
        // Before the events: a store of the older form that appeared meanwhile refuses here, and nothing is
        // answered as written.
        if record.is_none() {
            identity::remember(&self.layout)?;
            Record::new(&self.layout, &clone, &self.machine)?.install(&self.layout)?;
            let installed = Record::read(&self.layout)?.ok_or_else(needs_rebuild)?;
            if installed.v != crate::files::DATABASE_FORM || installed.store_id != clone {
                return Err(Error::new(
                    ErrorCode::StoreMoved,
                    "another store was made here while this one was being made",
                ));
            }
            self.lock.made_record(&clone);
        }
        if kept.is_none() {
            group.clone_id = Some(clone);
        }
        let renamed = group.clone_id.clone();
        group
            .declarations
            .append(&mut self.declarations.borrow_mut());
        match self.database_mut()? {
            Some(mut db) => db.commit(group),
            None => Err(needs_rebuild()),
        }?;
        if renamed.is_some() {
            self.follow_database()?;
        }
        Ok(())
    }

    /// A closed clone id is committed to the database first: the record follows it, here and at the next open of a
    /// program that was killed in between.
    pub(crate) fn follow_database(&self) -> Result<(), Error> {
        let Some(clone) = self.read(|db| db.clone_id())? else {
            return Ok(());
        };
        if Record::read(&self.layout)?.is_none_or(|record| record.store_id == clone) {
            return Ok(());
        }
        let _guard = self.lock.acquire()?;
        let clone = self.read(|db| db.clone_id())?.unwrap_or(clone);
        if let Some(mut record) = Record::read(&self.layout)? {
            if record.store_id != clone {
                record.store_id = clone.clone();
                record.replace(&self.layout)?;
                self.lock.made_record(&clone);
            }
        }
        Ok(())
    }
}

/// The port over one [`Local`], which the opened store also looks into.
pub(crate) struct Port(pub(crate) Rc<Local>);

impl LocalStorage for Port {
    fn clone_id(&self) -> Result<Option<String>, Error> {
        self.0.clone_id()
    }
    fn ledgers(&self) -> Result<Vec<LedgerId>, Error> {
        self.0.read(|db| db.ledgers())
    }
    fn held(&self, ledger: &LedgerId) -> Result<Positions, Error> {
        self.0.read(|db| db.held(ledger))
    }
    fn events(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.0.read(|db| db.events(ledger))
    }
    fn events_from(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error> {
        self.0.read(|db| db.events_from(writer, from, limit))
    }
    fn set_aside(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.0.read(|db| db.set_aside(ledger))
    }
    fn statements(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.0.read(|db| db.statements(ledger))
    }
    fn events_above(&self, ledger: &LedgerId, covers: &Positions) -> Result<Vec<Envelope>, Error> {
        self.0.read(|db| db.events_above(ledger, covers))
    }
    fn latest_within(
        &self,
        ledger: &LedgerId,
        covers: &Positions,
    ) -> Result<Option<Stamped>, Error> {
        self.0.read(|db| db.latest_within(ledger, covers))
    }
    fn kept(&self, ledger: &LedgerId, fold: &str) -> Result<Kept, Error> {
        match self.0.database()? {
            Some(db) => db.kept(ledger, fold),
            None => Ok(Kept::Absent),
        }
    }
    fn row(&self, ledger: &LedgerId, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        self.0.read(|db| db.row(ledger, fold, key))
    }
    fn rows(&self, ledger: &LedgerId, fold: &str, query: &Query) -> Result<Vec<Row>, Error> {
        self.0.read(|db| db.rows(ledger, fold, query))
    }
    fn floor(&self, ledger: &LedgerId) -> Result<Option<Floor>, Error> {
        self.0.read(|db| db.floor(ledger))
    }
    fn policy(&self, ledger: &LedgerId) -> Result<Option<LedgerPolicy>, Error> {
        self.0.read(|db| db.policy(ledger))
    }
    fn note(&self, name: &str) -> Result<Option<Value>, Error> {
        self.0.read(|db| db.note(name))
    }
    fn notes(&self, prefix: &str) -> Result<Vec<(String, Value)>, Error> {
        self.0.read(|db| db.notes(prefix))
    }
    fn commit(&mut self, group: Group) -> Result<(), Error> {
        self.0.commit(group)
    }
}

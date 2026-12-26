//! The one door: a program's entry opens the store of the clone a directory is in, and hands components an open
//! [`Ledger`].

use crate::{
    files::{Layout, Record, DATABASE_FORM},
    hold, identity,
    local::{needs_rebuild, Local, Port},
    lock::{QueueLock, Shared},
    runtime::{SystemClock, SystemRandom},
};
use fgos_git::{GitDriver, Inspect, RepoHandle, ResolveRepo};
use fgos_store_core::{
    declaration::{Declarations, LedgerPolicy},
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::LedgerId,
    order::Positions,
    ports::{
        ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
        lock::Lock,
        mask::Masker,
    },
    state::{FoldRule, Query, Row},
    store::{Accepted, OpenLedger, Ports, Store},
};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

/// What the program knows about its ledgers and hands in.
#[derive(Default)]
pub struct Setup {
    pub declarations: Declarations,
    pub rules: Vec<Box<dyn FoldRule>>,
    /// Where the machine's state is; `None` is the machine's state root.
    pub state_root: Option<PathBuf>,
}

/// What opening for writing also needs.
pub struct Writer {
    /// The name events carry in `src`.
    pub name: String,
    /// Every payload passes through it before it is hashed and stored.
    pub masker: Box<dyn Masker>,
}

/// Why a store was not opened.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    /// The store is in the form of files; only the conversion moves it into the database, never an open.
    #[error("store-not-converted: {0} holds a store of the older form; the activated release converts it, so activate that release again (`fgctl upgrade --from <release>`)")]
    NotConverted(PathBuf),
    /// The record is there and the database is not.
    #[error("{0}")]
    NeedsRebuild(Error),
    #[error(transparent)]
    Failed(#[from] Error),
}

/// The clone a directory is in.
pub(crate) struct Clone {
    pub(crate) driver: GitDriver,
    pub(crate) repo: RepoHandle,
    pub(crate) layout: Layout,
    pub(crate) machine: String,
}

fn failed(error: impl std::fmt::Debug) -> Error {
    Error::new(ErrorCode::StoreIo, format!("{error:?}"))
}

/// `None` when `dir` is in no repository.
pub(crate) fn clone_of(dir: &Path, state_root: Option<&Path>) -> Result<Option<Clone>, Error> {
    let state = state_root.map_or_else(|| fgos_holder_lock::state_root().0, Path::to_owned);
    let driver = GitDriver::new(&state).map_err(failed)?;
    let repo = match driver.resolve_repo(dir, dir).map_err(failed)? {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => return Ok(None),
    };
    let layout = Layout::new(repo.common_dir())?;
    let machine = match driver.machine_id(&repo).map_err(failed)? {
        Some(fact) => String::from_utf8(fact.value).map_err(failed)?,
        None => fgos_identity::machine::read(&state)
            .map_err(|e| Error::new(ErrorCode::StoreMachineId, e.to_string()))?,
    };
    if !fgos_identity::machine::valid_machine_id(&machine) {
        return Err(Error::new(ErrorCode::StoreMachineId, "invalid machine id"));
    }
    Ok(Some(Clone {
        driver,
        repo,
        layout,
        machine,
    }))
}

/// An opened store.
pub struct OpenStore {
    pub(crate) store: Store,
    pub(crate) local: Rc<Local>,
    pub(crate) lock: Rc<QueueLock>,
    pub(crate) dir: PathBuf,
    pub(crate) state_root: Option<PathBuf>,
}

/// Opens for reading: nothing is written, also where nothing can be written. `None` outside a repository.
pub fn open_for_reading(dir: &Path, setup: Setup) -> Result<Option<OpenStore>, OpenError> {
    open(dir, setup, None)
}

/// Opens for reading and writing. A clone that never wrote gets no file until its first event.
pub fn open_for_writing(
    dir: &Path,
    setup: Setup,
    writer: Writer,
) -> Result<Option<OpenStore>, OpenError> {
    open(dir, setup, Some(writer))
}

fn open(dir: &Path, setup: Setup, writer: Option<Writer>) -> Result<Option<OpenStore>, OpenError> {
    let Some(clone) = clone_of(dir, setup.state_root.as_deref())? else {
        return Ok(None);
    };
    let record = Record::read(&clone.layout)?;
    if let Some(record) = &record {
        if record.v != DATABASE_FORM {
            return Err(OpenError::NotConverted(clone.layout.root.clone()));
        }
        identity::require(&clone.layout, record, &clone.machine)?;
        if !clone.layout.database().try_exists().map_err(failed)? {
            return Err(OpenError::NeedsRebuild(needs_rebuild()));
        }
    }
    let lock = Rc::new(QueueLock::of_opened(
        &clone.layout,
        record.as_ref().map(|r| r.store_id.clone()),
    ));
    let local = Rc::new(Local::new(
        clone.layout.clone(),
        setup.state_root.clone(),
        writer.is_some(),
        clone.machine.clone(),
        lock.clone(),
    ));
    // A damaged database is said at the open, not at the first read.
    drop(local.database()?);
    if record.is_some() && writer.is_some() {
        identity::remember(&clone.layout)?;
    }
    let ports = Ports {
        local: Box::new(Port(local.clone())),
        lock: Box::new(Shared(lock.clone())),
        clock: Box::new(SystemClock),
        random: Box::new(SystemRandom),
    };
    let store = match writer {
        Some(writer) => Store::open_for_writing(
            ports,
            setup.declarations,
            setup.rules,
            &writer.name,
            writer.masker,
        )?,
        None => Store::open_for_reading(ports, setup.declarations, setup.rules)?,
    };
    Ok(Some(OpenStore {
        store,
        local,
        lock,
        dir: dir.to_owned(),
        state_root: setup.state_root,
    }))
}

impl OpenStore {
    /// The ledger of this name, ready to use.
    pub fn ledger(&mut self, name: &str) -> Result<OpenedLedger<'_>, Error> {
        let id = LedgerId::parse(name)?;
        Ok(OpenedLedger(self.store.ledger(&id)?))
    }

    /// `None` before the first write.
    pub fn clone_id(&self) -> Result<Option<String>, Error> {
        self.store.clone_id()
    }

    pub fn policy(&self, ledger: &LedgerId) -> Result<LedgerPolicy, Error> {
        self.store.policy(ledger)
    }

    pub fn held(&self) -> Result<Positions, Error> {
        self.store.held()
    }

    /// The core's store, for what carries events between machines.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Whether events of other clones are taken in; the way back stops that.
    pub fn receiving(&self) -> Result<bool, Error> {
        Ok(!hold::held(&self.local.layout)?)
    }

    /// Writes events other clones wrote. While the way back holds the store, those of other clones are left out,
    /// which [`Self::receiving`] tells.
    pub fn receive(&mut self, events: &[Envelope]) -> Result<Accepted, Error> {
        // The marker is read under the same take of the lock as the write, so nothing of another clone arrives after
        // the marker was made.
        let lock = self.lock.clone();
        let _guard = lock.acquire()?;
        if self.receiving()? {
            return once_more(|| self.store.receive(events));
        }
        let own = self.store.clone_id()?;
        let own: Vec<Envelope> = events
            .iter()
            .filter(|e| own.as_deref() == Some(e.origin.as_str()))
            .cloned()
            .collect();
        once_more(|| self.store.receive(&own))
    }
}

/// Damaged kept state is found by the call that reads it, which the adapter remembers; the same call made again
/// folds it from the events. Damaged events give the same error again.
fn once_more<T>(mut call: impl FnMut() -> Result<T, Error>) -> Result<T, Error> {
    match call() {
        Err(error) if error.code == ErrorCode::StoreIntegrity => call(),
        answer => answer,
    }
}

/// The ledger handed to a component.
pub struct OpenedLedger<'a>(OpenLedger<'a>);

impl Ledger for OpenedLedger<'_> {
    fn id(&self) -> &LedgerId {
        self.0.id()
    }
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        once_more(|| self.0.append(events))
    }
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        once_more(|| self.0.append_after(read_to, check))
    }
    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        self.0.read(after)
    }
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        once_more(|| self.0.get(fold, key))
    }
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        once_more(|| self.0.select(fold, query))
    }
}

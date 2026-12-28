//! The one door: a program's entry opens the store of the clone a directory is in, and hands components an open
//! [`Ledger`].

use crate::{
    files::{Layout, Record, DATABASE_FORM},
    hold, identity,
    local::{needs_rebuild, Local, Port},
    lock::{QueueLock, Shared},
    runtime::{SystemClock, SystemRandom},
    sync::{self, Outward},
};
use fgos_config::store::StoreConfig;
use fgos_git::{GitDriver, Inspect, RepoHandle, ResolveRepo};
use fgos_store_core::{
    declaration::{Declarations, Durable, Keep, LedgerPolicy, Override, Reach, Window},
    envelope::Envelope,
    error::{Error, ErrorCode},
    floor::Floor,
    ledger::{writer_key, LedgerId},
    order::Positions,
    ports::{
        ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
        local::LocalStorage,
        lock::Lock,
        mask::Masker,
    },
    state::{FoldRule, Query, Row},
    store::Declared,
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
    /// The lock the machine's message bus holds while it accepts items. `None` sends nothing over the link.
    pub link: Option<PathBuf>,
}

/// What opening for writing also needs.
pub struct Writer {
    /// The name events carry in `src`.
    pub name: String,
    /// Every payload passes through it before it is hashed and stored.
    pub masker: Box<dyn Masker>,
}

impl Writer {
    /// A writer with no masking of its own; the project's declared secrets are masked for every writer.
    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            masker: Box::new(|text: &str| text.to_owned()),
        }
    }
}

/// `masker`, after the declared secrets of the project `dir` is in are masked: masking never depends on the caller.
/// The set comes from the project config; a clone outside a project checkout has none.
fn project_masked(dir: &Path, masker: Box<dyn Masker>) -> Result<Box<dyn Masker>, OpenError> {
    let Some(root) = fgos_git::main_checkout_root(dir).map_err(|e| failed(e.cause))? else {
        return Ok(masker);
    };
    let secrets = fgos_config::secrets_seam::project_redaction(&root);
    Ok(Box::new(move |text: &str| masker.mask(&secrets.mask(text))))
}

/// `declarations` with the durable place and retention the project set for its own ledgers (`store.ledgers`). One
/// the ledger does not allow is left out, and a config that cannot be read changes nothing: an open never fails
/// for it, and `config check` is what names it.
fn overridden(layout: &Layout, mut declarations: Declarations) -> Declarations {
    let Some(root) = layout.common_dir.parent() else {
        return declarations;
    };
    let Ok(config) = StoreConfig::read_project(root, |key| std::env::var(key).ok(), false) else {
        return declarations;
    };
    for (name, entry) in config.ledgers {
        let Ok(ledger) = LedgerId::parse(&name) else {
            continue;
        };
        let _ = declarations.override_ledger(
            ledger,
            Override {
                durable: if entry.durable_git {
                    Durable::Git
                } else {
                    Durable::None
                },
                keep: entry.keep_days.map_or(Keep::Forever, Keep::Days),
            },
        );
    }
    declarations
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

/// A config another process wrote while Git read it keeps its own code: a background child skips on it.
fn git_refused(error: fgos_git::OperationError) -> Error {
    let code = if crate::locate::is_config_race(&error.cause) {
        ErrorCode::StoreConfigRaced
    } else {
        ErrorCode::StoreIo
    };
    Error::new(code, format!("{error:?}"))
}

/// `None` when `dir` is in no repository.
pub(crate) fn clone_of(dir: &Path, state_root: Option<&Path>) -> Result<Option<Clone>, Error> {
    let state = state_root.map_or_else(|| fgos_holder_lock::state_root().0, Path::to_owned);
    let driver = GitDriver::new(&state).map_err(failed)?;
    let repo = match driver.resolve_repo(dir, dir).map_err(git_refused)? {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => return Ok(None),
    };
    let layout = Layout::new(repo.common_dir())?;
    let configured = driver.machine_id(&repo).map_err(git_refused)?;
    let machine = crate::locate::machine_id(configured.map(|fact| fact.value), &state)?;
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
    /// The `git-window` ledgers this program declares.
    pub(crate) windows: Vec<(LedgerId, Window)>,
    link: Option<PathBuf>,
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
    let declarations = overridden(&clone.layout, setup.declarations);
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
        local.follow_database()?;
    }
    let windows = declarations
        .windows()
        .filter_map(|id| Some((id.clone(), declarations.window(id)?)))
        .collect();
    let ports = Ports {
        local: Box::new(Port(local.clone())),
        lock: Box::new(Shared(lock.clone())),
        clock: Box::new(SystemClock),
        random: Box::new(SystemRandom),
    };
    let store = match writer {
        Some(writer) => Store::open_for_writing(
            ports,
            declarations,
            setup.rules,
            &writer.name,
            project_masked(dir, writer.masker)?,
        )?,
        None => Store::open_for_reading(ports, declarations, setup.rules)?,
    };
    Ok(Some(OpenStore {
        store,
        local,
        lock,
        dir: dir.to_owned(),
        state_root: setup.state_root,
        windows,
        link: setup.link,
    }))
}

impl OpenStore {
    /// The ledger of this name, ready to use.
    pub fn ledger(&mut self, name: &str) -> Result<OpenedLedger<'_>, Error> {
        let id = LedgerId::parse(name)?;
        let travels = self.store.policy(&id)?.sync == Reach::Peers;
        let outward = self.link.as_ref().filter(|_| travels).map(|bus| Sending {
            bus: bus.clone(),
            local: self.local.clone(),
            lock: self.lock.clone(),
        });
        Ok(OpenedLedger {
            ledger: self.store.ledger(&id)?,
            outward,
        })
    }

    /// The way items leave this clone now; `None` while there is none.
    pub(crate) fn outward(&self) -> Result<Option<Outward<'_>>, Error> {
        let Some(bus) = &self.link else {
            return Ok(None);
        };
        Ok(Outward::of(
            bus,
            &self.local.layout,
            &self.lock,
            self.store.clone_id()?,
        ))
    }

    /// Changes the measurements of the link under the store's lock.
    pub(crate) fn outward_state(
        &mut self,
        change: impl FnOnce(&mut sync::State),
    ) -> Result<(), Error> {
        let lock = self.lock.clone();
        let _guard = lock.acquire()?;
        let mut state = sync::read_state(&self.local.layout.root)?;
        change(&mut state);
        sync::write_state(&self.local.layout.root, &state)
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
        let accepted = {
            let _guard = lock.acquire()?;
            if self.receiving()? {
                once_more(|| self.store.receive(events))?
            } else {
                let own = self.store.clone_id()?;
                let own: Vec<Envelope> = events
                    .iter()
                    .filter(|e| own.as_deref() == Some(e.origin.as_str()))
                    .cloned()
                    .collect();
                once_more(|| self.store.receive(&own))?
            }
        };
        self.announce(&accepted.written)?;
        Ok(accepted)
    }

    /// Takes another clone's floor; nothing while the way back holds the store.
    pub fn receive_floor(&mut self, floor: &Floor) -> Result<Accepted, Error> {
        let lock = self.lock.clone();
        let accepted = {
            let _guard = lock.acquire()?;
            if !self.receiving()? {
                return Ok(Accepted::default());
            }
            once_more(|| self.store.receive_floor(floor))?
        };
        self.announce(&accepted.written)?;
        Ok(accepted)
    }

    /// Declares the clone `lost` gone for good from number `from` on; see [`Store::declare_lost`].
    pub fn declare_lost(
        &mut self,
        lost: &str,
        from: u64,
        reason: &str,
    ) -> Result<Vec<Declared>, Error> {
        self.store.declare_lost(lost, from, reason)
    }

    /// The events of `ledger` the consumer `name` has not taken yet.
    pub fn untaken(&self, name: &str, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.store.untaken(name, ledger)
    }

    /// Whether the consumer `name` ever took anything of `ledger`.
    pub fn has_taken(&self, name: &str, ledger: &LedgerId) -> Result<bool, Error> {
        self.store.has_taken(name, ledger)
    }

    pub fn take(
        &mut self,
        name: &str,
        ledger: &LedgerId,
        events: &[Envelope],
    ) -> Result<(), Error> {
        self.store.take(name, ledger, events)
    }
}

/// What a write of an opened ledger needs to send what it wrote.
struct Sending {
    bus: PathBuf,
    local: Rc<Local>,
    lock: Rc<QueueLock>,
}

impl Sending {
    /// After the write is answered and its lock released. A failure changes nothing for the writer.
    fn send(&self, ack: &Ack) {
        let Some(outward) = Outward::of(
            &self.bus,
            &self.local.layout,
            &self.lock,
            Some(ack.origin.clone()),
        ) else {
            return;
        };
        let writer = writer_key(&ack.origin, &ack.stream);
        let count = usize::try_from(ack.last_seq - ack.first_seq + 1).unwrap_or(usize::MAX);
        if let Ok(events) = Port(self.local.clone()).events_from(&writer, ack.first_seq, count) {
            outward.written(&events);
        }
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
pub struct OpenedLedger<'a> {
    ledger: OpenLedger<'a>,
    outward: Option<Sending>,
}

impl Ledger for OpenedLedger<'_> {
    fn id(&self) -> &LedgerId {
        self.ledger.id()
    }
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        let ack = once_more(|| self.ledger.append(events))?;
        if let Some(outward) = &self.outward {
            outward.send(&ack);
        }
        Ok(ack)
    }
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        let written = once_more(|| self.ledger.append_after(read_to, check))?;
        if let (Written::Appended(ack), Some(outward)) = (&written, &self.outward) {
            outward.send(ack);
        }
        Ok(written)
    }
    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        self.ledger.read(after)
    }
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        once_more(|| self.ledger.get(fold, key))
    }
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        once_more(|| self.ledger.select(fold, query))
    }
}

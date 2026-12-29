//! One ledger of the clone a directory is in, for a program that hands a component a ledger to keep. It owns its
//! opened stores: a read opens the store for reading, which writes nothing and works where nothing can be written,
//! and only a write opens it for writing.

use crate::door::{open_for_reading, open_for_writing, OpenError, OpenStore, Setup, Writer};
use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::LedgerId,
    order::Positions,
    ports::ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
    split::Split,
    state::{Query, Row},
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};

/// The declarations and rules of the program, built anew for each store it opens.
pub type SetupOf = fn() -> Result<Setup, Error>;

pub struct CloneLedger {
    dir: PathBuf,
    state_root: Option<PathBuf>,
    setup: SetupOf,
    id: LedgerId,
    writer: String,
    reader: RefCell<OpenStore>,
    writing: Option<RefCell<OpenStore>>,
}

/// The ledger `new` of a component whose events were in `old`, read as one with it; `None` outside a repository.
/// `moved` says which of the two is written: `new` once every machine reads it.
pub fn split_ledger(
    dir: &Path,
    state_root: Option<&Path>,
    setup: SetupOf,
    old: &str,
    new: &str,
    writer: &str,
    moved: bool,
) -> Result<Option<Split>, OpenError> {
    let open = |name| CloneLedger::open(dir, state_root, setup, name, writer);
    let (Some(old), Some(new)) = (open(old)?, open(new)?) else {
        return Ok(None);
    };
    Ok(Some(Split::new(Box::new(old), Box::new(new), moved)))
}

/// An open failure as the one error of the ledger port, under the store's own codes.
pub fn open_failure(error: OpenError) -> Error {
    match error {
        OpenError::NotConverted(root) => Error::new(
            ErrorCode::StoreNotConverted,
            format!(
                "{} holds a store of the older form; the activated release converts it, so activate that release again (`fgctl upgrade --from <release>`)",
                root.display()
            ),
        ),
        OpenError::NeedsRebuild(error) | OpenError::Failed(error) => error,
    }
}

impl CloneLedger {
    /// `None` outside a repository. `writer` is the name the events of this ledger's writes carry.
    pub fn open(
        dir: &Path,
        state_root: Option<&Path>,
        setup: SetupOf,
        ledger: &str,
        writer: &str,
    ) -> Result<Option<Self>, OpenError> {
        let id = LedgerId::parse(ledger)?;
        let mut given = setup()?;
        given.state_root = state_root.map(Path::to_owned);
        let Some(reader) = open_for_reading(dir, given)? else {
            return Ok(None);
        };
        Ok(Some(Self {
            dir: dir.to_owned(),
            state_root: state_root.map(Path::to_owned),
            setup,
            id,
            writer: writer.to_owned(),
            reader: RefCell::new(reader),
            writing: None,
        }))
    }

    /// The writer of this clone's own events; `None` before the first write.
    pub fn clone_id(&self) -> Result<Option<String>, Error> {
        self.current().borrow().clone_id()
    }

    /// What the last sync of this clone did.
    pub fn sync_record(&self) -> Result<crate::SyncRecord, Error> {
        self.current().borrow().sync_record()
    }

    /// The events of this ledger the consumer `name` has not taken, and whether it ever took one.
    pub fn untaken(&self, name: &str) -> Result<(Vec<Envelope>, bool), Error> {
        let store = self.current().borrow();
        Ok((
            store.untaken(name, &self.id)?,
            store.has_taken(name, &self.id)?,
        ))
    }

    pub fn take(&mut self, name: &str, events: &[Envelope]) -> Result<(), Error> {
        let id = self.id.clone();
        self.for_writing()?.take(name, &id, events)
    }

    fn current(&self) -> &RefCell<OpenStore> {
        self.writing.as_ref().unwrap_or(&self.reader)
    }

    fn for_writing(&mut self) -> Result<&mut OpenStore, Error> {
        if self.writing.is_none() {
            let mut given = (self.setup)()?;
            given.state_root = self.state_root.clone();
            let store = open_for_writing(&self.dir, given, Writer::named(&self.writer))
                .map_err(open_failure)?
                .ok_or_else(|| Error::new(ErrorCode::StoreNoRepository, "not a repository"))?;
            self.writing = Some(RefCell::new(store));
        }
        Ok(self.writing.as_mut().expect("opened above").get_mut())
    }
}

impl Ledger for CloneLedger {
    fn id(&self) -> &LedgerId {
        &self.id
    }
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        let id = self.id.clone();
        self.for_writing()?.ledger(id.as_str())?.append(events)
    }
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        let id = self.id.clone();
        self.for_writing()?
            .ledger(id.as_str())?
            .append_after(read_to, check)
    }
    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        self.current()
            .borrow_mut()
            .ledger(self.id.as_str())?
            .read(after)
    }
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        self.current()
            .borrow_mut()
            .ledger(self.id.as_str())?
            .get(fold, key)
    }
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        self.current()
            .borrow_mut()
            .ledger(self.id.as_str())?
            .select(fold, query)
    }
}

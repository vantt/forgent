//! The store's short lock: a first-come-first-served queue beside the database. Every write passes through it, so
//! this is also where a program that opened before a conversion, a way back or a rebuild is stopped.

use crate::{
    files::{Layout, Record, DATABASE_FORM},
    locate::{is_private, prepare_directories},
};
use fgos_holder_lock::{
    fair::{FairError, FairPlace, FairQueue},
    port::HoldersList,
};
use fgos_store_core::{
    error::{Error, ErrorCode},
    ports::lock::{Lock, LockGuard},
};
use std::{
    cell::{Cell, RefCell},
    path::Path,
    rc::Rc,
    time::Duration,
};

/// How long a writer waits for its turn before it is refused. Writers hold the lock for one commit.
const WAIT: Duration = Duration::from_secs(5);

/// What tells one file from another one put at the same path.
type FileId = (u64, u64);

/// `None` when there is no file, or where the platform keeps an open database from being replaced.
fn file_id(path: &Path) -> Option<FileId> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

/// What the holder of an opened store expects to find on disk.
struct Opened {
    layout: Layout,
    store_id: RefCell<Option<String>>,
    database: Cell<Option<FileId>>,
}

pub(crate) struct QueueLock {
    queue: FairQueue,
    opened: Option<Opened>,
    held: Cell<bool>,
}

struct Turn<'a> {
    held: &'a Cell<bool>,
    _place: FairPlace,
}
impl LockGuard for Turn<'_> {}
impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.held.set(false);
    }
}

/// Taken again by the holder: the queue serves each caller once, so the second take is nothing.
struct Nested;
impl LockGuard for Nested {}

impl QueueLock {
    /// The queue alone, for whoever changes the store's record or files.
    pub(crate) fn plain(layout: &Layout) -> Self {
        Self {
            queue: FairQueue::new(layout.queue()),
            opened: None,
            held: Cell::new(false),
        }
    }

    /// The lock of an opened store: each take checks that the store opened is still the one in use.
    pub(crate) fn of_opened(layout: &Layout, store_id: Option<String>) -> Self {
        Self {
            opened: Some(Opened {
                layout: layout.clone(),
                store_id: RefCell::new(store_id),
                database: Cell::new(None),
            }),
            ..Self::plain(layout)
        }
    }

    /// Called by the holder that made the record: the opened store is now this one.
    pub(crate) fn made_record(&self, store_id: &str) {
        if let Some(opened) = &self.opened {
            *opened.store_id.borrow_mut() = Some(store_id.to_owned());
        }
    }

    /// Called once the database is open: from then on a write is refused if another file takes its place.
    pub(crate) fn opened_database(&self) {
        if let Some(opened) = &self.opened {
            opened.database.set(file_id(&opened.layout.database()));
        }
    }

    /// Whoever may write into the lock directory can take or drop another writer's turn, so it has to be private.
    /// A missing one is made private here rather than left to the queue, which would follow the umask.
    fn private_lock_dir(&self) -> Result<(), Error> {
        let Some(opened) = &self.opened else {
            return Ok(());
        };
        let dir = opened.layout.root.join("locks");
        match std::fs::symlink_metadata(&dir) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                prepare_directories(&opened.layout).map(drop)
            }
            Ok(meta) if meta.is_dir() && is_private(&dir, &meta) => Ok(()),
            _ => Err(Error::new(
                ErrorCode::StoreLockDirInvalid,
                format!(
                    "{} must be an existing {} directory; run fgos doctor --fix (store-lock-dirs)",
                    dir.display(),
                    if cfg!(windows) {
                        "private (no write access for other accounts)"
                    } else {
                        "0700"
                    }
                ),
            )),
        }
    }

    fn check(&self) -> Result<(), Error> {
        let Some(opened) = &self.opened else {
            return Ok(());
        };
        let moved = |detail: &str| {
            Err(Error::new(
                ErrorCode::StoreMoved,
                format!("{detail} since this program opened the store; open it again"),
            ))
        };
        let record = Record::read(&opened.layout)?;
        let mut expected = opened.store_id.borrow_mut();
        match record {
            None if expected.is_some() => return moved("store.json was removed"),
            None => (),
            Some(record) if record.v != DATABASE_FORM => {
                return moved(&format!("store.json now says v {}", record.v))
            }
            Some(record) => {
                if expected.as_ref().is_some_and(|id| *id != record.store_id) {
                    return moved("the store was rebuilt under a new clone id");
                }
                *expected = Some(record.store_id);
            }
        }
        if let Some(database) = opened.database.get() {
            if file_id(&opened.layout.database()) != Some(database) {
                return moved("the database was removed or replaced");
            }
        }
        Ok(())
    }
}

/// Who is at the front of the queue, in words.
fn holder_of(queue: &FairQueue) -> String {
    let holders = match queue.front_holders() {
        Some(HoldersList::List(holders)) => holders,
        Some(HoldersList::Unlistable(why)) => return format!("the holder cannot be listed: {why}"),
        None => Vec::new(),
    };
    let named: Vec<String> = holders
        .iter()
        .map(|holder| {
            let pid = holder.pid;
            match fgos_process::facts::command_name_of(pid) {
                Some(name) => format!("pid {pid} ({name})"),
                None => format!("pid {pid}"),
            }
        })
        .collect();
    if named.is_empty() {
        "the holder left just now".to_owned()
    } else {
        format!("held by {}", named.join(", "))
    }
}

impl Lock for QueueLock {
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error> {
        if self.held.get() {
            return Ok(Box::new(Nested));
        }
        self.private_lock_dir()?;
        let place = self.queue.acquire(WAIT).map_err(|error| match error {
            FairError::Timeout { .. } => Error::new(
                ErrorCode::StoreLockTimeout,
                format!("{error}; {}", holder_of(&self.queue)),
            ),
            _ => Error::new(ErrorCode::StoreIo, error.to_string()),
        })?;
        self.check()?;
        self.held.set(true);
        Ok(Box::new(Turn {
            held: &self.held,
            _place: place,
        }))
    }
}

/// The same lock in the ports of a store and beside it.
pub(crate) struct Shared(pub(crate) Rc<QueueLock>);

impl Lock for Shared {
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error> {
        self.0.acquire()
    }
}

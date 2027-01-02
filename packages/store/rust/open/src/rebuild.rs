//! Filling a store whose database is gone or damaged, from its durable place. The new database is built beside the
//! old one, under a new clone id, and moved into place whole: numbers this clone acknowledged after its last push
//! may exist on other machines and are never given out again. Nothing of the old files is deleted.

use crate::{
    door::{clone_of, OpenError, Setup, Writer},
    durable::{configured_remote, git_place, note, take_all, value, Pulled},
    files::{io_error, Layout, Record, DATABASE_FORM},
    hold,
    host::{self, Host},
    identity,
    local::refill,
    lock::QueueLock,
    runtime::{new_clone_id, SystemClock, SystemRandom},
};
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    floor::Floor,
    ledger::LedgerId,
    ports::{
        local::{Group, LocalStorage},
        lock::{Lock, LockGuard},
        window::{Listing, Unusable, WindowContent, WindowName, WindowPlace, WindowRef},
    },
    store::{Ports, Store, FORMER_IDS},
};
use fgos_store_git::{local_events, tips, GitWindows, WINDOW_REF_PREFIX};
use fgos_store_sqlite::SqliteStorage;
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

/// Nothing else opens the database being built.
pub(crate) struct Alone;
impl LockGuard for Alone {}
impl Lock for Alone {
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error> {
        Ok(Box::new(Alone))
    }
}

#[derive(Debug)]
pub struct Rebuilt {
    pub clone_id: String,
    pub pulled: Pulled,
    /// Window refs that could not be used, and what was left undone.
    pub warnings: Vec<String>,
    /// The files of the old store, moved aside.
    pub aside: Vec<PathBuf>,
}

pub(crate) fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    name.into()
}

/// Whether the database opens and every event of it reads; `false` only for one that is gone or damaged. Any other
/// failure, a newer schema or a disk that does not answer, is no reason to replace it. Called under the store's lock.
fn whole(layout: &Layout) -> Result<bool, Error> {
    let path = layout.database();
    if !path.try_exists().map_err(|e| io_error(&path, e))? {
        return Ok(false);
    }
    let read = SqliteStorage::open(&path, &Alone, refill()).and_then(|db| {
        for ledger in db.ledgers()? {
            db.events(&ledger)?;
        }
        Ok(())
    });
    match read {
        Ok(()) => Ok(true),
        Err(error) if error.code == ErrorCode::StoreIntegrity => Ok(false),
        Err(error) => Err(error),
    }
}

fn require_broken(layout: &Layout) -> Result<(), Error> {
    if whole(layout)? {
        return Err(invalid(
            "the database is whole; there is nothing to rebuild",
        ));
    }
    Ok(())
}

/// A rebuild takes in what other clones wrote, which the way back forbids while it holds the store.
fn require_not_held(layout: &Layout) -> Result<(), Error> {
    if hold::held(layout)? {
        return Err(invalid(
            "the way back holds this clone; finish it or release the hold first",
        ));
    }
    Ok(())
}

/// Rebuilds the store of the clone of `dir`. `None` outside a repository. A durable place that cannot be read
/// leaves everything as it is.
pub fn rebuild(dir: &Path, setup: Setup, writer: Writer) -> Result<Option<Rebuilt>, OpenError> {
    let Some(clone) = clone_of(dir, setup.state_root.as_deref())? else {
        return Ok(None);
    };
    let layout = clone.layout;
    let record = Record::read(&layout)?.ok_or_else(|| invalid("there is no store to rebuild"))?;
    if record.v != DATABASE_FORM {
        return Err(OpenError::NotConverted(layout.root));
    }
    identity::require(&layout, &record, &clone.machine)?;
    if host::of(&layout, setup.state_root.as_deref()) == Host::Other {
        return Err(
            invalid("only the host of the clone's activated release may run a rebuild").into(),
        );
    }
    require_not_held(&layout)?;
    let lock = QueueLock::plain(&layout);
    {
        let _guard = lock.acquire()?;
        require_broken(&layout)?;
    }
    let clone_id = new_clone_id()?;
    let fresh = layout.root.join(format!("rebuild-{clone_id}.db"));
    let former = former_ids(&layout, &record);
    let built = build(&fresh, &clone_id, &former, dir, setup, writer);
    let (pulled, warnings) = match built {
        Ok(built) => built,
        Err(error) => {
            remove_built(&fresh);
            return Err(error.into());
        }
    };
    let _guard = lock.acquire()?;
    require_not_held(&layout)?;
    // Another rebuild may have finished meanwhile.
    if Record::read(&layout)?.as_ref() != Some(&record) || whole(&layout)? {
        remove_built(&fresh);
        return Err(invalid("the store changed while it was being rebuilt").into());
    }
    let aside = swap(&layout, &record, &clone_id, &fresh)?;
    Ok(Some(Rebuilt {
        clone_id,
        pulled,
        warnings,
        aside,
    }))
}

/// The ids the rebuilt store wrote under before: the old one, and those the old database still tells.
fn former_ids(layout: &Layout, record: &Record) -> BTreeSet<String> {
    let old = SqliteStorage::open_read_only(&layout.database(), refill())
        .ok()
        .flatten();
    let mut ids = old
        .as_ref()
        .and_then(|db| note::<BTreeSet<String>>(db, FORMER_IDS).ok())
        .unwrap_or_default();
    // The record may name an id the database already left.
    ids.extend(old.and_then(|db| db.clone_id().ok().flatten()));
    ids.insert(record.store_id.clone());
    ids
}

fn build(
    fresh: &Path,
    clone_id: &str,
    former: &BTreeSet<String>,
    dir: &Path,
    setup: Setup,
    writer: Writer,
) -> Result<(Pulled, Vec<String>), Error> {
    let windowed: Vec<LedgerId> = setup.declarations.windows().cloned().collect();
    let mut local = SqliteStorage::open(fresh, &Alone, refill())?;
    local.commit(Group {
        clone_id: Some(clone_id.to_owned()),
        notes: vec![(FORMER_IDS.to_owned(), value(former)?)],
        ..Group::default()
    })?;
    let setup_state = setup.state_root.clone();
    let mut place = git_place(dir, setup_state.as_deref(), clone_id, None)?;
    let ports = Ports {
        local: Box::new(local),
        lock: Box::new(Alone),
        clock: Box::new(SystemClock),
        random: Box::new(SystemRandom),
    };
    let mut store = Store::open_for_writing(
        ports,
        setup.declarations,
        setup.rules,
        &writer.name,
        writer.masker,
    )?;
    // What was sealed here and never pushed is on this machine's own ref only.
    let clone = clone_of(dir, setup_state.as_deref())?
        .ok_or_else(|| Error::new(ErrorCode::StoreNoRepository, "not a repository"))?;
    let sealed = local_events(&clone.driver, &clone.repo, &clone.machine)?;
    let mut pulled = take_all(&mut store, &mut place, sealed)?;
    let mut warnings = Vec::new();
    if windowed.is_empty() {
        return Ok((pulled, warnings));
    }
    let remote = configured_remote(&clone.layout)?;
    let local_refs = tips(&clone.driver, &clone.repo, WINDOW_REF_PREFIX)?;
    let open = || -> Result<GitWindows, Error> {
        let clone = clone_of(dir, setup_state.as_deref())?
            .ok_or_else(|| Error::new(ErrorCode::StoreNoRepository, "not a repository"))?;
        GitWindows::open(
            clone.driver,
            clone.repo,
            &clone.machine,
            &remote,
            fgos_identity::text::iso_utc_secs,
        )
    };
    let mut own = OwnRefs {
        place: open()?,
        refs: local_refs,
    };
    let mut far = open()?;
    for ledger in &windowed {
        // This clone's own refs first: what was never pushed is only there, and a look at the far side drops the
        // local ref of one that is gone from it. The pass over the far side then notes what is published.
        let places: [&mut dyn WindowPlace; 2] = [&mut own, &mut far];
        for place in places {
            let passed = store.window_pass(ledger, place, false)?;
            pulled.stored += passed.taken.stored;
            pulled.set_aside.extend(passed.taken.set_aside);
            warnings.extend(passed.warnings);
        }
    }
    warnings.sort();
    warnings.dedup();
    Ok((pulled, warnings))
}

/// The window refs this clone holds locally, pushed or not, read as a window place. Nothing is written through it.
struct OwnRefs {
    place: GitWindows,
    /// Full ref name to tip.
    refs: std::collections::BTreeMap<String, String>,
}

impl WindowPlace for OwnRefs {
    fn machine(&self) -> &str {
        self.place.machine()
    }

    fn refresh(&mut self, ledger: &LedgerId) -> Result<Listing, Error> {
        self.mirrored(ledger)
    }

    fn mirrored(&self, ledger: &LedgerId) -> Result<Listing, Error> {
        let slug = WindowName::new(ledger, 0, self.machine())?.slug;
        let mut listing = Listing::default();
        for (full, tip) in &self.refs {
            match full
                .strip_prefix(WINDOW_REF_PREFIX)
                .and_then(WindowName::parse)
            {
                Some(name) if name.slug == slug && name.machine == self.machine() => {
                    listing.refs.push(WindowRef {
                        name,
                        tip: tip.clone(),
                    })
                }
                Some(_) => (),
                None => listing.refused.push(Unusable {
                    reference: full.clone(),
                    code: ErrorCode::StoreRefTampered,
                    detail: "not a window ref name".into(),
                }),
            }
        }
        Ok(listing)
    }

    fn read(&self, reference: &WindowRef) -> Result<WindowContent, Error> {
        self.place.read(reference)
    }

    fn append(
        &mut self,
        _: &LedgerId,
        _: u64,
        _: Option<&Floor>,
        _: &[Envelope],
    ) -> Result<WindowRef, Error> {
        Err(invalid("the local window refs are only read"))
    }

    fn delete(&mut self, _: &WindowRef) -> Result<bool, Error> {
        Err(invalid("the local window refs are only read"))
    }
}

fn remove_built(fresh: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(beside(fresh, suffix));
    }
}

/// Moves the old files aside and the built database into their place. Called under the store's lock. Killed before
/// the built database is in place, the store has none and the rebuild is run again; killed after, the next open
/// makes the record follow it. The old database goes aside before its log, so it is never opened without the commits
/// still in that log.
fn swap(
    layout: &Layout,
    record: &Record,
    clone_id: &str,
    fresh: &Path,
) -> Result<Vec<PathBuf>, Error> {
    // The built database is moved alone, so all of it has to be in the one file.
    if fs::metadata(beside(fresh, "-wal")).is_ok_and(|m| m.len() > 0) {
        return Err(invalid("the rebuilt database was not closed into one file"));
    }
    let database = layout.database();
    let lost = beside(&database, &format!(".lost-{clone_id}"));
    let mut aside = Vec::new();
    for suffix in ["", "-wal", "-shm"] {
        let (from, to) = (beside(&database, suffix), beside(&lost, suffix));
        match fs::rename(&from, &to) {
            Ok(()) => aside.push(to),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(io_error(&from, e)),
        }
    }
    let sync =
        || fgos_durable_file::sync_directory(&layout.root).map_err(|e| io_error(&layout.root, e));
    sync()?;
    fs::rename(fresh, &database).map_err(|e| io_error(&database, e))?;
    remove_built(fresh);
    sync()?;
    Record {
        store_id: clone_id.to_owned(),
        ..record.clone()
    }
    .replace(layout)?;
    Ok(aside)
}

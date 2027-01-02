//! The way back: from the database to the form of files an older release reads. Git's format never changed, so git
//! carries the events. Killed at any step, the clone is converted or not, and the same call finishes or refuses.

use crate::{
    convert::old_files,
    door::{clone_of, open_for_reading, Clone, OpenError, OpenStore, Setup},
    files::{io_error, Record, DATABASE_FORM},
    hold,
    host::{self, Host},
    identity,
    lock::QueueLock,
    runtime::new_clone_id,
};
use fgos_git::{drain_ref_chains, RefFamily};
use fgos_store_core::{
    declaration::Durable,
    envelope::{line, Envelope},
    error::{invalid, Error, ErrorCode},
    ledger::{stream_key, writer_key, LedgerId},
    order::Positions,
    ports::{
        durable::{Batch, DurablePlace, Refusal},
        local::LocalStorage,
        lock::Lock,
    },
};
use fgos_store_git::{local_ref, local_tip, open_log, EventRefs, GitPlace};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

/// Rounds of the push that another writer of the same ref beat.
const PUSH_ROUNDS: usize = 5;
const DRAIN_WAIT_MS: u64 = 30_000;

/// Where the way back is, for progress and for a test that stops it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevertStep {
    /// Origin answered and every ledger is on git.
    Checked,
    /// The hold marker is there: no event of another clone comes in from here.
    Held,
    /// Git holds every event the store held then.
    Pushed,
    /// Writers are stopped from here.
    Locked,
    /// The files of one ledger are in their place.
    Placed,
    /// `store.json` says `v: 1`.
    Recorded,
    /// Claims, presence and mail bodies are free for the older release.
    Drained,
}

#[derive(Debug, Default)]
pub struct Reverted {
    /// Events pushed to git by this run.
    pub pushed: usize,
    /// Own events written after the push, now in the open files.
    pub open: usize,
    /// Events that lost their number to another one; they stay in the database file and are not in git.
    pub set_aside: usize,
    /// Ref records the older release may still be refused by, each with why.
    pub left_chains: Vec<String>,
    /// Ledgers whose git history has a number declared lost: the older release refuses to read them.
    pub unreadable: Vec<LedgerId>,
    /// Window ledgers the files do not carry: an older release does not know them. Their events stay in the
    /// database file, and what was not published yet is published after the next conversion.
    pub windows_left: Vec<LedgerId>,
}

fn refused(detail: impl Into<String>) -> Error {
    invalid(format!("the way back is refused: {}", detail.into()))
}

/// Takes the store of the clone of `dir` back to the older form. `ref_families` are the claim, presence and mail-body
/// families of the host; `setup` carries the declarations that say which ledger is on git.
pub fn revert_conversion(
    dir: &Path,
    setup: Setup,
    ref_families: &'static [RefFamily],
    on_step: &mut dyn FnMut(RevertStep),
) -> Result<Reverted, OpenError> {
    let state_root = setup.state_root.clone();
    let clone = clone_of(dir, state_root.as_deref())?.ok_or_else(|| refused("not a repository"))?;
    let may = |clone: &Clone| -> Result<Record, OpenError> {
        let record = Record::read(&clone.layout)?.ok_or_else(|| refused("there is no store"))?;
        if host::of(&clone.layout, state_root.as_deref()) != Host::Activated {
            return Err(
                refused("only the host of the clone's activated release may run it").into(),
            );
        }
        identity::require(&clone.layout, &record, &clone.machine)?;
        if record.v != DATABASE_FORM && !hold::held(&clone.layout)? {
            return Err(refused("the store was not converted").into());
        }
        Ok(record)
    };
    may(&clone)?;
    let _operation = hold::operation(&clone.layout)?;
    let record = may(&clone)?;
    let mut done = Reverted::default();
    if record.v == DATABASE_FORM {
        if let Err(error) = back_to_files(dir, setup, &clone, &record, on_step, &mut done) {
            // Still converted: as it was, and taking events in again.
            if Record::read(&clone.layout)?.is_some_and(|r| r.v == DATABASE_FORM) {
                let lock = QueueLock::plain(&clone.layout);
                let _short = lock.acquire()?;
                hold::clear(&clone.layout)?;
            }
            return Err(error);
        }
    }
    let seal = clone.layout.root.join("locks/event-seal.lock");
    let drained = drain_ref_chains(
        &clone.driver,
        &clone.repo,
        ref_families,
        &seal,
        None,
        DRAIN_WAIT_MS,
    )
    .map_err(|e| {
        Error::new(
            ErrorCode::StoreIo,
            format!(
                "the store is back; finishing the ref records failed, run the way back again: {}",
                e.cause
            ),
        )
    })?;
    done.left_chains = drained.left;
    on_step(RevertStep::Drained);
    Ok(done)
}

fn back_to_files(
    dir: &Path,
    setup: Setup,
    clone: &Clone,
    record: &Record,
    on_step: &mut dyn FnMut(RevertStep),
    done: &mut Reverted,
) -> Result<(), OpenError> {
    let layout = &clone.layout;
    let windowed: BTreeSet<LedgerId> = setup.declarations.windows().cloned().collect();
    let store = open_for_reading(dir, setup)?.ok_or_else(|| refused("not a repository"))?;
    done.windows_left = ledgers(&store)?
        .into_iter()
        .filter(|ledger| windowed.contains(ledger))
        .collect();
    for ledger in carried(&store, &windowed)? {
        if store.policy(&ledger)?.durable != Durable::Git {
            return Err(refused(format!(
                "the ledger {ledger} is not kept in git, so git cannot carry it back"
            ))
            .into());
        }
    }
    // The database's id: a program killed while it closed one may have left the record behind.
    let own = store.clone_id()?.unwrap_or_else(|| record.store_id.clone());
    let mut place = store.durable_place()?;
    place
        .refresh()
        .map_err(|e| refused(format!("origin does not answer: {e}")))?;
    on_step(RevertStep::Checked);
    {
        hold::lock_dirs(layout)?;
        let _append = hold::append_lock(layout)?;
        let lock = QueueLock::plain(layout);
        let _short = lock.acquire()?;
        hold::set(layout)?;
    }
    on_step(RevertStep::Held);

    done.pushed = push(&store, &mut place)?;
    // What git holds. It only grows from here.
    let there = place.held()?;
    require_on_git(&store, &there, &own, &windowed)?;
    // Read once here, so that only what was added is read while writers wait.
    let mut refs = EventRefs::default();
    refs.advance(&clone.driver, &clone.repo, &clone.machine)?;
    on_step(RevertStep::Pushed);

    let _old = hold::old_locks(layout)?;
    let lock = QueueLock::plain(layout);
    let _short = lock.acquire()?;
    on_step(RevertStep::Locked);
    if Record::read(layout)?.as_ref() != Some(record) || !hold::held(layout)? {
        return Err(refused("the store changed while it was being pushed").into());
    }
    require_on_git(&store, &there, &own, &windowed)?;
    // No publication runs now: the ref's commit and what is behind it stay as read. A sync may have published more
    // of this clone's events since the push, and the files have to agree with the ref.
    refs.advance(&clone.driver, &clone.repo, &clone.machine)?;
    let tip = local_tip(&clone.driver, &clone.repo, &clone.machine)?;
    let tails = own_tails(&store, &refs, &there, &own, &windowed)?;
    done.open = tails.values().map(|tail| tail.open.len()).sum();
    done.set_aside = set_aside(&store)?;
    done.unreadable = holed(&store)?;
    done.unreadable.retain(|ledger| !windowed.contains(ledger));
    write_files(clone, &tails, tip.as_ref().map(|oid| oid.as_str()), on_step)?;
    Record {
        v: 1,
        store_id: own,
        ..record.clone()
    }
    .replace(layout)?;
    on_step(RevertStep::Recorded);
    Ok(())
}

fn ledgers(store: &OpenStore) -> Result<Vec<LedgerId>, Error> {
    match store.local.database()? {
        Some(db) => db.ledgers(),
        None => Ok(Vec::new()),
    }
}

/// The ledgers the files of the older form carry: every one but the window ledgers.
fn carried(store: &OpenStore, windowed: &BTreeSet<LedgerId>) -> Result<Vec<LedgerId>, Error> {
    let mut held = ledgers(store)?;
    held.retain(|ledger| !windowed.contains(ledger));
    Ok(held)
}

/// The ledgers that lack a number a declaration waives.
fn holed(store: &OpenStore) -> Result<Vec<LedgerId>, Error> {
    let declared = store.store().declared_lost()?;
    let Some(db) = store.local.database()? else {
        return Ok(Vec::new());
    };
    let mut ledgers = BTreeSet::new();
    for (ledger, lost) in declared {
        let held: BTreeSet<(String, u64)> = db
            .events(&ledger)?
            .iter()
            .map(|e| (stream_key(e), e.seq))
            .collect();
        if (lost.from..=lost.highest).any(|n| !held.contains(&(lost.writer.clone(), n))) {
            ledgers.insert(ledger);
        }
    }
    Ok(ledgers.into_iter().collect())
}

fn set_aside(store: &OpenStore) -> Result<usize, Error> {
    let Some(db) = store.local.database()? else {
        return Ok(0);
    };
    let mut count = 0;
    for ledger in db.ledgers()? {
        count += db.set_aside(&ledger)?.len();
    }
    Ok(count)
}

/// Pushes what git lacks, without any lock of the store. Answers how many events that was.
fn push(store: &OpenStore, place: &mut GitPlace) -> Result<usize, Error> {
    let mut due: Vec<Batch> = store.store().due_for_durable(&place.held()?)?;
    let pushed = due.iter().map(|b| b.events.len()).sum();
    let mut round = 0;
    while !due.is_empty() {
        round += 1;
        let taken = place.take(&due)?;
        let beaten = |r: &Refusal| {
            matches!(
                r.code,
                ErrorCode::StorePushRejectedNonFastForward | ErrorCode::StoreRefMoved
            )
        };
        if let Some(refusal) = taken
            .refused
            .iter()
            .find(|r| round >= PUSH_ROUNDS || !beaten(r))
        {
            return Err(refused(format!(
                "git did not take the events of {}: {}: {}",
                refusal.writer,
                refusal.code.as_str(),
                refusal.detail
            )));
        }
        due.retain(|batch| taken.refused.iter().any(|r| r.writer == batch.writer));
    }
    Ok(pushed)
}

/// Every event of another clone has to be in git already: nothing else would carry it to the older release. An own
/// event above what git holds goes into the open files.
fn require_on_git(
    store: &OpenStore,
    there: &Positions,
    own: &str,
    windowed: &BTreeSet<LedgerId>,
) -> Result<(), Error> {
    let Some(db) = store.local.database()? else {
        return Ok(());
    };
    let own = format!("{own}:");
    for ledger in carried(store, windowed)? {
        let events = db.events(&ledger)?;
        // Read after the events: writers may still be appending here, and the unbroken run only grows.
        let held = db.held(&ledger)?;
        for event in events {
            let writer = stream_key(&event);
            if event.seq <= there.get(&writer).copied().unwrap_or(0) {
                continue;
            }
            let unbroken = held.get(&writer).copied().unwrap_or(0);
            if !writer.starts_with(&own) || event.seq > unbroken {
                return Err(refused(format!(
                    "{writer} {} is here and not in git",
                    event.seq
                )));
            }
        }
    }
    Ok(())
}

/// The own events of one ledger: how far the local event ref holds them, and those after.
struct Tail {
    writer: String,
    pushed: u64,
    open: Vec<Envelope>,
}

/// By ledger, for every ledger this clone wrote or has a directory of.
fn own_tails(
    store: &OpenStore,
    refs: &EventRefs,
    there: &Positions,
    clone_id: &str,
    windowed: &BTreeSet<LedgerId>,
) -> Result<BTreeMap<LedgerId, Tail>, Error> {
    let mut wanted: Vec<LedgerId> = old_files::ledger_dirs(&store.local.layout)?
        .into_iter()
        .map(|(ledger, _)| ledger)
        .collect();
    wanted.extend(ledgers(store)?);
    wanted.retain(|ledger| !windowed.contains(ledger));
    let mut tails = BTreeMap::new();
    let db = store.local.database()?;
    for ledger in wanted {
        let writer = writer_key(clone_id, ledger.as_str());
        let held = match &db {
            Some(db) => db.held(&ledger)?.get(&writer).copied().unwrap_or(0),
            None => 0,
        };
        let pushed = refs.own_high(&writer);
        if there.get(&writer).copied().unwrap_or(0) > pushed {
            return Err(refused(format!(
                "origin holds more of {writer} than the local event ref; run a sync first"
            )));
        }
        let open = match &db {
            Some(db) if held > pushed => db.events_from(&writer, pushed + 1, usize::MAX)?,
            _ => Vec::new(),
        };
        tails.insert(
            ledger,
            Tail {
                writer,
                pushed,
                open,
            },
        );
    }
    Ok(tails)
}

fn move_aside(from: &Path, to: &Path) -> Result<(), Error> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(from, e)),
    }
}

/// Puts the files of the older form in place, ledger by ledger. What was there, from before the conversion or from a
/// run that was killed, is moved aside first, so no event is twice in one log and nothing is deleted.
fn write_files(
    clone: &Clone,
    tails: &BTreeMap<LedgerId, Tail>,
    tip: Option<&str>,
    on_step: &mut dyn FnMut(RevertStep),
) -> Result<(), Error> {
    let root = &clone.layout.root;
    let replaced = root.join(old_files::REPLACED);
    let aside = replaced.join(new_clone_id()?);
    let aside_of_new = root.join("revert-staging");
    let put = |dir: &Path, name: &str, bytes: &[u8]| -> Result<(), Error> {
        fgos_durable_file::replace_durably(dir, name, bytes)
            .map(|_| ())
            .map_err(|e| io_error(&dir.join(name), e.source))
    };
    let reference = local_ref(&clone.machine);
    for (ledger, tail) in tails {
        let name = old_files::dir_name(ledger);
        let target = root.join(&name);
        let staged = aside_of_new.join(&name);
        let saved = aside.join(&name);
        for dir in [&target, &staged, &replaced, &aside, &saved] {
            hold::private_dir(dir)?;
        }
        let mut files: Vec<&str> = Vec::new();
        if !tail.open.is_empty() {
            put(&staged, "active.jsonl", &open_log::batch(&tail.open)?)?;
            files.push("active.jsonl");
        }
        let last = tail.open.last().map_or(tail.pushed, |e| e.seq);
        if last > 0 {
            let hint = serde_json::json!({ "lastSeq": last });
            put(&staged, "hwm.json", &line(&hint)?)?;
            files.push("hwm.json");
        }
        if tail.pushed > 0 {
            let commit = tip.ok_or_else(|| {
                refused(format!(
                    "git holds events of this clone and {reference} is not here; run a sync first"
                ))
            })?;
            let receipt = serde_json::json!({
                "lastSeq": tail.pushed,
                "commit": commit,
                "ref": reference,
                "sha256": "",
                "firstSeq": 0,
                "cover": { (tail.writer.as_str()): tail.pushed },
                "certified": [],
            });
            put(&staged, "sealed.json", &line(&receipt)?)?;
            files.push("sealed.json");
        }
        for old in [
            "active.jsonl",
            "closed",
            "sealed.json",
            "hwm.json",
            "integrity.json",
        ] {
            move_aside(&target.join(old), &saved.join(old))?;
        }
        hold::private_dir(&target.join("closed"))?;
        for file in files {
            fs::rename(staged.join(file), target.join(file))
                .map_err(|e| io_error(&target.join(file), e))?;
        }
        for dir in [&target, &saved, &aside, &replaced, root] {
            hold::sync_dir(dir)?;
        }
        on_step(RevertStep::Placed);
    }
    let _ = fs::remove_dir_all(&aside_of_new);
    Ok(())
}

/// Removes the hold marker, so that the clone may be converted again and takes events in. `false` when it had none.
pub fn release_hold(dir: &Path, state_root: Option<&Path>) -> Result<bool, OpenError> {
    let clone = clone_of(dir, state_root)?.ok_or_else(|| invalid("not in a repository"))?;
    if host::of(&clone.layout, state_root) == Host::Other {
        return Err(refused("only the host of the clone's activated release may run it").into());
    }
    if !hold::held(&clone.layout)? {
        return Ok(false);
    }
    let _operation = hold::operation(&clone.layout)?;
    let lock = QueueLock::plain(&clone.layout);
    let _short = lock.acquire()?;
    hold::clear(&clone.layout)?;
    Ok(true)
}

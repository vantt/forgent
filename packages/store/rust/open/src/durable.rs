//! The durable place of an opened store, and taking in what it holds. No network call here is made under the
//! store's lock.

use crate::{
    door::{clone_of, OpenStore},
    files::Layout,
    runtime::new_clone_id,
    sync::now_ms,
};
use fgos_config::store::StoreConfig;
use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    order::Positions,
    ports::{
        durable::{DurablePlace, Refusal},
        local::{Group, LocalStorage},
        lock::Lock,
    },
    store::Store,
};
use fgos_store_git::GitPlace;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Notes of the store: the furthest the durable place was seen to hold each writer, and the writers of the last
/// look whose copy was not there as before.
pub(crate) const HELD_NOTE: &str = "durable-held";
const SKIPPED_NOTE: &str = "durable-skipped";

/// A writer, or a whole machine when no writer of it is known, whose copy in the durable place was not used.
/// A warning: what this store holds is read as before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skipped {
    pub writer: String,
    pub code: String,
    pub detail: String,
}

impl From<Refusal> for Skipped {
    fn from(refusal: Refusal) -> Self {
        Self {
            writer: refusal.writer,
            code: refusal.code.as_str().into(),
            detail: refusal.detail,
        }
    }
}

#[derive(Debug, Default)]
pub struct Pulled {
    pub stored: usize,
    /// Events whose number is held by another hash. They are kept beside their ledger.
    pub set_aside: Vec<Envelope>,
    pub skipped: Vec<Skipped>,
}

/// `store.remote` of the project of the clone.
pub(crate) fn configured_remote(layout: &Layout) -> Result<String, Error> {
    // The config files are those of the main checkout, which holds the common directory.
    let root = layout.common_dir.parent().unwrap_or(&layout.common_dir);
    Ok(
        StoreConfig::read_project(root, |key| std::env::var(key).ok(), false)
            .map_err(|e| Error::new(ErrorCode::StoreIo, format!("store.remote: {e:?}")))?
            .remote,
    )
}

/// The git place of the clone of `dir`, for the writer `clone_id`; `remote` is `store.remote` when not named.
pub(crate) fn git_place(
    dir: &Path,
    state_root: Option<&Path>,
    clone_id: &str,
    remote: Option<&str>,
) -> Result<GitPlace, Error> {
    let clone = clone_of(dir, state_root)?
        .ok_or_else(|| Error::new(ErrorCode::StoreNoRepository, "not a repository"))?;
    let remote = match remote {
        Some(remote) => remote.to_owned(),
        None => configured_remote(&clone.layout)?,
    };
    GitPlace::open(
        clone.driver,
        clone.repo,
        &clone.machine,
        clone_id,
        &remote,
        fgos_identity::text::iso_utc_secs,
    )
}

/// What this store holds at a writer's number.
pub(crate) type Ours<'a> = dyn Fn(&str, u64) -> Result<Option<String>, Error> + 'a;

/// The events the place holds that `held` lacks. The highest number held is taken again, so that another event at
/// that number is seen. Where the place holds less of a writer than this store does, its last event is compared
/// with `ours`: a disk that went back and wrote more than the other copy would else never see that they part.
pub(crate) fn missing_from(
    place: &GitPlace,
    there: &Positions,
    held: &Positions,
    ours: &Ours<'_>,
) -> Result<Vec<Envelope>, Error> {
    let mut events = Vec::new();
    for (writer, high) in there {
        let mut from = held.get(writer).copied().unwrap_or(0).max(1);
        if *high < from {
            let last = place.give(writer, *high, 1)?;
            match (last.first(), ours(writer, *high)?) {
                (Some(theirs), Some(ours)) if theirs.h != ours => from = 1,
                _ => continue,
            }
        }
        events.extend(place.give(writer, from, usize::MAX)?);
    }
    Ok(events)
}

impl OpenStore {
    /// The durable place of this clone's git-durable ledgers. Opening it reads the whole history of every mirror.
    pub fn durable_place(&self) -> Result<GitPlace, Error> {
        let clone_id = match self.clone_id()? {
            Some(id) => id,
            // Only reading happens before the first write, so no ref is written under this id.
            None => new_clone_id()?,
        };
        let mut place = git_place(&self.dir, self.state_root.as_deref(), &clone_id, None)?;
        place.know_owners(self.owners()?);
        Ok(place)
    }

    pub(crate) fn durable_place_of(&self, remote: &str, clone_id: &str) -> Result<GitPlace, Error> {
        let mut place = git_place(
            &self.dir,
            self.state_root.as_deref(),
            clone_id,
            Some(remote),
        )?;
        place.know_owners(self.owners()?);
        Ok(place)
    }

    /// The machine each other clone was heard from over the link, the latest one for a clone that moved.
    fn owners(&self) -> Result<Vec<(String, String)>, Error> {
        let mut peers = self.peers(now_ms())?;
        peers.sort_by_key(|peer| peer.last_ms);
        Ok(peers
            .into_iter()
            .filter_map(|peer| peer.clone.map(|clone| (clone, peer.machine)))
            .collect())
    }

    /// [`missing_from`] against what this store holds.
    pub(crate) fn lacking(
        &self,
        place: &GitPlace,
        there: &Positions,
    ) -> Result<Vec<Envelope>, Error> {
        let ours = |writer: &str, number: u64| {
            Ok(match self.local.database()? {
                Some(db) => db.events_from(writer, number, 1)?.pop().map(|e| e.h),
                None => None,
            })
        };
        missing_from(place, there, &self.store.held()?, &ours)
    }

    /// Fetches the durable place and writes what it holds and this store does not.
    pub fn pull(&mut self) -> Result<Pulled, Error> {
        let mut place = self.durable_place()?;
        let taken = place.refresh()?;
        let events = self.lacking(&place, &taken.held)?;
        let accepted = if events.is_empty() {
            Default::default()
        } else {
            self.receive(&events)?
        };
        let mut skipped: Vec<Skipped> = taken.refused.into_iter().map(Into::into).collect();
        self.note_durable(&taken.held, &mut skipped)?;
        Ok(Pulled {
            stored: accepted.stored,
            set_aside: accepted.set_aside,
            skipped,
        })
    }

    /// Adds the writers the place holds less of than it once did: a process that did not see the earlier copy can
    /// still say that it is gone.
    pub(crate) fn note_durable(
        &mut self,
        there: &Positions,
        skipped: &mut Vec<Skipped>,
    ) -> Result<(), Error> {
        let _guard = self.lock.acquire()?;
        let Some(mut db) = self.local.database_mut()? else {
            return Ok(());
        };
        let own = db.clone_id()?.map(|id| format!("{id}:"));
        let mut furthest: Positions = note(&*db, HELD_NOTE)?;
        for (writer, high) in &furthest {
            let now = there.get(writer).copied().unwrap_or(0);
            let ours = own.as_ref().is_some_and(|own| writer.starts_with(own));
            if now < *high && !ours && !skipped.iter().any(|s| s.writer == *writer) {
                skipped.push(Skipped {
                    writer: writer.clone(),
                    code: ErrorCode::StoreMirrorRewound.as_str().into(),
                    detail: format!("the durable place held it up to {high} and now up to {now}"),
                });
            }
        }
        for (writer, high) in there {
            let seen = furthest.entry(writer.clone()).or_default();
            *seen = (*seen).max(*high);
        }
        db.commit(Group {
            notes: vec![
                (HELD_NOTE.into(), value(&furthest)?),
                (SKIPPED_NOTE.into(), value(&*skipped)?),
            ],
            ..Group::default()
        })
    }

    /// The writers the last pull could not use, for a reader that wants to say so.
    pub fn skipped(&self) -> Result<Vec<Skipped>, Error> {
        match self.local.database()? {
            Some(db) => note(&*db, SKIPPED_NOTE),
            None => Ok(Vec::new()),
        }
    }
}

pub(crate) fn note<T: Default + serde::de::DeserializeOwned>(
    db: &dyn LocalStorage,
    name: &str,
) -> Result<T, Error> {
    db.note(name)?.map_or_else(
        || Ok(T::default()),
        |v| serde_json::from_value(v).map_err(|e| fgos_store_core::error::invalid(e.to_string())),
    )
}

pub(crate) fn value<T: Serialize>(of: &T) -> Result<Option<serde_json::Value>, Error> {
    serde_json::to_value(of)
        .map(Some)
        .map_err(|e| fgos_store_core::error::invalid(e.to_string()))
}

/// What a rebuild takes into a database that is not yet the store's: everything the place holds, and `sealed`, what
/// this machine's own ref holds beside it.
pub(crate) fn take_all(
    store: &mut Store,
    place: &mut GitPlace,
    sealed: Vec<Envelope>,
) -> Result<Pulled, Error> {
    let taken = place.refresh()?;
    let mut events = missing_from(place, &taken.held, &Positions::new(), &|_, _| Ok(None))?;
    events.extend(sealed);
    let accepted = store.receive(&events)?;
    Ok(Pulled {
        stored: accepted.stored,
        set_aside: accepted.set_aside,
        skipped: taken.refused.into_iter().map(Into::into).collect(),
    })
}

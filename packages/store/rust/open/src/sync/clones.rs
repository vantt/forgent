//! The other clones this one knows of: those the durable place holds events of and those heard over the link. It
//! says when each was last seen and whether all are reachable; it never concludes that one is gone.

use super::{now_ms, state};
use crate::{
    door::OpenStore,
    durable::{note, HELD_NOTE},
};
use fgos_store_core::{
    error::Error,
    order::Positions,
    ports::local::LocalStorage,
    store::{CLOSED_IDS, FORMER_IDS},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// One other clone as this one knows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloneSeen {
    /// `None` for a clone heard before its first write.
    pub clone: Option<String>,
    /// The machine it was heard from over the link.
    pub machine: Option<String>,
    /// When numbers were last exchanged over the link, by this machine's clock.
    pub last_linked_ms: Option<u64>,
    /// The time the newest of its events held here carries, by its own clock.
    pub last_wrote: Option<String>,
    pub reachable: bool,
}

impl OpenStore {
    /// Whether some clone is not reachable over the link now: one not heard for two minutes, or one with events in
    /// the durable place that was never heard. While that is so, git is how it is served.
    pub fn apart(&self) -> Result<bool, Error> {
        Ok(self.others(now_ms())?.iter().any(|other| !other.reachable))
    }

    /// [`Self::others`] with the time each one's newest event carries.
    pub fn clones(&self) -> Result<Vec<CloneSeen>, Error> {
        self.clones_at(now_ms())
    }

    pub(crate) fn clones_at(&self, now_ms: u64) -> Result<Vec<CloneSeen>, Error> {
        let mut others = self.others(now_ms)?;
        let Some(db) = self.local.database()? else {
            return Ok(others);
        };
        for ledger in db.ledgers()? {
            for (writer, high) in db.held(&ledger)? {
                let Some((clone, _)) = writer.split_once(':') else {
                    continue;
                };
                let Some(other) = others
                    .iter_mut()
                    .find(|o| o.clone.as_deref() == Some(clone))
                else {
                    continue;
                };
                let last = db.events_from(&writer, high, 1)?.pop().map(|e| e.ts);
                other.last_wrote = other.last_wrote.take().max(last);
            }
        }
        Ok(others)
    }

    /// The names this machine goes by: a copy under one of them is on this disk.
    pub(crate) fn machines_here(&self) -> BTreeSet<String> {
        let state = self
            .state_root
            .clone()
            .unwrap_or_else(|| fgos_holder_lock::state_root().0);
        let mut here: BTreeSet<String> = crate::locate::machine_id(None, &state)
            .into_iter()
            .collect();
        here.insert(self.local.machine.clone());
        here
    }

    /// Every other clone known: ids this clone wrote under, ids a closing names and ids another clone says it left
    /// are not clones any more.
    pub(crate) fn others(&self, now_ms: u64) -> Result<Vec<CloneSeen>, Error> {
        let link = state::read(&self.local.layout.root)?;
        let mut left = link.former();
        let mut held = Positions::new();
        if let Some(db) = self.local.database()? {
            held = note(&*db, HELD_NOTE)?;
            left.extend(note::<BTreeSet<String>>(&*db, FORMER_IDS)?);
            left.extend(note::<BTreeSet<String>>(&*db, CLOSED_IDS)?);
        }
        left.extend(self.clone_id()?);
        let mut others: BTreeMap<(Option<String>, Option<String>), CloneSeen> = BTreeMap::new();
        for peer in link.peers(now_ms) {
            if peer.clone.as_ref().is_some_and(|id| left.contains(id)) {
                continue;
            }
            // A clone is told by its id; one that never wrote, by its machine.
            let key = match &peer.clone {
                Some(id) => (Some(id.clone()), None),
                None => (None, Some(peer.machine.clone())),
            };
            others.insert(
                key,
                CloneSeen {
                    clone: peer.clone,
                    machine: Some(peer.machine),
                    last_linked_ms: Some(peer.last_ms),
                    last_wrote: None,
                    reachable: peer.reachable,
                },
            );
        }
        for writer in held.keys() {
            let Some((id, _)) = writer.split_once(':') else {
                continue;
            };
            if !left.contains(id) {
                others
                    .entry((Some(id.to_owned()), None))
                    .or_insert_with(|| CloneSeen {
                        clone: Some(id.to_owned()),
                        ..CloneSeen::default()
                    });
            }
        }
        Ok(others.into_values().collect())
    }
}

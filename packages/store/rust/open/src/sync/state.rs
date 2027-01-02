//! What this clone measured of the link: when each other clone was last heard, and how long its own events took to
//! be confirmed. Times are this machine's clock only. It is not part of the store: a lost file is learnt again.

use crate::files::io_error;
use fgos_store_core::{error::Error, order::Positions};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

/// A clone counts as reachable this long after numbers were last exchanged with its store: two pulses of the bus.
const REACHABLE_MS: u64 = 120_000;
/// Sends not yet confirmed by anyone are forgotten after this.
const SENT_KEPT_MS: u64 = 600_000;
const SENT_KEPT: usize = 100;
const DELAYS_KEPT: usize = 100;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Heard {
    at_ms: u64,
    receiving: bool,
    /// Since when numbers were exchanged without a gap longer than it takes to count as unreachable.
    #[serde(default)]
    since_ms: u64,
    /// Ids that clone says it wrote under before.
    #[serde(default)]
    former: BTreeSet<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Sent {
    writer: String,
    seq: u64,
    at_ms: u64,
    /// The machines that confirmed it.
    confirmed: BTreeSet<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct State {
    /// By `<machine>/<clone>`; the clone is empty before its first write.
    peers: BTreeMap<String, Heard>,
    sent: Vec<Sent>,
    /// The last delays from a write here to the confirmation of another machine, by machine.
    delays_ms: BTreeMap<String, Vec<u64>>,
    /// The numbers each machine last said it holds on disk, by machine.
    #[serde(default)]
    held: BTreeMap<String, Positions>,
}

/// One other clone as last heard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeerSeen {
    pub machine: String,
    pub clone: Option<String>,
    /// When numbers were last exchanged, by this machine's clock.
    pub last_ms: u64,
    /// Since when the link to it has been up without a break.
    pub since_ms: u64,
    pub reachable: bool,
    /// From a write here to this machine's confirmation, the latest last.
    pub delays_ms: Vec<u64>,
}

impl State {
    pub(crate) fn heard(
        &mut self,
        machine: &str,
        clone: Option<&str>,
        now_ms: u64,
        receiving: bool,
        former: Option<&BTreeSet<String>>,
    ) {
        if clone.is_some() {
            // The clone that had not written yet has written now.
            self.peers.remove(&format!("{machine}/"));
        }
        let heard = self
            .peers
            .entry(format!("{machine}/{}", clone.unwrap_or_default()))
            .or_default();
        let broke = !heard.receiving || now_ms >= heard.at_ms.saturating_add(REACHABLE_MS);
        if broke || heard.since_ms == 0 {
            heard.since_ms = now_ms;
        }
        heard.at_ms = now_ms;
        heard.receiving = receiving;
        if let Some(former) = former {
            heard.former.clone_from(former);
        }
    }

    /// Every id some clone says it wrote under before.
    pub(crate) fn former(&self) -> BTreeSet<String> {
        self.peers
            .values()
            .flat_map(|heard| heard.former.iter().cloned())
            .collect()
    }

    pub(crate) fn sent(&mut self, writer: &str, seq: u64, now_ms: u64) {
        self.sent
            .retain(|s| now_ms < s.at_ms.saturating_add(SENT_KEPT_MS));
        self.sent.push(Sent {
            writer: writer.to_owned(),
            seq,
            at_ms: now_ms,
            confirmed: BTreeSet::new(),
        });
        let over = self.sent.len().saturating_sub(SENT_KEPT);
        self.sent.drain(..over);
    }

    /// `machine` holds `held` on disk: what of this clone's sends that covers was delayed this long.
    pub(crate) fn confirmed(&mut self, machine: &str, held: &Positions, now_ms: u64) {
        for sent in &mut self.sent {
            if held.get(&sent.writer).is_some_and(|high| *high >= sent.seq)
                && sent.confirmed.insert(machine.to_owned())
            {
                let delays = self.delays_ms.entry(machine.to_owned()).or_default();
                delays.push(now_ms.saturating_sub(sent.at_ms));
                let over = delays.len().saturating_sub(DELAYS_KEPT);
                delays.drain(..over);
            }
        }
    }

    /// What `machine` says it holds. `all`: it named every ledger it holds, so a writer it leaves out, or names a
    /// lower number of, is what it has now: a machine that came back with less confirms less.
    pub(crate) fn holds(&mut self, machine: &str, held: &Positions, all: bool) {
        let known = self.held.entry(machine.to_owned()).or_default();
        if all {
            known.clone_from(held);
        } else {
            known.extend(held.clone());
        }
    }

    /// The highest number of each writer some machine other than `here` holds.
    pub(crate) fn copies(&self, here: &BTreeSet<String>) -> Positions {
        let mut copies = Positions::new();
        for (machine, held) in &self.held {
            if here.contains(machine) {
                continue;
            }
            for (writer, high) in held {
                let copy = copies.entry(writer.clone()).or_default();
                *copy = (*copy).max(*high);
            }
        }
        copies
    }

    pub(crate) fn peers(&self, now_ms: u64) -> Vec<PeerSeen> {
        self.peers
            .iter()
            .map(|(key, heard)| {
                let (machine, clone) = key.split_once('/').unwrap_or((key, ""));
                PeerSeen {
                    machine: machine.to_owned(),
                    clone: (!clone.is_empty()).then(|| clone.to_owned()),
                    last_ms: heard.at_ms,
                    since_ms: heard.since_ms,
                    reachable: heard.receiving && now_ms < heard.at_ms.saturating_add(REACHABLE_MS),
                    delays_ms: self.delays_ms.get(machine).cloned().unwrap_or_default(),
                }
            })
            .collect()
    }
}

pub(crate) fn read(root: &Path) -> Result<State, Error> {
    let path = root.join("sync/link.json");
    match fs::read(&path) {
        // A damaged file holds only measurements.
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(State::default()),
        Err(e) => Err(io_error(&path, e)),
    }
}

/// The caller holds the store's short lock.
pub(crate) fn write(root: &Path, state: &State) -> Result<(), Error> {
    let dir = root.join("sync");
    fs::create_dir_all(&dir).map_err(|e| io_error(&dir, e))?;
    let bytes =
        serde_json::to_vec(state).map_err(|e| fgos_store_core::error::invalid(e.to_string()))?;
    fgos_durable_file::replace_unsynced(&dir, "link.json", &bytes)
        .map(|_| ())
        .map_err(|e| io_error(&dir, e.source))
}

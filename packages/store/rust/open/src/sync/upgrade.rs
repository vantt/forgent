//! A release older than closings takes a rewritten event for a new one. Where the event it replaces is already in
//! git, such a machine would hold both, so the rewritten line stays off git until every active machine is known to
//! run a release that drops the replaced one. A machine shows that by speaking the `store-sync` channel of the link.

use super::now_ms;
use crate::door::OpenStore;
use fgos_store_core::{
    error::Error,
    order::Positions,
    ports::{durable::DurablePlace, local::LocalStorage},
    store::CLOSED_IDS,
    sync::closing::{Closing, WRITER_CLOSED},
};
use fgos_store_git::GitPlace;
use std::collections::BTreeSet;

/// A machine whose newest event, or last link, is older than this no longer counts.
const ACTIVE_MS: u64 = 30 * 24 * 60 * 60 * 1000;

/// One own writer whose events wait, and the machines it waits for.
pub(crate) struct Waiting {
    pub writer: String,
    pub machines: BTreeSet<String>,
}

impl OpenStore {
    /// The own writers whose events may not go to `place` yet. `own` is this machine's id there.
    pub(crate) fn waiting_for_upgrade(
        &self,
        place: &GitPlace,
        own: &str,
    ) -> Result<Vec<Waiting>, Error> {
        let Some(db) = self.local.database()? else {
            return Ok(Vec::new());
        };
        // Nearly every clone has closed nothing.
        if db.note(CLOSED_IDS)?.is_none() {
            return Ok(Vec::new());
        }
        let there: Positions = place.held()?;
        let mut waiting = Vec::new();
        let mut older: Option<BTreeSet<String>> = None;
        for (ledger, writer) in self.own_writers()? {
            for event in db.events(&ledger)? {
                if event.event_type != WRITER_CLOSED
                    || format!("{}:{ledger}", event.origin) != writer
                    // Already out: an older release has both by now.
                    || there.get(&writer).is_some_and(|high| *high >= event.seq)
                {
                    continue;
                }
                let Ok(closing) = serde_json::from_value::<Closing>(event.payload.clone()) else {
                    continue;
                };
                let on_place = place
                    .give(&closing.closes, closing.fork.max(1), usize::MAX)?
                    .iter()
                    .any(|e| closing.withdrawn.contains(&e.h));
                if !on_place {
                    continue;
                }
                if older.is_none() {
                    older = Some(self.older_machines(place, own)?);
                }
                let machines = older.clone().unwrap_or_default();
                if !machines.is_empty() {
                    waiting.push(Waiting {
                        writer: writer.clone(),
                        machines,
                    });
                    break;
                }
            }
        }
        Ok(waiting)
    }

    /// The active machines of `place` not known to run a release that reads closings.
    fn older_machines(&self, place: &GitPlace, own: &str) -> Result<BTreeSet<String>, Error> {
        let now = now_ms();
        let since = now.saturating_sub(ACTIVE_MS);
        let linked: BTreeSet<String> = self
            .peers(now)?
            .into_iter()
            .filter(|peer| peer.last_ms >= since)
            .map(|peer| peer.machine)
            .collect();
        Ok(place
            .machines()
            .into_iter()
            .filter(|(machine, newest)| {
                machine != own
                    && !linked.contains(machine)
                    && fgos_identity::text::iso_utc_secs(newest)
                        .is_none_or(|secs| secs.saturating_mul(1000) >= since)
            })
            .map(|(machine, _)| machine)
            .collect())
    }
}

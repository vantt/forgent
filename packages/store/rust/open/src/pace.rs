//! The pace of a paced clone (`store.sync.paceByCopies`): what the store knows about copies of its events, put
//! before the rules of [`fgos_store_core::pace`]. Nothing here contacts anybody or walks history, so a command may
//! ask at its end.

use crate::{
    door::OpenStore,
    durable::{note, value, HELD_NOTE},
};
use fgos_config::store::StoreConfig;
use fgos_store_core::{
    declaration::Durable,
    envelope::Envelope,
    error::Error,
    ledger::stream_key,
    order::Positions,
    pace::{fetch_due, push_due, Facts, Pace},
    ports::{
        local::{Group, LocalStorage},
        lock::Lock,
    },
};
use serde::{Deserialize, Serialize};

/// The note of the last push that carried events.
const PACE_NOTE: &str = "pace";
/// A clone never heard over the link counts as sharing the durable place only while it wrote this recently.
const ACTIVE_SEC: u64 = 30 * 24 * 60 * 60;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pushed {
    pushed_at: Option<u64>,
}

/// The pace a clone runs at, when its project turned it on.
#[derive(Debug, Clone, Copy)]
pub struct Paced {
    pub pace: Pace,
    /// How long a clone is silent before it counts as not reachable, in seconds.
    pub down_after_sec: u64,
}

impl Paced {
    pub fn of(config: &StoreConfig) -> Option<Self> {
        config.pace_by_copies.then_some(Self {
            pace: Pace {
                copied_sec: config.sync_interval_sec,
                alone_sec: config.alone_interval_sec,
                apart_sec: config.link_down_interval_sec,
            },
            down_after_sec: config.link_down_after_sec,
        })
    }
}

/// What a paced clone should do now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Due {
    pub push: bool,
    pub fetch: bool,
    /// The push should not wait: this is the only copy and the writer is closing.
    pub now: bool,
}

/// Events of one writer the durable place lacks.
struct Lacking {
    writer: String,
    /// The number the place holds it to, and the one this clone does.
    there: u64,
    held: u64,
}

fn age(db: &dyn LocalStorage, writer: &str, from: u64, now_sec: u64) -> Result<u64, Error> {
    Ok(db
        .events_from(writer, from, 1)?
        .first()
        .and_then(|event| fgos_identity::text::iso_utc_secs(&event.ts))
        .map_or(0, |then| now_sec.saturating_sub(then)))
}

impl OpenStore {
    fn lacking_in_place(&self) -> Result<Vec<Lacking>, Error> {
        let Some(db) = self.local.database()? else {
            return Ok(Vec::new());
        };
        let there: Positions = note(&*db, HELD_NOTE)?;
        let mut lacking = Vec::new();
        for ledger in db.ledgers()? {
            if self.policy(&ledger)?.durable != Durable::Git || db.floor(&ledger)?.is_some() {
                continue;
            }
            for (writer, held) in db.held(&ledger)? {
                let there = there.get(&writer).copied().unwrap_or(0);
                if held > there {
                    lacking.push(Lacking {
                        writer,
                        there,
                        held,
                    });
                }
            }
        }
        for event in self.window_waiting() {
            let writer = stream_key(&event);
            match lacking.last_mut().filter(|l| l.writer == writer) {
                Some(l) => l.held = event.seq,
                None => lacking.push(Lacking {
                    writer,
                    there: event.seq - 1,
                    held: event.seq,
                }),
            }
        }
        Ok(lacking)
    }

    /// The events of the window ledgers that still have to be published, each writer's in order. One ledger that
    /// cannot be read is left out, so that it holds up no other; its window pass says why.
    pub(crate) fn window_waiting(&self) -> Vec<Envelope> {
        self.windows
            .iter()
            .flat_map(|(ledger, _)| self.store.window_unpublished(ledger).unwrap_or_default())
            .collect()
    }

    /// The writers of other clones whose events the place lacks for longer than their own clone would take, while
    /// that clone cannot be reached: this clone pushes them for it.
    pub(crate) fn overdue(&self, paced: &Paced, now_sec: u64) -> Result<Vec<String>, Error> {
        let lacking = self.lacking_in_place()?;
        let Some(db) = self.local.database()? else {
            return Ok(Vec::new());
        };
        let own = self.clone_id()?.map(|id| format!("{id}:"));
        let reachable: Vec<String> = self
            .others(now_sec.saturating_mul(1000))?
            .into_iter()
            .filter(|other| other.reachable)
            .filter_map(|other| other.clone.map(|id| format!("{id}:")))
            .collect();
        let mut overdue = Vec::new();
        for l in lacking {
            let foreign = own.as_ref().is_none_or(|own| !l.writer.starts_with(own))
                && !reachable.iter().any(|id| l.writer.starts_with(id));
            if foreign
                && age(&*db, &l.writer, l.there + 1, now_sec)?
                    >= paced.pace.copied_sec.saturating_mul(2)
            {
                overdue.push(l.writer);
            }
        }
        Ok(overdue)
    }

    fn facts_at(&self, paced: &Paced, now_sec: u64) -> Result<Facts, Error> {
        let now_ms = now_sec.saturating_mul(1000);
        let lacking = self.lacking_in_place()?;
        let overdue = self.overdue(paced, now_sec)?;
        let others = self.clones_at(now_ms)?;
        let apart = others.iter().any(|other| {
            let silent = !other.reachable
                && other
                    .last_linked_ms
                    .is_none_or(|last| now_ms >= last.saturating_add(paced.down_after_sec * 1000));
            // One never heard counts only while it is in use.
            let in_use = other.last_linked_ms.is_some()
                || other
                    .last_wrote
                    .as_deref()
                    .and_then(fgos_identity::text::iso_utc_secs)
                    .is_some_and(|at| now_sec < at.saturating_add(ACTIVE_SEC));
            silent && in_use
        });
        let here = self.machines_here();
        let link = crate::sync::read_state(&self.local.layout.root)?;
        let linked = link
            .peers(now_ms)
            .iter()
            .any(|peer| peer.reachable && !here.contains(&peer.machine));
        let own = self.clone_id()?.map(|id| format!("{id}:"));
        let copies = link.copies(&here);
        let mut uncopied: Option<u64> = None;
        let mut pushed = Pushed::default();
        if let Some(db) = self.local.database()? {
            pushed = note(&*db, PACE_NOTE)?;
            for l in &lacking {
                if own.as_ref().is_none_or(|own| !l.writer.starts_with(own)) {
                    continue;
                }
                let copied = copies.get(&l.writer).copied().unwrap_or(0);
                if l.held > copied {
                    let age = age(&*db, &l.writer, l.there.max(copied) + 1, now_sec)?;
                    uncopied = Some(uncopied.map_or(age, |oldest| oldest.max(age)));
                }
            }
        }
        let record = self.sync_record()?;
        Ok(Facts {
            now_sec,
            last_push_sec: pushed.pushed_at,
            last_look_sec: (record.time > 0).then_some(record.time),
            unpushed: !overdue.is_empty()
                || lacking
                    .iter()
                    .any(|l| own.as_ref().is_some_and(|own| l.writer.starts_with(own))),
            uncopied_age_sec: uncopied,
            linked,
            apart,
            others: !others.is_empty(),
        })
    }

    /// What a paced clone should do at `now_sec`. `closing`: the writer is exiting.
    pub fn due(&self, paced: &Paced, now_sec: u64, closing: bool) -> Result<Due, Error> {
        let facts = self.facts_at(paced, now_sec)?;
        let push = push_due(&paced.pace, &facts, closing);
        Ok(Due {
            push,
            fetch: fetch_due(&paced.pace, &facts),
            now: push && closing && facts.uncopied_age_sec.is_some(),
        })
    }

    /// Records a push at `now_sec` before it is made, so that no other process makes one inside the same spacing;
    /// a push that then fails has had its turn, so an origin that does not answer is not tried at every command.
    /// `paced`: claims only when a push is due, else answers `false`.
    pub(crate) fn claim_push(
        &mut self,
        paced: Option<&Paced>,
        now_sec: u64,
    ) -> Result<bool, Error> {
        let lock = self.lock.clone();
        let _guard = lock.acquire()?;
        if let Some(paced) = paced {
            let facts = Facts {
                // The look this push belongs to is already noted.
                last_look_sec: None,
                ..self.facts_at(paced, now_sec)?
            };
            if !push_due(&paced.pace, &facts, false) {
                return Ok(false);
            }
        }
        self.note_push(Some(now_sec))?;
        Ok(true)
    }

    /// The caller holds the store's short lock.
    fn note_push(&self, at: Option<u64>) -> Result<(), Error> {
        let Some(mut db) = self.local.database_mut()? else {
            return Ok(());
        };
        db.commit(Group {
            notes: vec![(PACE_NOTE.into(), value(&Pushed { pushed_at: at })?)],
            ..Group::default()
        })
    }
}

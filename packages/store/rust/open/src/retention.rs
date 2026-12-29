//! The bounded work of retention on the store's normal path: the files an older form left go first, then what a
//! ledger keeps only for a number of days is replaced by its floor. Never by a program that is not the host of the
//! clone's activated release.

use crate::{
    convert::old_files,
    door::OpenStore,
    durable::{note, value},
    files::{Record, DATABASE_FORM},
    host::{self, Host},
    old_files_retention::{delete_old_files, OLD_FILES_KEPT},
};
use fgos_store_core::{
    declaration::{Durable, Keep},
    error::{invalid, Error},
    ports::{
        local::{Group, LocalStorage},
        lock::Lock,
    },
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, UNIX_EPOCH};

/// The note of the last run that found nothing left to prune.
const RETENTION_NOTE: &str = "retention";
const DAY_SEC: u64 = 24 * 60 * 60;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Ran {
    done_at: u64,
}

impl OpenStore {
    /// Whether this program has a run of retention to do at `now_sec`. A read: a store open for reading asks it
    /// before it pays for one open for writing.
    pub fn retention_due(&self, now_sec: u64) -> Result<bool, Error> {
        let layout = &self.local.layout;
        let converted = Record::read(layout)?.is_some_and(|r| r.v == DATABASE_FORM);
        if !converted || host::of(layout, self.state_root.as_deref()) == Host::Other {
            return Ok(false);
        }
        let Some(db) = self.local.database()? else {
            return Ok(false);
        };
        Ok(now_sec >= note::<Ran>(&*db, RETENTION_NOTE)?.done_at + DAY_SEC)
    }

    /// One bounded run at `now_sec`, on a store open for writing: at most one ledger is pruned, and once nothing
    /// is left the next run is a day later.
    pub fn retain_at(&mut self, now_sec: u64) -> Result<(), Error> {
        if !self.retention_due(now_sec)? {
            return Ok(());
        }
        let layout = self.local.layout.clone();
        let Some(db) = self.local.database()? else {
            return Ok(());
        };
        let converted_at = db
            .converted_at()?
            .and_then(|at| fgos_identity::text::iso_utc_secs(&at));
        let ledgers = db.ledgers()?;
        drop(db);
        if old_files::present(&layout)? {
            if let Some(main) = layout.common_dir.parent() {
                delete_old_files(
                    main,
                    self.state_root.as_deref(),
                    UNIX_EPOCH + Duration::from_secs(now_sec),
                )
                .map_err(|e| invalid(e.to_string()))?;
            }
        }
        // A pruned ledger can no longer be matched against files of the older form, and the first days after the
        // conversion are those of the way back.
        let protected = converted_at.is_some_and(|at| now_sec < at + OLD_FILES_KEPT.as_secs());
        if !protected && !old_files::live(&layout)? {
            for ledger in ledgers {
                let policy = self.policy(&ledger)?;
                let window = self.windows.iter().find(|(id, _)| *id == ledger);
                // A window ledger is recorded as kept for ever; its declaration has the days, and the core removes
                // only what the last window pass saw on the far side.
                let days = match (window, policy.keep, policy.durable) {
                    (Some((_, window)), ..) => window.days,
                    (None, Keep::Days(days), Durable::None) => days,
                    _ => continue,
                };
                let cutoff = now_sec.saturating_sub(u64::from(days) * DAY_SEC);
                if self
                    .store
                    .prune(&ledger, &fgos_identity::text::iso_utc(cutoff, 0))?
                    > 0
                {
                    return Ok(());
                }
            }
        }
        let lock = self.lock.clone();
        let _guard = lock.acquire()?;
        if let Some(mut db) = self.local.database_mut()? {
            db.commit(Group {
                notes: vec![(RETENTION_NOTE.into(), value(&Ran { done_at: now_sec })?)],
                ..Group::default()
            })?;
        }
        Ok(())
    }
}

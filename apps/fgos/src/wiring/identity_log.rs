//! The Event Store behind Identity's shared directory: the adapter of the
//! `EntryLog` port for stream `project:identity` of the clone a verb runs in.
//! The host links the store directly (Identity cannot: the store depends on
//! Identity) and registers the stream through the store's consumer manifest,
//! which the store embeds at build time.

use fgos_event_store::{
    append::{append, AppendRequest, EventInput},
    checkpoint::Checkpoint,
    errors::{Error as StoreError, ErrorCode},
    identity::StoreIdentity,
    layout::{Layout, StreamId},
    legacy_import::write_readiness,
    read::{read_checkpointed, ReadRequest},
    registry::Registry,
    sync::{sync, sync_status, SyncRequest},
};
use fgos_git::GitDriver;
use fgos_identity::shared::{self, EntryLog, LogDoor, RawEvent};
use fgos_identity::text::{iso_utc, iso_utc_now};
use fgos_identity::Refusal;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn store_fault(reason: &'static str, error: impl std::fmt::Debug) -> Refusal {
    Refusal {
        reason,
        detail: format!("{error:?}"),
        candidates: Vec::new(),
    }
}

/// The remote the clone `dir` is in syncs its events with (`eventStore.remote`).
pub fn events_remote(dir: &Path) -> Result<String, Refusal> {
    match fgos_config::provider::effective_value(dir, "eventStore.remote")? {
        Some(value) => value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| store_fault("event-store-config", "eventStore.remote is not text")),
        None => Ok("origin".to_owned()),
    }
}

/// One Event Store sync of the clone `dir` is in. An `opportunistic` one gives up when another process holds the
/// seal, else it waits for it. Whether it ran to its end: false for a directory in no repository and for one given up.
pub fn sync_events(
    dir: &Path,
    remote: &str,
    no_push: bool,
    opportunistic: bool,
) -> Result<bool, String> {
    let Some(clone) =
        fgos_event_store::clone::open(dir).map_err(|f| format!("{}: {}", f.reason, f.detail))?
    else {
        return Ok(false);
    };
    let request = SyncRequest {
        layout: &clone.layout,
        machine: &clone.machine,
        remote,
        no_push,
        opportunistic,
        held_ranks: &[],
        hot_lock_depth: 0,
    };
    sync(&clone.driver, &clone.repo, request)
        .map(|synced| !synced.busy)
        .map_err(|e| e.to_string())
}

#[derive(Debug)]
pub struct StoreLogDoor;

/// One stream of a clone's Event Store, opened for appends and reads.
pub struct StoreLog {
    driver: GitDriver,
    repo: fgos_git::RepoHandle,
    layout: Layout,
    registry: Registry,
    stream: StreamId,
    machine: String,
    writer: String,
    /// Where the log was opened: the project whose `eventStore.remote` the write admission asks about.
    dir: PathBuf,
}

impl LogDoor for StoreLogDoor {
    fn open(&self, dir: &Path, writer: &str) -> Result<Option<Box<dyn EntryLog>>, Refusal> {
        self.open_stream(dir, writer, shared::STREAM)
    }
}

impl StoreLogDoor {
    /// The log of `stream` (a registered stream id) of the clone `dir` is in, written as `writer`:
    /// the same admission, cursor and ordering Identity's directory uses, for another stream.
    pub fn open_stream(
        &self,
        dir: &Path,
        writer: &str,
        stream: &str,
    ) -> Result<Option<Box<dyn EntryLog>>, Refusal> {
        Ok(self
            .open_store(dir, writer, stream)?
            .map(|log| Box::new(log) as Box<dyn EntryLog>))
    }

    /// [`StoreLogDoor::open_stream`] as the concrete log, whose whole envelopes a reader that needs
    /// positions (a cursor) and store timestamps can read.
    pub fn open_store(
        &self,
        dir: &Path,
        writer: &str,
        stream: &str,
    ) -> Result<Option<StoreLog>, Refusal> {
        let fault = |e: &dyn std::fmt::Debug| store_fault("event-store-unavailable", e);
        let clone = match fgos_event_store::clone::open(dir) {
            Ok(Some(clone)) => clone,
            Ok(None) => return Ok(None),
            Err(failure) => {
                return Err(Refusal {
                    reason: failure.reason,
                    detail: failure.detail,
                    candidates: Vec::new(),
                })
            }
        };
        let stream = StreamId::parse(stream).map_err(|e| fault(&e))?;
        let fgos_event_store::clone::EventStoreClone {
            driver,
            repo,
            layout,
            registry,
            machine,
        } = clone;
        Ok(Some(StoreLog {
            driver,
            repo,
            layout,
            registry,
            stream,
            machine,
            writer: writer.to_owned(),
            dir: dir.to_owned(),
        }))
    }
}

impl StoreLog {
    /// Every envelope of this stream the clone holds, in the store's order, and this store's own
    /// origin id (empty while the clone has no store yet).
    pub fn envelopes(
        &self,
    ) -> Result<(Vec<fgos_event_store::envelope::Envelope>, String), Refusal> {
        let (result, origin) = self.read_stream()?;
        let stream = self.stream.as_str();
        Ok((
            result
                .sequence
                .into_iter()
                .filter(|event| event.stream == stream)
                .collect(),
            origin,
        ))
    }

    /// The write admission every writer of the Event Store passes before it appends: a clone whose
    /// pinned legacy ref or fetch mapping is missing is refused.
    fn admit_write(&self) -> Result<(), Refusal> {
        let remote = events_remote(&self.dir)?;
        write_readiness(&self.driver, &self.repo, &remote).map_err(|e| Refusal {
            reason: "event-store-write-refused",
            detail: e.to_string(),
            candidates: Vec::new(),
        })
    }

    /// The rebuildable checkpoint of this stream's read, kept in machine state so reads leave project
    /// state untouched. Worktrees share the common directory; unrelated clones must not share a file.
    fn checkpoint(&self) -> Checkpoint {
        use sha2::{Digest, Sha256};
        let key = format!(
            "{:x}",
            Sha256::digest(self.repo.common_dir().as_os_str().as_encoded_bytes())
        );
        let name = self.stream.as_str();
        let name = name.split_once(':').map_or(name, |(_, rest)| rest);
        Checkpoint {
            path: fgos_holder_lock::state_root()
                .0
                .join("cache")
                .join(name)
                .join(format!("{key}.json")),
            reuse: true,
        }
    }

    /// The stream as the store orders it, and this store's own origin id: empty while the clone has
    /// no store yet, as the store's own status reads it, so only other machines' entries are read.
    pub(super) fn read_stream(
        &self,
    ) -> Result<(fgos_event_store::read::ReadResult, String), Refusal> {
        let fault = |e: &dyn std::fmt::Debug| store_fault("event-store-read-failed", e);
        let origin = match std::fs::symlink_metadata(self.layout.store()) {
            Ok(_) => {
                StoreIdentity::open(&self.layout, &self.machine)
                    .map_err(|e| fault(&e))?
                    .store_id
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(fault(&e)),
        };
        let result = read_checkpointed(
            &self.driver,
            &self.repo,
            ReadRequest {
                machine: &self.machine,
                layout: &self.layout,
                origin: &origin,
                streams: std::slice::from_ref(&self.stream),
                cursor: &Default::default(),
                folded: &[],
                project: true,
            },
            None,
            &self.checkpoint(),
            None,
        )
        .map_err(|e| fault(&e))?;
        if !result.deferred.is_empty() || !result.missing.is_empty() {
            return Err(store_fault(
                "event-store-incomplete-history",
                "run `fgos events sync` and retry",
            ));
        }
        Ok((result, origin))
    }
}

impl EntryLog for StoreLog {
    /// A lock not obtained in time is refused under the store's own code rather than as a generic append
    /// failure, before anything is appended, so a caller may wait and retry.
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.admit_write()?;
        // The event says it was written after everything this clone has folded (its `seen`),
        // so a later take on this machine orders after the entries it replaces.
        let (read, origin) = self.read_stream()?;
        let mut cursor = read.cursor.cover;
        // The own position is the store's stale check; a concurrent append is not a reason to refuse this one.
        cursor.remove(&format!("{origin}:{}", self.stream.as_str()));
        append(
            &self.layout,
            &self.registry,
            AppendRequest {
                stream: &self.stream,
                events: &[EventInput {
                    event_type: event_type.to_owned(),
                    schema_version: 1,
                    payload,
                    ts: iso_utc_now(),
                }],
                cursor: &cursor,
                writer: &self.writer,
                machine: &self.machine,
                held_ranks: &[],
            },
        )
        .map(|_| ())
        .map_err(|e: StoreError| match e.code {
            ErrorCode::EventStoreLockTimeout => store_fault("event-store-lock-timeout", e),
            _ => store_fault("event-store-append-failed", e),
        })
    }

    fn read(&self) -> Result<(Vec<RawEvent>, Option<String>), Refusal> {
        let (result, _) = self.read_stream()?;
        let events = result
            .sequence
            .into_iter()
            .filter(|event| event.stream == self.stream.as_str())
            .map(|event| RawEvent {
                event_type: event.event_type,
                payload: event.payload,
            })
            .collect();
        let fetched_at = sync_status(&self.layout)
            .map_err(|e| store_fault("event-store-read-failed", e))?
            .last_fetch
            .filter(|fetch| fetch.error.is_none())
            .map(|fetch| iso_utc(fetch.time, 0));
        Ok((events, fetched_at))
    }
}

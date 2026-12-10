//! The host's adapters of the work-item crate's ports onto the Event Store stream `project:work-item`, and the
//! recorder `fgos backlog add` calls: one `created` event plus a pending portfolio file, no commit and no merge-slot
//! wait. The caller is the one Identity resolved for the verb (`AddCaller`), written as the event's writer.

use std::path::{Path, PathBuf};

use fgos_identity::shared::EntryLog;
use fgos_supervision::pending::PendingFileStore;
use fgos_work_item::model::event::Event;
use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, DomainSpec, ItemLog, Refusal, Registry};
use serde_json::Value;

use super::backlog_door::{refusal_text, CompiledRegistry, Door, NewRow, SystemClock, WriteOpts, VIEW_FILE};
use super::identity_log::{StoreLog, StoreLogDoor};
use super::portfolio::{AddCaller, AddRefusal, NewBacklogRow};

/// The registered Event Store stream of the work-item record.
pub const STREAM: &str = "project:work-item";
/// Rows opened through `backlog add` belong to the coding domain's `task` work type until the row names its own.
const ADD_DOMAIN: &str = "coding";
const ADD_WORK_TYPE: &str = "task";

fn passed(refusal: fgos_identity::Refusal) -> Refusal {
    Refusal::new(refusal.reason).with("detail", refusal.detail)
}

/// The crate's log port over the clone's Event Store stream. The position of an envelope in the store's order is
/// its sequence.
pub struct StoreItemLog {
    log: StoreLog,
}

impl StoreItemLog {
    /// Opens the stream of the clone `dir` is in, written as `writer`.
    pub fn open(dir: &Path, writer: &str) -> Result<Self, Refusal> {
        let log = StoreLogDoor
            .open_store(dir, writer, STREAM)
            .map_err(passed)?
            .ok_or_else(|| Refusal::new("event-store-unavailable").with("detail", "not in a repository"))?;
        Ok(Self { log })
    }

    fn events(&self) -> Result<Vec<(u64, Event)>, Refusal> {
        let (envelopes, _) = self.log.envelopes().map_err(passed)?;
        envelopes
            .into_iter()
            .enumerate()
            .map(|(at, envelope)| {
                let mut payload = envelope.payload;
                if let Value::Object(map) = &mut payload {
                    map.insert("kind".to_owned(), Value::String(envelope.event_type));
                }
                serde_json::from_value::<Event>(payload)
                    .map(|event| (at as u64 + 1, event))
                    .map_err(|e| Refusal::new("work-item-event-unreadable").with("detail", e.to_string()))
            })
            .collect()
    }
}

impl ItemLog for StoreItemLog {
    fn append(&self, event: &Event) -> Result<u64, Refusal> {
        let mut payload = serde_json::to_value(event)
            .map_err(|e| Refusal::new("work-item-event-unwritable").with("detail", e.to_string()))?;
        let kind = payload
            .as_object_mut()
            .and_then(|map| map.remove("kind"))
            .and_then(|kind| kind.as_str().map(str::to_owned))
            .ok_or_else(|| Refusal::new("work-item-event-unwritable").with("detail", "no kind"))?;
        let key = payload.pointer("/idempotencyKey").cloned();
        EntryLog::append(&self.log, &kind, payload).map_err(passed)?;
        // The event's position: the last envelope that carries this write's key (another machine's writes may have
        // been fetched in between).
        let (envelopes, _) = self.log.envelopes().map_err(passed)?;
        let at = envelopes
            .iter()
            .rposition(|e| key.is_some() && e.payload.pointer("/idempotencyKey") == key.as_ref())
            .map_or(envelopes.len(), |at| at + 1);
        Ok(at as u64)
    }

    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        Ok(self.events()?.into_iter().filter(|(at, _)| *at > sequence).collect())
    }
}

/// The caller Identity resolved for the verb.
struct Resolved(CallerInfo);

impl Caller for Resolved {
    fn caller(&self) -> Result<CallerInfo, Refusal> {
        Ok(self.0.clone())
    }
}

/// `add` writes no claim; a claim path reaches this adapter only once the claim ref's grant exists.
struct NoClaims;

impl ClaimRef for NoClaims {
    fn create(&self, _: &str, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
    fn advance(&self, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
    fn read_holder(&self, _: &str) -> Result<Option<ClaimHolder>, Refusal> {
        Ok(None)
    }
    fn delete(&self, _: &str, _: &str) -> Result<(), Refusal> {
        Err(Refusal::new("claims-unavailable"))
    }
}

/// The domain registry of a project: its own `domains/<domain>/compiled.json`, else the shipped release's.
struct ProjectRegistry {
    own: CompiledRegistry,
    shipped: Option<CompiledRegistry>,
}

impl Registry for ProjectRegistry {
    fn domain(&self, domain: &str) -> Option<DomainSpec> {
        self.own.domain(domain).or_else(|| self.shipped.as_ref().and_then(|r| r.domain(domain)))
    }
}

/// The recorder of `backlog add`: opens the stream as the caller's session and runs the door's `add`.
/// `payload_root` names the active release, whose domains a project without its own falls back to.
pub fn record_row(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    row: &NewBacklogRow,
    caller: &AddCaller,
) -> Result<Value, AddRefusal> {
    let refuse = |refusal: Refusal| AddRefusal { code: refusal.code.clone(), detail: refusal_text(&refusal) };
    let log = StoreItemLog::open(root, &caller.writer).map_err(refuse)?;
    let who = Resolved(CallerInfo {
        handle: caller.handle.clone(),
        roles: vec![caller.persona.clone()],
        machine: caller.machine.clone(),
        is_agent: caller.is_agent,
    });
    let main = fgos_git::main_checkout_root(root).ok().flatten().unwrap_or_else(|| root.to_path_buf());
    let pending = PendingFileStore::under(&main);
    let registry = ProjectRegistry {
        own: CompiledRegistry { root: root.to_path_buf() },
        shipped: payload_root().ok().map(|root| CompiledRegistry { root }),
    };
    let cache = root.join(VIEW_FILE);
    let door = Door {
        log: &log,
        caller: &who,
        registry: &registry,
        clock: &SystemClock,
        claims: &NoClaims,
        cache: &cache,
        pending: &pending,
    };
    door.add(
        &NewRow {
            id: row.id.clone(),
            title: row.title.clone(),
            priority: row.priority.clone(),
            area: row.area.clone(),
            domain: ADD_DOMAIN.to_owned(),
            work_type: ADD_WORK_TYPE.to_owned(),
            path: row.path.clone(),
            prose: row.prose.clone(),
        },
        &WriteOpts::default(),
    )
    .map_err(refuse)
}

//! One clone's Event Store, opened the way every writer linked into a binary (the host, a domain pack)
//! opens it: the Git driver on the state root, the repository of the working
//! directory, the store layout of its common directory, this machine's id and
//! the shipped consumer registry. Identity's shared directory and the
//! mailbox's cross-machine path both start here.

use crate::{
    append::{append, AppendRequest, AppendResult, EventInput},
    checkpoint::Checkpoint,
    cursor::Cursor,
    errors::{Error, ErrorCode},
    identity::{machine_id, StoreIdentity},
    layout::{Layout, StreamId},
    read::{read, read_checkpointed, ReadRequest, ReadResult},
    registry::Registry,
};
use fgos_git::{GitDriver, Inspect, RepoHandle, ResolveRepo};
use std::path::Path;

/// Why the store of a clone could not be opened: a fixed word and the cause.
#[derive(Debug)]
pub struct OpenFault {
    pub reason: &'static str,
    pub detail: String,
}

fn fault(error: &dyn std::fmt::Debug) -> OpenFault {
    OpenFault {
        reason: "event-store-unavailable",
        detail: format!("{error:?}"),
    }
}

pub struct EventStoreClone {
    pub driver: GitDriver,
    pub repo: RepoHandle,
    pub layout: Layout,
    pub registry: Registry,
    pub machine: String,
}

/// The store of the clone `dir` is in, or `None` when `dir` is in no repository.
/// Any repository opens: the store itself is minted by the first append, so a
/// clone that never appended still opens and its first append creates the store.
pub fn open(dir: &Path) -> Result<Option<EventStoreClone>, OpenFault> {
    let (state, _) = fgos_holder_lock::state_root();
    let driver = GitDriver::new(&state).map_err(|e| fault(&e))?;
    let repo = match driver.resolve_repo(dir, dir).map_err(|e| fault(&e))? {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => return Ok(None),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).map_err(|e| fault(&e))?;
    let configured = driver.machine_id(&repo).map_err(|e| fault(&e))?;
    let configured = configured
        .as_ref()
        .map(|fact| std::str::from_utf8(&fact.value))
        .transpose()
        .map_err(|e| fault(&e))?;
    let machine = machine_id(configured, &state).map_err(|e| fault(&e))?;
    let registry = Registry::shipped().map_err(|e| fault(&e))?;
    Ok(Some(EventStoreClone {
        driver,
        repo,
        layout,
        registry,
        machine,
    }))
}

/// Why an append that retries on a moved store did not land.
#[derive(Debug)]
pub enum AppendFault {
    /// Every attempt met a newer store than the one it read.
    Stale,
    /// The store refused the append for another reason.
    Refused(String),
}

impl EventStoreClone {
    /// Where the reads of the `project` stream keep their folded history: `<main checkout>/.fgos/cache/`. The
    /// common directory is the main checkout's Git directory, so its parent is that checkout. `None` when it has no
    /// parent: a read then walks from zero and caches nothing.
    pub fn checkpoint_file(layout: &Layout) -> Option<std::path::PathBuf> {
        Some(
            layout
                .common_dir
                .parent()?
                .join(".fgos/cache/event-history.json"),
        )
    }

    /// Everything recorded on `stream`, read the way every project-stream reader reads it. A read of the `project`
    /// stream continues from the shared checkpoint file, so its cost follows what is new and not the whole history.
    pub fn read_stream(&self, stream: &StreamId) -> Result<ReadResult, String> {
        let origin = if self.layout.store().exists() {
            StoreIdentity::open(&self.layout, &self.machine)
                .map_err(|e| e.to_string())?
                .store_id
        } else {
            String::new()
        };
        let request = ReadRequest {
            machine: &self.machine,
            layout: &self.layout,
            origin: &origin,
            streams: std::slice::from_ref(stream),
            cursor: &Cursor::default(),
            folded: &[],
            project: true,
        };
        // The file holds one query's history, so only the most read stream uses it: another stream would replace
        // it each time and neither would ever continue from it.
        match Self::checkpoint_file(&self.layout).filter(|_| stream.as_str() == "project") {
            Some(path) => read_checkpointed(
                &self.driver,
                &self.repo,
                request,
                None,
                &Checkpoint { path, reuse: true },
                None,
            ),
            None => read(&self.driver, &self.repo, request),
        }
        .map_err(|e| e.to_string())
    }

    /// Appends `event` to `stream` after the `cover` its writer read; a store that moved since refuses it with
    /// [`ErrorCode::StaleCursor`].
    pub fn append_after(
        &self,
        stream: &StreamId,
        writer: &str,
        cover: &std::collections::BTreeMap<String, u64>,
        event: EventInput,
    ) -> Result<AppendResult, Error> {
        append(
            &self.layout,
            &self.registry,
            AppendRequest {
                stream,
                events: &[event],
                cursor: cover,
                writer,
                machine: &self.machine,
                held_ranks: &[],
            },
        )
    }

    /// Appends one event to `stream` after what `next` read, trying again with a fresh read when the store
    /// moved. `next` reads the stream and answers the cover it read, the event to append and a value to
    /// return on success.
    pub fn append_after_read<T>(
        &self,
        stream: &StreamId,
        writer: &str,
        attempts: usize,
        mut next: impl FnMut()
            -> Result<(std::collections::BTreeMap<String, u64>, EventInput, T), String>,
    ) -> Result<T, AppendFault> {
        for _ in 0..attempts {
            let (cover, event, value) = next().map_err(AppendFault::Refused)?;
            match self.append_after(stream, writer, &cover, event) {
                Ok(_) => return Ok(value),
                Err(e) if e.code == ErrorCode::StaleCursor => continue,
                Err(e) => return Err(AppendFault::Refused(e.to_string())),
            }
        }
        Err(AppendFault::Stale)
    }
}

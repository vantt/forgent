//! The index lifecycle of a space, for the one lifecycle door (`fgos search-space status|stop|reset|run`) and for
//! the worker process itself. Every call takes one space id and the project root and derives the rest: none needs
//! the owner's profile or corpus, because opening a space records what these calls need in its directory.

use std::path::{Path, PathBuf};
use std::time::Duration;

use pkm_core::search as pkm;
use serde::Serialize;

use crate::embedder::EmbedderChoice;
use crate::error::SearchError;
use crate::inputs::{WorkerLauncher, WorkerStart};
use crate::layout::SpaceDir;
use crate::options::{database_only, search_options, Role};
use crate::prepare::recorded_corpus_root;
use crate::session::start_external;
use crate::space::{SpaceId, WorkerKind};
use crate::status::{wait_for, IndexStatus};

/// How long [`status`] keeps waiting on an index no worker holds: long enough for a worker that was just started
/// to take it, short enough that a wait on an index nobody is building returns.
const UNATTENDED_WAIT: Duration = Duration::from_secs(5);

/// Where the index of a project lives and which model it reads, for the lifecycle calls that touch the model.
#[derive(Debug, Clone, Copy)]
pub struct IndexHome<'a> {
    /// The project root: the directory that holds `.fgos`.
    pub project_root: &'a Path,
    /// The directory that holds the embedding model.
    pub model_dir: &'a Path,
    /// The embedder; [`EmbedderChoice::Model`] in production.
    pub embedder: EmbedderChoice,
}

/// What [`reset`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "result", rename_all = "kebab-case")]
pub enum ResetOutcome {
    /// The worker's crash history is cleared; `notes` documents that once crashed it are queued again.
    Reset {
        /// How many documents are queued again.
        notes: usize,
    },
    /// The space has no search index yet.
    NoIndex,
    /// A worker holds the index: stop it first.
    Busy,
}

/// Whether an index worker holds the index of `space` now. Reads only; starts and writes nothing.
pub fn worker_running(space: &SpaceId, project_root: &Path) -> bool {
    holds_worker(space, project_root)
}

pub(crate) fn holds_worker(space: &SpaceId, project_root: &Path) -> bool {
    let dir = SpaceDir::of(project_root, space);
    dir.search_db().exists() && pkm::probe(dir.path(), &database_only(&dir)).worker_running
}

/// The directory the index of an opened space reads, or the space directory itself when the corpus is gone (the
/// index can still be read, stopped and reset).
fn corpus_or_space_dir(space: &SpaceId, dir: &SpaceDir) -> PathBuf {
    recorded_corpus_root(space, dir).unwrap_or_else(|| dir.path().to_path_buf())
}

/// The search index of `space` now, or after waiting up to `wait` for it to be ready. Reads only: starts no worker
/// and loads no model.
///
/// A space with no index on disk is [`IndexState::Absent`](crate::IndexState::Absent). A wait ends early on a state
/// that waiting cannot heal (`absent`, `model-missing`, and `broken` once it has held for a few seconds: a cold
/// index answers `broken` for a moment) and, after a few seconds, on an index no worker holds: to build the index
/// of an `external` space, call [`start_worker`] first. The index of a `thread` space advances only while its
/// owner's session is open in some process.
pub fn status(space: &SpaceId, home: &IndexHome<'_>, wait: Option<Duration>) -> IndexStatus {
    let dir = SpaceDir::of(home.project_root, space);
    if !dir.search_db().exists() {
        return IndexStatus::absent();
    }
    let options = search_options(space, &dir, home.model_dir, home.embedder, Role::Bystander);
    let search = pkm::Search::open(&corpus_or_space_dir(space, &dir), &options);
    let read = || IndexStatus::of(&search.state());
    let status = match wait {
        None => read(),
        Some(wait) => {
            let unattended =
                |s: &IndexStatus, waited| !s.worker_running && waited >= UNATTENDED_WAIT;
            wait_for(wait, read, unattended).0
        }
    };
    search.close();
    status
}

/// Asks the index worker of `space` to stop and waits up to `wait` for it to release the index. `Ok(true)` when one
/// ran and stopped, `Ok(false)` when none ran. Deletes nothing.
pub fn stop(space: &SpaceId, project_root: &Path, wait: Duration) -> Result<bool, SearchError> {
    let dir = SpaceDir::of(project_root, space);
    if !dir.search_db().exists() {
        return Ok(false);
    }
    match pkm::stop_worker(dir.path(), &database_only(&dir), wait).map_err(SearchError::Failed)? {
        pkm::StopResult::Stopped => Ok(true),
        pkm::StopResult::NotRunning => Ok(false),
        pkm::StopResult::NotWritable => Err(SearchError::Failed(
            "the stop request could not be written: the search index is read-only".to_owned(),
        )),
        pkm::StopResult::TimedOut => Err(SearchError::Failed(format!(
            "the index worker did not stop within {} s",
            wait.as_secs()
        ))),
    }
}

/// Clears the crash history of the index worker of `space` (the `broken` state after repeated crashes, and its
/// back-off) and queues the documents that crashed it again. Deletes nothing: the index, the profile, the mirror
/// and the log stay. Needs no worker running; waits up to `wait` for the index lock.
pub fn reset(
    space: &SpaceId,
    project_root: &Path,
    wait: Duration,
) -> Result<ResetOutcome, SearchError> {
    let dir = SpaceDir::of(project_root, space);
    if !dir.search_db().exists() {
        return Ok(ResetOutcome::NoIndex);
    }
    Ok(
        match pkm::reset_worker(dir.path(), &database_only(&dir), wait)
            .map_err(SearchError::Failed)?
        {
            pkm::ResetResult::Reset { notes } => ResetOutcome::Reset { notes },
            pkm::ResetResult::NoIndex => ResetOutcome::NoIndex,
            pkm::ResetResult::Busy => ResetOutcome::Busy,
        },
    )
}

/// Runs the index worker of an `external` space in this process until it goes idle (after the space's
/// `worker_idle`) or is stopped. This is the body of the worker process the host's [`WorkerLauncher`] starts; it
/// blocks. Returns the worker's exit code: 0 idle or stopped, 75 another worker holds the index, 78 cannot run, 1
/// failed.
///
/// [`SearchError::NotExternal`] for a `thread` space, [`SearchError::NeverOpened`] when the space was never opened
/// in this project (or its corpus is gone).
///
/// The worker reads the corpus under the tree's own default profile, not the owner's: for an `external` space the
/// owner's profile shapes the answers of a session, not what the worker embeds.
pub fn run_worker(space: &SpaceId, home: &IndexHome<'_>) -> Result<u8, SearchError> {
    let (dir, corpus) = external_corpus(space, home.project_root)?;
    let options = search_options(space, &dir, home.model_dir, home.embedder, Role::Bystander);
    Ok(pkm::run_worker(&corpus, &options, None))
}

/// Starts the worker process of an `external` space through `launcher` when none holds its index, for a caller
/// that is not the owner (the lifecycle door waiting for an index). Same refusals as [`run_worker`].
pub fn start_worker(
    space: &SpaceId,
    project_root: &Path,
    launcher: &dyn WorkerLauncher,
) -> Result<WorkerStart, SearchError> {
    external_corpus(space, project_root)?;
    Ok(start_external(space, project_root, Some(launcher)))
}

fn external_corpus(
    space: &SpaceId,
    project_root: &Path,
) -> Result<(SpaceDir, PathBuf), SearchError> {
    if space.space().worker != WorkerKind::External {
        return Err(SearchError::NotExternal(space.clone()));
    }
    let dir = SpaceDir::of(project_root, space);
    let corpus =
        recorded_corpus_root(space, &dir).ok_or_else(|| SearchError::NeverOpened(space.clone()))?;
    Ok((dir, corpus))
}

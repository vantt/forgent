//! An open space: the session a caller asks. Opening prepares the space directory, starts the worker the space
//! declares, and opens the index; the questions themselves are methods of [`Session`] (here: state, wait, query;
//! in `locate` and `rules`: the locate request and the rule questions).

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pkm_core::search as pkm;
use pkm_core::service::{installed, Session as IndexSession, SessionConfig};
use serde_json::{json, Map, Value};

use crate::error::SearchError;
use crate::inputs::{SpaceInputs, WorkerRequest, WorkerStart};
use crate::layout::SpaceDir;
use crate::lifecycle::holds_worker;
use crate::options::{database_only, index_options, search_options, Role};
use crate::prepare::{prepare, Prepared};
use crate::reader::{self, PrivateCopy};
use crate::space::{Granularity, SpaceId, Threshold, WorkerKind};
use crate::status::{wait_for, IndexState, IndexStatus};

/// How long a worker process that was just started gets to take the index before the session opens anyway: a
/// session opened before a worker holds the index reads the missing index as broken.
const WORKER_LOCK_WAIT: Duration = Duration::from_secs(5);

/// How long a question by note waits for that note to be in the index with its meaning vector.
const NOTE_WAIT: Duration = Duration::from_secs(60);

/// How long dropping a session waits for the worker thread of a `thread` space to stop.
const CLOSE_WAIT: Duration = Duration::from_secs(60);

/// One stop request of a closing session; the request is repeated until the worker has stopped.
const CLOSE_STOP_WAIT: Duration = Duration::from_secs(10);

/// How long a graph question waits for the first graph index of a session.
pub(crate) const GRAPH_WAIT: Duration = Duration::from_secs(120);

/// One question to a search index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask<'a> {
    /// Free text. The hits are ranked, and their scores are rescored for the ranking (the best hit comes back as
    /// 1.0, the worst as 0.0), so **no threshold applies** to them.
    Text(&'a str),
    /// A note of the index, by its path inside the corpus (for a mirror corpus: [`MirrorFile::path`]). The scores
    /// are cosines, the measure a space's threshold is declared in, so this is the way to ask "is anything the
    /// same as this?". The note itself never comes back among the hits, and neither does a note it links to.
    ///
    /// The index answers a note it does not hold, and a corpus with notes that failed to index, with fewer hits
    /// or none, which a caller would read as "nothing is the same". So the question first hands the note to the
    /// index and waits for its vector, and refuses with [`SearchError::Incomplete`] when the note is not held
    /// under exactly this path or any note of the corpus failed.
    ///
    /// [`MirrorFile::path`]: crate::MirrorFile::path
    Note(&'a str),
}

/// One hit of a query.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Hit {
    /// The note, by its path inside the corpus.
    pub path: String,
    /// The score; what it means depends on how the question was asked, see [`Ask`].
    pub score: f32,
    /// On a space that declares `granularity: unit`: the id of the unit inside the note that this hit is, as the
    /// owner's pack names it (the `id` of a list entry). `None` there marks a hit on the whole note: the match
    /// lies outside every unit (for example in a comment above the list), so it names no unit. Always `None` on a
    /// space that answers whole notes.
    pub unit: Option<String>,
}

/// An open search space. It names exactly one space for its whole life; dropping it releases the index (and, for
/// a `thread` space, stops and joins the worker thread).
pub struct Session {
    space: SpaceId,
    pub(crate) index: ClosingIndex,
    pub(crate) graph_db: std::path::PathBuf,
    search_db: std::path::PathBuf,
    worker: WorkerStart,
    with_search: bool,
    /// The private copy of the graph database a read-only session works on; dropped after the index closes.
    _private: Option<PrivateCopy>,
}

/// The index session, closed within a bound.
///
/// Closing the index of a `thread` space asks its worker thread to stop once, for ten seconds, and then joins the
/// thread without a bound. A worker that is slow to read the request (a slow disk, a loaded machine) outlives it,
/// and the join never returns. So the close runs on a thread of its own, which repeats the stop request until the
/// worker has stopped, and the drop waits for it at most [`CLOSE_WAIT`]. Past the bound the worker is left to that
/// thread: the caller goes on, and the index stays held until the worker stops or the process ends.
pub(crate) struct ClosingIndex {
    index: Option<IndexSession>,
    /// The space directory when this session runs the worker thread itself.
    own_worker: Option<SpaceDir>,
}

impl std::ops::Deref for ClosingIndex {
    type Target = IndexSession;

    fn deref(&self) -> &IndexSession {
        self.index
            .as_ref()
            .expect("the index is open until the session is dropped")
    }
}

impl Drop for ClosingIndex {
    fn drop(&mut self) {
        let (Some(index), Some(dir)) = (self.index.take(), self.own_worker.take()) else {
            return;
        };
        let (closed, wait) = std::sync::mpsc::channel();
        let close = move || {
            while matches!(
                pkm::stop_worker(dir.path(), &database_only(&dir), CLOSE_STOP_WAIT),
                Ok(pkm::StopResult::TimedOut)
            ) {}
            drop(index);
            let _ = closed.send(());
        };
        if std::thread::Builder::new()
            .name("search-space-close".to_owned())
            .spawn(close)
            .is_ok()
        {
            let _ = wait.recv_timeout(CLOSE_WAIT);
        }
    }
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("space", &self.space)
            .field("worker", &self.worker)
            .field("with_search", &self.with_search)
            .finish()
    }
}

/// Opens `space` for questions by text and by meaning.
///
/// In order: refuses a corpus of the wrong kind; writes the profile (with the space's threshold) and the packs
/// into the space directory, only when changed; for a mirror corpus, makes the mirror hold exactly the files
/// handed in; removes the index when the declaration behind it changed, so it is built again; for an `external`
/// space with a launcher and no worker running, starts one through the launcher; then opens the index. It does
/// not wait for the index: ask [`Session::ensure_ready`] with a bound.
///
/// A `thread` space indexes in a thread of this process for as long as the session lives, so its caller must wait
/// for ready before it asks, and a caller that drops the session at once leaves the index unfinished.
pub fn open(space: &SpaceId, inputs: &SpaceInputs<'_>) -> Result<Session, SearchError> {
    open_with(space, inputs, true)
}

/// Opens `space` for the graph questions only ([`Session::in_force`], [`Session::findings`]): no search index is
/// opened, no worker starts and no embedding model is touched. A query, a locate or a wait on such a session is
/// [`SearchError::NoSearch`].
pub fn open_graph(space: &SpaceId, inputs: &SpaceInputs<'_>) -> Result<Session, SearchError> {
    open_with(space, inputs, false)
}

/// Opens `space` for questions without writing anything in its space directory: the profile, packs, digest and
/// databases stay as the process that owns the index left them, no worker starts and the index is never started
/// over. The session works on a private copy of the graph database (see the `reader` module), removed when it
/// closes. Only an `external` space has such a reader.
///
/// An index that is not there is [`SearchError::Unreadable`] with [`Unreadable::NotBuilt`]; one built from another
/// declaration or corpus directory is [`Unreadable::OtherDeclaration`]; a graph index being written at this
/// moment is [`Unreadable::Busy`].
///
/// [`Unreadable`]: crate::Unreadable
/// [`Unreadable::NotBuilt`]: crate::Unreadable::NotBuilt
/// [`Unreadable::OtherDeclaration`]: crate::Unreadable::OtherDeclaration
/// [`Unreadable::Busy`]: crate::Unreadable::Busy
pub fn open_reader(space: &SpaceId, inputs: &SpaceInputs<'_>) -> Result<Session, SearchError> {
    let (dir, corpus_root) = reader::check(space, inputs)?;
    let copy = reader::private_graph(space, &dir, inputs.read_lock)?;
    Ok(assemble(
        space,
        inputs,
        &dir,
        &corpus_root,
        WorkerStart::NoLauncher,
        true,
        Some(copy),
    ))
}

fn open_with(
    space: &SpaceId,
    inputs: &SpaceInputs<'_>,
    with_search: bool,
) -> Result<Session, SearchError> {
    let dir = SpaceDir::of(inputs.project_root, space);
    if with_search && reader::readable_without_writing(space, &dir) {
        return open_reader(space, inputs);
    }
    let Prepared { dir, corpus_root } = prepare(space, inputs)?;
    let worker = match index_options(space).worker {
        WorkerKind::Thread => WorkerStart::InProcess,
        WorkerKind::External if !with_search => WorkerStart::NoLauncher,
        WorkerKind::External => start_external(space, inputs.project_root, inputs.launcher),
    };
    Ok(assemble(
        space,
        inputs,
        &dir,
        &corpus_root,
        worker,
        with_search,
        None,
    ))
}

/// Opens the index of a prepared (or checked) space directory.
fn assemble(
    space: &SpaceId,
    inputs: &SpaceInputs<'_>,
    dir: &SpaceDir,
    corpus_root: &Path,
    worker: WorkerStart,
    with_search: bool,
    private: Option<PrivateCopy>,
) -> Session {
    let options = index_options(space);
    let graph_db = private
        .as_ref()
        .map_or_else(|| dir.graph_db(), PrivateCopy::graph_db);
    let mut config = SessionConfig::new(corpus_root);
    config.db = Some(graph_db.clone());
    config.profile = Some(dir.profile());
    if options.check_before_each_question {
        config.refresh_every = Some(0.0);
    }
    let index = if with_search {
        config.search =
            search_options(space, dir, inputs.model_dir, inputs.embedder, Role::Session);
        IndexSession::open(config)
    } else {
        IndexSession::start(config, installed(), None)
    };
    let own_worker = (with_search && options.worker == WorkerKind::Thread).then(|| dir.clone());
    Session {
        space: space.clone(),
        index: ClosingIndex {
            index: Some(index),
            own_worker,
        },
        graph_db,
        search_db: dir.search_db(),
        worker,
        with_search,
        _private: private,
    }
}

/// Starts the worker process of an `external` space through `launcher` when none holds the index, and gives a new
/// one a short moment to take it.
pub(crate) fn start_external(
    space: &SpaceId,
    project_root: &Path,
    launcher: Option<&dyn crate::inputs::WorkerLauncher>,
) -> WorkerStart {
    if holds_worker(space, project_root) {
        return WorkerStart::AlreadyRunning;
    }
    let Some(launcher) = launcher else {
        return WorkerStart::NoLauncher;
    };
    let dir = crate::layout::SpaceDir::of(project_root, space);
    let request = WorkerRequest {
        space,
        project_root,
        log: &dir.worker_log(),
    };
    if let Err(error) = launcher.start(&request) {
        return WorkerStart::Failed(error.to_string());
    }
    let deadline = Instant::now() + WORKER_LOCK_WAIT;
    while !holds_worker(space, project_root) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    WorkerStart::Started
}

impl Session {
    /// The one space this session asks.
    pub fn space(&self) -> &SpaceId {
        &self.space
    }

    /// The space's threshold, from the declaration file: the one number a caller compares a [`Ask::Note`] score
    /// with. `None` for a space that only ranks.
    pub fn threshold(&self) -> Option<&'static Threshold> {
        self.space.space().threshold.as_ref()
    }

    /// When the search index was last written: the later of its database and its write-ahead log. `None` when
    /// neither can be read.
    pub fn index_updated_at(&self) -> Option<std::time::SystemTime> {
        let mut wal = self.search_db.as_os_str().to_owned();
        wal.push("-wal");
        [self.search_db.clone(), wal.into()]
            .iter()
            .filter_map(|file| std::fs::metadata(file).and_then(|m| m.modified()).ok())
            .max()
    }

    /// What opening did about the index worker; an `external` space whose launcher refused says so here, and the
    /// session still answers from whatever the index holds.
    pub fn worker_start(&self) -> &WorkerStart {
        &self.worker
    }

    pub(crate) fn search(&self) -> Result<Arc<pkm::Search>, SearchError> {
        if !self.with_search {
            return Err(SearchError::NoSearch);
        }
        self.index.search().ok_or(SearchError::NoSearch)
    }

    /// The search index now. Reads only. A session opened with [`open_graph`] reports `broken` with the reason
    /// that no search is open.
    pub fn status(&self) -> IndexStatus {
        match self.search() {
            Ok(search) => IndexStatus::of(&search.state()),
            Err(_) => IndexStatus {
                state: IndexState::Broken,
                reason: Some(SearchError::NoSearch.to_string()),
                ..IndexStatus::absent()
            },
        }
    }

    /// Waits up to `wait` for the search index to answer by meaning, and returns its status once it is ready.
    ///
    /// Gives up at once, without spending the wait, on a missing model (waiting cannot heal it); gives up after
    /// `wait` when the index is still `starting` or `indexing`. A `broken` answer is final only once it has held
    /// for a few seconds: an index that is being created answers `broken` for a moment (its database is locked by
    /// the worker writing it), and the wait rides that out inside the bound. Either way the error is
    /// [`SearchError::NotReady`] and carries the status reached, so a caller that answers partially reads
    /// `status.state` from it.
    pub fn ensure_ready(&self, wait: Duration) -> Result<IndexStatus, SearchError> {
        let search = self.search()?;
        let (status, waited) = wait_for(wait, || IndexStatus::of(&search.state()), |_, _| false);
        if status.state == IndexState::Ready {
            Ok(status)
        } else {
            Err(SearchError::NotReady { status, waited })
        }
    }

    /// The notes nearest to `ask`, best first, at most `limit`. On a space that declares `granularity: unit` a hit
    /// is one unit of a note instead ([`Hit::unit`]), so one note gives several hits.
    ///
    /// Answers only from a ready index (a partial index would answer from text alone, and a threshold would not
    /// mean the same): otherwise [`SearchError::NotReady`], without waiting; call [`Session::ensure_ready`] first
    /// (it also rides out the moment a cold index answers `broken`).
    /// The index cuts its hits to `limit` before the caller filters them, so a caller that drops some hits (the
    /// note itself, notes outside a set) asks for a limit that covers them.
    pub fn query(&self, ask: Ask<'_>, limit: usize) -> Result<Vec<Hit>, SearchError> {
        let search = self.search()?;
        let status = IndexStatus::of(&search.state());
        if status.state != IndexState::Ready {
            return Err(SearchError::not_ready(status));
        }
        if let Ask::Note(path) = ask {
            self.require_whole_answer(&search, path, &status)?;
        }
        let mut args = Map::new();
        match ask {
            Ask::Text(text) => args.insert("query".into(), json!(text)),
            Ask::Note(path) => args.insert("path".into(), json!(path)),
        };
        args.insert("limit".into(), json!(limit));
        let granularity = self.space.space().granularity;
        if granularity == Granularity::Unit {
            args.insert("granularity".into(), json!(granularity.as_str()));
        }
        let reply = self
            .index
            .query("search", args)
            .map_err(|e| SearchError::Failed(format!("search failed: {e}")))?;
        if let Some(error) = reply.get("error") {
            return Err(self.reply_error("search", error, &reply));
        }
        Ok(reply
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| {
                Some(Hit {
                    path: item.get("id")?.as_str()?.to_owned(),
                    score: item.get("score")?.as_f64()? as f32,
                    unit: item
                        .pointer("/span/unit")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                })
            })
            .collect())
    }

    /// Makes sure a question by note is answered from an index that holds the note and every other note.
    fn require_whole_answer(
        &self,
        search: &pkm::Search,
        path: &str,
        status: &IndexStatus,
    ) -> Result<(), SearchError> {
        if status.failed > 0 {
            return Err(SearchError::Incomplete(format!(
                "{} chunk(s) of search space {} failed to index, so a note could be missed",
                status.failed, self.space
            )));
        }
        let deadline = Instant::now() + NOTE_WAIT;
        let held_as = loop {
            let outcome = search
                .sync(&[path.to_owned()], Duration::from_secs(5))
                .map_err(|e| SearchError::Failed(format!("search failed: {e}")))?
                .into_iter()
                .next();
            match outcome {
                // No worker of this session (an `external` space): the index is as its own worker left it.
                Some(o) if o.text == pkm::TextSync::NoWorker => break o.path,
                Some(o)
                    if o.text == pkm::TextSync::Applied && o.vector == pkm::VectorSync::Done =>
                {
                    break o.path
                }
                Some(o) if o.text != pkm::TextSync::Excluded && Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Some(o) => {
                    return Err(SearchError::Incomplete(format!(
                        "note {path} of search space {} is not in the index (text {}, vector {})",
                        self.space,
                        o.text.as_str(),
                        o.vector.as_str()
                    )))
                }
                None => {
                    return Err(SearchError::Incomplete(format!(
                        "note {path} of search space {} is not in the index",
                        self.space
                    )))
                }
            }
        };
        let vectors = search
            .note_vectors()
            .map_err(|e| SearchError::Failed(format!("search failed: {e}")))?;
        if vectors.iter().any(|(held, _)| *held == held_as) {
            Ok(())
        } else {
            Err(SearchError::Incomplete(format!(
                "note {path} of search space {} has no meaning vector in the index",
                self.space
            )))
        }
    }

    /// The error of a reply that carries an `error` key: not-ready with the state the reply reports, or the
    /// failure in words.
    pub(crate) fn reply_error(&self, what: &str, error: &Value, reply: &Value) -> SearchError {
        if error.as_str() == Some(pkm::NOT_READY) {
            return SearchError::not_ready(
                self.status()
                    .with_reported(reply["state"].as_str(), reply["action"].as_str()),
            );
        }
        let words = error
            .as_str()
            .map_or_else(|| error.to_string(), str::to_owned);
        SearchError::Failed(format!("{what} failed: {words}"))
    }
}

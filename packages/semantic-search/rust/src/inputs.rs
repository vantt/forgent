//! What a caller hands in to open a space, and the one port the crate asks of the host.

use std::fs::File;
use std::io;
use std::path::Path;

use crate::embedder::EmbedderChoice;
use crate::space::{CorpusKind, SpaceId};

/// Everything the owner of a space hands in to open it.
///
/// There is no index, profile or log path here: the crate derives all of them from the space id under
/// `<project_root>/.fgos/runtime/search-spaces/<id>/`.
#[derive(Clone, Copy)]
pub struct SpaceInputs<'a> {
    /// The project root: the directory that holds `.fgos`.
    pub project_root: &'a Path,
    /// What the space reads; its kind must be the one the space declares.
    pub corpus: Corpus<'a>,
    /// The text of the owner's profile: the corpus's include and exclude rules, types and facets. It must not
    /// declare a top-level `audit:` section when the space declares a threshold: the crate appends that section
    /// with the space's number, so the declaration file stays the one source of it.
    pub profile: &'a str,
    /// The owner's pack files, written beside the profile under their file names (the profile names them in
    /// `vault.pack_files`). Empty for a space without packs.
    pub packs: &'a [Pack<'a>],
    /// The directory that holds the embedding model (`<model id>@<commit>/`); see the `model` module.
    pub model_dir: &'a Path,
    /// The embedder; [`EmbedderChoice::Model`] in production.
    pub embedder: EmbedderChoice,
    /// The host's way to start the worker process of an `external` space. `None` starts nothing: the session then
    /// reads the index as it is. Ignored for a `thread` space.
    pub launcher: Option<&'a dyn WorkerLauncher>,
    /// The host's way to hold a shared kernel lock on the index's build lock while a reader copies the index
    /// ([`open_reader`](crate::open_reader)). `None` takes no lock: only for a caller that knows no process writes
    /// the index. Ignored by a session that writes.
    pub read_lock: Option<&'a dyn ReadLock>,
}

/// The corpus a caller hands in.
#[derive(Debug, Clone, Copy)]
pub enum Corpus<'a> {
    /// A directory the caller names. The crate reads it and never writes there. Every path the index answers with
    /// is relative to it.
    Tree(&'a Path),
    /// The complete list of files the space holds from now on. The crate makes the tree under its space directory
    /// hold exactly these files (rewriting only those whose bytes differ, deleting what is no longer listed) and is
    /// the only code that deletes there. None of them has to exist anywhere else.
    Mirror(&'a [MirrorFile<'a>]),
}

impl Corpus<'_> {
    /// The kind of this corpus.
    pub fn kind(&self) -> CorpusKind {
        match self {
            Corpus::Tree(_) => CorpusKind::Tree,
            Corpus::Mirror(_) => CorpusKind::Mirror,
        }
    }
}

/// One file of a mirror corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MirrorFile<'a> {
    /// The path of the file inside the corpus, `/`-separated and relative (`plans/backlog/p-1.md`); the same text
    /// names the note in a query by note and in a hit. A path that is absolute or holds `.` or `..` is refused.
    pub path: &'a str,
    /// The bytes of the file.
    pub bytes: &'a [u8],
}

/// One pack file of the owner's profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack<'a> {
    /// The plain file name the profile's `vault.pack_files` names (`ace.yaml`); no directory.
    pub file_name: &'a str,
    /// The text of the pack.
    pub text: &'a str,
}

/// The shared kernel lock a reader holds on the index's build lock: the host's port, like [`WorkerLauncher`].
///
/// The crate never names a lock primitive. The host implements this over its one lock door and hands it in.
pub trait ReadLock {
    /// Takes a shared lock on the open file `file` without waiting. The lock lasts until `file` is closed.
    /// [`SharedLock::Busy`] is a writer holding it; an error of kind `Unsupported` is a file system without locks,
    /// and the reader copies as it is.
    fn try_shared(&self, file: &File) -> io::Result<SharedLock>;
}

/// The answer of [`ReadLock::try_shared`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedLock {
    /// The shared lock is held.
    Held,
    /// Another process holds the lock for writing.
    Busy,
}

/// The index worker of an `external` space as a process: the host's port.
///
/// The crate never spawns a process. When it opens an `external` space whose index no worker holds, it asks this
/// port once, then waits a short moment for the new worker to take the index.
pub trait WorkerLauncher {
    /// Starts a detached process that calls [`run_worker`](crate::run_worker) for `request.space` in
    /// `request.project_root` (with the same model directory and embedder the opener used), sends its output to
    /// `request.log`, and returns without waiting for it. An error leaves the index as it is; the session reports
    /// it in [`WorkerStart::Failed`].
    fn start(&self, request: &WorkerRequest<'_>) -> io::Result<()>;
}

/// What the host needs to start one worker process.
#[derive(Debug, Clone, Copy)]
pub struct WorkerRequest<'a> {
    /// The space whose worker to start.
    pub space: &'a SpaceId,
    /// The project root the space was opened in.
    pub project_root: &'a Path,
    /// The file the worker's output goes to, inside the space directory. Its directory exists.
    pub log: &'a Path,
}

/// What opening a space did about its index worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerStart {
    /// A `thread` space: the worker is a thread of this session.
    InProcess,
    /// An `external` space whose worker was already running.
    AlreadyRunning,
    /// An `external` space: the launcher started a worker.
    Started,
    /// An `external` space with no worker running and no launcher handed in: nothing was started.
    NoLauncher,
    /// An `external` space: the launcher refused; its reason.
    Failed(String),
}

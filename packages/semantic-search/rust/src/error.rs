//! The one error type of the index calls.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use crate::space::{CorpusKind, SpaceId};
use crate::status::{IndexState, IndexStatus};

/// Why an index call did not answer.
///
/// The variants separate what a caller does next: fix its input ([`SearchError::InvalidInput`],
/// [`SearchError::Invalid`], [`SearchError::CorpusMismatch`]), wait or fetch the model
/// ([`SearchError::NotReady`]), or report a failure of the machinery (the rest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    /// The corpus handed in is not the kind the space declares.
    CorpusMismatch {
        /// The space asked.
        space: SpaceId,
        /// The kind its declaration names.
        declared: CorpusKind,
        /// The kind the caller handed in.
        given: CorpusKind,
    },
    /// Something the caller handed in is refused before anything is written: a mirror path that leaves the tree,
    /// a pack file name with a directory in it, a profile that declares the threshold itself.
    InvalidInput(String),
    /// A file or directory of the space directory (or the corpus) could not be read or written.
    Io {
        /// The path, as text.
        path: String,
        /// The operating system's reason.
        error: String,
    },
    /// The search index is not ready to answer by meaning. `status.state` says which way: `model-missing` (fetch
    /// the model), `broken` (`status.reason` says why), or still `starting` / `indexing` after `waited`.
    NotReady {
        /// The index when the call gave up.
        status: IndexStatus,
        /// How long the call waited; zero for a call that does not wait.
        waited: Duration,
    },
    /// The session was opened without search (`open_graph`), so it answers the graph questions only.
    NoSearch,
    /// The question itself is wrong: an unknown region value, a gold set that does not read.
    Invalid(String),
    /// A worker holds the index and did not release it in time, so the index could not be started over.
    Busy(SpaceId),
    /// The call needs a space whose worker is `external`; this one's is a thread of its caller.
    NotExternal(SpaceId),
    /// The space has never been opened in this project, so there is no corpus to work on yet.
    NeverOpened(SpaceId),
    /// A question by note ([`crate::Ask::Note`]) cannot be answered in full: the note asked about is not in the
    /// index with its meaning vector, or some notes of the corpus failed to index. The index would answer with
    /// fewer hits or none, which reads as "nothing is the same", so the call refuses instead.
    Incomplete(String),
    /// A read-only open ([`crate::open_reader`], or [`crate::open`] on a space directory that cannot be written)
    /// found no index it can read, and it writes nothing to make one.
    Unreadable {
        /// The space asked.
        space: SpaceId,
        /// Why there is nothing to read.
        why: Unreadable,
    },
    /// The machinery failed: the reason, in words.
    Failed(String),
}

/// Why a read-only open has no index to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unreadable {
    /// The space directory holds no profile, digest or index yet: no process that may write it has built one.
    NotBuilt,
    /// The index on disk was built for another declaration or another corpus directory; the reason, in words.
    OtherDeclaration(String),
    /// A process is writing the graph index at this moment, so a private copy of it could be torn.
    Busy,
}

impl SearchError {
    pub(crate) fn io(path: &Path, error: impl fmt::Display) -> SearchError {
        SearchError::Io {
            path: path.display().to_string(),
            error: error.to_string(),
        }
    }

    pub(crate) fn not_ready(status: IndexStatus) -> SearchError {
        SearchError::NotReady {
            status,
            waited: Duration::ZERO,
        }
    }
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchError::CorpusMismatch {
                space,
                declared,
                given,
            } => write!(
                f,
                "search space {space} declares a {} corpus, but a {} corpus was handed in [corpus-mismatch]",
                declared.as_str(),
                given.as_str()
            ),
            SearchError::InvalidInput(why) | SearchError::Invalid(why) | SearchError::Failed(why) => {
                f.write_str(why)
            }
            SearchError::Incomplete(why) => write!(f, "{why} [index-incomplete]"),
            SearchError::Io { path, error } => write!(f, "{path}: {error}"),
            SearchError::NotReady { status, waited } => match status.state {
                IndexState::ModelMissing => {
                    f.write_str("the embedding model is missing or incomplete")
                }
                IndexState::Broken => write!(
                    f,
                    "search is broken: {}",
                    status.reason.as_deref().unwrap_or("no reason given")
                ),
                state if waited.is_zero() => write!(f, "search is {state}, not ready"),
                state => write!(f, "search was still {state} after {} s", waited.as_secs()),
            },
            SearchError::NoSearch => f.write_str("the search is not open"),
            SearchError::Busy(space) => write!(
                f,
                "an index worker of search space {space} is running and did not stop [busy]"
            ),
            SearchError::NotExternal(space) => write!(
                f,
                "search space {space} runs its index worker as a thread of its caller; it has no worker process [not-external]"
            ),
            SearchError::Unreadable { space, why } => match why {
                Unreadable::NotBuilt => write!(
                    f,
                    "search space {space} has no index here yet, and this call may not write one [not-built]"
                ),
                Unreadable::OtherDeclaration(reason) => write!(
                    f,
                    "the index of search space {space} cannot be read as it is: {reason} [other-declaration]"
                ),
                Unreadable::Busy => write!(
                    f,
                    "the graph index of search space {space} is being written right now [index-busy]"
                ),
            },
            SearchError::NeverOpened(space) => write!(
                f,
                "search space {space} has never been opened in this project [never-opened]"
            ),
        }
    }
}

impl std::error::Error for SearchError {}

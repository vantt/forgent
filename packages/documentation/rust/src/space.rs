//! The search-space adapter: answers the locate port from the `doc-locate` space of `fgos-semantic-search`. The
//! corpus (the docs root) is read-only to the space; the index, the profile file and the worker's log are the
//! space's own, and this crate holds no path of them. Paths cross the boundary with a `docs/` prefix added, so
//! callers see repository paths. The door's own words (what a person runs about an index state) are here.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use fgos_semantic_search::{
    open, open_reader, Corpus, IndexState as SpaceState, IndexStatus, LocateCandidate, LocateGroup,
    LocateRequest, LocatedPart, ReadLock, SearchError, Session, SpaceId, SpaceInputs, Unreadable,
    WorkerStart, DOC_LOCATE,
};
use serde_json::Value;

pub use fgos_semantic_search::{EmbedderChoice, SharedLock, WorkerLauncher};

use crate::port::{
    Answer, Candidate, Freshness, Group, IndexKind, IndexState, LocateError, Locator, Part, Place,
    Query, Registration, CANDIDATES_MAX,
};
use crate::profile::{self, PLATFORM};
use crate::scan;

/// The prefix that turns a corpus path into a repository path.
pub const DOCS_PREFIX: &str = "docs/";

/// The search space `fgos doc locate` asks.
pub fn space() -> SpaceId {
    SpaceId::parse(DOC_LOCATE).expect("the doc-locate space is declared")
}

/// What the composition root hands over to open the locator: the project, its corpus, the machine's model folder
/// and the way to start the index worker. No index, profile or log path: the space derives them.
#[derive(Clone, Copy)]
pub struct LocateHome<'a> {
    /// The directory that holds `.fgos`.
    pub project_root: &'a Path,
    /// The documentation corpus; only read.
    pub docs_root: &'a Path,
    /// The folder that holds `<model id>@<commit>/`.
    pub model_dir: &'a Path,
    pub embedder: EmbedderChoice,
    /// Starts the index worker process when none runs; `None` starts nothing.
    pub launcher: Option<&'a dyn WorkerLauncher>,
    /// The shared lock a reader takes on the index's build lock while it copies the index; see [`ReadLock`].
    pub read_lock: Option<&'a dyn ReadLock>,
    /// Read the index without writing it: `project_root` and `docs_root` are the main checkout's, the profile, packs
    /// and databases stay as the active release left them, no worker starts and the corpus of the index is never
    /// handed another directory. A space directory that cannot be written is read this way whatever this says.
    pub reader: bool,
}

/// Why a locate measurement did not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalError {
    /// The index does not answer by meaning yet; a partial index would measure the text branch alone.
    NotReady {
        state: IndexKind,
        /// Seconds left by the worker's estimate; only while indexing.
        eta_s: Option<u64>,
        /// Opening the locator started the index worker.
        worker_started: bool,
    },
    /// The gold set does not read.
    Invalid(String),
    /// The index failed.
    Failed(String),
}

/// A locator over the `doc-locate` space of one project.
pub struct SpaceLocator {
    read: Read,
    docs_root: PathBuf,
}

/// What the locator reads: the open space, or the reason a read-only open found no index.
enum Read {
    Open(Session),
    /// No index to read; it answers `partial` with this state, and the sentence that says where to build it.
    Unreadable(IndexState),
}

impl SpaceLocator {
    /// Renders the profile from the corpus and opens the space: the space writes the profile only when it changed,
    /// and starts the index worker through `home.launcher` when none runs. It does not wait for the index.
    pub fn open(home: &LocateHome<'_>) -> Result<SpaceLocator, LocateError> {
        let rendered = profile::render(home.docs_root)
            .map_err(|e| LocateError::Failed(format!("cannot render the locate profile: {e}")))?;
        let inputs = SpaceInputs {
            project_root: home.project_root,
            corpus: Corpus::Tree(home.docs_root),
            profile: &rendered,
            packs: &[],
            model_dir: home.model_dir,
            embedder: home.embedder,
            launcher: home.launcher,
            read_lock: home.read_lock,
        };
        let opened = if home.reader {
            open_reader(&space(), &inputs)
        } else {
            open(&space(), &inputs)
        };
        let read = match opened {
            Ok(session) => Read::Open(session),
            Err(SearchError::Unreadable { why, .. }) => {
                Read::Unreadable(unreadable_state(&why, home.project_root))
            }
            Err(e) => return Err(LocateError::Failed(e.to_string())),
        };
        Ok(SpaceLocator {
            read,
            docs_root: home.docs_root.to_path_buf(),
        })
    }

    /// Waits up to `timeout` for the search index to be ready; returns the state reached.
    pub fn ensure_ready(&self, timeout: Duration) -> IndexState {
        let Read::Open(session) = &self.read else {
            return self.state();
        };
        match session.ensure_ready(timeout) {
            Ok(status) | Err(SearchError::NotReady { status, .. }) => index_state(&status),
            Err(_) => self.state(),
        }
    }

    /// Measures locate over a gold set whose paths are repository paths (`docs/...`), only on a ready index.
    pub fn eval(&self, gold: &str) -> Result<Value, EvalError> {
        let Read::Open(session) = &self.read else {
            let state = self.state();
            return Err(EvalError::NotReady {
                state: state.kind,
                eta_s: None,
                worker_started: false,
            });
        };
        let failure = |error: SearchError| match error {
            SearchError::NotReady { status, .. } => EvalError::NotReady {
                state: kind(status.state),
                eta_s: status.eta_s,
                worker_started: session.worker_start() == &WorkerStart::Started,
            },
            SearchError::Invalid(why) => EvalError::Invalid(why),
            other => EvalError::Failed(other.to_string()),
        };
        session.ensure_ready(Duration::ZERO).map_err(failure)?;
        session.locate_eval(gold, DOCS_PREFIX).map_err(failure)
    }
}

impl Locator for SpaceLocator {
    fn locate(&self, query: &Query) -> Result<Answer, LocateError> {
        let Read::Open(session) = &self.read else {
            return Ok(partial_answer(self.state()));
        };
        let region = [("area", &query.area), ("question", &query.question)]
            .into_iter()
            .filter(|(_, values)| !values.is_empty())
            .map(|(facet, values)| (facet.to_owned(), values.clone()))
            .collect();
        let request = LocateRequest {
            parts: query.parts.clone(),
            region,
            top: CANDIDATES_MAX,
        };
        match session.locate(&request) {
            Ok(reply) => {
                let state = index_state(&reply.status);
                let partial = state.kind != IndexKind::Ready;
                Ok(Answer {
                    partial,
                    state: state.kind,
                    action: partial.then_some(state.action),
                    parts: reply.parts.into_iter().map(part).collect(),
                    group: reply
                        .groups
                        .map(|groups| groups.into_iter().map(group).collect()),
                    index_updated_ms: None,
                    stale_documents: None,
                })
            }
            Err(SearchError::NotReady { status, .. }) => Ok(partial_answer(index_state(&status))),
            Err(SearchError::Invalid(why)) => Err(LocateError::Invalid(why)),
            Err(other) => Err(LocateError::Failed(other.to_string())),
        }
    }

    fn state(&self) -> IndexState {
        match &self.read {
            Read::Open(session) => index_state(&session.status()),
            Read::Unreadable(state) => state.clone(),
        }
    }

    fn worker_failure(&self) -> Option<String> {
        match &self.read {
            Read::Open(session) => match session.worker_start() {
                WorkerStart::Failed(why) => Some(why.clone()),
                _ => None,
            },
            Read::Unreadable(_) => None,
        }
    }

    fn freshness(&self) -> Freshness {
        let Read::Open(session) = &self.read else {
            return Freshness::default();
        };
        let Some(updated) = session.index_updated_at() else {
            return Freshness::default();
        };
        Freshness {
            updated_ms: updated
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|d| i64::try_from(d.as_millis()).ok()),
            stale_documents: scan::changed_since(&self.docs_root, updated).ok(),
        }
    }
}

/// An answer with no candidates, for an index that cannot answer yet.
fn partial_answer(state: IndexState) -> Answer {
    Answer {
        partial: true,
        state: state.kind,
        action: Some(state.action),
        parts: Vec::new(),
        group: None,
        index_updated_ms: None,
        stale_documents: None,
    }
}

/// The state a read-only open that found no index answers, with where to build it: the project's main checkout, by
/// the installed `fgos`, since only the active release writes that index.
fn unreadable_state(why: &Unreadable, project_root: &Path) -> IndexState {
    let build = format!(
        "run `fgos doc locate --draft <text>` once in the main checkout {}, outside a cage: a call there builds the index",
        project_root.display()
    );
    match why {
        Unreadable::NotBuilt => IndexState {
            kind: IndexKind::Starting,
            action: format!("no locate index exists yet; {build}"),
        },
        Unreadable::OtherDeclaration(reason) => IndexState {
            kind: IndexKind::Broken,
            action: format!("the locate index cannot be read as it is ({reason}); {build}"),
        },
        Unreadable::Busy => IndexState {
            kind: IndexKind::Starting,
            action: "the locate index is being written right now; ask again in a moment".to_owned(),
        },
    }
}

/// The port's state for a state of the space. A session never reports `absent` (opening creates the index), so it
/// reads as the first state of a new index.
fn kind(state: SpaceState) -> IndexKind {
    match state {
        SpaceState::Absent | SpaceState::Starting => IndexKind::Starting,
        SpaceState::Indexing => IndexKind::Indexing,
        SpaceState::ModelMissing => IndexKind::ModelMissing,
        SpaceState::Broken => IndexKind::Broken,
        SpaceState::Ready => IndexKind::Ready,
    }
}

fn index_state(status: &IndexStatus) -> IndexState {
    let kind = kind(status.state);
    IndexState {
        kind,
        action: action_for(kind, status.worker_running, status.reason.as_deref()),
    }
}

/// What a person does about an index state, in fgOS's own verbs. `reason` is why a broken index cannot run.
fn action_for(kind: IndexKind, worker_running: bool, reason: Option<&str>) -> String {
    let wait = format!("`fgos search-space status --space {DOC_LOCATE} --wait 900`");
    match kind {
        IndexKind::Ready => String::new(),
        IndexKind::Starting | IndexKind::Indexing if !worker_running => {
            format!("no index worker is running; {wait} starts one and waits for the index")
        }
        IndexKind::Starting => {
            format!("the index worker is reading the documents for the first time; {wait} waits for it")
        }
        IndexKind::Indexing => format!(
            "answers use text only while the index worker computes meaning vectors; {wait} waits for it"
        ),
        IndexKind::ModelMissing => {
            "no usable embedding model, so answers use text only; `fgos doctor --fix` fetches it".to_owned()
        }
        IndexKind::Broken => format!(
            "the locate index cannot run ({}); `fgos search-space reset --space {DOC_LOCATE}` clears the worker's \
             crash history once the cause is fixed",
            reason.unwrap_or("no reason given")
        ),
    }
}

fn repo_path(corpus_path: &str) -> String {
    format!("{DOCS_PREFIX}{corpus_path}")
}

/// A home folder as a repository path. The profile has one home template per axis (`platform/{value}/`), which for
/// the `platform` value itself names `platform/platform/`; documents that govern every area live at the docs root.
fn home(raw: &str) -> String {
    if raw == format!("{PLATFORM}/{PLATFORM}/") {
        DOCS_PREFIX.to_owned()
    } else {
        repo_path(raw)
    }
}

fn candidate(found: LocateCandidate) -> Candidate {
    Candidate {
        rank: found.rank,
        path: repo_path(&found.path),
        title: found.title,
        section: found.section,
        excerpt: found.excerpt,
        axes: found.facets,
        outside_region: found.outside_region,
        registration: Registration::Unknown,
    }
}

fn part(located: LocatedPart) -> Part {
    Part {
        candidates: located.candidates.into_iter().map(candidate).collect(),
        places: located
            .places
            .into_iter()
            .map(|place| Place {
                axis: place.facet,
                value: place.value,
                home: place.home.as_deref().map(home),
                candidates: place.candidates,
            })
            .collect(),
        ..Part::default()
    }
}

fn group(found: LocateGroup) -> Group {
    Group {
        parts: found.parts,
        home: found.home.as_deref().map(home),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_index_state_that_is_not_ready_tells_the_person_an_fgos_verb_that_names_the_space() {
        for kind in [
            IndexKind::Starting,
            IndexKind::Indexing,
            IndexKind::ModelMissing,
            IndexKind::Broken,
        ] {
            for running in [false, true] {
                let action = action_for(kind, running, Some("disk full"));
                assert!(action.contains("`fgos "), "{kind:?}: {action}");
                assert!(
                    kind == IndexKind::ModelMissing || action.contains("--space doc-locate"),
                    "{kind:?}: {action}"
                );
            }
        }
        assert!(
            action_for(IndexKind::Starting, false, None).starts_with("no index worker is running")
        );
        assert!(action_for(IndexKind::Broken, false, Some("disk full")).contains("(disk full)"));
        assert!(action_for(IndexKind::Broken, false, None).contains("(no reason given)"));
        assert_eq!(action_for(IndexKind::Ready, true, Some("disk full")), "");
    }

    #[test]
    fn the_home_of_the_platform_value_is_the_docs_root_and_every_other_home_gains_the_docs_prefix()
    {
        assert_eq!(home("platform/platform/"), "docs/");
        assert_eq!(home("platform/git/"), "docs/platform/git/");
    }
}

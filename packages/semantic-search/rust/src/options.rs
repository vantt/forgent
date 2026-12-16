//! What the crate hands the index for a space, as plain data an owner can read and prove, and the same data turned
//! into the index's own option types (which never leave this crate).

use std::path::Path;
use std::time::Duration;

use pkm_core::search as pkm;
use serde::Serialize;

use crate::embedder::EmbedderChoice;
use crate::layout::SpaceDir;
use crate::space::{SearchScope, SpaceId, WorkerKind};

/// The options the index of one space runs with. Every value comes from the space's declaration; this struct is
/// what the crate reads when it opens the index, so an owner's test can assert on it (for example "the options of
/// `doc-locate` are what they were before the move").
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexOptions {
    /// Who runs the index worker.
    pub worker: WorkerKind,
    /// How long an idle worker stays alive, in seconds; zero means it never exits for idleness (a thread worker
    /// ends with its session).
    pub worker_idle_s: u64,
    /// Which notes enter the search index.
    pub scope: SearchScope,
    /// Whether the graph index is checked against the files before every question. True for a `thread` space, whose
    /// session is the only thing that keeps its index fresh; an `external` space keeps the index's own interval
    /// (a check when the session opens, then at most every few seconds).
    pub check_before_each_question: bool,
    /// The threshold the crate writes into the profile, when the space declares one.
    pub threshold: Option<f32>,
}

/// The options of `space`; see [`IndexOptions`].
pub fn index_options(space: &SpaceId) -> IndexOptions {
    let decl = space.space();
    IndexOptions {
        worker: decl.worker,
        worker_idle_s: decl.worker_idle.as_secs(),
        scope: decl.corpus.scope,
        check_before_each_question: decl.worker == WorkerKind::Thread,
        threshold: decl.threshold.as_ref().map(|t| t.value),
    }
}

/// Who may run the worker for one call into the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// An open session: a `thread` space runs its worker in this process, an `external` space runs none here.
    Session,
    /// A lifecycle call or the worker process itself: never starts a worker of its own.
    Bystander,
}

/// The index's search options for `space`, with its database under `dir`.
pub(crate) fn search_options(
    space: &SpaceId,
    dir: &SpaceDir,
    model_dir: &Path,
    embedder: EmbedderChoice,
    role: Role,
) -> pkm::SearchOptions {
    let options = index_options(space);
    pkm::SearchOptions {
        db: Some(dir.search_db()),
        model_dir: Some(model_dir.to_path_buf()),
        worker: match (options.worker, role) {
            (WorkerKind::Thread, Role::Session) => pkm::WorkerChoice::Thread,
            _ => pkm::WorkerChoice::External,
        },
        worker_idle: Duration::from_secs(options.worker_idle_s),
        embedder: match embedder {
            EmbedderChoice::Model => pkm::EmbedderChoice::Model,
            EmbedderChoice::Fake => pkm::EmbedderChoice::Fake,
        },
        scope: match options.scope {
            SearchScope::Tree => pkm::SearchScope::Vault,
            SearchScope::Profile => pkm::SearchScope::Profile,
        },
        ..pkm::SearchOptions::default()
    }
}

/// The search options of a call that only names the database (stop, reset): no model, no corpus.
pub(crate) fn database_only(dir: &SpaceDir) -> pkm::SearchOptions {
    pkm::SearchOptions {
        db: Some(dir.search_db()),
        ..pkm::SearchOptions::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::{DOC_LOCATE, RULES};

    #[test]
    fn a_space_hands_the_index_its_declared_worker_idle_time_and_scope_and_a_bystander_never_starts_a_worker(
    ) {
        let dir = |id: &SpaceId| SpaceDir::of(Path::new("/p"), id);
        let docs = SpaceId::parse(DOC_LOCATE).unwrap();
        let o = search_options(
            &docs,
            &dir(&docs),
            Path::new("/m"),
            EmbedderChoice::Model,
            Role::Session,
        );
        assert_eq!(o.worker, pkm::WorkerChoice::External);
        assert_eq!(o.worker_idle, Duration::from_secs(600));
        assert_eq!(o.scope, pkm::SearchScope::Vault);
        assert_eq!(o.embedder, pkm::EmbedderChoice::Model);
        assert_eq!(o.model_dir.as_deref(), Some(Path::new("/m")));
        // Everything else is the index's default, as before the move.
        let rest = pkm::SearchOptions {
            db: None,
            model_dir: None,
            ..o.clone()
        };
        assert_eq!(rest, pkm::SearchOptions::default());

        let rules = SpaceId::parse(RULES).unwrap();
        let session = search_options(
            &rules,
            &dir(&rules),
            Path::new("/m"),
            EmbedderChoice::Fake,
            Role::Session,
        );
        assert_eq!(session.worker, pkm::WorkerChoice::Thread);
        assert_eq!(session.worker_idle, Duration::ZERO);
        assert_eq!(session.scope, pkm::SearchScope::Profile);
        assert_eq!(session.embedder, pkm::EmbedderChoice::Fake);
        let bystander = search_options(
            &rules,
            &dir(&rules),
            Path::new("/m"),
            EmbedderChoice::Fake,
            Role::Bystander,
        );
        assert_eq!(bystander.worker, pkm::WorkerChoice::External);
    }
}

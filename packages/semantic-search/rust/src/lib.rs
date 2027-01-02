//! Semantic search over declared search spaces: the one crate of fgOS that links the search engine (pkm).
//!
//! A **search space** is one corpus with one question, one owner, one threshold and one index. The spaces are
//! declared in `packages/semantic-search/spaces.v1.json`; this crate reads that file, derives every index path
//! from the space id (`<project>/.fgos/runtime/search-spaces/<id>/`), and keeps the index. The owner of a space
//! keeps its door, its corpus rules, its profile text and its wording.
//!
//! Three rules hold everywhere and are proven by the tests of this crate and by `test/architecture.test.mjs`:
//!
//! - **A call names exactly one space.** A score is only comparable inside the corpus it was measured in, so no
//!   function takes several space ids and no result merges spaces.
//! - **No caller holds an index path.** [`SpaceId`] is the only handle; a caller hands in a project root.
//! - **No type of the engine is visible.** Everything public is an fgOS type; replacing the engine changes this
//!   crate only.
//!
//! # Features
//!
//! | Feature | Gives | Links the engine |
//! |---|---|---|
//! | (none, the default) | [`EmbedderChoice`], the declarations ([`SpaceId`], [`Space`], [`catalogue`]) | no |
//! | `index` | everything else: [`open`], [`Session`], the lifecycle calls, [`model`], [`profile`] | yes |
//! | `test-embedder` | makes [`EmbedderChoice::Fake`] work (a deterministic embedder, no model file); tests only | yes |
//!
//! A crate on the path of the Node addon or of `fgctl` depends on this crate with default features only.
//!
//! # Consumer guide: what you did with the engine, and what you call now
//!
//! ## Owner of `doc-locate` (crate `fgos-documentation`, `apps/fgos/src/wiring/doc_locate.rs`)
//!
//! | Before | Now |
//! |---|---|
//! | `LocatePaths { docs_root, graph_db, search_db, model_dir, profile }` | [`SpaceInputs`] with `corpus: Corpus::Tree(docs_root)`, `profile: &rendered_text`, `packs: &[]`; no database or profile path |
//! | `profile::write_if_changed(docs_root, &paths.profile)` | hand the rendered text in; [`open`] writes it only when changed |
//! | the host starts the worker, then waits for the lock (`ensure_worker`) | implement [`WorkerLauncher`] in the host and pass `launcher: Some(&it)`; [`open`] starts it when none runs and waits for the lock; read [`Session::worker_start`] |
//! | `PkmLocator::open(&paths, embedder)` | [`open`]`(&SpaceId::parse(DOC_LOCATE)?, &inputs)?` |
//! | `locator.wait_ready(timeout)` | [`Session::ensure_ready`]`(timeout)`: `Ok(status)` when ready, `Err(NotReady { status, .. })` otherwise |
//! | `Locator::locate(&Query)` over `session.locate(&Request)` | [`Session::locate`]`(&LocateRequest)`; paths come back relative to the corpus (add `docs/` yourself); `Err(NotReady)` is "partial, no candidates" |
//! | `locator.eval(gold)` | [`Session::locate_eval`]`(gold, "docs/")` |
//! | `search_options(&paths, embedder)` (for a test of the options) | [`index_options`]`(&space)` |
//! | `worker_running(&paths)` | [`worker_running`]`(&space, project_root)` |
//! | `run_worker(&paths, embedder)` (body of `fgos doc index run`) | [`run_worker`]`(&space, &IndexHome { .. })?` |
//! | `stop_worker(&paths, wait)` | [`stop`]`(&space, project_root, wait)` |
//! | `index_status(&paths, wait)` | [`status`]`(&space, &home, wait)`; state [`IndexState::Absent`] is new (never opened) |
//! | `reset_index(&paths, wait)` | [`reset`]`(&space, project_root, wait)` |
//! | `check_model`, `parse_model_source`, `fetch_model` | [`model::check`], [`model::ModelSource::parse`], [`model::fetch`] |
//! | `pkm_core::structure::Profile` in the profile test | [`profile::ProfileView`] |
//!
//! ## Owner of `rules` (crate `fgos-agent-context-engine`, feature `store`)
//!
//! | Before | Now |
//! |---|---|
//! | `StorePaths { repo_root, graph_db, profile, search }` | [`SpaceInputs`] with `corpus: Corpus::Tree(repo_root)`, the profile **text** and `packs: &[Pack { file_name: "ace.yaml", text }]` |
//! | `audit: implicit: {min: 0.93}` in the profile, read back by `refuse_threshold(profile)` | delete the `audit:` section from the profile (a profile that keeps it is refused); read [`Session::threshold`] or `SpaceId::space().threshold` |
//! | `RuleIndex::open(&paths, false)` | [`open_graph`]`(&SpaceId::parse(RULES)?, &inputs)?` |
//! | `RuleIndex::open(&paths, true)` | [`open`]`(..)?` |
//! | `index.in_force(as_of, corpus)` | [`Session::in_force`]`("rule", as_of)?`: paths and counts; map paths to ids yourself |
//! | `index.validate(corpus)` | [`Session::findings`]`()?`: `rule`, `note`, `detail`; map to refusals yourself |
//! | the `SEARCH_WAIT` loop in `search_hits` | [`Session::ensure_ready`]`(SEARCH_WAIT)`; the error's `Display` gives the same three sentences |
//! | `index.nearest(source, corpus, limit)` | [`Session::query`]`(Ask::Note(source), limit)?`, then map paths to ids |
//! | `index.nearest_to_text(text, corpus, limit)` | [`Session::query`]`(Ask::Text(text), limit)?` |
//!
//! ## Owner of `rows` (the backlog write door)
//!
//! | Before | Now |
//! |---|---|
//! | `RowSearchPaths { dir, rule_profile, model_dir, embedder }` | [`SpaceInputs`] with `corpus: Corpus::Mirror(&files)`; no directory |
//! | `mirror_rows(&tree, &files)` | list the candidate and every open row as [`MirrorFile`]; [`open`] makes the mirror hold exactly them |
//! | `write_row_profile(paths, refuse_min)` | hand in the profile text **without** `audit:` and `packs: &[Pack { file_name: "backlog.yaml", text }]` |
//! | `row_thresholds(rule_profile)` | the refusal threshold is the `rows` space's own: [`Session::threshold`]; the advise floor stays the owner's |
//! | `nearest_rows(..)` | [`open`], [`Session::ensure_ready`], [`Session::query`]`(Ask::Note(candidate_path), limit)`; drop the candidate from the hits |
//!
//! ## Owner of `authority` (`domains/coding/rust/src/authority/verb.rs`, the coding pack)
//!
//! The space declares `granularity: unit`: [`Session::query`] answers one hit per entry of the model's component
//! list, and [`Hit::unit`] is the entry's `id`. Hand in `corpus: Corpus::Mirror(&[MirrorFile { path:`
//! [`packs::AUTHORITY_CORPUS_FILE`]`, bytes }])` with the bytes of the model's `components.yaml`, `profile:`
//! [`packs::AUTHORITY_PROFILE`] and `packs: &[Pack { file_name: `[`packs::AUTHORITY_PACK_FILE`]`, text:
//! `[`packs::AUTHORITY_PACK`]` }]`; wait with [`Session::ensure_ready`], ask [`Ask::Text`], and drop every hit
//! whose `unit` is `None` (a match outside every entry). The model code (`fgos_coding::authority`) uses neither this
//! crate nor the engine: the pack's verb hands it the unit ids in rank order.
//!
//! ## A later space
//!
//! Add one object to `spaces.v1.json` (the file is checked on first use: unique ids, no unknown field, a threshold
//! with its source), then call [`open`] with the new id. Nothing else in this crate changes.
//!
//! # What a caller must know
//!
//! - A `thread` space indexes only while a session is open; its caller waits with [`Session::ensure_ready`]. An
//!   `external` space indexes in a worker process that outlives the call; a first index of a large corpus takes
//!   minutes.
//! - A threshold applies to [`Ask::Note`] scores only. [`Ask::Text`] scores are rescored for ranking. The one
//!   exception is `authority`, whose owner cuts the list of a text ask at the declared number: there it bounds how
//!   many rows count as found by meaning and says nothing about whether a row is right.
//! - A space that declares `granularity: unit` answers units ([`Hit::unit`]); every other space answers whole
//!   notes.
//! - The index starts over (the crate deletes its own two databases) when a pack changes, or when the profile of a
//!   space declared `fixed` changes. A `rendered` profile changes with the corpus and never starts the index over.
//! - Opening the same space from two processes at once is safe for reading; one worker holds the index at a time.

mod embedder;
pub mod packs;
mod space;

pub use embedder::EmbedderChoice;
pub use space::{
    catalogue, CorpusDecl, CorpusKind, Granularity, ProfileKind, SearchScope, Space, SpaceId,
    Threshold, ThresholdSource, UnknownSpace, WorkerKind, AUTHORITY, DOC_LOCATE, ROWS, ROWS_CLOSED,
    RULES, SPACES_CONTRACT, SPACES_FILE,
};

#[cfg(feature = "index")]
mod error;
#[cfg(feature = "index")]
mod inputs;
#[cfg(feature = "index")]
mod layout;
#[cfg(feature = "index")]
mod lifecycle;
#[cfg(feature = "index")]
mod locate;
#[cfg(feature = "index")]
mod mirror;
#[cfg(feature = "index")]
pub mod model;
#[cfg(feature = "index")]
mod options;
#[cfg(feature = "index")]
mod prepare;
#[cfg(feature = "index")]
pub mod profile;
#[cfg(feature = "index")]
mod reader;
#[cfg(feature = "index")]
mod rules;
#[cfg(feature = "index")]
mod session;
#[cfg(feature = "index")]
mod status;

#[cfg(feature = "index")]
pub use error::{SearchError, Unreadable};
#[cfg(feature = "index")]
pub use inputs::{
    Corpus, MirrorFile, Pack, ReadLock, SharedLock, SpaceInputs, WorkerLauncher, WorkerRequest,
    WorkerStart,
};
#[cfg(feature = "index")]
pub use lifecycle::{
    reset, run_worker, start_worker, status, stop, worker_running, IndexHome, ResetOutcome,
};
#[cfg(feature = "index")]
pub use locate::{
    LocateCandidate, LocateGroup, LocatePlace, LocateReply, LocateRequest, LocatedPart,
};
#[cfg(feature = "index")]
pub use options::{index_options, IndexOptions};
#[cfg(feature = "index")]
pub use rules::{Finding, InForce};
#[cfg(feature = "index")]
pub use session::{open, open_graph, open_reader, Ask, Hit, Session};
#[cfg(feature = "index")]
pub use status::{IndexState, IndexStatus};

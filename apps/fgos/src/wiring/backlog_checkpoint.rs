//! `fgos backlog checkpoint`: work-item's own render of the portfolio onto the trunk. Work-item is a plain client of
//! the land door (`fgos_land`): it takes the trunk's merge slot, then its own checkpoint mutex, renders into the
//! main checkout and lands exactly the files it wrote through `fgos_land::land_paths_held`, then settles its record.
//!
//! The record lock (`work-item-record`) is held only to freeze what the checkpoint renders from (the stream, the
//! pending files and widens) and, at settle, around each deferred store write. Writes of other sessions go on
//! while git and the network are waited on: the render is of the frozen version, and a deferred write whose fields
//! another session moved since is not replayed.
//!
//! One checkpoint, all under the merge slot (rank 20) and then `work-item-checkpoint` (rank 25), in rank order:
//!
//! 1. the main checkout is fast-forwarded to the remote tip (`fgos_land::sync_held`);
//! 2. the pending footprint widens are written into each named `plan.md`, one at a time; one that breaks its plan is
//!    left out and named in the warnings (kept pending on an open plan, dropped on a closed one);
//! 3. the plans turning `done` (the store calls them `done` and the tip's file does not; or an uncommitted portfolio
//!    edit in the main checkout turns them `done`) are judged: each cited row closes, through the store when it knows
//!    the row (the `plan-closed` condition), else through its file. A plan with a row that cannot close is held back:
//!    its `done` is not rendered, and the row is named in the answer's warnings;
//! 4. reverse load: the valid hand edits of rendered fields are imported, per file: an invalid one skips that file
//!    (not rendered, not landed) and is named in `skipped`; a both-sides change becomes one owner question. A plan
//!    turning `done` whose `plan.md`, or the file of a row it cites, is skipped is held back as in step 3, and so is
//!    any plan that would close a row a held plan cites;
//! 5. render: the frontmatter of every target changed in the store since the last render, `plans/backlog.md`, the
//!    archive moves and the pending row files;
//! 6. land exactly the files written (and the uncommitted portfolio edits taken), then settle: replay the deferred
//!    store writes, clear the pending files and widens carried, record the render ledger. A refused land restores the
//!    bytes and writes no store event.
//!
//! The pure rules are the work-item crate's (`classify`, `render_item_over`, `render_artifact`, `render_index`,
//! `archive_moves`); this module is their wiring, and the driver reaches the record through [`CheckpointPort`].
// The land refusal is the land door's by-value error; boxing it here would change every caller.
#![allow(clippy::result_large_err)]

use std::any::Any;
use std::collections::BTreeMap;
use std::path::Path;

use fgos_git::{Inspect, ObjectType, Oid, ReadObject};
use fgos_land::land::{
    land_paths_held, sync_held, with_target_slot, HeldSlot, LandCommand, LandPorts,
};
use fgos_supervision::pending::{PendingFile, PendingFileStore, PendingPlan, PendingStore};
use fgos_supervision::plan_guard::{frontmatter_entries, string_key_in};
use fgos_supervision::portfolio as plans;
use fgos_supervision::portfolio::{
    read_plan, text_with_pending, BacklogRef, IndexError, PendingWiden,
};
use fgos_work_item::model::event::Event;
use fgos_work_item::model::transition::TransitionCtx;
use fgos_work_item::model::view::{same_artifact, View};
use fgos_work_item::render::{
    archive_moves, artifact_fields, artifact_fields_of_text, blob_sha, classify, diff, item_fields,
    item_fields_of_text, patch_front, render_artifact_keeping, render_index, render_item_over,
    Change, Classified, Field, Fields, Scope, Verdict,
};
use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, ItemLog};
use serde_json::{json, Value};

use super::backlog_door::{SetItem, WriteOpts};
use super::portfolio;

/// Where backlog items and their generated index live (the convention rules' `backlog-item` and `backlog-index`).
const BACKLOG_ROOT: &str = "plans/backlog";
const BACKLOG_ARCHIVE_ROOT: &str = "plans/backlog-archive";
const BACKLOG_INDEX: &str = "plans/backlog.md";
/// The paths the index is built from: a row file, a plan, a discussion, and the index itself.
const INDEX_FEEDERS: [&str; 5] = [
    "plans/backlog/*.md",
    "plans/backlog-archive/*.md",
    "plans/*/plan.md",
    "plans/discussions/*/DISCUSSION.md",
    BACKLOG_INDEX,
];
/// The directory every rendered file is under.
const RENDERED_ROOT: &str = "plans";
/// How long the checkpoint waits for the trunk's merge slot and the main checkout.
const WAIT_MS: u64 = 30_000;
/// Largest object read from the trunk tip.
const OBJECT_LIMIT: usize = 32 * 1024 * 1024;

// ---- the checkpoint's types ------------------------------------------------------------------------------------

/// One file the checkpoint writes into its commit; `None` bytes remove the file (an archive move's source).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointFile {
    pub path: String,
    pub bytes: Option<Vec<u8>>,
}

pub use super::backlog_host::RenderedBlob;

/// The resolved caller attributed to a checkpoint's store writes (`handle`, `roles`, `machine`, `is_agent`).
/// Resolved once per checkpoint by the composition root and carried to both `load` and `settle`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointCaller {
    pub handle: String,
    pub roles: Vec<String>,
    pub machine: String,
    pub is_agent: bool,
}

/// What the driver hands the load: the checkout the files are read from, the concrete files it commits beside the
/// renders (the uncommitted portfolio edits it takes, the rows it closes through their file, the widened plans), the
/// pending portfolio files it carries, and the resolved caller.
pub struct CheckpointRequest<'a> {
    pub root: &'a Path,
    pub committing: &'a [String],
    pub pending: &'a [PendingFile],
    /// The backlog items the plans this checkpoint turns `done` cite and the store knows, each with the plan that
    /// closes it: the load closes them in its own view, and the store write waits for the publish.
    pub closing: &'a [ClosingRow],
    /// The plans this checkpoint turns `done` whose rows it judged and accepted. A plan the store calls `done` whose
    /// file would turn `done` in this render is written only when it is listed here or the trunk tip already says
    /// `done`; any other plan keeps its file and its render record as they are.
    pub judged: &'a [String],
    /// The resolved caller: the store writes of the checkpoint are attributed to it.
    pub caller: &'a CheckpointCaller,
    /// A file's text as the trunk tip holds it (`None`: absent): the last landed render of a portfolio file, the
    /// baseline every clone shares when its own record of the last render is empty.
    pub base: &'a dyn Fn(&str) -> Result<Option<String>, CheckpointRefusal>,
    /// A file's text in the commit that created it on the trunk (`None`: never created): the values a
    /// never-checkpointed artifact started with, which the store's later writes replace without a question.
    pub created: &'a dyn Fn(&str) -> Result<Option<String>, CheckpointRefusal>,
    /// Only the reverse load of `committing`, nothing rendered or closed: a head's `session write` of one portfolio
    /// file imports its writer's edit before the file lands, and leaves the render to the next checkpoint.
    pub reverse_only: bool,
}

/// What the load answers: the files to commit (a file it names that a pending file also wrote takes its bytes), the
/// blobs it rendered, the store writes to replay after the publish, notes, and the files it skipped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checkpoint {
    pub files: Vec<CheckpointFile>,
    pub rendered: Vec<RenderedBlob>,
    /// The store writes the files imply (imports, artifact facts, item closes, owner questions), opaque to the driver:
    /// `settle` replays them only after the publish, so a refused land writes none.
    pub after_publish: Vec<String>,
    /// What the load kept as the store has it instead of refusing, one sentence each naming the plan and the row.
    pub notes: Vec<String>,
    /// A row a plan this checkpoint judged could not close, and why. The load stops there and answers no files: the
    /// driver holds that plan back and judges again without it.
    pub unclosed: Option<UnclosedRow>,
    /// The files whose hand edit cannot be taken: neither rendered nor landed, each with why.
    pub skipped: Vec<SkippedFile>,
}

/// A portfolio file the checkpoint left as it is, with the refusal it met.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SkippedFile {
    pub path: String,
    pub code: String,
    pub detail: String,
}

/// The row of a plan the checkpoint could not close, with the refusal it met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnclosedRow {
    pub plan: String,
    pub row: String,
    pub code: String,
    pub detail: String,
}

/// What a published checkpoint settles: the resolved caller, the pending files and widens it carried, the blobs it
/// rendered and the store writes it deferred.
pub struct Settlement<'a> {
    pub caller: &'a CheckpointCaller,
    pub files: &'a [PendingFile],
    pub widens: &'a [PendingPlan],
    pub rendered: &'a [RenderedBlob],
    pub after_publish: &'a [String],
}

/// A refusal of the checkpoint or of one of its steps: a stable code and what the caller reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointRefusal {
    pub code: String,
    pub detail: String,
}

pub type CheckpointFn<'a> =
    dyn Fn(&CheckpointRequest<'_>) -> Result<Checkpoint, CheckpointRefusal> + 'a;

/// A backlog row a checkpoint closes and the plan that closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosingRow {
    pub id: String,
    pub plan: String,
}

/// The backlog rows one plan turning done cites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRows {
    pub plan: String,
    pub rows: Vec<String>,
}

/// A row the status table will not close, with the table's refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowRefusal {
    pub row: String,
    pub refusal: CheckpointRefusal,
}

/// What the store answers for one plan's rows: the ids it does not know (those close through their file; the others
/// close in the store after the publish), or the first row the table will not close.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanClose {
    pub unknown: Vec<String>,
    pub refused: Option<RowRefusal>,
}

/// The plans the store calls `done` that have a `plans/<dir>/plan.md` under the given checkout. Whether the trunk tip
/// already says `done` is the driver's to judge, never the working file's.
pub type DonePlansFn<'a> = dyn Fn(&Path) -> Result<Vec<String>, CheckpointRefusal> + 'a;

/// Answers, for every plan turning done at once, what the store says of its rows (one answer per plan, in the order
/// given). Writes nothing: each plan's rows are tried on a dry-run overlay of their own.
pub type CloseItemsFn<'a> = dyn Fn(&[PlanRows]) -> Result<Vec<PlanClose>, CheckpointRefusal> + 'a;

/// Replays what a published checkpoint deferred and records its renders; an error is the checkpoint's warning.
pub type SettleFn<'a> = dyn Fn(&Settlement<'_>) -> Result<(), String> + 'a;

/// Regenerates the backlog index text of a checkout from the concrete paths the checkpoint commits, when the store
/// does not hold every row (until the initial load, the generator stays the index's author).
pub type BacklogIndexFn<'a> = dyn Fn(&Path, &[String]) -> Result<String, IndexError> + 'a;

/// One artifact of the record as the facts `plan_on_record` lays over a plan file: the one mapping the widen door and
/// the checkpoint share.
pub fn artifact_facts(artifact: fgos_work_item::model::item::Artifact) -> plans::ArtifactFacts {
    let claim = artifact.claim;
    let parked = artifact.lifts.map(|lifts| plans::Parked {
        reason: artifact.reason.unwrap_or_default(),
        lifts,
    });
    plans::ArtifactFacts {
        status: artifact.status,
        holder: claim.as_ref().map(|c| c.holder.clone()),
        host: claim.as_ref().map(|c| c.host.clone()),
        pin: artifact.host,
        prefer: artifact.prefer_host,
        parked,
    }
}

/// The record's facts by artifact address, as `plan_on_record` reads them.
pub type ArtifactsOnRecord = BTreeMap<String, plans::ArtifactFacts>;

/// Everything the driver reaches the record through, supplied by the composition root ([`with_record_port`]).
pub struct CheckpointPort<'a> {
    /// The resolved caller of this checkpoint (`load`, `close_items`, `settle`).
    pub caller: &'a CheckpointCaller,
    /// Takes the checkpoint mutex (`work-item-checkpoint`) until the guard drops; asked once the merge slot is held.
    pub hold: &'a dyn Fn() -> Result<Box<dyn Any>, CheckpointRefusal>,
    /// Freezes the stream, the pending files and the widens under the record lock: `pending`, `widens`,
    /// `done_plans`, `load`, `close_items` and `settle` of this attempt answer against that one version.
    pub freeze: &'a dyn Fn() -> Result<(), CheckpointRefusal>,
    /// Every pending portfolio file waiting for a checkpoint.
    pub pending: &'a dyn Fn() -> Result<Vec<PendingFile>, CheckpointRefusal>,
    /// Every pending footprint widen, per plan.
    pub widens: &'a dyn Fn() -> Result<Vec<PendingPlan>, CheckpointRefusal>,
    /// The record's artifacts: the plan and phase facts a widen is judged by.
    pub artifacts: &'a dyn Fn() -> Result<ArtifactsOnRecord, CheckpointRefusal>,
    pub done_plans: &'a DonePlansFn<'a>,
    pub load: &'a CheckpointFn<'a>,
    pub close_items: &'a CloseItemsFn<'a>,
    pub settle: &'a SettleFn<'a>,
    /// Classifies one plan `source` entry.
    pub classify: &'a dyn Fn(&str) -> BacklogRef,
    pub index: &'a BacklogIndexFn<'a>,
}

/// What a checkpoint answers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckpointAnswer {
    /// Whether a commit reached the trunk; `false` when nothing needed writing.
    pub landed: bool,
    pub main_sha: Option<String>,
    /// The files the commit carries, sorted.
    pub paths: Vec<String>,
    /// The backlog rows the checkpoint closed (through the store or their file), sorted.
    pub closed: Vec<String>,
    /// The plans whose pending widens it wrote into their `plan.md`.
    pub widens: Vec<String>,
    pub skipped: Vec<SkippedFile>,
    /// Plans held back with the row that held them, notes the load kept, and a settle that failed.
    pub warnings: Vec<String>,
}

impl CheckpointAnswer {
    /// The verb's JSON answer.
    pub fn to_json(&self) -> Value {
        let mut out = json!({
            "landed": self.landed,
            "paths": self.paths,
            "closed": self.closed,
            "widens": self.widens,
            "skipped": self.skipped,
            "warnings": self.warnings,
        });
        if let Some(sha) = &self.main_sha {
            out["mainSha"] = json!(sha);
        }
        out
    }
}

fn refusal(code: &str, detail: impl Into<String>) -> CheckpointRefusal {
    CheckpointRefusal {
        code: code.to_owned(),
        detail: detail.into(),
    }
}

fn from_land(why: fgos_land::land::LandRefusal) -> CheckpointRefusal {
    refusal(&why.code, why.detail_with_note())
}

// ---- the driver ------------------------------------------------------------------------------------------------

/// Files the checkpoint writes into the main checkout, each remembered with the bytes it held so a refused land
/// leaves the checkout as it found it.
struct DoorWrites<'r> {
    root: &'r Path,
    /// Repo-relative path and its bytes before the first write (`None`: the file did not exist).
    before: Vec<(String, Option<Vec<u8>>)>,
}

impl<'r> DoorWrites<'r> {
    fn new(root: &'r Path) -> Self {
        Self {
            root,
            before: Vec::new(),
        }
    }

    fn put(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let full = self.root.join(path);
        let was = match std::fs::read(&full) {
            Ok(old) => Some(old),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{path}: {e}")),
        };
        if was.as_deref() == Some(bytes) {
            return Ok(());
        }
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{path}: {e}"))?;
        }
        std::fs::write(&full, bytes).map_err(|e| format!("{path}: {e}"))?;
        self.before.push((path.to_owned(), was));
        Ok(())
    }

    /// Removes `path` (an archive move's source); a file already absent stays absent.
    fn remove(&mut self, path: &str) -> Result<(), String> {
        let full = self.root.join(path);
        let was = match std::fs::read(&full) {
            Ok(old) => old,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("{path}: {e}")),
        };
        std::fs::remove_file(&full).map_err(|e| format!("{path}: {e}"))?;
        self.before.push((path.to_owned(), Some(was)));
        Ok(())
    }

    /// The paths written so far, each once, in write order.
    fn paths(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (path, _) in &self.before {
            if !out.contains(path) {
                out.push(path.clone());
            }
        }
        out
    }

    /// How many writes so far, to give back what follows with [`Self::rollback`].
    fn mark(&self) -> usize {
        self.before.len()
    }

    /// Puts back every file written after `mark`; the earlier writes stay. A file that could not be put back is named
    /// in the returned note.
    fn rollback(&mut self, mark: usize) -> Option<String> {
        let mut failed = Vec::new();
        for (path, was) in self.before.drain(mark..).rev() {
            let full = self.root.join(&path);
            let done = match was {
                Some(bytes) => {
                    if let Some(parent) = full.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    std::fs::write(&full, bytes)
                }
                None => std::fs::remove_file(&full),
            };
            if let Err(e) = done {
                failed.push(format!("{path}: {e}"));
            }
        }
        (!failed.is_empty()).then(|| {
            format!(
                "restoring the checkpoint's files failed: {}",
                failed.join("; ")
            )
        })
    }

    /// Puts every written file back; a failure is appended to `why`.
    fn restore_into(&mut self, mut why: CheckpointRefusal) -> CheckpointRefusal {
        if let Some(note) = self.rollback(0) {
            why.detail = format!("{}\ncleanup note: {note}", why.detail);
        }
        why
    }
}

/// A plan whose `done` this checkpoint does not render, because one of its rows could not be closed, and why.
#[derive(Clone)]
struct HeldPlan {
    plan: String,
    row: Option<String>,
    reason: String,
}

/// What one judging of the plans turning `done` gave: the rows the store closes after the publish (each with its
/// plan), the rows closed through their file, the plans accepted (with the rows of each) and the plans held back.
#[derive(Default)]
struct Judgement {
    closing: Vec<ClosingRow>,
    by_file: Vec<String>,
    accepted: Vec<String>,
    accepted_rows: Vec<PlanCites>,
    held: Vec<HeldPlan>,
}

/// The rows of one accepted plan. `closing` and `by_file` list a row two plans share under the first alone; this lists
/// it under each.
struct PlanCites {
    plan: String,
    /// The backlog ids it cites and does not keep open, also those that need no closing.
    cited: Vec<String>,
    /// The ids it closes.
    closes: Vec<String>,
}

/// One cited row, resolved to its file: the id, the file's path and the bytes it has once `done`.
struct ResolvedRow {
    id: String,
    item: String,
    desired: Vec<u8>,
}

/// A plan turning `done`: its directory, its file and the text the checkpoint reads its rows from.
struct TurningPlan {
    dir: String,
    file: String,
    bytes: Vec<u8>,
}

/// The trunk tip's files, read through the Git door and kept once read.
struct TipFiles<'p> {
    ports: &'p LandPorts<'p>,
    tip: Oid,
    blobs: std::cell::RefCell<std::collections::BTreeMap<String, Option<Vec<u8>>>>,
    creations: std::cell::OnceCell<std::collections::BTreeMap<Vec<u8>, Oid>>,
}

impl<'p> TipFiles<'p> {
    fn new(ports: &'p LandPorts<'p>, tip: Oid) -> Self {
        Self {
            ports,
            tip,
            blobs: Default::default(),
            creations: Default::default(),
        }
    }

    /// The bytes of `path` at the tip, `None` when the tip has no such file.
    fn bytes(&self, path: &str) -> Result<Option<Vec<u8>>, CheckpointRefusal> {
        if let Some(hit) = self.blobs.borrow().get(path) {
            return Ok(hit.clone());
        }
        let unreadable = |e: fgos_git::OperationError| {
            refusal(
                "checkpoint-object-unreadable",
                format!("{path} at {}: {}", self.tip.as_str(), e.cause),
            )
        };
        let page = self
            .ports
            .git
            .list_tree(self.ports.repo, &self.tip, path.as_bytes(), None, 16)
            .map_err(unreadable)?;
        let oid = page
            .entries
            .into_iter()
            .find(|e| e.path == path.as_bytes() && e.kind == ObjectType::Blob)
            .map(|e| e.oid);
        let bytes = match oid {
            None => None,
            Some(oid) => {
                let mut read = self
                    .ports
                    .git
                    .read_objects(self.ports.repo, std::slice::from_ref(&oid), OBJECT_LIMIT)
                    .map_err(unreadable)?;
                match read.pop() {
                    Some(ReadObject::Present { bytes, .. }) => Some(bytes),
                    _ => {
                        return Err(refusal(
                            "checkpoint-object-unreadable",
                            format!("{path} at {}: listed blob missing", self.tip.as_str()),
                        ))
                    }
                }
            }
        };
        self.blobs
            .borrow_mut()
            .insert(path.to_owned(), bytes.clone());
        Ok(bytes)
    }

    fn text(&self, path: &str) -> Result<Option<String>, CheckpointRefusal> {
        self.bytes(path)?
            .map(|bytes| {
                String::from_utf8(bytes).map_err(|e| {
                    refusal(
                        "invalid-field",
                        format!("{path} at {}: not UTF-8: {e}", self.tip.as_str()),
                    )
                })
            })
            .transpose()
    }

    /// The text of `path` in the commit that created it: a commit that holds the file while none of its parents
    /// does (the oldest such one when history has several). `None` when no commit of the tip's history holds it.
    /// The history is read once, for every rendered file.
    fn created_text(&self, path: &str) -> Result<Option<String>, CheckpointRefusal> {
        let unreadable = |cause: String| {
            refusal(
                "checkpoint-object-unreadable",
                format!("{path} history at {}: {cause}", self.tip.as_str()),
            )
        };
        let creations = match self.creations.get() {
            Some(read) => read,
            None => {
                let read = self
                    .ports
                    .git
                    .creating_commits(self.ports.repo, &self.tip, RENDERED_ROOT)
                    .map_err(|e| unreadable(e.cause))?;
                self.creations.get_or_init(|| read)
            }
        };
        let Some(commit) = creations.get(path.as_bytes()) else {
            return Ok(None);
        };
        let mut read = self
            .ports
            .git
            .read_paths_at(
                self.ports.repo,
                commit,
                &[path.as_bytes().to_vec()],
                OBJECT_LIMIT,
            )
            .map_err(|e| unreadable(e.cause))?;
        match read.pop().map(|r| r.value) {
            Some(fgos_git::PathValue::Blob(bytes)) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|e| unreadable(format!("not UTF-8: {e}"))),
            Some(fgos_git::PathValue::Error(e)) => Err(unreadable(e.cause)),
            _ => Ok(None),
        }
    }

    fn says_done(&self, file: &str) -> Result<bool, CheckpointRefusal> {
        Ok(self
            .bytes(file)?
            .is_some_and(|bytes| string_key_in(file, &bytes, "status").as_deref() == Some("done")))
    }
}

/// Whether `path` feeds the index (or is the index).
fn feeds_index(path: &str) -> bool {
    let feeders: Vec<String> = INDEX_FEEDERS.iter().map(|s| (*s).to_owned()).collect();
    fgos_write_scope::matches(path.as_bytes(), &feeders).unwrap_or(false)
}

/// The checkpoint of the main checkout `ports.repo` is, onto the branch it has checked out (or `target`): see the
/// module header. Answers what it did; a refusal leaves the checkout and the record as they were.
pub fn checkpoint(
    ports: &LandPorts<'_>,
    port: &CheckpointPort<'_>,
    target: Option<&str>,
) -> Result<CheckpointAnswer, CheckpointRefusal> {
    with_target_slot(ports, target, ports.slot_wait_ms, |held| {
        let _one = (port.hold)()?;
        sync_held(ports, held).map_err(from_land)?;
        (port.freeze)()?;
        under_slot(ports, port, held)
    })
    .map_err(from_land)?
}

fn under_slot(
    ports: &LandPorts<'_>,
    port: &CheckpointPort<'_>,
    held: &HeldSlot,
) -> Result<CheckpointAnswer, CheckpointRefusal> {
    let root = ports.repo.trusted_main_root();
    let tip = match ports.git.resolve_head(ports.repo) {
        Ok(fgos_git::HeadFact::Attached { commit, .. }) => commit,
        _ => {
            return Err(refusal(
                "checkpoint-target-unreadable",
                "the main checkout is not on a branch with a commit",
            ))
        }
    };
    let tip = TipFiles::new(ports, tip);
    // The uncommitted portfolio edits of the main checkout: they are taken (imported and landed) with the render.
    let lent = held.lend().map_err(from_land)?;
    // Only the dirt under the index feeders is taken, so only that is read.
    let feeders: Vec<String> = INDEX_FEEDERS.iter().map(|s| (*s).to_owned()).collect();
    let baseline = ports
        .git
        .preflight_commit(ports.repo, lent, None, Some(&feeders))
        .map_err(|e| refusal("checkpoint-status-unreadable", e.cause))?;
    let mut dirty: Vec<String> = baseline
        .dirty
        .iter()
        .map(|(path, _)| path.clone())
        .filter(|path| feeds_index(path))
        .collect();
    dirty.sort();
    dirty.dedup();
    let mut door = DoorWrites::new(root);
    match render(root, port, &tip, &dirty, &mut door) {
        Ok(rendered) => land_and_settle(ports, port, held, rendered, &mut door),
        Err(why) => Err(door.restore_into(why)),
    }
}

/// What the render step left for the land: every file to commit and what to settle once it is published.
struct Rendered {
    commit: Vec<String>,
    pending: Vec<PendingFile>,
    widens: Vec<PendingPlan>,
    widened: Vec<String>,
    dropped: Vec<String>,
    closed: Vec<String>,
    held: Vec<HeldPlan>,
    load: Checkpoint,
    skipped: Vec<SkippedFile>,
}

/// The one judge of a widen against its plan's own rules, used by the widen door and by the checkpoint: a fast-lane
/// plan must stay small (`fast-lane-not-small`, the rule of the pack whose plan model covers the file, asked over
/// `after_text`, the widened `plan.md`), and no unfinished phase may gain a blocking finding of the resource referee
/// that `before` did not have (`widen-breaks-plan`). It lives here because the checkpoint is its lowest caller and
/// cannot see the supervision wiring above it. The pack's fast-lane check makes no host call, so the checkpoint may
/// ask it under the record's write lock; a pack that cannot answer refuses the widen, and a release whose packs
/// declare no covering model checks nothing. `Ok` is the pack's verdict on a fast plan (`NotShipped` when nothing
/// checked it), `None` for any other plan.
pub fn widen_refusal(
    main: &Path,
    before: &plans::Plan,
    after: &plans::Plan,
    after_text: &str,
) -> Result<Option<super::backlog_host::PlanCheck>, plans::WidenRefusal> {
    let mut checked = None;
    if after.is_fast() {
        let dir = main.join("plans").join(&after.dir);
        let args = [
            &*dir.to_string_lossy(),
            "--only",
            "fast-lane",
            "--input",
            "-",
        ];
        let file = format!("plans/{}/plan.md", after.dir);
        match super::backlog_host::plan_check(&file, &args, Some(after_text.as_bytes()), main) {
            Ok(super::backlog_host::PlanCheck::Failed(errors)) => {
                return Err(plans::WidenRefusal::FastLaneNotSmall(
                    errors.into_iter().next().unwrap_or_default(),
                ));
            }
            Ok(verdict) => checked = Some(verdict),
            Err(why) => return Err(plans::WidenRefusal::RereadFailed(why)),
        }
    }
    match fgos_supervision::portfolio_verdict::new_blocking_findings(before, after) {
        Ok(found) if found.is_empty() => Ok(checked),
        Ok(found) => Err(plans::WidenRefusal::BreaksPlan(found.join("; "))),
        Err(why) => Err(plans::WidenRefusal::BreaksPlan(format!(
            "{}: {}",
            why.code, why.detail
        ))),
    }
}

fn render(
    root: &Path,
    port: &CheckpointPort<'_>,
    tip: &TipFiles<'_>,
    dirty: &[String],
    door: &mut DoorWrites<'_>,
) -> Result<Rendered, CheckpointRefusal> {
    // 1. The pending widens go in first, so the judge of the plans turning done reads the plan.md that carries them.
    let mut widens: Vec<PendingPlan> = Vec::new();
    let mut widened: Vec<String> = Vec::new();
    let mut dropped: Vec<String> = Vec::new();
    // Judged as the widen door judges: the recorded plan and phase statuses, not the ones `plan.md` still shows.
    let record = (port.artifacts)()?;
    for plan in (port.widens)()? {
        let file = format!("plans/{}/plan.md", plan.dir);
        let Ok(text) = std::fs::read_to_string(root.join(&file)) else {
            continue;
        };
        // The widens go in one at a time, oldest first, each judged against the text so far: one that breaks the plan
        // is left out of the text and never stops the others.
        let closed = read_plan(&plan.dir, &text)
            .is_ok_and(|p| p.status == "done" || p.status == "withdrawn");
        let mut current = text.clone();
        let mut settled: Vec<PendingWiden> = Vec::new();
        for widen in &plan.widens {
            let one = text_with_pending(&current, std::slice::from_ref(widen));
            if let Some((_, code)) = one.dropped.first() {
                // A widen whose phase row is gone can never apply.
                dropped.push(format!("{} phase {}: {code}", plan.dir, widen.phase));
                settled.push(widen.clone());
                continue;
            }
            let broken = match (
                read_plan(&plan.dir, &current),
                read_plan(&plan.dir, &one.text),
            ) {
                (Ok(before), Ok(after)) => widen_refusal(
                    root,
                    &plans::plan_on_record(before, &record),
                    &plans::plan_on_record(after, &record),
                    &one.text,
                )
                .err(),
                _ => None,
            };
            if let Some(why) = broken {
                let paths = widen.paths.join(", ");
                if closed {
                    // A closed plan can no longer be fixed by its lead: the widen is removed and named.
                    dropped.push(format!(
                        "{} phase {} dropped ({paths}): {why}",
                        plan.dir, widen.phase
                    ));
                    settled.push(widen.clone());
                } else {
                    dropped.push(format!(
                        "{} phase {} kept pending, left out of this checkpoint ({paths}): {why}; take it back with \
                         `fgos supervisor widen {} --phase {} --path <path> --withdraw`",
                        plan.dir, widen.phase, plan.dir, widen.phase
                    ));
                }
                continue;
            }
            current = one.text;
            settled.push(widen.clone());
        }
        if current != text {
            door.put(&file, current.as_bytes())
                .map_err(|why| refusal("checkpoint-plan-widen-failed", why))?;
            widened.push(plan.dir.clone());
        }
        if !settled.is_empty() {
            widens.push(PendingPlan {
                dir: plan.dir,
                widens: settled,
            });
        }
    }
    let mut committing: Vec<String> = dirty.to_vec();
    for dir in &widened {
        let file = format!("plans/{dir}/plan.md");
        if !committing.contains(&file) {
            committing.push(file);
        }
    }
    let pending = (port.pending)()?;
    // A stale pending row is neither loaded, written nor committed, but the settle still clears it with the rest.
    let live = without_stale_rows(root, &pending)?;
    // 2. Judge the plans turning done, load, and judge again without a plan the load could not close a row of or
    // skipped a file of: the rows and files then come out as if that plan had never turned `done`.
    let mut held: Vec<HeldPlan> = Vec::new();
    let (judgement, mut load) = loop {
        let mark = door.mark();
        let judgement = judge(root, port, tip, &committing, &held, door)?;
        let mut carried = committing.clone();
        for item in &judgement.by_file {
            if !carried.contains(item) {
                carried.push(item.clone());
            }
        }
        for file in &live {
            if !carried.contains(&file.path) {
                carried.push(file.path.clone());
            }
        }
        let skipped_plans: Vec<String> = held_plan_files(&judgement.held, &committing);
        carried.retain(|path| !skipped_plans.contains(path));
        let base = |path: &str| tip.text(path);
        let created = |path: &str| tip.created_text(path);
        let answer = (port.load)(&CheckpointRequest {
            root,
            committing: &carried,
            pending: &live,
            closing: &judgement.closing,
            judged: &judgement.accepted,
            caller: port.caller,
            base: &base,
            created: &created,
            reverse_only: false,
        })?;
        let more = match answer.unclosed.clone() {
            None => held_with_skipped(root, &judgement, &answer.skipped),
            Some(unclosed) => {
                if held.iter().any(|h| h.plan == unclosed.plan) {
                    return Err(refusal(
                        "checkpoint-answer-invalid",
                        format!(
                            "the load named plan {} again after it was held back",
                            unclosed.plan
                        ),
                    ));
                }
                vec![HeldPlan {
                    plan: unclosed.plan,
                    row: Some(unclosed.row),
                    reason: format!("{}: {}", unclosed.code, unclosed.detail),
                }]
            }
        };
        if more.is_empty() {
            break (judgement, answer);
        }
        held = judgement.held;
        held.extend(more);
        if let Some(note) = door.rollback(mark) {
            return Err(refusal("checkpoint-restore-failed", note));
        }
    };
    // A held plan's own uncommitted file says a `done` nobody judged: it stays as it is, unlanded.
    let mut skipped = std::mem::take(&mut load.skipped);
    for plan in &judgement.held {
        let file = format!("plans/{}/plan.md", plan.plan);
        if committing.contains(&file) && !skipped.iter().any(|s| s.path == file) {
            skipped.push(SkippedFile {
                path: file,
                code: "checkpoint-plan-held".to_owned(),
                detail: held_line(plan),
            });
        }
    }
    let is_skipped = |path: &str| skipped.iter().any(|s| s.path == path);
    // 3. The load's files, then the pending files it did not answer (the store does not know them yet: their own bytes
    // are the only truth). A skipped file keeps its bytes.
    load.files.retain(|f| !is_skipped(&f.path));
    load.rendered.retain(|b| !is_skipped(&b.path));
    let mut files: Vec<CheckpointFile> = live
        .iter()
        .filter(|file| !load.files.iter().any(|f| f.path == file.path))
        .map(|file| CheckpointFile {
            path: file.path.clone(),
            bytes: Some(file.bytes.clone()),
        })
        .collect();
    files.extend(load.files.iter().cloned());
    for file in &files {
        match &file.bytes {
            Some(bytes) => door.put(&file.path, bytes),
            None => door.remove(&file.path),
        }
        .map_err(|why| refusal("checkpoint-unwritable", why))?;
    }
    let mut commit: Vec<String> = Vec::new();
    for path in committing.iter().chain(judgement.by_file.iter()) {
        if !is_skipped(path) && !commit.contains(path) {
            commit.push(path.clone());
        }
    }
    for path in door.paths() {
        if !commit.contains(&path) {
            commit.push(path);
        }
    }
    // 4. The index: the store renders it once it holds every row; until then the generator writes it, over a hand
    // edit of the index too.
    if !files.iter().any(|f| f.path == BACKLOG_INDEX)
        && root.join(BACKLOG_ROOT).is_dir()
        && !commit.is_empty()
    {
        let concrete: Vec<String> = commit
            .iter()
            .filter(|path| *path != BACKLOG_INDEX && root.join(path).is_file())
            .cloned()
            .collect();
        let text = (port.index)(root, &concrete).map_err(|why| {
            let rows: Vec<String> = why
                .items
                .iter()
                .map(|i| format!("{} ({})", i.item, i.rule))
                .collect();
            let detail = if rows.is_empty() {
                why.detail
            } else {
                format!("{}; rows: {}", why.detail, rows.join(", "))
            };
            if why.row_invalid {
                refusal("checkpoint-row-invalid", detail)
            } else {
                refusal("checkpoint-index-failed", detail)
            }
        })?;
        door.put(BACKLOG_INDEX, text.as_bytes())
            .map_err(|why| refusal("checkpoint-unwritable", why))?;
        if door.paths().iter().any(|p| p == BACKLOG_INDEX)
            && !commit.iter().any(|p| p == BACKLOG_INDEX)
        {
            commit.push(BACKLOG_INDEX.to_owned());
        }
    }
    let mut closed: Vec<String> = judgement
        .closing
        .iter()
        .map(|row| row.id.clone())
        .chain(
            judgement
                .by_file
                .iter()
                .filter_map(|item| item_id_at(root, item)),
        )
        .collect();
    closed.sort();
    closed.dedup();
    widened.sort();
    Ok(Rendered {
        commit,
        pending,
        widens,
        widened,
        dropped,
        closed,
        held: judgement.held,
        load,
        skipped,
    })
}

/// The `id` a row file names in its frontmatter.
fn item_id_at(root: &Path, item: &str) -> Option<String> {
    let bytes = std::fs::read(root.join(item)).ok()?;
    string_key_in(item, &bytes, "id")
}

/// The accepted plans this judging must also hold, because a plan and its rows land together or not at all: one whose
/// `plan.md`, or the file of a row it cites, the load skipped; and one that would close a row a held plan names under
/// `source` (`keepOpen` entries included, as the drift check of the index reads it), until nothing changes.
fn held_with_skipped(root: &Path, judged: &Judgement, skipped: &[SkippedFile]) -> Vec<HeldPlan> {
    let skipped_rows: Vec<(String, &SkippedFile)> = skipped
        .iter()
        .filter(|s| ITEM_DIRS.iter().any(|dir| s.path.starts_with(dir)))
        .filter_map(|s| Some((item_id_at(root, &s.path)?, s)))
        .collect();
    let why = |s: &SkippedFile| format!("{}: {}", s.code, s.detail);
    let mut more: Vec<HeldPlan> = Vec::new();
    for accepted in &judged.accepted_rows {
        let file = format!("plans/{}/plan.md", accepted.plan);
        let found = match skipped.iter().find(|s| s.path == file) {
            Some(s) => Some((None, why(s))),
            None => skipped_rows
                .iter()
                .find(|(id, _)| accepted.cited.contains(id))
                .map(|(id, s)| (Some(id.clone()), why(s))),
        };
        if let Some((row, reason)) = found {
            more.push(HeldPlan {
                plan: accepted.plan.clone(),
                row,
                reason,
            });
        }
    }
    let source_of = |dir: &str| -> Vec<String> {
        std::fs::read_to_string(root.join(format!("plans/{dir}/plan.md")))
            .ok()
            .and_then(|text| portfolio::citing_plan_of_text(dir, &text))
            .map(|plan| plan.source)
            .unwrap_or_default()
    };
    let mut named: Vec<(String, Vec<String>)> = judged
        .held
        .iter()
        .chain(&more)
        .map(|h| (h.plan.clone(), source_of(&h.plan)))
        .collect();
    loop {
        let next = judged
            .accepted_rows
            .iter()
            .filter(|accepted| !named.iter().any(|(plan, _)| *plan == accepted.plan))
            .find_map(|accepted| {
                named.iter().find_map(|(holder, source)| {
                    let row = accepted.closes.iter().find(|id| source.contains(id))?;
                    Some(HeldPlan {
                        plan: accepted.plan.clone(),
                        row: Some(row.clone()),
                        reason: format!("plan {holder}, which also cites it, is held back"),
                    })
                })
            });
        let Some(next) = next else {
            return more;
        };
        named.push((next.plan.clone(), source_of(&next.plan)));
        more.push(next);
    }
}

/// The `plan.md` files among `committing` of the plans held back.
fn held_plan_files(held: &[HeldPlan], committing: &[String]) -> Vec<String> {
    held.iter()
        .map(|plan| format!("plans/{}/plan.md", plan.plan))
        .filter(|file| committing.contains(file))
        .collect()
}

/// The warning line of a plan held back.
fn held_line(held: &HeldPlan) -> String {
    match &held.row {
        Some(row) => format!(
            "plan {} was held back, its done is not rendered: row {row} could not be closed ({})",
            held.plan, held.reason
        ),
        None => format!(
            "plan {} was held back, its done is not rendered: {}",
            held.plan, held.reason
        ),
    }
}

fn land_and_settle(
    ports: &LandPorts<'_>,
    port: &CheckpointPort<'_>,
    held: &HeldSlot,
    rendered: Rendered,
    door: &mut DoorWrites<'_>,
) -> Result<CheckpointAnswer, CheckpointRefusal> {
    let mut paths = rendered.commit.clone();
    paths.sort();
    paths.dedup();
    let mut answer = CheckpointAnswer {
        paths: paths.clone(),
        closed: rendered.closed.clone(),
        widens: rendered.widened.clone(),
        skipped: rendered.skipped.clone(),
        ..CheckpointAnswer::default()
    };
    if !paths.is_empty() {
        let command = LandCommand {
            paths: Some(paths.clone()),
            target: Some(held.target().to_owned()),
            message: format!("chore(backlog): checkpoint {} files", paths.len()),
            ..LandCommand::default()
        };
        match land_paths_held(&command, ports, held) {
            // Every rendered byte is already on the trunk: nothing to commit, and the settle still runs.
            Ok(landed) if landed.nothing_to_land => answer.paths.clear(),
            Ok(landed) => {
                answer.landed = true;
                answer.main_sha = Some(landed.main_sha);
            }
            Err(why) => return Err(door.restore_into(from_land(why))),
        }
    }
    // Published (or nothing to publish): replay the deferred store writes, clear what was carried, record the renders.
    let settled = (port.settle)(&Settlement {
        caller: port.caller,
        files: &rendered.pending,
        widens: &rendered.widens,
        rendered: &rendered.load.rendered,
        after_publish: &rendered.load.after_publish,
    });
    if let Err(why) = settled {
        answer.warnings.push(why);
    }
    answer.warnings.extend(rendered.held.iter().map(held_line));
    answer.warnings.extend(rendered.load.notes.iter().cloned());
    answer.warnings.extend(rendered.dropped.iter().cloned());
    Ok(answer)
}

/// Judges every plan turning `done`: the rows each cites, closed through the store when it knows them, else through
/// their file (written through `door`); a plan that cannot be judged or whose row the table will not close is held
/// back. `held_before` stay out. Every plan's rows are judged before any row file is written.
fn judge(
    root: &Path,
    port: &CheckpointPort<'_>,
    tip: &TipFiles<'_>,
    committing: &[String],
    held_before: &[HeldPlan],
    door: &mut DoorWrites<'_>,
) -> Result<Judgement, CheckpointRefusal> {
    let mut turning = plans_turning_done(root, port, tip, committing)?;
    turning.retain(|plan| !held_before.iter().any(|h| h.plan == plan.dir));
    let mut judged = Judgement {
        held: held_before.to_vec(),
        ..Judgement::default()
    };
    if !root.join(BACKLOG_ROOT).is_dir() {
        judged.accepted = turning.into_iter().map(|p| p.dir).collect();
        judged.accepted_rows = judged
            .accepted
            .iter()
            .map(|plan| PlanCites {
                plan: plan.clone(),
                cited: Vec::new(),
                closes: Vec::new(),
            })
            .collect();
        return Ok(judged);
    }
    let mut resolved: Vec<(String, Vec<String>, Vec<ResolvedRow>)> = Vec::new();
    for plan in &turning {
        match resolve_plan_rows(root, port, tip, committing, plan) {
            Ok((cited, rows)) => resolved.push((plan.dir.clone(), cited, rows)),
            Err((row, why)) => judged.held.push(HeldPlan {
                plan: plan.dir.clone(),
                row,
                reason: format!("{}: {}", why.code, why.detail),
            }),
        }
    }
    // One question to the store for every plan at once.
    let asks: Vec<PlanRows> = resolved
        .iter()
        .map(|(dir, _, rows)| PlanRows {
            plan: dir.clone(),
            rows: rows.iter().map(|row| row.id.clone()).collect(),
        })
        .collect();
    let answers: Vec<PlanClose> = if asks.iter().any(|ask| !ask.rows.is_empty()) {
        let answers = (port.close_items)(&asks)?;
        if answers.len() != asks.len() {
            return Err(refusal(
                "checkpoint-answer-invalid",
                format!(
                    "the store answered {} plans for {} asked",
                    answers.len(),
                    asks.len()
                ),
            ));
        }
        answers
    } else {
        vec![PlanClose::default(); asks.len()]
    };
    let mut by_file: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for ((dir, cited, rows), verdict) in resolved.into_iter().zip(answers.iter()) {
        if let Some(refused) = &verdict.refused {
            judged.held.push(HeldPlan {
                plan: dir,
                row: Some(refused.row.clone()),
                reason: format!("{}: {}", refused.refusal.code, refused.refusal.detail),
            });
            continue;
        }
        judged.accepted_rows.push(PlanCites {
            plan: dir.clone(),
            cited,
            closes: rows.iter().map(|row| row.id.clone()).collect(),
        });
        for row in rows {
            if seen.contains(&row.id) {
                continue;
            }
            seen.push(row.id.clone());
            // The store closes the rows it knows after the publish (the load is handed them in `closing` and renders
            // their `done` into the file); only a row the store does not know closes through its file.
            if verdict.unknown.contains(&row.id) {
                by_file.push((row.item, row.desired));
            } else {
                judged.closing.push(ClosingRow {
                    id: row.id,
                    plan: dir.clone(),
                });
            }
        }
        judged.accepted.push(dir);
    }
    for (item, bytes) in by_file {
        door.put(&item, &bytes)
            .map_err(|why| refusal("checkpoint-item-unwritable", why))?;
        judged.by_file.push(item);
    }
    Ok(judged)
}

/// The plans this checkpoint turns `done`, in name order: those the store calls `done`, and those whose uncommitted
/// file in `committing` says `done`, when the trunk tip's file does not. A plan the tip already says `done` was
/// judged when it turned and is never listed again.
fn plans_turning_done(
    root: &Path,
    port: &CheckpointPort<'_>,
    tip: &TipFiles<'_>,
    committing: &[String],
) -> Result<Vec<TurningPlan>, CheckpointRefusal> {
    let mut turning: std::collections::BTreeMap<String, TurningPlan> = Default::default();
    let mut consider = |dir: String, by_file: bool| -> Result<(), CheckpointRefusal> {
        if dir.contains('/') || turning.contains_key(&dir) {
            return Ok(());
        }
        let file = format!("plans/{dir}/plan.md");
        let Ok(bytes) = std::fs::read(root.join(&file)) else {
            return Ok(());
        };
        if by_file && string_key_in(&file, &bytes, "status").as_deref() != Some("done") {
            return Ok(());
        }
        if tip.says_done(&file)? {
            return Ok(());
        }
        turning.insert(dir.clone(), TurningPlan { dir, file, bytes });
        Ok(())
    };
    for path in committing {
        if let Some(dir) = path
            .strip_prefix("plans/")
            .and_then(|rest| rest.strip_suffix("/plan.md"))
            .filter(|dir| !matches!(*dir, "backlog" | "discussions" | "reports" | "handoffs"))
        {
            consider(dir.to_owned(), true)?;
        }
    }
    for dir in (port.done_plans)(root)? {
        consider(dir, false)?;
    }
    Ok(turning.into_values().collect())
}

/// A frontmatter list of strings; an absent or null key is empty.
fn string_list(
    entries: &[(String, fgos_yaml_doc::Value)],
    key: &str,
) -> Result<Vec<String>, String> {
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(fgos_yaml_doc::Value::Seq(items)) => items
            .iter()
            .map(|v| match v {
                fgos_yaml_doc::Value::Str(s) => Ok(s.clone()),
                _ => Err(format!("{key} holds an entry that is not a string")),
            })
            .collect(),
        None | Some(fgos_yaml_doc::Value::Null) => Ok(Vec::new()),
        Some(_) => Err(format!("{key} is not a list")),
    }
}

/// The ids one plan cites and does not keep open, and the rows among them it closes.
type CitedRows = (Vec<String>, Vec<ResolvedRow>);

/// The backlog ids one plan turning `done` cites under `source` and does not list under `keepOpen`, and the rows
/// among them it closes, resolved to their files. A failure names the plan and, once a row is the cause, the row.
fn resolve_plan_rows(
    root: &Path,
    port: &CheckpointPort<'_>,
    tip: &TipFiles<'_>,
    committing: &[String],
    plan: &TurningPlan,
) -> Result<CitedRows, (Option<String>, CheckpointRefusal)> {
    let (file, bytes) = (&plan.file, &plan.bytes);
    let whole = |why: CheckpointRefusal| (None, why);
    let invalid = |why: String| refusal("checkpoint-plan-source-invalid", format!("{file}: {why}"));
    let front = frontmatter_entries(file, bytes)
        .map_err(invalid)
        .map_err(whole)?;
    let entries = string_list(&front, "source")
        .map_err(invalid)
        .map_err(whole)?;
    // A row the plan lists under `keepOpen` stays as it is: the plan says it is not done. The list must name backlog
    // ids this plan cites as source.
    let keep_open = string_list(&front, "keepOpen")
        .map_err(invalid)
        .map_err(whole)?;
    for kept in &keep_open {
        if matches!(
            (port.classify)(kept),
            BacklogRef::Invalid | BacklogRef::NotBacklog
        ) {
            return Err(whole(refusal(
                "checkpoint-plan-keep-open-invalid",
                format!("{file}: keepOpen entry '{kept}' is not a backlog id"),
            )));
        }
        if !entries.contains(kept) {
            return Err(whole(refusal(
                "checkpoint-plan-keep-open-invalid",
                format!("{file}: keepOpen entry '{kept}' is not in this plan's source"),
            )));
        }
    }
    // A `p-` entry that is neither minted nor a legacy shape is a typo, not a source to skip. Entries that are not
    // backlog references (discussion paths, other ids) stay as they are.
    let mut ids: Vec<(String, bool)> = Vec::new();
    for entry in entries {
        if keep_open.contains(&entry) {
            continue;
        }
        match (port.classify)(&entry) {
            BacklogRef::Invalid => {
                return Err(whole(refusal(
                    "checkpoint-plan-source-invalid",
                    format!("{file}: source '{entry}' is not a backlog id"),
                )))
            }
            BacklogRef::Minted => ids.push((entry, true)),
            BacklogRef::Legacy => ids.push((entry, false)),
            BacklogRef::NotBacklog => {}
        }
    }
    ids.sort();
    ids.dedup();
    let mut rows = Vec::new();
    for (id, minted) in &ids {
        let on_row = |why: CheckpointRefusal| {
            (
                Some(id.clone()),
                CheckpointRefusal {
                    detail: format!("plan {}, row {id}: {}", plan.dir, why.detail),
                    ..why
                },
            )
        };
        if let Some(row) = resolve_row(root, tip, committing, (id, *minted)).map_err(on_row)? {
            rows.push(row);
        }
    }
    Ok((ids.into_iter().map(|(id, _)| id).collect(), rows))
}

/// Whether `line` is a frontmatter fence (a reader: the checkpoint rewrites one line inside an existing block).
fn is_fence(line: &str) -> bool {
    line.trim_end() == "---"
}

/// `bytes` with the frontmatter `status` line set to `done` and every other byte untouched; `None` when the
/// frontmatter has no top-level `status` line to rewrite.
fn with_status_done(bytes: &[u8]) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut out = String::with_capacity(text.len());
    let (mut in_front, mut seen_open, mut done) = (false, false, false);
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        if !seen_open {
            seen_open = true;
            in_front = is_fence(body.trim_start_matches('\u{FEFF}'));
        } else if in_front && is_fence(body) {
            in_front = false;
        } else if in_front && !done && body.starts_with("status:") {
            out.push_str("status: done");
            out.push_str(&line[body.len()..]);
            done = true;
            continue;
        }
        out.push_str(line);
    }
    done.then(|| out.into_bytes())
}

/// One cited row's file and the bytes it has once done; `None` when the row needs no closing (a legacy id with no
/// file, or a row already `done` or `dropped`).
fn resolve_row(
    root: &Path,
    tip: &TipFiles<'_>,
    committing: &[String],
    (id, minted): (&str, bool),
) -> Result<Option<ResolvedRow>, CheckpointRefusal> {
    let prefix = format!("{id}-");
    // An item lives under the backlog directory or, once archived, under the archive's.
    let mut found: Vec<String> = Vec::new();
    for dir in [BACKLOG_ROOT, BACKLOG_ARCHIVE_ROOT] {
        let Ok(listing) = std::fs::read_dir(root.join(dir)) else {
            continue;
        };
        found.extend(
            listing
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(&prefix) && n.ends_with(".md"))
                .map(|n| format!("{dir}/{n}"))
                // A legacy id with dashes also prefixes longer ids' files: the frontmatter id decides.
                .filter(|item| {
                    std::fs::read(root.join(item))
                        .ok()
                        .and_then(|b| string_key_in(item, &b, "id"))
                        .as_deref()
                        == Some(id)
                }),
        );
    }
    found.sort();
    let item = match found.as_slice() {
        [one] => one.clone(),
        // A legacy id may name no item file at all: it is then not an item the checkpoint closes.
        [] if !minted => return Ok(None),
        [] => {
            return Err(refusal(
                "checkpoint-item-missing",
                format!(
                    "the plan cites {id} but neither {BACKLOG_ROOT}/{id}-*.md nor {BACKLOG_ARCHIVE_ROOT}/{id}-*.md exists"
                ),
            ))
        }
        _ => {
            return Err(refusal(
                "checkpoint-item-ambiguous",
                format!("{id}-*.md matches {} files: {}", found.len(), found.join(", ")),
            ))
        }
    };
    let invalid = |why: &str| refusal("checkpoint-item-invalid", format!("{item}: {why}"));
    let working = std::fs::read(root.join(&item))
        .map_err(|e| refusal("checkpoint-item-unreadable", format!("{item}: {e}")))?;
    let taken = committing.contains(&item);
    let base = if taken {
        // An uncommitted edit of this row is taken with the checkpoint: its bytes, set to done.
        working.clone()
    } else {
        tip.bytes(&item)?.ok_or_else(|| {
            refusal(
                "checkpoint-item-missing",
                format!("the plan cites {id} but {item} is not at the trunk tip"),
            )
        })?
    };
    frontmatter_entries(&item, &base).map_err(|why| invalid(&why))?;
    let status =
        string_key_in(&item, &base, "status").ok_or_else(|| invalid("no string status"))?;
    // Done stays done; a dropped item was closed on purpose and is not flipped.
    if status == "done" || status == "dropped" {
        return Ok(None);
    }
    let desired = with_status_done(&base).ok_or_else(|| invalid("no status line"))?;
    // The tip bytes (the normal case) or the desired bytes (a repeat after a crash) are the checkpoint's to replace;
    // anything else is someone's uncommitted edit.
    if !taken && working != base && working != desired {
        return Err(refusal(
            "checkpoint-item-dirty",
            format!("{item} has uncommitted edits; commit or revert them, then run the checkpoint again"),
        ));
    }
    Ok(Some(ResolvedRow {
        id: id.to_owned(),
        item,
        desired,
    }))
}

/// Whether `path` is a file the checkpoint renders from the record: a row, a plan or a discussion (the index is the
/// checkpoint's own output, never an input a writer edits).
pub fn is_rendered_file(path: &str) -> bool {
    path != BACKLOG_INDEX && feeds_index(path)
}

/// A head's write of one rendered file (`session write`): under the merge slot and then the checkpoint mutex, the main
/// checkout is fast-forwarded, the file's hand edit is reverse-loaded alone (an invalid one refuses the write with
/// the load's own code), the one path lands with `command`, and the import is settled once it is published. Its
/// render and the index wait for the next checkpoint.
pub fn land_reverse_loaded(
    ports: &LandPorts<'_>,
    port: &CheckpointPort<'_>,
    command: &LandCommand,
    path: &str,
) -> Result<String, CheckpointRefusal> {
    with_target_slot(
        ports,
        command.target.as_deref(),
        ports.slot_wait_ms,
        |held| {
            let _one = (port.hold)()?;
            sync_held(ports, held).map_err(from_land)?;
            (port.freeze)()?;
            let tip = match ports.git.resolve_head(ports.repo) {
                Ok(fgos_git::HeadFact::Attached { commit, .. }) => commit,
                _ => {
                    return Err(refusal(
                        "checkpoint-target-unreadable",
                        "the main checkout is not on a branch with a commit",
                    ))
                }
            };
            let tip = TipFiles::new(ports, tip);
            let base = |at: &str| tip.text(at);
            let created = |at: &str| tip.created_text(at);
            let committing = [path.to_owned()];
            let answer = (port.load)(&CheckpointRequest {
                root: ports.repo.trusted_main_root(),
                committing: &committing,
                pending: &[],
                closing: &[],
                judged: &[],
                caller: port.caller,
                base: &base,
                created: &created,
                reverse_only: true,
            })?;
            if let Some(skipped) = answer.skipped.first() {
                return Err(refusal(&skipped.code, skipped.detail.clone()));
            }
            for note in &answer.notes {
                eprintln!("warning: {note}");
            }
            let landed = land_paths_held(command, ports, held).map_err(from_land)?;
            let settled = (port.settle)(&Settlement {
                caller: port.caller,
                files: &[],
                widens: &[],
                rendered: &[],
                after_publish: &answer.after_publish,
            });
            // The write is published; what settling its import could not do is its warning, and the next checkpoint
            // reads the file again.
            if let Err(warning) = settled {
                eprintln!("warning: {warning}");
            }
            Ok(landed.main_sha)
        },
    )
    .map_err(from_land)?
}

// ---- the record port -------------------------------------------------------------------------------------------

/// The provenance of a head's own door-made edit of a plan or discussion (`session write` through `publish_edit`): its
/// claim lines are taken as the claim, and the bytes the door read, not the edit, are reverse-loaded.
pub struct SupervisionEdit<'a> {
    pub path: &'a str,
    pub original: &'a str,
    pub edited: &'a str,
}

/// The work-item record of the clone `main` is in, written as `writer`; a directory outside any repository has none.
fn open_record(
    main: &Path,
    writer: &str,
) -> Result<super::backlog_host::StoreItemLog, CheckpointRefusal> {
    super::backlog_host::StoreItemLog::open_if_present(main, writer)
        .map_err(|why| {
            refusal(
                "checkpoint-store-unreadable",
                super::backlog_door::refusal_text(&why),
            )
        })?
        .ok_or_else(|| refusal("checkpoint-store-unreadable", "not in a repository"))
}

/// Builds the record port of the main checkout `main` for `caller` and runs `run` with it: the load, close, settle
/// and lock of the work-item record, the pending files and widens, the classifier and the index generator. A clone
/// with no repository has no record: `checkpoint-store-unreadable`.
pub fn with_record_port<T>(
    main: &Path,
    writer: &str,
    caller: CheckpointCaller,
    index: &BacklogIndexFn<'_>,
    edit: Option<&SupervisionEdit<'_>>,
    run: impl FnOnce(&CheckpointPort<'_>, &CheckpointEnv<'_>) -> T,
) -> Result<T, CheckpointRefusal> {
    let log = open_record(main, writer)?;
    let resolved = ResolvedCaller(caller_info_of(&caller));
    let registry = super::backlog_door::CompiledRegistry {
        root: main.to_path_buf(),
    };
    let pending_store = PendingFileStore::under(main);
    let widen_store = PendingStore::under(main);
    let door = super::backlog_door::Door {
        log: &log,
        caller: &resolved,
        registry: &registry,
        clock: &super::backlog_door::SystemClock,
        claims: &NoClaims,
        pending: &pending_store,
    };
    let env = CheckpointEnv {
        door: &door,
        main,
        ask: &ask_through_cli,
    };
    let hold =
        || super::backlog_host::hold_checkpoint(main).map_err(|e| refusal(&e.code, e.detail));
    let record = || super::backlog_host::hold_write(main).map_err(|e| refusal(&e.code, e.detail));
    let frozen: std::cell::RefCell<Option<Frozen>> = Default::default();
    let snapshot = StoreSnapshot::default();
    let freeze = || {
        let _record = record()?;
        let read = snapshot.refresh(&env)?;
        *frozen.borrow_mut() = Some(Frozen {
            read,
            pending: pending_store
                .list()
                .map_err(|why| refusal("pending-file-unreadable", why))?,
            widens: widen_store
                .read_all()
                .map_err(|why| refusal("pending-widen-unreadable", why))?,
        });
        Ok(())
    };
    let taken = || {
        frozen.borrow().clone().ok_or_else(|| {
            refusal(
                "checkpoint-not-frozen",
                "the record was read before it was frozen",
            )
        })
    };
    let pending = || taken().map(|f| f.pending);
    let widens = || taken().map(|f| f.widens);
    let artifacts = || {
        let read = taken()?.read;
        Ok(read
            .view
            .artifacts
            .iter()
            .map(|(address, artifact)| {
                let facts = artifact_facts(artifact.clone());
                (address.clone(), facts)
            })
            .collect())
    };
    let load = |request: &CheckpointRequest<'_>| {
        let read = taken()?.read;
        let log = SnapshotLog {
            events: &read.events,
        };
        let door = door_with(env.door, env.door.caller, &log);
        checkpoint_load(
            &CheckpointEnv {
                door: &door,
                main: env.main,
                ask: env.ask,
            },
            request,
            edit,
        )
    };
    let done_plans = |root: &Path| checkpoint_done_plans(&env, &snapshot, root);
    let close = |plans: &[PlanRows]| checkpoint_close_items(&env, &snapshot, plans);
    let settle = |settlement: &Settlement<'_>| {
        let mut problems = Vec::new();
        let frozen = taken().map_err(|why| why.detail)?;
        if let Err(why) = checkpoint_settle(
            &env,
            &pending_store,
            settlement,
            &frozen.read.events,
            &record,
        ) {
            problems.push(why);
        }
        for plan in settlement.widens {
            // A clear that fails leaves an entry the next checkpoint finds already written.
            if let Err(why) = widen_store.clear(&plan.dir, &plan.widens) {
                problems.push(format!("pending widens of {} not cleared: {why}", plan.dir));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("; "))
        }
    };
    let port = CheckpointPort {
        caller: &caller,
        hold: &hold,
        freeze: &freeze,
        pending: &pending,
        widens: &widens,
        artifacts: &artifacts,
        done_plans: &done_plans,
        load: &load,
        close_items: &close,
        settle: &settle,
        classify: &portfolio::classify_backlog_ref,
        index,
    };
    Ok(run(&port, &env))
}

/// `fgos backlog checkpoint`, run from `root` by `caller`: the checkpoint of the clone's main checkout, onto the branch
/// it has checked out. Answers the verb's JSON.
pub fn run(root: &Path, caller: &portfolio::AddCaller) -> Result<Value, portfolio::AddRefusal> {
    let refused = |why: CheckpointRefusal| portfolio::AddRefusal {
        code: why.code,
        detail: why.detail,
    };
    let checkout =
        super::session_write_publish::open_main(root).map_err(|why| portfolio::AddRefusal {
            code: why.code,
            detail: why.detail,
        })?;
    let resolved = CheckpointCaller {
        handle: caller.handle.clone(),
        roles: vec![caller.persona.clone()],
        machine: caller.machine.clone(),
        is_agent: caller.is_agent,
    };
    let index = |at: &Path, committing: &[String]| {
        let (order, store) = super::backlog_host::index_inputs(&checkout.main);
        let lens = portfolio::IndexLens {
            order: &order,
            store: &store,
        };
        portfolio::backlog_index(&checkout.driver, &checkout.repo, at, committing, &lens)
    };
    let answer = super::session_write_publish::with_land_ports(
        &checkout,
        &caller.writer,
        (WAIT_MS, WAIT_MS),
        |ports| {
            with_record_port(
                &checkout.main,
                &caller.writer,
                resolved,
                &index,
                None,
                |port, _| checkpoint(ports, port, None),
            )
        },
    )
    .map_err(|why| portfolio::AddRefusal {
        code: why.code,
        detail: why.detail,
    })?
    .map_err(refused)?
    .map_err(refused)?;
    Ok(answer.to_json())
}

// ---- the load and settle over the record -----------------------------------------------------------------------

fn caller_info_of(caller: &CheckpointCaller) -> CallerInfo {
    CallerInfo {
        handle: caller.handle.clone(),
        roles: caller.roles.clone(),
        machine: caller.machine.clone(),
        is_agent: caller.is_agent,
    }
}

/// Resolves the checkpoint's caller once per land through the Identity door (`IdentityCaller`, which checks
/// `agent_in_ancestry` from this process's own PID upward and fails closed when the process table cannot be
/// read). Fails closed as an agent whenever the caller cannot be resolved.
pub fn resolve_checkpoint_caller(writer: &str) -> CheckpointCaller {
    let (state_root, _) = fgos_holder_lock::state_root();
    resolve_checkpoint_caller_at(&state_root, std::process::id(), writer)
}

/// [`resolve_checkpoint_caller`] against an explicit `state_root` and `pid`.
pub fn resolve_checkpoint_caller_at(state_root: &Path, pid: u32, writer: &str) -> CheckpointCaller {
    use fgos_questions::caller::CallerSource;
    match (super::portfolio::question_ports::IdentityCaller {
        state_root: state_root.to_path_buf(),
        pid,
        pane: None,
    })
    .caller()
    {
        Ok(caller) => CheckpointCaller {
            handle: caller.handle,
            roles: caller.roles,
            machine: caller.machine,
            is_agent: caller.is_agent,
        },
        Err(_) => CheckpointCaller {
            handle: writer.to_owned(),
            roles: Vec::new(),
            machine: fgos_identity::machine_info(state_root)
                .map(|info| info.id)
                .unwrap_or_default(),
            is_agent: true,
        },
    }
}

struct ResolvedCaller(CallerInfo);

impl Caller for ResolvedCaller {
    fn caller(&self) -> Result<CallerInfo, fgos_work_item::Refusal> {
        Ok(self.0.clone())
    }
}

/// A land writes no claim: the claim ref belongs to the claim verb.
struct NoClaims;

impl ClaimRef for NoClaims {
    fn create(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new("claims-unavailable"))
    }
    fn advance(&self, _: &str, _: &str, _: &str) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new("claims-unavailable"))
    }
    fn read_holder(&self, _: &str) -> Result<Option<ClaimHolder>, fgos_work_item::Refusal> {
        Ok(None)
    }
    fn delete(&self, _: &str, _: &str) -> Result<(), fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new("claims-unavailable"))
    }
}

pub use super::backlog_host::RenderLedger;

/// A question for the owner about a field the store and a landed file both changed since the last render.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OwnerQuestion {
    pub reference: String,
    pub headline: String,
    pub what: String,
    pub cause: String,
    pub store_value: String,
    pub file_value: String,
    /// The short name of the machine the checkpoint ran on. Empty when the caller carries no machine id, and in a
    /// question a pending file kept without it.
    #[serde(default)]
    pub machine_name: String,
}

/// What the checkpoint reads and writes: the door over the record, the main checkout (the ledger's home) and the way
/// a question reaches the owner.
pub struct CheckpointEnv<'a> {
    pub door: &'a super::backlog_door::Door<'a>,
    pub main: &'a Path,
    pub ask: &'a dyn Fn(&OwnerQuestion) -> Result<(), String>,
}

fn from_record(why: &fgos_work_item::Refusal) -> CheckpointRefusal {
    refusal(&why.code, super::backlog_door::refusal_text(why))
}

const ITEM_DIRS: [&str; 2] = ["plans/backlog/", "plans/backlog-archive/"];

/// The id an item file names in its frontmatter.
fn item_id_of(text: &str) -> Option<String> {
    let parts = fgos_work_item::render::split(text)?;
    fgos_work_item::render::entries(parts.front)
        .into_iter()
        .find(|e| e.key == "id")
        .and_then(|e| e.field.text().map(str::to_owned))
}

/// The row a pending file holds: the id its frontmatter names, else the one of `ids` its `<id>-<slug>.md` name starts
/// with (`backlog add` writes prose-only pending files without frontmatter).
fn pending_row_id<'i>(
    path: &str,
    text: &str,
    ids: impl Iterator<Item = &'i String>,
) -> Option<String> {
    item_id_of(text).or_else(|| {
        let name = portfolio::backlog_item_name(path)?;
        ids.filter(|id| name == format!("{id}.md") || name.starts_with(&format!("{id}-")))
            .max_by_key(|id| id.len())
            .cloned()
    })
}

/// Every row file of the checkout, open and archived, with its text.
fn read_item_dirs(root: &Path) -> Result<Vec<(String, String)>, CheckpointRefusal> {
    let mut files = Vec::new();
    for dir in ITEM_DIRS {
        let Some(listing) = read_dir_if_present(&root.join(dir), dir)? else {
            continue;
        };
        for entry in listing {
            let path = format!("{dir}{}", entry.file_name().to_string_lossy());
            if !path.ends_with(".md") {
                continue;
            }
            if let Some(text) = read_file_if_present(&entry.path(), &path)? {
                files.push((path, text));
            }
        }
    }
    Ok(files)
}

/// `pending` without its stale row files: the checkout holds the row, but only at another path (another machine's
/// checkpoint archived it, say), so writing the pending bytes back would hold the id twice.
fn without_stale_rows(
    root: &Path,
    pending: &[PendingFile],
) -> Result<Vec<PendingFile>, CheckpointRefusal> {
    let held: Vec<(String, String)> = read_item_dirs(root)?
        .into_iter()
        .filter_map(|(path, text)| Some((item_id_of(&text)?, path)))
        .collect();
    let stale = |file: &PendingFile| {
        if portfolio::backlog_item_name(&file.path).is_none()
            || held.iter().any(|(_, path)| *path == file.path)
        {
            return false;
        }
        let text = String::from_utf8_lossy(&file.bytes);
        pending_row_id(&file.path, &text, held.iter().map(|(id, _)| id))
            .is_some_and(|row| held.iter().any(|(id, _)| *id == row))
    };
    Ok(pending
        .iter()
        .filter(|file| !stale(file))
        .cloned()
        .collect())
}

/// The store target a portfolio file renders, with its scope: an item id, `plan:<dir>` or `discussion:<ds-id>`.
fn target_of(path: &str, text: &str) -> Option<(String, Scope)> {
    if ITEM_DIRS.iter().any(|dir| {
        path.strip_prefix(dir)
            .is_some_and(|name| name.ends_with(".md") && !name.contains('/'))
    }) {
        return item_id_of(text).map(|id| (id, Scope::Item));
    }
    let rest = path.strip_prefix("plans/")?;
    if let Some(dir) = rest
        .strip_prefix("discussions/")
        .and_then(|r| r.strip_suffix("/DISCUSSION.md"))
        .filter(|d| !d.contains('/'))
    {
        return portfolio::discussion_id(dir)
            .map(|id| (format!("discussion:{id}"), Scope::Discussion));
    }
    let dir = rest.strip_suffix("/plan.md").filter(|d| !d.contains('/'))?;
    (dir != "discussions").then(|| (format!("plan:{dir}"), Scope::Plan))
}

fn read_file_if_present(path: &Path, display: &str) -> Result<Option<String>, CheckpointRefusal> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(refusal(
            "land-checkpoint-unreadable",
            format!("{display}: {e}"),
        )),
    }
}

fn read_dir_if_present(
    path: &Path,
    display: &str,
) -> Result<Option<Vec<std::fs::DirEntry>>, CheckpointRefusal> {
    let listing = match std::fs::read_dir(path) {
        Ok(listing) => listing,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(refusal(
                "land-checkpoint-unreadable",
                format!("{display}: {e}"),
            ))
        }
    };
    let mut entries = Vec::new();
    for entry in listing {
        entries.push(
            entry.map_err(|e| refusal("land-checkpoint-unreadable", format!("{display}: {e}")))?,
        );
    }
    Ok(Some(entries))
}

/// The repo path of an artifact's file, found under `root`.
fn artifact_path(root: &Path, address: &str) -> Result<Option<String>, CheckpointRefusal> {
    if let Some(dir) = address.strip_prefix("plan:") {
        return Ok(Some(format!("plans/{dir}/plan.md")));
    }
    let Some(id) = address.strip_prefix("discussion:") else {
        return Ok(None);
    };
    let Some(entries) = read_dir_if_present(&root.join("plans/discussions"), "plans/discussions")?
    else {
        return Ok(None);
    };
    Ok(entries
        .into_iter()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|name| portfolio::discussion_id(name).as_deref() == Some(id))
        .map(|name| format!("plans/discussions/{name}/DISCUSSION.md")))
}

/// The version a render is stamped with: the target's last accepted event, and for a plan each phase's too.
fn version_of(view: &View, address: &str) -> String {
    let mut version = view.version(address).to_owned();
    if address.starts_with("plan:") {
        let prefix = format!("{address}#phase-");
        for key in view.artifacts.keys().filter(|k| k.starts_with(&prefix)) {
            version.push_str(&format!(";{key}={}", view.version(key)));
        }
    }
    version
}

/// The file `text` with each of `reverted` put back to its last-render value.
fn with_reverted(text: &str, reverted: &[&Change]) -> String {
    let Some(parts) = fgos_work_item::render::split(text) else {
        return text.to_owned();
    };
    let order: Vec<String> = fgos_work_item::render::entries(parts.front)
        .into_iter()
        .map(|e| e.key)
        .collect();
    let order: Vec<&str> = order.iter().map(String::as_str).collect();
    let edits: Vec<(&str, Option<&Field>)> = reverted
        .iter()
        .map(|c| (c.field.as_str(), c.was.as_ref()))
        .collect();
    format!(
        "{}{}{}{}",
        parts.head,
        patch_front(parts.front, &order, &edits),
        parts.close,
        parts.body
    )
}

fn topic_of_dir(dir: &str) -> &str {
    match dir.strip_prefix("ds-") {
        Some(rest) if rest.len() > 11 && rest.as_bytes()[10] == b'-' => &rest[11..],
        _ => dir,
    }
}

fn parse_discussion_q(reference: &str) -> Option<(&str, usize)> {
    let rest = reference.strip_prefix("discussion:")?;
    let (topic, q) = rest.split_once("#Q")?;
    let n = q.parse::<usize>().ok()?;
    Some((topic, n))
}

fn store_discussion_ordinals(
    main: &Path,
) -> Result<std::collections::BTreeMap<String, usize>, CheckpointRefusal> {
    let mut ordinals = std::collections::BTreeMap::new();
    let Some(log) = super::identity_log::StoreLogDoor
        .open_store(main, "questions-reader", fgos_questions::record::STREAM)
        .map_err(|e| {
            refusal(
                "land-question-store-unreadable",
                format!("{}: {}", e.reason, e.detail),
            )
        })?
    else {
        return Ok(ordinals);
    };
    let (envelopes, _) = log.envelopes().map_err(|e| {
        refusal(
            "land-question-store-unreadable",
            format!("{}: {}", e.reason, e.detail),
        )
    })?;
    let events: Vec<_> = envelopes
        .into_iter()
        .map(|e| fgos_questions::store::LoggedEvent {
            event_type: e.event_type,
            payload: e.payload,
        })
        .collect();
    let fold = fgos_questions::store::fold(&events);
    for question in fold.questions() {
        if let Some((topic, n)) = parse_discussion_q(&question.asked.origin.value) {
            ordinals
                .entry(topic.to_owned())
                .and_modify(|max| *max = (*max).max(n))
                .or_insert(n);
        }
    }
    Ok(ordinals)
}

/// The ref an owner question about the file `path` is filed under, in a form the question store accepts
/// (`discussion:<dir>#Q<n>`, `plan:<dir>`): the file's own plan or discussion, else the first plan or discussion the
/// checkpoint commits. A file of an item with neither has none, and the checkpoint skips that file by name
/// (`land-question-ref-missing`) rather than invent one. `next_discussion_ordinal` returns the discussion's own next
/// question ordinal `n`.
fn question_ref(
    path: &str,
    committing: &[String],
    next_discussion_ordinal: &mut dyn FnMut(&str) -> usize,
) -> Option<String> {
    for path in std::iter::once(path).chain(committing.iter().map(String::as_str)) {
        let rest = path.strip_prefix("plans/").unwrap_or("");
        if let Some(dir) = rest
            .strip_prefix("discussions/")
            .and_then(|r| r.split('/').next())
        {
            return Some(format!(
                "discussion:{dir}#Q{}",
                next_discussion_ordinal(dir)
            ));
        }
        if let Some(dir) = rest.strip_suffix("/plan.md") {
            return Some(format!("plan:{dir}"));
        }
    }
    None
}

/// A store write the checkpoint's view assumed and the land's publish makes real, kept as the land's opaque
/// `after_publish` payload (JSON).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
enum Deferred {
    SupervisionClaim(PublishedClaim),
    Import {
        target: String,
        was: String,
        now: String,
    },
    SetArtifact {
        address: String,
        status: String,
    },
    Close {
        id: String,
        /// The plan whose `done` closes the row; it names itself in the status event's reason.
        #[serde(default)]
        plan: Option<String>,
    },
    SetStatus {
        id: String,
        status: Option<String>,
        status_c: Option<String>,
        /// The plan that closes a row whose file says `done` while the store does not yet.
        #[serde(default)]
        plan: Option<String>,
    },
    Ask {
        key: String,
        question: OwnerQuestion,
    },
}

/// The legacy supervision claim, backed by this invocation's exact bytes on origin rather than a work-item claim
/// ref. This adapter reuses the record door's claim event/envelope checks; it grants no claim to ordinary lands.
/// It is dry-run only at load, and recorded for real only after Git acknowledges publication.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct PublishedClaim {
    address: String,
    holder: String,
    host: String,
    base: String,
    claim_ref: String,
}

impl PublishedClaim {
    fn record(&self, door: &super::backlog_door::Door<'_>) -> Result<(), fgos_work_item::Refusal> {
        let claim_door = super::backlog_door::Door {
            claims: self,
            ..door_with(door, door.caller, door.log)
        };
        claim_door
            .claim(
                &self.address,
                &self.holder,
                Some(&self.base),
                None,
                &WriteOpts::default(),
            )
            .map(|_| ())
    }
}

impl ClaimRef for PublishedClaim {
    fn create(
        &self,
        address: &str,
        holder: &str,
        _: &str,
        base: &str,
    ) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        if address != self.address || holder != self.holder || base != self.base {
            return Err(fgos_work_item::Refusal::new("claims-unavailable"));
        }
        Ok(ClaimHolder {
            holder: self.holder.clone(),
            host: self.host.clone(),
            handle: String::new(),
            epoch: 0,
            base: self.base.clone(),
            claim_ref: self.claim_ref.clone(),
            id: String::new(),
        })
    }
    fn advance(
        &self,
        address: &str,
        holder: &str,
        base: &str,
    ) -> Result<ClaimHolder, fgos_work_item::Refusal> {
        NoClaims.advance(address, holder, base)
    }
    fn read_holder(&self, address: &str) -> Result<Option<ClaimHolder>, fgos_work_item::Refusal> {
        NoClaims.read_holder(address)
    }
    fn delete(&self, address: &str, holder: &str) -> Result<(), fgos_work_item::Refusal> {
        NoClaims.delete(address, holder)
    }
}

/// The events the checkpoint's own view sees on top of the real stream: a dry run of the door's writes, so the render
/// reflects them while the real stream stays untouched until the land is published.
struct OverlayLog<'a> {
    base: &'a dyn ItemLog,
    last: u64,
    extra: std::sync::Mutex<Vec<(u64, Event)>>,
}

impl<'a> OverlayLog<'a> {
    fn new(base: &'a dyn ItemLog, events: &[(u64, Event)]) -> Self {
        Self {
            base,
            last: events.last().map_or(0, |(seq, _)| *seq),
            extra: std::sync::Mutex::default(),
        }
    }
}

/// The stream as one attempt already read it: what a dry run folds over, so the real stream is read once.
struct SnapshotLog<'a> {
    events: &'a [(u64, Event)],
}

impl ItemLog for SnapshotLog<'_> {
    fn append(&self, _: &Event) -> Result<(), fgos_work_item::Refusal> {
        Err(fgos_work_item::Refusal::new(
            "land-checkpoint-store-readonly",
        ))
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, fgos_work_item::Refusal> {
        Ok(self
            .events
            .iter()
            .filter(|(seq, _)| *seq > sequence)
            .cloned()
            .collect())
    }
}

impl ItemLog for OverlayLog<'_> {
    fn append(&self, event: &Event) -> Result<(), fgos_work_item::Refusal> {
        let mut extra = self.extra.lock().expect("overlay lock");
        let seq = self.last + extra.len() as u64 + 1;
        extra.push((seq, event.clone()));
        Ok(())
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, fgos_work_item::Refusal> {
        let mut events = self.base.read_since(sequence)?;
        events.extend(
            self.extra
                .lock()
                .expect("overlay lock")
                .iter()
                .filter(|(seq, _)| *seq > sequence)
                .cloned(),
        );
        Ok(events)
    }
}

/// `door` with another caller and stream (the other fields are shared).
fn door_with<'a>(
    door: &super::backlog_door::Door<'a>,
    caller: &'a dyn Caller,
    log: &'a dyn ItemLog,
) -> super::backlog_door::Door<'a> {
    super::backlog_door::Door {
        log,
        caller,
        registry: door.registry,
        clock: door.clock,
        claims: door.claims,
        pending: door.pending,
    }
}

/// The checkpoint of a land: reverse load, then render. See the section header. It reads the store and the files and
/// writes nothing to the store: what the land's files imply (imports, artifact facts, item closes, questions) is
/// applied to a dry-run overlay for the render and handed back as `after_publish`, for `checkpoint_settle` to replay
/// once the land is published.
///
/// `edit`, given only by `publish_edit` after it caught up and checked the original path, is the provenance of a
/// head's own door-made edit: the bytes the door read are reverse-loaded, and its claim lines are taken as the claim.
pub fn checkpoint_load(
    env: &CheckpointEnv<'_>,
    request: &CheckpointRequest<'_>,
    edit: Option<&SupervisionEdit<'_>>,
) -> Result<Checkpoint, CheckpointRefusal> {
    let ledger = RenderLedger::read(env.main)
        .map_err(|detail| refusal("land-render-ledger-unreadable", detail))?;
    let base_events = env.door.log.read_since(0).map_err(|e| from_record(&e))?;
    let caller = ResolvedCaller(caller_info_of(request.caller));
    let overlay = OverlayLog::new(env.door.log, &base_events);
    let door = door_with(env.door, &caller, &overlay);
    let events = base_events;
    let view = View::fold_converging(events.clone());
    let who = caller.caller().map_err(|e| from_record(&e))?;
    let ctx = TransitionCtx {
        caller_is_person: !who.is_agent,
        ..TransitionCtx::default()
    };
    let mut deferred: Vec<Deferred> = Vec::new();
    let base_cache: std::cell::RefCell<std::collections::BTreeMap<String, Option<String>>> =
        Default::default();
    let base_cached = |path: &str| -> Result<Option<String>, CheckpointRefusal> {
        if let Some(hit) = base_cache.borrow().get(path) {
            return Ok(hit.clone());
        }
        let value = (request.base)(path)?;
        base_cache
            .borrow_mut()
            .insert(path.to_owned(), value.clone());
        Ok(value)
    };
    // The plan files are read at most once, and only when a row's file says `done` while the store does not.
    let working_plans: std::cell::OnceCell<Vec<fgos_work_item::render::CitingPlan>> =
        std::cell::OnceCell::new();
    // The plan that closes `target` and whether this land judged it. Only a plan this land judged and accepted (its
    // committed text) or one the target tip already says `done` closes a row: a `done` in a working file nobody
    // commits is no evidence. Each plan's `source` and `keepOpen` come from the text that gives its status.
    let closing_plan_of = |target: &str| -> Result<Option<(String, bool)>, CheckpointRefusal> {
        let plans = working_plans.get_or_init(|| portfolio::citing_of(request.root).1);
        let mut evidence = Vec::new();
        for plan in plans
            .iter()
            .filter(|plan| plan.source.iter().any(|s| s == target))
        {
            if request.judged.contains(&plan.dir) {
                evidence.push(fgos_work_item::render::CitingPlan {
                    status: "done".to_owned(),
                    ..plan.clone()
                });
                continue;
            }
            let path = format!("plans/{}/plan.md", plan.dir);
            if let Some(tip) = base_cached(&path)?
                .and_then(|text| portfolio::citing_plan_of_text(&plan.dir, &text))
                .filter(|tip| tip.status == "done")
            {
                evidence.push(tip);
            }
        }
        // A plan this land judged answers before one already done at the tip: the tip's plan cannot hide it.
        let judged_only: Vec<_> = evidence
            .iter()
            .filter(|plan| request.judged.contains(&plan.dir))
            .cloned()
            .collect();
        let pick = fgos_work_item::render::index::closing_plan(&judged_only, target)
            .or_else(|| fgos_work_item::render::index::closing_plan(&evidence, target));
        Ok(pick.map(|dir| (dir.to_owned(), request.judged.iter().any(|j| j == dir))))
    };

    // 1. Reverse load: every portfolio file this land commits (plus any store-known portfolio file on the target
    // tip whose worktree file is absent from our ledger or differs from its recorded sha) that differs from its
    // last render. Unchanged ledgered files skip `request.base` completely.
    let mut candidates: Vec<(String, String)> = Vec::new();
    let mut seen_paths: std::collections::BTreeSet<String> = Default::default();
    for path in request.committing {
        if !seen_paths.insert(path.clone()) {
            continue;
        }
        if let Some(mut text) = read_file_if_present(&request.root.join(path), path)? {
            if let Some(edit) = edit.filter(|edit| edit.path == path) {
                if text != edit.edited {
                    return Err(refusal("land-supervision-edit-stale", path));
                }
                // Classify the bytes the door read, not its own validated change. Any hand edit already on
                // the target tip still goes through the usual classifier, even in this same file.
                text = edit.original.to_owned();
            }
            candidates.push((path.clone(), text));
        }
    }
    let item_dir_files = if view.items.is_empty() {
        Vec::new()
    } else {
        read_item_dirs(request.root)?
    };
    // A reverse-only load reads the files it is given and nothing else.
    let scanned: &[(String, String)] = if request.reverse_only {
        &[]
    } else {
        &item_dir_files
    };
    for (path, worktree_text) in scanned {
        if seen_paths.contains(path) {
            continue;
        }
        let Some((target, scope)) = target_of(path, worktree_text) else {
            continue;
        };
        if scope == Scope::Item && !view.items.contains_key(&target) {
            continue;
        }
        if ledger
            .renders
            .get(&target)
            .is_some_and(|last| last.path == *path && last.sha == blob_sha(worktree_text))
        {
            continue;
        }
        seen_paths.insert(path.clone());
        if let Some(tip_text) = base_cached(path)? {
            candidates.push((path.clone(), tip_text));
        }
    }
    let mut known_artifacts: std::collections::BTreeSet<String> = Default::default();
    for key in view.artifacts.keys().filter(|_| !request.reverse_only) {
        let address = key.split('#').next().unwrap_or(key);
        if address.starts_with("plan:") || address.starts_with("discussion:") {
            known_artifacts.insert(address.to_owned());
        }
    }
    for address in known_artifacts {
        let Some(path) = artifact_path(request.root, &address)? else {
            continue;
        };
        if seen_paths.contains(&path) {
            continue;
        }
        if let Some(worktree_text) = read_file_if_present(&request.root.join(&path), &path)? {
            if ledger
                .renders
                .get(&address)
                .is_some_and(|last| last.path == path && last.sha == blob_sha(&worktree_text))
            {
                continue;
            }
        }
        seen_paths.insert(path.clone());
        if let Some(tip_text) = base_cached(&path)? {
            candidates.push((path, tip_text));
        }
    }

    let mut skipped: Vec<SkippedFile> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut applies: Vec<(String, Scope, String, String, String, Vec<Classified>)> = Vec::new();
    let mut questions = Vec::new();
    let machine_name = match request.caller.machine.as_str() {
        "" => String::new(),
        id => fgos_identity::machine::handle(id, None),
    };
    for (path, text) in candidates {
        let Some((target, scope)) = target_of(&path, &text) else {
            continue;
        };
        if scope == Scope::Item && !view.items.contains_key(&target) {
            continue;
        }
        // The last render: this machine's record, else the store's own render over the target tip file (never the raw
        // tip text itself, which would skip a hand edit already on the tip and let step 2 overwrite it).
        let (last_text, since, tip_fields, claim_tip) = match ledger.renders.get(&target) {
            Some(last) => {
                if blob_sha(&text) == last.sha {
                    continue;
                }
                // On an artifact the store holds no claim on, a claim field landed on the tip after this machine's
                // last render (an ordinary commit that rewrote `base`, say) is the tip's, not this land's: read the
                // tip's claim fields so the filter below drops it. A held claim stays checked against the tip.
                let unclaimed = view.claim_of(&target).is_none();
                let claim_tip = match scope {
                    Scope::Plan | Scope::Discussion if unclaimed => base_cached(&path)?
                        .and_then(|tip_text| fields_of_text(scope, &tip_text).ok()),
                    _ => None,
                };
                (
                    last.text.clone(),
                    events
                        .iter()
                        .skip(usize::try_from(last.position).unwrap_or(usize::MAX))
                        .map(|(_, e)| e.clone())
                        .collect::<Vec<Event>>(),
                    None,
                    claim_tip,
                )
            }
            None => {
                let Some(tip_text) = base_cached(&path)? else {
                    continue;
                };
                let store_render = match scope {
                    Scope::Item => {
                        render_item_over(&view, &target, &tip_text)
                            .map_err(|e| from_record(&e))?
                            .text
                    }
                    _ => render_artifact_keeping(
                        &view,
                        &target,
                        &tip_text,
                        never_claimed(&events, &target),
                    )
                    .map_err(|e| from_record(&e))?,
                };
                if blob_sha(&text) == blob_sha(&store_render) {
                    continue;
                }
                let tip_fields = match fields_of_text(scope, &tip_text) {
                    Ok(fields) => fields,
                    Err(e) => {
                        skipped.push(skip(&path, "invalid-field", format!("{path}: {}", e.0)));
                        continue;
                    }
                };
                // Without a local ledger entry, any event up through the target's last `Imported` was already part
                // of that prior landed file; only store writes after it can conflict with a newer tip edit.
                let after_import = events
                    .iter()
                    .rposition(|(_, e)| e.target() == target && matches!(e, Event::Imported(_)))
                    .map_or(0, |at| at + 1);
                let since = events
                    .iter()
                    .skip(after_import)
                    .map(|(_, e)| e.clone())
                    .collect();
                (
                    store_render,
                    since,
                    Some(tip_fields.clone()),
                    Some(tip_fields),
                )
            }
        };
        let changes = match diff(scope, &last_text, &text) {
            Ok(changes) => changes,
            Err(e) => {
                skipped.push(skip(&path, "invalid-field", format!("{path}: {}", e.0)));
                continue;
            }
        };
        let changes: Vec<Change> = changes
            .into_iter()
            .filter(|c| {
                // A claim fact the landing file shares with the tip was not written by this land.
                !(matches!(scope, Scope::Plan | Scope::Discussion)
                    && matches!(c.field.as_str(), "lead" | "planner" | "host" | "base")
                    && claim_tip
                        .as_ref()
                        .is_some_and(|tip| tip.get(&c.field) == c.now.as_ref()))
            })
            .filter(|c| {
                !(scope == Scope::Item
                    && c.field == "status"
                    && c.now.as_ref().and_then(Field::text) == Some("done")
                    && request.closing.iter().any(|row| row.id == target))
            })
            .collect();
        // A row whose file says `done` while this store does not (a clone behind its plan's land) is closed by the
        // plan that finished it, the same evidence the land's own close uses.
        let closing_plan = if scope == Scope::Item
            && changes.iter().any(|c| {
                c.field == "status" && c.now.as_ref().and_then(Field::text) == Some("done")
            }) {
            closing_plan_of(&target)?
        } else {
            None
        };
        let after_last_stage = if scope == Scope::Item {
            view.items.get(&target).is_some_and(|item| {
                door.registry.domain(&item.domain).is_some_and(|spec| {
                    let workflow = spec
                        .workflows
                        .get(&item.work_type)
                        .unwrap_or(&spec.default_workflow);
                    item.stage
                        .as_deref()
                        .is_some_and(|s| fgos_work_item::model::stage::is_last_stage(workflow, s))
                })
            })
        } else {
            false
        };
        let target_ctx = TransitionCtx {
            after_last_stage,
            plan_closed: closing_plan.is_some(),
            ..ctx
        };
        let mut classified = classify(&view, door.registry, &target, &changes, &since, &target_ctx)
            .map_err(|e| from_record(&e))?;
        let is_status = |field: &str| matches!(field, "status" | "statusC");
        let file_says_done = |c: &Classified| {
            c.change.field == "status"
                && c.change.now.as_ref().and_then(Field::text) == Some("done")
        };
        // `done` is final: a plan that closed this row decides it over any status the store wrote after the last
        // render, so a row recovered after a failed close is imported whatever `since` holds, provided the table
        // allows the edge.
        if closing_plan.is_some() && classified.iter().any(file_says_done) {
            let status_changes: Vec<Change> = changes
                .iter()
                .filter(|c| is_status(&c.field))
                .cloned()
                .collect();
            let settled = classify(
                &view,
                door.registry,
                &target,
                &status_changes,
                &[],
                &target_ctx,
            )
            .map_err(|e| from_record(&e))?;
            if settled
                .iter()
                .any(|c| c.change.field == "status" && c.verdict == Verdict::Import)
            {
                for c in classified.iter_mut().filter(|c| is_status(&c.change.field)) {
                    if let Some(now) = settled.iter().find(|s| s.change.field == c.change.field) {
                        c.verdict = now.verdict.clone();
                    }
                }
            }
        }
        // The table has no way from the store's status to `done`, yet a plan closes the row. A plan the target tip
        // already says `done` decided it before this land: the store keeps its value and the land says so, instead of
        // refusing every land while the row stays where it is. A plan this land judged cannot close it: the land
        // answers which plan and row, and judges again without that plan (or refuses when the plan is its own).
        let refused_close = closing_plan.as_ref().and_then(|(plan, judged)| {
            classified.iter().find_map(|c| match &c.verdict {
                Verdict::Refuse(why) if file_says_done(c) => {
                    Some((plan, *judged, why.code.clone(), why))
                }
                _ => None,
            })
        });
        if let Some((plan, true, code, why)) = &refused_close {
            return Ok(Checkpoint {
                unclosed: Some(UnclosedRow {
                    plan: plan.to_string(),
                    row: target.clone(),
                    code: code.clone(),
                    detail: super::backlog_door::refusal_text(why),
                }),
                ..Checkpoint::default()
            });
        }
        let kept_by_plan: Option<&String> = refused_close.as_ref().map(|(plan, ..)| *plan);
        // The store's status and statusC stay together: neither is refused, asked about or imported, whatever
        // verdict each has; the one note names the plan and the row.
        if let Some(plan) = kept_by_plan {
            if let Some(why) = classified.iter().find_map(|c| match &c.verdict {
                Verdict::Refuse(why) if file_says_done(c) => Some(why),
                _ => None,
            }) {
                notes.push(format!(
                    "plan {plan} closes row {target} but the store keeps it at {}: {}",
                    stored_value(&view, &target, scope, "status"),
                    super::backlog_door::refusal_text(why)
                ));
            }
            for c in classified.iter_mut().filter(|c| is_status(&c.change.field)) {
                c.verdict = Verdict::BothSides;
            }
        }
        let mut unrendered_tip_fields: std::collections::BTreeSet<String> = Default::default();
        if let Some(tip_fields) = tip_fields {
            // Intended empty-ledger limit: when this machine has no render ledger entry for `target` (e.g. a
            // second clone or cleared cache), a tip field holding an earlier stored value (not yet rendered onto
            // the tip) cannot be distinguished from an intentional hand revert to that same earlier value. It is
            // treated as an unrendered store write so the store wins (via `BothSides` + `with_reverted`) without
            // filing a false owner question; once a ledger exists, or via `fgos backlog set`, reverts are explicit.
            // Such a field is the store's own earlier value, not an edit, so it is never refused either: a row the
            // store closed on another machine reads as a move back from `wontfix` the table refuses, and refusing
            // it would keep the row's file in the open directory while the render archives the row.
            let disputed = |v: &Verdict| matches!(v, Verdict::BothSides | Verdict::Refuse(_));
            if classified.iter().any(|c| disputed(&c.verdict)) {
                let snapshots = prior_field_snapshots(&events, &target, scope);
                for c in classified.iter_mut() {
                    if disputed(&c.verdict)
                        && c.change.now.as_ref() == tip_fields.get(&c.change.field)
                        && snapshots
                            .iter()
                            .any(|snap| snap.get(&c.change.field) == c.change.now.as_ref())
                    {
                        c.verdict = Verdict::BothSides;
                        unrendered_tip_fields.insert(c.change.field.clone());
                    }
                }
            }
            // A target the record never imported has no render to compare with: a tip field still holding the value
            // the file was created with (a plan landed as `draft`, then set `ready` through the door) is the
            // artifact's origin, not a hand edit, so the store's later write replaces it without a question. Only a
            // target with no `Imported` event is read this way; a field edited after creation still asks.
            let never_imported = !events
                .iter()
                .any(|(_, e)| e.target() == target && matches!(e, Event::Imported(_)));
            if never_imported && classified.iter().any(|c| disputed(&c.verdict)) {
                if let Some(origin) = (request.created)(&path)?
                    .and_then(|created| fields_of_text(scope, &created).ok())
                {
                    for c in classified.iter_mut() {
                        if disputed(&c.verdict)
                            && c.change.now.as_ref() == tip_fields.get(&c.change.field)
                            && c.change.now.as_ref() == origin.get(&c.change.field)
                        {
                            c.verdict = Verdict::BothSides;
                            unrendered_tip_fields.insert(c.change.field.clone());
                        }
                    }
                }
            }
        }
        let mut refusals = Vec::new();
        let mut file_questions = Vec::new();
        for c in &classified {
            match &c.verdict {
                Verdict::BothSides if kept_by_plan.is_some() && is_status(&c.change.field) => {}
                Verdict::Refuse(why) => refusals.push(format!(
                    "{path}: {}: {}",
                    c.change.field,
                    super::backlog_door::refusal_text(why)
                )),
                Verdict::BothSides if !unrendered_tip_fields.contains(&c.change.field) => {
                    file_questions.push((path.clone(), OwnerQuestion {
                    reference: String::new(),
                    headline: format!("{target}: {} changed in the file and in the store", c.change.field),
                    what: format!(
                        "{path} changed `{}` by hand while the store changed it too since the last render; the land keeps the store's value.",
                        c.change.field
                    ),
                    cause: "Both sides changed the same rendered field after the last checkpoint, so neither can be taken without losing the other.".to_owned(),
                    store_value: stored_value(&view, &target, scope, &c.change.field),
                    file_value: c.change.now.as_ref().map(Field::display).unwrap_or_default(),
                    machine_name: machine_name.clone(),
                    }))
                }
                Verdict::BothSides | Verdict::Import => {}
            }
        }
        // An invalid hand edit skips its file alone: nothing of it is imported, rendered or landed.
        if !refusals.is_empty() {
            skipped.push(skip(
                &path,
                "land-reverse-load-refused",
                refusals.join("; "),
            ));
            continue;
        }
        questions.extend(file_questions);
        applies.push((path, scope, target, last_text, text, classified));
    }
    // A both-sides field is asked about once (after the publish): under the land's own plan or discussion ref.
    let store_ordinals = if questions.is_empty() {
        std::collections::BTreeMap::new()
    } else {
        store_discussion_ordinals(env.main)?
    };
    let mut in_this_load: std::collections::BTreeMap<String, usize> = Default::default();
    let mut next_discussion_ordinal = |dir: &str| -> usize {
        let store_max = store_ordinals
            .get(dir)
            .copied()
            .unwrap_or(0)
            .max(store_ordinals.get(topic_of_dir(dir)).copied().unwrap_or(0));
        let ledger_max = ledger.discussion_asked.get(dir).copied().unwrap_or(0);
        let in_load = in_this_load.entry(dir.to_owned()).or_insert(0);
        *in_load += 1;
        store_max.max(ledger_max) + *in_load
    };
    for (path, mut question) in questions {
        let key = format!(
            "{}|{}|{}",
            question.headline, question.store_value, question.file_value
        );
        if ledger.asked.contains(&key) {
            continue;
        }
        if skipped.iter().any(|s| s.path == path) {
            continue;
        }
        let Some(reference) = question_ref(&path, request.committing, &mut next_discussion_ordinal)
        else {
            skipped.push(skip(
                &path,
                "land-question-ref-missing",
                format!(
                    "{path}: {}; settle the field with `fgos backlog set`, or edit it with its plan or discussion so the question has a ref",
                    question.headline
                ),
            ));
            continue;
        };
        question.reference = reference;
        deferred.push(Deferred::Ask { key, question });
    }
    // A file skipped for its question keeps its other fields out too. (Every question of one file has the same ref,
    // so none of a skipped file's questions was filed above.)
    applies.retain(|(path, ..)| !skipped.iter().any(|s| &s.path == path));
    for (path, scope, target, last_text, text, classified) in &applies {
        let imported = |c: &&Classified| {
            c.verdict == Verdict::Import
                && stored_value(&view, target, *scope, &c.change.field)
                    != c.change
                        .now
                        .as_ref()
                        .map(Field::display)
                        .unwrap_or_default()
        };
        if *scope == Scope::Item {
            let status_import = classified
                .iter()
                .find(|c| imported(c) && c.change.field == "status")
                .and_then(|c| {
                    c.change
                        .now
                        .as_ref()
                        .and_then(Field::text)
                        .map(str::to_owned)
                });
            let status_c_import = if status_import.is_some() {
                classified
                    .iter()
                    .find(|c| imported(c) && c.change.field == "statusC")
                    .and_then(|c| {
                        c.change
                            .now
                            .as_ref()
                            .and_then(Field::text)
                            .map(str::to_owned)
                    })
            } else {
                None
            };
            let has_non_status_import = classified.iter().any(|c| {
                imported(&c)
                    && c.change.field != "status"
                    && !(status_import.is_some() && c.change.field == "statusC")
            });
            if has_non_status_import {
                let held: Vec<&Change> = classified
                    .iter()
                    .filter(|c| {
                        c.verdict != Verdict::Import
                            || c.change.field == "status"
                            || (status_import.is_some() && c.change.field == "statusC")
                    })
                    .map(|c| &c.change)
                    .collect();
                let now = with_reverted(text, &held);
                door.import(target, last_text, &now, &WriteOpts::default())
                    .map_err(|e| from_record(&e))?;
                deferred.push(Deferred::Import {
                    target: target.clone(),
                    was: last_text.clone(),
                    now,
                });
            }
            if status_import.is_some() {
                let plan = if status_import.as_deref() == Some("done") {
                    closing_plan_of(target)?.map(|(plan, _)| plan)
                } else {
                    None
                };
                door.set(
                    target,
                    &SetItem {
                        status: status_import.clone(),
                        status_c: status_c_import.clone(),
                        closed_by_plan: plan.clone(),
                        ..SetItem::default()
                    },
                    &WriteOpts::default(),
                )
                .map_err(|e| from_record(&e))?;
                deferred.push(Deferred::SetStatus {
                    id: target.clone(),
                    status: status_import,
                    status_c: status_c_import,
                    plan,
                });
            }
            continue;
        }
        for c in classified.iter().filter(imported) {
            let Some(status) = c.change.now.as_ref().and_then(Field::text) else {
                continue;
            };
            let address = match c.change.field.strip_prefix("phase:") {
                Some(id) => format!("{target}#phase-{id}"),
                None if c.change.field == "status" => target.clone(),
                None => continue,
            };
            if let Some(note) = unapproved_landing(&view, path, &address, status) {
                notes.push(note);
                continue;
            }
            door.set_artifact(&address, status, None, None, &WriteOpts::default())
                .map_err(|e| from_record(&e))?;
            deferred.push(Deferred::SetArtifact {
                address,
                status: status.to_owned(),
            });
        }
    }
    // The items a plan turning done cites close in the same dry run, and the render below writes `done` into the
    // file. A row the table no longer closes (it changed after the land asked) is answered as the row of its plan the
    // checkpoint could not close: the land refuses when the plan is its own, and otherwise judges again without it.
    for row in request.closing {
        let item_view = door.view().map_err(|e| from_record(&e))?;
        if item_view
            .items
            .get(&row.id)
            .is_some_and(|item| !matches!(item.status.as_str(), "done" | "wontfix"))
        {
            let closed = door.set(
                &row.id,
                &SetItem {
                    status: Some("done".to_owned()),
                    closed_by_plan: Some(row.plan.clone()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            );
            if let Err(e) = closed {
                let why = from_record(&e);
                return Ok(Checkpoint {
                    unclosed: Some(UnclosedRow {
                        plan: row.plan.clone(),
                        row: row.id.clone(),
                        code: why.code,
                        detail: why.detail,
                    }),
                    ..Checkpoint::default()
                });
            }
            deferred.push(Deferred::Close {
                id: row.id.clone(),
                plan: Some(row.plan.clone()),
            });
        }
    }

    // Until supervision moves to the record in phase 17, origin's plan/discussion claim is its claim authority.
    // Import only this invocation's exact door-made delta, in the same overlay/deferred settlement as hand edits.
    if let Some(edit) = edit {
        if let Some((address, scope @ (Scope::Plan | Scope::Discussion))) =
            target_of(edit.path, edit.edited)
        {
            let changes = diff(scope, edit.original, edit.edited)
                .map_err(|e| refusal("invalid-field", e.0))?;
            let fields =
                fields_of_text(scope, edit.edited).map_err(|e| refusal("invalid-field", e.0))?;
            let holder_key = if scope == Scope::Plan {
                "lead"
            } else {
                "planner"
            };
            if changes
                .iter()
                .any(|c| matches!(c.field.as_str(), "lead" | "planner" | "host" | "base"))
            {
                let value = |key: &str| fields.get(key).and_then(Field::text).map(str::to_owned);
                let holder = value(holder_key)
                    .ok_or_else(|| refusal("land-supervision-claim-invalid", &address))?;
                let host = value("host")
                    .ok_or_else(|| refusal("land-supervision-claim-invalid", &address))?;
                let claim = PublishedClaim {
                    address: address.clone(),
                    holder,
                    host,
                    base: value("base").unwrap_or_default(),
                    claim_ref: format!("origin:{}", edit.path),
                };
                claim.record(&door).map_err(|e| from_record(&e))?;
                deferred.push(Deferred::SupervisionClaim(claim));
            }
            if changes.iter().any(|c| c.field == "status") {
                let status = fields
                    .get("status")
                    .and_then(Field::text)
                    .ok_or_else(|| refusal("invalid-field", &address))?;
                if let Some(note) = unapproved_landing(&view, edit.path, &address, status) {
                    notes.push(note);
                } else {
                    door.set_artifact(&address, status, None, None, &WriteOpts::default())
                        .map_err(|e| from_record(&e))?;
                    deferred.push(Deferred::SetArtifact {
                        address,
                        status: status.to_owned(),
                    });
                }
            }
        }
    }

    if request.reverse_only {
        return Ok(Checkpoint {
            after_publish: encoded(&deferred)?,
            notes,
            skipped,
            ..Checkpoint::default()
        });
    }
    // 2. Render what changed in the store since the last checkpoint, with the dry run's writes in the view.
    let events = door.log.read_since(0).map_err(|e| from_record(&e))?;
    let view = View::fold_converging(events.clone());
    let position = events.len() as u64;
    let mut files: Vec<CheckpointFile> = Vec::new();
    let mut rendered: Vec<RenderedBlob> = Vec::new();
    let put = |files: &mut Vec<CheckpointFile>, path: &str, bytes: Option<Vec<u8>>| {
        files.retain(|f| f.path != path);
        files.push(CheckpointFile {
            path: path.to_owned(),
            bytes,
        });
    };
    let blob = |target: &str, path: &str, text: &str, version: String| RenderedBlob {
        target: target.to_owned(),
        path: path.to_owned(),
        sha: blob_sha(text),
        text: text.to_owned(),
        version,
        position,
    };

    let mut item_files: std::collections::BTreeMap<String, (String, String)> = Default::default();
    if !view.items.is_empty() {
        for (path, text) in item_dir_files {
            if let Some(id) = item_id_of(&text) {
                item_files.insert(id, (path, text));
            }
        }
        // A pending file is the row's text only until a land has committed it: once the checkout holds the item, that
        // file (the landed one) is what the store renders over, never the older pending bytes.
        for file in request.pending {
            let text = String::from_utf8(file.bytes.clone())
                .map_err(|e| refusal("invalid-field", format!("{}: not UTF-8: {e}", file.path)))?;
            if let Some(id) = pending_row_id(&file.path, &text, view.items.keys()) {
                item_files
                    .entry(id)
                    .or_insert_with(|| (file.path.clone(), text));
            }
        }
    }
    let mut item_texts: std::collections::BTreeMap<String, (String, String)> = Default::default();
    for (id, (path, text)) in &item_files {
        let Some(item) = view.items.get(id) else {
            continue;
        };
        let version = view.version(&item.id).to_owned();
        // A pending row is always rendered from the store at this land: the store has moved on from the bytes the
        // pending file holds as often as not, and those bytes are never what a land commits.
        let pending_row = request.pending.iter().any(|f| &f.path == path);
        let out = render_item_over(&view, id, text).map_err(|e| from_record(&e))?;
        item_texts.insert(id.clone(), (path.clone(), out.text.clone()));
        let unchanged = ledger
            .renders
            .get(id)
            .is_some_and(|l| l.version == version && l.sha == blob_sha(&out.text));
        let commits_diff = || -> Result<bool, CheckpointRefusal> {
            Ok(request.committing.iter().any(|p| p == path)
                && base_cached(path)?.as_deref() != Some(out.text.as_str()))
        };
        if out.text != *text || pending_row || commits_diff()? {
            put(&mut files, path, Some(out.text.clone().into_bytes()));
        }
        if !unchanged || out.text != *text || pending_row {
            rendered.push(blob(id, path, &out.text, version));
        }
    }
    let paths: std::collections::BTreeMap<String, String> = item_files
        .iter()
        .map(|(id, (path, _))| (id.clone(), path.clone()))
        .collect();
    let mut index_paths = paths.clone();
    for mv in archive_moves(&view, &paths) {
        // A skipped file keeps its place as well as its bytes: moving its row would leave the id in both directories.
        if skipped.iter().any(|s| s.path == mv.from) {
            continue;
        }
        let Some((_, text)) = item_texts.get(&mv.id) else {
            continue;
        };
        put(&mut files, &mv.from, None);
        put(&mut files, &mv.to, Some(text.clone().into_bytes()));
        index_paths.insert(mv.id.clone(), mv.to.clone());
        let version = view.version(&mv.id).to_owned();
        rendered.retain(|b| b.target != mv.id);
        rendered.push(blob(&mv.id, &mv.to, text, version));
    }
    // When a branch-land candidate already applied an archive move outside the slot, keep the deletion
    // in `files` on the slotted re-check so `land` does not treat `mv.from` as a stale render.
    for path in paths.values() {
        if let Some(name) = path.strip_prefix("plans/backlog-archive/") {
            let from = format!("plans/backlog/{name}");
            if request.committing.iter().any(|p| p == &from)
                && !request.root.join(&from).exists()
                && base_cached(&from)?.is_some()
            {
                put(&mut files, &from, None);
            }
        }
    }

    let mut addresses: std::collections::BTreeSet<String> = Default::default();
    for key in view.artifacts.keys() {
        let address = key.split('#').next().unwrap_or(key);
        if address.starts_with("plan:") || address.starts_with("discussion:") {
            addresses.insert(address.to_owned());
        }
    }
    // The plans kept off `done`, with the status the target tip holds for each (the index names them by it).
    let mut withheld: Vec<(String, String)> = Vec::new();
    for address in addresses {
        let version = version_of(&view, &address);
        let Some(path) = artifact_path(request.root, &address)? else {
            continue;
        };
        let Some(text) = read_file_if_present(&request.root.join(&path), &path)? else {
            continue;
        };
        let out = render_artifact_keeping(&view, &address, &text, never_claimed(&events, &address))
            .map_err(|e| from_record(&e))?;
        let judged_here = address
            .strip_prefix("plan:")
            .is_some_and(|dir| request.judged.iter().any(|judged| judged == dir));
        // A plan reads `done` on the target only over rows somebody judged: only the target tip's own `done` counts
        // as already judged, whatever the working file says. One this land did not judge and accept (another plan's
        // row held it back, the store moved after the land asked, or a left-over `done` nobody committed) keeps its
        // file and its render record, and a later land judges it.
        if address.starts_with("plan:")
            && !judged_here
            && plan_status(&out).as_deref() == Some("done")
        {
            let last_render_kept = out == text
                && ledger
                    .renders
                    .get(&address)
                    .is_some_and(|l| l.sha == blob_sha(&text));
            if !last_render_kept {
                let tip = base_cached(&path)?;
                let tip_status = tip.as_deref().and_then(plan_status);
                if tip_status.as_deref() != Some("done") {
                    withheld.push((address, tip_status.unwrap_or_default()));
                    continue;
                }
            }
        }
        let unchanged = ledger
            .renders
            .get(&address)
            .is_some_and(|l| l.version == version && l.sha == blob_sha(&out));
        let commits_diff = || -> Result<bool, CheckpointRefusal> {
            Ok(
                (judged_here || request.committing.iter().any(|p| p == &path))
                    && base_cached(&path)?.as_deref() != Some(out.as_str()),
            )
        };
        if out != text || commits_diff()? {
            put(&mut files, &path, Some(out.clone().into_bytes()));
        }
        if !unchanged || out != text {
            rendered.push(blob(&address, &path, &out, version));
        }
    }

    // The index names a withheld plan by the status the target tip holds, never by the store's `done` or a working
    // file's left-over one.
    let index_view = if withheld.is_empty() {
        None
    } else {
        let mut shown = view.clone();
        for (address, _) in &withheld {
            if let Some(artifact) = shown.artifacts.get_mut(address) {
                artifact.status = None;
            }
        }
        Some(shown)
    };
    let tip_status: std::collections::BTreeMap<String, String> = withheld
        .iter()
        .filter_map(|(address, status)| {
            Some((address.strip_prefix("plan:")?.to_owned(), status.clone()))
        })
        .collect();
    if let Some(index) = checkpoint_index(
        index_view.as_ref().unwrap_or(&view),
        request.root,
        &index_paths,
        &tip_status,
    ) {
        put(&mut files, "plans/backlog.md", Some(index.into_bytes()));
    }
    // A skipped file keeps the bytes it has: nothing of it is rendered or recorded.
    files.retain(|f| !skipped.iter().any(|s| s.path == f.path));
    rendered.retain(|b| !skipped.iter().any(|s| s.path == b.path));
    Ok(Checkpoint {
        files,
        rendered,
        after_publish: encoded(&deferred)?,
        notes,
        unclosed: None,
        skipped,
    })
}

/// The warning for a landed file that would move a plan to `ready` or a discussion to `settled`, `None` for any
/// other change. Those end states open downstream work and need the owner's approval, which only `fgos backlog set`
/// checks, so the record never learns them from a file, whoever landed it; the render puts the file back.
fn unapproved_landing(view: &View, path: &str, address: &str, status: &str) -> Option<String> {
    let held = |(known, facts): (&String, &fgos_work_item::model::item::Artifact)| {
        super::backlog_host::same_artifact(known, address)
            && facts.status.as_deref() == Some(status)
    };
    if !super::backlog_host::needs_approval(address, status) || view.artifacts.iter().any(held) {
        return None;
    }
    Some(format!(
        "{path}: `status: {status}` of {address} is not taken from a landed file; set it with `fgos backlog set \
         {address} --status {status}`"
    ))
}

/// The deferred store writes as the opaque `after_publish` payload.
fn encoded(deferred: &[Deferred]) -> Result<Vec<String>, CheckpointRefusal> {
    deferred
        .iter()
        .map(|write| {
            serde_json::to_string(write)
                .map_err(|e| refusal("land-checkpoint-encode", e.to_string()))
        })
        .collect()
}

fn skip(path: &str, code: &str, detail: impl Into<String>) -> SkippedFile {
    SkippedFile {
        path: path.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }
}

/// Once the land is published: replays the store writes the checkpoint deferred (imports, artifact facts, item
/// closes, owner questions) attributed to the land's writer, clears the pending files the land carried and records
/// its renders as the last render. Everything is attempted; what failed comes back together as the land's warning,
/// and the next checkpoint reads the files and the store again, so none of it is lost.
///
/// `frozen` is the stream the checkpoint rendered from. Each write holds the record lock (`hold`) on its own and is
/// replayed only while the fields it sets are what `frozen` had: a write of another session made meanwhile is never
/// replaced, its target keeps no render record, and the next checkpoint judges the file against the store again.
pub fn checkpoint_settle(
    env: &CheckpointEnv<'_>,
    pending: &PendingFileStore,
    settlement: &Settlement<'_>,
    frozen: &[(u64, Event)],
    hold: &dyn Fn() -> Result<Box<dyn Any>, CheckpointRefusal>,
) -> Result<(), String> {
    let mut problems = Vec::new();
    let mut unsettled: Vec<String> = Vec::new();
    let caller = ResolvedCaller(caller_info_of(settlement.caller));
    let door = door_with(env.door, &caller, env.door.log);
    let before = View::fold_converging(frozen.to_vec());
    // The length the stream has when only the frozen events and this settle's own writes are in it; `others` once
    // it was found longer than that.
    let length = || {
        env.door
            .log
            .read_since(0)
            .map_or(usize::MAX, |events| events.len())
    };
    let (mut expected, mut others) = (frozen.len(), false);
    for raw in settlement.after_publish {
        let write: Deferred = match serde_json::from_str(raw) {
            Ok(write) => write,
            Err(e) => {
                problems.push(format!("a deferred store write could not be read: {e}"));
                continue;
            }
        };
        let target = write.target().map(str::to_owned);
        let name = write.name();
        let done = match write {
            // The question store is its own verb's; asking it holds no record lock.
            Deferred::Ask { key, question } => ask_owner(env, key, &question),
            write => hold().map_err(|why| why.detail).and_then(|_record| {
                others |= length() != expected;
                let now = door.view().map_err(|e| super::backlog_door::refusal_text(&e))?;
                if write.overtaken(&before, &now) {
                    return Err(format!(
                        "{name}: changed while the checkpoint was landing; its file's value is not applied, and the next \
                         checkpoint judges it again"
                    ));
                }
                let done = replay(&door, &now, write);
                expected = length();
                done
            }),
        };
        if let Err(why) = done {
            unsettled.extend(target);
            problems.push(why);
        }
    }
    let tail = hold();
    if let Err(why) = &tail {
        problems.push(why.detail.clone());
    }
    if let Err(why) = pending.clear(settlement.files) {
        problems.push(format!("pending files not cleared: {why}"));
    }
    // A target whose store write failed keeps no render record: its file says what the store does not, so the next
    // land reads the file again and imports the change instead of finding nothing different. A render's position
    // counts the events it saw; once another session wrote too, only the frozen ones are known to be among them.
    others |= length() != expected;
    let recorded: Vec<RenderedBlob> = settlement
        .rendered
        .iter()
        .filter(|blob| !unsettled.contains(&blob.target))
        .cloned()
        .map(|mut blob| {
            if others {
                blob.position = blob.position.min(frozen.len() as u64);
            }
            blob
        })
        .collect();
    if let Err(why) = RenderLedger::record(env.main, &recorded) {
        problems.push(format!("render record not written: {why}"));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}

impl Deferred {
    /// The write as a warning names it.
    fn name(&self) -> String {
        let verb = match self {
            Self::SupervisionClaim(_) => "claim",
            Self::Import { .. } => "import",
            Self::SetArtifact { .. } | Self::SetStatus { .. } => "set",
            Self::Close { .. } => "close",
            Self::Ask { .. } => "question",
        };
        format!("{verb} {}", self.target().unwrap_or_default())
    }

    /// The store target the write changes; `None` for a question.
    fn target(&self) -> Option<&str> {
        match self {
            Self::SupervisionClaim(claim) => Some(&claim.address),
            Self::Import { target, .. } => Some(target),
            Self::SetArtifact { address, .. } => {
                Some(address.split_once('#').map_or(address.as_str(), |(a, _)| a))
            }
            Self::Close { id, .. } | Self::SetStatus { id, .. } => Some(id),
            Self::Ask { .. } => None,
        }
    }

    /// Whether another writer moved what this write sets between `before` and `now`. A row already closed is left to
    /// the replay, which has nothing to write for it.
    fn overtaken(&self, before: &View, now: &View) -> bool {
        let moved = |target: &str, scope: Scope, field: &str| {
            stored_value(before, target, scope, field) != stored_value(now, target, scope, field)
        };
        let status =
            |id: &str| moved(id, Scope::Item, "status") || moved(id, Scope::Item, "statusC");
        match self {
            Self::SupervisionClaim(claim) => {
                let held = |view: &View| {
                    view.claim_of(&claim.address)
                        .map(|c| (c.holder.clone(), c.host.clone(), c.epoch))
                };
                held(before) != held(now)
            }
            Self::Import {
                target,
                was,
                now: text,
            } => diff(Scope::Item, was, text).is_ok_and(|changes| {
                changes
                    .iter()
                    .any(|change| moved(target, Scope::Item, &change.field))
            }),
            Self::SetArtifact { address, .. } => {
                let status =
                    |view: &View| view.artifacts.get(address).and_then(|a| a.status.clone());
                status(before) != status(now)
            }
            Self::Close { id, .. } => !closed(now, id) && status(id),
            Self::SetStatus { id, .. } => status(id),
            Self::Ask { .. } => false,
        }
    }
}

fn closed(view: &View, id: &str) -> bool {
    view.items
        .get(id)
        .is_some_and(|item| matches!(item.status.as_str(), "done" | "wontfix"))
}

fn replay(door: &super::backlog_door::Door<'_>, now: &View, write: Deferred) -> Result<(), String> {
    let text = super::backlog_door::refusal_text;
    match write {
        Deferred::SupervisionClaim(claim) => claim
            .record(door)
            .map_err(|e| format!("claim {}: {}", claim.address, text(&e))),
        Deferred::Import {
            target,
            was,
            now: file,
        } => door
            .import(&target, &was, &file, &WriteOpts::default())
            .map(|_| ())
            .map_err(|e| format!("import {target}: {}", text(&e))),
        Deferred::SetArtifact { address, status } => door
            .set_artifact(&address, &status, None, None, &WriteOpts::default())
            .map(|_| ())
            .map_err(|e| format!("set {address}: {}", text(&e))),
        // A row another writer already closed (or dropped) is settled: there is nothing left to write.
        Deferred::Close { id, .. } if closed(now, &id) => Ok(()),
        Deferred::Close { id, plan } => door
            .set(
                &id,
                &SetItem {
                    status: Some("done".to_owned()),
                    closed_by_plan: plan,
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .map(|_| ())
            .map_err(|e| format!("close {id}: {}", text(&e))),
        Deferred::SetStatus {
            id,
            status,
            status_c,
            plan,
        } => door
            .set(
                &id,
                &SetItem {
                    status,
                    status_c,
                    closed_by_plan: plan,
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .map(|_| ())
            .map_err(|e| format!("set {id}: {}", text(&e))),
        Deferred::Ask { .. } => Ok(()),
    }
}

/// Asks the owner and remembers on this machine that it did.
fn ask_owner(env: &CheckpointEnv<'_>, key: String, question: &OwnerQuestion) -> Result<(), String> {
    (env.ask)(question).map_err(|why| format!("question `{}`: {why}", question.headline))?;
    let mut ledger = RenderLedger::read(env.main)?;
    ledger.asked.insert(key);
    if let Some((dir, n)) = parse_discussion_q(&question.reference) {
        let entry = ledger.discussion_asked.entry(dir.to_owned()).or_insert(0);
        *entry = (*entry).max(n);
    }
    ledger.save(env.main)
}

/// True when the record never set or released a claim for `address`: it does not own the file's claim lines yet.
fn never_claimed(events: &[(u64, Event)], address: &str) -> bool {
    !events.iter().any(|(_, e)| match e {
        Event::ArtifactClaimSet(c) => same_artifact(&c.artifact, address),
        Event::ArtifactClaimReleased(c) => same_artifact(&c.artifact, address),
        _ => false,
    })
}

fn fields_of_text(scope: Scope, text: &str) -> Result<Fields, fgos_work_item::render::ParseError> {
    match scope {
        Scope::Item => item_fields_of_text(text),
        _ => artifact_fields_of_text(scope, text),
    }
}

/// The frontmatter `status` of a plan file's text; `None` when it has none or cannot be read.
fn plan_status(text: &str) -> Option<String> {
    fields_of_text(Scope::Plan, text)
        .ok()?
        .get("status")
        .and_then(Field::text)
        .map(str::to_owned)
}

fn prior_field_snapshots(events: &[(u64, Event)], target: &str, scope: Scope) -> Vec<Fields> {
    let prefix = format!("{target}#phase-");
    let relevant: Vec<(u64, Event)> = events
        .iter()
        .filter(|(_, e)| {
            e.target() == target || (scope == Scope::Plan && e.target().starts_with(&prefix))
        })
        .cloned()
        .collect();
    let mut snapshots = Vec::new();
    for len in 1..relevant.len() {
        let view = View::fold_converging(relevant[..len].to_vec());
        let fields = match scope {
            Scope::Item => view.items.get(target).map(item_fields),
            _ => Some(artifact_fields(&view, target)),
        };
        if let Some(fields) = fields {
            snapshots.push(fields);
        }
    }
    snapshots
}

fn stored_value(view: &View, target: &str, scope: Scope, field: &str) -> String {
    let fields = match scope {
        Scope::Item => view.items.get(target).map(item_fields),
        _ => Some(artifact_fields(view, target)),
    };
    fields
        .and_then(|f| f.get(field).map(Field::display))
        .unwrap_or_default()
}

/// `plans/backlog.md` from the store, only when the store holds every item file of the checkout: until the initial
/// load has put every row in the store the land's own index generator stays the index's author.
fn checkpoint_index(
    view: &View,
    root: &Path,
    paths: &std::collections::BTreeMap<String, String>,
    tip_status: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    if view.items.is_empty() || paths.len() != view.items.len() {
        return None;
    }
    let mut files = 0usize;
    for dir in ITEM_DIRS {
        files += std::fs::read_dir(root.join(dir))
            .map(|l| l.filter_map(|e| e.ok()).count())
            .unwrap_or(0);
    }
    if files != view.items.len() && files != 0 {
        // A file that is not an item (or an item the store lacks) leaves the index to the generator.
        let ours = paths
            .values()
            .filter(|p| root.join(p.as_str()).is_file())
            .count();
        if ours != files {
            return None;
        }
    }
    let relative: std::collections::BTreeMap<String, String> = paths
        .iter()
        .filter_map(|(id, p)| p.strip_prefix("plans/").map(|r| (id.clone(), r.to_owned())))
        .collect();
    let (discussions, mut plans) = portfolio::citing_of(root);
    for plan in &mut plans {
        if let Some(status) = tip_status.get(&plan.dir) {
            plan.status = status.clone();
        }
    }
    let order = super::backlog_host::value_order(root, view);
    render_index(view, &relative, &discussions, &plans, &order).ok()
}

/// The stream and its fold as one checkpoint froze them: every question of the same attempt reuses them instead of
/// folding the stream again; one asked with none reads fresh.
#[derive(Default)]
pub struct StoreSnapshot {
    read: std::cell::RefCell<Option<std::rc::Rc<StoreRead>>>,
}

struct StoreRead {
    events: Vec<(u64, Event)>,
    view: View,
}

/// What one freeze read under the record lock.
#[derive(Clone)]
struct Frozen {
    read: std::rc::Rc<StoreRead>,
    pending: Vec<PendingFile>,
    widens: Vec<PendingPlan>,
}

impl StoreSnapshot {
    fn refresh(
        &self,
        env: &CheckpointEnv<'_>,
    ) -> Result<std::rc::Rc<StoreRead>, CheckpointRefusal> {
        let events = env.door.log.read_since(0).map_err(|e| from_record(&e))?;
        let view = View::fold_converging(events.clone());
        let read = std::rc::Rc::new(StoreRead { events, view });
        *self.read.borrow_mut() = Some(read.clone());
        Ok(read)
    }

    fn current(
        &self,
        env: &CheckpointEnv<'_>,
    ) -> Result<std::rc::Rc<StoreRead>, CheckpointRefusal> {
        let kept = self.read.borrow().clone();
        match kept {
            Some(read) => Ok(read),
            None => self.refresh(env),
        }
    }
}

/// The plans the store calls `done` that have a `plans/<dir>/plan.md` under `root`, in name order, read from the
/// version `snapshot` holds.
pub fn checkpoint_done_plans(
    env: &CheckpointEnv<'_>,
    snapshot: &StoreSnapshot,
    root: &Path,
) -> Result<Vec<String>, CheckpointRefusal> {
    let read = snapshot.current(env)?;
    let ledger = RenderLedger::read(env.main)
        .map_err(|detail| refusal("land-render-ledger-unreadable", detail))?;
    let mut dirs = Vec::new();
    for (address, artifact) in &read.view.artifacts {
        let Some(dir) = address.strip_prefix("plan:") else {
            continue;
        };
        if dir.contains('#') || artifact.status.as_deref() != Some("done") {
            continue;
        }
        let path = format!("plans/{dir}/plan.md");
        // Whether the target tip already says `done` is the land's to judge; the working file's own status is not.
        let Some(text) = read_file_if_present(&root.join(&path), &path)? else {
            continue;
        };
        // A file that says `done` and is the very render this machine recorded was published: nothing to judge.
        let published = plan_status(&text).as_deref() == Some("done")
            && ledger
                .renders
                .get(address)
                .is_some_and(|last| last.sha == blob_sha(&text));
        if !published {
            dirs.push(dir.to_owned());
        }
    }
    Ok(dirs)
}

/// The plans turning done close the backlog rows they cite in the store once the land is published (the checkpoint
/// is handed them as `closing`, each with its plan); answers, per plan, the ids the store does not know (those still
/// close through their file) or the first row the table will not close. Every plan's rows are tried on a dry-run
/// overlay of their own over the one snapshot, and nothing is written: a row the table refuses is the land's to
/// report with the table's own code, never a closed file the store disagrees with.
pub fn checkpoint_close_items(
    env: &CheckpointEnv<'_>,
    snapshot: &StoreSnapshot,
    plans: &[PlanRows],
) -> Result<Vec<PlanClose>, CheckpointRefusal> {
    let read = snapshot.current(env)?;
    let mut answers = Vec::with_capacity(plans.len());
    let snapshot_log = SnapshotLog {
        events: &read.events,
    };
    for plan in plans {
        let overlay = OverlayLog::new(&snapshot_log, &read.events);
        let door = door_with(env.door, env.door.caller, &overlay);
        let mut answer = PlanClose::default();
        for id in &plan.rows {
            let Some(item) = read.view.items.get(id) else {
                answer.unknown.push(id.clone());
                continue;
            };
            if matches!(item.status.as_str(), "done" | "wontfix") {
                continue;
            }
            let closed = door.set(
                id,
                &SetItem {
                    status: Some("done".to_owned()),
                    closed_by_plan: Some(plan.plan.clone()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            );
            if let Err(e) = closed {
                answer.refused = Some(RowRefusal {
                    row: id.clone(),
                    refusal: from_record(&e),
                });
                break;
            }
        }
        answers.push(answer);
    }
    Ok(answers)
}

/// The owner question as the `fgos questions ask` input: a decision question whose recommended option keeps the
/// store's value and whose default does the same.
pub fn owner_question_input(q: &OwnerQuestion) -> Value {
    let keep = format!("keep {}", q.store_value);
    let take = format!("take {}", q.file_value);
    let machine = match q.machine_name.as_str() {
        "" => "the machine this question was asked on",
        name => name,
    };
    let clip = |text: &str, max: usize| text.chars().take(max).collect::<String>();
    serde_json::json!({
        "stage": "land",
        "ref": q.reference,
        "headline": clip(&q.headline, 120),
        "blocks": q.what,
        "parts": {
            "what": clip(&q.what, 600),
            "cause": clip(&q.cause, 600),
            "options": [
                {
                    "label": clip(&keep, 60),
                    "does": format!("Leaves the store's value on {machine}; the next render writes it into the file."),
                    "gain": "Nothing already recorded in the store is lost.",
                    "harm": "The hand edit is overwritten.",
                    "cost": "None; this is what the land already did.",
                    "recommended": true
                },
                {
                    "label": clip(&take, 60),
                    "does": format!("Sets the store to the file's value: run `fgos backlog set` on {machine}."),
                    "gain": "The hand edit stands.",
                    "harm": "The store's change is replaced.",
                    "cost": "One command from the owner's side."
                }
            ],
            "recommendation": "Keep the store's value unless the hand edit was the later, intended change.",
            "default": "The land keeps the store's value and goes on.",
            "scope": {
                "allows": "Choosing which side's value this one field takes.",
                "forbids": "Any other field or file."
            }
        }
    })
}

/// Files `question` with `fgos questions ask` (the running executable): the question store is that verb's, so the
/// checkpoint never writes it itself.
pub fn ask_through_cli(question: &OwnerQuestion) -> Result<(), String> {
    use std::io::Write;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = std::process::Command::new(exe)
        .args([
            "questions",
            "ask",
            "--ref",
            &question.reference,
            "--input",
            "-",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(owner_question_input(question).to_string().as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

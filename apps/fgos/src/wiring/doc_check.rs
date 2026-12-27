//! `fgos doc check [--all | --staged | --diff <base>] [<path>...] [--json]`: the documentation check, served by the
//! host. This module carries the call to the `fgos-documentation` crate's `doc_checks`: the sources it reads (the
//! working tree, and the base commit through the Git door), Convention in process, the commit resolver and the verb
//! listing, and the answer as the `fgos.v1` envelope. What the rules find is the crate's. It writes nothing.
//!
//! The scope picks the documents: with none, the documents the working tree changed against `HEAD`; `--diff <base>`
//! the ones it changed against that commit; `--staged` the ones the index changed; paths, those; `--all`, the
//! corpus. With a scope, a finding the base version of the same file also has is `old` and does not refuse.
//!
//! A call that reads a commit's changes (no scope, `--diff` and `--staged`) also runs the checks of the `commit`
//! moment of `docWriterDoor` that need a ticket (`target-matches`, `promised-edits`): the tickets saved in the
//! checkout, the documents of `HEAD` and of the default branch at the branch point, and whose commit it is (an agent
//! named by `FGOS_COMMIT_FOR` or by a session in the environment, else a person, whose commit only records them).
//! `--staged` reads the index's text of the paths the commit changes and the working tree's for the rest.

use super::doc_locate::linked_checkout;
use super::doc_ticket::{convention_kind, plan_facts, step_of};
use crate::routing::Call;
use fgos_config::ladder::door_settings;
use fgos_documentation::doc_checks::{
    check_documents, check_scoped, Budget, Classification, DocTree, Outside, Placement, Report,
    BUDGET, GOVERNANCE,
};
use fgos_documentation::writer_door::checks::{Kind, PlanFacts, Step};
use fgos_documentation::writer_door::commit::{
    judge_commit, refusal_message, CommitReport, CommitScene, CommitWorld, Committer,
};
use fgos_documentation::writer_door::store;
use fgos_git::{
    DiffScope, DiffSides, GitDriver, Ignored, Oid, ReadObject, RepoHandle, Submodules,
    TrunkFact, Untracked, COMMIT_FOR_ENV,
};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const OPERATION_ID: &str = "doc.check";

/// The one verb the listing hides on purpose: the host-to-payload protocol entry.
const HIDDEN_VERBS: &[&str] = &["internal"];

/// The page and the most pages of a changed-path listing read from Git.
const PAGE: usize = 1024;
const MAX_PAGES: usize = 64;

/// The most bytes of one document read from a commit.
const MAX_DOCUMENT_BYTES: usize = 8 * 1024 * 1024;

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("documentation"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("doc.check.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("doc.check.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// Which documents a call checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// The whole corpus.
    All,
    /// The documents the working tree changed against `base` (`HEAD` when none is named).
    Changed { base: Option<String> },
    /// The documents the index changed against `HEAD`.
    Staged,
    /// These paths, against `base` (`HEAD` when none is named).
    Paths {
        paths: Vec<String>,
        base: Option<String>,
    },
}

/// One call, as the projector read it. `root` is the project the doors resolved.
#[derive(Debug, Clone)]
pub struct DocCheckRequest {
    pub root: PathBuf,
    pub scope: Scope,
    pub json: bool,
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// Reads `doc check [--all | --staged | --diff <base>] [<path>...] [--json]`. A path is a word after the sub-command
/// or after a bare `--`.
pub fn project_request(
    args: &[OsString],
    root: PathBuf,
) -> Result<DocCheckRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let all = call.switch("all").map_err(validation)?;
    let staged = call.switch("staged").map_err(validation)?;
    let base = call.value("diff").map_err(validation)?;
    let paths = call.arguments();
    let scope = match (all, staged, base, paths.is_empty()) {
        (true, false, None, true) => Scope::All,
        (false, true, None, true) => Scope::Staged,
        (false, false, base, true) => Scope::Changed { base },
        (false, false, base, false) => Scope::Paths { paths, base },
        _ => {
            return Err(validation(
                "doc check takes one scope: --all, --staged, --diff <base>, or paths (paths go before the flags or after --)",
            ))
        }
    };
    Ok(DocCheckRequest {
        root,
        scope,
        json: call.switch("json").map_err(validation)?,
    })
}

fn git_fault(context: &str, cause: impl std::fmt::Display) -> CategorisedRefusal {
    CategorisedRefusal::unexpected(format!("doc check: {context}: {cause}"))
}

/// The working tree of a project: the documents it holds, read from disk.
struct WorkingTree {
    root: PathBuf,
}

impl WorkingTree {
    fn at(&self, path: &str) -> PathBuf {
        self.root.join(path)
    }
}

impl DocTree for WorkingTree {
    fn files(&self) -> Vec<String> {
        // An fgOS checkout holds its platform documents; any other project, whatever is under `docs/`.
        let top = if self.at(GOVERNANCE).exists() {
            "docs/platform"
        } else {
            "docs"
        };
        let mut files = Vec::new();
        let mut pending = vec![top.to_owned()];
        while let Some(dir) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(self.at(&dir)) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = format!("{dir}/{name}");
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() => pending.push(path),
                    Ok(_) if name.ends_with(".md") => files.push(path),
                    _ => {}
                }
            }
        }
        files.sort();
        files
    }

    fn exists(&self, path: &str) -> bool {
        self.at(path).exists()
    }

    fn read(&self, path: &str) -> Result<String, String> {
        let at = self.at(path);
        if at.is_dir() {
            return Ok(String::new());
        }
        std::fs::read_to_string(&at).map_err(|e| format!("{path}: {e}"))
    }
}

/// The documents a commit would leave, read from the index: the text the index holds for each path the commit
/// changes (a path it deleted is gone) and the working tree's text for every other document.
struct StagedTree<'a> {
    work: &'a WorkingTree,
    staged: BTreeMap<String, Result<String, String>>,
    removed: BTreeSet<String>,
}

impl<'a> StagedTree<'a> {
    fn read(
        driver: &GitDriver,
        repo: &RepoHandle,
        work: &'a WorkingTree,
        changed: &[String],
    ) -> Result<Self, CategorisedRefusal> {
        let ids = driver
            .index_blob_ids(repo, changed)
            .map_err(|e| git_fault("the index could not be read", e.cause))?;
        let held: Vec<(&String, &Oid)> = changed
            .iter()
            .filter_map(|path| ids.get(path).map(|id| (path, id)))
            .collect();
        let mut staged = BTreeMap::new();
        for group in held.chunks(256) {
            let wanted: Vec<Oid> = group.iter().map(|(_, id)| (*id).clone()).collect();
            let objects = driver
                .read_objects(repo, &wanted, MAX_DOCUMENT_BYTES)
                .map_err(|e| git_fault("the staged documents could not be read", e.cause))?;
            for ((path, _), object) in group.iter().zip(objects) {
                let text = match object {
                    ReadObject::Present { bytes, .. } => String::from_utf8(bytes)
                        .map_err(|_| format!("{path} is not UTF-8 in the index")),
                    _ => Err(format!("{path} is not readable in the index")),
                };
                staged.insert((*path).clone(), text);
            }
        }
        let removed = changed
            .iter()
            .filter(|path| !staged.contains_key(*path))
            .cloned()
            .collect();
        Ok(Self {
            work,
            staged,
            removed,
        })
    }
}

impl DocTree for StagedTree<'_> {
    fn files(&self) -> Vec<String> {
        let mut files: BTreeSet<String> = self.work.files().into_iter().collect();
        files.extend(self.staged.keys().filter(|f| f.ends_with(".md")).cloned());
        files.retain(|f| !self.removed.contains(f));
        files.into_iter().collect()
    }

    fn exists(&self, path: &str) -> bool {
        if self.removed.contains(path) {
            return false;
        }
        self.staged.contains_key(path) || self.work.exists(path)
    }

    fn read(&self, path: &str) -> Result<String, String> {
        if self.removed.contains(path) {
            return Err(format!("{path} is deleted in the index"));
        }
        match self.staged.get(path) {
            Some(text) => text.clone(),
            None => self.work.read(path),
        }
    }
}

/// A commit as a source: the working tree's population restricted to what the commit holds, read through the Git
/// door one path at a time (the door lists no whole tree).
struct CommitTree<'a> {
    driver: &'a GitDriver,
    repo: &'a RepoHandle,
    commit: Oid,
    population: Vec<String>,
    blobs: RefCell<BTreeMap<String, Option<Oid>>>,
    dirs: RefCell<BTreeMap<String, bool>>,
}

impl<'a> CommitTree<'a> {
    fn new(
        driver: &'a GitDriver,
        repo: &'a RepoHandle,
        commit: Oid,
        current: &WorkingTree,
    ) -> Self {
        let tree = Self {
            driver,
            repo,
            commit,
            population: Vec::new(),
            blobs: RefCell::new(BTreeMap::new()),
            dirs: RefCell::new(BTreeMap::new()),
        };
        let current_files = current.files();
        tree.warm(&current_files);
        let held = current_files
            .into_iter()
            .filter(|f| tree.blob(f).is_some())
            .collect();
        Self {
            population: held,
            ..tree
        }
    }

    /// A commit read path by path, with no population: for the judgement of a change, which asks of a file by name.
    fn at(driver: &'a GitDriver, repo: &'a RepoHandle, commit: Oid) -> Self {
        Self {
            driver,
            repo,
            commit,
            population: Vec::new(),
            blobs: RefCell::new(BTreeMap::new()),
            dirs: RefCell::new(BTreeMap::new()),
        }
    }

    /// Looks up many paths in one listing.
    fn warm(&self, paths: &[String]) {
        let wanted: Vec<String> = paths
            .iter()
            .filter(|p| !self.blobs.borrow().contains_key(*p))
            .cloned()
            .collect();
        if wanted.is_empty() {
            return;
        }
        let found = self
            .driver
            .blob_ids(self.repo, &self.commit, &wanted)
            .unwrap_or_default();
        let mut blobs = self.blobs.borrow_mut();
        for path in wanted {
            let id = found.get(&path).cloned();
            blobs.insert(path, id);
        }
    }

    fn blob(&self, path: &str) -> Option<Oid> {
        self.warm(&[path.to_owned()]);
        self.blobs.borrow().get(path).cloned().flatten()
    }

    fn is_dir(&self, path: &str) -> bool {
        let dir = format!("{}/", path.trim_end_matches('/'));
        if let Some(known) = self.dirs.borrow().get(&dir) {
            return *known;
        }
        let held = self
            .driver
            .blob_ids(self.repo, &self.commit, std::slice::from_ref(&dir))
            .map(|found| !found.is_empty())
            .unwrap_or(false);
        self.dirs.borrow_mut().insert(dir, held);
        held
    }
}

impl DocTree for CommitTree<'_> {
    fn files(&self) -> Vec<String> {
        self.population.clone()
    }

    fn exists(&self, path: &str) -> bool {
        self.blob(path).is_some() || self.is_dir(path)
    }

    fn read(&self, path: &str) -> Result<String, String> {
        let Some(id) = self.blob(path) else {
            return if self.is_dir(path) {
                Ok(String::new())
            } else {
                Err(format!("{path} is not in the base"))
            };
        };
        let objects = self
            .driver
            .read_objects(self.repo, std::slice::from_ref(&id), MAX_DOCUMENT_BYTES)
            .map_err(|e| format!("{path}: {}", e.cause))?;
        match objects.into_iter().next() {
            Some(ReadObject::Present { bytes, .. }) => {
                String::from_utf8(bytes).map_err(|_| format!("{path} is not UTF-8"))
            }
            _ => Err(format!("{path} is not in the base")),
        }
    }
}

/// Convention in process, the commit resolver of the project's repository and the host's verb listing.
struct HostOutside<'a> {
    repo: Option<(&'a GitDriver, &'a RepoHandle)>,
    commits: BTreeMap<String, bool>,
}

impl Outside for HostOutside<'_> {
    fn classify(&mut self, files: &[String]) -> Result<BTreeMap<String, Classification>, String> {
        let answered = fgos_convention::classify_paths(files).map_err(|e| e.to_string())?;
        let mut out = BTreeMap::new();
        for entry in answered.classifications {
            match entry {
                fgos_convention::ClassifyEntry::Classified { path, outcome } => {
                    out.insert(
                        path,
                        Classification {
                            kind: outcome.kind,
                            canonical: outcome.canonical,
                            metadata_exempt: outcome.metadata_exempt,
                        },
                    );
                }
                fgos_convention::ClassifyEntry::Unclassified {
                    path,
                    error,
                    message,
                } => {
                    return Err(format!("convention classify {path}: {error} {message}"));
                }
            }
        }
        Ok(out)
    }

    fn is_commit(&mut self, token: &str) -> Result<bool, String> {
        if let Some(known) = self.commits.get(token) {
            return Ok(*known);
        }
        // A token the repository cannot resolve to one commit (unknown, or an ambiguous abbreviation) pins nothing.
        let found = self.repo.is_some_and(|(driver, repo)| {
            matches!(driver.resolve_commit_ref(repo, token), Ok(Some(_)))
        });
        self.commits.insert(token.to_owned(), found);
        Ok(found)
    }

    fn placement(&mut self, paths: &[String]) -> Result<Vec<Placement>, String> {
        let outcome = fgos_convention::check_paths(paths).map_err(|e| e.to_string())?;
        Ok(outcome
            .violations
            .into_iter()
            .map(|v| Placement {
                path: v.path,
                code: v.code,
                message: v.message,
                block: v.posture == Some(fgos_convention::Posture::Block),
            })
            .collect())
    }

    fn verbs(&mut self) -> Result<BTreeSet<String>, String> {
        Ok(crate::help::verb_names()
            .into_iter()
            .chain(HIDDEN_VERBS.iter().copied())
            .map(str::to_owned)
            .collect())
    }
}

/// Where a path is a document the check judges: under `docs/`, or a Markdown report or journal of `plans/`.
fn in_documentation_scope(path: &str) -> bool {
    path.starts_with("docs/")
        || path
            .strip_prefix("plans/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(dir, file)| {
                matches!(dir, "reports" | "journals")
                    && !file.contains('/')
                    && file.ends_with(".md")
            })
}

fn changed(
    driver: &GitDriver,
    repo: &RepoHandle,
    sides: DiffSides<'_>,
) -> Result<Vec<String>, CategorisedRefusal> {
    let mut paths = Vec::new();
    let mut cursor = None;
    for _ in 0..MAX_PAGES {
        let page = driver
            .diff(
                repo,
                clone_sides(&sides),
                &DiffScope::default(),
                cursor,
                PAGE,
            )
            .map_err(|e| git_fault("the changed paths could not be read", e.cause))?;
        paths.extend(
            page.entries
                .iter()
                .map(|e| String::from_utf8_lossy(&e.path).into_owned()),
        );
        if page.complete {
            return Ok(paths);
        }
        cursor = page.next_cursor;
    }
    Err(git_fault(
        "the changed paths could not be read",
        "too many changed paths",
    ))
}

fn clone_sides<'a>(sides: &DiffSides<'a>) -> DiffSides<'a> {
    match sides {
        DiffSides::Objects(a, b) => DiffSides::Objects(a, b),
        DiffSides::IndexAgainst(a) => DiffSides::IndexAgainst(a),
        DiffSides::WorktreeAgainst(a) => DiffSides::WorktreeAgainst(a),
        DiffSides::WorktreeAgainstIndex => DiffSides::WorktreeAgainstIndex,
    }
}

fn untracked(driver: &GitDriver, repo: &RepoHandle) -> Result<Vec<String>, CategorisedRefusal> {
    let mut paths = Vec::new();
    let mut cursor = None;
    for _ in 0..MAX_PAGES {
        let page = driver
            .status(
                repo,
                Untracked::All,
                Submodules::IgnoreDirty,
                Ignored::Excluded,
                cursor,
                PAGE,
            )
            .map_err(|e| git_fault("the working tree status could not be read", e.cause))?;
        paths.extend(
            page.entries
                .iter()
                .filter(|e| e.untracked)
                .map(|e| String::from_utf8_lossy(&e.path).into_owned()),
        );
        if page.complete {
            return Ok(paths);
        }
        cursor = page.next_cursor;
    }
    Err(git_fault(
        "the working tree status could not be read",
        "too many changed paths",
    ))
}

/// What a call found: the documentation rules' report, and the judgement of the `commit` moment when the scope reads a
/// commit's changes.
struct Checked {
    report: Report,
    commit: Option<CommitReport>,
}

/// The default branch at the branch point: the merge base of the trunk and `head`; `None` when no trunk is known.
fn branch_point(driver: &GitDriver, repo: &RepoHandle, head: &Oid) -> Option<Oid> {
    let TrunkFact::Known { trunk, .. } = driver.resolve_trunk(repo, None).ok()? else {
        return None;
    };
    let tip = driver.resolve_commit_ref(repo, trunk.as_str()).ok()??;
    let facts = driver.compare_commits(repo, &tip, head).ok()?;
    let base = facts["mergeBase"].as_str().filter(|base| !base.is_empty())?;
    driver.resolve_commit_ref(repo, base).ok()?
}

/// An agent when the commit door named one (`FGOS_COMMIT_FOR`, which only the Git driver sets) or Identity answers a
/// session from the environment; a person otherwise.
fn committer() -> Committer {
    let named = std::env::var(COMMIT_FOR_ENV)
        .ok()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty());
    if let Some(name) = named {
        return Committer::Agent(name);
    }
    let who = fgos_identity::resolve::resolve_current();
    if who.source == fgos_identity::resolve::Source::Env {
        Committer::Agent(who.id.to_string())
    } else {
        Committer::Person
    }
}

/// Convention's kind of a path, and the plans of the main checkout.
struct HostCommitWorld {
    main: PathBuf,
    platform: bool,
}

impl CommitWorld for HostCommitWorld {
    fn kind(&mut self, path: &str) -> Result<Option<Kind>, String> {
        if self.platform {
            convention_kind(path)
        } else {
            Ok(None)
        }
    }

    fn plan(&mut self, dir: &str) -> Result<Option<PlanFacts>, String> {
        plan_facts(&self.main, dir)
    }
}

/// The checks of the `commit` moment over a commit whose documents `after` holds, against `head`.
#[allow(clippy::too_many_arguments)]
fn judge_moment(
    root: &Path,
    driver: &GitDriver,
    repo: &RepoHandle,
    head: Oid,
    after: &dyn DocTree,
    paths: &[String],
    links: &[String],
    merge: bool,
) -> Result<CommitReport, CategorisedRefusal> {
    let linked = linked_checkout();
    let here = linked
        .as_ref()
        .map_or_else(|| root.to_path_buf(), |(worktree, _)| worktree.clone());
    let main = linked.map_or_else(|| root.to_path_buf(), |(_, main)| main);
    let settings = door_settings(&main).map_err(|e| CategorisedRefusal::new("precondition", e))?;
    let groups: Vec<Vec<Step>> = settings
        .commit
        .iter()
        .map(|group| group.iter().map(step_of).collect())
        .collect();
    let (tickets, _unread) = store::load(&here);
    let head_tree = CommitTree::at(driver, repo, head.clone());
    let branch_tree = branch_point(driver, repo, &head)
        .map(|commit| CommitTree::at(driver, repo, commit));
    let committer = committer();
    let scene = CommitScene {
        after,
        head: &head_tree,
        branch_point: branch_tree.as_ref().map(|tree| tree as &dyn DocTree),
        paths,
        tickets: &tickets,
        new_text_words: usize::try_from(settings.new_text_words).unwrap_or(usize::MAX),
        merge,
        committer: &committer,
    };
    let mut world = HostCommitWorld {
        platform: here.join(GOVERNANCE).exists(),
        main,
    };
    Ok(judge_commit(&scene, &groups, links, &mut world))
}

fn finding_sentence(f: &fgos_documentation::doc_checks::Finding) -> String {
    format!("{}:{}: {}: {}", f.path, f.line, f.kind, f.message)
}

fn run(request: &DocCheckRequest) -> Result<Checked, CategorisedRefusal> {
    let work = WorkingTree {
        root: request.root.clone(),
    };
    let git = GitDriver::open_at(&request.root)
        .map_err(|e| git_fault("the repository could not be opened", e.cause))?;
    let repo = git.as_ref().map(|(driver, handle)| (driver, handle));
    let mut outside = HostOutside {
        repo,
        commits: BTreeMap::new(),
    };
    let base_of = |name: Option<&str>| -> Result<Option<Oid>, CategorisedRefusal> {
        let Some((driver, handle)) = repo else {
            return match name {
                Some(name) => Err(validation(format!(
                    "doc check --diff {name}: this project is not a Git repository"
                ))),
                None => Ok(None),
            };
        };
        match driver.resolve_commit_ref(handle, name.unwrap_or("HEAD")) {
            Ok(Some(oid)) => Ok(Some(oid)),
            Ok(None) if name.is_none() => Ok(None),
            Ok(None) => Err(validation(format!(
                "doc check --diff {}: not a commit",
                name.unwrap_or("")
            ))),
            Err(e) => Err(git_fault("the base commit could not be read", e.cause)),
        }
    };
    let internal = |e: String| CategorisedRefusal::unexpected(format!("doc check: {e}"));
    // Which tree is judged, and whether the scope is a commit's changes.
    let mut staged: Option<StagedTree<'_>> = None;
    let mut reads_a_commit = false;
    let (paths, base): (Vec<String>, Option<Oid>) = match &request.scope {
        Scope::All => {
            let report = check_documents(&work, None, &mut outside).map_err(internal)?;
            return Ok(Checked {
                report,
                commit: None,
            });
        }
        Scope::Paths { paths, base } => (paths.clone(), base_of(base.as_deref())?),
        Scope::Changed { base } => {
            let Some((driver, handle)) = repo else {
                return Err(validation("doc check without a scope reads the changes of a Git repository; name paths or use --all"));
            };
            let base = base_of(base.as_deref())?;
            let mut paths = match &base {
                Some(oid) => changed(driver, handle, DiffSides::WorktreeAgainst(oid))?,
                None => Vec::new(),
            };
            paths.extend(untracked(driver, handle)?);
            paths.retain(|p| in_documentation_scope(p));
            reads_a_commit = true;
            (paths, base)
        }
        Scope::Staged => {
            let Some((driver, handle)) = repo else {
                return Err(validation(
                    "doc check --staged reads the index of a Git repository",
                ));
            };
            let base = base_of(None)?;
            let mut paths = match &base {
                Some(oid) => changed(driver, handle, DiffSides::IndexAgainst(oid))?,
                None => Vec::new(),
            };
            paths.retain(|p| in_documentation_scope(p));
            staged = Some(StagedTree::read(driver, handle, &work, &paths)?);
            reads_a_commit = true;
            (paths, base)
        }
    };
    let tree: &dyn DocTree = match &staged {
        Some(index) => index,
        None => &work,
    };
    let report = match (repo, &base) {
        (Some((driver, handle)), Some(commit)) => {
            let before = CommitTree::new(driver, handle, commit.clone(), &work);
            check_scoped(tree, &before, &paths, &mut outside)
        }
        _ => check_documents(tree, Some(&paths), &mut outside),
    }
    .map_err(internal)?;
    let commit = match (repo, base) {
        (Some((driver, handle)), Some(head)) if reads_a_commit => {
            let links: Vec<String> = report.findings.iter().map(finding_sentence).collect();
            let merge = staged.is_some() && handle.git_dir().join("MERGE_HEAD").exists();
            Some(judge_moment(
                &request.root,
                driver,
                handle,
                head,
                tree,
                &paths,
                &links,
                merge,
            )?)
        }
        _ => None,
    };
    Ok(Checked { report, commit })
}

fn text_of(checked: &Checked) -> String {
    let report = &checked.report;
    let counts = &report.counts;
    // The refusal of the commit moment stands alone at the head: an agent reads the first lines.
    let mut text = checked
        .commit
        .as_ref()
        .and_then(refusal_message)
        .map(|message| format!("{message}\n"))
        .unwrap_or_default();
    let _ = write!(
        text,
        "doc check: {} documents, {} local links, {} metadata-exempt, {} finding(s), {} old",
        counts.files, counts.links, counts.metadata_exempt, counts.findings, counts.old
    );
    for w in &report.warnings {
        let _ = write!(
            text,
            "\nwarning: {}:{}: {}: {}",
            w.path, w.line, w.kind, w.message
        );
    }
    for f in &report.findings {
        let _ = write!(text, "\n{}", finding_sentence(f));
    }
    for f in &report.old {
        let _ = write!(
            text,
            "\nold (not counted): {}:{}: {}: {}",
            f.path, f.line, f.kind, f.message
        );
    }
    if let Some(commit) = &checked.commit {
        let _ = write!(text, "\ncommit moment ({}):", commit.committer);
        for finding in commit.recorded() {
            let _ = write!(text, "\nrecorded, not refused: {finding}");
        }
        for skipped in &commit.skipped {
            let _ = write!(text, "\nnot run, {}: {}", skipped.name, skipped.reason);
        }
    }
    text
}

fn answer(request: &DocCheckRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let budget = Budget::new(BUDGET);
    let checked = run(request)?;
    let mut data = serde_json::to_value(&checked.report)
        .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
    if let Some(commit) = &checked.commit {
        data["commit"] = serde_json::to_value(commit)
            .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
    }
    data["budget"] = serde_json::json!({
        "limitMs": budget.limit().as_millis() as u64,
        "usedMs": budget.elapsed().as_millis() as u64,
    });
    let refused = !checked.report.findings.is_empty()
        || checked.commit.as_ref().is_some_and(|commit| !commit.passed);
    Ok(VerbAnswer {
        text: (!request.json).then(|| text_of(&checked)),
        data,
        exit: i32::from(refused),
    })
}

/// The provider of `doc.check`.
pub struct DocCheckProvider {
    descriptor: ProviderDescriptor,
}

impl DocCheckProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl OperationProvider for DocCheckProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let request = request
                .input
                .downcast_ref::<DocCheckRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not DocCheckRequest".into())
                })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(request) {
                Ok(verb_answer) => ProviderOutcome::completed(contract, Box::new(verb_answer)),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

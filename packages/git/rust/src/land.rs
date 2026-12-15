//! Land transaction. The consumer owns verification and business settlement.
use crate::{
    driver::Policy,
    refs::Authority,
    scoped_commit::{checkout_resources, is_store_path, paths, require_no_native_state},
    wal::{self, Begin, Intent, OperationKind, Outcome, Phase, Tip, Wal},
    *,
};
use fgos_holder_lock::{BorrowedHandle, LockScope, Wait};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

/// The Cargo target every land and release check command builds into, under the main checkout: it outlives each
/// candidate or check checkout.
pub const LAND_CARGO_TARGET: &str = ".fgos/runtime/land/cargo-target";

/// The 43-byte signature every cargo target directory carries in `CACHEDIR.TAG`.
pub const CACHEDIR_TAG_SIGNATURE: &str = "Signature: 8a477f597d28d172789f06886806bc55";

/// Writes `CACHEDIR.TAG` into `dir` when the name is free, so `cargo clean --target-dir` accepts the directory.
/// An existing name (a regular file, or a symlink even if dangling) is left alone and is not an error: the file is
/// created exclusively, so nothing is overwritten or followed.
pub fn write_cachedir_tag(dir: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join("CACHEDIR.TAG"))
    {
        Ok(mut file) => file.write_all(CACHEDIR_TAG_SIGNATURE.as_bytes()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// The Cargo target a confined write seat and the unit worktrees it builds share, under the main checkout. The land
/// target stays separate so a seat never writes where a land builds.
pub const SEAT_CARGO_TARGET: &str = ".fgos/runtime/seat/cargo-target";

/// Take lock `name`; a holder still there after `wait_ms` (Held or Timeout) is `busy_code`
/// (Busy, retryable), any other lock error stays a refusal.
fn acquire_or_busy(
    scope: &mut LockScope,
    name: &str,
    params: &BTreeMap<String, String>,
    wait_ms: u64,
    busy_code: &str,
) -> Result<()> {
    match scope.acquire(name, params, Wait::Ms(wait_ms)) {
        Ok(_) => Ok(()),
        Err(error @ fgos_holder_lock::ScopeError::Acquire { .. })
            if matches!(
                &error,
                fgos_holder_lock::ScopeError::Acquire { acquire, .. } if matches!(**acquire,
                fgos_holder_lock::Acquire::Held { .. } | fgos_holder_lock::Acquire::Timeout { .. })
            ) =>
        {
            Err(busy(busy_code).with_diagnostic(error))
        }
        Err(other) => Err(failure(other)),
    }
}

/// The one refusal for a dirty main-checkout path the land would write.
fn dirty_overlap(path: &str) -> OperationError {
    failure("main-checkout-dirty-overlap")
        .with_diagnostic(format!("dirty path {path} is written by the land"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LandRequest {
    pub source: String,
    /// Omitted target pins the destination under slot 20. Persisted intents always contain an OID.
    #[serde(default)]
    pub target: String,
    pub destination: String,
    pub message: String,
    #[serde(default)]
    pub squash: bool,
    /// Extra paths counted as dirty-main-checkout scope on top of the commit diff; absent and empty both mean the commit diff alone.
    pub footprint: Option<Vec<String>>,
    pub subtree: Option<String>,
    #[serde(default)]
    pub files: Vec<LandFile>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LandFile {
    pub path: String,
    pub bytes: Option<Vec<u8>>,
}
/// Consumer-declared paths are literal, relative and outside `.git`; `kind`
/// names the refusal (`invalid-land-file`, `invalid-sync-file`).
pub(crate) fn validate_declared_files(files: &[LandFile], kind: &str) -> Result<()> {
    if files.iter().all(|f| declared_path_valid(&f.path)) {
        Ok(())
    } else {
        Err(failure(format!("invalid-{kind}-file")))
    }
}
pub(crate) fn declared_path_valid(raw: &str) -> bool {
    let path = std::path::Path::new(raw);
    !raw.is_empty()
        && !path.is_absolute()
        && path
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        && !raw.split('/').any(|s| s == ".git")
}
impl GitDriver {
    /// The intent form of declared files: each path with the blob OID of its
    /// bytes, hashed without writing the object. Land and Sync record only this.
    pub(crate) fn intent_files(
        &self,
        repo: &RepoHandle,
        files: &[LandFile],
    ) -> Result<Vec<wal::IntentFile>> {
        files
            .iter()
            .map(|f| Ok(wal::IntentFile::Blob(self.declared_blob(repo, f)?)))
            .collect()
    }
    /// Recorded declared files as path and blob OID, whichever shape wrote them.
    pub(crate) fn declared_blobs(
        &self,
        repo: &RepoHandle,
        files: &[wal::IntentFile],
    ) -> Result<Vec<wal::DeclaredBlob>> {
        files
            .iter()
            .map(|file| match file {
                wal::IntentFile::Blob(b) => Ok(b.clone()),
                wal::IntentFile::Bytes(f) => self.declared_blob(repo, f),
            })
            .collect()
    }
    fn declared_blob(&self, repo: &RepoHandle, file: &LandFile) -> Result<wal::DeclaredBlob> {
        let blob = match &file.bytes {
            Some(bytes) => Some(
                self.hash_object(repo, ObjectType::Blob, bytes)?
                    .as_str()
                    .into(),
            ),
            None => None,
        };
        Ok(wal::DeclaredBlob {
            path: file.path.clone(),
            blob,
        })
    }
}
/// Write one declared file's literal bytes under `root`, or remove it when it
/// declares an absence. Git never interprets them. Symlink ancestors and
/// targets are refused rather than written through.
pub(crate) fn check_declared_file(
    root: &std::path::Path,
    file: &LandFile,
    kind: &str,
) -> Result<()> {
    let mut at = root.to_path_buf();
    for part in std::path::Path::new(&file.path).components() {
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(failure(format!("{kind}-file-symlink")));
        }
    }
    Ok(())
}
pub(crate) fn write_declared_file(
    root: &std::path::Path,
    file: &LandFile,
    kind: &str,
) -> Result<()> {
    check_declared_file(root, file, kind)?;
    let full = root.join(&file.path);
    if let Some(bytes) = &file.bytes {
        if let Some(p) = full.parent() {
            std::fs::create_dir_all(p).map_err(failure)?;
        }
        std::fs::write(full, bytes).map_err(failure)
    } else {
        match std::fs::remove_file(full) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(failure(e)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LandEvidence {
    pub source: String,
    pub target: String,
    pub candidate: String,
    pub tree_digest: String,
    /// Opaque consumer evidence identifier/digest. Git never interprets this as test success.
    pub evidence_digest: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LandCandidate {
    pub worktree: PathBuf,
    pub source: String,
    pub target: String,
    pub candidate: String,
    pub tree: String,
    pub tree_digest: String,
}
/// Keeping this value alive keeps the target's rank-20 slot, but never 40/50.
/// Dropping it releases only authority; candidate and WAL remain recovery evidence.
pub struct LandSession {
    slot: LockScope<'static>,
    /// When this session took the merge slot; `None` for a replayed session, which holds none.
    slot_taken: Option<std::time::Instant>,
    candidate: Option<LandCandidate>,
    receipt: Option<Receipt>,
    request: LandRequest,
    id: String,
}
impl LandSession {
    pub fn candidate(&self) -> Option<&LandCandidate> {
        self.candidate.as_ref()
    }
    pub fn receipt(&self) -> Option<&Receipt> {
        self.receipt.as_ref()
    }
    /// The instant the merge slot was taken, before the candidate was built under it.
    pub fn slot_taken(&self) -> Option<std::time::Instant> {
        self.slot_taken
    }
}
/// The candidate of `GitDriver::gate_candidate`: a merge of the source onto the target built
/// without the merge slot, for a consumer to run its gates on. Dropping it removes the worktree
/// and its directory; it names no WAL chain and can publish nothing.
pub struct GateCandidate<'d> {
    driver: &'d GitDriver,
    repo: RepoHandle,
    path: PathBuf,
    writer: String,
    id: String,
    /// The process record of the writer that built it, which `free_dead_gate_candidates` judges.
    owner: PathBuf,
    squash: bool,
    message: String,
    pub worktree: PathBuf,
    pub source: String,
    pub target: String,
    pub candidate: String,
    pub tree: String,
}
impl GateCandidate<'_> {
    /// Writes each declared file (a `None` body deletes) into this candidate's worktree,
    /// stages it, and rewrites the candidate tree and commit in place without creating a new
    /// worktree, touching the owner record, or recording a WAL chain.
    pub fn apply_files(&mut self, files: &[LandFile]) -> Result<()> {
        validate_declared_files(files, "land")?;
        for file in files {
            check_declared_file(&self.worktree, file, "land")?;
        }
        let admin = crate::refs::acquire_worktree_admin(
            &self.repo,
            vec![],
            fgos_holder_lock::Wait::Ms(5000),
        )?;
        let candidate_repo = match self
            .driver
            .resolve_repo(&self.worktree, self.repo.trusted_main_root())?
        {
            ResolveRepo::Repository(r) => self.driver.checkout_repository(&r)?,
            _ => return Err(recovery("land-candidate-missing")),
        };
        let applied = self.driver.commit_candidate_files(
            &candidate_repo,
            &admin,
            &self.worktree,
            CandidateCommitSpec {
                target: &self.target,
                source: &self.source,
                squash: self.squash,
                message: &self.message,
                expected_head: &self.candidate,
                files,
            },
            &wal::OsFileSystem,
        );
        let (tree, candidate) = match applied {
            Ok(v) => v,
            Err(e) => {
                // All-or-nothing: put worktree, index and HEAD back on the last candidate.
                let _ = self.driver.land_text(
                    &candidate_repo,
                    &admin,
                    &["reset", "--hard", "-q", &self.candidate],
                    &[],
                );
                for file in files {
                    let spec = format!("HEAD:{}", file.path);
                    let tracked = self.driver.land_call(
                        &candidate_repo,
                        &admin,
                        &["cat-file", "-e", &spec],
                        &[],
                    );
                    if tracked.is_ok_and(|o| !o.success) {
                        let _ = std::fs::remove_file(self.worktree.join(&file.path));
                    }
                }
                return Err(e);
            }
        };
        self.candidate = candidate;
        self.tree = tree;
        Ok(())
    }
}
impl Drop for GateCandidate<'_> {
    fn drop(&mut self) {
        // Best effort: a refusal leaves the registered worktree, and its owner record, for
        // `free_dead_gate_candidates` to remove once this process is gone.
        if self.driver.discard_gate_candidate(self).is_ok() {
            let _ = std::fs::remove_file(&self.owner);
        }
    }
}
/// Where the owner record of the gate candidate in `directory` lives: beside the Git operation
/// records, never inside the candidate checkout, so it cannot dirty the worktree.
fn gate_owner_path(repo: &RepoHandle, directory: &str) -> PathBuf {
    owner_dir(repo).join(format!("{directory}.json"))
}
fn owner_dir(repo: &RepoHandle) -> PathBuf {
    repo.common_dir().join("fgos/git/gate-owners")
}
/// Record who builds the gate candidate `name`, and the tip a sweep rewinds it to. A missing process
/// identity or an unwritable record is a failure: without it no sweep could ever prove the builder gone.
fn write_gate_owner(owner: &std::path::Path, name: &str, target: &str) -> Result<()> {
    let tuple =
        fgos_process::facts::self_identity().ok_or_else(|| failure("gate-owner-unrecorded"))?;
    let dir = owner
        .parent()
        .ok_or_else(|| failure("gate-owner-unrecorded"))?;
    let mut record = tuple.to_record().to_json();
    record["gateTarget"] = target.into();
    let bytes = serde_json::to_vec(&record).map_err(failure)?;
    std::fs::create_dir_all(dir).map_err(failure)?;
    fgos_durable_file::replace_durably(dir, &format!("{name}.json"), &bytes).map_err(failure)?;
    Ok(())
}
/// Gate candidates `free_dead_gate_candidates` freed, and the ones it kept with the cause.
#[derive(Debug, Default)]
pub struct GateCandidatesFreed {
    pub freed: Vec<String>,
    pub kept: Vec<(String, String)>,
}
/// A target's rank-20 merge slot held outside a Land, by a write that moves the same branch
/// (a main-checkout commit and its push). While it lives no Land of that target can prepare,
/// and it lends the slot to the lower-ranked doors it calls (ScopedCommit, catch-up, Remote).
pub struct MergeSlot {
    slot: LockScope<'static>,
}
impl MergeSlot {
    pub fn lend(&self) -> Result<Vec<BorrowedHandle<'_>>> {
        held(&self.slot)
    }
}
fn params(repo: &RepoHandle) -> BTreeMap<String, String> {
    BTreeMap::from([(
        "fgosDir".into(),
        repo.trusted_main_root()
            .join(".fgos")
            .to_string_lossy()
            .into(),
    )])
}
/// The one builder of a destination's merge-slot params: the fgos dir plus the slot key.
fn merge_slot_params(repo: &RepoHandle, destination: &str) -> BTreeMap<String, String> {
    let mut p = params(repo);
    p.insert("ref".into(), slot_key(destination));
    p
}
fn slot_key(reference: &str) -> String {
    // Same encodeURIComponent key as the existing repo-locks door.
    reference
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn lend_all<'a>(held: &'a [BorrowedHandle<'_>]) -> Result<Vec<BorrowedHandle<'a>>> {
    held.iter()
        .map(|h| BorrowedHandle::new(h.as_ref()).map_err(failure))
        .collect()
}
fn held<'a>(scope: &'a LockScope<'_>) -> Result<Vec<BorrowedHandle<'a>>> {
    held_named(scope, "merge-slot")
}
/// The one lock a candidate builder lends to the worktree doors: the slot under a Land, the
/// worktree-admin hold under an unslotted gate candidate.
fn held_named<'a>(scope: &'a LockScope<'_>, name: &str) -> Result<Vec<BorrowedHandle<'a>>> {
    Ok(vec![BorrowedHandle::new(
        scope
            .handle(name)
            .ok_or_else(|| failure("land-slot-required"))?,
    )
    .map_err(failure)?])
}
/// The request checks Land and an unslotted gate candidate share; returns the parsed destination
/// and source.
fn validate_land_request(
    repo: &RepoHandle,
    req: &LandRequest,
    writer: &str,
    id: &str,
) -> Result<(RefName, Oid)> {
    if !wal::valid_id(id)
        || writer.is_empty()
        || req.message.is_empty()
        || req.message.contains('\0')
    {
        return Err(failure("invalid-land-request"));
    }
    let destination = RefName::parse(&req.destination).map_err(failure)?;
    if !req.destination.starts_with("refs/heads/")
        || repo.work_tree.as_deref() != Some(repo.trusted_main_root())
    {
        return Err(failure("land-main-handle-required"));
    }
    let source = Oid::parse(&req.source, repo.object_format()).map_err(failure)?;
    if !req.target.is_empty() {
        let target = Oid::parse(&req.target, repo.object_format()).map_err(failure)?;
        if source == target {
            return Err(failure("land-identical-tips"));
        }
    }
    if let Some(p) = &req.subtree {
        crate::fgos_scope_literal(p)?;
    }
    if let Some(p) = &req.footprint {
        fgos_write_scope::canonicalize_all(p).map_err(failure)?;
    }
    validate_declared_files(&req.files, "land")?;
    Ok((destination, source))
}
/// Parameters for writing declared files and committing a candidate tree onto `expected_head`.
struct CandidateCommitSpec<'a> {
    target: &'a str,
    source: &'a str,
    squash: bool,
    message: &'a str,
    expected_head: &'a str,
    files: &'a [LandFile],
}
/// A built candidate: the merged tree and commit, checked out in its detached worktree.
struct BuiltCandidate {
    repo: RepoHandle,
    tree: String,
    candidate: String,
}
impl GitDriver {
    fn land_call(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        args: &[&str],
        input: &[u8],
    ) -> Result<crate::driver::Output> {
        scope.validate().map_err(failure)?;
        let h = scope
            .handle("main-checkout")
            .or_else(|| scope.handle("worktree-admin"))
            .or_else(|| scope.handle("merge-slot"))
            .ok_or_else(|| failure("land-authority-required"))?;
        self.checkout_call_borrowed(repo, h, args, input, false)
    }
    /// A tracked file rewritten with the same bytes is stat-dirty and makes read-tree refuse
    /// "Entry not uptodate"; refresh the index first. A refresh that only reports genuinely
    /// modified entries must not abort: read-tree then decides.
    fn refresh_index(&self, repo: &RepoHandle, scope: &LockScope<'_>) -> Result<()> {
        self.land_call(
            repo,
            scope,
            &durable_args(&["update-index", "--refresh"]),
            &[],
        )
        .map(|_| ())
    }
    fn land_text(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        args: &[&str],
        input: &[u8],
    ) -> Result<String> {
        let out = self.land_call(repo, scope, args, input)?;
        if !out.success {
            return Err(out.error("land-git-failed"));
        }
        Ok(String::from_utf8(out.stdout)
            .map_err(failure)?
            .trim_end_matches('\n')
            .into())
    }
    fn land_target_checkout(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        destination: &RefName,
    ) -> Result<bool> {
        let mut main = false;
        for (fact, checkout) in self.checkouts(repo)? {
            if crate::refs::branch_in_use(&fact, checkout.as_ref(), destination)? {
                let r = checkout
                    .as_ref()
                    .ok_or_else(|| failure("foreign-target-checkout"))?;
                if r.work_tree.as_deref() != Some(repo.trusted_main_root())
                    || fact.branch.as_ref() != Some(destination)
                {
                    return Err(failure("foreign-target-checkout"));
                }
                main = true;
            }
        }
        if main {
            self.land_native_state(repo, scope)?;
        }
        Ok(main)
    }
    fn land_native_state(&self, repo: &RepoHandle, scope: &LockScope<'_>) -> Result<()> {
        require_no_native_state(repo.git_dir(), &[], |_| {
            failure("foreign-main-checkout-state")
        })?;
        let out = self.land_text(repo, scope, &["ls-files", "--unmerged", "-z"], &[])?;
        if !out.is_empty() {
            return Err(failure("foreign-main-checkout-state"));
        }
        Ok(())
    }
    /// The first dirty main-checkout path that overlaps any path in `paths`, ignoring untracked
    /// `.fgos/` store bytes. Read-only: takes no merge slot and writes nothing.
    pub fn main_checkout_overlap(
        &self,
        repo: &RepoHandle,
        paths: &[String],
        footprint: Option<&[String]>,
        subtree: Option<&str>,
    ) -> Result<Option<String>> {
        Ok(self.main_checkout_scan(repo, paths, footprint, subtree)?.1)
    }
    /// One status pass over the resolved main checkout: (any dirty path, first overlap).
    fn main_checkout_scan(
        &self,
        repo: &RepoHandle,
        paths: &[String],
        footprint: Option<&[String]>,
        subtree: Option<&str>,
    ) -> Result<(bool, Option<String>)> {
        let owned;
        let main = if repo.work_tree.as_deref() == Some(repo.trusted_main_root()) {
            repo
        } else {
            match self.resolve_repo(repo.trusted_main_root(), repo.trusted_main_root())? {
                ResolveRepo::Repository(r) => {
                    owned = self.checkout_repository(&r)?;
                    &owned
                }
                _ => return Err(failure("main-checkout-unresolved")),
            }
        };
        self.preflight(main)?;
        self.scan_main_checkout_dirty(main, paths, footprint, subtree)
    }
    fn scan_main_checkout_dirty(
        &self,
        repo: &RepoHandle,
        own: &[String],
        footprint: Option<&[String]>,
        subtree: Option<&str>,
    ) -> Result<(bool, Option<String>)> {
        let matcher =
            fgos_write_scope::canonicalize_all(footprint.unwrap_or(&[])).map_err(failure)?;
        let mut cursor = None;
        let mut dirty = false;
        loop {
            let page = self.status(
                repo,
                Untracked::All,
                Submodules::Configured,
                Ignored::Excluded,
                cursor,
                4096,
            )?;
            for entry in page.entries {
                let p = fgos_write_scope::path_text(&entry.path).map_err(failure)?;
                if entry.untracked && is_store_path(p) {
                    continue;
                }
                dirty = true;
                if subtree.is_some_and(|s| p != s && !p.starts_with(&format!("{s}/"))) {
                    continue;
                }
                if own.iter().any(|s| fgos_write_scope::overlaps(s, p))
                    || fgos_write_scope::matches(p.as_bytes(), &matcher).map_err(failure)?
                {
                    return Ok((true, Some(p.to_string())));
                }
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        Ok((dirty, None))
    }
    /// Refuses only a dirty main-checkout path the land would write: a path that
    /// differs between the target tip and the candidate, or one in the declared
    /// footprint. Every other dirty path stays untouched through the two-tree
    /// `read-tree -m -u`. Land and catch-up share this one rule.
    ///
    /// Store paths are skipped only while they are untracked bytes. A tracked
    /// `.fgos/` file its move changes is a path like any other: judging it here is
    /// what turns `read-tree -m -u`'s "Entry not uptodate" — refused only after the
    /// ref already moved — into a refusal before the compare-and-swap.
    fn land_gate(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        req: &LandRequest,
        candidate: &str,
    ) -> Result<(bool, bool)> {
        let out = self.land_call(
            repo,
            scope,
            &[
                "diff",
                "--name-only",
                "--no-renames",
                "--no-relative",
                "-z",
                &req.target,
                candidate,
            ],
            &[],
        )?;
        if !out.success {
            return Err(out.error("land-diff-failed"));
        }
        let own = paths(&out.stdout)?;
        let (dirty, overlap) =
            self.main_checkout_scan(repo, &own, req.footprint.as_deref(), req.subtree.as_deref())?;
        if let Some(path) = overlap {
            return Err(dirty_overlap(&path));
        }
        let mut store_collision = false;
        for p in self.ignored_checkout_collisions(repo, &req.target, candidate)? {
            let path = fgos_write_scope::path_text(&p).map_err(failure)?;
            if is_store_path(path) {
                store_collision = true;
            } else {
                return Err(dirty_overlap(path));
            }
        }
        Ok((dirty, store_collision))
    }
    /// `filesystem` is the seam of the WAL and of every Land effect boundary.
    /// `wait_ms` bounds only resource acquisition; candidate construction and
    /// publication are never retried.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_land<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held_locks: Vec<BorrowedHandle<'_>>,
        req: &LandRequest,
        writer: &str,
        id: &str,
        filesystem: &F,
        wait_ms: u64,
    ) -> Result<LandSession> {
        let caller = LockScope::seeded(held_locks).map_err(failure)?;
        if caller
            .holding()
            .map_err(failure)?
            .iter()
            .any(|h| h.rank > 20)
        {
            return Err(failure("lock-order-violation"));
        }
        if caller.handle("merge-slot").is_some() {
            return Err(failure("land-slot-already-held"));
        }
        caller.assert_can_acquire("merge-slot").map_err(failure)?;
        let (destination, source) = validate_land_request(repo, req, writer, id)?;
        let slot = LockScope::seeded(vec![]).map_err(failure)?;
        let p = merge_slot_params(repo, &req.destination);
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let wal = Wal::open_with(repo, filesystem)?;
        let request_digest = wal::canonical_digest(&(req, writer))?;
        let mut session = LandSession {
            slot,
            slot_taken: None,
            candidate: None,
            receipt: None,
            request: req.clone(),
            id: id.into(),
        };
        if let Some(compact) = wal.compacted(id)? {
            if compact.request != request_digest {
                return Err(failure("operation-id-reused"));
            }
            let intent = compact_land_intent(&wal, &compact, repo, writer)?;
            session.receipt = Some(land_outcome_receipt(
                id,
                &intent,
                &compact.outcome()?,
                repo,
            )?);
            session.slot = LockScope::seeded(vec![]).map_err(failure)?;
            replay_land_receipt(session.receipt.as_ref().unwrap())?;
            return Ok(session);
        }
        if wal.known_id(id)? {
            let chain = wal.inspect(id)?;
            let OperationKind::Land(payload) = &chain.intent().kind else {
                return Err(failure("operation-id-reused"));
            };
            if chain.intent().request_digest != request_digest
                || chain.intent().writer_identity != writer
            {
                return Err(failure("operation-id-reused"));
            }
            session.candidate = Some(payload.candidate.clone());
            session.receipt = Some(land_receipt(&chain, repo)?);
            session.slot = LockScope::seeded(vec![]).map_err(failure)?;
            replay_land_receipt(session.receipt.as_ref().unwrap())?;
            return Ok(session);
        }
        acquire_or_busy(
            &mut session.slot,
            "merge-slot",
            &p,
            wait_ms,
            "merge-slot-busy",
        )?;
        session.slot_taken = Some(std::time::Instant::now());
        let observed = crate::refs::direct(self, repo, &destination)?;
        let mut pinned_request = req.clone();
        if pinned_request.target.is_empty() {
            pinned_request.target = match &observed {
                ExpectedTip::Oid(oid) => oid.as_str().into(),
                ExpectedTip::Absent => return Err(failure("land-target-absent")),
            };
        }
        let req = &pinned_request;
        session.request = req.clone();
        let target = Oid::parse(&req.target, repo.object_format()).map_err(failure)?;
        if source == target {
            return Err(failure("land-identical-tips"));
        }
        if observed != ExpectedTip::Oid(target.clone()) {
            // The slot was held for this long: the caller counts a hold that ended in a lost race too.
            let held_ms = session.slot_taken.map_or(0, |taken| {
                u64::try_from(taken.elapsed().as_millis()).unwrap_or(u64::MAX)
            });
            let mut error = stale("land-target-changed");
            error.detail = Some(Box::new(serde_json::json!({ "slotHeldMs": held_ms })));
            return Err(error);
        }
        self.require_mergeable_tips(repo, &session.slot, req)?;
        let land_binding =
            wal::canonical_digest(&(wal.repository_identity(), "land", &req.destination))?;
        // The live destination slot proves no previous session can still publish.
        // Close only this authority's pre-attempt chains; candidate evidence remains.
        for prior in wal.active(crate::wal::WAL_SCAN_BOUND)? {
            if prior.last().operation_id != id
                && prior.intent().authority_binding == land_binding
                && matches!(&prior.intent().kind, OperationKind::Land(p) if p.request.destination == req.destination)
                && matches!(
                    *prior.last_state(),
                    Phase::Intent(_) | Phase::Prepared | Phase::LandVerified { .. }
                )
            {
                // Another writer's chain is closed only when the process judge finds its writer dead
                // (the one proof `recover` uses for a writer Identity does not know). A writer the
                // judge finds alive released the slot (the door drops its session before it settles
                // an abandoned attempt): its chain is its own to close, so the holder leaves it open
                // and goes on. A writer nobody can judge keeps the refusal.
                if prior.intent().writer_identity != writer {
                    let chain_id = &prior.last().operation_id;
                    let dead = crate::incidents::writer_proven_dead(
                        repo.common_dir(),
                        chain_id,
                        &prior.intent().writer_identity,
                        &|_| false,
                    );
                    if !dead && crate::wal::writer_process_live(repo.common_dir(), chain_id) {
                        continue;
                    }
                    if !dead {
                        return Err(recovery("land-abandoned-writer-mismatch"));
                    }
                }
                session.slot.validate().map_err(failure)?;
                wal.append(&prior, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
            }
        }
        let slot_held = held(&session.slot)?;
        crate::refs::admission_land(
            &crate::refs::Settle {
                driver: self,
                repo,
                held: &slot_held,
                writer,
            },
            &wal,
            id,
            std::slice::from_ref(&req.destination),
            &land_binding,
        )?;
        drop(slot_held);
        if self.land_target_checkout(repo, &session.slot, &destination)? {
            self.land_gate(repo, &session.slot, req, &req.source)?;
        }
        let parent = repo
            .trusted_main_root()
            .join(".fgos/runtime/git-candidates");
        std::fs::create_dir_all(&parent).map_err(failure)?;
        let candidate_operation = format!("lc-{}", wal::canonical_digest(&("land-candidate", id))?);
        let worktree = self.create_detached_worktree(
            repo,
            held(&session.slot)?,
            &parent,
            id,
            &target,
            writer,
            &candidate_operation,
        )?;
        let candidate_path = worktree.path.clone();
        let began = std::cell::Cell::new(false);
        let prepared = (|| -> Result<()> {
            let BuiltCandidate {
                repo: candidate_repo,
                tree,
                candidate,
            } = self.build_candidate(
                repo,
                &session.slot,
                "merge-slot",
                &worktree.path,
                req,
                filesystem,
            )?;
            let view = LandCandidate {
                worktree: worktree.path,
                source: req.source.clone(),
                target: req.target.clone(),
                candidate,
                tree_digest: wal::canonical_digest(&tree)?,
                tree,
            };
            let mut resources = vec![req.destination.clone()];
            resources.extend(checkout_resources(&candidate_repo)?);
            let slot_held = held(&session.slot)?;
            crate::refs::admission_land(
                &crate::refs::Settle {
                    driver: self,
                    repo,
                    held: &slot_held,
                    writer,
                },
                &wal,
                id,
                &resources,
                &land_binding,
            )?;
            drop(slot_held);
            let kind = OperationKind::Land(Box::new(wal::LandIntent {
                request: wal::LandIntentRequest::of(req, self.intent_files(repo, &req.files)?),
                candidate: view.clone(),
            }));
            let binding =
                wal::canonical_digest(&(wal.repository_identity(), "land", &req.destination))?;
            let intent = Intent::of(
                &wal,
                repo,
                writer,
                (kind, request_digest),
                (resources, binding.clone()),
                (
                    Tip::Oid(req.target.clone()),
                    Tip::Oid(view.candidate.clone()),
                ),
            );
            let authority = Authority {
                scope: &session.slot,
                binding,
            };
            let chain = match wal.begin(id, intent, &authority)? {
                Begin::Created(c) => c,
                _ => return Err(recovery("land-recovery-required")),
            };
            began.set(true);
            filesystem.checkpoint("land-intent").map_err(failure)?;
            let admin = crate::refs::acquire_worktree_admin(
                repo,
                held(&session.slot)?,
                fgos_holder_lock::Wait::Ms(5000),
            )?;
            for (suffix, oid) in [
                ("", &view.candidate),
                ("/source", &req.source),
                ("/target", &req.target),
            ] {
                crate::refs::install_pin(
                    self,
                    repo,
                    admin.handle("worktree-admin").unwrap(),
                    &format!("{id}{suffix}"),
                    &Oid::parse(oid, repo.object_format()).map_err(failure)?,
                )?;
                filesystem
                    .checkpoint(match suffix {
                        "" => "land-pin-candidate",
                        "/source" => "land-pin-source",
                        _ => "land-pin-target",
                    })
                    .map_err(failure)?;
            }
            wal.append(&chain, Phase::Prepared)?;
            drop(admin);
            session.candidate = Some(view);
            Ok(())
        })();
        match prepared {
            Ok(()) => Ok(session),
            Err(mut error) => {
                // The candidate is the door's own scratch: a failed prepare removes it, ignored
                // bytes included, while the merge slot is still held. A refusal here keeps the
                // checkout and says so next to the primary error, which stays first.
                // Before the chain exists nothing names the candidate commit, so the removal's
                // delivery proof needs the checkout back on the target it started from.
                let rewind = (!began.get()).then_some(req.target.as_str());
                let note =
                    match self.remove_failed_candidate(repo, &session, &candidate_path, id, rewind)
                    {
                        Ok(()) => {
                            format!("Land candidate removed from {}\n", candidate_path.display())
                        }
                        Err(e) => format!(
                            "Land candidate retained at {} (worktree operation {}): {}\n",
                            candidate_path.display(),
                            candidate_operation,
                            e.cause
                        ),
                    };
                let mut diagnostics = note.into_bytes();
                diagnostics.extend_from_slice(&error.stderr);
                error.stderr = diagnostics;
                error.stderr.truncate(64 * 1024);
                Err(error)
            }
        }
    }
    /// Both tips exist as commits and the source is not already in the target; `req.target` is pinned.
    fn require_mergeable_tips(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        req: &LandRequest,
    ) -> Result<()> {
        for oid in [&req.source, &req.target] {
            self.land_text(
                repo,
                scope,
                &["cat-file", "-e", &format!("{oid}^{{commit}}")],
                &[],
            )?;
        }
        let ancestor = self.land_call(
            repo,
            scope,
            &["merge-base", "--is-ancestor", &req.source, &req.target],
            &[],
        )?;
        if ancestor.success {
            return Err(failure("land-already-merged"));
        }
        if ancestor.code != Some(1) {
            return Err(ancestor.error("land-ancestry-failed"));
        }
        Ok(())
    }
    /// The one candidate construction of Land and of the unslotted gate candidate: materialize the
    /// target's committed state in the detached worktree at `worktree`, merge the source with
    /// `--no-commit --no-ff`, apply declared `files` to conflicted paths, write the tree and the
    /// candidate commit, and check it out. `scope` holds the lock named `authority` (the slot
    /// under a Land, worktree-admin under a gate candidate).
    fn build_candidate<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        authority: &str,
        worktree: &std::path::Path,
        req: &LandRequest,
        filesystem: &F,
    ) -> Result<BuiltCandidate> {
        let candidate_repo = match self.resolve_repo(worktree, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => self.checkout_repository(&r)?,
            _ => return Err(recovery("land-candidate-missing")),
        };
        // Worker allocation deliberately strips .fgos and marks its tracked
        // entries skip-worktree. A Land candidate is an exact commit checkout:
        // materialize those immutable target bytes before merge/verification.
        self.materialize_committed_state(
            &candidate_repo,
            held_named(scope, authority)?,
            &req.target,
        )
        .map_err(|mut e| {
            if e.cause == "worktree-state-paths-unreadable" {
                e.cause = "land-state-paths-unreadable".into();
            } else if e.cause == "worktree-command-failed" {
                e.cause = "land-git-failed".into();
            }
            e
        })?;
        let merged = self.land_call(
            &candidate_repo,
            scope,
            &["merge", "--no-commit", "--no-ff", "--no-edit", &req.source],
            &[],
        );
        self.refresh_checkout_facts(&candidate_repo)?;
        let merged = merged?;
        if !merged.success {
            let has_merge = candidate_repo.git_dir().join("MERGE_HEAD").exists();
            let unresolved = self.land_call(
                &candidate_repo,
                scope,
                &[
                    "diff",
                    "--name-only",
                    "--no-relative",
                    "--diff-filter=U",
                    "-z",
                ],
                &[],
            )?;
            // Only exact consumer-declared bytes may resolve a conflicted path.
            // Git does not interpret decision rows, event files or either side.
            let covered = has_merge
                && unresolved.success
                && !unresolved.stdout.is_empty()
                && unresolved
                    .stdout
                    .split(|b| *b == 0)
                    .filter(|p| !p.is_empty())
                    .all(|p| req.files.iter().any(|f| f.path.as_bytes() == p));
            if !covered {
                if has_merge {
                    self.land_text(&candidate_repo, scope, &["merge", "--abort"], &[])?;
                }
                return Err(merged.error("land-conflict-aborted"));
            }
        }
        let (tree, candidate) = self.commit_candidate_files(
            &candidate_repo,
            scope,
            worktree,
            CandidateCommitSpec {
                target: &req.target,
                source: &req.source,
                squash: req.squash,
                message: &req.message,
                expected_head: &req.target,
                files: &req.files,
            },
            filesystem,
        )?;
        Ok(BuiltCandidate {
            repo: candidate_repo,
            tree,
            candidate,
        })
    }
    /// Writes and stages `spec.files` into `worktree`, writes the candidate tree and commit, and
    /// moves `HEAD` from `spec.expected_head` to that commit. Shared by `build_candidate` and
    /// `GateCandidate::apply_files`.
    fn commit_candidate_files<F: wal::FileSystem>(
        &self,
        candidate_repo: &RepoHandle,
        scope: &LockScope<'_>,
        worktree: &std::path::Path,
        spec: CandidateCommitSpec<'_>,
        filesystem: &F,
    ) -> Result<(String, String)> {
        // Consumer transformations are literal bytes; no business-state interpretation.
        for file in spec.files {
            write_declared_file(worktree, file, "land")?;
            if file.bytes.is_none() {
                // A declared removal of a path git never tracked has nothing to stage.
                let tracked = self.land_text(
                    candidate_repo,
                    scope,
                    &["--literal-pathspecs", "ls-files", "--", &file.path],
                    &[],
                )?;
                if tracked.trim().is_empty() {
                    continue;
                }
            }
            let input = format!("{}\0", file.path);
            let stage_args: &[&str] = &[
                "--literal-pathspecs",
                "add",
                "-f",
                "-A",
                "--pathspec-from-file=-",
                "--pathspec-file-nul",
            ];
            self.land_text(candidate_repo, scope, stage_args, input.as_bytes())?;
        }
        let tree = self.land_text(candidate_repo, scope, &["write-tree"], &[])?;
        let mut args = vec!["commit-tree", &tree, "-p", spec.target];
        if !spec.squash {
            args.extend(["-p", spec.source]);
        }
        let candidate = self.land_text(candidate_repo, scope, &args, spec.message.as_bytes())?;
        // The merge is still staged here: a failure before the ref moves is a prepare failure
        // whose no-chain path rewinds the checkout to the target.
        filesystem
            .checkpoint("land-before-candidate-ref")
            .map_err(failure)?;
        // Materialize the exact immutable candidate for consumer verification.
        self.land_text(
            candidate_repo,
            scope,
            &[
                "update-ref",
                "--no-deref",
                "HEAD",
                &candidate,
                spec.expected_head,
            ],
            &[],
        )?;
        if candidate_repo.git_dir().join("MERGE_HEAD").exists() {
            self.land_text(candidate_repo, scope, &["merge", "--quit"], &[])?;
        }
        // The candidate commit exists but no chain names it yet: a failure here is a
        // prepare failure that discards the candidate through the no-chain path.
        filesystem
            .checkpoint("land-candidate-committed")
            .map_err(failure)?;
        Ok((tree, candidate))
    }
    /// The candidate a consumer gates on, built without the target's merge slot: the same merge
    /// `prepare_land` builds, in its own detached worktree. It is no Land: it appends nothing to
    /// the WAL, so nothing built here can be pushed or published. The returned value removes its
    /// worktree and directory when dropped.
    pub fn gate_candidate(
        &self,
        repo: &RepoHandle,
        req: &LandRequest,
        writer: &str,
        id: &str,
    ) -> Result<GateCandidate<'_>> {
        validate_land_request(repo, req, writer, id)?;
        let destination = RefName::parse(&req.destination).map_err(failure)?;
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let mut pinned = req.clone();
        if pinned.target.is_empty() {
            pinned.target = match crate::refs::direct(self, repo, &destination)? {
                ExpectedTip::Oid(oid) => oid.as_str().into(),
                ExpectedTip::Absent => return Err(failure("land-target-absent")),
            };
        }
        let req = &pinned;
        let source = Oid::parse(&req.source, repo.object_format()).map_err(failure)?;
        let target = Oid::parse(&req.target, repo.object_format()).map_err(failure)?;
        if source == target {
            return Err(failure("land-identical-tips"));
        }
        let admin =
            crate::refs::acquire_worktree_admin(repo, vec![], fgos_holder_lock::Wait::Ms(5000))?;
        self.require_mergeable_tips(repo, &admin, req)?;
        let parent = repo
            .trusted_main_root()
            .join(".fgos/runtime/git-candidates");
        std::fs::create_dir_all(&parent).map_err(failure)?;
        let directory = format!("gc-{}", wal::canonical_digest(&("gate-candidate", id))?);
        let operation = format!("lg-{}", wal::canonical_digest(&("gate-candidate-op", id))?);
        let worktree = self.create_detached_worktree(
            repo,
            held_named(&admin, "worktree-admin")?,
            &parent,
            &directory,
            &target,
            writer,
            &operation,
        )?;
        // The proof a later sweep needs that this candidate's builder is gone (a crash or a kill
        // never runs the drop). It is written before the long build, so a crash in that window is
        // swept too; a candidate whose record cannot be written is discarded, never left unowned.
        let actual = worktree
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| directory.clone());
        let owner = gate_owner_path(repo, &actual);
        let mut gate = GateCandidate {
            driver: self,
            repo: operation_repo,
            path: worktree.path.clone(),
            writer: writer.into(),
            id: id.into(),
            owner,
            squash: req.squash,
            message: req.message.clone(),
            worktree: worktree.path,
            source: req.source.clone(),
            target: req.target.clone(),
            candidate: String::new(),
            tree: String::new(),
        };
        let built = write_gate_owner(&gate.owner, &actual, &req.target).and_then(|()| {
            self.build_candidate(
                &gate.repo,
                &admin,
                "worktree-admin",
                &gate.worktree,
                req,
                &wal::OsFileSystem,
            )
        });
        // The admin lock goes before `gate` can drop: its discard takes that lock itself.
        drop(admin);
        // A failed build drops `gate` here, which removes the worktree it created.
        let built = built?;
        gate.candidate = built.candidate;
        gate.tree = built.tree;
        Ok(gate)
    }
    /// Rewind a gate candidate's checkout to its target and remove the worktree, ignored bytes
    /// included. Runs under worktree-admin only: no merge slot is needed to discard scratch.
    fn discard_gate_candidate(&self, gate: &GateCandidate<'_>) -> Result<()> {
        self.discard_gate_checkout(&gate.repo, &gate.path, &gate.target, &gate.writer, &gate.id)
    }
    /// The one discard of a gate candidate checkout, by the drop of its holder and by the sweep of a
    /// dead holder's. Git runs through the driver (its environment never selects another repository):
    /// the checkout goes back to `rewind_to`, what a gate left untracked is cleaned (the removal refuses
    /// a checkout holding untracked, unignored files; ignored bytes it discards itself), and the
    /// registered worktree is removed. Only a linked worktree of this repository is ever touched.
    fn discard_gate_checkout(
        &self,
        repo: &RepoHandle,
        path: &std::path::Path,
        rewind_to: &str,
        writer: &str,
        id: &str,
    ) -> Result<()> {
        let admin =
            crate::refs::acquire_worktree_admin(repo, vec![], fgos_holder_lock::Wait::Ms(5000))?;
        let checkout = match self.resolve_repo(path, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => self.checkout_repository(&r)?,
            _ => return Err(recovery("land-candidate-missing")),
        };
        if path == repo.trusted_main_root()
            || checkout.work_tree.as_deref() != Some(path)
            || checkout.common_dir() != repo.common_dir()
            || checkout.git_dir() == repo.common_dir()
            || !path.starts_with(
                repo.trusted_main_root()
                    .join(".fgos/runtime/git-candidates"),
            )
        {
            return Err(failure("worktree-identity-refused"));
        }
        // A tip is hex: a recorded value that parses as nothing else is never handed to Git as an option.
        let rewind = Oid::parse(rewind_to, repo.object_format()).map_err(failure)?;
        self.land_text(
            &checkout,
            &admin,
            &["reset", "-q", "--hard", rewind.as_str(), "--"],
            &[],
        )?;
        self.land_text(&checkout, &admin, &["clean", "-ffdq"], &[])?;
        let handle = self.worktree_handle(repo, path)?;
        let proof = WorktreeDelivery {
            expected_tip: handle.tip.clone(),
            delivered_to: handle.tip.clone(),
            evidence_digest: wal::canonical_digest(&(id, "land-gate-discarded"))?,
        };
        let removal_id = format!(
            "lr-{}",
            wal::canonical_digest(&("land-gate-discarded", id))?
        );
        let removed = self.remove_land_candidate(
            repo,
            held_named(&admin, "worktree-admin")?,
            path,
            &proof,
            writer,
            &removal_id,
            None,
            IgnoredBytes::Discard,
        );
        removed.map(|_| ())
    }
    /// Remove the gate candidates whose builder is proven gone: a crash or a kill during a gate never
    /// runs the drop, and a gate candidate has no recorded operation for `recover` to see. The proof is
    /// the process record the builder left (the same process-facts judge a pending chain's writer is
    /// held to); a candidate with a live builder, an unreadable record or no record is left alone.
    /// Nothing here needs the merge slot.
    pub fn free_dead_gate_candidates(
        &self,
        repo: &RepoHandle,
        writer: &str,
    ) -> Result<GateCandidatesFreed> {
        let mut out = GateCandidatesFreed::default();
        let parent = repo
            .trusted_main_root()
            .join(".fgos/runtime/git-candidates");
        let entries = match std::fs::read_dir(&parent) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
            Err(e) => return Err(failure(e)),
        };
        let mut names = Vec::new();
        for entry in entries {
            // A candidate dropped while this sweep lists the directory is gone, not a failure of the sweep.
            let Ok(entry) = entry else { continue };
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("gc-") && entry.file_type().is_ok_and(|t| t.is_dir()) {
                names.push(name);
            }
        }
        names.sort();
        for name in names {
            let owner = gate_owner_path(repo, &name);
            let value = std::fs::read(&owner)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
            let Some(value) = value else { continue };
            let record = fgos_process::facts::Record::from_json(&value);
            let target = value["gateTarget"].as_str().map(str::to_owned);
            let dead = record.pid.is_some()
                && fgos_process::facts::judge_here(&record) == fgos_process::facts::Verdict::Dead;
            let Some(target) = target.filter(|_| dead) else {
                continue;
            };
            let directory = parent.join(&name);
            match self.discard_gate_checkout(repo, &directory, &target, writer, &name) {
                Ok(()) => {
                    let _ = std::fs::remove_file(&owner);
                    out.freed.push(name);
                }
                // A concurrent sweep or the builder's own drop freed it first: nothing is left to keep.
                Err(_) if !directory.exists() => {
                    let _ = std::fs::remove_file(&owner);
                }
                Err(e) => out.kept.push((name, e.cause)),
            }
        }
        // An owner record whose candidate directory is gone is the leftover of a discard that could not
        // remove it (or of a crash after the removal): nothing it owned remains.
        if let Ok(records) = std::fs::read_dir(owner_dir(repo)) {
            for record in records.flatten() {
                let file = record.file_name().to_string_lossy().into_owned();
                if let Some(name) = file.strip_suffix(".json") {
                    if name.starts_with("gc-") && !parent.join(name).exists() {
                        let _ = std::fs::remove_file(record.path());
                    }
                }
            }
        }
        Ok(out)
    }
    fn remove_failed_candidate(
        &self,
        repo: &RepoHandle,
        session: &LandSession,
        path: &std::path::Path,
        id: &str,
        rewind_to: Option<&str>,
    ) -> Result<()> {
        if let Some(target) = rewind_to {
            let checkout = match self.resolve_repo(path, repo.trusted_main_root())? {
                ResolveRepo::Repository(r) => self.checkout_repository(&r)?,
                _ => return Err(recovery("land-candidate-missing")),
            };
            self.land_text(
                &checkout,
                &session.slot,
                &["reset", "-q", "--hard", target],
                &[],
            )?;
        }
        let handle = self.worktree_handle(repo, path)?;
        let proof = WorktreeDelivery {
            expected_tip: handle.tip.clone(),
            delivered_to: handle.tip.clone(),
            evidence_digest: wal::canonical_digest(&(id, "land-prepare-failed"))?,
        };
        let removal_id = format!(
            "lr-{}",
            wal::canonical_digest(&("land-prepare-failed", id))?
        );
        self.remove_land_candidate(
            repo,
            held(&session.slot)?,
            path,
            &proof,
            "land-prepare-cleanup",
            &removal_id,
            None,
            IgnoredBytes::Discard,
        )
        .map(|_| ())
    }
    /// Hold `destination`'s merge slot, waiting at most `wait_ms`; a slot still held then (a live
    /// Land session or another holder) refuses `merge-slot-busy` (Busy, retryable).
    pub fn acquire_merge_slot(
        &self,
        repo: &RepoHandle,
        destination: &RefName,
        wait_ms: u64,
    ) -> Result<MergeSlot> {
        if !destination.as_str().starts_with("refs/heads/") {
            return Err(failure("invalid-refs-request"));
        }
        let mut slot = LockScope::seeded(vec![]).map_err(failure)?;
        let p = merge_slot_params(repo, destination.as_str());
        acquire_or_busy(&mut slot, "merge-slot", &p, wait_ms, "merge-slot-busy")?;
        Ok(MergeSlot { slot })
    }
    /// Waits at most `wait_ms` for the main checkout; publication itself is never retried.
    pub fn publish_land<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        session: &mut LandSession,
        evidence: &LandEvidence,
        filesystem: &F,
        wait_ms: u64,
    ) -> Result<Receipt> {
        self.publish_land_with_settle(repo, session, evidence, filesystem, wait_ms, |_| {})
    }

    /// [`Self::publish_land`], running `settle` after publication succeeds and `main-checkout` /
    /// `worktree-admin` are dropped, while `session.slot` still holds the destination's merge slot,
    /// before releasing the slot. A refused or replayed call does not invoke `settle`.
    pub fn publish_land_with_settle<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        session: &mut LandSession,
        evidence: &LandEvidence,
        filesystem: &F,
        wait_ms: u64,
        settle: impl FnOnce(&Receipt),
    ) -> Result<Receipt> {
        if let Some(receipt) = &session.receipt {
            replay_land_receipt(receipt)?;
            return Ok(receipt.clone());
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let wal = Wal::open_with(repo, filesystem)?;
        let chain = wal.inspect(&session.id)?;
        if !matches!(chain.last_state(), Phase::Prepared) {
            return Err(recovery("land-recovery-required"));
        }
        let c = session
            .candidate
            .as_ref()
            .ok_or_else(|| failure("land-candidate-required"))?;
        let req = &session.request;
        if evidence.source != c.source
            || evidence.target != c.target
            || evidence.candidate != c.candidate
            || evidence.tree_digest != c.tree_digest
            || evidence.evidence_digest.is_empty()
        {
            return Err(failure("land-verification-mismatch"));
        }
        let mut scope = crate::refs::acquire_worktree_admin(
            repo,
            held(&session.slot)?,
            fgos_holder_lock::Wait::Ms(5000),
        )?;
        acquire_or_busy(
            &mut scope,
            "main-checkout",
            &params(repo),
            wait_ms,
            "main-checkout-busy",
        )?;
        let candidate_repo = match self.resolve_repo(&c.worktree, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => self.checkout_repository(&r)?,
            _ => return Err(recovery("land-candidate-missing")),
        };
        // Publication commits the frozen candidate, never worktree bytes: untracked
        // verification/setup output cannot enter the tree, tracked or staged change can.
        if self.land_text(&candidate_repo, &scope, &["rev-parse", "HEAD"], &[])? != c.candidate
            || self.land_text(&candidate_repo, &scope, &["write-tree"], &[])? != c.tree
            || !self
                .land_text(
                    &candidate_repo,
                    &scope,
                    &["status", "--porcelain=v1", "-z", "--untracked-files=no"],
                    &[],
                )?
                .is_empty()
        {
            return Err(failure("land-candidate-dirty"));
        }
        for (suffix, oid) in [
            ("", &c.candidate),
            ("/source", &c.source),
            ("/target", &c.target),
        ] {
            let pin = RefName::parse(&format!(
                "refs/fgos/git-operations/{}{suffix}/candidate",
                session.id
            ))
            .map_err(failure)?;
            if crate::refs::direct(self, repo, &pin)?
                != ExpectedTip::Oid(Oid::parse(oid, repo.object_format()).map_err(failure)?)
            {
                return Err(recovery("land-pin-changed"));
            }
        }
        let input = format!("{}\0{}\0{}\0", c.source, c.target, c.candidate);
        let types = self.land_call(
            repo,
            &scope,
            &["cat-file", "--batch-check", "-Z"],
            input.as_bytes(),
        )?;
        let records: Vec<_> = types
            .stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .collect();
        if !types.success
            || records.len() != 3
            || records
                .iter()
                .zip([&c.source, &c.target, &c.candidate])
                .any(|(record, oid)| !record.starts_with(format!("{oid} commit ").as_bytes()))
        {
            return Err(recovery("land-commit-unavailable"));
        }
        let destination = RefName::parse(&req.destination).map_err(failure)?;
        if crate::refs::direct(self, repo, &destination)?
            != ExpectedTip::Oid(Oid::parse(&req.target, repo.object_format()).map_err(failure)?)
        {
            return Err(stale("land-target-changed"));
        }
        let main = self.land_target_checkout(repo, &scope, &destination)?;
        let (dirty, store_collision) = if main {
            self.land_gate(repo, &scope, req, &c.candidate)?
        } else {
            (false, false)
        };
        // Persist the opaque consumer evidence before the one-shot barrier.
        let chain = wal.append(
            &chain,
            Phase::LandVerified {
                evidence: evidence.clone(),
                checkout: if main && !store_collision {
                    Some(self.land_checkout_proof(repo, &candidate_repo, &scope, c)?)
                } else if store_collision {
                    Some(r#"{"storeCollision":true}"#.into())
                } else {
                    None
                },
            },
        )?;
        let chain = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: chain.intent().expected.clone(),
                next: chain.intent().next.clone(),
            },
        )?;
        let before = self.checkouts(repo)?;
        filesystem.checkpoint("land-before-cas").map_err(failure)?;
        let cas = self.land_call(
            repo,
            &scope,
            &durable_args(&[
                "update-ref",
                "--no-deref",
                &req.destination,
                &c.candidate,
                &req.target,
            ]),
            &[],
        )?;
        filesystem.checkpoint("land-after-cas").map_err(failure)?;
        let observed = crate::refs::direct(self, repo, &destination)?;
        let lost = crate::refs::classify_ref_attempt(
            cas,
            &observed,
            &ExpectedTip::Oid(Oid::parse(&c.target, repo.object_format()).map_err(failure)?),
            &ExpectedTip::Oid(Oid::parse(&c.candidate, repo.object_format()).map_err(failure)?),
            &before,
            &self.checkouts(repo)?,
        )?;
        if lost {
            let terminal = wal.append(
                &chain,
                Phase::Outcome(Outcome::Loss {
                    observed: crate::refs::tip(&observed),
                }),
            )?;
            let receipt = land_receipt(&terminal, repo)?;
            drop(scope);
            session.receipt = Some(receipt.clone());
            session.slot = LockScope::seeded(vec![]).map_err(failure)?;
            let mut error = stale("land-cas-lost");
            error.operation_id = Some(session.id.clone());
            error.receipt = Some(Box::new(receipt));
            return Err(error);
        }
        crate::refs::sync_refs(repo, &destination)?;
        if observed
            != ExpectedTip::Oid(Oid::parse(&c.candidate, repo.object_format()).map_err(failure)?)
        {
            return Err(recovery("land-ref-drift"));
        }
        let checkout = if main && store_collision {
            "pendingStoreCollision"
        } else if main {
            if self.land_text(repo, &scope, &["symbolic-ref", "-q", "HEAD"], &[])?
                != req.destination
            {
                return Err(recovery("land-main-head-changed"));
            }
            filesystem
                .checkpoint("land-before-read-tree")
                .map_err(failure)?;
            self.refresh_index(repo, &scope)?;
            let out = self.land_call(
                repo,
                &scope,
                &["read-tree", "-m", "-u", &c.target, &c.candidate],
                &[],
            )?;
            filesystem
                .checkpoint("land-after-read-tree")
                .map_err(failure)?;
            if !out.success {
                "recoveryRequired"
            } else {
                let index = self.land_text(repo, &scope, &["write-tree"], &[])?;
                let tree = self.land_text(repo, &scope, &["rev-parse", "HEAD^{tree}"], &[])?;
                if tree != c.tree {
                    return Err(recovery("land-main-head-changed"));
                }
                if dirty {
                    "pending"
                } else if index == tree && tree == c.tree {
                    "reconciled"
                } else {
                    "recoveryRequired"
                }
            }
        } else {
            "notApplicable"
        };
        if crate::refs::direct(self, repo, &destination)?
            != ExpectedTip::Oid(Oid::parse(&c.candidate, repo.object_format()).map_err(failure)?)
        {
            return Err(recovery("land-ref-drift"));
        }
        let terminal = wal.append(
            &chain,
            Phase::Outcome(Outcome::Land {
                checkout: checkout.into(),
                observed_only: false,
            }),
        )?;
        filesystem.checkpoint("land-receipt").map_err(failure)?;
        let receipt = land_receipt(&terminal, repo)?;
        drop(scope);
        session.receipt = Some(receipt.clone());
        settle(&receipt);
        session.slot = LockScope::seeded(vec![]).map_err(failure)?;
        Ok(receipt)
    }
}
impl GitDriver {
    /// Push the session's own candidate to its own destination while the session is alive.
    /// Admission exempts exactly this push from the session's chain (same binding, same
    /// destination, source is the candidate pin); every other push to that ref stays refused.
    /// A rejected push (the remote moved) leaves the session droppable with nothing published.
    pub fn push_land_candidate<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        session: &LandSession,
        grant: &RemoteGrant,
        destination: &RefName,
        writer: &str,
        filesystem: &F,
    ) -> Result<Receipt> {
        if session.receipt.is_some() {
            return Err(failure("land-session-settled"));
        }
        let c = session
            .candidate
            .as_ref()
            .ok_or_else(|| failure("land-candidate-required"))?;
        if destination.as_str() != session.request.destination {
            return Err(failure("land-push-destination-mismatch"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let wal = Wal::open_with(repo, &wal::OsFileSystem)?;
        let chain = wal.inspect(&session.id)?;
        if !matches!(chain.intent().kind, OperationKind::Land(_))
            || !matches!(chain.last_state(), Phase::Prepared)
        {
            return Err(recovery("land-recovery-required"));
        }
        if chain.intent().writer_identity != writer {
            return Err(failure("land-push-writer-mismatch"));
        }
        let pinned = |suffix: &str| {
            RefName::parse(&format!(
                "refs/fgos/git-operations/{}{suffix}/candidate",
                session.id
            ))
            .map_err(failure)
        };
        let candidate = Oid::parse(&c.candidate, repo.object_format()).map_err(failure)?;
        if crate::refs::direct(self, repo, &pinned("")?)? != ExpectedTip::Oid(candidate.clone()) {
            return Err(recovery("land-pin-changed"));
        }
        // The Remote port refuses a `refs/fgos/` source, so the candidate rides a short-lived
        // branch that exists only for this push. Nothing holds that branch between its
        // creation and the transfer, so the transfer is bound to the candidate OID itself.
        let source = RefName::parse(&format!("refs/heads/fgos-land-push-{}", session.id))
            .map_err(failure)?;
        self.ensure_branch(
            repo,
            held(&session.slot)?,
            &source,
            &candidate,
            writer,
            &format!("{}-pushsrc", session.id),
        )?;
        let land = crate::remote::LandPush {
            binding: chain.intent().authority_binding.clone(),
            source: source.clone(),
            destination: destination.clone(),
            candidate: candidate.clone(),
        };
        let pushed = filesystem
            .checkpoint("land-push-source")
            .map_err(failure)
            .and_then(|()| {
                self.transfer_refs_with(
                    repo,
                    held(&session.slot)?,
                    grant,
                    &[crate::remote::RefMapping {
                        source: source.clone(),
                        destination: destination.clone(),
                    }],
                    writer,
                    &format!("{}-push", session.id),
                    true,
                    filesystem,
                    Some(&land),
                )
            });
        let interrupted = filesystem.checkpoint("land-push-after-transfer");
        if let Err(e) = interrupted {
            // A crash here leaves the temporary branch; the Land's recovery deletes it.
            return Err(failure(e));
        }
        // Best effort: a leftover branch is only a name for the same commit.
        let _ = self.delete_ref(
            repo,
            held(&session.slot)?,
            &source,
            &candidate,
            writer,
            &format!("{}-pushsrc-drop", session.id),
        );
        pushed
    }

    /// Undo the one commit a paths land made on the main checkout's checked-out branch and never
    /// published: the branch returns to the commit's parent and the index to that parent, while
    /// every worktree byte stays, so the named paths are modified again exactly as before the
    /// commit. It takes worktree-admin 40 and the main-checkout lock and refuses (touching
    /// nothing) unless the branch is the checked-out one, its tip is `commit`, `commit`'s only
    /// parent is `parent`, and the index equals `commit`'s tree. The branch moves by one
    /// exact-old CAS journalled in the refs journal under the main-checkout binding (the chain
    /// `catch_up_main_checkout` writes, moving backwards) and read back; a tip that moved
    /// meanwhile refuses. A crash after the move leaves a pending chain that `recover` settles
    /// by resetting the index to `parent` from an index still at `commit`'s tree.
    #[allow(clippy::too_many_arguments)]
    pub fn undo_unpublished_commit(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        branch: &RefName,
        commit: &Oid,
        parent: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<()> {
        self.undo_unpublished_commit_with(
            repo,
            held,
            branch,
            commit,
            parent,
            writer,
            id,
            &wal::OsFileSystem,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn undo_unpublished_commit_with<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        branch: &RefName,
        commit: &Oid,
        parent: &Oid,
        writer: &str,
        id: &str,
        filesystem: &F,
    ) -> Result<()> {
        let refused = |reason: &str| failure(format!("undo-commit-refused: {reason}"));
        if !branch.as_str().starts_with("refs/heads/") || writer.is_empty() || !wal::valid_id(id) {
            return Err(failure("invalid-refs-request"));
        }
        if repo.work_tree.as_deref() != Some(repo.trusted_main_root()) {
            return Err(failure("land-main-handle-required"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let mut scope =
            crate::refs::acquire_worktree_admin(repo, held, fgos_holder_lock::Wait::Ms(5000))?;
        acquire_or_busy(
            &mut scope,
            "main-checkout",
            &params(repo),
            5000,
            "main-checkout-busy",
        )?;
        let admin = scope.handle("worktree-admin").expect("acquired");
        if self.land_text(repo, &scope, &["symbolic-ref", "-q", "HEAD"], &[])? != branch.as_str() {
            return Err(refused("main-head-changed"));
        }
        if crate::refs::direct(self, repo, branch)? != ExpectedTip::Oid(commit.clone()) {
            return Err(refused("branch-moved"));
        }
        let parents = self.land_text(
            repo,
            &scope,
            &["rev-list", "--parents", "-n", "1", commit.as_str()],
            &[],
        )?;
        if parents != format!("{} {}", commit.as_str(), parent.as_str()) {
            return Err(refused("not-a-single-child-of-parent"));
        }
        let staged = self.land_call(
            repo,
            &scope,
            &["diff", "--cached", "--quiet", commit.as_str()],
            &[],
        )?;
        if !staged.success {
            return Err(refused("index-differs-from-commit"));
        }
        let old = ExpectedTip::Oid(commit.clone());
        let new = ExpectedTip::Oid(parent.clone());
        let wal = Wal::open_with(repo, filesystem)?;
        // No admission against other chains on the ref: this undoes this land's own commit by an
        // exact-old CAS, which a foreign pending chain cannot make unsafe, and refusing here would
        // leave the unpublished commit on main.
        let resources = vec![branch.as_str().to_owned()];
        let kind = OperationKind::RefUpdate {
            worktree: Some(repo.trusted_main_root().to_string_lossy().into_owned()),
        };
        let binding = catch_up_binding(wal.repository_identity(), repo)?;
        let intent = Intent {
            request_digest: wal::canonical_digest(&(
                &kind,
                &resources,
                &old,
                &new,
                writer,
                "undo-unpublished-commit",
            ))?,
            kind,
            repo_identity: wal.repository_identity().into(),
            resource_set: resources,
            authority_binding: binding.clone(),
            writer_identity: writer.into(),
            object_format: repo.object_format(),
            expected: crate::refs::tip(&old),
            next: crate::refs::tip(&new),
        };
        let authority = Authority {
            scope: &scope,
            binding,
        };
        let chain = match wal.begin(id, intent, &authority)? {
            Begin::Created(c) => c,
            Begin::Existing(c) => {
                if matches!(
                    c.outcome(),
                    Some(Outcome::Success { .. } | Outcome::Loss { .. })
                ) {
                    crate::refs::release_pin(self, repo, admin, &wal, &c)?;
                }
                return match c.outcome() {
                    Some(Outcome::Success { .. }) => Ok(()),
                    Some(Outcome::Loss { .. }) => Err(stale("compare-and-swap-stale")),
                    _ => Err(recovery("operation-recovery-required")),
                };
            }
            Begin::Compacted(_) => return Err(recovery("operation-recovery-required")),
        };
        crate::refs::install_pin(self, repo, admin, id, parent)?;
        let chain = wal.append(&chain, Phase::Prepared)?;
        scope.validate().map_err(failure)?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: crate::refs::tip(&old),
                next: crate::refs::tip(&new),
            },
        )?;
        let before = self.checkouts(repo)?;
        let effect = (|| {
            filesystem.checkpoint("undo-before-cas").map_err(failure)?;
            scope.validate().map_err(failure)?;
            let cas = self.land_call(
                repo,
                &scope,
                &durable_args(&[
                    "update-ref",
                    "--no-deref",
                    branch.as_str(),
                    parent.as_str(),
                    commit.as_str(),
                ]),
                &[],
            )?;
            let observed = crate::refs::direct(self, repo, branch)?;
            if crate::refs::classify_ref_attempt(
                cas,
                &observed,
                &old,
                &new,
                &before,
                &self.checkouts(repo)?,
            )? {
                let terminal = wal.append(
                    &attempted,
                    Phase::Outcome(Outcome::Loss {
                        observed: crate::refs::tip(&observed),
                    }),
                )?;
                crate::refs::release_pin(self, repo, admin, &wal, &terminal)?;
                return Err(refused("branch-moved"));
            }
            crate::refs::sync_refs(repo, branch)?;
            filesystem.checkpoint("undo-after-cas").map_err(failure)?;
            // No -m and no -u: the index takes the parent's tree and every worktree byte stays.
            let out = self.land_call(repo, &scope, &["read-tree", parent.as_str()], &[])?;
            if !out.success {
                return Err(out.error("checkout-recovery-required"));
            }
            let parent_tree = self.land_text(
                repo,
                &scope,
                &["rev-parse", &format!("{}^{{tree}}", parent.as_str())],
                &[],
            )?;
            if self.land_text(repo, &scope, &["write-tree"], &[])? != parent_tree
                || crate::refs::direct(self, repo, branch)? != new
            {
                return Err(recovery("checkout-read-back-recovery-required"));
            }
            let terminal = wal.append(
                &attempted,
                Phase::Outcome(Outcome::Success {
                    observed: crate::refs::tip(&observed),
                    attribution: wal::Attribution::ThisInvocationWonCas,
                }),
            )?;
            crate::refs::release_pin(self, repo, admin, &wal, &terminal)?;
            Ok(())
        })();
        effect.map_err(|e| {
            if e.cause.starts_with("undo-commit-refused") {
                e
            } else {
                crate::refs::pending(e, id)
            }
        })
    }

    /// Fast-forward the main checkout's checked-out trunk to a fetched remote-tracking tip.
    /// The only door that moves the main checkout's branch outside a Land; it takes
    /// worktree-admin 40 and the main-checkout lock, revalidates membership, does an exact-old
    /// CAS with read-back, and updates the tree the way a Land publication does. It refuses a
    /// non-fast-forward move, a dirty path the move changes, a stale `expected_old` and any
    /// active chain on the ref. Its chain carries the catch-up binding, so an interrupted one
    /// is recovered under the main-checkout authority (`recover_main_checkout_catch_up`).
    /// It also settles a pending Land chain on the ref whose writer
    /// `writer_is_dead` proves gone, the same settle `recover` gives it, then goes on. A chain of a
    /// writer not proven dead, or one the settle cannot finish, still refuses with its own code.
    /// The settle runs under the destination's merge slot: `held` lends the one the caller holds,
    /// otherwise the settle takes it itself without waiting, and a busy slot returns the original refusal.
    #[allow(clippy::too_many_arguments)]
    pub fn catch_up_main_checkout_settling<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        target: &RefName,
        expected_old: &Oid,
        remote_tracking: &RefName,
        writer: &str,
        id: &str,
        filesystem: &F,
        writer_is_dead: &dyn Fn(&str) -> bool,
    ) -> Result<Receipt> {
        let mut settled: Vec<String> = Vec::new();
        loop {
            let refusal = match self.catch_up_once(
                repo,
                lend_all(&held)?,
                target,
                expected_old,
                remote_tracking,
                writer,
                id,
                filesystem,
            ) {
                Ok(receipt) => return Ok(receipt),
                Err(refusal) => refusal,
            };
            let Some(blocker) = refusal.operation_id.clone() else {
                return Err(refusal);
            };
            if refusal.cause != "resource-recovery-required" || settled.contains(&blocker) {
                return Err(refusal);
            }
            let chain_writer = match Wal::open_existing(repo.common_dir(), wal::OsFileSystem)
                .and_then(|wal| wal.inspect(&blocker))
            {
                Ok(chain)
                    if matches!(&chain.intent().kind, OperationKind::Land(p)
                        if p.request.destination == target.as_str()) =>
                {
                    chain.intent().writer_identity.clone()
                }
                _ => return Err(refusal),
            };
            // Unlike `recover`, a catch-up settles only a chain whose writer is proven gone: a
            // pending chain of a writer that may be alive is not this door's to touch. Dead means the
            // one proof: Identity knows the session gone, or the chain's recorded process is judged dead.
            if chain_writer == writer
                || !crate::incidents::writer_proven_dead(
                    repo.common_dir(),
                    &blocker,
                    &chain_writer,
                    writer_is_dead,
                )
            {
                return Err(refusal);
            }
            let attempt = crate::incidents::settle_pending_chain(
                self,
                repo,
                lend_all(&held)?,
                &blocker,
                &chain_writer,
                writer,
                writer_is_dead,
            );
            if attempt.result.is_err() {
                return Err(refusal);
            }
            settled.push(blocker);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn catch_up_once<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        target: &RefName,
        expected_old: &Oid,
        remote_tracking: &RefName,
        writer: &str,
        id: &str,
        filesystem: &F,
    ) -> Result<Receipt> {
        let refused = |reason: &str| failure(format!("main-checkout-catch-up-refused: {reason}"));
        if !target.as_str().starts_with("refs/heads/")
            || !remote_tracking.as_str().starts_with("refs/remotes/")
            || writer.is_empty()
            || !wal::valid_id(id)
        {
            return Err(failure("invalid-refs-request"));
        }
        if repo.work_tree.as_deref() != Some(repo.trusted_main_root()) {
            return Err(failure("land-main-handle-required"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        // The settle runs before worktree-admin is taken, because the recovery takes it itself.
        let settled = match Wal::open_with(repo, filesystem) {
            Ok(wal) => crate::refs::settle_dead_writer_chains(
                &crate::refs::Settle {
                    driver: self,
                    repo,
                    held: &held,
                    writer,
                },
                &wal,
                id,
                std::slice::from_ref(&target.as_str().to_owned()),
            ),
            Err(_) => crate::refs::Settled::default(),
        };
        let mut scope =
            crate::refs::acquire_worktree_admin(repo, held, fgos_holder_lock::Wait::Ms(5000))?;
        acquire_or_busy(
            &mut scope,
            "main-checkout",
            &params(repo),
            5000,
            "main-checkout-busy",
        )?;
        let admin = scope.handle("worktree-admin").expect("acquired");
        let next = match crate::refs::direct(self, repo, remote_tracking)? {
            ExpectedTip::Oid(o) => o,
            ExpectedTip::Absent => return Err(refused("remote-tracking-absent")),
        };
        if &next == expected_old {
            return Err(refused("already-at-remote-tip"));
        }
        let old = ExpectedTip::Oid(expected_old.clone());
        let new = ExpectedTip::Oid(next.clone());
        let wal = Wal::open_with(repo, filesystem)?;
        let resources = vec![target.as_str().to_owned()];
        settled.admit(&wal, id, &resources)?;
        let kind = OperationKind::RefUpdate {
            worktree: Some(repo.trusted_main_root().to_string_lossy().into_owned()),
        };
        let binding = catch_up_binding(wal.repository_identity(), repo)?;
        let intent = Intent {
            request_digest: wal::canonical_digest(&(
                &kind,
                &resources,
                &old,
                &new,
                writer,
                "catch-up-main-checkout",
            ))?,
            kind,
            repo_identity: wal.repository_identity().into(),
            resource_set: resources,
            authority_binding: binding.clone(),
            writer_identity: writer.into(),
            object_format: repo.object_format(),
            expected: crate::refs::tip(&old),
            next: crate::refs::tip(&new),
        };
        let authority = Authority {
            scope: &scope,
            binding,
        };
        let chain = match wal.begin(id, intent, &authority)? {
            Begin::Created(c) => c,
            Begin::Existing(c) => {
                if matches!(
                    c.outcome(),
                    Some(Outcome::Success { .. } | Outcome::Loss { .. })
                ) {
                    crate::refs::release_pin(self, repo, admin, &wal, &c)?;
                }
                return match c.outcome() {
                    Some(Outcome::Success { observed, .. }) => crate::refs::receipt(
                        id,
                        c.intent(),
                        crate::refs::expected(observed, repo)?,
                        false,
                        Checkout::Reconciled,
                        Remote::NotRequested,
                    ),
                    Some(Outcome::Loss { .. }) => Err(stale("compare-and-swap-stale")),
                    _ => Err(recovery("operation-recovery-required")),
                };
            }
            Begin::Compacted(_) => return Err(recovery("operation-recovery-required")),
        };
        // Every refusal before the pin is a record-only abandonment: no target effect happened.
        let checked = (|| -> Result<bool> {
            if crate::refs::direct(self, repo, target)? != old {
                return Err(stale("compare-and-swap-stale"));
            }
            self.checked(
                repo,
                &["cat-file", "-e", &format!("{}^{{commit}}", next.as_str())],
                Policy::Inspect,
            )?;
            if !self.ancestry(repo, expected_old, &next)? {
                return Err(failure("not-fast-forward"));
            }
            if !self.land_target_checkout(repo, &scope, target)? {
                return Err(refused("target-not-checked-out-in-main"));
            }
            if self.land_text(repo, &scope, &["symbolic-ref", "-q", "HEAD"], &[])?
                != target.as_str()
            {
                return Err(refused("main-head-changed"));
            }
            let req = LandRequest {
                source: next.as_str().into(),
                target: expected_old.as_str().into(),
                destination: target.as_str().into(),
                message: String::new(),
                squash: false,
                footprint: Some(vec![]),
                subtree: None,
                files: vec![],
            };
            let (dirty, store_collision) = self.land_gate(repo, &scope, &req, next.as_str())?;
            if store_collision {
                return Err(refused("store-collision"));
            }
            Ok(dirty)
        })();
        let dirty = match checked {
            Ok(dirty) => dirty,
            Err(error) => {
                let _ = wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt));
                return Err(error);
            }
        };
        crate::refs::install_pin(self, repo, admin, id, &next)?;
        let chain = wal.append(&chain, Phase::Prepared)?;
        scope.validate().map_err(failure)?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: crate::refs::tip(&old),
                next: crate::refs::tip(&new),
            },
        )?;
        let before = self.checkouts(repo)?;
        let effect = (|| {
            filesystem
                .checkpoint("catch-up-before-cas")
                .map_err(failure)?;
            scope.validate().map_err(failure)?;
            let cas = self.land_call(
                repo,
                &scope,
                &durable_args(&[
                    "update-ref",
                    "--no-deref",
                    target.as_str(),
                    next.as_str(),
                    expected_old.as_str(),
                ]),
                &[],
            )?;
            let observed = crate::refs::direct(self, repo, target)?;
            if crate::refs::classify_ref_attempt(
                cas,
                &observed,
                &old,
                &new,
                &before,
                &self.checkouts(repo)?,
            )? {
                let terminal = wal.append(
                    &attempted,
                    Phase::Outcome(Outcome::Loss {
                        observed: crate::refs::tip(&observed),
                    }),
                )?;
                crate::refs::release_pin(self, repo, admin, &wal, &terminal)?;
                return Err(stale("compare-and-swap-stale"));
            }
            crate::refs::sync_refs(repo, target)?;
            filesystem
                .checkpoint("catch-up-before-read-tree")
                .map_err(failure)?;
            self.refresh_index(repo, &scope)?;
            let out = self.land_call(
                repo,
                &scope,
                &[
                    "read-tree",
                    "-m",
                    "-u",
                    expected_old.as_str(),
                    next.as_str(),
                ],
                &[],
            )?;
            if !out.success {
                return Err(out.error("checkout-recovery-required"));
            }
            let head_tree = self.land_text(repo, &scope, &["rev-parse", "HEAD^{tree}"], &[])?;
            let next_tree = self.land_text(
                repo,
                &scope,
                &["rev-parse", &format!("{}^{{tree}}", next.as_str())],
                &[],
            )?;
            if head_tree != next_tree || crate::refs::direct(self, repo, target)? != new {
                return Err(recovery("checkout-read-back-recovery-required"));
            }
            let index = self.land_text(repo, &scope, &["write-tree"], &[])?;
            let checkout = if !dirty && index == next_tree {
                Checkout::Reconciled
            } else if dirty {
                Checkout::Pending
            } else {
                Checkout::RecoveryRequired
            };
            let terminal = wal.append(
                &attempted,
                Phase::Outcome(Outcome::Success {
                    observed: crate::refs::tip(&observed),
                    attribution: wal::Attribution::ThisInvocationWonCas,
                }),
            )?;
            crate::refs::release_pin(self, repo, admin, &wal, &terminal)?;
            crate::refs::receipt(
                id,
                attempted.intent(),
                observed,
                true,
                checkout,
                Remote::NotRequested,
            )
        })();
        effect.map_err(|e| {
            if e.code == ResultCode::Stale {
                e
            } else {
                crate::refs::pending(e, id)
            }
        })
    }
}
/// The authority binding of a main-checkout catch-up chain. It differs from the refs port's
/// binding, so recovery of an interrupted catch-up takes the main-checkout authority and the
/// tree reconciliation instead of a linked checkout's dispatch-cwd lease.
pub(crate) fn catch_up_binding(repo_identity: &str, repo: &RepoHandle) -> Result<String> {
    Ok(wal::canonical_digest(&(
        repo_identity,
        "main-checkout-catch-up",
        repo.trusted_main_root(),
    ))?)
}
impl GitDriver {
    /// Settle an interrupted main-checkout catch-up under its own authority: worktree-admin 40,
    /// the main-checkout lock and the recovery leaf. Never repeats the CAS. A ref still at the
    /// old tip records a loss (the CAS never ran; a retry uses a new id). A ref at the new tip
    /// finishes the tree update only from an index still exactly at the old tree, the same
    /// `read-tree -m -u` the door runs, and reads the result back. Anything else stays pending.
    pub(crate) fn recover_main_checkout_catch_up<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
        allow_lent_admin: bool,
    ) -> Result<Outcome> {
        let authority = authority.into();
        let main = match self.resolve_repo(repo.trusted_main_root(), repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => r,
            ResolveRepo::NotARepository => return Err(failure("land-main-handle-required")),
        };
        let operation_repo = self.checkout_repository(&main)?;
        let repo = &operation_repo;
        let mut scope = if allow_lent_admin {
            crate::refs::adopt_worktree_admin(repo, held)?
        } else {
            crate::refs::acquire_worktree_admin(repo, held, fgos_holder_lock::Wait::Ms(5000))?
        };
        acquire_or_busy(
            &mut scope,
            "main-checkout",
            &params(repo),
            5000,
            "main-checkout-busy",
        )?;
        crate::recovery::leaf(&mut scope, repo)?;
        let admin = scope.handle("worktree-admin").expect("acquired");
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        let chain = wal.inspect(id)?;
        let i = chain.intent();
        let main_root = repo.trusted_main_root().to_string_lossy().into_owned();
        if !matches!(&i.kind, OperationKind::RefUpdate { worktree: Some(p) } if *p == main_root)
            || i.writer_identity != authority.authority
            || i.repo_identity != wal.repository_identity()
            || i.authority_binding != catch_up_binding(wal.repository_identity(), repo)?
        {
            return Err(failure("ref-authority-mismatch"));
        }
        if let Some(o) = chain.outcome() {
            crate::refs::release_pin(self, repo, admin, &wal, &chain)?;
            return Ok(o.clone());
        }
        let attempted = chain
            .records()
            .iter()
            .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }));
        let outcome = if !attempted {
            Outcome::AbandonedBeforeAttempt
        } else {
            if wal.native_lock_present(i)? {
                return Err(recovery("ref-checkout-or-native-state-recovery-required"));
            }
            let (Tip::Oid(old), Tip::Oid(next)) = (&i.expected, &i.next) else {
                return Err(recovery("ref-effect-unknown"));
            };
            let target = RefName::parse(&i.resource_set[0]).map_err(failure)?;
            let observed = crate::refs::direct(self, repo, &target)?;
            // A chain whose next tip is an ancestor of its old tip is an undo. Every descendant
            // of the undone commit contains the parent, so containment proves nothing for it.
            let backward = self
                .land_call(
                    repo,
                    &scope,
                    &["merge-base", "--is-ancestor", next, old],
                    &[],
                )?
                .success;
            let tree = |oid: &str| {
                self.land_text(
                    repo,
                    &scope,
                    &["rev-parse", &format!("{oid}^{{tree}}")],
                    &[],
                )
            };
            if crate::refs::tip(&observed) == i.expected {
                Outcome::Loss {
                    observed: crate::refs::tip(&observed),
                }
            } else if crate::refs::tip(&observed) == i.next {
                if !self.land_target_checkout(repo, &scope, &target)?
                    || self.land_text(repo, &scope, &["symbolic-ref", "-q", "HEAD"], &[])?
                        != target.as_str()
                {
                    return Err(recovery("ref-checkout-recovery-required"));
                }
                let next_tree = tree(next)?;
                let index = self.land_text(repo, &scope, &["write-tree"], &[])?;
                if index != next_tree {
                    if index != tree(old)? {
                        return Err(recovery("ref-checkout-recovery-required"));
                    }
                    // A backward chain returns the index to the parent's tree; worktree bytes stay.
                    let out = if backward {
                        self.land_call(repo, &scope, &["read-tree", next], &[])?
                    } else {
                        self.land_call(repo, &scope, &["read-tree", "-m", "-u", old, next], &[])?
                    };
                    if !out.success {
                        return Err(out.error("checkout-recovery-required"));
                    }
                }
                if self.land_text(repo, &scope, &["write-tree"], &[])? != next_tree
                    || tree("HEAD")? != next_tree
                {
                    return Err(recovery("checkout-read-back-recovery-required"));
                }
                Outcome::Success {
                    observed: crate::refs::tip(&observed),
                    attribution: wal::Attribution::EffectObservedOnly,
                }
            } else if !backward
                && self.target_contains_candidate(repo, &scope, id, old, next, &observed)?
            {
                // Effect present (target contains candidate): the ref already moved past this
                // chain's candidate, so its fast-forward is in the ref whoever made it, and its
                // CAS from the old tip can never take effect again. A success outcome names the
                // chain's next tip, the effect observed in the ref's history, never a CAS win.
                Outcome::Success {
                    observed: i.next.clone(),
                    attribution: wal::Attribution::EffectObservedOnly,
                }
            } else {
                return Err(recovery("ref-effect-unknown"));
            }
        };
        let terminal = wal.append(&chain, Phase::Outcome(outcome.clone()))?;
        crate::refs::release_pin(self, repo, admin, &wal, &terminal)?;
        Ok(outcome)
    }

    /// True only when all three hold: the chain's own candidate pin reads back as its next tip,
    /// the target ref now has that candidate as an ancestor, and it still descends from the old
    /// tip the chain meant to move (no divergence from the branch it updated). An unreadable or
    /// different pin, a diverged ref or an ancestry check Git cannot answer is false, and the
    /// chain stays kept.
    fn target_contains_candidate(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        id: &str,
        old: &str,
        next: &str,
        observed: &ExpectedTip,
    ) -> Result<bool> {
        let ExpectedTip::Oid(observed) = observed else {
            return Ok(false);
        };
        let pin =
            RefName::parse(&format!("refs/fgos/git-operations/{id}/candidate")).map_err(failure)?;
        if !matches!(crate::refs::direct(self, repo, &pin), Ok(ExpectedTip::Oid(p)) if p.as_str() == next)
        {
            return Ok(false);
        }
        for ancestor in [next, old] {
            let out = self.land_call(
                repo,
                scope,
                &["merge-base", "--is-ancestor", ancestor, observed.as_str()],
                &[],
            )?;
            if !out.success {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
fn land_receipt(chain: &wal::Chain, repo: &RepoHandle) -> Result<Receipt> {
    land_outcome_receipt(
        &chain.last().operation_id,
        chain.intent(),
        chain
            .outcome()
            .ok_or_else(|| recovery("land-recovery-required"))?,
        repo,
    )
}
fn replay_land_receipt(receipt: &Receipt) -> Result<()> {
    if matches!(
        receipt.local_effect.publication_state,
        PublicationState::Unknown
    ) {
        let mut error = stale("land-cas-lost");
        error.operation_id = Some(receipt.operation_id.clone());
        error.receipt = Some(Box::new(receipt.clone()));
        return Err(error);
    }
    Ok(())
}
fn land_outcome_receipt(
    id: &str,
    intent: &Intent,
    outcome: &Outcome,
    repo: &RepoHandle,
) -> Result<Receipt> {
    if let Outcome::Loss { observed } = outcome {
        return crate::refs::receipt(
            id,
            intent,
            crate::refs::expected(observed, repo)?,
            false,
            Checkout::NotApplicable,
            Remote::NotRequested,
        );
    }
    if matches!(outcome, Outcome::AbandonedBeforeAttempt) {
        let mut receipt = crate::refs::receipt(
            id,
            intent,
            crate::refs::expected(&intent.expected, repo)?,
            false,
            Checkout::NotApplicable,
            Remote::NotRequested,
        )?;
        receipt.local_effect.publication_state = PublicationState::NotPublished;
        return Ok(receipt);
    }
    let Outcome::Land {
        checkout,
        observed_only,
    } = outcome
    else {
        return Err(recovery("land-recovery-required"));
    };
    let checkout = match checkout.as_str() {
        "reconciled" => Checkout::Reconciled,
        "pending" | "pendingStoreCollision" => Checkout::Pending,
        "notApplicable" => Checkout::NotApplicable,
        _ => Checkout::RecoveryRequired,
    };
    crate::refs::receipt(
        id,
        intent,
        crate::refs::expected(&intent.next, repo)?,
        !observed_only,
        checkout,
        Remote::NotRequested,
    )
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckoutProof {
    paths: Vec<Vec<u8>>,
    old: Vec<PathFingerprint>,
    next: Vec<PathFingerprint>,
    old_index_tree: String,
    #[serde(default)]
    next_index_digest: Option<String>,
    #[serde(default)]
    old_index: Option<PathFingerprint>,
    #[serde(default)]
    old_index_digest: Option<String>,
}
fn fingerprints(root: &std::path::Path, paths: &[Vec<u8>]) -> Result<Vec<PathFingerprint>> {
    if paths.len() > 4096 {
        return Err(recovery("land-fingerprint-bound"));
    }
    let mut remaining = 64 * 1024 * 1024;
    paths
        .iter()
        .map(|p| {
            if p.is_empty()
                || p.contains(&0)
                || p.split(|b| *b == b'/')
                    .any(|p| p.is_empty() || p == b"." || p == b".." || p == b".git")
            {
                return Err(recovery("land-fingerprint-path"));
            }
            crate::inspect::fingerprint(root, p, &mut remaining)
        })
        .collect()
}
fn compact_land_intent<F: wal::FileSystem>(
    wal: &Wal<F>,
    c: &wal::CompactReceipt,
    repo: &RepoHandle,
    writer: &str,
) -> Result<Intent> {
    let destination = c
        .reference
        .clone()
        .ok_or_else(|| recovery("land-compact-reference-missing"))?;
    let binding = wal::canonical_digest(&(wal.repository_identity(), "land", &destination))?;
    // The compact binding deliberately retains the destination and writer, not
    // the disposable candidate directory's inode. No effect uses this view.
    let kind = OperationKind::Land(Box::new(wal::LandIntent {
        request: wal::LandIntentRequest {
            source: c.next.clone(),
            target: c.expected.clone(),
            destination: destination.clone(),
            message: String::new(),
            squash: false,
            footprint: None,
            subtree: None,
            files: vec![],
        },
        candidate: LandCandidate {
            worktree: PathBuf::new(),
            source: c.next.clone(),
            target: c.expected.clone(),
            candidate: c.next.clone(),
            tree: String::new(),
            tree_digest: String::new(),
        },
    }));
    let intent = Intent::of(
        wal,
        repo,
        writer,
        (kind, c.request.clone()),
        (vec![destination], binding),
        (Tip::Oid(c.expected.clone()), Tip::Oid(c.next.clone())),
    );
    if !c.matches(&intent)? {
        return Err(failure("land-authority-mismatch"));
    }
    Ok(intent)
}
impl GitDriver {
    fn land_checkout_proof(
        &self,
        repo: &RepoHandle,
        candidate: &RepoHandle,
        scope: &LockScope<'_>,
        c: &LandCandidate,
    ) -> Result<String> {
        let out = self.land_call(
            repo,
            scope,
            &[
                "diff",
                "--name-only",
                "--no-renames",
                "--no-relative",
                "-z",
                &c.target,
                &c.candidate,
            ],
            &[],
        )?;
        if !out.success {
            return Err(out.error("land-fingerprint-diff"));
        }
        let paths: Vec<Vec<u8>> = out
            .stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| p.to_vec())
            .collect();
        let old_index_tree = self.land_text(repo, scope, &["write-tree"], &[])?;
        // Two-tree read-tree retains staged entries outside the changed paths.
        // Capture that expected index explicitly, rather than assuming candidate tree equality.
        let entries = |bytes: &[u8]| -> Result<BTreeMap<Vec<u8>, Vec<u8>>> {
            bytes
                .split(|b| *b == 0)
                .filter(|e| !e.is_empty())
                .map(|entry| {
                    let tab = entry
                        .iter()
                        .position(|b| *b == b'\t')
                        .ok_or_else(|| recovery("land-index-entry-invalid"))?;
                    Ok((entry[tab + 1..].to_vec(), entry.to_vec()))
                })
                .collect()
        };
        let old_entries = self.land_call(repo, scope, &["ls-files", "--stage", "-z"], &[])?;
        if !old_entries.success {
            return Err(old_entries.error("land-index-entries-failed"));
        }
        let candidate_entries =
            self.land_call(candidate, scope, &["ls-files", "--stage", "-z"], &[])?;
        if !candidate_entries.success {
            return Err(candidate_entries.error("land-index-entries-failed"));
        }
        let mut next_entries = entries(&old_entries.stdout)?;
        next_entries.retain(|path, _| !paths.iter().any(|changed| path == changed));
        for (path, entry) in entries(&candidate_entries.stdout)? {
            if paths.contains(&path) {
                next_entries.insert(path, entry);
            }
        }
        let next_entries: Vec<u8> = next_entries
            .into_values()
            .flat_map(|mut e| {
                e.push(0);
                e
            })
            .collect();
        let proof = CheckoutProof {
            next_index_digest: Some(wal::canonical_digest(&next_entries)?),
            old_index: None,
            old_index_digest: Some(wal::canonical_digest(&old_entries.stdout)?),
            old: fingerprints(repo.trusted_main_root(), &paths)?,
            next: fingerprints(
                candidate
                    .work_tree
                    .as_ref()
                    .ok_or_else(|| recovery("land-candidate-missing"))?,
                &paths,
            )?,
            old_index_tree,
            paths,
        };
        serde_json::to_string(&proof).map_err(failure)
    }
    /// Observe the existing WAL operation under its original resource authority.
    /// No target CAS, merge, candidate reconstruction or reflog adoption occurs.
    pub fn recover_land<'a>(
        &self,
        repo: &RepoHandle,
        held_locks: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
    ) -> Result<Receipt> {
        self.recover_land_within(repo, held_locks, authority, id, 0)
    }

    /// [`Self::recover_land`] where the merge slot and the recovery leaf wait at most `wait_ms`
    /// for a holder; past it a held slot refuses `merge-slot-busy`. `recover_land` passes 0 (a busy
    /// holder refuses at once); a caller settling its own attempt passes its ceiling. `fgos git
    /// recover` reaches the same refusal through its pass loop, which looks again until the ceiling.
    pub fn recover_land_within<'a>(
        &self,
        repo: &RepoHandle,
        held_locks: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
        wait_ms: u64,
    ) -> Result<Receipt> {
        let authority = authority.into();
        let mut slot = LockScope::seeded(held_locks).map_err(failure)?;
        // A caller already holding the destination's merge slot (a land's catch-up) lends it; nothing
        // above it may be held.
        if slot
            .holding()
            .map_err(failure)?
            .iter()
            .any(|h| h.rank > 20 || (h.rank == 20 && h.name != "merge-slot"))
        {
            return Err(failure("lock-order-violation"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        if repo.work_tree.as_deref() != Some(repo.trusted_main_root()) {
            return Err(failure("land-main-handle-required"));
        }
        let wal = Wal::open(repo)?;
        let compact = wal.compacted(id)?;
        let initial = if compact.is_none() {
            Some(
                wal.inspect(id)
                    .map_err(|e| crate::refs::pending(recovery(e), id))?,
            )
        } else {
            None
        };
        let intent = if let Some(c) = &compact {
            compact_land_intent(&wal, c, repo, authority.authority)?
        } else {
            initial.as_ref().unwrap().intent().clone()
        };
        let OperationKind::Land(payload) = &intent.kind else {
            return Err(failure("not-land-operation"));
        };
        let req = &payload.request;
        let binding =
            wal::canonical_digest(&(wal.repository_identity(), "land", &req.destination))?;
        let pre_attempt = initial.as_ref().is_some_and(|c| {
            !c.records()
                .iter()
                .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }))
        });
        if (!pre_attempt && intent.writer_identity != authority.authority)
            || intent.authority_binding != binding
            || intent.repo_identity != wal.repository_identity()
        {
            return Err(failure("land-authority-mismatch"));
        }
        // Only the destination's own merge slot counts as lent. A slot lent for another ref is not it:
        // the destination's slot is then taken here, and holding a second slot of the same rank is a
        // lock-order refusal, so the settle refuses instead of running under the wrong ref's slot.
        let p = merge_slot_params(repo, &req.destination);
        let slot_lent = match slot.handle("merge-slot") {
            Some(h) => {
                h.path() == fgos_holder_lock::lock_path("merge-slot", &p).map_err(failure)?
            }
            None => false,
        };
        if !slot_lent {
            acquire_or_busy(&mut slot, "merge-slot", &p, wait_ms, "merge-slot-busy")?;
        }
        // A crashed `push_land_candidate` leaves its temporary branch. The Refs door drops it
        // under the merge slot with the candidate as exact-old and under the same operation id
        // as the normal path, so a half-done drop replays. A refusal (branch in use, moved, or
        // pointing elsewhere) leaves the branch: it is only a name.
        let push_branch =
            RefName::parse(&format!("refs/heads/fgos-land-push-{id}")).map_err(failure)?;
        let pushed_candidate =
            Oid::parse(&payload.candidate.candidate, repo.object_format()).map_err(failure)?;
        if crate::refs::direct(self, repo, &push_branch)? != ExpectedTip::Absent {
            let _ = self.delete_ref(
                repo,
                held(&slot)?,
                &push_branch,
                &pushed_candidate,
                authority.authority,
                &format!("{id}-pushsrc-drop"),
            );
        }
        let mut scope = crate::refs::acquire_worktree_admin(
            repo,
            held(&slot)?,
            fgos_holder_lock::Wait::Ms(5000),
        )?;
        acquire_or_busy(
            &mut scope,
            "main-checkout",
            &params(repo),
            5000,
            "main-checkout-busy",
        )?;
        fgos_holder_lock::validate_quiescent(scope.handle("main-checkout").unwrap())
            .map_err(failure)?;
        // A recovery leaf is last; it never substitutes for slot/admin/main.
        let mut recovery_params = BTreeMap::new();
        recovery_params.insert(
            "runDir".into(),
            repo.common_dir().join("fgos/git").to_string_lossy().into(),
        );
        acquire_or_busy(
            &mut scope,
            "recovery",
            &recovery_params,
            wait_ms,
            "recovery-busy",
        )?;
        if let Some(c) = compact {
            return land_outcome_receipt(id, &intent, &c.outcome()?, repo);
        }
        let chain = wal
            .inspect(id)
            .map_err(|e| crate::refs::pending(recovery(e), id))?;
        let attempted = chain
            .records()
            .iter()
            .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }));
        if attempted
            && (chain.intent().writer_identity != authority.authority
                || authority.recorder.is_some())
        {
            return Err(failure("land-authority-mismatch"));
        }
        if let Some(outcome) = chain.outcome() {
            return land_outcome_receipt(id, chain.intent(), outcome, repo);
        }
        self.land_target_checkout(
            repo,
            &scope,
            &RefName::parse(&req.destination).map_err(failure)?,
        )
        .and_then(|_| self.land_native_state(repo, &scope))
        .map_err(|e| {
            if e.cause == "foreign-main-checkout-state" {
                recovery("land-native-state-preserved: inspect foreign checkout state")
            } else {
                e
            }
        })?;
        if !attempted {
            let terminal = wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
            return land_receipt(&terminal, repo);
        }
        let destination = RefName::parse(&req.destination).map_err(failure)?;
        let observed = crate::refs::direct(self, repo, &destination)?;
        if let (Tip::Oid(next), ExpectedTip::Oid(current)) = (&intent.next, &observed) {
            let next = Oid::parse(next, repo.object_format()).map_err(failure)?;
            if *current != next && self.ancestry(repo, &next, current)? {
                // A later commit proves this unique candidate landed, but says
                // nothing about whether its checkout was reconciled or reverted.
                // Observe only: never repair pins, write the index or read-tree.
                if crate::refs::direct(self, repo, &destination)? != observed {
                    return Err(recovery("land-ref-drift"));
                }
                let terminal = wal.append(
                    &chain,
                    Phase::Outcome(Outcome::Land {
                        checkout: "pending".into(),
                        observed_only: true,
                    }),
                )?;
                return land_receipt(&terminal, repo);
            }
        }
        if crate::refs::tip(&observed) != intent.next {
            // expected may be an ABA; a third tip belongs to another writer.
            return Err(crate::refs::pending(
                recovery("land-target-effect-unknown"),
                id,
            ));
        }
        if wal.native_lock_present(&intent)? {
            return Err(recovery("land-native-ref-lock-preserved"));
        }
        let c = &payload.candidate;
        for oid in [&c.source, &c.target, &c.candidate] {
            self.land_text(
                repo,
                &scope,
                &["cat-file", "-e", &format!("{oid}^{{commit}}")],
                &[],
            )
            .map_err(|_| recovery("land-commit-unavailable"))?;
        }
        let parents = self.land_text(
            repo,
            &scope,
            &["show", "-s", "--format=%P", &c.candidate],
            &[],
        )?;
        let expected_parents = if req.squash {
            c.target.clone()
        } else {
            format!("{} {}", c.target, c.source)
        };
        if parents != expected_parents
            || self.land_text(
                repo,
                &scope,
                &["rev-parse", &format!("{}^{{tree}}", c.candidate)],
                &[],
            )? != c.tree
        {
            return Err(recovery("land-candidate-contract-changed"));
        }
        // Pin repair is distinct from the target effect, exact-old and bound to
        // a valid prepared chain. Intent alone never authorizes this repair.
        let prepared = chain
            .records()
            .iter()
            .any(|r| matches!(r.phase, Phase::Prepared));
        let pin =
            RefName::parse(&format!("refs/fgos/git-operations/{id}/candidate")).map_err(failure)?;
        match crate::refs::direct(self, repo, &pin)? {
            ExpectedTip::Oid(oid) if oid.as_str() == c.candidate => (),
            ExpectedTip::Oid(oid) if prepared && oid.as_str() == c.target => {
                self.land_text(
                    repo,
                    &scope,
                    &durable_args(&[
                        "update-ref",
                        "--no-deref",
                        pin.as_str(),
                        &c.candidate,
                        &c.target,
                    ]),
                    &[],
                )?;
                crate::refs::sync_refs(repo, &pin)?;
                if crate::refs::direct(self, repo, &pin)?
                    != ExpectedTip::Oid(
                        Oid::parse(&c.candidate, repo.object_format()).map_err(failure)?,
                    )
                {
                    return Err(recovery("land-pin-changed"));
                }
            }
            _ => return Err(recovery("land-pin-changed")),
        }
        for (suffix, oid) in [("source", &c.source), ("target", &c.target)] {
            let pin = RefName::parse(&format!("refs/fgos/git-operations/{id}/{suffix}/candidate"))
                .map_err(failure)?;
            if crate::refs::direct(self, repo, &pin)?
                != ExpectedTip::Oid(Oid::parse(oid, repo.object_format()).map_err(failure)?)
            {
                return Err(recovery("land-pin-changed"));
            }
        }
        let main = self
            .land_target_checkout(repo, &scope, &destination)
            .map_err(|e| {
                if e.cause == "foreign-main-checkout-state" {
                    recovery("land-native-state-preserved: inspect foreign checkout state")
                } else {
                    e
                }
            })?;
        let store_collision = chain.records().iter().any(|r| matches!(&r.phase, Phase::LandVerified { checkout: Some(p), .. } if p == r#"{"storeCollision":true}"#));
        let checkout = if store_collision {
            "pendingStoreCollision"
        } else if !main {
            "notApplicable"
        } else {
            let index = self.land_text(repo, &scope, &["write-tree"], &[])?;
            let proof = chain.records().iter().find_map(|r| match &r.phase {
                Phase::LandVerified { checkout, .. } => checkout.as_ref(),
                _ => None,
            });
            let Some(proof) = proof else {
                return Err(recovery("land-checkout-fingerprints-missing"));
            };
            let proof: CheckoutProof = serde_json::from_str(proof).map_err(failure)?;
            if proof.paths.len() != proof.old.len()
                || proof.paths.len() != proof.next.len()
                || proof.old.iter().chain(&proof.next).any(|p| {
                    matches!(
                        p,
                        PathFingerprint::Type { .. } | PathFingerprint::Unreadable { .. }
                    )
                })
            {
                return Err(recovery("land-checkout-fingerprints-invalid"));
            }
            let actual = fingerprints(repo.trusted_main_root(), &proof.paths)?;
            let next_index_matches = |driver: &GitDriver| -> Result<bool> {
                if let Some(expected) = &proof.next_index_digest {
                    let out =
                        driver.land_call(repo, &scope, &["ls-files", "--stage", "-z"], &[])?;
                    if !out.success {
                        return Err(out.error("land-index-entries-failed"));
                    }
                    Ok(wal::canonical_digest(&out.stdout)? == *expected)
                } else {
                    Ok(driver.land_text(repo, &scope, &["write-tree"], &[])? == c.tree)
                }
            };
            let old_entries = self.land_call(repo, &scope, &["ls-files", "--stage", "-z"], &[])?;
            if !old_entries.success {
                return Err(old_entries.error("land-index-entries-failed"));
            }
            let old_index_matches = proof.old_index_digest.as_ref()
                == Some(&wal::canonical_digest(&old_entries.stdout)?);
            if next_index_matches(self)? && actual == proof.next {
                "reconciled"
            } else if index == proof.old_index_tree && actual == proof.old && old_index_matches {
                // Finish only an exactly captured old checkout. A native lock,
                // mixed files or user edits never reach this command.
                let out = self.land_call(
                    repo,
                    &scope,
                    &["read-tree", "-m", "-u", &c.target, &c.candidate],
                    &[],
                )?;
                if !out.success
                    || !next_index_matches(self)?
                    || fingerprints(repo.trusted_main_root(), &proof.paths)? != proof.next
                {
                    return Err(recovery("land-checkout-recovery-required"));
                }
                "reconciled"
            } else {
                return Err(recovery("land-checkout-recovery-required"));
            }
        };
        if crate::refs::direct(self, repo, &destination)? != observed {
            return Err(recovery("land-ref-drift"));
        }
        crate::refs::sync_refs(repo, &destination)?;
        let checkout = if main && checkout == "reconciled" {
            let mut cursor = None;
            let mut dirty = false;
            loop {
                let page = self.status(
                    repo,
                    Untracked::All,
                    Submodules::Configured,
                    Ignored::Excluded,
                    cursor,
                    4096,
                )?;
                dirty |= page
                    .entries
                    .iter()
                    .any(|e| e.path != b".fgos" && !e.path.starts_with(b".fgos/"));
                if page.complete {
                    break;
                }
                cursor = page.next_cursor;
            }
            if dirty {
                "pending"
            } else {
                checkout
            }
        } else {
            checkout
        };
        let terminal = wal.append(
            &chain,
            Phase::Outcome(Outcome::Land {
                checkout: checkout.into(),
                observed_only: true,
            }),
        )?;
        land_receipt(&terminal, repo)
    }
}

impl GitDriver {
    /// Removes a finished Land's candidate worktree under the recorded delivery
    /// proof and the caller's writer. Replays after the removal chain completed
    /// and a worktree that is already gone are not errors. `Some` is the
    /// deferral text when the removal itself could not finish.
    #[allow(clippy::too_many_arguments)]
    fn release_land_worktree<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        wal: &Wal<&F>,
        slot: &LockScope<'_>,
        payload: &wal::LandIntent,
        writer: &str,
        id: &str,
        acknowledgement: &str,
        filesystem: &F,
        discarded: bool,
        dead_writer: bool,
    ) -> Result<Option<String>> {
        let candidate =
            Oid::parse(&payload.candidate.candidate, repo.object_format()).map_err(failure)?;
        // The removal Intent retains this authorization digest and caller writer
        // even after the Land chain itself has been compacted.
        let proof = WorktreeDelivery {
            expected_tip: candidate.clone(),
            delivered_to: candidate,
            evidence_digest: wal::canonical_digest(&(
                wal.repository_identity(),
                id,
                "consumer-acknowledged",
                acknowledgement,
                writer,
            ))?,
        };
        // The owner's removal keeps the id older releases journalled; only a dead
        // writer's release names its recoverer, so two recoverers never collide.
        let removal_id = format!(
            "lr-{}",
            if dead_writer {
                wal::canonical_digest(&("land-cleanup", id, "dead-writer", writer))?
            } else {
                wal::canonical_digest(&("land-cleanup", id))?
            }
        );
        let gone = std::fs::symlink_metadata(&payload.candidate.worktree).is_err();
        if gone && !wal.known_id(&removal_id)? {
            return Ok(None);
        }
        if let Err(e) = self.remove_land_candidate(
            repo,
            held(slot)?,
            &payload.candidate.worktree,
            &proof,
            writer,
            &removal_id,
            if discarded { Some(id) } else { None },
            IgnoredBytes::Discard,
        ) {
            return Ok(Some(format!("land-cleanup-deferred: {}", e.cause)));
        }
        filesystem
            .checkpoint("land-cleanup-candidate")
            .map_err(failure)?;
        Ok(None)
    }

    /// Recovery of a finished Land whose writer session is proven dead: frees
    /// only its candidate worktree. The pins and the journal stay for the
    /// checkout's own recovery and the later acknowledgement. `writer_is_dead`
    /// is the caller's positive proof that the chain's writer is gone (unknown
    /// is false); a chain still pending is refused, and the ordinary writer
    /// check of [`Self::acknowledge_land`] is untouched.
    pub fn release_dead_writer_land<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        recoverer: &str,
        id: &str,
        acknowledgement: &str,
        writer_is_dead: &dyn Fn(&str) -> bool,
        filesystem: &F,
    ) -> Result<Vec<String>> {
        if acknowledgement.is_empty() {
            return Err(failure("land-consumer-acknowledgement-required"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        if repo.work_tree.as_deref() != Some(repo.trusted_main_root()) {
            return Err(failure("land-main-handle-required"));
        }
        let wal = Wal::open_with(repo, filesystem)?;
        let chain = wal.inspect(id)?;
        let OperationKind::Land(payload) = &chain.intent().kind else {
            return Err(failure("not-land-operation"));
        };
        if chain.outcome().is_none() || !writer_is_dead(&chain.intent().writer_identity) {
            return Err(failure("land-authority-mismatch"));
        }
        let discarded = matches!(
            chain.outcome(),
            Some(Outcome::AbandonedBeforeAttempt | Outcome::Loss { .. })
        );
        let mut slot = LockScope::seeded(vec![]).map_err(failure)?;
        let p = merge_slot_params(repo, &payload.request.destination);
        acquire_or_busy(&mut slot, "merge-slot", &p, 0, "merge-slot-busy")?;
        Ok(self
            .release_land_worktree(
                repo,
                &wal,
                &slot,
                payload,
                recoverer,
                id,
                acknowledgement,
                filesystem,
                discarded,
                true,
            )?
            .into_iter()
            .collect())
    }

    /// Cleanup is part of explicit recovery, after the consumer has durably
    /// settled its unique (repoIdentity, operationId, settlementKind) identity.
    /// The opaque acknowledgement is a consumer assertion, never Git settlement.
    pub fn acknowledge_land<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        writer: &str,
        id: &str,
        acknowledgement: &str,
        filesystem: &F,
    ) -> Result<Vec<String>> {
        self.acknowledge_land_within(repo, writer, id, acknowledgement, filesystem, 0)
    }

    /// [`Self::acknowledge_land`] where the merge slot waits at most `wait_ms`. Cleanup after a
    /// delivered land and CLI recovery pass 0 (a busy slot leaves the cleanup for `fgos git
    /// recover`); abandoning an attempt passes its ceiling.
    pub fn acknowledge_land_within<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        writer: &str,
        id: &str,
        acknowledgement: &str,
        filesystem: &F,
        wait_ms: u64,
    ) -> Result<Vec<String>> {
        if acknowledgement.is_empty() {
            return Err(failure("land-consumer-acknowledgement-required"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        if repo.work_tree.as_deref() != Some(repo.trusted_main_root()) {
            return Err(failure("land-main-handle-required"));
        }
        let wal = Wal::open_with(repo, filesystem)?;
        if let Some(c) = wal.compacted(id)? {
            let intent = compact_land_intent(&wal, &c, repo, writer)?;
            let mut slot = LockScope::seeded(vec![]).map_err(failure)?;
            let destination = intent
                .resource_set
                .first()
                .ok_or_else(|| failure("land-compaction-intent-incomplete"))?;
            let p = merge_slot_params(repo, destination);
            acquire_or_busy(&mut slot, "merge-slot", &p, wait_ms, "merge-slot-busy")?;
            let scope = crate::refs::acquire_worktree_admin(
                repo,
                held(&slot)?,
                fgos_holder_lock::Wait::Ms(5000),
            )?;
            let authority = Authority {
                scope: &scope,
                binding: intent.authority_binding.clone(),
            };
            return Ok(wal
                .resume_compaction(id, &WalReader { driver: self, repo }, &intent, &authority)
                .err()
                .map(|e| vec![format!("land-compaction-deferred: {e}")])
                .unwrap_or_default());
        }
        let chain = wal.inspect(id)?;
        let OperationKind::Land(payload) = &chain.intent().kind else {
            return Err(failure("not-land-operation"));
        };
        if chain.intent().writer_identity != writer {
            return Err(failure("land-authority-mismatch"));
        }
        let discarded = matches!(
            chain.outcome(),
            Some(Outcome::AbandonedBeforeAttempt | Outcome::Loss { .. })
        );
        let reconciled = match chain.outcome() {
            Some(Outcome::Land { checkout, .. })
                if ["reconciled", "notApplicable"].contains(&checkout.as_str()) =>
            {
                true
            }
            _ if discarded => true,
            // A finished land whose main-checkout catch-up still lags: checkout
            // recovery works from the pinned oids, never from the candidate
            // worktree, so the worktree goes now; pins and journal stay.
            Some(Outcome::Land { .. }) => false,
            _ => {
                return Ok(vec![
                    "land-cleanup-deferred: checkout reconciliation pending".into(),
                ])
            }
        };
        let mut slot = LockScope::seeded(vec![]).map_err(failure)?;
        let p = merge_slot_params(repo, &payload.request.destination);
        acquire_or_busy(&mut slot, "merge-slot", &p, wait_ms, "merge-slot-busy")?;
        if let Some(deferred) = self.release_land_worktree(
            repo,
            &wal,
            &slot,
            payload,
            writer,
            id,
            acknowledgement,
            filesystem,
            discarded,
            false,
        )? {
            return Ok(vec![deferred]);
        }
        if !reconciled {
            return Ok(vec![
                "land-cleanup-deferred: checkout reconciliation pending".into(),
            ]);
        }
        let scope = crate::refs::acquire_worktree_admin(
            repo,
            held(&slot)?,
            fgos_holder_lock::Wait::Ms(5000),
        )?;
        let cleanup = || -> Result<()> {
            for (suffix, oid) in [
                ("source", &payload.candidate.source),
                ("target", &payload.candidate.target),
            ] {
                let pin =
                    RefName::parse(&format!("refs/fgos/git-operations/{id}/{suffix}/candidate"))
                        .map_err(failure)?;
                match crate::refs::direct(self, repo, &pin)? {
                    ExpectedTip::Absent => (),
                    ExpectedTip::Oid(actual) if actual.as_str() == oid => {
                        self.land_text(
                            repo,
                            &scope,
                            &durable_args(&["update-ref", "--no-deref", "-d", pin.as_str(), oid]),
                            &[],
                        )?;
                        if crate::refs::direct(self, repo, &pin)? != ExpectedTip::Absent {
                            return Err(recovery("land-pin-release-changed"));
                        }
                    }
                    _ => return Err(recovery("land-pin-release-changed")),
                }
                crate::refs::sync_refs(repo, &pin)?;
                filesystem
                    .checkpoint(if suffix == "source" {
                        "land-cleanup-source-pin"
                    } else {
                        "land-cleanup-target-pin"
                    })
                    .map_err(failure)?;
            }
            let terminal = wal.inspect(id)?;
            let admin = scope
                .handle("worktree-admin")
                .ok_or_else(|| failure("land-worktree-admin-missing"))?;
            crate::refs::release_pin(self, repo, admin, &wal, &terminal)?;
            let terminal = wal.inspect(id)?;
            let authority = Authority {
                scope: &scope,
                binding: chain.intent().authority_binding.clone(),
            };
            wal.compact(&terminal, &WalReader { driver: self, repo }, &authority)?;
            Ok(())
        };
        Ok(cleanup()
            .err()
            .map(|e| vec![format!("land-compaction-deferred: {}", e.cause)])
            .unwrap_or_default())
    }
}

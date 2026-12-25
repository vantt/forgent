//! Operation-owned sync of a pinned commit into a producer under continuous custody.
use crate::{
    refs::Authority,
    scoped_commit::{
        authority_gate, binding, checkout_resources, compact_matches, handle, is_store_path, paths,
        require_no_index_lock, root, scope,
    },
    wal::{self, Begin, Intent, OperationKind, Outcome, Phase, Tip, Wal},
    *,
};
use fgos_holder_lock::{BorrowedHandle, LockScope};
use serde::Serialize;
use std::fs;

/// The request digest Sync has always bound: its intent kind with the declared
/// bytes themselves rather than their blob OIDs, so ids compacted by earlier
/// releases still match their retry.
fn sync_request_digest(
    intent: &wal::SyncIntent,
    files: &[LandFile],
    writer: &str,
) -> Result<String> {
    #[derive(Serialize)]
    enum Kind<'a> {
        Sync(Request<'a>),
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Request<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        reference: Option<&'a str>,
        worktree: &'a str,
        head: &'a str,
        target: &'a str,
        message: &'a str,
        #[serde(skip_serializing_if = "<[LandFile]>::is_empty")]
        files: &'a [LandFile],
    }
    let kind = Kind::Sync(Request {
        reference: intent.reference.as_deref(),
        worktree: &intent.worktree,
        head: &intent.head,
        target: &intent.target,
        message: &intent.message,
        files,
    });
    Ok(wal::canonical_digest(&(&kind, writer))?)
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResult {
    pub warnings: Vec<String>,
    pub state: String,
    pub operation_id: String,
    pub head: String,
    pub target: String,
    pub resolver_grant: Vec<String>,
    pub commit: Option<CommitResult>,
    pub staged: Vec<String>,
    pub unexpected: Vec<String>,
    pub missing: Vec<String>,
}
fn info(
    id: &str,
    head: &str,
    target: &str,
    state: &str,
    resolver_grant: Vec<String>,
    commit: Option<CommitResult>,
) -> SyncResult {
    SyncResult {
        warnings: vec![],
        staged: vec![],
        unexpected: vec![],
        missing: vec![],
        operation_id: id.into(),
        head: head.into(),
        target: target.into(),
        state: state.into(),
        resolver_grant,
        commit,
    }
}
impl GitDriver {
    pub fn start_sync(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        target: &Oid,
        message: &str,
        writer: &str,
        id: &str,
    ) -> Result<SyncResult> {
        self.start_sync_inner(repo, held, target, message, &[], writer, id, false)
    }
    /// Prepare the same Sync operation, leaving its owned merge open so the
    /// consumer can verify before committing under continuous custody.
    /// `files` are the consumer's literal resolution bytes, applied and
    /// staged after the merge exactly as Land applies its declarations.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_sync(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        target: &Oid,
        message: &str,
        files: &[LandFile],
        writer: &str,
        id: &str,
    ) -> Result<SyncResult> {
        self.start_sync_inner(repo, held, target, message, files, writer, id, true)
    }
    #[allow(clippy::too_many_arguments)]
    fn start_sync_inner(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        target: &Oid,
        message: &str,
        files: &[LandFile],
        writer: &str,
        id: &str,
        prepare_only: bool,
    ) -> Result<SyncResult> {
        if root(repo)? == repo.trusted_main_root() {
            return Err(failure("sync-linked-worktree-required"));
        }
        crate::land::validate_declared_files(files, "sync")?;
        if message.is_empty() || message.contains('\0') || message.len() > 1024 * 1024 {
            return Err(failure("invalid-commit-message"));
        }
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let scope = scope(repo, held)?;
        let wal = Wal::open(repo)?;
        if let Some(compact) = wal.compacted(id)? {
            let intent = wal::SyncIntent {
                reference: compact.reference.clone(),
                worktree: root(repo)?.to_string_lossy().into(),
                head: compact.expected.clone(),
                target: target.as_str().into(),
                message: message.into(),
                files: vec![],
            };
            if compact.request != sync_request_digest(&intent, files, writer)? {
                return Err(failure("operation-id-reused"));
            }
            return self.continue_sync_scoped(repo, &scope, &wal, writer, id, false);
        }
        let declared = self.intent_files(repo, files)?;
        if wal.known_id(id)? {
            let previous = wal.inspect(id)?;
            let same = match &previous.intent().kind {
                OperationKind::Sync(payload) => {
                    payload.target == target.as_str()
                        && payload.message == message
                        && self.declared_blobs(repo, &payload.files)?
                            == self.declared_blobs(repo, &declared)?
                }
                _ => false,
            };
            if !same {
                return Err(failure("operation-id-reused"));
            }
            return self.continue_sync_scoped(repo, &scope, &wal, writer, id, false);
        }
        let symbolic =
            self.checkout_call(repo, &scope, &["symbolic-ref", "-q", "HEAD"], &[], false)?;
        if !symbolic.success {
            return Err(symbolic.error("sync-detached-head-refused"));
        }
        let reference = String::from_utf8(symbolic.stdout)
            .map_err(failure)?
            .trim()
            .to_owned();
        let admission_warnings = self.admit_checkout(repo, &scope, &wal, writer, id)?;
        if self.merge_head(repo, &scope)?.is_some() {
            return Err(failure("foreign-merge-head"));
        }
        let staged_before = self.staged(repo, &scope)?;
        if !staged_before.is_empty() {
            let mut error = failure("foreign-staged-index");
            error.detail = Some(Box::new(serde_json::json!({"stagedPaths": staged_before})));
            return Err(error);
        }
        let resolved = self.checkout_text(
            repo,
            &scope,
            &[
                "rev-parse",
                "--verify",
                &format!("{}^{{commit}}", target.as_str()),
            ],
        )?;
        if resolved != target.as_str() {
            return Err(failure("target-not-commit"));
        }
        let head = self.checkout_text(repo, &scope, &["rev-parse", "HEAD"])?;
        let head_oid = Oid::parse(&head, repo.object_format()).map_err(failure)?;
        if self.ancestry(repo, target, &head_oid)? {
            let mut receipt = info(id, &head, target.as_str(), "up-to-date", vec![], None);
            receipt.warnings = admission_warnings;
            return Ok(receipt);
        }
        let resources = checkout_resources(repo)?;
        crate::refs::admission(&wal, id, &resources)?;
        let binding = binding(handle(&scope, repo)?)?;
        let mut sync = wal::SyncIntent {
            reference: Some(reference),
            worktree: root(repo)?.to_string_lossy().into_owned(),
            head: head.clone(),
            target: target.as_str().into(),
            message: message.into(),
            files: vec![],
        };
        let request_digest = sync_request_digest(&sync, files, writer)?;
        sync.files = declared;
        let kind = OperationKind::Sync(Box::new(sync));
        let intent = Intent::of(
            &wal,
            repo,
            writer,
            (kind, request_digest),
            (resources, binding.clone()),
            (Tip::Oid(head.clone()), Tip::Oid(target.as_str().into())),
        );
        let authority = Authority {
            scope: &scope,
            binding,
        };
        let chain = match wal.begin(id, intent, &authority)? {
            Begin::Created(c) => c,
            _ => return Err(recovery("sync-recovery-required")),
        };
        let preparation = (|| {
            crate::refs::install_pin(self, repo, handle(&scope, repo)?, id, target)?;
            wal.append(&chain, Phase::Prepared).map_err(failure)
        })();
        let chain = match preparation {
            Ok(chain) => chain,
            Err(error) => {
                let pending = wal.inspect(id)?;
                if matches!(*pending.last_state(), Phase::Intent(_) | Phase::Prepared) {
                    let terminal =
                        wal.append(&pending, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                    self.compact_checkout(repo, &scope, &wal, &terminal)?;
                }
                return Err(error);
            }
        };
        let chain = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: chain.intent().expected.clone(),
                next: chain.intent().next.clone(),
            },
        )?;
        // Metadata only: preserve permission bits Git does not represent for
        // clean paths that a later hook may touch before abort.
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut clean_modes = std::collections::BTreeMap::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for path in self.tracked_inventory(repo, &scope)?.1 {
                match fs::symlink_metadata(root(repo)?.join(&path)) {
                    Ok(m) if m.is_file() && !m.file_type().is_symlink() => {
                        clean_modes.insert(path, m.permissions().mode());
                    }
                    Ok(_) => (),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(e) => return Err(failure(e)),
                }
            }
        }
        // Declared paths the checkout keeps absent before the merge stay absent.
        let mut absent = std::collections::BTreeSet::new();
        for file in files {
            match fs::symlink_metadata(root(repo)?.join(&file.path)) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    absent.insert(file.path.clone());
                }
                Err(e) => return Err(failure(e)),
                Ok(_) => (),
            }
        }
        let branch_changed = self.branch_changed_paths(repo, &scope, target.as_str())?;
        let out = self.checkout_call(
            repo,
            &scope,
            &[
                "merge",
                "--no-commit",
                "--no-ff",
                "--no-edit",
                "-q",
                target.as_str(),
            ],
            &[],
            false,
        )?;
        if self.merge_head(repo, &scope)?.as_deref() != Some(target.as_str()) {
            if self.merge_head(repo, &scope)?.is_some() {
                return Err(recovery("foreign-merge-head"));
            }
            let terminal = wal.append(
                &chain,
                Phase::Outcome(Outcome::CommitRejected {
                    cause: "merge-refused".into(),
                }),
            )?;
            self.compact_checkout(repo, &scope, &wal, &terminal)?;
            return Err(out.error("merge-refused"));
        }
        // Store paths stay on the producer's HEAD, never in a resolver grant.
        let mut touched = self.staged(repo, &scope)?;
        touched.extend(self.unmerged(repo, &scope)?);
        touched.sort();
        touched.dedup();
        // A consumer declaration replaces that restore for its own paths. A
        // store path only the trunk changed keeps the merged blob; only paths
        // the branch changed since the merge base return to the producer's HEAD.
        let store: Vec<_> = touched
            .into_iter()
            .filter(|p| is_store_path(p))
            .filter(|p| !files.iter().any(|f| f.path == *p))
            .filter(|p| branch_changed.as_ref().is_none_or(|set| set.contains(p)))
            .collect();
        if !store.is_empty() {
            self.stage_paths(
                repo,
                &scope,
                &["restore", "--source=HEAD", "--staged", "--worktree"],
                &store,
            )?;
        }
        self.apply_declared_files(repo, &scope, files, &absent)?;
        let conflicts = self.unmerged(repo, &scope)?;
        for p in &conflicts {
            if fgos_scope_literal(p).is_err()
                || p == ".git"
                || p.starts_with(".git/")
                || is_store_path(p)
            {
                self.abort_sync_scoped(repo, &scope, &wal, &chain, true)?;
                return Err(failure("unscopable-conflict-path"));
            }
        }
        let staged = self.staged(repo, &scope)?;
        let lists = wal::SyncLists {
            conflicts: conflicts.clone(),
            index_digest: self.sync_index_digest(repo, &scope, &conflicts)?,
            clean_modes: clean_modes
                .into_iter()
                .filter(|(p, _)| staged.contains(p) && !conflicts.contains(p))
                .collect(),
            staged: staged.clone(),
        };
        let state = self.record_sync_lists(repo, &scope, &wal, &chain, lists)?;
        let mut receipt = if conflicts.is_empty() && !prepare_only {
            self.finish_sync(repo, &scope, &wal, &state)
        } else {
            Ok(info(
                id,
                &head,
                target.as_str(),
                if conflicts.is_empty() {
                    "prepared"
                } else {
                    "conflicted-open"
                },
                conflicts,
                None,
            ))
        }?;
        receipt.staged = staged;
        receipt.warnings.extend(admission_warnings);
        Ok(receipt)
    }
    /// Records what the merge left: in the record itself when it fits one, else
    /// as a durable blob that is pinned before the record names it.
    fn record_sync_lists(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal,
        chain: &wal::Chain,
        lists: wal::SyncLists,
    ) -> Result<wal::Chain> {
        // The stored form is not checked again by the journal's transition.
        if !lists.is_valid() {
            return Err(recovery("sync-state-recovery-required"));
        }
        let index_digest = lists.index_digest.clone();
        let bytes =
            serde_json::to_vec(&serde_json::to_value(&lists).map_err(failure)?).map_err(failure)?;
        let listed = Phase::SyncState(lists);
        if wal::phase_fits(chain, &listed)? {
            return Ok(wal.append(chain, listed)?);
        }
        let blob = crate::publication::write_durable_object(
            repo,
            "blob",
            &bytes,
            |args, input| {
                let out = self.checkout_call(repo, scope, args, input, false)?;
                if out.success {
                    Ok(out.stdout)
                } else {
                    Err(out.error("sync-state-write-failed"))
                }
            },
            |_| Ok(()),
        )?;
        crate::refs::install_pin(
            self,
            repo,
            handle(scope, repo)?,
            &format!("{}/state", chain.last().operation_id),
            &blob,
        )?;
        Ok(wal.append(
            chain,
            Phase::SyncStateStored {
                blob: blob.as_str().into(),
                index_digest,
            },
        )?)
    }
    /// The lists a Sync recorded, from either step; `None` when it recorded
    /// none. A stored blob that is gone or does not validate needs recovery.
    pub(crate) fn sync_lists(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        chain: &wal::Chain,
    ) -> Result<Option<wal::SyncLists>> {
        let Some(phase) = chain
            .records()
            .iter()
            .map(|r| &r.phase)
            .find(|p| p.is_sync_state())
        else {
            return Ok(None);
        };
        let (blob, index_digest) = match phase {
            Phase::SyncState(lists) => return Ok(Some(lists.clone())),
            Phase::SyncStateStored { blob, index_digest } => (blob, index_digest),
            _ => return Ok(None),
        };
        let invalid = || recovery("sync-state-recovery-required");
        // The writer stores any size, so the read accepts the size Git reports.
        let size = self.checkout_call(repo, scope, &["cat-file", "-s", blob], &[], false)?;
        let size: usize = String::from_utf8_lossy(&size.stdout)
            .trim()
            .parse()
            .ok()
            .filter(|_| size.success)
            .ok_or_else(invalid)?;
        let out =
            self.checkout_call_within(repo, scope, &["cat-file", "blob", blob], &[], false, size)?;
        if !out.success {
            return Err(invalid());
        }
        // The id is the content's hash: hash what was read, so damage shows.
        let read = self.checkout_call(
            repo,
            scope,
            &["hash-object", "--stdin", "--no-filters"],
            &out.stdout,
            false,
        )?;
        let lists: wal::SyncLists = serde_json::from_slice(&out.stdout).map_err(|_| invalid())?;
        if !read.success
            || String::from_utf8_lossy(&read.stdout).trim() != blob
            || lists.index_digest != *index_digest
            || !lists.is_valid()
        {
            return Err(invalid());
        }
        Ok(Some(lists))
    }
    /// Paths the producer's HEAD changed since its merge base with the target;
    /// `None` when the histories share no base, so every store path restores.
    /// Limited to `.fgos` so a non-UTF-8 path elsewhere cannot fail the sync.
    /// Rename detection is off and not matched to the merge's: a trunk rename
    /// of a branch-edited store file is accepted as rare.
    fn branch_changed_paths(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        target: &str,
    ) -> Result<Option<std::collections::BTreeSet<String>>> {
        let base = self.checkout_call(repo, scope, &["merge-base", "HEAD", target], &[], false)?;
        if !base.success {
            return Ok(None);
        }
        let base = String::from_utf8_lossy(&base.stdout).trim().to_string();
        let bytes = self.checkout_bytes(
            repo,
            scope,
            &[
                "diff",
                "--name-only",
                "--no-renames",
                "--no-relative",
                "-z",
                base.as_str(),
                "HEAD",
                "--",
                ".fgos",
            ],
        )?;
        Ok(Some(
            super::scoped_commit::paths(&bytes)?.into_iter().collect(),
        ))
    }
    /// Apply consumer declarations after the merge. A skip-worktree path (as
    /// Worktree creation leaves `.fgos`) changes in the index only, and when
    /// it was absent before the merge it is absent again afterwards; any other
    /// path is written and staged as Land does, an absence by index removal.
    fn apply_declared_files(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        files: &[LandFile],
        absent: &std::collections::BTreeSet<String>,
    ) -> Result<()> {
        for file in files {
            let entry = self.checkout_bytes(
                repo,
                scope,
                &[
                    "--literal-pathspecs",
                    "ls-files",
                    "-v",
                    "-z",
                    "--",
                    &file.path,
                ],
            )?;
            let skipped = matches!(entry.first(), Some(b'S' | b's'));
            let path = std::slice::from_ref(&file.path);
            let index = |flag: &str| -> Result<()> {
                let input = format!("{}\0", file.path);
                let out = self.checkout_call(
                    repo,
                    scope,
                    &["update-index", flag, "-z", "--stdin"],
                    input.as_bytes(),
                    false,
                )?;
                if out.success {
                    Ok(())
                } else {
                    Err(out.error("sync-file-staging-failed"))
                }
            };
            match (&file.bytes, skipped) {
                (Some(bytes), true) => {
                    let blob = self.checkout_call(
                        repo,
                        scope,
                        &["hash-object", "-w", "--stdin"],
                        bytes,
                        false,
                    )?;
                    if !blob.success {
                        return Err(blob.error("sync-file-staging-failed"));
                    }
                    let oid = String::from_utf8(blob.stdout).map_err(failure)?;
                    let info = format!("100644 {}\t{}\0", oid.trim(), file.path);
                    let out = self.checkout_call(
                        repo,
                        scope,
                        &["update-index", "-z", "--index-info"],
                        info.as_bytes(),
                        false,
                    )?;
                    if !out.success {
                        return Err(out.error("sync-file-staging-failed"));
                    }
                    index("--skip-worktree")?;
                    if absent.contains(&file.path) {
                        match fs::remove_file(root(repo)?.join(&file.path)) {
                            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                                return Err(failure(e))
                            }
                            _ => (),
                        }
                    }
                }
                (None, true) => index("--force-remove")?,
                (Some(_), false) => {
                    crate::land::write_declared_file(root(repo)?, file, "sync")?;
                    self.stage_paths(repo, scope, &["add", "-f", "-A"], path)?;
                }
                (None, false) => {
                    crate::land::write_declared_file(root(repo)?, file, "sync")?;
                    self.stage_paths(
                        repo,
                        scope,
                        &["rm", "-q", "--cached", "--ignore-unmatch"],
                        path,
                    )?;
                }
            }
        }
        Ok(())
    }
    fn sync_index_digest(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        conflicts: &[String],
    ) -> Result<String> {
        let bytes = self.checkout_bytes(repo, scope, &["ls-files", "--stage", "-z"])?;
        let mut entries = vec![];
        for record in bytes.split(|b| *b == 0).filter(|r| !r.is_empty()) {
            let tab = record
                .iter()
                .position(|b| *b == b'\t')
                .ok_or_else(|| failure("index-record-invalid"))?;
            let path = fgos_write_scope::path_text(&record[tab + 1..]).map_err(failure)?;
            if !conflicts.iter().any(|p| p == path) {
                entries.push(record.to_vec());
            }
        }
        wal::canonical_digest(&entries).map_err(failure)
    }
    pub(crate) fn unmerged(&self, repo: &RepoHandle, scope: &LockScope<'_>) -> Result<Vec<String>> {
        paths(&self.checkout_bytes(
            repo,
            scope,
            &[
                "diff",
                "--name-only",
                "--no-relative",
                "--diff-filter=U",
                "-z",
            ],
        )?)
    }
    pub fn inspect_sync<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
    ) -> Result<SyncResult> {
        let authority = authority.into();
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let mut scope = scope(repo, held)?;
        crate::recovery::leaf(&mut scope, repo)?;
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        let mut result =
            self.continue_sync_scoped(repo, &scope, &wal, authority.authority, id, false)?;
        if let Some(recorder) = authority.recorder {
            result.warnings.push(format!("recovered by {recorder}"));
        }
        Ok(result)
    }
    pub fn continue_sync(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        writer: &str,
        id: &str,
    ) -> Result<SyncResult> {
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let scope = scope(repo, held)?;
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        self.continue_sync_scoped(repo, &scope, &wal, writer, id, true)
    }
    /// Explicit commit-only retry of an observed rejection uses a new WAL id.
    /// Never replay an unknown attempt or merge again over resolver bytes.
    pub fn retry_sync_commit(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        writer: &str,
        id: &str,
        next_id: &str,
    ) -> Result<SyncResult> {
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let scope = scope(repo, held)?;
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        let prior_compact = wal.compacted(id)?;
        let prior_chain = if prior_compact.is_none() {
            Some(wal.inspect(id)?)
        } else {
            None
        };
        let prior_request = prior_compact
            .as_ref()
            .map(|p| p.request.as_str())
            .unwrap_or_else(|| {
                prior_chain
                    .as_ref()
                    .unwrap()
                    .intent()
                    .request_digest
                    .as_str()
            });
        if let Some(next) = wal.compacted(next_id)? {
            if next.request != prior_request {
                return Err(failure("operation-id-reused"));
            }
            return self.continue_sync_scoped(repo, &scope, &wal, writer, next_id, true);
        }
        if wal.known_id(next_id)? {
            let next = wal.inspect(next_id)?;
            if next.intent().request_digest != prior_request {
                return Err(failure("operation-id-reused"));
            }
            if !matches!(
                next.last_state(),
                Phase::Intent(_) | Phase::Prepared | Phase::TargetAttempt { .. }
            ) {
                return self
                    .continue_sync_scoped(repo, &scope, &wal, writer, next_id, true)
                    .map_err(|mut e| {
                        e.operation_id = Some(next_id.into());
                        e
                    });
            }
        }
        let state = self.continue_sync_scoped(repo, &scope, &wal, writer, id, false)?;
        if state.state != "rejected-open" {
            return Err(failure("sync-observed-rejection-required"));
        }
        let prior = prior_chain.ok_or_else(|| failure("sync-observed-rejection-required"))?;
        if !matches!(prior.outcome(), Some(Outcome::CommitRejected { cause }) if ["commit-rejected", "hook-refused", "hook-rejected"].contains(&cause.as_str()))
        {
            return Err(recovery("sync-commit-effect-unknown"));
        }
        let recorded = self
            .sync_lists(repo, &scope, &prior)?
            .ok_or_else(|| recovery("sync-state-recovery-required"))?;
        let authority = Authority {
            scope: &scope,
            binding: binding(handle(&scope, repo)?)?,
        };
        let mut next = if wal.known_id(next_id)? {
            let next = wal.inspect(next_id)?;
            if next.intent() != prior.intent() {
                return Err(failure("operation-id-reused"));
            }
            if !matches!(
                next.last_state(),
                Phase::Intent(_) | Phase::Prepared | Phase::TargetAttempt { .. }
            ) {
                return self
                    .continue_sync_scoped(repo, &scope, &wal, writer, next_id, true)
                    .map_err(|mut e| {
                        e.operation_id = Some(next_id.into());
                        e
                    });
            }
            next
        } else {
            match wal.begin(next_id, prior.intent().clone(), &authority)? {
                Begin::Created(c) => c,
                _ => return Err(recovery("sync-recovery-required")),
            }
        };
        if matches!(next.last_state(), Phase::Intent(_)) {
            crate::refs::install_pin(
                self,
                repo,
                handle(&scope, repo)?,
                next_id,
                &Oid::parse(&state.target, repo.object_format()).map_err(failure)?,
            )?;
            next = wal.append(&next, Phase::Prepared)?;
        }
        if matches!(next.last_state(), Phase::Prepared) {
            next = wal.append(
                &next,
                Phase::TargetAttempt {
                    prior_target_attempt: None,
                    expected: next.intent().expected.clone(),
                    next: next.intent().next.clone(),
                },
            )?;
        }
        // Listed or stored is decided again: a longer id can cross the bound.
        next = self.record_sync_lists(repo, &scope, &wal, &next, recorded)?;
        self.finish_sync(repo, &scope, &wal, &next)
            .map_err(|mut e| {
                e.operation_id = Some(next_id.into());
                e
            })
    }
    pub(crate) fn continue_sync_scoped(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal,
        writer: &str,
        id: &str,
        finish: bool,
    ) -> Result<SyncResult> {
        if let Some(compact) = wal.compacted(id)? {
            let intent = Intent::of(
                wal,
                repo,
                writer,
                (
                    OperationKind::Sync(Box::new(wal::SyncIntent {
                        reference: compact.reference.clone(),
                        worktree: root(repo)?.to_string_lossy().into(),
                        head: compact.expected.clone(),
                        target: compact.next.clone(),
                        message: String::new(),
                        files: vec![],
                    })),
                    compact.request.clone(),
                ),
                (checkout_resources(repo)?, binding(handle(scope, repo)?)?),
                (
                    Tip::Oid(compact.expected.clone()),
                    Tip::Oid(compact.next.clone()),
                ),
            );
            if !compact_matches(&compact, &intent, repo)? {
                return Err(failure("sync-authority-mismatch"));
            }
            let outcome = compact.outcome()?;
            if let Outcome::CommitRejected { cause } = &outcome {
                if cause == "foreign-checkout-effect-unknown" {
                    return Err(recovery(cause));
                }
            }
            let state = match &outcome {
                Outcome::Commit { .. } => "done",
                Outcome::CommitRejected { cause } if cause == "merged-outside" => "done",
                Outcome::CommitRejected { cause } => cause.as_str(),
                Outcome::AbandonedBeforeAttempt => "not-started",
                _ => "lost",
            }
            .to_owned();
            let commit = match outcome {
                Outcome::Commit {
                    observed,
                    contract_violation,
                } => Some(CommitResult::committed(
                    repo,
                    &observed,
                    self.changed_paths(repo, scope, &compact.expected, &observed)?,
                    contract_violation,
                    (id, vec![]),
                )?),
                _ => None,
            };
            return Ok(info(
                id,
                &compact.expected,
                &compact.next,
                &state,
                vec![],
                commit,
            ));
        }
        let chain = wal.inspect(id)?;
        let OperationKind::Sync(payload) = &chain.intent().kind else {
            return Err(failure("not-sync-operation"));
        };
        let wal::SyncIntent {
            worktree,
            head,
            target,
            ..
        } = payload.as_ref();
        authority_gate(
            repo,
            scope,
            chain.intent(),
            (Some(worktree), Some(writer)),
            "sync-authority-mismatch",
        )?;
        if let Some(Outcome::CommitRejected { cause }) = chain.outcome() {
            if cause == "foreign-checkout-effect-unknown" {
                return Err(recovery(cause));
            }
        }
        let now = self.checkout_text(repo, scope, &["rev-parse", "HEAD"])?;
        let merge = self.merge_head(repo, scope)?;
        if let Some(Outcome::Commit {
            observed,
            contract_violation,
        }) = chain.outcome()
        {
            return Ok(info(
                id,
                head,
                target,
                "done",
                vec![],
                Some(CommitResult::committed(
                    repo,
                    observed,
                    self.changed_paths(repo, scope, head, observed)?,
                    *contract_violation,
                    (id, vec![]),
                )?),
            ));
        }
        if chain.outcome().is_some() {
            if merge.is_some() {
                // A rejected commit can leave our merge open. A terminal
                // refusal is not evidence that no checkout effect remains.
                if let Some(Outcome::CommitRejected { cause }) = chain.outcome() {
                    if ([
                        "hook-rejected",
                        "hook-refused",
                        "commit-rejected",
                        "sync-commit-effect-unknown",
                    ]
                    .contains(&cause.as_str()))
                        && merge.as_ref() == Some(target)
                        && &now == head
                    {
                        let conflicts = self
                            .sync_lists(repo, scope, &chain)?
                            .map(|lists| lists.conflicts)
                            .unwrap_or_default();
                        return Ok(info(id, head, target, "rejected-open", conflicts, None));
                    }
                }
                return Err(recovery("sync-rejected-merge-recovery-required"));
            }
            let state = match chain.outcome() {
                Some(Outcome::CommitRejected { cause }) if cause == "merged-outside" => "done",
                Some(Outcome::CommitRejected { cause }) => cause.as_str(),
                Some(Outcome::AbandonedBeforeAttempt) => "not-started",
                _ => "lost",
            };
            return Ok(info(id, head, target, state, vec![], None));
        }
        // A commit may have moved HEAD and then died before its receipt.
        // Never infer a safe retry from HEAD equality (including ABA).
        if let Phase::SyncCommitAttempt { .. } = chain.last_state() {
            let current_reference =
                self.checkout_text(repo, scope, &["symbolic-ref", "-q", "HEAD"])?;
            let reference = payload
                .reference
                .as_ref()
                .ok_or_else(|| recovery("sync-reference-unrecorded"))?;
            if reference != &current_reference {
                return Err(recovery("checkout-reference-changed"));
            }
            fgos_holder_lock::validate_quiescent(handle(scope, repo)?).map_err(failure)?;
            require_no_index_lock(&repo.git_dir)?;
            let reference = self.checkout_text(repo, scope, &["symbolic-ref", "-q", "HEAD"])?;
            let outcome = if let Some((observed, contract_violation)) =
                self.observe_checkout_commit(repo, scope, wal, &chain)?
            {
                crate::refs::sync_refs(repo, &RefName::parse(&reference).map_err(failure)?)?;
                Outcome::Commit {
                    observed,
                    contract_violation,
                }
            } else if &now == head {
                Outcome::CommitRejected {
                    cause: "sync-commit-effect-unknown".into(),
                }
            } else {
                return Err(recovery("sync-commit-attempt-recovery-required"));
            };
            let terminal = wal.append(&chain, Phase::Outcome(outcome))?;
            let warnings = if merge.is_none() {
                self.compact_checkout_warning(repo, scope, wal, &terminal)
            } else {
                vec![]
            };
            let mut receipt = self.continue_sync_scoped(repo, scope, wal, writer, id, false)?;
            receipt.warnings.extend(warnings);
            return Ok(receipt);
        }
        if merge.is_none() {
            fgos_holder_lock::validate_quiescent(handle(scope, repo)?).map_err(failure)?;
            if matches!(chain.last_state(), Phase::TargetAttempt { .. })
                && &now == head
                && self.staged(repo, scope)?.is_empty()
                && self.unmerged(repo, scope)?.is_empty()
            {
                require_no_index_lock(&repo.git_dir)?;
                let terminal = wal.append(
                    &chain,
                    Phase::Outcome(Outcome::CommitRejected {
                        cause: "merge-effect-unknown".into(),
                    }),
                )?;
                let mut receipt = info(id, head, target, "merge-effect-unknown", vec![], None);
                receipt.warnings = self.compact_checkout_warning(repo, scope, wal, &terminal);
                return Ok(receipt);
            }
            if matches!(chain.last_state(), Phase::Intent(_) | Phase::Prepared) {
                let terminal =
                    wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                let mut receipt = info(id, head, target, "not-started", vec![], None);
                receipt.warnings = self.compact_checkout_warning(repo, scope, wal, &terminal);
                return Ok(receipt);
            }
            if self.ancestry(
                repo,
                &Oid::parse(target, repo.object_format()).map_err(failure)?,
                &Oid::parse(&now, repo.object_format()).map_err(failure)?,
            )? {
                let terminal = wal.append(
                    &chain,
                    Phase::Outcome(Outcome::CommitRejected {
                        cause: "merged-outside".into(),
                    }),
                )?;
                let mut receipt = info(id, head, target, "done", vec![], None);
                receipt.warnings = self.compact_checkout_warning(repo, scope, wal, &terminal);
                return Ok(receipt);
            }
            if &now == head {
                let terminal = wal.append(
                    &chain,
                    Phase::Outcome(Outcome::CommitRejected {
                        cause: "conflict-aborted".into(),
                    }),
                )?;
                let mut receipt = info(id, head, target, "not-started", vec![], None);
                receipt.warnings = self.compact_checkout_warning(repo, scope, wal, &terminal);
                return Ok(receipt);
            }
            return Ok(info(
                id,
                head,
                target,
                if &now == head { "not-started" } else { "lost" },
                vec![],
                None,
            ));
        }
        if merge.as_ref() != Some(target) || &now != head {
            return Err(failure("foreign-merge-head"));
        }
        let recorded = if chain.last_state().is_sync_state() {
            self.sync_lists(repo, scope, &chain)?
        } else {
            None
        };
        let conflicts = match (recorded, chain.last_state()) {
            (Some(lists), _) => lists.conflicts,
            (None, Phase::TargetAttempt { .. }) if !finish => {
                return Ok(info(
                    id,
                    head,
                    target,
                    "in-progress",
                    self.unmerged(repo, scope)?,
                    None,
                ))
            }
            _ => return Err(recovery("sync-state-recovery-required")),
        };
        if finish {
            self.finish_sync(repo, scope, wal, &chain)
        } else {
            let mut receipt = info(id, head, target, "in-progress", conflicts, None);
            receipt.staged = self.staged(repo, scope)?;
            Ok(receipt)
        }
    }
    fn finish_sync(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal,
        chain: &wal::Chain,
    ) -> Result<SyncResult> {
        let OperationKind::Sync(payload) = &chain.intent().kind else {
            return Err(failure("not-sync-operation"));
        };
        let wal::SyncIntent {
            head,
            target,
            message,
            ..
        } = payload.as_ref();
        let lists = if chain.last_state().is_sync_state() {
            self.sync_lists(repo, scope, chain)?
        } else {
            None
        };
        let Some(wal::SyncLists {
            conflicts,
            staged,
            index_digest,
            ..
        }) = &lists
        else {
            return Err(recovery("sync-state-recovery-required"));
        };
        if self.sync_index_digest(repo, scope, conflicts)? != *index_digest {
            let mut error = failure("sync-index-changed");
            let unexpected: Vec<_> = self
                .staged(repo, scope)?
                .into_iter()
                .filter(|p| !staged.contains(p) && !conflicts.contains(p))
                .collect();
            error.detail = Some(Box::new(serde_json::json!({"unexpected":unexpected})));
            return Err(error);
        }
        let mut marked = vec![];
        for p in conflicts {
            let path = root(repo)?.join(p);
            match fs::symlink_metadata(&path) {
                Ok(m) if m.is_file() => {
                    if has_conflict_markers(&fs::read(path).map_err(failure)?) {
                        marked.push(p.clone());
                    }
                }
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(failure(e)),
            }
        }
        if !marked.is_empty() {
            let mut error = failure("conflict-markers");
            error.detail = Some(Box::new(serde_json::json!({"paths": marked})));
            return Err(error);
        }
        let mut allowed = staged.clone();
        allowed.extend(conflicts.clone());
        allowed.sort();
        allowed.dedup();
        if self
            .staged(repo, scope)?
            .iter()
            .any(|p| !allowed.contains(p))
        {
            return Err(failure("foreign-staged-index"));
        }
        let before = self.staged(repo, scope)?;
        self.stage_paths(repo, scope, &["add", "-A"], conflicts)?;
        if !self.unmerged(repo, scope)?.is_empty() {
            return Err(failure("staged-set-mismatch"));
        }
        let actual_staged = self.staged(repo, scope)?;
        let unexpected: Vec<_> = actual_staged
            .iter()
            .filter(|p| !allowed.contains(p))
            .cloned()
            .collect();
        if !unexpected.is_empty() {
            let own: Vec<_> = unexpected
                .iter()
                .filter(|p| !before.contains(p))
                .cloned()
                .collect();
            self.stage_paths(repo, scope, &["reset", "-q", "HEAD"], &own)?;
            let mut error = failure("staged-set-mismatch");
            error.detail = Some(Box::new(serde_json::json!({"unexpected": unexpected})));
            return Err(error);
        }
        let tree = self.checkout_text(repo, scope, &["write-tree"])?;
        let attempted = wal.append(chain, Phase::SyncCommitAttempt { tree: tree.clone() })?;
        let out = self.commit_message(repo, scope, message)?;
        let observed = self.checkout_text(repo, scope, &["rev-parse", "HEAD"])?;
        if &observed == head {
            if !out.success {
                let error = self.checkout_commit_failure(repo, scope, out)?;
                wal.append(
                    &attempted,
                    Phase::Outcome(Outcome::CommitRejected {
                        cause: error.cause.clone(),
                    }),
                )?;
                return Err(error);
            }
            return Err(recovery("sync-commit-effect-unknown"));
        }
        let parents =
            self.checkout_text(repo, scope, &["rev-list", "--parents", "-n", "1", "HEAD"])?;
        let files = self.changed_paths(repo, scope, head, &observed)?;
        let violation = !out.success
            || parents.split_whitespace().skip(1).collect::<Vec<_>>()
                != vec![head.as_str(), target.as_str()]
            || self.checkout_text(repo, scope, &["rev-parse", "HEAD^{tree}"])? != tree
            || files != actual_staged;
        let reference = self.checkout_text(repo, scope, &["symbolic-ref", "-q", "HEAD"])?;
        crate::refs::sync_refs(repo, &RefName::parse(&reference).map_err(failure)?)?;
        let terminal = wal.append(
            &attempted,
            Phase::Outcome(Outcome::Commit {
                observed: observed.clone(),
                contract_violation: violation,
            }),
        )?;
        let warnings = self.compact_checkout_warning(repo, scope, wal, &terminal);
        let mut receipt = info(
            &chain.last().operation_id,
            head,
            target,
            "done",
            vec![],
            Some(CommitResult::committed(
                repo,
                &observed,
                files,
                violation,
                (&chain.last().operation_id, vec![]),
            )?),
        );
        receipt.warnings = warnings;
        receipt.staged = actual_staged.clone();
        receipt.unexpected = receipt
            .commit
            .as_ref()
            .unwrap()
            .files
            .iter()
            .filter(|p| !actual_staged.contains(p))
            .cloned()
            .collect();
        receipt.missing = actual_staged
            .iter()
            .filter(|p| !receipt.commit.as_ref().unwrap().files.contains(p))
            .cloned()
            .collect();
        Ok(receipt)
    }
    pub fn abort_sync(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        writer: &str,
        id: &str,
    ) -> Result<SyncResult> {
        self.abort_sync_keeping(repo, held, writer, id, true)
    }
    /// [`Self::abort_sync`], but the conflicted files go back to the branch's own instead of keeping the resolver's
    /// bytes: a caller that will not finish them would otherwise be left with dirt that refuses its next merge.
    pub fn abort_sync_discarding(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        writer: &str,
        id: &str,
    ) -> Result<SyncResult> {
        self.abort_sync_keeping(repo, held, writer, id, false)
    }
    fn abort_sync_keeping(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        writer: &str,
        id: &str,
        keep_resolutions: bool,
    ) -> Result<SyncResult> {
        let operation_repo = self.checkout_repository(repo)?;
        let repo = &operation_repo;
        let scope = scope(repo, held)?;
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        let state = self.continue_sync_scoped(repo, &scope, &wal, writer, id, false)?;
        if state.state == "done"
            || state.state == "not-started"
            || state.state == "conflict-aborted"
        {
            return Ok(state);
        }
        if state.state != "in-progress" && state.state != "rejected-open" {
            return Err(failure("sync-merge-lost"));
        }
        let chain = wal.inspect(id)?;
        let warnings = self.abort_sync_scoped(repo, &scope, &wal, &chain, keep_resolutions)?;
        let mut receipt = info(
            id,
            &state.head,
            &state.target,
            "conflict-aborted",
            vec![],
            None,
        );
        receipt.warnings = warnings;
        Ok(receipt)
    }
    fn abort_sync_scoped(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal,
        chain: &wal::Chain,
        keep_resolutions: bool,
    ) -> Result<Vec<String>> {
        let OperationKind::Sync(payload) = &chain.intent().kind else {
            return Err(failure("not-sync-operation"));
        };
        let wal::SyncIntent { head, target, .. } = payload.as_ref();
        if self.merge_head(repo, scope)?.as_ref() != Some(target)
            || self.checkout_text(repo, scope, &["rev-parse", "HEAD"])? != *head
        {
            return Err(failure("foreign-merge-head"));
        }
        let mut owned = self.staged(repo, scope)?;
        owned.extend(self.unmerged(repo, scope)?);
        owned.sort();
        owned.dedup();
        let recorded = self.sync_lists(repo, scope, chain)?;
        if let Some(lists) = &recorded {
            if owned
                .iter()
                .any(|p| !lists.conflicts.contains(p) && !lists.staged.contains(p))
            {
                return Err(failure("foreign-staged-index"));
            }
        }
        // Preserve resolver bytes only on recorded conflict paths. All clean
        // merge paths came from the target; Git refused to overwrite local dirt.
        let (conflicts, modes) = recorded
            .map(|lists| (lists.conflicts, lists.clean_modes))
            .unwrap_or_default();
        let clean: Vec<_> = owned
            .iter()
            .filter(|p| !conflicts.contains(p))
            .cloned()
            .collect();
        let mut failed = false;
        for p in &clean {
            failed |= self
                .stage_paths(
                    repo,
                    scope,
                    &["restore", "--source=HEAD", "--staged", "--worktree"],
                    std::slice::from_ref(p),
                )
                .is_err();
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for (p, mode) in &modes {
                let path = root(repo)?.join(p);
                if fs::symlink_metadata(&path)
                    .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
                {
                    failed |= fs::set_permissions(path, fs::Permissions::from_mode(*mode)).is_err();
                } else {
                    failed = true;
                }
            }
        }
        #[cfg(not(unix))]
        let _ = modes;
        failed |= self
            .stage_paths(repo, scope, &["reset", "-q", "HEAD"], &conflicts)
            .is_err();
        if !keep_resolutions {
            // The index now says what HEAD holds: a tracked path gets HEAD's bytes back, a path the branch does not
            // have (deleted here, changed by the target) is the file the merge wrote, and goes.
            for p in &conflicts {
                let one = std::slice::from_ref(p);
                if self
                    .checkout_text(repo, scope, &["ls-files", "--", p])?
                    .is_empty()
                {
                    failed |= match fs::remove_file(root(repo)?.join(p)) {
                        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
                        Ok(()) => false,
                    };
                } else {
                    failed |= self
                        .stage_paths(
                            repo,
                            scope,
                            &["restore", "--source=HEAD", "--worktree"],
                            one,
                        )
                        .is_err();
                }
            }
        }
        if failed {
            return Err(recovery("commit-worktree-restore-required"));
        }
        self.checkout_bytes(repo, scope, &["merge", "--quit"])?;
        let terminal = if chain.outcome().is_some() {
            chain.clone()
        } else {
            wal.append(
                chain,
                Phase::Outcome(Outcome::CommitRejected {
                    cause: "conflict-aborted".into(),
                }),
            )?
        };
        Ok(self.compact_checkout_warning(repo, scope, wal, &terminal))
    }
}
fn has_conflict_markers(bytes: &[u8]) -> bool {
    if bytes.contains(&0) {
        return false;
    }
    bytes.split(|b| *b == b'\n').any(|line| {
        let Some(first @ (b'<' | b'>' | b'|')) = line.first() else {
            return false;
        };
        let n = line.iter().take_while(|b| *b == first).count();
        n >= 7 && line.get(n).is_none_or(u8::is_ascii_whitespace)
    })
}
#[cfg(test)]
mod tests {
    use super::has_conflict_markers;
    #[test]
    fn markers_include_tabs_and_diff3_but_skip_binary() {
        for m in [b"<<<<<<<\tleft".as_slice(), b"|||||||| base", b">>>>>>>"] {
            assert!(has_conflict_markers(m));
        }
        assert!(!has_conflict_markers(b"\0<<<<<<< left"));
    }
    /// Earlier releases hashed the intent kind with the bytes in it; an id they
    /// compacted must still match the same request retried now.
    #[test]
    fn request_digest_still_hashes_the_declared_bytes_form() {
        use crate::{wal, LandFile};
        let files = vec![
            LandFile {
                path: "store".into(),
                bytes: Some(b"resolution\n".to_vec()),
            },
            LandFile {
                path: "gone".into(),
                bytes: None,
            },
        ];
        let mut intent = wal::SyncIntent {
            reference: Some("refs/heads/producer".into()),
            worktree: "/tree".into(),
            head: "a".repeat(40),
            target: "b".repeat(40),
            message: "sync".into(),
            files: vec![],
        };
        let digest = super::sync_request_digest(&intent, &files, "writer").unwrap();
        intent.files = files.into_iter().map(wal::IntentFile::Bytes).collect();
        let earlier = wal::OperationKind::Sync(Box::new(intent));
        assert_eq!(
            digest,
            wal::canonical_digest(&(&earlier, "writer")).unwrap()
        );
    }
}

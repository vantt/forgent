//! Publication backend. Every Git child, including observations and transport,
//! passes through the driver's bounded borrowed door. No checkout or index.
use crate::driver::Output;
use crate::wal::{
    self, AuthorityAdmission, Begin, FileSystem, Intent, ObservedRef, Outcome, Phase,
    PublicationAuthority, Recovery, RecoveryReader, Tip, Wal, WalError,
};
use crate::*;
use fgos_holder_lock::Handle;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn text(bytes: &[u8]) -> Result<&str> {
    std::str::from_utf8(bytes).map_err(|_| failure("git-protocol-invalid-utf8"))
}
fn tip(t: &ExpectedTip) -> Tip {
    match t {
        ExpectedTip::Absent => Tip::Absent,
        ExpectedTip::Oid(o) => Tip::Oid(o.as_str().into()),
    }
}
fn expected(t: &Tip, format: ObjectFormat) -> Result<ExpectedTip> {
    Ok(match t {
        Tip::Absent => ExpectedTip::Absent,
        Tip::Oid(s) => ExpectedTip::Oid(Oid::parse(s, format).map_err(|_| failure("invalid-oid"))?),
    })
}
fn own_ref(name: &RefName) -> bool {
    [
        "refs/fgos/events/",
        "refs/fgos/local-events/",
        "refs/fgos/branch-events/",
        "refs/fgos/mail-bodies/",
        "refs/fgos/claims/",
        "refs/fgos/presence/",
    ]
    .iter()
    .any(|p| name.as_str().starts_with(p))
}
/// A mail-body ref is reset to a new root by its owner, so its push is a leased
/// replace; every other granted ref only ever fast-forwards.
fn is_mail_body_ref(name: &str) -> bool {
    name.starts_with("refs/fgos/mail-bodies/")
}

/// Trusted caller binds its acquired event-seal to one stream/ref and writer.
/// `resource_path` is the Event Store's resolved seal resource, never a worker
/// request path. No fd or boolean can construct this authority.
pub struct HolderAuthority<'a> {
    handle: &'a mut Handle,
    common: PathBuf,
    repo_identity: String,
    reference: RefName,
    writer: String,
    binding: String,
    not_sync: std::marker::PhantomData<std::cell::Cell<()>>,
}
impl<'a> HolderAuthority<'a> {
    pub fn new(
        repo: &RepoHandle,
        handle: &'a mut Handle,
        resource_path: &Path,
        reference: RefName,
        writer: &str,
    ) -> Result<Self> {
        Self::bind(repo, handle, resource_path, reference, writer, false)
    }
    /// Explicit trusted one-time legacy import grant. It does not grant any
    /// mirror, branch or machine ref besides refs/fgos/legacy.
    pub fn legacy_import(
        repo: &RepoHandle,
        handle: &'a mut Handle,
        resource_path: &Path,
        writer: &str,
    ) -> Result<Self> {
        Self::bind(
            repo,
            handle,
            resource_path,
            RefName::parse("refs/fgos/legacy").expect("literal ref"),
            writer,
            true,
        )
    }
    fn bind(
        repo: &RepoHandle,
        handle: &'a mut Handle,
        resource_path: &Path,
        reference: RefName,
        writer: &str,
        legacy: bool,
    ) -> Result<Self> {
        fgos_holder_lock::validate(handle)
            .map_err(|e| failure(format!("publication-borrow-unavailable: {e}")))?;
        if handle.name() != "event-seal"
            || writer.is_empty()
            || !(own_ref(&reference) || (legacy && reference.as_str() == "refs/fgos/legacy"))
            || fs::canonicalize(resource_path)
                .map_err(|_| failure("publication-borrow-unavailable"))?
                != fs::canonicalize(handle.path())
                    .map_err(|_| failure("publication-borrow-unavailable"))?
        {
            return Err(failure("publication-borrow-unavailable"));
        }
        let wal = Wal::open(repo)?;
        let binding = wal::canonical_digest(&(
            wal.repository_identity(),
            handle.name(),
            fs::canonicalize(resource_path)
                .map_err(|_| failure("publication-borrow-unavailable"))?,
            reference.as_str(),
            writer,
        ))?;
        Ok(Self {
            handle,
            common: repo.common_dir().into(),
            repo_identity: wal.repository_identity().into(),
            reference,
            writer: writer.into(),
            binding,
            not_sync: std::marker::PhantomData,
        })
    }
    fn validate(&self, repo: &RepoHandle) -> Result<()> {
        fgos_holder_lock::validate(self.handle)
            .map_err(|e| failure(format!("publication-borrow-unavailable: {e}")))?;
        if repo.common_dir() != self.common
            || Wal::open_existing(&self.common, wal::OsFileSystem)?.repository_identity()
                != self.repo_identity
        {
            return Err(failure("repository-identity-changed"));
        }
        Ok(())
    }
}
impl PublicationAuthority for HolderAuthority<'_> {
    fn validate_publication_borrow(&self, i: &Intent) -> wal::WalResult<()> {
        // Wait for unrelated pre-exec children to close their transient
        // copies, without ever signalling a process during admission.
        fgos_holder_lock::validate_quiescent(self.handle)
            .map_err(|_| WalError::PublicationBorrowUnavailable)?;
        if i.repo_identity != self.repo_identity
            || i.authority_binding != self.binding
            || i.writer_identity != self.writer
            || i.resource_set.first().map(String::as_str) != Some(self.reference.as_str())
        {
            return Err(WalError::PublicationBorrowUnavailable);
        }
        match &i.kind {
            wal::OperationKind::PublicationCas if i.resource_set.len() != 1 => {
                return Err(WalError::PublicationBorrowUnavailable)
            }
            wal::OperationKind::RemoteFetch { .. }
                if i.resource_set
                    .iter()
                    .skip(1)
                    .any(|r| !r.starts_with("refs/fgos/remotes/")) =>
            {
                return Err(WalError::PublicationBorrowUnavailable)
            }
            wal::OperationKind::RemotePush { .. } if i.resource_set.len() != 1 => {
                return Err(WalError::PublicationBorrowUnavailable)
            }
            _ => (),
        }
        if Wal::open_existing(&self.common, wal::OsFileSystem)?.repository_identity()
            != self.repo_identity
        {
            return Err(WalError::Untrusted);
        }
        Ok(())
    }
}
impl AuthorityAdmission for HolderAuthority<'_> {
    fn old_performer_gone(&self, i: &Intent) -> wal::WalResult<bool> {
        // Only acquire constructs Handle; it completed predecessor admission.
        // Every operation child is synchronously borrowed, with hooks disabled.
        self.validate_publication_borrow(i)?;
        Ok(true)
    }
}

#[derive(Debug, Clone)]
pub struct RemoteGrant {
    pub name: String,
    pub pinned_url: String,
}

/// Terminal chains of a ref kept whole by admission before compaction.
const RECENT_TERMINAL: usize = 4;

pub struct PublicationPort<'a, F = wal::OsFileSystem> {
    driver: &'a GitDriver,
    authority: HolderAuthority<'a>,
    filesystem: F,
    remote: Option<RemoteGrant>,
    transport_timeout: std::time::Duration,
    /// Compactions that admission left for a later call; the next receipt carries them.
    warnings: std::cell::RefCell<Vec<String>>,
}
impl<'a> PublicationPort<'a> {
    pub fn new(driver: &'a GitDriver, authority: HolderAuthority<'a>) -> Self {
        Self {
            driver,
            authority,
            filesystem: wal::OsFileSystem,
            remote: None,
            transport_timeout: std::time::Duration::from_secs(300),
            warnings: Default::default(),
        }
    }
}
impl<'a, F: FileSystem> PublicationPort<'a, F> {
    pub fn with_filesystem(
        driver: &'a GitDriver,
        authority: HolderAuthority<'a>,
        filesystem: F,
    ) -> Self {
        Self {
            driver,
            authority,
            filesystem,
            remote: None,
            transport_timeout: std::time::Duration::from_secs(300),
            warnings: Default::default(),
        }
    }
    pub fn with_remote(mut self, remote: RemoteGrant) -> Self {
        self.remote = Some(remote);
        self
    }
    /// Caller-owned transport budget, independent of local plumbing deadlines.
    pub fn with_transport_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.transport_timeout = timeout;
        self
    }
    fn point(&self, name: &'static str) -> Result<()> {
        self.filesystem
            .checkpoint(name)
            .map_err(|e| failure(format!("publication-checkpoint {name}: {e}")))
    }
    fn wal(&self, repo: &RepoHandle) -> Result<Wal<&F>> {
        self.authority.validate(repo)?;
        Ok(Wal::open_with(repo, &self.filesystem)?)
    }
    /// Admission of `id` on the bound ref. Unresolved chains of the same ref
    /// are closed or block as before. Terminal chains of the same ref, left
    /// by earlier calls, are compacted here (pin released, id binding and
    /// receipt kept in the ledger) except the most recently changed few,
    /// which stay whole so `recover` of a just-finished id still returns its
    /// full receipt. Retained chains stay bounded, so admission never
    /// re-reads a growing history. A compaction that cannot finish keeps its
    /// evidence and is retried by a later call.
    fn admit_pending(&self, repo: &RepoHandle, wal: &Wal<&F>, id: &str) -> Result<()> {
        self.warnings.take();
        let settled = self.settle_dead_writers(repo, wal, id);
        let mut terminal = Vec::new();
        for chain in wal.retained(crate::wal::WAL_SCAN_BOUND).map_err(|e| {
            let mut error = OperationError::from(e);
            error.cause = format!("publication-backlog-unreadable: {}", error.cause);
            error
        })? {
            let blocking = &chain.last().operation_id;
            if blocking == id
                || !chain
                    .intent()
                    .resource_set
                    .iter()
                    .any(|r| r == self.authority.reference.as_str())
            {
                continue;
            }
            if settled.settled(blocking) {
                continue;
            }
            let named = |e: OperationError| settled.attach_for(e, blocking);
            // Claim objects/local CAS use Publication while their non-force send uses Remote. A completed
            // Remote push cannot constrain the next local CAS (the sent commit is immutable). Remote retains
            // its own terminal evidence; never try to borrow it under this ref's publication binding.
            if crate::remote::transfer_ref(self.authority.reference.as_str())
                && chain.outcome().is_some()
                && matches!(chain.intent().kind, wal::OperationKind::RemotePush { .. })
            {
                continue;
            }
            if let Err(cause) = self.authority.validate_publication_borrow(chain.intent()) {
                let mut e = OperationError::from(cause);
                e.operation_id = Some(blocking.clone());
                e.cause = format!("blocking operation {blocking}: {}", e.cause);
                return Err(named(e));
            }
            if chain.outcome().is_some() {
                terminal.push((wal.last_change(blocking), blocking.clone()));
                continue;
            }
            if matches!(chain.last_state(), Phase::Intent(_) | Phase::Prepared) {
                let terminal =
                    wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                self.compact_or_warn(repo, &terminal.last().operation_id);
            } else if chain.intent().kind != wal::OperationKind::PublicationCas {
                let mut e = recovery("operation-recovery-required");
                e.operation_id = Some(blocking.clone());
                e.cause = format!("blocking operation {blocking}: {}", e.cause);
                return Err(named(e));
            }
        }
        // Newest first; an unreadable change time sorts oldest.
        terminal.sort_by_key(|t| std::cmp::Reverse(t.0));
        for (_, old) in terminal.into_iter().skip(RECENT_TERMINAL) {
            self.compact_or_warn(repo, &old);
        }
        Ok(())
    }

    /// Settles every unfinished chain of ANOTHER writer on the bound ref whose writer is proven dead by the
    /// process facts its chain recorded, through the one shared step (`refs::dead_writer_chains` picks them and
    /// `refs::settle_chains` settles them; this authority holds no Identity proof). A failed settle is kept with its
    /// cause, so the refusal that follows names it.
    ///
    /// The caller already holds event-seal (rank 58) and the recovery needs worktree-admin (rank 40), against the lock
    /// order. The seal is taken by the caller before this port exists, so worktree-admin is taken here without
    /// waiting and lent to the recovery, which then waits on nothing while the seal is held; a busy worktree-admin
    /// skips the settle and the refusal reports it.
    fn settle_dead_writers(
        &self,
        repo: &RepoHandle,
        wal: &Wal<&F>,
        id: &str,
    ) -> crate::refs::Settled {
        let due = crate::refs::dead_writer_chains(
            repo,
            wal,
            &self.authority.writer,
            id,
            &[self.authority.reference.as_str().to_owned()],
        );
        if due.is_empty() {
            return Default::default();
        }
        let probe = match crate::refs::acquire_worktree_admin(
            repo,
            vec![],
            fgos_holder_lock::Wait::Ms(0),
        ) {
            Ok(probe) => probe,
            Err(e) => {
                return crate::refs::Settled::failed_all(
                    due,
                    &format!("worktree-admin busy: {}", e.cause),
                )
            }
        };
        let held: Vec<_> = probe
            .handle("worktree-admin")
            .into_iter()
            .map(fgos_holder_lock::BorrowedHandle::new)
            .collect::<std::result::Result<_, _>>()
            .unwrap_or_default();
        if held.is_empty() {
            return crate::refs::Settled::failed_all(due, "worktree-admin could not be lent");
        }
        crate::refs::settle_chains(
            &crate::refs::Settle {
                driver: self.driver,
                repo,
                held: &held,
                writer: &self.authority.writer,
            },
            due,
        )
    }

    fn compact_or_warn(&self, repo: &RepoHandle, id: &str) {
        if let Err(e) = self.release_pin_and_compact(repo, id) {
            self.warnings
                .borrow_mut()
                .push(format!("compaction-deferred: {id}: {}", e.cause));
        }
    }

    fn raw(&self, repo: &RepoHandle, args: &[&str], input: &[u8], remote: bool) -> Result<Output> {
        self.authority.validate(repo)?;
        self.driver.publication_call(
            repo,
            self.authority.handle,
            args,
            input,
            remote,
            self.transport_timeout,
        )
    }
    fn call(&self, repo: &RepoHandle, args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
        let out = self.raw(repo, args, input, false)?;
        if out.success {
            Ok(out.stdout)
        } else {
            Err(out.error(crate::driver::layout_cause(
                &repo.layout,
                "git-command-failed",
            )))
        }
    }
    fn check_oid(&self, repo: &RepoHandle, oid: &Oid) -> Result<()> {
        Oid::parse(oid.as_str(), repo.object_format())
            .map_err(|_| failure("object-format-mismatch"))?;
        Ok(())
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        let meta = fs::symlink_metadata(path).map_err(|e| failure(e.to_string()))?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(failure("untrusted-publication-directory"));
        }
        fgos_durable_file::sync_directory(path)
            .map_err(|e| failure(format!("directory-fsync: {e}")))?;
        self.point("publication-directory-fsync")
    }
    /// Make the object's loose file and its directory entries durable, unless
    /// this process already did for the same loose file.
    fn sync_object(&self, repo: &RepoHandle, oid: &Oid) -> Result<()> {
        sync_written(repo, oid, |step| self.point(step))
    }
    /// One existence probe first (`show-ref --exists` reads the ref itself,
    /// so a dangling symbolic ref exists): a missing ref costs one Git child
    /// instead of the listing plus the symbolic probe of `read_ref`. Any ref
    /// that exists is read in full by `read_ref`.
    fn read_ref_absent_first(&self, repo: &RepoHandle, name: &RefName) -> Result<RefValue> {
        let exists = self.raw(
            repo,
            &["show-ref", "--exists", "--", name.as_str()],
            &[],
            false,
        )?;
        match exists.code {
            Some(2) => Ok(RefValue::Absent),
            Some(0) => self.read_ref(repo, name),
            _ => Err(exists.error("read-ref-failed")),
        }
    }
    fn sync_refs(&self, repo: &RepoHandle, reference: &str) -> Result<()> {
        let dirs = crate::refs::ref_dirs(repo, reference)?;
        crate::refs::sync_ref_dirs(&dirs, true).map_err(failure)?;
        for _ in &dirs {
            self.point("publication-directory-fsync")?;
        }
        self.point("ref-durable")
    }
    /// Append `phase` to `chain` once `reference`'s directory chain is
    /// durable. The chain's directories are synced while the record's own
    /// bytes are synced, so both can share one journal commit; the record's
    /// name is installed only after both finished, so the record never
    /// exists before the ref is durable.
    fn append_after_ref_durable(
        &self,
        repo: &RepoHandle,
        wal: &Wal<&F>,
        chain: &wal::Chain,
        phase: Phase,
        reference: &str,
    ) -> Result<wal::Chain> {
        let dirs = crate::refs::ref_dirs(repo, reference)?;
        let sync = || crate::refs::sync_ref_dirs(&dirs, true);
        let mut refused: Option<OperationError> = None;
        let mut points = || -> std::io::Result<()> {
            let mut done = Ok(());
            for _ in &dirs {
                done = done.and_then(|()| self.point("publication-directory-fsync"));
            }
            done.and_then(|()| self.point("ref-durable")).map_err(|e| {
                let io = std::io::Error::other(e.cause.clone());
                refused = Some(e);
                io
            })
        };
        match wal.append_ordered(chain, phase, Some(&sync), &mut points) {
            Ok(chain) => Ok(chain),
            Err(_) if refused.is_some() => Err(refused.take().expect("checked")),
            Err(WalError::Io(e)) if e.to_string().starts_with("directory-fsync") => {
                Err(failure(e.to_string()))
            }
            Err(e) => Err(OperationError::from(e)),
        }
    }
    fn object_write(&self, repo: &RepoHandle, kind: &str, bytes: &[u8]) -> Result<Oid> {
        write_durable_object(
            repo,
            kind,
            bytes,
            |args, input| self.call(repo, args, input),
            |step| self.point(step),
        )
    }
    fn ref_tip(&self, repo: &RepoHandle, reference: &str) -> Result<ExpectedTip> {
        Self::tip_of(self.read_ref(
            repo,
            &RefName::parse(reference).map_err(|_| failure("invalid-ref"))?,
        )?)
    }
    /// The tip read that costs one Git child in the state the caller expects:
    /// an absent ref is probed with an existence check, a present one with
    /// the listing. A ref in the other state costs one more child.
    fn tip_expecting(
        &self,
        repo: &RepoHandle,
        reference: &str,
        expect: &ExpectedTip,
    ) -> Result<ExpectedTip> {
        match expect {
            ExpectedTip::Absent => self.absent_tip(repo, reference),
            ExpectedTip::Oid(_) => self.ref_tip(repo, reference),
        }
    }
    /// [`Self::ref_tip`] for a ref that is usually absent at this point (an
    /// operation pin before it is created or after it is deleted).
    fn absent_tip(&self, repo: &RepoHandle, reference: &str) -> Result<ExpectedTip> {
        Self::tip_of(self.read_ref_absent_first(
            repo,
            &RefName::parse(reference).map_err(|_| failure("invalid-ref"))?,
        )?)
    }
    fn tip_of(value: RefValue) -> Result<ExpectedTip> {
        match value {
            RefValue::Absent => Ok(ExpectedTip::Absent),
            RefValue::Direct(o) => Ok(ExpectedTip::Oid(o)),
            RefValue::Symbolic(_) => Err(failure("symbolic-publication-ref")),
        }
    }
    fn cas_raw(
        &self,
        repo: &RepoHandle,
        name: &str,
        old: &ExpectedTip,
        next: &ExpectedTip,
    ) -> Result<Output> {
        // Best-effort symbolic preflight; a create expects nothing there.
        self.tip_expecting(repo, name, old)?;
        self.cas_preflighted(repo, name, old, next)
    }
    /// The exact-old no-deref update alone, for a caller whose own read of
    /// the ref (a symbolic-or-direct fact) immediately precedes it.
    fn cas_preflighted(
        &self,
        repo: &RepoHandle,
        name: &str,
        old: &ExpectedTip,
        next: &ExpectedTip,
    ) -> Result<Output> {
        let zero = crate::refs::zero_oid(repo.object_format());
        let old = match old {
            ExpectedTip::Absent => &zero,
            ExpectedTip::Oid(o) => o.as_str(),
        };
        match next {
            ExpectedTip::Absent => self.raw(
                repo,
                &durable_args(&["update-ref", "--no-deref", "-d", name, old]),
                &[],
                false,
            ),
            ExpectedTip::Oid(o) => self.raw(
                repo,
                &durable_args(&["update-ref", "--no-deref", name, o.as_str(), old]),
                &[],
                false,
            ),
        }
    }
    fn materialize(
        &self,
        repo: &RepoHandle,
        id: &str,
        i: &Intent,
        outcome: &Outcome,
    ) -> Result<Receipt> {
        // Only outcomes without an observed tip of their own report the
        // current one; the others never read the ref again.
        let current = match outcome {
            Outcome::ConfigApproved
            | Outcome::AbandonedBeforeAttempt
            | Outcome::Transfer { .. }
            | Outcome::Superseded { .. } => tip(&self.ref_tip(repo, &i.resource_set[0])?),
            Outcome::Restore { .. }
            | Outcome::Land { .. }
            | Outcome::Commit { .. }
            | Outcome::CommitRejected { .. }
            | Outcome::Worktree { .. }
            | Outcome::Success { .. }
            | Outcome::Loss { .. } => Tip::Absent,
        };
        let (observed, state, attribution) = match outcome {
            Outcome::Restore { .. }
            | Outcome::Land { .. }
            | Outcome::Commit { .. }
            | Outcome::CommitRejected { .. }
            | Outcome::Worktree { .. }
            | Outcome::ConfigApproved
            | Outcome::AbandonedBeforeAttempt
            | Outcome::Transfer { .. } => (
                &current,
                PublicationState::NotPublished,
                Attribution::Uncertain,
            ),
            Outcome::Success {
                observed,
                attribution: Attribution::ThisInvocationWonCas,
            } => (
                observed,
                PublicationState::CasObservedSuccessful,
                Attribution::ThisInvocationWonCas,
            ),
            Outcome::Success { observed, .. } => (
                observed,
                PublicationState::CurrentlyAtCandidate,
                Attribution::EffectObservedOnly,
            ),
            Outcome::Loss { observed } => (
                observed,
                PublicationState::NotPublished,
                Attribution::Uncertain,
            ),
            Outcome::Superseded { attribution, .. } => {
                (&current, PublicationState::Unknown, *attribution)
            }
        };
        Ok(Receipt {
            operation_id: id.into(),
            request_digest: i.request_digest.clone(),
            local_effect: LocalEffect {
                expected: expected(&i.expected, repo.object_format())?,
                published_oid: match (&i.next, outcome) {
                    (Tip::Oid(o), Outcome::Success { .. }) => Some(
                        Oid::parse(o, repo.object_format()).map_err(|_| failure("invalid-oid"))?,
                    ),
                    _ => None,
                },
                observed_tip: expected(observed, repo.object_format())?,
                publication_state: state,
            },
            checkout: Checkout::NotApplicable,
            durability: Durability {
                level: DurabilityLevel::ProcessCrash,
                capability_evidence: vec![
                    "objects/ref/WAL directory fsync; stable-media profile unproved".into(),
                ],
            },
            remote: Remote::NotRequested,
            consumer_settlement: ConsumerSettlement::NotOwnedByGit,
            attribution,
            warnings: self.warnings.take(),
        })
    }
    fn finish(&self, repo: &RepoHandle, chain: &wal::Chain) -> Result<Receipt> {
        self.finish_outcome(
            repo,
            &chain.last().operation_id,
            chain.intent(),
            chain
                .outcome()
                .ok_or_else(|| failure("missing-terminal-outcome"))?,
        )
    }
    fn finish_outcome(
        &self,
        repo: &RepoHandle,
        id: &str,
        intent: &Intent,
        outcome: &Outcome,
    ) -> Result<Receipt> {
        let receipt = self.materialize(repo, id, intent, outcome)?;
        if matches!(
            outcome,
            Outcome::Loss { .. } | Outcome::Superseded { .. } | Outcome::AbandonedBeforeAttempt
        ) {
            let mut e = failure(match outcome {
                Outcome::Superseded { .. } => "operation-superseded",
                Outcome::AbandonedBeforeAttempt => "abandoned-before-attempt",
                _ => "compare-and-swap-stale",
            });
            e.code = match outcome {
                Outcome::Superseded { .. } => ResultCode::Superseded,
                Outcome::AbandonedBeforeAttempt => ResultCode::Refused,
                _ => ResultCode::Stale,
            };
            e.operation_id = Some(receipt.operation_id.clone());
            e.receipt = Some(Box::new(receipt));
            return Err(e);
        }
        let mut receipt = receipt;
        if let Outcome::Transfer {
            acknowledged,
            unknown,
            ..
        } = outcome
        {
            receipt.remote = if *acknowledged {
                Remote::Acknowledged
            } else if *unknown {
                Remote::Unknown
            } else {
                Remote::Rejected
            };
        }
        Ok(receipt)
    }
    fn pending_error(
        &self,
        repo: &RepoHandle,
        id: &str,
        i: &Intent,
        mut error: OperationError,
    ) -> OperationError {
        error.code = ResultCode::RecoveryRequired;
        error.operation_id = Some(id.into());
        if let Ok(observed) = self.ref_tip(repo, &i.resource_set[0]) {
            let outcome = if i.kind != wal::OperationKind::PublicationCas {
                Outcome::Transfer {
                    acknowledged: false,
                    unknown: true,
                    observations: vec![],
                    details: vec![error.cause.clone()],
                }
            } else if tip(&observed) == i.next {
                Outcome::Success {
                    observed: tip(&observed),
                    attribution: Attribution::EffectObservedOnly,
                }
            } else {
                Outcome::Loss {
                    observed: tip(&observed),
                }
            };
            if let Ok(mut receipt) = self.materialize(repo, id, i, &outcome) {
                receipt.durability.capability_evidence =
                    vec!["pending ref/WAL durability; preserve attempt and pin".into()];
                if tip(&observed) != i.next {
                    receipt.local_effect.publication_state = PublicationState::Unknown;
                }
                error.receipt = Some(Box::new(receipt));
            }
        }
        error
    }
    fn attempt(&self, repo: &RepoHandle, wal: &Wal<&F>, chain: &wal::Chain) -> Result<Receipt> {
        self.attempt_inner(repo, wal, chain).map_err(|e| {
            if matches!(e.code, ResultCode::Stale | ResultCode::Superseded) {
                e
            } else {
                self.pending_error(repo, &chain.last().operation_id, chain.intent(), e)
            }
        })
    }
    fn attempt_inner(
        &self,
        repo: &RepoHandle,
        wal: &Wal<&F>,
        chain: &wal::Chain,
    ) -> Result<Receipt> {
        let i = chain.intent();
        let id = &chain.last().operation_id;
        let attempted = wal.append(
            chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: i.expected.clone(),
                next: i.next.clone(),
            },
        )?;
        let old = expected(&i.expected, repo.object_format())?;
        let before = self
            .tip_expecting(repo, &i.resource_set[0], &old)
            .map_err(|e| self.pending_error(repo, id, i, e))?;
        if tip(&before) != i.expected {
            let terminal = wal
                .append(
                    &attempted,
                    Phase::Outcome(Outcome::Loss {
                        observed: tip(&before),
                    }),
                )
                .map_err(|e| self.pending_error(repo, id, i, OperationError::from(e)))?;
            return self.finish(repo, &terminal);
        }
        self.point("before-target-cas")
            .map_err(|e| self.pending_error(repo, id, i, e))?;
        // `before` is the symbolic preflight of this update.
        let effect = self.cas_preflighted(
            repo,
            &i.resource_set[0],
            &old,
            &expected(&i.next, repo.object_format())?,
        );
        self.point("after-target-cas")
            .map_err(|e| self.pending_error(repo, id, i, e))?;
        let observed = self
            .ref_tip(repo, &i.resource_set[0])
            .map_err(|e| self.pending_error(repo, id, i, e))?;
        self.point("target-read-back")
            .map_err(|e| self.pending_error(repo, id, i, e))?;
        let outcome = match effect {
            Ok(out) if out.success && tip(&observed) == i.next => Outcome::Success {
                observed: tip(&observed),
                attribution: Attribution::ThisInvocationWonCas,
            },
            Ok(out)
                if !out.success
                    && (text(&out.stderr).unwrap_or("").contains("but expected")
                        || text(&out.stderr)
                            .unwrap_or("")
                            .contains("reference already exists")) =>
            {
                Outcome::Loss {
                    observed: tip(&observed),
                }
            }

            _ => {
                self.sync_refs(repo, &i.resource_set[0])
                    .map_err(|e| self.pending_error(repo, id, i, e))?;
                let mut e = failure("publication-outcome-unknown");
                e.code = ResultCode::RecoveryRequired;
                e.operation_id = Some(id.clone());
                return Err(e);
            }
        };
        let terminal = self
            .append_after_ref_durable(
                repo,
                wal,
                &attempted,
                Phase::Outcome(outcome),
                &i.resource_set[0],
            )
            .map_err(|e| self.pending_error(repo, id, i, e))?;
        self.finish(repo, &terminal)
    }
    /// Settle the interrupted fetch or push this authority's own writer left
    /// behind, by explicit call (admission itself never settles a transfer). A
    /// killed sync would otherwise block every later one; recovery only observes
    /// the refs and never replays the transport. Only a chain that reached its
    /// attempt is settled here; one killed earlier is left to admission, which
    /// closes it as abandoned. A transfer of another writer or binding fails the
    /// borrow check and stays.
    pub fn recover_own_transfers(&self, repo: &RepoHandle) -> Result<Vec<String>> {
        let wal = self.wal(repo)?;
        let mut settled = Vec::new();
        for chain in wal.retained(crate::wal::WAL_SCAN_BOUND)? {
            let transfer = matches!(
                chain.intent().kind,
                wal::OperationKind::RemoteFetch { .. } | wal::OperationKind::RemotePush { .. }
            );
            if transfer
                && matches!(chain.last_state(), Phase::TargetAttempt { .. })
                && self
                    .authority
                    .validate_publication_borrow(chain.intent())
                    .is_ok()
            {
                let id = chain.last().operation_id.clone();
                self.recover(repo, &id)?;
                settled.push(id);
            }
        }
        Ok(settled)
    }
    /// Recover retained PublicationCas records for this bound ref. Unknown
    /// attempts remain pending for a fresh-id successor; no CAS is replayed.
    pub fn recover_publications(&self, repo: &RepoHandle) -> Result<Vec<String>> {
        let wal = self.wal(repo)?;
        // No valid operation id is empty. Admission closes only records that
        // have not reached TargetAttempt; it never reissues an old CAS.
        self.admit_pending(repo, &wal, "")?;
        let mut pending = Vec::new();
        for chain in wal.retained(crate::wal::WAL_SCAN_BOUND)? {
            if chain.intent().kind != wal::OperationKind::PublicationCas
                || chain.intent().resource_set != vec![self.authority.reference.as_str().to_owned()]
            {
                continue;
            }
            self.authority.validate_publication_borrow(chain.intent())?;
            let id = &chain.last().operation_id;
            // A chain whose pin release cannot finish (for example a native
            // lock held on the ref store) stays retained and is reported by
            // id; it never stops recovery of the other chains.
            let settled = if chain.outcome().is_some() {
                true
            } else {
                match self.recover(repo, id) {
                    Ok(_) => true,
                    Err(e) if e.code == ResultCode::RecoveryRequired => {
                        pending.push(id.clone());
                        false
                    }
                    Err(e) if e.code == ResultCode::Stale || e.code == ResultCode::Superseded => {
                        true
                    }
                    Err(e) => return Err(e),
                }
            };
            if settled && self.release_pin_and_compact(repo, id).is_err() {
                pending.push(id.clone());
            }
        }
        Ok(pending)
    }

    /// Observe/recover this id; an attempted CAS is never reissued.
    pub fn recover(&self, repo: &RepoHandle, id: &str) -> Result<Receipt> {
        // event-seal is the resource authority for writers and recoverers.
        // A peer operation's recovery leaf must not delay live publications.
        let wal = self.wal(repo)?;
        if let Some(c) = wal.compacted(id)? {
            if c.v == 1 {
                let mut e = recovery("operation-recovery-required");
                e.cause = "legacy-compact-receipt-incomplete: expected and next were not recorded; exact-request replay remains available".into();
                e.operation_id = Some(id.into());
                return Err(e);
            }
            let decode_tip = |s: &str| {
                if s == "-" {
                    Tip::Absent
                } else {
                    Tip::Oid(s.into())
                }
            };
            let intent = Intent {
                kind: wal::OperationKind::PublicationCas,
                request_digest: c.request.clone(),
                repo_identity: self.authority.repo_identity.clone(),
                resource_set: vec![self.authority.reference.as_str().into()],
                authority_binding: self.authority.binding.clone(),
                writer_identity: self.authority.writer.clone(),
                object_format: repo.object_format(),
                expected: decode_tip(&c.expected),
                next: decode_tip(&c.next),
            };
            if !c.matches(&intent)? {
                return Err(failure("publication-borrow-unavailable"));
            }
            self.authority.validate_publication_borrow(&intent)?;
            return self.finish_outcome(repo, id, &intent, &c.outcome()?);
        }
        let chain = wal.inspect(id)?;
        self.authority.validate_publication_borrow(chain.intent())?;
        if matches!(chain.last_state(), Phase::Intent(_)) {
            let terminal = wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
            return self.finish(repo, &terminal);
        }
        if chain.intent().kind != wal::OperationKind::PublicationCas
            && matches!(chain.last_state(), Phase::TargetAttempt { .. })
        {
            let mut observations = Vec::new();
            self.sync_all_objects(repo)?;
            for reference in &chain.intent().resource_set {
                let observed = self.ref_tip(repo, reference)?;
                self.sync_refs(repo, reference)?;
                observations.push((reference.clone(), tip(&observed)));
            }
            let terminal =
                wal.append(
                    &chain,
                    Phase::Outcome(Outcome::Transfer {
                        acknowledged: false,
                        unknown: true,
                        observations,
                        details: vec![
                            "recovery observations only; transport was never replayed".into()
                        ],
                    }),
                )?;
            let receipt = self.finish(repo, &terminal)?;
            wal.compact(
                &terminal,
                &BoundReader { port: self, repo },
                &self.authority,
            )?;
            return Ok(receipt);
        }
        match wal.recover(id, &BoundReader { port: self, repo })? {
            Recovery::Terminal(_) => self.finish(repo, &chain),
            Recovery::FirstAttemptEligible => self.attempt(repo, &wal, &chain),
            Recovery::PinReconciliationRequired if !wal.native_lock_present(chain.intent())? => {
                let i = chain.intent();
                if !matches!(
                    chain.last_state(),
                    Phase::Prepared | Phase::TargetAttempt { .. }
                ) {
                    return Err(recovery("operation-recovery-required"));
                }
                let pin = format!("refs/fgos/git-operations/{id}/candidate");
                let old = self.ref_tip(repo, &pin)?;
                if tip(&old) != i.expected {
                    return Err(recovery("operation-recovery-required"));
                }
                let out = self.cas_raw(
                    repo,
                    &pin,
                    &old,
                    &expected(i.candidate(), repo.object_format())?,
                )?;
                if !out.success || tip(&self.ref_tip(repo, &pin)?) != *i.candidate() {
                    return Err(recovery("operation-recovery-required"));
                }
                self.sync_refs(repo, &pin)?;
                self.sync_refs(repo, &i.resource_set[0])?;
                let c = wal.append(
                    &chain,
                    Phase::Outcome(Outcome::Success {
                        observed: i.next.clone(),
                        attribution: Attribution::EffectObservedOnly,
                    }),
                )?;
                self.finish(repo, &c)
            }
            Recovery::EffectObservedOnly if !matches!(chain.last_state(), Phase::Intent(_)) => {
                self.sync_refs(repo, &chain.intent().resource_set[0])?;
                let c = wal.append(
                    &chain,
                    Phase::Outcome(Outcome::Success {
                        observed: chain.intent().next.clone(),
                        attribution: Attribution::EffectObservedOnly,
                    }),
                )?;
                self.finish(repo, &c)
            }
            _ => Err(recovery("operation-recovery-required")),
        }
    }
    /// Rule 4a is record-only and delegates every predicate to the WAL.
    pub fn supersede(&self, repo: &RepoHandle, old_id: &str, later_id: &str) -> Result<Receipt> {
        let wal = self.wal(repo)?;
        let old = wal.inspect(old_id)?;
        self.authority.validate_publication_borrow(old.intent())?;
        let terminal = wal.supersede(&old, later_id, &self.authority)?;
        self.finish(repo, &terminal)
    }
}

/// Writes `bytes` as a Git object whose content is on disk before its id is
/// answered. `git` runs one command under the caller's custody and answers its
/// output; `point` is reached at each durable step.
pub(crate) fn write_durable_object(
    repo: &RepoHandle,
    kind: &str,
    bytes: &[u8],
    git: impl FnOnce(&[&str], &[u8]) -> Result<Vec<u8>>,
    point: impl Fn(&'static str) -> Result<()>,
) -> Result<Oid> {
    let out = git(
        &durable_args(&["hash-object", "-w", "--stdin", "-t", kind]),
        bytes,
    )?;
    let oid = Oid::parse(text(&out)?.trim_end_matches('\n'), repo.object_format())
        .map_err(|_| failure("git-protocol-invalid-oid"))?;
    sync_written(repo, &oid, point)?;
    Ok(oid)
}
fn sync_written(
    repo: &RepoHandle,
    oid: &Oid,
    point: impl Fn(&'static str) -> Result<()>,
) -> Result<()> {
    let synced =
        crate::objects::sync_loose_objects(repo.common_dir(), std::slice::from_ref(oid), false)
            .map_err(|e| failure(format!("directory-fsync: {e}")))?;
    for _ in &synced {
        point("publication-directory-fsync")?;
    }
    point("object-durable")
}
struct BoundReader<'a, 'b, F> {
    port: &'a PublicationPort<'b, F>,
    repo: &'a RepoHandle,
}
impl<F: FileSystem> RecoveryReader for BoundReader<'_, '_, F> {
    fn read_ref(&self, reference: &str) -> wal::WalResult<ObservedRef> {
        let name = RefName::parse(reference).map_err(|_| WalError::RecoveryRequired)?;
        // Operation pins are usually gone when recovery or compaction reads them.
        let value = if reference.starts_with("refs/fgos/git-operations/") {
            self.port.read_ref_absent_first(self.repo, &name)
        } else {
            self.port.read_ref(self.repo, &name)
        };
        match value.map_err(|_| WalError::RecoveryRequired)? {
            RefValue::Absent => Ok(ObservedRef::Direct(Tip::Absent)),
            RefValue::Direct(o) => Ok(ObservedRef::Direct(Tip::Oid(o.as_str().into()))),
            RefValue::Symbolic(_) => Ok(ObservedRef::Symbolic),
        }
    }
    fn candidate_intact(&self, i: &Intent) -> wal::WalResult<bool> {
        if self.repo.layout.shallow {
            return Ok(false);
        }
        match i.candidate() {
            Tip::Absent => Ok(true),
            Tip::Oid(o) => {
                let oid = Oid::parse(o, self.repo.object_format())
                    .map_err(|_| WalError::RecoveryRequired)?;
                // One walk proves both facts when the candidate is intact:
                // `<oid>^{commit}` resolves to the oid itself only for a
                // commit (a tag peels to another oid, a tree or blob fails),
                // and the walk fails on any missing object. Anything else is
                // decided by the separate type read and walk below, so every
                // refusal keeps its own answer. History already published at
                // the expected tip passed this check when it was published and
                // is held by that ref: the walk stops at it (as Git's own
                // connectivity check does), so its cost follows the new
                // objects, not the length of the stream.
                let peeled = format!("{o}^{{commit}}");
                let mut args = vec![
                    "rev-list",
                    "--objects",
                    "--missing=error",
                    "--end-of-options",
                    &peeled,
                ];
                let excluded;
                if let Tip::Oid(expected) = &i.expected {
                    excluded = format!("^{expected}");
                    args.push(&excluded);
                }
                if let Ok(out) = self.port.call(self.repo, &args, &[]) {
                    if out.split(|b| *b == b'\n').next() == Some(o.as_bytes()) {
                        self.port
                            .point("candidate-fast-path")
                            .map_err(|e| WalError::Io(std::io::Error::other(e.cause)))?;
                        return Ok(true);
                    }
                }
                let obj = self
                    .port
                    .read_object(self.repo, &oid, ObjectType::Commit)
                    .map_err(|_| WalError::RecoveryRequired)?;
                if !matches!(obj, ReadObject::Present { .. }) {
                    return Ok(false);
                }
                Ok(self
                    .port
                    .call(
                        self.repo,
                        &[
                            "rev-list",
                            "--objects",
                            "--missing=error",
                            "--end-of-options",
                            o,
                        ],
                        &[],
                    )
                    .is_ok())
            }
        }
    }
}

/// Reads the porcelain result line of one pushed ref. A forced update (`+`) is
/// the leased replace of a mail-body ref; anywhere else it would mean the
/// fast-forward guarantee broke, so it is a rejection, never an acknowledgement.
fn push_outcome(line: Option<&str>, success: bool, mail_body: bool) -> PushOutcome {
    match line {
        Some(l)
            if l.starts_with("!\t")
                && (l.contains("[rejected] (non-fast-forward)")
                    || l.contains("[rejected] (fetch first)")
                    || l.contains("[rejected] (stale info)")) =>
        {
            PushOutcome::RejectedNonFastForward {
                advertised_tip: None,
            }
        }
        Some(l) if l.starts_with("!\t") => PushOutcome::RejectedOther { reason: l.into() },
        Some(l) if success && l.starts_with("+\t") && !mail_body => {
            PushOutcome::RejectedOther { reason: l.into() }
        }
        Some(l) if success && matches!(l.as_bytes()[0], b' ' | b'=' | b'*') => {
            PushOutcome::Accepted
        }
        Some(l) if success && l.starts_with("+\t") => PushOutcome::Accepted,
        _ => PushOutcome::RemoteOutcomeUnknown,
    }
}
fn kind_name(kind: ObjectType) -> &'static str {
    match kind {
        ObjectType::Blob => "blob",
        ObjectType::Tree => "tree",
        ObjectType::Commit => "commit",
        ObjectType::Tag => "tag",
    }
}
fn identity(i: &Identity, date: &str) -> Result<String> {
    if i.name.is_empty()
        || i.email.is_empty()
        || i.name.contains(['\n', '\r', '\0', '<', '>'])
        || i.email.contains(['\n', '\r', '\0', '<', '>'])
    {
        return Err(failure("invalid-commit-identity"));
    }
    let date = date.strip_prefix('@').unwrap_or(date);
    let parts: Vec<_> = date.split(' ').collect();
    if parts.len() != 2
        || parts[0].parse::<u64>().is_err()
        || parts[1].len() != 5
        || !matches!(parts[1].as_bytes()[0], b'+' | b'-')
        || !parts[1].as_bytes()[1..].iter().all(u8::is_ascii_digit)
        || parts[1][1..3].parse::<u32>().unwrap_or(99) > 23
        || parts[1][3..].parse::<u32>().unwrap_or(99) > 59
    {
        return Err(failure(
            "explicit-commit-date-required: use <unix-seconds> <+/-HHMM>",
        ));
    }
    Ok(format!("{} <{}> {date}", i.name, i.email))
}
/// The binary object id a tree entry stores (the hex id decoded).
fn raw_oid(oid: &Oid) -> Result<Vec<u8>> {
    let hex = oid.as_str().as_bytes();
    let nibble = |b: u8| match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(failure("invalid-object-id")),
    };
    hex.chunks(2)
        .map(|pair| Ok(nibble(pair[0])? << 4 | nibble(pair[1])?))
        .collect()
}
impl<F: FileSystem> Publication for PublicationPort<'_, F> {
    fn write_blob(&self, repo: &RepoHandle, bytes: &[u8]) -> Result<Oid> {
        self.object_write(repo, "blob", bytes)
    }
    fn write_tree(&self, repo: &RepoHandle, entries: &[TreeEntry]) -> Result<Oid> {
        let mut seen = BTreeSet::new();
        for e in entries {
            self.check_oid(repo, &e.oid)?;
            if e.name.is_empty()
                || e.name.contains(&0)
                || e.name.contains(&b'/')
                || e.name == b"."
                || e.name == b".."
                || !seen.insert(e.name.clone())
            {
                return Err(failure("invalid-literal-tree-entry"));
            }
            if !matches!(e.mode, 0o100644 | 0o100755 | 0o120000 | 0o40000 | 0o160000) {
                return Err(failure("invalid-tree-mode"));
            }
        }
        // The canonical tree bytes go through the same fsynced object write as blobs and commits:
        // `git mktree` does not fsync the loose object it writes (git 2.53, even with
        // core.fsync=all), so a power cut after the ref moved could leave the tree empty.
        // Git orders entries by name bytes, a tree compared as if its name ended in '/'.
        let order = |e: &TreeEntry| {
            let mut key = e.name.clone();
            if e.mode == 0o40000 {
                key.push(b'/');
            }
            key
        };
        let mut sorted: Vec<&TreeEntry> = entries.iter().collect();
        sorted.sort_by_key(|e| order(e));
        let mut bytes = Vec::new();
        for e in sorted {
            bytes.extend_from_slice(format!("{:o} ", e.mode).as_bytes());
            bytes.extend_from_slice(&e.name);
            bytes.push(0);
            bytes.extend_from_slice(&raw_oid(&e.oid)?);
        }
        self.object_write(repo, "tree", &bytes)
    }
    fn write_commit(&self, repo: &RepoHandle, input: &CommitInput) -> Result<Oid> {
        // The tree and every parent must exist with their kind; one header read
        // asks for all of them.
        let named: Vec<(&Oid, ObjectType, &str)> =
            std::iter::once((&input.tree, ObjectType::Tree, "commit-tree-missing"))
                .chain(
                    input
                        .parents
                        .iter()
                        .map(|p| (p, ObjectType::Commit, "commit-parent-missing")),
                )
                .collect();
        let mut asked = String::new();
        for (oid, _, _) in &named {
            self.check_oid(repo, oid)?;
            asked.push_str(oid.as_str());
            asked.push('\n');
        }
        let headers = self.call(repo, &["cat-file", "--batch-check"], asked.as_bytes())?;
        let headers = text(&headers)?;
        if headers.lines().count() != named.len() {
            return Err(failure("invalid-object-header"));
        }
        for ((oid, kind, missing), header) in named.iter().zip(headers.lines()) {
            let fields: Vec<_> = header.split(' ').collect();
            if fields == [oid.as_str(), "missing"] {
                if let Some(cause) = crate::driver::object_gap_cause(&repo.layout) {
                    return Err(failure(cause));
                }
                return Err(failure(missing));
            }
            if fields.len() != 3 || fields[0] != oid.as_str() {
                return Err(failure("invalid-object-header"));
            }
            if fields[1] != kind_name(*kind) {
                return Err(failure("object-type-mismatch"));
            }
        }
        let mut bytes = format!("tree {}\n", input.tree.as_str()).into_bytes();
        for p in &input.parents {
            bytes.extend_from_slice(format!("parent {}\n", p.as_str()).as_bytes());
        }
        bytes.extend_from_slice(
            format!(
                "author {}\ncommitter {}\n\n",
                identity(&input.author, &input.author_date)?,
                identity(&input.committer, &input.committer_date)?
            )
            .as_bytes(),
        );
        bytes.extend_from_slice(&input.message);
        self.object_write(repo, "commit", &bytes)
    }
    fn read_ref(&self, repo: &RepoHandle, name: &RefName) -> Result<RefValue> {
        crate::driver::read_ref_value(repo, name, &|args| self.raw(repo, args, &[], false))
    }
    fn read_object(
        &self,
        repo: &RepoHandle,
        oid: &Oid,
        expected_type: ObjectType,
    ) -> Result<ReadObject> {
        self.check_oid(repo, oid)?;
        let input = format!("{}\n", oid.as_str());
        let bytes = self.call(repo, &["cat-file", "--batch"], input.as_bytes())?;
        let end = bytes
            .iter()
            .position(|b| *b == b'\n')
            .ok_or_else(|| failure("invalid-object-header"))?;
        let fields: Vec<_> = text(&bytes[..end])?.split(' ').collect();
        if fields == [oid.as_str(), "missing"] {
            if let Some(cause) = crate::driver::object_gap_cause(&repo.layout) {
                return Err(failure(cause));
            }
            return Ok(ReadObject::Missing);
        }
        if fields.len() != 3 || fields[0] != oid.as_str() {
            return Err(failure("invalid-object-header"));
        }
        if fields[1] != kind_name(expected_type) {
            return Err(failure("object-type-mismatch"));
        }
        let size = fields[2]
            .parse::<usize>()
            .map_err(|_| failure("invalid-object-size"))?;
        if size != bytes.len().saturating_sub(end + 2) || bytes.last() != Some(&b'\n') {
            return Err(failure("invalid-object-size"));
        }
        Ok(ReadObject::Present {
            kind: expected_type,
            bytes: bytes[end + 1..bytes.len() - 1].to_vec(),
        })
    }
    fn compare_and_swap(
        &self,
        repo: &RepoHandle,
        name: &RefName,
        old: &ExpectedTip,
        next: &ExpectedTip,
        id: &str,
    ) -> Result<Receipt> {
        if matches!((old, next), (ExpectedTip::Absent, ExpectedTip::Absent)) {
            return Err(failure("delete-requires-exact-old-oid"));
        }
        if name != &self.authority.reference
            || (matches!(next, ExpectedTip::Absent)
                && !name.as_str().starts_with("refs/fgos/branch-events/"))
        {
            return Err(failure("publication-namespace-not-granted"));
        }
        for t in [old, next] {
            if let ExpectedTip::Oid(o) = t {
                self.check_oid(repo, o)?;
            }
        }
        self.tip_expecting(repo, name.as_str(), old)?;
        let wal = self.wal(repo)?;
        self.admit_pending(repo, &wal, id)?;
        let request_digest =
            wal::canonical_digest(&(name.as_str(), old, next, &self.authority.binding))?;
        let i = Intent {
            kind: wal::OperationKind::PublicationCas,
            request_digest,
            repo_identity: wal.repository_identity().into(),
            resource_set: vec![name.as_str().into()],
            authority_binding: self.authority.binding.clone(),
            writer_identity: self.authority.writer.clone(),
            object_format: repo.object_format(),
            expected: tip(old),
            next: tip(next),
        };
        if !wal.known_id(id)? {
            let reader = BoundReader { port: self, repo };
            if !reader.candidate_intact(&i)? {
                return Err(failure("publication-candidate-incomplete"));
            }
            if let Tip::Oid(o) = i.candidate() {
                let oid =
                    Oid::parse(o, repo.object_format()).map_err(|_| failure("invalid-oid"))?;
                self.sync_object(repo, &oid)?;
            }
        }
        self.authority.validate_publication_borrow(&i)?;
        let chain = match wal.begin(id, i.clone(), &self.authority)? {
            Begin::Created(c) => c,
            Begin::Existing(_) => return self.recover(repo, id),
            Begin::Compacted(c) => return self.finish_outcome(repo, id, &i, &c.outcome()?),
        };
        let i = chain.intent();
        let pin = format!("refs/fgos/git-operations/{id}/candidate");
        self.point("before-pin-cas")?;
        // Creating against an absent old value refuses a ref of any kind, a
        // symbolic one included, so no read precedes it; a refusal reads the
        // pin once to name a symbolic pin as such.
        let out = self.cas_preflighted(
            repo,
            &pin,
            &ExpectedTip::Absent,
            &expected(i.candidate(), repo.object_format())?,
        )?;
        if !out.success {
            self.ref_tip(repo, &pin)?;
            return Err(out.error("publication-pin-cas-failed"));
        }
        self.point("after-pin-cas")?;
        if tip(&self.ref_tip(repo, &pin)?) != *i.candidate() {
            return Err(failure("publication-pin-read-back-mismatch"));
        }
        self.point("pin-read-back")?;
        let prepared = self.append_after_ref_durable(repo, &wal, &chain, Phase::Prepared, &pin)?;
        let receipt = self.attempt(repo, &wal, &prepared)?;
        if matches!(receipt.attribution, Attribution::ThisInvocationWonCas) {
            for pending in wal.active(crate::wal::WAL_SCAN_BOUND).unwrap_or_default() {
                if pending.intent().kind == wal::OperationKind::PublicationCas
                    && pending.intent().resource_set == i.resource_set
                    && pending.last().operation_id != id
                {
                    let old_id = &pending.last().operation_id;
                    let _ = self
                        .supersede(repo, old_id, id)
                        .or_else(|_| self.recover(repo, old_id));
                }
            }
        }
        Ok(receipt)
    }
    fn fetch_refs(&self, repo: &RepoHandle, remote: &str, refspecs: &[String]) -> Result<Receipt> {
        self.fetch(repo, remote, refspecs)
    }
    fn push_refs(
        &self,
        repo: &RepoHandle,
        remote: &str,
        refs: &[(RefName, RefName)],
    ) -> Result<PushResult> {
        self.push(repo, remote, refs)
    }
}

static TRANSFER_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Every transfer id Publication mints starts with this. Only Publication mints ids with this prefix, and no other
/// door may use it: the journal drain reads it (it leaves such chains on `refs/fgos/` to Publication), and so does
/// the 6-hour archive age.
pub(crate) const TRANSFER_ID_PREFIX: &str = "remote-";
fn transfer_id() -> Result<String> {
    Ok(format!(
        "{TRANSFER_ID_PREFIX}{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| failure("clock-before-epoch"))?
            .as_nanos(),
        TRANSFER_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ))
}
/// One advertised mirror to install: target ref, advertised object, current tip.
type Mapping = (String, Oid, ExpectedTip);
impl<F: FileSystem> PublicationPort<'_, F> {
    fn remote_url(&self, repo: &RepoHandle, remote: &str) -> Result<(String, &'static str)> {
        let grant = self
            .remote
            .as_ref()
            .ok_or_else(|| failure("remote-authority-required"))?;
        if remote != grant.name {
            return Err(failure("remote-not-granted"));
        }
        self.authority.validate(repo)?;
        self.driver.remote_target(repo, grant)
    }
    fn remote_call(&self, repo: &RepoHandle, scheme: &str, args: &[String]) -> Result<Output> {
        let argv = crate::remote::transfer_argv(scheme, args);
        self.raw(
            repo,
            &argv.iter().map(String::as_str).collect::<Vec<_>>(),
            &[],
            true,
        )
    }
    fn transfer_intent(
        &self,
        repo: &RepoHandle,
        kind: wal::OperationKind,
        resources: Vec<String>,
    ) -> Result<(String, Intent)> {
        // One read: a transfer records the bound ref's tip as both values.
        let current = tip(&self.ref_tip(repo, &resources[0])?);
        Ok((
            transfer_id()?,
            self.intent_at(repo, kind, resources, current)?,
        ))
    }
    fn intent_at(
        &self,
        repo: &RepoHandle,
        kind: wal::OperationKind,
        resources: Vec<String>,
        current: wal::Tip,
    ) -> Result<Intent> {
        let request_digest = wal::canonical_digest(&(&kind, &resources, &self.authority.binding))?;
        Ok(Intent {
            kind,
            request_digest,
            repo_identity: self.authority.repo_identity.clone(),
            resource_set: resources,
            authority_binding: self.authority.binding.clone(),
            writer_identity: self.authority.writer.clone(),
            object_format: repo.object_format(),
            expected: current.clone(),
            next: current,
        })
    }
    fn transfer_start(
        &self,
        repo: &RepoHandle,
        wal: &Wal<&F>,
        id: &str,
        intent: Intent,
    ) -> Result<wal::Chain> {
        self.admit_pending(repo, wal, id)?;
        let chain = match wal.begin(id, intent, &self.authority)? {
            Begin::Created(c) => c,
            _ => return Err(failure("remote-operation-id-conflict")),
        };
        let chain = wal.append(&chain, Phase::Prepared)?;
        wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: chain.intent().expected.clone(),
                next: chain.intent().next.clone(),
            },
        )
        .map_err(OperationError::from)
    }
    fn transfer_finish(
        &self,
        repo: &RepoHandle,
        wal: &Wal<&F>,
        chain: &wal::Chain,
        outcome: Outcome,
    ) -> Result<Receipt> {
        let remote = match &outcome {
            Outcome::Transfer {
                acknowledged: true, ..
            } => Remote::Acknowledged,
            Outcome::Transfer { unknown: true, .. } => Remote::Unknown,
            _ => Remote::Rejected,
        };
        let c = wal.append(chain, Phase::Outcome(outcome))?;
        let mut receipt = self.finish(repo, &c)?;
        receipt.remote = remote;
        wal.compact(&c, &BoundReader { port: self, repo }, &self.authority)?;
        Ok(receipt)
    }
    fn sync_all_objects(&self, repo: &RepoHandle) -> Result<()> {
        // Includes loose fanouts and pack indexes after fetch. Never traverse
        // a symlink. The file fsync profile comes from core.fsync=all.
        let objects = repo.common_dir().join("objects");
        for e in fs::read_dir(&objects).map_err(|e| failure(e.to_string()))? {
            let e = e.map_err(|e| failure(e.to_string()))?;
            if e.file_type()
                .map_err(|e| failure(e.to_string()))?
                .is_symlink()
            {
                return Err(failure("untrusted-object-directory"));
            }
            if e.file_type().map_err(|e| failure(e.to_string()))?.is_dir() {
                self.sync_dir(&e.path())?;
            }
        }
        self.sync_dir(&objects)
    }
    fn fetch(&self, repo: &RepoHandle, remote: &str, refspecs: &[String]) -> Result<Receipt> {
        let (url, scheme) = self.remote_url(repo, remote)?;
        if refspecs.is_empty() || refspecs.len() > 4 {
            return Err(failure("invalid-publication-fetch-mapping"));
        }
        let mut allowed = crate::granted_fetch_mappings(remote)?;
        // Claims are fetched explicitly; ordinary Event Store sync need not fetch them.
        allowed.push(format!(
            "+refs/fgos/claims/*:refs/fgos/remotes/{remote}/claims/*"
        ));
        allowed.push(format!(
            "+refs/fgos/presence/*:refs/fgos/remotes/{remote}/presence/*"
        ));
        if refspecs.iter().any(|r| !allowed.contains(r)) {
            return Err(failure("fetch-destination-not-granted"));
        }
        let mut patterns = vec!["refs/fgos/events/*".to_string(), "refs/fgos/legacy".into()];
        let bodies = refspecs
            .iter()
            .any(|r| r.starts_with("+refs/fgos/mail-bodies/"));
        if bodies {
            patterns.push("refs/fgos/mail-bodies/*".into());
        }
        let claims = refspecs.iter().any(|r| r.starts_with("+refs/fgos/claims/"));
        if claims {
            patterns.push("refs/fgos/claims/*".into());
        }
        let presence = refspecs
            .iter()
            .any(|r| r.starts_with("+refs/fgos/presence/"));
        if presence {
            patterns.push("refs/fgos/presence/*".into());
        }
        let mut ls_remote = vec![
            "ls-remote".to_string(),
            "--refs".into(),
            "--".into(),
            url.clone(),
        ];
        ls_remote.extend(patterns);
        let advertised = self.remote_call(repo, scheme, &ls_remote)?;
        if !advertised.success {
            return Err(advertised.error("remote-advertisement-failed"));
        }
        let mut mappings = vec![];
        for line in text(&advertised.stdout)?.lines() {
            let (oid, source) = line
                .split_once('\t')
                .ok_or_else(|| failure("invalid-remote-advertisement"))?;
            let oid = Oid::parse(oid, repo.object_format())
                .map_err(|_| failure("remote-object-format-mismatch"))?;
            RefName::parse(source).map_err(|_| failure("invalid-remote-ref"))?;
            let target = if source.starts_with("refs/fgos/events/")
                && refspecs.iter().any(|r| r.starts_with("+refs/fgos/events/"))
            {
                format!(
                    "refs/fgos/remotes/{remote}/events/{}",
                    &source["refs/fgos/events/".len()..]
                )
            } else if bodies && source.starts_with("refs/fgos/mail-bodies/") {
                format!(
                    "refs/fgos/remotes/{remote}/mail-bodies/{}",
                    &source["refs/fgos/mail-bodies/".len()..]
                )
            } else if claims && crate::remote::claim_ref(source) {
                format!(
                    "refs/fgos/remotes/{remote}/claims/{}",
                    &source["refs/fgos/claims/".len()..]
                )
            } else if presence && crate::remote::presence_ref(source) {
                format!(
                    "refs/fgos/remotes/{remote}/presence/{}",
                    &source["refs/fgos/presence/".len()..]
                )
            } else if source == "refs/fgos/legacy"
                && refspecs
                    .iter()
                    .any(|r| r.starts_with("+refs/fgos/legacy*:"))
            {
                format!("refs/fgos/remotes/{remote}/legacy")
            } else {
                continue;
            };
            RefName::parse(&target).map_err(|_| failure("invalid-mirror-ref"))?;
            let old = self.ref_tip(repo, &target)?;
            mappings.push((target, oid, old));
        }
        mappings.sort_by(|a, b| a.0.cmp(&b.0));
        // Every mapping is its own exact-old CAS, so splitting the advertisement
        // changes no guarantee: each operation records as many mappings as fit
        // one WAL record and settles before the next begins.
        let mut rest = &mappings[..];
        loop {
            let id = transfer_id()?;
            let current = tip(&self.ref_tip(repo, self.authority.reference.as_str())?);
            let intent = |n: usize| {
                let chunk = &rest[..n];
                let mut resources = vec![self.authority.reference.as_str().into()];
                resources.extend(chunk.iter().map(|m| m.0.clone()));
                self.intent_at(
                    repo,
                    wal::OperationKind::RemoteFetch {
                        url: url.clone(),
                        refspecs: refspecs.to_vec(),
                        targets: chunk
                            .iter()
                            .map(|(name, next, old)| {
                                (name.clone(), tip(old), wal::Tip::Oid(next.as_str().into()))
                            })
                            .collect(),
                    },
                    resources,
                    current.clone(),
                )
            };
            let fits = |n: usize| -> Result<bool> { Ok(wal::intent_fits(&id, &intent(n)?)?) };
            let mut n = rest.len();
            if !fits(n)? {
                if n == 0 {
                    return Err(wal::WalError::RecordTooLarge.into());
                }
                // The largest prefix that fits; record size grows with every mapping.
                let (mut lo, mut hi) = (0, n - 1);
                while lo < hi {
                    let mid = (lo + hi).div_ceil(2);
                    if fits(mid)? {
                        lo = mid;
                    } else {
                        hi = mid - 1;
                    }
                }
                if lo == 0 {
                    return Err(wal::WalError::RecordTooLarge.into());
                }
                n = lo;
            }
            let receipt = self.fetch_operation(repo, scheme, &url, &id, intent(n)?, &rest[..n])?;
            rest = &rest[n..];
            if rest.is_empty() {
                return Ok(receipt);
            }
        }
    }
    /// Downloads and installs one recorded chunk of mirrors under operation `id`.
    fn fetch_operation(
        &self,
        repo: &RepoHandle,
        scheme: &'static str,
        url: &str,
        id: &str,
        intent: Intent,
        mappings: &[Mapping],
    ) -> Result<Receipt> {
        let wal = self.wal(repo)?;
        let chain = self.transfer_start(repo, &wal, id, intent)?;
        let result = (|| {
            self.point("before-fetch")?;
            // Download exact advertised objects without a ref destination. Mirror
            // installation below uses single-ref no-dereference exact-old CAS.
            let mut args: Vec<String> = durable_args(&[
                "fetch",
                "--no-write-fetch-head",
                "--no-tags",
                "--no-recurse-submodules",
                "--no-auto-maintenance",
                "--",
            ])
            .into_iter()
            .map(str::to_owned)
            .collect();
            args.push(url.into());
            args.extend(mappings.iter().map(|m| m.1.as_str().into()));
            if !mappings.is_empty() {
                let out = self.remote_call(repo, scheme, &args)?;
                if !out.success {
                    return Err(out.error("remote-fetch-failed-outcome-recorded-pending"));
                }
            }
            self.point("after-fetch")?;
            self.sync_all_objects(repo)?;
            let mut observations = vec![];
            for (target, oid, old) in mappings {
                let next = ExpectedTip::Oid(oid.clone());
                let out = self.cas_raw(repo, target, old, &next)?;
                if !out.success {
                    return Err(out.error("mirror-cas-failed-recovery-required"));
                }
                let observed = self.ref_tip(repo, target)?;
                if observed != next {
                    return Err(failure("mirror-read-back-mismatch"));
                }
                self.sync_refs(repo, target)?;
                observations.push((target.clone(), tip(&observed)));
            }
            self.transfer_finish(
                repo,
                &wal,
                &chain,
                Outcome::Transfer {
                    acknowledged: true,
                    unknown: false,
                    observations,
                    details: vec![],
                },
            )
        })();
        result.map_err(|e| self.pending_error(repo, id, chain.intent(), e))
    }
    fn push(
        &self,
        repo: &RepoHandle,
        remote: &str,
        refs: &[(RefName, RefName)],
    ) -> Result<PushResult> {
        let (url, scheme) = self.remote_url(repo, remote)?;
        if refs.len() != 1
            || refs[0].0 != self.authority.reference
            || refs[0].1 != self.authority.reference
            || !(refs[0].0.as_str().starts_with("refs/fgos/events/")
                || is_mail_body_ref(refs[0].0.as_str())
                || crate::remote::transfer_ref(refs[0].0.as_str())
                || refs[0].0.as_str() == "refs/fgos/legacy")
        {
            return Err(failure("push-ref-not-granted"));
        }
        let local = &refs[0].0;
        // transfer_intent reads the local ref (refusing a symbolic one).
        let spec = format!("{}:{}", local.as_str(), refs[0].1.as_str());
        let mail_body = is_mail_body_ref(local.as_str());
        let remote_old = if mail_body {
            // The lease is the mirror tip the new commit was built on, not a fresh read of the
            // remote: a remote that moved since the last fetch holds bodies that commit lacks,
            // and replacing it would lose them.
            let machine = &local.as_str()["refs/fgos/mail-bodies/".len()..];
            self.ref_tip(
                repo,
                &format!("refs/fgos/remotes/{remote}/mail-bodies/{machine}"),
            )?
        } else {
            let advertised = self.remote_call(
                repo,
                scheme,
                &[
                    "ls-remote".into(),
                    "--refs".into(),
                    "--".into(),
                    url.clone(),
                    refs[0].1.as_str().into(),
                ],
            )?;
            if !advertised.success {
                return Err(advertised.error("remote-advertisement-failed"));
            }
            let mut tip = ExpectedTip::Absent;
            for line in text(&advertised.stdout)?.lines() {
                let (oid, name) = line
                    .split_once('\t')
                    .ok_or_else(|| failure("invalid-remote-advertisement"))?;
                if name != refs[0].1.as_str() {
                    return Err(failure("unexpected-remote-ref"));
                }
                tip = ExpectedTip::Oid(
                    Oid::parse(oid, repo.object_format())
                        .map_err(|_| failure("invalid-remote-oid"))?,
                );
            }
            tip
        };

        let (id, intent) = self.transfer_intent(
            repo,
            wal::OperationKind::RemotePush {
                url: url.clone(),
                refspecs: vec![spec.clone()],
                targets: vec![(
                    local.as_str().into(),
                    tip(&remote_old),
                    tip(&self.ref_tip(repo, local.as_str())?),
                )],
            },
            vec![local.as_str().into()],
        )?;
        let wal = self.wal(repo)?;
        let chain = self.transfer_start(repo, &wal, &id, intent)?;
        let result = (|| {
            self.point("before-push")?;
            let mut args: Vec<String> = vec![
                "push".into(),
                "--atomic".into(),
                "--porcelain".into(),
                "--no-verify".into(),
                "--recurse-submodules=no".into(),
            ];
            if mail_body {
                // The lease holds the mirror tip read above; an empty value
                // means the ref must still be absent.
                let held = match &remote_old {
                    ExpectedTip::Absent => "",
                    ExpectedTip::Oid(o) => o.as_str(),
                };
                args.push(format!("--force-with-lease={}:{held}", local.as_str()));
            }
            args.extend(["--".into(), url, spec]);
            let output = self.remote_call(repo, scheme, &args);
            self.point("after-push")?;
            let mut details = vec![];
            let outcome = match output {
                Ok(out) => {
                    // Git porcelain ref result is tab-delimited; diagnostics never
                    // establish a winner or an acknowledgement on their own.
                    let lines = text(&out.stdout)?;
                    let line = lines.lines().find(|l| l.as_bytes().get(1) == Some(&b'\t'));
                    let outcome = push_outcome(line, out.success, mail_body);
                    if let (Some(l), false) =
                        (line, matches!(outcome, PushOutcome::RemoteOutcomeUnknown))
                    {
                        details.push(l.into());
                    }
                    outcome
                }
                Err(_) => PushOutcome::RemoteOutcomeUnknown,
            };
            let receipt = self.transfer_finish(
                repo,
                &wal,
                &chain,
                Outcome::Transfer {
                    acknowledged: matches!(outcome, PushOutcome::Accepted),
                    unknown: matches!(outcome, PushOutcome::RemoteOutcomeUnknown),
                    observations: vec![],
                    details,
                },
            )?;
            Ok(PushResult {
                receipt,
                refs: vec![(local.clone(), outcome)],
            })
        })();
        result.map_err(|e| self.pending_error(repo, &id, chain.intent(), e))
    }
}

impl<F: FileSystem> PublicationPort<'_, F> {
    /// Release only this operation's exact pin, then retain its immutable id
    /// binding/terminal evidence through WAL compaction. Never delete evidence
    /// of an unresolved attempt or a native Git lock artifact.
    pub fn release_pin_and_compact(
        &self,
        repo: &RepoHandle,
        id: &str,
    ) -> Result<wal::CompactReceipt> {
        let wal = self.wal(repo)?;
        let mut chain = match wal.inspect(id) {
            Ok(chain) => chain,
            // Already compacted (for example by a later publication's
            // admission): the ledger entry is the result.
            Err(WalError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                return wal
                    .compacted(id)?
                    .ok_or_else(|| OperationError::from(WalError::Io(e)));
            }
            Err(e) => return Err(OperationError::from(e)),
        };
        self.authority.validate_publication_borrow(chain.intent())?;
        if chain.outcome().is_none() {
            return Err(recovery("operation-recovery-required"));
        }
        if chain.intent().kind != wal::OperationKind::PublicationCas {
            return wal
                .compact(&chain, &BoundReader { port: self, repo }, &self.authority)
                .map_err(OperationError::from);
        }
        let pin = format!("refs/fgos/git-operations/{id}/candidate");
        let resumed = !matches!(chain.last_state(), Phase::Outcome(_));
        if !resumed {
            chain = wal.append(
                &chain,
                Phase::PinReleaseAttempt {
                    prior_target_attempt: None,
                    expected: chain.intent().candidate().clone(),
                    next: Tip::Absent,
                },
            )?;
        }
        // The pin name is unique to this operation id, written once before
        // Prepared, and nothing but this release touches it after the
        // operation is terminal. So a pin still equal to the recorded
        // candidate proves the earlier delete did not take effect (no ABA is
        // possible), and the same exact-old delete is re-issued. Absence is
        // the terminal observation; any other value preserves the evidence.
        // A native lock blocks the delete, is never removed here, and a later
        // call completes once it is gone.
        if matches!(chain.last_state(), Phase::PinReleaseAttempt { .. }) {
            let candidate = expected(chain.intent().candidate(), repo.object_format())?;
            // A first release finds the pin in place; a resumed one usually
            // finds it already gone. The read is the symbolic preflight of
            // the delete below, so the delete does not read again.
            let now = self.tip_expecting(
                repo,
                &pin,
                if resumed {
                    &ExpectedTip::Absent
                } else {
                    &candidate
                },
            )?;
            if now == candidate {
                let out = self.cas_preflighted(repo, &pin, &candidate, &ExpectedTip::Absent)?;
                if !out.success && self.ref_tip(repo, &pin)? != ExpectedTip::Absent {
                    return Err(out.error("pin-release-failed"));
                }
            } else if now != ExpectedTip::Absent {
                return Err(recovery("operation-recovery-required"));
            }
            chain = self.append_after_ref_durable(repo, &wal, &chain, Phase::PinReleased, &pin)?;
        }
        wal.compact(&chain, &BoundReader { port: self, repo }, &self.authority)
            .map_err(OperationError::from)
    }
}

impl<F: FileSystem> Inspect for PublicationPort<'_, F> {
    fn resolve_head(&self, repo: &RepoHandle) -> Result<HeadFact> {
        Inspect::resolve_head(self.driver, repo)
    }
    fn list_tree(
        &self,
        repo: &RepoHandle,
        revision: &Oid,
        prefix: &[u8],
        cursor: Option<TreeCursor>,
        max_entries: usize,
    ) -> Result<TreePage> {
        Inspect::list_tree(self.driver, repo, revision, prefix, cursor, max_entries)
    }
    fn list_refs(
        &self,
        repo: &RepoHandle,
        prefixes: &[RefPrefix],
        cursor: Option<RefCursor>,
        max_entries: usize,
    ) -> Result<RefPage> {
        Inspect::list_refs(self.driver, repo, prefixes, cursor, max_entries)
    }
    fn read_paths_at(
        &self,
        repo: &RepoHandle,
        revision: &Oid,
        paths: &[Vec<u8>],
        max_blob_bytes: usize,
    ) -> Result<Vec<PathRead>> {
        Inspect::read_paths_at(self.driver, repo, revision, paths, max_blob_bytes)
    }
    fn read_paths_at_many(
        &self,
        repo: &RepoHandle,
        reads: &[(Oid, Vec<Vec<u8>>)],
        max_blob_bytes: usize,
    ) -> Result<Vec<Vec<PathRead>>> {
        Inspect::read_paths_at_many(self.driver, repo, reads, max_blob_bytes)
    }

    fn walk_commits(
        &self,
        repo: &RepoHandle,
        tips: &[Oid],
        stop: &[Oid],
        cursor: Option<WalkCursor>,
        bounds: WalkBounds,
    ) -> Result<WalkPage> {
        Inspect::walk_commits(self.driver, repo, tips, stop, cursor, bounds)
    }
    fn configured_fetch_refspecs(&self, r: &RepoHandle, remote: &str) -> Result<Vec<ConfigFact>> {
        Inspect::configured_fetch_refspecs(self.driver, r, remote)
    }
    fn push_refspecs(&self, r: &RepoHandle, remote: &str) -> Result<Vec<ConfigFact>> {
        Inspect::push_refspecs(self.driver, r, remote)
    }
    fn remote_url(&self, r: &RepoHandle, remote: &str) -> Result<String> {
        Inspect::remote_url(self.driver, r, remote)
    }
    fn machine_id(&self, r: &RepoHandle) -> Result<Option<ConfigFact>> {
        Inspect::machine_id(self.driver, r)
    }
    fn git_floor_verdict(&self) -> Result<GitFloorVerdict> {
        Inspect::git_floor_verdict(self.driver)
    }
    fn fetch_mapping_provenance(
        &self,
        r: &RepoHandle,
        remote: &str,
    ) -> Result<Option<FetchMappingProvenance>> {
        Inspect::fetch_mapping_provenance(self.driver, r, remote)
    }
    fn resolve_repo(&self, path: &Path) -> Result<ResolveRepo> {
        Inspect::resolve_repo(self.driver, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forced_update_is_accepted_only_for_a_mail_body_ref() {
        let line = Some("+\trefs/fgos/x:refs/fgos/x\ta..b (forced update)");
        assert!(matches!(
            push_outcome(line, true, true),
            PushOutcome::Accepted
        ));
        assert!(matches!(
            push_outcome(line, true, false),
            PushOutcome::RejectedOther { .. }
        ));
        let stale = Some("!\trefs/fgos/x:refs/fgos/x\t[rejected] (stale info)");
        assert!(matches!(
            push_outcome(stale, true, true),
            PushOutcome::RejectedNonFastForward { .. }
        ));
    }
}

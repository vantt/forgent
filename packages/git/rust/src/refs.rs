//! Non-event branch mutations. One rank-40 hold covers membership, CAS and read-back.
use crate::{
    driver::Policy,
    wal::{self, Begin, Intent, OperationKind, Outcome, Phase, Tip, Wal},
    *,
};
use fgos_holder_lock::{BorrowedHandle, LockScope, Wait};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

/// The all-zero id `update-ref` reads as "no such ref", in the repository's hash length.
pub(crate) fn zero_oid(format: ObjectFormat) -> String {
    "0".repeat(if format == ObjectFormat::Sha1 { 40 } else { 64 })
}
pub(crate) fn tip(value: &ExpectedTip) -> Tip {
    match value {
        ExpectedTip::Absent => Tip::Absent,
        ExpectedTip::Oid(o) => Tip::Oid(o.as_str().into()),
    }
}
pub(crate) fn expected(value: &Tip, repo: &RepoHandle) -> Result<ExpectedTip> {
    Ok(match value {
        Tip::Absent => ExpectedTip::Absent,
        Tip::Oid(s) => ExpectedTip::Oid(Oid::parse(s, repo.object_format()).map_err(failure)?),
    })
}
pub(crate) fn direct(driver: &GitDriver, repo: &RepoHandle, name: &RefName) -> Result<ExpectedTip> {
    match driver.resolve_ref(repo, name)? {
        RefValue::Absent => Ok(ExpectedTip::Absent),
        RefValue::Direct(o) => Ok(ExpectedTip::Oid(o)),
        RefValue::Symbolic(_) => Err(failure("symbolic-ref-refused")),
    }
}
pub(crate) struct Authority<'a> {
    pub scope: &'a LockScope<'a>,
    pub binding: String,
}
impl wal::PublicationAuthority for Authority<'_> {
    fn validate_publication_borrow(&self, i: &Intent) -> wal::WalResult<()> {
        self.scope
            .validate()
            .map_err(|_| wal::WalError::PublicationBorrowUnavailable)?;
        if self.binding != i.authority_binding {
            return Err(wal::WalError::PublicationBorrowUnavailable);
        }
        Ok(())
    }
}
fn checkout_facts(rows: &[(WorktreeFact, Option<RepoHandle>)]) -> Vec<(Vec<u8>, Option<RefName>)> {
    rows.iter()
        .map(|(f, _)| (f.path.clone(), f.branch.clone()))
        .collect()
}
/// Shared post-attempt classification. Only a third-party tip is a CAS loss.
pub(crate) fn classify_ref_attempt(
    out: crate::driver::Output,
    observed: &ExpectedTip,
    old: &ExpectedTip,
    next: &ExpectedTip,
    before: &[(WorktreeFact, Option<RepoHandle>)],
    after: &[(WorktreeFact, Option<RepoHandle>)],
) -> Result<bool> {
    if checkout_facts(before) != checkout_facts(after) {
        return Err(recovery("checkout-switch-recovery-required"));
    }
    if !out.success {
        if observed == old || observed == next {
            return Err(out.error("ref-write-failed-recovery-required"));
        }
        return Ok(true);
    }
    if observed != next {
        return Err(recovery("ref-read-back-recovery-required"));
    }
    Ok(false)
}
/// What a ref-admission door needs to settle another writer's dead chain before it refuses: the driver and repository
/// that run the recovery, the locks the door already holds (lent to the recovery), and the caller's own writer.
pub(crate) struct Settle<'a, 'b> {
    pub driver: &'a GitDriver,
    pub repo: &'a RepoHandle,
    pub held: &'a [BorrowedHandle<'b>],
    pub writer: &'a str,
}
/// The chains a settle pass tried and failed to settle, with the cause, so the refusal that follows names it.
#[derive(Default)]
pub(crate) struct Settled {
    settled: Vec<String>,
    failed: Vec<(String, String)>,
}
impl Settled {
    /// The chain `id` was settled by this pass.
    pub(crate) fn settled(&self, id: &str) -> bool {
        self.settled.iter().any(|s| s == id)
    }
    /// Every due chain failed with `cause` (the locks the recovery needs could not be lent).
    pub(crate) fn failed_all(due: Vec<(String, String)>, cause: &str) -> Self {
        Self {
            settled: Vec::new(),
            failed: due
                .into_iter()
                .map(|(id, _)| (id, cause.to_owned()))
                .collect(),
        }
    }
    pub(crate) fn attach(&self, error: OperationError) -> OperationError {
        match error.operation_id.clone() {
            Some(id) => self.attach_for(error, &id),
            None => error,
        }
    }
    /// Names the failed settle of chain `id` on the refusal that chain causes.
    pub(crate) fn attach_for(&self, error: OperationError, id: &str) -> OperationError {
        match self.failed.iter().find(|(failed, _)| failed == id) {
            Some((_, cause)) => {
                error.with_diagnostic(format!("settling the dead writer's chain failed: {cause}"))
            }
            None => error,
        }
    }
    /// Admission after the settle pass: refuses as before, naming a failed settle.
    pub(crate) fn admit<F: wal::FileSystem>(
        &self,
        wal: &Wal<F>,
        id: &str,
        resources: &[String],
    ) -> Result<()> {
        admission_with_land(wal, id, resources, None).map_err(|e| self.attach(e))
    }
    /// The same, exempting the land's own pre-attempt chain on its destination.
    pub(crate) fn admit_land<F: wal::FileSystem>(
        &self,
        wal: &Wal<F>,
        id: &str,
        resources: &[String],
        binding: &str,
        driver: &GitDriver,
        repo: &RepoHandle,
    ) -> Result<()> {
        admission_with_land(wal, id, resources, Some((binding, driver, repo)))
            .map_err(|e| self.attach(e))
    }
}
/// The one step that settles another writer's unfinished chain on `resources` before admission answers
/// `resource-recovery-required`: the chain's writer is another writer than the caller's, proven dead by the process
/// facts the chain recorded (this door holds no Identity proof), the chain has no outcome, and its git-operation
/// lock is not held. A Land chain (settled by a land's own catch-up), a publication CAS and a worktree chain are not
/// settled here. Runs before the door takes worktree-admin, because the recovery takes it itself.
pub(crate) fn settle_dead_writer_chains<F: wal::FileSystem>(
    settle: &Settle<'_, '_>,
    wal: &Wal<F>,
    id: &str,
    resources: &[String],
) -> Settled {
    settle_chains(
        settle,
        dead_writer_chains(settle.repo, wal, settle.writer, id, resources),
    )
}
/// The chains (id, writer) whose settle is due on `resources`; one read of `wal.active`. Every settle door uses this
/// filter: another writer than `writer`, an unfinished chain of a settleable kind, no live git-operation lock.
pub(crate) fn dead_writer_chains<F: wal::FileSystem>(
    repo: &RepoHandle,
    wal: &Wal<F>,
    writer: &str,
    id: &str,
    resources: &[String],
) -> Vec<(String, String)> {
    let mut due = Vec::new();
    let Ok(active) = wal.active(crate::wal::WAL_SCAN_BOUND) else {
        return due;
    };
    for chain in active {
        let intent = chain.intent();
        let chain_id = &chain.last().operation_id;
        if chain_id == id
            || !intent.resource_set.iter().any(|r| resources.contains(r))
            || !matches!(
                intent.kind,
                OperationKind::RefUpdate { .. }
                    | OperationKind::RefDelete
                    | OperationKind::RemoteFetch { .. }
                    | OperationKind::RemotePush { .. }
                    | OperationKind::ScopedCommit(_)
                    | OperationKind::Sync(_)
                    | OperationKind::Restore(_)
            )
            || intent.writer_identity.is_empty()
            || intent.writer_identity == writer
            || wal.operation_live(chain_id)
            || !crate::incidents::writer_proven_dead(
                repo.common_dir(),
                chain_id,
                &intent.writer_identity,
                &|_| false,
            )
        {
            continue;
        }
        due.push((chain_id.clone(), intent.writer_identity.clone()));
    }
    due
}
/// Settles the due chains through the one settle door, lending the locks `settle.held` names.
pub(crate) fn settle_chains(settle: &Settle<'_, '_>, due: Vec<(String, String)>) -> Settled {
    let mut settled = Settled::default();
    for (chain_id, chain_writer) in due {
        let lent = settle
            .held
            .iter()
            .map(|h| BorrowedHandle::new(h.as_ref()))
            .collect::<std::result::Result<Vec<_>, _>>();
        let outcome = match lent {
            Ok(lent) => crate::incidents::settle_pending_chain(
                settle.driver,
                settle.repo,
                lent,
                &chain_id,
                &chain_writer,
                settle.writer,
                &|_| false,
            )
            .result
            .map(|_| ()),
            Err(e) => Err(failure(format!("{e:?}"))),
        };
        match outcome {
            Ok(()) => settled.settled.push(chain_id),
            Err(error) => settled.failed.push((chain_id, error.cause)),
        }
    }
    settled
}
/// Ref admission without a settle pass, for a door that cannot recover another writer's chain (worktree doors).
pub(crate) fn admission<F: wal::FileSystem>(
    wal: &Wal<F>,
    id: &str,
    resources: &[String],
) -> Result<()> {
    admission_with_land(wal, id, resources, None)
}
/// Ref admission after the one settle step: a dead writer's chain on `resources` is settled first.
pub(crate) fn admission_settling<F: wal::FileSystem>(
    settle: &Settle<'_, '_>,
    wal: &Wal<F>,
    id: &str,
    resources: &[String],
) -> Result<()> {
    settle_dead_writer_chains(settle, wal, id, resources).admit(wal, id, resources)
}
pub(crate) fn admission_land<F: wal::FileSystem>(
    settle: &Settle<'_, '_>,
    wal: &Wal<F>,
    id: &str,
    resources: &[String],
    binding: &str,
) -> Result<()> {
    settle_dead_writer_chains(settle, wal, id, resources).admit_land(
        wal,
        id,
        resources,
        binding,
        settle.driver,
        settle.repo,
    )
}
fn admission_with_land<F: wal::FileSystem>(
    wal: &Wal<F>,
    id: &str,
    resources: &[String],
    land_binding: Option<(&str, &GitDriver, &RepoHandle)>,
) -> Result<()> {
    // One read: `active` fails closed on a corrupt or truncated chain, on the bound, on a
    // stray entry and on a pre-intent artifact.
    for chain in wal
        .active(crate::wal::WAL_SCAN_BOUND)
        .map_err(|_| recovery("git-wal-unreadable"))?
    {
        let exempt = if let Some((binding, driver, repo)) = land_binding {
            if binding == chain.intent().authority_binding
                && matches!(&chain.intent().kind, OperationKind::Land(_))
            {
                let attempted = chain
                    .records()
                    .iter()
                    .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }));
                if !attempted {
                    true
                } else {
                    let OperationKind::Land(p) = &chain.intent().kind else {
                        unreachable!()
                    };
                    let current = direct(
                        driver,
                        repo,
                        &RefName::parse(&p.request.destination).map_err(failure)?,
                    )?;
                    match (&chain.intent().next, current) {
                        (Tip::Oid(next), ExpectedTip::Oid(current)) => {
                            let next = Oid::parse(next, repo.object_format()).map_err(failure)?;
                            current != next && !driver.ancestry(repo, &next, &current)?
                        }
                        _ => true,
                    }
                }
            } else {
                false
            }
        } else {
            false
        };
        if chain.last().operation_id != id
            && chain.intent().resource_set.iter().any(|r| {
                (resources.contains(r) && !(exempt
                    && matches!(&chain.intent().kind, OperationKind::Land(p) if &p.request.destination == r)))
                    || matches!(
                        chain.intent().kind,
                        OperationKind::WorktreeCreate { .. }
                            | OperationKind::WorktreeRemove { .. }
                            | OperationKind::WorktreeMove { .. }
                    ) && resources.iter().any(|checkout| {
                        checkout
                            .strip_prefix(r)
                            .is_some_and(|tail| tail.starts_with(":custody:"))
                    })
            })
        {
            let op_id = &chain.last().operation_id;
            if wal.operation_live(op_id) {
                // A live writer owns the chain: retry, do not recover.
                let kind = chain.intent().kind.name();
                let mut e = busy("resource-busy")
                    .with_diagnostic(format!("operation {op_id} ({kind}) is held by a live writer"));
                e.operation_id = Some(op_id.clone());
                return Err(e);
            }
            return Err(pending(recovery("resource-recovery-required"), op_id));
        }
    }
    Ok(())
}
pub(crate) fn receipt(
    id: &str,
    i: &Intent,
    observed: ExpectedTip,
    won: bool,
    checkout: Checkout,
    remote: Remote,
) -> Result<Receipt> {
    let at_candidate = tip(&observed) == i.next
        && !matches!(
            i.kind,
            OperationKind::RemoteFetch { .. } | OperationKind::RemotePush { .. }
        );
    Ok(Receipt {
        operation_id: id.into(),
        request_digest: i.request_digest.clone(),
        local_effect: LocalEffect {
            expected: match &i.expected {
                Tip::Absent => ExpectedTip::Absent,
                Tip::Oid(s) => ExpectedTip::Oid(Oid::parse(s, i.object_format).map_err(failure)?),
            },
            published_oid: if won {
                match &i.next {
                    Tip::Oid(s) => Some(Oid::parse(s, i.object_format).map_err(failure)?),
                    _ => None,
                }
            } else {
                None
            },
            observed_tip: observed,
            publication_state: if won {
                PublicationState::CasObservedSuccessful
            } else if at_candidate {
                PublicationState::CurrentlyAtCandidate
            } else {
                PublicationState::Unknown
            },
        },
        checkout,
        durability: Durability {
            level: DurabilityLevel::ProcessCrash,
            capability_evidence: vec![
                "WAL and ref directory sync; stable media not certified".into()
            ],
        },
        remote,
        consumer_settlement: ConsumerSettlement::NotOwnedByGit,
        attribution: if won {
            Attribution::ThisInvocationWonCas
        } else if at_candidate {
            Attribution::EffectObservedOnly
        } else {
            Attribution::Uncertain
        },
        warnings: vec![],
    })
}
/// Every existing directory from the ref's parent up to the common dir (and
/// `reftable/` for that backend): the directory chain of a ref created,
/// changed or deleted. A reftable repository keeps no loose refs, so its chain
/// is the table directory and the common dir.
pub(crate) fn ref_dirs(repo: &RepoHandle, reference: &str) -> Result<Vec<PathBuf>> {
    let common = repo.common_dir();
    if repo.layout().refs == RefStorage::Reftable {
        return Ok(vec![common.join("reftable"), common.to_path_buf()]);
    }
    let mut dirs = Vec::new();
    let mut path = common
        .join(reference)
        .parent()
        .ok_or_else(|| failure("untrusted-ref-directory"))?
        .to_path_buf();
    loop {
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => dirs.push(path.clone()),
            Ok(_) => return Err(failure("untrusted-ref-directory")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(failure(e)),
        }
        if path == common {
            return Ok(dirs);
        }
        path = path
            .parent()
            .ok_or_else(|| failure("untrusted-ref-directory"))?
            .into();
    }
}
/// Fsync a chain from `ref_dirs`, together when `concurrent`. A directory
/// that a concurrent ref deletion pruned in the meantime has no entry left to
/// make durable, and its removal is made durable by its parent, which is in
/// the chain: it is skipped, never an error.
pub(crate) fn sync_ref_dirs(dirs: &[PathBuf], concurrent: bool) -> std::io::Result<()> {
    let one_by_one = || {
        dirs.iter()
            .try_for_each(|dir| match fgos_durable_file::sync_directory(dir) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            })
    };
    let synced = if concurrent {
        let paths: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
        match fgos_durable_file::sync_directories(&paths) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => one_by_one(),
            other => other,
        }
    } else {
        one_by_one()
    };
    synced.map_err(|e| std::io::Error::new(e.kind(), format!("directory-fsync: {e}")))
}
pub(crate) fn sync_refs(repo: &RepoHandle, reference: &RefName) -> Result<()> {
    sync_ref_dirs(&ref_dirs(repo, reference.as_str())?, false).map_err(failure)
}
pub(crate) fn pending(mut e: OperationError, id: &str) -> OperationError {
    e.code = ResultCode::RecoveryRequired;
    e.operation_id = Some(id.into());
    e
}
pub(crate) fn byte_path(bytes: &[u8]) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(Path::new(std::ffi::OsStr::from_bytes(bytes)).into())
    }
    #[cfg(not(unix))]
    {
        Ok(PathBuf::from(std::str::from_utf8(bytes).map_err(failure)?))
    }
}
/// The shortest leading part of `path` where something on disk stands in the way of writing it: a
/// component that is not a directory, or anything at the full path. A symlink is never followed, and
/// only an absent component means the path is free.
fn standing_in_the_way<'a>(root: &Path, path: &'a [u8]) -> Result<Option<&'a [u8]>> {
    let ends = path
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b'/')
        .map(|(i, _)| i)
        .chain([path.len()]);
    for end in ends {
        let part = &path[..end];
        match fs::symlink_metadata(root.join(byte_path(part)?)) {
            Ok(meta) if meta.is_dir() && end < path.len() => (),
            Ok(_) => return Ok(Some(part)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(failure(e)),
        }
    }
    Ok(None)
}
/// The longest leading part of `path` that is UTF-8 and ends at a directory boundary, `""` when no
/// leading part is. Every cut falls on a `/`, which can never continue a UTF-8 sequence, so a part
/// that is not UTF-8 has no longer leading part that is.
fn utf8_parent(path: &[u8]) -> &str {
    path.iter()
        .enumerate()
        .filter(|(_, b)| **b == b'/')
        .filter_map(|(i, _)| std::str::from_utf8(&path[..i]).ok())
        .last()
        .unwrap_or("")
}
/// Whether `path` is `hit` itself or lies under it, compared as bytes.
fn at_or_under(path: &[u8], hit: &[u8]) -> bool {
    path == hit
        || path
            .strip_prefix(hit)
            .is_some_and(|rest| rest.starts_with(b"/"))
}
pub(crate) fn install_pin(
    driver: &GitDriver,
    repo: &RepoHandle,
    admin: &fgos_holder_lock::Handle,
    id: &str,
    candidate: &Oid,
) -> Result<()> {
    let pin =
        RefName::parse(&format!("refs/fgos/git-operations/{id}/candidate")).map_err(failure)?;
    // A durable intent can outlive pin installation but precede Prepared.
    // Reuse only the exact candidate; a different/symbolic pin still refuses.
    if direct(driver, repo, &pin)? != ExpectedTip::Oid(candidate.clone()) {
        let pinned = driver.publication_call(
            repo,
            admin,
            &durable_args(&[
                "update-ref",
                "--no-deref",
                pin.as_str(),
                candidate.as_str(),
                &zero_oid(repo.object_format()),
            ]),
            &[],
            false,
            Duration::from_secs(30),
        )?;
        if !pinned.success || direct(driver, repo, &pin)? != ExpectedTip::Oid(candidate.clone()) {
            return Err(recovery("pin-recovery-required"));
        }
    }
    sync_refs(repo, &pin)?;
    let objects = repo.common_dir().join("objects");
    let fanout = objects.join(&candidate.as_str()[..2]);
    if fanout.is_dir() {
        fgos_durable_file::sync_directory(&fanout).map_err(failure)?;
    }
    fgos_durable_file::sync_directory(&objects).map_err(failure)?;
    Ok(())
}
pub(crate) fn release_pin<F: wal::FileSystem>(
    driver: &GitDriver,
    repo: &RepoHandle,
    admin: &fgos_holder_lock::Handle,
    wal: &Wal<F>,
    terminal: &wal::Chain,
) -> Result<()> {
    if matches!(terminal.last_state(), Phase::PinReleased) {
        return Ok(());
    }
    let candidate = match terminal.intent().candidate() {
        Tip::Oid(s) => s,
        _ => return Err(failure("pin-candidate-missing")),
    };
    let pin = RefName::parse(&format!(
        "refs/fgos/git-operations/{}/candidate",
        terminal.last().operation_id
    ))
    .map_err(failure)?;
    let release = if matches!(terminal.last_state(), Phase::PinReleaseAttempt { .. }) {
        terminal.clone()
    } else {
        wal.append(
            terminal,
            Phase::PinReleaseAttempt {
                prior_target_attempt: None,
                expected: Tip::Oid(candidate.clone()),
                next: Tip::Absent,
            },
        )?
    };
    match direct(driver, repo, &pin)? {
        ExpectedTip::Absent => (),
        ExpectedTip::Oid(oid) if oid.as_str() == candidate => {
            let out = driver.publication_call(
                repo,
                admin,
                &durable_args(&["update-ref", "--no-deref", "-d", pin.as_str(), candidate]),
                &[],
                false,
                Duration::from_secs(30),
            )?;
            if !out.success || direct(driver, repo, &pin)? != ExpectedTip::Absent {
                return Err(recovery("pin-release-recovery-required"));
            }
        }
        _ => return Err(recovery("pin-release-recovery-required")),
    }
    sync_refs(repo, &pin)?;
    wal.append(&release, Phase::PinReleased)?;
    Ok(())
}
impl GitDriver {
    /// The ignored files the move from `old` to `next` would overwrite. A two-tree `read-tree -m -u`
    /// writes only paths that differ between the trees, so only those are looked up on disk, and Git is
    /// asked about a path only when something stands in its way: the cost follows the move, never the
    /// amount of ignored content in the checkout. A submodule is such a path even when its history is
    /// ignored, because the move still writes a directory where the gitlink stands.
    pub(crate) fn ignored_checkout_collisions(
        &self,
        repo: &RepoHandle,
        old: &str,
        next: &str,
    ) -> Result<Vec<Vec<u8>>> {
        let root = repo
            .work_tree()
            .ok_or_else(|| failure("checkout-work-tree-required"))?;
        let written = self.checked(
            repo,
            &[
                "diff",
                "--ignore-submodules=none",
                "--name-only",
                "--no-renames",
                "--no-relative",
                "--diff-filter=d",
                "-z",
                old,
                next,
            ],
            Policy::Inspect,
        )?;
        // A hit Git can name is asked for by its own literal path. A hit whose bytes are not UTF-8 is
        // asked for by its longest UTF-8 parent directory, or with no path part at all when it has
        // none, and that answer is kept to the bytes at or under the hit. The key is the pathspec, empty
        // for the group that passes no path part; the value is `None` when every path Git prints there is
        // a collision.
        let mut asked: BTreeMap<String, Option<std::collections::BTreeSet<Vec<u8>>>> =
            BTreeMap::new();
        for path in written.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            let Some(hit) = standing_in_the_way(root, path)? else {
                continue;
            };
            match std::str::from_utf8(hit) {
                Ok(literal) => {
                    asked.insert(format!(":(top,literal){literal}"), None);
                }
                Err(_) => {
                    let parent = utf8_parent(hit);
                    let pathspec = match parent.is_empty() {
                        true => String::new(),
                        false => format!(":(top,literal){parent}"),
                    };
                    // A group that already keeps everything needs no filter.
                    if let Some(keep) = asked
                        .entry(pathspec)
                        .or_insert_with(|| Some(Default::default()))
                    {
                        keep.insert(hit.to_vec());
                    }
                }
            }
        }
        let groups: Vec<_> = asked.iter().collect();
        let mut collisions = std::collections::BTreeSet::new();
        // Bounded groups keep the argument list under the system limit.
        for group in groups.chunks(256) {
            let mut args = vec![
                "ls-files",
                "--full-name",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
            ];
            args.extend(
                group
                    .iter()
                    .map(|(pathspec, _)| pathspec.as_str())
                    .filter(|pathspec| !pathspec.is_empty()),
            );
            let listed = self.checked(repo, &args, Policy::Inspect)?;
            collisions.extend(
                listed
                    .split(|b| *b == 0)
                    .filter(|p| !p.is_empty())
                    .filter(|p| {
                        group.iter().any(|(_, keep)| {
                            keep.as_ref()
                                .is_none_or(|hits| hits.iter().any(|hit| at_or_under(p, hit)))
                        })
                    })
                    .map(<[u8]>::to_vec),
            );
        }
        Ok(collisions.into_iter().collect())
    }

    /// The topology of a registered checkout, `None` for a bare one. A registration that is
    /// prunable, still initializing or does not resolve is uncertain, and nothing proceeds on it.
    pub(crate) fn registered_topology(
        &self,
        repo: &RepoHandle,
        fact: &WorktreeFact,
    ) -> Result<Option<RepoHandle>> {
        if fact.prunable.is_some() || fact.locked.as_deref() == Some(b"initializing") {
            return Err(failure("worktree-registration-uncertain"));
        }
        if fact.bare {
            return Ok(None);
        }
        match self.resolve_topology(&byte_path(&fact.path)?, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => Ok(Some(r)),
            _ => Err(failure("worktree-registration-uncertain")),
        }
    }
    pub(crate) fn checkouts(
        &self,
        repo: &RepoHandle,
    ) -> Result<Vec<(WorktreeFact, Option<RepoHandle>)>> {
        let mut cursor = None;
        let mut result = vec![];
        loop {
            let page = self.list_worktrees(repo, cursor, 4096)?;
            for fact in page.entries {
                let resolved = match self.registered_topology(repo, &fact)? {
                    Some(mut r) => {
                        // Same checkout, same operation: reuse stamp-validated facts.
                        // Other worktrees can have different worktree config.
                        if let Some(config) = repo
                            .checkout_config
                            .as_ref()
                            .filter(|_| r.same_checkout(repo))
                        {
                            r.object_format = repo.object_format;
                            r.layout = repo.layout.clone();
                            r.checkout_config = Some(std::sync::Mutex::new(
                                config
                                    .lock()
                                    .map_err(|_| failure("config-cache-poisoned"))?
                                    .clone(),
                            ));
                        } else {
                            r = match self
                                .resolve_repo(&byte_path(&fact.path)?, repo.trusted_main_root())?
                            {
                                ResolveRepo::Repository(r) => r,
                                _ => return Err(failure("worktree-registration-uncertain")),
                            };
                        }
                        Some(r)
                    }
                    None => None,
                };
                // Resolve registered admin HEAD, never a worker gitfile.
                if let Some(r) = &resolved {
                    self.preflight(r)?;
                    let head = self.invoke(
                        Some(r),
                        r.trusted_main_root(),
                        &["symbolic-ref", "-q", "HEAD"],
                        Policy::Inspect,
                        None,
                        true,
                        4096,
                        Duration::from_secs(30),
                    )?;
                    let branch = if head.success {
                        Some(head.stdout.strip_suffix(b"\n").unwrap_or(&head.stdout))
                    } else if head.code == Some(1) {
                        None
                    } else {
                        return Err(head.error("worktree-head-unreadable"));
                    };
                    if branch != fact.branch.as_ref().map(|b| b.as_str().as_bytes()) {
                        return Err(failure("worktree-head-uncertain"));
                    }
                }
                result.push((fact, resolved));
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        Ok(result)
    }
    /// `ensureBranch` means exact expected absence, not blind branch overwrite.
    pub fn ensure_branch(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        name: &RefName,
        next: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.change_ref(
            repo,
            held,
            name,
            &ExpectedTip::Absent,
            &ExpectedTip::Oid(next.clone()),
            false,
            writer,
            id,
            &wal::OsFileSystem,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn advance_ref(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        name: &RefName,
        old: &Oid,
        next: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.change_ref(
            repo,
            held,
            name,
            &ExpectedTip::Oid(old.clone()),
            &ExpectedTip::Oid(next.clone()),
            false,
            writer,
            id,
            &wal::OsFileSystem,
        )
    }
    pub fn delete_ref(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        name: &RefName,
        old: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.change_ref(
            repo,
            held,
            name,
            &ExpectedTip::Oid(old.clone()),
            &ExpectedTip::Absent,
            false,
            writer,
            id,
            &wal::OsFileSystem,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn fast_forward_checked_out(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        name: &RefName,
        old: &Oid,
        next: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.change_ref(
            repo,
            held,
            name,
            &ExpectedTip::Oid(old.clone()),
            &ExpectedTip::Oid(next.clone()),
            true,
            writer,
            id,
            &wal::OsFileSystem,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn change_ref<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        name: &RefName,
        old: &ExpectedTip,
        next: &ExpectedTip,
        checkout: bool,
        writer: &str,
        id: &str,
        filesystem: &F,
    ) -> Result<Receipt> {
        if !name.as_str().starts_with("refs/heads/") || writer.is_empty() || old == next {
            return Err(failure("invalid-refs-request"));
        }
        let settled = match Wal::open_with(repo, filesystem) {
            Ok(wal) => settle_dead_writer_chains(
                &Settle {
                    driver: self,
                    repo,
                    held: &held,
                    writer,
                },
                &wal,
                id,
                std::slice::from_ref(&name.as_str().to_owned()),
            ),
            Err(_) => Settled::default(),
        };
        let custody_path = held
            .iter()
            .find(|h| h.as_ref().name() == "dispatch-cwd")
            .map(|h| h.as_ref().path().to_owned());
        let scope = acquire_worktree_admin(repo, held, Wait::Ms(5000))?;
        let admin = scope.handle("worktree-admin").expect("acquired");
        let before = self.checkouts(repo)?;
        let mut used = vec![];
        for row in &before {
            let in_use = branch_in_use(&row.0, row.1.as_ref(), name)?;
            if in_use {
                used.push(row);
            }
        }
        let tree = if checkout {
            if used.len() != 1 {
                return Err(failure("checkout-custody-required"));
            }
            let target = used[0]
                .1
                .as_ref()
                .ok_or_else(|| failure("checkout-custody-required"))?;
            if target.work_tree.as_deref() == Some(repo.trusted_main_root()) {
                return Err(failure("main-checkout-fast-forward-refused"));
            }
            if used[0].0.branch.as_ref() != Some(name) {
                return Err(failure("branch-in-use"));
            }
            let root = target
                .work_tree
                .as_ref()
                .ok_or_else(|| failure("checkout-custody-required"))?;
            let lock = custody_lock_path(repo, root)?;
            if custody_path.as_ref() != Some(&lock) {
                return Err(failure("checkout-custody-required"));
            }
            if !self
                .status(
                    target,
                    Untracked::All,
                    Submodules::Configured,
                    Ignored::Excluded,
                    None,
                    1,
                )?
                .entries
                .is_empty()
            {
                return Err(failure("checkout-dirty"));
            }
            if let (ExpectedTip::Oid(a), ExpectedTip::Oid(b)) = (old, next) {
                if !self.ancestry(repo, a, b)? {
                    return Err(failure("not-fast-forward"));
                }
            } else {
                return Err(failure("invalid-fast-forward"));
            }
            Some(target)
        } else {
            if !used.is_empty() {
                return Err(failure("branch-in-use"));
            }
            None
        };
        if let ExpectedTip::Oid(oid) = next {
            self.checked(
                repo,
                &["cat-file", "-e", &format!("{}^{{commit}}", oid.as_str())],
                Policy::Inspect,
            )?;
        }
        let kind = if *next == ExpectedTip::Absent {
            OperationKind::RefDelete
        } else {
            OperationKind::RefUpdate {
                worktree: tree
                    .and_then(|r| r.work_tree.as_ref())
                    .map(|p| p.to_string_lossy().into_owned()),
            }
        };
        let wal = Wal::open_with(repo, filesystem)?;
        let resources = vec![name.as_str().into()];
        settled.admit(&wal, id, &resources)?;
        let binding =
            wal::canonical_digest(&(wal.repository_identity(), "refs", repo.trusted_main_root()))?;
        let authority = Authority {
            scope: &scope,
            binding: binding.clone(),
        };
        let intent = Intent {
            request_digest: wal::canonical_digest(&(&kind, &resources, old, next, writer))?,
            kind,
            repo_identity: wal.repository_identity().into(),
            resource_set: resources,
            authority_binding: binding,
            writer_identity: writer.into(),
            object_format: repo.object_format(),
            expected: tip(old),
            next: tip(next),
        };
        let replayed = intent.clone();
        let chain = match wal.begin(id, intent, &authority)? {
            Begin::Created(c) => c,
            Begin::Existing(c) => {
                if matches!(
                    c.outcome(),
                    Some(Outcome::Success { .. } | Outcome::Loss { .. })
                ) {
                    release_pin(self, repo, admin, &wal, &c)?;
                }
                return match c.outcome() {
                    Some(Outcome::Success {
                        observed,
                        attribution,
                    }) => receipt(
                        id,
                        c.intent(),
                        expected(observed, repo)?,
                        *attribution == wal::Attribution::ThisInvocationWonCas,
                        if checkout {
                            Checkout::Reconciled
                        } else {
                            Checkout::NotApplicable
                        },
                        Remote::NotRequested,
                    ),
                    Some(Outcome::Loss { .. }) => Err(stale("compare-and-swap-stale")),
                    _ => Err(recovery("operation-recovery-required")),
                };
            }
            // A drained chain answers from its receipt, as a retained one does.
            Begin::Compacted(c) => {
                return match c.outcome().map_err(failure)? {
                    Outcome::Success {
                        observed,
                        attribution,
                    } => receipt(
                        id,
                        &replayed,
                        expected(&observed, repo)?,
                        attribution == wal::Attribution::ThisInvocationWonCas,
                        if checkout {
                            Checkout::Reconciled
                        } else {
                            Checkout::NotApplicable
                        },
                        Remote::NotRequested,
                    ),
                    Outcome::Loss { .. } => Err(stale("compare-and-swap-stale")),
                    _ => Err(recovery("operation-recovery-required")),
                };
            }
        };
        if direct(self, repo, name)? != *old {
            wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
            return Err(stale("compare-and-swap-stale"));
        }
        // Reachability pin precedes prepared and the only target attempt.
        let candidate = match next {
            ExpectedTip::Oid(o) => o,
            ExpectedTip::Absent => match old {
                ExpectedTip::Oid(o) => o,
                _ => return Err(failure("invalid-ref-delete")),
            },
        };
        install_pin(self, repo, admin, id, candidate)?;
        let chain = wal.append(&chain, Phase::Prepared)?;
        scope.validate().map_err(failure)?;
        if let Some(target) = tree {
            let lease = scope
                .handle("dispatch-cwd")
                .ok_or_else(|| failure("checkout-custody-required"))?;
            let (ExpectedTip::Oid(old), ExpectedTip::Oid(next)) = (old, next) else {
                unreachable!()
            };
            // read-tree's dry-run does not consistently reject ignored-file
            // replacement. Preserve ignored content by checking its byte paths
            // against the paths the move writes, including file/directory collisions.
            let collision =
                match self.ignored_checkout_collisions(target, old.as_str(), next.as_str()) {
                    Ok(collisions) => !collisions.is_empty(),
                    // A check that cannot answer is refused exactly as a collision is: the operation is
                    // abandoned with its pin released, so the branch stays usable, and the check's own
                    // error is what the caller sees.
                    Err(e) => {
                        let terminal =
                            wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                        release_pin(self, repo, admin, &wal, &terminal)?;
                        return Err(e);
                    }
                };
            if collision {
                let terminal =
                    wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                release_pin(self, repo, admin, &wal, &terminal)?;
                return Err(failure("checkout-preflight-failed"));
            }
            for args in [
                durable_args(&["update-index", "--refresh"]),
                vec!["read-tree", "-m", "-n", "-u", old.as_str(), next.as_str()],
            ] {
                let result = self.publication_call(
                    target,
                    lease,
                    &args,
                    &[],
                    false,
                    Duration::from_secs(30),
                )?;
                if !result.success {
                    let terminal =
                        wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                    release_pin(self, repo, admin, &wal, &terminal)?;
                    return Err(result.error("checkout-preflight-failed"));
                }
            }
        }
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: tip(old),
                next: tip(next),
            },
        )?;
        let effect = (|| {
            filesystem
                .checkpoint("before-target-cas")
                .map_err(failure)?;
            scope.validate().map_err(failure)?;
            if let Some(target) = tree {
                if !self
                    .status(
                        target,
                        Untracked::All,
                        Submodules::Configured,
                        Ignored::Excluded,
                        None,
                        1,
                    )?
                    .entries
                    .is_empty()
                {
                    return Err(recovery("checkout-dirty-recovery-required"));
                }
            }
            let zero = zero_oid(repo.object_format());
            let old_text = match old {
                ExpectedTip::Absent => zero.as_str(),
                ExpectedTip::Oid(o) => o.as_str(),
            };
            let args = match next {
                ExpectedTip::Absent => {
                    durable_args(&["update-ref", "--no-deref", "-d", name.as_str(), old_text])
                }
                ExpectedTip::Oid(o) => durable_args(&[
                    "update-ref",
                    "--no-deref",
                    name.as_str(),
                    o.as_str(),
                    old_text,
                ]),
            };
            let out =
                self.publication_call(repo, admin, &args, &[], false, Duration::from_secs(30))?;
            filesystem.checkpoint("after-target-cas").map_err(failure)?;
            let observed = direct(self, repo, name)?;
            if classify_ref_attempt(out, &observed, old, next, &before, &self.checkouts(repo)?)? {
                let terminal = wal.append(
                    &attempted,
                    Phase::Outcome(Outcome::Loss {
                        observed: tip(&observed),
                    }),
                )?;
                release_pin(self, repo, admin, &wal, &terminal)?;
                return Err(stale("compare-and-swap-stale"));
            }
            if let Some(target) = tree {
                scope.validate().map_err(failure)?;
                let old = match old {
                    ExpectedTip::Oid(o) => o.as_str(),
                    _ => unreachable!(),
                };
                let next = match next {
                    ExpectedTip::Oid(o) => o.as_str(),
                    _ => unreachable!(),
                };
                let lease = scope
                    .handle("dispatch-cwd")
                    .ok_or_else(|| failure("checkout-custody-required"))?;
                let result = self.publication_call(
                    target,
                    lease,
                    &durable_args(&["read-tree", "-m", "-u", old, next]),
                    &[],
                    false,
                    Duration::from_secs(30),
                )?;
                if !result.success {
                    return Err(result.error("checkout-recovery-required"));
                }
                if !self
                    .status(
                        target,
                        Untracked::All,
                        Submodules::Configured,
                        Ignored::Excluded,
                        None,
                        1,
                    )?
                    .entries
                    .is_empty()
                {
                    return Err(recovery("checkout-recovery-required"));
                }
            }
            let final_checkouts = self.checkouts(repo)?;
            if checkout_facts(&before) != checkout_facts(&final_checkouts)
                || direct(self, repo, name)? != *next
            {
                return Err(recovery("checkout-read-back-recovery-required"));
            }
            sync_refs(repo, name)?;
            let terminal = wal.append(
                &attempted,
                Phase::Outcome(Outcome::Success {
                    observed: tip(&observed),
                    attribution: wal::Attribution::ThisInvocationWonCas,
                }),
            )?;
            release_pin(self, repo, admin, &wal, &terminal)?;
            receipt(
                id,
                attempted.intent(),
                observed,
                true,
                if checkout {
                    Checkout::Reconciled
                } else {
                    Checkout::NotApplicable
                },
                Remote::NotRequested,
            )
        })();
        effect.map_err(|e| {
            if e.code == ResultCode::Stale {
                e
            } else {
                let mut e = pending(e, id);
                if let Ok(observed) = direct(self, repo, name) {
                    e.receipt = receipt(
                        id,
                        attempted.intent(),
                        observed,
                        false,
                        if checkout {
                            Checkout::RecoveryRequired
                        } else {
                            Checkout::NotApplicable
                        },
                        Remote::NotRequested,
                    )
                    .ok()
                    .map(Box::new);
                }
                e
            }
        })
    }
}

/// Worktree effects only (§5 Worktree rows): a caller that already holds this
/// repository's verified worktree-admin, with nothing above 40, lends it.
pub(crate) fn adopt_worktree_admin<'a>(
    repo: &RepoHandle,
    held: Vec<BorrowedHandle<'a>>,
) -> Result<LockScope<'a>> {
    let scope = LockScope::seeded(held).map_err(failure)?;
    if let Some(admin) = scope.handle("worktree-admin") {
        let expected = fgos_process::path::plain_path(repo.trusted_main_root())
            .join(".fgos")
            .join("locks")
            .join("worktree-admin.lock");
        if fgos_process::path::plain_path(admin.path()) != expected
            || scope
                .holding()
                .map_err(failure)?
                .iter()
                .any(|h| h.rank > 40)
        {
            return Err(failure("worktree-admin-authority-mismatch"));
        }
        scope.validate().map_err(failure)?;
        return Ok(scope);
    }
    acquire_admin(repo, scope, Wait::Ms(5000))
}

/// Refs, Land, Remote and their recovery take worktree-admin themselves; a
/// held 40 (or anything above it) is a `lock-order-violation` (§5 Refs row).
/// The one door to the worktree-admin hold: `wait` is how long to wait for a
/// holder, and a hold another process keeps for the whole wait is a `Busy`
/// refusal `worktree-admin-held` whose `detail` names `lock`, `holders` (pids)
/// and `timedOut`.
pub fn acquire_worktree_admin<'a>(
    repo: &RepoHandle,
    held: Vec<BorrowedHandle<'a>>,
    wait: Wait,
) -> Result<LockScope<'a>> {
    acquire_admin(repo, LockScope::seeded(held).map_err(failure)?, wait)
}

fn acquire_admin<'a>(
    repo: &RepoHandle,
    mut scope: LockScope<'a>,
    wait: Wait,
) -> Result<LockScope<'a>> {
    scope
        .assert_can_acquire("worktree-admin")
        .map_err(failure)?;
    let fgos_dir = repo.trusted_main_root().join(".fgos");
    let params = BTreeMap::from([("fgosDir".into(), fgos_dir.to_string_lossy().into_owned())]);
    match scope.acquire("worktree-admin", &params, wait) {
        Ok(_) => Ok(scope),
        Err(fgos_holder_lock::ScopeError::Acquire { acquire, .. })
            if matches!(
                *acquire,
                fgos_holder_lock::Acquire::Held { .. } | fgos_holder_lock::Acquire::Timeout { .. }
            ) =>
        {
            Err(worktree_admin_held(&fgos_dir, wait))
        }
        Err(other) => Err(failure(other)),
    }
}

fn worktree_admin_held(fgos_dir: &Path, wait: Wait) -> OperationError {
    let resource = fgos_holder_lock::Resource::new(
        "worktree-admin",
        fgos_process::path::plain_path(fgos_dir)
            .join("locks")
            .join("worktree-admin.lock"),
    );
    let pids: Vec<u32> = match fgos_holder_lock::holders(&resource) {
        Ok(fgos_holder_lock::HoldersList::List(tuples)) => tuples.iter().map(|t| t.pid.0).collect(),
        _ => Vec::new(),
    };
    let mut error = busy("worktree-admin-held");
    error.detail = Some(Box::new(serde_json::json!({
        "lock": "worktree-admin",
        "holders": pids,
        "timedOut": !matches!(wait, Wait::Try),
    })));
    error
}
/// Identity of an open file or directory (native-lock identity, binding, worktree admin): the volume (`dev` on Unix,
/// the volume serial on Windows) and the file index (`ino`; on Windows the 128-bit file id folded to 64 bits, exact
/// on NTFS where the high half is zero). It is never the dispatch-cwd lock key, which carries a birth time and
/// which `fgos_holder_lock::cwd_dev_ino` owns.
pub(crate) struct FileKey {
    pub(crate) device: u64,
    pub(crate) index: u64,
}
pub(crate) fn file_key(path: &Path) -> Result<FileKey> {
    #[cfg(unix)]
    {
        file_key_of_metadata(&fs::metadata(path).map_err(failure)?)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Backup semantics let the same open read a directory; the default share mode lets every other opener through.
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .map_err(failure)?;
        file_key_of(&file)
    }
}
#[cfg(unix)]
fn file_key_of_metadata(m: &fs::Metadata) -> Result<FileKey> {
    use std::os::unix::fs::MetadataExt;
    Ok(FileKey {
        device: m.dev(),
        index: m.ino(),
    })
}
/// The key of an open file.
pub(crate) fn file_key_of(file: &fs::File) -> Result<FileKey> {
    #[cfg(unix)]
    {
        file_key_of_metadata(&file.metadata().map_err(failure)?)
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            FileIdInfo, GetFileInformationByHandleEx, FILE_ID_INFO,
        };
        let handle = file.as_raw_handle();
        // SAFETY: the struct is plain data and the size passed matches it.
        unsafe {
            let mut id: FILE_ID_INFO = std::mem::zeroed();
            if GetFileInformationByHandleEx(
                handle,
                FileIdInfo,
                (&mut id as *mut FILE_ID_INFO).cast(),
                std::mem::size_of::<FILE_ID_INFO>() as u32,
            ) == 0
            {
                return Err(failure(std::io::Error::last_os_error()));
            }
            let wide = u128::from_le_bytes(id.FileId.Identifier);
            Ok(FileKey {
                device: id.VolumeSerialNumber,
                index: (wide as u64) ^ ((wide >> 64) as u64),
            })
        }
    }
}
/// The `dispatch-cwd` lease file of a checkout, keyed exactly as the controller and the lock registry key it
/// (`dispatch-cwd--<cwdDevIno>.lock`): the key comes from the one door, `fgos_holder_lock::cwd_dev_ino` of the
/// canonical root. A different key would probe a lease nobody holds.
pub(crate) fn custody_lock_path(repo: &RepoHandle, root: &Path) -> Result<PathBuf> {
    let key = fgos_holder_lock::cwd_dev_ino(root)
        .ok_or_else(|| failure("checkout-custody-birth-unavailable"))?;
    Ok(fgos_process::path::plain_path(repo.trusted_main_root())
        .join(".fgos")
        .join("locks")
        .join(format!("dispatch-cwd--{key}.lock")))
}
/// A linked checkout's custody lease, taken once and never waited for: a checkout a live writer holds answers
/// `checkout-custody-busy`. The one door for a caller that must hold the lease while it acts on `root` (recovery of a
/// scoped commit; the removal of a session checkout).
pub fn acquire_checkout_custody(
    repo: &RepoHandle,
    root: &Path,
) -> Result<fgos_holder_lock::Handle> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
    let lock = custody_lock_path(repo, root)?;
    if let Some(parent) = lock.parent() {
        fs::create_dir_all(parent).map_err(failure)?;
    }
    match acquire(
        &Resource::new("dispatch-cwd", lock),
        Mode::Ex,
        Wait::Try,
        DEFAULT_KILL_WAIT_MS,
    ) {
        Acquire::Acquired(handle) => Ok(handle),
        Acquire::Held { .. } => Err(failure("checkout-custody-busy")),
        other => Err(failure(format!("checkout-custody-unavailable: {other:?}"))),
    }
}
pub(crate) fn branch_in_use(
    fact: &WorktreeFact,
    repo: Option<&RepoHandle>,
    name: &RefName,
) -> Result<bool> {
    let mut in_use = fact.branch.as_ref() == Some(name);
    if let Some(r) = repo {
        for state in [
            "rebase-merge/head-name",
            "rebase-apply/head-name",
            "BISECT_START",
        ] {
            match fs::read(r.git_dir.join(state)) {
                Ok(bytes) => {
                    let branch = std::str::from_utf8(&bytes).map_err(failure)?.trim();
                    in_use |= branch == name.as_str()
                        || (state == "BISECT_START"
                            && format!("refs/heads/{branch}") == name.as_str());
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(failure(e)),
            }
        }
    }
    Ok(in_use)
}

impl GitDriver {
    /// Observe one interrupted ref mutation; never repeat its CAS or checkout.
    pub fn recover_ref_operation<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
    ) -> Result<Outcome> {
        self.recover_ref_operation_with_admin(repo, held, authority, id, false)
    }

    pub(crate) fn recover_ref_operation_with_admin<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
        allow_lent_admin: bool,
    ) -> Result<Outcome> {
        let authority = authority.into();
        // A main-checkout catch-up journals as RefUpdate under its own binding; its recovery
        // holds the main-checkout authority, not a linked checkout's lease.
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        if wal.inspect(id)?.intent().authority_binding
            == crate::land::catch_up_binding(wal.repository_identity(), repo)?
        {
            return self.recover_main_checkout_catch_up(
                repo,
                held,
                authority,
                id,
                allow_lent_admin,
            );
        }
        let mut scope = if allow_lent_admin {
            adopt_worktree_admin(repo, held)?
        } else {
            acquire_worktree_admin(repo, held, Wait::Ms(5000))?
        };
        crate::recovery::leaf(&mut scope, repo)?;
        let chain = wal.inspect(id)?;
        let i = chain.intent();
        if !matches!(
            i.kind,
            OperationKind::RefUpdate { .. } | OperationKind::RefDelete
        ) {
            return Err(failure("not-ref-operation"));
        }
        if i.writer_identity != authority.authority
            || i.repo_identity != wal.repository_identity()
            || i.authority_binding
                != wal::canonical_digest(&(
                    wal.repository_identity(),
                    "refs",
                    repo.trusted_main_root(),
                ))?
        {
            return Err(failure("ref-authority-mismatch"));
        }
        if let Some(o) = chain.outcome() {
            release_pin(
                self,
                repo,
                scope.handle("worktree-admin").expect("acquired"),
                &wal,
                &chain,
            )?;
            return Ok(o.clone());
        }
        let attempted = chain
            .records()
            .iter()
            .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }));
        let outcome = if !attempted {
            Outcome::AbandonedBeforeAttempt
        } else {
            if let OperationKind::RefUpdate {
                worktree: Some(path),
            } = &i.kind
            {
                let target = match self.resolve_repo(Path::new(path), repo.trusted_main_root())? {
                    ResolveRepo::Repository(r) => r,
                    _ => return Err(recovery("ref-checkout-missing")),
                };
                let custody = scope
                    .handle("dispatch-cwd")
                    .ok_or_else(|| failure("checkout-custody-required"))?;
                if custody.path() != custody_lock_path(repo, Path::new(path))? {
                    return Err(failure("checkout-custody-mismatch"));
                }
                if !self
                    .status(
                        &target,
                        Untracked::All,
                        Submodules::Configured,
                        Ignored::Excluded,
                        None,
                        1,
                    )?
                    .entries
                    .is_empty()
                {
                    return Err(recovery("ref-checkout-recovery-required"));
                }
            }
            if wal.native_lock_present(i)? {
                return Err(recovery("ref-checkout-or-native-state-recovery-required"));
            }
            let name = RefName::parse(&i.resource_set[0]).map_err(failure)?;
            let observed = tip(&direct(self, repo, &name)?);
            if observed == i.next {
                Outcome::Success {
                    observed,
                    attribution: wal::Attribution::EffectObservedOnly,
                }
            } else {
                return Err(recovery("ref-effect-unknown"));
            }
        };
        let terminal = wal.append(&chain, Phase::Outcome(outcome.clone()))?;
        release_pin(
            self,
            repo,
            scope.handle("worktree-admin").expect("acquired"),
            &wal,
            &terminal,
        )?;
        Ok(outcome)
    }
}

#[cfg(test)]
mod custody_key_tests {
    use super::*;
    use crate::{GitDriver, ResolveRepo};
    use std::collections::BTreeMap;
    use std::process::Command;

    /// The custody lease Git probes is the very file the controller takes for the same directory: the registry's
    /// `dispatch-cwd` path filled with the one-door key, under the trusted main root's `.fgos`.
    #[test]
    fn custody_lock_path_is_the_dispatch_cwd_registry_path_of_the_directory() {
        let root = std::env::temp_dir().join(format!("fgos-custody-key-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        // The driver trusts only a directory no group or other user can write, whatever the umask.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let root = fs::canonicalize(&root).unwrap();
        let status = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(status.success());
        let driver = GitDriver::new(&root).unwrap();
        let repo = match driver.resolve_repo(&root, &root).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!("fixture is a repository"),
        };
        let key = fgos_holder_lock::cwd_dev_ino(&root).unwrap();
        let params = BTreeMap::from([
            (
                "fgosDir".to_owned(),
                root.join(".fgos").display().to_string(),
            ),
            ("cwdDevIno".to_owned(), key),
        ]);
        let registry = fgos_holder_lock::lock_path("dispatch-cwd", &params).unwrap();
        assert_eq!(custody_lock_path(&repo, &root).unwrap(), registry);
        fs::remove_dir_all(root).unwrap();
    }
}

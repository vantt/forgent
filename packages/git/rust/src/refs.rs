//! Non-event branch mutations. One rank-40 hold covers membership, CAS and read-back.
use crate::{
    driver::Policy,
    scoped_commit::{raw_records, GITLINK_MODE},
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
/// Every registered checkout with its topology, `None` for a bare one, as [`GitDriver::checkouts`] lists them.
pub(crate) type Checkouts = Vec<(WorktreeFact, Option<RepoHandle>)>;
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
/// What a ref-admission door needs to settle a dead writer's chain before it refuses: the driver and repository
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
/// The one step that settles a dead writer's unfinished chain on `resources` before admission answers
/// `resource-recovery-required`: the chain's writer is proven dead by the process facts the chain recorded (this door
/// holds no Identity proof), the chain has no outcome, and its git-operation lock is not held. That writer may be the
/// caller's own (an earlier run of the same session) only for a fetch, a push or a main-checkout catch-up: recovering
/// a transfer only observes refs; recovering a catch-up never repeats the CAS and may finish the main checkout tree.
/// The same authority binding covers a cut-off undo of an unpublished land commit (`undo_unpublished_commit_with` in
/// `land.rs`), which is therefore settled too, with the answer `fgos git recover` gives. A Land chain (settled by a
/// land's own catch-up), a publication CAS and a worktree chain are not settled here. Runs before the door takes
/// worktree-admin, because the recovery takes it itself.
pub(crate) fn settle_dead_writer_chains<F: wal::FileSystem>(
    settle: &Settle<'_, '_>,
    wal: &Wal<F>,
    id: &str,
    resources: &[String],
) -> Settled {
    settle_chains(
        settle,
        due_chains(settle.repo, wal, settle.writer, id, resources, true),
    )
}
/// The due chains of writers other than `writer`, for a door that settles its own writer's transfers by its own call.
pub(crate) fn dead_writer_chains<F: wal::FileSystem>(
    repo: &RepoHandle,
    wal: &Wal<F>,
    writer: &str,
    id: &str,
    resources: &[String],
) -> Vec<(String, String)> {
    due_chains(repo, wal, writer, id, resources, false)
}
/// The chains (id, writer) whose settle is due on `resources`; one read of `wal.active`. Every settle door uses this
/// filter: an unfinished chain of a settleable kind, no live git-operation lock, a writer proven dead. A chain of
/// `writer` itself is due only with `own`, and only when it is a transfer or a main-checkout catch-up.
fn due_chains<F: wal::FileSystem>(
    repo: &RepoHandle,
    wal: &Wal<F>,
    writer: &str,
    id: &str,
    resources: &[String],
    own: bool,
) -> Vec<(String, String)> {
    let mut due = Vec::new();
    let Ok(active) = wal.active(crate::wal::WAL_SCAN_BOUND) else {
        return due;
    };
    // An unreadable binding matches no chain, so the own catch-up stays refused.
    let catch_up = crate::land::catch_up_binding(wal.repository_identity(), repo).ok();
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
            || (intent.writer_identity == writer
                && !(own
                    && match intent.kind {
                        OperationKind::RemoteFetch { .. } | OperationKind::RemotePush { .. } => {
                            true
                        }
                        OperationKind::RefUpdate { .. } => {
                            catch_up.as_deref() == Some(intent.authority_binding.as_str())
                        }
                        _ => false,
                    }))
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
        .map_err(crate::unreadable)?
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
/// Fsync a chain from `ref_dirs`, together when `concurrent`: from the ref's own directory up to
/// the first one whose name this process already made durable, and always the common directory
/// (deleting a ref can rewrite `packed-refs` there). The directories above that first one hold
/// nothing this step wrote. A directory that a concurrent ref deletion pruned in the meantime has
/// no entry left to make durable, and its removal is made durable by its parent, which is synced
/// too: it is skipped, never an error.
pub(crate) fn sync_ref_dirs(dirs: &[PathBuf], concurrent: bool) -> std::io::Result<()> {
    sync_chain(dirs, |dirs| {
        let one_by_one = || {
            dirs.iter()
                .try_for_each(|dir| match fgos_durable_file::sync_directory(dir) {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    other => other,
                })
        };
        if concurrent {
            let paths: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
            match fgos_durable_file::sync_directories(&paths) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => one_by_one(),
                other => other,
            }
        } else {
            one_by_one()
        }
    })
    .map_err(|e| std::io::Error::new(e.kind(), format!("directory-fsync: {e}")))
}
/// Choose what of `dirs` (ref directory first, common directory last) `sync` must cover. When the
/// directory the chain was cut at was removed or replaced while it was synced, all of it is synced.
fn sync_chain(
    dirs: &[PathBuf],
    mut sync: impl FnMut(&[PathBuf]) -> std::io::Result<()>,
) -> std::io::Result<()> {
    // Identities are read before the fsyncs: a directory made afterwards is never recorded.
    let keys: Vec<_> = dirs.iter().map(|d| wal::directory_identity(d)).collect();
    let below = dirs.len().saturating_sub(1);
    let cut = keys[..below]
        .iter()
        .position(|k| k.as_ref().is_some_and(wal::name_is_durable));
    match cut {
        Some(cut) => {
            let mut part = dirs[..=cut].to_vec();
            part.push(dirs[below].clone());
            sync(&part)?;
            if wal::directory_identity(&dirs[cut]) != keys[cut] {
                return sync(dirs);
            }
        }
        None => sync(dirs)?,
    }
    // Every directory up to the cut was synced together with its parent.
    keys[..cut.unwrap_or(below)]
        .iter()
        .flatten()
        .for_each(|key| wal::remember_durable_name(*key));
    Ok(())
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
pub(crate) fn standing_in_the_way<'a>(root: &Path, path: &'a [u8]) -> Result<Option<&'a [u8]>> {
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
/// The first entry below the directory `dir` of `root` that `wanted` accepts, given its name and whether
/// it is a directory. The walk stops there and follows no symlink; an unreadable directory is an error.
fn first_below(
    root: &Path,
    dir: &[u8],
    wanted: impl Fn(&[u8], bool) -> bool,
) -> Result<Option<Vec<u8>>> {
    let mut pending = vec![dir.to_vec()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(root.join(byte_path(&dir)?)).map_err(failure)? {
            let entry = entry.map_err(failure)?;
            let name = entry.file_name();
            let is_dir = entry.file_type().map_err(failure)?.is_dir();
            let path = [&dir[..], b"/", name.as_encoded_bytes()].concat();
            if wanted(name.as_encoded_bytes(), is_dir) {
                return Ok(Some(path));
            }
            if is_dir {
                pending.push(path);
            }
        }
    }
    Ok(None)
}
/// What a move loses in a submodule it turns into something else, seen from one written path: `hit` is what
/// stands in that path's way, and the deeper of it and the submodule is examined. Anything but empty
/// directories is lost, except in a directory where the written path is a submodule, which Git leaves alone.
fn replaced_submodule_content(
    root: &Path,
    replaced: &std::collections::BTreeSet<&[u8]>,
    hit: &[u8],
    writes_submodule: bool,
) -> Result<Option<Vec<u8>>> {
    let above_or_at = hit
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b'/')
        .map(|(end, _)| &hit[..end])
        .chain([hit])
        .any(|part| replaced.contains(part));
    let below = [hit, b"/"].concat();
    let deeper = above_or_at.then_some(hit).into_iter().chain(
        replaced
            .range(below.as_slice()..)
            .take_while(|path| path.starts_with(&below))
            .copied(),
    );
    for path in deeper {
        // Anything else means nothing stands at `path` itself, or only behind a file or a symlink.
        if standing_in_the_way(root, path)? != Some(path) {
            continue;
        }
        let meta = fs::symlink_metadata(root.join(byte_path(path)?)).map_err(failure)?;
        if !meta.is_dir() {
            return Ok(Some(path.to_vec()));
        }
        if !writes_submodule {
            if let Some(found) = first_below(root, path, |_, is_dir| !is_dir)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}
/// A byte-bounded glob: valid text is literal, and each invalid UTF-8 byte matches one byte.
fn byte_glob(mut path: &[u8]) -> String {
    let mut glob = String::new();
    while !path.is_empty() {
        let (valid, invalid) = match std::str::from_utf8(path) {
            Ok(_) => (path.len(), 0),
            Err(e) => (
                e.valid_up_to(),
                e.error_len().unwrap_or(path.len() - e.valid_up_to()),
            ),
        };
        for c in std::str::from_utf8(&path[..valid]).unwrap().chars() {
            if matches!(c, '*' | '?' | '[' | ']' | '\\') {
                glob.push('\\');
            }
            glob.push(c);
        }
        glob.extend(std::iter::repeat_n('?', invalid));
        path = &path[valid + invalid..];
    }
    glob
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
/// Drops the pin that holds a Sync's stored lists, before the operation's own
/// pin is released. A record that names the blob allows only that object; with
/// none (a stop between the pin and its record) the pin goes at the value read.
pub(crate) fn release_state_pin(
    driver: &GitDriver,
    repo: &RepoHandle,
    admin: &fgos_holder_lock::Handle,
    chain: &wal::Chain,
) -> Result<()> {
    let pin = RefName::parse(&format!(
        "refs/fgos/git-operations/{}/state/candidate",
        chain.last().operation_id
    ))
    .map_err(failure)?;
    let ExpectedTip::Oid(held) = direct(driver, repo, &pin)? else {
        return Ok(());
    };
    if chain
        .stored_sync_blob()
        .is_some_and(|blob| blob != held.as_str())
    {
        return Err(recovery("pin-release-recovery-required"));
    }
    let out = driver.publication_call(
        repo,
        admin,
        &durable_args(&[
            "update-ref",
            "--no-deref",
            "-d",
            pin.as_str(),
            held.as_str(),
        ]),
        &[],
        false,
        Duration::from_secs(30),
    )?;
    if !out.success || direct(driver, repo, &pin)? != ExpectedTip::Absent {
        return Err(recovery("pin-release-recovery-required"));
    }
    sync_refs(repo, &pin)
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
    /// What the move from `old` to `next` would delete without Git objecting: ignored files it overwrites,
    /// content of a submodule it turns into something else, and a repository inside a directory it
    /// replaces. A two-tree `read-tree -m -u` writes only paths that differ between the trees, so only
    /// those are looked up on disk, and Git is asked, or a directory walked, only when something stands in
    /// a path's way: the cost follows the move, never the amount of untracked content in the checkout.
    /// A submodule is a written path even when its history is ignored, because the move still writes a
    /// directory where the gitlink stands.
    pub(crate) fn ignored_checkout_collisions(
        &self,
        repo: &RepoHandle,
        old: &str,
        next: &str,
    ) -> Result<Vec<Vec<u8>>> {
        let root = repo
            .work_tree()
            .ok_or_else(|| failure("checkout-work-tree-required"))?;
        // Deletions are read too: a submodule that becomes a directory is reported as deleted.
        let changed = self.checked(
            repo,
            &[
                "diff",
                "--ignore-submodules=none",
                "--raw",
                "--no-abbrev",
                "--no-renames",
                "--no-relative",
                "-z",
                old,
                next,
            ],
            Policy::Inspect,
        )?;
        let mut replaced = std::collections::BTreeSet::new();
        let mut written = Vec::new();
        for record in raw_records(&changed) {
            let record = record?;
            if record.old_mode == GITLINK_MODE && record.new_mode != GITLINK_MODE {
                replaced.insert(record.path);
            }
            if record.new_mode != 0 {
                written.push((record.path, record.new_mode == GITLINK_MODE));
            }
        }
        let mut hits = std::collections::BTreeSet::new();
        let mut pathspecs = std::collections::BTreeSet::new();
        let mut standing = std::collections::BTreeSet::new();
        for (path, writes_submodule) in written {
            let Some(hit) = standing_in_the_way(root, path)? else {
                continue;
            };
            hits.insert(hit.to_vec());
            standing.insert((hit, writes_submodule));
            match std::str::from_utf8(hit) {
                Ok(literal) => {
                    pathspecs.insert(format!(":(top,literal){literal}"));
                }
                Err(_) => {
                    let glob = byte_glob(hit);
                    pathspecs.insert(format!(":(top,glob){glob}"));
                    pathspecs.insert(format!(":(top,glob){glob}/**"));
                }
            }
        }
        let groups: Vec<_> = pathspecs.iter().map(String::as_str).collect();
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
            args.extend_from_slice(group);
            let listed = self.checked(repo, &args, Policy::Inspect)?;
            collisions.extend(
                listed
                    .split(|b| *b == 0)
                    .filter(|p| !p.is_empty())
                    .filter(|p| {
                        // Git collapses nested repositories to dir/, even for a hit inside them.
                        if p.ends_with(b"/")
                            && hits
                                .range(p.to_vec()..)
                                .next()
                                .is_some_and(|hit| hit.starts_with(p))
                        {
                            return true;
                        }
                        let mut ancestor = *p;
                        loop {
                            if hits.contains(ancestor) {
                                return true;
                            }
                            match ancestor.iter().rposition(|b| *b == b'/') {
                                Some(end) => ancestor = &ancestor[..end],
                                None => return false,
                            }
                        }
                    })
                    .map(<[u8]>::to_vec),
            );
        }
        // Git lists nothing inside a submodule, and never a `.git`: judge the hits it left clean.
        for (hit, writes_submodule) in standing {
            let below = [hit, b"/"].concat();
            if collisions.contains(hit)
                || collisions
                    .range(below.clone()..)
                    .next()
                    .is_some_and(|c| c.starts_with(&below))
            {
                continue;
            }
            if let Some(found) = replaced_submodule_content(root, &replaced, hit, writes_submodule)?
            {
                collisions.insert(found);
            } else if !writes_submodule
                && fs::symlink_metadata(root.join(byte_path(hit)?))
                    .map_err(failure)?
                    .is_dir()
            {
                collisions.extend(first_below(root, hit, |name, _| name == b".git")?);
            }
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
    /// Every registered checkout with its topology, `None` for a bare one. The branch is the listing's own `branch`
    /// line, read from each checkout's admin `HEAD`; the topology is read from the admin directories on disk. Nothing
    /// here starts a Git child per checkout, so a listing costs one `worktree list` however many linked worktrees
    /// exist. A caller that runs Git in one of them resolves that one with [`Self::registered_checkout`].
    pub(crate) fn checkouts(&self, repo: &RepoHandle) -> Result<Checkouts> {
        let mut cursor = None;
        let mut result = vec![];
        loop {
            let page = self.list_worktrees(repo, cursor, 4096)?;
            for fact in page.entries {
                let topology = self.registered_topology(repo, &fact)?;
                result.push((fact, topology));
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        Ok(result)
    }
    /// The handle of the registered checkout `fact` that a Git command will run in: the same checkout reuses the
    /// operation's stamp-validated facts, any other checkout is resolved afresh (it can have its own worktree config);
    /// either is preflighted. A bare registration has no checkout to run in.
    pub(crate) fn registered_checkout(
        &self,
        repo: &RepoHandle,
        fact: &WorktreeFact,
    ) -> Result<RepoHandle> {
        let mut r = self
            .registered_topology(repo, fact)?
            .ok_or_else(|| failure("checkout-custody-required"))?;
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
            r = match self.resolve_repo(&byte_path(&fact.path)?, repo.trusted_main_root())? {
                ResolveRepo::Repository(r) => r,
                _ => return Err(failure("worktree-registration-uncertain")),
            };
        }
        self.preflight(&r)?;
        Ok(r)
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
        let resolved;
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
            resolved = self.registered_checkout(repo, &used[0].0)?;
            let target = &resolved;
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
                    Ok(collisions) => collisions.into_iter().next(),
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
            if let Some(path) = collision {
                let terminal =
                    wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
                release_pin(self, repo, admin, &wal, &terminal)?;
                return Err(
                    failure("checkout-preflight-failed").with_diagnostic(format!(
                        "the move would delete {}; move that content elsewhere (a submodule's \
                         directory stays, empty) and run again",
                        String::from_utf8_lossy(&path)
                    )),
                );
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
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-custody-key-{}", std::process::id()));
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

#[cfg(all(test, unix))]
mod durable_chain_tests {
    use super::*;

    /// The directories each sync call covered; `during` runs inside the first one.
    fn synced(dirs: &[PathBuf], mut during: impl FnMut()) -> Vec<Vec<PathBuf>> {
        let mut calls = Vec::new();
        sync_chain(dirs, |part| {
            if calls.is_empty() {
                during();
            }
            calls.push(part.to_vec());
            Ok(())
        })
        .unwrap();
        calls
    }

    #[test]
    fn a_ref_chain_is_synced_up_to_the_first_durable_directory_and_the_common_directory_always() {
        let common = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ref-chain-{}", std::process::id()));
        let family = common.join("refs/pins");
        let leaf = family.join("one");
        fs::create_dir_all(&leaf).unwrap();
        let chain = vec![
            leaf.clone(),
            family.clone(),
            common.join("refs"),
            common.clone(),
        ];
        // A failed sync makes nothing durable.
        sync_chain(&chain, |_| Err(std::io::Error::other("fsync"))).unwrap_err();
        assert_eq!(synced(&chain, || ()), vec![chain.clone()]);
        assert_eq!(
            synced(&chain, || ()),
            vec![vec![leaf.clone(), common.clone()]]
        );
        // A sibling is new; its parent gained an entry and is where the chain stops.
        let other = family.join("two");
        fs::create_dir(&other).unwrap();
        let mut next = chain.clone();
        next[0] = other.clone();
        assert_eq!(
            synced(&next, || ()),
            vec![vec![other.clone(), family.clone(), common.clone()]]
        );
        // The directory the chain stopped at is replaced during the sync: everything is synced.
        fs::create_dir(family.join("three")).unwrap();
        next[0] = family.join("three");
        let replace = || {
            fs::rename(&family, common.join("gone")).unwrap();
            // Birth times have the filesystem clock's coarse grain.
            std::thread::sleep(std::time::Duration::from_millis(20));
            fs::create_dir_all(&next[0]).unwrap();
        };
        assert_eq!(
            synced(&next, replace),
            vec![
                vec![next[0].clone(), family.clone(), common.clone()],
                next.clone()
            ]
        );
        fs::remove_dir_all(&common).unwrap();
    }
}

//! One recovery dispatch door. Resource authority remains with each owning port.
use crate::{
    wal::{self, OperationKind, Wal},
    *,
};
use fgos_holder_lock::{BorrowedHandle, Handle, LockScope, Wait};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Default)]
struct CandidatePins {
    direct: std::collections::HashSet<String>,
    symbolic: std::collections::HashSet<String>,
}

/// Acquire only after the interrupted operation's complete resource authority.
pub(crate) fn leaf(scope: &mut LockScope<'_>, repo: &RepoHandle) -> Result<()> {
    scope
        .acquire(
            "recovery",
            &BTreeMap::from([(
                "runDir".into(),
                repo.common_dir()
                    .join("fgos/git")
                    .to_string_lossy()
                    .into_owned(),
            )]),
            Wait::Ms(0),
        )
        .map_err(failure)?;
    Ok(())
}
fn value(v: impl Serialize) -> Result<Value> {
    serde_json::to_value(v).map_err(failure)
}
pub(crate) fn kind(k: &OperationKind) -> &'static str {
    match k {
        OperationKind::RefUpdate { .. } => "RefUpdate",
        OperationKind::RefDelete => "RefDelete",
        OperationKind::Land(_) => "Land",
        OperationKind::ScopedCommit(_) => "ScopedCommit",
        OperationKind::Sync(_) => "Sync",
        OperationKind::WorktreeCreate { .. } => "WorktreeCreate",
        OperationKind::WorktreeMove { .. } => "WorktreeMove",
        OperationKind::WorktreeRemove { .. } => "WorktreeRemove",
        OperationKind::Restore(_) => "Restore",
        OperationKind::ConfigChange(_) => "ConfigChange",
        OperationKind::RemoteFetch { .. } | OperationKind::RemotePush { .. } => "RemoteTransfer",
        OperationKind::PublicationCas => "PublicationCas",
    }
}
/// What `inspect_operation` answers about a chain still on disk.
fn chain_facts(identity: &str, id: &str, c: &wal::Chain) -> Value {
    json!({"repoIdentity":identity,"operationId":id,"kind":kind(&c.intent().kind),"requestDigest":c.intent().request_digest,"intent":c.intent(),"terminal":c.outcome().is_some(),"compacted":false,"outcome":c.outcome(),"phase":c.last_state()})
}
impl GitDriver {
    /// An id with no journal, live or compacted, refuses with the exact cause
    /// `git-operation-unknown`: no attempt exists under it, so a caller may
    /// start one. Every other read failure keeps its own cause.
    pub fn inspect_operation(&self, repo: &RepoHandle, id: &str) -> Result<Value> {
        let unknown = |e: &wal::WalError| matches!(e, wal::WalError::Io(io) if io.kind() == std::io::ErrorKind::NotFound);
        let wal = match Wal::open_existing(repo.common_dir(), wal::OsFileSystem) {
            Ok(wal) => wal,
            Err(e) if unknown(&e) => return Err(failure("git-operation-unknown")),
            Err(e) => return Err(e.into()),
        };
        if let Some(c) = wal.compacted(id)? {
            let outcome = c.outcome()?;
            let compact_kind = match &outcome {
                wal::Outcome::Restore { .. } => Some("Restore"),
                wal::Outcome::Land { .. } => Some("Land"),
                wal::Outcome::Transfer { .. } => Some("RemoteTransfer"),
                wal::Outcome::ConfigApproved => Some("ConfigChange"),
                // Generic terminal outcomes do not retain the original kind.
                _ => None,
            };
            return Ok(
                json!({"repoIdentity":wal.repository_identity(),"operationId":id,"kind":compact_kind,"requestDigest":c.request,
                "terminal":true,"compacted":true,"outcome":outcome}),
            );
        }
        let c = match wal.inspect(id) {
            Ok(c) => c,
            Err(e) if unknown(&e) => return Err(failure("git-operation-unknown")),
            Err(e) => return Err(e.into()),
        };
        Ok(chain_facts(wal.repository_identity(), id, &c))
    }
    pub fn list_pending(&self, repo: &RepoHandle, bound: usize) -> Result<Value> {
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        let reading = wal::Reading::unkept(wal.scan(bound)?);
        self.pending_from(repo, &wal, &reading)
    }
    /// The pending listing of a reading already made.
    pub(crate) fn pending_from(
        &self,
        repo: &RepoHandle,
        wal: &Wal,
        reading: &wal::Reading,
    ) -> Result<Value> {
        let mut operations = vec![];
        for (n, e) in reading.backlog.entries.iter().enumerate() {
            if let Some(error) = &e.error {
                return Err(failure(format!(
                    "git-wal-unreadable: {}: {error}",
                    e.operation_id
                )));
            }
            if !e.terminal {
                operations.push(match reading.found.get(n) {
                    Some(wal::Found::Operation(Some(chain))) => {
                        chain_facts(wal.repository_identity(), &e.operation_id, chain)
                    }
                    _ => self.inspect_operation(repo, &e.operation_id)?,
                });
            }
        }
        Ok(json!({"operations":operations,"complete":reading.backlog.complete}))
    }
    /// Every candidate pin under the operations namespace, read through the
    /// shared ref reader: the direct ones, and separately the symbolic ones, so
    /// the caller refuses only a symbolic pin that belongs to a chain it reports.
    fn candidate_pin_names(&self, repo: &RepoHandle) -> Result<CandidatePins> {
        let prefix =
            RefPrefix::parse("refs/fgos/git-operations/").map_err(|_| failure("invalid-ref"))?;
        let mut pins = CandidatePins::default();
        let mut cursor = None;
        loop {
            let page = self.list_refs(repo, std::slice::from_ref(&prefix), cursor, 4096)?;
            for entry in page.entries {
                let name = entry.name.as_str();
                if !name.ends_with("/candidate") {
                    continue;
                }
                match entry.value {
                    RefValue::Symbolic(_) => pins.symbolic.insert(name.to_owned()),
                    _ => pins.direct.insert(name.to_owned()),
                };
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        Ok(pins)
    }
    /// Land chains that finished (delivered, abandoned or lost) but whose
    /// candidate worktree and pins are still held: the consumer has not yet
    /// acknowledged them, so the live chain is the retention marker and the
    /// compaction ledger never lists one. Read-only; nothing is released here.
    pub fn list_retained_land(&self, repo: &RepoHandle, bound: usize) -> Result<Value> {
        let wal = match Wal::open_existing(repo.common_dir(), wal::OsFileSystem) {
            Ok(wal) => wal,
            // No journal yet means no Land ever ran here.
            Err(wal::WalError::Io(io)) if io.kind() == std::io::ErrorKind::NotFound => {
                return Ok(json!({"candidates":[],"complete":true}));
            }
            Err(e) => return Err(e.into()),
        };
        let scan_started = std::time::Instant::now();
        let reading = wal::Reading::unkept(wal.scan(bound)?);
        let scan_ms = u64::try_from(scan_started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let mut listing = self.retained_land_from(repo, &wal, &reading)?;
        listing["journalEntries"] = json!(reading.backlog.entries.len());
        listing["scanMs"] = json!(scan_ms);
        Ok(listing)
    }
    /// The retained Land candidates of a reading already made.
    pub(crate) fn retained_land_from(
        &self,
        repo: &RepoHandle,
        wal: &Wal,
        reading: &wal::Reading,
    ) -> Result<Value> {
        let present_pins = self.candidate_pin_names(repo)?;
        let mut candidates = vec![];
        for (n, e) in reading.backlog.entries.iter().enumerate() {
            if let Some(error) = &e.error {
                return Err(failure(format!(
                    "git-wal-unreadable: {}: {error}",
                    e.operation_id
                )));
            }
            if !e.terminal {
                continue;
            }
            let read;
            let chain = match reading.found.get(n) {
                Some(wal::Found::Operation(Some(chain))) => chain,
                // A ledger entry, a compacted leftover or a directory with no intent.
                Some(_) => continue,
                None => {
                    if wal.compacted(&e.operation_id)?.is_some() {
                        continue;
                    }
                    // A chain with no intent record never created a candidate.
                    if !wal.known_id(&e.operation_id)? {
                        continue;
                    }
                    read = wal.inspect(&e.operation_id)?;
                    &read
                }
            };
            let OperationKind::Land(land) = &chain.intent().kind else {
                continue;
            };
            // Land holds up to three pins; report those actually present, and
            // skip a chain whose worktree and pins are all already gone.
            let names: Vec<String> = ["", "/source", "/target"]
                .iter()
                .map(|suffix| {
                    format!(
                        "refs/fgos/git-operations/{}{suffix}/candidate",
                        e.operation_id
                    )
                })
                .collect();
            if names
                .iter()
                .any(|name| present_pins.symbolic.contains(name))
            {
                return Err(failure("symbolic-ref-refused"));
            }
            let pins: Vec<String> = names
                .into_iter()
                .filter(|name| present_pins.direct.contains(name))
                .collect();
            let worktree_present = land.candidate.worktree.exists();
            if !worktree_present && pins.is_empty() {
                continue;
            }
            let updated_at_ms = wal
                .last_change(&e.operation_id)
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64);
            candidates.push(json!({
                "operationId": e.operation_id,
                "worktree": land.candidate.worktree,
                "worktreePresent": worktree_present,
                "writer": chain.intent().writer_identity,
                "pins": pins,
                "updatedAtMs": updated_at_ms,
            }));
        }
        Ok(json!({"candidates": candidates, "complete": reading.backlog.complete}))
    }
    /// The checkout a scoped commit ran in, found from its intent through this
    /// repository's own topology: Recovery's port sits on the main checkout, the
    /// operation may have run in a linked one. A checkout removed since is named.
    fn scoped_commit_checkout(&self, repo: &RepoHandle, worktree: &str) -> Result<RepoHandle> {
        let path = std::path::Path::new(worktree);
        if std::fs::symlink_metadata(path).is_err() {
            return Err(failure("scoped-commit-checkout-gone"));
        }
        match self.resolve_repo(path, repo.trusted_main_root())? {
            ResolveRepo::Repository(checkout) if checkout.common_dir() == repo.common_dir() => {
                Ok(checkout)
            }
            _ => Err(failure("untrusted-worktree")),
        }
    }
    /// Publication delegates through its caller-held seal; it cannot be inferred
    /// from a supervisor lock. No network request is replayed here.
    pub fn reconcile_operation<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<RecoveryAuthority<'a>>,
        id: &str,
        publication: Option<&PublicationPort<'_>>,
    ) -> Result<Value> {
        self.reconcile_operation_inner(repo, held, authority.into(), id, publication, false)
    }

    /// Internal entry used by `incidents::settle_pending_chain`, which may lend an
    /// already-acquired `worktree-admin` handle from the settle pass.
    pub(crate) fn reconcile_settled_operation<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<RecoveryAuthority<'a>>,
        id: &str,
    ) -> Result<Value> {
        self.reconcile_operation_inner(repo, held, authority.into(), id, None, true)
    }

    fn reconcile_operation_inner(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: RecoveryAuthority<'_>,
        id: &str,
        publication: Option<&PublicationPort<'_>>,
        allow_lent_admin: bool,
    ) -> Result<Value> {
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        if let Some(c) = wal.compacted(id)? {
            return value(c.outcome()?);
        }
        let c = wal.inspect(id)?;
        match &c.intent().kind {
            OperationKind::Land(_) => value(self.recover_land(repo, held, authority, id)?),
            OperationKind::ScopedCommit(payload) => {
                let checkout = self.scoped_commit_checkout(repo, &payload.worktree)?;
                let custody = scoped_commit_custody(&checkout, &held)?;
                let mut held: Vec<BorrowedHandle<'_>> = held;
                if let Some(own) = &custody {
                    held.push(BorrowedHandle::new(own).map_err(|e| failure(format!("{e:?}")))?);
                }
                let outcome =
                    self.recover_scoped_commit(&checkout, held, authority, id, &wal::OsFileSystem);
                if let Some(own) = custody {
                    let _ = fgos_holder_lock::release(own);
                }
                value(outcome?)
            }
            OperationKind::Sync(_) => value(self.inspect_sync(repo, held, authority, id)?),
            OperationKind::Restore(_) => value(self.recover_restore(repo, held, authority, id)?),
            OperationKind::WorktreeCreate { .. }
            | OperationKind::WorktreeMove { .. }
            | OperationKind::WorktreeRemove { .. } => {
                self.repair_worktree_registration(repo, held, id)?;
                self.inspect_operation(repo, id)
            }
            OperationKind::ConfigChange(change) => {
                if !held.is_empty() {
                    return Err(failure("config-recovery-caller-loans-refused"));
                }
                // repo-config is already rank 80 and is the resource authority
                // for both writers and recoverers. Do not acquire a peer leaf.
                match self.recover_config_change(repo, id, change) {
                    Ok(()) => self.inspect_operation(repo, id),
                    Err(e) => Err(e),
                }
            }
            OperationKind::RefUpdate { .. } | OperationKind::RefDelete => {
                // The journaled ref outcomes carry no free text, so the settling writer rides on the receipt.
                let mut receipt = value(self.recover_ref_operation_with_admin(
                    repo,
                    held,
                    authority,
                    id,
                    allow_lent_admin,
                )?)?;
                if let (Some(recorder), Some(fields)) =
                    (authority.recorder, receipt.as_object_mut())
                {
                    fields.insert("recoveredBy".into(), recorder.into());
                }
                Ok(receipt)
            }
            OperationKind::RemoteFetch { .. } | OperationKind::RemotePush { .. } => value(
                self.recover_transfer_with_admin(repo, held, authority, id, allow_lent_admin)?,
            ),
            OperationKind::PublicationCas => value(
                publication
                    .ok_or_else(|| failure("publication-borrow-unavailable"))?
                    .recover(repo, id)?,
            ),
        }
    }
}

/// Recovery authority pairing the operation writer identity with an optional
/// settling recorder (when a dead writer's chain is settled by another writer).
#[derive(Debug, Clone, Copy)]
pub struct RecoveryAuthority<'a> {
    pub authority: &'a str,
    pub recorder: Option<&'a str>,
}

impl<'a> RecoveryAuthority<'a> {
    pub fn direct(authority: &'a str) -> Self {
        Self {
            authority,
            recorder: None,
        }
    }

    pub fn recovered_by(authority: &'a str, recorder: &'a str) -> Self {
        Self {
            authority,
            recorder: Some(recorder),
        }
    }
}

/// `(chain writer, settling recorder)`: a dead writer's chain settled by another writer.
impl<'a> From<(&'a str, &'a str)> for RecoveryAuthority<'a> {
    fn from((authority, recorder): (&'a str, &'a str)) -> Self {
        Self::recovered_by(authority, recorder)
    }
}

impl<'a> From<&'a str> for RecoveryAuthority<'a> {
    fn from(s: &'a str) -> Self {
        Self::direct(s)
    }
}

impl<'a> From<&'a String> for RecoveryAuthority<'a> {
    fn from(s: &'a String) -> Self {
        Self::direct(s.as_str())
    }
}

/// A linked checkout's custody for its scoped commit's recovery, taken once and
/// never waited for, so a checkout a live writer holds is named busy and kept.
/// None for the main checkout, whose `main-checkout` lock the recovery takes
/// itself, and none when the caller lends its own locks.
fn scoped_commit_custody(
    checkout: &RepoHandle,
    held: &[BorrowedHandle<'_>],
) -> Result<Option<Handle>> {
    let root = crate::scoped_commit::root(checkout)?;
    if root == checkout.trusted_main_root() || !held.is_empty() {
        return Ok(None);
    }
    crate::refs::acquire_checkout_custody(checkout, root).map(Some)
}

#[cfg(test)]
mod tests {
    #[test]
    fn unknown_payload_refuses_with_its_name() {
        let error =
            serde_json::from_str::<super::OperationKind>(r#"{"FuturePayload":{}}"#).unwrap_err();
        assert!(error.to_string().contains("FuturePayload"));
    }
}

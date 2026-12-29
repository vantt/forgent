//! Finishing the recovery chains of handed ref families. A chain records the lock it was made under, and admission of
//! a ref checks every retained chain of it, so chains made under another lock must be finished before the next
//! operation of the ref: those of a lock the family retired before this release takes the family's own lock, and those
//! of the family's lock before an earlier release takes the ref again.

use crate::wal::{self, Chain, OperationKind, Phase, Wal};
use crate::*;
use fgos_holder_lock::{Acquire, Handle, Mode, Release, Resource, Wait};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// What one drain did.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefDrain {
    /// Finished chains compacted.
    pub compacted: Vec<String>,
    /// Chains still on disk, each as `<operation id>: <why>`.
    pub left: Vec<String>,
}

/// The lock resource of the family of `reference`, its directory made as the journal makes its own.
pub fn ref_lock(
    repo: &RepoHandle,
    families: &[RefFamily],
    reference: &RefName,
) -> Result<Resource> {
    let family = ref_family_of(families, reference.as_str())
        .ok_or_else(|| failure("publication-namespace-not-granted"))?;
    Wal::open(repo)?;
    let common = repo
        .common_dir()
        .to_str()
        .ok_or_else(|| failure("repository-path-not-utf8"))?;
    // `event-seal` lives below the directory of the event log, not below the common directory itself.
    let events = repo.common_dir().join("fgos/events");
    let events = events
        .to_str()
        .ok_or_else(|| failure("repository-path-not-utf8"))?;
    let params = BTreeMap::from([
        ("common".to_owned(), common.to_owned()),
        ("eventOpenRoot".to_owned(), events.to_owned()),
    ]);
    let path = fgos_holder_lock::lock_path(family.lock, &params).map_err(failure)?;
    private_parent(&path)?;
    Ok(Resource::new(family.lock, path))
}

fn retained(repo: &RepoHandle) -> Result<Vec<Chain>> {
    if !repo.common_dir().join("fgos/git/operations").is_dir() {
        return Ok(Vec::new());
    }
    let wal = Wal::open(repo)?;
    Ok(wal.retained(wal::WAL_SCAN_BOUND)?)
}

/// The ref of `chain` that a row of `families` holds, when it is the ref the chain is bound to.
fn family_ref<'a>(chain: &'a Chain, families: &[RefFamily]) -> Option<&'a str> {
    let name = chain.intent().resource_set.first()?;
    ref_family_of(families, name).map(|_| name.as_str())
}

/// Whether `chain` was recorded under the retired lock of its family, at `retired_path`.
fn under_retired_lock(
    repo_identity: &str,
    chain: &Chain,
    families: &[RefFamily],
    retired_path: &Path,
) -> Result<bool> {
    let intent = chain.intent();
    let Some(name) = family_ref(chain, families) else {
        return Ok(false);
    };
    let Some(lock) = ref_family_of(families, name).and_then(|family| family.retired_lock) else {
        return Ok(false);
    };
    // A lock that was never taken on this machine bound no chain.
    let Ok(path) = std::fs::canonicalize(retired_path) else {
        return Ok(false);
    };
    Ok(intent.authority_binding
        == wal::canonical_digest(&(repo_identity, lock, path, name, &intent.writer_identity))?)
}

/// Whether a retained chain of `reference` was recorded under the lock its family retired. Read it before taking the
/// family's lock: the retired lock ranks below it.
pub fn has_retired_chains(
    repo: &RepoHandle,
    families: &[RefFamily],
    reference: &RefName,
    retired_path: &Path,
) -> Result<bool> {
    let chains = retained(repo)?;
    if chains.is_empty() {
        return Ok(false);
    }
    let identity = Wal::open(repo)?.repository_identity().to_owned();
    for chain in chains {
        if family_ref(&chain, families) == Some(reference.as_str())
            && under_retired_lock(&identity, &chain, families, retired_path)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn take(resource: &Resource, wait_ms: u64) -> Result<Handle> {
    match fgos_holder_lock::acquire(resource, Mode::Ex, Wait::Ms(wait_ms), 2_000) {
        Acquire::Acquired(handle) => Ok(handle),
        other => {
            let mut error = failure(format!("lock-busy: {}: {other:?}", resource.name));
            error.code = ResultCode::Busy;
            Err(error)
        }
    }
}

fn give_back(handle: Handle) -> Result<()> {
    match fgos_holder_lock::release(handle) {
        Release::Released { .. } => Ok(()),
        stuck => Err(failure(format!("lock-release-stuck: {stuck:?}"))),
    }
}

/// Finishes and compacts every retained chain of the refs `families` hold, or of `only`. Each ref is settled holding
/// the lock its family retired (`retired_path`, when the family has one) and then its own lock, so the caller holds
/// neither and no lock ranked at or above them. It is the way back to an earlier release: afterwards no chain made
/// under a family's lock stands in the way of that release.
pub fn drain_ref_chains(
    driver: &GitDriver,
    repo: &RepoHandle,
    families: &'static [RefFamily],
    retired_path: &Path,
    only: Option<&RefName>,
    wait_ms: u64,
) -> Result<RefDrain> {
    let mut refs: Vec<RefName> = retained(repo)?
        .iter()
        .filter_map(|chain| family_ref(chain, families))
        .filter(|name| only.is_none_or(|only| only.as_str() == *name))
        .map(|name| RefName::parse(name).map_err(failure))
        .collect::<Result<_>>()?;
    refs.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    refs.dedup_by(|a, b| a.as_str() == b.as_str());
    let mut drain = RefDrain::default();
    for reference in &refs {
        // A transfer whose writer is gone is settled first, while no lock is held: its recovery takes worktree-admin,
        // which ranks below both locks.
        crate::refs::settle_dead_writer_chains(
            &crate::refs::Settle {
                driver,
                repo,
                held: &[],
                writer: "",
            },
            &Wal::open(repo)?,
            "",
            &[reference.as_str().to_owned()],
        );
        let retired = ref_family_of(families, reference.as_str()).and_then(|f| f.retired_lock);
        let mut outer = match retired {
            Some(name) => {
                private_parent(retired_path)?;
                Some(take(&Resource::new(name, retired_path), wait_ms)?)
            }
            None => None,
        };
        let resource = ref_lock(repo, families, reference)?;
        let mut inner = take(&resource, wait_ms)?;
        let settled = settle_ref(
            driver,
            repo,
            families,
            reference,
            outer.as_mut(),
            retired_path,
            &mut inner,
            &resource.path,
            &mut drain,
        );
        let released = give_back(inner).and(outer.map_or(Ok(()), give_back));
        settled?;
        released?;
    }
    Ok(drain)
}

/// The directory of a lock file, closed to other users.
fn private_parent(path: &Path) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| failure("lock-parent-missing"))?;
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(parent).map_err(|e| failure(e.to_string()))
}

#[allow(clippy::too_many_arguments)]
fn settle_ref(
    driver: &GitDriver,
    repo: &RepoHandle,
    families: &'static [RefFamily],
    reference: &RefName,
    mut outer: Option<&mut Handle>,
    retired_path: &Path,
    inner: &mut Handle,
    inner_path: &Path,
    drain: &mut RefDrain,
) -> Result<()> {
    let identity = Wal::open(repo)?.repository_identity().to_owned();
    for chain in retained(repo)? {
        if family_ref(&chain, families) != Some(reference.as_str()) {
            continue;
        }
        let id = chain.last().operation_id.clone();
        let writer = chain.intent().writer_identity.clone();
        // Authority of the lock the chain was recorded under. A chain of another door (a Remote transfer) is left to
        // that door's own rules below.
        let authority = if under_retired_lock(&identity, &chain, families, retired_path)? {
            match outer.as_deref_mut() {
                Some(handle) => Some(HolderAuthority::retired(
                    repo,
                    handle,
                    retired_path,
                    families,
                    reference.clone(),
                    &writer,
                )?),
                None => None,
            }
        } else {
            Some(HolderAuthority::new(
                repo,
                &mut *inner,
                inner_path,
                families,
                reference.clone(),
                &writer,
            )?)
        };
        let port = authority.map(|authority| PublicationPort::new(driver, authority));
        let finished = match &port {
            Some(port) if port.owns(repo, &chain) => finish_own(port, repo, &chain),
            _ => finish_transfer(driver, repo, &id),
        };
        match finished {
            Ok(()) => drain.compacted.push(id),
            Err(e) => drain.left.push(format!("{id}: {}", e.cause)),
        }
    }
    Ok(())
}

/// Finishes a chain of the publication port under its own authority.
fn finish_own(port: &PublicationPort<'_>, repo: &RepoHandle, chain: &Chain) -> Result<()> {
    let id = &chain.last().operation_id;
    if chain.outcome().is_none() {
        if matches!(chain.last_state(), Phase::Intent(_) | Phase::Prepared) {
            port.abandon(repo, chain)?;
        } else if let Err(unknown) = port.recover(repo, id) {
            if chain.intent().kind != OperationKind::PublicationCas {
                return Err(unknown);
            }
            // The attempt's outcome cannot be told. A later swap that wins closes it, and one that keeps the ref
            // where it stands is enough.
            port.supersede_in_place(repo, &format!("{id}-settle"))?;
        }
    }
    port.release_pin_and_compact(repo, id)?;
    Ok(())
}

/// Compacts a finished Remote chain; an unfinished one is left unless its writer is gone, which the next transfer of
/// its refs settles.
fn finish_transfer(driver: &GitDriver, repo: &RepoHandle, id: &str) -> Result<()> {
    let reader = crate::driver::WalReader { driver, repo };
    let drained = Wal::open(repo)?.compact_finished(
        &reader,
        &|chain| chain.last().operation_id != id,
        &wal::PassBound::UNBOUNDED,
    )?;
    if drained.compacted.iter().any(|done| done == id) {
        return Ok(());
    }
    Err(failure("transfer-chain-not-finished"))
}

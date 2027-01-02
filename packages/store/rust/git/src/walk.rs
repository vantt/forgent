//! Reading the commits of one event ref, every one verified against its ref before anything of it is believed.
use crate::{git_error, open_log, record::Seal};
use fgos_git::{Inspect, Oid, PathValue, RepoHandle, WalkBounds, WalkCommit};
use fgos_store_core::{
    envelope::{sha256, Envelope, Scope},
    error::{invalid, Error, ErrorCode},
    ledger::{stream_key, writer_key},
};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Events by writer and number.
pub(crate) type Events = BTreeMap<(String, u64), Envelope>;

/// Commits whose blobs one object-database process reads.
const READ_GROUP: usize = 64;

/// The commits of one page: small at first, so that a walk of a few new commits reads few, then large, since each
/// page is its own listing.
const PAGES: [usize; 3] = [64, 512, 8192];

/// The machine and scope a commit was verified under.
pub(crate) type Identity = (String, Scope);

/// One commit a walk verified.
pub(crate) struct Verified {
    pub oid: String,
    pub parents: Vec<String>,
    pub sealed_by: String,
    pub scope: Scope,
    /// The run of a seal commit: writer key, first and last number. A merge has none.
    pub run: Option<(String, u64, u64)>,
}

#[derive(Default)]
pub(crate) struct Walked {
    /// The events of the commits this walk verified.
    pub events: Events,
    pub commits: Vec<Verified>,
    /// The commits verified before that this walk ran into. A tip descends from the old one iff the old one is here.
    pub boundary: BTreeSet<String>,
}

fn pages(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    stop: &[Oid],
    mut visit: impl FnMut(Vec<WalkCommit>) -> Result<bool, Error>,
) -> Result<(), Error> {
    let mut cursor = None;
    let mut size = PAGES.iter().copied();
    let mut max_commits = PAGES[0];
    loop {
        max_commits = size.next().unwrap_or(max_commits);
        let page = port
            .walk_commits(
                repo,
                std::slice::from_ref(tip),
                stop,
                cursor,
                WalkBounds {
                    max_commits,
                    max_bytes: 32 * 1024 * 1024,
                },
            )
            .map_err(git_error)?;
        if !visit(page.commits)? || page.complete {
            return Ok(());
        }
        cursor = Some(
            page.next_cursor
                .ok_or_else(|| invalid("incomplete walk without continuation"))?,
        );
    }
}

/// The commits behind `tip` that are not `known`, newest first, in groups. `known` names commits whose whole ancestry
/// is known too, so the walk ends as soon as every way down has reached one; `stop` only spares git the listing.
/// `visit` returns `false` to end early.
pub(crate) fn new_commits(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    stop: &[Oid],
    known: &dyn Fn(&str) -> bool,
    mut visit: impl FnMut(&[WalkCommit]) -> Result<bool, Error>,
) -> Result<(), Error> {
    if known(tip.as_str()) {
        return Ok(());
    }
    // Commits named by a new one and not read yet; a child is always read before its parent.
    let mut pending = HashSet::from([tip.as_str().to_owned()]);
    let mut read = HashSet::new();
    pages(port, repo, tip, stop, |commits| {
        let mut new = Vec::new();
        for commit in commits {
            if known(commit.oid.as_str()) || !read.insert(commit.oid.as_str().to_owned()) {
                continue;
            }
            pending.remove(commit.oid.as_str());
            for parent in &commit.parents {
                if !known(parent.as_str()) && !read.contains(parent.as_str()) {
                    pending.insert(parent.as_str().into());
                }
            }
            new.push(commit);
        }
        for group in new.chunks(READ_GROUP) {
            if !visit(group)? {
                return Ok(false);
            }
        }
        Ok(!pending.is_empty())
    })
}

/// Whether `ancestor` is `tip` or behind it. Reads commits only.
pub(crate) fn descends(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    ancestor: &Oid,
) -> Result<bool, Error> {
    let mut found = tip == ancestor;
    if !found {
        pages(port, repo, tip, std::slice::from_ref(ancestor), |commits| {
            found = commits.iter().any(|c| c.parents.contains(ancestor));
            Ok(!found)
        })?;
    }
    Ok(found)
}

/// Verifies the commits behind `tip`, the tip of `machine`'s ref, that `known` does not have the identity of.
/// `stop` are tips verified before.
pub(crate) fn walk(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    stop: &[Oid],
    known: &dyn Fn(&str) -> Option<Identity>,
    machine: &str,
) -> Result<Walked, Error> {
    // What each commit still to be read is expected to be: the machine of its seal, when the way there fixes it, and
    // its scope.
    let mut expected: BTreeMap<String, (Option<String>, Scope)> =
        BTreeMap::from([(tip.as_str().into(), (Some(machine.into()), Scope::Project))]);
    let mut out = Walked::default();
    if let Some((sealed_by, scope)) = known(tip.as_str()) {
        if sealed_by != machine || scope != Scope::Project {
            return Err(Error::new(
                ErrorCode::StoreRefTampered,
                "tip machine/scope differs from ref",
            ));
        }
        out.boundary.insert(tip.as_str().into());
    }
    new_commits(
        port,
        repo,
        tip,
        stop,
        &|oid| known(oid).is_some(),
        |group| {
            read_group(port, repo, group, known, &mut expected, &mut out)?;
            Ok(true)
        },
    )?;
    Ok(out)
}

fn read_group(
    port: &dyn Inspect,
    repo: &RepoHandle,
    group: &[WalkCommit],
    known: &dyn Fn(&str) -> Option<Identity>,
    expected: &mut BTreeMap<String, (Option<String>, Scope)>,
    out: &mut Walked,
) -> Result<(), Error> {
    let reads: Vec<_> = group
        .iter()
        .map(|c| {
            let paths = vec![b"seal.json".to_vec(), b"events.jsonl".to_vec()];
            (c.oid.clone(), paths)
        })
        .collect();
    let answers = port
        .read_paths_at_many(repo, &reads, 32 * 1024 * 1024)
        .map_err(git_error)?;
    if answers.len() != group.len() {
        return Err(invalid("path observations do not match the commits read"));
    }
    for (commit, answer) in group.iter().zip(answers) {
        let mut observed = answer.into_iter();
        let seal = match observed.next().map(|p| p.value) {
            Some(PathValue::Blob(bytes)) => Seal::parse(&bytes)?,
            Some(PathValue::Error(e)) => return Err(git_error(e)),
            _ => return Err(Error::new(ErrorCode::StoreGap, "seal.json missing")),
        };
        let (from, scope) = expected
            .get(commit.oid.as_str())
            .cloned()
            .unwrap_or((None, Scope::Project));
        let sealed_by = verify_seal(&seal, from.as_deref(), scope)?;
        let mut promoted = None;
        let mut run = None;
        let merge = matches!(seal, Seal::Merge { .. });
        match seal {
            Seal::Seal {
                origin,
                stream,
                first_seq,
                last_seq,
                count,
                sha256: digest,
                ..
            } => {
                let bytes = match observed.next().map(|p| p.value) {
                    Some(PathValue::Blob(bytes)) => bytes,
                    Some(PathValue::Error(e)) => return Err(git_error(e)),
                    _ => return Err(invalid("seal events missing")),
                };
                let events = segment(
                    &bytes,
                    &digest,
                    &origin,
                    &stream,
                    (first_seq, last_seq),
                    count,
                )?;
                if events.iter().any(|e| e.scope != scope) {
                    return Err(tampered(invalid(
                        "seal/event identity, scope or range mismatch",
                    )));
                }
                // A promotion event of the old history names the branch commit it brought in.
                if let Some(parent) = commit.parents.last() {
                    if events.iter().any(|e| {
                        e.event_type == "store.promote"
                            && e.payload["tip"].as_str() == Some(parent.as_str())
                    }) {
                        promoted = Some(commit.parents.len() - 1);
                    }
                }
                let promotes = events.iter().any(|e| e.event_type == "store.promote");
                let ancestry_fits = match promoted {
                    Some(_) => scope == Scope::Project && commit.parents.len() <= 2,
                    None => commit.parents.len() <= 1 && !promotes,
                };
                if !ancestry_fits {
                    return Err(tampered(invalid("invalid promote ancestry")));
                }
                run = Some((writer_key(&origin, &stream), first_seq, last_seq));
                for event in events {
                    insert(&mut out.events, event)?;
                }
            }
            Seal::Merge { parents, .. } => {
                if commit.parents.iter().map(Oid::as_str).ne(parents.iter()) {
                    return Err(invalid("merge parent mismatch"));
                }
            }
            Seal::Legacy { .. } => return Err(invalid("legacy ref passed to event walk")),
        }
        for (index, parent) in commit.parents.iter().enumerate() {
            // The far side of a merge is another machine's chain; its own header says which.
            let from = (!(merge && index == 1)).then(|| sealed_by.clone());
            let scope = if promoted == Some(index) {
                Scope::Branch
            } else {
                scope
            };
            let incompatible =
                || tampered(invalid("ancestor reached through incompatible identities"));
            // A commit verified before is compared with what it was verified as.
            if let Some((by, held)) = known(parent.as_str()) {
                if held != scope || from.as_ref().is_some_and(|from| *from != by) {
                    return Err(incompatible());
                }
                out.boundary.insert(parent.as_str().into());
                continue;
            }
            let entry = expected
                .entry(parent.as_str().into())
                .or_insert((from.clone(), scope));
            if entry.1 != scope || matches!((&entry.0, &from), (Some(a), Some(b)) if a != b) {
                return Err(incompatible());
            }
            if entry.0.is_none() {
                entry.0 = from;
            }
        }
        out.commits.push(Verified {
            oid: commit.oid.as_str().into(),
            parents: commit.parents.iter().map(|p| p.as_str().into()).collect(),
            sealed_by,
            scope,
            run,
        });
    }
    Ok(())
}

/// The events of one `events.jsonl`, checked against its header.
pub(crate) fn segment(
    bytes: &[u8],
    digest: &str,
    origin: &str,
    stream: &str,
    (first, last): (u64, u64),
    count: u64,
) -> Result<Vec<Envelope>, Error> {
    if sha256(bytes) != digest {
        return Err(Error::new(
            ErrorCode::StoreSealMismatch,
            "segment digest mismatch",
        ));
    }
    let events = open_log::whole(bytes).map_err(tampered)?;
    if events.first().map(|e| e.seq) != Some(first)
        || events.last().map(|e| e.seq) != Some(last)
        || events.len() as u64 != count
        || events
            .iter()
            .any(|e| e.origin != origin || e.stream != stream)
    {
        return Err(tampered(invalid(
            "seal/event identity, scope or range mismatch",
        )));
    }
    Ok(events)
}

/// Keeps one event per writer and number.
pub(crate) fn insert(events: &mut Events, event: Envelope) -> Result<(), Error> {
    if let Some(old) = events.insert((stream_key(&event), event.seq), event.clone()) {
        if old.h != event.h {
            return Err(Error::new(
                ErrorCode::StoreSeqConflict,
                "conflicting stream position",
            ));
        }
    }
    Ok(())
}

fn tampered(error: Error) -> Error {
    Error::new(ErrorCode::StoreRefTampered, error.to_string())
}

/// The machine that sealed, after checking it and the scope against the way the commit was reached.
fn verify_seal(seal: &Seal, machine: Option<&str>, scope: Scope) -> Result<String, Error> {
    let found = match seal {
        Seal::Seal {
            machine_id,
            scope: s,
            ..
        } => (*s == scope).then_some(machine_id),
        Seal::Merge { machine_id, .. } => (scope == Scope::Project).then_some(machine_id),
        Seal::Legacy { .. } => None,
    };
    found
        .filter(|found| machine.is_none_or(|m| m == found.as_str()))
        .cloned()
        .ok_or_else(|| {
            Error::new(
                ErrorCode::StoreRefTampered,
                "tip machine/scope differs from ref",
            )
        })
}

//! Reading the commits of one event ref, every one verified against its ref before anything of it is believed.
use crate::{
    git_error,
    record::{BatchCommit, Seal},
};
use fgos_git::{Inspect, Oid, PathValue, RepoHandle, WalkBounds, WalkCommit};
use fgos_store_core::{
    envelope::{sha256, Envelope, Scope},
    error::{invalid, Error, ErrorCode},
    ledger::stream_key,
};
use std::collections::{BTreeMap, BTreeSet};

/// Events by writer and number.
pub(crate) type Events = BTreeMap<(String, u64), Envelope>;

/// Commits whose blobs one object-database process reads.
const READ_GROUP: usize = 64;

#[derive(Default)]
pub(crate) struct Walked {
    pub events: Events,
    /// Whether the walk met `stop` as a parent: the tip descends from it.
    pub reached_stop: bool,
}

fn pages(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    stop: Option<&Oid>,
    mut visit: impl FnMut(Vec<WalkCommit>) -> Result<bool, Error>,
) -> Result<(), Error> {
    let stops: Vec<Oid> = stop.into_iter().cloned().collect();
    let mut cursor = None;
    loop {
        let page = port
            .walk_commits(
                repo,
                std::slice::from_ref(tip),
                &stops,
                cursor,
                WalkBounds {
                    max_commits: 256,
                    max_bytes: 4 * 1024 * 1024,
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

/// Whether `ancestor` is `tip` or behind it. Reads commits only.
pub(crate) fn descends(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    ancestor: &Oid,
) -> Result<bool, Error> {
    let mut found = tip == ancestor;
    if !found {
        pages(port, repo, tip, Some(ancestor), |commits| {
            found = commits.iter().any(|c| c.parents.contains(ancestor));
            Ok(!found)
        })?;
    }
    Ok(found)
}

/// The events of the commits behind `tip`, the tip of `machine`'s ref, down to `stop`.
pub(crate) fn walk(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    stop: Option<&Oid>,
    machine: &str,
) -> Result<Walked, Error> {
    // What each commit still to be read is expected to be: the machine of its seal, when the way there fixes it, and
    // its scope.
    let mut expected: BTreeMap<String, (Option<String>, Scope)> =
        BTreeMap::from([(tip.as_str().into(), (Some(machine.into()), Scope::Project))]);
    let mut visited = BTreeSet::new();
    let mut out = Walked::default();
    pages(port, repo, tip, stop, |commits| {
        let mut pending = Vec::new();
        for commit in commits {
            out.reached_stop |= stop.is_some_and(|stop| commit.parents.contains(stop));
            if visited.insert(commit.oid.as_str().to_owned()) {
                pending.push(commit);
            }
        }
        for group in pending.chunks(READ_GROUP) {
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
                        if sha256(&bytes) != digest {
                            return Err(Error::new(
                                ErrorCode::StoreSealMismatch,
                                "segment digest mismatch",
                            ));
                        }
                        let events = decode(&bytes).map_err(tampered)?;
                        if events.first().map(|e| e.seq) != Some(first_seq)
                            || events.last().map(|e| e.seq) != Some(last_seq)
                            || events.len() as u64 != count
                            || events.iter().any(|e| {
                                e.origin != origin || e.stream != stream || e.scope != scope
                            })
                        {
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
                    let entry = expected
                        .entry(parent.as_str().into())
                        .or_insert((from.clone(), scope));
                    if entry.1 != scope || matches!((&entry.0, &from), (Some(a), Some(b)) if a != b)
                    {
                        return Err(tampered(invalid(
                            "ancestor reached through incompatible identities",
                        )));
                    }
                    if entry.0.is_none() {
                        entry.0 = from;
                    }
                }
            }
        }
        Ok(true)
    })?;
    Ok(out)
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

/// The events of one `events.jsonl`: canonical lines in batches, every batch closed by its marker, nothing after the
/// last one.
fn decode(bytes: &[u8]) -> Result<Vec<Envelope>, Error> {
    let mut out: Vec<Envelope> = Vec::new();
    let mut pending: Vec<Envelope> = Vec::new();
    let (mut batch_start, mut offset) = (0, 0);
    for raw in bytes.split_inclusive(|b| *b == b'\n') {
        offset += raw.len();
        // Only the marker has a `kind`; event payloads stay opaque.
        let value: serde_json::Value =
            serde_json::from_slice(raw).map_err(|e| invalid(e.to_string()))?;
        if value.get("kind").is_none() {
            pending.push(Envelope::parse(raw)?);
            continue;
        }
        let marker: BatchCommit =
            serde_json::from_value(value).map_err(|e| invalid(e.to_string()))?;
        let numbered = pending
            .windows(2)
            .all(|p| p[0].seq.checked_add(1) == Some(p[1].seq));
        if marker.canonical_line()? != raw
            || !numbered
            || marker.count != pending.len() as u64
            || pending.first().map(|e| e.seq) != Some(marker.first_seq)
            || pending.last().map(|e| e.seq) != Some(marker.last_seq)
            || pending
                .iter()
                .any(|e| e.origin != marker.origin || e.stream != marker.stream)
            || marker.sha256 != sha256(&bytes[batch_start..offset - raw.len()])
        {
            return Err(invalid("batch marker mismatch"));
        }
        out.append(&mut pending);
        batch_start = offset;
    }
    if batch_start != bytes.len() {
        return Err(invalid("uncommitted immutable segment suffix"));
    }
    Ok(out)
}

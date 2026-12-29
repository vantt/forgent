//! What was verified before, kept under the git common directory so that the next process reads only what is new. A
//! cache and nothing more: a file that is missing, damaged, of another form or of another history is not believed,
//! and the history is then read and verified again.
use crate::chain::{Chain, Commit};
use fgos_store_core::{
    envelope::{sha256, Envelope, Scope},
    order::Positions,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

/// Raised whenever the form changes or a release verifies something it did not before.
const VERSION: u32 = 1;

/// `commit`, parents as positions in the list, sealing machine, whether branch scope, and the run.
type Line = (String, Vec<u32>, String, bool, Option<(String, u64, u64)>);

#[derive(Serialize, Deserialize)]
struct StoredChain {
    tip: String,
    commits: Vec<Line>,
    special: Vec<Envelope>,
    newest: String,
}

#[derive(Serialize, Deserialize)]
struct StoredOwn {
    tip: String,
    high: Positions,
}

fn directory(common_dir: &Path) -> PathBuf {
    common_dir.join("fgos/events")
}

fn mirrors_file(remote: &str) -> String {
    format!("mirrors-{}.checkpoint", &sha256(remote.as_bytes())[..16])
}

fn own_file(machine: &str) -> String {
    format!("own-{machine}.checkpoint")
}

/// A shallow clone lacks history that was verified before it was cut; it is read again, and refused as before.
fn usable(common_dir: &Path) -> bool {
    !common_dir.join("shallow").exists()
}

fn load<T: DeserializeOwned>(common_dir: &Path, name: &str) -> Option<T> {
    if !usable(common_dir) {
        return None;
    }
    let bytes = std::fs::read(directory(common_dir).join(name)).ok()?;
    let body = bytes.strip_prefix(format!("{VERSION} ").as_bytes())?;
    let (digest, body) = body.split_at_checked(body.iter().position(|b| *b == b'\n')?)?;
    let body = &body[1..];
    (sha256(body).as_bytes() == digest)
        .then(|| serde_json::from_slice(body).ok())
        .flatten()
}

/// A file that cannot be written only makes the next process read the history itself.
fn save<T: Serialize>(common_dir: &Path, name: &str, value: &T) {
    let dir = directory(common_dir);
    let Ok(body) = serde_json::to_vec(value) else {
        return;
    };
    if !usable(common_dir) || crate::private_directory(&dir).is_err() {
        return;
    }
    let mut bytes = format!("{VERSION} {}\n", sha256(&body)).into_bytes();
    bytes.extend(body);
    let _ = fgos_durable_file::replace_unsynced(&dir, name, &bytes);
}

/// The mirrors of `remote` as last verified, by machine, each with its tip.
pub(crate) fn mirrors(common_dir: &Path, remote: &str) -> BTreeMap<String, (String, Chain)> {
    load::<BTreeMap<String, StoredChain>>(common_dir, &mirrors_file(remote))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(machine, stored)| Some((machine, (stored.tip.clone(), chain(stored)?))))
        .collect()
}

pub(crate) fn keep_mirrors<'a>(
    common_dir: &Path,
    remote: &str,
    mirrors: impl Iterator<Item = (&'a str, &'a str, &'a Chain)>,
) {
    let stored: BTreeMap<&str, StoredChain> = mirrors
        .map(|(machine, tip, chain)| (machine, store(tip, chain)))
        .collect();
    save(common_dir, &mirrors_file(remote), &stored);
}

/// The own ref of `machine` as last read: its tip and the highest number of each writer behind it.
pub(crate) fn own(common_dir: &Path, machine: &str) -> Option<(String, Positions)> {
    load::<StoredOwn>(common_dir, &own_file(machine)).map(|own| (own.tip, own.high))
}

pub(crate) fn keep_own(common_dir: &Path, machine: &str, tip: &str, high: &Positions) {
    let stored = StoredOwn {
        tip: tip.into(),
        high: high.clone(),
    };
    save(common_dir, &own_file(machine), &stored);
}

fn store(tip: &str, chain: &Chain) -> StoredChain {
    let commits: Vec<(&String, &Commit)> = chain.commits().iter().collect();
    let at: HashMap<&str, u32> = commits
        .iter()
        .zip(0..)
        .map(|((oid, _), position)| (oid.as_str(), position))
        .collect();
    StoredChain {
        tip: tip.into(),
        commits: commits
            .iter()
            .map(|(oid, commit)| {
                (
                    (*oid).clone(),
                    commit
                        .parents
                        .iter()
                        .filter_map(|p| at.get(p.as_str()).copied())
                        .collect(),
                    commit.sealed_by.clone(),
                    commit.scope == Scope::Branch,
                    commit.run.clone(),
                )
            })
            .collect(),
        special: chain.special().cloned().collect(),
        newest: chain.newest().into(),
    }
}

/// `None` when the file names a parent it does not hold.
fn chain(stored: StoredChain) -> Option<Chain> {
    let mut chain = Chain::default();
    let oids: Vec<String> = stored.commits.iter().map(|line| line.0.clone()).collect();
    for (oid, parents, sealed_by, branch, run) in stored.commits {
        let parents = parents
            .into_iter()
            .map(|at| oids.get(at as usize).cloned())
            .collect::<Option<_>>()?;
        let scope = if branch {
            Scope::Branch
        } else {
            Scope::Project
        };
        chain.add_commit(
            oid,
            Commit {
                parents,
                sealed_by,
                scope,
                run,
            },
        );
    }
    for event in stored.special {
        chain.add_special(event);
    }
    chain.note_time(&stored.newest);
    Some(chain)
}

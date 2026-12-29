//! The commits of an event ref. Kinds, trees, messages, identity and dates are fixed: a commit made here has the id
//! an older release would have given it.
use crate::{git_error, open_log, record::Seal, DateSeconds};
use fgos_git::{
    CommitInput, Identity, ObjectType, Oid, Publication, ReadObject, RepoHandle, TreeEntry,
};
use fgos_store_core::{
    envelope::{sha256, Envelope},
    error::{invalid, Error},
};

/// The `seal` commit of an unbroken run of one writer's events, closed as one batch.
pub(crate) fn seal(
    port: &dyn Publication,
    repo: &RepoHandle,
    machine: &str,
    events: &[Envelope],
    parent: Option<Oid>,
    date: DateSeconds,
) -> Result<Oid, Error> {
    let (Some(first), Some(last)) = (events.first(), events.last()) else {
        return Err(invalid("empty seal"));
    };
    let bytes = open_log::batch(events)?;
    let header = Seal::Seal {
        v: 1,
        machine_id: machine.into(),
        origin: first.origin.clone(),
        stream: first.stream.clone(),
        scope: first.scope,
        first_seq: first.seq,
        last_seq: last.seq,
        count: events.len() as u64,
        sha256: sha256(&bytes),
    };
    let mut parents: Vec<Oid> = parent.into_iter().collect();
    // A promotion event of the old history keeps the branch commit it names reachable.
    for event in events.iter().filter(|e| e.event_type == "store.promote") {
        let tip = event.payload["tip"]
            .as_str()
            .ok_or_else(|| invalid("missing promote tip"))?;
        let tip = Oid::parse(tip, repo.object_format()).map_err(|e| invalid(e.to_string()))?;
        if !parents.contains(&tip) {
            parents.push(tip);
        }
    }
    let tree = tree(
        port,
        repo,
        &[
            ("events.jsonl", bytes),
            ("seal.json", header.canonical_line()?),
        ],
    )?;
    let message = format!(
        "fgos-events seal {}:{} {}..{}",
        first.origin, first.stream, first.seq, last.seq
    );
    // A date before 1970 has no unsigned form and reads as 0, what git clamps a commit date to anyway.
    let seconds = date(&last.ts).unwrap_or(0);
    let seconds = i64::try_from(seconds).map_err(|e| invalid(e.to_string()))?;
    write(port, repo, tree, parents, seconds, message)
}

/// A commit that holds a snapshot of a window ledger, on `parent` when the ref already has commits. `seconds` dates it.
pub(crate) fn snapshot(
    port: &dyn Publication,
    repo: &RepoHandle,
    slug: &str,
    bytes: &[u8],
    seconds: u64,
    parent: Option<Oid>,
) -> Result<Oid, Error> {
    let tree = tree(port, repo, &[("snapshot.json", bytes.to_vec())])?;
    let seconds = i64::try_from(seconds).map_err(|e| invalid(e.to_string()))?;
    let message = format!("fgos-events snapshot {slug}");
    write(
        port,
        repo,
        tree,
        parent.into_iter().collect(),
        seconds,
        message,
    )
}

/// The `merge` commit that joins the own tip with the tip the far side holds.
pub(crate) fn merge(
    port: &dyn Publication,
    repo: &RepoHandle,
    machine: &str,
    own: &Oid,
    far: &Oid,
) -> Result<Oid, Error> {
    let header = Seal::Merge {
        v: 1,
        machine_id: machine.into(),
        parents: [own.as_str().into(), far.as_str().into()],
    };
    let tree = tree(port, repo, &[("seal.json", header.canonical_line()?)])?;
    let date = committed_at(port, repo, own)?.max(committed_at(port, repo, far)?);
    write(
        port,
        repo,
        tree,
        vec![own.clone(), far.clone()],
        date,
        "fgos-events merge".into(),
    )
}

fn tree(
    port: &dyn Publication,
    repo: &RepoHandle,
    files: &[(&str, Vec<u8>)],
) -> Result<Oid, Error> {
    let entries = files
        .iter()
        .map(|(name, bytes)| {
            Ok(TreeEntry {
                name: name.as_bytes().to_vec(),
                mode: 0o100644,
                oid: port.write_blob(repo, bytes).map_err(git_error)?,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    port.write_tree(repo, &entries).map_err(git_error)
}

fn write(
    port: &dyn Publication,
    repo: &RepoHandle,
    tree: Oid,
    parents: Vec<Oid>,
    seconds: i64,
    message: String,
) -> Result<Oid, Error> {
    let identity = || Identity {
        name: "fgOS Event Store".into(),
        email: "event-store@fgos.invalid".into(),
    };
    let date = format!("{} +0000", seconds.max(0));
    let input = CommitInput {
        tree,
        parents,
        author: identity(),
        committer: identity(),
        author_date: date.clone(),
        committer_date: date,
        message: message.into_bytes(),
    };
    port.write_commit(repo, &input).map_err(git_error)
}

fn committed_at(port: &dyn Publication, repo: &RepoHandle, oid: &Oid) -> Result<i64, Error> {
    let ReadObject::Present { bytes, .. } = port
        .read_object(repo, oid, ObjectType::Commit)
        .map_err(git_error)?
    else {
        return Err(invalid("missing parent commit"));
    };
    let text = std::str::from_utf8(&bytes).map_err(|e| invalid(e.to_string()))?;
    text.lines()
        .take_while(|line| !line.is_empty())
        .find(|line| line.starts_with("committer "))
        .and_then(|line| line.rsplit(' ').nth(1))
        .and_then(|date| date.parse().ok())
        .ok_or_else(|| invalid("invalid committer date"))
}

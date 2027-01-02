//! The local side of the place: closing events into commits on this machine's own event ref without contacting
//! anybody, and the questions about refs a status answer asks. Moving the ref needs the publication lock, which is
//! not the store's lock: no write of an event ever waits for it.
use crate::{
    checkpoint, commit, git_error, list_refs, operation_id, private_directory, publication_lock,
    record::Seal, walk, DateSeconds, FAMILIES, LOCK_WAIT_MS, ROUNDS,
};
use fgos_git::{
    ExpectedTip, GitDriver, HolderAuthority, Inspect, Oid, PathValue, Publication, PublicationPort,
    RefName, RefPrefix, RefValue, RepoHandle, ResultCode, WalkBounds,
};
use fgos_holder_lock::{acquire, probe, Acquire, Mode, Probe, Wait};
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    ledger::writer_key,
    order::Positions,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// What closing events into commits did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Closed {
    pub commits: usize,
    /// The number the last commit made here ends at; 0 when none was made.
    pub last_seq: u64,
    /// The highest number of each asked writer behind the own ref now; a writer with none is left out.
    pub high: Positions,
}

/// Whether a commit or a transfer holds the publication lock now. A probe: it never obstructs the holder.
pub fn publication_busy(common_dir: &Path) -> Result<bool, Error> {
    probe(&publication_lock(common_dir))
        .map(|answer| answer == Probe::Held)
        .map_err(|e| Error::new(ErrorCode::StoreIo, format!("probe event-seal: {e}")))
}

fn ref_value(port: &dyn Inspect, repo: &RepoHandle, name: &str) -> Result<Option<Oid>, Error> {
    let prefix = RefPrefix::parse(name).map_err(|e| invalid(e.to_string()))?;
    let found = list_refs(port, repo, &[prefix])?
        .into_iter()
        .find(|entry| entry.name.as_str() == name);
    match found.map(|entry| entry.value) {
        None | Some(RefValue::Absent) => Ok(None),
        Some(RefValue::Direct(oid)) => Ok(Some(oid)),
        Some(RefValue::Symbolic(_)) => {
            Err(Error::new(ErrorCode::StoreRefMoved, "symbolic event ref"))
        }
    }
}

/// What the next commit of the own ref sits on: the ref, else what the remote's mirror holds of it.
fn base(
    port: &dyn Inspect,
    repo: &RepoHandle,
    machine: &str,
    remote: &str,
) -> Result<(Option<Oid>, Option<Oid>), Error> {
    let local = ref_value(port, repo, &crate::local_ref(machine))?;
    if local.is_some() {
        return Ok((local.clone(), local));
    }
    let mirror = format!("refs/fgos/remotes/{remote}/events/{machine}");
    Ok((None, ref_value(port, repo, &mirror)?))
}

/// The highest number of each writer behind `tip`, from the headers of the commits above what was read before: the
/// own tip kept last time and the verified mirror of this machine's ref. When neither is there and `wanted` is given,
/// the reading ends once each of them was met, and the answer is not complete for any other writer.
fn high_behind(
    port: &dyn Inspect,
    repo: &RepoHandle,
    tip: &Oid,
    machine: &str,
    remote: &str,
    wanted: Option<&[String]>,
) -> Result<Positions, Error> {
    let kept = checkpoint::own(repo.common_dir(), machine);
    if let Some((at, high)) = &kept {
        if at == tip.as_str() {
            return Ok(high.clone());
        }
    }
    let (mirror_at, mirror) = checkpoint::mirrors(repo.common_dir(), remote)
        .remove(machine)
        .unwrap_or_default();
    let kept_at = kept.as_ref().map(|(at, _)| at.as_str());
    let known = |oid: &str| Some(oid) == kept_at || mirror.commits().contains_key(oid);
    let mut high = Positions::new();
    let mut boundary = BTreeSet::new();
    if known(tip.as_str()) {
        boundary.insert(tip.as_str().to_owned());
    }
    // Met writers cut the reading short only when there is nothing kept to stop it.
    let mut unmet: Option<BTreeSet<&String>> = wanted
        .filter(|_| kept.is_none() && mirror.commits().is_empty())
        .map(|writers| writers.iter().collect());
    let stop: Vec<Oid> = kept_at
        .and_then(|at| Oid::parse(at, repo.object_format()).ok())
        .into_iter()
        .collect();
    walk::new_commits(port, repo, tip, &stop, &known, |commits| {
        let reads: Vec<_> = commits
            .iter()
            .map(|c| (c.oid.clone(), vec![b"seal.json".to_vec()]))
            .collect();
        for answer in port
            .read_paths_at_many(repo, &reads, 4 * 1024 * 1024)
            .map_err(git_error)?
        {
            let bytes = match answer.into_iter().next().map(|p| p.value) {
                Some(PathValue::Blob(bytes)) => bytes,
                Some(PathValue::Error(e)) => return Err(git_error(e)),
                _ => return Err(Error::new(ErrorCode::StoreGap, "seal.json missing")),
            };
            if let Seal::Seal {
                origin,
                stream,
                last_seq,
                ..
            } = Seal::parse(&bytes)?
            {
                let writer = writer_key(&origin, &stream);
                if let Some(unmet) = &mut unmet {
                    unmet.remove(&writer);
                }
                let entry = high.entry(writer).or_default();
                *entry = (*entry).max(last_seq);
            }
        }
        for commit in commits {
            boundary.extend(
                commit
                    .parents
                    .iter()
                    .filter(|p| known(p.as_str()))
                    .map(|p| p.as_str().to_owned()),
            );
        }
        Ok(unmet.as_ref().is_none_or(|unmet| !unmet.is_empty()))
    })?;
    for oid in &boundary {
        let mut behind = Positions::new();
        match &kept {
            Some((at, held)) if at == oid => behind.clone_from(held),
            _ if *oid == mirror_at => behind = mirror.highs(),
            _ => mirror.highs_behind(oid, &mut behind),
        }
        for (writer, last) in behind {
            let entry = high.entry(writer).or_default();
            *entry = (*entry).max(last);
        }
    }
    Ok(high)
}

fn only(mut high: Positions, writers: &[String]) -> Positions {
    high.retain(|writer, _| writers.contains(writer));
    high
}

/// The highest number of each of `writers` behind the own ref of `machine`. Takes no lock.
pub fn local_high(
    driver: &GitDriver,
    repo: &RepoHandle,
    machine: &str,
    remote: &str,
    writers: &[String],
) -> Result<Positions, Error> {
    let (_, Some(tip)) = base(driver, repo, machine, remote)? else {
        return Ok(Positions::new());
    };
    let high = high_behind(driver, repo, &tip, machine, remote, Some(writers))?;
    Ok(only(high, writers))
}

/// The events of a writer from a number on, as the database holds them.
pub type EventsFrom<'a> = dyn Fn(&str, u64) -> Result<Vec<Envelope>, Error> + 'a;

/// The clone whose events are closed, and where.
pub struct Closing<'a> {
    pub driver: &'a GitDriver,
    pub repo: &'a RepoHandle,
    pub machine: &'a str,
    pub clone_id: &'a str,
    pub remote: &'a str,
    pub date: DateSeconds,
}

impl Closing<'_> {
    /// Commits what `events_from` holds of each writer above what the own ref has. `opportunistic` gives up at once,
    /// with `None`, when the publication lock is held.
    pub fn close(
        &self,
        writers: &[String],
        events_from: &EventsFrom<'_>,
        opportunistic: bool,
    ) -> Result<Option<Closed>, Error> {
        let lock = publication_lock(self.repo.common_dir());
        if let Some(dir) = lock.path.parent() {
            private_directory(dir)?;
        }
        let wait = if opportunistic {
            Wait::Try
        } else {
            Wait::Ms(LOCK_WAIT_MS)
        };
        let mut handle = match acquire(&lock, Mode::Ex, wait, 2000) {
            Acquire::Acquired(handle) => handle,
            _ if opportunistic => return Ok(None),
            other => {
                return Err(Error::new(
                    ErrorCode::StoreLockTimeout,
                    format!("publication lock not acquired: {other:?}"),
                ))
            }
        };
        let reference =
            RefName::parse(&crate::local_ref(self.machine)).map_err(|e| invalid(e.to_string()))?;
        let authority = HolderAuthority::new(
            self.repo,
            &mut handle,
            &lock.path,
            FAMILIES,
            reference.clone(),
            self.clone_id,
        )
        .map_err(git_error)?;
        let port = PublicationPort::new(self.driver, authority);
        port.recover_publications(self.repo).map_err(git_error)?;
        let mut round = 0;
        loop {
            round += 1;
            let (local, mut tip) = base(&port, self.repo, self.machine, self.remote)?;
            let all = match &tip {
                Some(tip) => high_behind(&port, self.repo, tip, self.machine, self.remote, None)?,
                None => Positions::new(),
            };
            // Kept for the tip read, not for what is committed below: the next look reads those few commits itself.
            if let Some(tip) = &tip {
                checkpoint::keep_own(self.repo.common_dir(), self.machine, tip.as_str(), &all);
            }
            let mut done = Closed {
                high: only(all, writers),
                ..Closed::default()
            };
            let mut runs = BTreeMap::new();
            for writer in writers {
                let from = done.high.get(writer).copied().unwrap_or(0) + 1;
                let events = events_from(writer, from)?;
                if !events.is_empty() {
                    runs.insert(writer, events);
                }
            }
            for (writer, events) in runs {
                let (made, commits) = self.commit(&port, &events, tip)?;
                tip = Some(made);
                done.commits += commits;
                done.last_seq = events.last().map_or(0, |e| e.seq);
                done.high.insert(writer.clone(), done.last_seq);
            }
            if done.commits == 0 {
                return Ok(Some(done));
            }
            let tip = tip.ok_or_else(|| invalid("nothing to commit"))?;
            let expected = local.map_or(ExpectedTip::Absent, ExpectedTip::Oid);
            let id = operation_id();
            let moved = port.compare_and_swap(
                self.repo,
                &reference,
                &expected,
                &ExpectedTip::Oid(tip),
                &id,
            );
            match moved {
                Ok(_) => {
                    port.release_pin_and_compact(self.repo, &id)
                        .map_err(git_error)?;
                    return Ok(Some(done));
                }
                Err(e) if e.code == ResultCode::Stale && round < ROUNDS => {
                    port.release_pin_and_compact(self.repo, &id)
                        .map_err(git_error)?;
                }
                Err(e) => return Err(git_error(e)),
            }
        }
    }

    /// A run split so that no commit is larger than a reader accepts.
    fn chunks<'e>(&self, events: &'e [Envelope]) -> Result<Vec<&'e [Envelope]>, Error> {
        let mut chunks = Vec::new();
        let (mut start, mut bytes) = (0, 0);
        for (index, event) in events.iter().enumerate() {
            bytes += event.canonical_line()?.len();
            if bytes >= crate::COMMIT_BYTES || index + 1 == events.len() {
                chunks.push(&events[start..=index]);
                start = index + 1;
                bytes = 0;
            }
        }
        Ok(chunks)
    }

    fn commit(
        &self,
        port: &dyn Publication,
        events: &[Envelope],
        mut parent: Option<Oid>,
    ) -> Result<(Oid, usize), Error> {
        let chunks = self.chunks(events)?;
        for chunk in &chunks {
            parent = Some(commit::seal(
                port,
                self.repo,
                self.machine,
                chunk,
                parent,
                self.date,
            )?);
        }
        Ok((
            parent.ok_or_else(|| invalid("nothing to commit"))?,
            chunks.len(),
        ))
    }
}

/// Every direct ref under `prefix`, by name.
pub fn tips(
    driver: &GitDriver,
    repo: &RepoHandle,
    prefix: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let prefix = RefPrefix::parse(prefix).map_err(|e| invalid(e.to_string()))?;
    Ok(list_refs(driver, repo, &[prefix])?
        .into_iter()
        .filter_map(|entry| match entry.value {
            RefValue::Direct(oid) => Some((entry.name.as_str().into(), oid.as_str().into())),
            _ => None,
        })
        .collect())
}

fn oid(repo: &RepoHandle, text: &str) -> Result<Oid, Error> {
    Oid::parse(text, repo.object_format()).map_err(|e| invalid(e.to_string()))
}

/// Whether `ancestor` is `tip` or behind it.
pub fn descends(
    driver: &GitDriver,
    repo: &RepoHandle,
    tip: &str,
    ancestor: &str,
) -> Result<bool, Error> {
    crate::walk::descends(driver, repo, &oid(repo, tip)?, &oid(repo, ancestor)?)
}

/// How many commits only `own` has, and how many only `mirror` has.
pub fn ahead_behind(
    driver: &GitDriver,
    repo: &RepoHandle,
    own: Option<&str>,
    mirror: Option<&str>,
) -> Result<(usize, usize), Error> {
    if own == mirror {
        return Ok((0, 0));
    }
    // A walk's stops prune only their parents, which is not an ancestry exclusion: both sides are walked whole.
    let reachable = |tip: Option<&str>| -> Result<BTreeSet<String>, Error> {
        let mut commits = BTreeSet::new();
        let Some(tip) = tip else {
            return Ok(commits);
        };
        let tips = [oid(repo, tip)?];
        let mut cursor = None;
        loop {
            let page = driver
                .walk_commits(
                    repo,
                    &tips,
                    &[],
                    cursor,
                    WalkBounds {
                        max_commits: 256,
                        max_bytes: 4 * 1024 * 1024,
                    },
                )
                .map_err(git_error)?;
            commits.extend(page.commits.into_iter().map(|c| c.oid.as_str().to_owned()));
            if page.complete {
                return Ok(commits);
            }
            cursor = Some(
                page.next_cursor
                    .ok_or_else(|| invalid("ancestry continuation missing"))?,
            );
        }
    };
    let own = reachable(own)?;
    let mirror = reachable(mirror)?;
    Ok((
        own.difference(&mirror).count(),
        mirror.difference(&own).count(),
    ))
}

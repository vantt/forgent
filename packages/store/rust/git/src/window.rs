//! The window place on git: one ref per ledger, end day and machine, `refs/fgos/window/<name>`, mirrored under
//! `refs/fgos/remotes/<remote>/window/`. A ref is one line of commits: its first commit, without a parent, holds a
//! snapshot (`snapshot.json`); the others are further snapshots or `seal` commits of one writer's unbroken run.
//!
//! A git ledger never names these refs, and no journal record of a finished write of them is kept: a release that does
//! not know the family meets none.
use crate::{
    commit, git_error, list_refs, lost_the_ref, operation_id, record, refspec, walk, with_port,
    DateSeconds, COMMIT_BYTES, FAMILIES, ROUNDS,
};
use fgos_git::{
    wal, ExpectedTip, GitDriver, Oid, PathValue, Publication, PublicationPort, PushOutcome,
    RefFamily, RefName, RefPrefix, RefValue, Remote, RemoteGrant, RepoHandle, ResultCode,
};
use fgos_store_core::{
    envelope::{line, Envelope},
    error::{invalid, Error, ErrorCode},
    floor::Floor,
    ledger::{stream_key, LedgerId},
    ports::window::{Listing, Unusable, WindowContent, WindowName, WindowPlace, WindowRef},
};
use std::collections::{BTreeMap, BTreeSet};

/// The refs of window ledgers: one segment each, below this prefix.
pub const WINDOW_REF_PREFIX: &str = "refs/fgos/window/";

/// The largest snapshot a ref can hold: what one read of a file of a commit is bounded to.
pub const SNAPSHOT_BYTES: usize = 32 * 1024 * 1024;

/// Mirrors are only deleted through this table; the Remote port installs them.
const MIRROR_FAMILIES: &[RefFamily] = &[RefFamily {
    local_delete: true,
    ..RefFamily::local("refs/fgos/remotes/", "event-seal")
}];

/// The window refs of one clone on one remote.
pub struct GitWindows {
    driver: GitDriver,
    repo: RepoHandle,
    machine: String,
    remote: String,
    date: DateSeconds,
}

fn reference_name(name: &str) -> Result<RefName, Error> {
    RefName::parse(name).map_err(|e| invalid(e.to_string()))
}

fn family() -> &'static RefFamily {
    FAMILIES
        .iter()
        .find(|family| family.prefix == WINDOW_REF_PREFIX)
        .expect("the window family is declared")
}

fn unusable(name: &str, code: ErrorCode, detail: &str) -> Unusable {
    Unusable {
        reference: format!("{WINDOW_REF_PREFIX}{name}"),
        code,
        detail: detail.into(),
    }
}

/// Reads what the journal asks about while it compacts the record of a finished transfer.
struct JournalReader<'a> {
    driver: &'a GitDriver,
    repo: &'a RepoHandle,
}

impl wal::RecoveryReader for JournalReader<'_> {
    fn read_ref(&self, reference: &str) -> wal::WalResult<wal::ObservedRef> {
        let failed = |_| wal::WalError::RecoveryRequired;
        let prefix = RefPrefix::parse(reference).map_err(|_| wal::WalError::RecoveryRequired)?;
        let found = list_refs(self.driver, self.repo, &[prefix]).map_err(failed)?;
        Ok(
            match found.into_iter().find(|e| e.name.as_str() == reference) {
                Some(entry) => match entry.value {
                    RefValue::Direct(oid) => {
                        wal::ObservedRef::Direct(wal::Tip::Oid(oid.as_str().into()))
                    }
                    RefValue::Absent => wal::ObservedRef::Direct(wal::Tip::Absent),
                    RefValue::Symbolic(_) => wal::ObservedRef::Symbolic,
                },
                None => wal::ObservedRef::Direct(wal::Tip::Absent),
            },
        )
    }

    fn candidate_intact(&self, _: &wal::Intent) -> wal::WalResult<bool> {
        // Only an unfinished publication asks, and none is compacted here.
        Err(wal::WalError::RecoveryRequired)
    }
}

/// Why one round of an append stopped.
enum Stopped {
    /// Another writer moved the ref first: look again and retry.
    Raced(Error),
    Failed(Error),
}
impl From<Error> for Stopped {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

impl GitWindows {
    /// `machine` names the refs this place appends to. Contacts nobody.
    pub fn open(
        driver: GitDriver,
        repo: RepoHandle,
        machine: &str,
        remote: &str,
        date: DateSeconds,
    ) -> Result<Self, Error> {
        if !record::valid_machine_id(machine) {
            return Err(Error::new(ErrorCode::StoreMachineId, "invalid machine id"));
        }
        Ok(Self {
            driver: driver.with_ref_families(FAMILIES),
            repo,
            machine: machine.into(),
            remote: remote.into(),
            date,
        })
    }

    fn mirror_prefix(&self) -> String {
        format!("refs/fgos/remotes/{}/window/", self.remote)
    }

    fn grant(&self) -> Result<RemoteGrant, Error> {
        Ok(RemoteGrant {
            name: self.remote.clone(),
            pinned_url: refspec::pinned_url(&self.driver, &self.repo, &self.remote)?,
        })
    }

    fn port<T, E: From<Error>>(
        &self,
        families: &'static [RefFamily],
        reference: RefName,
        work: impl FnOnce(&PublicationPort<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        // Not the writer of the fetches, so that a fetch a killed process left is settled for a mirror's deletion.
        let writer = format!("window-{}", self.machine);
        with_port(
            &self.driver,
            &self.repo,
            &self.remote,
            families,
            reference,
            &writer,
            work,
        )
    }

    /// What the refs under `prefix` hold, by the name below it.
    fn below(&self, prefix: &str) -> Result<BTreeMap<String, RefValue>, Error> {
        let listed = list_refs(
            &self.driver,
            &self.repo,
            &[RefPrefix::parse(prefix).map_err(|e| invalid(e.to_string()))?],
        )?;
        Ok(listed
            .into_iter()
            .filter_map(|e| {
                let name = e.name.as_str().strip_prefix(prefix)?.to_owned();
                Some((name, e.value))
            })
            .collect())
    }

    /// The window refs the far side holds, by name, with their tips.
    fn far(&self) -> Result<BTreeMap<String, Oid>, Error> {
        let listed = self
            .driver
            .list_remote_families(&self.repo, vec![], &self.grant()?, &[family()])
            .map_err(git_error)?;
        Ok(listed
            .into_iter()
            .filter_map(|r| {
                let name = r.name.as_str().strip_prefix(WINDOW_REF_PREFIX)?.to_owned();
                Some((name, r.oid))
            })
            .collect())
    }

    /// Brings the mirrors to the far side's tips, and returns its listing.
    fn mirror_far(&self) -> Result<BTreeMap<String, Oid>, Error> {
        let mut failed = None;
        for _ in 0..ROUNDS {
            let far = self.far()?;
            let holds_all = |mirrors: BTreeMap<String, RefValue>| {
                far.iter()
                    .all(|(name, tip)| mirrors.get(name) == Some(&RefValue::Direct(tip.clone())))
            };
            if holds_all(self.below(&self.mirror_prefix())?) {
                return Ok(far);
            }
            // A ref can go or move between the listing and the fetch: then both are done again.
            let fetched = self.driver.fetch_family(
                &self.repo,
                &self.grant()?,
                family(),
                &format!("window-fetch-{}", self.machine),
                &operation_id(),
            );
            match fetched {
                Ok(true) if holds_all(self.below(&self.mirror_prefix())?) => return Ok(far),
                Ok(_) => failed = None,
                Err(error) => failed = Some(git_error(error)),
            }
        }
        Err(failed.unwrap_or_else(|| {
            Error::new(ErrorCode::StoreIo, "the window refs did not stand still")
        }))
    }

    /// Deletes a local ref or a mirror at whatever it holds.
    fn drop_ref(&self, families: &'static [RefFamily], name: &str) -> Result<(), Error> {
        let reference = reference_name(name)?;
        let repo = &self.repo;
        self.port(families, reference.clone(), |port| {
            let held = port.read_ref(repo, &reference).map_err(git_error)?;
            let RefValue::Direct(oid) = held else {
                return Ok(());
            };
            let id = operation_id();
            let moved = port.compare_and_swap(
                repo,
                &reference,
                &ExpectedTip::Oid(oid),
                &ExpectedTip::Absent,
                &id,
            );
            // The pin of a finished deletion would keep the objects alive.
            port.release_pin_and_compact(repo, &id).map_err(git_error)?;
            moved.map(|_| ()).map_err(git_error)
        })
    }

    /// Closes and compacts the journal records of window refs and their mirrors, what a killed process left among
    /// them. Best effort: a record that cannot be finished now stays, and the next call looks again.
    fn tidy(&self) {
        let mirrors = self.mirror_prefix();
        let ours = |name: &str| name.starts_with(WINDOW_REF_PREFIX) || name.starts_with(&mirrors);
        if !self.repo.common_dir().join("fgos/git/operations").is_dir() {
            return;
        }
        let Ok(journal) = wal::Wal::open(&self.repo) else {
            return;
        };
        let Ok(chains) = journal.retained(100_000) else {
            return;
        };
        // A publication's own records are compacted under its authority only.
        let references: BTreeSet<&str> = chains
            .iter()
            .filter_map(|chain| chain.intent().resource_set.first())
            .map(String::as_str)
            .filter(|name| ours(name))
            .collect();
        for name in references {
            let Ok(reference) = reference_name(name) else {
                continue;
            };
            let families = if name.starts_with(WINDOW_REF_PREFIX) {
                FAMILIES
            } else {
                MIRROR_FAMILIES
            };
            let _ = self.port(families, reference, |port| {
                for chain in journal
                    .retained(100_000)
                    .map_err(|e| invalid(e.to_string()))?
                {
                    if chain.intent().resource_set.first().map(String::as_str) == Some(name)
                        && chain.outcome().is_some()
                    {
                        let _ =
                            port.release_pin_and_compact(&self.repo, &chain.last().operation_id);
                    }
                }
                Ok::<_, Error>(())
            });
        }
        let reader = JournalReader {
            driver: &self.driver,
            repo: &self.repo,
        };
        let _ = journal.compact_finished(
            &reader,
            &|chain| !chain.intent().resource_set.iter().any(|name| ours(name)),
            &wal::PassBound::UNBOUNDED,
        );
    }

    /// The content behind `tip`, a commit held here, of the ref `name`.
    fn content(&self, name: &WindowName, tip: &Oid) -> Result<WindowContent, Error> {
        let ledger = format!("project:{}", name.slug);
        let mut commits = Vec::new();
        walk::new_commits(&self.driver, &self.repo, tip, &[], &|_| false, |group| {
            for commit in group {
                if commit.parents.len() > 1 {
                    return Err(invalid("a window ref is one line of commits"));
                }
                commits.push((commit.oid.clone(), commit.parents.is_empty()));
            }
            Ok(true)
        })?;
        // The walk lists the newest first.
        commits.reverse();
        let reads: Vec<_> = commits
            .iter()
            .map(|(oid, _)| {
                let paths = ["snapshot.json", "seal.json", "events.jsonl"];
                (oid.clone(), paths.map(|p| p.as_bytes().to_vec()).to_vec())
            })
            .collect();
        let answers =
            fgos_git::Inspect::read_paths_at_many(&self.driver, &self.repo, &reads, SNAPSHOT_BYTES)
                .map_err(git_error)?;
        if answers.len() != commits.len() {
            return Err(invalid("path observations do not match the commits read"));
        }
        let mut content = WindowContent {
            snapshots: Vec::new(),
            events: Vec::new(),
        };
        for ((_, first), answer) in commits.iter().zip(answers) {
            let mut files = answer.into_iter().map(|p| match p.value {
                PathValue::Blob(bytes) => Ok(Some(bytes)),
                PathValue::Error(e) => Err(git_error(e)),
                _ => Ok(None),
            });
            let mut next = || files.next().unwrap_or(Ok(None));
            let (snapshot, seal, events) = (next()?, next()?, next()?);
            if let Some(bytes) = snapshot {
                let floor: Floor = serde_json::from_slice(&bytes)
                    .map_err(|e| invalid(format!("unreadable snapshot: {e}")))?;
                if floor.ledger.as_str() != ledger {
                    return Err(invalid("the snapshot is of another ledger"));
                }
                content.snapshots.push(floor);
                continue;
            }
            if *first {
                return Err(Error::new(
                    ErrorCode::StoreGap,
                    "the ref does not start with a snapshot",
                ));
            }
            let (Some(seal), Some(events)) = (seal, events) else {
                return Err(Error::new(ErrorCode::StoreGap, "sealed file missing"));
            };
            let record::Seal::Seal {
                machine_id,
                origin,
                stream,
                first_seq,
                last_seq,
                count,
                sha256,
                ..
            } = record::Seal::parse(&seal)?
            else {
                return Err(invalid("not a seal commit"));
            };
            if machine_id != name.machine || stream != ledger {
                return Err(Error::new(
                    ErrorCode::StoreRefTampered,
                    "the commit is of another machine or ledger than the ref",
                ));
            }
            content.events.extend(walk::segment(
                &events,
                &sha256,
                &origin,
                &stream,
                (first_seq, last_seq),
                count,
            )?);
        }
        Ok(content)
    }

    /// One try to put `snapshot` and `runs` on the ref, on top of what `far` the far side holds of it.
    fn publish(
        &self,
        name: &WindowName,
        far: Option<&Oid>,
        snapshot: Option<(&[u8], u64)>,
        runs: &[&[Envelope]],
    ) -> Result<Oid, Stopped> {
        let reference = reference_name(&format!("{WINDOW_REF_PREFIX}{name}"))?;
        let repo = &self.repo;
        self.port(FAMILIES, reference.clone(), |port| {
            let local = match port.read_ref(repo, &reference).map_err(git_error)? {
                RefValue::Absent => None,
                RefValue::Direct(oid) => Some(oid),
                RefValue::Symbolic(_) => {
                    return Err(Error::new(ErrorCode::StoreRefMoved, "symbolic window ref").into())
                }
            };
            // Commits a failed push left on the local ref are left behind: their content is given again.
            let mut tip = far.cloned();
            if let Some((bytes, step)) = snapshot {
                tip = Some(commit::snapshot(port, repo, &name.slug, bytes, step, tip)?);
            }
            for run in runs {
                tip = Some(commit::seal(
                    port,
                    repo,
                    &self.machine,
                    run,
                    tip,
                    self.date,
                )?);
            }
            let tip = tip.ok_or_else(|| invalid("nothing to publish"))?;
            if local.as_ref() != Some(&tip) {
                let id = operation_id();
                let expected = local.map_or(ExpectedTip::Absent, ExpectedTip::Oid);
                let moved = port.compare_and_swap(
                    repo,
                    &reference,
                    &expected,
                    &ExpectedTip::Oid(tip.clone()),
                    &id,
                );
                match moved {
                    Ok(_) => {
                        port.release_pin_and_compact(repo, &id).map_err(git_error)?;
                    }
                    Err(e) if e.code == ResultCode::Stale => {
                        port.release_pin_and_compact(repo, &id).map_err(git_error)?;
                        return Err(Stopped::Raced(git_error(e)));
                    }
                    Err(e) => return Err(git_error(e).into()),
                }
            }
            let pushed = port
                .push_refs(
                    repo,
                    &self.remote,
                    &[(reference.clone(), reference.clone())],
                )
                .map_err(git_error)?;
            let raced = |detail: &str| {
                Stopped::Raced(Error::new(
                    ErrorCode::StorePushRejectedNonFastForward,
                    format!("another writer pushed this ref first; never forced: {detail}"),
                ))
            };
            match pushed.refs.first().map(|r| &r.1) {
                Some(PushOutcome::Accepted) => Ok(tip),
                Some(PushOutcome::RejectedOther { reason }) if lost_the_ref(reason) => {
                    Err(raced(reason))
                }
                Some(PushOutcome::RejectedNonFastForward { .. }) => Err(raced("")),
                other => Err(Error::new(
                    ErrorCode::StoreIo,
                    format!("push not acknowledged: {other:?}"),
                )
                .into()),
            }
        })
    }

    /// Removes this machine's local refs of `name`'s ledger for earlier end days: they are never pushed again.
    fn drop_earlier(&self, name: &WindowName) -> Result<(), Error> {
        for local in self.below(WINDOW_REF_PREFIX)?.into_keys() {
            let earlier = WindowName::parse(&local).is_some_and(|other| {
                other.slug == name.slug
                    && other.machine == name.machine
                    && other.end_day < name.end_day
            });
            if earlier {
                self.drop_ref(FAMILIES, &format!("{WINDOW_REF_PREFIX}{local}"))?;
            }
        }
        Ok(())
    }

    /// Forgets a ref that is gone from the far side: its mirror, and the local ref.
    fn forget(&self, name: &str) -> Result<(), Error> {
        // The local ref first: a mirror left behind still tells the next look what has to go.
        self.drop_ref(FAMILIES, &format!("{WINDOW_REF_PREFIX}{name}"))?;
        self.drop_ref(MIRROR_FAMILIES, &format!("{}{name}", self.mirror_prefix()))
    }
}

/// The unbroken runs of one writer, in the order given, none longer than one commit may hold.
fn runs<'e>(ledger: &LedgerId, events: &'e [Envelope]) -> Result<Vec<&'e [Envelope]>, Error> {
    let mut runs = Vec::new();
    let (mut start, mut bytes) = (0, 0);
    for (index, event) in events.iter().enumerate() {
        if event.stream != ledger.as_str() {
            return Err(invalid("an event of another ledger"));
        }
        bytes += event.canonical_line()?.len();
        let follows = events.get(index + 1).is_some_and(|next| {
            stream_key(next) == stream_key(event) && Some(next.seq) == event.seq.checked_add(1)
        });
        if !follows || bytes >= COMMIT_BYTES {
            runs.push(&events[start..=index]);
            start = index + 1;
            bytes = 0;
        }
    }
    Ok(runs)
}

impl WindowPlace for GitWindows {
    fn machine(&self) -> &str {
        &self.machine
    }

    fn refresh(&mut self, ledger: &LedgerId) -> Result<Listing, Error> {
        // A finished record would stand in the way of a mirror's deletion.
        self.tidy();
        let far = self.mirror_far()?;
        self.tidy();
        for name in self.below(&self.mirror_prefix())?.into_keys() {
            if !far.contains_key(&name) {
                self.forget(&name)?;
            }
        }
        self.tidy();
        self.mirrored(ledger)
    }

    fn mirrored(&self, ledger: &LedgerId) -> Result<Listing, Error> {
        let slug = WindowName::new(ledger, 0, &self.machine)?.slug;
        let mut listing = Listing::default();
        for (name, value) in self.below(&self.mirror_prefix())? {
            let Some(parsed) = WindowName::parse(&name) else {
                listing.refused.push(unusable(
                    &name,
                    ErrorCode::StoreRefTampered,
                    "not a window ref name",
                ));
                continue;
            };
            if parsed.slug != slug {
                continue;
            }
            match value {
                RefValue::Direct(tip) if record::valid_machine_id(&parsed.machine) => {
                    listing.refs.push(WindowRef {
                        name: parsed,
                        tip: tip.as_str().into(),
                    })
                }
                _ => listing.refused.push(unusable(
                    &name,
                    ErrorCode::StoreRefTampered,
                    "symbolic, or names no machine",
                )),
            }
        }
        listing.refs.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(listing)
    }

    fn read(&self, reference: &WindowRef) -> Result<WindowContent, Error> {
        let tip = Oid::parse(&reference.tip, self.repo.object_format())
            .map_err(|e| invalid(e.to_string()))?;
        self.content(&reference.name, &tip)
    }

    fn append(
        &mut self,
        ledger: &LedgerId,
        end_day: u64,
        snapshot: Option<&Floor>,
        events: &[Envelope],
    ) -> Result<WindowRef, Error> {
        let name = WindowName::new(ledger, end_day, &self.machine)?;
        let snapshot = match snapshot {
            Some(floor) => {
                if floor.ledger != *ledger {
                    return Err(invalid("the snapshot is of another ledger"));
                }
                let bytes = line(floor)?;
                if bytes.len() > SNAPSHOT_BYTES {
                    return Err(invalid(format!(
                        "the snapshot of {ledger} is {} bytes, over the {SNAPSHOT_BYTES} a window ref can hold",
                        bytes.len()
                    )));
                }
                Some((bytes, floor.step / 1000))
            }
            None => None,
        };
        let runs = runs(ledger, events)?;
        let mut round = 0;
        let tip = loop {
            self.refresh(ledger)?;
            let far = match self.below(&self.mirror_prefix())?.remove(&name.to_string()) {
                Some(RefValue::Direct(tip)) => Some(tip),
                Some(_) => return Err(invalid("symbolic window mirror")),
                None => None,
            };
            match &far {
                // Appending to a ref nobody can read would publish nothing.
                Some(far) => {
                    self.content(&name, far)?;
                    if snapshot.is_none() && runs.is_empty() {
                        break far.clone();
                    }
                }
                None if snapshot.is_none() => {
                    return Err(invalid(format!(
                        "the window ref {name} does not exist and no snapshot was given to start it"
                    )))
                }
                None => (),
            }
            let snapshot = snapshot.as_ref().map(|(b, step)| (b.as_slice(), *step));
            match self.publish(&name, far.as_ref(), snapshot, &runs) {
                Ok(tip) => break tip,
                Err(Stopped::Raced(error)) => {
                    round += 1;
                    if round == ROUNDS {
                        return Err(error);
                    }
                }
                Err(Stopped::Failed(error)) => return Err(error),
            }
        };
        // All of it is on the far side now: what follows only tidies, and the next look repeats it.
        let _ = self.drop_earlier(&name);
        let _ = self.refresh(ledger);
        Ok(WindowRef {
            name,
            tip: tip.as_str().into(),
        })
    }

    fn delete(&mut self, reference: &WindowRef) -> Result<bool, Error> {
        let name = reference.name.to_string();
        let full = reference_name(&format!("{WINDOW_REF_PREFIX}{name}"))?;
        let expected = Oid::parse(&reference.tip, self.repo.object_format())
            .map_err(|e| invalid(e.to_string()))?;
        let deleted = self.driver.delete_leased_ref(
            &self.repo,
            vec![],
            &self.grant()?,
            &full,
            &expected,
            &format!("window-{}", self.machine),
            &operation_id(),
        );
        if !matches!(&deleted, Ok(receipt) if matches!(receipt.remote, Remote::Acknowledged)) {
            // A refused lease and a ref that another deleter took read alike: the listing tells them apart.
            match self.far()?.get(&name) {
                None => (),
                Some(tip) if *tip != expected => return Ok(false),
                Some(_) => {
                    return Err(match deleted {
                        Err(error) => git_error(error),
                        Ok(receipt) => Error::new(
                            ErrorCode::StoreIo,
                            format!("deletion not acknowledged: {:?}", receipt.remote),
                        ),
                    })
                }
            }
        }
        self.tidy();
        self.forget(&name)?;
        self.tidy();
        Ok(true)
    }
}

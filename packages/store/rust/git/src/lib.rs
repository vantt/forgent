//! The durable port of the store on git: each machine writes one ref, `refs/fgos/events/<machine-id>`, and the far
//! side is a remote that holds those refs. What the place holds is what the mirrors of that remote's refs say.
//!
//! No call here takes the store's lock. The only lock is the one git's publication port asks for as the right to
//! move a ref (see [`publication_lock`]).
mod chain;
mod checkpoint;
mod commit;
pub mod legacy;
mod local;
pub mod open_log;
mod record;
mod refs;
pub mod refspec;
mod walk;
mod window;

use chain::Chain;
use fgos_git::{
    ExpectedTip, GitDriver, HolderAuthority, Inspect, Oid, OperationError, PathValue, Publication,
    PublicationPort, PushOutcome, RefFamily, RefName, RefPrefix, RefValue, RemoteGrant, RepoHandle,
    ResultCode,
};
use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    ids::valid_store_id,
    ledger::stream_key,
    lost::WRITER_LOST,
    order::{Position, Positions},
    ports::durable::{Batch, DurablePlace, Refusal, Taken},
    sync::{closing::Closings, reading::order_above},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use walk::{Events, Walked};

pub use local::{ahead_behind, descends, local_high, publication_busy, tips, Closed, Closing};
pub use record::Seal;
pub use refs::{local_events, local_ref, local_tip, Advance, EventRefs, SkippedRef};
pub use window::{GitWindows, SNAPSHOT_BYTES, WINDOW_REF_PREFIX};

/// The refs this adapter writes: one per machine below this prefix.
pub const EVENT_REF_PREFIX: &str = "refs/fgos/events/";

/// The ref families a fetch and a push of this adapter touch, each published holding the lock of
/// [`publication_lock`].
pub const FAMILIES: &[RefFamily] = &[
    RefFamily {
        published: true,
        ..RefFamily::local(EVENT_REF_PREFIX, PUBLICATION_LOCK)
    },
    RefFamily {
        published: true,
        ..RefFamily::local("refs/fgos/legacy", PUBLICATION_LOCK)
    },
    RefFamily {
        published: true,
        remote: true,
        local_delete: true,
        remote_delete: true,
        ..RefFamily::local(window::WINDOW_REF_PREFIX, PUBLICATION_LOCK)
    },
];
const PUBLICATION_LOCK: &str = "event-seal";

/// Reads the Unix seconds of an event date (`2026-01-02T03:04:05.000Z`), `None` before 1970. The program that opens
/// the place hands it in: civil date arithmetic belongs to the identity component, which this crate does not depend on.
/// It dates the commits, so it must be exact for the ids to match what was written before.
pub type DateSeconds = fn(&str) -> Option<u64>;

/// The lock git's publication port accepts as the right to move an event ref, and where it lives under the
/// repository's common directory. The one place that knows either.
pub fn publication_lock(common_dir: &Path) -> Resource {
    Resource::new(
        PUBLICATION_LOCK,
        common_dir.join("fgos/events/locks/event-seal.lock"),
    )
}

/// How long a call waits for another holder of the publication lock, which may be on the network.
const LOCK_WAIT_MS: u64 = 180_000;
/// Rounds of a push that another writer of the same ref beat.
const ROUNDS: usize = 3;
/// Bytes of event lines above which a run is split over several commits, well under what a reader accepts.
const COMMIT_BYTES: usize = 8 * 1024 * 1024;

pub(crate) fn git_error(e: OperationError) -> Error {
    let mut detail = format!("Git: {}", e.cause);
    if let Some(code) = e.exit_code {
        detail.push_str(&format!(" (exit {code})"));
    }
    if let Some(signal) = e.signal {
        detail.push_str(&format!(" (signal {signal})"));
    }
    let stderr = String::from_utf8_lossy(&e.stderr);
    if !stderr.trim().is_empty() {
        detail.push_str(&format!(": {}", stderr.trim()));
    }
    let code = if e.cause == "repository-config-changed-during-read" {
        ErrorCode::StoreConfigRaced
    } else {
        ErrorCode::StoreIo
    };
    Error::new(code, detail)
}

/// Every ref under `prefixes`: an incomplete page is never an answer.
pub(crate) fn list_refs(
    port: &dyn Inspect,
    repo: &RepoHandle,
    prefixes: &[RefPrefix],
) -> Result<Vec<fgos_git::RefEntry>, Error> {
    let mut cursor = None;
    let mut out = Vec::new();
    loop {
        let page = port
            .list_refs(repo, prefixes, cursor, 256)
            .map_err(git_error)?;
        out.extend(page.entries);
        if page.complete {
            return Ok(out);
        }
        cursor = Some(
            page.next_cursor
                .ok_or_else(|| invalid("missing ref continuation"))?,
        );
    }
}

fn operation_id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "es-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

/// One verified copy of a machine's ref on the far side.
struct Mirror {
    tip: Oid,
    chain: Chain,
    /// Taken from the checkpoint and not yet looked at against the ref.
    restored: bool,
}

/// The events of one seal commit, shared by those who ask for one of them.
type Bodies = RefCell<HashMap<String, Rc<Vec<Envelope>>>>;

/// Whether the remote refused the line because it could not take the ref from another writer at that moment: how a
/// push that loses to a concurrent one reads when both are atomic.
fn lost_the_ref(reason: &str) -> bool {
    reason.contains("[remote rejected]")
        && [
            "atomic transaction failed",
            "failed to lock",
            "cannot lock ref",
            "failed to update ref",
            "incorrect old value provided",
            "reference already exists",
        ]
        .iter()
        .any(|why| reason.contains(why))
}

/// Why publishing a run stopped.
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

/// Runs `work` holding the publication lock, with a port bound to `reference` of `families` and to `remote`, after
/// what `writer` left unfinished on it was closed.
fn with_port<T, E: From<Error>>(
    driver: &GitDriver,
    repo: &RepoHandle,
    remote: &str,
    families: &'static [RefFamily],
    reference: RefName,
    writer: &str,
    work: impl FnOnce(&PublicationPort<'_>) -> Result<T, E>,
) -> Result<T, E> {
    let grant = RemoteGrant {
        name: remote.to_owned(),
        pinned_url: refspec::pinned_url(driver, repo, remote)?,
    };
    let lock = publication_lock(repo.common_dir());
    let path: PathBuf = lock.path.clone();
    if let Some(dir) = path.parent() {
        private_directory(dir)?;
    }
    let mut handle = match acquire(&lock, Mode::Ex, Wait::Ms(LOCK_WAIT_MS), 2000) {
        Acquire::Acquired(handle) => handle,
        other => {
            return Err(Error::new(
                ErrorCode::StoreLockTimeout,
                format!("publication lock not acquired: {other:?}"),
            )
            .into())
        }
    };
    let authority = HolderAuthority::new(repo, &mut handle, &path, families, reference, writer)
        .map_err(git_error)?;
    let port = PublicationPort::new(driver, authority).with_remote(grant);
    port.recover_own_transfers(repo).map_err(git_error)?;
    port.recover_publications(repo).map_err(git_error)?;
    work(&port)
}

/// The durable place of one clone on one remote.
pub struct GitPlace {
    driver: GitDriver,
    repo: RepoHandle,
    machine: String,
    clone_id: String,
    remote: String,
    date: DateSeconds,
    /// By machine id.
    mirrors: BTreeMap<String, Mirror>,
    /// The events of the commits read so far, by commit id. Only what was asked for is here.
    bodies: Bodies,
    /// The mirrors changed since the checkpoint was kept.
    dirty: bool,
    /// The own writers whose events stay off the far side for now.
    held_back: BTreeSet<String>,
    /// The machine of another clone, by clone id, for one whose events no mirror holds yet.
    owners: BTreeMap<String, String>,
    /// The machines whose ref the last look could not use.
    unusable: BTreeMap<String, Vec<Refusal>>,
}

impl GitPlace {
    /// `machine` names this machine's ref; `clone_id` is the writer id of this clone's own events. Contacts nobody:
    /// what is held is read from the mirrors the last fetch left.
    pub fn open(
        driver: GitDriver,
        repo: RepoHandle,
        machine: &str,
        clone_id: &str,
        remote: &str,
        date: DateSeconds,
    ) -> Result<Self, Error> {
        if !record::valid_machine_id(machine) {
            return Err(Error::new(ErrorCode::StoreMachineId, "invalid machine id"));
        }
        if !valid_store_id(clone_id) {
            return Err(invalid("invalid clone id"));
        }
        let mut place = Self {
            driver,
            repo,
            machine: machine.into(),
            clone_id: clone_id.into(),
            remote: remote.into(),
            date,
            mirrors: BTreeMap::new(),
            bodies: Bodies::default(),
            dirty: false,
            held_back: BTreeSet::new(),
            owners: BTreeMap::new(),
            unusable: BTreeMap::new(),
        };
        place.restore();
        let restored = !place.mirrors.is_empty();
        // Which of two refs that disagree is refused is decided by the order they are listed in, so that every clone
        // with these refs answers alike. A checkpoint puts what it holds first, so then all is read again.
        if place.load()? && restored {
            place.mirrors.clear();
            place.dirty = true;
            place.load()?;
        }
        Ok(place)
    }

    fn reference(machine: &str) -> Result<RefName, Error> {
        RefName::parse(&format!("{EVENT_REF_PREFIX}{machine}")).map_err(|e| invalid(e.to_string()))
    }

    /// Runs `work` holding the publication lock, with a port bound to `reference`.
    fn with_port<T, E: From<Error>>(
        &self,
        reference: RefName,
        work: impl FnOnce(&PublicationPort<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        with_port(
            &self.driver,
            &self.repo,
            &self.remote,
            FAMILIES,
            reference,
            &self.clone_id,
            work,
        )
    }

    fn fetch(&mut self) -> Result<(), Error> {
        let mappings = fgos_git::publication_fetch_mappings(&self.remote).map_err(git_error)?;
        self.with_port(Self::reference(&self.machine)?, |port| {
            port.fetch_refs(&self.repo, &self.remote, &mappings)
                .map(|_| ())
                .map_err(git_error)
        })?;
        self.load()?;
        self.keep();
        Ok(())
    }

    /// Takes the mirrors as they were verified before; [`Self::load`] looks at each against its ref.
    fn restore(&mut self) {
        for (machine, (tip, chain)) in checkpoint::mirrors(self.repo.common_dir(), &self.remote) {
            let Ok(tip) = Oid::parse(&tip, self.repo.object_format()) else {
                continue;
            };
            let mirror = Mirror {
                tip,
                chain,
                restored: true,
            };
            self.mirrors.insert(machine, mirror);
        }
    }

    /// Writes down what is verified now, so that the next process reads only what comes after. Only a call that
    /// contacted the far side writes: a look alone runs on a read-only checkout.
    fn keep(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let mirrors = self
            .mirrors
            .iter()
            .map(|(machine, m)| (machine.as_str(), m.tip.as_str(), &m.chain));
        checkpoint::keep_mirrors(self.repo.common_dir(), &self.remote, mirrors);
    }

    /// Verifies what the mirrors hold beyond what was already verified. Whether some ref was found to disagree with
    /// what is held.
    fn load(&mut self) -> Result<bool, Error> {
        let prefix = format!("refs/fgos/remotes/{}/events/", self.remote);
        let listed = list_refs(
            &self.driver,
            &self.repo,
            &[RefPrefix::parse(&prefix).map_err(|e| invalid(e.to_string()))?],
        )?;
        let mut unusable = BTreeMap::new();
        let mut conflict = false;
        let present: BTreeSet<String> = listed
            .iter()
            .filter_map(|e| e.name.as_str().strip_prefix(&prefix))
            .map(str::to_owned)
            .collect();
        // A ref that went while no process of this place was looking leaves nothing to compare with.
        let before = self.mirrors.len();
        self.mirrors
            .retain(|machine, m| !m.restored || present.contains(machine));
        self.dirty |= before != self.mirrors.len();
        // A hole may be waived by a declaration on a ref read later: such a ref is read once more at the end.
        let mut holed = Vec::new();
        for entry in listed {
            let Some(machine) = entry.name.as_str().strip_prefix(&prefix) else {
                continue;
            };
            let refusals = match self.load_one(machine, &entry.value) {
                Ok(None) => continue,
                Ok(Some(rewound)) => rewound,
                Err(error) if error.code == ErrorCode::StoreGap => {
                    holed.push((machine.to_owned(), entry.value));
                    continue;
                }
                Err(error) => {
                    conflict |= error.code == ErrorCode::StoreSeqConflict;
                    self.refusals(machine, error.code, &error.detail)
                }
            };
            unusable.insert(machine.to_owned(), refusals);
        }
        for (machine, value) in holed {
            let refusals = match self.load_one(&machine, &value) {
                Ok(None) => continue,
                Ok(Some(rewound)) => rewound,
                Err(error) => {
                    conflict |= error.code == ErrorCode::StoreSeqConflict;
                    self.refusals(&machine, error.code, &error.detail)
                }
            };
            unusable.insert(machine, refusals);
        }
        let gone: Vec<String> = self
            .mirrors
            .keys()
            .filter(|machine| !present.contains(*machine))
            .cloned()
            .collect();
        for machine in gone {
            let refusals = self.refusals(&machine, ErrorCode::StoreGap, "the ref is gone");
            unusable.insert(machine.clone(), refusals);
            self.mirrors.remove(&machine);
            self.dirty = true;
        }
        // A declaration that waived a hole may have gone with its ref.
        let restored: Vec<String> = self
            .mirrors
            .iter()
            .filter(|(_, m)| m.restored)
            .map(|(machine, _)| machine.clone())
            .collect();
        let declared = self.declared([]);
        for machine in restored {
            if let Some(mirror) = self.mirrors.get_mut(&machine) {
                mirror.restored = false;
                if let Err(error) = unbroken(&declared, &mirror.chain, &Events::new()) {
                    self.mirrors.remove(&machine);
                    self.dirty = true;
                    let refusals = self.refusals(&machine, error.code, &error.detail);
                    unusable.insert(machine, refusals);
                }
            }
        }
        self.unusable = unusable;
        Ok(conflict)
    }

    /// `Ok(Some)` when the ref moved back: it is believed again only for what it holds now.
    fn load_one(&mut self, machine: &str, value: &RefValue) -> Result<Option<Vec<Refusal>>, Error> {
        let RefValue::Direct(tip) = value else {
            self.distrust(machine);
            return Err(invalid("symbolic mirror"));
        };
        if !record::valid_machine_id(machine) {
            return Err(Error::new(ErrorCode::StoreMachineId, "invalid machine ref"));
        }
        let mut rewound = None;
        if let Some(mirror) = self.mirrors.get(machine) {
            if mirror.tip == *tip {
                return Ok(None);
            }
            let restored = mirror.restored;
            let walked = self.verify(machine, tip);
            let descends = walked.as_ref().is_ok_and(|w| {
                self.mirrors
                    .get(machine)
                    .is_some_and(|m| w.boundary.contains(m.tip.as_str()))
            });
            if descends {
                let walked = walked?;
                if let Err(error) = self.accept(machine, tip.clone(), walked) {
                    self.distrust(machine);
                    return Err(error);
                }
                return Ok(None);
            }
            if let Err(error) = walked {
                self.distrust(machine);
                return Err(error);
            }
            // What was only read back from the checkpoint was never answered by this place: it is read again.
            if !restored {
                rewound = Some(self.refusals(
                    machine,
                    ErrorCode::StoreMirrorRewound,
                    "the ref no longer descends from what it held",
                ));
            }
            self.mirrors.remove(machine);
            self.dirty = true;
        }
        let walked = self.verify(machine, tip)?;
        self.accept(machine, tip.clone(), walked)?;
        Ok(rewound)
    }

    /// Forgets a mirror only the checkpoint spoke for: a place that reads everything would hold nothing of it.
    fn distrust(&mut self, machine: &str) {
        if self.mirrors.get(machine).is_some_and(|m| m.restored) {
            self.mirrors.remove(machine);
            self.dirty = true;
        }
    }

    /// Verifies the commits of `machine`'s ref up to `tip` that its mirror does not hold.
    fn verify(&self, machine: &str, tip: &Oid) -> Result<Walked, Error> {
        let mirror = self.mirrors.get(machine);
        walk::walk(
            &self.driver,
            &self.repo,
            tip,
            mirror
                .map(|m| std::slice::from_ref(&m.tip))
                .unwrap_or_default(),
            &|oid| mirror.and_then(|m| m.chain.identity(oid)),
            machine,
        )
    }

    /// Takes a verified copy in, unless it has a hole or disagrees with what is held.
    fn accept(&mut self, machine: &str, tip: Oid, walked: Walked) -> Result<(), Error> {
        let declared = self.declared(walked.events.values());
        let none = Chain::default();
        let held = self.mirrors.get(machine).map_or(&none, |m| &m.chain);
        unbroken(&declared, held, &walked.events)?;
        for ((writer, seq), event) in &walked.events {
            if self
                .event(writer, *seq)?
                .is_some_and(|held| held.h != event.h)
            {
                return Err(Error::new(
                    ErrorCode::StoreSeqConflict,
                    format!("two events held for {writer} at {seq}"),
                ));
            }
        }
        self.remember(&walked);
        let mirror = self
            .mirrors
            .entry(machine.into())
            .or_insert_with(|| Mirror {
                tip: tip.clone(),
                chain: Chain::default(),
                restored: false,
            });
        mirror.tip = tip;
        mirror.restored = false;
        mirror.chain.take(walked);
        self.dirty = true;
        Ok(())
    }

    /// Keeps the bodies a walk read, so that what was just verified is not read twice.
    fn remember(&self, walked: &Walked) {
        let mut bodies = self.bodies.borrow_mut();
        for commit in &walked.commits {
            let Some((writer, first, last)) = &commit.run else {
                continue;
            };
            let events = walked
                .events
                .range((writer.clone(), *first)..=(writer.clone(), *last))
                .map(|(_, event)| event.clone())
                .collect();
            bodies.insert(commit.oid.clone(), Rc::new(events));
        }
    }

    /// Reads the bodies of the seal commits of `oids` that are not held yet, checked against their headers again.
    fn read_bodies<'o>(&self, oids: impl IntoIterator<Item = &'o str>) -> Result<(), Error> {
        let wanted: BTreeSet<&str> = {
            let bodies = self.bodies.borrow();
            oids.into_iter()
                .filter(|oid| !bodies.contains_key(*oid))
                .collect()
        };
        let wanted: Vec<&str> = wanted.into_iter().collect();
        for group in wanted.chunks(64) {
            let reads = group
                .iter()
                .map(|oid| {
                    let oid = Oid::parse(oid, self.repo.object_format())
                        .map_err(|e| invalid(e.to_string()))?;
                    let paths = vec![b"seal.json".to_vec(), b"events.jsonl".to_vec()];
                    Ok((oid, paths))
                })
                .collect::<Result<Vec<_>, Error>>()?;
            let answers = self
                .driver
                .read_paths_at_many(&self.repo, &reads, 32 * 1024 * 1024)
                .map_err(git_error)?;
            if answers.len() != group.len() {
                return Err(invalid("path observations do not match the commits read"));
            }
            for (oid, answer) in group.iter().zip(answers) {
                let mut blobs = answer.into_iter().map(|p| match p.value {
                    PathValue::Blob(bytes) => Ok(bytes),
                    PathValue::Error(e) => Err(git_error(e)),
                    _ => Err(Error::new(ErrorCode::StoreGap, "sealed file missing")),
                });
                let (Some(seal), Some(events)) = (blobs.next(), blobs.next()) else {
                    return Err(Error::new(ErrorCode::StoreGap, "sealed file missing"));
                };
                let Seal::Seal {
                    origin,
                    stream,
                    first_seq,
                    last_seq,
                    count,
                    sha256,
                    ..
                } = Seal::parse(&seal?)?
                else {
                    return Err(invalid("not a seal commit"));
                };
                let events = walk::segment(
                    &events?,
                    &sha256,
                    &origin,
                    &stream,
                    (first_seq, last_seq),
                    count,
                )?;
                self.bodies
                    .borrow_mut()
                    .insert((*oid).to_owned(), Rc::new(events));
            }
        }
        Ok(())
    }

    /// One refusal per writer known to be on the machine's ref; the machine itself when none is known.
    fn refusals(&self, machine: &str, code: ErrorCode, detail: &str) -> Vec<Refusal> {
        let mut writers: BTreeSet<String> = self
            .mirrors
            .get(machine)
            .map(|m| m.chain.writers().cloned().collect())
            .unwrap_or_default();
        if writers.is_empty() {
            writers.insert(machine.to_owned());
        }
        writers
            .into_iter()
            .map(|writer| Refusal {
                writer,
                code,
                detail: format!("{EVENT_REF_PREFIX}{machine}: {detail}"),
                missing: Vec::new(),
            })
            .collect()
    }

    /// The declarations of lost writers on the far side and among `more`: the numbers they waive count as held.
    fn declared<'a>(&'a self, more: impl IntoIterator<Item = &'a Envelope>) -> Closings {
        let mut declared = Closings::default();
        for event in self
            .mirrors
            .values()
            .flat_map(|mirror| mirror.chain.special())
            .chain(more)
        {
            if event.event_type == WRITER_LOST {
                declared.add_event(event);
            }
        }
        declared
    }

    /// Whether a mirror holds `writer`'s number `seq`, without reading it.
    fn holds(&self, writer: &str, seq: u64) -> bool {
        self.mirrors
            .values()
            .any(|m| m.chain.held_to(writer, seq).is_some())
    }

    fn event(&self, writer: &str, seq: u64) -> Result<Option<Envelope>, Error> {
        for mirror in self.mirrors.values() {
            let oids: Vec<&str> = mirror.chain.holding(writer, seq, seq).collect();
            if oids.is_empty() {
                continue;
            }
            self.read_bodies(oids.iter().copied())?;
            let bodies = self.bodies.borrow();
            let found = oids
                .iter()
                .filter_map(|oid| bodies.get(*oid))
                .flat_map(|events| events.iter())
                .find(|e| e.seq == seq && stream_key(e) == writer);
            if let Some(event) = found {
                return Ok(Some(event.clone()));
            }
        }
        Ok(None)
    }

    /// The highest number of `writer` held without a gap, a number declared lost being none.
    fn high(&self, writer: &str, declared: &Closings) -> u64 {
        let last = self
            .mirrors
            .values()
            .map(|mirror| mirror.chain.last(writer))
            .max()
            .unwrap_or(0);
        let mut high = 0;
        let mut at = 0;
        while at < last {
            let held = self
                .mirrors
                .values()
                .filter_map(|m| m.chain.held_to(writer, at + 1))
                .max();
            if let Some(to) = held {
                at = to;
                high = to;
            } else if declared.waives(writer, at + 1) {
                at += 1;
            } else {
                break;
            }
        }
        high
    }

    fn positions(&self) -> Positions {
        let writers: BTreeSet<&String> = self
            .mirrors
            .values()
            .flat_map(|m| m.chain.writers())
            .collect();
        let declared = self.declared([]);
        writers
            .into_iter()
            .map(|writer| (writer.clone(), self.high(writer, &declared)))
            .filter(|(_, high)| *high > 0)
            .collect()
    }

    /// The machine whose ref takes the events of a clone: this one for its own; else the ref that already goes
    /// furthest with that clone, so a carried event continues its owner's branch; else this one.
    fn target(&self, clone: &str) -> String {
        if clone != self.clone_id {
            let prefix = format!("{clone}:");
            let furthest = self
                .mirrors
                .iter()
                .filter_map(|(machine, mirror)| {
                    let high = mirror
                        .chain
                        .writers()
                        .filter(|writer| writer.starts_with(&prefix))
                        .map(|writer| mirror.chain.last(writer))
                        .max()?;
                    Some((high, machine != &self.machine, machine))
                })
                .max();
            if let Some((_, _, machine)) = furthest {
                return machine.clone();
            }
            // Its own machine's ref, not this one's: a ref that holds another clone's events reads as two clones
            // under one machine id.
            if let Some(machine) = self.owners.get(clone) {
                return machine.clone();
            }
        }
        self.machine.clone()
    }

    /// The events of `batches` the place lacks and can take, in causal order, and why each other batch is not.
    fn admit(&self, batches: &[Batch]) -> Result<(Vec<Envelope>, Vec<Refusal>), Error> {
        let mut refused = Vec::new();
        let mut candidates: Vec<&Batch> = Vec::new();
        // A declaration in one batch waives numbers of another.
        let declared = self.declared(batches.iter().flat_map(|batch| &batch.events));
        for batch in batches {
            match self.misfit(batch, &declared)? {
                Some(refusal) => refused.push(refusal),
                None => candidates.push(batch),
            }
        }
        let base = self.positions();
        let at = |writer: &str| base.get(writer).copied().unwrap_or(0);
        loop {
            let mut events = Events::new();
            for batch in &candidates {
                for event in batch.events.iter().filter(|e| e.seq > at(&batch.writer)) {
                    walk::insert(&mut events, event.clone())?;
                }
            }
            let events: Vec<Envelope> = events.into_values().collect();
            let sorted = order_above(events, &declared, base.clone())?;
            if sorted.deferred.is_empty() {
                return Ok((sorted.events, refused));
            }
            let ready: BTreeSet<Position> = sorted
                .events
                .iter()
                .map(|e| (stream_key(e), e.seq))
                .collect();
            let waits: BTreeSet<String> = sorted.deferred.iter().map(stream_key).collect();
            candidates.retain(|batch| {
                if !waits.contains(&batch.writer) {
                    return true;
                }
                let missing: BTreeSet<Position> = batch
                    .events
                    .iter()
                    .flat_map(|e| e.seen.iter().map(|(w, n)| (w.clone(), *n)))
                    .filter(|p| p.0 != batch.writer && p.1 > at(&p.0) && !ready.contains(p))
                    .collect();
                refused.push(Refusal {
                    writer: batch.writer.clone(),
                    code: ErrorCode::StoreGap,
                    detail: "written after events the place lacks".into(),
                    missing: missing.into_iter().collect(),
                });
                false
            });
        }
    }

    /// Why `batch` cannot continue what is held, before what it was written after is looked at.
    fn misfit(&self, batch: &Batch, declared: &Closings) -> Result<Option<Refusal>, Error> {
        let refusal = |code, detail: &str, missing| {
            Ok(Some(Refusal {
                writer: batch.writer.clone(),
                code,
                detail: detail.into(),
                missing,
            }))
        };
        let Some(first) = batch.events.first().map(|e| e.seq) else {
            return Ok(None);
        };
        self.read_bodies(self.mirrors.values().flat_map(|m| {
            let last = batch.events.last().map_or(first, |e| e.seq);
            m.chain.holding(&batch.writer, first, last)
        }))?;
        let waived =
            |from: u64, to: u64| (from..to).all(|number| declared.waives(&batch.writer, number));
        let mut next = first;
        for event in &batch.events {
            let follows = event.seq == next || (event.seq > next && waived(next, event.seq));
            next = event.seq + 1;
            if event.validate().is_err() || stream_key(event) != batch.writer || !follows {
                return refusal(
                    ErrorCode::StoreIntegrity,
                    "not one unbroken run",
                    Vec::new(),
                );
            }
            if self
                .event(&batch.writer, event.seq)?
                .is_some_and(|held| held.h != event.h)
            {
                return refusal(
                    ErrorCode::StoreSeqConflict,
                    "another event is held at this number",
                    Vec::new(),
                );
            }
        }
        let high = self.high(&batch.writer, declared);
        if first > high + 1 && !waived(high + 1, first) {
            return refusal(
                ErrorCode::StoreChainGap,
                "does not continue what is held",
                vec![(batch.writer.clone(), first - 1)],
            );
        }
        Ok(None)
    }

    /// Splits causally ordered events into runs of one target ref, each needing only what is held or sent before it,
    /// so that one ref is one run whenever the dependencies allow.
    fn runs(&self, mut events: Vec<Envelope>) -> Vec<(String, Vec<Envelope>)> {
        let mut sent = self.positions();
        let declared = self.declared(&events);
        let mut targets = BTreeMap::new();
        let mut runs = Vec::new();
        while let Some(first) = events.first() {
            let target = targets
                .entry(first.origin.clone())
                .or_insert_with(|| self.target(&first.origin))
                .clone();
            let mut run = Vec::new();
            events.retain(|event| {
                let held = |w: &str, n: u64| {
                    (sent.get(w).copied().unwrap_or(0) + 1..=n).all(|at| declared.waives(w, at))
                };
                let ready = *targets
                    .entry(event.origin.clone())
                    .or_insert_with(|| self.target(&event.origin))
                    == target
                    && event.seen.iter().all(|(w, n)| held(w, *n))
                    && held(&stream_key(event), event.seq - 1);
                if ready {
                    sent.insert(stream_key(event), event.seq);
                    run.push(event.clone());
                }
                !ready
            });
            // The events are in causal order, so the first one left is always ready.
            if run.is_empty() {
                break;
            }
            runs.push((target, run));
        }
        runs
    }

    /// The machines whose ref the last look could not use as it is, each with why.
    pub fn unusable(&self) -> impl Iterator<Item = (&str, &Refusal)> {
        self.unusable
            .iter()
            .flat_map(|(machine, refusals)| refusals.iter().map(move |r| (machine.as_str(), r)))
    }

    /// Why the ref of `machine` itself cannot be used, as of the last look; a refusal of something behind it does
    /// not answer.
    pub fn ref_refusal(&self, machine: &str) -> Option<&Refusal> {
        let own = format!("{EVENT_REF_PREFIX}{machine}:");
        self.unusable
            .get(machine)?
            .iter()
            .find(|refusal| refusal.detail.starts_with(&own))
    }

    /// The clones whose events are on the ref of `machine`, as of the last look.
    pub fn clones_on(&self, machine: &str) -> BTreeSet<String> {
        self.mirrors
            .get(machine)
            .into_iter()
            .flat_map(|mirror| mirror.chain.writers())
            .filter_map(|writer| writer.split_once(':'))
            .map(|(origin, _)| origin.to_owned())
            .collect()
    }

    /// Sends the sealed history of an older release to a remote that lacks it. `false` when there was nothing to
    /// send. The caller has checked it against the tracked fence.
    pub fn publish_legacy(&mut self) -> Result<bool, Error> {
        const LEGACY: &str = "refs/fgos/legacy";
        let mirror = format!("refs/fgos/remotes/{}/legacy", self.remote);
        let held = local::tips(&self.driver, &self.repo, "refs/fgos/")?;
        if !held.contains_key(LEGACY) || held.contains_key(&mirror) {
            return Ok(false);
        }
        let grant = RemoteGrant {
            name: self.remote.clone(),
            pinned_url: refspec::pinned_url(&self.driver, &self.repo, &self.remote)?,
        };
        let lock = publication_lock(self.repo.common_dir());
        if let Some(dir) = lock.path.parent() {
            private_directory(dir)?;
        }
        let mut handle = match acquire(&lock, Mode::Ex, Wait::Ms(LOCK_WAIT_MS), 2000) {
            Acquire::Acquired(handle) => handle,
            other => {
                return Err(Error::new(
                    ErrorCode::StoreLockTimeout,
                    format!("publication lock not acquired: {other:?}"),
                ))
            }
        };
        // Git's recovery journal hashes this name into the operation, so a transfer an older release left open is
        // found again only under it.
        let authority = HolderAuthority::legacy_import(
            &self.repo,
            &mut handle,
            &lock.path,
            FAMILIES,
            "event-store-sync",
        )
        .map_err(git_error)?;
        let port = PublicationPort::new(&self.driver, authority).with_remote(grant);
        port.recover_own_transfers(&self.repo).map_err(git_error)?;
        port.recover_publications(&self.repo).map_err(git_error)?;
        let name = RefName::parse(LEGACY).map_err(|e| invalid(e.to_string()))?;
        let pushed = port
            .push_refs(&self.repo, &self.remote, &[(name.clone(), name)])
            .map_err(git_error)?;
        match pushed.refs.first().map(|r| &r.1) {
            Some(PushOutcome::Accepted) => Ok(true),
            other => Err(Error::new(
                ErrorCode::StoreIo,
                format!("push not acknowledged: {other:?}"),
            )),
        }
    }

    /// The machine each other clone writes on, by clone id. A machine id no ref can have is left out.
    pub fn know_owners(&mut self, owners: impl IntoIterator<Item = (String, String)>) {
        self.owners = owners
            .into_iter()
            .filter(|(_, machine)| record::valid_machine_id(machine))
            .collect();
    }

    /// Keeps the events of `writers` off the far side, also those already committed here.
    pub fn hold_back(&mut self, writers: BTreeSet<String>) {
        self.held_back = writers;
    }

    /// Each machine whose ref the far side holds, with the time of the newest event on it.
    pub fn machines(&self) -> Vec<(String, String)> {
        self.mirrors
            .iter()
            .filter(|(_, mirror)| !mirror.chain.newest().is_empty())
            .map(|(machine, mirror)| (machine.clone(), mirror.chain.newest().to_owned()))
            .collect()
    }

    /// By writer, the first number at which `events` hold another event than the far side.
    fn parted(&self, events: &Events) -> Result<BTreeMap<String, u64>, Error> {
        let mut parted = BTreeMap::new();
        for ((writer, seq), event) in events {
            if self
                .event(writer, *seq)?
                .is_some_and(|held| held.h != event.h)
            {
                parted.entry(writer.clone()).or_insert(*seq);
            }
        }
        Ok(parted)
    }

    /// The positions of `kept` that would leave before something they were written after: neither the far side nor
    /// `kept` nor `run` holds it.
    fn written_ahead(&self, kept: &Events, run: &[Envelope]) -> Result<BTreeSet<Position>, Error> {
        let mut events = kept.clone();
        for event in run {
            events
                .entry((stream_key(event), event.seq))
                .or_insert_with(|| event.clone());
        }
        let declared = self.declared(events.values());
        let sorted = order_above(events.into_values().collect(), &declared, self.positions())?;
        Ok(sorted
            .deferred
            .iter()
            .map(|e| (stream_key(e), e.seq))
            .collect())
    }

    /// Whether a closing, on the far side or about to go there, names every writer of `parted`.
    fn closed(&self, parted: &BTreeMap<String, u64>, run: &[Envelope]) -> bool {
        let mut closings = Closings::default();
        for event in self
            .mirrors
            .values()
            .flat_map(|mirror| mirror.chain.special())
            .chain(run)
        {
            closings.add_event(event);
        }
        parted.keys().all(|writer| closings.is_closed(writer))
    }

    /// Commits a run on its machine's ref and pushes that ref once.
    fn publish(&mut self, machine: &str, run: &[Envelope]) -> Result<(), Stopped> {
        if let Some(refusals) = self.unusable.get(machine) {
            let moved_back = refusals
                .iter()
                .all(|r| r.code == ErrorCode::StoreMirrorRewound);
            if !moved_back {
                return Err(Error::new(refusals[0].code, refusals[0].detail.clone()).into());
            }
        }
        let reference = Self::reference(machine)?;
        let far = self.mirrors.get(machine).map(|m| m.tip.clone());
        let own = machine == self.machine;
        let repo = &self.repo;
        let tip = self.with_port(reference.clone(), |port| {
            let local = match port.read_ref(repo, &reference).map_err(git_error)? {
                RefValue::Absent => None,
                RefValue::Direct(oid) => Some(oid),
                RefValue::Symbolic(_) => {
                    return Err(Stopped::Failed(Error::new(
                        ErrorCode::StoreRefMoved,
                        "symbolic event ref",
                    )))
                }
            };
            let mirror = self.mirrors.get(machine);
            // What this call puts on the ref beyond what the far side holds of it.
            let mut events = Events::new();
            // Commits of the own ref that never reached the far side are kept. Another machine's ref is only ever
            // built on what the far side holds of it.
            let mut base = far.clone();
            let mut carried: Vec<Envelope> = Vec::new();
            if let Some(local) = local.as_ref().filter(|l| own && Some(*l) != far.as_ref()) {
                // The mirror holds all the far side has of this ref, so what it holds is behind it.
                let behind = mirror.is_some_and(|m| m.chain.identity(local.as_str()).is_some());
                if !behind {
                    let kept = walk::walk(
                        port,
                        repo,
                        local,
                        far.as_slice(),
                        &|oid| mirror.and_then(|m| m.chain.identity(oid)),
                        machine,
                    )?;
                    let ahead = far
                        .as_ref()
                        .is_none_or(|far| kept.boundary.contains(far.as_str()));
                    let parted = self.parted(&kept.events)?;
                    let waits = kept.events.keys().any(|k| self.held_back.contains(&k.0));
                    // Own commits can hold events written after another machine's that are not on the far side yet:
                    // those go in a later run, so the commits that hold them do not leave as they are.
                    let early = self.written_ahead(&kept.events, run)?;
                    if parted.is_empty() && !waits && early.is_empty() {
                        for event in kept.events.into_values() {
                            walk::insert(&mut events, event)?;
                        }
                        base = match &far {
                            Some(far) if !ahead => {
                                Some(commit::merge(port, repo, machine, local, far)?)
                            }
                            _ => Some(local.clone()),
                        };
                    } else {
                        // The commits that were never pushed hold another event at a number of a writer that has
                        // been closed since: they are left behind, and what else they held is committed again.
                        // The same is done with commits of events that may not leave yet.
                        if !self.closed(&parted, run) {
                            return Err(Stopped::Failed(Error::new(
                                ErrorCode::StoreSeqConflict,
                                "the own ref and the far side hold different events at one number",
                            )));
                        }
                        for event in kept.events.into_values() {
                            let writer = stream_key(&event);
                            if parted.get(&writer).is_none_or(|first| event.seq < *first)
                                && !self.held_back.contains(&writer)
                                && !self.holds(&writer, event.seq)
                                && !early.contains(&(writer, event.seq))
                            {
                                carried.push(event);
                            }
                        }
                    }
                }
            }
            let mut tip = base;
            let run: Vec<Envelope> = if carried.is_empty() {
                run.to_vec()
            } else {
                carried
                    .into_iter()
                    .chain(run.iter().cloned())
                    .map(|e| ((stream_key(&e), e.seq), e))
                    .collect::<BTreeMap<_, _>>()
                    .into_values()
                    .collect()
            };
            let run = run.as_slice();
            let mut writers: Vec<String> = Vec::new();
            for event in run {
                let writer = stream_key(event);
                if !writers.contains(&writer) {
                    writers.push(writer);
                }
            }
            for writer in writers {
                let on_ref = events
                    .range((writer.clone(), 0)..=(writer.clone(), u64::MAX))
                    .next_back()
                    .map_or(0, |(k, _)| k.1)
                    .max(mirror.map_or(0, |m| m.chain.last(&writer)));
                let new: BTreeMap<u64, &Envelope> = run
                    .iter()
                    .filter(|e| stream_key(e) == writer)
                    .map(|e| (e.seq, e))
                    .collect();
                let through = new.keys().next_back().copied().unwrap_or(0);
                // A writer's line on one ref has no holes but those a declaration of its loss waives, so what this
                // ref lacks of it comes along.
                let declared = self.declared(run);
                let mut chunk: Vec<Envelope> = Vec::new();
                let mut bytes = 0;
                for seq in on_ref + 1..=through {
                    let event = match new.get(&seq) {
                        Some(event) => Some((*event).clone()),
                        None => self.event(&writer, seq)?,
                    };
                    let found = event.is_some();
                    match event {
                        Some(event) => {
                            bytes += event.canonical_line()?.len();
                            chunk.push(event);
                        }
                        None if declared.waives(&writer, seq) => (),
                        None => {
                            return Err(Stopped::Failed(Error::new(
                                ErrorCode::StoreGap,
                                format!("{writer} lacks {seq}"),
                            )))
                        }
                    }
                    // A commit is one unbroken run: it closes before a waived number.
                    let closes = !chunk.is_empty() && (!found || seq == through);
                    if bytes >= COMMIT_BYTES || closes {
                        tip = Some(commit::seal(port, repo, machine, &chunk, tip, self.date)?);
                        for event in chunk.drain(..) {
                            walk::insert(&mut events, event)?;
                        }
                        bytes = 0;
                    }
                }
            }
            let Some(tip) = tip else {
                return Err(Stopped::Failed(invalid("nothing to publish")));
            };
            // Kept commits were not admitted by this call: nothing leaves whose predecessor would still be missing.
            let held = self.positions();
            let declared = self.declared(events.values());
            let has = |writer: &str, seq: u64| {
                seq <= held.get(writer).copied().unwrap_or(0)
                    || events.contains_key(&(writer.to_owned(), seq))
                    || mirror.is_some_and(|m| m.chain.held_to(writer, seq).is_some())
                    || declared.waives(writer, seq)
            };
            for event in events.values() {
                let writer = stream_key(event);
                if self.holds(&writer, event.seq) {
                    continue;
                }
                if let Some((w, n)) = event.seen.iter().find(|(w, n)| !has(w, **n)) {
                    return Err(Stopped::Failed(Error::new(
                        ErrorCode::StoreGap,
                        format!(
                            "{writer} {} was written after {w} {n}, which the place lacks",
                            event.seq
                        ),
                    )));
                }
            }
            if local.as_ref() != Some(&tip) {
                let expected = local.map_or(ExpectedTip::Absent, ExpectedTip::Oid);
                let id = operation_id();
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
            if far.as_ref() != Some(&tip) {
                let pushed = port
                    .push_refs(
                        repo,
                        &self.remote,
                        &[(reference.clone(), reference.clone())],
                    )
                    .map_err(git_error)?;
                match pushed.refs.first().map(|r| &r.1) {
                    Some(PushOutcome::Accepted) => (),
                    Some(PushOutcome::RejectedOther { reason }) if lost_the_ref(reason) => {
                        return Err(Stopped::Raced(Error::new(
                            ErrorCode::StorePushRejectedNonFastForward,
                            format!("another writer was moving this ref; never forced: {reason}"),
                        )))
                    }
                    Some(PushOutcome::RejectedNonFastForward { .. }) => {
                        return Err(Stopped::Raced(Error::new(
                            ErrorCode::StorePushRejectedNonFastForward,
                            "another writer pushed this ref first; never forced",
                        )))
                    }
                    other => {
                        return Err(Stopped::Failed(Error::new(
                            ErrorCode::StoreIo,
                            format!("push not acknowledged: {other:?}"),
                        )))
                    }
                }
            }
            Ok(tip)
        })?;
        // What was just written is taken in as any other news of this ref is.
        let walked = self.verify(machine, &tip)?;
        self.accept(machine, tip, walked)?;
        self.keep();
        Ok(())
    }
}

/// No writer of the mirror has a number missing below one it holds, but those declared lost.
fn unbroken(declared: &Closings, held: &Chain, new: &Events) -> Result<(), Error> {
    let mut writers: BTreeMap<String, BTreeMap<u64, u64>> = BTreeMap::new();
    for writer in held.writers() {
        let ranges = writers.entry(writer.clone()).or_default();
        ranges.extend(held.ranges(writer));
    }
    for (writer, seq) in new.keys() {
        chain::join(writers.entry(writer.clone()).or_default(), *seq, *seq);
    }
    for (writer, ranges) in writers {
        let mut expected = 1;
        for (from, to) in ranges {
            if (expected..from).any(|at| !declared.waives(&writer, at)) {
                return Err(Error::new(
                    ErrorCode::StoreGap,
                    format!("hole in {writer} before {from}"),
                ));
            }
            expected = to + 1;
        }
    }
    Ok(())
}

/// The directory and the two above it are owner-only, as git's journal and the lock require.
fn private_directory(dir: &Path) -> Result<(), Error> {
    let io = |e: std::io::Error| Error::new(ErrorCode::StoreIo, format!("{}: {e}", dir.display()));
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir).map_err(io)
}

impl DurablePlace for GitPlace {
    fn take(&mut self, batches: &[Batch]) -> Result<Taken, Error> {
        let mut round = 0;
        let refused = loop {
            round += 1;
            self.fetch()?;
            let (events, mut refused) = self.admit(batches)?;
            let mut stopped = None;
            let runs = self.runs(events);
            for (index, (machine, run)) in runs.iter().enumerate() {
                if let Err(why) = self.publish(machine, run) {
                    stopped = Some((index, why));
                    break;
                }
            }
            match stopped {
                None => break refused,
                Some((_, Stopped::Raced(_))) if round < ROUNDS => continue,
                Some((index, Stopped::Raced(error) | Stopped::Failed(error))) => {
                    // Later runs may rest on this one, so none of them is sent.
                    let writers: BTreeSet<String> = runs[index..]
                        .iter()
                        .flat_map(|(_, run)| run.iter().map(stream_key))
                        .collect();
                    refused.extend(writers.into_iter().map(|writer| Refusal {
                        writer,
                        code: error.code,
                        detail: error.detail.clone(),
                        missing: Vec::new(),
                    }));
                    break refused;
                }
            }
        };
        let positions = self.positions();
        let held = batches
            .iter()
            .filter_map(|b| positions.get(&b.writer).map(|n| (b.writer.clone(), *n)))
            .collect();
        Ok(Taken { held, refused })
    }

    fn held(&self) -> Result<Positions, Error> {
        Ok(self.positions())
    }

    fn refresh(&mut self) -> Result<Taken, Error> {
        self.fetch()?;
        Ok(Taken {
            held: self.positions(),
            refused: self.unusable.values().flatten().cloned().collect(),
        })
    }

    fn give(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error> {
        let declared = self.declared([]);
        let high = self.high(writer, &declared);
        let from = from.max(1);
        // Read in groups beforehand: one commit at a time would start a process for each.
        let span = u64::try_from(limit).unwrap_or(u64::MAX).saturating_sub(1);
        let to = high.min(from.saturating_add(span));
        self.read_bodies(
            self.mirrors
                .values()
                .flat_map(|m| m.chain.holding(writer, from, to)),
        )?;
        let mut held = Vec::new();
        for seq in from..=high {
            if held.len() == limit {
                break;
            }
            held.extend(self.event(writer, seq)?);
        }
        Ok(held)
    }
}

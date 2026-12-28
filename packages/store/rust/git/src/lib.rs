//! The durable port of the store on git: each machine writes one ref, `refs/fgos/events/<machine-id>`, and the far
//! side is a remote that holds those refs. What the place holds is what the mirrors of that remote's refs say.
//!
//! No call here takes the store's lock. The only lock is the one git's publication port asks for as the right to
//! move a ref (see [`publication_lock`]).
mod commit;
pub mod legacy;
mod local;
pub mod open_log;
mod record;
mod refs;
pub mod refspec;
mod walk;

use fgos_git::{
    ExpectedTip, GitDriver, HolderAuthority, Inspect, Oid, OperationError, Publication,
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
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use walk::Events;

pub use local::{ahead_behind, descends, local_high, publication_busy, tips, Closed, Closing};
pub use record::Seal;
pub use refs::{local_events, local_ref, local_tip, Advance, EventRefs, SkippedRef};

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
    events: Events,
}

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
            held_back: BTreeSet::new(),
            owners: BTreeMap::new(),
            unusable: BTreeMap::new(),
        };
        place.load()?;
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
        let grant = RemoteGrant {
            name: self.remote.clone(),
            pinned_url: refspec::pinned_url(&self.driver, &self.repo, &self.remote)?,
        };
        let lock = publication_lock(self.repo.common_dir());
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
        let authority = HolderAuthority::new(
            &self.repo,
            &mut handle,
            &path,
            FAMILIES,
            reference,
            &self.clone_id,
        )
        .map_err(git_error)?;
        let port = PublicationPort::new(&self.driver, authority).with_remote(grant);
        port.recover_own_transfers(&self.repo).map_err(git_error)?;
        port.recover_publications(&self.repo).map_err(git_error)?;
        work(&port)
    }

    fn fetch(&mut self) -> Result<(), Error> {
        let mappings = fgos_git::publication_fetch_mappings(&self.remote).map_err(git_error)?;
        self.with_port(Self::reference(&self.machine)?, |port| {
            port.fetch_refs(&self.repo, &self.remote, &mappings)
                .map(|_| ())
                .map_err(git_error)
        })?;
        self.load()
    }

    /// Verifies what the mirrors hold beyond what was already verified.
    fn load(&mut self) -> Result<(), Error> {
        let prefix = format!("refs/fgos/remotes/{}/events/", self.remote);
        let listed = list_refs(
            &self.driver,
            &self.repo,
            &[RefPrefix::parse(&prefix).map_err(|e| invalid(e.to_string()))?],
        )?;
        let mut unusable = BTreeMap::new();
        let mut present = BTreeSet::new();
        // A hole may be waived by a declaration on a ref read later: such a ref is read once more at the end.
        let mut holed = Vec::new();
        for entry in listed {
            let Some(machine) = entry.name.as_str().strip_prefix(&prefix) else {
                continue;
            };
            present.insert(machine.to_owned());
            let refusals = match self.load_one(machine, &entry.value) {
                Ok(None) => continue,
                Ok(Some(rewound)) => rewound,
                Err(error) if error.code == ErrorCode::StoreGap => {
                    holed.push((machine.to_owned(), entry.value));
                    continue;
                }
                Err(error) => self.refusals(machine, error.code, &error.detail),
            };
            unusable.insert(machine.to_owned(), refusals);
        }
        for (machine, value) in holed {
            let refusals = match self.load_one(&machine, &value) {
                Ok(None) => continue,
                Ok(Some(rewound)) => rewound,
                Err(error) => self.refusals(&machine, error.code, &error.detail),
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
        }
        self.unusable = unusable;
        Ok(())
    }

    /// `Ok(Some)` when the ref moved back: it is believed again only for what it holds now.
    fn load_one(&mut self, machine: &str, value: &RefValue) -> Result<Option<Vec<Refusal>>, Error> {
        let RefValue::Direct(tip) = value else {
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
            let walked = walk::walk(&self.driver, &self.repo, tip, Some(&mirror.tip), machine)?;
            if walked.reached_stop {
                let mut events = mirror.events.clone();
                for event in walked.events.into_values() {
                    walk::insert(&mut events, event)?;
                }
                self.accept(machine, tip.clone(), events)?;
                return Ok(None);
            }
            rewound = Some(self.refusals(
                machine,
                ErrorCode::StoreMirrorRewound,
                "the ref no longer descends from what it held",
            ));
            self.mirrors.remove(machine);
        }
        let walked = walk::walk(&self.driver, &self.repo, tip, None, machine)?;
        self.accept(machine, tip.clone(), walked.events)?;
        Ok(rewound)
    }

    /// Takes a verified copy in, unless it has a hole or disagrees with another machine's.
    fn accept(&mut self, machine: &str, tip: Oid, events: Events) -> Result<(), Error> {
        let declared = self.declared(events.values());
        let mut high: Option<(&str, u64)> = None;
        for ((writer, seq), event) in &events {
            let expected = match high {
                Some((last, n)) if last == writer => n + 1,
                _ => 1,
            };
            if (expected..*seq).any(|at| !declared.waives(writer, at)) {
                return Err(Error::new(
                    ErrorCode::StoreGap,
                    format!("hole in {writer} before {seq}"),
                ));
            }
            high = Some((writer, *seq));
            if self
                .event(writer, *seq)
                .is_some_and(|held| held.h != event.h)
            {
                return Err(Error::new(
                    ErrorCode::StoreSeqConflict,
                    format!("two events held for {writer} at {seq}"),
                ));
            }
        }
        self.mirrors.insert(machine.into(), Mirror { tip, events });
        Ok(())
    }

    /// One refusal per writer known to be on the machine's ref; the machine itself when none is known.
    fn refusals(&self, machine: &str, code: ErrorCode, detail: &str) -> Vec<Refusal> {
        let mut writers: BTreeSet<String> = self
            .mirrors
            .get(machine)
            .map(|m| m.events.keys().map(|k| k.0.clone()).collect())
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
            .flat_map(|mirror| mirror.events.values())
            .chain(more)
        {
            if event.event_type == WRITER_LOST {
                declared.add_event(event);
            }
        }
        declared
    }

    fn event(&self, writer: &str, seq: u64) -> Option<&Envelope> {
        let key = (writer.to_owned(), seq);
        self.mirrors.values().find_map(|m| m.events.get(&key))
    }

    /// The highest number of `writer` held without a gap, a number declared lost being none.
    fn high(&self, writer: &str, declared: &Closings) -> u64 {
        let last = self
            .mirrors
            .values()
            .filter_map(|mirror| {
                let line = (writer.to_owned(), 0)..=(writer.to_owned(), u64::MAX);
                mirror.events.range(line).next_back().map(|(k, _)| k.1)
            })
            .max()
            .unwrap_or(0);
        let mut high = 0;
        let mut at = 0;
        while at < last {
            at += 1;
            if self.event(writer, at).is_some() {
                high = at;
            } else if !declared.waives(writer, at) {
                break;
            }
        }
        high
    }

    fn positions(&self) -> Positions {
        let writers: BTreeSet<&String> = self
            .mirrors
            .values()
            .flat_map(|m| m.events.keys().map(|k| &k.0))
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
                        .events
                        .keys()
                        .filter(|k| k.0.starts_with(&prefix))
                        .map(|k| k.1)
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
            match self.misfit(batch, &declared) {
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
    fn misfit(&self, batch: &Batch, declared: &Closings) -> Option<Refusal> {
        let refusal = |code, detail: &str, missing| {
            Some(Refusal {
                writer: batch.writer.clone(),
                code,
                detail: detail.into(),
                missing,
            })
        };
        let first = batch.events.first()?.seq;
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
                .event(&batch.writer, event.seq)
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
        None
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
            .flat_map(|mirror| mirror.events.values().map(|e| e.origin.clone()))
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
            .filter_map(|(machine, mirror)| {
                let newest = mirror.events.values().map(|e| &e.ts).max()?;
                Some((machine.clone(), newest.clone()))
            })
            .collect()
    }

    /// By writer, the first number at which `events` hold another event than the far side.
    fn parted(&self, events: &Events) -> BTreeMap<String, u64> {
        let mut parted = BTreeMap::new();
        for ((writer, seq), event) in events {
            if self
                .event(writer, *seq)
                .is_some_and(|held| held.h != event.h)
            {
                parted.entry(writer.clone()).or_insert(*seq);
            }
        }
        parted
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
            .flat_map(|mirror| mirror.events.values())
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
        let (tip, events) = self.with_port(reference.clone(), |port| {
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
            let mut events = self
                .mirrors
                .get(machine)
                .map(|m| m.events.clone())
                .unwrap_or_default();
            // Commits of the own ref that never reached the far side are kept. Another machine's ref is only ever
            // built on what the far side holds of it.
            let mut base = far.clone();
            let mut carried: Vec<Envelope> = Vec::new();
            if let Some(local) = local.as_ref().filter(|l| own && Some(*l) != far.as_ref()) {
                // Asked first: an own ref that is ahead answers within its own new commits, while asking whether it
                // is behind would read the far side's whole history.
                let ahead = match &far {
                    Some(far) => walk::descends(port, repo, local, far)?,
                    None => true,
                };
                let behind = match &far {
                    Some(far) if !ahead => walk::descends(port, repo, far, local)?,
                    _ => false,
                };
                if !behind {
                    let kept = walk::walk(port, repo, local, far.as_ref(), machine)?;
                    let parted = self.parted(&kept.events);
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
                                && self.event(&writer, event.seq).is_none()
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
                    .map_or(0, |(k, _)| k.1);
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
                    let event = new.get(&seq).copied().or_else(|| self.event(&writer, seq));
                    match event {
                        Some(event) => {
                            bytes += event.canonical_line()?.len();
                            chunk.push(event.clone());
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
                    let closes = !chunk.is_empty() && (event.is_none() || seq == through);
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
                    || declared.waives(writer, seq)
            };
            for event in events.values() {
                let writer = stream_key(event);
                if self.event(&writer, event.seq).is_some() {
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
            Ok((tip, events))
        })?;
        self.mirrors.insert(machine.into(), Mirror { tip, events });
        Ok(())
    }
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
        Ok((from.max(1)..=high)
            .filter_map(|seq| self.event(writer, seq).cloned())
            .take(limit)
            .collect())
    }
}

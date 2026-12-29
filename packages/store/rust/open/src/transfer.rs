//! Carrying the events of an opened store to git: closing them into commits on this machine's own ref (seal), and
//! exchanging that ref with the remote (sync). No step here waits for the remote while it holds the store's lock: the
//! store's lock is taken only to write what was already fetched.

use crate::{
    door::{clone_of, Clone, OpenStore},
    durable::{note, value, Skipped},
    files::io_error,
    locate::prepare_directories,
    pace::Paced,
    place_summary::{self, Summary},
    runtime::new_clone_id,
};
use fgos_config::store::StoreConfig;
use fgos_store_core::{
    declaration::Durable,
    envelope::{line, Envelope},
    error::{invalid, Error, ErrorCode},
    ledger::{writer_key, LedgerId},
    order::Positions,
    ports::{
        durable::{Batch, DurablePlace},
        local::{Group, LocalStorage},
        lock::Lock,
    },
    store::FORMER_IDS,
    sync::closing::WRITER_CLOSED,
};
use fgos_store_git::{
    descends, legacy::LegacyDoor, local_tip, publication_busy, tips, Closed, Closing, GitPlace,
    GitWindows,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    collections::BTreeSet,
    fs, io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// The note of the store: up to which number this clone's own events are behind its own event ref.
pub(crate) const LOCAL_REF_NOTE: &str = "local-ref-held";
const RECORD_FILE: &str = "sync.json";
const LEGACY_REF: &str = "refs/fgos/legacy";

fn rewritten(events: &[Envelope]) -> bool {
    events.iter().any(|e| e.event_type == WRITER_CLOSED)
}

/// The batches `wanted` names and the other clones' batches as far as these were written after them. A durable place
/// takes no event before its causes, and the clone that owns a cause may publish it late or never, so ours carry it.
fn with_causes(due: Vec<Batch>, there: &Positions, wanted: impl Fn(&Batch) -> bool) -> Vec<Batch> {
    let (mut taken, mut left): (Vec<Batch>, Vec<Batch>) = due.into_iter().partition(wanted);
    let mut need = Positions::new();
    let mut look: Vec<(String, u64)> = taken.iter().flat_map(|b| seen_by(&b.events)).collect();
    while let Some((writer, number)) = look.pop() {
        let have = need.get(&writer).or_else(|| there.get(&writer));
        let have = have.copied().unwrap_or(0);
        let Some(batch) = left.iter().find(|batch| batch.writer == writer) else {
            continue;
        };
        if number <= have {
            continue;
        }
        let causes = batch
            .events
            .iter()
            .filter(|e| e.seq > have && e.seq <= number);
        look.extend(seen_by(causes));
        need.insert(writer, number);
    }
    for batch in &mut left {
        let through = need.get(&batch.writer).copied().unwrap_or(0);
        batch.events.retain(|e| e.seq <= through);
    }
    taken.extend(
        left.into_iter()
            // A rewritten line of another clone is for that clone to publish.
            .filter(|batch| !batch.events.is_empty() && !rewritten(&batch.events)),
    );
    taken
}

/// The positions of other writers the events were written after.
fn seen_by<'a>(
    events: impl IntoIterator<Item = &'a Envelope, IntoIter: 'a>,
) -> impl Iterator<Item = (String, u64)> + 'a {
    events.into_iter().flat_map(|e| {
        e.seen
            .iter()
            .map(|(writer, number)| (writer.clone(), *number))
    })
}

/// What the last sync did. The file is the one the older releases read and write.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SyncRecord {
    #[serde(default)]
    pub last_fetch: Option<TransferRecord>,
    #[serde(default)]
    pub last_push: Option<TransferRecord>,
    #[serde(default = "record_version")]
    pub v: u8,
    pub time: u64,
    pub remote: String,
    /// The mirror tips last taken in; a failure keeps the earlier ones.
    pub tips: BTreeMap<String, String>,
    /// Written by older releases; kept so their file reads. An older release trusts it to say how far the tip in
    /// `tips` was taken in, so a sync that takes tips in drops it: the older release then reads its refs whole again.
    #[serde(default)]
    pub positions: BTreeMap<String, Positions>,
    pub error: Option<String>,
    pub warnings: Vec<String>,
    pub unpublished_since: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransferRecord {
    pub time: u64,
    pub remote: String,
    pub error: Option<String>,
}

fn record_version() -> u8 {
    1
}

impl Default for SyncRecord {
    fn default() -> Self {
        Self {
            last_fetch: None,
            last_push: None,
            v: record_version(),
            time: 0,
            remote: String::new(),
            tips: BTreeMap::new(),
            positions: BTreeMap::new(),
            error: None,
            warnings: Vec::new(),
            unpublished_since: None,
        }
    }
}

impl SyncRecord {
    pub(crate) fn read(root: &Path) -> Result<Self, Error> {
        let path = root.join(RECORD_FILE);
        match fs::read(&path) {
            Ok(bytes) => {
                let record: Self =
                    serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
                if record.v != record_version() {
                    return Err(invalid("unsupported sync record version"));
                }
                Ok(record)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(io_error(&path, e)),
        }
    }

    fn write(&self, root: &Path) -> Result<(), Error> {
        fgos_durable_file::replace_durably(root, RECORD_FILE, &line(self)?)
            .map(|_| ())
            .map_err(|e| io_error(&root.join(RECORD_FILE), e.source))
    }
}

/// What `events seal` answers.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sealed {
    /// Commits made.
    pub segments: usize,
    /// An opportunistic seal found the publication lock held and did nothing.
    pub busy: bool,
    pub last_seq: u64,
    /// Always empty: the database needs no history checkpoint.
    pub checkpoint_error: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct SyncRequest<'a> {
    pub remote: &'a str,
    pub no_push: bool,
    /// Skip, rather than wait, when another process holds the publication lock.
    pub opportunistic: bool,
}

/// One sync: what was asked, at what pace and when.
#[derive(Clone, Copy)]
struct Pass<'a> {
    request: SyncRequest<'a>,
    paced: Option<Paced>,
    now_sec: u64,
}

/// What a sync leaves to say beside its record.
#[derive(Default)]
struct Left {
    /// Something of this clone is still to be published.
    unpublished: bool,
    /// An event taken from a window ref was stored.
    window_stored: bool,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Synced {
    pub mirrors_changed: bool,
    pub warnings: Vec<String>,
    pub busy: bool,
}

/// The warning of a machine ref another clone writes too. It is read back from the stored record, which another
/// release may have written under another component name, so only the ending of the code is compared.
pub fn is_shared_machine_ref(warning: &str) -> bool {
    warning
        .split_once(':')
        .is_some_and(|(code, _)| code.ends_with("store-machine-ref-shared"))
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn transfer<T>(
    record: &mut Option<TransferRecord>,
    remote: &str,
    run: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    let time = now();
    let result = run();
    *record = Some(TransferRecord {
        time,
        remote: remote.into(),
        error: result.as_ref().err().map(ToString::to_string),
    });
    result
}

fn warn(warnings: &mut Vec<String>, warning: String) {
    if !warnings.contains(&warning) {
        warnings.push(warning);
    }
}

impl OpenStore {
    pub(crate) fn here(&self) -> Result<Clone, Error> {
        clone_of(&self.dir, self.state_root.as_deref())?
            .ok_or_else(|| Error::new(ErrorCode::StoreNoRepository, "not a repository"))
    }

    /// This clone's own writers in the ledgers that are kept in git: those of its id, and those of the ids it closed
    /// that hold something, which stays this clone's to publish and to count.
    pub(crate) fn own_writers(&self) -> Result<Vec<(LedgerId, String)>, Error> {
        let Some(clone_id) = self.clone_id()? else {
            return Ok(Vec::new());
        };
        let ledgers = match self.local.database()? {
            Some(db) => db.ledgers()?,
            None => Vec::new(),
        };
        let former: BTreeSet<String> = match self.local.database()? {
            Some(db) => note(&*db, FORMER_IDS)?,
            None => BTreeSet::new(),
        };
        let mut writers = Vec::new();
        for ledger in ledgers {
            if self.policy(&ledger)?.durable != Durable::Git {
                continue;
            }
            let held = match self.local.database()? {
                Some(db) => db.held(&ledger)?,
                None => Positions::new(),
            };
            // The current writer first: it is the one a reader of one writer per ledger means.
            writers.push((ledger.clone(), writer_key(&clone_id, ledger.as_str())));
            for former in former.iter().filter(|former| **former != clone_id) {
                let writer = writer_key(former, ledger.as_str());
                if held.contains_key(&writer) {
                    writers.push((ledger.clone(), writer));
                }
            }
        }
        Ok(writers)
    }

    /// What the last sync did.
    pub fn sync_record(&self) -> Result<SyncRecord, Error> {
        SyncRecord::read(&self.local.layout.root)
    }

    /// Whether a seal or a transfer holds the publication lock now.
    pub fn publishing(&self) -> Result<bool, Error> {
        publication_busy(&self.local.layout.common_dir)
    }

    fn note_local_ref(&mut self, high: &Positions) -> Result<(), Error> {
        let _guard = self.lock.acquire()?;
        let Some(mut db) = self.local.database_mut()? else {
            return Ok(());
        };
        let mut held: Positions = note(&*db, LOCAL_REF_NOTE)?;
        let before = held.clone();
        held.extend(high.clone());
        if held == before {
            return Ok(());
        }
        db.commit(Group {
            notes: vec![(LOCAL_REF_NOTE.into(), value(&held)?)],
            ..Group::default()
        })
    }

    /// Closes into commits what the own ref lacks of `ledger`, or of every ledger kept in git, without contacting
    /// anybody. `opportunistic` answers `busy` instead of waiting for the publication lock.
    pub fn seal(
        &mut self,
        ledger: Option<&LedgerId>,
        remote: &str,
        opportunistic: bool,
    ) -> Result<Sealed, Error> {
        let writers: Vec<String> = self
            .own_writers()?
            .into_iter()
            .filter(|(of, _)| ledger.is_none_or(|wanted| wanted == of))
            .map(|(_, writer)| writer)
            .collect();
        let Some(clone_id) = self.clone_id()?.filter(|_| !writers.is_empty()) else {
            return Ok(Sealed::default());
        };
        let clone = self.here()?;
        // The older releases' locks live here too, and a clone that never published has none yet.
        prepare_directories(&self.local.layout)?;
        let events_from = |writer: &str, from: u64| match self.local.database()? {
            // A commit holds an unbroken run: a closed id may hold events above a gap.
            Some(db) => Ok(db
                .events_from(writer, from, usize::MAX)?
                .into_iter()
                .zip(from..)
                .take_while(|(event, number)| event.seq == *number)
                .map(|(event, _)| event)
                .collect()),
            None => Ok(Vec::new()),
        };
        let closing = Closing {
            driver: &clone.driver,
            repo: &clone.repo,
            machine: &clone.machine,
            clone_id: &clone_id,
            remote,
            date: fgos_identity::text::iso_utc_secs,
        };
        let Some(Closed {
            commits,
            last_seq,
            high,
        }) = closing.close(&writers, &events_from, opportunistic)?
        else {
            return Ok(Sealed {
                busy: true,
                ..Sealed::default()
            });
        };
        self.note_local_ref(&high)?;
        Ok(Sealed {
            segments: commits,
            last_seq,
            ..Sealed::default()
        })
    }

    /// The pace of this clone, `None` while its project has not turned it on.
    fn paced(&self) -> Option<Paced> {
        let root = self.local.layout.common_dir.parent()?;
        let config = StoreConfig::read_project(root, |key| std::env::var(key).ok(), false).ok()?;
        Paced::of(&config)
    }

    /// Seals, fetches the remote's event refs and takes in what they hold, and pushes what the remote lacks of this
    /// clone. What it did, a failure included, is written to the sync record. At a paced clone an opportunistic call
    /// does only what is due.
    pub fn sync(&mut self, request: SyncRequest<'_>) -> Result<Synced, Error> {
        let paced = self.paced();
        self.sync_at(request, paced, now())
    }

    /// [`Self::sync`] with the pace and the clock given.
    pub fn sync_at(
        &mut self,
        request: SyncRequest<'_>,
        paced: Option<Paced>,
        now_sec: u64,
    ) -> Result<Synced, Error> {
        if request.opportunistic && self.publishing()? {
            return Ok(Synced {
                busy: true,
                ..Synced::default()
            });
        }
        let window = paced.filter(|_| request.opportunistic);
        if let Some(paced) = &window {
            let due = self.due(paced, now_sec, false)?;
            if !due.push && !due.fetch {
                return Ok(Synced::default());
            }
        }
        prepare_directories(&self.local.layout)?;
        let root = self.local.layout.root.clone();
        let mut state = SyncRecord::read(&root)?;
        let original = state.tips.clone();
        if !state.remote.is_empty() && state.remote != request.remote {
            state.tips.clear();
            state.positions.clear();
        }
        if request.opportunistic {
            // Claim the window before any network work: a command that ends while this publish runs reads this
            // attempt time and starts no second publisher.
            state.time = now_sec;
            state.remote = request.remote.into();
            state.write(&root)?;
        }
        state.warnings.retain(|w| is_shared_machine_ref(w));
        let mut left = Left::default();
        let pass = Pass {
            request,
            paced,
            now_sec,
        };
        let result = self.exchange(pass, &mut state, &mut left);
        state.time = now_sec;
        state.remote = request.remote.into();
        state.error = result.as_ref().err().map(ToString::to_string);
        if state.error.is_some() || left.unpublished {
            state.unpublished_since.get_or_insert(state.time);
        } else {
            state.unpublished_since = None;
        }
        if let Err(error) = state.write(&root) {
            return Err(match result {
                Err(original) => Error::new(
                    original.code,
                    format!("{original}; status write failed: {error}"),
                ),
                Ok(()) => error,
            });
        }
        result.map(|()| Synced {
            mirrors_changed: original != state.tips || left.window_stored,
            warnings: state.warnings,
            busy: false,
        })
    }

    fn exchange(
        &mut self,
        pass: Pass<'_>,
        state: &mut SyncRecord,
        left: &mut Left,
    ) -> Result<(), Error> {
        let Pass {
            request,
            paced,
            now_sec,
        } = pass;
        let remote = request.remote;
        self.seal(None, remote, false)?;
        if !self.receiving()? {
            warn(
                &mut state.warnings,
                "store-held: the way back holds this clone, so events of other clones are not taken in; finish \
                 `fgos events revert-conversion`, or run it with `--release-hold`"
                    .into(),
            );
        }
        let clone = self.here()?;
        let clone_id = match self.clone_id()? {
            Some(id) => id,
            None => new_clone_id()?,
        };
        let mut place = self.durable_place_of(remote, &clone_id)?;
        self.take_in(&clone, &mut place, remote, state)?;
        let door = LegacyDoor::new(&clone.driver, &clone.repo);
        let pin = door.fenced()?;
        let refs = tips(&clone.driver, &clone.repo, "refs/fgos/")?;
        let differs = |tip: &String| pin.as_ref().is_none_or(|pin| pin.as_str() != tip);
        let mismatch = || {
            Error::new(
                ErrorCode::StoreLegacyMismatch,
                "legacy ref does not match tracked fence",
            )
        };
        if refs.get(LEGACY_REF).is_some_and(differs) {
            return Err(mismatch());
        }
        let mirrored = format!("refs/fgos/remotes/{remote}/legacy");
        match refs.get(&mirrored) {
            Some(tip) if differs(tip) => warn(&mut state.warnings, mismatch().to_string()),
            Some(tip) => {
                state.tips.insert(mirrored, tip.clone());
            }
            None => (),
        }
        let own: Vec<String> = self.own_writers()?.into_iter().map(|(_, w)| w).collect();
        let overdue = match &paced {
            Some(paced) => self.overdue(paced, now_sec)?,
            None => Vec::new(),
        };
        let due = self.store.due_for_durable(&place.held()?)?;
        // What a lost writer left is carried by whoever declared it, or heard of it.
        let lost: BTreeSet<String> = self
            .store
            .declared_lost()?
            .into_iter()
            .map(|(_, lost)| lost.writer)
            .collect();
        let mut due = with_causes(due, &place.held()?, |batch| {
            own.contains(&batch.writer)
                || lost.contains(&batch.writer)
                // A rewritten line of another clone is for that clone to publish.
                || overdue.contains(&batch.writer) && !rewritten(&batch.events)
        });
        for ledger in self.store.pruned_off_durable()? {
            warn(
                &mut state.warnings,
                format!("store-ledger-pruned: {ledger} was pruned here and cannot go back to git"),
            );
        }
        let mut waiting = BTreeSet::new();
        for wait in self.waiting_for_upgrade(&place, &clone.machine)? {
            warn(
                &mut state.warnings,
                format!(
                    "events written again under {} wait to be published until these machines run this release \
                     (each shows it once linked): {}",
                    wait.writer,
                    wait.machines.into_iter().collect::<Vec<_>>().join(", ")
                ),
            );
            waiting.insert(wait.writer);
        }
        due.retain(|batch| !waiting.contains(&batch.writer));
        place.hold_back(waiting);
        let spacing = paced.as_ref().filter(|_| request.opportunistic);
        if request.no_push {
            left.unpublished = !due.is_empty();
            return self.window_turn(clone, remote, false, state, left);
        }
        let claimed = !due.is_empty();
        if claimed {
            if !self.claim_push(spacing, now_sec)? {
                left.unpublished = true;
                return self.window_turn(clone, remote, false, state, left);
            }
            transfer(&mut state.last_push, remote, || {
                let current = self.clone_id()?.map(|id| format!("{id}:"));
                for refusal in place.take(&due)?.refused {
                    if current
                        .as_ref()
                        .is_some_and(|id| refusal.writer.starts_with(id))
                    {
                        return Err(Error::new(refusal.code, refusal.detail));
                    }
                    // What is carried for another clone, or left of a closed id, stops nothing of the current one.
                    warn(
                        &mut state.warnings,
                        format!("{}: {}", refusal.code.as_str(), refusal.detail),
                    );
                }
                Ok(())
            })?;
        } else if local_tip(&clone.driver, &clone.repo, &clone.machine)?.is_some() {
            transfer(&mut state.last_push, remote, || Ok(()))?;
        }
        match place.publish_legacy() {
            Ok(false) => (),
            sent => {
                transfer(&mut state.last_push, remote, || sent)?;
            }
        }
        // What the push left on the remote, seen as every other clone sees it.
        self.take_in(&clone, &mut place, remote, state)?;
        // A window ledger's events wait for the same spacing as the others.
        let publish =
            claimed || self.window_waiting().is_empty() || self.claim_push(spacing, now_sec)?;
        self.window_turn(clone, remote, publish, state, left)
    }

    /// The window pass of each window ledger, on the remote of this sync. What goes wrong with a ledger's refs is a
    /// warning of that ledger and stops nothing else. While the way back holds the store nothing is done.
    fn window_turn(
        &mut self,
        clone: Clone,
        remote: &str,
        publish: bool,
        state: &mut SyncRecord,
        left: &mut Left,
    ) -> Result<(), Error> {
        if self.windows.is_empty() {
            return Ok(());
        }
        if self.receiving()? {
            let mut place = GitWindows::open(
                clone.driver,
                clone.repo,
                &clone.machine,
                remote,
                fgos_identity::text::iso_utc_secs,
            )?;
            let ledgers: Vec<LedgerId> = self.windows.iter().map(|(id, _)| id.clone()).collect();
            let mut ids = self.former_ids()?;
            ids.extend(self.clone_id()?);
            for ledger in ledgers {
                // Refused before its first pass: with history on the shared ref it is published, deleted and
                // pruned as no window ledger.
                if let Some(why) = self.born_elsewhere(&ledger, remote, &ids)? {
                    warn(&mut state.warnings, why);
                    continue;
                }
                let passed = self
                    .store
                    .window_pass(&ledger, &mut place, publish)
                    .and_then(|passed| {
                        self.announce(&passed.taken.written)?;
                        Ok(passed)
                    });
                match passed {
                    Ok(passed) => {
                        left.window_stored |= passed.taken.stored > 0;
                        for warning in passed.warnings {
                            warn(&mut state.warnings, warning);
                        }
                    }
                    Err(error) => warn(
                        &mut state.warnings,
                        format!("{}: {ledger}: {}", error.code.as_str(), error.detail),
                    ),
                }
            }
        }
        left.unpublished |= !self.window_waiting().is_empty();
        Ok(())
    }

    /// Fetches, checks each mirror against what was taken in before, and writes what they hold and the store does not.
    fn take_in(
        &mut self,
        clone: &Clone,
        place: &mut GitPlace,
        remote: &str,
        state: &mut SyncRecord,
    ) -> Result<(), Error> {
        let taken = transfer(&mut state.last_fetch, remote, || place.refresh())?;
        if let Some(refusal) = place.ref_refusal(&clone.machine) {
            return Err(Error::new(refusal.code, refusal.detail.clone()));
        }
        let mut unusable = Vec::new();
        for (machine, refusal) in place.unusable() {
            unusable.push(machine.to_owned());
            warn(
                &mut state.warnings,
                format!("{}: {}", refusal.code.as_str(), refusal.detail),
            );
        }
        let prefix = format!("refs/fgos/remotes/{remote}/events/");
        // Positions belong to the tips an older release took in, and the tips move below.
        state.positions.clear();
        for (name, tip) in tips(&clone.driver, &clone.repo, &prefix)? {
            let Some(machine) = name.strip_prefix(&prefix) else {
                continue;
            };
            if unusable.iter().any(|m| m == machine) {
                continue;
            }
            if let Some(old) = state.tips.get(&name) {
                if !descends(&clone.driver, &clone.repo, &tip, old)? {
                    let error = Error::new(
                        ErrorCode::StoreMirrorRewound,
                        format!("{name}: cache retained"),
                    );
                    if machine == clone.machine {
                        return Err(error);
                    }
                    warn(&mut state.warnings, error.to_string());
                    continue;
                }
            }
            state.tips.insert(name, tip);
        }
        if let Some(own) = self.clone_id()? {
            // An id this clone closed or left is its own, also where its events are still on the ref.
            let former = self.former_ids()?;
            if place
                .clones_on(&clone.machine)
                .iter()
                .any(|o| *o != own && !former.contains(o))
            {
                warn(
                    &mut state.warnings,
                    format!(
                        "store-machine-ref-shared: git config fgos.machineId <other-id> ({prefix}{})",
                        clone.machine
                    ),
                );
            }
        }
        let events = self.lacking(place, &taken.held)?;
        if !events.is_empty() {
            self.receive(&events)?;
        }
        let mut skipped: Vec<Skipped> = taken.refused.into_iter().map(Into::into).collect();
        self.note_durable(&taken.held, &mut skipped)?;
        let refs = tips(&clone.driver, &clone.repo, "refs/fgos/")?;
        Summary::of(place, &clone.machine, place_summary::mirrors(&refs, remote))
            .keep(&self.local.layout);
        Ok(())
    }
}

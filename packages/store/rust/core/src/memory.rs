//! One adapter per port that keeps everything in memory: the reference each port's suite is first run against, and
//! the stand-in a test puts where a machine, a remote or a link would be.
use crate::{
    declaration::{Declarations, LedgerPolicy},
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    floor::Floor,
    ledger::{ledger_of, stream_key, LedgerId},
    lost::is_statement,
    order::{Position, Positions},
    ports::{
        clock::{Clock, Randomness},
        durable::{Batch, DurablePlace, Refusal, Taken},
        ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
        local::{Group, Kept, LocalStorage, Stamped},
        lock::{Lock, LockGuard},
        peers::{Message, Peers, Received},
        window::{Listing, WindowContent, WindowName, WindowPlace, WindowRef},
    },
    state::{FoldRule, Query, Row},
    store::{Ports, Store},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Condvar, Mutex, MutexGuard,
    },
    time::Duration,
};

fn held_lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

type Events = BTreeMap<(String, u64), Envelope>;

/// The unbroken run of `writer` above `from`.
fn run_above(events: &Events, writer: &str, from: u64) -> u64 {
    let mut high = from;
    while events.contains_key(&(writer.to_owned(), high + 1)) {
        high += 1;
    }
    high
}

fn run_from(events: &Events, writer: &str, from: u64, limit: usize) -> Vec<Envelope> {
    (from..)
        .map_while(|seq| events.get(&(writer.to_owned(), seq)).cloned())
        .take(limit)
        .collect()
}

#[derive(Debug, Clone, Default)]
struct KeptRows {
    rule_version: u32,
    covers: Positions,
    rows: BTreeMap<String, Row>,
    damaged: bool,
}

#[derive(Debug, Clone, Default)]
struct Disk {
    clone_id: Option<String>,
    events: Events,
    set_aside: Vec<Envelope>,
    states: BTreeMap<(LedgerId, String), KeptRows>,
    floors: BTreeMap<LedgerId, Floor>,
    policies: BTreeMap<LedgerId, LedgerPolicy>,
    notes: BTreeMap<String, Value>,
}

/// Every clone of one `MemoryStorage` is a handle on the same store.
#[derive(Clone, Default)]
pub struct MemoryStorage(Arc<Mutex<Disk>>);

impl MemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
    /// Makes the kept state of one fold read as damaged.
    pub fn damage(&self, ledger: &LedgerId, fold: &str) {
        if let Some(kept) = held_lock(&self.0)
            .states
            .get_mut(&(ledger.clone(), fold.to_owned()))
        {
            kept.damaged = true;
        }
    }
}

impl LocalStorage for MemoryStorage {
    fn clone_id(&self) -> Result<Option<String>, Error> {
        Ok(held_lock(&self.0).clone_id.clone())
    }
    fn ledgers(&self) -> Result<Vec<LedgerId>, Error> {
        let disk = held_lock(&self.0);
        let mut ledgers: BTreeSet<LedgerId> = disk.floors.keys().cloned().collect();
        for event in disk.events.values() {
            ledgers.insert(LedgerId::parse(&event.stream)?);
        }
        Ok(ledgers.into_iter().collect())
    }
    fn held(&self, ledger: &LedgerId) -> Result<Positions, Error> {
        let disk = held_lock(&self.0);
        let mut held = disk
            .floors
            .get(ledger)
            .map(|f| f.covers.clone())
            .unwrap_or_default();
        let writers: BTreeSet<&String> = disk
            .events
            .keys()
            .map(|(writer, _)| writer)
            .filter(|writer| ledger_of(writer) == Some(ledger.as_str()))
            .chain(held.keys())
            .collect();
        let raised: Vec<(String, u64)> = writers
            .into_iter()
            .map(|w| {
                let from = held.get(w).copied().unwrap_or(0);
                (w.clone(), run_above(&disk.events, w, from))
            })
            .filter(|(_, high)| *high > 0)
            .collect();
        held.extend(raised);
        Ok(held)
    }
    fn events(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        Ok(held_lock(&self.0)
            .events
            .values()
            .filter(|e| e.stream == ledger.as_str())
            .cloned()
            .collect())
    }
    fn events_from(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error> {
        Ok(run_from(&held_lock(&self.0).events, writer, from, limit))
    }
    fn set_aside(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        Ok(held_lock(&self.0)
            .set_aside
            .iter()
            .filter(|e| e.stream == ledger.as_str())
            .cloned()
            .collect())
    }
    fn statements(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        let mut events = self.events(ledger)?;
        events.retain(|e| is_statement(&e.event_type));
        Ok(events)
    }
    fn events_above(&self, ledger: &LedgerId, covers: &Positions) -> Result<Vec<Envelope>, Error> {
        let mut events = self.events(ledger)?;
        events.retain(|e| e.seq > covers.get(&stream_key(e)).copied().unwrap_or(0));
        Ok(events)
    }
    fn latest_within(
        &self,
        ledger: &LedgerId,
        covers: &Positions,
    ) -> Result<Option<Stamped>, Error> {
        Ok(self
            .events(ledger)?
            .into_iter()
            .filter(|e| e.seq <= covers.get(&stream_key(e)).copied().unwrap_or(0))
            .map(|e| (e.ts, e.origin, e.seq))
            .max())
    }
    fn kept(&self, ledger: &LedgerId, fold: &str) -> Result<Kept, Error> {
        Ok(
            match held_lock(&self.0)
                .states
                .get(&(ledger.clone(), fold.to_owned()))
            {
                None => Kept::Absent,
                Some(kept) if kept.damaged => Kept::Damaged,
                Some(kept) => Kept::Present {
                    rule_version: kept.rule_version,
                    covers: kept.covers.clone(),
                },
            },
        )
    }
    fn row(&self, ledger: &LedgerId, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        Ok(held_lock(&self.0)
            .states
            .get(&(ledger.clone(), fold.to_owned()))
            .and_then(|kept| kept.rows.get(key).cloned()))
    }
    fn rows(&self, ledger: &LedgerId, fold: &str, query: &Query) -> Result<Vec<Row>, Error> {
        let disk = held_lock(&self.0);
        let kept = disk.states.get(&(ledger.clone(), fold.to_owned()));
        Ok(query.answer(kept.into_iter().flat_map(|k| k.rows.values().cloned())))
    }
    fn floor(&self, ledger: &LedgerId) -> Result<Option<Floor>, Error> {
        Ok(held_lock(&self.0).floors.get(ledger).cloned())
    }
    fn policy(&self, ledger: &LedgerId) -> Result<Option<LedgerPolicy>, Error> {
        Ok(held_lock(&self.0).policies.get(ledger).copied())
    }
    fn note(&self, name: &str) -> Result<Option<Value>, Error> {
        Ok(held_lock(&self.0).notes.get(name).cloned())
    }
    fn notes(&self, prefix: &str) -> Result<Vec<(String, Value)>, Error> {
        Ok(held_lock(&self.0)
            .notes
            .iter()
            .filter(|(name, _)| name.starts_with(prefix))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect())
    }
    fn commit(&mut self, group: Group) -> Result<(), Error> {
        let mut disk = held_lock(&self.0);
        let mut next = disk.clone();
        if let Some(id) = group.clone_id {
            next.clone_id = Some(id);
        }
        for position in group.remove {
            next.events.remove(&position);
        }
        for event in group.events {
            let position = (stream_key(&event), event.seq);
            match next.events.get(&position) {
                Some(held) if held.h != event.h => {
                    return Err(Error::new(
                        ErrorCode::StoreSeqConflict,
                        "two hashes at one stream position",
                    ))
                }
                _ => {
                    next.events.insert(position, event);
                }
            }
        }
        for event in group.set_aside {
            if !next.set_aside.iter().any(|e| e.h == event.h) {
                next.set_aside.push(event);
            }
        }
        for change in group.states {
            let kept = next.states.entry((change.ledger, change.fold)).or_default();
            if change.reset {
                kept.rows.clear();
                kept.damaged = false;
            }
            kept.rule_version = change.rule_version;
            kept.covers = change.covers;
            for key in change.remove {
                kept.rows.remove(&key);
            }
            for row in change.put {
                kept.rows.insert(row.key.clone(), row);
            }
        }
        if let Some(floor) = group.floor {
            next.events.retain(|(writer, seq), _| {
                floor.covers.get(writer).is_none_or(|covered| seq > covered)
            });
            next.floors.insert(floor.ledger.clone(), floor);
        }
        next.policies.extend(group.declarations);
        for (name, value) in group.notes {
            match value {
                Some(value) => next.notes.insert(name, value),
                None => next.notes.remove(&name),
            };
        }
        *disk = next;
        Ok(())
    }
}

/// A lock between the handles cloned from one value, with a bounded wait.
#[derive(Clone)]
pub struct MemoryLock {
    taken: Arc<(Mutex<bool>, Condvar)>,
    wait: Duration,
}

impl Default for MemoryLock {
    fn default() -> Self {
        Self::waiting(Duration::from_secs(5))
    }
}

impl MemoryLock {
    pub fn waiting(wait: Duration) -> Self {
        Self {
            taken: Arc::default(),
            wait,
        }
    }
}

struct MemoryGuard<'a>(&'a MemoryLock);
impl LockGuard for MemoryGuard<'_> {}
impl Drop for MemoryGuard<'_> {
    fn drop(&mut self) {
        *held_lock(&self.0.taken.0) = false;
        self.0.taken.1.notify_one();
    }
}

impl Lock for MemoryLock {
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error> {
        let (mut taken, timeout) = self
            .taken
            .1
            .wait_timeout_while(held_lock(&self.taken.0), self.wait, |taken| *taken)
            .unwrap_or_else(|e| e.into_inner());
        if timeout.timed_out() {
            return Err(Error::new(
                ErrorCode::StoreLockTimeout,
                "lock wait exhausted",
            ));
        }
        *taken = true;
        Ok(Box::new(MemoryGuard(self)))
    }
}

/// A clock that moves only when it is told to; it starts at 2026-01-01.
#[derive(Clone, Default)]
pub struct ManualClock(Arc<AtomicU64>);

impl ManualClock {
    pub fn advance(&self, millis: u64) {
        self.0.fetch_add(millis, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn day(&self) -> u64 {
        // Its timestamps start at 2026-01-01, day 20454.
        20_454 + self.millis() / 86_400_000
    }

    fn timestamp(&self) -> String {
        let ms = self.millis();
        let (mut year, mut month, mut day) = (2026, 1, ms / 86_400_000);
        loop {
            let length = match month {
                2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
                2 => 28,
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            if day < length {
                break;
            }
            day -= length;
            month += 1;
            if month > 12 {
                (year, month) = (year + 1, 1);
            }
        }
        format!(
            "{year}-{month:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
            day + 1,
            ms / 3_600_000 % 24,
            ms / 60_000 % 60,
            ms / 1000 % 60,
            ms % 1000
        )
    }
    fn millis(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Repeatable "randomness": two values with different seeds never give the same bytes.
#[derive(Clone)]
pub struct SeededRandom {
    seed: u64,
    calls: Arc<AtomicU64>,
}

impl SeededRandom {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            calls: Arc::default(),
        }
    }
}

impl Randomness for SeededRandom {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Error> {
        for chunk in bytes.chunks_mut(32) {
            let call = self.calls.fetch_add(1, Ordering::SeqCst);
            let digest = Sha256::digest([self.seed.to_le_bytes(), call.to_le_bytes()].concat());
            chunk.copy_from_slice(&digest[..chunk.len()]);
        }
        Ok(())
    }
}

#[derive(Default)]
struct Far {
    events: Events,
    down: bool,
}

/// A durable place held in memory, without git. `client` gives another clone's view of the same far side.
#[derive(Default)]
pub struct MemoryPlace {
    far: Arc<Mutex<Far>>,
    known: Events,
}

impl MemoryPlace {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn client(&self) -> Self {
        Self {
            far: self.far.clone(),
            known: Events::new(),
        }
    }
    pub fn set_down(&self, down: bool) {
        held_lock(&self.far).down = down;
    }
    fn reach(&self) -> Result<MutexGuard<'_, Far>, Error> {
        let far = held_lock(&self.far);
        if far.down {
            return Err(Error::new(
                ErrorCode::StoreIo,
                "the place cannot be reached",
            ));
        }
        Ok(far)
    }
}

fn positions_of(events: &Events) -> Positions {
    let mut positions = Positions::new();
    for (writer, seq) in events.keys() {
        let high = positions.entry(writer.clone()).or_default();
        *high = (*high).max(*seq);
    }
    positions
}

fn prerequisites(event: &Envelope) -> impl Iterator<Item = Position> + '_ {
    let own = (event.seq > 1).then(|| (stream_key(event), event.seq - 1));
    event
        .seen
        .iter()
        .map(|(writer, seq)| (writer.clone(), *seq))
        .chain(own)
}

/// Why `batch` cannot continue what is held, before what it was written after is looked at.
fn misfit(held: &Events, batch: &Batch) -> Option<Refusal> {
    let refusal = |code, detail: &str, missing| {
        Some(Refusal {
            writer: batch.writer.clone(),
            code,
            detail: detail.into(),
            missing,
        })
    };
    let first = batch.events.first()?.seq;
    for (index, event) in batch.events.iter().enumerate() {
        if event.validate().is_err()
            || stream_key(event) != batch.writer
            || event.seq != first + index as u64
        {
            return refusal(
                ErrorCode::StoreIntegrity,
                "not one unbroken run",
                Vec::new(),
            );
        }
        if held
            .get(&(batch.writer.clone(), event.seq))
            .is_some_and(|held| held.h != event.h)
        {
            return refusal(
                ErrorCode::StoreSeqConflict,
                "another event is held at this number",
                Vec::new(),
            );
        }
    }
    let high = run_above(held, &batch.writer, 0);
    if first > high + 1 {
        let missing = vec![(batch.writer.clone(), first - 1)];
        return refusal(
            ErrorCode::StoreChainGap,
            "does not continue what is held",
            missing,
        );
    }
    None
}

impl DurablePlace for MemoryPlace {
    fn take(&mut self, batches: &[Batch]) -> Result<Taken, Error> {
        let mut far = self.reach()?;
        let mut taken = Taken::default();
        let mut candidates: Vec<&Batch> = Vec::new();
        for batch in batches {
            match misfit(&far.events, batch) {
                Some(refusal) => taken.refused.push(refusal),
                None => candidates.push(batch),
            }
        }
        loop {
            // Everything of the candidates that can be written after what is there, in any order.
            let mut after = far.events.clone();
            let mut pending: Vec<&Envelope> = candidates.iter().flat_map(|b| &b.events).collect();
            loop {
                let count = pending.len();
                pending.retain(|event| {
                    let ready = prerequisites(event)
                        .all(|(writer, seq)| after.contains_key(&(writer, seq)));
                    if ready {
                        after.insert((stream_key(event), event.seq), (*event).clone());
                    }
                    !ready
                });
                if pending.len() == count {
                    break;
                }
            }
            if pending.is_empty() {
                far.events = after;
                break;
            }
            candidates.retain(|batch| {
                let missing: BTreeSet<Position> = batch
                    .events
                    .iter()
                    .flat_map(prerequisites)
                    .filter(|position| !after.contains_key(position))
                    .filter(|position| position.0 != batch.writer)
                    .collect();
                let waits = pending.iter().any(|e| stream_key(e) == batch.writer);
                if waits {
                    taken.refused.push(Refusal {
                        writer: batch.writer.clone(),
                        code: ErrorCode::StoreGap,
                        detail: "written after events the place lacks".into(),
                        missing: missing.into_iter().collect(),
                    });
                }
                !waits
            });
        }
        let high = positions_of(&far.events);
        for batch in batches {
            if let Some(number) = high.get(&batch.writer) {
                taken.held.insert(batch.writer.clone(), *number);
            }
        }
        let learnt = far.events.clone();
        drop(far);
        self.known = learnt;
        Ok(taken)
    }
    fn held(&self) -> Result<Positions, Error> {
        Ok(positions_of(&self.known))
    }
    fn refresh(&mut self) -> Result<Taken, Error> {
        let learnt = self.reach()?.events.clone();
        self.known = learnt;
        Ok(Taken {
            held: self.held()?,
            refused: Vec::new(),
        })
    }
    fn give(&self, writer: &str, from: u64, limit: usize) -> Result<Vec<Envelope>, Error> {
        Ok(run_from(&self.known, writer, from, limit))
    }
}

/// The content of one window ref and how often it was appended to.
type Held = (WindowContent, u64);

#[derive(Default)]
struct FarWindows {
    refs: BTreeMap<WindowName, Held>,
    appends: u64,
    down: bool,
}

/// A window place held in memory. `client` gives another machine's view of the same far side.
pub struct MemoryWindow {
    far: Arc<Mutex<FarWindows>>,
    mirror: BTreeMap<WindowName, Held>,
    machine: String,
}

fn listing_of(refs: &BTreeMap<WindowName, Held>, ledger: &LedgerId) -> Listing {
    let slug = ledger.as_str().strip_prefix("project:");
    Listing {
        refs: refs
            .iter()
            .filter(|(name, _)| slug == Some(name.slug.as_str()))
            .map(|(name, (_, revision))| WindowRef {
                name: name.clone(),
                tip: revision.to_string(),
            })
            .collect(),
        refused: Vec::new(),
    }
}

impl MemoryWindow {
    pub fn new(machine: &str) -> Self {
        Self {
            far: Arc::default(),
            mirror: BTreeMap::new(),
            machine: machine.to_owned(),
        }
    }
    pub fn client(&self, machine: &str) -> Self {
        Self {
            far: self.far.clone(),
            mirror: BTreeMap::new(),
            machine: machine.to_owned(),
        }
    }
    pub fn set_down(&self, down: bool) {
        held_lock(&self.far).down = down;
    }
    /// The refs on the far side, as an onlooker sees them.
    pub fn far(&self) -> Vec<(WindowName, WindowContent)> {
        held_lock(&self.far)
            .refs
            .iter()
            .map(|(name, (content, _))| (name.clone(), content.clone()))
            .collect()
    }
    fn reach(far: &Mutex<FarWindows>) -> Result<MutexGuard<'_, FarWindows>, Error> {
        let far = held_lock(far);
        if far.down {
            return Err(Error::new(
                ErrorCode::StoreIo,
                "the place cannot be reached",
            ));
        }
        Ok(far)
    }
}

impl WindowPlace for MemoryWindow {
    fn machine(&self) -> &str {
        &self.machine
    }
    fn refresh(&mut self, ledger: &LedgerId) -> Result<Listing, Error> {
        self.mirror = Self::reach(&self.far)?.refs.clone();
        Ok(listing_of(&self.mirror, ledger))
    }
    fn mirrored(&self, ledger: &LedgerId) -> Result<Listing, Error> {
        Ok(listing_of(&self.mirror, ledger))
    }
    fn read(&self, reference: &WindowRef) -> Result<WindowContent, Error> {
        match self.mirror.get(&reference.name) {
            Some((content, revision)) if revision.to_string() == reference.tip => {
                Ok(content.clone())
            }
            _ => Err(invalid("no such window ref is mirrored")),
        }
    }
    fn append(
        &mut self,
        ledger: &LedgerId,
        end_day: u64,
        snapshot: Option<&Floor>,
        events: &[Envelope],
    ) -> Result<WindowRef, Error> {
        let name = WindowName::new(ledger, end_day, &self.machine)?;
        let mut far = Self::reach(&self.far)?;
        if snapshot.is_none() && !far.refs.contains_key(&name) {
            return Err(invalid("a window ref starts with a snapshot"));
        }
        far.appends += 1;
        let revision = far.appends;
        let held = far.refs.entry(name.clone()).or_insert_with(|| {
            let empty = WindowContent {
                snapshots: Vec::new(),
                events: Vec::new(),
            };
            (empty, revision)
        });
        held.0.snapshots.extend(snapshot.cloned());
        held.0.events.extend_from_slice(events);
        held.1 = revision;
        self.mirror.insert(name.clone(), held.clone());
        Ok(WindowRef {
            name,
            tip: revision.to_string(),
        })
    }
    fn delete(&mut self, reference: &WindowRef) -> Result<bool, Error> {
        let mut far = Self::reach(&self.far)?;
        match far.refs.get(&reference.name) {
            Some((_, revision)) if revision.to_string() != reference.tip => return Ok(false),
            _ => far.refs.remove(&reference.name),
        };
        self.mirror.remove(&reference.name);
        Ok(true)
    }
}

#[derive(Default)]
struct Net {
    links: BTreeSet<(String, String)>,
    inbox: BTreeMap<String, Vec<(String, String)>>,
}

/// Links between named endpoints. A message is carried as its wire text.
#[derive(Clone, Default)]
pub struct MemoryNet(Arc<Mutex<Net>>);

fn pair(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.into(), b.into())
    } else {
        (b.into(), a.into())
    }
}

impl MemoryNet {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn endpoint(&self, name: &str) -> MemoryPeer {
        MemoryPeer {
            net: self.clone(),
            name: name.into(),
        }
    }
    pub fn link(&self, a: &str, b: &str) {
        held_lock(&self.0).links.insert(pair(a, b));
    }
    pub fn cut(&self, a: &str, b: &str) {
        held_lock(&self.0).links.remove(&pair(a, b));
    }
}

pub struct MemoryPeer {
    net: MemoryNet,
    name: String,
}

impl Peers for MemoryPeer {
    fn linked(&self) -> Result<Vec<String>, Error> {
        Ok(held_lock(&self.net.0)
            .links
            .iter()
            .filter_map(|(a, b)| {
                if *a == self.name {
                    Some(b.clone())
                } else {
                    (*b == self.name).then(|| a.clone())
                }
            })
            .collect())
    }
    fn send(&mut self, to: &str, message: &Message) -> Result<(), Error> {
        let wire = serde_json::to_string(message).map_err(|e| invalid(e.to_string()))?;
        let mut net = held_lock(&self.net.0);
        if net.links.contains(&pair(&self.name, to)) {
            net.inbox
                .entry(to.into())
                .or_default()
                .push((self.name.clone(), wire));
        }
        Ok(())
    }
    fn receive(&mut self) -> Result<Vec<Received>, Error> {
        let arrived = held_lock(&self.net.0)
            .inbox
            .remove(&self.name)
            .unwrap_or_default();
        arrived
            .into_iter()
            .map(|(from, wire)| {
                let message = serde_json::from_str(&wire).map_err(|e| invalid(e.to_string()))?;
                Ok(Received { from, message })
            })
            .collect()
    }
}

/// One clone's store in memory, open for writing: what a component's test is handed where the program's entry would
/// hand it a ledger of a real clone.
#[derive(Clone)]
pub struct MemoryClone(Rc<RefCell<Store>>);

impl MemoryClone {
    /// `documents` are declaration documents; `seed` makes the clone id differ from other clones'.
    pub fn new(documents: &[&str], seed: u64) -> Result<Self, Error> {
        Self::with_rules(documents, Vec::new(), seed)
    }

    /// A clone that keeps state by `rules`.
    pub fn with_rules(
        documents: &[&str],
        rules: Vec<Box<dyn FoldRule>>,
        seed: u64,
    ) -> Result<Self, Error> {
        let mut declarations = Declarations::new();
        for document in documents {
            declarations.add_document(document)?;
        }
        let ports = Ports {
            local: Box::new(MemoryStorage::new()),
            lock: Box::new(MemoryLock::default()),
            clock: Box::new(ManualClock::default()),
            random: Box::new(SeededRandom::new(seed)),
        };
        let store = Store::open_for_writing(
            ports,
            declarations,
            rules,
            "memory",
            Box::new(|text: &str| text.to_owned()),
        )?;
        Ok(Self(Rc::new(RefCell::new(store))))
    }

    pub fn ledger(&self, name: &str) -> Result<MemoryLedger, Error> {
        Ok(MemoryLedger {
            store: self.0.clone(),
            id: LedgerId::parse(name)?,
        })
    }

    /// Writes events another clone wrote.
    pub fn receive(&self, events: &[Envelope]) -> Result<(), Error> {
        self.0.borrow_mut().receive(events).map(drop)
    }

    /// Both clones end with every event of the two.
    pub fn exchange(&self, other: &MemoryClone) -> Result<(), Error> {
        for (from, to) in [(self, other), (other, self)] {
            let held = to.0.borrow().held()?;
            let events = from.0.borrow().outgoing(&held)?;
            if !events.is_empty() {
                to.receive(&events)?;
            }
        }
        Ok(())
    }
}

/// One ledger of a [`MemoryClone`].
pub struct MemoryLedger {
    store: Rc<RefCell<Store>>,
    id: LedgerId,
}

impl Ledger for MemoryLedger {
    fn id(&self) -> &LedgerId {
        &self.id
    }
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        self.store.borrow_mut().ledger(&self.id)?.append(events)
    }
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        self.store
            .borrow_mut()
            .ledger(&self.id)?
            .append_after(read_to, check)
    }
    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        self.store.borrow_mut().ledger(&self.id)?.read(after)
    }
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        self.store.borrow_mut().ledger(&self.id)?.get(fold, key)
    }
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        self.store
            .borrow_mut()
            .ledger(&self.id)?
            .select(fold, query)
    }
}

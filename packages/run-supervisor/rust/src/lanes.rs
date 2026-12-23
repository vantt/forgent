//! The machine's seat pools, one directory of held locks `<lockRoot>/<pool>/<k>.lock` each: the agent seats and the
//! release gate pool.
//!
//! The supervisor of a top-level worker seat and of a lead or planner head takes a seat before it launches the
//! agent and keeps it until it exits; the kernel frees the lock with the process, so a crashed supervisor frees
//! its seat. Workers sit in [`WORKER_POOL`], leads and planners in [`HEAD_POOL`], and both count against one
//! number: the machine's level, or with no level the worker ceiling of the envelope (`lanes.ceiling`; this crate
//! reads no config). Other head sessions and nested dispatches take none. A release gate takes a seat of
//! [`GATE_POOL`] instead, so it never shares one with an agent. See docs/platform/run-supervisor/spec.md section
//! 5.4.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fgos_holder_lock::{
    acquire, holders, probe, Acquire, Handle, HoldersList, Mode, Probe, Resource, Wait,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::machine_capacity::{self, held_seats};
pub use crate::machine_capacity::{HEAD_POOL, WORKER_POOL};

/// How long a full pool sleeps between two sweeps of its seats.
const RETRY_STEP: Duration = Duration::from_millis(25);

/// The pool of the machine's release gates, one per release check or release run.
pub const GATE_POOL: &str = "gate";

/// The personas whose head sessions take a seat.
pub const HEAD_PERSONAS: [&str; 2] = ["lead", "planner"];

/// The seat kind of a worker; a head's kind is its persona.
pub const WORKER_KIND: &str = "worker";

/// The lane settings an envelope carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaneConfig {
    /// Pool size; `None` is unarmed.
    pub ceiling: Option<u64>,
    /// How long a full pool is waited on, in milliseconds; 0 for a head.
    pub wait_ms: u64,
    /// The project the seat is for; empty when the envelope names none.
    pub project: String,
    /// [`WORKER_KIND`] or a persona of [`HEAD_PERSONAS`].
    pub kind: String,
    /// The head takes over from one that is about to end, so it is seated above the level when needed.
    pub replaces: bool,
}

/// The persona of a session that takes a seat, `None` for any other session.
pub fn head_persona_of(session: &Value) -> Option<&str> {
    session["persona"]
        .as_str()
        .filter(|persona| HEAD_PERSONAS.contains(persona))
}

/// The lane settings of `envelope`, or `None` when it takes no seat: no `lanes` field, or a head session of a
/// persona outside [`HEAD_PERSONAS`].
pub fn config_of(envelope: &Value) -> Option<LaneConfig> {
    let lanes = envelope.get("lanes").filter(|l| l.is_object())?;
    let session = envelope.get("session").filter(|s| !s.is_null());
    let kind = match session {
        Some(session) => head_persona_of(session)?,
        None => WORKER_KIND,
    };
    Some(LaneConfig {
        ceiling: lanes["ceiling"].as_u64(),
        wait_ms: match session {
            Some(_) => 0,
            None => lanes["waitMs"].as_u64().unwrap_or(0),
        },
        project: lanes["project"].as_str().unwrap_or_default().to_string(),
        kind: kind.to_string(),
        replaces: lanes["replaces"].as_bool().unwrap_or(false),
    })
}

/// The name of the project of `main_root` on a seat: its Identity project id, else the checkout path.
pub fn project_of(main_root: &Path) -> String {
    let (state_root, _) = fgos_holder_lock::state_root();
    fgos_identity::project::project_info(&state_root, main_root)
        .map(|project| project.id)
        .unwrap_or_else(|_| main_root.display().to_string())
}

/// A lane held by this process; dropping it frees the seat. `None` when nothing was taken.
#[derive(Debug)]
pub enum Lane {
    /// No lane: unarmed pool or an attempt that takes none. No file was touched.
    None,
    /// Seat `k` is held.
    Held {
        /// The seat number.
        k: u64,
        /// The lock; closed on drop.
        _handle: Handle,
    },
}

/// Why no lane was taken.
#[derive(Debug, PartialEq, Eq)]
pub enum TakeError {
    /// Every seat of the pool stayed held for the whole wait.
    PoolFull(LanePoolFull),
    /// The lock driver cannot lock at all, or the seat directory cannot be made.
    Unavailable(String),
}

/// Every one of `ceiling` seats is held.
#[derive(Debug, PartialEq, Eq)]
pub struct LanePoolFull {
    /// The pool size.
    pub ceiling: u64,
}

fn pool_dir(lock_root: &Path, pool: &str) -> PathBuf {
    lock_root.join(pool)
}

fn seat(lock_root: &Path, pool: &str, k: u64) -> Resource {
    Resource::new(pool, pool_dir(lock_root, pool).join(format!("{k}.lock")))
}

/// One sweep over seats `0..ceiling` of `pool`: the first one that locks, `None` when all are held.
fn sweep(lock_root: &Path, pool: &str, ceiling: u64) -> Result<Option<Lane>, TakeError> {
    for k in 0..ceiling {
        match acquire(&seat(lock_root, pool, k), Mode::Ex, Wait::Try, 0) {
            Acquire::Acquired(handle) => return Ok(Some(Lane::Held { k, _handle: handle })),
            Acquire::Held { .. } | Acquire::Timeout { .. } => {}
            Acquire::Unavailable { reason, detail } => {
                return Err(TakeError::Unavailable(format!(
                    "{}: {detail}",
                    reason.as_str()
                )))
            }
        }
    }
    Ok(None)
}

/// Take the first free seat of `pool` out of `ceiling`, waiting at most `wait_ms` for one to free.
/// `ceiling` `None` is unarmed: `Lane::None`, no file touched. No level and no order: this is the gate pool's take;
/// an agent is seated by [`take_seat`].
pub fn take(
    lock_root: &Path,
    pool: &str,
    ceiling: Option<u64>,
    wait_ms: u64,
) -> Result<Lane, TakeError> {
    let Some(ceiling) = ceiling else {
        return Ok(Lane::None);
    };
    std::fs::create_dir_all(pool_dir(lock_root, pool))
        .map_err(|why| TakeError::Unavailable(format!("pool directory {pool}: {why}")))?;
    let deadline = Instant::now() + Duration::from_millis(wait_ms);
    loop {
        if let Some(lane) = sweep(lock_root, pool, ceiling)? {
            return Ok(lane);
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(TakeError::PoolFull(LanePoolFull { ceiling }));
        }
        std::thread::sleep(RETRY_STEP.min(deadline - now));
    }
}

/// The processes holding the seats of `pool`, when every one of its `ceiling` seats is held; `None` when a seat is
/// free or a seat's holders cannot be listed. Read-only: nothing is created or locked for good.
pub fn holders_of_full_pool(
    lock_root: &Path,
    pool: &str,
    ceiling: u64,
) -> Option<Vec<fgos_process::facts::ProcTuple>> {
    let mut all = Vec::new();
    for k in 0..ceiling {
        match holders(&seat(lock_root, pool, k)) {
            Ok(HoldersList::List(list)) if !list.is_empty() => all.extend(list),
            _ => return None,
        }
    }
    Some(all)
}

/// The part of the lane wait an armed envelope's deadlines include that a seat did not spend: the envelope
/// carries `softAt` as if the whole wait were spent, so the supervisor takes this much back once it holds its
/// lane. Zero for an unarmed pool or an envelope without `lanes`, which carry no wait in their deadlines.
pub fn unused_wait(envelope: &Value, waited: Duration) -> Duration {
    match config_of(envelope) {
        Some(LaneConfig {
            ceiling: Some(_),
            wait_ms,
            ..
        }) => Duration::from_millis(wait_ms).saturating_sub(waited),
        _ => Duration::ZERO,
    }
}

// ---- the agent seats ------------------------------------------------------------------------------

/// The one lock a seat decision is made under; also held by the writers of the capacity files.
const DOOR: &str = "lane-door";
/// How long the door is waited for, apart from the seat's own wait.
const DOOR_WAIT_MS: u64 = 5_000;
/// How long a waiting taker sleeps between two tries.
const SEAT_RETRY_STEP: Duration = Duration::from_secs(1);
/// A read-only probe holds a free seat's lock for an instant, so a sweep the count allows is repeated this often.
const RESWEEPS: u32 = 5;
/// The most seats a pool is ever swept over.
const SEAT_CAP: u64 = 4096;
/// How long a worker's marker counts after its last try.
pub const WORKER_FRESH_MS: u64 = 10_000;
/// How long a head's marker counts when its own launch writes it.
pub const HEAD_FRESH_MS: u64 = 180_000;
const WAITING_DIR: &str = "seat-waiting";
const WAITING_SUFFIX: &str = ".waiting.json";
const RECORD_CAP: u64 = 16 * 1024;

/// What adopt records when the agent it re-owns was seated over the pool's limit: it is already running and is
/// never ended for a seat.
pub const POOL_OVER: &str = "lane-pool-over";

/// Who asks for a seat.
#[derive(Debug, Clone, Copy)]
pub struct SeatRequest<'a> {
    pub project: &'a str,
    /// [`WORKER_KIND`] or a persona of [`HEAD_PERSONAS`].
    pub kind: &'a str,
    /// A head's Identity role; a worker has none.
    pub role: Option<&'a str>,
    pub attempt_id: &'a str,
    /// The worker ceiling, which bounds workers while the machine has no level.
    pub ceiling: u64,
    /// Seated above the limit when needed.
    pub replaces: bool,
}

impl SeatRequest<'_> {
    fn head(&self) -> bool {
        self.kind != WORKER_KIND
    }

    fn id(&self) -> String {
        waiter_id(self.project, self.role.unwrap_or(self.attempt_id))
    }
}

/// Why a waiter was not seated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RefusedBy {
    /// The level (or with none the ceiling) leaves no seat of its kind.
    Level,
    /// A seat is free, but another project is ahead.
    Order,
    /// The machine is below a memory or disk floor; such a waiter is not ranked.
    Floor,
}

/// A waiting marker, `<lockRoot>/seat-waiting/<id>.waiting.json`. Times are epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Waiter {
    pub project: String,
    pub kind: String,
    pub role: Option<String>,
    pub attempt_id: String,
    /// Since when it waits; kept while the marker exists.
    pub since: u64,
    /// Other projects count the marker up to this instant.
    pub fresh_until: u64,
    pub refused_by: RefusedBy,
}

impl Waiter {
    fn head(&self) -> bool {
        self.kind != WORKER_KIND
    }
}

/// Why no seat was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeatError {
    /// The pool has no seat for the asker now; `by` is `None` when the door stayed busy.
    Refused { by: Option<RefusedBy>, why: String },
    /// The lock driver cannot lock, or a pool cannot be read.
    Unavailable(String),
}

/// The bound on the seats right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Limit {
    /// The machine's level: workers and heads together.
    Level(u64),
    /// No level: workers up to their ceiling, heads unbounded.
    Fixed(u64),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Held {
    workers: u64,
    heads: u64,
    /// A seat whose holder names no project counts only in the two totals.
    by_project: BTreeMap<String, u64>,
}

impl Held {
    fn total(&self) -> u64 {
        self.workers.saturating_add(self.heads)
    }

    /// Whether the limit leaves a seat of this kind, whoever waits.
    fn room(&self, limit: Limit, head: bool) -> bool {
        match limit {
            Limit::Level(level) if head => self.total() < level && self.heads < (level / 2).max(1),
            // One seat is always free for a worker while no worker holds one.
            Limit::Level(level) => self.total() < level || self.workers == 0,
            Limit::Fixed(_) if head => true,
            Limit::Fixed(ceiling) => self.workers < ceiling,
        }
    }

    fn free(&self, limit: Limit) -> u64 {
        match limit {
            Limit::Level(level) => level
                .saturating_sub(self.total())
                .max(u64::from(self.workers == 0)),
            Limit::Fixed(ceiling) => ceiling.saturating_sub(self.workers),
        }
    }

    /// Seats a level leaves for heads: what it leaves at all, within the heads' half.
    fn free_for_heads(&self, level: u64) -> u64 {
        level
            .saturating_sub(self.total())
            .min((level / 2).max(1).saturating_sub(self.heads))
    }
}

/// One asker of [`decide`].
#[derive(Debug, Clone, Copy)]
struct Asker<'a> {
    project: &'a str,
    head: bool,
    since: u64,
}

/// Whether the asker may sit down. Projects with a waiter that could sit down now are ranked by seats held, then
/// by the oldest wait; a project takes a seat only when its rank is below the number of free seats. Under a level a
/// head must also rank below the seats free for heads, among the projects with such a head waiter.
fn decide(
    limit: Limit,
    held: &Held,
    others: &[Waiter],
    asker: Asker,
    now: u64,
) -> Result<(), RefusedBy> {
    if !held.room(limit, asker.head) {
        return Err(RefusedBy::Level);
    }
    let fixed = matches!(limit, Limit::Fixed(_));
    if fixed && asker.head {
        return Ok(());
    }
    let mut oldest: BTreeMap<&str, u64> = BTreeMap::from([(asker.project, asker.since)]);
    let mut with_head: BTreeSet<&str> = BTreeSet::new();
    for waiter in others.iter().filter(|w| {
        w.fresh_until > now
            && w.refused_by != RefusedBy::Floor
            && !(fixed && w.head())
            && held.room(limit, w.head())
    }) {
        let first = oldest.entry(&waiter.project).or_insert(waiter.since);
        *first = (*first).min(waiter.since);
        if waiter.head() {
            with_head.insert(&waiter.project);
        }
    }
    let key = |name: &str, since: u64| {
        let seats = held.by_project.get(name).copied().unwrap_or(0);
        (seats, since, name.to_string())
    };
    let mine = key(asker.project, oldest[asker.project]);
    let ahead: Vec<&str> = oldest
        .iter()
        .filter(|(name, since)| **name != asker.project && key(name, **since) < mine)
        .map(|(name, _)| *name)
        .collect();
    if ahead.len() as u64 >= held.free(limit) {
        return Err(RefusedBy::Order);
    }
    if let (Limit::Level(level), true) = (limit, asker.head) {
        let heads_ahead = ahead
            .iter()
            .filter(|name| with_head.contains(*name))
            .count() as u64;
        if heads_ahead >= held.free_for_heads(level) {
            return Err(RefusedBy::Order);
        }
    }
    Ok(())
}

/// The markers as one decision reads them: since when the asker waits, from the markers flagged as its own (`now`
/// with none), and every other marker, its project's own included.
fn line_up(markers: impl IntoIterator<Item = (bool, Waiter)>, now: u64) -> (u64, Vec<Waiter>) {
    let mut since: Option<u64> = None;
    let mut others = Vec::new();
    for (own, waiter) in markers {
        if own {
            since = Some(since.map_or(waiter.since, |first| first.min(waiter.since)));
        } else {
            others.push(waiter);
        }
    }
    (since.unwrap_or(now), others)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

fn limit_of(state_root: &Path, ceiling: u64, now: u64) -> Limit {
    match machine_capacity::read_level(state_root, now / 1000) {
        Some((record, machine_capacity::Mode::Measured)) => Limit::Level(record.level),
        _ => Limit::Fixed(ceiling),
    }
}

/// The file name of a waiter's marker: a digest over project and head role (a worker: project and attempt id), so
/// every writer of one waiter names the same file and two projects never share one.
pub fn waiter_id(project: &str, holder: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(project.as_bytes());
    digest.update([0]);
    digest.update(holder.as_bytes());
    digest
        .finalize()
        .iter()
        .take(16)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn marker_path(lock_root: &Path, id: &str) -> PathBuf {
    lock_root
        .join(WAITING_DIR)
        .join(format!("{id}{WAITING_SUFFIX}"))
}

fn read_record<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = fgos_durable_file::read_capped(path, RECORD_CAP).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_record(dir: &Path, name: &str, value: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|why| why.to_string())?;
    std::fs::create_dir_all(dir).map_err(|why| why.to_string())?;
    fgos_durable_file::replace_durably(dir, name, &bytes)
        .map(|_| ())
        .map_err(|why| why.to_string())
}

/// Every marker on disk with its id, expired ones included.
pub fn read_waiters(lock_root: &Path) -> Vec<(String, Waiter)> {
    let mut found: Vec<(String, Waiter)> = std::fs::read_dir(lock_root.join(WAITING_DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let id = name.strip_suffix(WAITING_SUFFIX)?.to_string();
            Some((id, read_record(&entry.path())?))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Writes or refreshes a waiter's marker. A marker that exists keeps its first `since`.
pub fn write_waiter(lock_root: &Path, id: &str, waiter: &Waiter) -> Result<(), String> {
    let mut next = waiter.clone();
    if let Some(old) = read_record::<Waiter>(&marker_path(lock_root, id)) {
        next.since = old.since;
    }
    write_record(
        &lock_root.join(WAITING_DIR),
        &format!("{id}{WAITING_SUFFIX}"),
        &next,
    )
}

/// Removes a marker; only its own project or its own taker may call this.
pub fn remove_waiter(lock_root: &Path, id: &str) {
    let _ = std::fs::remove_file(marker_path(lock_root, id));
}

/// The machine's seat door, `<lockRoot>/lane-door.lock`; `None` when it stayed busy for `wait_ms`.
pub fn door(lock_root: &Path, wait_ms: u64) -> Result<Option<Handle>, String> {
    std::fs::create_dir_all(lock_root).map_err(|why| format!("lock root: {why}"))?;
    let resource = Resource::new(DOOR, lock_root.join(format!("{DOOR}.lock")));
    match acquire(&resource, Mode::Ex, Wait::Ms(wait_ms), 0) {
        Acquire::Acquired(handle) => Ok(Some(handle)),
        Acquire::Held { .. } | Acquire::Timeout { .. } => Ok(None),
        Acquire::Unavailable { reason, detail } => Err(format!("{}: {detail}", reason.as_str())),
    }
}

/// One seat that is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatHolder {
    /// In [`HEAD_POOL`], else in [`WORKER_POOL`].
    pub head: bool,
    pub k: u64,
    /// `None` when the seat has no readable sidecar.
    pub project: Option<String>,
}

/// The sidecar of a held seat, `<k>.holder.json`; the kind is the pool's.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HolderNote {
    project: String,
    attempt_id: String,
    since: u64,
}

fn pool_of(head: bool) -> &'static str {
    if head {
        HEAD_POOL
    } else {
        WORKER_POOL
    }
}

/// The held seats of both pools. A sidecar is read only for a held seat.
fn holders_of(lock_root: &Path) -> Result<Vec<SeatHolder>, SeatError> {
    let mut all = Vec::new();
    for head in [false, true] {
        let pool = pool_of(head);
        let seats = held_seats(lock_root, pool)
            .ok_or_else(|| SeatError::Unavailable(format!("seat pool {pool} cannot be read")))?;
        for k in seats {
            let note = pool_dir(lock_root, pool).join(format!("{k}.holder.json"));
            let project = read_record::<HolderNote>(&note)
                .map(|note| note.project)
                .filter(|project| !project.is_empty());
            all.push(SeatHolder { head, k, project });
        }
    }
    Ok(all)
}

fn held_of(holders: &[SeatHolder]) -> Held {
    let mut held = Held::default();
    for holder in holders {
        if holder.head {
            held.heads += 1;
        } else {
            held.workers += 1;
        }
        if let Some(project) = &holder.project {
            *held.by_project.entry(project.clone()).or_default() += 1;
        }
    }
    held
}

/// Locks the first free seat below `bound` of the asker's pool and writes its sidecar.
fn sit(lock_root: &Path, bound: u64, request: &SeatRequest) -> Result<Option<Lane>, SeatError> {
    let pool = pool_of(request.head());
    let dir = pool_dir(lock_root, pool);
    std::fs::create_dir_all(&dir)
        .map_err(|why| SeatError::Unavailable(format!("pool directory {pool}: {why}")))?;
    for round in 0..=RESWEEPS {
        if round > 0 {
            std::thread::sleep(RETRY_STEP);
        }
        let found = sweep(lock_root, pool, bound.min(SEAT_CAP)).map_err(|e| match e {
            TakeError::Unavailable(why) => SeatError::Unavailable(why),
            TakeError::PoolFull(full) => {
                SeatError::Unavailable(format!("{} seats swept", full.ceiling))
            }
        })?;
        if let Some(lane) = found {
            if let Lane::Held { k, .. } = &lane {
                let note = HolderNote {
                    project: request.project.to_string(),
                    attempt_id: request.attempt_id.to_string(),
                    since: now_ms(),
                };
                // A seat without its note still counts; only its project is unknown.
                let _ = write_record(&dir, &format!("{k}.holder.json"), &note);
            }
            return Ok(Some(lane));
        }
    }
    Ok(None)
}

fn refused(by: RefusedBy, limit: Limit, held: &Held, head: bool) -> SeatError {
    let why = match (by, limit) {
        (RefusedBy::Order, _) => "another project is ahead for the free seat".to_string(),
        (_, Limit::Level(level)) if head && held.total() < level => format!(
            "{} leads and planners hold a seat, the most at level {level}",
            held.heads
        ),
        (_, Limit::Level(_)) => format!("{} seats are held on this machine", held.total()),
        (_, Limit::Fixed(_)) => format!("{} seats are held on this machine", held.workers),
    };
    SeatError::Refused { by: Some(by), why }
}

fn door_busy() -> SeatError {
    SeatError::Refused {
        by: None,
        why: "the machine's seat door stayed busy".to_string(),
    }
}

/// Writes a refused asker's marker; a marker that exists never gets less fresh.
fn mark(
    lock_root: &Path,
    request: &SeatRequest,
    by: RefusedBy,
    since: u64,
) -> Result<(), SeatError> {
    let fresh = if request.head() {
        HEAD_FRESH_MS
    } else {
        WORKER_FRESH_MS
    };
    let id = request.id();
    let kept = read_record::<Waiter>(&marker_path(lock_root, &id)).map_or(0, |old| old.fresh_until);
    let waiter = Waiter {
        project: request.project.to_string(),
        kind: request.kind.to_string(),
        role: request.role.map(str::to_string),
        attempt_id: request.attempt_id.to_string(),
        since,
        fresh_until: now_ms().saturating_add(fresh).max(kept),
        refused_by: by,
    };
    write_waiter(lock_root, &id, &waiter)
        .map_err(|why| SeatError::Unavailable(format!("waiting marker: {why}")))
}

/// Judges `request` as of now; the door is held by the caller. A refusal writes or refreshes the marker.
fn judge(lock_root: &Path, state_root: &Path, request: &SeatRequest) -> Result<Limit, SeatError> {
    let now = now_ms();
    let limit = limit_of(state_root, request.ceiling, now);
    let held = held_of(&holders_of(lock_root)?);
    let id = request.id();
    let markers = read_waiters(lock_root);
    // A project clears its own dead workers' markers.
    for (other, waiter) in &markers {
        if *other != id
            && !waiter.head()
            && waiter.project == request.project
            && waiter.fresh_until <= now
        {
            remove_waiter(lock_root, other);
        }
    }
    let (since, others) = line_up(
        markers
            .into_iter()
            .map(|(other, waiter)| (other == id, waiter)),
        now,
    );
    let asker = Asker {
        project: request.project,
        head: request.head(),
        since,
    };
    match decide(limit, &held, &others, asker, now) {
        Ok(()) => Ok(limit),
        Err(by) => {
            mark(lock_root, request, by, since)?;
            Err(refused(by, limit, &held, asker.head))
        }
    }
}

/// Seats `request` whatever the limit: the next free seat of its pool. The second value says it was over.
fn sit_over(
    lock_root: &Path,
    state_root: &Path,
    request: &SeatRequest,
) -> Result<(Lane, bool), SeatError> {
    // A busy door does not stop it: the agent is running already, or its predecessor is about to end.
    let _door = door(lock_root, DOOR_WAIT_MS).map_err(SeatError::Unavailable)?;
    let limit = limit_of(state_root, request.ceiling, now_ms());
    let over = !held_of(&holders_of(lock_root)?).room(limit, request.head());
    let lane = sit(lock_root, SEAT_CAP, request)?
        .ok_or_else(|| SeatError::Unavailable("no seat file locks".to_string()))?;
    remove_waiter(lock_root, &request.id());
    Ok((lane, over))
}

/// One try: the decision, the seat lock, its sidecar and the removal of the asker's marker, under the door.
fn try_seat(lock_root: &Path, state_root: &Path, request: &SeatRequest) -> Result<Lane, SeatError> {
    let Some(_door) = door(lock_root, DOOR_WAIT_MS).map_err(SeatError::Unavailable)? else {
        return Err(door_busy());
    };
    let limit = judge(lock_root, state_root, request)?;
    let head = request.head();
    let bound = match limit {
        Limit::Level(level) if head => (level / 2).max(1),
        Limit::Level(level) => level,
        Limit::Fixed(_) if head => SEAT_CAP,
        Limit::Fixed(ceiling) => ceiling,
    };
    match sit(lock_root, bound, request)? {
        Some(lane) => {
            remove_waiter(lock_root, &request.id());
            Ok(lane)
        }
        None => {
            mark(lock_root, request, RefusedBy::Level, now_ms())?;
            let held = held_of(&holders_of(lock_root)?);
            Err(refused(RefusedBy::Level, limit, &held, head))
        }
    }
}

/// Take a seat for `request`, waiting at most `wait_ms`; every try reads the level again.
pub fn take_seat(
    lock_root: &Path,
    state_root: &Path,
    request: &SeatRequest,
    wait_ms: u64,
) -> Result<Lane, SeatError> {
    if request.replaces {
        return sit_over(lock_root, state_root, request).map(|(lane, _)| lane);
    }
    let deadline = Instant::now() + Duration::from_millis(wait_ms);
    loop {
        match try_seat(lock_root, state_root, request) {
            Err(SeatError::Refused { by, why }) => {
                let now = Instant::now();
                if now >= deadline {
                    // A worker that gives up leaves the line; a head keeps its turn.
                    if !request.head() {
                        remove_waiter(lock_root, &request.id());
                    }
                    return Err(SeatError::Refused { by, why });
                }
                std::thread::sleep(SEAT_RETRY_STEP.min(deadline - now));
            }
            answer => return answer,
        }
    }
}

/// Whether a take would seat `request` now, holding nothing. A refusal writes or refreshes its marker.
pub fn ask_seat(
    lock_root: &Path,
    state_root: &Path,
    request: &SeatRequest,
) -> Result<(), SeatError> {
    if request.replaces {
        return Ok(());
    }
    let Some(_door) = door(lock_root, DOOR_WAIT_MS).map_err(SeatError::Unavailable)? else {
        return Err(door_busy());
    };
    judge(lock_root, state_root, request).map(drop)
}

fn request_of<'a>(cfg: &'a LaneConfig, envelope: &'a Value, ceiling: u64) -> SeatRequest<'a> {
    SeatRequest {
        project: &cfg.project,
        kind: &cfg.kind,
        role: envelope["session"]["role"].as_str(),
        attempt_id: envelope["attemptId"].as_str().unwrap_or_default(),
        ceiling,
        replaces: cfg.replaces,
    }
}

/// [`take_seat`] for the envelope's own settings; `Lane::None` when it takes no seat or the pool is unarmed.
pub fn take_for(lock_root: &Path, state_root: &Path, envelope: &Value) -> Result<Lane, SeatError> {
    let Some(cfg) = config_of(envelope) else {
        return Ok(Lane::None);
    };
    let Some(ceiling) = cfg.ceiling else {
        return Ok(Lane::None);
    };
    let request = request_of(&cfg, envelope, ceiling);
    take_seat(lock_root, state_root, &request, cfg.wait_ms)
}

/// The seat an adopter takes for a live agent whose envelope names a pool: always one, so the live count never
/// undercounts. The second value is `Some(POOL_OVER)` when that was over the limit.
pub fn adopt(
    lock_root: &Path,
    state_root: &Path,
    envelope: Option<&Value>,
) -> (Lane, Option<&'static str>) {
    let Some((envelope, cfg)) = envelope.and_then(|e| Some((e, config_of(e)?))) else {
        return (Lane::None, None);
    };
    let Some(ceiling) = cfg.ceiling else {
        return (Lane::None, None);
    };
    match sit_over(lock_root, state_root, &request_of(&cfg, envelope, ceiling)) {
        Ok((lane, over)) => (lane, over.then_some(POOL_OVER)),
        Err(_) => (Lane::None, None),
    }
}

// ---- views -----------------------------------------------------------------------------------------

/// The agent seats as they are now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolView {
    /// The level in force; `None` in fixed mode.
    pub level: Option<u64>,
    pub holders: Vec<SeatHolder>,
    /// Every marker on disk; [`Waiter::fresh_until`] says whether it still counts.
    pub waiters: Vec<Waiter>,
}

impl PoolView {
    /// Seats of one kind that `project` holds.
    pub fn held_by(&self, project: &str, head: bool) -> u64 {
        self.holders
            .iter()
            .filter(|h| h.head == head && h.project.as_deref() == Some(project))
            .count() as u64
    }

    /// How many more seats of one kind `project` would get now, taken one after another; `None` when nothing
    /// bounds them (a head in fixed mode).
    pub fn free_for(&self, project: &str, head: bool, ceiling: u64) -> Option<u64> {
        let limit = match self.level {
            Some(level) => Limit::Level(level),
            None if head => return None,
            None => Limit::Fixed(ceiling),
        };
        let now = now_ms();
        let mut held = held_of(&self.holders);
        // Its own markers of this kind are what it would sit down with; a dead worker's is not.
        let (since, others) = line_up(
            self.waiters.iter().map(|w| {
                let own = w.project == project && w.head() == head && (head || w.fresh_until > now);
                (own, w.clone())
            }),
            now,
        );
        let asker = Asker {
            project,
            head,
            since,
        };
        let mut free = 0;
        while free < SEAT_CAP && decide(limit, &held, &others, asker, now).is_ok() {
            if head {
                held.heads += 1;
            } else {
                held.workers += 1;
            }
            *held.by_project.entry(project.to_string()).or_default() += 1;
            free += 1;
        }
        Some(free)
    }
}

/// Read-only view of the agent seats; `None` when a pool cannot be read.
pub fn view(lock_root: &Path, state_root: &Path) -> Option<PoolView> {
    let level = match limit_of(state_root, 0, now_ms()) {
        Limit::Level(level) => Some(level),
        Limit::Fixed(_) => None,
    };
    Some(PoolView {
        level,
        holders: holders_of(lock_root).ok()?,
        waiters: read_waiters(lock_root)
            .into_iter()
            .map(|(_, waiter)| waiter)
            .collect(),
    })
}

/// One seat file of the pool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The seat number.
    pub k: u64,
    /// Whether some process holds it now.
    pub held: bool,
}

/// What the pool looks like right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// The pool size asked about.
    pub ceiling: u64,
    /// Held seats, every one counted, including `k >= ceiling` after a lowered ceiling.
    pub live: u64,
    /// Seats of `0..ceiling` that are free.
    pub free: u64,
    /// Every seat file found, by `k`.
    pub seats: Vec<Seat>,
}

fn is_held(resource: &Resource) -> bool {
    match holders(resource) {
        Ok(HoldersList::List(list)) => !list.is_empty(),
        // The platform cannot list holders: a read-only try says the same.
        Ok(HoldersList::Unlistable(_)) | Err(_) => {
            matches!(probe(resource), Ok(Probe::Held))
        }
    }
}

/// Read-only view of the worker pool: nothing is created or locked for good.
pub fn snapshot(lock_root: &Path, ceiling: u64) -> Snapshot {
    let found: BTreeSet<u64> = std::fs::read_dir(pool_dir(lock_root, WORKER_POOL))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            name.strip_suffix(".lock")?.parse().ok()
        })
        .collect();
    let seats: Vec<Seat> = found
        .into_iter()
        .map(|k| Seat {
            k,
            held: is_held(&seat(lock_root, WORKER_POOL, k)),
        })
        .collect();
    let live = seats.iter().filter(|s| s.held).count() as u64;
    let held_inside = seats.iter().filter(|s| s.held && s.k < ceiling).count() as u64;
    Snapshot {
        ceiling,
        live,
        free: ceiling.saturating_sub(held_inside),
        seats,
    }
}

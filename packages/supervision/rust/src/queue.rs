//! The supervisor's event queue: Event Store truth on the `project` stream. The watcher raises an
//! event once, the supervisor drains it. Raised minus handled, folded across every machine's
//! mirror, is the queue; the fold continues from a checkpoint file that the store overrides when
//! it does not match, and nothing else touches the stream.
use fgos_event_store::{
    append::{append, AppendRequest, EventInput},
    checkpoint::Checkpoint,
    clone::EventStoreClone,
    cursor::Cursor,
    errors::ErrorCode,
    identity::StoreIdentity,
    layout::{Layout, StreamId},
    read::{read, read_checkpointed, ReadRequest},
    registry::Registry,
};
use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
use fgos_identity::text::iso_utc_now;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const RAISED: &str = "supervision.event-raised";
const HANDLED: &str = "supervision.event-handled";
const CHECK_GREEN: &str = "supervision.release-check-green";
const STREAM: &str = "project";
const STALE: &str = "stale-view";
const MAX_ATTEMPTS: usize = 8;

/// The closed list of coordination event kinds a caller may raise.
pub const COORDINATION_KINDS: [&str; 3] = [
    "coordination-handoff",
    "coordination-chore",
    "coordination-help",
];
/// A caller asks for a release: the only thing that makes the keeper start one. It is the keeper's to serve, so no
/// supervisor queue, `done` or wake ever sees it, and the machine that raised it serves it whatever its ref names.
pub const RELEASE_REQUEST_KIND: &str = "release-requested";
/// A requested release the keeper ran failed, with the ticket and the code: the supervisor's to judge.
pub const RELEASE_FAILED_KIND: &str = "release-failed";
pub const CALLER_KINDS: [&str; 4] = [
    "coordination-handoff",
    "coordination-chore",
    "coordination-help",
    RELEASE_REQUEST_KIND,
];

/// A refusal with a fixed code (`event-unknown`, `store-unavailable`, `bad-event`) and its cause.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct QueueError {
    pub code: &'static str,
    pub detail: String,
}

fn unavailable(error: impl std::fmt::Debug) -> QueueError {
    QueueError {
        code: "store-unavailable",
        detail: format!("{error:?}"),
    }
}

/// Where the claims of plans and discussions are held, as the work-item record shows them: address to host machine.
/// The host adapts it; the queue asks it whenever it decides whose an event is.
pub trait Owners: Send + Sync {
    fn claim_hosts(&self) -> BTreeMap<String, String>;
}

/// The machine whose claim covers `subject` (`plan:<dir>`, `plan:<dir>#<phase>`, `discussion:<id>`), if one does.
fn claim_host<'a>(hosts: &'a BTreeMap<String, String>, subject: &str) -> Option<&'a String> {
    hosts.get(subject.split('#').next().unwrap_or(subject))
}

/// One event a watcher raises. `id` is 16 hex characters the watcher derives from kind, subject
/// and the row's state-change instant, so the same row raised twice carries the same id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaisedEvent {
    pub id: String,
    pub kind: String,
    pub subject: String,
    pub ts: String,
    pub reason: String,
    pub next_command: String,
}

/// What `raise` did: appended a new event, or found the id already raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raised {
    New,
    Duplicate,
}

impl RaisedEvent {
    /// Build a coordination event for a caller from `kind`, `subject`, `reason`, `next_command`,
    /// and the current instant (`iso_utc_now`), deriving `id` through `watcher::event_id`.
    /// The kinds a caller may raise are [`CALLER_KINDS`]. Any other kind is refused with `bad-event`.
    pub fn coordination(
        kind: &str,
        subject: &str,
        reason: &str,
        next_command: &str,
    ) -> Result<Self, QueueError> {
        Self::coordination_at(kind, subject, reason, next_command, &iso_utc_now())
    }

    /// Build a coordination event at an explicit timestamp `ts`.
    pub fn coordination_at(
        kind: &str,
        subject: &str,
        reason: &str,
        next_command: &str,
        ts: &str,
    ) -> Result<Self, QueueError> {
        let bad = |detail: &str| QueueError {
            code: "bad-event",
            detail: detail.to_owned(),
        };
        if !CALLER_KINDS.contains(&kind) {
            return Err(bad(&format!("unsupported coordination kind: {kind}")));
        }
        if subject.is_empty() {
            return Err(bad("ref is empty"));
        }
        if ts.is_empty() {
            return Err(bad("ts is empty"));
        }
        let id = event_id(kind, subject, ts);
        let event = Self {
            id,
            kind: kind.to_owned(),
            subject: subject.to_owned(),
            ts: ts.to_owned(),
            reason: reason.to_owned(),
            next_command: next_command.to_owned(),
        };
        event.validate()?;
        Ok(event)
    }

    /// Alias for `coordination`: a caller-side constructor.
    pub fn caller(
        kind: &str,
        subject: &str,
        reason: &str,
        next_command: &str,
    ) -> Result<Self, QueueError> {
        Self::coordination(kind, subject, reason, next_command)
    }

    pub fn validate(&self) -> Result<(), QueueError> {
        let bad = |detail: &str| QueueError {
            code: "bad-event",
            detail: detail.to_owned(),
        };
        if self.kind.is_empty() {
            return Err(bad("kind is empty"));
        }
        if self.subject.is_empty() {
            return Err(bad("ref is empty"));
        }
        if !valid_id(&self.id) {
            return Err(bad("id is not 16 lowercase hex characters"));
        }
        if self.kind.starts_with("coordination-")
            && !COORDINATION_KINDS.contains(&self.kind.as_str())
        {
            return Err(bad(&format!(
                "unsupported coordination kind: {}",
                self.kind
            )));
        }
        Ok(())
    }

    fn payload(&self) -> Value {
        json!({
            "id": self.id, "kind": self.kind, "ref": self.subject, "ts": self.ts,
            "reason": self.reason, "nextCommand": self.next_command,
        })
    }

    fn from_payload(payload: &Value) -> Option<Self> {
        let text = |key: &str| payload.get(key).and_then(Value::as_str).map(str::to_owned);
        Some(Self {
            id: text("id")?,
            kind: text("kind")?,
            subject: text("ref")?,
            ts: text("ts")?,
            reason: text("reason").unwrap_or_default(),
            next_command: text("nextCommand").unwrap_or_default(),
        })
    }
}

pub fn valid_id(id: &str) -> bool {
    id.len() == 16
        && id
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// A green `release check` some machine recorded for one commit: the committed tip, the exact `release.checks`
/// argv lists (as one JSON text), the environment fingerprint they ran under, the machine that ran them and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckGreen {
    pub tip: String,
    pub checks: String,
    pub env: String,
    pub machine: String,
    pub at: String,
}

impl CheckGreen {
    fn payload(&self) -> Value {
        json!({"tip": self.tip, "checks": self.checks, "env": self.env, "machine": self.machine})
    }

    /// `None` when a field is missing, not text or empty: such a record is ignored, never half-trusted.
    fn from_payload(payload: &Value, at: &str) -> Option<Self> {
        let text = |key: &str| {
            payload
                .get(key)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        };
        Some(CheckGreen {
            tip: text("tip")?,
            checks: text("checks")?,
            env: text("env")?,
            machine: text("machine")?,
            at: at.to_owned(),
        })
    }

    fn answers(&self, tip: &str, checks: &str, env: &str) -> bool {
        self.tip == tip && self.checks == checks && self.env == env
    }
}

/// The folded stream: raised events (the first one wins its body) and the handled ids.
struct Folded {
    raised: BTreeMap<String, RaisedEvent>,
    /// The `ownerMachine` each raised event carried; an event raised before the field existed has none.
    owner: BTreeMap<String, String>,
    handled: BTreeSet<String>,
    /// Green check records, oldest first.
    check_greens: Vec<CheckGreen>,
    /// Positions already covered, this store's own included, for the append's stale check.
    cover: BTreeMap<String, u64>,
}

pub struct Queue {
    driver: GitDriver,
    repo: RepoHandle,
    layout: Layout,
    registry: Registry,
    machine: String,
    writer: String,
    owners: Option<Box<dyn Owners>>,
    cleanup_digested: bool,
}

impl Queue {
    /// The queue of the clone whose Event Store `layout` names, written as `writer` from `machine`.
    pub fn open(layout: &Layout, machine: &str, writer: &str) -> Result<Queue, QueueError> {
        let (state, _) = fgos_holder_lock::state_root();
        let driver = GitDriver::new(&state).map_err(unavailable)?;
        let repo = match driver
            .resolve_repo(&layout.common_dir, &layout.common_dir)
            .map_err(unavailable)?
        {
            ResolveRepo::Repository(repo) => repo,
            ResolveRepo::NotARepository => return Err(unavailable("not a repository")),
        };
        Ok(Queue {
            driver,
            repo,
            layout: layout.clone(),
            registry: Registry::shipped().map_err(unavailable)?,
            machine: machine.to_owned(),
            writer: writer.to_owned(),
            owners: None,
            cleanup_digested: false,
        })
    }

    /// The same queue deciding whose an event is by the claims `owners` shows.
    pub fn with_owners(mut self, owners: Box<dyn Owners>) -> Self {
        self.owners = Some(owners);
        self
    }

    /// The same queue of a project whose cleanup digest has a recipient (see [`for_supervisor`]).
    pub fn with_cleanup_digest(mut self, has_recipient: bool) -> Self {
        self.cleanup_digested = has_recipient;
        self
    }

    pub fn cleanup_digested(&self) -> bool {
        self.cleanup_digested
    }

    fn claim_hosts(&self) -> BTreeMap<String, String> {
        self.owners
            .as_ref()
            .map(|owners| owners.claim_hosts())
            .unwrap_or_default()
    }

    /// Whether `event` is this machine's to handle: the machine holding the claim its ref names, else the machine
    /// that raised it (`ownerMachine`). An event raised before the field existed names none and is owned by every
    /// machine that reads it, as it was.
    fn owned_here(
        &self,
        folded: &Folded,
        hosts: &BTreeMap<String, String>,
        event: &RaisedEvent,
    ) -> bool {
        claim_host(hosts, &event.subject)
            .filter(|_| !is_release_kind(&event.kind))
            .or_else(|| folded.owner.get(&event.id))
            .is_none_or(|machine| *machine == self.machine)
    }

    /// Append every event of `events` whose id is not already raised on any machine, folding the
    /// stream once for the whole batch, and answer one verdict per event in input order. Every
    /// event is validated first: one bad event refuses `bad-event` and nothing is written. An id
    /// already raised answers `Duplicate`; an id twice in one batch is appended once and answers
    /// `New` then `Duplicate`. An empty batch, or one with nothing new, writes nothing.
    pub fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        for event in &events {
            event.validate()?;
        }
        if events.is_empty() {
            return Ok(Vec::new());
        }
        self.retrying(|| {
            let (folded, origin) = self.fold()?;
            let mut seen = BTreeSet::new();
            let mut answers = Vec::with_capacity(events.len());
            let mut fresh = Vec::new();
            let hosts = self.claim_hosts();
            for event in &events {
                if folded.raised.contains_key(&event.id) || !seen.insert(event.id.clone()) {
                    answers.push(Raised::Duplicate);
                } else {
                    answers.push(Raised::New);
                    // The owner of an event is the machine holding the claim its ref names, else the raising one.
                    let owner = claim_host(&hosts, &event.subject)
                        .filter(|_| !is_release_kind(&event.kind))
                        .unwrap_or(&self.machine);
                    let mut payload = event.payload();
                    payload["ownerMachine"] = owner.as_str().into();
                    fresh.push((RAISED, payload));
                }
            }
            if !fresh.is_empty() {
                self.append(&fresh, folded.cover, &origin)?;
            }
            Ok(answers)
        })
    }

    /// Records that `green.checks` passed on `green.tip` under `green.env`, for every machine that syncs this store.
    pub fn record_check_green(&self, green: &CheckGreen) -> Result<(), QueueError> {
        self.retrying(|| {
            let (folded, origin) = self.fold()?;
            self.append(&[(CHECK_GREEN, green.payload())], folded.cover, &origin)?;
            Ok(())
        })
    }

    /// The newest recorded green run of exactly this tip, check list and environment, from any machine whose
    /// store reached this one; a store that cannot be read completely answers an error, never a guess.
    pub fn check_green(
        &self,
        tip: &str,
        checks: &str,
        env: &str,
    ) -> Result<Option<CheckGreen>, QueueError> {
        let (folded, _) = self.fold()?;
        Ok(folded
            .check_greens
            .into_iter()
            .rev()
            .find(|green| green.answers(tip, checks, env)))
    }

    /// Run `attempt` again, refolding, while the append refuses a stale own-stream position.
    fn retrying<T>(
        &self,
        mut attempt: impl FnMut() -> Result<T, QueueError>,
    ) -> Result<T, QueueError> {
        for _ in 0..MAX_ATTEMPTS {
            match attempt() {
                Err(e) if e.code == STALE => continue,
                other => return other,
            }
        }
        Err(unavailable("own stream kept changing: retry"))
    }

    /// Raised and not handled, and this machine's to handle (see `owned_here`), ordered by `ts` then `id`: each
    /// machine's supervisor sees and waits for only its own.
    pub fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        let (folded, _) = self.fold()?;
        let hosts = self.claim_hosts();
        Ok(open_events(&folded)
            .into_iter()
            .filter(|event| self.owned_here(&folded, &hosts, event))
            .collect())
    }

    pub fn unhandled_count(&self) -> Result<usize, QueueError> {
        Ok(self.unhandled()?.len())
    }

    /// Close `ids`. Already handled ids are skipped; an id never raised refuses `event-unknown`
    /// and nothing is written. Returns how many ids this call closed.
    pub fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError> {
        self.retrying(|| {
            let (folded, origin) = self.fold()?;
            let mut closing = BTreeSet::new();
            let hosts = self.claim_hosts();
            for id in ids {
                let Some(event) = folded.raised.get(id) else {
                    return Err(QueueError {
                        code: "event-unknown",
                        detail: format!("no event raised with id {id}"),
                    });
                };
                // Another machine's event is closed by that machine's supervisor, never from here.
                if !self.owned_here(&folded, &hosts, event) {
                    return Err(QueueError {
                        code: "event-other-machine",
                        detail: format!("event {id} belongs to another machine"),
                    });
                }
                if !folded.handled.contains(id) {
                    closing.insert(id.clone());
                }
            }
            let mut cover = folded.cover;
            let mut origin = origin;
            for id in &closing {
                let (next, own) =
                    self.append(&[(HANDLED, json!({"id": id, "by": by}))], cover, &origin)?;
                cover = next;
                origin = own;
            }
            Ok(closing.len())
        })
    }

    fn stream() -> Result<StreamId, QueueError> {
        StreamId::parse(STREAM).map_err(unavailable)
    }

    /// Append `events` (`(event_type, payload)` in order) as one append; returns the cover and the
    /// store id for the next append of the same call. A stale own-stream position is refused with
    /// `stale-view` so the caller refolds.
    fn append(
        &self,
        events: &[(&str, Value)],
        cover: BTreeMap<String, u64>,
        origin: &str,
    ) -> Result<(BTreeMap<String, u64>, String), QueueError> {
        if events.is_empty() {
            return Ok((cover, origin.to_owned()));
        }
        let ts = iso_utc_now();
        let inputs: Vec<EventInput> = events
            .iter()
            .map(|(event_type, payload)| EventInput {
                event_type: (*event_type).to_owned(),
                schema_version: 1,
                payload: payload.clone(),
                ts: ts.clone(),
            })
            .collect();
        let result = append(
            &self.layout,
            &self.registry,
            AppendRequest {
                stream: &Self::stream()?,
                events: &inputs,
                cursor: &cover,
                writer: &self.writer,
                machine: &self.machine,
                held_ranks: &[],
            },
        )
        .map_err(|e| {
            if e.code == ErrorCode::StaleCursor {
                QueueError {
                    code: STALE,
                    detail: e.detail,
                }
            } else {
                unavailable(e)
            }
        })?;
        // The store minted its identity on the first append when it had none.
        let own = if origin.is_empty() {
            result.ack.origin.clone()
        } else {
            origin.to_owned()
        };
        let mut next = cover;
        next.insert(format!("{own}:{STREAM}"), result.ack.last_seq);
        Ok((next, own))
    }

    fn fold(&self) -> Result<(Folded, String), QueueError> {
        let origin = match std::fs::symlink_metadata(self.layout.store()) {
            Ok(_) => {
                StoreIdentity::open(&self.layout, &self.machine)
                    .map_err(unavailable)?
                    .store_id
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(unavailable(e)),
        };
        let stream = Self::stream()?;
        let request = ReadRequest {
            machine: &self.machine,
            layout: &self.layout,
            origin: &origin,
            streams: std::slice::from_ref(&stream),
            cursor: &Cursor::default(),
            folded: &[],
            project: true,
        };
        let result = match EventStoreClone::checkpoint_file(&self.layout) {
            Some(path) => read_checkpointed(
                &self.driver,
                &self.repo,
                request,
                None,
                &Checkpoint { path, reuse: true },
                None,
            ),
            None => read(&self.driver, &self.repo, request),
        }
        .map_err(unavailable)?;
        if let Some(skipped) = result.skipped_mirrors.first() {
            return Err(unavailable(format!(
                "mirror {} skipped ({}): run `fgos events sync` and retry",
                skipped.ref_name, skipped.code
            )));
        }
        if !result.deferred.is_empty() || !result.missing.is_empty() {
            return Err(unavailable(
                "incomplete history: run `fgos events sync` and retry",
            ));
        }
        let mut raised = BTreeMap::new();
        let mut owner = BTreeMap::new();
        let mut handled = BTreeSet::new();
        let mut check_greens = Vec::new();
        for envelope in result.sequence.iter().filter(|e| e.stream == STREAM) {
            match envelope.event_type.as_str() {
                RAISED => {
                    if let Some(event) = RaisedEvent::from_payload(&envelope.payload) {
                        if !raised.contains_key(&event.id) {
                            if let Some(machine) = envelope
                                .payload
                                .get("ownerMachine")
                                .and_then(Value::as_str)
                                .filter(|m| !m.is_empty())
                            {
                                owner.insert(event.id.clone(), machine.to_owned());
                            }
                            raised.insert(event.id.clone(), event);
                        }
                    }
                }
                HANDLED => {
                    if let Some(id) = envelope.payload.get("id").and_then(Value::as_str) {
                        handled.insert(id.to_owned());
                    }
                }
                CHECK_GREEN => {
                    if let Some(green) = CheckGreen::from_payload(&envelope.payload, &envelope.ts) {
                        check_greens.push(green);
                    }
                }
                _ => {}
            }
        }
        let cover: BTreeMap<String, u64> = result.cursor.cover.into_iter().collect();
        Ok((
            Folded {
                raised,
                owner,
                handled,
                check_greens,
                cover,
            },
            origin,
        ))
    }
}

fn open_events(folded: &Folded) -> Vec<RaisedEvent> {
    let mut open: Vec<RaisedEvent> = folded
        .raised
        .values()
        .filter(|e| !folded.handled.contains(&e.id))
        .cloned()
        .collect();
    open.sort_by(|a, b| (&a.ts, &a.id).cmp(&(&b.ts, &b.id)));
    open
}

/// The bytes of event JSON one `supervisor queue` reply carries, under the 60 000 bytes a head
/// request answer may hold.
pub const REPLY_BUDGET_BYTES: usize = 40_000;

/// The first events of `events` (already oldest first) whose sizes fit `budget`, and how many are left
/// over. The first event is always kept, so a reply is never empty while the queue is not. The caller
/// closes what it read with `handled` and reads again, so the queue drains to its end one reply at a time.
pub fn bounded<T>(events: Vec<T>, size_of: impl Fn(&T) -> usize, budget: usize) -> (Vec<T>, usize) {
    let total = events.len();
    let mut used = 0usize;
    let kept: Vec<T> = events
        .into_iter()
        .enumerate()
        .take_while(|(index, event)| {
            used = used.saturating_add(size_of(event));
            *index == 0 || used <= budget
        })
        .map(|(_, event)| event)
        .collect();
    let left = total - kept.len();
    (kept, left)
}

/// Event id: the first 16 hex characters of sha256 of `kind|subject|ts`.
pub fn event_id(kind: &str, subject: &str, ts: &str) -> String {
    let digest = Sha256::digest(format!("{kind}|{subject}|{ts}"));
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// The kind of the event the scheduler raises when a one-off entry falls due.
pub const DUE_KIND: &str = "due";
/// The row kind the watcher raises when a claim's holder went stale: the keeper's cue to take the claim over.
pub const CLAIM_HOLDER_STALE_KIND: &str = "claim-holder-stale";
/// A delivered worktree the keeper removes: subject is its path, `ts` its tip.
pub const WORKTREE_DELIVERED_KIND: &str = "worktree-delivered";
/// A local branch merged into trunk the keeper deletes: subject is its name, `ts` its tip.
pub const BRANCH_MERGED_KIND: &str = "branch-merged";
/// The kinds only reported, never acted on (the daily digest lists them): a never-delivered worktree or unmerged
/// branch idle past `cleanup.ttlDays`, a merged remote branch, and a fgOS timer unit whose project is gone.
pub const WORKTREE_ABANDONED_KIND: &str = "worktree-abandoned";
pub const BRANCH_UNMERGED_KIND: &str = "branch-unmerged";
pub const BRANCH_REMOTE_KIND: &str = "branch-remote";
pub const TIMER_LEFTOVER_KIND: &str = "timer-leftover";
pub const CLEANUP_REPORT_KINDS: [&str; 4] = [
    WORKTREE_ABANDONED_KIND,
    BRANCH_UNMERGED_KIND,
    BRANCH_REMOTE_KIND,
    TIMER_LEFTOVER_KIND,
];
/// Whether `kind` is a cleanup finding: its own route, never a supervisor wake.
pub fn is_cleanup_kind(kind: &str) -> bool {
    kind == WORKTREE_DELIVERED_KIND
        || kind == BRANCH_MERGED_KIND
        || CLEANUP_REPORT_KINDS.contains(&kind)
}

/// A release is this machine's: its request and its failure never follow a claim to another machine.
fn is_release_kind(kind: &str) -> bool {
    kind == RELEASE_REQUEST_KIND || kind == RELEASE_FAILED_KIND
}

/// What a supervisor sees and judges: `events` without the release requests, which the keeper's release job serves,
/// and, when `cleanup_digested` (the daily digest has a recipient), without the cleanup findings, which the keeper's
/// cleanup rule and digest serve. With no recipient nothing else would show them, so they stay.
pub fn for_supervisor(events: Vec<RaisedEvent>, cleanup_digested: bool) -> Vec<RaisedEvent> {
    events
        .into_iter()
        .filter(|event| {
            event.kind != RELEASE_REQUEST_KIND
                && !(cleanup_digested && is_cleanup_kind(&event.kind))
        })
        .collect()
}

/// The row kind that says a live supervisor's queue is not shrinking.
pub const STUCK_KIND: &str = "supervisor-stuck";

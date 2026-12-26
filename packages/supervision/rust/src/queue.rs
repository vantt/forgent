//! The supervisor's event queue: Store truth on the `project` ledger the host hands it. The watcher raises an
//! event once, the supervisor drains it. Raised minus handled, folded over every event this clone holds, is the
//! queue.
use fgos_identity::text::iso_utc_now;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, Written},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

const RAISED: &str = "supervision.event-raised";
const HANDLED: &str = "supervision.event-handled";
const CHECK_GREEN: &str = "supervision.release-check-green";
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

/// The folded ledger: raised events (the first one wins its body) and the handled ids.
#[derive(Default)]
struct Folded {
    raised: BTreeMap<String, RaisedEvent>,
    /// The `ownerMachine` each raised event carried; an event raised before the field existed has none.
    owner: BTreeMap<String, String>,
    handled: BTreeSet<String>,
    /// Green check records, oldest first.
    check_greens: Vec<CheckGreen>,
    /// How far this fold read, which the conditional write starts from.
    read_to: Positions,
    /// Events are held back because something they were written after is not here.
    incomplete: bool,
}

impl Folded {
    fn apply(&mut self, events: &[Envelope]) {
        for envelope in events {
            match envelope.event_type.as_str() {
                RAISED => {
                    if let Some(event) = RaisedEvent::from_payload(&envelope.payload) {
                        if !self.raised.contains_key(&event.id) {
                            if let Some(machine) = envelope
                                .payload
                                .get("ownerMachine")
                                .and_then(Value::as_str)
                                .filter(|m| !m.is_empty())
                            {
                                self.owner.insert(event.id.clone(), machine.to_owned());
                            }
                            self.raised.insert(event.id.clone(), event);
                        }
                    }
                }
                HANDLED => {
                    if let Some(id) = envelope.payload.get("id").and_then(Value::as_str) {
                        self.handled.insert(id.to_owned());
                    }
                }
                CHECK_GREEN => {
                    if let Some(green) = CheckGreen::from_payload(&envelope.payload, &envelope.ts) {
                        self.check_greens.push(green);
                    }
                }
                _ => {}
            }
        }
    }
}

fn input(event_type: &str, payload: Value) -> EventInput {
    EventInput {
        event_type: event_type.to_owned(),
        schema_version: 1,
        payload,
        ts: iso_utc_now(),
    }
}

pub struct Queue {
    ledger: RefCell<Box<dyn Ledger>>,
    machine: String,
    owners: Option<Box<dyn Owners>>,
}

impl Queue {
    /// The queue kept in `ledger` (the `project` ledger of one clone), seen from `machine`.
    pub fn new(ledger: Box<dyn Ledger>, machine: &str) -> Queue {
        Queue {
            ledger: RefCell::new(ledger),
            machine: machine.to_owned(),
            owners: None,
        }
    }

    /// The same queue deciding whose an event is by the claims `owners` shows.
    pub fn with_owners(mut self, owners: Box<dyn Owners>) -> Self {
        self.owners = Some(owners);
        self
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

    /// Append every event of `events` whose id is not already raised on any machine, in one group, and answer one
    /// verdict per event in input order. Every event is validated first: one bad event refuses `bad-event` and
    /// nothing is written. An id already raised answers `Duplicate`; an id twice in one batch is appended once and
    /// answers `New` then `Duplicate`. An empty batch, or one with nothing new, writes nothing.
    pub fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        for event in &events {
            event.validate()?;
        }
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let hosts = self.claim_hosts();
        let mut folded = self.fold()?;
        let mut answers = Vec::new();
        let decide = |folded: &Folded, answers: &mut Vec<Raised>| {
            let mut seen = BTreeSet::new();
            let mut fresh = Vec::new();
            answers.clear();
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
                    fresh.push(input(RAISED, payload));
                }
            }
            fresh
        };
        if decide(&folded, &mut answers).is_empty() {
            return Ok(answers);
        }
        let read_to = folded.read_to.clone();
        self.write(&read_to, |newer| {
            folded.apply(newer);
            decide(&folded, &mut answers)
        })?;
        Ok(answers)
    }

    /// Records that `green.checks` passed on `green.tip` under `green.env`, for every machine that syncs this store.
    pub fn record_check_green(&self, green: &CheckGreen) -> Result<(), QueueError> {
        self.ledger
            .borrow_mut()
            .append(&[input(CHECK_GREEN, green.payload())])
            .map(drop)
            .map_err(unavailable)
    }

    /// The newest recorded green run of exactly this tip, check list and environment, from any machine whose
    /// store reached this one.
    pub fn check_green(
        &self,
        tip: &str,
        checks: &str,
        env: &str,
    ) -> Result<Option<CheckGreen>, QueueError> {
        Ok(self
            .fold()?
            .check_greens
            .into_iter()
            .rev()
            .find(|green| green.answers(tip, checks, env)))
    }

    /// The conditional write: `decide` sees what arrived after the read and answers what to write; nothing to write
    /// leaves the ledger as it is.
    fn write(
        &self,
        read_to: &Positions,
        mut decide: impl FnMut(&[Envelope]) -> Vec<EventInput>,
    ) -> Result<(), QueueError> {
        let written = self
            .ledger
            .borrow_mut()
            .append_after(read_to, &mut |newer| {
                let inputs = decide(newer);
                Ok::<_, Error>(if inputs.is_empty() {
                    Decision::Changed("another writer did it".into())
                } else {
                    Decision::Write(inputs)
                })
            })
            .map_err(unavailable)?;
        match written {
            Written::Appended(_) | Written::Changed(_) => Ok(()),
        }
    }

    /// Raised and not handled, and this machine's to handle (see `owned_here`), ordered by `ts` then `id`: each
    /// machine's supervisor sees and waits for only its own.
    pub fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        let folded = self.fold()?;
        let hosts = self.claim_hosts();
        Ok(open_events(&folded)
            .into_iter()
            .filter(|event| self.owned_here(&folded, &hosts, event))
            .collect())
    }

    pub fn unhandled_count(&self) -> Result<usize, QueueError> {
        Ok(self.unhandled()?.len())
    }

    /// What a reader of the queue should be told when another machine's events are not all here: the queue answers
    /// from what it holds, and this says so.
    pub fn warning(&self) -> Result<Option<String>, QueueError> {
        Ok(self.fold()?.incomplete.then(|| {
            "incomplete history: events of another copy are missing; run `fgos events sync`".into()
        }))
    }

    /// Close `ids`. Already handled ids are skipped; an id never raised refuses `event-unknown`
    /// and nothing is written. Returns how many ids this call closed.
    pub fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError> {
        let mut folded = self.fold()?;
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
        }
        let open = |folded: &Folded| -> BTreeSet<String> {
            ids.iter()
                .filter(|id| !folded.handled.contains(*id))
                .cloned()
                .collect()
        };
        let mut closing = open(&folded);
        if closing.is_empty() {
            return Ok(0);
        }
        let read_to = folded.read_to.clone();
        self.write(&read_to, |newer| {
            folded.apply(newer);
            closing = open(&folded);
            closing
                .iter()
                .map(|id| input(HANDLED, json!({"id": id, "by": by})))
                .collect()
        })?;
        Ok(closing.len())
    }

    fn fold(&self) -> Result<Folded, QueueError> {
        let reading = self
            .ledger
            .borrow()
            .read(&Positions::new())
            .map_err(unavailable)?;
        let mut folded = Folded {
            incomplete: !reading.deferred.is_empty() || !reading.missing.is_empty(),
            read_to: reading.positions,
            ..Folded::default()
        };
        folded.apply(&reading.events);
        Ok(folded)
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

/// `events` without the release requests, which the keeper's release job serves: what a supervisor sees and judges.
pub fn for_supervisor(events: Vec<RaisedEvent>) -> Vec<RaisedEvent> {
    events
        .into_iter()
        .filter(|event| event.kind != RELEASE_REQUEST_KIND)
        .collect()
}

/// The row kind that says a live supervisor's queue is not shrinking.
pub const STUCK_KIND: &str = "supervisor-stuck";

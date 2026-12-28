//! The supervisor's event queue: Store truth on the ledger the host hands it (`project:supervision`, read as one
//! with `project`). The watcher raises an event once, the supervisor drains it. Raised minus handled, as the store
//! keeps it folded ([`crate::kept`]), is the queue.
use fgos_identity::text::iso_utc_now;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, Written},
    state::{FieldValue, Query, Row, Rows},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

pub(crate) const RAISED: &str = "supervision.event-raised";
pub(crate) const HANDLED: &str = "supervision.event-handled";
pub const QUEUE_FOLD: &str = "queue";

pub(crate) fn row(key: String, value: Value) -> Row {
    Row {
        key,
        value,
        fields: Default::default(),
    }
}

pub(crate) fn open_row(key: String, value: Value, open: bool) -> Row {
    Row {
        fields: [("open".to_owned(), FieldValue::Boolean(open))].into(),
        ..row(key, value)
    }
}

pub(crate) fn is_open(row: &Row) -> bool {
    row.fields.get("open") == Some(&FieldValue::Boolean(true))
}

pub(crate) fn raised_key(id: &str) -> String {
    format!("r:{id}")
}

pub(crate) fn handled_key(id: &str) -> String {
    format!("h:{id}")
}

/// The raised entry a queue row holds: the key two raises of one entry are decided by, the machine it is for, and
/// the event.
pub(crate) fn raised_of(value: &Value) -> Option<(String, Option<String>, RaisedEvent)> {
    let payload = value.get("payload")?;
    let owner = payload
        .get("ownerMachine")
        .and_then(Value::as_str)
        .filter(|m| !m.is_empty())
        .map(str::to_owned);
    Some((
        value.get("key")?.as_str()?.to_owned(),
        owner,
        RaisedEvent::from_payload(payload)?,
    ))
}

pub(crate) fn queue(rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
    let Some(id) = event.payload.get("id").and_then(Value::as_str) else {
        return Ok(());
    };
    match event.event_type.as_str() {
        RAISED if RaisedEvent::from_payload(&event.payload).is_some() => {
            let key = format!("{}|{}|{:020}", event.ts, event.origin, event.seq);
            let smaller = rows
                .get(&raised_key(id))?
                .is_some_and(|held| held.value["key"].as_str() <= Some(key.as_str()));
            if !smaller {
                let open = rows.get(&handled_key(id))?.is_none();
                rows.put(open_row(
                    raised_key(id),
                    json!({"key": key, "payload": event.payload}),
                    open,
                ));
            }
        }
        HANDLED => {
            rows.put(row(handled_key(id), Value::Bool(true)));
            if let Some(held) = rows.get(&raised_key(id))? {
                rows.put(open_row(held.key, held.value, false));
            }
        }
        _ => {}
    }
    Ok(())
}

/// The rows of one fold that answer `query`, how far they read, and whether events are missing. Where the store
/// keeps no rows of the fold (a newer rule wrote them), the same rule folds the events here.
pub(crate) struct Found {
    pub rows: Vec<Row>,
    pub read_to: Positions,
    pub incomplete: bool,
}

pub(crate) type Apply = fn(&mut dyn Rows, &Envelope) -> Result<(), Error>;

pub(crate) fn find(
    ledger: &mut dyn Ledger,
    fold: &str,
    apply: Apply,
    query: &Query,
) -> Result<Found, Error> {
    let state = ledger.select(fold, query)?;
    if !state.behind {
        return Ok(Found {
            rows: state.rows,
            read_to: state.covers,
            incomplete: state.incomplete,
        });
    }
    // Below a floor there are no events to fold again, only the kept rows: the events above are folded onto them,
    // which changes nothing for what they hold already, every fold here being a merging one.
    let mut rows = Memory::default();
    for row in ledger.state(fold)?.rows {
        rows.put(row);
    }
    let reading = ledger.read(&Positions::new())?;
    for event in &reading.events {
        apply(&mut rows, event)?;
    }
    Ok(Found {
        rows: query.answer(rows.0.into_values()),
        read_to: reading.positions,
        incomplete: !reading.deferred.is_empty() || !reading.missing.is_empty(),
    })
}
#[derive(Default)]
pub(crate) struct Memory(pub(crate) BTreeMap<String, Row>);

impl Rows for Memory {
    fn get(&mut self, key: &str) -> Result<Option<Row>, Error> {
        Ok(self.0.get(key).cloned())
    }
    fn put(&mut self, row: Row) {
        self.0.insert(row.key.clone(), row);
    }
    fn remove(&mut self, key: &str) {
        self.0.remove(key);
    }
}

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

pub(crate) fn unavailable(error: impl std::fmt::Debug) -> QueueError {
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

    pub(crate) fn from_payload(payload: &Value) -> Option<Self> {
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

/// One raised entry: the machine it is for, when the raise named one, and the event.
struct Entry {
    owner: Option<String>,
    event: RaisedEvent,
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
    cleanup_digested: bool,
}

impl Queue {
    /// The queue kept in `ledger` of one clone, seen from `machine`.
    pub fn new(ledger: Box<dyn Ledger>, machine: &str) -> Queue {
        Queue {
            ledger: RefCell::new(ledger),
            machine: machine.to_owned(),
            owners: None,
            cleanup_digested: false,
        }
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
    fn owned_here(&self, hosts: &BTreeMap<String, String>, entry: &Entry) -> bool {
        claim_host(hosts, &entry.event.subject)
            .filter(|_| !is_release_kind(&entry.event.kind))
            .or(entry.owner.as_ref())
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
        let read_to = self.read_to()?;
        let mut held = BTreeSet::new();
        for event in &events {
            if self.row(&raised_key(&event.id))?.is_some() {
                held.insert(event.id.clone());
            }
        }
        let mut answers = Vec::new();
        let decide = |held: &BTreeSet<String>, answers: &mut Vec<Raised>| {
            let mut seen = BTreeSet::new();
            let mut fresh = Vec::new();
            answers.clear();
            for event in &events {
                if held.contains(&event.id) || !seen.insert(event.id.clone()) {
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
        if decide(&held, &mut answers).is_empty() {
            return Ok(answers);
        }
        self.write(&read_to, |newer| {
            held.extend(ids_of(newer, RAISED));
            decide(&held, &mut answers)
        })?;
        Ok(answers)
    }

    /// How far the kept queue read, which a conditional write starts from.
    fn read_to(&self) -> Result<Positions, QueueError> {
        let none = Query {
            limit: Some(0),
            ..Query::default()
        };
        let mut ledger = self.ledger.borrow_mut();
        find(&mut **ledger, QUEUE_FOLD, queue, &none)
            .map(|found| found.read_to)
            .map_err(unavailable)
    }

    /// The kept row under `key`, of either ledger.
    fn row(&self, key: &str) -> Result<Option<Value>, QueueError> {
        let mut ledger = self.ledger.borrow_mut();
        let row = ledger.get(QUEUE_FOLD, key).map_err(unavailable)?;
        Ok(row.map(|row| row.value))
    }

    /// The raised entry of `id`; `None` when nothing raised it.
    fn entry(&self, id: &str) -> Result<Option<Entry>, QueueError> {
        Ok(self
            .row(&raised_key(id))?
            .as_ref()
            .and_then(raised_of)
            .map(|(_, owner, event)| Entry { owner, event }))
    }

    /// The entries raised and not handled, oldest first. Only open ones are read. Where both ledgers raised one
    /// entry the smallest key wins, so every machine sees one owner.
    fn open_entries(&self) -> Result<(Vec<Entry>, bool), QueueError> {
        let open = Query {
            wanted: vec![("open".to_owned(), FieldValue::Boolean(true))],
            ..Query::default()
        };
        let found = {
            let mut ledger = self.ledger.borrow_mut();
            find(&mut **ledger, QUEUE_FOLD, queue, &open).map_err(unavailable)?
        };
        let mut entries: BTreeMap<String, (String, Entry)> = BTreeMap::new();
        for (key, owner, event) in found.rows.iter().filter_map(|row| raised_of(&row.value)) {
            if entries.get(&event.id).is_none_or(|held| key < held.0) {
                entries.insert(event.id.clone(), (key, Entry { owner, event }));
            }
        }
        let mut open = Vec::new();
        for (id, (_, entry)) in entries {
            // The other ledger may have closed it.
            if self.row(&handled_key(&id))?.is_none() {
                open.push(entry);
            }
        }
        open.sort_by(|a, b| (&a.event.ts, &a.event.id).cmp(&(&b.event.ts, &b.event.id)));
        Ok((open, found.incomplete))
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
        let hosts = self.claim_hosts();
        Ok(self
            .open_entries()?
            .0
            .into_iter()
            .filter(|entry| self.owned_here(&hosts, entry))
            .map(|entry| entry.event)
            .collect())
    }

    pub fn unhandled_count(&self) -> Result<usize, QueueError> {
        Ok(self.unhandled()?.len())
    }

    /// What a reader of the queue should be told when another machine's events are not all here: the queue answers
    /// from what it holds, and this says so.
    pub fn warning(&self) -> Result<Option<String>, QueueError> {
        Ok(self.open_entries()?.1.then(|| {
            "incomplete history: events of another copy are missing; run `fgos events sync`".into()
        }))
    }

    /// Close `ids`. Already handled ids are skipped; an id never raised refuses `event-unknown`
    /// and nothing is written. Returns how many ids this call closed.
    pub fn mark_handled(&self, ids: &[String], by: &str) -> Result<usize, QueueError> {
        let read_to = self.read_to()?;
        let hosts = self.claim_hosts();
        let mut closing = BTreeSet::new();
        for id in ids {
            let Some(entry) = self.entry(id)? else {
                return Err(QueueError {
                    code: "event-unknown",
                    detail: format!("no event raised with id {id}"),
                });
            };
            // Another machine's event is closed by that machine's supervisor, never from here.
            if !self.owned_here(&hosts, &entry) {
                return Err(QueueError {
                    code: "event-other-machine",
                    detail: format!("event {id} belongs to another machine"),
                });
            }
            if self.row(&handled_key(id))?.is_none() {
                closing.insert(id.clone());
            }
        }
        if closing.is_empty() {
            return Ok(0);
        }
        self.write(&read_to, |newer| {
            for id in ids_of(newer, HANDLED) {
                closing.remove(&id);
            }
            closing
                .iter()
                .map(|id| input(HANDLED, json!({"id": id, "by": by})))
                .collect()
        })?;
        Ok(closing.len())
    }
}

/// The entry ids the events of `event_type` among `events` name.
fn ids_of(events: &[Envelope], event_type: &str) -> Vec<String> {
    events
        .iter()
        .filter(|e| e.event_type == event_type)
        .filter_map(|e| e.payload.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_store_core::{
        ledger::LedgerId,
        ports::ledger::{Ack, Reading, State},
    };

    /// A ledger whose older events are below a floor: they are in the kept rows and in no read.
    struct Floored(LedgerId, Vec<Envelope>);

    impl Ledger for Floored {
        fn id(&self) -> &LedgerId {
            &self.0
        }
        fn append(&mut self, _: &[EventInput]) -> Result<Ack, Error> {
            unreachable!()
        }
        fn append_after(
            &mut self,
            _: &Positions,
            _: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
        ) -> Result<Written, Error> {
            unreachable!()
        }
        fn read(&self, _: &Positions) -> Result<Reading, Error> {
            Ok(Reading {
                events: self.1.clone(),
                ..Reading::default()
            })
        }
        fn get(&mut self, _: &str, _: &str) -> Result<Option<Row>, Error> {
            unreachable!()
        }
        fn select(&mut self, _: &str, _: &Query) -> Result<State, Error> {
            Ok(State {
                rows: vec![open_row("below-the-floor".into(), Value::Bool(true), true)],
                covers: Positions::new(),
                behind: true,
                incomplete: false,
            })
        }
    }

    #[test]
    fn a_fold_that_is_behind_keeps_what_a_floor_holds() {
        let mut ledger = Floored(LedgerId::parse("project:supervision").unwrap(), Vec::new());
        let found = find(&mut ledger, "queue", queue, &Query::default()).unwrap();
        assert_eq!(found.rows.len(), 1);
        assert_eq!(found.rows[0].key, "below-the-floor");
    }
}

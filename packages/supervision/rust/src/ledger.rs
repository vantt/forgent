//! The allocation ledger: what one project's allocator decided and what its machines did, as a pure fold of the
//! `supervision.ledger-*` events (shape: `contracts/allocation-ledger.v1.json`).
//!
//! The state is the set of live records, one per event that says something of an entry, a wait or a hold, and per
//! writing line a count of what was folded. No record replaces or absorbs another: "ended wins" and "latest" are
//! worked out when the state is read, by a join. "Latest" is judged by the step counter in the payload (ties by the
//! writing store's position), never by a clock.
//!
//! Records leave only by an event that names them ([`Forgotten`], written by the seat, [`State::forgetting`]). A
//! record is in the state exactly when it was counted and no counted event names it, so the same events give the
//! same state in any order, with any repeats, and [`State::merge`] of two such states is the state of all their
//! events. Nothing that changes with the moment of reading is kept in the state: the seat's present epoch, the
//! present claims and the time of day are [`Filters`] given to [`State::view`].

mod forget;

pub use forget::{Forgetting, FORGET_AFTER_SECS, FORGET_THINGS, STATE_WARN_BYTES};

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The reason a claim is given back with when its work failed: the entry of that run ends `failed`.
pub const WORK_FAILED: &str = "work-failed";

/// The ledger's own stream.
pub const STREAM: &str = "project:allocation";

pub const ASSIGNED: &str = "supervision.ledger-assigned";
pub const DIRECTED: &str = "supervision.ledger-directed";
pub const ENTRY: &str = "supervision.ledger-entry";
pub const WAIT: &str = "supervision.ledger-wait";
pub const WAIT_ENDED: &str = "supervision.ledger-wait-ended";
pub const HOLD: &str = "supervision.ledger-hold";
pub const HOLD_ENDED: &str = "supervision.ledger-hold-ended";
pub const PLACE_REQUESTED: &str = "supervision.ledger-place-requested";
pub const FORGOTTEN: &str = "supervision.ledger-forgotten";

/// One claim on an address. The epoch alone does not name it: a claim taken again after a release starts at 1.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ClaimRef {
    pub id: String,
    pub epoch: u64,
}

/// Which phase of which item: `artifact` is the address the run's claim is held on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PhaseKey {
    pub item: String,
    pub workflow: String,
    pub artifact: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Next,
    Running,
    Paused,
    Done,
    Failed,
}

/// What a machine reports of an entry. `next` is never reported: only the seat assigns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reported {
    Running,
    Paused,
    Done,
    Failed,
}

impl Reported {
    pub fn is_ended(self) -> bool {
        matches!(self, Reported::Done | Reported::Failed)
    }

    pub fn status(self) -> Status {
        match self {
            Reported::Running => Status::Running,
            Reported::Paused => Status::Paused,
            Reported::Done => Status::Done,
            Reported::Failed => Status::Failed,
        }
    }
}

/// Why an entry failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FailReason {
    Error,
    MachineLost,
    Cancelled,
}

/// Why an open entry is not moving. A field of its own, never a status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Waiting {
    Item,
    Person,
    HeavyStep,
    Time,
    Room,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PolicyRef {
    pub name: String,
    pub version: u32,
}

/// What chose a placement: the rule, and for a policy's choice the policy and the snapshot it saw.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Decision {
    pub rule: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<PolicyRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assigned {
    pub step: u64,
    pub entry: String,
    #[serde(flatten)]
    pub phase: PhaseKey,
    pub machine: String,
    pub seat_epoch: u64,
    #[serde(flatten)]
    pub decision: Decision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Move,
    Pause,
    Resume,
}

/// The seat's direction on an existing entry. `machine` and `decision` belong to a move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Directed {
    pub step: u64,
    pub entry: String,
    pub seat_epoch: u64,
    pub action: Action,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(flatten)]
    pub decision: Decision,
}

/// What the machine holding the claim reports. An ended report may carry no claim: an entry that never started is
/// cancelled, and a lost machine's entry is failed by the one that took over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub step: u64,
    pub entry: String,
    #[serde(flatten)]
    pub phase: PhaseKey,
    pub machine: String,
    pub status: Reported,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<FailReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<ClaimRef>,
    /// The entry was opened for a claim found held with none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub adopted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    OnMain,
    Released,
}

/// `item` waits for `on` to meet `condition`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Wait {
    pub wait: String,
    pub item: String,
    pub on: String,
    pub condition: Condition,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "kebab-case")]
pub enum HoldScope {
    All,
    NeedsPerson,
    Domain(String),
    Workflow(String),
    Goal(String),
    Item(String),
    Machine(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HoldLevel {
    NoNew,
    Pause,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Hold {
    pub hold: String,
    pub scope: HoldScope,
    pub level: HoldLevel,
    pub reason: String,
    /// An RFC 3339 UTC instant; none holds until released.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// Who placed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// When it was placed, an RFC 3339 UTC instant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitOpened {
    pub step: u64,
    #[serde(flatten)]
    pub wait: Wait,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitClosed {
    pub step: u64,
    pub wait: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldOpened {
    pub step: u64,
    #[serde(flatten)]
    pub hold: Hold,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldClosed {
    pub step: u64,
    pub hold: String,
}

/// This project asks for a place with the person. It lapses at `until` unless renewed; a renewal keeps `since`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlaceRequest {
    pub since: String,
    pub until: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRequested {
    pub step: u64,
    #[serde(flatten)]
    pub request: PlaceRequest,
}

/// What an event calls itself, in its payload. A line is one clone, in one boot, on one database file; `n` counts
/// 1, 2, 3 within it. The store's own number is not used: two copies of a disk give one number to two events, and an
/// event written again gets another number and keeps its payload.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Name {
    pub line: String,
    pub n: u64,
}

/// The records that go. Only the seat writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forgotten {
    pub step: u64,
    pub records: Vec<Name>,
}

/// One ledger event's payload, by its type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Body {
    Assigned(Assigned),
    Directed(Directed),
    Report(Report),
    Wait(WaitOpened),
    WaitEnded(WaitClosed),
    Hold(HoldOpened),
    HoldEnded(HoldClosed),
    PlaceRequested(PlaceRequested),
    Forgotten(Forgotten),
}

impl Body {
    pub fn event_type(&self) -> &'static str {
        match self {
            Body::Assigned(_) => ASSIGNED,
            Body::Directed(_) => DIRECTED,
            Body::Report(_) => ENTRY,
            Body::Wait(_) => WAIT,
            Body::WaitEnded(_) => WAIT_ENDED,
            Body::Hold(_) => HOLD,
            Body::HoldEnded(_) => HOLD_ENDED,
            Body::PlaceRequested(_) => PLACE_REQUESTED,
            Body::Forgotten(_) => FORGOTTEN,
        }
    }

    /// The body of an event of this ledger; `None` for a type that is not one. A field this release does not know
    /// is ignored; a payload that breaks a rule of the contract is refused with the rule.
    pub fn decode(event_type: &str, payload: &Value) -> Result<Option<Body>, String> {
        fn read<T: serde::de::DeserializeOwned>(payload: &Value) -> Result<T, String> {
            serde_json::from_value(payload.clone()).map_err(|e| e.to_string())
        }
        let body = match event_type {
            ASSIGNED => Body::Assigned(read(payload)?),
            DIRECTED => Body::Directed(read(payload)?),
            ENTRY => Body::Report(read(payload)?),
            WAIT => Body::Wait(read(payload)?),
            WAIT_ENDED => Body::WaitEnded(read(payload)?),
            HOLD => Body::Hold(read(payload)?),
            HOLD_ENDED => Body::HoldEnded(read(payload)?),
            PLACE_REQUESTED => Body::PlaceRequested(read(payload)?),
            FORGOTTEN => Body::Forgotten(read(payload)?),
            _ => return Ok(None),
        };
        body.validate()
            .map_err(|why| format!("{event_type}: {why}"))?;
        Ok(Some(body))
    }

    /// The payload of the event that writes this body under `name`.
    pub fn payload(&self, name: &Name) -> Value {
        let mut payload = serde_json::to_value(self).expect("the ledger's records serialize");
        payload["line"] = name.line.clone().into();
        payload["n"] = name.n.into();
        payload
    }

    /// The rules of the contract that the types alone do not hold.
    pub fn validate(&self) -> Result<(), &'static str> {
        let require = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
        let named = |phase: &PhaseKey| {
            !phase.item.is_empty() && !phase.workflow.is_empty() && !phase.artifact.is_empty()
        };
        match self {
            Body::Assigned(a) => require(
                !a.entry.is_empty() && named(&a.phase) && !a.machine.is_empty(),
                "an assignment names its entry, phase and machine",
            ),
            Body::Directed(d) => {
                require(!d.entry.is_empty(), "a direction names its entry")?;
                require(
                    d.action != Action::Move || d.machine.is_some(),
                    "a move names a machine",
                )
            }
            Body::Report(r) => {
                require(
                    !r.entry.is_empty() && named(&r.phase) && !r.machine.is_empty(),
                    "a report names its entry, phase and machine",
                )?;
                require(
                    r.status.is_ended() || r.claim.is_some(),
                    "a running or paused entry names its claim",
                )?;
                require(
                    (r.status == Reported::Failed) == r.reason.is_some(),
                    "a failed entry, and only it, carries a reason",
                )
            }
            Body::Wait(w) => require(
                !w.wait.wait.is_empty() && !w.wait.item.is_empty() && !w.wait.on.is_empty(),
                "a wait names itself and both items",
            ),
            Body::WaitEnded(w) => require(!w.wait.is_empty(), "the end of a wait names it"),
            Body::Hold(h) => require(
                !h.hold.hold.is_empty()
                    && h.hold.until.as_deref().is_none_or(is_instant)
                    && h.hold.since.as_deref().is_none_or(is_instant),
                "a hold names itself, and its instants are instants",
            ),
            Body::HoldEnded(h) => require(!h.hold.is_empty(), "the end of a hold names it"),
            Body::PlaceRequested(p) => require(
                is_instant(&p.request.since) && is_instant(&p.request.until),
                "a request for a place carries two instants",
            ),
            Body::Forgotten(f) => require(
                !f.records.is_empty() && f.records.iter().all(|r| !r.line.is_empty() && r.n > 0),
                "a forgetting names records, each by line and number",
            ),
        }
    }

    fn step(&self) -> u64 {
        match self {
            Body::Assigned(x) => x.step,
            Body::Directed(x) => x.step,
            Body::Report(x) => x.step,
            Body::Wait(x) => x.step,
            Body::WaitEnded(x) => x.step,
            Body::Hold(x) => x.step,
            Body::HoldEnded(x) => x.step,
            Body::PlaceRequested(x) => x.step,
            Body::Forgotten(x) => x.step,
        }
    }

    /// Whether the event leaves a record: a request for a place joins the state's own, a forgetting only takes.
    fn is_record(&self) -> bool {
        !matches!(self, Body::PlaceRequested(_) | Body::Forgotten(_))
    }
}

fn seconds(instant: &str) -> Option<u64> {
    fgos_identity::text::iso_utc_secs(instant)
}

fn is_instant(text: &str) -> bool {
    seconds(text).is_some()
}

/// One stored event of the ledger. `origin` and `seq` are the writing store's position, `at` the instant it was
/// written in seconds: it ages ended things and orders nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub origin: String,
    pub seq: u64,
    pub at: u64,
    pub name: Name,
    pub body: Body,
}

impl Event {
    /// The name a stored payload carries.
    pub fn name_of(payload: &Value) -> Result<Name, String> {
        let name: Name = serde_json::from_value(payload.clone()).map_err(|e| e.to_string())?;
        if name.line.is_empty() || name.n == 0 {
            return Err("an event names itself by line and number".to_owned());
        }
        Ok(name)
    }
}

/// Where a record stands among records of the same thing. `epoch` is the seat's for what the seat writes, else 0.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Stamp {
    epoch: u64,
    step: u64,
    origin: String,
    seq: u64,
}

/// A record and its stamp; the greater one is the later one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Latest<T> {
    stamp: Stamp,
    value: T,
}

fn latest<T>(stamp: Stamp, value: T) -> Latest<T> {
    Latest { stamp, value }
}

fn join<T: Ord + Clone>(mine: &mut Option<T>, theirs: &Option<T>) {
    if theirs > mine {
        mine.clone_from(theirs);
    }
}

fn join_map<T: Ord + Clone>(mine: &mut BTreeMap<String, T>, theirs: &BTreeMap<String, T>) {
    for (key, value) in theirs {
        match mine.get_mut(key) {
            Some(held) if *held < *value => held.clone_from(value),
            Some(_) => {}
            None => {
                mine.insert(key.clone(), value.clone());
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Placement {
    machine: String,
    decision: Decision,
    waiting: Option<Waiting>,
    at: u64,
}

/// A report of a machine: the whole record of an ended entry, and of a running one under one claim.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Fact {
    phase: PhaseKey,
    machine: String,
    status: Reported,
    reason: Option<FailReason>,
    waiting: Option<Waiting>,
    run: Option<String>,
    claim: Option<ClaimRef>,
    adopted: bool,
    at: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Open {
    phase: Option<Latest<PhaseKey>>,
    placement: Option<Latest<Placement>>,
    direction: Option<Latest<Action>>,
    /// The latest report under each claim: which one counts is known only when reading.
    reports: BTreeMap<String, Latest<Fact>>,
}

/// What the records of one entry id say together.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Slot {
    Open(Box<Open>),
    Ended(Box<Latest<Fact>>),
}

impl Slot {
    fn merge(&mut self, other: Slot) {
        match (self, other) {
            (Slot::Open(mine), Slot::Open(theirs)) => {
                join(&mut mine.phase, &theirs.phase);
                join(&mut mine.placement, &theirs.placement);
                join(&mut mine.direction, &theirs.direction);
                join_map(&mut mine.reports, &theirs.reports);
            }
            (Slot::Ended(mine), Slot::Ended(theirs)) => {
                if *theirs > **mine {
                    *mine = theirs;
                }
            }
            (Slot::Ended(_), Slot::Open(_)) => {}
            (mine, theirs) => *mine = theirs,
        }
    }
}

/// A wait or a hold by id: ended wins over any opening, however late it arrives.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Span<T> {
    Open(Latest<T>),
    Ended,
}

fn join_span<T: Ord>(mine: &mut BTreeMap<String, Span<T>>, id: &str, theirs: Span<T>) {
    match mine.get_mut(id) {
        Some(held) if *held < theirs => *held = theirs,
        Some(_) => {}
        None => {
            mine.insert(id.to_owned(), theirs);
        }
    }
}

/// What some records say together: the join they are read by.
#[derive(Debug, Default, PartialEq, Eq)]
struct Joined {
    entries: BTreeMap<String, Slot>,
    waits: BTreeMap<String, Span<Wait>>,
    holds: BTreeMap<String, Span<Hold>>,
}

impl Joined {
    fn of<'a>(records: impl IntoIterator<Item = &'a Record>) -> Joined {
        let mut joined = Joined::default();
        for record in records {
            joined.add(record);
        }
        joined
    }

    fn entry(&mut self, id: &str, slot: Slot) {
        match self.entries.get_mut(id) {
            Some(held) => held.merge(slot),
            None => {
                self.entries.insert(id.to_owned(), slot);
            }
        }
    }

    fn add(&mut self, record: &Record) {
        let body = &record.body;
        let stamp = |epoch: u64| Stamp {
            epoch,
            step: body.step(),
            origin: record.origin.clone(),
            seq: record.seq,
        };
        match body {
            Body::Assigned(a) => {
                let placement = Placement {
                    machine: a.machine.clone(),
                    decision: a.decision.clone(),
                    waiting: a.waiting,
                    at: record.at,
                };
                let open = Open {
                    phase: Some(latest(stamp(a.seat_epoch), a.phase.clone())),
                    placement: Some(latest(stamp(a.seat_epoch), placement)),
                    ..Open::default()
                };
                self.entry(&a.entry, Slot::Open(Box::new(open)));
            }
            Body::Directed(d) => {
                let mut open = Open::default();
                match (d.action, &d.machine) {
                    (Action::Move, Some(machine)) => {
                        let placement = Placement {
                            machine: machine.clone(),
                            decision: d.decision.clone(),
                            waiting: None,
                            at: record.at,
                        };
                        open.placement = Some(latest(stamp(d.seat_epoch), placement));
                    }
                    (action, _) => open.direction = Some(latest(stamp(d.seat_epoch), action)),
                }
                self.entry(&d.entry, Slot::Open(Box::new(open)));
            }
            Body::Report(r) => {
                let fact = Fact {
                    phase: r.phase.clone(),
                    machine: r.machine.clone(),
                    status: r.status,
                    reason: r.reason,
                    waiting: r.waiting,
                    run: r.run.clone(),
                    claim: r.claim.clone(),
                    adopted: r.adopted,
                    at: record.at,
                };
                let fact = latest(stamp(0), fact);
                let slot = match &r.claim {
                    _ if r.status.is_ended() => Slot::Ended(Box::new(fact)),
                    claim => {
                        let key = claim
                            .as_ref()
                            .map(|c| format!("{}@{}", c.id, c.epoch))
                            .unwrap_or_default();
                        Slot::Open(Box::new(Open {
                            phase: Some(latest(stamp(0), r.phase.clone())),
                            reports: BTreeMap::from([(key, fact)]),
                            ..Open::default()
                        }))
                    }
                };
                self.entry(&r.entry, slot);
            }
            Body::Wait(w) => {
                let open = Span::Open(latest(stamp(0), w.wait.clone()));
                join_span(&mut self.waits, &w.wait.wait, open);
            }
            Body::WaitEnded(w) => join_span(&mut self.waits, &w.wait, Span::Ended),
            Body::Hold(h) => {
                let open = Span::Open(latest(stamp(0), h.hold.clone()));
                join_span(&mut self.holds, &h.hold.hold, open);
            }
            Body::HoldEnded(h) => join_span(&mut self.holds, &h.hold, Span::Ended),
            Body::PlaceRequested(_) | Body::Forgotten(_) => {}
        }
    }
}

/// One live record: the event as folded.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    origin: String,
    seq: u64,
    at: u64,
    body: Body,
}

impl Record {
    fn value(&self) -> Value {
        serde_json::json!({
            "type": self.body.event_type(),
            "origin": self.origin,
            "seq": self.seq,
            "at": self.at,
            "payload": self.body,
        })
    }

    fn read(value: &Value) -> Result<Record, String> {
        let missing = |key: &str| format!("a record names its {key}");
        let text = |key: &str| value[key].as_str().ok_or_else(|| missing(key));
        let number = |key: &str| value[key].as_u64().ok_or_else(|| missing(key));
        let body = Body::decode(text("type")?, &value["payload"])?
            .ok_or_else(|| "a record of another ledger".to_owned())?;
        Ok(Record {
            origin: text("origin")?.to_owned(),
            seq: number("seq")?,
            at: number("at")?,
            body,
        })
    }

    /// Takes the other of two records that gave themselves one name (a database put back within one boot, a
    /// virtual machine copied with its memory): every clone keeps the same one.
    fn keep_one(&mut self, other: &Record) {
        let text = |record: &Record| record.value().to_string();
        if other != self && text(other) > text(self) {
            self.clone_from(other);
        }
    }
}

/// What was folded of one line: the highest number, the numbers that have a record, and the numbers up to `upto`
/// that no record or forgetting has taken: not come, or come with an event that leaves no record (a request for a
/// place, a forgetting). Such an event does not count its number, so a record that gave itself the same name is kept
/// whichever of the two is folded first. A number a forgetting names counts as folded even if it never came.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Counted {
    upto: u64,
    live: BTreeSet<u64>,
    missing: BTreeSet<u64>,
}

impl Counted {
    fn has(&self, n: u64) -> bool {
        n <= self.upto && !self.missing.contains(&n)
    }

    /// The line has given numbers up to `n`; those not counted stay so.
    fn reach(&mut self, n: u64) {
        if n > self.upto {
            self.missing.extend(self.upto + 1..=n);
            self.upto = n;
        }
    }

    fn count(&mut self, n: u64) {
        self.reach(n);
        self.missing.remove(&n);
    }

    /// A number stays live when each side either has it live or has not counted it.
    fn merge(&mut self, other: &Counted) {
        let live = self
            .live
            .union(&other.live)
            .filter(|n| {
                (self.live.contains(n) || !self.has(**n))
                    && (other.live.contains(n) || !other.has(**n))
            })
            .copied()
            .collect();
        let missing = self
            .missing
            .union(&other.missing)
            .filter(|n| !self.has(**n) && !other.has(**n))
            .copied()
            .collect();
        *self = Counted {
            upto: self.upto.max(other.upto),
            live,
            missing,
        };
    }
}

/// The folded ledger. A store keeps it as one row per part ([`State::parts`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    seat_epoch: u64,
    step: u64,
    records: BTreeMap<Name, Record>,
    counted: BTreeMap<String, Counted>,
    place: Option<Latest<PlaceRequest>>,
}

/// What decides which records count now; none of it is part of the state.
#[derive(Debug, Clone, Copy)]
pub struct Filters<'a> {
    /// The seat's present epoch: an assignment or direction of an older one is dropped.
    pub seat_epoch: u64,
    /// The present claim on each address: a running or paused report under another claim is dropped.
    pub claims: &'a BTreeMap<String, ClaimRef>,
    pub now: u64,
    /// How long an ended entry stays in the view (`supervisor.ledgerKeepHours`).
    pub keep_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Directive {
    pub action: Action,
    /// Names the direction, so it is acted on once.
    pub step: u64,
}

/// One run of one phase, on one machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub entry: String,
    #[serde(flatten)]
    pub phase: PhaseKey,
    pub machine: String,
    pub status: Status,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<FailReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<ClaimRef>,
    /// What placed it; none for an entry no seat of this epoch placed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
    /// The seat's pause or resume that stands on an open entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directed: Option<Directive>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub adopted: bool,
    /// When the record that gives the status was written, in seconds.
    pub at: u64,
}

/// The ledger as it reads now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// Ordered by phase, then entry id.
    pub entries: Vec<Entry>,
    pub waits: Vec<Wait>,
    pub holds: Vec<Hold>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_request: Option<PlaceRequest>,
}

impl State {
    pub fn fold<'a>(events: impl IntoIterator<Item = &'a Event>) -> State {
        let mut state = State::default();
        for event in events {
            state.apply(event);
        }
        state
    }

    /// Folds one event. The fold of the store's rows is this one, over the parts the event touches
    /// ([`State::touched`]).
    pub fn apply(&mut self, event: &Event) {
        let body = &event.body;
        self.step = self.step.max(body.step());
        match body {
            Body::Assigned(a) => self.seat_epoch = self.seat_epoch.max(a.seat_epoch),
            Body::Directed(d) => self.seat_epoch = self.seat_epoch.max(d.seat_epoch),
            Body::PlaceRequested(p) => {
                let stamp = Stamp {
                    epoch: 0,
                    step: p.step,
                    origin: event.origin.clone(),
                    seq: event.seq,
                };
                join(&mut self.place, &Some(latest(stamp, p.request.clone())));
            }
            _ => {}
        }
        let record = body.is_record().then(|| Record {
            origin: event.origin.clone(),
            seq: event.seq,
            at: event.at,
            body: body.clone(),
        });
        let name = &event.name;
        let counted = self.counted.entry(name.line.clone()).or_default();
        match record {
            None => counted.reach(name.n),
            Some(record) if !counted.has(name.n) => {
                counted.count(name.n);
                counted.live.insert(name.n);
                self.records.insert(name.clone(), record);
            }
            Some(record) => {
                if let Some(held) = self.records.get_mut(name) {
                    held.keep_one(&record);
                }
            }
        }
        if let Body::Forgotten(forgotten) = body {
            for name in &forgotten.records {
                self.records.remove(name);
                let counted = self.counted.entry(name.line.clone()).or_default();
                counted.count(name.n);
                counted.live.remove(&name.n);
            }
        }
    }

    fn has_counted(&self, name: &Name) -> bool {
        self.counted
            .get(&name.line)
            .is_some_and(|counted| counted.has(name.n))
    }

    /// The state of the events of both: a record stays when each side either has it or has not counted it, so what
    /// one side forgot goes, and what it never saw stays. Commutative, associative and idempotent.
    pub fn merge(&mut self, other: &State) {
        self.seat_epoch = self.seat_epoch.max(other.seat_epoch);
        self.step = self.step.max(other.step);
        join(&mut self.place, &other.place);
        self.records
            .retain(|name, _| other.records.contains_key(name) || !other.has_counted(name));
        for (name, record) in &other.records {
            if let Some(held) = self.records.get_mut(name) {
                held.keep_one(record);
            } else if !self.has_counted(name) {
                self.records.insert(name.clone(), record.clone());
            }
        }
        for (line, theirs) in &other.counted {
            match self.counted.get_mut(line) {
                Some(mine) => mine.merge(theirs),
                None => {
                    self.counted.insert(line.clone(), theirs.clone());
                }
            }
        }
    }

    /// The highest seat epoch any record was written under: a new seat starts above it.
    pub fn highest_seat_epoch(&self) -> u64 {
        self.seat_epoch
    }

    /// The step a writer that read this state puts on its next event.
    pub fn next_step(&self) -> u64 {
        self.step + 1
    }

    /// The name of the next event of `line`.
    pub fn next_name(&self, line: &str) -> Name {
        Name {
            line: line.to_owned(),
            n: self.counted.get(line).map_or(0, |counted| counted.upto) + 1,
        }
    }

    fn joined(&self) -> Joined {
        Joined::of(self.records.values())
    }

    /// Every entry a machine has reported started and not ended, whatever claim it was reported under: what a
    /// machine holds against its claims. The latest report of each entry.
    pub fn started(&self) -> Vec<Entry> {
        self.joined()
            .entries
            .iter()
            .filter_map(|(id, slot)| {
                let Slot::Open(open) = slot else { return None };
                let report = open.reports.values().max()?;
                let listed_again = open
                    .placement
                    .as_ref()
                    .is_some_and(|p| p.stamp.step > report.stamp.step);
                (!listed_again).then(|| entry_of(id, &report.value))
            })
            .collect()
    }

    /// The assignment of the latest seat that `slot` holds for `machine` and no machine has reported on.
    fn unreported<'a>(&self, slot: &'a Slot, machine: &str) -> Option<(&'a Stamp, &'a PhaseKey)> {
        let Slot::Open(open) = slot else { return None };
        let phase = &open.phase.as_ref()?.value;
        let placement = open.placement.as_ref()?;
        let unspent = open
            .reports
            .values()
            .all(|r| r.stamp.step < placement.stamp.step);
        (unspent && placement.stamp.epoch >= self.seat_epoch && placement.value.machine == machine)
            .then_some((&placement.stamp, phase))
    }

    /// The assignments of the latest seat no machine has reported on, placed on `machine`, in the order they were
    /// placed: the machine's list, top first.
    pub fn list_of(&self, machine: &str) -> Vec<PhaseKey> {
        let joined = self.joined();
        let mut listed: Vec<(&Stamp, &PhaseKey)> = joined
            .entries
            .values()
            .filter_map(|slot| self.unreported(slot, machine))
            .collect();
        listed.sort_by_key(|(at, _)| (at.step, at.seq));
        listed.into_iter().map(|(_, phase)| phase.clone()).collect()
    }

    /// The assignment no machine has reported on, of `artifact` on `machine`: the entry a start under way there is.
    pub fn listed(&self, artifact: &str, machine: &str) -> Option<(String, PhaseKey)> {
        self.joined().entries.iter().find_map(|(id, slot)| {
            let (_, phase) = self.unreported(slot, machine)?;
            (phase.artifact == artifact).then(|| (id.clone(), phase.clone()))
        })
    }

    /// The state cut into parts, so a store keeps and rewrites only what an event touches: `head`, `place`, one
    /// `record/<line>/<n>` per record and one `counted/<line>` per line.
    pub fn parts(&self) -> Vec<(String, Value)> {
        let mut keys = vec!["head".to_owned()];
        keys.extend(self.counted.keys().map(|line| counted_key(line)));
        keys.extend(self.records.keys().map(record_key));
        keys.push("place".to_owned());
        keys.into_iter()
            .filter_map(|key| self.part_of(&key).map(|value| (key, value)))
            .collect()
    }

    /// The keys of the parts folding `event` reads or writes.
    pub fn touched(event: &Event) -> Vec<String> {
        let mut keys = vec![
            "head".to_owned(),
            counted_key(&event.name.line),
            record_key(&event.name),
        ];
        match &event.body {
            Body::PlaceRequested(_) => keys.push("place".to_owned()),
            Body::Forgotten(forgotten) => {
                for name in &forgotten.records {
                    keys.push(counted_key(&name.line));
                    keys.push(record_key(name));
                }
            }
            _ => {}
        }
        keys.sort();
        keys.dedup();
        keys
    }

    /// The part `key` as it is kept; none when the state holds none.
    pub fn part_of(&self, key: &str) -> Option<Value> {
        fn value<T: Serialize>(part: &T) -> Value {
            serde_json::to_value(part).expect("the ledger's records serialize")
        }
        match key.split_once('/') {
            Some(("counted", line)) => self.counted.get(line).map(value),
            Some(("record", name)) => self.records.get(&name_of_key(name)?).map(Record::value),
            None if key == "head" => {
                Some(serde_json::json!({ "seatEpoch": self.seat_epoch, "step": self.step }))
            }
            None if key == "place" => self.place.as_ref().map(value),
            _ => None,
        }
    }

    /// Puts the kept part `key` into the state. The parts of one state agree, so none is judged against another;
    /// two states are put together with [`State::merge`].
    pub fn load(&mut self, key: &str, value: &Value) -> Result<(), String> {
        fn read<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, String> {
            serde_json::from_value(value.clone()).map_err(|e| e.to_string())
        }
        let unknown = || format!("{key} is no part of the ledger");
        match key.split_once('/') {
            Some(("counted", line)) => {
                self.counted.insert(line.to_owned(), read(value)?);
            }
            Some(("record", name)) => {
                let name = name_of_key(name).ok_or_else(unknown)?;
                self.records.insert(name, Record::read(value)?);
            }
            None if key == "head" => {
                self.seat_epoch = read(&value["seatEpoch"])?;
                self.step = read(&value["step"])?;
            }
            None if key == "place" => self.place = Some(read(value)?),
            _ => return Err(unknown()),
        }
        Ok(())
    }

    /// The state that holds exactly one of [`State::parts`].
    pub fn part(key: &str, value: &Value) -> Result<State, String> {
        let mut state = State::default();
        state.load(key, value)?;
        Ok(state)
    }

    /// Whether the part `key` is a record its line no longer holds live, given the line's kept count.
    pub(crate) fn is_dead(key: &str, part: impl Fn(&str) -> Option<Value>) -> bool {
        let Some(name) = key.strip_prefix("record/").and_then(name_of_key) else {
            return false;
        };
        part(&counted_key(&name.line))
            .and_then(|value| serde_json::from_value::<Counted>(value).ok())
            .is_some_and(|counted| !counted.live.contains(&name.n))
    }

    pub fn view(&self, filters: &Filters<'_>) -> View {
        let joined = self.joined();
        // At most one open entry of a phase: a claimed one before an assigned one, then the latest.
        let mut open: BTreeMap<&PhaseKey, ((bool, &Stamp), Entry)> = BTreeMap::new();
        for (id, slot) in &joined.entries {
            let Slot::Open(record) = slot else { continue };
            let Some((rank, phase, entry)) = open_entry(id, record, filters) else {
                continue;
            };
            if open.get(phase).is_none_or(|(held, _)| *held < rank) {
                open.insert(phase, (rank, entry));
            }
        }
        let mut entries: Vec<Entry> = open.into_values().map(|(_, entry)| entry).collect();

        let open_items: BTreeSet<&str> = entries.iter().map(|e| e.phase.item.as_str()).collect();
        let waits: Vec<Wait> = joined
            .waits
            .values()
            .filter_map(|wait| match wait {
                Span::Open(w) if open_items.contains(w.value.item.as_str()) => {
                    Some(w.value.clone())
                }
                _ => None,
            })
            .collect();
        let waited: BTreeSet<&str> = waits
            .iter()
            .flat_map(|w| [w.item.as_str(), w.on.as_str()])
            .collect();
        for (id, slot) in &joined.entries {
            let Slot::Ended(record) = slot else { continue };
            let fact = &record.value;
            if filters.now.saturating_sub(fact.at) < filters.keep_secs
                || waited.contains(fact.phase.item.as_str())
            {
                entries.push(entry_of(id, fact));
            }
        }
        entries.sort_by(|a, b| (&a.phase, &a.entry).cmp(&(&b.phase, &b.entry)));

        let ahead = |instant: &str| seconds(instant).is_none_or(|at| at > filters.now);
        View {
            entries,
            waits,
            holds: joined
                .holds
                .values()
                .filter_map(|hold| match hold {
                    Span::Open(h) if h.value.until.as_deref().is_none_or(ahead) => {
                        Some(h.value.clone())
                    }
                    _ => None,
                })
                .collect(),
            place_request: self
                .place
                .as_ref()
                .filter(|p| ahead(&p.value.until))
                .map(|p| p.value.clone()),
        }
    }
}

fn counted_key(line: &str) -> String {
    format!("counted/{line}")
}

fn record_key(name: &Name) -> String {
    format!("record/{}/{}", name.line, name.n)
}

fn name_of_key(rest: &str) -> Option<Name> {
    let (line, n) = rest.rsplit_once('/')?;
    Some(Name {
        line: line.to_owned(),
        n: n.parse().ok()?,
    })
}

/// The entry an open record reads as, with the rank that settles two entries of one phase.
fn open_entry<'a>(
    id: &str,
    open: &'a Open,
    filters: &Filters<'_>,
) -> Option<((bool, &'a Stamp), &'a PhaseKey, Entry)> {
    let phase = &open.phase.as_ref()?.value;
    let placement = open
        .placement
        .as_ref()
        .filter(|p| p.stamp.epoch >= filters.seat_epoch);
    let present = filters.claims.get(&phase.artifact);
    let claimed = open
        .reports
        .values()
        .filter(|r| present.is_some() && r.value.claim.as_ref() == present)
        .max();
    let (rank, mut entry) = match claimed {
        Some(report) => {
            let mut entry = entry_of(id, &report.value);
            entry.decision = placement.map(|p| p.value.decision.clone());
            ((true, &report.stamp), entry)
        }
        None => {
            // A report spends the assignment before it: only a later one makes the entry `next` again.
            let placement =
                placement.filter(|p| open.reports.values().all(|r| r.stamp.step < p.stamp.step))?;
            let value = &placement.value;
            let entry = Entry {
                entry: id.to_owned(),
                phase: phase.clone(),
                machine: value.machine.clone(),
                status: Status::Next,
                reason: None,
                waiting: value.waiting,
                run: None,
                claim: None,
                decision: Some(value.decision.clone()),
                directed: None,
                adopted: false,
                at: value.at,
            };
            ((false, &placement.stamp), entry)
        }
    };
    entry.directed = open
        .direction
        .as_ref()
        .filter(|d| d.stamp.epoch >= filters.seat_epoch)
        .map(|d| Directive {
            action: d.value,
            step: d.stamp.step,
        });
    Some((rank, phase, entry))
}

fn entry_of(id: &str, fact: &Fact) -> Entry {
    Entry {
        entry: id.to_owned(),
        phase: fact.phase.clone(),
        machine: fact.machine.clone(),
        status: fact.status.status(),
        reason: fact.reason,
        waiting: fact.waiting,
        run: fact.run.clone(),
        claim: fact.claim.clone(),
        decision: None,
        directed: None,
        adopted: fact.adopted,
        at: fact.at,
    }
}

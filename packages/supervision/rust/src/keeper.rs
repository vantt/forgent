//! Domain-neutral scheduling. The decision function is pure; ports supply source facts, current
//! actor/capacity facts and the keeper's Store history, and execute its decisions.
use fgos_identity::text::{iso_utc, iso_utc_secs};
use serde::{de::Error, Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};

fn nonempty<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = String::deserialize(d)?;
    if value.is_empty() {
        return Err(D::Error::custom("must not be empty"));
    }
    Ok(value)
}

// Optional means absent, not null, as in the JSON contract.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

/// Milliseconds of a canonical UTC instant. Reuse Identity's civil-time conversion and formatter
/// to reject normalized invalid dates, malformed fractions and pre-epoch input.
fn instant(text: &str) -> Option<i128> {
    if !matches!(text.len(), 20 | 24) || !text.is_ascii() {
        return None;
    }
    let seconds = iso_utc_secs(text)?;
    let millis = match text.split_once('.') {
        Some((_, fraction)) => fraction.strip_suffix('Z')?.parse::<u32>().ok()?,
        None => 0,
    };
    let canonical = iso_utc(seconds, millis);
    if text != canonical && text != canonical.replace(".000Z", "Z") {
        return None;
    }
    Some(i128::from(seconds) * 1000 + i128::from(millis))
}

fn until<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    let text = String::deserialize(d)?;
    if instant(&text).is_none() {
        return Err(D::Error::custom(format!("invalid until: {text}")));
    }
    Ok(Some(text))
}

/// IDs are supplied by the domain. Deserialization refuses unknown fields by name at every level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    #[serde(deserialize_with = "nonempty")]
    pub item: String,
    #[serde(deserialize_with = "nonempty")]
    pub step: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub waiting_on: Option<WaitingOn>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub needs: Option<Need>,
    /// Why the record has no `needs` on purpose (`all-parked`, `case-runner:<ref>`): the keeper holds it with
    /// this reason instead of raising `needs-missing`.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub hold: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub outcome: Option<Outcome>,
    /// Why the router chose this step, when a route chose it.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaitingOn {
    pub kind: WaitKind,
    #[serde(rename = "ref", deserialize_with = "nonempty")]
    pub reference: String,
    #[serde(
        default,
        deserialize_with = "until",
        skip_serializing_if = "Option::is_none"
    )]
    pub until: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitKind {
    Actor,
    Time,
    Event,
    Person,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Need {
    pub kind: NeedKind,
    #[serde(rename = "ref", deserialize_with = "nonempty")]
    pub reference: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_rounds: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NeedKind {
    Role,
    Actor,
    Capability,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Done,
    Withdrawn,
    Wontfix,
    Cancelled,
}

pub type Key = (String, String);
impl Record {
    pub fn key(&self) -> Key {
        (self.item.clone(), self.step.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorState {
    Live,
    NotLive,
    /// Includes unresolved identity and a holder in another project. Neither is free.
    Unknown,
}

/// Facts from the record's own source and the need resolver, not domain state interpreted here.
#[derive(Debug, Clone)]
pub struct Input {
    pub record: Record,
    pub item_closed: bool,
    pub actor: ActorState,
}

/// The hold of a start no seat or worker lane is free for.
pub const RESOURCE_HELD: &str = "resource-held";
/// The hold of a start the run's budget no longer covers.
pub const START_CAP: &str = "start-cap";
/// The host's code of a start the seat pool refused, and the hold recorded after that start.
pub const POOL_FULL: &str = "lane-pool-full";

/// What a start takes from the machine's seat pool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seat {
    /// A head seat, for this lead or planner role.
    Head(String),
    Worker,
}

/// How many starts one keeper run may still make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Starts {
    /// The machine has no level: one number every start counts against.
    Shared(usize),
    /// The machine has a level: a start counts against the seats of its kind, one that takes no seat is free.
    Seats { heads: usize, workers: usize },
}

impl From<usize> for Starts {
    fn from(starts: usize) -> Self {
        Self::Shared(starts)
    }
}

impl Starts {
    /// Counts one start; `false` when the budget it falls under is used up.
    fn take(&mut self, seat: Option<&Seat>) -> bool {
        let left = match (self, seat) {
            (Self::Shared(left), _) => left,
            (Self::Seats { heads, .. }, Some(Seat::Head(_))) => heads,
            (Self::Seats { workers, .. }, Some(Seat::Worker)) => workers,
            (Self::Seats { .. }, None) => return true,
        };
        let free = *left > 0;
        *left = left.saturating_sub(1);
        free
    }
}

/// Remaining start budget after admission, and per-step holds from the existing cap/referee doors.
/// A hold's value is the owning door's reason code (for example `resource-held`).
#[derive(Debug, Clone)]
pub struct Caps {
    pub starts: Starts,
    /// The seat each step's start would take; a step without one takes none.
    pub takes: BTreeMap<Key, Seat>,
    pub held: BTreeMap<Key, String>,
    /// The queue ids of the open `due` events: a timed wait is released by its event, never by the clock.
    pub due: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Action {
    Start,
    Wake,
    Hold,
    Raise {
        event: String,
        /// Logical deduplication key; Queue's adapter encodes this into its 16-hex id vocabulary.
        id: String,
    },
}

/// The payload of the corresponding `supervision.keeper-*` Store record. Only executed
/// decisions enter history: starts are recorded before attempting the effect (a failed attempt
/// consumes a round); raises are recorded after the raise door accepts them so failures retry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub item: String,
    pub step: String,
    pub action: Action,
    pub reason: String,
}
impl Decision {
    pub fn event_type(&self) -> &'static str {
        match self.action {
            Action::Start => "supervision.keeper-start",
            Action::Wake => "supervision.keeper-wake",
            Action::Hold => "supervision.keeper-hold",
            Action::Raise { .. } => "supervision.keeper-raise",
        }
    }
}

/// The entry kind of a record wait with an `until`; the scheduler raises one `due` event for it at the instant.
pub const WAIT_DUE_KIND: &str = "wait-until";

/// The stable id of a `due` event: one entry (kind, reference, instant in seconds) is one event. The scheduler's
/// `DueEntry::id` spells the same text; the host's scheduler test owns their agreement.
pub fn due_stable_id(kind: &str, reference: &str, instant_sec: i64) -> String {
    format!("due:{kind}:{reference}:{instant_sec}")
}

/// The queue id of the `due` event for a stable id.
pub fn due_event_id(stable: &str) -> String {
    crate::queue::event_id(crate::queue::DUE_KIND, stable, "")
}

/// The scheduler entry a record's wait stands for: its reference (`item:step`) and the second its `until` falls
/// due. `None` for a record with no timed wait.
pub fn wait_entry(record: &Record) -> Option<(String, i64)> {
    let until = record.waiting_on.as_ref()?.until.as_deref()?;
    let ms = instant(until)?;
    Some((
        format!("{}:{}", record.item, record.step),
        i64::try_from(ms / 1000).ok()?,
    ))
}

/// Whether the record's wait still holds it. A wait with no `until` (a person, an event) holds until its own
/// door clears it; a wait with an `until` holds until the scheduler's `due` event for it is open in `due` (the
/// queue ids of the open `due` events). The keeper reads no clock.
pub fn wait_holds(record: &Record, due: &BTreeSet<String>) -> bool {
    match (&record.waiting_on, wait_entry(record)) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(_), Some((reference, at))) => {
            !due.contains(&due_event_id(&due_stable_id(WAIT_DUE_KIND, &reference, at)))
        }
    }
}

/// The rounds a step has used: its recorded starts, less those the seat pool refused.
pub fn rounds(past: &[Decision], item: &str, step: &str) -> usize {
    let mut rounds: usize = 0;
    let mut open = false;
    for d in past.iter().filter(|d| d.item == item && d.step == step) {
        match d.action {
            Action::Start => {
                rounds += 1;
                open = true;
            }
            Action::Hold if open && d.reason == POOL_FULL => {
                rounds -= 1;
                open = false;
            }
            _ => {}
        }
    }
    rounds
}

/// Decide for all sources together. This never changes or closes a domain record. A wait whose `due` event is
/// open (`caps.due`) no longer holds its record, so a not-live actor gets `Start` like any actionable record;
/// caps block starts, not delivery to an already-live actor.
pub fn decide(records: &[Input], past: &[Decision], caps: &Caps) -> Vec<Decision> {
    changed(judge(records, past, caps), past)
}

/// The decisions that need an event or effect. Starts consume rounds; unchanged open holds, alarms and live-player
/// delivery need none until the step's recorded decision changes.
pub(crate) fn changed(decisions: Vec<Decision>, past: &[Decision]) -> Vec<Decision> {
    decisions
        .into_iter()
        .filter(|decision| {
            decision.action == Action::Start
                || past
                    .iter()
                    .rev()
                    .find(|d| d.item == decision.item && d.step == decision.step)
                    != Some(decision)
        })
        .collect()
}

/// [`decide`] with the unchanged decisions still in, so every hold in force can be read.
pub(crate) fn judge(records: &[Input], past: &[Decision], caps: &Caps) -> Vec<Decision> {
    let mut decisions = Vec::new();
    let mut remaining = caps.starts;
    let mut seen = BTreeSet::new();
    for input in records {
        let r = &input.record;
        if r.outcome.is_some() || !seen.insert(r.key()) {
            continue;
        }
        let judgement = |reason: &str| Action::Raise {
            event: "needs-judgement".into(),
            id: format!("judgement:{}:{}:{reason}", r.item, r.step),
        };
        let (action, reason) = if input.item_closed {
            (judgement("orphan-record"), "orphan-record".to_owned())
        } else if wait_holds(r, &caps.due) {
            continue;
        } else if let Some(need) = &r.needs {
            let used = rounds(past, &r.item, &r.step);
            if need.max_rounds.is_some_and(|cap| used >= cap as usize) {
                (judgement("round-cap"), "round-cap".into())
            } else if input.actor == ActorState::Live {
                (Action::Wake, "actor-live".into())
            } else if input.actor == ActorState::Unknown {
                (Action::Hold, "identity-unknown".into())
            } else if let Some(reason) = caps.held.get(&r.key()) {
                (Action::Hold, reason.clone())
            } else if !remaining.take(caps.takes.get(&r.key())) {
                (Action::Hold, START_CAP.into())
            } else {
                (Action::Start, "actionable".into())
            }
        } else if let Some(why) = &r.hold {
            (Action::Hold, why.clone())
        } else {
            (judgement("needs-missing"), "needs-missing".into())
        };
        decisions.push(Decision {
            item: r.item.clone(),
            step: r.step.clone(),
            action,
            reason,
        });
    }
    decisions
}

/// The adapter in the next phase reads registered sources and resolves needs through their doors.
/// Called after admission, so the caps snapshot must include that wake's admissions.
/// An adapter must report a just-started player as `Live` or `Unknown`, never `NotLive`,
/// including while its Identity registration is still pending, to prevent duplicate starts.
pub trait Snapshot {
    fn read(&self) -> Result<(Vec<Input>, Caps), String>;
}

/// Full keeper history: every start attempt for an item/step still counts toward the domain's round cap.
pub trait History {
    /// Decisions in append order (oldest first), so the last decision per step is authoritative.
    fn read(&self) -> Result<Vec<Decision>, String>;
    fn record(&self, decision: &Decision) -> Result<(), String>;
}

pub trait Players {
    /// Takes what a start needs before the start is recorded. `Err` is the reason the start is held for: it is
    /// recorded as a hold, so it uses no round.
    fn claim(&self, _decision: &Decision, _need: &Need) -> Result<(), String> {
        Ok(())
    }
    fn start(&self, decision: &Decision, need: &Need) -> Result<(), String>;
    fn wake(&self, decision: &Decision, need: &Need) -> Result<(), String>;
}

pub trait Raise {
    fn raise(&self, decision: &Decision, now: i64) -> Result<(), String>;
}
/// Where a wake goes. The keeper decides; the wiring executes the mailbox send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    /// Mail this session reference.
    Send(String),
    /// Nothing to mail, for a named reason.
    Skip(&'static str),
}

/// Facts the wake-target decision needs, answered by the host's identity and run records.
pub trait Recipients {
    /// Whether the reference resolves to a session in the directory.
    fn is_session(&self, reference: &str) -> bool;
    /// The head role that replaced a session that is proven dead.
    fn successor(&self, reference: &str) -> Option<String>;
}

/// A unit run id (`unit-run-<digits>-<hex>`), alone or as the head of an assignment id
/// (`unit-run-.../producer/1`), optionally behind the `run_` prefix of a run id
/// (`run_unit-run-.../producer/1_01`). A run is no session; an Identity full id
/// (`<machine>/<local>`) never has this shape.
fn is_run_reference(reference: &str) -> bool {
    let id = reference.strip_prefix("run_").unwrap_or(reference);
    let Some(rest) = id.strip_prefix("unit-run-") else {
        return false;
    };
    let head = rest.split('/').next().unwrap_or(rest);
    head.split_once('-').is_some_and(|(stamp, tag)| {
        !stamp.is_empty()
            && stamp.bytes().all(|b| b.is_ascii_digit())
            && !tag.is_empty()
            && tag.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

/// Reason suffix a wake decision carries when its mail was skipped.
pub const SKIPPED_MARK: &str = ":skipped:";

/// The reason of a decision without any skip suffix: what the pure decision compares against.
pub fn base_reason(reason: &str) -> &str {
    reason.split(SKIPPED_MARK).next().unwrap_or(reason)
}

/// The wake target of a need. A role reference is mailed as given; an actor reference that no longer
/// resolves goes to its successor; a run reference or a capability name is no session and is skipped
/// with its reason, never mailed to fail blank.
pub fn delivery(need: &Need, facts: &dyn Recipients) -> Delivery {
    let reference = need.reference.as_str();
    match need.kind {
        NeedKind::Role => Delivery::Send(reference.to_owned()),
        NeedKind::Actor if is_run_reference(reference) => Delivery::Skip("run-has-no-session"),
        NeedKind::Actor if facts.is_session(reference) => Delivery::Send(reference.to_owned()),
        NeedKind::Actor => facts
            .successor(reference)
            .map_or(Delivery::Skip("successor-unknown"), Delivery::Send),
        NeedKind::Capability => Delivery::Skip("capability-has-no-session"),
    }
}

/// The failure text of a refused door call. The door answers `--json` refusals on stdout and leaves
/// stderr empty, so stderr alone is blank; the stdout refusal code is kept when stderr has nothing.
pub fn door_failure(exit: i32, stdout: &str, stderr: &str) -> String {
    let stderr = stderr.trim();
    let detail = if stderr.is_empty() {
        let out = stdout.trim();
        serde_json::from_str::<serde_json::Value>(out)
            .ok()
            .and_then(|v| {
                let code = v
                    .get("code")
                    .or_else(|| v.pointer("/error/code"))
                    .and_then(|c| c.as_str())?
                    .to_owned();
                let message = v
                    .get("message")
                    .or_else(|| v.pointer("/error/message"))
                    .and_then(|m| m.as_str());
                Some(message.map_or(code.clone(), |m| format!("{code}: {m}")))
            })
            .unwrap_or_else(|| out.to_owned())
    } else {
        stderr.to_owned()
    };
    format!("keeper-door-exit-{exit}: {detail}")
}

pub struct Ports<'a> {
    pub snapshot: &'a dyn Snapshot,
    pub history: &'a dyn History,
    pub players: &'a dyn Players,
    pub raise: &'a dyn Raise,
}

/// How long a conversation head may sit idle in its pane, and which personas count as one.
#[derive(Debug, Clone)]
pub struct SleepSettings {
    pub conversation_max_sec: i64,
    pub conversation_personas: Vec<String>,
}

/// One idle head to retire with reason `sleep`: the role, the instant its records turn actionable,
/// and the records that wait on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SleepOrder {
    pub role: String,
    pub wake_at: String,
    pub records: Vec<Key>,
}

/// The head facts and the stop door the sleep rule needs. `activity` is `Idle` only on proof;
/// `idle_secs` is how long the head has been idle, `None` when that is not known.
pub trait Sleepers {
    fn activity(&self, role: &str) -> crate::wake::Activity;
    fn idle_secs(&self, role: &str, now: i64) -> Option<i64>;
    fn sleep(&self, order: &SleepOrder) -> Result<(), String>;
    /// Whether an idle head may be retired now (slept or rotated). Asked last, of a head otherwise due.
    fn may_retire(&self, _role: &str) -> bool {
        true
    }
}

/// The persona of a `head:<persona>-<name>` role.
pub fn head_persona(role: &str) -> Option<&str> {
    let (persona, name) = role.strip_prefix("head:")?.split_once('-')?;
    (!persona.is_empty() && !name.is_empty()).then_some(persona)
}

/// Heads to put to sleep: a live head whose open records all wait and whose pane is idle. A
/// conversation persona is kept while it has been idle less than the limit. The wake instant is the
/// earliest `until` among its records, or the conversation limit from now when none has one.
pub fn sleep_orders(
    records: &[Input],
    due: &BTreeSet<String>,
    now: i64,
    settings: &SleepSettings,
    sleepers: &dyn Sleepers,
) -> Vec<SleepOrder> {
    let mut heads: BTreeMap<&str, Vec<&Input>> = BTreeMap::new();
    for input in records {
        let r = &input.record;
        if r.outcome.is_some() || input.item_closed || input.actor != ActorState::Live {
            continue;
        }
        if let Some(need) = r.needs.as_ref().filter(|n| n.kind == NeedKind::Role) {
            if head_persona(&need.reference).is_some() {
                heads.entry(&need.reference).or_default().push(input);
            }
        }
    }
    let mut orders = Vec::new();
    for (role, inputs) in heads {
        let all_wait = inputs.iter().all(|i| wait_holds(&i.record, due));
        if !all_wait || sleepers.activity(role) != crate::wake::Activity::Idle {
            continue;
        }
        let limit = settings.conversation_max_sec;
        let conversation = head_persona(role)
            .is_some_and(|p| settings.conversation_personas.iter().any(|c| c == p));
        if conversation
            && !sleepers
                .idle_secs(role, now)
                .is_some_and(|idle| idle >= limit)
        {
            continue;
        }
        if !sleepers.may_retire(role) {
            continue;
        }
        let earliest = inputs
            .iter()
            .filter_map(|i| i.record.waiting_on.as_ref()?.until.as_deref())
            .filter_map(|u| Some((instant(u)?, u)))
            .min_by_key(|(at, _)| *at)
            .map(|(_, u)| u);
        let wake_at = match earliest {
            Some(until) => until.to_owned(),
            None => iso_utc(u64::try_from(now.saturating_add(limit)).unwrap_or(0), 0),
        };
        orders.push(SleepOrder {
            role: role.to_owned(),
            wake_at,
            records: inputs.iter().map(|i| i.record.key()).collect(),
        });
    }
    orders
}

/// The live heads the open keeper records name: a role need of an open record whose holder is live. The head
/// rules run over every running head the caller lists; this is the part the records alone prove.
pub fn record_heads(records: &[Input]) -> BTreeSet<String> {
    let mut heads = BTreeSet::new();
    for input in records {
        let r = &input.record;
        if r.outcome.is_some() || input.item_closed || input.actor != ActorState::Live {
            continue;
        }
        if let Some(need) = r.needs.as_ref().filter(|n| n.kind == NeedKind::Role) {
            if head_persona(&need.reference).is_some() {
                heads.insert(need.reference.clone());
            }
        }
    }
    heads
}

/// One head on an old release to rotate: the role and the activation the rotation moves it onto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseOrder {
    pub role: String,
    pub activation: String,
}

/// Which activation a head runs and the door that rotates it. `ordered` is the activation the keeper last
/// ordered this head onto; `rotate` records that order before it asks, so one head and one active activation
/// never get a second order, even when the first failed or the successor records no activation.
pub trait Releases {
    fn active(&self) -> Option<String>;
    fn started_on(&self, role: &str) -> Option<String>;
    fn ordered(&self, role: &str) -> Option<String>;
    fn rotate(&self, order: &ReleaseOrder) -> Result<(), String>;
}

/// Heads to rotate onto the active release: a live head whose recorded activation differs from the active
/// one (a head that recorded none counts as different), idle on proof, and not already ordered onto it. A
/// head mid-turn, or one whose idleness is unknown, gets none this tick. `skip` holds heads another rule
/// already ended this tick.
pub fn release_orders(
    heads: &BTreeSet<String>,
    skip: &BTreeSet<String>,
    sleepers: &dyn Sleepers,
    releases: &dyn Releases,
) -> Vec<ReleaseOrder> {
    let Some(active) = releases.active() else {
        return Vec::new();
    };
    heads
        .iter()
        .filter(|role| !skip.contains(*role))
        .filter(|role| releases.started_on(role).as_deref() != Some(active.as_str()))
        .filter(|role| releases.ordered(role).as_deref() != Some(active.as_str()))
        .filter(|role| sleepers.activity(role) == crate::wake::Activity::Idle)
        .filter(|role| sleepers.may_retire(role))
        .map(|role| ReleaseOrder {
            role: role.clone(),
            activation: active.clone(),
        })
        .collect()
}

/// Execute `release_orders`; a failed rotation never blocks another head.
pub fn run_release_rotations(
    heads: &BTreeSet<String>,
    skip: &BTreeSet<String>,
    sleepers: &dyn Sleepers,
    releases: &dyn Releases,
) -> Vec<(ReleaseOrder, Result<(), String>)> {
    release_orders(heads, skip, sleepers, releases)
        .into_iter()
        .map(|order| {
            let result = releases.rotate(&order);
            (order, result)
        })
        .collect()
}

/// The login accounts of live heads and the door that keeps one account's login fresh in the store and in
/// every live home of the account.
pub trait Logins {
    /// The account key a head's lease names, `None` when it holds no account login.
    fn account_of(&self, role: &str) -> Option<String>;
    fn refresh(&self, account: &str) -> Result<(), String>;
}

/// Refresh each account with a live head once, in key order; a failed refresh never blocks another account.
pub fn refresh_logins(
    heads: &BTreeSet<String>,
    logins: &dyn Logins,
) -> Vec<(String, Result<(), String>)> {
    let accounts: BTreeSet<String> = heads
        .iter()
        .filter_map(|role| logins.account_of(role))
        .collect();
    accounts
        .into_iter()
        .map(|account| {
            let result = logins.refresh(&account);
            (account, result)
        })
        .collect()
}

/// Execute `sleep_orders`; a failed stop leaves the head for the next run and never blocks another.
pub fn run_sleeps(
    records: &[Input],
    due: &BTreeSet<String>,
    now: i64,
    settings: &SleepSettings,
    sleepers: &dyn Sleepers,
) -> Vec<(SleepOrder, Result<(), String>)> {
    sleep_orders(records, due, now, settings, sleepers)
        .into_iter()
        .map(|order| {
            let result = sleepers.sleep(&order);
            (order, result)
        })
        .collect()
}

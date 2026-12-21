//! The watcher tick: a no-LLM function run by an OS timer. One tick fetches the trunk, runs the
//! detection definitions, records each raised event once and runs the configured action per row
//! kind. The host wires the real ports, including the independent read-only review Unit.
use crate::{
    notify::{Notifier, NotifyOutcome},
    queue::{Queue, QueueError, Raised, RaisedEvent},
};
use sha2::{Digest, Sha256};
use std::{any::Any, collections::BTreeMap};

/// A detection row in the attention view's shape. `subject` and `ts` are optional here so a
/// malformed row is counted, not trusted; `ts` is the state-change instant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub kind: String,
    pub reason: String,
    pub next_command: String,
    pub subject: Option<String>,
    pub ts: Option<String>,
    /// The definition could not measure this row.
    pub unmeasured: bool,
}

/// What a raised event triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WakeSupervisor,
    StartReview,
    Notify,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WakeOutcome {
    Woken,
    Refused,
}

/// The independent review runs through Execution; only a settled successful Unit is recorded.
pub trait Review {
    /// Starts one review run; `started_at` (epoch seconds) names the run's own log.
    fn start(&self, started_at: i64) -> Result<(), String>;
    /// Asks the decide door whether any executor in the review's pool can bind. `Some(cause)` names
    /// why none can; the watcher then starts no review and raises one event for that cause. A source
    /// that cannot tell answers `None`, so a review is never withheld on a guess.
    fn unbindable_cause(&self) -> Option<String> {
        None
    }
    /// Reads only the run started at `started_at`. `expired` means the in-flight bound has
    /// passed: a run with no answer by then is `Failed`, and its leftovers are removed.
    fn settled(&self, started_at: i64, expired: bool) -> Result<ReviewSettlement, String>;
    /// Records the review as done, then removes the run's log; a repeat is a success.
    fn done(&self, started_at: i64, unit_run_id: &str) -> Result<(), String>;
    /// Seconds a started review may stay in flight; never shorter than the run's own timeout.
    fn in_flight_bound_sec(&self) -> i64;
}

/// What reading one started review found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewSettlement {
    /// No answer yet and still inside the bound.
    Running,
    /// The run ended without a usable answer; start afresh.
    Failed,
    /// The run passed and its report is stored. Carries the unit run id and the findings its claim
    /// listed; the watcher raises them before it records the review as done.
    Settled {
        unit_run_id: String,
        findings: Vec<ReviewFinding>,
    },
}

/// One finding a review unit listed in its claim. Both texts are untrusted data: they are carried
/// into a queue event and never interpreted or run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFinding {
    pub subject: String,
    pub reason: String,
}

/// The most findings one review may raise; the rest are dropped and counted in the tick's problems.
pub const MAX_REVIEW_FINDINGS: usize = 20;
const FINDING_SUBJECT_CHARS: usize = 200;
const FINDING_REASON_CHARS: usize = 2000;
const FINDINGS_FENCE: &str = "```findings";

/// The findings a review claim lists in its one fenced `findings` block: a JSON array of
/// `{"subject","reason"}` objects. No block is no findings. A block that is not a well-formed array,
/// or an entry without a subject or reason, is an `Err`: the unit claimed findings it did not
/// deliver in the form the watcher can raise. Texts are cut to a fixed length; nothing is run.
pub fn parse_review_findings(summary: &str) -> Result<Vec<ReviewFinding>, String> {
    let Some(start) = summary.find(FINDINGS_FENCE) else {
        return Ok(Vec::new());
    };
    let body = &summary[start + FINDINGS_FENCE.len()..];
    let body = body.split_once('\n').map_or("", |(_, rest)| rest);
    let end = body.find("```").ok_or("the findings block is not closed")?;
    let entries: Vec<serde_json::Value> = serde_json::from_str(&body[..end])
        .map_err(|e| format!("the findings block is not a JSON array: {e}"))?;
    let text = |entry: &serde_json::Value, key: &str, cap: usize| {
        entry
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(|t| t.trim().chars().take(cap).collect::<String>())
            .filter(|t| !t.is_empty())
    };
    entries
        .iter()
        .map(|entry| {
            Some(ReviewFinding {
                subject: text(entry, "subject", FINDING_SUBJECT_CHARS)?,
                reason: text(entry, "reason", FINDING_REASON_CHARS)?,
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| "a finding lacks a subject or a reason".to_owned())
}

/// The row kind raised once per cause when no executor in the review pool can bind.
pub const REVIEW_UNBINDABLE_KIND: &str = "review-unbindable";

pub const REVIEW_BRIEF: &str = "core/watcher/briefs/periodic-review.md";

/// The run door receives a fixed prompt, no plan binding and no write grant.
pub fn review_run_args(brief: &str) -> Vec<String> {
    // Execution represents no plan by absence, not by a literal `--plan none`.
    ["run", brief, "--capability", "review", "--json"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// Epoch seconds of the last tick and of the last full one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    pub last_tick: Option<i64>,
    pub last_full_tick: Option<i64>,
    pub review_started: Option<i64>,
    /// When a started review last settled `Failed`: a `review-due` row starts no new one until the
    /// in-flight bound has passed since.
    pub review_failed: Option<i64>,
}

/// Fetch the trunk's remote-tracking ref.
pub trait Fetch {
    fn fetch(&self) -> Result<(), String>;
}
/// Run detection definitions; `since` is epoch seconds.
pub trait Definitions {
    fn exists(&self, path: &str) -> bool;
    fn run(&self, defs: &[String], since: Option<i64>) -> Result<Vec<Row>, String>;
    /// The live heads whose recorded request socket is not in the kernel's bound-socket table, judged
    /// from outside the head by the same check `end_dead_attempt` uses. A source that cannot read the
    /// table answers none, so no head is judged dead on a guess.
    fn dead_head_sockets(&self) -> Result<Vec<DeadHeadSocket>, String> {
        Ok(Vec::new())
    }
    /// Whether any head is alive. The user-manager reading is taken only while one is, so a project with
    /// no head never raises it. A source that cannot tell answers false.
    fn head_alive(&self) -> Result<bool, String> {
        Ok(false)
    }
    /// `Some(since)` while the systemd user manager is gone, read through the run supervisor's own
    /// scope decision (the one behind the doctor row `systemd-user-scope`). `since` names the episode and
    /// must stay the same for as long as the manager stays gone, never a clock reading taken per tick, so one
    /// outage raises one event; once the manager is back the answer is `None` and the next outage is a new
    /// episode. A source that cannot read it answers `None`, so no outage is reported on a guess.
    fn user_manager_gone_since(&self) -> Result<Option<String>, String> {
        Ok(None)
    }
    /// Whether a plan or discussion status commit reached the trunk after `since` (epoch seconds). The
    /// tick asks it before an idle exit, so a change made on a quiet project makes the next tick a full
    /// one instead of waiting out the idle interval. A source that cannot tell answers false.
    fn status_changed_since(&self, _since: i64) -> Result<bool, String> {
        Ok(false)
    }
}

/// A live head whose request socket has no listener. `since` names the episode and must be a value fixed
/// for the attempt (the envelope's `startedAt` or the attempt id), never a clock reading taken per tick,
/// so one head's one dead socket raises one event per head and episode however many ticks see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeadHeadSocket {
    pub head: String,
    pub socket: String,
    pub since: String,
}

/// The row kind that says a live head's request socket has no listener.
pub const HEAD_SOCKET_DEAD_KIND: &str = "head-socket-dead";
/// The row kind that says the systemd user manager is gone while a head is alive.
pub const USER_MANAGER_GONE_KIND: &str = "user-manager-gone";
/// The row kind raised once per idle period when a live lead ends its turn with unfinished phases
/// left and no running request ticket.
pub const LEAD_TURN_ENDED_KIND: &str = "lead-turn-ended";
/// What stopping a stuck supervisor did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopOutcome {
    Stopped,
    /// Nothing stopped: no live supervisor, or it is busy or unknown.
    Kept,
    Refused,
}
pub trait Wake {
    fn wake(&self, kind: &str, subject: &str) -> WakeOutcome;
    /// Stop the project's supervisor only when it is live and idle.
    fn stop_stuck(&self, subject: &str) -> StopOutcome;
}

/// The row kind that says a live supervisor's queue is not shrinking.
pub const STUCK_KIND: &str = "supervisor-stuck";
/// Ready and running plan counts, over the portfolio reader.
pub trait Portfolio {
    fn counts(&self) -> Result<(u64, u64), String>;
}
/// Refreshes the per-machine questions view once.
pub trait QuestionsView {
    fn refresh(&self) -> Result<(), String>;
}
pub trait Clock {
    fn now(&self) -> i64;
}
pub trait TickState {
    /// `Err` means missing or unreadable: the tick treats it as a first tick.
    fn load(&self) -> Result<State, String>;
    fn save(&self, state: State) -> Result<(), String>;
}
/// The event queue as the tick sees it; `Queue` is the real one. `raise` takes the whole tick's
/// rows in one call so the queue folds its stream once per tick, and answers one verdict per event
/// in input order.
pub trait EventSink {
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError>;
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError>;
    fn review_handled(&self, id: &str) -> Result<(), QueueError>;
}
impl EventSink for Queue {
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        Queue::raise(self, events)
    }
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        Queue::unhandled(self)
    }
    fn review_handled(&self, id: &str) -> Result<(), QueueError> {
        self.mark_handled(&[id.to_owned()], "watcher-review")
            .map(|_| ())
    }
}

/// The `fgos.watcher.tick` span: attrs and measures by their declared names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub name: &'static str,
    pub attrs: Vec<(&'static str, String)>,
    pub measures: Vec<(&'static str, u64)>,
}
pub trait Telemetry {
    fn emit(&self, span: &Span);
}
/// A claim of a plan or discussion as the sweep reads it from the work-item record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldClaim {
    pub address: String,
    pub holder: String,
    pub host: String,
    /// The hard constraint: only this machine may hold the item.
    pub pin: Option<String>,
    /// The soft preference: this machine is left the item while it is fresh.
    pub prefer: Option<String>,
}

/// How one machine's presence stands, on this machine's own clock. `since` is the `at` of the presence record
/// judged: it names the episode of silence, and changes only when the machine publishes again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Fresh,
    Stale {
        since: String,
    },
    Retired {
        since: String,
    },
    /// No presence was ever seen: nothing proves the machine gone.
    Unknown,
}

/// Machine presence and claim takeover as the tick sees them; the host adapts it over the claim door and
/// the presence refs.
pub trait ClaimWatch {
    /// Publishes this machine's presence, at most once per `max(interval_sec, T/6)`.
    fn heartbeat(&self, interval_sec: i64) -> Result<(), String>;
    /// This machine's id.
    fn machine(&self) -> Result<String, String>;
    /// Every claim of the record held by a machine.
    fn claims(&self) -> Result<Vec<HeldClaim>, String>;
    /// Every machine this one can judge, by id; a machine absent from the answer is `Unknown`.
    fn standings(&self) -> Result<BTreeMap<String, Standing>, String>;
    /// Takes `claim` over through the claim door. `Ok(false)` when another taker won the race.
    fn take_over(&self, claim: &HeldClaim, reason: &str) -> Result<bool, String>;
}

/// The row kinds the claim sweep raises for the owner.
pub const CLAIM_TAKEN_OVER_KIND: &str = "claim-taken-over";
pub const PINNED_HOST_SILENT_KIND: &str = "pinned-host-silent";
pub const HOLDER_PRESENCE_UNKNOWN_KIND: &str = "holder-presence-unknown";

/// What the sweep does about one claim of another machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimMove {
    /// Unpinned, and the holder is stale or retired: take it over.
    TakeOver { claim: HeldClaim, since: String },
    /// Pinned to a holder that went silent: nothing takes it; the owner is told once per episode.
    PinnedSilent { claim: HeldClaim, since: String },
    /// The holder never published a presence: it is never taken over; the owner is told once.
    PresenceUnknown { claim: HeldClaim },
}

/// The pure judgement of the sweep over the claims of the record: a claim of this machine, of a fresh holder, or
/// one left to a fresh preferred machine moves nothing.
pub fn claim_moves(
    me: &str,
    claims: &[HeldClaim],
    standings: &BTreeMap<String, Standing>,
) -> Vec<ClaimMove> {
    let standing = |machine: &str| standings.get(machine).unwrap_or(&Standing::Unknown);
    claims
        .iter()
        .filter(|claim| claim.host != me)
        .filter_map(|claim| {
            let (Standing::Stale { since } | Standing::Retired { since }) = standing(&claim.host)
            else {
                return matches!(standing(&claim.host), Standing::Unknown).then(|| {
                    ClaimMove::PresenceUnknown {
                        claim: claim.clone(),
                    }
                });
            };
            let claim = claim.clone();
            let since = since.clone();
            if claim.pin.is_some() {
                return Some(ClaimMove::PinnedSilent { claim, since });
            }
            // A preferred machine that is fresh takes it itself, on its own tick.
            let left_to_preferred = claim
                .prefer
                .as_deref()
                .is_some_and(|p| p != me && *standing(p) == Standing::Fresh);
            (!left_to_preferred).then_some(ClaimMove::TakeOver { claim, since })
        })
        .collect()
}

/// The ts of a row about a machine that never published: one fixed instant, so the row is one event per item.
const NEVER_SEEN_TS: &str = "1970-01-01T00:00:00Z";

/// Publishes this machine's presence and sweeps the claims: the rows the owner is told about.
fn claim_sweep(ports: &Ports, r: &mut TickReport) -> Vec<Row> {
    let (me, claims, standings) = match (
        ports.claims.machine(),
        ports.claims.claims(),
        ports.claims.standings(),
    ) {
        (Ok(me), Ok(claims), Ok(standings)) => (me, claims, standings),
        (me, claims, standings) => {
            for e in [me.err(), claims.err(), standings.err()]
                .into_iter()
                .flatten()
            {
                fail(r, "claims", e);
            }
            return Vec::new();
        }
    };
    let mut rows = Vec::new();
    for mv in claim_moves(&me, &claims, &standings) {
        match mv {
            ClaimMove::TakeOver { claim, since } => {
                let reason = format!(
                    "the presence of {} has not changed since {since}, past the takeover threshold",
                    claim.host
                );
                match ports.claims.take_over(&claim, &reason) {
                    Ok(true) => rows.push(Row {
                        kind: CLAIM_TAKEN_OVER_KIND.to_owned(),
                        reason: format!(
                            "took over the claim of {} from {} (holder {}): {reason}",
                            claim.address, claim.host, claim.holder
                        ),
                        next_command: format!("fgos backlog show {}", claim.address),
                        subject: Some(claim.address),
                        ts: Some(since),
                        unmeasured: false,
                    }),
                    Ok(false) => {}
                    Err(e) => fail(r, "claim-take-over", format!("{}: {e}", claim.address)),
                }
            }
            ClaimMove::PinnedSilent { claim, since } => rows.push(Row {
                kind: PINNED_HOST_SILENT_KIND.to_owned(),
                reason: format!(
                    "{} is pinned to {}, whose presence has not changed since {since}; nothing takes a pinned claim over",
                    claim.address, claim.host
                ),
                next_command: format!(
                    "fgos backlog set {} --no-host (or bring {} back)",
                    claim.address, claim.host
                ),
                subject: Some(claim.address),
                ts: Some(since),
                unmeasured: false,
            }),
            ClaimMove::PresenceUnknown { claim } => rows.push(Row {
                kind: HOLDER_PRESENCE_UNKNOWN_KIND.to_owned(),
                reason: format!(
                    "{} holds the claim of {} but never published a presence, so it is not known to be gone; run the presence timers on it or take the claim over by hand",
                    claim.host, claim.address
                ),
                next_command: "fgos identity presence".to_owned(),
                subject: Some(claim.address),
                ts: Some(NEVER_SEEN_TS.to_owned()),
                unmeasured: false,
            }),
        }
    }
    rows
}

/// The `watcher` repo lock. `Ok(None)` is busy; the guard releases the lock when dropped.
pub trait TickLock {
    fn try_take(&self) -> Result<Option<Box<dyn Any>>, String>;
}

pub struct Ports<'a> {
    pub fetch: &'a dyn Fetch,
    pub definitions: &'a dyn Definitions,
    pub wake: &'a dyn Wake,
    pub review: &'a dyn Review,
    pub notifier: &'a dyn Notifier,
    pub portfolio: &'a dyn Portfolio,
    pub questions: &'a dyn QuestionsView,
    pub clock: &'a dyn Clock,
    pub state: &'a dyn TickState,
    pub telemetry: &'a dyn Telemetry,
    pub lock: &'a dyn TickLock,
    pub queue: &'a dyn EventSink,
    pub claims: &'a dyn ClaimWatch,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub active_interval_sec: i64,
    pub idle_interval_sec: i64,
    pub lookback_sec: i64,
    /// Detection definition files or directories.
    pub definitions: Vec<String>,
    /// The pace definition: any row means "active".
    pub pace_definition: String,
    pub default_action: Action,
    pub actions: BTreeMap<String, Action>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Active,
    Idle,
}
impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Active => "active",
            Mode::Idle => "idle",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Noop,
    WokeSupervisor,
    Notified,
    Error,
    SkippedBusy,
}
impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Noop => "noop",
            Outcome::WokeSupervisor => "woke-supervisor",
            Outcome::Notified => "notified",
            Outcome::Error => "error",
            Outcome::SkippedBusy => "skipped-busy",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickReport {
    pub mode: Mode,
    pub outcome: Outcome,
    pub interval: i64,
    pub raised: u64,
    pub duplicate: u64,
    pub wakes: u64,
    pub notifies: u64,
    pub errors: u64,
    pub unmeasured: u64,
    /// Why rows were dropped or ports failed, named: a row missing its subject or instant says which.
    pub problems: Vec<String>,
}

/// Review declarations are embedded beside their producer; review snapshots are projected, never stored.
/// The done record is non-prunable because it is the scheduling watermark, not a diagnostic sample.
pub const REVIEW_DECLARATION: fgos_observe::record::registry::EmbeddedDeclaration =
    fgos_observe::record::registry::EmbeddedDeclaration {
        label: "fgos-periodic-review",
        json: r#"{
          "contract": "observe-kinds.v1",
          "subjectKinds": ["project", "run"],
          "attrs": {"fgos.review.unitRunId": {"type": "string"}},
          "measures": {"fgos.review.pending": {"unit": "count", "aggs": ["max"]}},
          "kinds": {
            "fgos.review.done": {"subjects": ["run"], "attrs": ["fgos.review.unitRunId"]},
            "fgos.review.state": {"subjects": ["project"], "measures": ["fgos.review.pending"]}
          }
        }"#,
    };

/// A snapshot dated at the newest successful review (epoch when absent). An absent watermark
/// always requests the first review, even on an otherwise empty project.
pub fn review_state_record(
    last_done: Option<&str>,
    open_work: bool,
    new_event: bool,
) -> fgos_observe::record::types::Record {
    serde_json::from_value(serde_json::json!({
        "v": 2, "id": "review-state", "kind": "fgos.review.state",
        "ts": last_done.unwrap_or("1970-01-01T00:00:00.000Z"),
        "subject": {"kind": "project", "id": "periodic-review"},
        "measures": {"fgos.review.pending": u64::from(last_done.is_none() || open_work || new_event)},
        "basis": "observed", "origin": {"source": "supervision-review"}
    })).expect("the review snapshot has a fixed record shape")
}

/// What the tick has done so far for one head whose mail sat unread: how many nudges it asked for and when the
/// last one was asked (epoch seconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleNudge {
    pub tries: u32,
    pub last: i64,
}

/// What one tick does for one head with unread mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleNudgeStep {
    /// Nothing: no mail, the head is not idle, the mail is not old enough, or the nudges are spent.
    Leave,
    /// Ask the mailbox to nudge the head's pane again.
    Nudge,
    /// Both nudges went unanswered for a full limit each: raise one event and stop.
    Raise,
}

/// How many times a head with unread mail is nudged before the tick raises an event instead.
pub const IDLE_NUDGE_TRIES: u32 = 2;

/// The rule for one head: only a head the host reports `Idle` is woken, whose mail has waited at least `limit_sec`;
/// `Busy`, `LoggedOut` and `Unknown` are left as they are. A head is nudged once, nudged once more when that nudge
/// has been outstanding for `limit_sec` without the mail being read, and then raised once. A head with no mail
/// forgets its history. Returns the step and the history to keep.
pub fn idle_nudge_step(
    kept: Option<IdleNudge>,
    activity: crate::wake::Activity,
    mail_age_sec: Option<i64>,
    now: i64,
    limit_sec: i64,
) -> (IdleNudgeStep, Option<IdleNudge>) {
    let Some(age) = mail_age_sec else {
        return (IdleNudgeStep::Leave, None);
    };
    if activity != crate::wake::Activity::Idle || age < limit_sec {
        return (IdleNudgeStep::Leave, kept);
    }
    match kept {
        None => (
            IdleNudgeStep::Nudge,
            Some(IdleNudge {
                tries: 1,
                last: now,
            }),
        ),
        Some(seen) if now - seen.last < limit_sec || seen.tries > IDLE_NUDGE_TRIES => {
            (IdleNudgeStep::Leave, kept)
        }
        Some(seen) if seen.tries < IDLE_NUDGE_TRIES => (
            IdleNudgeStep::Nudge,
            Some(IdleNudge {
                tries: seen.tries + 1,
                last: now,
            }),
        ),
        Some(seen) => (
            IdleNudgeStep::Raise,
            Some(IdleNudge {
                tries: seen.tries + 1,
                last: now,
            }),
        ),
    }
}

/// Pure decision to raise [`LEAD_TURN_ENDED_KIND`] when a live lead ends its turn with unfinished
/// phases left and no running request ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadTurnEnded {
    pub kind: &'static str,
    pub plan: String,
    pub reason: String,
}

impl LeadTurnEnded {
    /// Builds the queue event for `role` at its last-activity `instant` so one idle period raises once.
    pub fn into_event(self, role: &str, instant: &str) -> RaisedEvent {
        RaisedEvent {
            id: event_id(self.kind, role, instant),
            kind: self.kind.to_owned(),
            subject: role.to_owned(),
            ts: instant.to_owned(),
            reason: self.reason,
            next_command: format!("fgos session read {role}"),
        }
    }
}

/// Raises only for a live lead whose pane is `Idle`, with no running request ticket
/// (`tickets_activity` is `None`), and whose `running` plan has at least one phase not `done`,
/// `withdrawn` or `parked`.
pub fn lead_turn_ended(
    activity: crate::wake::Activity,
    running_ticket: Option<crate::wake::Activity>,
    plan: &crate::portfolio::Plan,
) -> Option<LeadTurnEnded> {
    if activity != crate::wake::Activity::Idle || running_ticket.is_some() {
        return None;
    }
    if plan.status != "running" {
        return None;
    }
    let unfinished = plan
        .phases
        .iter()
        .any(|p| !matches!(p.status.as_str(), "done" | "withdrawn" | "parked"));
    if !unfinished {
        return None;
    }
    Some(LeadTurnEnded {
        kind: LEAD_TURN_ENDED_KIND,
        plan: plan.dir.clone(),
        reason: format!(
            "live lead of running plan {} is idle with unfinished phases and no running ticket",
            plan.dir
        ),
    })
}

/// Event id: the first 16 hex characters of sha256 of `kind|subject|ts`.
pub fn event_id(kind: &str, subject: &str, ts: &str) -> String {
    let digest = Sha256::digest(format!("{kind}|{subject}|{ts}"));
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Raises each finding of a settled review as one `coordination-help` event, at most
/// `MAX_REVIEW_FINDINGS`. The id comes from the finding's own text and the unit run, so a retry or a
/// repeated finding is a duplicate, never a second event.
fn raise_findings(
    ports: &Ports,
    unit_run_id: &str,
    findings: Vec<ReviewFinding>,
    r: &mut TickReport,
) -> Result<(), String> {
    if findings.is_empty() {
        return Ok(());
    }
    let ts = fgos_identity::text::iso_utc_now();
    let mut events: Vec<RaisedEvent> = Vec::new();
    for finding in findings {
        let id = event_id(
            "coordination-help",
            &format!("{}\n{}", finding.subject, finding.reason),
            unit_run_id,
        );
        if events.iter().any(|e| e.id == id) {
            continue;
        }
        events.push(RaisedEvent {
            id,
            kind: "coordination-help".to_owned(),
            subject: finding.subject,
            ts: ts.clone(),
            reason: finding.reason,
            next_command: "fgos supervisor queue --json".to_owned(),
        });
    }
    if events.len() > MAX_REVIEW_FINDINGS {
        r.problems.push(format!(
            "review-findings-capped: {} findings dropped",
            events.len() - MAX_REVIEW_FINDINGS
        ));
        events.truncate(MAX_REVIEW_FINDINGS);
    }
    let answers = ports.queue.raise(events).map_err(|e| e.to_string())?;
    for answer in answers {
        match answer {
            Raised::New => r.raised += 1,
            Raised::Duplicate => r.duplicate += 1,
        }
    }
    Ok(())
}

/// Counts one error and names it, `<source>: <detail>`: every error row carries its problem.
fn fail(r: &mut TickReport, source: &str, detail: impl std::fmt::Display) {
    r.errors += 1;
    r.problems.push(format!("{source}: {detail}"));
}

/// One tick. Never panics on a port failure; failures are counted in the report.
pub fn tick(ports: &Ports, settings: &Settings) -> TickReport {
    let mut r = TickReport {
        mode: Mode::Active,
        outcome: Outcome::Noop,
        interval: settings.active_interval_sec,
        raised: 0,
        duplicate: 0,
        wakes: 0,
        notifies: 0,
        errors: 0,
        unmeasured: 0,
        problems: Vec::new(),
    };
    let _guard = match ports.lock.try_take() {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            r.outcome = Outcome::SkippedBusy;
            emit(ports, &r, (0, 0));
            return r;
        }
        Err(e) => {
            r.outcome = Outcome::Error;
            fail(&mut r, "lock", e);
            emit(ports, &r, (0, 0));
            return r;
        }
    };
    let now = ports.clock.now();
    // Presence rides the tick whether or not it turns out a full one: a quiet machine is still alive.
    if let Err(e) = ports.claims.heartbeat(settings.active_interval_sec) {
        fail(&mut r, "presence", e);
    }
    let mut state = ports.state.load().unwrap_or_default();
    let mut settled_this_tick = false;
    if let Some(started) = state.review_started {
        let expired = now - started >= ports.review.in_flight_bound_sec();
        match ports.review.settled(started, expired) {
            Ok(ReviewSettlement::Settled {
                unit_run_id,
                findings,
            }) => {
                if let Err(e) = raise_findings(ports, &unit_run_id, findings, &mut r) {
                    // An undeliverable finding settles the unit blocked without recording done so
                    // the watcher records the problem and the next periodic review can start.
                    fail(&mut r, "review-findings", e);
                    state.review_started = None;
                } else if let Err(e) = ports.review.done(started, &unit_run_id) {
                    fail(&mut r, "review-done", e);
                } else {
                    settled_this_tick = true;
                    state.review_started = None;
                }
            }
            Ok(ReviewSettlement::Failed) => {
                state.review_started = None;
                // A review that sat a whole bound with no answer has already waited; one that failed
                // early has not.
                state.review_failed = (!expired).then_some(now);
            }
            Ok(ReviewSettlement::Running) => {}
            Err(e) => fail(&mut r, "review-settle", e),
        }
    }
    if let Err(e) = ports.questions.refresh() {
        fail(&mut r, "questions", e);
    }
    let counts = ports.portfolio.counts().unwrap_or_else(|e| {
        fail(&mut r, "portfolio", e);
        (0, 0)
    });

    // Pace: a row from the pace definition, or an elapsed idle interval, makes this a full tick.
    let pace_active = match ports
        .definitions
        .run(std::slice::from_ref(&settings.pace_definition), None)
    {
        Ok(rows) => !rows.is_empty(),
        Err(e) => {
            fail(&mut r, "pace", e);
            true
        }
    };
    let idle_due = state
        .last_full_tick
        .is_none_or(|t| now - t >= settings.idle_interval_sec);
    // An idle tick still checks for a status commit since the last tick, so a ready plan or settled
    // discussion landed on a quiet project is seen by the next tick, not one idle interval later.
    let status_changed = !pace_active
        && !idle_due
        && match ports
            .definitions
            .status_changed_since(state.last_tick.unwrap_or(now))
        {
            Ok(changed) => changed,
            Err(e) => {
                fail(&mut r, "status-changed", e);
                false
            }
        };
    if !pace_active && !idle_due && !status_changed {
        r.mode = Mode::Idle;
        r.interval = settings.idle_interval_sec;
        r.outcome = if r.errors > 0 {
            Outcome::Error
        } else {
            Outcome::Noop
        };
        save_state(
            ports,
            &mut r,
            State {
                last_tick: Some(now),
                ..state
            },
        );
        emit(ports, &r, counts);
        return r;
    }

    if let Err(e) = ports.fetch.fetch() {
        fail(&mut r, "fetch", e);
    }
    let mut defs = Vec::new();
    for path in &settings.definitions {
        if ports.definitions.exists(path) {
            defs.push(path.clone());
        } else {
            r.unmeasured += 1;
        }
    }
    let since = state.last_full_tick.unwrap_or(now) - settings.lookback_sec;
    let mut rows = match ports.definitions.run(&defs, Some(since)) {
        Ok(rows) => rows,
        Err(e) => {
            fail(&mut r, "definitions", e);
            r.outcome = Outcome::Error;
            emit(ports, &r, counts);
            return r;
        }
    };
    match ports.definitions.dead_head_sockets() {
        Ok(dead) => rows.extend(dead.into_iter().map(|d| Row {
            kind: HEAD_SOCKET_DEAD_KIND.to_owned(),
            reason: format!(
                "the request socket {} of live head {} is not bound by any process",
                d.socket, d.head
            ),
            next_command: format!("fgos session rotate {}", d.head),
            subject: Some(d.head),
            ts: Some(d.since),
            unmeasured: false,
        })),
        Err(e) => fail(&mut r, "head-sockets", e),
    }
    match ports.definitions.head_alive() {
        Ok(true) => match ports.definitions.user_manager_gone_since() {
            Ok(Some(since)) => rows.push(Row {
                kind: USER_MANAGER_GONE_KIND.to_owned(),
                reason:
                    "the systemd user manager is gone while heads are alive, so run supervisors \
                         share their starter's cgroup and one memory kill can take several down"
                        .to_owned(),
                next_command: "fgos doctor".to_owned(),
                subject: Some("systemd-user-manager".to_owned()),
                ts: Some(since),
                unmeasured: false,
            }),
            Ok(None) => {}
            Err(e) => fail(&mut r, "user-manager", e),
        },
        Ok(false) => {}
        Err(e) => fail(&mut r, "head-alive", e),
    }

    rows.extend(claim_sweep(ports, &mut r));

    // A tick wakes at most once, with the oldest event that routed to a wake. Every row becomes an
    // event first, so the queue sees the whole tick in one raise and folds its stream once.
    let mut wake_with: Option<RaisedEvent> = None;
    let mut stuck_subject: Option<String> = None;
    let mut events = Vec::new();
    for row in rows {
        if row.unmeasured {
            r.unmeasured += 1;
            continue;
        }
        let (Some(subject), Some(ts)) = (row.subject.clone(), row.ts.clone()) else {
            let missing = match (row.subject.is_none(), row.ts.is_none()) {
                (true, true) => "subject and ts",
                (true, false) => "subject",
                _ => "ts",
            };
            r.errors += 1;
            r.problems.push(format!(
                "definition {} answered a row with no {missing}; the row was dropped",
                row.kind
            ));
            continue;
        };
        let event = RaisedEvent {
            id: event_id(&row.kind, &subject, &ts),
            kind: row.kind,
            subject,
            ts,
            reason: row.reason,
            next_command: row.next_command,
        };
        // One definition's broken row must not refuse the whole tick's batch, so the row the queue
        // would reject is dropped here, counted and named, exactly as an incomplete row is.
        if let Err(e) = event.validate() {
            r.errors += 1;
            r.problems.push(format!(
                "definition {} answered a row the queue refuses ({}); the row was dropped",
                event.kind, e.detail
            ));
            continue;
        }
        if event.kind == STUCK_KIND {
            stuck_subject.get_or_insert_with(|| event.subject.clone());
        }
        events.push(event);
    }
    let answers = ports.queue.raise(events.clone());
    match answers {
        // A batch answered with a different number of answers is as unusable as a refused one.
        Ok(answers) if answers.len() != events.len() => {
            r.errors += events.len() as u64;
            r.problems.push(format!(
                "raise: {} answers for {} rows",
                answers.len(),
                events.len()
            ));
        }
        Ok(answers) => {
            for (event, answer) in events.iter().zip(answers) {
                match answer {
                    Raised::New => {
                        r.raised += 1;
                        if run_action(
                            ports,
                            settings,
                            event,
                            &mut r,
                            &mut state,
                            settled_this_tick,
                            now,
                        ) && wake_with.as_ref().is_none_or(|w| event.ts < w.ts)
                        {
                            wake_with = Some(event.clone());
                        }
                    }
                    Raised::Duplicate => {
                        r.duplicate += 1;
                        // A failed review has no done record. Its level row must retry, unlike edge
                        // actions, once any in-flight attempt has expired.
                        if action(settings, &event.kind) == Action::StartReview {
                            run_action(
                                ports,
                                settings,
                                event,
                                &mut r,
                                &mut state,
                                settled_this_tick,
                                now,
                            );
                        }
                    }
                }
            }
        }
        // The whole batch was refused, so no row was recorded: one error per row, as the per-row
        // raise counted them, and no action runs.
        Err(e) => {
            r.errors += events.len() as u64;
            r.problems.push(format!("raise: {e}"));
        }
    }

    // The stuck row stays while the queue is not shrinking, so a busy head is asked again next tick.
    let stopped = match stuck_subject {
        Some(subject) => match ports.wake.stop_stuck(&subject) {
            StopOutcome::Stopped => true,
            StopOutcome::Kept => false,
            StopOutcome::Refused => {
                fail(&mut r, "stuck", "stop refused");
                false
            }
        },
        None => false,
    };
    // A stopped supervisor is replaced by the next tick's wake, not this one's.
    if !stopped {
        if let Some(event) = &wake_with {
            wake(ports, &event.kind, &event.subject, &mut r);
        } else {
            match ports.queue.unhandled() {
                Ok(open) => {
                    // Only a kind whose action is `wake-supervisor` may wake here; a kind set to none,
                    // notify or review has its own route, and a fallback wake would override it.
                    if let Some(oldest) = open
                        .iter()
                        .find(|e| action(settings, &e.kind) == Action::WakeSupervisor)
                    {
                        wake(ports, &oldest.kind, &oldest.subject, &mut r);
                    }
                }
                Err(e) => fail(&mut r, "queue", e),
            }
        }
    }

    r.outcome = if r.wakes > 0 {
        Outcome::WokeSupervisor
    } else if r.notifies > 0 {
        Outcome::Notified
    } else if r.errors > 0 {
        Outcome::Error
    } else {
        Outcome::Noop
    };
    save_state(
        ports,
        &mut r,
        State {
            last_tick: Some(now),
            last_full_tick: Some(now),
            review_started: state.review_started,
            review_failed: state.review_failed,
        },
    );
    emit(ports, &r, counts);
    r
}

/// Runs the non-wake actions; returns true when the event routes to a wake.
fn run_action(
    ports: &Ports,
    settings: &Settings,
    event: &RaisedEvent,
    r: &mut TickReport,
    state: &mut State,
    settled_this_tick: bool,
    now: i64,
) -> bool {
    match action(settings, &event.kind) {
        Action::WakeSupervisor => return true,
        Action::StartReview => {
            let in_flight = state
                .review_started
                .is_some_and(|start| now - start < ports.review.in_flight_bound_sec());
            // A failed review waits one in-flight bound before the level row starts another.
            let paced = state
                .review_failed
                .is_some_and(|failed| now - failed < ports.review.in_flight_bound_sec());
            if settled_this_tick {
                let _ = ports.queue.review_handled(&event.id);
            } else if !in_flight && !paced {
                if let Some(cause) = ports.review.unbindable_cause() {
                    // One event per cause and review episode: the id is fixed by kind, cause and the
                    // review-due row's own ts, so every later tick finds it a duplicate.
                    let blocked = RaisedEvent {
                        id: event_id(REVIEW_UNBINDABLE_KIND, &cause, &event.ts),
                        kind: REVIEW_UNBINDABLE_KIND.to_owned(),
                        subject: cause.clone(),
                        ts: event.ts.clone(),
                        reason: format!("no executor in the review pool can bind: {cause}"),
                        next_command: "fgos dispatch decide --for review --json".to_owned(),
                    };
                    match ports.queue.raise(vec![blocked]) {
                        Ok(answers) => {
                            r.raised +=
                                answers.iter().filter(|a| matches!(a, Raised::New)).count() as u64;
                        }
                        Err(e) => fail(r, "review-unbindable", e),
                    }
                    return false;
                }
                match ports.review.start(now) {
                    Ok(()) => {
                        state.review_started = Some(now);
                        state.review_failed = None;
                    }
                    Err(error) => fail(r, "start-review", error),
                }
            }
        }
        Action::Notify => match ports.notifier.notify(event) {
            NotifyOutcome::Sent => r.notifies += 1,
            NotifyOutcome::Refused(why) => fail(r, "notify", format!("refused: {why}")),
            NotifyOutcome::Unavailable => fail(r, "notify", "unavailable"),
        },
        Action::None => {}
    }
    false
}

pub fn action(settings: &Settings, kind: &str) -> Action {
    settings
        .actions
        .get(kind)
        .copied()
        .unwrap_or(settings.default_action)
}

fn wake(ports: &Ports, kind: &str, subject: &str, r: &mut TickReport) {
    // A refused wake woke nobody: it is an error row, never `woke-supervisor`.
    if ports.wake.wake(kind, subject) == WakeOutcome::Refused {
        fail(r, "wake", format!("refused ({kind} {subject})"));
    } else {
        r.wakes += 1;
    }
}

fn save_state(ports: &Ports, r: &mut TickReport, state: State) {
    if let Err(e) = ports.state.save(state) {
        fail(r, "state", e);
    }
}

fn emit(ports: &Ports, r: &TickReport, (ready, running): (u64, u64)) {
    ports.telemetry.emit(&Span {
        name: "fgos.watcher.tick",
        attrs: vec![
            ("fgos.watcher.mode", r.mode.as_str().to_owned()),
            ("fgos.watcher.outcome", r.outcome.as_str().to_owned()),
            ("fgos.watcher.problem", r.problems.join("; ")),
        ],
        measures: vec![
            ("fgos.watcher.interval", r.interval.max(0) as u64),
            ("fgos.plans.ready", ready),
            ("fgos.plans.running", running),
            ("fgos.watcher.raised", r.raised),
            ("fgos.watcher.duplicate", r.duplicate),
            ("fgos.watcher.wakes", r.wakes),
            ("fgos.watcher.notifies", r.notifies),
            ("fgos.watcher.errors", r.errors),
            ("fgos.watcher.unmeasured", r.unmeasured),
        ],
    });
}

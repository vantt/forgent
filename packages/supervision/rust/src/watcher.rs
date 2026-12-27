//! The watcher tick: a no-LLM function the scheduler's `detect` job runs. One tick fetches the trunk, runs the
//! detection definitions and records each raised event once, by stable id. It acts on none of them: waking the
//! supervisor, starting a review, notifying, stopping a stuck head and taking a claim over are the keeper's rules
//! (`crate::keep`), which read the events this tick raised.
use crate::{
    portfolio::HeldClaim,
    queue::{event_id, Queue, QueueError, Raised, RaisedEvent, CLAIM_HOLDER_STALE_KIND},
    steps::{self, Steps},
};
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

/// Epoch seconds of the last tick and of the last full one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    pub last_tick: Option<i64>,
    pub last_full_tick: Option<i64>,
}

/// Fetch the trunk's remote-tracking ref.
pub trait Fetch {
    fn fetch(&self) -> Result<(), String>;
}
/// Run detection definitions; `since` is epoch seconds.
pub trait Definitions {
    fn exists(&self, path: &str) -> bool;
    /// The definitions of `defs` whose query reads one of `kinds`. A source that cannot tell answers all of them.
    fn reading(&self, defs: &[String], _kinds: &[String]) -> Result<Vec<String>, String> {
        Ok(defs.to_vec())
    }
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
    /// The delivered, abandoned, merged and leftover worktrees, branches and timer units of this machine, judged
    /// read-only. A source that cannot tell answers none.
    fn cleanup_findings(&self) -> Result<Vec<CleanupFinding>, String> {
        Ok(Vec::new())
    }
}

/// One cleanup finding: what the keeper's cleanup rules and the daily digest act on. `tip` is the commit the
/// finding was judged at (the unit name for a timer), so a moved branch is a new finding and a repeat is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupFinding {
    pub kind: &'static str,
    pub subject: String,
    pub tip: String,
    pub reason: String,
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
/// in input order. It is the tick's only write besides its own state and the questions view.
pub trait EventSink {
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError>;
}
impl EventSink for Queue {
    fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
        Queue::raise(self, events)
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
/// How one machine's presence stands, on this machine's own clock. `since` is the `at` of the presence record
/// judged: it names the episode of silence, and changes only when the machine publishes again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Fresh {
        /// Whether a hint may wait for the machine ([`crate::portfolio::takes_a_lead`]); its claims stay its own
        /// either way.
        takes_lead: bool,
    },
    Stale {
        since: String,
    },
    Retired {
        since: String,
    },
    /// No presence was ever seen: nothing proves the machine gone.
    Unknown,
}

/// Machine presence and claims as the tick reads them; the host adapts it over the claim record and the
/// presence refs. Publishing presence is the presence job's and taking a claim over is the keeper's.
pub trait ClaimWatch {
    /// This machine's id.
    fn machine(&self) -> Result<String, String>;
    /// Every claim of the record held by a machine.
    fn claims(&self) -> Result<Vec<HeldClaim>, String>;
    /// Every machine this one can judge, by id; a machine absent from the answer is `Unknown`. `Ok(None)` when
    /// presence cannot be read without waiting out a lock another process holds: the tick then judges no claim and
    /// the next one asks again.
    fn standings(&self) -> Result<Option<BTreeMap<String, Standing>>, String>;
}

/// The row kinds the claim sweep raises for the owner, besides the keeper's `claim-holder-stale` cue.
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
/// one left to a fresh preferred machine that takes a lead moves nothing.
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
            // A preferred machine that takes a lead takes it itself, on its own tick.
            let left_to_preferred = claim
                .prefer
                .as_deref()
                .is_some_and(|p| p != me && *standing(p) == Standing::Fresh { takes_lead: true });
            (!left_to_preferred).then_some(ClaimMove::TakeOver { claim, since })
        })
        .collect()
}

/// The ts of a row about a machine that never published: one fixed instant, so the row is one event per item.
const NEVER_SEEN_TS: &str = "1970-01-01T00:00:00Z";

/// Sweeps the claims of the record: the rows the keeper acts on and the owner is told about.
fn claim_sweep(ports: &Ports, r: &mut TickReport) -> Vec<Row> {
    let (me, claims, standings) = match (
        ports.claims.machine(),
        ports.claims.claims(),
        ports.claims.standings(),
    ) {
        (Ok(me), Ok(claims), Ok(Some(standings))) => (me, claims, standings),
        (Ok(_), Ok(_), Ok(None)) => return Vec::new(),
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
            ClaimMove::TakeOver { claim, since } => rows.push(Row {
                kind: CLAIM_HOLDER_STALE_KIND.to_owned(),
                reason: format!(
                    "the presence of {} (holder {}) has not changed since {since}, past the takeover threshold, so the claim of {} can be taken over",
                    claim.host, claim.holder, claim.address
                ),
                next_command: format!("fgos backlog show {}", claim.address),
                subject: Some(claim.address),
                ts: Some(since),
                unmeasured: false,
            }),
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
    Error,
    SkippedBusy,
}
impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Noop => "noop",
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
    pub errors: u64,
    pub unmeasured: u64,
    /// Why rows were dropped or ports failed, named: a row missing its subject or instant says which.
    pub problems: Vec<String>,
    /// Milliseconds of each step that ran, in order, and of the whole tick.
    pub steps: Vec<(&'static str, u64)>,
    pub duration_ms: u64,
}

impl TickReport {
    fn new(settings: &Settings) -> Self {
        TickReport {
            mode: Mode::Active,
            outcome: Outcome::Noop,
            interval: settings.active_interval_sec,
            raised: 0,
            duplicate: 0,
            errors: 0,
            unmeasured: 0,
            problems: Vec::new(),
            steps: Vec::new(),
            duration_ms: 0,
        }
    }
}

/// The longest problem text a log line carries.
const LOG_PROBLEM_CAP: usize = 300;

impl TickReport {
    /// The tick's problems as one log-line tail: credential patterns masked, whitespace folded to a single line,
    /// cut at [`LOG_PROBLEM_CAP`] characters. `None` when the tick named no problem.
    pub fn problem_line(&self) -> Option<String> {
        if self.problems.is_empty() {
            return None;
        }
        let masked = fgos_observe::friction::redact_credentials(&self.problems.join("; "));
        let line = masked.split_whitespace().collect::<Vec<_>>().join(" ");
        Some(match line.char_indices().nth(LOG_PROBLEM_CAP) {
            Some((end, _)) => format!("{}…", &line[..end]),
            None => line,
        })
    }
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

/// Whether an idle lead with unfinished work is mailed now: it has been idle for `after_sec`, and was not already
/// mailed in the idle period that began at `since`. `after_sec` of 0 or less turns the wake off.
pub fn lead_wake_due(since: i64, now: i64, after_sec: i64, woken: Option<i64>) -> bool {
    after_sec > 0 && now - since >= after_sec && woken != Some(since)
}

/// Counts one error and names it, `<source>: <detail>`: every error row carries its problem.
fn fail(r: &mut TickReport, source: &str, detail: impl std::fmt::Display) {
    r.errors += 1;
    r.problems.push(format!("{source}: {detail}"));
}

/// The pass for one thing that just arrived: only the definitions that read a record kind in `kinds` run, and their
/// rows are raised. No fetch (the arrival brought its facts), no sweep and no pace; the tick state is left alone, so
/// the full tick keeps its cadence and stays the safety net.
pub fn arrived(ports: &Ports, settings: &Settings, kinds: &[String]) -> TickReport {
    let mut r = TickReport::new(settings);
    let mut laps = Steps::new();
    let _guard = match ports.lock.try_take() {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            r.outcome = Outcome::SkippedBusy;
            return finish(r, &laps);
        }
        Err(e) => {
            r.outcome = Outcome::Error;
            fail(&mut r, "lock", e);
            return finish(r, &laps);
        }
    };
    let now = ports.clock.now();
    let state = ports.state.load().unwrap_or_default();
    let present: Vec<String> = settings
        .definitions
        .iter()
        .filter(|path| ports.definitions.exists(path))
        .cloned()
        .collect();
    let since = state.last_full_tick.unwrap_or(now) - settings.lookback_sec;
    let rows = ports
        .definitions
        .reading(&present, kinds)
        .and_then(|defs| ports.definitions.run(&defs, Some(since)));
    laps.done("definitions");
    match rows {
        Ok(rows) => raise(ports, &mut r, rows),
        Err(e) => fail(&mut r, "definitions", e),
    }
    laps.done("raise");
    if r.errors > 0 {
        r.outcome = Outcome::Error;
    }
    finish(r, &laps)
}

fn finish(mut r: TickReport, laps: &Steps) -> TickReport {
    r.steps = laps.laps().to_vec();
    r.duration_ms = laps.total_ms();
    r
}

/// One tick. Never panics on a port failure; failures are counted in the report.
pub fn tick(ports: &Ports, settings: &Settings) -> TickReport {
    let mut r = TickReport::new(settings);
    let mut laps = Steps::new();
    let _guard = match ports.lock.try_take() {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            r.outcome = Outcome::SkippedBusy;
            emit(ports, &mut r, &laps, (0, 0));
            return r;
        }
        Err(e) => {
            r.outcome = Outcome::Error;
            fail(&mut r, "lock", e);
            emit(ports, &mut r, &laps, (0, 0));
            return r;
        }
    };
    let now = ports.clock.now();
    let state = ports.state.load().unwrap_or_default();
    laps.done("lock");
    if let Err(e) = ports.questions.refresh() {
        fail(&mut r, "questions", e);
    }
    laps.done("questions");
    let counts = ports.portfolio.counts().unwrap_or_else(|e| {
        fail(&mut r, "portfolio", e);
        (0, 0)
    });
    laps.done("portfolio");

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
    laps.done("pace");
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
    laps.done("status-changed");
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
        emit(ports, &mut r, &laps, counts);
        return r;
    }

    if let Err(e) = ports.fetch.fetch() {
        fail(&mut r, "fetch", e);
    }
    laps.done("fetch");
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
            laps.done("definitions");
            emit(ports, &mut r, &laps, counts);
            return r;
        }
    };
    laps.done("definitions");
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

    laps.done("heads");
    rows.extend(claim_sweep(ports, &mut r));
    laps.done("claims");
    match ports.definitions.cleanup_findings() {
        Ok(found) => rows.extend(found.into_iter().map(|f| Row {
            kind: f.kind.to_owned(),
            next_command: match f.kind {
                crate::queue::WORKTREE_DELIVERED_KIND => {
                    format!(
                        "fgos worktree remove {} --delivered-to <trunk> --discard-ignored",
                        f.subject
                    )
                }
                crate::queue::BRANCH_MERGED_KIND => {
                    format!(
                        "fgos worktree remove --branch {} --delivered-to <trunk>",
                        f.subject
                    )
                }
                _ => String::new(),
            },
            reason: f.reason,
            subject: Some(f.subject),
            ts: Some(f.tip),
            unmeasured: false,
        })),
        Err(e) => fail(&mut r, "cleanup", e),
    }

    laps.done("cleanup");
    raise(ports, &mut r, rows);
    laps.done("raise");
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
            last_full_tick: Some(now),
        },
    );
    emit(ports, &mut r, &laps, counts);
    r
}

fn raise(ports: &Ports, r: &mut TickReport, rows: Vec<Row>) {
    // Every row becomes an event first, so the queue sees the whole tick in one raise and folds its
    // stream once.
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
        events.push(event);
    }
    match ports.queue.raise(events.clone()) {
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
            for answer in answers {
                match answer {
                    Raised::New => r.raised += 1,
                    Raised::Duplicate => r.duplicate += 1,
                }
            }
        }
        // The whole batch was refused, so no row was recorded: one error per row, as the per-row
        // raise counted them.
        Err(e) => {
            r.errors += events.len() as u64;
            r.problems.push(format!("raise: {e}"));
        }
    }
}

fn save_state(ports: &Ports, r: &mut TickReport, state: State) {
    if let Err(e) = ports.state.save(state) {
        fail(r, "state", e);
    }
}

fn emit(ports: &Ports, r: &mut TickReport, laps: &Steps, (ready, running): (u64, u64)) {
    r.steps = laps.laps().to_vec();
    r.duration_ms = laps.total_ms();
    ports.telemetry.emit(&Span {
        name: "fgos.watcher.tick",
        attrs: vec![
            ("fgos.watcher.mode", r.mode.as_str().to_owned()),
            ("fgos.watcher.outcome", r.outcome.as_str().to_owned()),
            ("fgos.watcher.problem", r.problems.join("; ")),
            ("fgos.watcher.steps", steps::line(&r.steps)),
        ],
        measures: vec![
            ("fgos.watcher.interval", r.interval.max(0) as u64),
            ("fgos.watcher.duration", r.duration_ms),
            ("fgos.plans.ready", ready),
            ("fgos.plans.running", running),
            ("fgos.watcher.raised", r.raised),
            ("fgos.watcher.duplicate", r.duplicate),
            ("fgos.watcher.errors", r.errors),
            ("fgos.watcher.unmeasured", r.unmeasured),
        ],
    });
}

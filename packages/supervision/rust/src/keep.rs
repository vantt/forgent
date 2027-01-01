//! The keeper's event rules: what each event the watcher raised leads to. One run reads the open events and
//! applies one rule per event kind, by the configured action map (`watcher.actions`, `watcher.defaultAction`):
//! take a stale claim over, start the independent review, notify, stop a stuck supervisor and wake the
//! supervisor. Every rule acts only through a door that already exists, and a rule that fails raises one event
//! and lets the next rule run. The watcher (`crate::watcher`) only detects; it knows none of this.
use crate::steps::Steps;
use crate::{
    portfolio::HeldClaim,
    queue::{
        event_id, is_cleanup_kind, RaisedEvent, BRANCH_MERGED_KIND, CLAIM_HOLDER_STALE_KIND,
        CLEANUP_REPORT_KINDS, DUE_KIND, RELEASE_REQUEST_KIND, STUCK_KIND, WORKTREE_DELIVERED_KIND,
    },
    wake::Drain,
};
use std::collections::{BTreeMap, BTreeSet};

/// What an open event leads to.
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
    /// Whether a run that woke nobody still has something for admission: a head waiting marker, fresh or expired,
    /// an entry on this machine's list that has not started, or a slot this run's pauses freed.
    fn awaits_admission(&self) -> bool {
        false
    }
    /// Admission and the keeper without the supervisor decision: it starts and replaces no supervisor.
    fn admit_waiting(&self) {}
}

/// The independent review runs through Execution; only a settled successful Unit is recorded.
pub trait Review {
    /// Starts one review run; `started_at` (epoch seconds) names the run's own log.
    fn start(&self, started_at: i64) -> Result<(), String>;
    /// Asks the decide door whether any executor in the review's pool can bind. `Some(cause)` names
    /// why none can; the keeper then starts no review and raises one event for that cause. A source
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
    /// listed; the keeper raises them before it records the review as done.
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

/// The most findings one review may raise; the rest are dropped and counted in the run's problems.
pub const MAX_REVIEW_FINDINGS: usize = 20;
const FINDING_SUBJECT_CHARS: usize = 200;
const FINDING_REASON_CHARS: usize = 2000;
const FINDINGS_FENCE: &str = "```findings";

/// The findings a review claim lists in its one fenced `findings` block: a JSON array of
/// `{"subject","reason"}` objects. No block is no findings. A block that is not a well-formed array,
/// or an entry without a subject or reason, is an `Err`: the unit claimed findings it did not
/// deliver in the form the keeper can raise. Texts are cut to a fixed length; nothing is run.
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

/// The row kind raised for the owner once a stale claim was taken over.
pub const CLAIM_TAKEN_OVER_KIND: &str = "claim-taken-over";

/// The action map the rules read: the action per event kind, else the default.
#[derive(Debug, Clone)]
pub struct Settings {
    pub default_action: Action,
    pub actions: BTreeMap<String, Action>,
}

pub fn action(settings: &Settings, kind: &str) -> Action {
    settings
        .actions
        .get(kind)
        .copied()
        .unwrap_or(settings.default_action)
}

/// One thing the cleanup left alone: what it is and the refusal code that kept it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Kept {
    pub subject: String,
    pub code: String,
}

/// What the rules remember between runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// When the review in flight was started (epoch seconds).
    pub review_started: Option<i64>,
    /// When a started review last settled `Failed`: a `review-due` event starts no new one until the in-flight
    /// bound has passed since.
    pub review_failed: Option<i64>,
    /// The open events a notify was already attempted for, so one event is notified once. A run drops the ids
    /// that are no longer open.
    pub notified: BTreeSet<String>,
}

pub trait Ledger {
    /// `Err` means missing or unreadable: the run starts from an empty state.
    fn load(&self) -> Result<State, String>;
    fn save(&self, state: &State) -> Result<(), String>;
}

/// What one notification did. A refusal or a missing host never aborts a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifyOutcome {
    Sent,
    Refused(String),
    Unavailable,
}

/// Tells a human-facing mailbox that an event was raised; `crate::notify::MailboxNotifier` is the real one.
pub trait Notifier {
    fn notify(&self, event: &RaisedEvent) -> NotifyOutcome;
    /// Sends one free-form mail to the same recipient.
    fn send(&self, text: &str) -> NotifyOutcome;
}

/// The removal door as the cleanup rules see it. An `Err` is the refusal code of an item left in place
/// (undelivered, dirty, in use, held): not a failure of the rule.
pub trait Cleanup {
    fn free_worktree(&self, path: &str) -> Result<(), String>;
    fn delete_branch(&self, name: &str) -> Result<(), String>;
}

/// The follow-up rule's two reads and one send: who a backlog row waits on, and a mail to that persona.
pub trait Followups {
    /// The persona the row waits on when its `waitingOn` reads `owner:<persona>`; `None` when it names none (or the
    /// row is gone).
    fn owner(&self, row: &str) -> Result<Option<String>, String>;
    /// Mails `text` to the persona's head on this project. A persona with no head answers `Unavailable`.
    fn deliver(&self, persona: &str, text: &str) -> NotifyOutcome;
}

/// What [`Cleanup`] answers for a worktree or branch that no longer exists: its event is handled, nothing is kept.
pub const NOTHING_LEFT: &str = "gone";

/// The persona a project falls back to when the named owner's head cannot be mailed.
pub const FOLLOWUP_FALLBACK: &str = "secretary";

/// The claim door as the take-over rule sees it.
pub trait Claims {
    /// The claim of `address` as the record holds it now, when another machine holds it; `None` when it is gone
    /// or this machine holds it.
    fn held(&self, address: &str) -> Result<Option<HeldClaim>, String>;
    /// Takes `claim` over through the claim door. `Ok(false)` when another taker won the race or the holder is
    /// fresh again.
    fn take_over(&self, claim: &HeldClaim, reason: &str) -> Result<bool, String>;
}

pub struct Ports<'a> {
    pub events: &'a dyn Drain,
    pub wake: &'a dyn Wake,
    pub review: &'a dyn Review,
    pub notifier: &'a dyn Notifier,
    pub claims: &'a dyn Claims,
    pub cleanup: &'a dyn Cleanup,
    pub followups: &'a dyn Followups,
    pub ledger: &'a dyn Ledger,
    pub clock: &'a dyn crate::wake::Clock,
    /// Raises one keeper event for a failed rule, as `(rule, subject, code)`. The id the host gives it carries
    /// the rule and the code, so a failure that repeats every run raises once.
    pub failed: &'a dyn Fn(&str, &str, &str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Noop,
    /// At least one rule acted (a wake, a notify, a review start, a claim taken over).
    Acted,
    Error,
    SkippedBusy,
}
impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Noop => "noop",
            Outcome::Acted => "acted",
            Outcome::Error => "error",
            Outcome::SkippedBusy => "skipped-busy",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub outcome: Outcome,
    pub woke: u64,
    pub notified: u64,
    pub reviews_started: u64,
    pub claims_taken: u64,
    /// Delivered worktrees removed and merged branches deleted.
    pub cleaned: u64,
    pub errors: u64,
    /// Why a rule failed, named: `<rule>: <subject>: <detail>`.
    pub problems: Vec<String>,
    /// What the cleanup left alone, and why. Neither an error nor an event.
    pub kept: Vec<Kept>,
    /// Milliseconds of each step that ran, in order, and of the whole run.
    pub steps: Vec<(&'static str, u64)>,
    pub duration_ms: u64,
}

impl Report {
    /// The answer of a run that found the keeper's lock held and did nothing.
    pub fn skipped_busy() -> Self {
        Self {
            outcome: Outcome::SkippedBusy,
            ..Self::new()
        }
    }

    fn new() -> Self {
        Self {
            outcome: Outcome::Noop,
            woke: 0,
            notified: 0,
            reviews_started: 0,
            claims_taken: 0,
            cleaned: 0,
            errors: 0,
            problems: Vec::new(),
            kept: Vec::new(),
            steps: Vec::new(),
            duration_ms: 0,
        }
    }

    /// Counts one error and names it; the problem is what the run's answer carries.
    fn count(&mut self, rule: &str, subject: &str, detail: impl std::fmt::Display) {
        self.errors += 1;
        self.problems.push(format!("{rule}: {subject}: {detail}"));
    }
}

/// Counts one failed rule and raises its one keeper event.
fn fail(
    ports: &Ports,
    r: &mut Report,
    rule: &str,
    subject: &str,
    code: &str,
    detail: impl std::fmt::Display,
) {
    r.count(rule, subject, detail);
    (ports.failed)(rule, subject, code);
}

/// One keeper run over the open events. Never panics on a port failure; a failed rule raises one event and the
/// next rule still runs. The caller holds the keeper's own lock, so an overrunning run makes the next one
/// `skipped-busy`, never concurrent.
pub fn run(ports: &Ports, settings: &Settings) -> Report {
    let mut r = Report::new();
    let now = ports.clock.now();
    let mut laps = Steps::new();
    let mut state = ports.ledger.load().unwrap_or_default();
    settle_review(ports, settings, &mut state, now, &mut r);
    laps.done("settle-review");
    let mut open = match ports.events.unhandled() {
        Ok(open) => open,
        Err(e) => {
            fail(ports, &mut r, "queue", "keeper", "unreadable", e);
            save_ledger(ports, &state, &mut r);
            r.outcome = Outcome::Error;
            r.steps = laps.laps().to_vec();
            return r;
        }
    };
    laps.done("queue-read");
    open.sort_by(|a, b| a.ts.cmp(&b.ts));
    state.notified.retain(|id| open.iter().any(|e| e.id == *id));
    // The `not-before` events whose owner got their mail: closed, so no supervisor wake rides on them.
    let mut delivered = BTreeSet::new();
    for event in &open {
        if event.kind == CLAIM_HOLDER_STALE_KIND {
            take_claim_over(ports, event, &mut r);
            continue;
        }
        // The release job's own: no rule of this run acts on a request.
        if event.kind == RELEASE_REQUEST_KIND {
            continue;
        }
        if is_cleanup_kind(&event.kind) {
            clean_up(ports, event, &mut r);
            continue;
        }
        if is_not_before(event) && deliver_followup(ports, event, &mut r) {
            delivered.insert(event.id.clone());
            continue;
        }
        match action(settings, &event.kind) {
            Action::StartReview => start_review(ports, event, &mut state, now, &mut r),
            Action::Notify => notify(ports, event, &mut state, &mut r),
            Action::WakeSupervisor | Action::None => {}
        }
    }
    laps.done("events");
    // The stuck event stays open while the queue is not shrinking, so a busy supervisor is asked again next run.
    let stopped = match open.iter().find(|e| e.kind == STUCK_KIND) {
        Some(event) => match ports.wake.stop_stuck(&event.subject) {
            StopOutcome::Stopped => true,
            StopOutcome::Kept => false,
            StopOutcome::Refused => {
                fail(
                    ports,
                    &mut r,
                    "stop-stuck",
                    &event.subject,
                    "refused",
                    "stop refused",
                );
                false
            }
        },
        None => false,
    };
    laps.done("stop-stuck");
    // A stopped supervisor is replaced by the next run's wake, not this one's. Only a kind whose action is
    // `wake-supervisor` may wake; a kind set to none, notify or review has its own route.
    let mut admitted = false;
    if !stopped {
        if let Some(oldest) = open.iter().find(|e| {
            e.kind != CLAIM_HOLDER_STALE_KIND
                && !delivered.contains(&e.id)
                && !is_cleanup_kind(&e.kind)
                && e.kind != RELEASE_REQUEST_KIND
                && action(settings, &e.kind) == Action::WakeSupervisor
        }) {
            // A refused wake woke nobody. The wake door raises its own failure events, so this is counted only.
            // Either way the wake door has run admission.
            admitted = true;
            if ports.wake.wake(&oldest.kind, &oldest.subject) == WakeOutcome::Refused {
                r.count(
                    "wake",
                    &oldest.subject,
                    format!("refused ({})", oldest.kind),
                );
            } else {
                r.woke += 1;
            }
        }
    }
    // A seat freed by another project, a reboot, or an item another machine listed for this one raises no event
    // here: what awaits admission is judged every run.
    if !admitted && ports.wake.awaits_admission() {
        ports.wake.admit_waiting();
    }
    laps.done("wake");
    save_ledger(ports, &state, &mut r);
    r.steps = laps.laps().to_vec();
    r.outcome = if r.errors > 0 {
        Outcome::Error
    } else if r.woke + r.notified + r.reviews_started + r.claims_taken + r.cleaned > 0 {
        Outcome::Acted
    } else {
        Outcome::Noop
    };
    r
}

/// Applies the cleanup rule of a delivered worktree or a merged branch, with no disk gate: the removal door judges
/// it (delivered, clean, unused) and keeps what is not, so a kept item's event stays open for the next run. The
/// report-only kinds are never acted on here; the daily digest reads them.
fn clean_up(ports: &Ports, event: &RaisedEvent, r: &mut Report) {
    let removed = match event.kind.as_str() {
        WORKTREE_DELIVERED_KIND => ports.cleanup.free_worktree(&event.subject),
        BRANCH_MERGED_KIND => ports.cleanup.delete_branch(&event.subject),
        _ => return,
    };
    match removed {
        Ok(()) => r.cleaned += 1,
        Err(code) if code == NOTHING_LEFT => {}
        Err(code) => {
            r.kept.push(Kept {
                subject: event.subject.clone(),
                code,
            });
            return;
        }
    }
    if let Err(e) = ports
        .events
        .mark_handled(std::slice::from_ref(&event.id), "keeper-cleanup")
    {
        r.count("cleanup", &event.subject, e);
    }
}

/// Whether `event` is the scheduler's `due` event of a backlog row's `notBefore`.
fn is_not_before(event: &RaisedEvent) -> bool {
    event.kind == DUE_KIND && event.reason.starts_with("not-before ")
}

/// Delivers a `not-before` event to the persona its row waits on (`waitingOn: owner:<persona>`), once: the head of
/// that persona, else the secretary, and closes the event. `false` leaves it open for the supervisor: the row
/// names no owner, or nobody could be mailed. A row read that fails raises one keeper event.
fn deliver_followup(ports: &Ports, event: &RaisedEvent, r: &mut Report) -> bool {
    let persona = match ports.followups.owner(&event.subject) {
        Ok(Some(persona)) => persona,
        Ok(None) => return false,
        Err(e) => {
            fail(ports, r, "followup", &event.subject, "row-unreadable", e);
            return false;
        }
    };
    let text = format!(
        "follow-up due: backlog row {} reached its notBefore ({}); read it with `fgos backlog show {}`",
        event.subject, event.reason, event.subject
    );
    let sent = [persona.as_str(), FOLLOWUP_FALLBACK]
        .into_iter()
        .any(|to| ports.followups.deliver(to, &text) == NotifyOutcome::Sent);
    if !sent {
        return false;
    }
    r.notified += 1;
    if let Err(e) = ports
        .events
        .mark_handled(std::slice::from_ref(&event.id), "keeper-followup")
    {
        r.count("followup", &event.subject, e);
    }
    true
}

/// The daily digest: one mail to the notify recipient listing every report-only cleanup finding not yet sent,
/// then those findings are handled, so an id is never sent twice (a re-detected finding has the same id and
/// raises nothing). A recipient that refuses or is missing leaves them open for the next digest.
pub fn digest(events: &dyn Drain, notifier: &dyn Notifier) -> Result<u64, String> {
    let mut found: Vec<RaisedEvent> = events
        .unhandled()
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|e| CLEANUP_REPORT_KINDS.contains(&e.kind.as_str()))
        .collect();
    if found.is_empty() {
        return Ok(0);
    }
    found.sort_by(|a, b| (&a.kind, &a.subject).cmp(&(&b.kind, &b.subject)));
    let lines: Vec<String> = found
        .iter()
        .map(|e| format!("- {} {}: {}", e.kind, e.subject, e.reason))
        .collect();
    let text = format!(
        "cleanup digest: {} finding(s) to look at, none acted on\n{}",
        found.len(),
        lines.join("\n")
    );
    match notifier.send(&text) {
        NotifyOutcome::Sent => {
            let ids: Vec<String> = found.iter().map(|e| e.id.clone()).collect();
            events
                .mark_handled(&ids, "keeper-digest")
                .map_err(|e| e.to_string())?;
            Ok(found.len() as u64)
        }
        NotifyOutcome::Refused(why) => Err(format!("refused: {why}")),
        NotifyOutcome::Unavailable => Err("unavailable".to_owned()),
    }
}

fn save_ledger(ports: &Ports, state: &State, r: &mut Report) {
    if let Err(e) = ports.ledger.save(state) {
        r.count("state", "keeper", e);
    }
}

/// Takes the claim of a `claim-holder-stale` event over, then tells the owner once. The claim is read again, so a
/// claim released or taken since the detection is left alone; the event is handled once the door answered.
fn take_claim_over(ports: &Ports, event: &RaisedEvent, r: &mut Report) {
    let address = &event.subject;
    let handled = |r: &mut Report| {
        if let Err(e) = ports
            .events
            .mark_handled(std::slice::from_ref(&event.id), "keeper-claim")
        {
            r.count("claim-take-over", address, e);
        }
    };
    let claim = match ports.claims.held(address) {
        Ok(Some(claim)) => claim,
        Ok(None) => return handled(r),
        Err(e) => return fail(ports, r, "claim-take-over", address, "unreadable", e),
    };
    let reason = format!(
        "the presence of {} has not changed since {}, past the takeover threshold",
        claim.host, event.ts
    );
    match ports.claims.take_over(&claim, &reason) {
        Ok(true) => {
            r.claims_taken += 1;
            let told = RaisedEvent {
                id: event_id(CLAIM_TAKEN_OVER_KIND, address, &event.ts),
                kind: CLAIM_TAKEN_OVER_KIND.to_owned(),
                subject: address.clone(),
                ts: event.ts.clone(),
                reason: format!(
                    "took over the claim of {address} from {} (holder {}): {reason}",
                    claim.host, claim.holder
                ),
                next_command: format!("fgos backlog show {address}"),
            };
            if let Err(e) = ports.events.raise(vec![told]) {
                fail(ports, r, "claim-take-over", address, "unreported", e);
            }
            handled(r);
        }
        Ok(false) => handled(r),
        Err(e) => fail(ports, r, "claim-take-over", address, "refused", e),
    }
}

/// Notifies once per event: a refusal counts as the one attempt, while an unavailable notifier (no recipient
/// configured) tried nothing, so the event stays to be notified once one exists.
fn notify(ports: &Ports, event: &RaisedEvent, state: &mut State, r: &mut Report) {
    if state.notified.contains(&event.id) {
        return;
    }
    match ports.notifier.notify(event) {
        NotifyOutcome::Sent => {
            r.notified += 1;
            state.notified.insert(event.id.clone());
        }
        NotifyOutcome::Refused(why) => {
            state.notified.insert(event.id.clone());
            fail(
                ports,
                r,
                "notify",
                &event.subject,
                "refused",
                format!("refused: {why}"),
            );
        }
        NotifyOutcome::Unavailable => r.count("notify", &event.subject, "unavailable"),
    }
}

/// Starts the independent review for an open event routed to `start-review`, unless one is in flight or a failed
/// one is still waiting out its bound. The event stays open until a review settles, so a failed review retries.
fn start_review(ports: &Ports, event: &RaisedEvent, state: &mut State, now: i64, r: &mut Report) {
    let bound = ports.review.in_flight_bound_sec();
    let in_flight = state
        .review_started
        .is_some_and(|start| now - start < bound);
    let paced = state
        .review_failed
        .is_some_and(|failed| now - failed < bound);
    if in_flight || paced {
        return;
    }
    if let Some(cause) = ports.review.unbindable_cause() {
        // One event per cause and review episode: the id is fixed by kind, cause and the review-due event's own
        // ts, so every later run finds it a duplicate.
        let blocked = RaisedEvent {
            id: event_id(REVIEW_UNBINDABLE_KIND, &cause, &event.ts),
            kind: REVIEW_UNBINDABLE_KIND.to_owned(),
            subject: cause.clone(),
            ts: event.ts.clone(),
            reason: format!("no executor in the review pool can bind: {cause}"),
            next_command: "fgos dispatch decide --for review --json".to_owned(),
        };
        if let Err(e) = ports.events.raise(vec![blocked]) {
            fail(
                ports,
                r,
                "review-unbindable",
                &event.subject,
                "unreported",
                e,
            );
        }
        return;
    }
    match ports.review.start(now) {
        Ok(()) => {
            r.reviews_started += 1;
            state.review_started = Some(now);
            state.review_failed = None;
        }
        Err(error) => fail(
            ports,
            r,
            "start-review",
            &event.subject,
            "start-failed",
            error,
        ),
    }
}

/// Reads the review in flight. A settled one raises its findings, is recorded as done, and handles every open
/// event routed to `start-review`, since the review that event asked for has run.
fn settle_review(ports: &Ports, settings: &Settings, state: &mut State, now: i64, r: &mut Report) {
    let Some(started) = state.review_started else {
        return;
    };
    let expired = now - started >= ports.review.in_flight_bound_sec();
    match ports.review.settled(started, expired) {
        Ok(ReviewSettlement::Settled {
            unit_run_id,
            findings,
        }) => {
            if let Err(e) = raise_findings(ports, &unit_run_id, findings, r) {
                // An undeliverable finding settles the unit blocked without recording done, so the problem is
                // recorded and the next periodic review can start.
                fail(
                    ports,
                    r,
                    "review-findings",
                    "periodic-review",
                    "undeliverable",
                    e,
                );
                state.review_started = None;
            } else if let Err(e) = ports.review.done(started, &unit_run_id) {
                fail(
                    ports,
                    r,
                    "review-done",
                    "periodic-review",
                    "record-failed",
                    e,
                );
            } else {
                state.review_started = None;
                handle_review_events(ports, settings, r);
            }
        }
        Ok(ReviewSettlement::Failed) => {
            state.review_started = None;
            // A review that sat a whole bound with no answer has already waited; one that failed early has not.
            state.review_failed = (!expired).then_some(now);
        }
        Ok(ReviewSettlement::Running) => {}
        Err(e) => fail(
            ports,
            r,
            "review-settle",
            "periodic-review",
            "unreadable",
            e,
        ),
    }
}

fn handle_review_events(ports: &Ports, settings: &Settings, r: &mut Report) {
    let ids: Vec<String> = match ports.events.unhandled() {
        Ok(open) => open
            .into_iter()
            .filter(|e| action(settings, &e.kind) == Action::StartReview)
            .map(|e| e.id)
            .collect(),
        Err(e) => return fail(ports, r, "review-done", "periodic-review", "unreadable", e),
    };
    if ids.is_empty() {
        return;
    }
    if let Err(e) = ports.events.mark_handled(&ids, "keeper-review") {
        fail(ports, r, "review-done", "periodic-review", "unhandled", e);
    }
}

/// Raises each finding of a settled review as one `coordination-help` event, at most
/// `MAX_REVIEW_FINDINGS`. The id comes from the finding's own text and the unit run, so a retry or a
/// repeated finding is a duplicate, never a second event.
fn raise_findings(
    ports: &Ports,
    unit_run_id: &str,
    findings: Vec<ReviewFinding>,
    r: &mut Report,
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
    ports.events.raise(events).map_err(|e| e.to_string())?;
    Ok(())
}

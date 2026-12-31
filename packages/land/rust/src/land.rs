//! The land door behind `fgos land`: commit an accepted change to the trunk safely, in seconds, whatever its size.
//!
//! A branch land syncs the target, checks the branch merges cleanly onto it, refuses when a commit that entered the
//! target since the branch's base changed a path the branch changed to different bytes (`land-base-overlap`), and
//! then, under the target's merge slot, pushes the merge result and publishes it (fast-forwards local main). A paths
//! land commits exactly the named paths of the main checkout under the same slot and pushes them.
//!
//! All Git goes through the `fgos-git` ports. The door runs no command, reads no plan, backlog, discussion or
//! rendered file, and writes no work-item record: verification (what the plan's domain doctrine asks)
//! happens before land, in the branch's own worktree. It never invents a lock, a writer identity or an operation id.
// LandRefusal is the public by-value error every land caller and test matches on, and refusals are rare, so boxing it buys nothing.
#![allow(clippy::result_large_err)]
use fgos_git::{
    wal, Checkout, CommitRequest, DiffScope, DiffSides, GitDriver, HeadFact, Ignored, Inspect,
    InspectCursor, LandEvidence, LandRequest, MergeSlot, ObjectType, Oid, OperationError,
    ReadObject, RefMapping, RefName, RefValue, Remote, RemoteGrant, RepoHandle, ResultCode,
    Submodules, TrunkFact, TrunkSource, Untracked,
};
use fgos_holder_lock::BorrowedHandle;
use sha2::{Digest, Sha256};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

/// Times the remote may move under a branch land's push (or a paths land's) after the first attempt before
/// `land-retries-exhausted`.
const MAX_RETRIES: u32 = 3;
/// How long a branch land keeps retrying after lost races, from its first attempt; `MAX_RETRIES` and
/// `MAX_REREADS` keep their meaning inside it.
const RETRY_BUDGET: Duration = Duration::from_secs(15 * 60);
/// Reads of a target that another land moved before this one held the merge slot; such a race spends no retry.
const MAX_REREADS: u32 = 16;
/// Bytes of a failing Git call's output kept in a refusal.
const TAIL_BYTES: usize = 4096;
/// Largest object (commit, tree or file) read while landing.
const OBJECT_LIMIT: usize = 32 * 1024 * 1024;
/// The most target commits a `land-base-overlap` refusal names.
const OVERLAP_COMMITS: usize = 20;
/// The most target commits read to find the ones a `land-base-overlap` refusal names.
const OVERLAP_SCAN: usize = 500;
/// The most refs one Git transfer takes.
const MAX_FETCHED: usize = 256;

/// One land request. Exactly one of `branch` and `paths` is set.
#[derive(Debug, Clone, Default)]
pub struct LandCommand {
    pub branch: Option<String>,
    pub paths: Option<Vec<String>>,
    /// The caller's plan footprint, given for a lead's branch land: every path the branch changes since its merge
    /// base must match it, or the land refuses `land-outside-footprint` (a tracked `.fgos/` file only when listed
    /// literally). A `derived` path passes. A paths land does not read it.
    pub footprint: Option<Vec<String>>,
    /// Globs of the generated files the caller produces again before land (the host fills them from the project's
    /// verify config). A derived path never counts as a base overlap and passes the footprint; a textual
    /// conflict in one still refuses `land-conflict-aborted`, naming the repair.
    pub derived: Vec<String>,
    /// Target branch name; absent resolves the project trunk.
    pub target: Option<String>,
    pub message: String,
    pub squash: bool,
    /// A branch land never moves the local target or the main checkout: a local target behind origin refuses
    /// `land-target-behind`, and the land ends once origin holds the candidate, with no publish attempted, the
    /// session released as an abandoned one is and the merge slot freed. It is delivered with the local target
    /// behind, which the ordinary catch-up closes. A paths land does not read it.
    pub leave_local_behind: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LandOutcome {
    pub main_sha: String,
    pub landed_paths: Vec<String>,
    /// A paths land found nothing to commit: `main_sha` is the target commit that already holds the named
    /// files, and nothing was committed or pushed.
    pub nothing_to_land: bool,
    /// The races this land lost before it landed: the remote or the target moved first.
    pub retries: u32,
    /// Set when the land delivered but its push record stayed open; names the record and the
    /// recovery verb. The land itself is not failed.
    pub push_record_warning: Option<String>,
    /// Set when origin holds the commit but the main checkout did not end equal to it, or the local target
    /// could not be moved or read; names the repair. The land itself is not failed.
    pub checkout_warning: Option<String>,
    /// What the closing free of earlier lands' finished candidates did, when it freed or kept any or could
    /// not run. Never a refusal.
    pub retained_note: Option<String>,
    /// Set when the landed branch was fully merged and the door deleted it: the branch and the tip it
    /// had, so it can be recreated from that tip.
    pub branch_deleted: Option<String>,
    /// Set when the landed branch was left in place and why (commits not on the target, or the delete
    /// was refused). Never a refusal.
    pub branch_kept: Option<String>,
    /// Milliseconds the target's merge slot was held by the attempt that delivered: from each `prepare_land`
    /// that returned to the matching release, summed, so a re-prepare's gap (slot released) is not counted.
    /// A paths land holds the slot from its take to its end.
    pub slot_held_ms: u64,
    /// Milliseconds spent waiting for the target's merge slot, summed over the attempts: from asking for it to
    /// holding it (a branch land's ask includes the prepare's own setup before the slot is taken).
    pub slot_wait_ms: u64,
    /// Milliseconds from the merge slot's release to the end of the land call: the closing work of a delivered
    /// land (candidate removal, branch deletion, freeing earlier candidates).
    pub tail_ms: u64,
    /// Where `tail_ms` went, in the order the steps ran; the steps are disjoint, so they sum to at most `tail_ms`.
    pub tail_steps: Vec<TailStep>,
    /// Where the time went before the merge slot was held, in run order (`sync`, `slot-wait`); the steps are
    /// disjoint, so they sum to at most the land's duration.
    pub outside_steps: Vec<TailStep>,
    /// Entries the land journal scan of the closing step read.
    pub journal_entries: u64,
    /// The machine's 1-minute load average at the slot's release, in hundredths.
    pub load_1m_centi: Option<u64>,
}

/// One timed step of a land.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailStep {
    pub name: String,
    pub ms: u64,
}

fn open_push_warning(push_id: &str, cause: &str) -> String {
    format!(
        "the land is delivered, but its push record {push_id} stayed open ({cause}); \
         run `fgos git recover` to settle it"
    )
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct LandRefusal {
    pub code: String,
    pub detail: String,
    /// Trouble releasing the door's own scratch after this refusal. Secondary: `code` and `detail`
    /// always name the primary refusal.
    pub cleanup_note: Option<String>,
    /// Git's own Busy class: the refusal came from a held lock or a live writer's pending operation, and the same
    /// request may succeed later.
    pub retryable: bool,
    /// The land step the refusal arose in (`sync`, `prepare`, `commit`, `push`, `publish`); `None` when it arose
    /// outside every step.
    pub step: Option<&'static str>,
    /// Where inside the step the Git call that refused ran (`fetch`, `fast-forward main`, `push`, ...).
    pub at: Option<&'static str>,
    /// The Git command that ran out of time and where its time went, as the driver records it: the subcommand and
    /// flags, never a value, so it may be recorded beside the code.
    pub timed_out: Option<String>,
}

impl LandRefusal {
    /// The primary detail first, then the cleanup note when one exists.
    pub fn detail_with_note(&self) -> String {
        match &self.cleanup_note {
            Some(note) => format!("{}\ncleanup note: {note}", self.detail),
            None => self.detail.clone(),
        }
    }
}

fn refuse(code: &str, detail: impl Into<String>) -> LandRefusal {
    LandRefusal {
        code: code.into(),
        detail: detail.into(),
        cleanup_note: None,
        retryable: false,
        step: None,
        at: None,
        timed_out: None,
    }
}

/// A refusal raised inside the land step `step` carries that step; one an inner step already named keeps its own.
fn in_step<T>(step: &'static str, result: Result<T, LandRefusal>) -> Result<T, LandRefusal> {
    result.map_err(|mut refusal| {
        refusal.step.get_or_insert(step);
        refusal
    })
}

/// The Land request of a branch land. A conflict refuses, so the merge result is the merge.
fn branch_request(command: &LandCommand, source: &Oid, target: &Oid, dest: &str) -> LandRequest {
    LandRequest {
        source: source.as_str().into(),
        target: target.as_str().into(),
        destination: dest.into(),
        message: command.message.clone(),
        squash: command.squash,
        // Git's dirty scope for a branch land is its commit diff alone; the caller's footprint
        // judges what the branch carries (`land-outside-footprint`).
        footprint: None,
        subtree: None,
    }
}

/// A Git refusal passes through with its own code, the step that met it prefixed to the detail.
fn at(step: &'static str) -> impl Fn(OperationError) -> LandRefusal {
    move |e| {
        let mut r = from_git(e);
        r.detail = format!("{step}: {}", r.detail);
        r.at = Some(step);
        r
    }
}

/// `git <command> ran out of time: prepare <n> ms, spawn <n> ms, run <n> ms`, from the `command` and `steps` the
/// driver stamps on a `git-timeout`; `None` for any other failure.
fn timed_out_call(detail: &serde_json::Map<String, serde_json::Value>) -> Option<String> {
    let command = detail.get("command")?.as_str()?;
    let steps = detail.get("steps")?;
    let ms = |key: &str| steps.get(key).and_then(|v| v.as_u64()).unwrap_or(0);
    Some(format!(
        "git {command} ran out of time: prepare {} ms, spawn {} ms, run {} ms",
        ms("prepare_ms"),
        ms("spawn_ms"),
        ms("run_ms")
    ))
}

/// A Git refusal passes through with its own code; the diagnostic and bounded stderr go to the detail.
fn from_git(e: OperationError) -> LandRefusal {
    let mut detail = e.cause.clone();
    let mut timed_out = None;
    if let Some(serde_json::Value::Object(map)) = e.detail.as_deref() {
        if let Some(d) = map.get("diagnostic").and_then(|d| d.as_str()) {
            detail = format!("{detail}: {d}");
        }
        timed_out = timed_out_call(map);
    }
    if !e.stderr.is_empty() {
        detail = format!("{detail}: {}", tail(&e.stderr));
    }
    if let Some(call) = &timed_out {
        detail = format!("{detail}; {call}");
    }
    if e.cause == "land-recovery-required" || e.cause == "land-abandoned-writer-mismatch" {
        detail = format!("{detail}; run `fgos git recover`");
    }
    LandRefusal {
        code: e.cause,
        detail,
        cleanup_note: None,
        retryable: e.retryable,
        step: None,
        at: None,
        timed_out,
    }
}

fn tail(bytes: &[u8]) -> String {
    let start = bytes.len().saturating_sub(TAIL_BYTES);
    String::from_utf8_lossy(&bytes[start..]).trim().to_string()
}

/// The progress callback of a land: `(phase, attempt)`.
pub type LandProgress<'a> = dyn Fn(&str, u32) + 'a;

/// Optional observers of one land, passed beside the ports: a progress callback and a clock. Both default to
/// nothing, so a caller that wants neither calls `land`.
#[derive(Clone, Copy, Default)]
pub struct LandHooks<'a> {
    /// Called as `(phase, attempt)` at each step the land reaches, so a caller can show where a land is.
    pub progress: Option<&'a LandProgress<'a>>,
    /// The land's clock for its retry budget; `None` reads the system clock.
    pub now: Option<&'a dyn Fn() -> Instant>,
}

/// What `land_with` answers: the land's result and the steps it timed outside the merge slot, which a refusal
/// carries as well as an outcome.
pub struct LandRun {
    pub result: Result<LandOutcome, LandRefusal>,
    pub outside_steps: Vec<TailStep>,
}

/// Everything the use case calls out to, supplied by the composition root. None of it runs a command.
pub struct LandPorts<'a> {
    pub git: &'a GitDriver,
    /// The main checkout handle.
    pub repo: &'a RepoHandle,
    pub remote: &'a RemoteGrant,
    /// Writer identity, resolved by the caller.
    pub writer: &'a str,
    /// A fresh operation id on every call.
    pub operation_id: &'a dyn Fn() -> String,
    /// The caller's positive proof that a writer session is gone and nothing live holds it. A land's
    /// catch-up settles a pending Land chain of a writer proven dead and goes on.
    pub writer_is_dead: &'a dyn Fn(&str) -> bool,
    /// Bound on waiting for the main checkout during publish, which happens while the merge slot is
    /// already held: a land that has taken something waits no longer than this.
    pub wait_ms: u64,
    /// Bound on waiting for the target's merge slot where it is the first lock the land takes and
    /// nothing else is held: the slot a prepare, a paths land or a catch-up takes.
    pub slot_wait_ms: u64,
    /// The machine's 1-minute load average, read when a delivered land releases its slot. `None` reads none.
    pub load_1m: Option<&'a dyn Fn() -> Option<f64>>,
    /// The machine's capacity hold (free disk or memory under its floor), asked at the start of every branch attempt
    /// before it builds a candidate: `Some(why)` refuses the land `capacity-held` with `why`. `None` asks nothing.
    pub capacity: Option<&'a dyn Fn() -> Option<String>>,
    /// The consent of a branch land onto the trunk, asked on the branch's real diff at the start of every attempt
    /// before it builds a candidate: `Err` refuses the land with the port's own code and nothing is merged. A land
    /// onto any other branch, and a paths land, are not asked. `None` asks nothing.
    pub consent: Option<&'a ConsentFn<'a>>,
    /// Whether a branch name (without `refs/heads/`) serves the same work as the landing branch. With it, a branch
    /// land refuses `land-sibling-unlanded` while such a branch on the remote, or the remote's copy of the landing
    /// branch, holds commits that are on neither the target nor the landing branch. `None` asks nothing and reads no
    /// branch list.
    pub sibling: Option<&'a SiblingFn<'a>>,
}

/// What the composition root supplies to say which other branches serve the same work as the landing branch.
pub type SiblingFn<'a> = dyn Fn(&str) -> bool + 'a;

/// What a branch land brings onto the trunk: the facts of its own diff, from its merge base with the trunk to its
/// tip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrunkChange {
    /// The landing branch, without `refs/heads/`.
    pub branch: String,
    /// The paths the diff adds or changes.
    pub writes: Vec<String>,
    /// The paths the diff deletes.
    pub deletes: Vec<String>,
    /// How many lines the diff adds or removes.
    pub changed_lines: u64,
    /// `git patch-id --stable` of the diff, `empty` for a diff with no content. Replaying the same change on a new base keeps it; any
    /// change to the content changes it.
    pub digest: String,
}

/// Why the consent port refused a land: its own stable code and what the caller reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentRefusal {
    pub code: String,
    pub detail: String,
}

/// What the composition root supplies to ask for the consent of a land onto the trunk.
pub type ConsentFn<'a> = dyn Fn(&TrunkChange) -> Result<(), ConsentRefusal> + 'a;

/// The target's merge slot, held by a caller across its own work and a paths land: taken by
/// [`with_target_slot`], lent to [`land_paths_held`] and [`sync_held`], freed when the closure returns.
pub struct HeldSlot {
    target: String,
    slot: MergeSlot,
    taken: Instant,
    waited: Duration,
}

impl HeldSlot {
    /// The branch the slot serialises: the one the main checkout has checked out.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The slot's handle, for the caller's own Git calls under it.
    pub fn lend(&self) -> Result<Vec<BorrowedHandle<'_>>, LandRefusal> {
        self.slot.lend().map_err(from_git)
    }
}

/// The one land entry.
pub fn land(command: &LandCommand, ports: &LandPorts<'_>) -> Result<LandOutcome, LandRefusal> {
    land_with(command, ports, LandHooks::default()).result
}

/// `land` with its observers (progress at each step, an injected clock), answering the steps timed outside the
/// merge slot beside the result.
pub fn land_with(command: &LandCommand, ports: &LandPorts<'_>, hooks: LandHooks<'_>) -> LandRun {
    let early = |refusal: LandRefusal| LandRun {
        result: Err(refusal),
        outside_steps: Vec::new(),
    };
    let derived = match fgos_write_scope::canonicalize_all(&command.derived) {
        Ok(derived) => derived,
        Err(e) => return early(refuse("land-request-invalid", format!("derived: {e}"))),
    };
    let lander = Lander {
        derived,
        hooks,
        ..Lander::new(ports)
    };
    set_aside_half_made_registrations(ports);
    // A paths land with nothing to change needs no merge slot. The look made nothing, so it has no closing work.
    if let (None, Some(paths)) = (&command.branch, &command.paths) {
        if let Some(found) = lander.already_on_trunk(command, paths) {
            return LandRun {
                result: Ok(found),
                outside_steps: Vec::new(),
            };
        }
    }
    let result = match (&command.branch, &command.paths) {
        (Some(branch), None) => lander.land_branch(command, branch),
        (None, Some(paths)) => lander.land_paths(command, paths),
        _ => {
            return early(refuse(
                "land-request-invalid",
                "give exactly one of a branch or a set of paths",
            ))
        }
    };
    let result = result.map_err(|refusal| lander.say_state(refusal));
    // The closing step runs after every settled land, delivered or refused: what it frees belongs to
    // earlier lands, so this land's own outcome never depends on it.
    let note = free_retained_candidates(ports, &lander.hold);
    let outside_steps = lander.hold.outside.take();
    let result = result.map(|mut outcome| {
        outcome.retained_note = note;
        outcome.tail_ms = lander.hold.since_release_millis();
        outcome.tail_steps = lander.hold.steps.take();
        outcome.outside_steps = outside_steps.clone();
        outcome.journal_entries = lander.hold.journal_entries.get();
        outcome.load_1m_centi = lander.hold.load_centi.get();
        outcome
    });
    LandRun {
        result,
        outside_steps,
    }
}

/// Take the merge slot of `target` (absent: the trunk), which the main checkout must have checked out, waiting up to
/// `wait_ms`, and run `work` while it is held. The slot is freed when `work` returns. A paths land given the held
/// slot (`land_paths_held`) commits and pushes under it without taking it again, so a client can sync, write its own
/// files and land them as one serialised step.
pub fn with_target_slot<R>(
    ports: &LandPorts<'_>,
    target: Option<&str>,
    wait_ms: u64,
    work: impl FnOnce(&HeldSlot) -> R,
) -> Result<R, LandRefusal> {
    let lander = Lander::new(ports);
    let held = lander
        .take_slot(target, wait_ms)
        .map_err(|refusal| lander.say_state(refusal))?;
    Ok(work(&held))
}

/// A paths land under a slot the caller already holds: sync the target, commit exactly `command.paths` and push.
/// The slot stays held when this returns; a `command.target` other than the held slot's is `land-request-invalid`.
pub fn land_paths_held(
    command: &LandCommand,
    ports: &LandPorts<'_>,
    held: &HeldSlot,
) -> Result<LandOutcome, LandRefusal> {
    let Some(paths) = command.paths.as_ref().filter(|_| command.branch.is_none()) else {
        return Err(refuse(
            "land-request-invalid",
            "a land under a held slot takes a set of paths, never a branch",
        ));
    };
    set_aside_half_made_registrations(ports);
    let lander = Lander::new(ports);
    lander
        .paths_held(command, paths, held)
        .map_err(|refusal| lander.say_state(refusal))
}

/// The first step of a paths land on its own, under a slot the caller holds: fetch the target and fast-forward
/// the main checkout to the remote tip. Nothing is committed or pushed. A local branch with commits the remote
/// lacks is `land-target-ahead`.
pub fn sync_held(ports: &LandPorts<'_>, held: &HeldSlot) -> Result<(), LandRefusal> {
    let lander = Lander::new(ports);
    lander
        .sync_target(held.target(), &|| held.lend(), true)
        .map_err(|refusal| lander.say_state(refusal))
}

/// [`sync_held`] under the target's merge slot, taken for it (on `command.target`, or the trunk).
pub fn catch_up(command: &LandCommand, ports: &LandPorts<'_>) -> Result<(), LandRefusal> {
    with_target_slot(
        ports,
        command.target.as_deref(),
        ports.slot_wait_ms,
        |held| sync_held(ports, held),
    )?
}

/// The keeper's [`catch_up`]: it looks at origin first and takes no merge slot when there is nothing new, that is
/// when origin's tip of the target, the local branch and its tracking ref are the same commit (other doors read the
/// trunk from the tracking ref, so a stale one still needs the fetch). An origin that cannot be read is refused
/// without the slot, so no land waits behind a dead network.
pub fn catch_up_if_behind(command: &LandCommand, ports: &LandPorts<'_>) -> Result<(), LandRefusal> {
    let lander = Lander::new(ports);
    let up_to_date = lander
        .up_to_date_with_origin(command.target.as_deref())
        .map_err(|refusal| lander.say_state(refusal))?;
    if up_to_date {
        return Ok(());
    }
    catch_up(command, ports)
}

/// Delete `branch` through the Git door when its tip is on `target_branch`; otherwise report why it was
/// kept in `outcome.branch_kept`. The land door calls this after every delivered branch land.
pub fn delete_merged_branch(
    ports: &LandPorts<'_>,
    branch: &str,
    target_branch: &str,
    outcome: &mut LandOutcome,
) {
    Lander::new(ports).delete_merged_branch(branch, target_branch, outcome);
}

/// The first thing a land does: a `git worktree add` a dead writer left half made would refuse it at its first look
/// at the registrations. What the door does not set aside the land goes on refusing, so its answer is not read.
fn set_aside_half_made_registrations(ports: &LandPorts<'_>) {
    let _ = ports
        .git
        .set_aside_half_made_registrations(ports.repo, vec![]);
}

/// Frees the finished candidates earlier lands left (this writer's, or a writer proven dead), best-effort. A
/// listing that fails, a lock that is held or a chain kept comes back as the note, never as a refusal.
fn free_retained_candidates(ports: &LandPorts<'_>, clock: &SlotClock) -> Option<String> {
    let dead = |writer: &str| (ports.writer_is_dead)(writer);
    let mut parts = Vec::new();
    let started = Instant::now();
    let freed = ports
        .git
        .free_retained_land_chains(ports.repo, ports.writer, &dead);
    let chains_ms = millis_since(started);
    match freed {
        Err(cause) => {
            clock.push_step("free-retained-chains", chains_ms);
            parts.push(format!("freeing earlier candidates failed: {cause}"));
        }
        Ok(done) => {
            // The journal scan is part of the call just timed: report it apart and the chains by the rest.
            clock.push_step("journal-scan", done.scan.ms);
            clock.push_step(
                "free-retained-chains",
                chains_ms.saturating_sub(done.scan.ms),
            );
            clock.journal_entries.set(done.scan.entries);
            if !done.freed.is_empty() {
                parts.push(format!("freed {}", done.freed.join(", ")));
            }
            if !done.kept.is_empty() {
                let kept: Vec<String> = done
                    .kept
                    .iter()
                    .map(|(id, cause)| format!("{id}: {cause}"))
                    .collect();
                parts.push(format!("kept {}", kept.join("; ")));
            }
        }
    }
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// What one branch attempt ended in.
// Landed(LandOutcome) is the large variant; an Attempt is built once per land attempt, so boxing buys nothing.
#[allow(clippy::large_enum_variant)]
enum Attempt {
    Landed(LandOutcome),
    /// Origin holds the commit but the local target is not known to hold it (the publish failed, the target could
    /// not be read after it, or the caller asked for no publish): delivered, with the branch and its worktree left
    /// in place.
    LandedLocalBehind(LandOutcome),
    /// The remote moved first: the push was rejected and nothing was published.
    RemoteMoved,
    /// Another writer moved the target before this attempt held the merge slot, so nothing was pushed.
    TargetMoved,
}

/// What one land call did, as far as it knows; only `say_state` reads it.
#[derive(Default)]
struct LandFacts {
    /// The ids of the operations this land opened.
    ids: Vec<String>,
    /// The local target branch's full ref, once read.
    dest: Option<String>,
    /// Its tip when first read, before any step of this land could move it.
    start: Option<Oid>,
    /// A step that can move the local target was started.
    may_have_moved: bool,
    made: Made,
    push_reached: bool,
    remote_took: bool,
    /// A push was started and nothing has settled what the remote did with it.
    push_unsettled: bool,
}

/// The candidate or local commit a land made.
#[derive(Default)]
enum Made {
    #[default]
    Nothing,
    /// The prepare ran out of time.
    CandidateUnknown,
    CandidateKept,
    CandidateReleased,
    /// Releasing it failed part way.
    CandidateReleaseUnknown,
    /// The commit call did not answer; `tip` is the target before it.
    CommitUnknown {
        tip: Oid,
    },
    /// Committed, and no undo is known to have succeeded.
    Committed {
        commit: Oid,
        tip: Oid,
    },
    CommitUndone(Oid),
}

struct Lander<'a> {
    ports: &'a LandPorts<'a>,
    facts: RefCell<LandFacts>,
    /// `LandCommand.derived`, canonical.
    derived: Vec<String>,
    /// How long the current branch attempt has held the merge slot.
    hold: SlotClock,
    hooks: LandHooks<'a>,
}

/// Time the merge slot is held: `start` at the instant the prepare took the slot (so the candidate built
/// under it counts), `stop` when that session is dropped. Segments add up, so a re-prepare's gap is not counted.
#[derive(Default)]
struct SlotClock {
    total: Cell<Duration>,
    since: Cell<Option<Instant>>,
    /// Time spent asking for the slot, over every attempt; a reset keeps it.
    waited: Cell<Duration>,
    /// When the slot was last released.
    released: Cell<Option<Instant>>,
    /// The machine's load average at that release, in hundredths.
    load_centi: Cell<Option<u64>>,
    /// The timed steps that ran after the release.
    steps: RefCell<Vec<TailStep>>,
    /// The timed steps that ran before the slot was held, over every attempt.
    outside: RefCell<Vec<TailStep>>,
    /// The attempt number (from 1) the land is on, for its progress calls.
    attempt: Cell<u32>,
    journal_entries: Cell<u64>,
}

fn millis_since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

impl SlotClock {
    fn reset(&self) {
        self.total.set(Duration::ZERO);
        self.since.set(None);
    }

    fn add(&self, held: Duration) {
        self.total.set(self.total.get() + held);
    }

    fn start(&self, taken: Instant) {
        if self.since.get().is_none() {
            self.since.set(Some(taken));
        }
    }

    fn stop(&self) {
        if let Some(since) = self.since.take() {
            self.total.set(self.total.get() + since.elapsed());
        }
        self.released.set(Some(Instant::now()));
    }

    fn push_step(&self, name: &str, ms: u64) {
        self.steps.borrow_mut().push(TailStep {
            name: name.to_owned(),
            ms,
        });
    }

    /// Runs `work` and records how long it took as the step `name`.
    fn step<T>(&self, name: &str, work: impl FnOnce() -> T) -> T {
        let started = Instant::now();
        let done = work();
        self.push_step(name, millis_since(started));
        done
    }

    /// Runs `work` and records how long it took as the step `name` outside the merge slot.
    fn outside_step<T>(&self, name: &str, work: impl FnOnce() -> T) -> T {
        let started = Instant::now();
        let done = work();
        self.outside.borrow_mut().push(TailStep {
            name: name.to_owned(),
            ms: millis_since(started),
        });
        done
    }

    fn wait(&self, asked: Instant, taken: Instant) {
        self.waited
            .set(self.waited.get() + taken.saturating_duration_since(asked));
    }

    fn millis(&self) -> u64 {
        millis(self.total.get())
    }

    fn wait_millis(&self) -> u64 {
        millis(self.waited.get())
    }

    /// Milliseconds since the slot's last release; 0 when it was never taken.
    fn since_release_millis(&self) -> u64 {
        self.released.get().map_or(0, millis_since)
    }
}

fn oid_of(repo: &RepoHandle, text: &str) -> Result<Oid, LandRefusal> {
    Oid::parse(text, repo.object_format())
        .map_err(|e| refuse("land-request-invalid", e.to_string()))
}

fn ref_name(text: &str) -> Result<RefName, LandRefusal> {
    RefName::parse(text).map_err(|e| refuse("land-request-invalid", format!("{text}: {e}")))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn lossy(path: &[u8]) -> String {
    String::from_utf8_lossy(path).into_owned()
}

type Held<'h> = Result<Vec<BorrowedHandle<'h>>, LandRefusal>;

/// What one read of the remote target ref says about a push whose outcome is unknown.
enum Delivery {
    Delivered,
    NotDelivered,
    Undecided,
}

/// A refusal from a push that may have reached the remote: the Git door's code for a transfer with
/// no answer, or the door's own for an unknown receipt.
fn is_unknown_outcome(refusal: &LandRefusal) -> bool {
    matches!(
        refusal.code.as_str(),
        "land-remote-outcome-unknown" | "remote-outcome-unknown"
    )
}

/// A refusal for a push or publish whose result is not settled: it names `fgos git recover`.
fn name_recovery(mut refusal: LandRefusal) -> LandRefusal {
    if !refusal.detail.contains("fgos git recover") {
        refusal.detail = format!(
            "{}; the push or publish may have happened: run `fgos git recover`",
            refusal.detail
        );
    }
    refusal
}

/// The warning of a delivered land whose local target may not hold the commit: what failed, and both repair
/// steps, since recovery closes an open operation without moving a target that was never published.
fn local_behind_warning(commit: &str, what: &str, cause: &LandRefusal) -> String {
    format!(
        "the land is delivered (origin holds {commit}), but {what} ({}: {}); run `fgos git recover` to settle any \
         operation left open; the local branch moves with the next catch-up (`fgos land --catch-up`, the keeper, \
         or the next land)",
        cause.code, cause.detail
    )
}

/// The first parent and the subject line of a raw commit object.
fn commit_parent_and_subject(bytes: &[u8]) -> (Option<String>, String) {
    let text = String::from_utf8_lossy(bytes);
    let (head, body) = text.split_once("\n\n").unwrap_or((&text, ""));
    let parent = head
        .lines()
        .find_map(|l| l.strip_prefix("parent "))
        .map(str::to_owned);
    (parent, body.lines().next().unwrap_or("").trim().to_owned())
}

impl<'a> Lander<'a> {
    fn new(ports: &'a LandPorts<'a>) -> Self {
        Lander {
            ports,
            facts: RefCell::default(),
            derived: Vec::new(),
            hold: SlotClock::default(),
            hooks: LandHooks::default(),
        }
    }
}

impl Lander<'_> {
    fn id(&self) -> String {
        let id = (self.ports.operation_id)();
        self.facts.borrow_mut().ids.push(id.clone());
        id
    }

    /// The one place a `git-timeout` says what this land left behind; each public exit applies it once. Every fact
    /// comes from what this land did and settled, or from one read of the real state; what neither proves is
    /// reported unknown.
    fn say_state(&self, mut refusal: LandRefusal) -> LandRefusal {
        if refusal.code != "git-timeout" {
            return refusal;
        }
        let facts = self.facts.borrow();
        let branch = facts
            .dest
            .as_deref()
            .and_then(|d| d.strip_prefix("refs/heads/"))
            .map_or_else(
                || "the local target branch".to_owned(),
                |name| format!("local `{name}`"),
            );
        // The one read of the local target, made only when a step of this land could have changed it.
        let now = facts
            .dest
            .as_deref()
            .filter(|_| facts.may_have_moved)
            .and_then(|dest| self.resolve(dest).ok().flatten());
        let mut unknown = false;
        let mut unsure = |what: String| {
            unknown = true;
            what
        };
        let moved = match (&facts.start, &now) {
            _ if !facts.may_have_moved => format!("this land did not move {branch}"),
            (Some(start), Some(now)) if start == now => {
                format!("{branch} is still at its starting commit {}", now.as_str())
            }
            (Some(start), Some(now)) => {
                format!("{branch} moved from {} to {}", start.as_str(), now.as_str())
            }
            _ => unsure(format!("whether {branch} moved is unknown")),
        };
        let made = match &facts.made {
            Made::Nothing => "it made no candidate or local commit".to_owned(),
            Made::CandidateUnknown => unsure("whether it made a candidate is unknown".to_owned()),
            Made::CandidateKept => "its candidate was made and is still there".to_owned(),
            Made::CandidateReleased => "its candidate was made and released".to_owned(),
            Made::CandidateReleaseUnknown => {
                unsure("its candidate was made and whether it was released is unknown".to_owned())
            }
            Made::CommitUnknown { tip } if now.as_ref() == Some(tip) => {
                format!("no local commit is on {branch}")
            }
            Made::CommitUnknown { .. } => {
                unsure("whether it made a local commit is unknown".to_owned())
            }
            Made::Committed { commit, .. } if now.as_ref() == Some(commit) => {
                format!("local commit {} is still there", commit.as_str())
            }
            Made::Committed { commit, tip } if now.as_ref() == Some(tip) => {
                format!("local commit {} was made and undone", commit.as_str())
            }
            Made::Committed { commit, .. } => unsure(format!(
                "local commit {} was made and whether it is still there is unknown",
                commit.as_str()
            )),
            Made::CommitUndone(commit) => {
                format!("local commit {} was made and undone", commit.as_str())
            }
        };
        let pending = match self.pending_of(&facts.ids) {
            Some(ids) if ids.is_empty() => "no operation of this land is still pending".to_owned(),
            Some(ids) => format!("operation {} is still pending", ids.join(", ")),
            None => {
                unsure("whether an operation of this land is still pending is unknown".to_owned())
            }
        };
        let mut parts = vec![moved, made, pending];
        if facts.push_reached {
            parts.push(if facts.remote_took {
                "the remote took the push".to_owned()
            } else if facts.push_unsettled {
                unsure("whether the remote took the push is unknown".to_owned())
            } else {
                "the remote did not take the push".to_owned()
            });
        }
        parts.push(if unknown {
            "check what is unknown with `fgos git status`, then run `fgos git recover`".to_owned()
        } else {
            "run `fgos git recover` to settle anything left behind".to_owned()
        });
        refusal.detail = format!(
            "{}. After this timeout: {}.",
            refusal.detail.trim_end_matches('.'),
            parts.join("; ")
        );
        refusal
    }

    /// The pending operations among those `ids` opened (an operation derived from one is named after it), from one
    /// read of the journal; `None` when the read cannot tell.
    fn pending_of(&self, ids: &[String]) -> Option<Vec<String>> {
        if ids.is_empty() {
            return Some(Vec::new());
        }
        let listing = self
            .ports
            .git
            .list_pending(self.ports.repo, wal::WAL_SCAN_BOUND)
            .ok()?;
        let mine: Vec<String> = listing["operations"]
            .as_array()?
            .iter()
            .filter_map(|operation| operation["operationId"].as_str())
            .filter(|found| {
                ids.iter().any(|id| {
                    found
                        .strip_prefix(id.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
                })
            })
            .map(str::to_owned)
            .collect();
        (!mine.is_empty() || listing["complete"].as_bool() == Some(true)).then_some(mine)
    }

    fn made(&self, made: Made) {
        self.facts.borrow_mut().made = made;
    }

    fn may_move_target(&self) {
        self.facts.borrow_mut().may_have_moved = true;
    }

    fn push_starts(&self) {
        let mut facts = self.facts.borrow_mut();
        facts.push_reached = true;
        // An earlier push's answer says nothing about this one.
        facts.remote_took = false;
        facts.push_unsettled = true;
    }

    fn push_settled(&self, took: bool) {
        let mut facts = self.facts.borrow_mut();
        facts.remote_took = took;
        facts.push_unsettled = false;
    }

    /// The machine's load at the instant the slot was released, for reading a slow tail against how busy it was.
    fn note_release_load(&self) {
        if let Some(load) = self.ports.load_1m {
            self.hold
                .load_centi
                .set(load().map(|l| (l * 100.0).round() as u64));
        }
    }

    fn resolve(&self, name: &str) -> Result<Option<Oid>, LandRefusal> {
        match self
            .ports
            .git
            .resolve_ref(self.ports.repo, &ref_name(name)?)
            .map_err(from_git)?
        {
            RefValue::Direct(oid) => Ok(Some(oid)),
            _ => Ok(None),
        }
    }

    /// The local branch name to land into: `target`, else the trunk.
    fn target_branch(&self, target: Option<&str>) -> Result<String, LandRefusal> {
        if let Some(name) = target {
            return Ok(name.strip_prefix("refs/heads/").unwrap_or(name).to_string());
        }
        self.trunk_branch()
    }

    /// The project trunk's branch name, or `land-target-unknown`.
    fn trunk_branch(&self) -> Result<String, LandRefusal> {
        let trunk = self
            .ports
            .git
            .resolve_trunk(self.ports.repo, None)
            .map_err(from_git)?;
        // The main checkout's attached branch can be a side branch: landing into it is the hazard
        // an unknown trunk guards against, so only an explicit or remote-default trunk counts.
        let name = match trunk {
            TrunkFact::Known { trunk, source } if source != TrunkSource::AttachedHead => trunk,
            _ => {
                return Err(refuse(
                    "land-target-unknown",
                    "the project trunk is not known (no remote HEAD); pass a target, or record the remote's default branch once with `git remote set-head origin -a`",
                ))
            }
        };
        let remote_prefix = format!("refs/remotes/{}/", self.ports.remote.name);
        name.as_str()
            .strip_prefix("refs/heads/")
            .or_else(|| name.as_str().strip_prefix(&remote_prefix))
            .map(str::to_string)
            .ok_or_else(|| {
                refuse(
                    "land-target-unknown",
                    format!("trunk {} is not a branch", name.as_str()),
                )
            })
    }

    /// Fetch the target and fast-forward local main to the remote tip. Local main never holds an
    /// unpushed commit: a local tip with commits the remote lacks is `land-target-ahead`. `held`
    /// lends a lock the caller already holds (a paths land's merge slot) to every Git door called here.
    /// A catch-up that settles a dead writer's pending Land chain always does so under the merge
    /// slot: the one lent through `held`, or, when none is lent, the one the settle takes itself
    /// (without waiting). A busy slot returns the original refusal, never a settle. A refusal here is at step `sync`.
    fn sync_target<'h>(
        &self,
        branch: &str,
        held: &dyn Fn() -> Held<'h>,
        may_move: bool,
    ) -> Result<(), LandRefusal> {
        in_step("sync", self.fetch_and_fast_forward(branch, held, may_move))
    }

    fn fetch_and_fast_forward<'h>(
        &self,
        branch: &str,
        held: &dyn Fn() -> Held<'h>,
        may_move: bool,
    ) -> Result<(), LandRefusal> {
        let p = self.ports;
        let tracking = format!("refs/remotes/{}/{}", p.remote.name, branch);
        let dest = format!("refs/heads/{branch}");
        let mapping = RefMapping {
            source: ref_name(&dest)?,
            destination: ref_name(&tracking)?,
        };
        let mut pushed_orphan = false;
        loop {
            let receipt = p
                .git
                .fetch_refs(
                    p.repo,
                    held()?,
                    p.remote,
                    std::slice::from_ref(&mapping),
                    p.writer,
                    &self.id(),
                )
                .map_err(at("fetch"))?;
            match receipt.remote {
                Remote::Acknowledged => {}
                Remote::Unknown => {
                    return Err(refuse(
                        "land-remote-outcome-unknown",
                        "the fetch outcome is unknown",
                    ))
                }
                _ => {
                    return Err(refuse(
                        "land-remote-diverged",
                        format!("the remote refused to move {tracking}"),
                    ))
                }
            }
            let remote_tip = self.resolve(&tracking)?.ok_or_else(|| {
                refuse(
                    "land-remote-diverged",
                    format!("{tracking} is absent after fetch"),
                )
            })?;
            let local_tip = self
                .resolve(&dest)?
                .ok_or_else(|| refuse("land-target-unknown", format!("local {dest} is absent")))?;
            {
                let mut facts = self.facts.borrow_mut();
                facts.dest = Some(dest.clone());
                facts.start.get_or_insert_with(|| local_tip.clone());
            }
            if remote_tip == local_tip {
                return Ok(());
            }
            if p.git
                .ancestry(p.repo, &local_tip, &remote_tip)
                .map_err(from_git)?
            {
                if !may_move {
                    return Err(refuse(
                        "land-target-behind",
                        format!(
                            "local {dest} at {} is behind the remote tip {}, and this land does not move it; land \
                             again once it has caught up",
                            local_tip.as_str(),
                            remote_tip.as_str()
                        ),
                    ));
                }
                self.may_move_target();
                p.git
                    .catch_up_main_checkout_settling(
                        p.repo,
                        held()?,
                        &ref_name(&dest)?,
                        &local_tip,
                        &ref_name(&tracking)?,
                        p.writer,
                        &self.id(),
                        &wal::OsFileSystem,
                        &|writer| (p.writer_is_dead)(writer),
                    )
                    .map_err(at("fast-forward main"))?;
                return Ok(());
            }
            if p.git
                .ancestry(p.repo, &remote_tip, &local_tip)
                .map_err(from_git)?
                && !pushed_orphan
            {
                let ahead = p
                    .git
                    .commits_between(p.repo, &remote_tip, &local_tip)
                    .map_err(from_git)?;
                let ours = p
                    .git
                    .main_checkout_scoped_commits(p.repo, &ahead)
                    .map_err(from_git)?;
                let foreign: Vec<&Oid> = ahead.iter().filter(|c| !ours.contains(c)).collect();
                let holds_slot = held()
                    .map(|h| {
                        h.iter()
                            .any(|handle| handle.as_ref().name() == "merge-slot")
                    })
                    .unwrap_or(false);
                if foreign.is_empty() && holds_slot {
                    if !self.push_local(branch, held()?)? {
                        return Err(refuse(
                            "land-remote-diverged",
                            format!("the remote refused to move {tracking}"),
                        ));
                    }
                    pushed_orphan = true;
                    continue;
                }
                let unpushed: Vec<&str> = if !foreign.is_empty() {
                    foreign.iter().map(|c| c.as_str()).collect()
                } else {
                    ahead.iter().map(|c| c.as_str()).collect()
                };
                return Err(refuse(
                    "land-target-ahead",
                    format!(
                        "local {dest} at {} has commits the remote tip {} lacks ({}); push or reset them first",
                        local_tip.as_str(),
                        remote_tip.as_str(),
                        unpushed.join(", ")
                    ),
                ));
            }
            return Err(refuse(
                "land-target-ahead",
                format!(
                    "local {dest} at {} has commits the remote tip {} lacks; push or reset them first",
                    local_tip.as_str(),
                    remote_tip.as_str()
                ),
            ));
        }
    }

    fn changed_paths(&self, before: &Oid, after: &Oid) -> Result<Vec<String>, LandRefusal> {
        Ok(self
            .changed_entries(before, after)?
            .into_iter()
            .map(|(path, _)| path)
            .collect())
    }

    /// Every path that differs between two commits, with whether the change deletes it. Renames are off, so a
    /// rename is a delete and an add.
    fn changed_entries(
        &self,
        before: &Oid,
        after: &Oid,
    ) -> Result<Vec<(String, bool)>, LandRefusal> {
        let p = self.ports;
        let mut paths = Vec::new();
        let mut cursor: Option<InspectCursor> = None;
        loop {
            let page = p
                .git
                .diff(
                    p.repo,
                    DiffSides::Objects(before, after),
                    &DiffScope::default(),
                    cursor,
                    4096,
                )
                .map_err(from_git)?;
            paths.extend(
                page.entries
                    .iter()
                    .map(|e| (lossy(&e.path), e.change == b'D')),
            );
            if page.complete {
                return Ok(paths);
            }
            cursor = page.next_cursor;
        }
    }

    fn object(&self, id: &Oid) -> Result<Option<(ObjectType, Vec<u8>)>, LandRefusal> {
        let mut read = self
            .ports
            .git
            .read_objects(self.ports.repo, std::slice::from_ref(id), OBJECT_LIMIT)
            .map_err(from_git)?;
        Ok(match read.pop() {
            Some(ReadObject::Present { kind, bytes }) => Some((kind, bytes)),
            _ => None,
        })
    }

    /// The bytes of `path` in `commit`, or `None` when the commit has no such file.
    fn blob_at(&self, commit: &str, path: &str) -> Result<Option<Vec<u8>>, LandRefusal> {
        let repo = self.ports.repo;
        let hash_len = match repo.object_format() {
            fgos_git::ObjectFormat::Sha1 => 20,
            fgos_git::ObjectFormat::Sha256 => 32,
        };
        let bad = |what: &str| {
            refuse(
                "land-object-unreadable",
                format!("{path} at {commit}: {what}"),
            )
        };
        let Some((_, commit_bytes)) = self.object(&oid_of(repo, commit)?)? else {
            return Err(bad("commit missing"));
        };
        let tree_hex = commit_bytes
            .split(|b| *b == b'\n')
            .next()
            .and_then(|l| l.strip_prefix(b"tree "))
            .and_then(|h| std::str::from_utf8(h).ok())
            .ok_or_else(|| bad("commit has no tree"))?
            .to_string();
        let mut current = oid_of(repo, &tree_hex)?;
        let parts: Vec<&str> = path.split('/').collect();
        for (i, part) in parts.iter().enumerate() {
            let Some((_, tree)) = self.object(&current)? else {
                return Ok(None);
            };
            let mut rest = tree.as_slice();
            let mut found: Option<(Vec<u8>, Oid)> = None;
            while !rest.is_empty() {
                let space = rest
                    .iter()
                    .position(|b| *b == b' ')
                    .ok_or_else(|| bad("bad tree"))?;
                let nul = rest
                    .iter()
                    .position(|b| *b == 0)
                    .ok_or_else(|| bad("bad tree"))?;
                if nul < space || rest.len() < nul + 1 + hash_len {
                    return Err(bad("bad tree"));
                }
                let name = &rest[space + 1..nul];
                let id = hex(&rest[nul + 1..nul + 1 + hash_len]);
                if name == part.as_bytes() {
                    found = Some((rest[..space].to_vec(), oid_of(repo, &id)?));
                    break;
                }
                rest = &rest[nul + 1 + hash_len..];
            }
            let Some((mode, id)) = found else {
                return Ok(None);
            };
            if i + 1 == parts.len() {
                if mode == b"40000" {
                    return Ok(None);
                }
                return Ok(self.object(&id)?.map(|(_, bytes)| bytes));
            }
            current = id;
        }
        Ok(None)
    }

    /// Whether `path` matches `globs`, a literal `.fgos/` entry matching its store path: the commit door selects
    /// the named store files with this rule, so what it will commit must leave the baseline's dirt.
    fn matches_any_including_store(
        &self,
        path: &str,
        globs: &[String],
    ) -> Result<bool, LandRefusal> {
        let scope = fgos_write_scope::canonicalize_all(globs)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))?;
        fgos_write_scope::matches_including_store(path.as_bytes(), &scope)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))
    }

    /// Whether `path` is one of the command's generated files.
    fn is_derived(&self, path: &str) -> Result<bool, LandRefusal> {
        fgos_write_scope::matches_including_store(path.as_bytes(), &self.derived)
            .map_err(|e| refuse("land-request-invalid", e.to_string()))
    }

    /// Every path the branch changed since `base` matches the caller's footprint (a tracked `.fgos/` file only
    /// when listed literally), or is a derived file the caller produced.
    fn require_in_footprint(
        &self,
        base: &Oid,
        source: &Oid,
        footprint: &[String],
    ) -> Result<(), LandRefusal> {
        let mut outside = Vec::new();
        for path in self.changed_paths(base, source)? {
            if !self.matches_any_including_store(&path, footprint)? && !self.is_derived(&path)? {
                outside.push(path);
            }
        }
        if outside.is_empty() {
            Ok(())
        } else {
            Err(refuse("land-outside-footprint", outside.join(", ")))
        }
    }

    /// Refuses `land-base-overlap` when commits that entered the target since the branch's base changed a path the
    /// branch also changed (or one beneath or above it), and the target tip holds other bytes there than the branch
    /// tip. A path both sides brought to the same bytes (a squash-landed parent, a stacked branch) and a derived
    /// path do not count. The refusal names the paths and up to `OVERLAP_COMMITS` target commits that touched them.
    fn require_no_base_overlap(
        &self,
        (base, source, target): (&Oid, &Oid, &Oid),
        target_branch: &str,
    ) -> Result<(), LandRefusal> {
        if base == target {
            return Ok(());
        }
        let moved = self.changed_paths(base, target)?;
        if moved.is_empty() {
            return Ok(());
        }
        let mut counted = Vec::new();
        for path in self.changed_paths(base, source)? {
            if !moved.iter().any(|m| fgos_write_scope::overlaps(m, &path)) {
                continue;
            }
            if self.is_derived(&path)? {
                continue;
            }
            if self.blob_at(target.as_str(), &path)? == self.blob_at(source.as_str(), &path)? {
                continue;
            }
            counted.push(path);
        }
        if counted.is_empty() {
            return Ok(());
        }
        let commits = self.commits_touching(base, target, &counted)?;
        Err(refuse(
            "land-base-overlap",
            format!(
                "commits that entered {target_branch} since the branch's base {} changed paths the branch changed, \
                 to other bytes: {}; target commits that touched them: {}; refresh the branch against {target_branch} \
                 and redo verification as the plan's domain doctrine says, then land again",
                base.as_str(),
                counted.join(", "),
                if commits.is_empty() {
                    "none found in the scanned range".to_owned()
                } else {
                    commits.join("; ")
                }
            ),
        ))
    }

    /// Up to `OVERLAP_COMMITS` commits between `base` and `target`, newest first, whose change from their first
    /// parent touches one of `paths`, each as `<sha> <subject>`. At most `OVERLAP_SCAN` commits are read.
    fn commits_touching(
        &self,
        base: &Oid,
        target: &Oid,
        paths: &[String],
    ) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let mut named = Vec::new();
        let commits = p
            .git
            .commits_between(p.repo, base, target)
            .map_err(from_git)?;
        for commit in commits.iter().take(OVERLAP_SCAN) {
            let Some((_, bytes)) = self.object(commit)? else {
                continue;
            };
            let (parent, subject) = commit_parent_and_subject(&bytes);
            let Some(parent) = parent else { continue };
            let parent = oid_of(p.repo, &parent)?;
            let touched = self.changed_paths(&parent, commit)?;
            if touched
                .iter()
                .any(|t| paths.iter().any(|path| fgos_write_scope::overlaps(t, path)))
            {
                named.push(format!("{} {subject}", commit.as_str()));
                if named.len() == OVERLAP_COMMITS {
                    break;
                }
            }
        }
        Ok(named)
    }

    /// The checks that refuse a branch attempt before it builds a candidate: a dirty main-checkout path the branch
    /// writes and does not already hold at the branch's content (the rule the prepare applies, read-only here) and
    /// the machine's capacity hold.
    fn refuse_early(&self, base: &Oid, source: &Oid, dest: &str) -> Result<(), LandRefusal> {
        let p = self.ports;
        if self.main_checks_out(dest)? {
            let paths = self.changed_paths(base, source)?;
            if let Some(path) = p
                .git
                .main_checkout_overlap(p.repo, &paths, None, None, source.as_str())
                .map_err(from_git)?
            {
                return Err(refuse(
                    "main-checkout-dirty-overlap",
                    format!("dirty path {path} is written by the land"),
                ));
            }
        }
        if let Some(hold) = p.capacity.and_then(|capacity| capacity()) {
            return Err(refuse("capacity-held", hold));
        }
        Ok(())
    }

    /// Asks the consent port about a branch land onto the trunk, on the branch's own diff from `base`. A target that
    /// cannot be told from the trunk is asked as the trunk.
    fn trunk_consent(
        &self,
        command: &LandCommand,
        (branch, target_branch): (&str, &str),
        base: &Oid,
        source: &Oid,
    ) -> Result<(), LandRefusal> {
        let Some(consent) = self.ports.consent else {
            return Ok(());
        };
        let onto_trunk = command.target.is_none()
            || self
                .trunk_branch()
                .map_or(true, |trunk| trunk == target_branch);
        if !onto_trunk {
            return Ok(());
        }
        let (deletes, writes): (Vec<_>, Vec<_>) = self
            .changed_entries(base, source)?
            .into_iter()
            .partition(|(_, deleted)| *deleted);
        let patch = self
            .ports
            .git
            .patch_id(self.ports.repo, base, source)
            .map_err(from_git)?;
        let paths =
            |entries: Vec<(String, bool)>| entries.into_iter().map(|(path, _)| path).collect();
        let change = TrunkChange {
            branch: branch
                .strip_prefix("refs/heads/")
                .unwrap_or(branch)
                .to_owned(),
            writes: paths(writes),
            deletes: paths(deletes),
            changed_lines: patch.changed_lines,
            digest: patch.patch_id.unwrap_or_else(|| "empty".to_owned()),
        };
        consent(&change).map_err(|refusal| refuse(&refusal.code, refusal.detail))
    }

    /// Whether the main checkout (the first worktree Git lists) has `dest` checked out, so a land onto `dest` writes
    /// the main checkout's files.
    fn main_checks_out(&self, dest: &str) -> Result<bool, LandRefusal> {
        let p = self.ports;
        let page = p.git.list_worktrees(p.repo, None, 1).map_err(from_git)?;
        Ok(page
            .entries
            .first()
            .is_some_and(|main| main.branch.as_ref().map(|b| b.as_str()) == Some(dest)))
    }

    /// Tell the caller's progress callback which step the land reached.
    fn progress(&self, phase: &str) {
        if let Some(progress) = self.hooks.progress {
            progress(phase, self.hold.attempt.get());
        }
    }

    /// The land's clock: the injected one, else the system's.
    fn now(&self) -> Instant {
        self.hooks.now.map_or_else(Instant::now, |now| now())
    }

    fn land_branch(&self, command: &LandCommand, branch: &str) -> Result<LandOutcome, LandRefusal> {
        let target = self.target_branch(command.target.as_deref())?;
        let mut retries = 0;
        let mut rereads = 0;
        let first = self.now();
        let mut attempt_ms: Vec<u64> = Vec::new();
        loop {
            let began = self.now();
            self.hold
                .attempt
                .set(u32::try_from(attempt_ms.len() + 1).unwrap_or(u32::MAX));
            let attempt = self.branch_attempt(command, branch, &target, retries + rereads)?;
            let ended = self.now();
            attempt_ms.push(millis(ended.saturating_duration_since(began)));
            // A land that keeps losing races stops at the first retry decision past its budget.
            if !matches!(attempt, Attempt::Landed(_) | Attempt::LandedLocalBehind(_))
                && ended.saturating_duration_since(first) > RETRY_BUDGET
            {
                return Err(refuse(
                    "land-retries-exhausted",
                    format!(
                        "the land lost the race on {} attempts over its retry budget of {} minutes \
                         (attempt milliseconds: {})",
                        attempt_ms.len(),
                        RETRY_BUDGET.as_secs() / 60,
                        attempt_ms
                            .iter()
                            .map(u64::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ));
            }
            match attempt {
                Attempt::Landed(mut outcome) => {
                    self.hold.step("delete-branch", || {
                        self.delete_merged_branch(branch, &target, &mut outcome)
                    });
                    return Ok(outcome);
                }
                Attempt::LandedLocalBehind(mut outcome) => {
                    let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
                    outcome.branch_kept = Some(format!(
                        "{short} kept: the local {target} is not known to hold the commit yet"
                    ));
                    return Ok(outcome);
                }
                // Another writer moving the target before this attempt held the slot costs nothing: the land reads
                // the target again without spending a retry, a bounded number of times.
                Attempt::TargetMoved => {
                    rereads += 1;
                    if rereads > MAX_REREADS {
                        return Err(refuse(
                            "land-retries-exhausted",
                            format!(
                                "the target moved under {rereads} attempts to take the merge slot"
                            ),
                        ));
                    }
                }
                Attempt::RemoteMoved if retries >= MAX_RETRIES => {
                    return Err(refuse(
                        "land-retries-exhausted",
                        format!("the remote moved on every one of {} attempts", retries + 1),
                    ))
                }
                Attempt::RemoteMoved => retries += 1,
            }
        }
    }

    /// After a branch land, delete the landed branch through the Git door when its tip is on the target;
    /// report it instead when it carries commits the target lacks or the door refuses. The deleted tip
    /// is recorded in `outcome.branch_deleted`. Never fails the land, which is already delivered.
    fn delete_merged_branch(&self, branch: &str, target_branch: &str, outcome: &mut LandOutcome) {
        let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
        if short == target_branch {
            return;
        }
        let decided = (|| -> Result<Option<(RefName, Oid)>, LandRefusal> {
            let name = ref_name(&format!("refs/heads/{short}"))?;
            let Some(tip) = self.resolve(name.as_str())? else {
                return Ok(None);
            };
            let Some(target) = self.resolve(&format!("refs/heads/{target_branch}"))? else {
                return Ok(None);
            };
            // Merged means the branch tip is the merge base of the two: every commit is on the target.
            if self.merge_base(&target, &tip)? == tip {
                Ok(Some((name, tip)))
            } else {
                Err(refuse(
                    "land-branch-unmerged",
                    "it is not an ancestor of the target (a squash land keeps its branch)",
                ))
            }
        })();
        let (name, tip) = match decided {
            Ok(Some(found)) => found,
            Ok(None) => return,
            Err(refusal) => {
                outcome.branch_kept = Some(format!("{short} kept: {}", refusal.detail));
                return;
            }
        };
        let id = self.id();
        match self.ports.git.delete_ref(
            self.ports.repo,
            vec![],
            &name,
            &tip,
            self.ports.writer,
            &id,
        ) {
            Ok(_) => outcome.branch_deleted = Some(format!("{short} at {}", tip.as_str())),
            Err(e) => outcome.branch_kept = Some(format!("{short} kept: {}", from_git(e).detail)),
        }
    }

    /// Take the merge slot and build the candidate under it.
    fn prepare(
        &self,
        command: &LandCommand,
        source: &Oid,
        target: &Oid,
        dest: &str,
    ) -> Result<(fgos_git::LandSession, String), LandRefusal> {
        let id = self.id();
        let request = branch_request(command, source, target, dest);
        self.progress("slot-wait");
        let asked = Instant::now();
        let session = self
            .ports
            .git
            .prepare_land(
                self.ports.repo,
                vec![],
                &request,
                self.ports.writer,
                &id,
                &wal::OsFileSystem,
                self.ports.slot_wait_ms,
            )
            .map_err(|e| {
                // A prepare that took the slot and then lost the race held it, if briefly: count that hold.
                if let Some(ms) = e
                    .detail
                    .as_deref()
                    .and_then(|d| d.get("slotHeldMs"))
                    .and_then(|m| m.as_u64())
                {
                    self.hold.add(Duration::from_millis(ms));
                }
                if e.cause == "git-timeout" {
                    self.made(Made::CandidateUnknown);
                }
                at("prepare")(e)
            });
        let session = in_step("prepare", session)?;
        self.made(Made::CandidateKept);
        let taken = session.slot_taken().unwrap_or_else(Instant::now);
        self.hold.wait(asked, taken);
        self.hold.outside.borrow_mut().push(TailStep {
            name: "slot-wait".to_owned(),
            ms: millis(taken.saturating_duration_since(asked)),
        });
        self.hold.start(taken);
        self.progress("slot-held");
        Ok((session, id))
    }

    /// Release the candidate worktree of a land that published. The land is delivered whatever this
    /// returns: a cleanup that is deferred (a lock held, a checkout still reconciling) stays for
    /// `fgos git recover`, which frees finished chains, so it never fails the land.
    fn release_delivered(&self, session: fgos_git::LandSession, id: &str) {
        drop(session);
        self.hold.stop();
        self.note_release_load();
        self.made(Made::CandidateReleased);
        let _ = self.hold.step("release-candidate", || {
            self.ports.git.acknowledge_land(
                self.ports.repo,
                self.ports.writer,
                id,
                "supervision-land-delivered",
                &wal::OsFileSystem,
            )
        });
    }

    /// Drop a session that published nothing, settle its chain and release its candidate worktree
    /// and pins, so an abandoned attempt leaves no pending operation and keeps no target ref busy.
    fn abandon(&self, session: fgos_git::LandSession, id: &str) -> Result<(), LandRefusal> {
        drop(session);
        self.hold.stop();
        let (git, repo, writer) = (self.ports.git, self.ports.repo, self.ports.writer);
        let wait = fgos_holder_lock::BUSY_CEILING_MS;
        self.made(Made::CandidateReleaseUnknown);
        git.recover_land_within(repo, vec![], writer, id, wait)
            .map_err(at("settle abandoned attempt"))?;
        let deferred = git
            .acknowledge_land_within(
                repo,
                writer,
                id,
                "supervision-land-abandoned",
                &wal::OsFileSystem,
                wait,
            )
            .map_err(at("release abandoned attempt"))?;
        if deferred.is_empty() {
            self.made(Made::CandidateReleased);
            Ok(())
        } else {
            self.made(Made::CandidateKept);
            Err(refuse(
                "land-recovery-required",
                format!(
                    "abandoned attempt {id} kept its candidate: {}; run `fgos git recover`",
                    deferred.join("; ")
                ),
            ))
        }
    }

    /// One branch attempt: sync, resolve, footprint, early refusals, consent, clean merge, base overlap, then under
    /// the merge slot prepare, push and publish. `races` is the count of races lost before it.
    fn branch_attempt(
        &self,
        command: &LandCommand,
        branch: &str,
        target_branch: &str,
        races: u32,
    ) -> Result<Attempt, LandRefusal> {
        let p = self.ports;
        self.hold.reset();
        let dest = format!("refs/heads/{target_branch}");
        // No merge slot is held yet, so none is lent: a dead writer's chain this catch-up settles
        // runs under the slot the settle takes itself, and a busy slot keeps the original refusal.
        self.progress("sync");
        self.hold.outside_step("sync", || {
            self.sync_target(target_branch, &|| Ok(vec![]), !command.leave_local_behind)
        })?;
        let source = self
            .resolve(&format!(
                "refs/heads/{}",
                branch.strip_prefix("refs/heads/").unwrap_or(branch)
            ))?
            .ok_or_else(|| {
                refuse(
                    "land-branch-unknown",
                    format!("{branch} is not a local branch"),
                )
            })?;
        let target = self
            .resolve(&dest)?
            .ok_or_else(|| refuse("land-target-unknown", format!("{dest} is absent")))?;
        let base = self.merge_base(&target, &source)?;
        // The footprint judges what the branch itself carries (merge base to source).
        if let Some(footprint) = &command.footprint {
            self.require_in_footprint(&base, &source, footprint)?;
        }
        self.refuse_early(&base, &source, &dest)?;
        // Before consent: nobody is asked to approve a land that will be refused. A retry asks nothing again.
        if races == 0 {
            self.require_siblings_landed(branch, target_branch, &source, &target)?;
        }
        self.trunk_consent(command, (branch, target_branch), &base, &source)?;
        let merged = p
            .git
            .merge_tree(p.repo, &target, &source)
            .map_err(from_git)?;
        if !merged.conflicted_paths.is_empty() {
            let conflicted: Vec<String> =
                merged.conflicted_paths.iter().map(|b| lossy(b)).collect();
            let mut derived = Vec::new();
            for path in &conflicted {
                if self.is_derived(path)? {
                    derived.push(path.as_str());
                }
            }
            let mut detail = conflicted.join(", ");
            if !derived.is_empty() {
                detail = format!(
                    "{detail}; {} derived: refresh the branch against the target and produce these files again as the plan's \
                     domain doctrine says, then land again",
                    derived.join(", ")
                );
            }
            return Err(refuse("land-conflict-aborted", detail));
        }
        // On the tip this attempt read; a tip that moves before the slot is taken refuses the prepare
        // (`land-target-changed`) and the next attempt checks again.
        self.require_no_base_overlap((&base, &source, &target), target_branch)?;
        let prepared = match self.prepare(command, &source, &target, &dest) {
            Ok(prepared) => prepared,
            // Another land took the slot first and moved the target: start over from a fresh fetch.
            Err(refusal) if refusal.code == "land-target-changed" => {
                return Ok(Attempt::TargetMoved)
            }
            Err(refusal) => return Err(refusal),
        };
        let mut live = Some(prepared);
        let attempt = self.drive(
            (&target, &dest, target_branch),
            &mut live,
            races,
            command.leave_local_behind,
        );
        if let Some((session, id)) = live.take() {
            // Nothing may stay pending after a refusal or a lost race: the door settles its own
            // operation. A crash never reaches here, and `fgos git recover` owns that case.
            if let Err(e) = self.abandon(session, &id) {
                return match attempt {
                    Err(mut refusal) => {
                        refusal.cleanup_note = Some(format!("settling it failed: {}", e.detail));
                        Err(refusal)
                    }
                    Ok(_) => Err(e),
                };
            }
        }
        attempt
    }

    /// Refuses `land-sibling-unlanded` while a sibling of `branch` on the remote, or the remote's copy of `branch`,
    /// holds a non-merge commit that is on neither `target` nor `source`, by identity or by equal patch.
    fn require_siblings_landed(
        &self,
        branch: &str,
        target_branch: &str,
        source: &Oid,
        target: &Oid,
    ) -> Result<(), LandRefusal> {
        let p = self.ports;
        let Some(sibling) = p.sibling else {
            return Ok(());
        };
        let own = branch.strip_prefix("refs/heads/").unwrap_or(branch);
        let listed = p
            .git
            .list_remote_branches(p.repo, vec![], p.remote)
            .map_err(at("list branches"))?;
        let mut own_tip = None;
        let mut others: Vec<(String, RefMapping)> = Vec::new();
        for found in listed {
            let Some(name) = found.name.as_str().strip_prefix("refs/heads/") else {
                continue;
            };
            let name = name.to_owned();
            if name == target_branch {
                continue;
            }
            if name == own {
                own_tip = Some(found.oid);
            } else if sibling(&name) {
                let tracking = format!("refs/remotes/{}/{name}", p.remote.name);
                let mapping = RefMapping {
                    destination: ref_name(&tracking)?,
                    source: found.name,
                };
                others.push((name, mapping));
            }
        }
        // The landing branch's own name is never fetched: its tracking ref is the lease of the next push of the
        // branch, and moving it would let that push overwrite another writer's commits.
        let mappings: Vec<RefMapping> = others.iter().map(|(_, m)| m.clone()).collect();
        for chunk in mappings.chunks(MAX_FETCHED) {
            let receipt = p
                .git
                .fetch_refs(p.repo, vec![], p.remote, chunk, p.writer, &self.id())
                .map_err(at("fetch siblings"))?;
            match receipt.remote {
                Remote::Acknowledged => {}
                Remote::Unknown => {
                    return Err(refuse(
                        "land-remote-outcome-unknown",
                        "the fetch outcome is unknown",
                    ))
                }
                _ => {
                    return Err(refuse(
                        "land-remote-diverged",
                        "the remote refused to move the tracking refs of the sibling branches",
                    ))
                }
            }
        }
        // How many commits of `tip` are on neither side; each commit is judged by itself.
        let missing = |tip: &Oid| -> Result<usize, LandRefusal> {
            let unmatched = |upstream: &Oid| {
                p.git
                    .unmatched_commits(p.repo, upstream, tip)
                    .map_err(from_git)
            };
            let off_target = unmatched(target)?;
            if off_target.is_empty() {
                return Ok(0);
            }
            let off_source = unmatched(source)?;
            Ok(off_target.iter().filter(|c| off_source.contains(c)).count())
        };
        let named =
            |name: &str, tip: &Oid, count: &str| format!("`{name}` at {} ({count})", tip.as_str());
        let mut left: Vec<String> = Vec::new();
        for (name, mapping) in &others {
            let tracking = mapping.destination.as_str();
            let tip = self.resolve(tracking)?.ok_or_else(|| {
                refuse(
                    "land-remote-diverged",
                    format!("{tracking} is absent after fetch"),
                )
            })?;
            let count = missing(&tip)?;
            if count > 0 {
                left.push(named(name, &tip, &format!("{count} missing")));
            }
        }
        let mut own_left = false;
        if let Some(tip) = own_tip {
            let count = if matches!(self.object(&tip)?, Some((ObjectType::Commit, _))) {
                Some(missing(&tip)?)
                    .filter(|n| *n > 0)
                    .map(|n| format!("{n} missing"))
            } else {
                Some("count unknown: this checkout does not hold that commit".to_owned())
            };
            if let Some(count) = count {
                own_left = true;
                left.push(named(own, &tip, &count));
            }
        }
        if left.is_empty() {
            return Ok(());
        }
        let mut detail = format!(
            "`{}` holds commits that are on neither {target_branch} nor {own}: {}. Nothing was merged. Refresh \
             {own} against {target_branch}, merge the named branch into it (keep the content of {own} where the \
             other work is superseded), verify, land again",
            p.remote.name,
            left.join(", ")
        );
        if own_left {
            detail.push_str(&format!(
                ". For {own} itself: push it if the remote tip is an older one of its own, else fetch and take the \
                 other writer's commits in"
            ));
        }
        Err(refuse("land-sibling-unlanded", detail))
    }

    /// Leave the session unsettled: the remote or main may already have moved, so only
    /// `fgos git recover` may decide what happened.
    fn unsettled(
        &self,
        live: &mut Option<(fgos_git::LandSession, String)>,
        mut refusal: LandRefusal,
    ) -> LandRefusal {
        live.take();
        self.hold.stop();
        // After a push or publish was tried the answer is recovery, never busy: a retry would only
        // meet the pending operation again.
        refusal.retryable = false;
        name_recovery(refusal)
    }

    /// Everything after prepare: push, then publish unless `leave_local_behind`. `live` holds the session until it
    /// is published or released; whatever is still in it when this returns is settled by the caller.
    fn drive(
        &self,
        (target, dest, target_branch): (&Oid, &str, &str),
        live: &mut Option<(fgos_git::LandSession, String)>,
        races: u32,
        leave_local_behind: bool,
    ) -> Result<Attempt, LandRefusal> {
        let p = self.ports;
        let no_candidate = || {
            refuse(
                "land-recovery-required",
                "no candidate; run `fgos git recover`",
            )
        };
        let (session, session_id) = live.as_ref().ok_or_else(no_candidate)?;
        let candidate = session.candidate().ok_or_else(no_candidate)?.clone();
        let candidate_oid = oid_of(p.repo, &candidate.candidate)?;
        let changed = self.changed_paths(target, &candidate_oid)?;
        let mut push_record_warning: Option<String> = None;
        self.progress("pushing");
        // Once the push was attempted, only a clean rejection proves nothing was published; any
        // other outcome leaves the session unsettled for `fgos git recover`.
        match in_step("push", self.push_candidate(session, target_branch)) {
            Ok(true) => {}
            Ok(false) => return Ok(Attempt::RemoteMoved),
            Err(refusal) if is_unknown_outcome(&refusal) => {
                // The push may or may not have landed: one read of the remote target ref decides.
                // Never a second push; a read that cannot decide keeps the recovery refusal.
                let push_id = format!("{session_id}-push");
                match self.read_delivery(vec![], target_branch, &candidate_oid, target) {
                    // The remote already holds the candidate: a push record that will not close
                    // (a concurrent recover holds its lock) must not stop the local publish.
                    Delivery::Delivered => {
                        push_record_warning = self
                            .close_push(&push_id, vec![])
                            .err()
                            .map(|e| open_push_warning(&push_id, &e.detail));
                    }
                    Delivery::NotDelivered => {
                        self.close_push(&push_id, vec![])?;
                        let (session, id) = live.take().ok_or_else(no_candidate)?;
                        self.abandon(session, &id)?;
                        return Err(LandRefusal {
                            retryable: true,
                            ..refusal
                        });
                    }
                    Delivery::Undecided => return Err(self.unsettled(live, refusal)),
                }
            }
            Err(refusal) => return Err(self.unsettled(live, refusal)),
        }
        if leave_local_behind {
            // Nothing is published, so no target attempt exists: a process that dies here leaves a chain any
            // later land may settle.
            let (session, id) = live.take().ok_or_else(no_candidate)?;
            let released = self.abandon(session, &id);
            self.note_release_load();
            let mut outcome = outcome(&candidate.candidate, changed, races);
            outcome.push_record_warning = push_record_warning;
            // Origin holds the commit, so a release that fails never turns the land into a refusal.
            outcome.checkout_warning = released.err().map(|e| {
                format!(
                    "the land is delivered, but its candidate was not released ({}: {})",
                    e.code, e.detail
                )
            });
            outcome.slot_wait_ms = self.hold.wait_millis();
            outcome.slot_held_ms = self.hold.millis();
            self.progress("tail");
            return Ok(Attempt::LandedLocalBehind(outcome));
        }
        // The evidence is the candidate alone: land verifies nothing, so no gate run is part of it.
        let digest = Sha256::digest(candidate.candidate.as_bytes());
        let evidence = LandEvidence {
            source: candidate.source.clone(),
            target: candidate.target.clone(),
            candidate: candidate.candidate.clone(),
            tree_digest: candidate.tree_digest.clone(),
            evidence_digest: hex(&digest),
        };
        let (session, _) = live.as_mut().ok_or_else(no_candidate)?;
        self.may_move_target();
        let published =
            p.git
                .publish_land(p.repo, session, &evidence, &wal::OsFileSystem, p.wait_ms);
        let receipt = match published {
            Ok(receipt) => receipt,
            // Origin holds the commit, so the land is delivered whatever stopped the local publish. The session
            // stays unsettled for `fgos git recover`.
            Err(e) => {
                live.take();
                self.hold.stop();
                self.note_release_load();
                let mut outcome = outcome(&candidate.candidate, changed, races);
                outcome.push_record_warning = push_record_warning;
                outcome.checkout_warning = Some(local_behind_warning(
                    &candidate.candidate,
                    &format!("publishing it to the local {target_branch} failed"),
                    &from_git(e),
                ));
                outcome.slot_wait_ms = self.hold.wait_millis();
                outcome.slot_held_ms = self.hold.millis();
                self.progress("tail");
                return Ok(Attempt::LandedLocalBehind(outcome));
            }
        };
        let checkout_warning = match receipt.checkout {
            Checkout::RecoveryRequired => Some(format!(
                "the land is delivered, but the main checkout did not end equal to {}: its index and \
                 files may still hold the landed paths staged or stale ({}); run `fgos git recover` to repair it",
                candidate.candidate,
                changed.join(", ")
            )),
            // A pending receipt says only that unrelated dirt or a store collision held the checkout
            // back: the real state decides whether a landed path was left behind.
            Checkout::Pending => match self.stale_landed_paths(&changed) {
                Ok(stale) => (!stale.is_empty()).then(|| {
                    format!(
                        "the land is delivered, but the main checkout still holds landed paths staged or stale \
                         against {}: {}; run `fgos git recover` to repair it",
                        candidate.candidate,
                        stale.join(", ")
                    )
                }),
                // The land is already delivered: a failed read never turns it into an error.
                Err(e) => Some(format!(
                    "the land is delivered, but the checkout state of the landed paths could not be read ({}: {}); \
                     run `fgos git recover` to repair the checkout if they are stale",
                    e.code, e.detail
                )),
            },
            Checkout::Reconciled | Checkout::NotApplicable => None,
        };
        // The land is delivered: a failed read of the local target is a warning, never a refusal.
        let read = self.resolve(dest).and_then(|main| {
            main.ok_or_else(|| {
                refuse(
                    "land-target-unknown",
                    format!("{dest} is absent after publish"),
                )
            })
        });
        let unread_target = read.is_err();
        let (main, checkout_warning) = match read {
            Ok(main) => (main.as_str().to_owned(), checkout_warning),
            Err(cause) => {
                let unread = local_behind_warning(
                    &candidate.candidate,
                    &format!("the local {target_branch} could not be read after the publish"),
                    &cause,
                );
                let warning = match checkout_warning {
                    Some(earlier) => format!("{earlier}; {unread}"),
                    None => unread,
                };
                (candidate.candidate.clone(), Some(warning))
            }
        };
        let mut outcome = outcome(&main, changed, races);
        outcome.push_record_warning = push_record_warning;
        outcome.checkout_warning = checkout_warning;
        outcome.slot_wait_ms = self.hold.wait_millis();
        if let Some((session, id)) = live.take() {
            self.release_delivered(session, &id);
        }
        self.progress("tail");
        outcome.slot_held_ms = self.hold.millis();
        Ok(if unread_target {
            Attempt::LandedLocalBehind(outcome)
        } else {
            Attempt::Landed(outcome)
        })
    }

    /// The landed paths whose index entry or working-tree file differs from the landed HEAD, read from the
    /// main checkout's real state. Unrelated dirty paths are not named.
    fn stale_landed_paths(&self, landed: &[String]) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let landed: BTreeSet<&str> = landed.iter().map(String::as_str).collect();
        let mut stale = BTreeSet::new();
        let mut cursor = None;
        loop {
            let page = p
                .git
                .status(
                    p.repo,
                    Untracked::None,
                    Submodules::Configured,
                    Ignored::Excluded,
                    cursor,
                    4096,
                )
                .map_err(from_git)?;
            for entry in page.entries {
                let path = lossy(&entry.path);
                if landed.contains(path.as_str()) {
                    stale.insert(path);
                }
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        Ok(stale.into_iter().collect())
    }

    fn merge_base(&self, target: &Oid, source: &Oid) -> Result<Oid, LandRefusal> {
        let facts = self
            .ports
            .git
            .compare_commits(self.ports.repo, target, source)
            .map_err(from_git)?;
        let base = facts
            .get("mergeBase")
            .and_then(|b| b.as_str())
            .ok_or_else(|| {
                refuse(
                    "land-branch-unknown",
                    "the branch shares no history with the target",
                )
            })?;
        oid_of(self.ports.repo, base)
    }

    /// Read the remote target ref once, after a push whose outcome is unknown. The remote holds the
    /// candidate when its tip is the candidate or descends from it, checked by object id; it does not
    /// when the tip is the base the push started from, or a commit this repository knows that does
    /// not contain the candidate. Anything else (the read failed, the ref is absent, the tip is
    /// unknown here) is undecided, and the caller keeps the recovery refusal.
    fn read_delivery(
        &self,
        held: Vec<BorrowedHandle<'_>>,
        target_branch: &str,
        candidate: &Oid,
        base: &Oid,
    ) -> Delivery {
        let p = self.ports;
        let Ok(name) = ref_name(&format!("refs/heads/{target_branch}")) else {
            return Delivery::Undecided;
        };
        let Ok(advertised) =
            p.git
                .inspect_remote(p.repo, held, p.remote, std::slice::from_ref(&name))
        else {
            return Delivery::Undecided;
        };
        let Some(tip) = advertised.iter().find(|r| r.name == name).map(|r| &r.oid) else {
            return Delivery::Undecided;
        };
        if tip == candidate {
            self.push_settled(true);
            return Delivery::Delivered;
        }
        if tip == base {
            self.push_settled(false);
            return Delivery::NotDelivered;
        }
        let merge_base = p
            .git
            .compare_commits(p.repo, candidate, tip)
            .ok()
            .and_then(|facts| facts.get("mergeBase")?.as_str().map(str::to_owned));
        match merge_base {
            Some(base) if base == candidate.as_str() => {
                self.push_settled(true);
                Delivery::Delivered
            }
            Some(_) => {
                self.push_settled(false);
                Delivery::NotDelivered
            }
            None => Delivery::Undecided,
        }
    }

    /// Close the transfer record of a push whose answer was lost, once the remote read has settled
    /// what it did. The Git door records the unknown outcome from local state only; it sends nothing.
    fn close_push(&self, push_id: &str, held: Vec<BorrowedHandle<'_>>) -> Result<(), LandRefusal> {
        let p = self.ports;
        p.git
            .recover_transfer(p.repo, held, p.writer, push_id)
            .map(|_| ())
            .map_err(at("settle push record"))
    }

    /// Push the session's candidate to the remote target branch from inside the live session;
    /// `false` when the remote moved.
    fn push_candidate(
        &self,
        session: &fgos_git::LandSession,
        target_branch: &str,
    ) -> Result<bool, LandRefusal> {
        let p = self.ports;
        self.push_starts();
        let receipt = p
            .git
            .push_land_candidate(
                p.repo,
                session,
                p.remote,
                &ref_name(&format!("refs/heads/{target_branch}"))?,
                p.writer,
                &wal::OsFileSystem,
            )
            .map_err(at("push"))?;
        match receipt.remote {
            Remote::Acknowledged => {
                self.push_settled(true);
                Ok(true)
            }
            Remote::Rejected => {
                self.push_settled(false);
                Ok(false)
            }
            _ => Err(refuse(
                "land-remote-outcome-unknown",
                "the push outcome is unknown",
            )),
        }
    }

    /// Take the merge slot of `target` (absent: the trunk), which the main checkout must have checked out.
    fn take_slot(&self, target: Option<&str>, wait_ms: u64) -> Result<HeldSlot, LandRefusal> {
        let p = self.ports;
        let target = self.checked_out_target(target)?;
        let asked = Instant::now();
        let slot = p
            .git
            .acquire_merge_slot(p.repo, &ref_name(&format!("refs/heads/{target}"))?, wait_ms)
            .map_err(at("merge slot"))?;
        let taken = Instant::now();
        Ok(HeldSlot {
            target,
            slot,
            taken,
            waited: taken.saturating_duration_since(asked),
        })
    }

    /// A paths land on its own: the target's merge slot, the one a branch Land holds, serialises it with every Land
    /// of the same target from the sync through the push.
    fn land_paths(
        &self,
        command: &LandCommand,
        paths: &[String],
    ) -> Result<LandOutcome, LandRefusal> {
        let held = self.take_slot(command.target.as_deref(), self.ports.slot_wait_ms)?;
        let outcome = self.paths_held(command, paths, &held)?;
        // Only here is "nothing to commit" judged against a mistyped path: a client holding the slot itself may
        // name a file it has just removed.
        if outcome.nothing_to_land {
            let unmatched = in_step("commit", self.unmatched_entries(paths))?;
            if !unmatched.is_empty() {
                let detail = format!(
                    "nothing to commit, and no tracked file matches: {}",
                    unmatched.join(", ")
                );
                return in_step("commit", Err(refuse("land-paths-empty", detail)));
            }
        }
        Ok(outcome)
    }

    /// The named entries that match no tracked file, as the caller spelled them.
    fn unmatched_entries(&self, paths: &[String]) -> Result<Vec<String>, LandRefusal> {
        let p = self.ports;
        let tracked = p.git.all_tracked_paths(p.repo).map_err(from_git)?;
        let invalid =
            |e: fgos_write_scope::ScopeError| refuse("land-request-invalid", e.to_string());
        let mut unmatched = Vec::new();
        for entry in paths {
            let scope =
                fgos_write_scope::canonicalize_all(std::slice::from_ref(entry)).map_err(invalid)?;
            let mut found = false;
            for path in &tracked {
                if fgos_write_scope::matches_including_store(path, &scope).map_err(invalid)? {
                    found = true;
                    break;
                }
            }
            if !found {
                unmatched.push(entry.clone());
            }
        }
        Ok(unmatched)
    }

    /// The look a paths land takes before the merge slot: `Some` only when the local target is what origin holds,
    /// no named path is dirty, every entry matches a tracked file and the target did not move meanwhile. It only
    /// answers the no-op: any failed or disagreeing read is `None`, and the slot path judges the land. An entry
    /// under `.fgos/` is never looked at, because the overlap read skips untracked files there while the commit
    /// takes them.
    fn already_on_trunk(&self, command: &LandCommand, paths: &[String]) -> Option<LandOutcome> {
        let p = self.ports;
        let scope = fgos_write_scope::canonicalize_all(paths).ok()?;
        let in_store = |entry: &String| entry == ".fgos" || entry.starts_with(".fgos/");
        if scope.is_empty() || scope.iter().any(in_store) {
            return None;
        }
        let branch = self.checked_out_target(command.target.as_deref()).ok()?;
        let dest = format!("refs/heads/{branch}");
        let tip = self.resolve(&dest).ok()??;
        let dirty = p
            .git
            .main_checkout_overlap(p.repo, &[], Some(&scope), None, tip.as_str())
            .ok()?;
        if dirty.is_some() || !self.unmatched_entries(paths).ok()?.is_empty() {
            return None;
        }
        // A paths land can leave the tracking ref behind what it pushed, so a difference asks origin itself.
        let tracking = format!("refs/remotes/{}/{branch}", p.remote.name);
        if self.resolve(&tracking).ok()?.as_ref() != Some(&tip)
            && self.origin_tip(&ref_name(&dest).ok()?).ok()?.as_ref() != Some(&tip)
        {
            return None;
        }
        (self.resolve(&dest).ok()?.as_ref() == Some(&tip)).then(|| nothing_to_land(tip.as_str(), 0))
    }

    /// Origin's tip of `name`, read under no lock; `None` when origin does not advertise it.
    fn origin_tip(&self, name: &RefName) -> Result<Option<Oid>, LandRefusal> {
        let p = self.ports;
        let advertised = in_step(
            "sync",
            p.git
                .inspect_remote(p.repo, vec![], p.remote, std::slice::from_ref(name))
                .map_err(at("read origin")),
        )?;
        Ok(advertised
            .into_iter()
            .find(|r| &r.name == name)
            .map(|r| r.oid))
    }

    /// A paths land under `held`: sync, commit exactly `paths`, push; a lost race undoes the commit and starts over.
    fn paths_held(
        &self,
        command: &LandCommand,
        paths: &[String],
        held: &HeldSlot,
    ) -> Result<LandOutcome, LandRefusal> {
        if paths.is_empty() {
            return Err(refuse("land-paths-empty", "no paths named"));
        }
        let target = held.target();
        if let Some(named) = &command.target {
            if named.strip_prefix("refs/heads/").unwrap_or(named) != target {
                return Err(refuse(
                    "land-request-invalid",
                    format!("the land names target {named}, but the held merge slot is {target}'s"),
                ));
            }
        }
        let dest = format!("refs/heads/{target}");
        self.hold.waited.set(held.waited);
        let mut retries = 0;
        loop {
            let lend = || held.lend();
            match self.paths_attempt(command, paths, (target, &dest), &lend, retries)? {
                Some(mut outcome) => {
                    outcome.slot_held_ms = millis_since(held.taken);
                    outcome.slot_wait_ms = self.hold.wait_millis();
                    self.hold.stop();
                    self.note_release_load();
                    return Ok(outcome);
                }
                None if retries >= MAX_RETRIES => {
                    return Err(refuse(
                        "land-retries-exhausted",
                        format!(
                            "the remote moved on every one of {} attempts; local {target} is unchanged \
                             and the named paths hold their bytes again",
                            retries + 1
                        ),
                    ))
                }
                None => retries += 1,
            }
        }
    }

    /// One try of a paths land. `None`: the remote moved after the commit, the commit was undone and
    /// the caller starts over from a fresh sync. Whenever this returns without a landed commit, local
    /// target is where it was and the named paths hold the bytes they held on entry.
    fn paths_attempt<'h>(
        &self,
        command: &LandCommand,
        paths: &[String],
        (target, dest): (&str, &str),
        held: &dyn Fn() -> Held<'h>,
        retries: u32,
    ) -> Result<Option<LandOutcome>, LandRefusal> {
        self.sync_target(target, held, true)?;
        let tip = self
            .resolve(dest)?
            .ok_or_else(|| refuse("land-target-unknown", format!("{dest} is absent")))?;
        in_step(
            "commit",
            self.paths_commit(command, paths, target, held, retries, &tip),
        )
    }

    /// The commit and push of a paths land: exactly `writes` is committed. A refusal from the push on is at step
    /// `push`, any earlier one at the caller's `commit`.
    fn paths_commit<'h>(
        &self,
        command: &LandCommand,
        writes: &[String],
        target: &str,
        held: &dyn Fn() -> Held<'h>,
        retries: u32,
        tip: &Oid,
    ) -> Result<Option<LandOutcome>, LandRefusal> {
        let p = self.ports;
        let mut baseline = p
            .git
            .preflight_commit(p.repo, held()?, None, Some(writes))
            .map_err(from_git)?;
        // The named paths are already modified: they are what this land commits, not pre-existing dirt.
        let mut others = Vec::new();
        for entry in std::mem::take(&mut baseline.dirty) {
            if !self.matches_any_including_store(&entry.0, writes)? {
                others.push(entry);
            }
        }
        baseline.dirty = others;
        let commit_id = self.id();
        self.may_move_target();
        self.made(Made::CommitUnknown { tip: tip.clone() });
        let result = match p.git.scoped_commit(
            p.repo,
            held()?,
            &baseline,
            &CommitRequest {
                writes: writes.to_vec(),
                message: command.message.clone(),
            },
            p.writer,
            &commit_id,
            &wal::OsFileSystem,
        ) {
            Ok(result) => result,
            Err(e) if e.cause == "containment-unproven" => {
                return Err(self.settle_unproven_commit(target, &commit_id, tip, held, e));
            }
            Err(e) => return Err(from_git(e)),
        };
        let Some(commit) = result.oid else {
            return Ok(Some(nothing_to_land(tip.as_str(), retries)));
        };
        self.made(Made::Committed {
            commit: commit.clone(),
            tip: tip.clone(),
        });
        let unpublished = |refusal: LandRefusal| -> LandRefusal {
            match self.undo_commit(target, &commit, tip, held) {
                Ok(()) => refusal,
                Err(e) => LandRefusal {
                    detail: format!(
                        "{}; undoing local commit {} failed: {}",
                        refusal.detail,
                        commit.as_str(),
                        e.detail
                    ),
                    ..refusal
                },
            }
        };
        // A hook changed the commit's tree, files or parents: it is not what was named; push nothing.
        if result.status != ResultCode::Committed {
            return Err(unpublished(refuse(
                "land-commit-contract-violation",
                format!(
                    "local commit {} ended {:?}, not a clean commit of the named paths; nothing pushed, \
                     the commit was undone",
                    commit.as_str(),
                    result.status
                ),
            )));
        }
        // With the slot held no Land of this machine can move the remote; a rejection is another
        // machine or an outside push. Nothing was published, so the commit is undone and the caller
        // retries from a fresh sync.
        // A push that failed without an answer may have reached the remote: one read of the remote
        // settles it as delivered or undone; only an unreadable remote leaves the commit for
        // `fgos git recover`.
        // A push the door refused before sending anything left the remote untouched: undo it too.
        let push_id = self.id();
        let mut push_record_warning: Option<String> = None;
        let pushed =
            match self
                .push_local_door(target, held()?, &push_id)
                .map_err(|(code, mut refusal)| {
                    refusal.step = Some("push");
                    (code, refusal)
                }) {
                Ok(pushed) => pushed,
                Err((code, refusal)) if code != ResultCode::RemoteOutcomeUnknown => {
                    return Err(unpublished(refusal));
                }
                Err((_, refusal)) => match self.read_delivery(held()?, target, &commit, tip) {
                    // The remote holds the commit: the land is delivered whatever the push answered.
                    Delivery::Delivered => {
                        push_record_warning = match held() {
                            Ok(held) => self
                                .close_push(&push_id, held)
                                .err()
                                .map(|e| open_push_warning(&push_id, &e.detail)),
                            Err(e) => Some(open_push_warning(&push_id, &e.detail)),
                        };
                        true
                    }
                    Delivery::NotDelivered => {
                        self.close_push(&push_id, held()?)?;
                        return Err(unpublished(LandRefusal {
                            retryable: true,
                            ..refusal
                        }));
                    }
                    Delivery::Undecided => return Err(name_recovery(refusal)),
                },
            };
        if !pushed {
            let refusal = LandRefusal {
                step: Some("push"),
                ..refuse(
                    "land-paths-push-rejected",
                    format!(
                        "local commit {} was not pushed: the remote {target} moved",
                        commit.as_str()
                    ),
                )
            };
            return match self.undo_commit(target, &commit, tip, held) {
                Ok(()) => Ok(None),
                Err(e) => Err(LandRefusal {
                    detail: format!("{}; undoing it failed: {}", refusal.detail, e.detail),
                    ..refusal
                }),
            };
        }
        let mut outcome = outcome(commit.as_str(), result.files, retries);
        outcome.push_record_warning = push_record_warning;
        Ok(Some(outcome))
    }

    /// Undo this land's own unpublished commit through the Git door: the branch and index return
    /// to `tip` and every worktree byte stays, so the checkout is as it was before the land.
    fn undo_commit<'h>(
        &self,
        branch: &str,
        commit: &Oid,
        tip: &Oid,
        held: &dyn Fn() -> Held<'h>,
    ) -> Result<(), LandRefusal> {
        let p = self.ports;
        let branch = ref_name(&format!("refs/heads/{branch}"))?;
        p.git
            .undo_unpublished_commit(p.repo, held()?, &branch, commit, tip, p.writer, &self.id())
            .map_err(at("undo local commit"))?;
        self.made(Made::CommitUndone(commit.clone()));
        Ok(())
    }

    /// The commit call failed `containment-unproven`: its effect may already be in the branch. Settle
    /// its chain through the recovery door in this land. A commit it finds is undone (nothing was
    /// pushed, so main is not left ahead of the remote); only a settle or undo that itself fails
    /// leaves the commit, and the refusal then names `fgos git recover`.
    fn settle_unproven_commit<'h>(
        &self,
        branch: &str,
        commit_id: &str,
        tip: &Oid,
        held: &dyn Fn() -> Held<'h>,
        unproven: OperationError,
    ) -> LandRefusal {
        let p = self.ports;
        let mut refusal = from_git(unproven);
        refusal.retryable = true;
        let settled = held().and_then(|held| {
            p.git
                .reconcile_operation(p.repo, held, p.writer, commit_id, None)
                .map_err(at("settle local commit"))
        });
        let commit = match &settled {
            Ok(outcome) if outcome["kind"] == "commit" => outcome["observed"]
                .as_str()
                .and_then(|sha| Oid::parse(sha, p.repo.object_format()).ok()),
            _ => None,
        };
        match (settled, commit) {
            // The settle says a commit was made but names no usable sha: the commit is kept.
            (Ok(outcome), None) if outcome["kind"] == "commit" => {
                refusal = name_recovery(LandRefusal {
                    detail: format!(
                        "{}; the settled local commit names no readable sha",
                        refusal.detail
                    ),
                    ..refusal
                });
            }
            (Ok(_), None) => {
                refusal.detail = format!("{}; no local commit was made", refusal.detail);
            }
            (Ok(_), Some(commit)) => match self.undo_commit(branch, &commit, tip, held) {
                Ok(()) => {
                    refusal.detail = format!(
                        "{}; local commit {} was not pushed and was undone",
                        refusal.detail,
                        commit.as_str()
                    );
                }
                Err(e) => {
                    refusal = name_recovery(LandRefusal {
                        detail: format!(
                            "{}; undoing local commit {} failed: {}",
                            refusal.detail,
                            commit.as_str(),
                            e.detail
                        ),
                        ..refusal
                    });
                }
            },
            (Err(e), _) => {
                refusal = name_recovery(LandRefusal {
                    detail: format!("{}; {}", refusal.detail, e.detail),
                    ..refusal
                });
            }
        }
        refusal
    }

    /// Whether origin's tip of the checked-out target is already both the local branch and its tracking ref. Reads
    /// only, under no lock.
    fn up_to_date_with_origin(&self, target: Option<&str>) -> Result<bool, LandRefusal> {
        let p = self.ports;
        let branch = self.checked_out_target(target)?;
        let dest = format!("refs/heads/{branch}");
        let name = ref_name(&dest)?;
        let Some(tip) = self.origin_tip(&name)? else {
            return Ok(false);
        };
        let tracking = format!("refs/remotes/{}/{}", p.remote.name, branch);
        Ok(self.resolve(&dest)?.as_ref() == Some(&tip)
            && self.resolve(&tracking)?.as_ref() == Some(&tip))
    }

    /// The target of a paths land: the branch the main checkout has checked out, since that is the
    /// branch it commits.
    fn checked_out_target(&self, target: Option<&str>) -> Result<String, LandRefusal> {
        let p = self.ports;
        let target = self.target_branch(target)?;
        let dest = format!("refs/heads/{target}");
        match p.git.resolve_head(p.repo).map_err(from_git)? {
            HeadFact::Attached { target: head, .. } if head.as_str() == dest => Ok(target),
            other => Err(refuse(
                "land-target-not-checked-out",
                format!("the main checkout is on {other:?}, not {dest}"),
            )),
        }
    }

    /// Push the local target branch itself; `false` when the remote rejected it as non-fast-forward.
    fn push_local(&self, branch: &str, held: Vec<BorrowedHandle<'_>>) -> Result<bool, LandRefusal> {
        self.push_local_door(branch, held, &self.id())
            .map_err(|(_, refusal)| refusal)
    }

    /// `push_local`, with the Git door's code kept on a refusal so a caller can tell a push refused
    /// before anything was sent from one whose outcome is unknown. The push runs under `id`, so a
    /// caller that settles an unknown outcome can close that same transfer.
    fn push_local_door(
        &self,
        branch: &str,
        held: Vec<BorrowedHandle<'_>>,
        id: &str,
    ) -> Result<bool, (ResultCode, LandRefusal)> {
        let p = self.ports;
        let name = ref_name(&format!("refs/heads/{branch}"))
            // Nothing was sent yet, so this is a pre-send refusal: the caller undoes the commit.
            .map_err(|r| (ResultCode::Refused, r))?;
        self.push_starts();
        let receipt = p
            .git
            .push_refs(
                p.repo,
                held,
                p.remote,
                &[RefMapping {
                    source: name.clone(),
                    destination: name,
                }],
                p.writer,
                id,
            )
            .map_err(|e| {
                // Refused before sending; a call that ran out of time proves no such thing.
                if e.code != ResultCode::RemoteOutcomeUnknown && e.cause != "git-timeout" {
                    self.push_settled(false);
                }
                (e.code, from_git(e))
            })?;
        match receipt.remote {
            Remote::Acknowledged => {
                self.push_settled(true);
                Ok(true)
            }
            Remote::Rejected => {
                self.push_settled(false);
                Ok(false)
            }
            _ => Err((
                ResultCode::RemoteOutcomeUnknown,
                refuse("land-remote-outcome-unknown", "the push outcome is unknown"),
            )),
        }
    }
}

/// The answer of a paths land with nothing to commit: `main_sha` holds the named files.
fn nothing_to_land(main_sha: &str, retries: u32) -> LandOutcome {
    LandOutcome {
        nothing_to_land: true,
        ..outcome(main_sha, Vec::new(), retries)
    }
}

/// A delivered land's outcome before its closing steps fill the rest.
fn outcome(main_sha: &str, landed_paths: Vec<String>, retries: u32) -> LandOutcome {
    LandOutcome {
        main_sha: main_sha.into(),
        landed_paths,
        nothing_to_land: false,
        retries,
        push_record_warning: None,
        checkout_warning: None,
        retained_note: None,
        branch_deleted: None,
        branch_kept: None,
        slot_held_ms: 0,
        slot_wait_ms: 0,
        tail_ms: 0,
        tail_steps: Vec::new(),
        outside_steps: Vec::new(),
        journal_entries: 0,
        load_1m_centi: None,
    }
}

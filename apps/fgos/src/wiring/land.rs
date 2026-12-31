//! The composition root of the `land` component: `fgos land [<branch>|--paths ...]` and `fgos land --catch-up`. It
//! reads the verb, builds the ports of the `fgos-land` crate (the Git door, the writer identity, the human gate's merge
//! consent, the machine's capacity floor) and calls it, then shapes the answer and records the
//! attempt in Observe.
//!
//! Land is a trunk transaction only: it runs no command and reads no rendered file. At its consent step it reads the
//! plan files the branch changes (the plan-file guard) and, for a branch serving a running plan, that plan's claim
//! and its `plan.md` as the claim base holds it (the scope merge consent was approved for). The settings it
//! reads are the ones each shipped domain pack names in its manifest (`generatedFiles`), through the config door from
//! the trusted main checkout, handed to the crate as `LandCommand.derived` so a generated file both sides regenerated
//! never counts as a base overlap; land names no domain's key and starts no pack process. Supervision decides
//! when to land (`supervisor fast-lane`) and calls `run_land`; it reaches nothing else of land's.

mod refusal;

use super::agents::PayloadRoot;
use crate::routing::Call;
use fgos_git::{GitDriver, HeadFact, Inspect, PathValue, RemoteGrant, RepoHandle};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_human_gate::subject::ApprovedScope;
use fgos_land::land::{
    catch_up, land_with, ConsentRefusal, LandCommand, LandHooks, LandPorts, LandRefusal, TailStep,
    TrunkChange,
};
use fgos_observe::record::types::SubjectRef;
use refusal::refused;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const OPERATION_ID: &str = "land.run";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("land"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("land.run.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("land.run.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// What the caller asked for. `root` is the project the doors resolved.
#[derive(Debug, Clone)]
pub struct LandRequest {
    pub root: PathBuf,
    pub verb: LandVerb,
    pub json: bool,
}

#[derive(Debug, Clone)]
pub enum LandVerb {
    /// A branch land or a paths land.
    Run(LandCommand),
    /// `land --catch-up`: the main checkout's fast-forward to origin alone, under the merge slot.
    CatchUp,
}

// ---------------------------------------------------------------------------------------------
// Reading a call

/// `fgos land [<branch>|--branch b [--note n]] [--paths a,b --message m] [--footprint ..] [--target t] [--squash]` or
/// `fgos land --catch-up`, read with the shared parser. A flag the verb does not take was
/// refused before this runs; the retired `--test` reaches here and is refused with its hint.
pub fn project_request(
    args: &[std::ffi::OsString],
    root: PathBuf,
) -> Result<LandRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let json = call.switch("json").map_err(validation)?;
    if call.flags().flag("test").is_some() {
        return Err(refused(
            "flag-retired",
            "--test is retired: fgos land runs no verification; verify the change before landing as the plan's \
             domain doctrine says, then land again",
        ));
    }
    let verb = if call.switch("catch-up").map_err(validation)? {
        if call.flag_outside(&["catch-up", "json"]).is_some() || !call.flags().positional.is_empty()
        {
            return Err(validation("land --catch-up takes no other argument"));
        }
        LandVerb::CatchUp
    } else {
        LandVerb::Run(land_command(&call)?)
    };
    Ok(LandRequest { root, verb, json })
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

fn land_command(call: &Call) -> Result<LandCommand, CategorisedRefusal> {
    let positional = call.flags().positional.clone();
    let branch = match (
        positional.as_slice(),
        call.value("branch").map_err(validation)?,
    ) {
        ([], flag) => flag,
        ([one], None) => Some(one.clone()),
        _ => return Err(validation("land takes one branch")),
    };
    let paths = super::supervision::list_of(call, "paths")?;
    let paths = (!paths.is_empty()).then_some(paths);
    if branch.is_some() == paths.is_some() {
        return Err(validation("land needs exactly one of a branch and --paths"));
    }
    let footprint = super::supervision::list_of(call, "footprint")?;
    let message = call.value("message").map_err(validation)?;
    if paths.is_some() && message.is_none() {
        return Err(validation("land --paths needs --message"));
    }
    // The note is the body of the landing commit, byte for byte; only a branch land has one to add.
    let note = call.value("note").map_err(validation)?;
    if paths.is_some() && note.is_some() {
        return Err(validation(
            "land --note goes with a branch land; a paths land says it in --message",
        ));
    }
    let mut message =
        message.unwrap_or_else(|| format!("land {}", branch.as_deref().unwrap_or("")));
    if let Some(note) = note.filter(|note| !note.is_empty()) {
        message = format!("{message}\n\n{note}");
    }
    Ok(LandCommand {
        message,
        branch,
        paths,
        footprint: (!footprint.is_empty()).then_some(footprint),
        derived: Vec::new(),
        target: call.value("target").map_err(validation)?,
        squash: call.switch("squash").map_err(validation)?,
        leave_local_behind: false,
    })
}

// ---------------------------------------------------------------------------------------------
// Running a land

static OPERATIONS: AtomicU64 = AtomicU64::new(0);

/// A fresh operation id on every call: process, clock and a counter, in the characters the Git journal accepts.
fn operation_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "land-{}-{nanos}-{}",
        std::process::id(),
        OPERATIONS.fetch_add(1, Ordering::Relaxed)
    )
}

/// The writer this process records as.
fn writer() -> String {
    fgos_identity::resolve::resolve_current().id.to_string()
}

/// Writes the land's current step into the running head ticket's progress sidecar; a no-op outside a ticket.
fn land_progress(phase: &str, attempt: u32) {
    let mut fields = serde_json::Map::new();
    fields.insert("phase".to_owned(), json!(phase));
    fields.insert("attempt".to_owned(), json!(attempt));
    fgos_run_supervisor::ticket_progress::record(&fields);
}

fn steps_json(steps: &[TailStep]) -> Vec<Value> {
    steps
        .iter()
        .map(|step| json!({ "name": step.name, "ms": step.ms }))
        .collect()
}

/// `name ms` for each step, in run order, on one line.
fn step_line(steps: &[TailStep]) -> String {
    steps
        .iter()
        .map(|s| format!("{} {} ms", s.name, s.ms))
        .collect::<Vec<_>>()
        .join(", ")
}

fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// The generated-file globs of every shipped pack: the value of the config key its manifest names (`generatedFiles`),
/// read through the config door at the main checkout, which takes the whole entry from the trusted root. A pack that
/// names no key, an unset key, no shipped pack or no verified release adds none, which only makes the overlap check
/// stricter; an invalid manifest or an unreadable value refuses the land. `shipped` is the land's one walk over the
/// shipped packs.
fn derived_files(
    main: &Path,
    shipped: &[(
        String,
        Result<crate::pack_exec::Shipped, fgos_host_runtime::packs::PackRefusal>,
    )],
) -> Result<Vec<String>, CategorisedRefusal> {
    let mut derived = Vec::new();
    for (_, pack) in shipped {
        let pack = pack
            .as_ref()
            .map_err(|refusal| refused(refusal.code, &refusal.detail))?;
        if let Some(key) = &pack.manifest.generated_files {
            derived.extend(config_globs(main, key)?);
        }
    }
    Ok(derived)
}

/// The path globs config key `key` holds at the main checkout; unset is none.
fn config_globs(main: &Path, key: &str) -> Result<Vec<String>, CategorisedRefusal> {
    let value = fgos_config::provider::effective_value(main, key).map_err(|r| {
        refused(
            "land-config-unreadable",
            format!("{key}: {}: {}", r.reason, r.detail),
        )
    })?;
    match value {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str().map(str::to_owned).ok_or_else(|| {
                    refused(
                        "land-config-unreadable",
                        format!("{key} holds a value that is no path glob: {item}"),
                    )
                })
            })
            .collect(),
        Some(other) => Err(refused(
            "land-config-unreadable",
            format!("{key} is not a list of path globs: {other}"),
        )),
    }
}

/// What a land reached, delivered or refused: the steps it timed before its merge slot, and the land's own refusal
/// when it refused (the step it arose in and the Git command that ran out of time). A refusal raised before the land
/// ran leaves `refusal` empty.
#[derive(Default)]
pub(crate) struct Reached {
    pub outside: Vec<TailStep>,
    pub refusal: Option<LandRefusal>,
}

/// The consent a land onto the trunk asks for.
pub(crate) enum Consent<'a> {
    /// The plan-file guard, then the Iron Law and the human gate's merge consent.
    Merge,
    /// The caller's own fixed check of the diff, in their place (the backlog print's).
    Check(&'a fgos_land::land::ConsentFn<'a>),
}

/// Runs the land. `slot_wait_ms` bounds the wait for the target's merge slot; it is the caller's, because a caller that
/// holds an uncommitted edit in the main checkout must not sit on a held slot while that edit waits. `reached` receives
/// what the land reached, whether it was delivered or refused, so the caller's record carries it even when the answer
/// is a refusal.
pub(crate) fn run_land(
    root: &Path,
    command: &LandCommand,
    slot_wait_ms: u64,
    consent: Consent<'_>,
    reached: &mut Reached,
) -> Result<Value, CategorisedRefusal> {
    // Below the machine's free-disk floor a land is refused before anything is made, and asked again before each
    // branch attempt's candidate.
    let capacity = || {
        fgos_run_supervisor::controller::launch::worker_start_hold(root).map(|hold| {
            format!("{hold}; a watcher tick frees disk, `fgos git recover` frees candidates now")
        })
    };
    if let Some(hold) = capacity() {
        return Err(refused("capacity-held", hold));
    }
    let main = main_checkout(root)?;
    check_claim_kept(&main, root, command)?;
    let mut command = command.clone();
    // One walk over the shipped packs feeds the generated files and the declared plan models.
    let shipped = crate::pack_exec::shipped_all();
    command.derived = derived_files(&main, &shipped)?;
    let plan_models = crate::pack_exec::plan_models(&shipped)
        .map(|models| crate::pack_exec::guard_models(&models))
        .map_err(|refusal| refused(refusal.code, refusal.detail))?;
    let (state, _) = fgos_holder_lock::state_root();
    let (driver, repo, grant) = open_trunk(&state, &main)?;
    // The trunk boundary: the plan files the branch changes keep their marker and claim lines (the plan-file guard
    // under the plan models the shipped packs declare, the same port a head's land frame asks), then the Iron Law
    // and the human gate door's merge consent, on the branch's own diff.
    let merge_consent = |change: &TrunkChange| {
        if change
            .writes
            .iter()
            .any(|path| fgos_supervision::plan_guard::model_for(&plan_models, path).is_some())
        {
            super::head_relay::plan_file_change_at(
                &driver,
                &repo,
                &plan_models,
                &fgos_run_supervisor::head_relay::PlanFileLand::Branch {
                    branch: &change.branch,
                },
            )
            .map_err(|refusal| ConsentRefusal {
                code: refusal.code,
                detail: refusal.message,
            })?;
        }
        let subject = super::human_gate::land_subject(
            &change.branch,
            &change.writes,
            &change.deletes,
            change.changed_lines,
            &change.digest,
            admitted_scope(&driver, &repo, &main, &command),
        );
        super::human_gate::land_consent(&main, &subject).map_err(|refusal| ConsentRefusal {
            code: refusal.code,
            detail: refusal.detail,
        })
    };
    let consent: &fgos_land::land::ConsentFn<'_> = match consent {
        Consent::Merge => &merge_consent,
        Consent::Check(check) => check,
    };
    let writer = writer();
    // Identity's proof, the one `fgos git recover` trusts: a session counts as dead only when Identity holds it and
    // its agent head and CLI process are judged gone.
    let writer_is_dead = super::git_incidents::writer_is_dead(&state);
    // The other branch names that serve the plan of a branch land, by the one rule `land_plan`. A land that serves
    // no plan gets no port, so it reads no branch list.
    let running: Vec<String> = running_plans(&main).into_iter().map(|p| p.dir).collect();
    let served = command
        .branch
        .as_ref()
        .and_then(|_| land_plan(&command, &|| running.clone()));
    let sibling = |name: &str| {
        let other = LandCommand {
            branch: Some(name.to_owned()),
            ..LandCommand::default()
        };
        land_plan(&other, &|| running.clone()) == served
    };
    // Outside text that changed or is not held is a warning, read before the land: it never changes the outcome.
    let warnings = super::outside_text::check_lines(root);
    let ports = LandPorts {
        git: &driver,
        repo: &repo,
        remote: &grant,
        writer: &writer,
        operation_id: &operation_id,
        writer_is_dead: &writer_is_dead,
        wait_ms: 30_000,
        slot_wait_ms,
        load_1m: Some(&fgos_process::facts::load_average_1m),
        capacity: Some(&capacity),
        consent: Some(consent),
        sibling: served
            .is_some()
            .then_some(&sibling as &fgos_land::land::SiblingFn<'_>),
    };
    let run = land_with(
        &command,
        &ports,
        LandHooks {
            progress: Some(&land_progress),
            now: None,
        },
    );
    reached.outside = run.outside_steps;
    let landed = run.result.map_err(|why| {
        let mut detail = why.detail_with_note();
        // A refused land's answer names the steps it reached, so the time it spent is readable without the log.
        if !reached.outside.is_empty() {
            detail.push_str(&format!("\nsteps reached: {}", step_line(&reached.outside)));
        }
        let answer = refused(&why.code, detail);
        reached.refusal = Some(why);
        answer
    })?;
    // The owner's other machines hear that main moved; git carries it to them either way. A land with nothing to
    // land delivered nothing, so it sends no notice.
    if !landed.nothing_to_land {
        super::message_bus::send::notify(&main, "main-moved");
    }
    // What follows the land call still belongs to its tail: `tail_ms` is the land's own tail plus this.
    let returned = Instant::now();
    let mut answer = json!({
        "mainSha": landed.main_sha,
        "landedPaths": landed.landed_paths,
        "landed": !landed.nothing_to_land,
        "retries": landed.retries,
        "outsideSteps": steps_json(&landed.outside_steps),
        "slotHeldMs": landed.slot_held_ms,
        "slotWaitMs": landed.slot_wait_ms,
    });
    // No disk trim here: the watcher's disk sweep owns it (`tend_disk`), behind the same merge-slot guard, so a
    // land's answer never waits on deleting build output.
    let optional = [
        ("pushRecordWarning", &landed.push_record_warning),
        ("checkoutWarning", &landed.checkout_warning),
        ("retainedNote", &landed.retained_note),
        // A lead recreates a deleted branch from the tip the land names, and reads why a branch was kept.
        ("branchDeleted", &landed.branch_deleted),
        ("branchKept", &landed.branch_kept),
    ];
    for (key, value) in optional {
        if let Some(value) = value {
            answer[key] = json!(value);
        }
    }
    if !warnings.is_empty() {
        answer["warnings"] = json!(warnings);
    }
    // The one source of the post-merge time: the steps the land timed, then the one this door ran. `tailMs` (the
    // `fgos.land.tail` measure) is read after the last of them, so the steps never sum past it.
    let mut steps = steps_json(&landed.tail_steps);
    steps.push(json!({ "name": "build-result", "ms": elapsed_ms(returned) }));
    answer["tailSteps"] = Value::Array(steps);
    answer["tailMs"] = json!(landed.tail_ms + elapsed_ms(returned));
    answer["journalEntries"] = json!(landed.journal_entries);
    answer["load1m"] = json!(landed.load_1m_centi.map(|centi| centi as f64 / 100.0));
    Ok(answer)
}

/// `land --catch-up`, and the catch-up a supervisor door runs before it reads the trunk tip: the land's own sync step
/// alone (`fgos_land::land::catch_up`) for the checked-out branch of the main checkout, under that branch's merge slot,
/// waiting for it to the ceiling. A checkout ahead of its target is `land-target-ahead`.
pub(crate) fn run_catch_up(root: &Path) -> Result<(), CategorisedRefusal> {
    let main = main_checkout(root)?;
    let (state, _) = fgos_holder_lock::state_root();
    let (driver, repo, grant) = open_trunk(&state, &main)?;
    let target = match driver.resolve_head(&repo) {
        Ok(HeadFact::Attached { target, .. }) => target
            .as_str()
            .strip_prefix("refs/heads/")
            .map(str::to_owned),
        _ => None,
    }
    .ok_or_else(|| {
        refused(
            "land-target-not-checked-out",
            "the main checkout is not on a branch",
        )
    })?;
    let writer = writer();
    let writer_is_dead = super::git_incidents::writer_is_dead(&state);
    let ports = LandPorts {
        git: &driver,
        repo: &repo,
        remote: &grant,
        writer: &writer,
        operation_id: &operation_id,
        writer_is_dead: &writer_is_dead,
        wait_ms: 30_000,
        slot_wait_ms: fgos_holder_lock::BUSY_CEILING_MS,
        load_1m: None,
        capacity: None,
        consent: None,
        sibling: None,
    };
    let command = LandCommand {
        target: Some(target),
        ..LandCommand::default()
    };
    catch_up(&command, &ports).map_err(|why| refused(&why.code, why.detail))
}

/// The main checkout of the repository `root` is in.
fn main_checkout(root: &Path) -> Result<PathBuf, CategorisedRefusal> {
    fgos_git::main_checkout_root(root)
        .map_err(|e| refused("land-root-unreadable", e.cause))?
        .ok_or_else(|| refused("land-root-not-a-repository", root.display()))
}

/// The Git door on the main checkout, with the process's helper, and the `origin` grant pinned to its URL.
fn open_trunk(
    state: &Path,
    main: &Path,
) -> Result<(GitDriver, RepoHandle, RemoteGrant), CategorisedRefusal> {
    let helper = fgos_holder_lock::HelperExe::current()
        .map_err(|e| refused("land-git-unavailable", e.to_string()))?;
    let driver = GitDriver::new(state)
        .map_err(|e| refused("land-git-unavailable", e.cause))?
        .with_helper(helper);
    let repo = match driver
        .resolve_repo(main, main)
        .map_err(|e| refused("land-git-unavailable", e.cause))?
    {
        fgos_git::ResolveRepo::Repository(repo) => repo,
        fgos_git::ResolveRepo::NotARepository => {
            return Err(refused("land-root-not-a-repository", main.display()))
        }
    };
    let grant = RemoteGrant {
        name: "origin".to_owned(),
        pinned_url: Inspect::remote_url(&driver, &repo, "origin")
            .map_err(|e| refused("land-remote-unreadable", e.cause))?,
    };
    Ok((driver, repo, grant))
}

// ---------------------------------------------------------------------------------------------
// Recording an attempt

/// Bytes read of a plan file at a revision, as the head relay reads one.
const MAX_PLAN_BYTES: usize = 4 * 1024 * 1024;

/// A running plan of the work-item record: its directory, the claim base it holds (none when its claim carries no
/// base) and the claim epoch this machine recorded.
struct RunningPlan {
    dir: String,
    base: Option<String>,
    epoch: u64,
}

/// The running plans of the work-item record of `root`'s clone. An unreadable record holds none.
fn running_plans(root: &Path) -> Vec<RunningPlan> {
    super::backlog_host::view(root, "land-reader")
        .map(|view| {
            view.artifacts
                .into_iter()
                .filter_map(|(address, artifact)| {
                    let dir = address.strip_prefix("plan:")?.to_owned();
                    (artifact.status.as_deref() == Some("running")).then(|| {
                        let epoch = artifact.claim.as_ref().map_or(0, |c| c.epoch);
                        let base = artifact
                            .claim
                            .and_then(|c| c.base)
                            .filter(|b| !b.is_empty());
                        RunningPlan { dir, base, epoch }
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A branch serving a running plan lands only while origin's claim ref of that plan is still this machine's at the
/// epoch it recorded: another machine, or a higher epoch, means the claim was taken over, and this land refuses
/// `claim-lost` before it merges anything. The branch, its commits and its worktree are left as they are; one
/// `claim-lost` event names the plan, the branch and the new holder, so the new holder decides to merge or drop it.
/// An origin or an identity that cannot be read does not refuse here: the land's own push to origin answers then.
fn check_claim_kept(
    main: &Path,
    root: &Path,
    command: &LandCommand,
) -> Result<(), CategorisedRefusal> {
    use fgos_work_item::ClaimRef;
    let running = running_plans(main);
    let Some(plan) = land_plan(command, &|| running.iter().map(|p| p.dir.clone()).collect()) else {
        return Ok(());
    };
    let Some(dir) = plan.strip_prefix("plans/") else {
        return Ok(());
    };
    let Some(recorded) = running.iter().find(|p| p.dir == dir) else {
        return Ok(());
    };
    let address = format!("plan:{dir}");
    let (state, _) = fgos_holder_lock::state_root();
    let Ok(machine) = fgos_identity::machine::read(&state) else {
        return Ok(());
    };
    let origin = super::backlog_door::GitClaims::open(main, &state, &machine, &writer())
        .and_then(|claims| claims.read_holder(&address));
    let Ok(Some(origin)) = origin else {
        return Ok(());
    };
    let Some(lost) = fgos_work_item::claim_lost(&address, &origin, &machine, recorded.epoch) else {
        return Ok(());
    };
    let branch = command.branch.as_deref().unwrap_or("(paths)");
    let detail = format!(
        "{address} is held by {} on {} (epoch {}); this machine recorded epoch {}. Branch {branch} and its worktree are untouched: the new holder decides to merge or drop it",
        origin.holder, origin.host, origin.epoch, recorded.epoch
    );
    super::supervision::raise_claim_lost(root, &address, branch, &detail);
    let _ = lost;
    Err(refused("claim-lost", detail))
}

/// The scope merge consent was approved for before a branch land: the footprint of the running plan the branch serves
/// ([`land_plan`]), as its `plan.md` stood at the plan's claim base, the trunk it was admitted on. A widen recorded
/// since is the lead's own and was never shown, so it does not count. None when the branch serves no running plan,
/// the claim has no base, or the file at the base cannot be read or names no footprint: the land then asks as before.
fn admitted_scope(
    driver: &GitDriver,
    repo: &RepoHandle,
    main: &Path,
    command: &LandCommand,
) -> Option<ApprovedScope> {
    let running = running_plans(main);
    let plan = land_plan(command, &|| running.iter().map(|p| p.dir.clone()).collect())?;
    let dir = plan.strip_prefix("plans/")?;
    let base = running.iter().find(|p| p.dir == dir)?.base.clone()?;
    let oid = fgos_git::Oid::parse(&base, repo.object_format()).ok()?;
    let read = Inspect::read_paths_at(
        driver,
        repo,
        &oid,
        &[format!("{plan}/plan.md").into_bytes()],
        MAX_PLAN_BYTES,
    )
    .ok()?;
    let PathValue::Blob(bytes) = read.into_iter().next()?.value else {
        return None;
    };
    let text = String::from_utf8(bytes).ok()?;
    let footprint = fgos_supervision::portfolio::read_plan(dir, &text)
        .ok()?
        .footprint;
    (!footprint.is_empty()).then(|| ApprovedScope {
        paths: footprint,
        source: format!("plan:{dir}@{base}"),
    })
}

/// The plan a land serves, read from what the command names: a path under `plans/<dir>/` (a plan, never a backlog,
/// discussion, report or handoff directory), else a plan directory name inside the branch, else a branch whose first
/// segment is a plan slug (`<slug>/plan`, a lead's plan branch): the one plan of `running` (the running plans'
/// directories, read only for this case) whose directory is `<YYMMDD-HHMM>-<slug>`. None when it names none, or when
/// no or several running plans carry the slug.
pub(super) fn land_plan(
    command: &LandCommand,
    running: &dyn Fn() -> Vec<String>,
) -> Option<String> {
    let is_plan_dir = |name: &str| {
        let bytes = name.as_bytes();
        bytes.len() > 12
            && bytes[..6].iter().all(u8::is_ascii_digit)
            && bytes[6] == b'-'
            && bytes[7..11].iter().all(u8::is_ascii_digit)
            && bytes[11] == b'-'
    };
    for path in command.paths.iter().flatten() {
        if let Some(rest) = path.strip_prefix("plans/") {
            let name = rest.split('/').next().unwrap_or_default();
            if is_plan_dir(name) {
                return Some(format!("plans/{name}"));
            }
        }
    }
    let branch = command.branch.as_deref()?;
    let start = branch
        .char_indices()
        .map(|(i, _)| i)
        .find(|&i| is_plan_dir(&branch[i..]) && (i == 0 || branch.as_bytes()[i - 1] == b'/'));
    if let Some(start) = start {
        let name = branch[start..].split('/').next().unwrap_or_default();
        return Some(format!("plans/{name}"));
    }
    let slug = branch.split('/').next().filter(|s| !s.is_empty())?;
    let mut serving = running()
        .into_iter()
        .filter(|dir| is_plan_dir(dir) && &dir[12..] == slug);
    match (serving.next(), serving.next()) {
        (Some(dir), None) => Some(format!("plans/{dir}")),
        _ => None,
    }
}

/// One land attempt in Observe under `fgos.land.attempt`: how it ended (landed, or the refusal code), how long it took
/// from the call to the answer, its slot and tail times, and the plan it served, so time a plan loses to refused lands
/// can be read without asking anyone. A lost record never changes what the land did.
fn record_land_attempt(
    root: &Path,
    payload_root: PayloadRoot,
    command: &LandCommand,
    result: &Result<Value, CategorisedRefusal>,
    elapsed: std::time::Duration,
) {
    let outcome = match result {
        Ok(data) if data["landed"] == json!(false) => "nothing-to-land".to_owned(),
        Ok(data) if data.get("checkoutWarning").is_some() => "landed-checkout-warning".to_owned(),
        Ok(_) => "landed".to_owned(),
        Err(refusal) => refusal::code_of(refusal),
    };
    let mut measures = vec![("fgos.duration", elapsed.as_millis() as u64)];
    if let Ok(data) = result {
        for (key, measure) in [
            ("slotHeldMs", "fgos.land.slot_held"),
            ("slotWaitMs", "fgos.land.slot_wait"),
            ("tailMs", "fgos.land.tail"),
            ("retries", "fgos.land.retries"),
        ] {
            if let Some(value) = data[key].as_u64() {
                measures.push((measure, value));
            }
        }
    }
    let subject = SubjectRef {
        kind: "branch".to_owned(),
        id: command.branch.clone().unwrap_or_else(|| "paths".to_owned()),
    };
    let mut record = super::supervision::span_record(
        "fgos.land.attempt",
        subject.clone(),
        vec![("fgos.land.outcome", outcome.clone())],
        measures,
    );
    // The attempt spans the call to the answer; `ts` is its start.
    let ended = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    if let Some(start) = fgos_host_runtime::civil_time::format_unix_millis_rfc3339(
        ended - elapsed.as_millis() as i64,
        0,
    ) {
        record.end_ts = Some(record.ts.clone());
        record.ts = start;
    }
    let refs: Vec<SubjectRef> = land_plan(command, &|| {
        running_plans(root).into_iter().map(|p| p.dir).collect()
    })
    .map(|plan| SubjectRef {
        kind: "plan".to_owned(),
        id: plan,
    })
    .into_iter()
    .collect();
    record.refs.clone_from(&refs);
    let door = super::supervision::record_door(root, payload_root);
    let _ = door.write(record);
    // A land the machine's capacity floor refused: the reason (`held-low-disk`, `held-low-memory`) is the measure, so
    // holds can be counted per reason across the doors that share this kind.
    if outcome == "capacity-held" {
        let reason = result
            .as_ref()
            .err()
            .and_then(|refusal| refusal.message.split(':').next())
            .unwrap_or("unknown")
            .to_owned();
        let mut record = super::supervision::span_record(
            "fgos.intake.hold",
            subject,
            vec![
                ("fgos.intake.door", "land".to_owned()),
                ("fgos.intake.reason", reason),
            ],
            vec![],
        );
        record.refs = refs;
        let _ = door.write(record);
    }
}

/// The root the land's records are kept under: the project's main checkout, so records from a land called in a
/// linked worktree stay with the main checkout alongside every other attempt.
fn record_root(root: &Path) -> PathBuf {
    fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf())
}

// ---------------------------------------------------------------------------------------------
// Answering

/// Runs one request and shapes the answer.
pub fn answer(
    request: &LandRequest,
    payload_root: PayloadRoot,
) -> Result<VerbAnswer, CategorisedRefusal> {
    let root = request.root.as_path();
    let done = |data: Value, text: String| VerbAnswer {
        data,
        exit: 0,
        text: (!request.json).then(|| format!("{text}\n")),
    };
    match &request.verb {
        LandVerb::Run(command) => {
            let started = Instant::now();
            let records = record_root(root);
            let mut reached = Reached::default();
            let result = run_land(
                root,
                command,
                fgos_holder_lock::BUSY_CEILING_MS,
                Consent::Merge,
                &mut reached,
            );
            let elapsed = started.elapsed();
            record_land_attempt(&records, payload_root, command, &result, elapsed);
            refusal::record(
                &records,
                payload_root,
                command,
                &result,
                elapsed,
                reached.refusal.as_ref(),
            );
            let data = result?;
            let main_sha = data["mainSha"].as_str().unwrap_or("");
            let mut text = if data["landed"] == json!(false) {
                format!("nothing to land: main {main_sha} already holds the named paths")
            } else {
                format!("landed {main_sha}")
            };
            let warnings = data["checkoutWarning"].as_str().into_iter().chain(
                data["warnings"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str),
            );
            for warning in warnings {
                text.push_str(&format!("\nwarning: {warning}"));
            }
            Ok(done(data, text))
        }
        LandVerb::CatchUp => {
            run_catch_up(root)?;
            Ok(done(json!({ "caughtUp": true }), "caught up".to_owned()))
        }
    }
}

/// The provider of `land.run`.
pub struct LandProvider {
    descriptor: ProviderDescriptor,
    payload_root: PayloadRoot,
}

impl LandProvider {
    pub fn new(payload_root: PayloadRoot) -> Self {
        Self {
            descriptor: DESCRIPTOR,
            payload_root,
        }
    }
}

impl OperationProvider for LandProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let request = request.input.downcast_ref::<LandRequest>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not LandRequest".into())
            })?;
            let output: Box<dyn std::any::Any + Send> = match answer(request, self.payload_root) {
                Ok(done) => Box::new(done),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                output,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_observe::record::types::AttrValue;

    fn scratch(tag: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-land-wiring-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn call(argv: &[&str]) -> Result<LandRequest, CategorisedRefusal> {
        let args: Vec<std::ffi::OsString> = argv.iter().map(Into::into).collect();
        project_request(&args, PathBuf::from("/x"))
    }

    #[test]
    fn the_lands_progress_callback_writes_its_phase_and_attempt_under_a_ticket() {
        let dir = scratch("progress");
        let file = dir.join("t1.progress");
        let name = fgos_run_supervisor::head_request_names::HEAD_TICKET_PROGRESS_ENV;
        std::env::set_var(name, &file);
        land_progress("pushing", 2);
        std::env::remove_var(name);
        let written: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(
            (&written["phase"], &written["attempt"]),
            (&json!("pushing"), &json!(2))
        );
        assert!(written.get("gate").is_none(), "{written}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // No other test reads the land verb's own flags: the route only proves which flags reach the handler.
    #[test]
    fn a_land_call_reads_its_branch_or_paths_and_refuses_the_retired_test_flag_with_its_hint() {
        let LandVerb::Run(branch) = call(&["land", "feature"]).unwrap().verb else {
            panic!("a branch land")
        };
        assert_eq!(branch.branch.as_deref(), Some("feature"));
        assert!(branch.derived.is_empty());
        let LandVerb::Run(paths) = call(&["land", "--paths", "a.md,b.md", "--message", "docs: x"])
            .unwrap()
            .verb
        else {
            panic!("a paths land")
        };
        assert_eq!(
            paths.paths,
            Some(vec!["a.md".to_owned(), "b.md".to_owned()])
        );
        assert!(matches!(
            call(&["land", "--catch-up"]).unwrap().verb,
            LandVerb::CatchUp
        ));
        let retired = call(&["land", "feature", "--test", "a.test"]).unwrap_err();
        assert_eq!(retired.category, "validation");
        assert!(
            retired.message.ends_with("[flag-retired]")
                && retired.message.contains("verify the change before landing"),
            "{}",
            retired.message
        );
        assert!(
            call(&["land", "--paths", "a.md", "--message", "m", "--note", "n"]).is_err(),
            "a paths land takes no note"
        );
        assert!(
            call(&["land", "--paths", "a.md"]).is_err(),
            "a paths land needs a message"
        );
    }

    #[test]
    fn a_land_serves_the_plan_its_paths_or_branch_name_and_none_for_other_plans_directories() {
        let paths = |p: &[&str]| LandCommand {
            paths: Some(p.iter().map(|s| (*s).to_owned()).collect()),
            ..LandCommand::default()
        };
        let branch = |b: &str| LandCommand {
            branch: Some(b.to_owned()),
            ..LandCommand::default()
        };
        let none = || Vec::new();
        assert_eq!(
            land_plan(
                &paths(&["docs/x.md", "plans/261209-1124-gate/plan.md"]),
                &none
            )
            .as_deref(),
            Some("plans/261209-1124-gate")
        );
        assert_eq!(
            land_plan(
                &paths(&["plans/backlog/p-1.md", "plans/reports/r.md"]),
                &none
            ),
            None
        );
        assert_eq!(
            land_plan(&branch("work/261209-1124-gate/p01"), &none).as_deref(),
            Some("plans/261209-1124-gate")
        );
        assert_eq!(land_plan(&branch("feat/observe-plan-refs"), &none), None);
        // A lead's plan branch `<slug>/plan` serves the one running plan with that slug; none or two serve nothing.
        let running = || {
            vec![
                "261215-1220-land-trunk-transaction-only".to_owned(),
                "261218-1049-gate".to_owned(),
                "261218-1050-gate".to_owned(),
            ]
        };
        assert_eq!(
            land_plan(&branch("land-trunk-transaction-only/plan"), &running).as_deref(),
            Some("plans/261215-1220-land-trunk-transaction-only")
        );
        assert_eq!(
            land_plan(&branch("gate/plan"), &running),
            None,
            "two plans carry the slug"
        );
        assert_eq!(
            land_plan(&branch("other/plan"), &running),
            None,
            "no plan carries it"
        );
        assert_eq!(
            land_plan(&branch("land-trunk"), &running),
            None,
            "a slug matches whole"
        );
    }

    #[test]
    fn a_land_attempt_is_recorded_with_how_it_ended_how_long_it_took_its_waits_and_plan() {
        use fgos_observe::RecordSource;
        fn no_payload() -> Result<PathBuf, String> {
            Err("no payload".into())
        }
        let root = scratch("attempt");
        let command = LandCommand {
            branch: Some("work/261209-1124-gate/p01".to_owned()),
            ..LandCommand::default()
        };
        let refused_land: Result<Value, CategorisedRefusal> =
            Err(refused("land-base-overlap", "the trunk changed a.rs"));
        record_land_attempt(
            &root,
            no_payload,
            &command,
            &refused_land,
            std::time::Duration::from_millis(1500),
        );
        let landed = Ok(json!({
            "slotHeldMs": 700, "retries": 1, "slotWaitMs": 250, "tailMs": 90,
        }));
        record_land_attempt(
            &root,
            no_payload,
            &command,
            &landed,
            std::time::Duration::from_millis(4000),
        );
        let records = fgos_observe::record::store::RecordStoreSource
            .records(&root, &fgos_observe::Window::default())
            .unwrap();
        let attempts: Vec<_> = records
            .iter()
            .filter(|r| r.kind == "fgos.land.attempt")
            .collect();
        assert_eq!(attempts.len(), 2);
        let by = |outcome: &str| {
            attempts
                .iter()
                .find(|r| r.attrs["fgos.land.outcome"] == AttrValue::Str(outcome.to_owned()))
                .unwrap_or_else(|| panic!("no attempt that ended {outcome}"))
        };
        let refused = by("land-base-overlap");
        assert_eq!(refused.measures["fgos.duration"].as_u64(), Some(1500));
        assert_eq!(refused.subject.id, "work/261209-1124-gate/p01");
        assert_eq!(refused.refs[0].id, "plans/261209-1124-gate");
        assert!(refused.end_ts.is_some());
        let ok = by("landed");
        assert_eq!(ok.measures["fgos.land.slot_held"].as_u64(), Some(700));
        assert_eq!(ok.measures["fgos.land.retries"].as_u64(), Some(1));
        assert_eq!(ok.measures["fgos.land.slot_wait"].as_u64(), Some(250));
        assert_eq!(ok.measures["fgos.land.tail"].as_u64(), Some(90));
        record_land_attempt(
            &root,
            no_payload,
            &command,
            &Ok(json!({ "checkoutWarning": "the local branch did not move" })),
            std::time::Duration::from_millis(2),
        );
        let warned = fgos_observe::record::store::RecordStoreSource
            .records(&root, &fgos_observe::Window::default())
            .unwrap();
        assert!(warned.iter().any(|r| r.kind == "fgos.land.attempt"
            && r.attrs["fgos.land.outcome"]
                == AttrValue::Str("landed-checkout-warning".to_owned())));
        record_land_attempt(
            &root,
            no_payload,
            &command,
            &Err(CategorisedRefusal::new(
                "validation",
                "held-low-disk: 5 GiB free, floor 20 GiB [capacity-held]",
            )),
            std::time::Duration::from_millis(3),
        );
        let after = fgos_observe::record::store::RecordStoreSource
            .records(&root, &fgos_observe::Window::default())
            .unwrap();
        let holds: Vec<_> = after
            .iter()
            .filter(|r| r.kind == "fgos.intake.hold")
            .collect();
        assert_eq!(holds.len(), 1);
        assert_eq!(
            holds[0].attrs["fgos.intake.reason"],
            AttrValue::Str("held-low-disk".to_owned())
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}

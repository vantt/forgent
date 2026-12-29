//! `fgos worktree create|remove` and `fgos resync-worktree`: the one door that makes, removes and repairs a linked
//! checkout, as native operations (`worktree.create`, `worktree.remove`, `worktree.resync`). The engine is
//! `fgos-checkout`; this module only carries the call to it: which main checkout the caller means, where the state
//! root is, which writer the Git port records, and how a refusal of the engine reaches the caller's exit status.
//!
//! The argv shapes are the ones the Node verb read with the same shared parser: `create` and `remove` take exactly
//! one path, a flag that takes a value and is given none is a validation refusal, and a flag written before the
//! path (`remove --discard-ignored ../w`) takes the path as its value, which leaves no path to remove.
use crate::routing::Call;
use crate::wiring::dispatch_decide::resolve_path;
use fgos_checkout::{
    CreateRequest, Error, ErrorKind, Provision, RemoveRequest, ResyncRequest, Resynced,
};
use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const CREATE_OPERATION_ID: &str = "worktree.create";
pub const REMOVE_OPERATION_ID: &str = "worktree.remove";
pub const RESYNC_OPERATION_ID: &str = "worktree.resync";

/// The sub-commands `fgos worktree` serves.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["create", "remove", "targets"];

const fn descriptor(
    operation: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(operation),
        operation_id: OperationId::from_static(operation),
        component_class: Cow::Borrowed("worktree"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const CREATE_DESCRIPTOR: ProviderDescriptor = descriptor(
    CREATE_OPERATION_ID,
    "worktree.create.request",
    "worktree.create.outcome",
);
pub const REMOVE_DESCRIPTOR: ProviderDescriptor = descriptor(
    REMOVE_OPERATION_ID,
    "worktree.remove.request",
    "worktree.remove.outcome",
);
pub const RESYNC_DESCRIPTOR: ProviderDescriptor = descriptor(
    RESYNC_OPERATION_ID,
    "worktree.resync.request",
    "worktree.resync.outcome",
);

/// One call of `fgos worktree` or `fgos resync-worktree`, as the projector read it. `cwd` is the caller's own
/// directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeRequest {
    Create {
        cwd: PathBuf,
        path: String,
        branch: Option<String>,
        base: Option<String>,
        bare: bool,
    },
    Remove {
        cwd: PathBuf,
        /// The checkout to remove; `None` when only `branch` is deleted.
        path: Option<String>,
        /// With no `path`: the local branch to delete. With a `path`: unused (see `delete_branch`).
        branch: Option<String>,
        /// With a `path`: delete the branch the removed checkout was on, once it is removed and merged.
        delete_branch: bool,
        delivered_to: String,
        discard_ignored: bool,
    },
    Resync {
        cwd: PathBuf,
        dir: Option<String>,
        path: Option<String>,
        branch: Option<String>,
    },
    /// The cargo target directories of the project's lanes; `reap` removes those of closed lanes. It rides the
    /// removal operation: reaping is a removal, and the listing is the same door's read of what a removal covers.
    /// `repoint` moves worktrees still naming the old shared build directory onto their own.
    Targets {
        cwd: PathBuf,
        reap: bool,
        repoint: bool,
    },
}

impl WorktreeRequest {
    /// The operation this request runs.
    pub fn operation_id(&self) -> &'static str {
        match self {
            Self::Create { .. } => CREATE_OPERATION_ID,
            Self::Remove { .. } | Self::Targets { .. } => REMOVE_OPERATION_ID,
            Self::Resync { .. } => RESYNC_OPERATION_ID,
        }
    }
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// A flag that is optional when absent but must carry a non-empty value when written.
fn named_value(
    call: &Call,
    name: &str,
    message: &str,
) -> Result<Option<String>, CategorisedRefusal> {
    match call.parsed().flag(name) {
        None => Ok(None),
        Some(FlagValue::One(FlagScalar::Str(text))) if !text.is_empty() => Ok(Some(text.clone())),
        Some(_) => Err(validation(message)),
    }
}

/// How the Node CLI read a boolean flag: written with any value but the empty one.
fn truthy(call: &Call, name: &str) -> bool {
    match call.parsed().flag(name) {
        None => false,
        Some(FlagValue::One(FlagScalar::Str(text))) => !text.is_empty(),
        Some(_) => true,
    }
}

/// Reads a call of `worktree` or `resync-worktree` (`args[0]` is the verb) with the shared parser. The sub-command
/// and the flags were checked before this runs.
pub fn project_worktree_request(args: &[OsString]) -> Result<WorktreeRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let cwd = std::env::current_dir()
        .map_err(|error| validation(format!("the current directory cannot be read: {error}")))?;
    let positional = &call.parsed().positional;
    if args.first().is_some_and(|verb| verb == "resync-worktree") {
        let path = call.value("path").map_err(CategorisedRefusal::unexpected)?;
        // The Node verb read an empty `--branch=` as absent and fell back to the default branch.
        let branch = match call.parsed().flag("branch") {
            Some(FlagValue::One(FlagScalar::Str(text))) if text.is_empty() => None,
            _ => named_value(&call, "branch", "resync-worktree --branch requires a name")?,
        };
        return Ok(WorktreeRequest::Resync {
            cwd,
            dir: call.named_dir(),
            path,
            branch,
        });
    }
    match positional.first().map(String::as_str) {
        Some("create") => {
            if positional.len() != 2 {
                return Err(validation(
                    "usage: fgos worktree create <path> [--branch <name> | --detach] [--base <ref>] [--bare] [--json]",
                ));
            }
            let branch = named_value(&call, "branch", "worktree create --branch requires a name")?;
            let base = named_value(&call, "base", "worktree create --base requires a ref")?;
            if branch.is_some() && truthy(&call, "detach") {
                return Err(CategorisedRefusal::unexpected(
                    "worktree create: --branch and --detach are mutually exclusive",
                ));
            }
            Ok(WorktreeRequest::Create {
                cwd,
                path: positional[1].clone(),
                branch,
                base,
                bare: truthy(&call, "bare"),
            })
        }
        Some("remove") => {
            let usage = "usage: fgos worktree remove <path> [--delete-branch] --delivered-to <ref> [--discard-ignored] [--json] | fgos worktree remove --branch <name> --delivered-to <ref> [--json]";
            let branch = named_value(&call, "branch", "worktree remove --branch requires a name")?;
            if positional.len() != 2 - usize::from(branch.is_some()) {
                return Err(validation(usage));
            }
            let delete_branch = truthy(&call, "delete-branch");
            if branch.is_some() && (delete_branch || call.parsed().flag("discard-ignored").is_some()) {
                return Err(validation(
                    "worktree remove --branch deletes a branch alone; --delete-branch and --discard-ignored go with a <path>",
                ));
            }
            let delivered_to = named_value(
                &call,
                "delivered-to",
                "worktree remove requires --delivered-to <ref>",
            )?
            .ok_or_else(|| validation("worktree remove requires --delivered-to <ref>"))?;
            let discard_ignored = match call.parsed().flag("discard-ignored") {
                None => false,
                Some(FlagValue::One(FlagScalar::Bool)) => true,
                Some(_) => {
                    return Err(CategorisedRefusal::unexpected(
                        "worktree remove --discard-ignored takes no value",
                    ))
                }
            };
            Ok(WorktreeRequest::Remove {
                cwd,
                path: positional.get(1).cloned(),
                branch,
                delete_branch,
                delivered_to,
                discard_ignored,
            })
        }
        Some("targets") => {
            if positional.len() != 1 {
                return Err(validation(
                    "usage: fgos worktree targets [--reap | --repoint] [--json]",
                ));
            }
            let reap = call
                .switch("reap")
                .map_err(CategorisedRefusal::unexpected)?;
            let repoint = call
                .switch("repoint")
                .map_err(CategorisedRefusal::unexpected)?;
            if reap && repoint {
                return Err(validation(
                    "worktree targets takes --reap or --repoint, not both",
                ));
            }
            Ok(WorktreeRequest::Targets { cwd, reap, repoint })
        }
        Some(other) => Err(validation(format!("unknown worktree sub-verb: {other}"))),
        None => Err(validation(
            "worktree requires a sub-verb: create <path> | remove <path> --delivered-to <ref> [--discard-ignored] [--delete-branch] | remove --branch <name> --delivered-to <ref> | targets [--reap | --repoint]",
        )),
    }
}

/// The main checkout of the repository `cwd` sits in (`cwd` itself outside a repository), with the identity its
/// Git port writes as and the machine state root.
struct Context {
    repo_root: PathBuf,
    state_root: PathBuf,
    writer: String,
}

impl Context {
    fn of(cwd: &Path, dir: Option<&str>) -> Result<Self, CategorisedRefusal> {
        let home = fgos_config::machine::home_dir(|key| std::env::var(key).ok());
        let root = resolve_invocation_root(&RootRequest {
            cwd,
            dir,
            policy: RootPolicy::MainCheckout,
            home: home.as_deref(),
        })
        .map_err(|refusal| validation(refusal.message))?
        .root;
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        Ok(Self {
            repo_root: root,
            state_root: fgos_holder_lock::state_root().0,
            writer,
        })
    }
}

/// The refusal a caller sees for a failed checkout operation: a hold that stayed with another process is the
/// `lock-timeout` category. Every other failure is the one no category names, and its message leads with the
/// machine code the land path reports for the same refusal (`worktree-dirty-preserved: <sentence>`), so a caller
/// that reads the code from the printed line finds it.
fn refusal_of(error: Error) -> CategorisedRefusal {
    match error.kind {
        ErrorKind::LockHeld => CategorisedRefusal::new("lock-timeout", error.message),
        _ => {
            let left = error.worktree_path.clone();
            let refusal = CategorisedRefusal::unexpected(error.message);
            let code = super::supervision::worktree_removal_refusal_code(&refusal);
            if code != "unexpected" && refusal.message == code {
                // A failure that names a checkout path came after Git made it (registration or provisioning): it
                // is left in place. One that ran out of time without naming a path proves nothing either way.
                CategorisedRefusal::unexpected(match left {
                    Some(path) => format!(
                        "{code}: the checkout {} was created and left in place, but setting it up did not finish",
                        path.display()
                    ),
                    None if code == "git-timeout" => format!(
                        "{code}: Git ran out of time, so whether any checkout or branch changed is unproven; run `fgos git status`"
                    ),
                    None => format!(
                        "{code}: the worktree operation was refused; no checkout state changed"
                    ),
                })
            } else {
                refusal
            }
        }
    }
}

/// The directory holding the project's linked worktrees (`<project>-worktrees`, beside the main checkout).
fn worktrees_dir(main: &Path) -> Option<PathBuf> {
    fgos_git::root_dir("worktrees", main)
}

/// The path of the declared build directory of `kind` that has one place under a root: `land`, `release`, `seat`.
pub(crate) fn declared_dir(main: &Path, kind: &str) -> PathBuf {
    let directory = fgos_convention::build_directory(kind);
    fgos_git::root_dir(&directory.root, main)
        .unwrap_or_else(|| main.to_path_buf())
        .join(&directory.path)
}

/// The configured budget of the declared build directory of `kind`, from the key its declaration names.
fn declared_budget(main: &Path, kind: &str) -> Option<u64> {
    cleanup_gib(
        main,
        fgos_convention::build_directory(kind)
            .properties
            .get("budgetKey")?,
    )
}

/// A `cleanup.*Gb` key in bytes; its default lives only in the config standard. Unset or zero is `None`
/// (no budget, no floor).
fn cleanup_gib(main: &Path, key: &str) -> Option<u64> {
    fgos_config::provider::effective_value(main, key)
        .ok()
        .flatten()
        .and_then(|value| value.as_u64())
        .filter(|gb| *gb > 0)
        .map(|gb| gb.saturating_mul(1024 * 1024 * 1024))
}

/// Takes the merge slot of the branch a land with no explicit target lands into (the project trunk), waiting not
/// at all; the `Err` is the trim's reported state.
fn hold_land_slot(main: &Path) -> Result<impl Sized, String> {
    let (driver, repo) = fgos_git::GitDriver::open_at(main)
        .map_err(|e| format!("failed: {}", e.cause))?
        .ok_or_else(|| "failed: not a repository".to_owned())?;
    let fgos_git::TrunkFact::Known { trunk, .. } = driver
        .resolve_trunk(&repo, None)
        .map_err(|e| format!("failed: {}", e.cause))?
    else {
        return Err("kept: land target unknown".to_owned());
    };
    let branch = trunk
        .as_str()
        .strip_prefix("refs/heads/")
        .or_else(|| trunk.as_str().strip_prefix("refs/remotes/origin/"))
        .ok_or_else(|| "kept: land target unknown".to_owned())?;
    let dest = fgos_git::RefName::parse(&format!("refs/heads/{branch}"))
        .map_err(|e| format!("failed: {e}"))?;
    driver
        .acquire_merge_slot(&repo, &dest, 0)
        .map_err(|_| "kept: land in progress".to_owned())
}

/// One trim as data. `budget` is the directory's configured budget (before the clamp to the disk size): a size
/// left above it adds `overBudget` and `budget`, and the size itself where the state does not already carry it.
fn trim_json(trim: fgos_distribution::targets::Trim, budget: Option<u64>) -> Value {
    use fgos_distribution::targets::Trim;
    let (mut state, left) = match trim {
        Trim::WithinBudget { bytes } => (
            json!({"state": "within-budget", "bytes": bytes}),
            Some(bytes),
        ),
        Trim::Unmarked { bytes } => (json!({"state": "kept: no CACHEDIR.TAG"}), Some(bytes)),
        Trim::InUse { bytes } => (
            json!({"state": "kept: in-use", "bytes": bytes}),
            Some(bytes),
        ),
        Trim::Trimmed {
            before,
            after,
            removed,
        } => (
            json!({"state": "trimmed", "before": before, "after": after, "removed": removed}),
            Some(after),
        ),
        Trim::Failed(error) => (json!({"state": format!("failed: {error}")}), None),
    };
    if let (Some(left), Some(budget)) = (left, budget) {
        if left > budget {
            state["overBudget"] = json!(true);
            state["budget"] = json!(budget);
            if state.get("after").is_none() {
                state["bytes"] = json!(left);
            }
        }
    }
    state
}

/// Trims every kept cargo target (land, release-check and each head's own) to its effective budget through the
/// targets door, oldest build outputs first, only while no process uses it, and says what happened. Budgets and the
/// floor `cleanup.diskFreeFloorGb` are judged per filesystem (`trim_by_filesystem`): a filesystem under the floor
/// also loses build outputs of the idle lane, head and worktree builds on it, the longest unbuilt first. Each
/// worktree's own build directory is then capped at its own budget, outside those budgets, so many worktrees never
/// shrink the others'. The result carries the land target's state at the top level (what callers already read) plus
/// `releaseTarget`, `gateSeatTargets`, `branchPointTargets`, `headTargets` and `laneTargets` (one `{dir, ...state}` per directory), `otherTargets` and
/// `clamped`; `null` when no kept target exists and no filesystem is under the floor.
pub(crate) fn trim_land_target(main: &Path) -> Value {
    use fgos_distribution::targets::{
        in_use_by_process, lane_dirs, rebuildable_dirs, trim_by_filesystem, trim_to_budget,
        KeptCache,
    };
    let heads = worktrees_dir(main)
        .map(|worktrees| fgos_distribution::targets::head_dirs(&worktrees))
        .unwrap_or_default();
    let head_budget = declared_budget(main, "head");
    let lanes = worktrees_dir(main)
        .map(|worktrees| lane_dirs(&worktrees))
        .unwrap_or_default();
    let lane_budget = declared_budget(main, "lane");
    // The gate-seat and branch-point directories, each under the budget its declaration names.
    let extra: Vec<(&str, PathBuf, Option<u64>)> = [
        ("gateSeatTargets", "gate-seat"),
        ("branchPointTargets", "branch-point"),
    ]
    .into_iter()
    .flat_map(|(field, kind)| {
        let budget = declared_budget(main, kind);
        fgos_distribution::targets::kept_dirs(main, kind)
            .into_iter()
            .map(move |dir| (field, dir, budget))
    })
    .collect();
    let caches: Vec<KeptCache> = ["land", "release"]
        .iter()
        .map(|kind| KeptCache {
            dir: declared_dir(main, kind),
            budget: declared_budget(main, kind),
        })
        .chain(heads.iter().map(|dir| KeptCache {
            dir: dir.clone(),
            budget: head_budget,
        }))
        .chain(extra.iter().map(|(_, dir, budget)| KeptCache {
            dir: dir.clone(),
            budget: *budget,
        }))
        .collect();
    if !caches.iter().any(|cache| cache.dir.is_dir())
        && lanes.is_empty()
        && !super::supervision::below_disk_floor(main)
    {
        return Value::Null;
    }
    // The trim runs under the trunk's merge slot, taken without waiting, so it never races a land in flight. The
    // `pool/<k>` children the retired land gate pool left under the land root are leftovers no land builds into any
    // more: `worktree targets --reap` lists and reaps them; the land root itself stays and is trimmed here.
    let slot = match hold_land_slot(main) {
        Ok(slot) => slot,
        Err(state) => return json!({"state": state}),
    };
    let floor = cleanup_gib(main, "cleanup.diskFreeFloorGb").unwrap_or(0);
    let present: Vec<usize> = (0..caches.len())
        .filter(|i| caches[*i].dir.is_dir())
        .collect();
    let kept: Vec<KeptCache> = present.iter().map(|i| caches[*i].clone()).collect();
    let idle = || {
        worktrees_dir(main).map_or_else(Vec::new, |worktrees| {
            let registered = fgos_run_supervisor::head_request::linked_worktree_roots(main);
            rebuildable_dirs(&worktrees, &registered)
        })
    };
    let done = trim_by_filesystem(
        &kept,
        &idle,
        floor,
        &fgos_process::facts::volume_of,
        &in_use_by_process,
    );
    drop(slot);
    let mut states = vec![Value::Null; caches.len()];
    for (i, trim) in present.into_iter().zip(done.kept) {
        states[i] = trim_json(trim, caches[i].budget);
    }
    let mut states = states.into_iter();
    let mut result = states.next().unwrap_or(Value::Null);
    if result.is_null() {
        result = json!({"state": "absent"});
    }
    result["releaseTarget"] = states.next().unwrap_or(Value::Null);
    let at = |dir: &Path, mut state: Value| {
        state["dir"] = json!(dir);
        state
    };
    result["headTargets"] = Value::Array(
        heads
            .iter()
            .zip(states.by_ref())
            .map(|(dir, state)| at(dir, state))
            .collect(),
    );
    let extra_states: Vec<Value> = states.collect();
    for field in ["gateSeatTargets", "branchPointTargets"] {
        result[field] = Value::Array(
            extra
                .iter()
                .zip(&extra_states)
                .filter(|((named, _, _), _)| *named == field)
                .map(|((_, dir, _), state)| at(dir, state.clone()))
                .collect(),
        );
    }
    // `trim_to_budget` never writes the cargo mark, so scratch a person left here is never cut.
    result["laneTargets"] = Value::Array(
        lanes
            .iter()
            .map(|dir| {
                let budget = lane_budget.unwrap_or(u64::MAX);
                let trim = trim_to_budget(dir, budget, &in_use_by_process);
                at(dir, trim_json(trim, lane_budget))
            })
            .collect(),
    );
    result["otherTargets"] = Value::Array(
        done.others
            .into_iter()
            .map(|(dir, trim)| at(&dir, trim_json(trim, None)))
            .collect(),
    );
    result["clamped"] = Value::Bool(done.clamped);
    result
}

/// The checkout removal of a delivered worktree: what `fgos worktree remove` answers, plus the project's main
/// checkout.
fn remove_delivered(
    cwd: &Path,
    path: &str,
    delivered_to: &str,
    discard_ignored: bool,
    delete_branch: bool,
) -> Result<(Value, PathBuf), CategorisedRefusal> {
    let context = Context::of(cwd, None)?;
    let main = context.repo_root.clone();
    let (state_root, writer) = (context.state_root.clone(), context.writer.clone());
    let removed = fgos_checkout::remove(&RemoveRequest {
        cwd: cwd.to_path_buf(),
        repo_root: context.repo_root,
        state_root: context.state_root,
        writer: context.writer,
        path: PathBuf::from(path),
        delivered_to: delivered_to.to_owned(),
        discard_ignored,
    })
    .map_err(refusal_of)?;
    let mut answer = json!({
        "removed": true,
        "path": removed.path,
        "expectedTip": removed.expected_tip,
        "deliveredTo": removed.delivered_to,
        "deliveredToRef": removed.delivered_to_ref,
        "evidenceDigest": removed.evidence_digest,
        "discardedIgnored": {"files": removed.discarded_files, "bytes": removed.discarded_bytes},
        "branchDeleted": false,
        "branchTip": Value::Null,
    });
    // The checkout is already gone: a branch that is not merged or is claimed stays and is named, never an error.
    if delete_branch {
        match removed.branch.as_deref() {
            None => answer["branchKept"] = json!("detached"),
            Some(branch) => {
                match delete_merged(&main, &state_root, &writer, cwd, branch, delivered_to) {
                    Ok(deleted) => {
                        answer["branchDeleted"] = json!(true);
                        answer["branchTip"] = deleted.tip.into();
                    }
                    Err(error) => answer["branchKept"] = json!(error.message),
                }
            }
        }
    }
    Ok((answer, main))
}

fn delete_merged(
    main: &Path,
    state_root: &Path,
    writer: &str,
    cwd: &Path,
    branch: &str,
    delivered_to: &str,
) -> Result<fgos_checkout::BranchDeleted, Error> {
    fgos_checkout::delete_merged_branch(&fgos_checkout::BranchRequest {
        cwd: cwd.to_path_buf(),
        repo_root: main.to_path_buf(),
        state_root: state_root.to_path_buf(),
        writer: writer.to_owned(),
        branch: branch.to_owned(),
        delivered_to: delivered_to.to_owned(),
    })
}

/// `fgos worktree remove --branch <name>`: one local branch deleted alone; a refusal is the verb's refusal.
fn delete_branch_merged(
    cwd: &Path,
    branch: &str,
    delivered_to: &str,
) -> Result<(Value, PathBuf), CategorisedRefusal> {
    let context = Context::of(cwd, None)?;
    let deleted = delete_merged(
        &context.repo_root,
        &context.state_root,
        &context.writer,
        cwd,
        branch,
        delivered_to,
    )
    .map_err(refusal_of)?;
    let answer = json!({
        "removed": false,
        "branchDeleted": true,
        "branch": deleted.branch,
        "branchTip": deleted.tip,
        "deliveredTo": deleted.delivered_to,
        "deliveredToRef": deleted.delivered_to_ref,
    });
    Ok((answer, context.repo_root))
}

/// `cargo clean --target-dir <dir>`, the one removal of a build directory; run from the main checkout. A project with
/// no `Cargo.toml` there cannot run it, so the marked directory itself is removed.
fn cargo_clean(main: &Path, dir: &Path) -> Result<(), String> {
    if !main.join("Cargo.toml").is_file() {
        return fgos_distribution::targets::remove_marked(dir);
    }
    let output = std::process::Command::new("cargo")
        .current_dir(main)
        .arg("clean")
        .arg("--target-dir")
        .arg(dir)
        .output()
        .map_err(|error| format!("cargo clean could not start: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

/// Frees what a role that is over left behind: the head build directory `head` below the worktrees directory, and the
/// build output of `worktrees`, their own build directories included. A directory that stays is named on stderr and left to the periodic reap.
pub(crate) fn free_role_builds(main: &Path, head: Option<&str>, worktrees: &[PathBuf]) {
    let root = worktrees_dir(main);
    let head = head.and_then(|below| Some(root.as_ref()?.join(below)));
    let done = fgos_distribution::targets::free_builds(
        head.as_deref(),
        root.as_deref(),
        worktrees,
        &fgos_distribution::targets::in_use_by_process,
        &|dir| cargo_clean(main, dir),
    );
    for reaped in done {
        use fgos_distribution::targets::Outcome;
        match reaped.outcome {
            Outcome::Reaped => {}
            Outcome::Kept(why) => eprintln!("{} is kept: {why}", reaped.target.dir.display()),
            Outcome::Failed(why) => eprintln!("{} is kept: {why}", reaped.target.dir.display()),
        }
    }
}

/// Points every linked worktree that still names the old shared build directory at its own, except one a build is
/// running in. A second run finds nothing left to change; a project without such a line is untouched.
fn run_repoint(cwd: &Path) -> Result<Value, CategorisedRefusal> {
    let context = Context::of(cwd, None)?;
    let (mut repointed, mut busy, mut kept) = (Vec::new(), Vec::new(), Vec::new());
    for worktree in fgos_run_supervisor::head_request::linked_worktree_roots(&context.repo_root) {
        if !fgos_checkout::has_shared_cargo_line(&worktree, &context.repo_root) {
            continue;
        }
        if fgos_distribution::targets::build_runs_in(&worktree) {
            busy.push(json!(worktree));
            continue;
        }
        match fgos_checkout::repoint_shared_cargo_line(
            &worktree,
            &context.repo_root,
            &context.state_root,
        ) {
            Ok(true) => repointed.push(json!(worktree)),
            Ok(false) => kept.push(json!({"worktree": worktree, "why": "no own build directory"})),
            Err(error) => kept.push(json!({"worktree": worktree, "why": error.message})),
        }
    }
    Ok(json!({"repointed": repointed, "busy": busy, "kept": kept}))
}

/// Lists the cargo targets, and with `reap` removes the closed lanes' unused ones through `cargo clean`.
fn run_targets(cwd: &Path, reap: bool) -> Result<Value, CategorisedRefusal> {
    let main = Context::of(cwd, None)?.repo_root;
    let worktrees = worktrees_dir(&main)
        .ok_or_else(|| validation("the project root has no parent directory to hold worktrees"))?;
    let registered = fgos_run_supervisor::head_request::linked_worktree_roots(&main);
    let mut targets = fgos_distribution::targets::list(
        &worktrees,
        &declared_dir(&main, "land"),
        &declared_dir(&main, "release"),
        &declared_dir(&main, "seat"),
        &registered,
        &fgos_distribution::targets::in_use_by_process,
    );
    targets.extend(fgos_distribution::targets::kept_caches(
        &main,
        &fgos_distribution::targets::in_use_by_process,
    ));
    let row = |target: &fgos_distribution::targets::Target, outcome: Option<String>| {
        let mut row = json!({
            "dir": target.dir,
            "kind": match target.kind {
                fgos_distribution::targets::TargetKind::Land => "land",
                fgos_distribution::targets::TargetKind::Release => "release",
                fgos_distribution::targets::TargetKind::GateSeat => "gate-seat",
                fgos_distribution::targets::TargetKind::BranchPoint => "branch-point",
                fgos_distribution::targets::TargetKind::Seat => "seat",
                fgos_distribution::targets::TargetKind::Head => "head",
                fgos_distribution::targets::TargetKind::Build => "build",
                fgos_distribution::targets::TargetKind::Worktree
                | fgos_distribution::targets::TargetKind::Lane => "lane",
            },
            "lane": target.lane,
            "laneOpen": target.lane_open,
            "inUse": target.in_use,
        });
        if let Some(outcome) = outcome {
            row["outcome"] = Value::String(outcome);
        }
        row
    };
    if !reap {
        return Ok(json!({"targets": targets.iter().map(|t| row(t, None)).collect::<Vec<_>>()}));
    }
    // A failed worktree listing names nothing, which would make every lane look closed: refuse instead.
    if registered.is_empty() {
        return Err(CategorisedRefusal::unexpected(
            "worktree-listing-empty: no linked worktree could be listed, so no lane can be judged closed",
        ));
    }
    let clean = |dir: &Path| cargo_clean(&main, dir);
    // The default lives in the config standard; an unreadable value or 0 keeps every head (doubt keeps the build).
    let head_idle = fgos_config::provider::effective_value(&main, "cleanup.ttlDays")
        .ok()
        .flatten()
        .and_then(|value| value.as_u64())
        .filter(|days| *days > 0)
        .map_or(std::time::Duration::MAX, |days| {
            std::time::Duration::from_secs(days.saturating_mul(24 * 3600))
        });
    let done = fgos_distribution::targets::reap(targets, head_idle, &clean);
    let rows: Vec<Value> = done
        .iter()
        .map(|reaped| {
            let outcome = match &reaped.outcome {
                fgos_distribution::targets::Outcome::Reaped => "reaped".to_owned(),
                fgos_distribution::targets::Outcome::Kept(why) => format!("kept: {why}"),
                fgos_distribution::targets::Outcome::Failed(error) => format!("failed: {error}"),
            };
            row(&reaped.target, Some(outcome))
        })
        .collect();
    Ok(json!({"targets": rows, "landTarget": trim_land_target(&main)}))
}

fn resynced_json(done: Resynced) -> Value {
    match done.reason {
        Some(reason) => json!({"resynced": done.resynced, "reason": reason}),
        None => json!({
            "resynced": done.resynced,
            "from": done.from,
            "to": done.to,
            "reapplied": done.reapplied,
        }),
    }
}

/// Runs one request; the answer is the JSON `data` of the envelope.
pub fn run(request: &WorktreeRequest) -> Result<Value, CategorisedRefusal> {
    match request {
        WorktreeRequest::Create {
            cwd,
            path,
            branch,
            base,
            bare,
        } => {
            let context = Context::of(cwd, None)?;
            let created = fgos_checkout::create(&CreateRequest {
                cwd: cwd.clone(),
                repo_root: context.repo_root,
                state_root: context.state_root,
                writer: context.writer,
                path: resolve_path(path, cwd),
                branch: branch.clone(),
                base: base.clone(),
                provision: if *bare {
                    Provision::None
                } else {
                    Provision::Full
                },
                disposable: false,
                wait_ms: None,
            })
            .map_err(refusal_of)?;
            serde_json::to_value(&created.handle)
                .map_err(|error| CategorisedRefusal::unexpected(error.to_string()))
        }
        WorktreeRequest::Remove {
            cwd,
            path,
            branch,
            delete_branch,
            delivered_to,
            discard_ignored,
        } => match path {
            Some(path) => {
                let (mut answer, main) =
                    remove_delivered(cwd, path, delivered_to, *discard_ignored, *delete_branch)?;
                // A delivered removal is where a land used to end: the shared land target is trimmed here when it
                // is over its budget and idle. The trim never fails the removal; its result is part of the answer.
                answer["landTarget"] = trim_land_target(&main);
                Ok(answer)
            }
            None => {
                let name = branch.as_deref().unwrap_or_default();
                let (deleted, _) = delete_branch_merged(cwd, name, delivered_to)?;
                Ok(deleted)
            }
        },
        WorktreeRequest::Targets { cwd, reap, repoint } => match repoint {
            true => run_repoint(cwd),
            false => run_targets(cwd, *reap),
        },
        WorktreeRequest::Resync {
            cwd,
            dir,
            path,
            branch,
        } => {
            let worktree = path
                .as_deref()
                .map_or_else(|| cwd.clone(), |path| resolve_path(path, cwd));
            let context = Context::of(&worktree, dir.as_deref())?;
            fgos_checkout::resync(&ResyncRequest {
                repo_root: context.repo_root,
                state_root: context.state_root,
                writer: context.writer,
                worktree,
                branch: branch.clone(),
            })
            .map(resynced_json)
            .map_err(refusal_of)
        }
    }
}

/// The provider of the three worktree operations.
pub struct WorktreeProvider {
    descriptor: ProviderDescriptor,
}

impl WorktreeProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for WorktreeProvider {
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
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request
                .input
                .downcast_ref::<WorktreeRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not WorktreeRequest".into())
                })?;
            let output: Box<dyn std::any::Any + Send> = match run(request) {
                Ok(data) => Box::new(data),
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

    fn git_refusal(text: &str) -> Error {
        Error {
            kind: ErrorKind::Git,
            message: text.to_owned(),
            worktree_path: None,
            command: None,
            details: Box::default(),
        }
    }

    // The Git port's bare code used to print as a line with no code the caller could read, which the session
    // forwarder reported as `host-output-unreadable`; the one mapping the land path uses now names it.
    #[test]
    fn a_dirty_worktree_refusal_leads_with_worktree_dirty_preserved() {
        let refusal = refusal_of(git_refusal("worktree-dirty-preserved"));
        assert!(
            refusal.message.starts_with("worktree-dirty-preserved: "),
            "{}",
            refusal.message
        );
        assert_eq!(
            super::super::supervision::worktree_removal_refusal_code(&refusal),
            "worktree-dirty-preserved"
        );
    }

    // A provisioning step that ran out of time after Git made the checkout used to print "no checkout state
    // changed" while the checkout stood on disk; no other test reads the message of a failure that names a path.
    #[test]
    fn a_coded_refusal_after_the_checkout_exists_says_the_checkout_was_left_in_place() {
        let refusal = refusal_of(Error {
            worktree_path: Some(PathBuf::from("/w/probe")),
            ..git_refusal("git-timeout")
        });
        assert_eq!(
            refusal.message,
            "git-timeout: the checkout /w/probe was created and left in place, but setting it up did not finish"
        );
    }

    // A create that ran out of time after `git worktree add` can carry no path when the registration could not be
    // read; the case above only covers a named path, and no other test reads the message of an unnamed timeout.
    #[test]
    fn a_timeout_that_names_no_checkout_says_the_state_is_unproven_and_never_unchanged() {
        let refusal = refusal_of(git_refusal("git-timeout"));
        assert_eq!(
            refusal.message,
            "git-timeout: Git ran out of time, so whether any checkout or branch changed is unproven; run `fgos git status`"
        );
        assert_eq!(
            super::super::supervision::worktree_removal_refusal_code(&refusal),
            "git-timeout"
        );
    }

    #[test]
    fn a_held_admin_lock_stays_the_lock_timeout_category() {
        let held = Error {
            kind: ErrorKind::LockHeld,
            ..git_refusal("worktree admin is held by another process")
        };
        assert_eq!(refusal_of(held).category, "lock-timeout");
    }

    #[test]
    fn a_refusal_with_no_code_keeps_its_own_text() {
        let refusal = refusal_of(git_refusal("setting aside .env: No such file or directory"));
        assert_eq!(
            refusal.message,
            "setting aside .env: No such file or directory"
        );
        assert_eq!(
            super::super::supervision::worktree_removal_refusal_code(&refusal),
            "unexpected"
        );
    }
}

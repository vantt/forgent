//! The host provider behind `fgos events sync|status|seal|export|declare-lost|revert-conversion|rebuild`: it opens the clone's store
//! through the one door (`fgos_store_open`), runs the one operation the verb names and shapes the answer. It decides
//! nothing about the store: sealing, publishing, status and export are the store's; the `store` config section is the
//! config crate's; the main checkout is Git's.
//!
//! A detached seal or publish child (`detached`, the registry's `storeChild` shapes) reads its repository
//! through the same door but never creates a state root its owner tore down: a root that is gone answers
//! `{ skipped: "state root gone" }` and stays gone. A child whose read raced another process writing the
//! repository's config answers `{ skipped: "repository config changing" }`: nobody waits for it and the next trigger
//! redoes its work.
//!
//! A clone whose store is still in the form of files is refused as `store-not-converted`; `revert-conversion` is the
//! way back from the database to that form.
//!
//! Failures keep the Node CLI's text and exit: a verb's own validation is a categorised refusal (exit 4), every
//! other failure prints `fgos: <message>` and exits with the table's unexpected status. A failed child leaves one
//! `store-child` record through the invocation doors, whatever failed.

use std::borrow::Cow;
use std::future::Future;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;

use fgos_config::snapshot::SnapshotError;
use fgos_config::store::{ReadError, StoreConfig};
use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_git::{OperationError, RepoHandle};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use fgos_store_core::{
    error::{Error as StoreError, ErrorCode},
    ledger::LedgerId,
};
use fgos_store_open::{
    is_config_race, refspec, OpenError, OpenStore, ResolveError, Sealed, SyncRequest, Synced,
};
use serde_json::{json, Value};

use super::store_host;

pub const SYNC_OPERATION_ID: &str = "store.sync";
pub const STATUS_OPERATION_ID: &str = "store.status";
pub const SEAL_OPERATION_ID: &str = "store.seal";
pub const EXPORT_OPERATION_ID: &str = "store.export";

pub const REVERT_OPERATION_ID: &str = "store.revert-conversion";
pub const DECLARE_LOST_OPERATION_ID: &str = "store.declare-lost";
pub const REBUILD_OPERATION_ID: &str = "store.rebuild";

pub const AVAILABLE_SUBCOMMANDS: &[&str] = &[
    "sync",
    "status",
    "seal",
    "export",
    "declare-lost",
    "revert-conversion",
    "rebuild",
];

const fn descriptor(
    id: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(id),
        operation_id: OperationId::from_static(id),
        component_class: Cow::Borrowed("store"),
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

pub const SYNC_DESCRIPTOR: ProviderDescriptor = descriptor(
    SYNC_OPERATION_ID,
    "store.sync.request",
    "store.sync.outcome",
);
pub const STATUS_DESCRIPTOR: ProviderDescriptor = descriptor(
    STATUS_OPERATION_ID,
    "store.status.request",
    "store.status.outcome",
);
pub const SEAL_DESCRIPTOR: ProviderDescriptor = descriptor(
    SEAL_OPERATION_ID,
    "store.seal.request",
    "store.seal.outcome",
);
pub const EXPORT_DESCRIPTOR: ProviderDescriptor = descriptor(
    EXPORT_OPERATION_ID,
    "store.export.request",
    "store.export.outcome",
);
pub const REVERT_DESCRIPTOR: ProviderDescriptor = descriptor(
    REVERT_OPERATION_ID,
    "store.revert-conversion.request",
    "store.revert-conversion.outcome",
);
pub const REBUILD_DESCRIPTOR: ProviderDescriptor = descriptor(
    REBUILD_OPERATION_ID,
    "store.rebuild.request",
    "store.rebuild.outcome",
);

pub const DECLARE_LOST_DESCRIPTOR: ProviderDescriptor = descriptor(
    DECLARE_LOST_OPERATION_ID,
    "store.declare-lost.request",
    "store.declare-lost.outcome",
);

/// What the caller asked `fgos events` for. A flag the call did not name is `None`/`false`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verb {
    Sync {
        remote: Option<String>,
        no_push: bool,
        opportunistic: bool,
    },
    Status {
        remote: Option<String>,
    },
    Seal {
        stream: Option<String>,
        history: Option<String>,
    },
    Export {
        out: Option<String>,
        stream: Option<String>,
        since: Option<String>,
    },
    /// The clone whose numbers from `from` on will never arrive, and why.
    DeclareLost {
        clone: Option<String>,
        from: Option<String>,
        reason: Option<String>,
    },
    /// The way back from the database; with `release_hold` it only removes the marker a way back left.
    RevertConversion {
        release_hold: bool,
    },
    /// Fills a new database for a store whose database is gone or damaged; the old files are kept.
    Rebuild,
}

/// `root`: the project the verb runs for. `detached`: the call is a seal or publish child.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventsRequest {
    pub root: PathBuf,
    pub verb: Verb,
    pub detached: bool,
}

impl EventsRequest {
    /// The operation (and so the authority policy) the request runs under.
    pub fn operation_id(&self) -> &'static str {
        match self.verb {
            Verb::Sync { .. } => SYNC_OPERATION_ID,
            Verb::Status { .. } => STATUS_OPERATION_ID,
            Verb::Seal { .. } => SEAL_OPERATION_ID,
            Verb::Export { .. } => EXPORT_OPERATION_ID,
            Verb::DeclareLost { .. } => DECLARE_LOST_OPERATION_ID,
            Verb::RevertConversion { .. } => REVERT_OPERATION_ID,
            Verb::Rebuild => REBUILD_OPERATION_ID,
        }
    }
}

/// The process facts a request reads: the state root, and the environment the config door reads.
pub struct Environment<'a> {
    pub state_root: PathBuf,
    pub lookup: &'a dyn Fn(&str) -> Option<String>,
}

/// A refusal plus the typed fact the answer needs: whether the failure was a read that raced a config write. The
/// fact comes from the store's code (or the raw Git operation error), never from the refusal's text.
#[derive(Debug)]
struct Refused {
    refusal: CategorisedRefusal,
    config_raced: bool,
}

impl std::ops::Deref for Refused {
    type Target = CategorisedRefusal;
    fn deref(&self) -> &CategorisedRefusal {
        &self.refusal
    }
}

impl From<CategorisedRefusal> for Refused {
    fn from(refusal: CategorisedRefusal) -> Self {
        Self {
            refusal,
            config_raced: false,
        }
    }
}

fn validation(message: impl Into<String>) -> Refused {
    CategorisedRefusal::new("validation", message).into()
}

fn failed(message: impl Into<String>) -> Refused {
    CategorisedRefusal::unexpected(message).into()
}

fn store_failure(error: StoreError) -> Refused {
    let config_raced = error.code == ErrorCode::StoreConfigRaced;
    Refused {
        config_raced,
        ..failed(error.to_string())
    }
}

/// A Git operation's refusal with every field the driver reports, as one JSON line: the text the Node addon
/// raises for it, so a caller reads the same message from either door.
pub(crate) fn operation_failure(e: &OperationError) -> String {
    json!({"code": e.code, "cause": e.cause, "retryable": e.retryable, "operationId": e.operation_id, "receipt": e.receipt, "exitCode": e.exit_code, "signal": e.signal, "stderr": e.stderr, "detail": e.detail}).to_string()
}

/// What a refusal to build a store's authority says: the code, the driver's JSON line, or the machine id's text.
pub(crate) fn resolve_message(error: &ResolveError) -> String {
    match error {
        ResolveError::StateRootGone | ResolveError::NoRepository => error.code(),
        ResolveError::Git(e) => operation_failure(e),
        ResolveError::Machine(e) => e.to_string(),
    }
}

fn resolve_failure(error: ResolveError) -> Refused {
    let config_raced = matches!(&error, ResolveError::Git(e) if is_config_race(&e.cause));
    Refused {
        config_raced,
        ..failed(resolve_message(&error))
    }
}

/// What a config the `events` verbs refuse says: the section's own rule, or the refusal of a config file.
pub(crate) fn config_message(error: ReadError) -> String {
    match error {
        ReadError::HomeUnset => fgos_config::machine::HOME_UNSET_ID.to_owned(),
        ReadError::Invalid(invalid) => invalid.to_string(),
        ReadError::Snapshot(SnapshotError::Refused(list)) => format!(
            "store-config: {}",
            list.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        ),
        ReadError::Snapshot(SnapshotError::Io(io)) => format!("store-config: {io}"),
    }
}

fn config_failure(error: ReadError) -> Refused {
    failed(config_message(error))
}

/// What a detached child answers when the state root it was started for is gone.
fn state_root_gone() -> Value {
    json!({"skipped": "state root gone"})
}

/// One resolved clone: what every operation of the verb needs. The diagnostic facts are not part of it: they scan the
/// whole Git ledger, so only the verbs that report status read them (`facts_of`).
struct Open {
    driver: std::sync::Arc<fgos_git::GitDriver>,
    repo: std::sync::Arc<RepoHandle>,
    root: PathBuf,
    trusted_main: PathBuf,
    config: StoreConfig,
    /// The remote the verb acts on.
    remote: String,
}

/// What `open` found: a detached child whose state root is gone, or the clone.
#[allow(clippy::large_enum_variant)]
enum Opened {
    Gone,
    Ready(Box<Open>),
}

/// The clone of the project at `root`, in the order the Node CLI reads it: the state root a detached child must find,
/// the main checkout, the repository, the `store` section (strict: a refused file is an error here), the publication
/// remote's mappings, then the machine id.
fn open(
    root: &Path,
    detached: bool,
    remote: Option<&str>,
    env: &Environment,
) -> Result<Opened, Refused> {
    let state = env.state_root.as_path();
    let hint = resolve_invocation_root(&RootRequest {
        cwd: root,
        dir: None,
        policy: RootPolicy::MainCheckout,
        home: None,
    })
    .map_err(|refusal| failed(refusal.message))?
    .root;
    let repo = match fgos_store_open::resolve_repo(root, state, &hint, detached) {
        Ok((_, repo)) => repo,
        Err(ResolveError::StateRootGone) => return Ok(Opened::Gone),
        Err(other) => return Err(resolve_failure(other)),
    };
    let trusted_main = repo.trusted_main_root().to_path_buf();
    let config =
        StoreConfig::read_project(&trusted_main, env.lookup, true).map_err(config_failure)?;
    let remote = remote.map_or_else(|| config.remote.clone(), str::to_owned);
    refspec::mappings(&config.remote).map_err(store_failure)?;
    let resolved = match fgos_store_open::resolve(root, state, &trusted_main, detached) {
        Ok(resolved) => resolved,
        Err(ResolveError::StateRootGone) => return Ok(Opened::Gone),
        Err(other) => return Err(resolve_failure(other)),
    };
    Ok(Opened::Ready(Box::new(Open {
        driver: resolved.driver,
        repo: resolved.repo,
        root: root.to_owned(),
        trusted_main,
        config,
        remote,
    })))
}

/// The store of the resolved clone, on the state root the request reads.
fn store_of(open: &Open, env: &Environment, writing: bool) -> Result<OpenStore, Refused> {
    let mut setup = store_host::setup().map_err(store_failure)?;
    setup.state_root = Some(env.state_root.clone());
    let store = if writing {
        fgos_store_open::open_for_writing(&open.root, setup, fgos_store_open::Writer::named("fgos"))
    } else {
        fgos_store_open::open_for_reading(&open.root, setup)
    }
    .map_err(open_refusal)?;
    store.ok_or_else(|| failed(ErrorCode::StoreNoRepository.to_string()))
}

fn open_refusal(error: OpenError) -> Refused {
    match error {
        OpenError::NeedsRebuild(e) | OpenError::Failed(e) => store_failure(e),
        other => failed(other.to_string()),
    }
}

/// The diagnostic facts of the verb's remote: a whole-ledger read, so only `events status` and an explicit sync
/// (which reports status) pay it.
fn facts_of(open: &Open, env: &Environment) -> Result<Value, Refused> {
    fgos_store_open::facts(&open.driver, &open.repo, &env.state_root, &open.remote)
        .map_err(store_failure)
}

fn synced_json(result: Synced) -> Value {
    json!({"mirrorsChanged": result.mirrors_changed, "warnings": result.warnings, "busy": result.busy})
}

fn sealed_json(result: Sealed) -> Value {
    json!({"segments": result.segments, "busy": result.busy, "lastSeq": result.last_seq, "checkpointError": result.checkpoint_error})
}

fn ensure_platform() -> Result<(), Refused> {
    if fgos_store_open::platform_supported() {
        Ok(())
    } else {
        Err(failed(fgos_store_open::UNSUPPORTED_PLATFORM))
    }
}

fn status_of(store: &OpenStore, remote: &str) -> Result<Value, Refused> {
    store.status(remote).map_err(store_failure)
}

/// An explicit sync reads the facts, waits for a publisher and answers the status; an opportunistic one leaves when
/// another process publishes.
fn sync_verb(
    open: &Open,
    no_push: bool,
    opportunistic: bool,
    env: &Environment,
) -> Result<Value, Refused> {
    let mut store = store_of(open, env, true)?;
    let request = SyncRequest {
        remote: &open.remote,
        no_push,
        opportunistic,
    };
    if !opportunistic {
        facts_of(open, env)?;
        let mut answer = synced_json(store.sync(request).map_err(store_failure)?);
        answer["status"] = status_of(&store, &open.remote)?;
        return Ok(answer);
    }
    // The background publish of a command's end trigger returns no status (it walks every ref and nobody reads
    // it) and answers a failed attempt as `{ error }` when the sync itself persisted that attempt, which
    // `store-incidents` and `events status` read. A failure before the sync could record its attempt (a
    // refused lock directory) is the child's error.
    let started_sec = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    match store.sync(request) {
        Ok(result) => Ok(synced_json(result)),
        Err(error) => {
            let recorded = store.sync_record().map_err(store_failure)?.time >= started_sec;
            if recorded {
                Ok(json!({"error": error.code.to_string()}))
            } else {
                Err(store_failure(error))
            }
        }
    }
}

fn status_verb(open: &Open, env: &Environment) -> Result<Value, Refused> {
    let mut answer = status_of(&store_of(open, env, false)?, &open.remote)?;
    let facts = &facts_of(open, env)?;
    let strings = |key: &str| -> Vec<&str> {
        facts[key]
            .as_array()
            .map(|all| all.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    };
    let fetched = strings("fetchRefspecs");
    let refspec_missing = facts["remoteFact"]["configured"] == json!(true)
        && strings("expectedFetchRefspecs")
            .iter()
            .any(|expected| !fetched.contains(expected));
    answer["remote"] = json!(open.remote);
    answer["remoteUrl"] = facts["remoteFact"]["url"].clone();
    answer["refspecMissing"] = json!(refspec_missing);
    answer["facts"] = facts.clone();
    Ok(answer)
}

/// `path.resolve` without the file system: `.` and `..` are folded away, a relative path starts at `base`.
fn resolve_lexically(base: &Path, path: &Path) -> PathBuf {
    let mut out = if path.is_absolute() {
        PathBuf::new()
    } else {
        base.to_path_buf()
    };
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `--history` is accepted and checked for the callers of the older form; a seal of the database reads no history
/// checkpoint.
fn seal_verb(
    open: &Open,
    env: &Environment,
    stream: &LedgerId,
    history: Option<&str>,
) -> Result<Value, Refused> {
    let cache_dir = format!(
        "{}{}",
        open.trusted_main.join(".fgos").join("cache").display(),
        std::path::MAIN_SEPARATOR
    );
    if let Some(history) = history {
        let given = Path::new(history);
        let resolved = resolve_lexically(&open.trusted_main, given);
        if !given.is_absolute() || !resolved.to_string_lossy().starts_with(&cache_dir) {
            return Err(history_refusal(&cache_dir));
        }
    }
    match store_of(open, env, true)?.seal(Some(stream), &open.config.remote, false) {
        Ok(sealed) => Ok(sealed_json(sealed)),
        // Still busy after the bounded wait: the holder, or the next seal, takes what is left.
        Err(error) if error.code == ErrorCode::StoreLockTimeout => Ok(json!({"busy": true})),
        Err(error) => Err(store_failure(error)),
    }
}

fn history_refusal(cache_dir: &str) -> Refused {
    validation(format!(
        "events seal --history must be a file under {cache_dir}"
    ))
}

fn export_verb(
    open: &Open,
    env: &Environment,
    out: &str,
    stream: Option<&str>,
    since: Option<&str>,
) -> Result<Value, Refused> {
    if let Some(text) = since {
        serde_json::from_str::<Value>(text)
            .map_err(|_| validation("events export --since must be a cursor as JSON"))?;
    }
    let out = resolve_lexically(&open.root, Path::new(out));
    let ledger = stream
        .map(LedgerId::parse)
        .transpose()
        .map_err(store_failure)?;
    store_of(open, env, false)?
        .export(ledger.as_ref().map(std::slice::from_ref), since, &out)
        .map_err(store_failure)
}

/// Runs one request: its own validation first, then the store. A detached child is background work nobody waits
/// for and whose work is durable (the next trigger seals or publishes), so a read that raced a config write is a
/// skipped run, not a fault; a foreground call still reports it.
pub fn answer(request: &EventsRequest, env: &Environment) -> Result<Value, CategorisedRefusal> {
    skip_a_raced_read(request.detached, run(request, env))
}

fn skip_a_raced_read(
    detached: bool,
    result: Result<Value, Refused>,
) -> Result<Value, CategorisedRefusal> {
    match result {
        Err(failure) if detached && failure.config_raced => {
            Ok(json!({"skipped": "repository config changing"}))
        }
        other => other.map_err(|failure| failure.refusal),
    }
}

fn revert_verb(root: &Path, release_hold: bool, env: &Environment) -> Result<Value, Refused> {
    let door = |e: fgos_store_open::OpenError| failed(e.to_string());
    let state = env.state_root.as_path();
    if release_hold {
        let released = fgos_store_open::release_hold(root, Some(state)).map_err(door)?;
        return Ok(json!({"released": released}));
    }
    let mut setup = store_host::setup().map_err(|e| failed(e.to_string()))?;
    setup.state_root = Some(env.state_root.clone());
    let back = fgos_store_open::revert_conversion(root, setup, crate::REF_FAMILIES, &mut |_| ())
        .map_err(door)?;
    Ok(json!({
        "pushed": back.pushed,
        "open": back.open,
        "setAside": back.set_aside,
        "leftChains": back.left_chains,
        "unreadableByPreviousRelease": back.unreadable,
        "windowLedgersLeft": back.windows_left,
    }))
}

fn rebuild_verb(root: &Path, env: &Environment) -> Result<Value, Refused> {
    let mut setup = store_host::setup().map_err(store_failure)?;
    setup.state_root = Some(env.state_root.clone());
    let rebuilt = fgos_store_open::rebuild(root, setup, fgos_store_open::Writer::named("fgos"))
        .map_err(open_refusal)?
        .ok_or_else(|| failed(ErrorCode::StoreNoRepository.to_string()))?;
    let pulled = rebuilt.pulled;
    Ok(json!({
        "cloneId": rebuilt.clone_id,
        "events": pulled.stored,
        "setAside": pulled.set_aside.len(),
        "skipped": pulled.skipped.iter().map(|s| format!("{}: {}: {}", s.writer, s.code, s.detail)).collect::<Vec<_>>(),
        "kept": rebuilt.aside,
        "warnings": rebuilt.warnings,
    }))
}

fn run(request: &EventsRequest, env: &Environment) -> Result<Value, Refused> {
    match &request.verb {
        Verb::Rebuild => {
            ensure_platform()?;
            rebuild_verb(&request.root, env)
        }
        Verb::RevertConversion { release_hold } => {
            ensure_platform()?;
            revert_verb(&request.root, *release_hold, env)
        }
        Verb::DeclareLost {
            clone,
            from,
            reason,
        } => {
            let usage = || {
                validation("events declare-lost needs <clone-id> --from <number> --reason <text>")
            };
            let (Some(clone), Some(from), Some(reason)) = (clone, from, reason) else {
                return Err(usage());
            };
            let from = from.parse().map_err(|_| usage())?;
            ensure_platform()?;
            let open = match open(&request.root, request.detached, None, env)? {
                Opened::Ready(open) => *open,
                Opened::Gone => return Ok(state_root_gone()),
            };
            let declared = store_of(&open, env, true)?
                .declare_lost(clone, from, reason)
                .map_err(store_failure)?;
            Ok(json!({"declared": declared}))
        }
        Verb::Seal { stream, history } => {
            let stream = stream
                .as_deref()
                .filter(|name| is_ledger_name(name))
                .ok_or_else(|| validation("events seal requires --stream <name>"))?;
            ensure_platform()?;
            let open = match open(&request.root, request.detached, None, env)? {
                Opened::Ready(open) => *open,
                Opened::Gone => return Ok(state_root_gone()),
            };
            let stream = LedgerId::parse(stream).map_err(store_failure)?;
            seal_verb(&open, env, &stream, history.as_deref())
        }
        Verb::Export { out, stream, since } => {
            let out = out
                .as_deref()
                .filter(|out| !out.is_empty())
                .ok_or_else(|| failed("events export requires --out <dir>"))?;
            if stream.is_none() && since.is_none() {
                return Err(validation(
                    "events export needs a bound: --stream <name> or --since <cursor json>",
                ));
            }
            ensure_platform()?;
            let open = match open(&request.root, request.detached, None, env)? {
                Opened::Ready(open) => *open,
                Opened::Gone => return Ok(state_root_gone()),
            };
            export_verb(&open, env, out, stream.as_deref(), since.as_deref())
        }
        Verb::Sync {
            remote,
            no_push,
            opportunistic,
        } => {
            ensure_platform()?;
            match open(&request.root, request.detached, remote.as_deref(), env)? {
                Opened::Ready(open) => sync_verb(&open, *no_push, *opportunistic, env),
                Opened::Gone => Ok(state_root_gone()),
            }
        }
        Verb::Status { remote } => {
            ensure_platform()?;
            let open = match open(&request.root, request.detached, remote.as_deref(), env)? {
                Opened::Ready(open) => *open,
                Opened::Gone => return Ok(state_root_gone()),
            };
            status_verb(&open, env)
        }
    }
}

/// A stream a seal accepts: the id of a ledger the store keeps, `project` or `project:<name>`.
fn is_ledger_name(name: &str) -> bool {
    LedgerId::parse(name).is_ok_and(|ledger| ledger.is_project())
}

/// The provider of the six operations.
pub struct EventsProvider {
    descriptor: ProviderDescriptor,
}

impl EventsProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for EventsProvider {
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
                .downcast_ref::<EventsRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not EventsRequest".into())
                })?;
            let lookup = |key: &str| std::env::var(key).ok();
            let env = Environment {
                state_root: fgos_holder_lock::state_root().0,
                lookup: &lookup,
            };
            let output: Box<dyn std::any::Any + Send> = match answer(request, &env) {
                Ok(data) => Box::new(JsonOutcome(data)),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor().outcome_contract.clone(),
                output,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg_attr(not(unix), allow(unused_imports))]
    use std::process::Command;

    fn none(_: &str) -> Option<String> {
        None
    }

    fn request(verb: Verb, root: &Path, detached: bool) -> EventsRequest {
        EventsRequest {
            root: root.to_path_buf(),
            verb,
            detached,
        }
    }

    fn tempdir(name: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir().join(format!(
            "fgos-events-wiring-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn refusal_of(result: Result<Value, CategorisedRefusal>) -> CategorisedRefusal {
        result.expect_err("the request is refused")
    }

    #[test]
    fn a_seal_accepts_the_id_of_a_ledger_the_store_keeps() {
        for ok in ["project", "project:questions", "project:work-item"] {
            assert!(is_ledger_name(ok), "{ok}");
        }
        for bad in ["", "Bad_1", "a b", "a:b", "project:", "local", "branch:x"] {
            assert!(!is_ledger_name(bad), "{bad}");
        }
    }

    #[test]
    fn a_seal_without_a_valid_stream_is_a_validation_refusal_before_any_store_is_read() {
        let root = tempdir("seal-invalid");
        let env = Environment {
            state_root: root.join("state"),
            lookup: &none,
        };
        for stream in [None, Some("Bad_1".to_owned())] {
            let seal = request(
                Verb::Seal {
                    stream,
                    history: None,
                },
                &root,
                true,
            );
            let refusal = refusal_of(answer(&seal, &env));
            assert_eq!(refusal.category, "validation");
            assert_eq!(refusal.message, "events seal requires --stream <name>");
        }
        assert!(
            !root.join("state").exists(),
            "a refusal creates no state root"
        );
    }

    #[test]
    fn an_export_without_a_destination_fails_as_the_node_cli_does() {
        let root = tempdir("export-out");
        let env = Environment {
            state_root: root.join("state"),
            lookup: &none,
        };
        for out in [None, Some(String::new())] {
            let export = request(
                Verb::Export {
                    out,
                    stream: None,
                    since: None,
                },
                &root,
                false,
            );
            let refusal = refusal_of(answer(&export, &env));
            assert_eq!(refusal.category, "unexpected");
            assert_eq!(refusal.message, "events export requires --out <dir>");
            assert_eq!(
                refusal.exit_code(),
                fgos_host_runtime::exit_codes::unexpected()
            );
        }
    }

    #[test]
    fn an_export_without_a_bound_is_refused_with_the_bounded_forms() {
        let root = tempdir("export-bound");
        let env = Environment {
            state_root: root.join("state"),
            lookup: &none,
        };
        let export = request(
            Verb::Export {
                out: Some("out".into()),
                stream: None,
                since: None,
            },
            &root,
            false,
        );
        let refusal = refusal_of(answer(&export, &env));
        assert_eq!(refusal.category, "validation");
        assert!(refusal.message.contains("--stream <name> or --since"));
        assert!(!root.join("state").exists() && !root.join("out").exists());
    }

    #[test]
    fn a_relative_path_is_resolved_against_the_project_and_dots_are_folded() {
        let base = Path::new("/p/repo");
        assert_eq!(
            resolve_lexically(base, Path::new("out/./x/../y")),
            Path::new("/p/repo/out/y")
        );
        assert_eq!(
            resolve_lexically(base, Path::new("/a/b/../c")),
            Path::new("/a/c")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_detached_child_whose_state_root_is_gone_skips_and_leaves_the_root_gone() {
        let root = tempdir("gone");
        let state = root.join("state");
        let env = Environment {
            state_root: state.clone(),
            lookup: &none,
        };
        for verb in [
            Verb::Seal {
                stream: Some("project".into()),
                history: None,
            },
            Verb::Sync {
                remote: None,
                no_push: false,
                opportunistic: true,
            },
        ] {
            let call = request(verb, &root, true);
            assert_eq!(answer(&call, &env).unwrap(), state_root_gone());
            assert!(!state.exists(), "the child never rebuilds the root");
        }
    }

    #[test]
    fn a_detached_child_that_raced_a_config_write_skips_and_a_foreground_call_still_fails() {
        // Both shapes the race reaches the verb in: the resolve door's operation error and the store's.
        let git = || OperationError {
            code: fgos_git::ResultCode::Refused,
            cause: fgos_store_open::CONFIG_CHANGED_DURING_READ.into(),
            retryable: false,
            operation_id: None,
            receipt: None,
            exit_code: None,
            signal: None,
            stderr: Vec::new(),
            detail: None,
        };
        let shapes = || {
            [
                resolve_failure(ResolveError::Git(git())),
                store_failure(StoreError::new(
                    ErrorCode::StoreConfigRaced,
                    "Git: a cause text that no longer matters",
                )),
            ]
        };
        for refusal in shapes() {
            assert_eq!(
                skip_a_raced_read(true, Err(refusal)).unwrap(),
                json!({"skipped": "repository config changing"})
            );
        }
        for refusal in shapes() {
            assert!(skip_a_raced_read(false, Err(refusal)).is_err());
        }
        assert!(skip_a_raced_read(true, Err(failed("store-no-repository"))).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_foreground_call_in_no_repository_names_the_missing_repository() {
        let root = tempdir("norepo");
        let env = Environment {
            state_root: root.join("state"),
            lookup: &none,
        };
        let status = request(Verb::Status { remote: None }, &root, false);
        assert_eq!(
            refusal_of(answer(&status, &env)).message,
            "store-no-repository"
        );
    }

    #[cfg(target_os = "linux")]
    fn repository(name: &str) -> (PathBuf, PathBuf) {
        let root = tempdir(name);
        let repo = root.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        for args in [
            vec!["init", "-q", "-b", "main"],
            vec!["config", "user.name", "t"],
            vec!["config", "user.email", "t@example.com"],
        ] {
            assert!(Command::new("git")
                .args(&args)
                .current_dir(&repo)
                .status()
                .unwrap()
                .success());
        }
        // The machine id the Identity component mints for every project the setup prepared.
        let state = root.join("state");
        std::fs::create_dir_all(&state).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_identity::machine::mint(&state, "testbox").unwrap();
        (state, repo)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn status_of_a_fresh_repository_adds_the_remote_and_the_facts_to_the_crate_status() {
        let (state, repo) = repository("status");
        let lookup = |key: &str| (key == "HOME").then(|| repo.to_string_lossy().into_owned());
        let env = Environment {
            state_root: state,
            lookup: &lookup,
        };
        let data = answer(&request(Verb::Status { remote: None }, &repo, false), &env).unwrap();
        for key in [
            "streams",
            "integrityErrors",
            "remote",
            "remoteUrl",
            "refspecMissing",
            "facts",
        ] {
            assert!(data.get(key).is_some(), "status carries {key}: {data}");
        }
        assert_eq!(data["remote"], json!("origin"));
        assert_eq!(data["remoteUrl"], Value::Null);
        assert_eq!(data["refspecMissing"], json!(false));
        assert_eq!(data["facts"]["remote"], json!("origin"));
    }

    /// No other test reaches the opportunistic child's order: it must hold the seal lock before it reads anything a
    /// whole-ledger scan would. A corrupt retained Git chain fails the facts (`git-wal-unreadable`), so the old order,
    /// facts first, would fail here; the child that finds the lock held answers busy instead.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_opportunistic_sync_whose_seal_lock_is_held_answers_busy_without_reading_the_facts() {
        use std::os::unix::fs::PermissionsExt;
        let (state, repo) = repository("busy");
        let lookup = |key: &str| (key == "HOME").then(|| repo.to_string_lossy().into_owned());
        let env = Environment {
            state_root: state,
            lookup: &lookup,
        };
        let git = repo.join(".git");
        let layout = fgos_store_open::Layout::new(&git).unwrap();
        fgos_store_open::prepare_directories(&layout).unwrap();
        let corrupt = git.join("fgos/git/operations/corrupt");
        std::fs::create_dir_all(&corrupt).unwrap();
        std::fs::create_dir_all(git.join("fgos/git/compacted")).unwrap();
        for dir in [
            git.join("fgos/git"),
            git.join("fgos/git/operations"),
            git.join("fgos/git/compacted"),
        ] {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::fs::write(corrupt.join("0000.json"), b"bad evidence").unwrap();
        let status = refusal_of(answer(
            &request(Verb::Status { remote: None }, &repo, false),
            &env,
        ));
        assert!(
            status.message.contains("git-wal-unreadable"),
            "the fixture breaks the facts: {}",
            status.message
        );
        let fgos_holder_lock::Acquire::Acquired(_held) = fgos_holder_lock::acquire(
            &fgos_store_open::publication_lock(&layout.common_dir),
            fgos_holder_lock::Mode::Ex,
            fgos_holder_lock::Wait::Ms(1_000),
            1_000,
        ) else {
            panic!("the publication lock is free");
        };
        let sync = request(
            Verb::Sync {
                remote: None,
                no_push: false,
                opportunistic: true,
            },
            &repo,
            true,
        );
        assert_eq!(answer(&sync, &env).unwrap()["busy"], json!(true));
        assert!(
            !layout.root.join("sync.json").exists(),
            "a busy child claims no sync window"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_seal_history_outside_the_cache_is_refused_naming_the_cache() {
        let (state, repo) = repository("history");
        let lookup = |key: &str| (key == "HOME").then(|| repo.to_string_lossy().into_owned());
        let env = Environment {
            state_root: state,
            lookup: &lookup,
        };
        for history in ["/tmp/elsewhere.json", "relative.json"] {
            let seal = request(
                Verb::Seal {
                    stream: Some("project".into()),
                    history: Some(history.into()),
                },
                &repo,
                true,
            );
            let refusal = refusal_of(answer(&seal, &env));
            assert_eq!(refusal.category, "validation");
            assert!(
                refusal
                    .message
                    .starts_with("events seal --history must be a file under ")
                    && refusal.message.ends_with("/.fgos/cache/"),
                "{}",
                refusal.message
            );
        }
    }
}

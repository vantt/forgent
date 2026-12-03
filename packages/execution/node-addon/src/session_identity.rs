//! Writer identity marshaling: the rule and the attempt-id contract live in `fgos-identity`.
use crate::{check, error};
use fgos_identity::{
    launcher_env, mint_attempt_writer_id, random, resolve_current, InvalidAttemptId, RandomKind,
    ENV_ORDER,
};
use napi::Result;
use napi_derive::napi;
use serde_json::{json, Value};
use std::path::Path;

/// `{ id, source }` for this process: its own env, process tree and pid.
#[napi(namespace = "sessionIdentity")]
pub fn resolve() -> Result<Value> {
    check()?;
    serde_json::to_value(resolve_current()).map_err(error)
}

/// The env variables the rule reads, in its order: the facade's cache key, so the order has one owner.
#[napi(namespace = "sessionIdentity", js_name = "envOrder")]
pub fn env_order() -> Result<Vec<String>> {
    check()?;
    Ok(ENV_ORDER.iter().map(|name| name.to_string()).collect())
}

/// The judgement of the shared directory of the main checkout at `main_root`, read from its cache:
/// `{ machines, entries, fetchedAt, dropped, foreignEntries, foreignProjectIds, sharedHandleMachines }`,
/// or `null` when the clone has no project id or no readable cache.
#[napi(namespace = "sessionIdentity", js_name = "sharedDirectory")]
pub fn shared_directory(main_root: String) -> Result<Value> {
    check()?;
    serde_json::to_value(fgos_identity::shared::judge_directory(Path::new(
        &main_root,
    )))
    .map_err(error)
}

/// Drops the shared directory's cache under `fgos_dir` (the main checkout's `.fgos`); an empty `fgos_dir` fails with a
/// message that starts with `empty-fgos-dir`, a cache already absent is fine.
#[napi(namespace = "sessionIdentity", js_name = "dropDirectoryCache")]
pub fn drop_directory_cache(fgos_dir: String) -> Result<()> {
    check()?;
    fgos_identity::shared::drop_cache(Path::new(&fgos_dir))
        .map_err(|r| error(format!("{}: {}", r.reason, r.detail)))
}

/// `att-<attemptId>`; an unusable id fails with a message that starts with `invalid-attempt-id`.
#[napi(namespace = "sessionIdentity", js_name = "mintAttempt")]
pub fn mint_attempt(attempt: String) -> Result<String> {
    check()?;
    mint_attempt_writer_id(&attempt).map_err(|InvalidAttemptId| error(InvalidAttemptId::NAME))
}

/// What a launcher does to an agent's env: `{ set: [[name, value], ...], unset: [name, ...] }`. An empty `writer_id`
/// fails with a message that starts with `empty-writer-id`; an absent or empty `parent` sets no parent id.
#[napi(namespace = "sessionIdentity", js_name = "launcherEnv")]
pub fn launcher_env_for(writer_id: String, parent: Option<String>) -> Result<Value> {
    check()?;
    let answer = launcher_env(&writer_id, parent.as_deref())
        .map_err(|_| error("empty-writer-id: the agent's writer id must not be empty"))?;
    Ok(json!({ "set": answer.set, "unset": answer.unset }))
}

/// A new random id: `tsk-<10 base32>` for `work`, `p-<10 base32>` for `backlog`. A sequence kind is not random and
/// is claimed through `fgos identity mint`; any other kind fails with a message that starts with `invalid-kind`.
#[napi(namespace = "sessionIdentity", js_name = "mintRandom")]
pub fn mint_random(kind: String) -> Result<String> {
    check()?;
    let kind = match kind.as_str() {
        "work" => RandomKind::Work,
        "backlog" => RandomKind::Backlog,
        _ => return Err(error("invalid-kind: only work and backlog ids are random")),
    };
    random(kind).map_err(error)
}

/// Mints this machine's id once under `state_root` (`<hostname slug>-<6 base32>`) and never replaces an existing one:
/// `{ changed, machineId, message }`. A malformed existing id fails with a message that starts with `existing identity is invalid`.
#[napi(namespace = "sessionIdentity", js_name = "mintMachineId")]
pub fn mint_machine_id(state_root: String, hostname: String) -> Result<Value> {
    check()?;
    let (changed, machine_id) =
        fgos_identity::machine::mint(Path::new(&state_root), &hostname).map_err(error)?;
    let message = if changed {
        "machine id minted once"
    } else {
        "machine id already exists"
    };
    Ok(json!({ "changed": changed, "machineId": machine_id, "message": message }))
}

/// Mints this machine's signing key once under `state_root` and never replaces an existing one:
/// `{ changed, fingerprint, message }`. A refusal fails with a message that starts with its reason (`ssh-keygen-missing`, ...).
#[napi(namespace = "sessionIdentity", js_name = "mintMachineKey")]
pub fn mint_machine_key(state_root: String) -> Result<Value> {
    check()?;
    let (changed, fingerprint) = fgos_identity::signing::mint_key(Path::new(&state_root))
        .map_err(|r| error(format!("{}: {}", r.reason, r.detail)))?;
    let message = if changed {
        "machine key minted once"
    } else {
        "machine key already exists"
    };
    Ok(json!({ "changed": changed, "fingerprint": fingerprint, "message": message }))
}

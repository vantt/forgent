//! One Node-API load for both foundations. No protocol decisions live here.
mod git;
pub use git::{
    close_git_loan, ensure_git_fetch_mapping, git_fetch_mappings, mint_git_loan,
    prepare_git_driver_directories, take_git_handover,
};
pub mod agent_protocol;
pub mod canonical_json;
pub mod checkout;
pub mod config;
pub mod durable_file;
pub mod execution;
pub mod graph;
pub mod holder_lock;
pub mod marshal;
pub mod process;
pub mod run_result;
pub mod session_identity;
mod single_load;
pub mod yaml;
use napi::{Error, Result};
use napi_derive::napi;
use serde_json::{json, Value};
use std::sync::OnceLock;

fn check() -> Result<()> {
    single_load::check().map_err(Error::from_reason)
}
fn error(e: impl std::fmt::Display) -> Error {
    Error::from_reason(e.to_string())
}
/// The driver on `state_root`. `detached` marks a background child: it never creates a state root that is gone, and
/// every other caller creates an absent one.
fn driver_for(state_root: &str, detached: Option<bool>) -> Result<fgos_git::GitDriver> {
    let state_root = std::path::Path::new(state_root);
    if detached.unwrap_or(false) {
        fgos_git::GitDriver::new_if_root_exists(state_root)
            .map_err(operation)?
            .ok_or_else(|| error("state-root-gone"))
    } else {
        fgos_git::GitDriver::new(state_root).map_err(operation)
    }
}

/// A Git operation's refusal as the addon's error, with every field the driver reports (code,
/// cause, retryable, operation id, receipt, exit code, signal, stderr, detail): the one mapping
/// every addon door uses, so a caller sees the same error contract from any of them.
pub(crate) fn operation(e: fgos_git::OperationError) -> Error {
    error(
        json!({"code": e.code, "cause": e.cause, "retryable": e.retryable, "operationId": e.operation_id, "receipt": e.receipt, "exitCode": e.exit_code, "signal": e.signal, "stderr": e.stderr, "detail": e.detail}),
    )
}
#[napi]
pub fn versions() -> Result<Value> {
    check()?;
    // Computed once: nothing it reads changes while the addon is loaded.
    static VERSIONS: OnceLock<std::result::Result<Value, String>> = OnceLock::new();
    VERSIONS
        .get_or_init(|| {
            let contracts = fgos_git::contract_versions();
            Ok(json!({
                "addon": env!("CARGO_PKG_VERSION"), "git": fgos_git::VERSION, "napi": 8, "contracts": contracts,
                "process": process::contract_version().map_err(|e| e.to_string())?,
                // The crates carry the workspace version; the canonical vectors are the `canonical.v1` file.
                "durableFile": env!("CARGO_PKG_VERSION"), "canonicalJson": 1, "holderLock": 4, "sessionIdentity": 4, "yaml": 2, "config": 6, "runResult": 2, "agentProtocol": 1, "checkout": checkout::CONTRACT_VERSION, "graph": graph::CONTRACT_VERSION, "writeScope": git::WRITE_SCOPE_CONTRACT_VERSION, "execution": execution::CONTRACT_VERSION,
            }))
        })
        .clone()
        .map_err(error)
}

#[napi_derive::module_exports]
fn init(_exports: napi::JsObject) -> Result<()> {
    check()
}

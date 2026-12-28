//! The history written before the store, for the few that still need it: the write admission that keeps a clone which
//! has not fetched it from writing, its health for a doctor row, and its events for a reader of old history.

use crate::door::clone_of;
use fgos_git::{GitDriver, Inspect, RepoHandle};
use fgos_store_core::error::{Error, ErrorCode};
use fgos_store_git::{legacy::LegacyDoor, legacy::LegacyEvent, refspec};
use serde_json::{json, Value};
use std::path::Path;

fn git_failed(e: fgos_git::OperationError) -> Error {
    Error::new(ErrorCode::StoreIo, format!("Git: {}", e.cause))
}

/// Refuses a write by a clone whose tracked fence names a sealed history it has not fetched, or whose configured
/// publication remote has no approved fetch mappings. A clone without the fence is admitted, and `dir` in no
/// repository has nothing to admit.
pub fn admit_write(dir: &Path, state_root: Option<&Path>, remote: &str) -> Result<(), Error> {
    let Some(clone) = clone_of(dir, state_root)? else {
        return Ok(());
    };
    let (driver, repo) = (&clone.driver, &clone.repo);
    let door = LegacyDoor::new(driver, repo);
    let missing = |detail: String| Error::new(ErrorCode::StoreRefspecMissing, detail);
    let Some(pin) = door
        .fenced()
        .map_err(|e| missing(format!("fetch the pinned legacy ref: {e}")))?
    else {
        return Ok(());
    };
    let refs = door.legacy_refs()?;
    if refs.is_empty() || refs.iter().any(|oid| *oid != pin) {
        return Err(missing(
            "run fgos doctor --fix and fetch the pinned legacy ref".into(),
        ));
    }
    // A local-only repository has no mapping to install.
    match driver.remote_url(repo, remote) {
        Ok(_) => {
            refspec::pinned_url(driver, repo, remote)?;
        }
        Err(e)
            if e.stderr
                .windows(b"No such remote".len())
                .any(|s| s == b"No such remote") => {}
        Err(e) => return Err(git_failed(e)),
    }
    Ok(())
}

/// The read-only doctor body: the tracked fence, the legacy refs and the sealed tree they name must agree.
pub fn legacy_layout(driver: &GitDriver, repo: &RepoHandle) -> Result<Value, Error> {
    const DIFFERS: &str = "legacy ref missing or differs from fence";
    let door = LegacyDoor::new(driver, repo);
    let pin = match door.fenced() {
        Ok(Some(pin)) => pin,
        Ok(None) => return Ok(json!({"passed":true,"problems":[]})),
        Err(e) => return Ok(json!({"passed":false,"problems":[format!("{DIFFERS}: {e}")]})),
    };
    let mut problems = Vec::new();
    if door.verify_tree(&pin).is_err() {
        problems.push(DIFFERS);
    }
    let refs = door.legacy_refs()?;
    if refs.is_empty() || refs.iter().any(|oid| *oid != pin) {
        problems.push(DIFFERS);
    }
    Ok(json!({"passed":problems.is_empty(),"problems":problems}))
}

/// Every event of the sealed history, in its historical order; empty for a clone without the fence.
pub fn legacy_events(dir: &Path, state_root: Option<&Path>) -> Result<Vec<LegacyEvent>, Error> {
    let Some(clone) = clone_of(dir, state_root)? else {
        return Ok(Vec::new());
    };
    LegacyDoor::new(&clone.driver, &clone.repo).read()
}

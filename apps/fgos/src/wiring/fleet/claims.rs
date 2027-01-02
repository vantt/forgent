//! At most once per machine: one claim file per (sending machine, call id) under the machine state root, made
//! exclusively before anything runs, so two clones of a project never both act. It names the checkout that took the
//! call. Every clone on a machine is assumed to resolve the same state root.

use fgos_run_supervisor::head_ticket;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// No call lives this long, so an older claim guards nothing.
pub(super) const KEPT: Duration = Duration::from_secs(24 * 60 * 60);

pub(super) struct Claim {
    pub checkout: PathBuf,
}

fn claims(state: &Path) -> PathBuf {
    state.join("fleet-coordination/claims")
}

/// `sender` and `id` are the checked shapes of `judge::admit`: a machine id and a call id.
fn file(state: &Path, sender: &str, id: &str) -> PathBuf {
    claims(state).join(sender).join(format!("{id}.json"))
}

pub(super) fn read(state: &Path, sender: &str, id: &str) -> Option<Claim> {
    let held = head_ticket::read_file(&file(state, sender, id))?;
    Some(Claim {
        checkout: held["checkout"].as_str().map(PathBuf::from)?,
    })
}

/// Claims the call for `checkout`; `false` when it is claimed already.
pub(super) fn take(state: &Path, sender: &str, id: &str, checkout: &Path) -> Result<bool, String> {
    drop_old(state);
    let claim: Value = json!({ "checkout": checkout });
    match head_ticket::write(&file(state, sender, id), &claim, true) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e.to_string()),
    }
}

/// Gives back a claim under which nothing ran.
pub(super) fn give_back(state: &Path, sender: &str, id: &str) {
    let _ = std::fs::remove_file(file(state, sender, id));
}

/// Removes the settled command tickets of the checkout `main` that are older than the claims: no sender's call lives
/// that long, and with the claim gone nothing answers from them again.
pub(super) fn drop_old_tickets(main: &Path) {
    let heads = std::fs::read_dir(main.join(".fgos/runtime/head-tickets"))
        .into_iter()
        .flatten();
    for head in heads.flatten() {
        if !head.file_name().to_string_lossy().starts_with("fleet-") {
            continue;
        }
        let files = std::fs::read_dir(head.path()).into_iter().flatten();
        for file in files.flatten() {
            let path = file.path();
            let settled = old(&file)
                && head_ticket::read_file(&path).is_some_and(|ticket| ticket["state"] != "running");
            if settled {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

fn old(file: &std::fs::DirEntry) -> bool {
    file.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age > KEPT)
}

fn drop_old(state: &Path) {
    let senders = std::fs::read_dir(claims(state)).into_iter().flatten();
    for sender in senders.flatten() {
        let held = std::fs::read_dir(sender.path()).into_iter().flatten();
        for claim in held.flatten() {
            if old(&claim) {
                let _ = std::fs::remove_file(claim.path());
            }
        }
    }
}

//! The head request socket where it cannot be served (not unix): the socket, the peer checks and the head tickets
//! it writes exist only on unix, so no ticket is ever found, no release checkout is left for a reaper and no
//! linked worktree is listed through this door. The names and the shapes callers read are the shared ones.
use std::path::{Path, PathBuf};

use serde_json::Value;

pub use crate::head_request_names::{
    restart_required, HEAD_CWD_ENV, HEAD_ROLE_ENV, MAX_ID_LEN, RELEASE_CARGO_TARGET,
};

/// Who is at the release gate: there is no gate here.
pub fn gate_queue(_lock_root: &Path) -> Vec<String> {
    Vec::new()
}

/// What one pass of [`reap_release_checkouts`] removed, settled and left alone: always nothing here.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReapReport {
    /// Errors encountered during the pass; none here.
    pub errors: Vec<String>,
}

/// No head request socket runs here, so no linked worktree is listed through this door.
pub fn linked_worktree_roots(_project_root: &Path) -> Vec<PathBuf> {
    Vec::new()
}

/// No release check runs here, so there is nothing to reap.
pub fn reap_release_checkouts(
    _project_root: &Path,
    _linked_roots: &[PathBuf],
    _remove: &dyn Fn(&Path, &str) -> Result<(), String>,
) -> ReapReport {
    ReapReport::default()
}

/// The roots a ticket would be looked for under: the head's cwd and the project root, each once.
pub fn ticket_roots(cwd: &Path, project_root: &Path) -> Vec<PathBuf> {
    let mut roots = vec![cwd.to_path_buf()];
    if cwd != project_root {
        roots.push(project_root.to_path_buf());
    }
    roots
}

/// No ticket is written here, so none is found.
pub fn find_ticket(_roots: &[PathBuf], _id: &str) -> Option<(String, PathBuf, Value)> {
    None
}

/// Whether `id` can name a ticket: the same rule the socket applies.
pub fn is_ticket_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// What [`settle_dead_runner`] did with a ticket.
#[derive(Debug, PartialEq, Eq)]
pub enum Settled {
    /// The ticket was stored `failed`/`runner-gone`; no runner has processes to stop here.
    Stored(Option<String>),
    /// The stored ticket is no longer the `running` one with the runner the caller judged dead.
    Changed,
}

/// Stores the dead runner's ticket as `close_runner_gone` writes it, when it is still `running` with that runner.
pub fn settle_dead_runner(file: &Path, seen: &Value) -> std::io::Result<Settled> {
    let fresh = crate::head_ticket::read_file(file)
        .filter(|t| t["state"] == "running" && t.get("runner") == seen.get("runner"));
    let Some(fresh) = fresh else {
        return Ok(Settled::Changed);
    };
    let ended_at =
        fgos_host_runtime::civil_time::format_system_time_utc(std::time::SystemTime::now());
    let closed = crate::head_ticket::close_runner_gone(&fresh, &ended_at);
    crate::head_ticket::write(file, &closed, false)?;
    Ok(Settled::Stored(None))
}

/// No runner is started through the socket here, so it has no session members.
pub fn runner_session_members(_runner: &Value) -> Vec<fgos_process::facts::ProcTuple> {
    Vec::new()
}

/// What a release job runs with.
pub struct Unattended {
    pub root: PathBuf,
    pub host_bin: String,
    pub environment: std::collections::BTreeMap<String, String>,
    pub lock_root: PathBuf,
    pub log: Box<dyn Fn(&str) + Send + Sync>,
}

/// How a request was served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Served {
    Done { outcome: &'static str },
    Later { why: &'static str },
    Failed { subject: String, reason: String },
}

/// A release runs only where the release gate and lock exist.
pub fn release_on_request(_input: Unattended) -> Result<Served, String> {
    Err("an unattended release is not served on this platform".to_string())
}

/// No release run is tracked here, so no ticket is running.
pub fn running_release_ticket(_head_cwd: &Path, _head: &str) -> Option<String> {
    None
}

/// The ticket folder a head role names (`head:<name>`), or `None` for a role that is no head.
pub fn ticket_folder_of_role(role: &str) -> Option<&str> {
    let name = role.strip_prefix("head:").unwrap_or_default();
    (!name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
    .then_some(name)
}

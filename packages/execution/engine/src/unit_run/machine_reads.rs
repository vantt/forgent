//! The sweep of attempts a dead supervisor left, the host's machine read beside the shared ones of
//! `fgos-execution::machine_reads` (re-exported here).

use std::path::Path;

pub use fgos_execution::machine_reads::{herdr_present, is_plan_directory};

/// `sweepAttempts`: adopt judges every attempt directory under `assignments_root` that is not closed and finishes
/// what a dead supervisor left, then the attempt sockets no supervisor holds are removed. Best effort: what adopt
/// judged comes back.
pub fn sweep_attempts(assignments_root: &Path) -> fgos_run_supervisor::controller::sweep::Swept {
    use fgos_run_supervisor::controller::runtime_dir::{
        current_uid, process_env, remove_orphan_attempt_sockets,
    };
    let uid = cfg!(unix).then(current_uid);
    fgos_run_supervisor::controller::sweep::sweep_attempts(
        Some(assignments_root),
        false,
        None,
        run_retention(assignments_root),
        || {
            remove_orphan_attempt_sockets(
                &process_env,
                uid,
                fgos_process::facts::bound_unix_socket_paths,
            );
        },
    )
}

/// `cleanup.runRetentionDays` of the project that owns `assignments_root` (`<root>/.fgos/assignments`) as a
/// duration; `None` when 0 (keep every run) or when the config cannot be read, so an unreadable config removes
/// nothing.
fn run_retention(assignments_root: &Path) -> Option<std::time::Duration> {
    let project_root = assignments_root.parent()?.parent()?;
    let snapshot =
        fgos_config::machine::project_snapshot(project_root, |name| std::env::var(name).ok())
            .ok()?;
    let days = snapshot
        .value
        .get("cleanup")?
        .get("runRetentionDays")?
        .as_u64()
        .filter(|days| *days > 0)?;
    Some(std::time::Duration::from_secs(days.saturating_mul(86_400)))
}

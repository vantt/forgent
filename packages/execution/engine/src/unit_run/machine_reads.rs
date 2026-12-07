//! The sweep of attempts a dead supervisor left, the host's machine read beside the shared ones of
//! `fgos-execution::machine_reads` (re-exported here).

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fgos_execution::record_facts::{remove_unit_run_at, unit_state_at, Removal};
use fgos_execution::unit_record::AttemptState;
use fgos_run_supervisor::controller::sweep::{prunable_unit_runs, PrunedRun, Swept};
use serde_json::Value;

pub use fgos_execution::machine_reads::{herdr_present, is_plan_directory};

/// How often the retention rule looks at the run directories: a sweep inside this window of the last one skips it,
/// so a plain `fgos run` pays for the plan files at most once a day.
const RETENTION_SWEEP_INTERVAL: Duration = Duration::from_secs(24 * 3_600);

/// `sweepAttempts`: adopt judges every attempt directory under `assignments_root` that is not closed and finishes
/// what a dead supervisor left, then the attempt sockets no supervisor holds are removed, then the settled unit
/// runs the retention rule releases are removed (`prune_settled_runs`). Best effort: what adopt judged and what
/// was pruned come back.
pub fn sweep_attempts(assignments_root: &Path) -> Swept {
    use fgos_run_supervisor::controller::runtime_dir::{
        current_uid, process_env, remove_orphan_attempt_sockets,
    };
    let uid = cfg!(unix).then(current_uid);
    let mut swept = fgos_run_supervisor::controller::sweep::sweep_attempts(
        Some(assignments_root),
        false,
        None,
        || {
            remove_orphan_attempt_sockets(
                &process_env,
                uid,
                fgos_process::facts::bound_unix_socket_paths,
            );
        },
    );
    swept.pruned =
        std::panic::catch_unwind(|| prune_settled_runs(assignments_root)).unwrap_or_default();
    swept
}

/// `cleanup.runRetentionDays` of the project that owns `assignments_root` (`<root>/.fgos/assignments`) as a
/// duration; `None` when the key is 0 (keep every run), absent or not a whole number of days.
fn retention_of(days: Option<&Value>) -> Option<Duration> {
    let days = days?.as_u64().filter(|days| *days > 0)?;
    Some(Duration::from_secs(days.saturating_mul(86_400)))
}

/// The retention of the project's effective config; `None` when the config cannot be read, so an unreadable
/// config removes nothing.
fn run_retention(project_root: &Path) -> Option<Duration> {
    let snapshot =
        fgos_config::machine::project_snapshot(project_root, |name| std::env::var(name).ok())
            .ok()?;
    retention_of(snapshot.value.get("cleanup")?.get("runRetentionDays"))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Whether the stamp says a retention pass ran inside the interval; a stamp that cannot be read says no.
fn pass_is_recent(stamp: &Path) -> bool {
    std::fs::metadata(stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .is_some_and(|age| age < RETENTION_SWEEP_INTERVAL)
}

/// Remove the settled unit runs under `assignments_root` that the retention rule releases (see
/// `fgos_run_supervisor::controller::sweep::unit_run_prunable`), at most once per interval (a stamp under
/// `<fgos>/runtime`). Every removal goes through `remove_unit_run_at`, the one place a unit run directory is
/// deleted, which judges the run again (controller, custody, settled state); a run it keeps is not reported.
fn prune_settled_runs(assignments_root: &Path) -> Vec<PrunedRun> {
    let Some(fgos_dir) = assignments_root.parent() else {
        return Vec::new();
    };
    let Some(project_root) = fgos_dir.parent() else {
        return Vec::new();
    };
    let stamp = fgos_dir.join("runtime").join("run-retention-stamp");
    let Some(retention) = run_retention(project_root) else {
        return Vec::new();
    };
    if pass_is_recent(&stamp) {
        return Vec::new();
    }
    let candidates = prunable_unit_runs(
        fgos_dir,
        project_root,
        retention,
        now_ms(),
        |_, unit_dir| {
            unit_state_at(unit_dir, &|_| AttemptState::Open).is_ok_and(|state| {
                matches!(
                    state.get("unitState").and_then(Value::as_str),
                    Some("completed" | "failed")
                )
            })
        },
    );
    let pruned = candidates
        .into_iter()
        .filter(|run| {
            let Some(case_id) = case_id_of(&run.run_dir) else {
                return false;
            };
            matches!(
                remove_unit_run_at(fgos_dir, &run.unit_run_id, &case_id, &[]),
                Ok(Removal::Removed)
            )
        })
        .collect();
    if let Some(runtime) = stamp.parent() {
        let _ = std::fs::create_dir_all(runtime);
    }
    let _ = std::fs::write(&stamp, b"");
    pruned
}

/// The case a unit run's `unit.json` names (`workflow.caseId`), which `remove_unit_run_at` asks for.
fn case_id_of(unit_dir: &Path) -> Option<String> {
    let record: Value =
        serde_json::from_slice(&std::fs::read(unit_dir.join("unit.json")).ok()?).ok()?;
    record
        .get("workflow")?
        .get("caseId")?
        .as_str()
        .map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn retention_days_map_to_a_duration_and_zero_absent_or_unreadable_keep_every_run() {
        assert_eq!(
            retention_of(Some(&json!(14))),
            Some(Duration::from_secs(14 * 86_400))
        );
        assert_eq!(retention_of(Some(&json!(0))), None);
        assert_eq!(retention_of(None), None);
        assert_eq!(retention_of(Some(&json!("14"))), None);
        assert_eq!(retention_of(Some(&json!(-3))), None);
    }

    #[test]
    fn an_unreadable_project_config_gives_no_retention() {
        let dir =
            std::env::temp_dir().join(format!("fgos-retention-config-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".fgos")).unwrap();
        std::fs::write(dir.join(".fgos/config.yaml"), "cleanup: [unterminated").unwrap();
        // Whatever the machine's own config says, a project that cannot be read must not turn retention on.
        assert_eq!(run_retention(&dir), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_pass_stamped_inside_the_interval_is_recent_and_a_missing_stamp_is_not() {
        let dir = std::env::temp_dir().join(format!("fgos-retention-stamp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let stamp = dir.join("stamp");
        assert!(!pass_is_recent(&stamp));
        std::fs::write(&stamp, b"").unwrap();
        assert!(pass_is_recent(&stamp));
        let _ = std::fs::remove_dir_all(dir);
    }
}

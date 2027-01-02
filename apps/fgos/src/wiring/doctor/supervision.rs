//! The doctor rows of the project supervision. All are read-only and none repairs: a stopped watcher cannot
//! report itself, so the rows only name what they find and the verb that shows or settles it. A pointer row that
//! finds something passes with a `warning:` message (the level the engine gives it); only the seat ceiling fails,
//! when the config door refuses the machine's `workerSlots.ceiling`.

use super::{judged, project_root_refusal, Rows};
use crate::wiring::supervision;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome};
use std::path::Path;

pub const ROWS: &[&str] = &[
    "supervisor-events-unhandled",
    "allocator-policy",
    "supervision-pace",
    "machine-pressure-readable",
    "worker-slots-ceiling-usable",
];

/// A measurement older than this is stale: the `measure` job samples every minute.
const STALE_SAMPLE_SECS: u64 = 600;

fn no_fixes(_: &Path, ids: &[&str]) -> Vec<FixResult> {
    ids.iter()
        .map(|id| FixResult::done(id, false, format!("no fix {id} is run in process")))
        .collect()
}

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: &[],
    judge,
    fix: no_fixes,
};

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    ids.iter()
        .map(|id| {
            timed(|| match project_root_refusal(root) {
                Some(refusal) => judged(true, format!("warning: {refusal}")),
                None => match *id {
                    "supervisor-events-unhandled" => events_unhandled(root),
                    "allocator-policy" => allocator_policy(root),
                    "supervision-pace" => pace(root),
                    "machine-pressure-readable" => machine_pressure(),
                    "worker-slots-ceiling-usable" => worker_slots_ceiling(root),
                    other => unreachable!("supervision group asked for row {other}"),
                },
            })
        })
        .collect()
}

/// Pointer: how many raised events the supervisor has not handled.
fn events_unhandled(root: &Path) -> RowOutcome {
    match supervision::unhandled_count(root) {
        Ok(None) => judged(true, "no repository holds an event queue here"),
        Ok(Some(0)) => judged(true, "no unhandled supervisor events"),
        Ok(Some(n)) => judged(
            true,
            format!("warning: {n} unhandled, run `fgos supervisor queue`"),
        ),
        Err(why) => judged(
            true,
            format!("warning: the event queue is unreadable ({why}); run `fgos supervisor queue`"),
        ),
    }
}

/// Pointer: the policies that did not decide in the last allocator run.
fn allocator_policy(root: &Path) -> RowOutcome {
    let main = supervision::main_of(root);
    match crate::wiring::allocator::record::fell_back(&main).len() {
        0 => judged(true, "no allocation policy fell back to its default"),
        n => judged(
            true,
            format!("warning: {n} allocation policy fallback(s), run `fgos supervisor board`"),
        ),
    }
}

/// The pace definitions, run read-only: a row of `watcher-overdue` (a running plan and no tick for too long) or of
/// `supervisor-idle-burn` (a supervisor started with nothing to run) is the warning.
fn pace(root: &Path) -> RowOutcome {
    if !supervision::watcher_enabled(root) {
        return judged(true, "watcher.enabled is false: the pace is not judged");
    }
    match supervision::pace_findings(root, crate::active_payload_root) {
        Ok(found) if found.is_empty() => judged(true, "the watcher ticks on time and no supervisor start was idle"),
        Ok(found) => judged(
            true,
            format!(
                "warning: {} answered a row; run `fgos metrics query --def core/watcher/pace`",
                found.join(", ")
            ),
        ),
        Err(why) => judged(
            true,
            format!("warning: the pace definitions could not be run ({why}); run `fgos metrics query --def core/watcher/pace`"),
        ),
    }
}

/// Pointer: whether the parallel level still follows the disk. Judged from the last sample, which every measure
/// pass of the machine writes; `level.json` may be absent or old for other reasons.
fn machine_pressure() -> RowOutcome {
    let linux = cfg!(target_os = "linux");
    let readable = fgos_process::facts::machine_pressure().disk.is_some();
    let state = fgos_holder_lock::state_root().0;
    let last = fgos_run_supervisor::machine_capacity::last_sample(&state)
        .map(|sample| sample.map(|s| s.at))
        .map_err(|why| why.to_string());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    judged(true, pressure_message(linux, readable, last, now))
}

/// The row's message; a `warning:` names what the machine does instead. `last` is the time of the newest sample.
fn pressure_message(
    linux: bool,
    readable: bool,
    last: Result<Option<u64>, String>,
    now: u64,
) -> String {
    if !linux {
        return "disk pressure is not measured on this platform: the machine uses the fixed seats"
            .to_owned();
    }
    if !readable {
        return "warning: the pressure files cannot be read, so the level does not follow the disk and after 10 minutes the machine uses the fixed seats; run `fgos presence measure`".to_owned();
    }
    let stale = match last {
        Err(why) => format!("the samples cannot be read ({why})"),
        Ok(None) => "this machine has no measurement yet".to_owned(),
        Ok(Some(at)) if now.saturating_sub(at) > STALE_SAMPLE_SECS => format!(
            "the last measurement is {} minutes old",
            now.saturating_sub(at) / 60
        ),
        Ok(Some(_)) => return "disk pressure is read and was measured recently".to_owned(),
    };
    format!(
        "warning: {stale}, so the level stays where it is (with none the machine uses the fixed seats); run `fgos presence measure`"
    )
}

/// `workerSlots.ceiling`, the worker seats per machine, read through the config door: the door refuses a value its
/// schema does not admit (an integer of at least 1) and the row names that refusal; a value the door hands over
/// that is still no positive integer fails by name.
fn worker_slots_ceiling(root: &Path) -> RowOutcome {
    let verdict =
        super::config::door::with_roots(root, ceiling_verdict).unwrap_or_else(|why| (false, why));
    judged(verdict.0, verdict.1)
}

fn ceiling_verdict(
    ctx: &fgos_config::snapshot::Context,
    roots: &fgos_config::snapshot::SnapshotRequest,
) -> (bool, String) {
    let snapshot = match fgos_config::snapshot::snapshot(ctx, roots) {
        Ok(snapshot) => snapshot,
        Err(error) => return (false, super::config_snapshot_text(error)),
    };
    let value = snapshot.value.pointer("/workerSlots/ceiling");
    match value.and_then(serde_json::Value::as_u64).filter(|n| *n > 0) {
        Some(ceiling) => (
            true,
            format!("workerSlots.ceiling = {ceiling} worker seat(s) per machine"),
        ),
        None => (
            false,
            format!(
                "workerSlots.ceiling is {}, which is not a usable seat count -- expected a positive integer (worker seats per machine)",
                value.map_or_else(|| "undefined".to_owned(), ToString::to_string)
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{ceiling_verdict, pressure_message};
    use fgos_config::snapshot::{SessionClass, SnapshotRequest};
    use std::path::PathBuf;

    /// The mode bits Config demands of a machine file; a platform without them has nothing to set.
    fn private(path: &std::path::Path, mode: u32) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        #[cfg(not(unix))]
        let _ = (path, mode);
    }

    /// A project and a machine (global) directory of their own; the machine file holds `ceiling` when given.
    fn verdict(tag: &str, ceiling: Option<&str>) -> (bool, String) {
        let base: PathBuf = fgos_process::test_support::temp_dir()
            .join(format!("fgos-doctor-slots-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let project = base.join("project");
        let global = base.join("home").join(".fgos");
        std::fs::create_dir_all(project.join(".fgos")).unwrap();
        std::fs::create_dir_all(&global).unwrap();
        private(&global, 0o700);
        if let Some(ceiling) = ceiling {
            // The layout the Node fixture wrote (header, blank line, pretty JSON), so the refusal names line 5.
            let file = global.join("config.yaml");
            std::fs::write(
                &file,
                format!("# @fgos:v1\n\n{{\n  \"workerSlots\": {{\n    \"ceiling\": {ceiling}\n  }}\n}}\n"),
            )
            .unwrap();
            private(&file, 0o600);
        }
        let roots = SnapshotRequest {
            project_root: project.clone(),
            trusted_root: project,
            global_dir: global,
            class: SessionClass::Unconfined,
        };
        let detectors = fgos_config::detect::NoDetectors;
        let ctx = fgos_config::machine::context(&detectors).unwrap();
        let answer = ceiling_verdict(&ctx, &roots);
        let _ = std::fs::remove_dir_all(&base);
        answer
    }

    // No other test judges the pressure row: which facts make it warn and that it names the verb.
    #[test]
    fn the_pressure_row_warns_on_unreadable_files_or_a_measurement_older_than_ten_minutes() {
        let warns = |message: String| {
            message.starts_with("warning:") && message.contains("fgos presence measure")
        };
        assert!(warns(pressure_message(true, false, Ok(Some(1000)), 1000)));
        assert!(warns(pressure_message(true, true, Ok(None), 1000)));
        assert!(warns(pressure_message(true, true, Ok(Some(1000)), 1601)));
        assert!(!warns(pressure_message(true, true, Ok(Some(1000)), 1600)));
        assert!(pressure_message(false, false, Ok(None), 1000).contains("fixed seats"));
    }

    #[test]
    fn the_seat_ceiling_row_gives_the_answers_the_node_row_gave_for_each_machine_value() {
        // Recorded from the Node row (phase-05i-work-read-verbs-and-doctor-rows.md): every bad value is refused by
        // the config door before the row's own positive-integer branch could run.
        let cases: [(&str, Option<&str>, bool, &str); 7] = [
            (
                "unset",
                None,
                true,
                "workerSlots.ceiling = 4 worker seat(s) per machine",
            ),
            (
                "six",
                Some("6"),
                true,
                "workerSlots.ceiling = 6 worker seat(s) per machine",
            ),
            (
                "zero",
                Some("0"),
                false,
                "config-schema global:config.yaml:5:5 workerSlots.ceiling (minimum)",
            ),
            (
                "negative",
                Some("-1"),
                false,
                "config-schema global:config.yaml:5:5 workerSlots.ceiling (minimum)",
            ),
            (
                "null",
                Some("null"),
                false,
                "config-schema global:config.yaml:5:5 workerSlots.ceiling (type)",
            ),
            (
                "fraction",
                Some("2.5"),
                false,
                "config-schema global:config.yaml:5:5 workerSlots.ceiling (type)",
            ),
            (
                "string",
                Some("\"3\""),
                false,
                "config-schema global:config.yaml:5:5 workerSlots.ceiling (type)",
            ),
        ];
        for (tag, ceiling, passed, message) in cases {
            assert_eq!(verdict(tag, ceiling), (passed, message.to_owned()), "{tag}");
        }
    }
}

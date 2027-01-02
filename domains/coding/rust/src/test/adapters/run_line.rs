//! The fields of a run's metrics line that name a built-in adapter or its tool. The line is kept in the project and
//! read across releases, so these names stay.

use super::{node, rust};
use crate::test::adapter::RunOutcome;
use crate::test::plan::PlanOutcome;
use fgos_run_supervisor::machine_capacity::RunPressure;
use serde_json::{json, Value};

/// The seconds each built-in adapter's run took.
pub(crate) const SECONDS_KEYS: [&str; 2] = ["nodeSeconds", "cargoSeconds"];

/// What one job of the run was to run: how many units of the adapter were chosen (`None`: all) and how many that is
/// (`None`: all of a number nobody knows).
pub(crate) struct Chosen {
    pub chosen: Option<usize>,
    pub size: Option<usize>,
}

/// `counts` and what was chosen of the crates; `job` answers for the adapters that have something to run, `has` says
/// whether the project has one.
pub(crate) fn add_selection(
    line: &mut Value,
    plan: &PlanOutcome,
    job: &dyn Fn(&str) -> Option<Chosen>,
    has: &dyn Fn(&str) -> bool,
) {
    let all = plan.all_tests.len();
    let of_files = plan.adapter(node::ID).filter(|_| !plan.full);
    line["counts"] = json!({
        "all": all,
        "selected": if plan.full { all } else { of_files.map_or(0, |a| a.reasons.len()) },
        "run": job(node::ID).and_then(|j| j.size).unwrap_or(0),
        "deferred": of_files.map_or(0, |a| a.deferred.len()),
    });
    line["rust"] = json!(has(rust::ID).then(|| match job(rust::ID) {
        None => json!("none"),
        Some(job) => job
            .chosen
            .map_or(json!("all"), |units| json!({"tests": units})),
    }));
}

/// What the run cost, as the machine's capacity record takes it.
pub(crate) struct Cost {
    pub cpu_seconds: Option<f64>,
    /// The seconds and pressure of the compiling child alone, when there was one.
    pub measured: Option<(f64, RunPressure)>,
    /// A green compile with no cache: its seconds compare with those of other such runs.
    pub standard: bool,
}

/// The times, statuses and reruns of each adapter's run. `slot_wait` is how long the run waited for its queue seat.
pub(crate) fn add_costs(
    line: &mut Value,
    outcomes: &[(String, RunOutcome)],
    slot_wait: Option<f64>,
) -> Cost {
    let of = |name: &str| outcomes.iter().find(|(n, _)| n == name).map(|(_, o)| o);
    let (node, cargo) = (of(node::ID), of(rust::ID));
    let seconds = cargo.map(|o| o.seconds);
    let cpu_seconds = cargo.and_then(|o| o.cpu_seconds);
    let status = cargo.map(|o| o.status);
    let cache = cargo.and_then(|o| o.cache.clone());
    let rounded = |s: Option<f64>| s.map(|s| (s * 1000.0).round() / 1000.0);
    line[SECONDS_KEYS[0]] = json!(rounded(node.map(|o| o.seconds)));
    line[SECONDS_KEYS[1]] = json!(rounded(seconds));
    line["cargoCpuSeconds"] = json!(rounded(cpu_seconds));
    // How long the run waited for its queue seat (the suite seat of a suite-sized run, else the cargo child's build
    // seat), and the machine's 1-minute load when the cargo child started and ended: a slow build reads against both.
    line["cargoSlotWaitSeconds"] = json!(rounded(cargo.and(slot_wait)));
    line["cargoLoad1m"] = json!(cargo.map(|o| &o.load));
    // The sccache version when the opt-in compile cache served the cargo child, else null. The server is not a child
    // of the run, so `cargoCpuSeconds` leaves out the compiles it ran: compare cached runs with cached runs only.
    line["cargoCompileCache"] = json!(cache.as_ref().map(|c| c.version.clone()));
    line["nodeStatus"] = json!(node.map(|o| o.status));
    line["cargoStatus"] = json!(status);
    line["cargoFailedTargets"] = json!(cargo.map(|o| &o.failed_targets));
    if let Some(rerun) = node.and_then(|o| o.rerun.as_ref()) {
        line["rerun"] = rerun.clone();
    }
    if let Some(rerun) = cargo.and_then(|o| o.rerun.as_ref()) {
        line["cargoRerun"] = rerun.clone();
    }
    Cost {
        cpu_seconds,
        measured: cargo.and_then(|o| Some((o.seconds, o.pressure?))),
        standard: status == Some(0) && cache.is_none(),
    }
}

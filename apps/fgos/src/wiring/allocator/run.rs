//! One run of the allocator, as a keeper run makes it before admission: settle the entries of this machine's claims,
//! refresh the seat, and if this machine holds it take one snapshot, decide, append under the seat's epoch and only
//! then renew the seat's time. What is decided is only recorded; nothing is started here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fgos_supervision::allocator::policy::Policies;
use fgos_supervision::allocator::ports::{
    Conditions, Items, Ledger, Person, Phases, PortError, Rooms, Seat,
};
use fgos_supervision::allocator::snapshot::{Limits, Snapshot, VERSION};
use fgos_supervision::allocator::{self, Decisions};
use fgos_supervision::ledger::{Filters, Status};

use super::super::allocator_seat::OriginSeat;
use super::super::supervision;
use super::entries;
use super::ledger::AllocationLedger;
use super::Adapters;

/// Where a decision's snapshot is kept, under the main checkout.
const SNAPSHOTS: &str = ".fgos/runtime/allocator/snapshots";

fn failed(port: &'static str, detail: impl ToString) -> PortError {
    PortError {
        port,
        detail: detail.to_string(),
    }
}

/// Whether the clone at `main` has an origin: without one there is no seat, and no allocator.
fn has_origin(main: &Path) -> bool {
    use fgos_git::Inspect;
    fgos_git::GitDriver::open_at(main)
        .ok()
        .flatten()
        .is_some_and(|(driver, repo)| driver.remote_url(&repo, "origin").is_ok())
}

/// `supervisor.limits` and the fast lane's reserve.
fn limits(main: &Path) -> Result<Limits, PortError> {
    let count = |key: &str| {
        supervision::config_count(main, key)
            .and_then(|n| u32::try_from(n).map_err(|_| format!("config-invalid:{key}")))
            .map_err(|e| failed("items", e))
    };
    Ok(Limits {
        person_running: count("supervisor.limits.personRunning")?,
        person_waiting: count("supervisor.limits.personWaiting")?,
        machine_waiting: count("supervisor.limits.machineWaiting")?,
        fast_lane_leads: count("supervisor.fastLaneLeads")?,
    })
}

/// Keeps `snapshot` under its digest, and removes the oldest kept ones beyond `keep_bytes`.
fn store(main: &Path, digest: &str, snapshot: &Snapshot, keep_bytes: u64) -> std::io::Result<()> {
    let dir: PathBuf = main.join(SNAPSHOTS);
    std::fs::create_dir_all(&dir)?;
    let name = format!("{digest}.json");
    let bytes = serde_json::to_vec(snapshot)?;
    fgos_durable_file::replace_durably_with_mode(&dir, &name, &bytes, 0o600)
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    let mut kept: Vec<_> = std::fs::read_dir(&dir)?
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), e.path()))
        })
        .collect();
    // Newest first, this one before any of the same instant.
    kept.sort_by_key(|(at, _, path)| {
        (
            path.file_name() != Some(name.as_ref()),
            std::cmp::Reverse(*at),
        )
    });
    let mut total = 0;
    for (_, len, path) in kept {
        total += len;
        if total > keep_bytes {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// One run for the project at `main`.
pub fn run(main: &Path) -> Result<(), PortError> {
    if !has_origin(main) {
        return Ok(());
    }
    let (state, _) = fgos_holder_lock::state_root();
    let machine = supervision::machine_id().map_err(|e| failed("seat", e))?;
    let writer = supervision::writer();
    let Some(ledger) = AllocationLedger::open(main, &state, &writer)? else {
        return Ok(());
    };
    // Work running at the first start of the release, and a start cut off before its entry, get one here.
    entries::settle(&ledger, main, &machine, true, None)?;

    let now = u64::try_from(supervision::now_secs()).unwrap_or(0);
    let seat = OriginSeat::new(main, &state, &machine, &writer, now);
    // A machine whose watcher starts nothing knows it cannot run the allocator.
    if !supervision::watcher_enabled(main) {
        return seat.give_up();
    }
    let recorded = ledger.read()?;
    let held = seat.hold(recorded.highest_seat_epoch())?;
    if held.holder.as_deref() != Some(machine.as_str()) {
        return Ok(());
    }

    let started = recorded.started();
    let paused: BTreeSet<String> = started
        .iter()
        .filter(|e| e.status == Status::Paused)
        .filter_map(|e| e.phase.artifact.strip_prefix("plan:").map(str::to_owned))
        .collect();
    let phases_of = started.into_iter().map(|e| e.phase).collect();
    let adapters = Adapters::new(main, phases_of, paused)?;

    let items = adapters.open_items()?;
    let claims: BTreeMap<String, _> = items
        .iter()
        .flat_map(|item| &item.claims)
        .map(|c| (c.artifact.clone(), c.claim.clone()))
        .collect();
    let keep_hours = supervision::config_count(main, "supervisor.ledgerKeepHours")
        .map_err(|e| failed("items", e))?;
    let filters = Filters {
        seat_epoch: held.epoch,
        claims: &claims,
        now,
        keep_secs: keep_hours as u64 * 3600,
    };
    let view = recorded.view(&filters);
    let mut snapshot = Snapshot {
        v: VERSION,
        taken_at: now,
        machine: machine.clone(),
        seat: held.clone(),
        limits: limits(main)?,
        phases: adapters.phases(&items)?,
        machines: adapters.machines()?,
        projects: adapters.projects()?,
        conditions: adapters.judge(&view.waits)?,
        items,
        ledger: view,
        next_step: recorded.next_step(),
    };
    // The adapter names this project first.
    let project = snapshot
        .projects
        .first()
        .map(|p| p.id.clone())
        .ok_or_else(|| failed("person", "project-id-missing"))?;
    let policy = |key: &str| {
        supervision::config_value(main, key)
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default()
    };
    let (policies, _) = Policies::named(
        &policy("supervisor.allocator.itemPolicy"),
        &policy("supervisor.allocator.machinePolicy"),
    );

    let mut decided = Decisions::default();
    let appended = ledger.append(&mut |state| {
        // A newer seat has written: this run's answer no longer counts.
        if state.highest_seat_epoch() > held.epoch {
            return Vec::new();
        }
        snapshot.ledger = state.view(&filters);
        snapshot.next_step = state.next_step();
        decided = allocator::decide(&snapshot, &project, &policies);
        decided.bodies.clone()
    })?;
    if !appended.is_empty() {
        let keep_mb = supervision::config_count(main, "supervisor.allocator.snapshotKeepMb")
            .map_err(|e| failed("ledger", e))?;
        store(
            main,
            &decided.snapshot,
            &snapshot,
            keep_mb as u64 * 1024 * 1024,
        )
        .map_err(|e| failed("ledger", e))?;
    }
    seat.succeeded(&held)
}

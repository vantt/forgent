//! One run of the allocator, as a keeper run makes it before admission: settle the entries of this machine's claims,
//! refresh the seat, and if this machine holds it take one snapshot, decide, append under the seat's epoch and only
//! then renew the seat's time. Nothing is started here: admission and the keeper start from this machine's list,
//! which [`list`] reads.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fgos_supervision::allocator::policy::Policies;
use fgos_supervision::allocator::ports::{
    Conditions, Items, Ledger, Person, Phases, PortError, Rooms, Seat,
};
use fgos_supervision::allocator::snapshot::{Limits, SeatState, Snapshot, VERSION};
use fgos_supervision::allocator::{self, Decisions};
use fgos_supervision::ledger::{ClaimRef, Filters, State};
use fgos_supervision::wake::{
    LIST_STALE, NOT_LISTED, NO_SEAT_HOLDER, ORIGIN_UNREACHABLE, STORE_BEHIND,
};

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

/// What the last run saw that keeps this machine's list from being current, one of the wake door's words.
const LIST_STATUS: &str = ".fgos/runtime/allocator/list-status";

/// This machine's list as the ledger holds it: the plan directories listed for it, and the record keys of every
/// phase it may start (what is listed for it, then what it already runs), both top first. `unlisted` says why a start
/// neither names is held.
#[derive(Debug, Clone)]
pub struct List {
    pub plans: Vec<String>,
    pub records: Vec<String>,
    pub unlisted: &'static str,
}

impl Default for List {
    fn default() -> Self {
        List {
            plans: Vec::new(),
            records: Vec::new(),
            unlisted: NOT_LISTED,
        }
    }
}

/// The word of the reasons a list is not current.
fn word(text: &str) -> &'static str {
    [NO_SEAT_HOLDER, LIST_STALE, STORE_BEHIND, ORIGIN_UNREACHABLE]
        .into_iter()
        .find(|word| *word == text)
        .unwrap_or(NOT_LISTED)
}

/// The word a failed run leaves.
fn of_failure(why: &PortError) -> &'static str {
    let has = |codes: &[&str]| codes.iter().any(|code| why.detail.contains(code));
    if has(&["claim-git-unavailable", "claim-fetch-rejected"]) {
        ORIGIN_UNREACHABLE
    } else if has(&[
        "allocation-history-incomplete",
        "allocation-state-behind",
        "store-incomplete-history",
    ]) {
        STORE_BEHIND
    } else {
        NOT_LISTED
    }
}

/// This machine's list, read from the ledger of this clone and nothing else. A ledger that cannot be read whole lists
/// nothing.
pub fn list(main: &Path) -> List {
    let said = std::fs::read_to_string(main.join(LIST_STATUS)).unwrap_or_default();
    let mut list = List {
        unlisted: word(said.trim()),
        ..List::default()
    };
    let (state, _) = fgos_holder_lock::state_root();
    let Ok(machine) = supervision::machine_id() else {
        return list;
    };
    let read = AllocationLedger::open(main, &state, &supervision::writer())
        .and_then(|ledger| ledger.map(|ledger| ledger.read()).transpose());
    let recorded = match read {
        Ok(Some(recorded)) => recorded,
        Ok(None) => return list,
        Err(why) => {
            list.unlisted = of_failure(&why);
            return list;
        }
    };
    let listed = recorded.list_of(&machine);
    let started = recorded.started();
    list.plans = listed
        .iter()
        .filter_map(|phase| phase.artifact.strip_prefix("plan:").map(str::to_owned))
        .collect();
    let running = started
        .iter()
        .filter(|e| e.machine == machine)
        .map(|e| &e.phase);
    list.records = listed
        .iter()
        .chain(running)
        .map(|phase| super::phases::record_of(phase).0.to_owned())
        .collect();
    list
}

/// The snapshot of one instant, with what the ledger's view was filtered by.
pub(super) struct Taken {
    pub snapshot: Snapshot,
    pub claims: BTreeMap<String, ClaimRef>,
    pub keep_secs: u64,
}

/// Everything a decision is made on, as `adapters` read it now under the seat `seat`. A run decides on it; the board
/// shows it.
pub(super) fn take(
    main: &Path,
    adapters: &Adapters,
    recorded: &State,
    seat: SeatState,
    now: u64,
) -> Result<Taken, PortError> {
    let items = adapters.open_items()?;
    let claims: BTreeMap<String, ClaimRef> = items
        .iter()
        .flat_map(|item| &item.claims)
        .map(|c| (c.artifact.clone(), c.claim.clone()))
        .collect();
    let keep_hours = supervision::config_count(main, "supervisor.ledgerKeepHours")
        .map_err(|e| failed("items", e))?;
    let keep_secs = keep_hours as u64 * 3600;
    let view = recorded.view(&Filters {
        seat_epoch: seat.epoch,
        claims: &claims,
        now,
        keep_secs,
    });
    let snapshot = Snapshot {
        v: VERSION,
        taken_at: now,
        machine: supervision::machine_id().map_err(|e| failed("seat", e))?,
        seat,
        limits: limits(main)?,
        phases: adapters.phases(&items)?,
        machines: adapters.machines()?,
        projects: adapters.projects()?,
        conditions: adapters.judge(&view.waits)?,
        items,
        ledger: view,
        next_step: recorded.next_step(),
    };
    Ok(Taken {
        snapshot,
        claims,
        keep_secs,
    })
}

/// The two named policies of the project's configuration.
pub(super) fn policies(main: &Path) -> Policies {
    let named = |key: &str| {
        supervision::config_value(main, key)
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default()
    };
    Policies::named(
        &named("supervisor.allocator.itemPolicy"),
        &named("supervisor.allocator.machinePolicy"),
    )
    .0
}

/// One run for the project at `main`, leaving the word [`list`] answers with.
pub fn run(main: &Path) -> Result<(), PortError> {
    if !has_origin(main) {
        return Ok(());
    }
    let run = decide_once(main);
    let said = match &run {
        Ok(said) => said,
        Err(why) => of_failure(why),
    };
    let status = main.join(LIST_STATUS);
    // Only words change what is reported, never what is started: a failed write leaves the earlier one.
    if let Some(dir) = status.parent() {
        let _ = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&status, said));
    }
    run.map(drop)
}

fn decide_once(main: &Path) -> Result<&'static str, PortError> {
    let (state, _) = fgos_holder_lock::state_root();
    let machine = supervision::machine_id().map_err(|e| failed("seat", e))?;
    let writer = supervision::writer();
    let Some(ledger) = AllocationLedger::open(main, &state, &writer)? else {
        return Ok(NOT_LISTED);
    };
    // Work running at the first start of the release, and a start cut off before its entry, get one here.
    entries::settle(&ledger, main, &machine, true, None)?;
    // A wait is closed by the machine that holds its item, seat or no seat.
    super::pause::close_met_waits(main, &machine)?;

    let now = u64::try_from(supervision::now_secs()).unwrap_or(0);
    let seat = OriginSeat::new(main, &state, &machine, &writer, now);
    // A machine whose watcher starts nothing knows it cannot run the allocator.
    if !supervision::watcher_enabled(main) {
        seat.give_up()?;
        return Ok(NOT_LISTED);
    }
    let recorded = ledger.read()?;
    let held = seat.hold(recorded.highest_seat_epoch())?;
    if held.holder.as_deref() != Some(machine.as_str()) {
        let takeover = supervision::config_count(main, "supervisor.claimTakeoverAfterSec")
            .map_err(|e| failed("seat", e))? as u64;
        let stale = held
            .succeeded_at
            .is_none_or(|at| now.saturating_sub(at) > takeover);
        return Ok(match held.holder {
            None => NO_SEAT_HOLDER,
            Some(_) if stale => LIST_STALE,
            Some(_) => NOT_LISTED,
        });
    }

    let phases_of = recorded.started().into_iter().map(|e| e.phase).collect();
    let adapters = Adapters::new(main, phases_of)?;
    let Taken {
        mut snapshot,
        claims,
        keep_secs,
    } = take(main, &adapters, &recorded, held.clone(), now)?;
    let filters = Filters {
        seat_epoch: held.epoch,
        claims: &claims,
        now,
        keep_secs,
    };
    // The adapter names this project first.
    let project = snapshot
        .projects
        .first()
        .map(|p| p.id.clone())
        .ok_or_else(|| failed("person", "project-id-missing"))?;
    let policies = policies(main);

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
    adapters.report(&decided);
    seat.succeeded(&held)?;
    Ok(NOT_LISTED)
}

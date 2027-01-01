//! The host's side of the board: one look at the facts an allocator run decides on, and its printed form. Nothing is
//! written; the view itself is `allocator::board` of supervision.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use fgos_supervision::allocator;
use fgos_supervision::allocator::board::{Board, Facts, Page, PlanHold};
use fgos_supervision::allocator::ports::{Items, Ledger, PortError};
use fgos_supervision::allocator::snapshot::{SeatState, Snapshot};
use fgos_supervision::allocator::Decisions;
use fgos_supervision::ledger::State;
use fgos_supervision::pull_order;

use super::super::allocator_seat::OriginSeat;
use super::super::supervision;
use super::items::answered;
use super::ledger::AllocationLedger;
use super::{record, run, words, Adapters};

fn failed(port: &'static str, detail: impl ToString) -> PortError {
    PortError {
        port,
        detail: detail.to_string(),
    }
}

/// One look at the project.
pub struct Survey {
    pub(super) snapshot: Snapshot,
    pub(super) decisions: Decisions,
    facts: Facts,
    /// This project's id.
    project: String,
    /// The items each plan and discussion address stands for.
    pub(super) addresses: BTreeMap<String, Vec<String>>,
    /// The rows that carry a preference of their own.
    pub(super) preferring: BTreeSet<String>,
    /// The items pinned by the `host:` line of a plan's file, each with that plan's directory.
    pub(super) written: BTreeMap<String, String>,
}

impl Survey {
    pub fn board(&self, page: &Page) -> Board {
        allocator::board::board(
            &self.snapshot,
            &self.decisions,
            &self.facts,
            &self.project,
            page,
        )
    }

    /// Why the phase of `artifact` is not given to a machine, when the decisions say.
    pub fn reason_of(&self, artifact: &str) -> Option<String> {
        self.decisions
            .held
            .iter()
            .find(|h| h.phase.as_ref().is_some_and(|p| p.artifact == artifact))
            .map(|h| h.reason.code().to_owned())
    }
}

/// Reads the project at `main`; `neighbours` asks the other projects of this machine what they ask of the person.
pub fn survey(main: &Path, neighbours: bool) -> Result<Survey, PortError> {
    let (state, _) = fgos_holder_lock::state_root();
    let machine = supervision::machine_id().map_err(|e| failed("seat", e))?;
    let writer = supervision::writer();
    let recorded = match AllocationLedger::open(main, &state, &writer)? {
        Some(ledger) => ledger.read()?,
        None => State::default(),
    };
    let now = u64::try_from(supervision::now_secs()).unwrap_or(0);
    // A clone with no origin has no seat; one whose origin cannot be read does not know who holds it.
    let (seat, seat_unread) = match OriginSeat::new(main, &state, &machine, &writer, now).peek() {
        Ok(found) => (found, None),
        Err(why) if run::has_origin(main) => (None, Some(run::of_failure(&why).to_owned())),
        Err(_) => (None, None),
    };
    let seat = seat.unwrap_or(SeatState {
        holder: None,
        epoch: recorded.highest_seat_epoch(),
        succeeded_at: None,
    });
    let phases_of = recorded.started().into_iter().map(|e| e.phase).collect();
    let adapters = Adapters::viewing(main, phases_of, neighbours)?;
    let snapshot = run::take(main, &adapters, &recorded, seat, now)?.snapshot;
    let project = snapshot
        .projects
        .first()
        .map(|p| p.id.clone())
        .ok_or_else(|| failed("person", "project-id-missing"))?;
    let (policies, unknown) = run::policies(main);
    let decisions = allocator::decide(&snapshot, &project, &policies);
    let mut fell_back = record::fell_back(main);
    for notice in unknown.iter().chain(&decisions.notices) {
        if record::is_policy(notice) && !fell_back.contains(&notice.text) {
            fell_back.push(notice.text.clone());
        }
    }
    let would = allocator::board::would_place(&snapshot, &project, &policies);
    // Asked once already, so this is the same list.
    let open = adapters.open_items()?;
    let record = adapters.record("items")?;
    let titles = open
        .iter()
        .filter_map(|item| {
            let title = record.work.view.items.get(&item.id)?.title.clone();
            Some((item.id.clone(), title))
        })
        .collect();
    let holds = pull_order::plan_holds(&record.plans, &[], &record.work);
    let plan_holds = record
        .plans
        .iter()
        .filter_map(|plan| {
            let code = holds.get(&plan.dir)?.clone();
            Some((plan, code))
        })
        .flat_map(|(plan, code)| {
            pull_order::plan_items(plan, &record.work)
                .into_iter()
                .map(move |item| {
                    let hold = PlanHold {
                        artifact: format!("plan:{}", plan.dir),
                        code: code.clone(),
                    };
                    (item.id.clone(), hold)
                })
        })
        .collect();
    let mut addresses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for plan in &record.plans {
        addresses.insert(
            format!("plan:{}", plan.dir),
            pull_order::plan_items(plan, &record.work)
                .into_iter()
                .map(|item| item.id.clone())
                .collect(),
        );
    }
    for (dir, ids) in &record.work.discussions {
        addresses.insert(format!("discussion:{dir}"), ids.clone());
    }
    for id in record.work.view.items.keys() {
        addresses.insert(format!("discussion:{id}"), vec![id.clone()]);
    }
    // The items whose pin is the line of their plan's file: no command of the record removes it.
    let pins = super::super::backlog_host::Pins::read(main);
    let written = answered(&record.plans, &record.work)
        .into_iter()
        .filter_map(|(item, plans)| {
            let address = format!("plan:{}", plans.last()?.dir);
            let dir = pins.in_force(&record.work.view, &address)?.written_in?;
            Some((item, dir))
        })
        .collect();
    let preferring = record
        .work
        .view
        .items
        .iter()
        .filter(|(_, row)| row.prefer_host.is_some())
        .map(|(id, _)| id.clone())
        .collect();
    Ok(Survey {
        addresses,
        preferring,
        written,
        snapshot,
        decisions,
        facts: Facts {
            titles,
            plan_holds,
            would,
            fell_back,
            seat_unread,
        },
        project,
    })
}

fn word(value: &impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The board as a person reads it.
pub fn text(board: &Board) -> String {
    let mut out = String::new();
    let holder = board.seat.holder.as_deref().unwrap_or("-");
    let _ = write!(out, "seat {holder} epoch {}", board.seat.epoch);
    if let Some(why) = &board.seat.unread {
        let _ = write!(out, ", not read from origin: {why}");
    }
    out.push('\n');
    for row in &board.rows {
        let _ = write!(
            out,
            "{:>4} {} {} {}",
            row.order,
            row.item,
            word(&row.status),
            row.workflow.as_deref().unwrap_or("-")
        );
        if let Some(machine) = &row.machine {
            let _ = write!(out, " on {machine}");
            if let Some(rule) = &row.rule {
                let _ = write!(out, " ({rule})");
            }
        }
        if let Some(waiting) = &row.waiting {
            let _ = write!(out, " waits on {}", word(waiting));
        }
        for wait in &row.waits_for {
            let _ = write!(out, " [{} {}]", wait.item, word(&wait.condition));
        }
        if let Some(held) = &row.held_by {
            let _ = write!(out, " held by {held}");
        }
        if let Some(would) = &row.would {
            let _ = write!(out, " would go to {} ({})", would.machine, would.rule);
        }
        out.push('\n');
    }
    for line in &board.fell_back {
        let _ = writeln!(out, "{line}");
    }
    for hold in &board.holds {
        let _ = writeln!(out, "{}", words::hold(hold));
    }
    if let Some(more) = &board.more {
        let _ = writeln!(out, "{} rows left out: {more}", board.left_out);
    }
    for phase in &board.phases {
        let limit = phase.limit.as_deref().unwrap_or("-");
        let _ = writeln!(
            out,
            "phase {}: {} running, {} queued, limit {limit}",
            phase.workflow, phase.running, phase.queued
        );
    }
    for machine in &board.machines {
        let rooms: Vec<String> = machine
            .rooms
            .iter()
            .flatten()
            .map(|(kind, free)| format!("{} {free}", word(kind)))
            .collect();
        let _ = write!(
            out,
            "machine {}: room {} as of {}s ago",
            machine.id,
            if rooms.is_empty() {
                "unknown".to_owned()
            } else {
                rooms.join(", ")
            },
            machine.age_secs
        );
        if let Some(age) = machine.ledger_age_secs {
            let _ = write!(out, ", ledger {age}s old");
        }
        out.push('\n');
    }
    for project in &board.projects {
        match (project.working, project.waiting) {
            (Some(working), Some(waiting)) => {
                let _ = writeln!(
                    out,
                    "project {}: {working} with the person, {waiting} waiting for them",
                    project.id
                );
            }
            _ => {
                let _ = writeln!(out, "project {}: not readable", project.id);
            }
        }
    }
    out.trim_end().to_owned()
}

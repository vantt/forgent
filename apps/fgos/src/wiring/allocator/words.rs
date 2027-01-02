//! A pin, said in words: the machine of the next phase, how it stands, how many items are ahead there, what still
//! runs elsewhere and how to undo it. Composed here from the board's look at the project and the work-item record,
//! which learns nothing of machines beyond their ids.

use std::path::Path;

use fgos_supervision::allocator::ports::Ledger;
use fgos_supervision::allocator::snapshot::{Item, Machine, Phase, RoomKind};
use fgos_supervision::allocator::Reason;
use fgos_supervision::ledger::{Entry, Hold, HoldLevel, HoldScope, Status};
use fgos_work_item::model::view::View;

use super::super::backlog_host::Pins;
use super::super::supervision;
use super::board::{self, Survey};
use super::ledger::AllocationLedger;

/// A hold in words: what it covers, how hard, who placed it, since when, why, until when and how to release it.
pub fn hold(hold: &Hold) -> String {
    let scope = match &hold.scope {
        HoldScope::All => "everything".to_owned(),
        HoldScope::NeedsPerson => "all work that needs the person".to_owned(),
        HoldScope::Domain(name) => format!("the domain {name}"),
        HoldScope::Workflow(name) => format!("the workflow {name}"),
        HoldScope::Goal(id) => format!("the goal {id}"),
        HoldScope::Item(id) => format!("the item {id}"),
        HoldScope::Machine(id) => format!("the machine {id}"),
    };
    let level = match hold.level {
        HoldLevel::NoNew => "nothing new starts and running work finishes",
        HoldLevel::Pause => "nothing new starts and running work stops at its next safe point",
    };
    let by = hold.by.as_deref().unwrap_or("someone");
    let since = hold.since.as_deref().unwrap_or("an unknown time");
    let end = match &hold.until {
        Some(until) => format!("It ends at {until}"),
        None => "It has no end".to_owned(),
    };
    format!(
        "The hold {id} is on {scope}: {level}. Placed by {by} since {since}: {reason}. {end}. To release: fgos supervisor release-hold {id}",
        id = hold.hold,
        reason = hold.reason
    )
}

/// Whether there is something to say of `address`: a pin or a preference is in force, or the ledger of this clone
/// holds an entry of it. Read without asking origin.
pub fn concerns(root: &Path, view: &View, address: &str) -> bool {
    let preferred = view
        .artifact(address)
        .and_then(|a| a.prefer_host.as_ref())
        .or_else(|| view.items.get(address).and_then(|i| i.prefer_host.as_ref()));
    if preferred.is_some() || Pins::read(root).of(view, address).is_some() {
        return true;
    }
    let (state, _) = fgos_holder_lock::state_root();
    AllocationLedger::open(root, &state, &supervision::writer())
        .ok()
        .flatten()
        .and_then(|ledger| ledger.read().ok())
        .is_some_and(|recorded| {
            let entries = recorded.started().into_iter().map(|e| e.phase);
            let listed = supervision::machine_id()
                .ok()
                .into_iter()
                .flat_map(|me| recorded.list_of(&me));
            entries
                .chain(listed)
                .any(|phase| phase.artifact == address || phase.item == address)
        })
}

/// What to say of `address` at the clone `main`; `None` when it names no open item.
pub fn placement(main: &Path, address: &str) -> Option<String> {
    match board::survey(main, false) {
        Ok(survey) => survey.words(address),
        Err(why) => Some(format!(
            "Where {address} goes cannot be read here ({}: {}).",
            why.port, why.detail
        )),
    }
}

fn started(entry: &Entry) -> bool {
    matches!(entry.status, Status::Running | Status::Paused)
}

fn kind(room: RoomKind) -> &'static str {
    match room {
        RoomKind::Lead => "lead",
        RoomKind::FastLead => "fast lead",
        RoomKind::Planner => "planner",
        RoomKind::Worker => "worker",
        RoomKind::Session => "session",
    }
}

fn state_of(name: &str, machine: Option<&Machine>, phase: Option<&Phase>) -> String {
    let Some(machine) = machine.filter(|m| m.fresh || m.age_secs > 0) else {
        return format!("{name} has not been heard from.");
    };
    if !machine.fresh {
        return format!(
            "{name} is silent: last heard {} minutes ago.",
            machine.age_secs / 60
        );
    }
    let Some(phase) = phase else {
        return format!("{name} is reachable.");
    };
    let Some(rooms) = &machine.rooms else {
        return format!("{name} is reachable and publishes no rooms.");
    };
    let room = |kind| rooms.get(&kind).copied().unwrap_or(0);
    // A fast lead takes a lead's room beyond its reserve.
    let free = match phase.room {
        RoomKind::FastLead => room(RoomKind::FastLead) + room(RoomKind::Lead),
        other => room(other),
    };
    match free {
        0 => format!("{name} is full: no {} room is free.", kind(phase.room)),
        free => format!("{name} has room: {free} {} free.", kind(phase.room)),
    }
}

impl Survey {
    fn machine(&self, id: &str) -> Option<&Machine> {
        self.snapshot.machines.iter().find(|m| m.id == id)
    }

    fn name(&self, id: &str) -> String {
        match self.machine(id).and_then(|m| m.name.as_deref()) {
            Some(name) => format!("{name} ({id})"),
            None => id.to_owned(),
        }
    }

    /// The first open item, in value order, that `address` names or stands for.
    fn item(&self, address: &str) -> Option<&Item> {
        let stands = self.addresses.get(address);
        self.snapshot
            .items
            .iter()
            .find(|i| i.id == address || stands.is_some_and(|ids| ids.contains(&i.id)))
    }

    /// The items ahead of `item` on `machine`, in value order: those listed for it and those pinned to it that do
    /// not run there yet.
    fn ahead(&self, item: &str, machine: &str) -> usize {
        let entries = &self.snapshot.ledger.entries;
        let on = |id: &str, wanted: &dyn Fn(&Entry) -> bool| {
            entries
                .iter()
                .any(|e| e.phase.item == id && e.machine == machine && wanted(e))
        };
        self.snapshot
            .items
            .iter()
            .take_while(|i| i.id != item)
            .filter(|i| {
                on(&i.id, &|e| e.status == Status::Next)
                    || (i.pin.as_deref() == Some(machine) && !on(&i.id, &started))
            })
            .count()
    }

    /// What a pin, a preference or a listing of `address` means now; `None` when no open item stands for it.
    fn words(&self, address: &str) -> Option<String> {
        let item = self.item(address)?;
        let id = item.id.as_str();
        let entries: Vec<&Entry> = self
            .snapshot
            .ledger
            .entries
            .iter()
            .filter(|e| e.phase.item == id)
            .collect();
        let running: Vec<&Entry> = entries.iter().copied().filter(|e| started(e)).collect();
        let waiting: Vec<&Phase> = self
            .snapshot
            .phases
            .iter()
            .filter(|p| p.key.item == id && !running.iter().any(|e| e.phase == p.key))
            .collect();
        let phase = waiting
            .iter()
            .find(|p| p.key.artifact == address)
            .or_else(|| waiting.first())
            .copied();
        let listed = entries
            .iter()
            .find(|e| e.status == Status::Next)
            .map(|e| e.machine.as_str());
        let target = item.pin.as_deref().or(listed).or(item.hint.as_deref());

        let mut said = Vec::new();
        said.push(match (&item.pin, listed, &item.hint) {
            (Some(pin), _, _) => match item.pin_on.as_deref().filter(|on| *on != address) {
                Some(on) => format!("{id} is pinned to {}, by {on}.", self.name(pin)),
                None => format!("{id} is pinned to {}.", self.name(pin)),
            },
            (None, Some(listed), _) => format!("{id} is listed for {}.", self.name(listed)),
            (None, None, Some(hint)) => format!("{id} prefers {}.", self.name(hint)),
            (None, None, None) => format!("No machine is chosen for {id} yet."),
        });
        if let Some(target) = target {
            let name = self.name(target);
            if let Some(phase) = phase {
                said.push(format!("Its next phase is {}.", phase.key.workflow));
            }
            said.push(state_of(&name, self.machine(target), phase));
            said.push(match self.ahead(id, target) {
                0 => "No item is ahead of it there.".to_owned(),
                1 => "1 item is ahead of it there.".to_owned(),
                ahead => format!("{ahead} items are ahead of it there."),
            });
        }
        // A silent or full pinned machine is said above.
        let held = self
            .decisions
            .held
            .iter()
            .filter(|h| h.item == id && h.phase.as_ref() == phase.map(|p| &p.key))
            .find(|h| !matches!(h.reason, Reason::PinnedSilent | Reason::PinnedFull));
        if let Some(held) = held.filter(|_| phase.is_some()) {
            said.push(format!("It does not start yet: {}.", held.reason.code()));
        }
        let mut busy: Vec<(&str, &str)> = running
            .iter()
            .map(|e| (e.phase.artifact.as_str(), e.machine.as_str()))
            .chain(
                item.claims
                    .iter()
                    .map(|c| (c.artifact.as_str(), c.machine.as_str())),
            )
            .collect();
        busy.sort_unstable();
        busy.dedup();
        for (artifact, machine) in busy {
            let name = self.name(machine);
            said.push(match target {
                Some(target) if target != machine => {
                    format!("{artifact} still runs on {name} and ends there.")
                }
                _ => format!("{artifact} runs on {name} now."),
            });
        }
        if let Some(dir) = self.written.get(id) {
            said.push(format!(
                "The pin is written in the plan's file, not in the record. To undo: remove the `host:` line of plans/{dir}/plan.md"
            ));
        } else if item.pin.is_some() {
            let on = item.pin_on.as_deref().unwrap_or(id);
            said.push(format!("To undo: fgos backlog set {on} --no-host"));
        } else if item.hint.is_some() {
            let on = if self.preferring.contains(id) {
                id
            } else {
                address
            };
            said.push(format!("To undo: fgos backlog set {on} --no-prefer-host"));
        }
        Some(said.join(" "))
    }
}

//! The two replaceable choices: which item first, and which machine. A policy only ranks what every fixed rule has
//! already allowed, so a bad one ranks badly and breaks nothing: an answer that was not offered, an error or a panic
//! leaves the default in charge of that run, with one notice.

use std::panic::{catch_unwind, AssertUnwindSafe};

use super::snapshot::{Item, Machine, Phase};
use super::Notice;
use crate::ledger::{PhaseKey, PolicyRef};

pub const VALUE_ORDER: &str = "value-order";
pub const MOST_ROOM: &str = "most-room";

/// One phase of one item that may start.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    pub item: &'a Item,
    pub phase: &'a Phase,
    /// The item's place in the value order of the snapshot.
    pub position: usize,
}

/// One machine that can take the candidate.
#[derive(Debug, Clone, Copy)]
pub struct Offer<'a> {
    pub machine: &'a Machine,
    /// Starts it could take now, beyond what it is already listed for; zero or less for its one place ahead.
    pub free: i64,
}

pub trait ItemPolicy {
    fn name(&self) -> &str;
    fn version(&self) -> u32;
    /// Every candidate once, the first to be placed first.
    fn order(&self, candidates: &[Candidate<'_>]) -> Result<Vec<PhaseKey>, String>;
}

pub trait MachinePolicy {
    fn name(&self) -> &str;
    fn version(&self) -> u32;
    /// The id of one offered machine.
    fn choose(&self, candidate: &Candidate<'_>, offers: &[Offer<'_>]) -> Result<String, String>;
}

/// How near its end an item is, for ordering items of equal value. `0` hops means no phase is known to be ahead,
/// which is not the same as being at the end, so it sorts last.
fn nearness(hops_left: u32) -> u32 {
    match hops_left {
        0 => u32::MAX,
        hops => hops,
    }
}

/// The default order: the value order of the snapshot, and among items of equal value the one nearer its end.
pub(super) fn value_key<'a>(c: &Candidate<'a>) -> (u32, u32, usize, &'a PhaseKey) {
    (
        c.item.value_class,
        nearness(c.phase.hops_left),
        c.position,
        &c.phase.key,
    )
}

fn value_order(candidates: &[Candidate<'_>]) -> Vec<PhaseKey> {
    let mut ordered: Vec<&Candidate<'_>> = candidates.iter().collect();
    ordered.sort_by_key(|c| value_key(c));
    ordered.into_iter().map(|c| c.phase.key.clone()).collect()
}

fn most_room(offers: &[Offer<'_>]) -> Option<String> {
    offers
        .iter()
        .max_by(|a, b| (a.free, &b.machine.id).cmp(&(b.free, &a.machine.id)))
        .map(|o| o.machine.id.clone())
}

#[derive(Debug, Clone, Copy)]
pub struct ValueOrder;

impl ItemPolicy for ValueOrder {
    fn name(&self) -> &str {
        VALUE_ORDER
    }
    fn version(&self) -> u32 {
        1
    }
    fn order(&self, candidates: &[Candidate<'_>]) -> Result<Vec<PhaseKey>, String> {
        Ok(value_order(candidates))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MostRoom;

impl MachinePolicy for MostRoom {
    fn name(&self) -> &str {
        MOST_ROOM
    }
    fn version(&self) -> u32 {
        1
    }
    fn choose(&self, _: &Candidate<'_>, offers: &[Offer<'_>]) -> Result<String, String> {
        most_room(offers).ok_or_else(|| "nothing was offered".to_owned())
    }
}

/// The pair one run decides with.
pub struct Policies {
    pub item: Box<dyn ItemPolicy>,
    pub machine: Box<dyn MachinePolicy>,
}

impl Default for Policies {
    fn default() -> Self {
        Policies {
            item: Box::new(ValueOrder),
            machine: Box::new(MostRoom),
        }
    }
}

impl Policies {
    /// [`Registry::named`] over the policies this build ships.
    pub fn named(item: &str, machine: &str) -> (Policies, Vec<Notice>) {
        Registry::default().named(item, machine)
    }
}

pub type MakeItemPolicy = fn() -> Box<dyn ItemPolicy>;
pub type MakeMachinePolicy = fn() -> Box<dyn MachinePolicy>;

/// The policies a build knows by name. It holds only how to make each one, so it can be handed to another thread.
#[derive(Clone)]
pub struct Registry {
    items: Vec<(&'static str, MakeItemPolicy)>,
    machines: Vec<(&'static str, MakeMachinePolicy)>,
}

impl Default for Registry {
    fn default() -> Self {
        Registry {
            items: vec![(VALUE_ORDER, || Box::new(ValueOrder))],
            machines: vec![(MOST_ROOM, || Box::new(MostRoom))],
        }
    }
}

fn unknown(kind: &str, name: &str, known: &[&str], then: &str) -> Notice {
    Notice {
        key: format!("policy-unknown:{kind}:{name}"),
        item: None,
        text: format!(
            "unknown {kind} policy {name:?}; known: {}. {then}",
            known.join(", ")
        ),
    }
}

fn find<T: Copy>(all: &[(&'static str, T)], name: &str) -> Option<T> {
    all.iter().find(|(known, _)| *known == name).map(|p| p.1)
}

fn names<T>(all: &[(&'static str, T)]) -> Vec<&'static str> {
    all.iter().map(|(name, _)| *name).collect()
}

impl Registry {
    pub fn add_item(&mut self, name: &'static str, make: MakeItemPolicy) {
        self.items.push((name, make));
    }

    pub fn add_machine(&mut self, name: &'static str, make: MakeMachinePolicy) {
        self.machines.push((name, make));
    }

    /// The policies the configuration names (`supervisor.allocator.itemPolicy` and `machinePolicy`). An unknown name
    /// leaves the default in charge and says which names are known.
    pub fn named(&self, item: &str, machine: &str) -> (Policies, Vec<Notice>) {
        let mut policies = Policies::default();
        let mut notices = Vec::new();
        match find(&self.items, item) {
            Some(make) => policies.item = make(),
            None => notices.push(unknown(
                "item",
                item,
                &names(&self.items),
                &format!("{VALUE_ORDER} decides."),
            )),
        }
        match find(&self.machines, machine) {
            Some(make) => policies.machine = make(),
            None => notices.push(unknown(
                "machine",
                machine,
                &names(&self.machines),
                &format!("{MOST_ROOM} decides."),
            )),
        }
        (policies, notices)
    }

    /// What is wrong with the names of a shadow pair; an empty name is no choice.
    pub fn unknown_shadows(&self, item: &str, machine: &str) -> Vec<Notice> {
        let mut notices = Vec::new();
        if !item.is_empty() && find(&self.items, item).is_none() {
            let known = names(&self.items);
            notices.push(unknown(
                "shadow item",
                item,
                &known,
                "No shadow item policy runs.",
            ));
        }
        if !machine.is_empty() && find(&self.machines, machine).is_none() {
            let known = names(&self.machines);
            let then = "No shadow machine policy runs.";
            notices.push(unknown("shadow machine", machine, &known, then));
        }
        notices
    }
}

/// The policies of one run, each replaced by its default from the first answer that cannot be used.
pub(super) struct Guarded<'a> {
    policies: &'a Policies,
    item_failed: bool,
    machine_failed: bool,
    pub(super) notices: Vec<Notice>,
}

fn attempt<T>(call: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(call)).unwrap_or_else(|_| Err("it panicked".to_owned()))
}

fn failed(kind: &str, name: &str, version: u32, why: &str) -> Notice {
    Notice {
        key: format!("policy-failed:{kind}:{name}:{version}"),
        item: None,
        text: format!(
            "{kind} policy {name} {version} failed: {why}. The default decides this run."
        ),
    }
}

impl<'a> Guarded<'a> {
    pub(super) fn new(policies: &'a Policies) -> Self {
        Guarded {
            policies,
            item_failed: false,
            machine_failed: false,
            notices: Vec::new(),
        }
    }

    pub(super) fn item_ref(&self) -> PolicyRef {
        if self.item_failed {
            reference(VALUE_ORDER, ValueOrder.version())
        } else {
            reference(self.policies.item.name(), self.policies.item.version())
        }
    }

    pub(super) fn machine_ref(&self) -> PolicyRef {
        if self.machine_failed {
            reference(MOST_ROOM, MostRoom.version())
        } else {
            reference(
                self.policies.machine.name(),
                self.policies.machine.version(),
            )
        }
    }

    pub(super) fn order(&mut self, candidates: &[Candidate<'_>]) -> Vec<PhaseKey> {
        let policy = &self.policies.item;
        let answer = attempt(|| policy.order(candidates)).and_then(|answer| {
            let mut offered: Vec<&PhaseKey> = candidates.iter().map(|c| &c.phase.key).collect();
            let mut named: Vec<&PhaseKey> = answer.iter().collect();
            offered.sort();
            named.sort();
            if offered == named {
                Ok(answer)
            } else {
                Err("its answer is not the offered items, each once".to_owned())
            }
        });
        answer.unwrap_or_else(|why| {
            self.item_failed = true;
            self.notices
                .push(failed("item", policy.name(), policy.version(), &why));
            value_order(candidates)
        })
    }

    /// `offers` is not empty.
    pub(super) fn choose(&mut self, candidate: &Candidate<'_>, offers: &[Offer<'_>]) -> String {
        let fallback = || most_room(offers).unwrap_or_default();
        if self.machine_failed {
            return fallback();
        }
        let policy = &self.policies.machine;
        let answer = attempt(|| policy.choose(candidate, offers)).and_then(|id| {
            if offers.iter().any(|o| o.machine.id == id) {
                Ok(id)
            } else {
                Err(format!("it chose {id:?}, which was not offered"))
            }
        });
        answer.unwrap_or_else(|why| {
            self.machine_failed = true;
            self.notices
                .push(failed("machine", policy.name(), policy.version(), &why));
            fallback()
        })
    }
}

fn reference(name: &str, version: u32) -> PolicyRef {
    PolicyRef {
        name: name.to_owned(),
        version,
    }
}

//! The limits of the two resources, a machine and the person: what is in use, what is listed ahead and what queues.

use std::collections::{BTreeMap, BTreeSet};

use fgos_identity::text::iso_utc_secs;

use super::snapshot::{Limits, Machine, Phase, Project, RoomKind, WithPerson};
use super::Reason;

/// The owner's cap on planners and leads together on one machine.
pub const PLAN_CAP: usize = 2;

/// What the machines are listed for: starts decided and not yet taken.
#[derive(Debug, Clone, Default)]
pub(super) struct Listed {
    rooms: BTreeMap<(String, RoomKind), i64>,
    /// The heads with a room listed, by machine.
    heads: BTreeSet<(String, String)>,
}

impl Listed {
    fn count(&self, machine: &str, kind: RoomKind) -> i64 {
        self.rooms
            .get(&(machine.to_owned(), kind))
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn take(&mut self, machine: &str, kind: RoomKind) {
        *self.rooms.entry((machine.to_owned(), kind)).or_default() += 1;
    }

    /// Whether `head` already has a room listed on `machine`: a head is one session however many claims it holds, so
    /// it takes one room of its machine.
    pub(super) fn has_head(&self, machine: &str, head: Option<&str>) -> bool {
        head.is_some_and(|head| self.heads.contains(&(machine.to_owned(), head.to_owned())))
    }

    /// [`Listed::take`] for work under a claim of `head`, once for that head.
    pub(super) fn take_of(&mut self, machine: &str, kind: RoomKind, head: Option<&str>) {
        if self.has_head(machine, head) {
            return;
        }
        if let Some(head) = head {
            self.heads.insert((machine.to_owned(), head.to_owned()));
        }
        self.take(machine, kind);
    }

    /// A room that a pause frees.
    pub(super) fn give(&mut self, machine: &str, kind: RoomKind) {
        *self.rooms.entry((machine.to_owned(), kind)).or_default() -= 1;
    }

    /// Whether the machine is out of room for the phase and a pause of a `paused` room there would give it one.
    /// Judged with nothing listed: what is listed ahead takes a freed room first and ends, so the start still needs
    /// it, and while a room is physically free nothing is given up.
    pub(super) fn frees(
        machine: &Machine,
        paused: RoomKind,
        phase: &Phase,
        limits: &Limits,
    ) -> bool {
        let mut list = Listed::default();
        let start = |list: &Listed| {
            list.free(machine, phase, limits)
                .filter(|_| list.under_planner_cap(machine, phase))
        };
        let out = start(&list).is_none_or(|free| free <= 0);
        list.give(&machine.id, paused);
        out && start(&list).is_some_and(|free| free > 0)
    }

    /// Free starts of the phase's kind beyond what is listed; the list may hold one more than that. A fast lead
    /// uses its reserve first and then a lead room, as a lead does. None for a machine that publishes no rooms.
    pub(super) fn free(&self, machine: &Machine, phase: &Phase, limits: &Limits) -> Option<i64> {
        let rooms = machine.rooms.as_ref()?;
        let room = |kind| i64::from(rooms.get(&kind).copied().unwrap_or(0));
        let listed = |kind| self.count(&machine.id, kind);
        let reserve = room(RoomKind::FastLead).min(i64::from(limits.fast_lane_leads));
        let beyond_reserve = (listed(RoomKind::FastLead) - reserve).max(0);
        let free_leads = room(RoomKind::Lead) - listed(RoomKind::Lead) - beyond_reserve;
        Some(match phase.room {
            RoomKind::Lead => free_leads,
            RoomKind::FastLead => (reserve - listed(RoomKind::FastLead)).max(0) + free_leads,
            kind => room(kind) - listed(kind),
        })
    }

    /// Whether the list has a place left: the free rooms and one ahead, so a machine that frees up has work.
    pub(super) fn has_place(&self, machine: &Machine, phase: &Phase, limits: &Limits) -> bool {
        self.free(machine, phase, limits).is_some_and(|f| f >= 0)
    }

    /// The owner's cap on planners and leads together, which bounds the start of a planner.
    pub(super) fn under_planner_cap(&self, machine: &Machine, phase: &Phase) -> bool {
        phase.room != RoomKind::Planner
            || i64::from(machine.planners_and_leads)
                + self.count(&machine.id, RoomKind::Planner)
                + self.count(&machine.id, RoomKind::Lead)
                < PLAN_CAP as i64
    }
}

/// What stands in the queues: items in front of a phase that have not started.
#[derive(Debug, Clone, Default)]
pub(super) struct Queues {
    /// Results waiting for the person.
    person: u32,
    /// Items in front of each phase that needs only a machine.
    machine: BTreeMap<String, u32>,
}

impl Queues {
    pub(super) fn new<'a>(
        open_results: u32,
        unstarted: impl IntoIterator<Item = &'a Phase>,
    ) -> Queues {
        let mut queues = Queues {
            person: open_results,
            ..Queues::default()
        };
        for phase in unstarted {
            if phase.person == Some(WithPerson::During) {
                queues.person += 1;
            } else {
                *queues
                    .machine
                    .entry(phase.key.workflow.clone())
                    .or_default() += 1;
            }
        }
        queues
    }

    /// Why the queue after this phase has no room, if it has none.
    pub(super) fn full(&self, phase: &Phase, limits: &Limits) -> Option<Reason> {
        if phase.may_reach_person && self.person >= limits.person_waiting {
            return Some(Reason::PersonWaiting);
        }
        phase
            .next
            .iter()
            .any(|next| {
                self.machine
                    .get(next)
                    .is_some_and(|n| *n >= limits.machine_waiting)
            })
            .then_some(Reason::MachineQueue)
    }
}

/// The person's places, shared by every project of the deciding machine.
#[derive(Debug, Clone, Copy)]
pub(super) struct Person {
    /// Entries worked on with the person, everywhere.
    pub(super) running: u32,
    /// The places this project may still fill, of the free ones.
    pub(super) share: u32,
}

impl Person {
    /// A free place goes to the waiting project with the fewest entries, then the longest wait, then the smaller
    /// id. Another project waits while its request for a place has not lapsed; this one waits from `since`.
    pub(super) fn new(
        limit: u32,
        running: u32,
        now: u64,
        here: (&str, u32, u64),
        projects: &[Project],
    ) -> Person {
        let mut waiting: Vec<(u32, u64, &str)> = projects
            .iter()
            .filter(|p| p.id != here.0)
            .filter_map(|p| {
                let request = p.place_request.as_ref()?;
                (iso_utc_secs(&request.until)? > now).then_some((
                    p.load?.working,
                    iso_utc_secs(&request.since)?,
                    p.id.as_str(),
                ))
            })
            .collect();
        waiting.push((here.1, here.2, here.0));
        let mut share = 0;
        for _ in running..limit {
            let Some(first) = waiting.iter_mut().min() else {
                break;
            };
            if first.2 == here.0 {
                share += 1;
            }
            first.0 += 1;
        }
        Person { running, share }
    }

    pub(super) fn full(&self, phase: &Phase, limit: u32) -> Option<Reason> {
        if phase.person != Some(WithPerson::During) {
            None
        } else if self.running >= limit {
            Some(Reason::PersonRunning)
        } else {
            (self.share == 0).then_some(Reason::PersonYielded)
        }
    }

    pub(super) fn take(&mut self, phase: &Phase) {
        if phase.person == Some(WithPerson::During) {
            self.running += 1;
            self.share = self.share.saturating_sub(1);
        }
    }
}

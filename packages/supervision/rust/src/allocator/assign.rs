//! One run: what may start, in which order, on which machine, and how that differs from what the ledger lists.

use std::collections::{BTreeMap, BTreeSet};

use fgos_identity::text::{iso_utc, iso_utc_secs};
use sha2::{Digest, Sha256};

use super::holds;
use super::limits::{Listed, Person, Queues};
use super::policy::{value_key, Candidate, Guarded, Offer, Policies};
use super::snapshot::{Item, Machine, Phase, RoomKind, Snapshot, WithPerson};
use super::waits::{self, Graph, GIVEN_ROOM, WAIT_ENDED};
use super::{Decisions, Held, Notice, Reason};
use crate::ledger::{
    Action, Assigned, Body, Decision, Directed, Entry, FailReason, PhaseKey, PlaceRequest,
    PlaceRequested, Report, Reported, Status,
};

/// The rule of a pause the owner's hold asks for.
const HELD: &str = "held";

/// How long a request for a place with the person stands unless renewed, in seconds.
pub const PLACE_REQUEST_SECS: u64 = 1800;

/// The snapshot with every list whose order means nothing put in one order. Items stay in value order.
fn canonical(snapshot: &Snapshot) -> Snapshot {
    let mut s = snapshot.clone();
    for item in &mut s.items {
        item.blocked_by.sort();
        item.claims
            .sort_by(|a, b| (&a.artifact, &a.machine).cmp(&(&b.artifact, &b.machine)));
    }
    s.phases.sort_by(|a, b| a.key.cmp(&b.key));
    s.phases.dedup_by(|a, b| a.key == b.key);
    s.machines.sort_by(|a, b| a.id.cmp(&b.id));
    s.projects.sort_by(|a, b| a.id.cmp(&b.id));
    s.ledger
        .entries
        .sort_by(|a, b| (&a.phase, &a.entry).cmp(&(&b.phase, &b.entry)));
    s.conditions
        .heavy_queues
        .sort_by(|a, b| (&a.machine, &a.step).cmp(&(&b.machine, &b.step)));
    s.ledger.waits.sort();
    s.ledger.holds.sort();
    s
}

/// The name of a snapshot: equal facts give the equal name.
pub fn digest(snapshot: &Snapshot) -> String {
    let bytes = serde_json::to_vec(&canonical(snapshot)).unwrap_or_default();
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A machine chosen for a candidate, and by what.
struct Placed {
    machine: String,
    decision: Decision,
}

/// The facts every placement reads.
struct Run<'a> {
    snapshot: &'a Snapshot,
    name: String,
    machines: BTreeMap<&'a str, &'a Machine>,
    /// The entry already listed ahead for a phase.
    next: BTreeMap<&'a PhaseKey, &'a Entry>,
}

impl<'a> Run<'a> {
    fn heard(&self, machine: &str) -> Option<&'a Machine> {
        self.machines.get(machine).copied().filter(|m| m.fresh)
    }

    fn machine_hold(&self, machine: &str) -> Option<String> {
        let s = self.snapshot;
        holds::on_machine(&s.ledger.holds, s.taken_at, machine).map(|h| h.hold.clone())
    }

    /// Whether this phase starts under a claim an older release does not take, while a machine heard from runs one:
    /// it publishes no rooms. Discovery and shaping are the starts under a discussion's address that are no planner's.
    fn older_machine_beside(&self, phase: &Phase) -> bool {
        matches!(phase.room, RoomKind::Worker | RoomKind::Session)
            && phase.key.artifact.starts_with("discussion:")
            && self.machines.values().any(|m| m.fresh && m.rooms.is_none())
    }

    /// Why this phase of this item is not allowed to start anywhere, whatever the load is.
    fn refused(&self, c: &Candidate<'_>) -> Option<Reason> {
        let s = self.snapshot;
        if let Some(hold) = holds::on_item(&s.ledger.holds, s.taken_at, c.item, c.phase) {
            return Some(Reason::Held(hold.hold.clone()));
        }
        if !c.phase.rounds_left {
            return Some(Reason::RoundsUsedUp);
        }
        if claimed(c.item, &c.phase.key).is_some() {
            return Some(Reason::ClaimedElsewhere);
        }
        if self.older_machine_beside(c.phase) {
            return Some(Reason::OlderMachine);
        }
        if !c.item.triaged {
            return Some(Reason::NotTriaged);
        }
        if !c.item.approved {
            return Some(Reason::NotApproved);
        }
        if !c.item.blocked_by.is_empty() {
            return Some(Reason::DependsOnOpen);
        }
        let pin = c.item.pin.as_deref()?;
        if self.heard(pin).is_none() {
            return Some(Reason::PinnedSilent);
        }
        self.machine_hold(pin).map(Reason::Held)
    }

    /// The machines that could take the candidate: with `free_now`, only those with a room free at once.
    fn offers(
        &self,
        c: &Candidate<'_>,
        listed: &Listed,
        free_now: bool,
    ) -> Result<Vec<Offer<'a>>, Reason> {
        let limits = &self.snapshot.limits;
        let allowed: Vec<&'a Machine> = self
            .machines
            .values()
            .copied()
            .filter(|m| m.fresh && self.machine_hold(&m.id).is_none())
            .filter(|m| c.item.pin.as_ref().is_none_or(|pin| *pin == m.id))
            .collect();
        let full = if c.item.pin.is_some() {
            Reason::PinnedFull
        } else {
            Reason::NoRoom
        };
        let with_place: Vec<&'a Machine> = allowed
            .into_iter()
            .filter(|m| listed.has_place(m, c.phase, limits))
            .collect();
        let capped: Vec<&'a Machine> = with_place
            .iter()
            .copied()
            .filter(|m| listed.under_planner_cap(m, c.phase))
            .collect();
        if capped.is_empty() && !with_place.is_empty() {
            return Err(Reason::PlannerCap);
        }
        let offers: Vec<Offer<'a>> = capped
            .into_iter()
            .filter_map(|machine| {
                let free = listed.free(machine, c.phase, limits)?;
                (!free_now || free > 0).then_some(Offer { machine, free })
            })
            .collect();
        if offers.is_empty() {
            Err(full)
        } else {
            Ok(offers)
        }
    }

    /// Pin, then hint while its machine has a room free, then the machine the entry is already listed on while that
    /// is as good as any, then the machine policy.
    fn place(
        &self,
        c: &Candidate<'_>,
        listed: &Listed,
        guard: &mut Guarded<'_>,
    ) -> Result<Placed, Reason> {
        let offers = self.offers(c, listed, false)?;
        let offered = |id: &str| offers.iter().find(|o| o.machine.id == id);
        let by_rule = |machine: &str, rule: &str, guard: &Guarded<'_>| Placed {
            machine: machine.to_owned(),
            decision: Decision {
                rule: rule.to_owned(),
                policy: Some(guard.item_ref()),
                snapshot: Some(self.name.clone()),
            },
        };
        if let Some(pin) = c.item.pin.as_deref() {
            return Ok(by_rule(pin, "pin", guard));
        }
        if let Some(hint) = c.item.hint.as_deref() {
            if offered(hint).is_some_and(|o| o.free > 0) {
                return Ok(by_rule(hint, "hint", guard));
            }
        }
        if let Some(entry) = self.next.get(&c.phase.key) {
            if let Some(held) = offered(&entry.machine) {
                if held.free > 0 || offers.iter().all(|o| o.free <= 0) {
                    return Ok(by_rule(&entry.machine, "kept", guard));
                }
            }
        }
        let machine = guard.choose(c, &offers);
        let policy = guard.machine_ref();
        Ok(Placed {
            machine,
            decision: Decision {
                rule: policy.name.clone(),
                policy: Some(policy),
                snapshot: Some(self.name.clone()),
            },
        })
    }
}

fn claimed<'a>(item: &'a Item, phase: &PhaseKey) -> Option<&'a str> {
    item.claims
        .iter()
        .find(|claim| claim.artifact == phase.artifact)
        .map(|claim| claim.machine.as_str())
}

fn silent_pin(item: &Item, machine: Option<&Machine>, pin: &str) -> Notice {
    let name = machine.and_then(|m| m.name.as_deref()).unwrap_or(pin);
    let pinned = item.pin_on.as_deref().unwrap_or(&item.id);
    Notice {
        key: format!("pinned-silent:{}:{pin}", item.id),
        item: Some(item.id.clone()),
        text: format!(
            "{id} waits for {name}, which is silent. To let another machine take it: fgos backlog set {pinned} --no-host",
            id = item.id
        ),
    }
}

/// Decide for the project `project` on one snapshot. A pure function of its arguments.
pub fn decide(snapshot: &Snapshot, project: &str, policies: &Policies) -> Decisions {
    let snapshot = canonical(snapshot);
    let s = &snapshot;
    let now = s.taken_at;
    let mut guard = Guarded::new(policies);
    let mut out = Decisions {
        snapshot: digest(s),
        unreadable: s
            .projects
            .iter()
            .filter(|p| p.load.is_none())
            .map(|p| p.id.clone())
            .collect(),
        ..Decisions::default()
    };
    let run = Run {
        snapshot: s,
        name: out.snapshot.clone(),
        machines: s.machines.iter().map(|m| (m.id.as_str(), m)).collect(),
        next: s
            .ledger
            .entries
            .iter()
            .filter(|e| e.status == Status::Next)
            .map(|e| (&e.phase, e))
            .collect(),
    };

    let items: BTreeMap<&str, (usize, &Item)> = s
        .items
        .iter()
        .enumerate()
        .map(|(at, item)| (item.id.as_str(), (at, item)))
        .collect();
    let started: BTreeMap<&PhaseKey, &Entry> = s
        .ledger
        .entries
        .iter()
        .filter(|e| matches!(e.status, Status::Running | Status::Paused))
        .map(|e| (&e.phase, e))
        .collect();

    // Sort the phase rows into what is being started, and what is still open to a decision.
    let mut listed = Listed::default();
    let mut unstarted: Vec<Candidate<'_>> = Vec::new();
    // The claim of each entry that is worked on with the person.
    let mut with_person = Vec::new();
    for phase in &s.phases {
        let Some(&(position, item)) = items.get(phase.key.item.as_str()) else {
            continue;
        };
        let during = phase.person == Some(WithPerson::During);
        if let Some(entry) = started.get(&phase.key) {
            if during {
                with_person.push(entry.claim.as_ref());
            }
            continue;
        }
        if let Some(entry) = run.next.get(&phase.key) {
            if claimed(item, &phase.key) == Some(entry.machine.as_str()) {
                // Its machine has won the claim: the start is under way and is not decided again.
                let held = item
                    .claims
                    .iter()
                    .find(|c| c.artifact == phase.key.artifact)
                    .map(|c| &c.claim);
                listed.take_of(&entry.machine, phase.room, held.and_then(|c| s.head_of(c)));
                if during {
                    with_person.push(held);
                }
                continue;
            }
        }
        unstarted.push(Candidate {
            item,
            phase,
            position,
        });
    }
    // An item waits for its silent machine while something of it could start, or is claimed or running there.
    for item in &s.items {
        let Some(pin) = item.pin.as_deref().filter(|pin| run.heard(pin).is_none()) else {
            continue;
        };
        let waits = item.claims.iter().any(|claim| claim.machine == pin)
            || s.ledger.entries.iter().any(|e| {
                e.phase.item == item.id
                    && e.machine == pin
                    && matches!(e.status, Status::Running | Status::Paused)
            })
            || s.phases.iter().any(|phase| {
                phase.key.item == item.id
                    && phase.rounds_left
                    && item.triaged
                    && item.approved
                    && item.blocked_by.is_empty()
                    && holds::on_item(&s.ledger.holds, now, item, phase).is_none()
            });
        if waits {
            out.notices
                .push(silent_pin(item, run.machines.get(pin).copied(), pin));
        }
    }
    unstarted.sort_by_key(|c| value_key(c));

    // A resumed entry heads the list of its machine: it takes its room before anything unstarted.
    let graph = Graph::new(s);
    let position = |id: &str| items.get(id).map_or(usize::MAX, |(at, _)| *at);
    let mut resuming = graph.to_resume();
    resuming.sort_by_key(|e| (position(&e.phase.item), &e.phase, &e.entry));
    let resumed: BTreeSet<&str> = resuming.iter().map(|e| e.phase.item.as_str()).collect();
    graph.give_back_pausing(&mut listed, &resumed);
    let mut directed: Vec<(&str, Action, &str)> = resuming
        .iter()
        .map(|e| (e.entry.as_str(), Action::Resume, WAIT_ENDED))
        .collect();
    // A standing `pause` hold stops what runs in its scope at its next safe point. A discovery is one short run with
    // no session to stop: it finishes.
    for entry in &s.ledger.entries {
        let told = entry.directed.as_ref().map(|d| d.action);
        let runs = match entry.status {
            Status::Running => told != Some(Action::Pause),
            Status::Paused => told == Some(Action::Resume),
            _ => false,
        };
        let worker = waits::row(s, entry).is_some_and(|row| row.room == RoomKind::Worker);
        if runs && !worker && holds::pausing(s, entry).is_some() {
            directed.push((&entry.entry, Action::Pause, HELD));
        }
    }
    let mut back: Vec<&Entry> = s
        .ledger
        .entries
        .iter()
        .filter(|e| e.status == Status::Paused && holds::pausing(s, e).is_none())
        .filter(|e| {
            e.directed
                .as_ref()
                .is_some_and(|d| d.action == Action::Resume)
                || resuming.iter().any(|r| r.entry == e.entry)
        })
        .collect();
    back.sort_by_key(|e| (position(&e.phase.item), &e.phase, &e.entry));
    for entry in back {
        let Some(phase) = waits::row(s, entry) else {
            continue;
        };
        // Resumed with a sibling of the same head, which already took the room.
        let head = entry.claim.as_ref().and_then(|c| s.head_of(c));
        if listed.has_head(&entry.machine, head) {
            continue;
        }
        let full = run
            .heard(&entry.machine)
            .and_then(|m| listed.free(m, phase, &s.limits))
            .is_some_and(|free| free <= 0);
        let item = items.get(entry.phase.item.as_str()).map(|(_, item)| *item);
        if let Some(item) = item.filter(|_| full) {
            let gave = graph.giver(item, |machine, room| {
                machine == entry.machine
                    && run
                        .heard(machine)
                        .is_some_and(|m| Listed::frees(m, room, phase, &s.limits))
            });
            if let Some((giver, room)) =
                gave.filter(|(giver, _)| directed.iter().all(|(entry, ..)| *entry != giver.entry))
            {
                listed.give(&giver.machine, room);
                directed.push((&giver.entry, Action::Pause, GIVEN_ROOM));
            }
        }
        listed.take_of(&entry.machine, phase.room, head);
    }

    let with_person = s.places(with_person);
    let here = s.projects.iter().find(|p| p.id == project);
    let load = here.and_then(|p| p.load);
    let others = || s.projects.iter().filter(|p| p.id != project);
    let running = with_person.max(load.map_or(0, |l| l.working))
        + others()
            .filter_map(|p| p.load)
            .map(|l| l.working)
            .sum::<u32>();
    let open_results: u32 = s
        .projects
        .iter()
        .filter_map(|p| p.load)
        .map(|l| l.waiting)
        .sum();
    let queues = Queues::new(
        open_results,
        unstarted
            .iter()
            .filter(|c| claimed(c.item, &c.phase.key).is_none())
            .map(|c| c.phase),
    );
    let since = s
        .ledger
        .place_request
        .as_ref()
        .and_then(|r| iso_utc_secs(&r.since))
        .unwrap_or(now);
    let mut person = Person::new(
        s.limits.person_running,
        running,
        now,
        (
            project,
            load.map_or(0, |l| l.working).max(with_person),
            since,
        ),
        &s.projects,
    );

    // What the fixed rules refuse never reaches a policy.
    let mut allowed: Vec<Candidate<'_>> = Vec::new();
    let mut refused: BTreeMap<&PhaseKey, Reason> = BTreeMap::new();
    for c in &unstarted {
        match run.refused(c) {
            Some(reason) => {
                refused.insert(&c.phase.key, reason);
            }
            None => allowed.push(*c),
        }
    }

    // Two kinds pass the limits of the queues, never those of what is running: the first item of the value order that
    // could start now, and an item something waits for.
    let startable = |c: &&Candidate<'_>, free_now: bool| {
        person.full(c.phase, s.limits.person_running).is_none()
            && run.offers(c, &listed, free_now).is_ok()
    };
    let first: Option<&PhaseKey> = allowed
        .iter()
        .find(|c| startable(c, true))
        .or_else(|| allowed.iter().find(|c| startable(c, false)))
        .map(|c| &c.phase.key);
    let awaited = graph.awaited();
    let passes_queues =
        |c: &Candidate<'_>| first == Some(&c.phase.key) || awaited.contains(c.item.id.as_str());

    // A request for a place stands only while something here could start with the person.
    let wants_place = allowed.iter().any(|c| {
        c.phase.person == Some(WithPerson::During)
            && run.offers(c, &listed, false).is_ok()
            && (passes_queues(c) || queues.full(c.phase, &s.limits).is_none())
    });

    let by_key: BTreeMap<&PhaseKey, Candidate<'_>> =
        allowed.iter().map(|c| (&c.phase.key, *c)).collect();
    let mut walk: Vec<Candidate<'_>> = guard
        .order(&allowed)
        .iter()
        .filter_map(|key| by_key.get(key).copied())
        .collect();
    // What is waited for goes first, then fast-lane leads, then the one that passes the queues, then the policy's
    // order.
    walk.sort_by_key(|c| {
        (
            !awaited.contains(c.item.id.as_str()),
            c.phase.room != RoomKind::FastLead,
            first != Some(&c.phase.key),
        )
    });

    let mut placed: BTreeMap<&PhaseKey, Placed> = BTreeMap::new();
    for c in &walk {
        let limit = person.full(c.phase, s.limits.person_running).or_else(|| {
            queues
                .full(c.phase, &s.limits)
                .filter(|_| !passes_queues(c))
        });
        // Out of room for an item something waits for, a waiting entry gives its own.
        let gave = (limit.is_none()
            && awaited.contains(c.item.id.as_str())
            && run.offers(c, &listed, true).is_err())
        .then(|| {
            graph.giver(c.item, |machine, room| {
                let Some(m) = run.heard(machine) else {
                    return false;
                };
                let mut freed = Listed::default();
                freed.give(machine, room);
                Listed::frees(m, room, c.phase, &s.limits)
                    && run
                        .offers(c, &freed, true)
                        .is_ok_and(|offers| offers.iter().any(|o| o.machine.id == machine))
            })
        })
        .flatten();
        let answer = match (limit, gave) {
            (Some(reason), _) => Err(reason),
            (None, Some((giver, room))) => {
                listed.give(&giver.machine, room);
                directed.push((&giver.entry, Action::Pause, GIVEN_ROOM));
                Ok(Placed {
                    machine: giver.machine.clone(),
                    decision: Decision {
                        rule: GIVEN_ROOM.to_owned(),
                        policy: Some(guard.item_ref()),
                        snapshot: Some(run.name.clone()),
                    },
                })
            }
            (None, None) => run.place(c, &listed, &mut guard),
        };
        match answer {
            Ok(choice) => {
                listed.take(&choice.machine, c.phase.room);
                person.take(c.phase);
                placed.insert(&c.phase.key, choice);
            }
            Err(reason) => {
                refused.insert(&c.phase.key, reason);
            }
        }
    }

    out.notices.extend(graph.notices(|item| {
        let mut phases = unstarted.iter().filter(|c| c.item.id == item).peekable();
        if phases.peek().is_none() {
            let without = !s.phases.iter().any(|p| p.key.item == item);
            return without.then_some(Reason::NoPhase);
        }
        let mut reason = None;
        for c in phases {
            if placed.contains_key(&c.phase.key) {
                return None;
            }
            reason = reason.or_else(|| refused.get(&c.phase.key).cloned());
        }
        reason
    }));

    out.held = refused
        .into_iter()
        .map(|(key, reason)| Held {
            item: key.item.clone(),
            phase: Some(key.clone()),
            reason,
        })
        .collect();
    let with_phase: BTreeSet<&str> = s
        .phases
        .iter()
        .map(|p| p.key.item.as_str())
        .chain(s.ledger.entries.iter().filter_map(|e| {
            matches!(e.status, Status::Running | Status::Paused).then_some(e.phase.item.as_str())
        }))
        .collect();
    out.held.extend(
        s.items
            .iter()
            .filter(|i| !with_phase.contains(i.id.as_str()))
            .map(|i| Held {
                item: i.id.clone(),
                phase: None,
                reason: Reason::NoPhase,
            }),
    );
    out.notices.append(&mut guard.notices);

    if s.seat.holder.as_deref() != Some(s.machine.as_str()) {
        return out;
    }
    let (step, seat_epoch) = (s.next_step, s.seat.epoch);
    let directing = guard.item_ref();
    for (entry, action, rule) in directed {
        out.bodies.push(Body::Directed(Directed {
            step,
            entry: entry.to_owned(),
            seat_epoch,
            action,
            machine: None,
            decision: Decision {
                rule: rule.to_owned(),
                policy: Some(directing.clone()),
                snapshot: Some(out.snapshot.clone()),
            },
        }));
    }
    // Entries listed ahead that no longer stand are cancelled; one that stands elsewhere moves.
    for (key, entry) in &run.next {
        let under_way = items
            .get(key.item.as_str())
            .is_some_and(|(_, item)| claimed(item, key) == Some(entry.machine.as_str()));
        if under_way {
            continue;
        }
        match placed.get(key) {
            Some(choice) if choice.machine == entry.machine => {}
            Some(choice) => out.bodies.push(Body::Directed(Directed {
                step,
                entry: entry.entry.clone(),
                seat_epoch,
                action: Action::Move,
                machine: Some(choice.machine.clone()),
                decision: choice.decision.clone(),
            })),
            None => out.bodies.push(Body::Report(Report {
                step,
                entry: entry.entry.clone(),
                phase: entry.phase.clone(),
                machine: entry.machine.clone(),
                status: Reported::Failed,
                reason: Some(FailReason::Cancelled),
                waiting: None,
                run: None,
                claim: None,
                adopted: false,
            })),
        }
    }
    // In the order they were placed, which is the order of each machine's list.
    for c in &walk {
        let key = &c.phase.key;
        if let Some(choice) = placed.get(key).filter(|_| !run.next.contains_key(key)) {
            out.bodies.push(Body::Assigned(Assigned {
                step,
                entry: format!(
                    "{seat_epoch}.{step}/{}/{}/{}",
                    key.item, key.workflow, key.artifact
                ),
                phase: key.clone(),
                machine: choice.machine.clone(),
                seat_epoch,
                decision: choice.decision.clone(),
                waiting: None,
            }));
        }
    }
    let renew = s
        .ledger
        .place_request
        .as_ref()
        .and_then(|r| iso_utc_secs(&r.until))
        .is_none_or(|until| until < now + PLACE_REQUEST_SECS / 2);
    if wants_place && renew {
        out.bodies.push(Body::PlaceRequested(PlaceRequested {
            step,
            request: PlaceRequest {
                since: iso_utc(since, 0),
                until: iso_utc(now + PLACE_REQUEST_SECS, 0),
            },
        }));
    }
    out
}

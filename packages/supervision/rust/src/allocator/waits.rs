//! Who waits for whom, and what the allocator does about it: resume an entry whose wait ended, take the room of a
//! waiting entry for the item it waits for, and say what cannot move.
//!
//! The graph is the ledger's unmet waits and the queues of the heavy steps. `dependsOn` is read beside it when a
//! circle is looked for and is never part of it.

use std::collections::{BTreeMap, BTreeSet};

use super::holds;
use super::limits::Listed;
use super::snapshot::{Item, Judged, Phase, RoomKind, Snapshot};
use super::{Notice, Reason};
use crate::ledger::{Action, Condition, Entry, Status, Wait};

/// The rule of a resume, and of a pause taken back.
pub(super) const WAIT_ENDED: &str = "wait-ended";
/// The rule of a pause, and of the start it makes room for.
pub(super) const GIVEN_ROOM: &str = "given-room";

/// What an edge of the graph is made of.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// A wait of the ledger whose condition is not met.
    Wait { wait: String, condition: Condition },
    /// Its turn at a heavy step, behind the item just ahead. The waiting one keeps its session and its seat, and
    /// holds no lead slot meanwhile.
    HeavyStep { machine: String, step: String },
}

/// `item` waits for `on`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    pub item: String,
    pub on: String,
    pub why: Why,
}

/// Every edge of the snapshot, in one order.
pub fn edges(snapshot: &Snapshot) -> Vec<Edge> {
    edges_of(&snapshot.ledger.waits, &snapshot.conditions)
}

fn edges_of(waits: &[Wait], conditions: &Judged) -> Vec<Edge> {
    let waits = waits
        .iter()
        .filter(|w| !conditions.met_waits.contains(&w.wait))
        .map(|w| Edge {
            item: w.item.clone(),
            on: w.on.clone(),
            why: Why::Wait {
                wait: w.wait.clone(),
                condition: w.condition,
            },
        });
    let queued = conditions.heavy_queues.iter().flat_map(|queue| {
        queue.items.windows(2).map(|pair| Edge {
            item: pair[1].clone(),
            on: pair[0].clone(),
            why: Why::HeavyStep {
                machine: queue.machine.clone(),
                step: queue.step.clone(),
            },
        })
    });
    let mut all: Vec<Edge> = waits.chain(queued).collect();
    all.sort();
    all
}

/// Each item's direct successors: the edges, and what `depends_on` adds.
fn successors<'a>(
    edges: &[Edge],
    depends_on: impl Iterator<Item = (&'a String, &'a Vec<String>)>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut after: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for edge in edges {
        after
            .entry(edge.item.clone())
            .or_default()
            .insert(edge.on.clone());
    }
    for (item, on) in depends_on {
        after
            .entry(item.clone())
            .or_default()
            .extend(on.iter().cloned());
    }
    after
}

fn reachable<'a>(after: &'a BTreeMap<String, BTreeSet<String>>, from: &str) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut open = vec![from];
    while let Some(node) = open.pop() {
        for next in after.get(node).into_iter().flatten() {
            if seen.insert(next.as_str()) {
                open.push(next);
            }
        }
    }
    seen
}

/// Whether `item` runs nowhere and its last entry failed.
fn has_failed(entries: &[Entry], item: &str) -> bool {
    let of_it = || entries.iter().filter(|e| e.phase.item == item);
    !of_it().any(|e| !matches!(e.status, Status::Done | Status::Failed))
        && of_it()
            .max_by_key(|e| (e.at, &e.entry))
            .is_some_and(|e| e.status == Status::Failed)
}

/// The items with an unmet wait that never ends by itself: the awaited item failed, or the wait is part of a circle.
/// `depends_on` is each item's open dependencies, which can close a circle with a wait.
pub fn never_ending(
    entries: &[Entry],
    waits: &[Wait],
    conditions: &Judged,
    depends_on: &BTreeMap<String, Vec<String>>,
) -> BTreeSet<String> {
    let edges = edges_of(waits, conditions);
    let after = successors(&edges, depends_on.iter());
    edges
        .iter()
        .filter(|e| matches!(e.why, Why::Wait { .. }))
        .filter(|e| {
            has_failed(entries, &e.on)
                || e.on == e.item
                || reachable(&after, &e.on).contains(e.item.as_str())
        })
        .map(|e| e.item.clone())
        .collect()
}

/// The holders among `waiting`, each an `(item, holder)` with an open wait, that stopped on purpose: all but those of
/// an item whose wait never ends by itself. `conditions` is `None` when the waits could not be judged, and then every
/// one of them counts: none may be disturbed on a guess that its wait is endless.
pub fn waiting_on_purpose<'a>(
    waiting: &[(&str, &'a str)],
    entries: &[Entry],
    waits: &[Wait],
    conditions: Option<&Judged>,
    depends_on: &BTreeMap<String, Vec<String>>,
) -> Vec<&'a str> {
    let endless = conditions
        .map(|judged| never_ending(entries, waits, judged, depends_on))
        .unwrap_or_default();
    waiting
        .iter()
        .filter(|(item, _)| !endless.contains(*item))
        .map(|(_, holder)| *holder)
        .collect()
}

/// The row of the entry's phase, when the snapshot has one.
pub(super) fn row<'a>(snapshot: &'a Snapshot, entry: &Entry) -> Option<&'a Phase> {
    snapshot.phases.iter().find(|p| p.key == entry.phase)
}

/// The graph of one run.
pub(super) struct Graph<'a> {
    snapshot: &'a Snapshot,
    edges: Vec<Edge>,
    /// Each item's direct successors, `dependsOn` included.
    after: BTreeMap<String, BTreeSet<String>>,
}

impl<'a> Graph<'a> {
    pub(super) fn new(snapshot: &'a Snapshot) -> Self {
        let edges = edges(snapshot);
        let after = successors(
            &edges,
            snapshot.items.iter().map(|i| (&i.id, &i.blocked_by)),
        );
        Graph {
            snapshot,
            edges,
            after,
        }
    }

    /// The items an entry of the ledger waits for.
    pub(super) fn awaited(&self) -> BTreeSet<String> {
        self.edges
            .iter()
            .filter(|e| matches!(e.why, Why::Wait { .. }))
            .map(|e| e.on.clone())
            .collect()
    }

    /// Whether `item` waits for `on`, directly or through other waits.
    fn waits_for(&self, item: &str, on: &str) -> bool {
        let mut seen = BTreeSet::new();
        let mut open = vec![item];
        while let Some(node) = open.pop() {
            for edge in &self.edges {
                if matches!(edge.why, Why::Wait { .. }) && edge.item == node {
                    if edge.on == on {
                        return true;
                    }
                    if seen.insert(edge.on.as_str()) {
                        open.push(&edge.on);
                    }
                }
            }
        }
        false
    }

    fn waits(&self, item: &str) -> bool {
        self.edges
            .iter()
            .any(|e| matches!(e.why, Why::Wait { .. }) && e.item == item)
    }

    /// Inside a heavy step or queued at one on this machine.
    fn at_heavy_step(&self, machine: &str, item: &str) -> bool {
        self.snapshot
            .conditions
            .heavy_queues
            .iter()
            .any(|q| q.machine == machine && q.items.iter().any(|i| i == item))
    }

    fn reachable(&self, from: &str) -> BTreeSet<&str> {
        reachable(&self.after, from)
    }

    /// Each circle of the graph once, its items sorted. A circle of `dependsOn` alone is not ours to report.
    fn cycles(&self) -> BTreeSet<Vec<&str>> {
        self.edges
            .iter()
            .filter(|e| self.reachable(&e.on).contains(e.item.as_str()) || e.on == e.item)
            .map(|e| {
                let back = self.reachable(&e.item);
                let mut members: BTreeSet<&str> = back
                    .into_iter()
                    .filter(|m| self.reachable(m).contains(e.item.as_str()))
                    .collect();
                members.insert(e.item.as_str());
                members.into_iter().collect()
            })
            .collect()
    }

    /// The paused entries whose waits are over, and those told to pause whose waits ended before they did. A standing
    /// `pause` hold keeps an entry where it is.
    pub(super) fn to_resume(&self) -> Vec<&'a Entry> {
        let s = self.snapshot;
        s.ledger
            .entries
            .iter()
            .filter(|e| {
                let directed = e.directed.as_ref().map(|d| d.action);
                match e.status {
                    Status::Paused => directed != Some(Action::Resume),
                    Status::Running => directed == Some(Action::Pause),
                    _ => false,
                }
            })
            .filter(|e| !self.waits(&e.phase.item) && holds::pausing(s, e).is_none())
            .collect()
    }

    /// The running entry that gives its room so `needed` can start on its machine: it waits for `needed`, directly or
    /// through other waits, it is not at
    /// a heavy step, and `fits` says the room it frees is one `needed` can use.
    /// What is resumed in this run waits for nothing, so it is never taken here. Nothing is given to an item caught
    /// in a circle. A head is one session, so it gives its room once: none of its entries is taken while one is told
    /// to pause or paused, in the ledger or by `directed`, this run's directions so far.
    pub(super) fn giver(
        &self,
        needed: &Item,
        directed: &[(&str, Action, &str)],
        fits: impl Fn(&str, RoomKind) -> bool,
    ) -> Option<(&'a Entry, RoomKind)> {
        let s = self.snapshot;
        if self.reachable(&needed.id).contains(needed.id.as_str()) {
            return None;
        }
        let waiters = || {
            s.ledger
                .entries
                .iter()
                .filter(|e| self.waits_for(&e.phase.item, &needed.id))
        };
        // A paused waiter's room may not be published yet: while nothing has started on its machine since it paused,
        // that room is still on its way and no second one is taken.
        let coming: BTreeSet<&str> = waiters()
            .filter(|e| {
                e.status == Status::Paused
                    && e.directed.as_ref().map(|d| d.action) != Some(Action::Resume)
            })
            .filter(|paused| {
                !s.ledger.entries.iter().any(|e| {
                    e.status == Status::Running && e.machine == paused.machine && e.at >= paused.at
                })
            })
            .map(|e| e.machine.as_str())
            .collect();
        // What holds one room: the head of the entry's claim, else the entry itself.
        let session = |e: &'a Entry| {
            let head = e.claim.as_ref().and_then(|c| s.head_of(c));
            (e.machine.as_str(), head.unwrap_or(&e.entry))
        };
        let stopping: BTreeSet<(&str, &str)> = s
            .ledger
            .entries
            .iter()
            .filter(|e| {
                let told = e.directed.as_ref().map(|d| d.action);
                (e.status == Status::Running && told == Some(Action::Pause))
                    || (e.status == Status::Paused && told != Some(Action::Resume))
                    || directed
                        .iter()
                        .any(|(id, action, _)| *id == e.entry && *action == Action::Pause)
            })
            .map(session)
            .collect();
        waiters()
            .filter(|e| e.status == Status::Running)
            .filter(|e| !stopping.contains(&session(e)))
            .filter(|e| !coming.contains(e.machine.as_str()))
            .filter(|e| !self.at_heavy_step(&e.machine, &e.phase.item))
            .filter_map(|e| Some((e, row(s, e)?.room)))
            // A discovery is one short run with no session to stop: it finishes.
            .filter(|(_, room)| *room != RoomKind::Worker)
            .find(|(e, room)| fits(&e.machine, *room))
    }

    /// The room a pause already told, and not yet taken, will free: one for a head, however many of its entries are
    /// told to pause.
    pub(super) fn give_back_pausing(&self, listed: &mut Listed, resumed: &BTreeSet<&str>) {
        let mut heads = BTreeSet::new();
        for e in &self.snapshot.ledger.entries {
            if e.status == Status::Running
                && e.directed.as_ref().map(|d| d.action) == Some(Action::Pause)
                && !resumed.contains(e.phase.item.as_str())
            {
                let head = e.claim.as_ref().and_then(|c| self.snapshot.head_of(c));
                if head.is_some_and(|head| !heads.insert((e.machine.as_str(), head))) {
                    continue;
                }
                if let Some(phase) = row(self.snapshot, e) {
                    listed.give(&e.machine, phase.room);
                }
            }
        }
    }

    /// Circles, waits on a failed item, and what a waited-for item that cannot start lacks. `lacking` answers the
    /// reason an item was refused in this run, if it was.
    pub(super) fn notices(&self, lacking: impl Fn(&str) -> Option<Reason>) -> Vec<Notice> {
        let s = self.snapshot;
        let mut notices: Vec<Notice> = self
            .cycles()
            .into_iter()
            .map(|items| Notice {
                key: format!("cycle:{}", items.join(",")),
                item: items.first().map(|i| i.to_string()),
                text: format!("{} wait for each other.", items.join(", ")),
            })
            .collect();

        let mut waiting: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for edge in &self.edges {
            let Why::Wait { wait, condition } = &edge.why else {
                continue;
            };
            waiting.entry(&edge.on).or_default().insert(&edge.item);
            let of_it = || s.ledger.entries.iter().filter(|e| e.phase.item == edge.on);
            let open = of_it().any(|e| !matches!(e.status, Status::Done | Status::Failed));
            if has_failed(&s.ledger.entries, &edge.on) {
                notices.push(Notice {
                    key: format!("wait-failed:{wait}"),
                    item: Some(edge.on.clone()),
                    text: format!("{} waits for {}, which failed.", edge.item, edge.on),
                });
            }
            let closed = !s.items.iter().any(|i| i.id == edge.on);
            if closed && !open && *condition == Condition::OnMain {
                notices.push(lacks(&edge.on, "not-open", "is not an open item", &[]));
            }
        }

        for (on, waiters) in waiting {
            let started = s.ledger.entries.iter().any(|e| {
                e.phase.item == on && matches!(e.status, Status::Running | Status::Paused)
            });
            if started || !s.items.iter().any(|i| i.id == on) {
                continue;
            }
            let Some(reason) = lacking(on) else { continue };
            let lack = match &reason {
                Reason::Held(_) => "is held",
                Reason::RoundsUsedUp => "has used up its rounds",
                Reason::NotTriaged => "is not triaged",
                Reason::NotApproved => "is not approved",
                Reason::DependsOnOpen => "depends on an open item",
                Reason::NoPhase => "has no phase named for it",
                // A silent pin has its own notice; room, limits and claims pass by themselves.
                _ => continue,
            };
            let waiters: Vec<&str> = waiters.into_iter().collect();
            notices.push(lacks(on, reason.code(), lack, &waiters));
        }
        notices
    }
}

fn lacks(item: &str, code: &str, lack: &str, waiters: &[&str]) -> Notice {
    let by = match waiters {
        [] => "something waits for it".to_owned(),
        _ => format!("{} wait for it", waiters.join(", ")),
    };
    Notice {
        key: format!("awaited-lacks:{item}:{code}"),
        item: Some(item.to_owned()),
        text: format!("{item} {lack}, and {by}."),
    }
}

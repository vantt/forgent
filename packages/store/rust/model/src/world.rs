//! Three clones of one ledger and the network between them, as explicit state. Every rule of exchange, closing,
//! reading and floors is the core's own; this file appends, carries messages and keeps disks.
use crate::{
    component::{Component, BACK, DONE, FOLD, RAISE, SET, START},
    fault::Fault,
};
use fgos_store_core::{
    envelope::{Envelope, Scope},
    floor::{self, highest_step, next_step, Floor},
    ledger::{stream_key, writer_key, LedgerId},
    order::{self, Positions},
    ports::peers::Message,
    sync::{
        closing::{self, Closings, CLOSINGS_FOLD},
        exchange,
        intake::Context,
        reading::{self, Folded},
        CloneIds, LedgerCopy,
    },
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    hash::{Hash, Hasher},
};

pub const CLONES: usize = 3;
pub const A: usize = 0;
pub const B: usize = 1;
pub const C: usize = 2;
const LEDGER: &str = "project:supervision";

pub fn ledger() -> LedgerId {
    LedgerId::parse(LEDGER).expect("a valid id")
}

/// What one machine's disk holds. A disk restored from an older copy is an older value of this.
#[derive(Debug, Clone, Default)]
pub struct Disk {
    pub ids: CloneIds,
    pub copy: LedgerCopy,
}

#[derive(Debug, Clone, Default)]
pub struct Node {
    pub disk: Disk,
    pub saved: Option<Disk>,
    pub stopped: bool,
    /// Entries this clone has seen finished since its disk was last replaced.
    pub finished: BTreeSet<String>,
    /// Ids handed out; not on the disk, so a restored clone never draws an old one again.
    minted: u32,
    pub restores: u32,
    /// How far this machine's clock runs ahead.
    pub skew: u64,
    /// Only for [`Fault::FloorIsBarrier`]: the newest time under the floor.
    barrier: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Write {
    Raise(u8),
    Finish(u8),
    Start,
    /// Gives back the latest start this clone holds that was not given back.
    GiveBack,
    Set(u8),
}

/// What was true when a `set` was written, for the check on "latest".
#[derive(Debug, Clone)]
pub struct Sight {
    /// The `set` events the writer had applied.
    pub past: BTreeSet<String>,
}

#[derive(Debug, Clone)]
pub struct World {
    pub nodes: [Node; CLONES],
    /// Messages on their way: sender, receiver, the message as JSON.
    pub net: BTreeSet<(usize, usize, String)>,
    /// Links that exist, each pair once, and those cut just now.
    pub links: BTreeSet<(usize, usize)>,
    pub cut: BTreeSet<(usize, usize)>,
    pub fault: Option<Fault>,
    writes: u64,
    /// The time each start was written with, by hash.
    started: BTreeMap<String, String>,
    sights: BTreeMap<String, Sight>,
    /// Set when a rule of the core refused what it was given.
    pub broken: Option<String>,
}

fn time(clock: u64) -> String {
    format!(
        "2026-12-26T{:02}:{:02}:{:02}.{:03}Z",
        clock / 3_600_000 % 24,
        clock / 60_000 % 60,
        clock / 1000 % 60,
        clock % 1000
    )
}

fn positions(events: &[Envelope], mut covered: Positions) -> Positions {
    for event in events {
        let high = covered.entry(stream_key(event)).or_default();
        *high = (*high).max(event.seq);
    }
    covered
}

impl World {
    /// Every pair linked.
    pub fn new(fault: Option<Fault>) -> Self {
        Self::linked(fault, &[(A, B), (B, C), (A, C)])
    }

    pub fn linked(fault: Option<Fault>, links: &[(usize, usize)]) -> Self {
        Self {
            nodes: Default::default(),
            net: BTreeSet::new(),
            links: links.iter().copied().collect(),
            cut: BTreeSet::new(),
            fault,
            writes: 0,
            started: BTreeMap::new(),
            sights: BTreeMap::new(),
            broken: None,
        }
    }

    pub fn joined(&self, a: usize, b: usize) -> bool {
        let pair = (a.min(b), a.max(b));
        self.links.contains(&pair) && !self.cut.contains(&pair)
    }

    fn component(&self) -> Component {
        Component::new(ledger(), self.fault)
    }

    pub fn state_of(&self, copy: &LedgerCopy) -> Folded {
        let component = self.component();
        let rules: [&dyn floor::MergeRule; 1] = [&component];
        if self.fault != Some(Fault::NoWaivers) {
            return reading::state_of(copy, &rules).expect("a readable copy");
        }
        let mut floor_only = copy.clone();
        floor_only.events.clear();
        let mut folded = reading::state_of(&floor_only, &rules).expect("a readable floor");
        let closings = Closings::of(copy);
        let events: Vec<Envelope> = copy
            .events
            .values()
            .filter(|e| !closings.retired(copy, &e.h))
            .cloned()
            .collect();
        let covers = copy.floor.as_ref().map(|f| f.covers.clone());
        let ordered = order::order(&events, &covers.unwrap_or_default()).expect("ordered");
        reading::fold_into(
            &mut folded,
            &rules,
            &reading::counted(&ordered.events, &closings),
        )
        .expect("folds");
        folded
    }

    pub fn state(&self, node: usize) -> Folded {
        self.state_of(&self.nodes[node].disk.copy)
    }

    fn mint(node: usize, minted: &mut u32) -> String {
        *minted += 1;
        format!("{:02x}{:030x}", node + 1, minted)
    }

    /// Appends to the clone's own line, as the store's write does, and hands back the event's hash.
    pub fn write(&mut self, node: usize, what: Write) -> Option<String> {
        self.writes += 1;
        let step_as_time = self.fault == Some(Fault::StepAsTime);
        let state = self.state(node);
        let writes = self.writes;
        let clone_node = &mut self.nodes[node];
        let disk = &mut clone_node.disk;
        let current = match &disk.ids.current {
            Some(id) => id.clone(),
            None => {
                let id = Self::mint(node, &mut clone_node.minted);
                disk.ids.current = Some(id.clone());
                id
            }
        };
        let own = writer_key(&current, LEDGER);
        let closings = Closings::of(&disk.copy);
        let ready = reading::order_of(&disk.copy, &closings).expect("ordered");
        let covers = disk.copy.floor.as_ref().map(|f| f.covers.clone());
        let mut seen = positions(&ready.events, covers.unwrap_or_default());
        let high = disk.copy.highest(&own);
        // A clone whose own events are held back writes nothing.
        if seen.get(&own).copied().unwrap_or(0) < high {
            return None;
        }
        seen.remove(&own);
        seen.retain(|_, n| *n > 0);
        let rows = state.0.get(FOLD).cloned().unwrap_or_default();
        let clock = writes * 1000 + clone_node.skew;
        let step = next_step(clock, highest_step(&disk.copy));
        let (event_type, mut payload) = match what {
            Write::Raise(entry) => (RAISE, json!({"entry": entry.to_string()})),
            Write::Finish(entry) => (DONE, json!({"entry": entry.to_string()})),
            Write::Start => (START, json!({})),
            Write::GiveBack => {
                let start = rows
                    .keys()
                    .filter_map(|k| k.strip_prefix("start/"))
                    .rfind(|h| !rows.contains_key(&format!("back/{h}")))
                    .map(str::to_owned);
                // A counting keeper has a number and no start to name.
                let start = match start {
                    Some(start) => start,
                    None if rows.get("rounds").and_then(|r| r.value.as_i64()) > Some(0) => {
                        String::new()
                    }
                    None => return None,
                };
                (BACK, json!({"start": start}))
            }
            Write::Set(value) => (SET, json!({ "value": value })),
        };
        payload["step"] = json!(step);
        let mut event = Envelope {
            v: 4,
            event_type: event_type.to_owned(),
            scope: Scope::Project,
            origin: current,
            stream: LEDGER.to_owned(),
            seq: high + 1,
            seen,
            ts: time(if step_as_time { step } else { clock }),
            src: "model".to_owned(),
            schema_version: 1,
            payload,
            h: String::new(),
        };
        event.h = event.compute_hash().expect("hashable");
        if event_type == START {
            self.started.insert(event.h.clone(), time(clock));
        }
        if event_type == SET {
            let past = reading::counted(&ready.events, &closings)
                .iter()
                .filter(|e| e.event_type == SET)
                .map(|e| e.h.clone())
                .collect();
            self.sights.insert(event.h.clone(), Sight { past });
        }
        let hash = event.h.clone();
        disk.copy.events.insert((own, event.seq), event);
        self.notice(node);
        Some(hash)
    }

    fn notice(&mut self, node: usize) {
        let done: Vec<String> = self
            .state(node)
            .0
            .get(FOLD)
            .into_iter()
            .flatten()
            .filter(|(_, row)| row.value["done"] == true)
            .map(|(key, _)| key.clone())
            .collect();
        self.nodes[node].finished.extend(done);
    }

    pub fn numbers(&self, node: usize) -> Message {
        exchange::numbers(&self.nodes[node].disk.copy)
    }

    pub fn send(&mut self, from: usize, to: usize, message: &Message) {
        let text = serde_json::to_string(message).expect("a message serializes");
        self.net.insert((from, to, text));
    }

    /// Delivers one message and gives back what the receiver answers.
    pub fn receive(&mut self, from: usize, to: usize, message: &Message) -> Vec<Message> {
        let mut message = message.clone();
        let fault = self.fault;
        let receiver = &self.nodes[to];
        if let (Message::Events { events }, Some(Fault::GapsStayHome)) = (&mut message, fault) {
            let sender = &self.nodes[from].disk.copy;
            let closings = Closings::of(sender);
            events.retain(|e| e.seq <= exchange::reach(sender, &closings, &stream_key(e)));
        }
        match (&mut message, fault) {
            (Message::Events { events }, Some(Fault::RefuseRelayed)) => {
                events.retain(|e| e.origin.starts_with(&format!("{:02x}", from + 1)));
            }
            (Message::Events { events }, Some(Fault::FloorIsBarrier)) => {
                events.retain(|e| e.ts > receiver.barrier);
            }
            (Message::Events { events }, Some(Fault::FloorWithoutHashes)) => {
                events.retain(|e| e.seq > receiver.disk.copy.covered(&stream_key(e)));
            }
            (Message::Events { events }, Some(Fault::WithdrawByNumber)) => {
                let mut closings = Closings::of(&receiver.disk.copy);
                events.iter().for_each(|e| closings.add_event(e));
                events.retain(|e| {
                    closings
                        .span(&stream_key(e))
                        .is_none_or(|(fork, _)| e.seq < fork)
                });
            }
            (Message::Floor { floor }, Some(Fault::FloorWithoutHashes)) => floor.hashes.clear(),
            // A floor that records numbers only has nothing to compare: more is all that is asked for.
            (Message::Numbers { hashes, .. }, Some(Fault::FloorWithoutHashes))
                if receiver.disk.copy.floor.is_some() =>
            {
                let own = exchange::numbers(&receiver.disk.copy);
                if let Message::Numbers { hashes: ours, .. } = own {
                    *hashes = ours;
                }
            }
            (Message::Floor { floor }, Some(Fault::TakeTheirFloor)) => {
                let copy = &mut self.nodes[to].disk.copy;
                copy.events
                    .retain(|(w, n), _| *n > floor.covers.get(w).copied().unwrap_or(0));
                copy.floor = Some((**floor).clone());
                self.notice(to);
                return Vec::new();
            }
            (Message::Numbers { held, .. }, Some(Fault::LastHashOnly)) => {
                return self.wants_by_last_hash(from, to, held);
            }
            _ => (),
        }
        let component = self.component();
        let rules: [&dyn floor::MergeRule; 1] = [&component];
        let ledger = ledger();
        let node = &mut self.nodes[to];
        let minted = &mut node.minted;
        let mut mint = || Ok(Self::mint(to, minted));
        let ts = time(self.writes * 1000 + node.skew);
        let mut context = Context {
            ledger: &ledger,
            rules: &rules,
            ts: &ts,
            src: "model",
            mint: &mut mint,
        };
        let replies = match exchange::receive(
            &mut context,
            &mut node.disk.ids,
            &mut node.disk.copy,
            &message,
        ) {
            Ok((_, replies)) => replies,
            Err(error) => {
                self.broken = Some(format!("clone {to} refused a message: {error}"));
                Vec::new()
            }
        };
        if fault == Some(Fault::OneClosing) {
            self.nodes[to].disk.ids.former.clear();
        }
        self.notice(to);
        replies
    }

    /// The comparison of a design that trusts the last event: equal numbers and an equal last hash mean equal lines.
    fn wants_by_last_hash(&self, from: usize, to: usize, held: &Positions) -> Vec<Message> {
        let ours = &self.nodes[to].disk.copy;
        let theirs = &self.nodes[from].disk.copy;
        let closings = Closings::of(ours);
        held.iter()
            .filter_map(|(writer, n)| {
                let mine = exchange::reach(ours, &closings, writer);
                let from = if *n > mine {
                    mine + 1
                } else if theirs.hash_at(writer, *n) != ours.hash_at(writer, *n) {
                    1
                } else {
                    return None;
                };
                Some(Message::Want {
                    writer: writer.clone(),
                    from,
                })
            })
            .collect()
    }

    /// Places the clone's floor over everything it holds in order, or one number short of it on every line.
    pub fn place_floor(&mut self, node: usize, short: bool) {
        let floor = self.floor_of(node, short);
        let copy = &mut self.nodes[node].disk.copy;
        let newest = copy
            .events
            .iter()
            .filter(|((w, n), _)| *n <= floor.covers.get(w).copied().unwrap_or(0))
            .map(|(_, e)| e.ts.clone())
            .max();
        copy.events
            .retain(|(w, n), _| *n > floor.covers.get(w).copied().unwrap_or(0));
        copy.floor = Some(floor);
        if let Some(newest) = newest {
            self.nodes[node].barrier = newest;
        }
    }

    pub fn floor_of(&self, node: usize, short: bool) -> Floor {
        let copy = &self.nodes[node].disk.copy;
        let closings = Closings::of(copy);
        let upto: Positions = copy
            .writers()
            .into_iter()
            .map(|w| {
                let high = exchange::reach(copy, &closings, &w);
                (w, high.saturating_sub(u64::from(short)))
            })
            .collect();
        let component = self.component();
        let mut floor = floor::place(copy, &ledger(), &upto, &[&component]).expect("a floor");
        if self.fault == Some(Fault::FloorDropsStates) {
            floor.states.retain(|s| s.fold == CLOSINGS_FOLD);
        }
        if self.fault == Some(Fault::FloorWithoutHashes) {
            floor.hashes.clear();
        }
        floor
    }

    /// What a ledger that turns durable again is given as its first event: the state at that moment.
    pub fn handover(&self, node: usize) -> Folded {
        let mut copy = self.nodes[node].disk.copy.clone();
        if self.fault == Some(Fault::HandoverFromFloorOnly) {
            copy.events.clear();
        }
        self.state_of(&copy)
    }

    pub fn save(&mut self, node: usize) {
        self.nodes[node].saved = Some(self.nodes[node].disk.clone());
    }

    pub fn restore(&mut self, node: usize) {
        let clone_node = &mut self.nodes[node];
        if let Some(saved) = clone_node.saved.clone() {
            clone_node.disk = saved;
            clone_node.restores += 1;
            clone_node.finished.clear();
            clone_node.stopped = false;
            self.notice(node);
        }
    }

    /// One comparison from `from` to `to`, carried to its end. Says whether a disk changed.
    pub fn exchange(&mut self, from: usize, to: usize) -> bool {
        let before = (self.digest(from), self.digest(to));
        let mut queue = vec![(from, to, self.numbers(from))];
        let mut handled = 0;
        while let Some((from, to, message)) = queue.pop() {
            handled += 1;
            if handled > 200 {
                self.broken = Some("an exchange that does not end".to_owned());
                break;
            }
            for reply in self.receive(from, to, &message) {
                queue.push((to, from, reply));
            }
        }
        before != (self.digest(from), self.digest(to))
    }

    /// Every link mended and every clone up, compared until nothing changes: what the clones come to without a
    /// new write. `None` when they keep changing.
    pub fn settled(&self) -> Option<World> {
        let mut world = self.clone();
        world.cut.clear();
        world.net.clear();
        for _ in 0..12 {
            let mut changed = false;
            for (a, b) in world.links.clone() {
                changed |= world.exchange(a, b);
                changed |= world.exchange(b, a);
            }
            if !changed {
                return Some(world);
            }
        }
        None
    }

    fn digest(&self, node: usize) -> String {
        let disk = &self.nodes[node].disk;
        let events: Vec<_> = disk.copy.events.values().map(|e| &e.h).collect();
        let aside: Vec<_> = disk.copy.set_aside.keys().collect();
        format!(
            "{:?}{:?}{events:?}{aside:?}{}",
            disk.ids.current,
            disk.ids.former,
            serde_json::to_string(&disk.copy.floor).expect("a floor serializes")
        )
    }

    /// The ids no clone remembers, the current or a closed one, whose events wait above a gap. A disk that went back
    /// past the first write under an id leaves such a one, and so does a disk that is gone: the rules of exchange
    /// never close it, so what waits for it waits until a person declares the writer lost.
    pub fn orphans(&self) -> Vec<(String, u64, u64)> {
        let remembered: BTreeSet<String> = self
            .nodes
            .iter()
            .flat_map(|n| n.disk.ids.current.iter().chain(&n.disk.ids.former))
            .map(|id| writer_key(id, LEDGER))
            .collect();
        let mut orphans = BTreeSet::new();
        for node in &self.nodes {
            let copy = &node.disk.copy;
            let closings = Closings::of(copy);
            for writer in copy.writers() {
                let reach = exchange::reach(copy, &closings, &writer);
                if !remembered.contains(&writer) && copy.highest(&writer) > reach {
                    orphans.insert((writer.clone(), reach + 1, copy.highest(&writer)));
                }
            }
        }
        orphans.into_iter().collect()
    }

    /// The declaration that a writer is lost, as the closing it amounts to: the gap is named, nothing is withdrawn.
    pub fn declare_lost(&mut self, by: usize, writer: &str, from: u64, highest: u64) {
        let node = &mut self.nodes[by];
        let id = node
            .disk
            .ids
            .current
            .get_or_insert_with(|| Self::mint(by, &mut node.minted))
            .clone();
        let after = node.disk.copy.highest(&writer_key(&id, LEDGER));
        let ts = time(self.writes * 1000 + node.skew);
        let author = closing::Author {
            clone: &id,
            src: "model",
            ts: &ts,
        };
        let known = Closings::of(&node.disk.copy);
        let events = closing::write(
            &author,
            &ledger(),
            after,
            writer,
            from,
            highest,
            &[],
            &known,
        )
        .expect("a declaration");
        for event in events {
            node.disk
                .copy
                .events
                .insert((stream_key(&event), event.seq), event);
        }
    }

    /// Everything a disk holds, folded: its floor, its events whether they are in order or not, and the set aside.
    fn evidence(&self, node: usize) -> Folded {
        let copy = &self.nodes[node].disk.copy;
        let component = self.component();
        let rules: [&dyn floor::MergeRule; 1] = [&component];
        let mut floor_only = copy.clone();
        floor_only.events.clear();
        let mut folded = reading::state_of(&floor_only, &rules).expect("a readable floor");
        let closings = Closings::of(copy);
        let all = copy.events.values().chain(copy.set_aside.values());
        reading::fold_into(&mut folded, &rules, &reading::counted(all, &closings)).expect("folds");
        folded
    }

    /// What [`World::violation`] depends on: the disks and the history, not the messages on their way or the links.
    pub fn judged(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for (index, node) in self.nodes.iter().enumerate() {
            (
                self.digest(index),
                &node.finished,
                node.restores,
                &node.barrier,
            )
                .hash(&mut hasher);
        }
        for (hash, sight) in &self.sights {
            (hash, &sight.past).hash(&mut hasher);
        }
        (&self.started, &self.broken).hash(&mut hasher);
        hasher.finish()
    }

    /// The first broken promise of this state, if any.
    pub fn violation(&self) -> Option<String> {
        if let Some(broken) = &self.broken {
            return Some(broken.clone());
        }
        let component = self.component();
        for (index, node) in self.nodes.iter().enumerate() {
            let state = self.state(index);
            let rows = state.0.get(FOLD).cloned().unwrap_or_default();
            if let Some(key) = node
                .finished
                .iter()
                .find(|key| rows.get(*key).is_none_or(|r| r.value["done"] != true))
            {
                return Some(format!("clone {index}: finished {key} opened again"));
            }
            for (key, row) in rows.iter().filter(|(k, _)| k.starts_with("start/")) {
                let hash = &key["start/".len()..];
                if self.started.get(hash).map(String::as_str) != row.value["ts"].as_str() {
                    return Some(format!(
                        "clone {index}: a start's age is not its writer's time"
                    ));
                }
            }
            let copy = &node.disk.copy;
            let closings = Closings::of(copy);
            let read = reading::order_of(copy, &closings).expect("ordered");
            if !read.deferred.is_empty() && read.missing.is_empty() {
                return Some(format!(
                    "clone {index}: deferred without naming what is missing"
                ));
            }
            if read
                .missing
                .iter()
                .any(|(w, n)| copy.events.contains_key(&(w.clone(), *n)) && !closings.waives(w, *n))
            {
                return Some(format!("clone {index}: names a held event as missing"));
            }
            for short in [false, true] {
                let mut floored = copy.clone();
                let floor = self.floor_of(index, short);
                floored
                    .events
                    .retain(|(w, n), _| *n > floor.covers.get(w).copied().unwrap_or(0));
                floored.floor = Some(floor);
                if self.state_of(&floored) != state {
                    return Some(format!("clone {index}: placing a floor changed the state"));
                }
            }
            if self.handover(index) != state {
                return Some(format!(
                    "clone {index}: a new durable ledger lacks part of the state"
                ));
            }
            for other in index + 1..CLONES {
                let theirs = &self.nodes[other].disk.copy;
                if copy.floor == theirs.floor
                    && copy.events == theirs.events
                    && state != self.state(other)
                {
                    return Some(format!(
                        "clones {index} and {other}: same events, other state"
                    ));
                }
            }
        }
        if self.nodes.iter().all(|n| n.restores == 0)
            && self.nodes.iter().any(|n| !n.disk.ids.former.is_empty())
        {
            return Some("a clone id was closed though no disk was restored".to_owned());
        }
        let Some(mut settled) = self.settled() else {
            return Some("linked clones keep changing without a write".to_owned());
        };
        // What waits for an id nobody remembers waits for a person; after the declaration nothing may be lost.
        let orphans = settled.orphans();
        if !orphans.is_empty() {
            for (writer, from, highest) in orphans {
                settled.declare_lost(A, &writer, from, highest);
            }
            settled = match settled.settled() {
                Some(world) => world,
                None => return Some("clones keep changing after a declaration".to_owned()),
            };
        }
        if let Some(broken) = &settled.broken {
            return Some(broken.clone());
        }
        let first = settled.state(A);
        for index in 1..CLONES {
            if settled.state(index) != first {
                return Some(format!("linked clones A and {index} do not converge"));
            }
        }
        let rows = first.0.get(FOLD).cloned().unwrap_or_default();
        // Nothing a disk holds now may be missing from what the linked clones come to.
        for index in 0..CLONES {
            let mut merged = rows.clone();
            for (key, row) in self.evidence(index).0.remove(FOLD).unwrap_or_default() {
                match merged.get_mut(&key) {
                    Some(held) => floor::MergeRule::merge(&component, held, row),
                    None => {
                        merged.insert(key, row);
                    }
                }
            }
            if merged != rows {
                return Some(format!("an event clone {index} holds is lost"));
            }
        }
        if let Some(value) = rows.get("value") {
            let latest = value.value["stamp"]["hash"].as_str().unwrap_or("");
            let superseded = self.sights.values().any(|s| s.past.contains(latest));
            let still_there = (0..CLONES).any(|i| {
                let copy = &settled.nodes[i].disk.copy;
                let closings = Closings::of(copy);
                reading::counted(copy.events.values(), &closings)
                    .iter()
                    .any(|e| {
                        self.sights
                            .get(&e.h)
                            .is_some_and(|s| s.past.contains(latest))
                    })
            });
            if superseded && still_there {
                return Some("the latest value is one a later write had seen".to_owned());
            }
        }
        None
    }

    /// The value of the "latest" row in a state.
    pub fn latest(state: &Folded) -> Option<Value> {
        Some(state.0.get(FOLD)?.get("value")?.value["value"].clone())
    }
}

impl World {
    /// Everything that tells two states apart.
    fn fingerprint(&self) -> String {
        let nodes: Vec<String> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let saved = node.saved.as_ref().map(|d| {
                    (
                        &d.ids,
                        d.copy.events.values().map(|e| &e.h).collect::<Vec<_>>(),
                        d.copy.set_aside.keys().collect::<Vec<_>>(),
                        serde_json::to_string(&d.copy.floor).unwrap_or_default(),
                    )
                });
                format!(
                    "{}{saved:?}{:?}{:?}{}{}{}",
                    self.digest(index),
                    node.stopped,
                    node.finished,
                    node.minted,
                    node.restores,
                    node.barrier
                )
            })
            .collect();
        format!("{nodes:?}{:?}{:?}{}", self.net, self.cut, self.writes)
    }
}

impl Hash for World {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fingerprint().hash(state);
    }
}

impl PartialEq for World {
    fn eq(&self, other: &Self) -> bool {
        self.fingerprint() == other.fingerprint()
    }
}

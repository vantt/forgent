//! The bounded search: every order of the actions a [`Bounds`] allows.
use crate::world::{World, Write, CLONES};
use fgos_store_core::ports::peers::Message;
use stateright::{Checker, Model, Property};
use std::{collections::HashMap, sync::Mutex};

/// What the search may do, and how often.
#[derive(Debug, Clone)]
pub struct Bounds {
    pub name: &'static str,
    /// The writes each clone may make, in any order among clones, at most `writes` in total.
    pub alphabet: [&'static [Write]; CLONES],
    pub writes: u32,
    /// Comparisons started.
    pub announces: u32,
    /// Messages on their way at once.
    pub in_flight: usize,
    /// Deliveries that leave the message on its way.
    pub repeats: u32,
    pub losses: u32,
    pub cuts: u32,
    pub stops: u32,
    /// Restores of clone A's disk from the copy saved after its first write.
    pub restores: u32,
    pub floors: u32,
}

/// A [`World`] with what is left of the bounds.
#[derive(Debug, Clone, Hash, PartialEq)]
pub struct Search {
    pub world: World,
    writes: u32,
    announces: u32,
    repeats: u32,
    losses: u32,
    cuts: u32,
    stops: u32,
    restores: u32,
    floors: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Write(usize, Write),
    Announce(usize, usize),
    Deliver(usize, usize, String),
    Repeat(usize, usize, String),
    Lose(usize, usize, String),
    Cut(usize, usize),
    Mend(usize, usize),
    Stop(usize),
    Start(usize),
    Save,
    Restore,
    Floor(usize, bool),
}

pub struct Exchange {
    pub bounds: Bounds,
    pub start: World,
    /// Verdicts by [`World::judged`]: many states differ only in what is on its way.
    judged: Mutex<HashMap<u64, bool>>,
}

impl Exchange {
    pub fn new(bounds: Bounds, start: World) -> Self {
        Self {
            bounds,
            start,
            judged: Mutex::default(),
        }
    }

    fn holds(&self, world: &World) -> bool {
        let key = world.judged();
        let known = self
            .judged
            .lock()
            .expect("no panic holds it")
            .get(&key)
            .copied();
        known.unwrap_or_else(|| {
            let holds = world.violation().is_none();
            self.judged
                .lock()
                .expect("no panic holds it")
                .insert(key, holds);
            holds
        })
    }
}

impl Model for Exchange {
    type State = Search;
    type Action = Action;

    fn init_states(&self) -> Vec<Search> {
        let b = &self.bounds;
        vec![Search {
            world: self.start.clone(),
            writes: b.writes,
            announces: b.announces,
            repeats: b.repeats,
            losses: b.losses,
            cuts: b.cuts,
            stops: b.stops,
            restores: b.restores,
            floors: b.floors,
        }]
    }

    fn actions(&self, search: &Search, actions: &mut Vec<Action>) {
        let world = &search.world;
        for node in 0..CLONES {
            if world.nodes[node].stopped {
                actions.push(Action::Start(node));
                continue;
            }
            if search.writes > 0 {
                for write in self.bounds.alphabet[node] {
                    actions.push(Action::Write(node, *write));
                }
            }
            if search.announces > 0 && world.net.len() < self.bounds.in_flight {
                for other in (0..CLONES).filter(|o| world.joined(node, *o)) {
                    actions.push(Action::Announce(node, other));
                }
            }
            if search.floors > 0 {
                actions.push(Action::Floor(node, false));
                actions.push(Action::Floor(node, true));
            }
            if search.stops > 0 {
                actions.push(Action::Stop(node));
            }
        }
        for (from, to, message) in &world.net {
            let (from, to, message) = (*from, *to, message);
            if world.joined(from, to) && !world.nodes[to].stopped {
                actions.push(Action::Deliver(from, to, message.clone()));
                if search.repeats > 0 {
                    actions.push(Action::Repeat(from, to, message.clone()));
                }
            }
            if search.losses > 0 {
                actions.push(Action::Lose(from, to, message.clone()));
            }
        }
        for (a, b) in &world.links {
            if world.cut.contains(&(*a, *b)) {
                actions.push(Action::Mend(*a, *b));
            } else if search.cuts > 0 {
                actions.push(Action::Cut(*a, *b));
            }
        }
        if search.restores > 0 {
            if world.nodes[0].saved.is_none() {
                if !world.nodes[0].disk.copy.events.is_empty() {
                    actions.push(Action::Save);
                }
            } else {
                actions.push(Action::Restore);
            }
        }
    }

    fn next_state(&self, search: &Search, action: Action) -> Option<Search> {
        let mut next = search.clone();
        let world = &mut next.world;
        match action {
            Action::Write(node, write) => {
                world.write(node, write)?;
                next.writes -= 1;
            }
            Action::Announce(from, to) => {
                let message = world.numbers(from);
                let before = world.net.len();
                world.send(from, to, &message);
                if world.net.len() == before {
                    return None;
                }
                next.announces -= 1;
            }
            Action::Deliver(from, to, text) => {
                let message: Message = serde_json::from_str(&text).expect("a message");
                world.net.remove(&(from, to, text));
                for reply in world.receive(from, to, &message) {
                    world.send(to, from, &reply);
                }
            }
            Action::Repeat(from, to, text) => {
                let message: Message = serde_json::from_str(&text).expect("a message");
                for reply in world.receive(from, to, &message) {
                    world.send(to, from, &reply);
                }
                next.repeats -= 1;
            }
            Action::Lose(from, to, text) => {
                world.net.remove(&(from, to, text));
                next.losses -= 1;
            }
            Action::Cut(a, b) => {
                world.cut.insert((a, b));
                next.cuts -= 1;
            }
            Action::Mend(a, b) => {
                world.cut.remove(&(a, b));
            }
            Action::Stop(node) => {
                world.nodes[node].stopped = true;
                next.stops -= 1;
            }
            Action::Start(node) => world.nodes[node].stopped = false,
            Action::Save => world.save(0),
            Action::Restore => {
                world.restore(0);
                next.restores -= 1;
            }
            Action::Floor(node, short) => {
                let before = world.nodes[node].disk.copy.floor.clone();
                world.place_floor(node, short);
                if world.nodes[node].disk.copy.floor == before {
                    return None;
                }
                next.floors -= 1;
            }
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("every promise holds", |model: &Self, s: &Search| {
                model.holds(&s.world)
            }),
            // Reached, not required: it says whether a search got as far as a closing.
            Property::sometimes("an id is closed", |_, s: &Search| {
                s.world.nodes.iter().any(|n| !n.disk.ids.former.is_empty())
            }),
        ]
    }
}

/// What a search found.
pub struct Found {
    pub unique_states: usize,
    pub depth: usize,
    /// Every state the bounds allow was visited.
    pub complete: bool,
    /// Some visited state had closed a clone id.
    pub closed: bool,
    /// The actions that reach a broken promise, and the promise.
    pub broken: Option<(Vec<Action>, String)>,
}

/// Depth first, so the states waiting to be visited stay few and the memory bounded.
pub fn search(model: Exchange, threads: usize, limit: usize) -> Found {
    let checker = model
        .checker()
        .threads(threads)
        .target_state_count(limit)
        .spawn_dfs()
        .join();
    let broken = checker.discovery("every promise holds").map(|path| {
        let violation = path.last_state().world.violation().unwrap_or_default();
        (path.into_actions(), violation)
    });
    Found {
        unique_states: checker.unique_state_count(),
        depth: checker.max_depth(),
        complete: checker.state_count() < limit,
        closed: checker.discovery("an id is closed").is_some(),
        broken,
    }
}

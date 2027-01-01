//! What to send, deliver, merge, drop or give back. Pure: the clock is passed in, nothing is read, written or
//! started. The caller performs every [`Action`] and reports back what happened; the link to other machines is the
//! [`Action::Send`] port, and this crate has no network code.

use crate::declare::LINK_EVENT;
use crate::item::{
    channels, Answer, Channel, Delivery, Flow, Item, Kind, Refusal, Reply, Service, Tells,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// Event items of one machine and project the peer has not confirmed, at most.
pub const EVENT_WINDOW: usize = 32;
/// Items one delivery process takes at most.
pub const BATCH: usize = 20;
/// How long after a send an unconfirmed call or answer is sent again.
pub const RESEND_MS: u64 = 2_000;
/// How long a directory is left alone after its delivery process failed.
pub const COOLDOWN_MS: u64 = 30_000;
/// Items a peer may hand in per second, after a burst of [`BURST`].
pub const RATE_PER_SECOND: u64 = 20;
pub const BURST: u64 = 100;
/// Answers to one peer and project that wait for its confirmation.
pub const PEER_QUEUE: usize = 200;
/// How often the link state of every peer is told again.
pub const LINK_REPORT_MS: u64 = 60_000;
/// After [`NOTICE_FREE_STARTS`] runs within [`NOTICE_WINDOW_MS`] the next ones start [`NOTICE_SPACING_MS`] apart.
pub const NOTICE_FREE_STARTS: usize = 3;
pub const NOTICE_WINDOW_MS: u64 = 30_000;
pub const NOTICE_SPACING_MS: u64 = 5_000;
/// How long past its deadline a confirmed call still takes its answer, and so how long an unconfirmed answer is
/// sent again.
const ANSWER_GRACE_MS: u64 = 60_000;
/// Event names counted at most, so a peer cannot grow the table.
const COUNTED_NAMES: usize = 256;
/// A link lost this long ends the replies under way over it.
pub const LINK_LOST_MS: u64 = 15_000;
/// The answer word of a reply line that is not the last.
const PART: &str = "part";

/// One project of this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub dir: PathBuf,
    /// The same for every clone of the project, on every machine.
    pub id: String,
    /// What the project's entry adds to the environment of a delivery.
    pub env: BTreeMap<String, String>,
    /// The clone id of this directory, once one of its senders named it.
    pub clone: Option<String>,
}

/// A usable peer and the projects in whose store its bridge record was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    pub machine: String,
    pub projects: BTreeSet<String>,
}

/// What crosses the link: an item, or the answer to one, and the project it belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "frame", rename_all = "lowercase")]
pub enum Frame {
    /// The sending clone is the item's.
    Item { project: String, item: Item },
    Answer {
        project: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clone: Option<String>,
        answer: Answer,
    },
    /// One part, or the final answer, of the reply to a query or a command.
    Reply {
        project: String,
        id: String,
        seq: u32,
        answer: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        body: Option<Value>,
    },
    /// The caller no longer wants the reply to this call.
    Cancel { project: String, id: String },
}

/// What the peer's program confirmed it has: the item or the answer of this id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carried {
    Item(String),
    Answer(String),
    Reply(String, u32),
    Cancel(String),
}

impl Frame {
    /// What a confirmation of this frame is about.
    pub fn carried(&self) -> Carried {
        match self {
            Frame::Item { item, .. } => Carried::Item(item.id.clone()),
            Frame::Answer { answer, .. } => Carried::Answer(answer.id.clone()),
            Frame::Reply { id, seq, .. } => Carried::Reply(id.clone(), *seq),
            Frame::Cancel { id, .. } => Carried::Cancel(id.clone()),
        }
    }
}

/// A call frame says when it was sent: the receiver, whose clock differs, gives the item `deadline - created` of
/// life, which is then what is left of it and not a whole lifetime again.
fn stamped(item: &Item, now_ms: u64) -> Item {
    Item {
        created_at_ms: now_ms,
        ..item.clone()
    }
}

/// What has happened to one event name since the bus started.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Count {
    /// Offered by this machine to at least one other.
    pub sent: u64,
    /// Arrived here and taken by a subscriber.
    pub delivered: u64,
    /// Arrived here and wanted by none.
    pub filtered: u64,
    /// Arrived here and refused, or a subscriber of it failed.
    pub failed: u64,
    pub last_ms: u64,
}

/// One delivery process to run: `items` of one channel for one project directory.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub id: u64,
    pub channel: String,
    pub project: Project,
    pub items: Vec<Item>,
}

/// How a delivery process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It ran to its end.
    Done,
    /// The project's active release has no delivery door.
    NoDoor,
    /// No release, no start, a failing exit or over its time.
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
// Actions live only for the turn that returns them; boxing the frame would buy nothing.
#[allow(clippy::large_enum_variant)]
pub enum Action {
    /// Hand `frame` to the link; [`Bus::confirmed`] says the peer has it.
    Send { machine: String, frame: Frame },
    /// Run a delivery; report every answer line with [`Bus::answered`] and its end with [`Bus::ended`].
    Start(Run),
    /// End the delivery of this run now: nobody wants its reply.
    Stop(u64),
}

/// Where a queued item came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// A peer sent it.
    Peer,
    /// The answer to a call of this machine, on its way back to the sender's component.
    Answer,
    /// The state of a link, told by this bus.
    Link,
}

/// One item waiting for, or in, a delivery.
#[derive(Debug, Clone)]
struct Job {
    item: Item,
    machine: String,
    source: Source,
    project: String,
    /// The clones still to try; the first is the current one.
    dirs: VecDeque<PathBuf>,
}

impl Job {
    fn dir(&self) -> &Path {
        &self.dirs[0]
    }

    fn is_from_peer(&self, machine: &str, id: &str) -> bool {
        self.source == Source::Peer && self.machine == machine && self.item.id == id
    }
}

/// A call of this machine that has no answer yet.
#[derive(Debug)]
struct Sent {
    origin: PathBuf,
    project: String,
    channel: &'static Channel,
    /// Kept until the peer confirms receipt.
    unconfirmed: Option<(Item, u64)>,
    deadline_ms: u64,
    /// The reply's next part for the caller, and those that came before their turn.
    next: u32,
    held: BTreeMap<u32, Piece>,
}

/// One line of a reply.
#[derive(Debug)]
struct Piece {
    answer: String,
    code: Option<String>,
    body: Option<Value>,
}

impl Piece {
    fn word(refusal: Refusal) -> Self {
        Self {
            answer: refusal.as_str().to_owned(),
            code: None,
            body: None,
        }
    }
}

/// A query or command of a peer, from its arrival until no resend of it can come.
#[derive(Debug)]
struct Serving {
    project: String,
    next: u32,
    /// Parts the peer has not confirmed, and when each goes again.
    unconfirmed: BTreeMap<u32, (Frame, u64)>,
    done: bool,
    /// The call's deadline on this machine's clock.
    deadline_ms: u64,
    until_ms: u64,
}

/// An answer to a peer that the peer has not confirmed.
#[derive(Debug)]
struct Unconfirmed {
    frame: Frame,
    at_ms: u64,
    until_ms: u64,
}

#[derive(Debug)]
struct Running {
    channel: &'static Channel,
    dir: PathBuf,
    jobs: Vec<Job>,
    /// Of a coalesced pass: when it started, whether it said `began`, and whether the bus stopped it for its age.
    started_ms: u64,
    begun: bool,
    stopped: bool,
}

/// The notice slot of one project directory.
#[derive(Debug, Default)]
struct Notice {
    /// The run and whether its receiver has said `began`.
    running: Option<(u64, bool)>,
    /// The latest of each machine and name.
    waiting: Vec<Job>,
    starts: VecDeque<u64>,
}

/// The event items of this machine for one peer and project.
#[derive(Debug)]
struct Lane {
    new: VecDeque<Item>,
    catch_up: VecDeque<Item>,
    /// Sent and not confirmed: id and deadline.
    unconfirmed: BTreeMap<String, u64>,
    pace: Bucket,
}

impl Lane {
    fn new(now_ms: u64) -> Self {
        Self {
            new: VecDeque::new(),
            catch_up: VecDeque::new(),
            unconfirmed: BTreeMap::new(),
            pace: Bucket::full(EVENT_WINDOW as u64, now_ms),
        }
    }

    /// Holds `item`; over `cap` the oldest catch-up item makes room first.
    fn hold(&mut self, item: Item, cap: usize) {
        if item.catch_up {
            self.catch_up.push_back(item);
        } else {
            self.new.push_back(item);
        }
        while self.new.len() + self.catch_up.len() > cap {
            if self.catch_up.pop_front().is_none() {
                self.new.pop_front();
            }
        }
    }

    /// The next item that may go now.
    fn release(&mut self, now_ms: u64) -> Option<Item> {
        let waiting = !self.new.is_empty() || !self.catch_up.is_empty();
        if !waiting || self.unconfirmed.len() >= EVENT_WINDOW || !self.pace.take(now_ms) {
            return None;
        }
        let item = self.new.pop_front().or_else(|| self.catch_up.pop_front())?;
        self.unconfirmed.insert(item.id.clone(), item.deadline_ms);
        Some(item)
    }

    /// Forgets what is past its deadline, which frees the places those items held.
    fn expire(&mut self, now_ms: u64) {
        self.new.retain(|item| item.deadline_ms > now_ms);
        self.catch_up.retain(|item| item.deadline_ms > now_ms);
        self.unconfirmed.retain(|_, deadline| *deadline > now_ms);
    }
}

#[derive(Debug)]
struct Bucket {
    /// Items saved up at most.
    burst: u64,
    /// Thousandths of an item.
    tokens: u64,
    at_ms: u64,
}

impl Bucket {
    fn full(burst: u64, now_ms: u64) -> Self {
        Self {
            burst,
            tokens: burst * 1000,
            at_ms: now_ms,
        }
    }

    fn take(&mut self, now_ms: u64) -> bool {
        let gained = now_ms
            .saturating_sub(self.at_ms)
            .saturating_mul(RATE_PER_SECOND);
        self.tokens = self.tokens.saturating_add(gained).min(self.burst * 1000);
        self.at_ms = now_ms;
        let allowed = self.tokens >= 1000;
        if allowed {
            self.tokens -= 1000;
        }
        allowed
    }
}

/// The services' state. It lives as long as the process: after a restart everything here is told or sent again.
#[derive(Debug, Default)]
pub struct Bus {
    /// Another channel table than the contract's, for a proof that behaviour follows the row.
    table: Option<&'static [Channel]>,
    counts: BTreeMap<String, Count>,
    projects: Vec<Project>,
    peers: BTreeMap<String, Peer>,
    /// When each linked machine opened its link.
    up: BTreeMap<String, u64>,
    sent: BTreeMap<(String, String), Sent>,
    /// At most [`PEER_QUEUE`] of one peer and project; one over it is sent once.
    replies: BTreeMap<(String, String), Unconfirmed>,
    serving: BTreeMap<(String, String), Serving>,
    /// Cancels the peer has not confirmed: the project, when it goes again and until when.
    cancelling: BTreeMap<(String, String), (String, u64, u64)>,
    /// Since when each link that is down has been so.
    down: BTreeMap<String, u64>,
    /// Runs to stop, handed out with the next actions.
    stops: Vec<u64>,
    /// Waiting `mail`, `status` and `store-sync`.
    queue: VecDeque<Job>,
    notices: BTreeMap<PathBuf, Notice>,
    running: BTreeMap<u64, Running>,
    cooling: HashMap<(PathBuf, &'static str), u64>,
    /// Rate of what peers hand in, by machine, project and channel.
    buckets: BTreeMap<(String, String, &'static str), Bucket>,
    /// The channels each connected peer's hello lists.
    carries: BTreeMap<String, BTreeSet<String>>,
    lanes: BTreeMap<(String, String), Lane>,
    /// The lane that sent last, so projects take turns.
    turn: Option<(String, String)>,
    reported_ms: Option<u64>,
    sequence: u64,
}

impl Bus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_channels(table: &'static [Channel]) -> Self {
        Self {
            table: Some(table),
            ..Self::default()
        }
    }

    pub fn counts(&self) -> &BTreeMap<String, Count> {
        &self.counts
    }

    fn table(&self) -> &'static [Channel] {
        self.table.unwrap_or_else(channels)
    }

    fn row(&self, name: &str) -> Option<&'static Channel> {
        self.table().iter().find(|row| row.name == name)
    }

    fn flowing(&self, flow: Flow) -> Option<&'static Channel> {
        self.table().iter().find(|row| row.flow == flow)
    }

    fn telling(&self, tells: Tells) -> Option<&'static Channel> {
        self.table().iter().find(|row| row.tells == Some(tells))
    }

    fn count(&mut self, name: Option<&str>, now_ms: u64, add: impl FnOnce(&mut Count)) {
        let Some(name) = name else { return };
        if self.counts.len() >= COUNTED_NAMES && !self.counts.contains_key(name) {
            return;
        }
        let count = self.counts.entry(name.to_owned()).or_default();
        add(count);
        count.last_ms = now_ms;
    }

    /// The projects and usable peers as they are now. What belongs to a peer that is gone is dropped.
    pub fn set_world(&mut self, projects: Vec<Project>, peers: Vec<Peer>) {
        self.projects = projects;
        self.peers = peers
            .into_iter()
            .map(|peer| (peer.machine.clone(), peer))
            .collect();
        let peers = &self.peers;
        self.up.retain(|machine, _| peers.contains_key(machine));
        self.buckets
            .retain(|(machine, _, _), _| peers.contains_key(machine));
        self.carries
            .retain(|machine, _| peers.contains_key(machine));
        self.lanes.retain(|(machine, project), _| {
            peers
                .get(machine)
                .is_some_and(|peer| peer.projects.contains(project))
        });
        let gone: Vec<(String, String)> = self
            .sent
            .keys()
            .chain(self.serving.keys())
            .filter(|(machine, _)| !peers.contains_key(machine))
            .cloned()
            .collect();
        let orphaned: Vec<_> = gone
            .iter()
            .filter_map(|key| Some((key.clone(), self.sent.remove(key)?)))
            .collect();
        for key in &gone {
            self.serving.remove(key);
            self.stop_call(&key.0, &key.1);
        }
        let peers = &self.peers;
        self.cancelling
            .retain(|(machine, _), _| peers.contains_key(machine));
        self.down.retain(|machine, _| peers.contains_key(machine));
        self.replies
            .retain(|(machine, _), _| peers.contains_key(machine));
        let table = self.table();
        // A reply already queued for a caller here is still owed to it though its machine is gone.
        self.queue.retain(|job| {
            peers.contains_key(&job.machine)
                || job.source == Source::Answer
                    && table
                        .iter()
                        .any(|row| row.name == job.item.channel && row.replies())
        });
        for notice in self.notices.values_mut() {
            notice
                .waiting
                .retain(|job| peers.contains_key(&job.machine));
        }
        // A caller of a gone machine is told. No clock comes with the world, so the call's deadline stamps the item.
        for ((machine, id), mut sent) in orphaned {
            if sent.channel.replies() {
                let at = sent.deadline_ms;
                self.hand_reply(
                    &machine,
                    &id,
                    &mut sent,
                    Piece::word(Refusal::Unreachable),
                    at,
                );
            }
        }
    }

    /// An item taken from the outbox of the project at `dir`.
    pub fn offer(&mut self, dir: &Path, item: Item, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        if let Some(call) = &item.cancels {
            self.cancel(dir, call, now_ms);
            self.pump(now_ms, &mut actions);
            return actions;
        }
        let project = self.projects.iter().find(|project| project.dir == dir);
        let (Some(row), Some(project)) = (
            self.row(&item.channel),
            project.map(|found| found.id.clone()),
        ) else {
            return actions;
        };
        let targets: Vec<String> = self
            .peers
            .values()
            // A query or a command names the one machine that answers it.
            .filter(|peer| {
                item.to
                    .as_ref()
                    .map_or(!row.replies(), |to| *to == peer.machine)
            })
            .filter(|peer| peer.projects.contains(&project))
            // An event is not sent to a bus that says it has no such channel: it would only refuse it.
            .filter(|peer| {
                row.kind != Some(Kind::Event)
                    || self
                        .carries
                        .get(&peer.machine)
                        .is_none_or(|channels| channels.contains(&row.name))
            })
            .map(|peer| peer.machine.clone())
            .collect();
        let call = row.service == Service::Call;
        let back = item.to.clone().unwrap_or_default();
        let refusal = if item.deadline_ms <= now_ms {
            Some(Refusal::Expired)
        } else if targets.is_empty() {
            Some(Refusal::Unreachable)
        } else {
            None
        };
        if let Some(refusal) = refusal {
            if call {
                let answer = Answer::refusal(&item.id, refusal);
                self.give_back(row, &back, project, dir.to_owned(), answer, now_ms);
            }
            self.pump(now_ms, &mut actions);
            return actions;
        }
        self.count(item.name.as_deref(), now_ms, |count| count.sent += 1);
        if row.flow == Flow::Paced {
            for machine in targets {
                self.lanes
                    .entry((machine, project.clone()))
                    .or_insert_with(|| Lane::new(now_ms))
                    .hold(item.clone(), row.outbox_cap);
            }
            self.pump(now_ms, &mut actions);
            return actions;
        }
        for machine in targets {
            let older = self
                .carries
                .get(&machine)
                .is_some_and(|channels| !channels.contains(&row.name));
            // A query or a command is never held for a machine that is not connected: it would act late.
            let refusal = if !row.replies() {
                None
            } else if older {
                Some(Refusal::UnknownChannel)
            } else {
                (!self.up.contains_key(&machine)).then_some(Refusal::Unreachable)
            };
            if let Some(refusal) = refusal {
                let answer = Answer::refusal(&item.id, refusal);
                self.give_back(
                    row,
                    &machine,
                    project.clone(),
                    dir.to_owned(),
                    answer,
                    now_ms,
                );
                continue;
            }
            if call {
                let waited = self.sent.iter().filter(|((to, _), sent)| {
                    *to == machine && sent.project == project && sent.channel.name == row.name
                });
                if waited.count() >= row.peer_queue {
                    let answer = Answer::refusal(&item.id, Refusal::QueueFull);
                    self.give_back(
                        row,
                        &machine,
                        project.clone(),
                        dir.to_owned(),
                        answer,
                        now_ms,
                    );
                    continue;
                }
                self.sent.insert(
                    (machine.clone(), item.id.clone()),
                    Sent {
                        origin: dir.to_owned(),
                        project: project.clone(),
                        channel: row,
                        unconfirmed: Some((item.clone(), now_ms + RESEND_MS)),
                        deadline_ms: item.deadline_ms,
                        next: 0,
                        held: BTreeMap::new(),
                    },
                );
            }
            let item = if call {
                stamped(&item, now_ms)
            } else {
                item.clone()
            };
            actions.push(Action::Send {
                machine,
                frame: Frame::Item {
                    project: project.clone(),
                    item,
                },
            });
        }
        self.pump(now_ms, &mut actions);
        actions
    }

    /// The peer's program has what was sent; no receiver has looked at it yet.
    pub fn confirmed(&mut self, machine: &str, carried: &Carried) {
        match carried {
            Carried::Item(id) => {
                if let Some(sent) = self.sent.get_mut(&(machine.to_owned(), id.clone())) {
                    sent.unconfirmed = None;
                }
                for ((to, _), lane) in &mut self.lanes {
                    if to == machine {
                        lane.unconfirmed.remove(id);
                    }
                }
            }
            Carried::Answer(id) => {
                self.replies.remove(&(machine.to_owned(), id.clone()));
            }
            Carried::Reply(id, seq) => {
                if let Some(serving) = self.serving.get_mut(&(machine.to_owned(), id.clone())) {
                    serving.unconfirmed.remove(seq);
                }
            }
            Carried::Cancel(id) => {
                self.cancelling.remove(&(machine.to_owned(), id.clone()));
            }
        }
    }

    /// Sends `answer` to the peer, and again until it confirms it: a link can be lost between the delivery and
    /// its answer.
    fn reply(
        &mut self,
        machine: String,
        project: String,
        clone: Option<String>,
        answer: Answer,
        now_ms: u64,
        actions: &mut Vec<Action>,
    ) {
        let key = (machine.clone(), answer.id.clone());
        let held = self.replies.iter().filter(|((to, _), reply)| {
            *to == machine
                && matches!(&reply.frame, Frame::Answer { project: of, .. } if *of == project)
        });
        let room = held.count() < PEER_QUEUE;
        let frame = Frame::Answer {
            project,
            clone,
            answer,
        };
        if room {
            let reply = Unconfirmed {
                frame: frame.clone(),
                at_ms: now_ms + RESEND_MS,
                until_ms: now_ms + ANSWER_GRACE_MS,
            };
            self.replies.insert(key, reply);
        }
        actions.push(Action::Send { machine, frame });
    }

    /// A frame the link received from the machine whose key it proved.
    pub fn receive(&mut self, machine: &str, frame: Frame, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        if !self.peers.contains_key(machine) {
            return actions;
        }
        match frame {
            Frame::Item { project, item } => {
                self.accept(machine, project, item, now_ms, &mut actions)
            }
            Frame::Answer { answer, clone, .. } => {
                // Only an answer to a call still waited for is taken, so a peer cannot make deliveries up.
                if let Some(sent) = self.sent.remove(&(machine.to_owned(), answer.id.clone())) {
                    self.give_back(
                        sent.channel,
                        machine,
                        sent.project,
                        sent.origin,
                        answer,
                        now_ms,
                    );
                    if let Some(back) = self.queue.back_mut() {
                        back.item.clone = clone;
                    }
                }
            }
            Frame::Reply {
                project,
                id,
                seq,
                answer,
                code,
                body,
            } => {
                let piece = Piece { answer, code, body };
                self.collect(machine, project, id, seq, piece, now_ms, &mut actions);
            }
            Frame::Cancel { project, id } => {
                let key = (machine.to_owned(), id.clone());
                // A peer cannot grow this map with cancels of calls it never made.
                let held = self.serving.keys().filter(|(of, _)| of == machine).count();
                if held >= PEER_QUEUE && !self.serving.contains_key(&key) {
                    return actions;
                }
                // A cancel that overtook its call leaves a finished record, so the call is not served.
                let serving = self.serving.entry(key).or_insert_with(|| Serving {
                    project,
                    next: 0,
                    unconfirmed: BTreeMap::new(),
                    done: true,
                    deadline_ms: now_ms,
                    until_ms: now_ms + ANSWER_GRACE_MS,
                });
                serving.done = true;
                serving.unconfirmed.clear();
                self.stop_call(machine, &id);
            }
        }
        self.pump(now_ms, &mut actions);
        actions
    }

    /// The channels the hello of the connected `machine` lists.
    pub fn hello(&mut self, machine: &str, channels: BTreeSet<String>, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.carries.get(machine) != Some(&channels) {
            self.carries.insert(machine.to_owned(), channels);
            self.pump(now_ms, &mut actions);
        }
        actions
    }

    /// When the linked `machine` opened its link, absent while there is no link. Another instant is the link coming up
    /// again (the peer restarted), though it may never have been seen down: what was on the way to the link before it
    /// may be lost, so it no longer holds a place in a send window.
    pub fn link(&mut self, machine: &str, opened: Option<u64>, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let up = opened.is_some();
        let (changed, gone) = match opened {
            Some(opened) => {
                let before = self.up.insert(machine.to_owned(), opened);
                (
                    before != opened.into(),
                    before.is_some_and(|held| held != opened),
                )
            }
            None => {
                self.carries.remove(machine);
                let was = self.up.remove(machine).is_some();
                (was, was)
            }
        };
        if gone {
            for ((to, _), lane) in &mut self.lanes {
                if to == machine {
                    lane.unconfirmed.clear();
                }
            }
        }
        if changed {
            self.report(machine, now_ms);
            self.compare(machine, now_ms);
            if up {
                self.down.remove(machine);
            } else {
                self.down.insert(machine.to_owned(), now_ms);
            }
            self.pump(now_ms, &mut actions);
        }
        actions
    }

    /// One answer line of a running delivery.
    pub fn answered(&mut self, run: u64, line: impl Into<Reply>, now_ms: u64) -> Vec<Action> {
        let Reply { answer, body } = line.into();
        let mut actions = Vec::new();
        let Some(running) = self.running.get_mut(&run) else {
            return actions;
        };
        if answer.answer == "began" {
            running.begun = true;
            if let Some(notice) = self.notices.get_mut(&running.dir) {
                if notice.running.is_some_and(|(id, _)| id == run) {
                    notice.running = Some((run, true));
                }
            }
        } else if let Some(at) = running.jobs.iter().position(|job| {
            job.item.id == answer.id && job.source == Source::Peer && running.channel.replies()
        }) {
            let (row, machine) = (running.channel, running.jobs[at].machine.clone());
            // A final line past the deadline keeps its job, so refusing it below also stops the delivery.
            if answer.answer != PART && running.jobs[at].item.deadline_ms > now_ms {
                running.jobs.remove(at);
            }
            let piece = Piece {
                answer: answer.answer,
                code: answer.code,
                body,
            };
            self.say(row, &machine, &answer.id, piece, now_ms, &mut actions);
            self.pump(now_ms, &mut actions);
        } else if let Some(at) = running.jobs.iter().position(|job| job.item.id == answer.id) {
            let job = running.jobs.remove(at);
            self.settle(job, answer, now_ms, &mut actions);
            self.pump(now_ms, &mut actions);
        }
        actions
    }

    /// The end of a delivery. What it did not answer is `not-ready`.
    pub fn ended(&mut self, run: u64, end: End, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(running) = self.running.remove(&run) else {
            return actions;
        };
        // A call past its deadline was ended by its own time limit: that says nothing about the directory.
        let replies = running.channel.replies();
        let late =
            |job: &Job| replies && job.source == Source::Peer && job.item.deadline_ms <= now_ms;
        if end == End::Failed && !running.stopped && !running.jobs.iter().any(late) {
            self.cooling.insert(
                (running.dir.clone(), running.channel.name.as_str()),
                now_ms + COOLDOWN_MS,
            );
        }
        if let Some(notice) = self.notices.get_mut(&running.dir) {
            if notice.running.is_some_and(|(id, _)| id == run) {
                notice.running = None;
            }
        }
        for job in running.jobs {
            if running.stopped {
                // Not done: it waits again, unless something newer of its machine and name already does.
                let name = job.item.name.clone();
                self.count(name.as_deref(), now_ms, |count| count.failed += 1);
                let notice = self.notices.entry(running.dir.clone()).or_default();
                let newer = notice
                    .waiting
                    .iter()
                    .any(|held| held.machine == job.machine && held.item.name == job.item.name);
                if !newer {
                    notice.waiting.push(job);
                }
                continue;
            }
            let word = if late(&job) {
                Refusal::Expired
            } else {
                Refusal::NotReady
            };
            let answer = Answer::refusal(&job.item.id, word);
            self.settle(job, answer, now_ms, &mut actions);
        }
        self.pump(now_ms, &mut actions);
        actions
    }

    /// Stops a coalesced pass past its age, and lets the next one of its directory start beside a begun pass that
    /// has held it long enough.
    fn age_passes(&mut self, now_ms: u64, actions: &mut Vec<Action>) {
        for (&id, running) in &mut self.running {
            let row = running.channel;
            if row.flow != Flow::Coalesced || running.stopped {
                continue;
            }
            let age = now_ms.saturating_sub(running.started_ms);
            let limit = if running.begun {
                row.begun_limit_ms
            } else {
                row.limit_ms
            };
            if limit > 0 && age >= limit {
                running.stopped = true;
                actions.push(Action::Stop(id));
            } else if running.begun && row.limit_ms > 0 && age >= row.limit_ms {
                if let Some(notice) = self.notices.get_mut(&running.dir) {
                    if notice.running.is_some_and(|(held, _)| held == id) {
                        notice.running = None;
                    }
                }
            }
        }
    }

    /// What time alone brings: sends again, deadlines, spaced notices and the link report. Call it often.
    pub fn tick(&mut self, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        self.age_passes(now_ms, &mut actions);
        if self
            .reported_ms
            .is_none_or(|at| now_ms >= at + LINK_REPORT_MS)
        {
            self.reported_ms = Some(now_ms);
            let machines: Vec<String> = self.peers.keys().cloned().collect();
            for machine in machines {
                self.report(&machine, now_ms);
                self.compare(&machine, now_ms);
            }
        }
        let mut unreachable = Vec::new();
        let lost: BTreeSet<String> = self
            .down
            .iter()
            .filter(|(_, since)| now_ms >= **since + LINK_LOST_MS)
            .map(|(machine, _)| machine.clone())
            .collect();
        let mut ended = Vec::new();
        for (key, sent) in &self.sent {
            if !sent.channel.replies() {
                continue;
            }
            if lost.contains(&key.0) {
                ended.push((key.clone(), Refusal::Unreachable));
            } else if now_ms >= sent.deadline_ms {
                let word = if sent.unconfirmed.is_some() {
                    Refusal::Unreachable
                } else {
                    Refusal::Expired
                };
                ended.push((key.clone(), word));
            }
        }
        for ((machine, id), word) in ended {
            let Some(mut sent) = self.sent.remove(&(machine.clone(), id.clone())) else {
                continue;
            };
            self.tell_cancel(&machine, &id, sent.project.clone(), now_ms, &mut actions);
            self.hand_reply(&machine, &id, &mut sent, Piece::word(word), now_ms);
        }
        // A running call ends here on this clock, whether or not the caller's cancel arrives. A waiting one is
        // answered with the queue below.
        let cut: Vec<((String, String), Refusal)> = self
            .serving
            .iter()
            .filter(|(_, serving)| !serving.done)
            .filter_map(|(key, serving)| {
                let (machine, id) = key;
                let overdue = now_ms >= serving.deadline_ms
                    && self
                        .running
                        .values()
                        .flat_map(|running| &running.jobs)
                        .any(|job| job.is_from_peer(machine, id));
                if lost.contains(machine) {
                    Some((key.clone(), Refusal::Unreachable))
                } else {
                    overdue.then(|| (key.clone(), Refusal::Expired))
                }
            })
            .collect();
        for ((machine, id), word) in cut {
            self.stop_call(&machine, &id);
            self.finish(&machine, &id, Piece::word(word), &mut actions, now_ms);
        }
        for ((machine, _), serving) in &mut self.serving {
            for (frame, at) in serving.unconfirmed.values_mut() {
                if now_ms >= *at {
                    *at = now_ms + RESEND_MS;
                    actions.push(Action::Send {
                        machine: machine.clone(),
                        frame: frame.clone(),
                    });
                }
            }
        }
        self.serving.retain(|_, serving| now_ms < serving.until_ms);
        self.cancelling
            .retain(|(machine, id), (project, at, until)| {
                if now_ms >= *until {
                    return false;
                }
                if now_ms >= *at {
                    *at = now_ms + RESEND_MS;
                    actions.push(Action::Send {
                        machine: machine.clone(),
                        frame: Frame::Cancel {
                            project: project.clone(),
                            id: id.clone(),
                        },
                    });
                }
                true
            });
        self.sent.retain(|(machine, id), sent| {
            let Some((item, at)) = &mut sent.unconfirmed else {
                return now_ms < sent.deadline_ms + ANSWER_GRACE_MS;
            };
            if now_ms >= sent.deadline_ms {
                unreachable.push((
                    sent.channel,
                    machine.clone(),
                    sent.project.clone(),
                    sent.origin.clone(),
                    Answer::refusal(id, Refusal::Unreachable),
                ));
                return false;
            }
            if now_ms >= *at {
                *at = now_ms + RESEND_MS;
                actions.push(Action::Send {
                    machine: machine.clone(),
                    frame: Frame::Item {
                        project: sent.project.clone(),
                        item: stamped(item, now_ms),
                    },
                });
            }
            true
        });
        self.replies.retain(|(machine, _), reply| {
            if now_ms >= reply.until_ms {
                return false;
            }
            if now_ms >= reply.at_ms {
                reply.at_ms = now_ms + RESEND_MS;
                actions.push(Action::Send {
                    machine: machine.clone(),
                    frame: reply.frame.clone(),
                });
            }
            true
        });
        for (row, machine, project, origin, answer) in unreachable {
            self.give_back(row, &machine, project, origin, answer, now_ms);
        }
        let (expired, waiting): (VecDeque<Job>, VecDeque<Job>) = std::mem::take(&mut self.queue)
            .into_iter()
            .partition(|job| job.item.deadline_ms <= now_ms);
        self.queue = waiting;
        for mut job in expired {
            let answer = Answer::refusal(&job.item.id, Refusal::Expired);
            job.dirs.truncate(1);
            self.settle(job, answer, now_ms, &mut actions);
        }
        for lane in self.lanes.values_mut() {
            lane.expire(now_ms);
        }
        self.cooling.retain(|_, until| *until > now_ms);
        self.pump(now_ms, &mut actions);
        actions
    }

    /// Takes an item a peer sent, or answers why not.
    fn accept(
        &mut self,
        machine: &str,
        project: String,
        mut item: Item,
        now_ms: u64,
        actions: &mut Vec<Action>,
    ) {
        item.from = Some(machine.to_owned());
        let row = self.row(&item.channel);
        // A call already taken, answered or cancelled is never served twice.
        if self
            .serving
            .contains_key(&(machine.to_owned(), item.id.clone()))
        {
            return;
        }
        let shared = self.peers[machine].projects.contains(&project);
        // Each project and channel has its own allowance, so one catching up takes no other's. What names no
        // shared project or known channel counts together, so a peer cannot grow this map.
        let spent = match row {
            Some(row) if shared => (machine.to_owned(), project.clone(), row.name.as_str()),
            _ => (machine.to_owned(), String::new(), ""),
        };
        let allowed = self
            .buckets
            .entry(spent)
            .or_insert_with(|| Bucket::full(BURST, now_ms))
            .take(now_ms);
        let clones = || self.projects.iter().filter(|found| found.id == project);
        // The clone named, or one that has not said which it is.
        let wanted = item
            .to_clone
            .as_ref()
            .map(|to| clones().any(|found| found.clone.as_ref() == Some(to)));
        let dirs: VecDeque<PathBuf> = clones()
            .filter(|found| match wanted {
                None => true,
                Some(true) => found.clone == item.to_clone,
                Some(false) => found.clone.is_none(),
            })
            .map(|found| found.dir.clone())
            .collect();
        // A cast is never awaited, so only a call, or a channel this side does not know, is told why.
        let tell = row.is_none_or(|row| row.service == Service::Call);
        let refuse = |bus: &mut Self, refusal: Refusal, id: &str, actions: &mut Vec<Action>| {
            if tell {
                let answer = Answer::refusal(id, refusal);
                bus.reply(
                    machine.to_owned(),
                    project.clone(),
                    None,
                    answer,
                    now_ms,
                    actions,
                );
            }
        };
        let Some(row) = row else {
            refuse(self, Refusal::UnknownChannel, &item.id, actions);
            return;
        };
        let refusal = if !allowed {
            Some(Refusal::QueueFull)
        } else if !shared || dirs.is_empty() {
            Some(Refusal::NotReady)
        } else if serde_json::to_vec(&item.body).map_or(true, |bytes| bytes.len() > row.max_bytes) {
            Some(Refusal::TooLarge)
        } else {
            None
        };
        if let Some(refusal) = refusal {
            refuse(self, refusal, &item.id, actions);
            return;
        }
        // The sender's clock is not this one: what is kept is how long the item had left to live.
        let lives = item
            .deadline_ms
            .saturating_sub(item.created_at_ms)
            .min(row.deadline_ms);
        item.deadline_ms = now_ms + lives;
        let job = |item: Item, dirs: VecDeque<PathBuf>| Job {
            item,
            machine: machine.to_owned(),
            source: Source::Peer,
            project: project.clone(),
            dirs,
        };
        if row.flow == Flow::Coalesced {
            for dir in dirs {
                self.hold(job(item.clone(), VecDeque::from([dir])));
            }
            return;
        }
        let taken = self
            .queue
            .iter()
            .chain(self.running.values().flat_map(|running| &running.jobs))
            .any(|job| job.is_from_peer(machine, &item.id));
        if taken {
            return;
        }
        // New items have a room of their own, so those catching up never fill it.
        let held = |bus: &Self, dir: Option<&Path>| {
            bus.queue
                .iter()
                .filter(|job| {
                    job.machine == machine
                        && job.source == Source::Peer
                        && job.project == project
                        && job.item.channel == row.name
                        && job.item.catch_up == item.catch_up
                        && dir.is_none_or(|dir| job.dir() == dir)
                })
                .count()
        };
        if row.flow == Flow::Paced {
            for dir in dirs {
                if held(self, Some(&dir)) < row.peer_queue {
                    self.queue
                        .push_back(job(item.clone(), VecDeque::from([dir])));
                }
            }
            return;
        }
        let mut dirs = dirs;
        if row.delivery == Delivery::Merge {
            self.queue.retain(|job| {
                job.item.channel != row.name
                    || job.machine != machine
                    || job.source != Source::Peer
                    || job.project != project
                    || job.item.name != item.name
            });
            dirs.truncate(1);
        }
        if held(self, None) >= row.peer_queue {
            refuse(self, Refusal::QueueFull, &item.id, actions);
            return;
        }
        if row.replies() {
            let serving = Serving {
                project: project.clone(),
                next: 0,
                unconfirmed: BTreeMap::new(),
                done: false,
                deadline_ms: item.deadline_ms,
                until_ms: item.deadline_ms + ANSWER_GRACE_MS,
            };
            self.serving
                .insert((machine.to_owned(), item.id.clone()), serving);
        }
        self.queue.push_back(job(item, dirs));
    }

    /// Queues the answer of a call for the component that sent it, in the directory it came from.
    fn give_back(
        &mut self,
        row: &'static Channel,
        machine: &str,
        project: String,
        origin: PathBuf,
        answer: Answer,
        now_ms: u64,
    ) {
        self.queue.push_back(Job {
            item: Item {
                name: None,
                level: None,
                v: 1,
                id: answer.id.clone(),
                channel: row.name.clone(),
                to: None,
                from: Some(machine.to_owned()),
                clone: None,
                to_clone: None,
                catch_up: false,
                cancels: None,
                created_at_ms: now_ms,
                deadline_ms: now_ms + row.deadline_ms,
                body: json!(answer),
            },
            machine: machine.to_owned(),
            source: Source::Answer,
            project,
            dirs: VecDeque::from([origin]),
        });
    }

    /// Tells the store of every project shared with `machine` that the link is up, so it compares numbers: when the
    /// link comes up and at each report. Only for a peer that takes `store-sync`.
    fn compare(&mut self, machine: &str, now_ms: u64) {
        let (Some(peer), Some(row)) = (self.peers.get(machine), self.telling(Tells::LinkUp)) else {
            return;
        };
        let carried = self
            .carries
            .get(machine)
            .is_some_and(|channels| channels.contains(&row.name));
        if !carried || !self.up.contains_key(machine) {
            return;
        }
        let shared: Vec<(String, PathBuf)> = self
            .projects
            .iter()
            .filter(|project| peer.projects.contains(&project.id))
            .map(|project| (project.id.clone(), project.dir.clone()))
            .collect();
        self.queue.retain(|old| {
            old.source != Source::Link || old.machine != machine || old.item.channel != row.name
        });
        for (project, dir) in shared {
            self.sequence += 1;
            let job = Job {
                item: Item {
                    name: None,
                    level: None,
                    v: 1,
                    id: format!("up-{now_ms:x}-{:x}", self.sequence),
                    channel: row.name.clone(),
                    to: None,
                    from: Some(machine.to_owned()),
                    clone: None,
                    to_clone: None,
                    catch_up: false,
                    cancels: None,
                    created_at_ms: now_ms,
                    deadline_ms: now_ms + row.deadline_ms,
                    body: json!({ "kind": "link", "up": true }),
                },
                machine: machine.to_owned(),
                source: Source::Link,
                project,
                dirs: VecDeque::from([dir]),
            };
            self.queue.push_back(job);
        }
    }

    /// Queues the link state of `machine` for Identity, in a project shared with it or else any listed one. The
    /// latest state replaces a waiting one.
    fn report(&mut self, machine: &str, now_ms: u64) {
        let (Some(peer), Some(row)) = (self.peers.get(machine), self.telling(Tells::LinkState))
        else {
            return;
        };
        let Some(project) = self
            .projects
            .iter()
            .find(|project| peer.projects.contains(&project.id))
            .or_else(|| self.projects.first())
        else {
            return;
        };
        self.sequence += 1;
        let job = Job {
            item: Item {
                name: Some(LINK_EVENT.to_owned()),
                level: None,
                v: 1,
                id: format!("link-{now_ms:x}-{:x}", self.sequence),
                channel: row.name.clone(),
                to: None,
                from: Some(machine.to_owned()),
                clone: None,
                to_clone: None,
                catch_up: false,
                cancels: None,
                created_at_ms: now_ms,
                deadline_ms: now_ms + row.deadline_ms,
                body: json!({ "kind": "link", "up": self.up.contains_key(machine) }),
            },
            machine: machine.to_owned(),
            source: Source::Link,
            project: project.id.clone(),
            dirs: VecDeque::from([project.dir.clone()]),
        };
        if row.flow == Flow::Coalesced {
            self.hold(job);
        } else {
            self.queue.retain(|old| {
                old.source != Source::Link
                    || old.machine != machine
                    || old.item.channel != job.item.channel
            });
            self.queue.push_back(job);
        }
    }

    /// What one delivered item leads to: a peer's call gets its answer, or its next clone.
    fn settle(&mut self, mut job: Job, answer: Answer, now_ms: u64, actions: &mut Vec<Action>) {
        if job.source != Source::Answer {
            let code = answer.code.as_deref();
            let taken = matches!(answer.answer.as_str(), "done" | "received");
            self.count(job.item.name.as_deref(), now_ms, |count| match code {
                Some("filtered") => count.filtered += 1,
                Some("subscriber-failed") => {
                    count.delivered += 1;
                    count.failed += 1;
                }
                _ if taken => count.delivered += 1,
                _ => count.failed += 1,
            });
        }
        let call = self
            .row(&job.item.channel)
            .is_some_and(|row| row.service == Service::Call);
        if job.source != Source::Peer || !call {
            return;
        }
        let replies = self.row(&job.item.channel).filter(|row| row.replies());
        // Once a part of a reply has gone, no other clone may start the reply again.
        let begun = self
            .serving
            .get(&(job.machine.clone(), job.item.id.clone()))
            .is_some_and(|serving| serving.next > 0);
        if answer.answer == Refusal::NotReady.as_str() && job.dirs.len() > 1 && !begun {
            job.dirs.pop_front();
            self.queue.push_back(job);
            return;
        }
        if replies.is_some() {
            let piece = Piece {
                answer: answer.answer,
                code: answer.code,
                body: None,
            };
            self.finish(&job.machine, &job.item.id, piece, actions, now_ms);
            return;
        }
        let clone = self
            .projects
            .iter()
            .find(|project| project.dir == job.dirs[0])
            .and_then(|project| project.clone.clone());
        self.reply(job.machine, job.project, clone, answer, now_ms, actions);
    }

    /// Starts every delivery that has a free slot.
    fn pump(&mut self, now_ms: u64, actions: &mut Vec<Action>) {
        // A cooling directory answers at once; a call then goes on to its next clone.
        while let Some(at) = self.queue.iter().position(|job| {
            self.row(&job.item.channel)
                .is_some_and(|row| self.is_cooling(job.dir(), row, now_ms))
        }) {
            if let Some(job) = self.queue.remove(at) {
                let answer = Answer::refusal(&job.item.id, Refusal::NotReady);
                self.settle(job, answer, now_ms, actions);
            }
        }
        for row in self.table() {
            if row.flow != Flow::Slots || row.replies() {
                continue;
            }
            let name = row.name.as_str();
            while self.runs_of(row) < row.runs {
                let Some(first) = self.queue.iter().position(|job| job.item.channel == name) else {
                    break;
                };
                let (dir, source) = (self.queue[first].dir().to_owned(), self.queue[first].source);
                let mut batch: Vec<Job> = Vec::new();
                let mut at = first;
                while at < self.queue.len() && batch.len() < BATCH {
                    let job = &self.queue[at];
                    // Answers come back by id alone, so one batch holds an id once; an item and the answer to
                    // one never share a batch.
                    let fits = job.item.channel == name
                        && job.dir() == dir
                        && (job.source == Source::Answer) == (source == Source::Answer)
                        && batch.iter().all(|held| held.item.id != job.item.id);
                    match fits.then(|| self.queue.remove(at)).flatten() {
                        Some(job) => batch.push(job),
                        None => at += 1,
                    }
                }
                self.start(row, dir, batch, actions);
            }
        }
        self.pump_calls(now_ms, actions);
        actions.extend(self.stops.drain(..).map(Action::Stop));
        self.pump_events(actions);
        self.release(now_ms, actions);
        let Some(row) = self.flowing(Flow::Coalesced) else {
            return;
        };
        let dirs: Vec<PathBuf> = self.notices.keys().cloned().collect();
        for dir in dirs {
            let cooling = self.is_cooling(&dir, row, now_ms);
            let Some(notice) = self.notices.get_mut(&dir) else {
                continue;
            };
            while notice
                .starts
                .front()
                .is_some_and(|at| at + NOTICE_WINDOW_MS <= now_ms)
            {
                notice.starts.pop_front();
            }
            if cooling {
                notice.waiting.clear();
            }
            let spaced = notice.starts.len() >= NOTICE_FREE_STARTS
                && notice
                    .starts
                    .back()
                    .is_some_and(|at| now_ms < at + NOTICE_SPACING_MS);
            if notice.running.is_some() || spaced || notice.waiting.is_empty() {
                continue;
            }
            let jobs = std::mem::take(&mut notice.waiting);
            notice.starts.push_back(now_ms);
            let run = self.start(row, dir.clone(), jobs, actions);
            if let (Some(run), Some(notice)) = (run, self.notices.get_mut(&dir)) {
                notice.running = Some((run, false));
            }
            if let Some(started) = run.and_then(|run| self.running.get_mut(&run)) {
                started.started_ms = now_ms;
            }
        }
    }

    /// Queries and commands: each one a peer sent gets a delivery of its own, so cancelling it ends nothing
    /// else; the replies for one directory go in order, one delivery at a time.
    fn pump_calls(&mut self, now_ms: u64, actions: &mut Vec<Action>) {
        for row in self.table().iter().filter(|row| row.replies()) {
            loop {
                let serving = self
                    .running
                    .values()
                    .filter(|running| running.channel.name == row.name)
                    .filter(|running| running.jobs.iter().all(|job| job.source == Source::Peer))
                    .count();
                let busy: BTreeSet<&Path> = self
                    .running
                    .values()
                    .filter(|running| running.channel.name == row.name)
                    .filter(|running| running.jobs.iter().any(|job| job.source == Source::Answer))
                    .map(|running| running.dir.as_path())
                    .collect();
                let Some(first) = self.queue.iter().position(|job| {
                    job.item.channel == row.name
                        && match job.source {
                            Source::Answer => !busy.contains(job.dir()),
                            // One past its deadline waits for the next tick to be answered `expired`.
                            _ => serving < row.runs && job.item.deadline_ms > now_ms,
                        }
                }) else {
                    break;
                };
                let (dir, source) = (self.queue[first].dir().to_owned(), self.queue[first].source);
                let mut batch = Vec::new();
                let mut at = first;
                while at < self.queue.len() && batch.len() < BATCH {
                    let job = &self.queue[at];
                    let fits = job.item.channel == row.name
                        && job.source == source
                        && job.dir() == dir
                        && (source == Source::Answer || batch.is_empty());
                    match fits.then(|| self.queue.remove(at)).flatten() {
                        Some(job) => batch.push(job),
                        None => at += 1,
                    }
                }
                self.start(row, dir, batch, actions);
            }
        }
    }

    /// One line a receiver wrote for the call of `machine`.
    fn say(
        &mut self,
        row: &'static Channel,
        machine: &str,
        id: &str,
        piece: Piece,
        now_ms: u64,
        actions: &mut Vec<Action>,
    ) {
        let too_large = piece.body.as_ref().is_some_and(|body| {
            serde_json::to_vec(body).map_or(true, |bytes| bytes.len() > row.reply_max_bytes)
        });
        let key = (machine.to_owned(), id.to_owned());
        let Some(serving) = self.serving.get_mut(&key).filter(|serving| !serving.done) else {
            return;
        };
        let part = piece.answer == PART;
        // An answer that comes past the deadline, before the next tick, is not sent on.
        let refusal = if now_ms >= serving.deadline_ms {
            Some(Refusal::Expired)
        } else if too_large {
            Some(Refusal::TooLarge)
        } else if part && serving.unconfirmed.len() >= row.reply_window {
            Some(Refusal::QueueFull)
        } else {
            None
        };
        if let Some(refusal) = refusal {
            self.stop_call(machine, id);
            self.finish(machine, id, Piece::word(refusal), actions, now_ms);
        } else if part {
            send_piece(serving, machine, id, piece, now_ms, actions);
        } else {
            self.finish(machine, id, piece, actions, now_ms);
        }
    }

    /// Sends the final answer of a reply, once.
    fn finish(
        &mut self,
        machine: &str,
        id: &str,
        piece: Piece,
        actions: &mut Vec<Action>,
        now_ms: u64,
    ) {
        let key = (machine.to_owned(), id.to_owned());
        if let Some(serving) = self.serving.get_mut(&key).filter(|serving| !serving.done) {
            serving.done = true;
            serving.until_ms = serving.until_ms.max(now_ms + ANSWER_GRACE_MS);
            send_piece(serving, machine, id, piece, now_ms, actions);
        }
    }

    /// Drops the waiting job of a peer's call, or has its delivery stopped.
    fn stop_call(&mut self, machine: &str, id: &str) {
        self.queue.retain(|job| !job.is_from_peer(machine, id));
        for (run, running) in &mut self.running {
            if running.channel.replies()
                && running.jobs.iter().any(|job| job.is_from_peer(machine, id))
            {
                running.jobs.clear();
                // Stopped by the bus, so its end does not cool the directory.
                running.stopped = true;
                self.stops.push(*run);
            }
        }
    }

    /// A part of the reply to a call of this machine: handed on in order, each once.
    #[allow(clippy::too_many_arguments)]
    fn collect(
        &mut self,
        machine: &str,
        project: String,
        id: String,
        seq: u32,
        piece: Piece,
        now_ms: u64,
        actions: &mut Vec<Action>,
    ) {
        let key = (machine.to_owned(), id.clone());
        let Some(mut sent) = self.sent.remove(&key) else {
            // Nobody here waits for it: a call of before a restart, or one already over.
            if piece.answer == PART {
                self.tell_cancel(machine, &id, project, now_ms, actions);
            }
            return;
        };
        sent.unconfirmed = None;
        if seq >= sent.next && sent.held.len() <= sent.channel.reply_window {
            sent.held.insert(seq, piece);
        }
        while let Some(piece) = sent.held.remove(&sent.next) {
            let last = piece.answer != PART;
            self.hand_reply(machine, &id, &mut sent, piece, now_ms);
            if last {
                return;
            }
        }
        self.sent.insert(key, sent);
    }

    /// Queues one part or final answer for the component that sent the call.
    fn hand_reply(&mut self, machine: &str, id: &str, sent: &mut Sent, piece: Piece, now_ms: u64) {
        let seq = sent.next;
        sent.next += 1;
        let answer = Answer {
            id: format!("{id}-{seq}"),
            answer: piece.answer.clone(),
            code: piece.code.clone(),
        };
        self.give_back(
            sent.channel,
            machine,
            sent.project.clone(),
            sent.origin.clone(),
            answer,
            now_ms,
        );
        if let Some(job) = self.queue.back_mut() {
            job.item.body = json!({
                "id": id,
                "seq": seq,
                "answer": piece.answer,
                "code": piece.code,
                "body": piece.body,
            });
        }
    }

    /// Cancels the call `id` offered from `dir`, if it still waits.
    fn cancel(&mut self, dir: &Path, id: &str, now_ms: u64) {
        let targets: Vec<(String, String)> = self
            .sent
            .iter()
            .filter(|((_, call), sent)| call == id && sent.origin == dir)
            .map(|(key, _)| key.clone())
            .collect();
        for key in targets {
            let Some(mut sent) = self.sent.remove(&key) else {
                continue;
            };
            // The frame itself goes with the next tick's actions.
            self.cancelling.insert(
                key.clone(),
                (sent.project.clone(), now_ms, now_ms + ANSWER_GRACE_MS),
            );
            self.hand_reply(
                &key.0,
                id,
                &mut sent,
                Piece::word(Refusal::Cancelled),
                now_ms,
            );
        }
    }

    /// Tells `machine` to stop replying, again until it confirms.
    fn tell_cancel(
        &mut self,
        machine: &str,
        id: &str,
        project: String,
        now_ms: u64,
        actions: &mut Vec<Action>,
    ) {
        self.cancelling.insert(
            (machine.to_owned(), id.to_owned()),
            (
                project.clone(),
                now_ms + RESEND_MS,
                now_ms + ANSWER_GRACE_MS,
            ),
        );
        actions.push(Action::Send {
            machine: machine.to_owned(),
            frame: Frame::Cancel {
                project,
                id: id.to_owned(),
            },
        });
    }

    /// One delivery of events at a time for each directory, new items before those catching up.
    fn pump_events(&mut self, actions: &mut Vec<Action>) {
        let Some(row) = self.flowing(Flow::Paced) else {
            return;
        };
        loop {
            let busy: BTreeSet<&Path> = self
                .running
                .values()
                .filter(|running| running.channel.name == row.name)
                .map(|running| running.dir.as_path())
                .collect();
            let mut free: Vec<usize> = (0..self.queue.len())
                .filter(|&at| {
                    let job = &self.queue[at];
                    job.item.channel == row.name && !busy.contains(job.dir())
                })
                .collect();
            free.sort_by_key(|&at| (self.queue[at].item.catch_up, at));
            let Some(&first) = free.first() else { return };
            let dir = self.queue[first].dir().to_owned();
            let mut ids = BTreeSet::new();
            let taken: Vec<usize> = free
                .into_iter()
                .filter(|&at| {
                    let job = &self.queue[at];
                    job.dir() == dir && ids.insert(job.item.id.as_str())
                })
                .take(BATCH)
                .collect();
            let mut batch: Vec<(usize, Job)> = Vec::new();
            let mut removing = taken.clone();
            removing.sort_unstable();
            for at in removing.into_iter().rev() {
                if let (Some(rank), Some(job)) = (
                    taken.iter().position(|&found| found == at),
                    self.queue.remove(at),
                ) {
                    batch.push((rank, job));
                }
            }
            batch.sort_by_key(|(rank, _)| *rank);
            let batch = batch.into_iter().map(|(_, job)| job).collect();
            self.start(row, dir, batch, actions);
        }
    }

    /// Sends what the lanes may send now, one item of each in turn. A machine gets no more on the link than the
    /// channel's peer queue holds, so events never push another channel's frames out of it.
    fn release(&mut self, now_ms: u64, actions: &mut Vec<Action>) {
        let Some(row) = self.flowing(Flow::Paced) else {
            return;
        };
        let mut lanes: Vec<(String, String)> = self.lanes.keys().cloned().collect();
        let after = lanes.partition_point(|key| Some(key) <= self.turn.as_ref());
        lanes.rotate_left(after);
        let mut sent = true;
        while sent {
            sent = false;
            for key in &lanes {
                let (machine, project) = key;
                let carried = self
                    .carries
                    .get(machine)
                    .is_some_and(|channels| channels.contains(&row.name));
                let on_link: usize = self
                    .lanes
                    .iter()
                    .filter(|((to, _), _)| to == machine)
                    .map(|(_, lane)| lane.unconfirmed.len())
                    .sum();
                if !carried || on_link >= row.peer_queue {
                    continue;
                }
                let Some(item) = self
                    .lanes
                    .get_mut(key)
                    .and_then(|lane| lane.release(now_ms))
                else {
                    continue;
                };
                actions.push(Action::Send {
                    machine: machine.clone(),
                    frame: Frame::Item {
                        project: project.clone(),
                        item,
                    },
                });
                self.turn = Some(key.clone());
                sent = true;
            }
        }
    }

    /// Keeps the latest of each machine and name for a directory of a coalesced channel. A job saying exactly what a
    /// delivery not yet begun holds adds nothing: that receiver will see it.
    fn hold(&mut self, job: Job) {
        let dir = job.dir().to_owned();
        let same = |held: &Job| held.machine == job.machine && held.item.name == job.item.name;
        let notice = self.notices.entry(dir).or_default();
        let covered = match notice.running {
            Some((run, false)) => self.running.get(&run).is_some_and(|running| {
                running
                    .jobs
                    .iter()
                    .any(|held| same(held) && held.item.body == job.item.body)
            }),
            _ => false,
        };
        notice.waiting.retain(|held| !same(held));
        if !covered {
            notice.waiting.push(job);
        }
    }

    fn start(
        &mut self,
        row: &'static Channel,
        dir: PathBuf,
        jobs: Vec<Job>,
        actions: &mut Vec<Action>,
    ) -> Option<u64> {
        // A directory that left the list takes nothing any more.
        let project = self.projects.iter().find(|found| found.dir == dir)?.clone();
        self.sequence += 1;
        let id = self.sequence;
        actions.push(Action::Start(Run {
            id,
            channel: row.name.clone(),
            project,
            items: jobs.iter().map(|job| job.item.clone()).collect(),
        }));
        self.running.insert(
            id,
            Running {
                channel: row,
                dir,
                jobs,
                started_ms: 0,
                begun: false,
                stopped: false,
            },
        );
        Some(id)
    }

    fn runs_of(&self, row: &Channel) -> usize {
        self.running
            .values()
            .filter(|running| running.channel.name == row.name)
            .count()
    }

    fn is_cooling(&self, dir: &Path, row: &'static Channel, now_ms: u64) -> bool {
        self.cooling
            .get(&(dir.to_owned(), row.name.as_str()))
            .is_some_and(|until| *until > now_ms)
    }
}

/// Numbers `piece`, keeps it until the peer confirms it and sends it.
fn send_piece(
    serving: &mut Serving,
    machine: &str,
    id: &str,
    piece: Piece,
    now_ms: u64,
    actions: &mut Vec<Action>,
) {
    let frame = Frame::Reply {
        project: serving.project.clone(),
        id: id.to_owned(),
        seq: serving.next,
        answer: piece.answer,
        code: piece.code,
        body: piece.body,
    };
    serving
        .unconfirmed
        .insert(serving.next, (frame.clone(), now_ms + RESEND_MS));
    serving.next += 1;
    actions.push(Action::Send {
        machine: machine.to_owned(),
        frame,
    });
}

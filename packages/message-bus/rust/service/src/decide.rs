//! What to send, deliver, merge, drop or give back. Pure: the clock is passed in, nothing is read, written or
//! started. The caller performs every [`Action`] and reports back what happened; the link to other machines is the
//! [`Action::Send`] port, and this crate has no network code.

use crate::item::{channel, Answer, Channel, Delivery, Item, Refusal, Service};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// `mail` deliveries running at once. Every channel has slots of its own.
pub const MAIL_RUNS: usize = 4;
/// The channel that carries store events: paced by the sender, with a delivery slot per project directory.
const EVENTS: &str = "store-sync";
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
}

/// What the peer's program confirmed it has: the item or the answer of this id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carried {
    Item(String),
    Answer(String),
}

impl Frame {
    /// What a confirmation of this frame is about.
    pub fn carried(&self) -> Carried {
        match self {
            Frame::Item { item, .. } => Carried::Item(item.id.clone()),
            Frame::Answer { answer, .. } => Carried::Answer(answer.id.clone()),
        }
    }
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
pub enum Action {
    /// Hand `frame` to the link; [`Bus::confirmed`] says the peer has it.
    Send { machine: String, frame: Frame },
    /// Run a delivery; report every answer line with [`Bus::answered`] and its end with [`Bus::ended`].
    Start(Run),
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
}

/// An answer to a peer that the peer has not confirmed.
#[derive(Debug)]
struct Reply {
    frame: Frame,
    at_ms: u64,
    until_ms: u64,
}

#[derive(Debug)]
struct Running {
    channel: &'static Channel,
    dir: PathBuf,
    jobs: Vec<Job>,
}

/// The notice slot of one project directory.
#[derive(Debug, Default)]
struct Notice {
    /// The run and whether its receiver has said `began`.
    running: Option<(u64, bool)>,
    waiting: Option<Job>,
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
    projects: Vec<Project>,
    peers: BTreeMap<String, Peer>,
    up: BTreeSet<String>,
    sent: BTreeMap<(String, String), Sent>,
    /// At most [`PEER_QUEUE`] of one peer and project; one over it is sent once.
    replies: BTreeMap<(String, String), Reply>,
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

    /// The projects and usable peers as they are now. What belongs to a peer that is gone is dropped.
    pub fn set_world(&mut self, projects: Vec<Project>, peers: Vec<Peer>) {
        self.projects = projects;
        self.peers = peers
            .into_iter()
            .map(|peer| (peer.machine.clone(), peer))
            .collect();
        let peers = &self.peers;
        self.up.retain(|machine| peers.contains_key(machine));
        self.buckets
            .retain(|(machine, _, _), _| peers.contains_key(machine));
        self.carries
            .retain(|machine, _| peers.contains_key(machine));
        self.lanes.retain(|(machine, project), _| {
            peers
                .get(machine)
                .is_some_and(|peer| peer.projects.contains(project))
        });
        self.sent
            .retain(|(machine, _), _| peers.contains_key(machine));
        self.replies
            .retain(|(machine, _), _| peers.contains_key(machine));
        self.queue.retain(|job| peers.contains_key(&job.machine));
        for notice in self.notices.values_mut() {
            notice.waiting = notice
                .waiting
                .take()
                .filter(|job| peers.contains_key(&job.machine));
        }
    }

    /// An item taken from the outbox of the project at `dir`.
    pub fn offer(&mut self, dir: &Path, item: Item, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let project = self.projects.iter().find(|project| project.dir == dir);
        let (Some(row), Some(project)) = (
            channel(&item.channel),
            project.map(|found| found.id.clone()),
        ) else {
            return actions;
        };
        let targets: Vec<String> = self
            .peers
            .values()
            .filter(|peer| item.to.as_ref().is_none_or(|to| *to == peer.machine))
            .filter(|peer| peer.projects.contains(&project))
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
        if row.name == EVENTS {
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
                    },
                );
            }
            actions.push(Action::Send {
                machine,
                frame: Frame::Item {
                    project: project.clone(),
                    item: item.clone(),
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
            let reply = Reply {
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

    /// The link to `machine` came up or was lost.
    pub fn link(&mut self, machine: &str, up: bool, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let changed = if up {
            self.up.insert(machine.to_owned())
        } else {
            self.carries.remove(machine);
            self.up.remove(machine)
        };
        if changed {
            self.report(machine, now_ms);
            self.compare(machine, now_ms);
            self.pump(now_ms, &mut actions);
        }
        actions
    }

    /// One answer line of a running delivery.
    pub fn answered(&mut self, run: u64, answer: Answer, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(running) = self.running.get_mut(&run) else {
            return actions;
        };
        if answer.answer == "began" {
            if let Some(notice) = self.notices.get_mut(&running.dir) {
                if notice.running.is_some_and(|(id, _)| id == run) {
                    notice.running = Some((run, true));
                }
            }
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
        if end == End::Failed {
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
            let answer = Answer::refusal(&job.item.id, Refusal::NotReady);
            self.settle(job, answer, now_ms, &mut actions);
        }
        self.pump(now_ms, &mut actions);
        actions
    }

    /// What time alone brings: sends again, deadlines, spaced notices and the link report. Call it often.
    pub fn tick(&mut self, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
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
                        item: item.clone(),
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
        let row = channel(&item.channel);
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
        if row.delivery == Delivery::Merge && row.name == "notice" {
            for dir in dirs {
                let notice = self.notices.entry(dir.clone()).or_default();
                // A receiver that has not begun will see what this notice is about.
                if !matches!(notice.running, Some((_, false))) {
                    notice.waiting = Some(job(item.clone(), VecDeque::from([dir])));
                }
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
        if row.name == EVENTS {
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
                job.item.channel != row.name || job.machine != machine || job.source != Source::Peer
            });
            dirs.truncate(1);
        }
        if held(self, None) >= row.peer_queue {
            refuse(self, Refusal::QueueFull, &item.id, actions);
            return;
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
                v: 1,
                id: answer.id.clone(),
                channel: row.name.clone(),
                to: None,
                from: Some(machine.to_owned()),
                clone: None,
                to_clone: None,
                catch_up: false,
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
        let (Some(peer), Some(row)) = (self.peers.get(machine), channel(EVENTS)) else {
            return;
        };
        let carried = self
            .carries
            .get(machine)
            .is_some_and(|channels| channels.contains(EVENTS));
        if !carried || !self.up.contains(machine) {
            return;
        }
        let shared: Vec<(String, PathBuf)> = self
            .projects
            .iter()
            .filter(|project| peer.projects.contains(&project.id))
            .map(|project| (project.id.clone(), project.dir.clone()))
            .collect();
        self.queue.retain(|old| {
            old.source != Source::Link || old.machine != machine || old.item.channel != EVENTS
        });
        for (project, dir) in shared {
            self.sequence += 1;
            let job = Job {
                item: Item {
                    v: 1,
                    id: format!("up-{now_ms:x}-{:x}", self.sequence),
                    channel: row.name.clone(),
                    to: None,
                    from: Some(machine.to_owned()),
                    clone: None,
                    to_clone: None,
                    catch_up: false,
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
        let (Some(peer), Some(row)) = (self.peers.get(machine), channel("status")) else {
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
                v: 1,
                id: format!("link-{now_ms:x}-{:x}", self.sequence),
                channel: row.name.clone(),
                to: None,
                from: Some(machine.to_owned()),
                clone: None,
                to_clone: None,
                catch_up: false,
                created_at_ms: now_ms,
                deadline_ms: now_ms + row.deadline_ms,
                body: json!({ "kind": "link", "up": self.up.contains(machine) }),
            },
            machine: machine.to_owned(),
            source: Source::Link,
            project: project.id.clone(),
            dirs: VecDeque::from([project.dir.clone()]),
        };
        self.queue.retain(|old| {
            old.source != Source::Link
                || old.machine != machine
                || old.item.channel != job.item.channel
        });
        self.queue.push_back(job);
    }

    /// What one delivered item leads to: a peer's call gets its answer, or its next clone.
    fn settle(&mut self, mut job: Job, answer: Answer, now_ms: u64, actions: &mut Vec<Action>) {
        let call = channel(&job.item.channel).is_some_and(|row| row.service == Service::Call);
        if job.source != Source::Peer || !call {
            return;
        }
        if answer.answer == Refusal::NotReady.as_str() && job.dirs.len() > 1 {
            job.dirs.pop_front();
            self.queue.push_back(job);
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
            channel(&job.item.channel).is_some_and(|row| self.is_cooling(job.dir(), row, now_ms))
        }) {
            if let Some(job) = self.queue.remove(at) {
                let answer = Answer::refusal(&job.item.id, Refusal::NotReady);
                self.settle(job, answer, now_ms, actions);
            }
        }
        for (name, slots) in [("mail", MAIL_RUNS), ("status", 1)] {
            let Some(row) = channel(name) else { continue };
            while self.runs_of(row) < slots {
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
        self.pump_events(actions);
        self.release(now_ms, actions);
        let Some(row) = channel("notice") else { return };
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
                notice.waiting = None;
            }
            let spaced = notice.starts.len() >= NOTICE_FREE_STARTS
                && notice
                    .starts
                    .back()
                    .is_some_and(|at| now_ms < at + NOTICE_SPACING_MS);
            if notice.running.is_some() || spaced {
                continue;
            }
            let Some(job) = notice.waiting.take() else {
                continue;
            };
            notice.starts.push_back(now_ms);
            let run = self.start(row, dir.clone(), vec![job], actions);
            if let (Some(run), Some(notice)) = (run, self.notices.get_mut(&dir)) {
                notice.running = Some((run, false));
            }
        }
    }

    /// One delivery of events at a time for each directory, new items before those catching up.
    fn pump_events(&mut self, actions: &mut Vec<Action>) {
        let Some(row) = channel(EVENTS) else { return };
        loop {
            let busy: BTreeSet<&Path> = self
                .running
                .values()
                .filter(|running| running.channel.name == EVENTS)
                .map(|running| running.dir.as_path())
                .collect();
            let mut free: Vec<usize> = (0..self.queue.len())
                .filter(|&at| {
                    let job = &self.queue[at];
                    job.item.channel == EVENTS && !busy.contains(job.dir())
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
        let Some(row) = channel(EVENTS) else { return };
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
                    .is_some_and(|channels| channels.contains(EVENTS));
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

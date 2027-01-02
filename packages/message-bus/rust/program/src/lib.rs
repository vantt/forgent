//! The `fgos-message-bus` process: the link and the services joined. It reads the machine's projects, pins, usable
//! peers and configuration every two seconds, listens only on this machine's tailscale addresses and only while the
//! owner has confirmed another machine, takes items from the outboxes and hands arriving ones to the project's
//! release.
//!
//! Every path comes from [`Args`]: this library asks for no home directory and no state root of its own.

mod files;
mod tailscale;
mod wire;
mod world;

use fgos_fgosd::files::Machine;
use fgos_holder_lock::port::{acquire, Acquire, Handle, Mode, Resource, Wait};
use fgos_identity::bridge::Endpoint;
use fgos_machine_link::{LinkError, LinkKey};
use fgos_message_bus::decide::{Action, Bus, Carried, End, Frame, Project, PEER_QUEUE};
use fgos_message_bus::deliver::Deliverer;
use fgos_message_bus::item::{channel as bus_channel, channels, Reply};
use fgos_message_bus::outbox::Outbox;
use files::Files;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tailscale::Net;
use wire::Wire;

const WORLD_EVERY: Duration = Duration::from_secs(2);
const OUTBOX_EVERY: Duration = Duration::from_millis(200);
const TAILSCALE_EVERY: Duration = Duration::from_secs(30);
const TURN: Duration = Duration::from_millis(20);
/// Frames of peers handled in one turn. A peer that never stops sending must not keep the machine from being read
/// again, which is what cuts off a machine whose confirmation was withdrawn.
const FRAMES_PER_TURN: usize = 128;
/// A sender takes `message-bus-open` shared for an instant, so taking it is tried this long.
const LOCK_WAIT_MS: u64 = 500;
/// How often the kept port may be found taken before another is chosen; a link just closed may still hold it.
const PORT_TRIES: u32 = 3;
/// Another process holds the lock `message-bus`.
pub const EXIT_LOCK_HELD: u8 = 90;
/// The process could not start.
pub const EXIT_FAILED: u8 = 1;

/// Where one account's bus reads and writes.
pub struct Args {
    /// The account's own home: its project list, its locks and its global configuration are under it.
    pub home: PathBuf,
    /// Identity's state root; the files of the bus are under it too.
    pub state_root: PathBuf,
    /// Published in `endpoint.json` in place of what is listened on, to put a relay in the path.
    pub publish: Option<SocketAddr>,
}

pub(crate) enum Event {
    /// A peer's program has the bytes: which item or answer, or none for an empty frame.
    Confirmed(String, Option<Carried>),
    Answered(u64, Reply),
    Ended(u64, End),
    Network(Result<Net, String>),
    ParentGone,
}

/// Runs until standard input closes, which is how the parent that holds it says it is gone. Prints `ready` once,
/// when the lock is held and the machine has been read. Returns the exit code.
pub fn run(args: Args) -> u8 {
    let machine = Machine::of_home(&args.home);
    let locks = machine.lock_root();
    if let Err(error) = fgos_holder_lock::state_root::create_state_root(&locks) {
        eprintln!("fgos-message-bus: {}: {error}", locks.display());
        return EXIT_FAILED;
    }
    let _alone = match lock(&locks, "message-bus") {
        Ok(handle) => handle,
        Err(code) => return code,
    };
    let files = match Files::open(&args.home, &args.state_root) {
        Ok(files) => files,
        Err(error) => {
            eprintln!("fgos-message-bus: cannot use the state root: {error}");
            return EXIT_FAILED;
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("fgos-message-bus: {error}");
            return EXIT_FAILED;
        }
    };
    let _inside = runtime.enter();

    let (events, incoming) = channel();
    let network = tailscale::status(&machine);
    watch_network(events.clone(), machine.clone());
    watch_parent(events.clone());
    let mut process = Process {
        args,
        machine,
        locks,
        files,
        events,
        network,
        bus: Bus::new(),
        deliverer: Arc::default(),
        stops: HashMap::new(),
        key: None,
        wire: None,
        open: None,
        projects: Vec::new(),
        paired_with: Vec::new(),
        contact: BTreeMap::new(),
        port_taken: 0,
    };
    process.refresh();
    println!("ready");
    let _ = std::io::stdout().flush();
    process.serve(incoming);
    0
}

fn lock(locks: &std::path::Path, name: &str) -> Result<Handle, u8> {
    let resource = Resource::new(name, locks.join(format!("{name}.lock")));
    match acquire(&resource, Mode::Ex, Wait::Ms(LOCK_WAIT_MS), 0) {
        Acquire::Acquired(handle) => Ok(handle),
        Acquire::Held { .. } | Acquire::Timeout { .. } => Err(EXIT_LOCK_HELD),
        Acquire::Unavailable { detail, .. } => {
            eprintln!("fgos-message-bus: lock {name}: {detail}");
            Err(EXIT_FAILED)
        }
    }
}

fn watch_network(events: Sender<Event>, machine: Machine) {
    thread::spawn(move || loop {
        thread::sleep(TAILSCALE_EVERY);
        if events
            .send(Event::Network(tailscale::status(&machine)))
            .is_err()
        {
            break;
        }
    });
}

fn watch_parent(events: Sender<Event>) {
    thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        let mut buffer = [0u8; 64];
        while input.read(&mut buffer).is_ok_and(|read| read > 0) {}
        let _ = events.send(Event::ParentGone);
    });
}

/// The channels a peer's hello lists.
fn listed(hello: &[u8]) -> BTreeSet<String> {
    serde_json::from_slice::<Value>(hello)
        .ok()
        .and_then(|hello| serde_json::from_value(hello["channels"].clone()).ok())
        .unwrap_or_default()
}

/// When the peer opened the link its hello comes over. Every connection of one opened link says the same, and a
/// restarted peer opens its link anew; a hello that does not say is taken for one opening.
fn opened(hello: &[u8]) -> u64 {
    serde_json::from_slice::<Value>(hello)
        .ok()
        .and_then(|hello| hello["linkOpenedAtMs"].as_u64())
        .unwrap_or_default()
}

/// Which queue of a peer a frame waits in, and how many that queue holds.
fn lane(frame: &Frame) -> (&'static str, usize) {
    match frame {
        Frame::Item { item, .. } => bus_channel(&item.channel)
            .map_or(("", PEER_QUEUE), |row| (row.name.as_str(), row.peer_queue)),
        Frame::Answer { .. } => ("answer", PEER_QUEUE),
        Frame::Reply { .. } => ("reply", PEER_QUEUE),
        Frame::Cancel { .. } => ("cancel", PEER_QUEUE),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

struct Process {
    args: Args,
    machine: Machine,
    locks: PathBuf,
    files: Files,
    events: Sender<Event>,
    network: Result<Net, String>,
    bus: Bus,
    deliverer: Arc<Deliverer>,
    /// The flag that ends each delivery under way.
    stops: HashMap<u64, Arc<AtomicBool>>,
    /// Made when the link is first needed.
    key: Option<LinkKey>,
    wire: Option<Wire>,
    /// Held while items are accepted.
    open: Option<Handle>,
    projects: Vec<Project>,
    paired_with: Vec<String>,
    /// When each peer last confirmed or sent something, in milliseconds.
    contact: BTreeMap<String, u64>,
    port_taken: u32,
}

impl Process {
    fn serve(&mut self, incoming: Receiver<Event>) {
        let mut refreshed = Instant::now();
        let mut looked = Instant::now();
        loop {
            match incoming.recv_timeout(TURN) {
                Ok(Event::ParentGone) => break,
                Ok(event) => self.handle(event),
                Err(_) => {}
            }
            while let Ok(event) = incoming.try_recv() {
                if matches!(event, Event::ParentGone) {
                    return;
                }
                self.handle(event);
            }
            if refreshed.elapsed() >= WORLD_EVERY {
                refreshed = Instant::now();
                self.refresh();
            }
            self.receive();
            self.links();
            if self.open.is_some() && looked.elapsed() >= OUTBOX_EVERY {
                looked = Instant::now();
                self.take_outboxes();
            }
            let actions = self.bus.tick(now_ms());
            self.perform(actions);
        }
    }

    fn handle(&mut self, event: Event) {
        let actions = match event {
            Event::Confirmed(machine, carried) => {
                if let Some(carried) = carried {
                    self.bus.confirmed(&machine, &carried);
                }
                self.contact.insert(machine, now_ms());
                Vec::new()
            }
            Event::Answered(run, answer) => self.bus.answered(run, answer, now_ms()),
            Event::Ended(run, end) => {
                self.stops.remove(&run);
                self.bus.ended(run, end, now_ms())
            }
            Event::Network(network) => {
                self.network = network;
                Vec::new()
            }
            Event::ParentGone => Vec::new(),
        };
        self.perform(actions);
    }

    fn receive(&mut self) {
        for _ in 0..FRAMES_PER_TURN {
            let Some(received) = self.wire.as_mut().and_then(|w| w.inbox.try_recv().ok()) else {
                return;
            };
            self.contact.insert(received.machine.clone(), now_ms());
            // An empty frame only asks whether this program is there.
            if let Ok(frame) = serde_json::from_slice::<Frame>(&received.bytes) {
                let actions = self.bus.receive(&received.machine, frame, now_ms());
                self.perform(actions);
            }
        }
    }

    /// Tells the services which links are up and what each peer's hello lists.
    fn links(&mut self) {
        let states = self.wire.as_ref().map(Wire::states).unwrap_or_default();
        for machine in self.paired_with.clone() {
            let hello = states.get(&machine).and_then(|s| s.hello.as_deref());
            if let Some(hello) = hello {
                let actions = self.bus.hello(&machine, listed(hello), now_ms());
                self.perform(actions);
            }
            let actions = self.bus.link(&machine, hello.map(opened), now_ms());
            self.perform(actions);
        }
    }

    fn take_outboxes(&mut self) {
        for dir in self
            .projects
            .iter()
            .map(|p| p.dir.clone())
            .collect::<Vec<_>>()
        {
            let outbox = Outbox::of_checkout(&dir);
            for entry in outbox.list() {
                if let Some(item) = outbox.take(&entry) {
                    let actions = self.bus.offer(&dir, item, now_ms());
                    self.perform(actions);
                }
            }
        }
    }

    fn perform(&mut self, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::Send { machine, frame } => {
                    if let (Some(wire), Ok(bytes)) = (&mut self.wire, serde_json::to_vec(&frame)) {
                        let (lane, cap) = lane(&frame);
                        wire.send(&machine, lane, cap, bytes, Some(frame.carried()));
                    }
                }
                Action::Start(run) => {
                    let (deliverer, events) = (self.deliverer.clone(), self.events.clone());
                    let stop = Arc::new(AtomicBool::new(false));
                    self.stops.insert(run.id, stop.clone());
                    thread::spawn(move || {
                        let end = deliverer.deliver(&run, &stop, |answer| {
                            let _ = events.send(Event::Answered(run.id, answer));
                        });
                        let _ = events.send(Event::Ended(run.id, end));
                    });
                }
                Action::Stop(run) => {
                    if let Some(stop) = self.stops.get(&run) {
                        stop.store(true, Ordering::Relaxed);
                    }
                }
            }
        }
    }

    /// Reads the machine again and opens, changes or closes the link to match.
    fn refresh(&mut self) {
        let (state, reason) = self.apply();
        let states = self.wire.as_ref().map(Wire::states).unwrap_or_default();
        let peers: BTreeMap<&String, _> = self
            .paired_with
            .iter()
            .map(|machine| {
                let link = states.get(machine);
                let peer = json!({
                    "up": link.is_some_and(|l| l.hello.is_some()),
                    "lastContactMs": self.contact.get(machine),
                    "lastError": link.and_then(|l| l.last_error.as_deref()),
                    // What the peer's bus understands; a sender of a channel it lacks takes its usual way.
                    "channels": link.and_then(|l| l.hello.as_deref()).map(listed),
                });
                (machine, peer)
            })
            .collect();
        self.files.status(&json!({
            "v": 1,
            "atMs": now_ms(),
            "version": env!("CARGO_PKG_VERSION"),
            "state": state,
            "reason": reason,
            "listening": self.wire.as_ref().map(|w| &w.listening),
            "peers": peers,
            "events": self.bus.counts(),
        }));
    }

    /// The state of the bus after this turn, and why it is not accepting.
    fn apply(&mut self) -> (&'static str, Option<String>) {
        self.projects = world::projects(&self.machine);
        match world::enabled(&self.args.home) {
            Ok(true) => {}
            Ok(false) => return self.close("disabled", None),
            Err(why) => return self.close("disabled", Some(why)),
        }
        match world::paired(&self.args.state_root) {
            Ok(true) => {}
            Ok(false) => return self.close("unpaired", None),
            Err(why) => return self.close("unpaired", Some(why)),
        }
        let net = match &self.network {
            Ok(net) => net.clone(),
            Err(why) => {
                let why = why.clone();
                return self.close("no-network", Some(why));
            }
        };
        if self.wire.as_ref().is_some_and(|wire| wire.own != net.own) {
            self.wire = None;
        }
        if self.wire.is_none() {
            match self.open_link(&net) {
                Ok(wire) => self.wire = Some(wire),
                Err(why) => return self.close("closed", Some(why)),
            }
        }
        let (services, links, failed) = match world::peers(&self.args.state_root, &net) {
            Ok((services, links)) => (services, links, None),
            Err(why) => (Vec::new(), BTreeMap::new(), Some(why)),
        };
        self.paired_with = links.keys().cloned().collect();
        let accepting = !services.is_empty();
        if let Some(wire) = &mut self.wire {
            wire.set_peers(links);
        }
        self.bus.set_world(self.projects.clone(), services);
        if let Some(why) = self.write_endpoint(&net).err() {
            return ("listening", Some(why));
        }
        if !accepting {
            self.open = None;
            return ("listening", failed);
        }
        if self.open.is_none() {
            self.open = lock(&self.locks, "message-bus-open").ok();
        }
        match self.open {
            Some(_) => ("accepting", None),
            None => ("listening", Some("cannot take message-bus-open".to_owned())),
        }
    }

    fn close(
        &mut self,
        state: &'static str,
        why: Option<String>,
    ) -> (&'static str, Option<String>) {
        self.open = None;
        self.wire = None;
        self.paired_with.clear();
        self.bus.set_world(self.projects.clone(), Vec::new());
        (state, why)
    }

    fn open_link(&mut self, net: &Net) -> Result<Wire, String> {
        let key = match &self.key {
            Some(key) => key.clone(),
            None => self.key.insert(self.files.key()?).clone(),
        };
        let port = match self.files.port() {
            Some(port) => port,
            None => {
                let address = net.own.first().ok_or("no address")?;
                wire::free_port(*address).map_err(|e| format!("{address}: {e}"))?
            }
        };
        let hello = json!({
            "v": 1,
            "version": env!("CARGO_PKG_VERSION"),
            "linkOpenedAtMs": now_ms(),
            "channels": channels().iter().map(|c| &c.name).collect::<Vec<_>>(),
        });
        let opened = Wire::open(
            &key,
            &net.own,
            port,
            hello.to_string().as_bytes(),
            self.events.clone(),
        );
        match opened {
            Ok(wire) => {
                self.port_taken = 0;
                self.files.keep_port(port);
                Ok(wire)
            }
            Err(error) => {
                if matches!(&error, LinkError::Listen(_, e) if e.kind() == std::io::ErrorKind::AddrInUse)
                {
                    self.port_taken += 1;
                    if self.port_taken >= PORT_TRIES {
                        self.port_taken = 0;
                        self.files.forget_port();
                    }
                }
                Err(error.to_string())
            }
        }
    }

    /// What the host signs and publishes for the other machines.
    fn write_endpoint(&self, net: &Net) -> Result<(), String> {
        let (Some(key), Some(wire)) = (&self.key, &self.wire) else {
            return Ok(());
        };
        let (addresses, port) = match self.args.publish {
            Some(at) => (vec![at.ip()], at.port()),
            None => (
                net.own
                    .iter()
                    .copied()
                    .filter(|ip| wire.listening.iter().any(|at| at.ip() == *ip))
                    .collect(),
                wire.listening.first().map_or(0, SocketAddr::port),
            ),
        };
        self.files
            .publish(&Endpoint {
                bridge_key: key.public().to_string(),
                addresses,
                port,
            })
            .map_err(|e| format!("cannot write endpoint.json: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_machine_link::Received;
    use fgos_process::test_support::Scratch;

    #[test]
    fn one_turn_takes_a_bounded_number_of_frames_and_leaves_the_rest() {
        let root = Scratch::new("mbus-turn-");
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let _inside = runtime.enter();
        let (events, _incoming) = channel();
        let key = LinkKey::from_pkcs8(&LinkKey::generate().unwrap()).unwrap();
        let loopback = "127.0.0.1".parse().unwrap();
        let port = wire::free_port(loopback).unwrap();
        let mut wire = Wire::open(&key, &[loopback].into(), port, b"{}", events.clone()).unwrap();
        let waiting = FRAMES_PER_TURN + 3;
        let (peer, inbox) = tokio::sync::mpsc::channel(waiting);
        for _ in 0..waiting {
            peer.try_send(Received {
                machine: "machine-b".to_owned(),
                bytes: Vec::new(),
            })
            .unwrap();
        }
        wire.inbox = inbox;
        let mut process = Process {
            machine: Machine::of_home(&root),
            locks: root.join("locks"),
            files: Files::open(&root, &root).unwrap(),
            args: Args {
                home: root.to_path_buf(),
                state_root: root.to_path_buf(),
                publish: None,
            },
            events,
            network: Err(String::new()),
            bus: Bus::new(),
            deliverer: Arc::default(),
            stops: HashMap::new(),
            key: None,
            wire: Some(wire),
            open: None,
            projects: Vec::new(),
            paired_with: Vec::new(),
            contact: BTreeMap::new(),
            port_taken: 0,
        };
        process.receive();
        assert_eq!(process.wire.unwrap().inbox.len(), 3);
    }
}

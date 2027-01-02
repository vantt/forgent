//! Exchange over the link. The test adapter is the bus's own outbox of each scratch clone: what a clone writes there
//! is carried by hand, and lost, repeated or reordered on the way.
#![cfg(unix)]
mod common;

use common::*;
use fgos_holder_lock::port::{acquire, Acquire, Handle, Mode, Resource, Wait};
use fgos_message_bus::{
    item::{channel, Item},
    outbox::Outbox,
};
use fgos_store_core::{
    envelope::Envelope,
    floor::{next_step, step_of},
    ledger::LedgerId,
    ports::ledger::{EventInput, Ledger},
    ports::peers::Message,
    sync::closing::WRITER_CLOSED,
};
use fgos_store_model::component::Component;
use fgos_store_open::{open_for_writing, Arrived, Layout, OpenStore};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn layout(dir: &Path) -> Layout {
    let common = git(dir, &["rev-parse", "--git-common-dir"]);
    Layout::new(&dir.join(common)).unwrap()
}

struct Checkout {
    dir: PathBuf,
    machine: &'static str,
}

/// Clones of one project and the links between them.
struct Net {
    world: World,
    bus: PathBuf,
    _accepting: Handle,
    clones: Vec<Checkout>,
    links: Vec<(usize, usize)>,
    carried: Cell<usize>,
    /// The last closing statement that was carried.
    statement: RefCell<Option<Envelope>>,
}

#[derive(PartialEq)]
enum Way {
    Once,
    Lost,
    Twice,
    Late,
}

/// What happens to the `n`th item carried.
type Fate = fn(usize) -> Way;

fn sound(_: usize) -> Way {
    Way::Once
}

fn rough(n: usize) -> Way {
    match n % 7 {
        1 => Way::Lost,
        3 => Way::Twice,
        5 => Way::Late,
        _ => Way::Once,
    }
}

impl Net {
    fn new(names: &[&'static str], links: &[(usize, usize)]) -> Self {
        let world = World::new();
        let bus = world.root.join("message-bus-open.lock");
        let resource = Resource::new("message-bus-open", &bus);
        let Acquire::Acquired(accepting) = acquire(&resource, Mode::Ex, Wait::Try, 0) else {
            panic!("the lock is free")
        };
        let clones = names
            .iter()
            .map(|name| Checkout {
                dir: world.clone(name, name),
                machine: name,
            })
            .collect();
        Self {
            world,
            bus,
            _accepting: accepting,
            clones,
            links: links.to_vec(),
            carried: Cell::new(0),
            statement: RefCell::default(),
        }
    }

    fn open(&self, at: usize) -> OpenStore {
        let dir = &self.clones[at].dir;
        let mut given = setup(dir);
        given.link = Some(self.bus.clone());
        given.declarations.add_document(MODEL_DECLARATION).unwrap();
        given
            .rules
            .push(Box::new(Component::new(model_ledger(), None)));
        open_for_writing(dir, given, writer()).unwrap().unwrap()
    }

    fn write(&self, at: usize, key: &str) {
        append(&mut self.open(at), key);
    }

    fn linked(&self, a: usize, b: usize) -> bool {
        self.links.contains(&(a, b)) || self.links.contains(&(b, a))
    }

    /// Takes everything out of the outbox of `from`, as its bus would.
    fn taken(&self, from: usize) -> Vec<Item> {
        let outbox = Outbox::of_checkout(&self.clones[from].dir);
        outbox
            .list()
            .iter()
            .filter_map(|e| outbox.take(e))
            .collect()
    }

    /// Carries items until none is left.
    fn carry(&self, fate: Fate) {
        loop {
            let mut moved = false;
            for from in 0..self.clones.len() {
                let mut late = Vec::new();
                for item in self.taken(from) {
                    moved = true;
                    assert!(
                        item.body.to_string().len() <= channel("store-sync").unwrap().max_bytes,
                        "over the item limit"
                    );
                    let n = self.carried.replace(self.carried.get() + 1);
                    match fate(n) {
                        Way::Lost => (),
                        Way::Late => late.push(item),
                        Way::Once => self.hand_over(from, &item),
                        Way::Twice => {
                            self.hand_over(from, &item);
                            self.hand_over(from, &item);
                        }
                    }
                }
                for item in late.iter().rev() {
                    self.hand_over(from, item);
                }
            }
            if !moved {
                return;
            }
        }
    }

    fn hand_over(&self, from: usize, item: &Item) {
        if let Ok(Message::Events { events }) = serde_json::from_value(item.body["message"].clone())
        {
            let closing = events.into_iter().find(|e| e.event_type == WRITER_CLOSED);
            if let Some(closing) = closing {
                self.statement.replace(Some(closing));
            }
        }
        for to in 0..self.clones.len() {
            let wanted = item
                .to
                .as_deref()
                .is_none_or(|machine| machine == self.clones[to].machine);
            if to != from && wanted && self.linked(from, to) {
                self.arrive(
                    to,
                    self.clones[from].machine,
                    item.clone.clone(),
                    &item.body,
                );
            }
        }
    }

    fn arrive(&self, at: usize, from: &str, clone: Option<String>, body: &serde_json::Value) {
        let arrived = Arrived {
            from: from.to_owned(),
            clone,
            body: body.clone(),
        };
        self.open(at).deliver(&[arrived], now()).unwrap();
    }

    /// The bus's word to every clone that each of its links is up.
    fn pulse(&self, fate: Fate) {
        let body = serde_json::json!({"kind": "link", "up": true});
        for at in 0..self.clones.len() {
            for peer in 0..self.clones.len() {
                if at != peer && self.linked(at, peer) {
                    self.arrive(at, self.clones[peer].machine, None, &body);
                    self.carry(fate);
                }
            }
        }
    }

    fn keys(&self, at: usize) -> BTreeSet<String> {
        keys(&mut self.open(at)).into_iter().collect()
    }

    /// Every clone holds `count` events, the same ones, in one order, and its kept state is that of a fold from zero.
    fn same(&self, count: usize) {
        let first = keys(&mut self.open(0));
        assert_eq!(first.len(), count, "{first:?}");
        for at in 0..self.clones.len() {
            let mut store = self.open(at);
            assert_eq!(keys(&mut store), first, "clone {at}");
            for fold in [ITEMS, LOG] {
                assert_eq!(rows(&mut store, fold), from_zero(&mut store, fold), "{at}");
            }
        }
    }
}

#[test]
fn two_stores_converge_after_lost_repeated_and_reordered_items() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    for n in 0..30 {
        net.write(n % 2, &format!("k{n}"));
        if n % 5 == 0 {
            net.carry(rough);
        }
    }
    for _ in 0..4 {
        net.pulse(rough);
    }
    net.pulse(sound);
    net.same(30);
}

#[test]
fn a_write_reaches_a_linked_clone_at_once_and_its_delay_is_measured_on_the_sender() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    net.write(0, "one");
    net.carry(sound);
    assert!(net.keys(1).contains("one"));
    let peers = net.open(0).peers(now()).unwrap();
    assert_eq!(peers.len(), 1);
    assert_eq!(peers[0].machine, "machine-b");
    assert!(peers[0].reachable);
    assert_eq!(peers[0].delays_ms.len(), 1, "one write, one confirmation");
    assert!(
        !net.open(0).peers(now() + 200_000).unwrap()[0].reachable,
        "an old exchange is not reachable"
    );
}

#[test]
fn a_link_that_is_up_makes_no_clone_reachable_until_numbers_are_exchanged() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    net.write(0, "one");
    net.carry(|_| Way::Lost);
    assert!(net.open(0).peers(now()).unwrap().is_empty());
}

#[test]
fn a_clone_hands_on_what_it_holds_to_one_the_writer_cannot_reach() {
    let net = Net::new(&["machine-a", "machine-b", "machine-c"], &[(0, 1), (1, 2)]);
    net.write(0, "from-a");
    net.carry(sound);
    net.pulse(sound);
    net.pulse(sound);
    net.same(1);
}

#[test]
fn an_event_above_the_item_limit_arrives_whole_even_when_pieces_are_lost() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    let long = "x".repeat(200_000);
    net.write(0, &long);
    net.carry(rough);
    for _ in 0..3 {
        net.pulse(rough);
    }
    net.pulse(sound);
    assert_eq!(net.keys(1).iter().next().map(String::len), Some(200_000));
}

#[test]
fn slow_far_side_delays_no_write_and_loses_nothing() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    // Nothing is carried while a writes, and the outbox keeps its cap.
    for n in 0..300 {
        net.write(0, &format!("k{n}"));
    }
    let outbox = Outbox::of_checkout(&net.clones[0].dir);
    assert!(outbox.list().len() <= channel("store-sync").unwrap().outbox_cap);
    net.carry(|_| Way::Lost);
    assert!(net.keys(1).is_empty());
    net.pulse(sound);
    net.same(300);
}

#[test]
fn a_clone_the_way_back_holds_stores_nothing_it_is_sent() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    net.write(1, "of-b");
    net.carry(sound);
    fs::write(layout(&net.clones[1].dir).root.join("hold.json"), "{}\n").unwrap();
    net.write(0, "of-a");
    net.carry(sound);
    net.pulse(sound);
    assert_eq!(net.keys(1), ["of-b".to_owned()].into());
    let peers = net.open(0).peers(now()).unwrap();
    assert!(peers.iter().all(|peer| !peer.reachable), "{peers:?}");
}

#[test]
fn without_a_bus_accepting_items_nothing_is_written_to_the_outbox() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut given = setup(&dir);
    given.link = Some(world.root.join("nobody-holds-this.lock"));
    let mut store = open_for_writing(&dir, given, writer()).unwrap().unwrap();
    append(&mut store, "one");
    assert!(Outbox::of_checkout(&dir).list().is_empty());
}

fn copy_dir(from: &Path, to: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::remove_dir_all(to);
    fs::create_dir_all(to).unwrap();
    fs::set_permissions(to, fs::metadata(from).unwrap().permissions()).unwrap();
    fs::set_permissions(to, fs::Permissions::from_mode(0o700)).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn a_disk_restored_from_an_older_copy_loses_no_event_and_repeats_no_number() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    let store = layout(&net.clones[0].dir).root;
    let kept = net.world.root.join("older");
    net.write(0, "one");
    net.carry(sound);
    let first_id = net.open(0).clone_id().unwrap();
    copy_dir(&store, &kept);
    net.write(0, "two");
    net.write(0, "three");
    net.carry(sound);
    copy_dir(&kept, &store);
    // Number 2 is given out again, to another event.
    net.write(0, "again");
    net.carry(sound);
    for _ in 0..4 {
        net.pulse(sound);
    }
    net.same(4);
    assert_ne!(
        net.open(0).clone_id().unwrap(),
        first_id,
        "the id is closed"
    );
    // The record follows, so the next program writes.
    net.write(0, "after");
    net.pulse(sound);
    net.same(5);
}

#[test]
fn a_consumer_is_given_each_event_once_in_whatever_order_they_arrive() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    for key in ["one", "two", "three"] {
        net.write(0, key);
    }
    let events = net
        .open(0)
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events;
    net.carry(|_| Way::Lost);
    let ledger = LedgerId::parse(LEDGER).unwrap();
    let new = |store: &OpenStore| {
        store
            .untaken("reader", &ledger)
            .unwrap()
            .iter()
            .map(|e| e.payload["key"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let mut store = net.open(1);
    store.receive(&events[2..]).unwrap();
    assert_eq!(new(&store), ["three"], "nothing waits for the gap");
    let third = store.untaken("reader", &ledger).unwrap();
    store.take("reader", &ledger, &third).unwrap();
    store.receive(&events[..2]).unwrap();
    assert_eq!(new(&store), ["one", "two"]);
    let rest = store.untaken("reader", &ledger).unwrap();
    store.take("reader", &ledger, &rest).unwrap();
    assert!(new(&store).is_empty());
}

/// Appends to the ledger `ledger`, and the keys it then holds.
fn append_in(store: &mut OpenStore, ledger: &str, key: &str) {
    store.ledger(ledger).unwrap().append(&[input(key)]).unwrap();
}

fn keys_in(store: &mut OpenStore, ledger: &str) -> BTreeSet<String> {
    store
        .ledger(ledger)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events
        .iter()
        .map(|e| e.payload["key"].as_str().unwrap().to_owned())
        .collect()
}

fn set(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

#[test]
fn a_disk_restored_twice_loses_no_event_a_clone_holds_in_any_ledger() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    let store = layout(&net.clones[0].dir).root;
    let kept = net.world.root.join("older");
    let both = |key: &str| {
        let mut store = net.open(0);
        append_in(&mut store, LEDGER, key);
        append_in(&mut store, "project", key);
    };
    both("one");
    net.carry(sound);
    copy_dir(&store, &kept);
    both("two");
    net.carry(sound);
    // The same numbers are given out twice more; what the second time wrote stays on this disk until the pulses.
    copy_dir(&kept, &store);
    both("three");
    net.carry(sound);
    copy_dir(&kept, &store);
    both("four");
    net.carry(sound);
    for _ in 0..6 {
        net.pulse(sound);
    }
    let all = set(&["one", "two", "three", "four"]);
    for at in 0..2 {
        let mut store = net.open(at);
        assert_eq!(keys_in(&mut store, LEDGER), all, "clone {at}");
        assert_eq!(keys_in(&mut store, "project"), all, "clone {at}");
    }
}

#[test]
fn an_event_that_fails_validation_stops_nothing_else_of_its_delivery() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    let mut writer = net.open(0);
    append_in(&mut writer, LEDGER, "good");
    append_in(&mut writer, LEDGER, "bad");
    append_in(&mut writer, "project", "other");
    drop(writer);
    let mut arrived: Vec<Arrived> = net
        .taken(0)
        .into_iter()
        .map(|item| Arrived {
            from: "machine-a".to_owned(),
            clone: item.clone,
            body: item.body,
        })
        .collect();
    let bad = &mut arrived[1].body["message"]["events"][0]["payload"]["key"];
    assert_eq!(*bad, "bad");
    *bad = "changed after it was hashed".into();
    let mut unknown = arrived[0].clone();
    unknown.body["ledger"] = "no such ledger".into();
    arrived.insert(0, unknown);
    let mut receiver = net.open(1);
    let refused = receiver.deliver(&arrived, now()).unwrap();
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert_eq!(keys_in(&mut receiver, LEDGER), set(&["good"]));
    assert_eq!(keys_in(&mut receiver, "project"), set(&["other"]));
}

#[test]
fn a_clone_held_back_in_one_ledger_says_what_it_waits_for_and_writes_the_others() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    net.write(0, "one");
    net.carry(sound);
    let store = layout(&net.clones[0].dir).root;
    let kept = net.world.root.join("older");
    copy_dir(&store, &kept);
    net.write(0, "two");
    net.write(0, "three");
    net.carry(|_| Way::Lost);
    // Only the last number comes back to a disk that went back, so its own line has a gap.
    let third = net
        .open(0)
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events
        .pop()
        .unwrap();
    copy_dir(&kept, &store);
    let mut restored = net.open(0);
    restored.receive(&[third]).unwrap();
    if let Err(refused) = restored.ledger(LEDGER).unwrap().append(&[input("four")]) {
        assert!(refused.detail.contains("number 2"), "{refused}");
    }
    append_in(&mut restored, "project", "four");
}

#[test]
fn a_new_event_is_handed_on_to_a_clone_the_writer_is_not_linked_to() {
    let net = Net::new(&["machine-a", "machine-b", "machine-c"], &[(0, 1), (1, 2)]);
    net.pulse(sound);
    net.pulse(sound);
    net.write(0, "from-a");
    net.carry(sound);
    assert_eq!(net.keys(2), set(&["from-a"]));
}

#[test]
fn a_clone_is_apart_while_one_it_knows_of_is_not_reachable_over_the_link() {
    let net = Net::new(&["machine-a", "machine-b", "machine-c"], &[(0, 1)]);
    assert!(!net.open(0).apart().unwrap(), "no other clone is known");
    net.write(0, "of-a");
    net.write(1, "of-b");
    net.carry(sound);
    net.pulse(sound);
    assert!(!net.open(0).apart().unwrap(), "the one known is linked");

    net.write(2, "of-c");
    push(&net.open(2));
    let mut store = net.open(0);
    store.pull().unwrap();
    assert!(store.apart().unwrap(), "c is on the origin and never heard");
    let of_c = store.clone_id().unwrap().unwrap();
    let clones = net.open(0).clones().unwrap();
    let c = clones
        .iter()
        .find(|c| !c.reachable)
        .expect("one clone is not reachable");
    assert_ne!(c.clone.as_deref(), Some(of_c.as_str()));
    assert_eq!(c.last_linked_ms, None);
    assert!(c.last_wrote.is_some());
}

#[test]
fn a_linked_clone_silent_for_two_minutes_leaves_this_one_apart() {
    let net = Net::new(&["machine-a", "machine-b"], &[(0, 1)]);
    net.write(1, "of-b");
    let item = net.taken(1).remove(0);
    let arrived = Arrived {
        from: "machine-b".to_owned(),
        clone: item.clone,
        body: serde_json::json!({"kind": "numbers", "ledgers": {}}),
    };
    net.open(0).deliver(&[arrived], now() - 200_000).unwrap();
    assert!(net.open(0).apart().unwrap());
}

// The counterexamples of the model (`fgos-store-model`, `tests/scenarios.rs`) replayed on real stores: A, B and C
// are clones 0, 1 and 2. Those that need a floor or the model's component are below, after these.
const A: usize = 0;
const B: usize = 1;
const C: usize = 2;
const NAMES: [&str; 3] = ["machine-a", "machine-b", "machine-c"];
const ALL: [(usize, usize); 3] = [(A, B), (B, C), (A, C)];

impl Net {
    /// Settles the clones of `links` with each other; no other link is up.
    fn settle(&mut self, links: &[(usize, usize)]) {
        self.links = links.to_vec();
        for _ in 0..4 {
            self.pulse(sound);
        }
    }

    /// Writes while every link is down: what was to be carried is lost.
    fn alone(&mut self, at: usize, keys: &[&str]) {
        self.links.clear();
        for key in keys {
            self.write(at, key);
            self.carry(|_| Way::Lost);
        }
    }

    fn save(&self, at: usize) -> PathBuf {
        let kept = self.world.root.join(format!("older-{at}"));
        copy_dir(&layout(&self.clones[at].dir).root, &kept);
        kept
    }

    fn restore(&self, at: usize, kept: &Path) {
        copy_dir(kept, &layout(&self.clones[at].dir).root);
    }

    /// Hands `to` the newest event `from` holds, and nothing else.
    fn last_only(&self, from: usize, to: usize) {
        let last = self
            .open(from)
            .ledger(LEDGER)
            .unwrap()
            .read(&Default::default())
            .unwrap()
            .events
            .pop()
            .unwrap();
        self.open(to).receive(&[last]).unwrap();
        self.carry(|_| Way::Lost);
    }

    /// Every clone holds exactly `keys`, in one order.
    fn all_hold(&self, keys: &[&str]) {
        self.same(keys.len());
        assert_eq!(self.keys(A), set(keys));
    }
}

#[test]
fn model_work_built_on_a_withdrawn_part_is_let_go() {
    let mut net = Net::new(&NAMES, &ALL);
    net.alone(A, &["1"]);
    let kept = net.save(A);
    net.alone(A, &["2"]);
    net.settle(&[(A, C)]);
    net.restore(A, &kept);
    net.alone(A, &["3", "4"]);
    net.settle(&[(A, B)]);
    net.alone(B, &["5"]);
    net.settle(&ALL);
    net.all_hold(&["1", "2", "3", "4", "5"]);
}

#[test]
fn model_a_third_clone_handing_a_writers_own_events_back_closes_nothing() {
    let mut net = Net::new(&NAMES, &ALL);
    net.alone(A, &["1"]);
    let id = net.open(A).clone_id().unwrap();
    net.settle(&[(A, B), (B, C)]);
    let relayed = net
        .open(B)
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events;
    net.open(A).receive(&relayed).unwrap();
    assert_eq!(net.open(A).clone_id().unwrap(), id);
    net.all_hold(&["1"]);
}

#[test]
fn model_a_stopped_clone_that_holds_more_of_a_closed_line_loses_nothing() {
    let mut net = Net::new(&NAMES, &ALL);
    net.alone(A, &["1"]);
    let kept = net.save(A);
    net.alone(A, &["2"]);
    net.settle(&ALL);
    net.alone(A, &["3"]);
    net.settle(&[(A, C)]);
    net.restore(A, &kept);
    net.settle(&[(A, B)]);
    net.settle(&ALL);
    net.all_hold(&["1", "2", "3"]);
}

#[test]
fn model_a_closed_id_takes_a_further_closing() {
    let mut net = Net::new(&NAMES, &ALL);
    net.alone(A, &["1"]);
    let kept = net.save(A);
    net.alone(A, &["2"]);
    net.settle(&[(A, B)]);
    net.restore(A, &kept);
    net.alone(A, &["3"]);
    net.settle(&[(A, C)]);
    net.restore(A, &kept);
    net.settle(&[(A, B)]);
    net.settle(&ALL);
    net.all_hold(&["1", "2", "3"]);
}

#[test]
fn model_copies_that_parted_below_the_last_event_are_found() {
    let mut net = Net::new(&NAMES, &ALL);
    net.alone(A, &["1"]);
    let kept = net.save(A);
    net.alone(A, &["2"]);
    net.settle(&[(A, B)]);
    net.restore(A, &kept);
    net.alone(A, &["3", "4"]);
    net.last_only(A, B);
    net.settle(&ALL);
    net.all_hold(&["1", "2", "3", "4"]);
}

#[test]
fn model_an_event_above_a_gap_reaches_its_restored_writer() {
    let mut net = Net::new(&NAMES, &ALL);
    net.alone(A, &["1"]);
    let kept = net.save(A);
    net.alone(A, &["2", "3"]);
    net.last_only(A, B);
    net.restore(A, &kept);
    net.settle(&ALL);
    // The second event is on no disk any more; the third is.
    net.all_hold(&["1", "3"]);
}

// The counterexamples that need a floor or a merging component. The floor is placed by retention on the real store.
// `n2` is owned by `catch_up.rs`. `n5` (a pruned ledger put on a durable place again) has no replay: the store does
// not do that yet.
const MODEL: &str = "project:model";
const MODEL_DECLARATION: &str = r#"{"v":1,"types":[
  {"type":"model.raise","domain":"model","schemaVersion":1,"sealOnWrite":false},
  {"type":"model.done","domain":"model","schemaVersion":1,"sealOnWrite":false},
  {"type":"model.start","domain":"model","schemaVersion":1,"sealOnWrite":false},
  {"type":"model.back","domain":"model","schemaVersion":1,"sealOnWrite":false},
  {"type":"model.set","domain":"model","schemaVersion":1,"sealOnWrite":false}],
 "ledgers":[{"ledger":"project:model","durable":"none","state":"mergeable","keep":3,
  "folds":[{"name":"entries","ruleVersion":1}]}]}"#;
/// 2027-01-15, a clock of the test's own.
const START_SEC: u64 = 1_800_000_000;
const DAY_SEC: u64 = 24 * 60 * 60;

fn model_ledger() -> LedgerId {
    LedgerId::parse(MODEL).unwrap()
}

/// What the kept state of the model ledger says.
struct Seen(Vec<(String, serde_json::Value)>);

impl Seen {
    fn entries(&self) -> Vec<&str> {
        self.0
            .iter()
            .filter_map(|(key, _)| key.strip_prefix("entry/"))
            .collect()
    }

    /// Starts not given back.
    fn rounds(&self) -> usize {
        let given = |start: &str| self.0.iter().any(|(k, _)| *k == format!("back/{start}"));
        self.0
            .iter()
            .filter_map(|(key, _)| key.strip_prefix("start/"))
            .filter(|start| !given(start))
            .count()
    }

    fn latest(&self) -> u64 {
        let (_, row) = self.0.iter().find(|(key, _)| key == "value").unwrap();
        row["value"].as_u64().unwrap()
    }
}

impl Net {
    fn seen(&self, at: usize) -> Seen {
        let state = self
            .open(at)
            .ledger(MODEL)
            .unwrap()
            .state("entries")
            .unwrap();
        let mut rows: Vec<_> = state.rows.into_iter().map(|r| (r.key, r.value)).collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        Seen(rows)
    }

    /// Writes to the model ledger at `day`, on a machine whose clock runs `ahead_ms` fast; nothing is carried.
    fn model(
        &mut self,
        at: usize,
        kind: &str,
        mut payload: serde_json::Value,
        day: u64,
        ahead_ms: u64,
    ) {
        let mut store = self.open(at);
        let highest = store
            .ledger(MODEL)
            .unwrap()
            .read(&Default::default())
            .unwrap()
            .events
            .iter()
            .map(step_of)
            .max()
            .unwrap_or(0);
        let now_sec =
            START_SEC + day * DAY_SEC + self.carried.replace(self.carried.get() + 1) as u64;
        payload["step"] = next_step(now_sec * 1000 + ahead_ms, highest).into();
        store
            .ledger(MODEL)
            .unwrap()
            .append(&[EventInput {
                event_type: format!("model.{kind}"),
                schema_version: 1,
                payload,
                ts: fgos_identity::text::iso_utc(now_sec, 0),
            }])
            .unwrap();
        drop(store);
        self.taken(at);
    }

    fn raise(&mut self, at: usize, entry: &str, day: u64) {
        self.model(at, "raise", serde_json::json!({ "entry": entry }), day, 0);
    }

    fn start(&mut self, at: usize, day: u64) {
        self.model(at, "start", serde_json::json!({}), day, 0);
    }

    /// Gives back a start the clone holds that was not given back.
    fn give_back(&mut self, at: usize, day: u64) {
        let seen = self.seen(at);
        let start = seen
            .0
            .iter()
            .filter_map(|(key, _)| key.strip_prefix("start/"))
            .find(|start| !seen.0.iter().any(|(k, _)| *k == format!("back/{start}")))
            .unwrap()
            .to_owned();
        self.model(at, "back", serde_json::json!({ "start": start }), day, 0);
    }

    /// Retention at day 10: what is older than day 7 goes under a floor.
    fn prune(&self, at: usize) {
        let held = |store: &mut OpenStore| {
            let ledger = store.ledger(MODEL).unwrap().read(&Default::default());
            ledger.unwrap().events.len()
        };
        let mut store = self.open(at);
        let before = held(&mut store);
        store.retain_at(START_SEC + 10 * DAY_SEC).unwrap();
        assert!(
            held(&mut store) < before,
            "nothing went under a floor at clone {at}"
        );
    }

    fn all_see(&self, check: impl Fn(&Seen)) {
        for at in 0..self.clones.len() {
            check(&self.seen(at));
        }
    }
}

#[test]
fn model_an_event_written_before_a_floor_arrives_after_it() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.raise(B, "2", 0);
    net.raise(A, "1", 0);
    net.prune(A);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.entries(), ["1", "2"]));
}

/// C has written nothing and has no database: what it is sent of the two floors is all it can hold.
#[test]
fn model_floors_placed_apart_merge_and_neither_replaces_the_other() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.raise(A, "1", 0);
    net.raise(B, "2", 0);
    net.prune(A);
    net.prune(B);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.entries(), ["1", "2"]));
}

#[test]
fn model_another_event_under_a_floor_is_not_dropped() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.raise(A, "1", 0);
    let kept = net.save(A);
    net.raise(A, "2", 0);
    // C alone gets the first second event, and is away from here on.
    net.settle(&[(A, C)]);
    net.restore(A, &kept);
    net.links.clear();
    net.raise(A, "3", 0);
    net.settle(&[(A, B)]);
    net.prune(B);
    net.settle(&[(B, C)]);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.entries(), ["1", "2", "3"]));
}

#[test]
fn model_pruning_keeps_the_keeper_rounds() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.start(A, 0);
    net.start(A, 0);
    net.settle(&[(A, B)]);
    net.links.clear();
    net.give_back(A, 0);
    net.prune(A);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.rounds(), 1));
}

#[test]
fn model_a_fast_clock_does_not_win_for_good() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.model(A, "set", serde_json::json!({ "value": 1 }), 0, 10_000_000);
    net.settle(&[(A, B)]);
    net.links.clear();
    net.model(B, "set", serde_json::json!({ "value": 2 }), 0, 0);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.latest(), 2));
}

#[test]
fn model_a_new_clone_id_neither_loses_nor_doubles_a_round() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.start(A, 0);
    let kept = net.save(A);
    net.start(A, 0);
    net.settle(&[(A, C)]);
    net.restore(A, &kept);
    net.links.clear();
    net.start(A, 0);
    net.settle(&[(A, B)]);
    net.prune(B);
    net.settle(&[(A, C)]);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.rounds(), 3));
}

#[test]
fn model_a_floor_between_start_and_give_back_keeps_both() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.start(A, 0);
    net.settle(&[(A, B)]);
    net.links.clear();
    net.raise(B, "9", 0);
    net.prune(B);
    net.give_back(A, 9);
    net.settle(&[(A, C)]);
    net.prune(C);
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.rounds(), 0));
}

#[test]
fn model_two_writes_on_one_step_are_ordered_the_same_everywhere() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    // Each clone's first write of the ledger, on one clock reading: A's is one second ahead.
    net.model(A, "set", serde_json::json!({ "value": 1 }), 0, 1_000);
    net.model(B, "set", serde_json::json!({ "value": 2 }), 0, 0);
    net.settle(&[(A, C)]);
    net.prune(C);
    net.prune(B);
    net.settle(&ALL);
    let first = net.seen(A).latest();
    net.all_see(|s| assert_eq!(s.latest(), first));
}

/// The statement of a closing can arrive before the events written again, on a link that carries them in batches.
#[test]
fn model_a_finished_entry_stays_finished_while_its_copy_is_on_the_way() {
    let mut net = Net::new(&NAMES, &ALL);
    net.links.clear();
    net.raise(A, "1", 0);
    let kept = net.save(A);
    net.raise(A, "2", 0);
    net.settle(&[(A, C)]);
    net.restore(A, &kept);
    net.links.clear();
    net.model(A, "done", serde_json::json!({ "entry": "1" }), 0, 0);
    net.settle(&[(A, B)]);
    net.settle(&[(C, A)]);
    let statement = net.statement.take().expect("A closed its id and said so");
    net.open(B).receive(&[statement]).unwrap();
    assert_eq!(
        net.seen(B).0.iter().find(|r| r.0 == "entry/1").unwrap().1["done"],
        true
    );
    net.settle(&ALL);
    net.all_see(|s| assert_eq!(s.entries(), ["1", "2"]));
}

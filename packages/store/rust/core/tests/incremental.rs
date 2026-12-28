//! Taking events in costs what is new, and leaves the state a whole-ledger judging leaves.
use crate::common::{alpha, declarations, Machine, Notes};
use fgos_store_core::{
    declaration::LedgerPolicy,
    envelope::Envelope,
    error::Error,
    floor::Floor,
    ledger::{stream_key, LedgerId},
    order::Positions,
    ports::{
        ledger::{EventInput, Ledger},
        local::{Group, Kept, LocalStorage, Stamped},
    },
    state::{Query, Row},
    store::{Ports, Store},
};
use serde_json::{json, Value};
use std::{cell::Cell, rc::Rc};

/// Counts the reads of a whole ledger. A blind one hides that a ledger was judged to the end, so every taking-in
/// judges the whole copy.
struct Counting {
    inner: Box<dyn LocalStorage>,
    whole: Rc<Cell<usize>>,
    blind: bool,
}

macro_rules! forward {
    ($($name:ident($($arg:ident: $of:ty),*) -> $out:ty;)*) => {
        $(fn $name(&self, $($arg: $of),*) -> Result<$out, Error> {
            self.inner.$name($($arg),*)
        })*
    };
}

impl LocalStorage for Counting {
    forward! {
        clone_id() -> Option<String>;
        ledgers() -> Vec<LedgerId>;
        held(ledger: &LedgerId) -> Positions;
        events_from(writer: &str, from: u64, limit: usize) -> Vec<Envelope>;
        set_aside(ledger: &LedgerId) -> Vec<Envelope>;
        statements(ledger: &LedgerId) -> Vec<Envelope>;
        events_above(ledger: &LedgerId, covers: &Positions) -> Vec<Envelope>;
        latest_within(ledger: &LedgerId, covers: &Positions) -> Option<Stamped>;
        kept(ledger: &LedgerId, fold: &str) -> Kept;
        row(ledger: &LedgerId, fold: &str, key: &str) -> Option<Row>;
        rows(ledger: &LedgerId, fold: &str, query: &Query) -> Vec<Row>;
        floor(ledger: &LedgerId) -> Option<Floor>;
        policy(ledger: &LedgerId) -> Option<LedgerPolicy>;
        notes(prefix: &str) -> Vec<(String, Value)>;
    }
    fn note(&self, name: &str) -> Result<Option<Value>, Error> {
        if self.blind && name.starts_with("settled:") {
            return Ok(None);
        }
        self.inner.note(name)
    }
    fn events(&self, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        self.whole.set(self.whole.get() + 1);
        self.inner.events(ledger)
    }
    fn commit(&mut self, group: Group) -> Result<(), Error> {
        self.inner.commit(group)
    }
}

struct Clone_ {
    store: Store,
    whole: Rc<Cell<usize>>,
}

fn open(seed: u64) -> Clone_ {
    let machine = Machine::new(seed);
    let whole = Rc::new(Cell::new(0));
    let ports = machine.ports();
    let ports = Ports {
        local: Box::new(Counting {
            inner: ports.local,
            whole: whole.clone(),
            blind: false,
        }),
        ..ports
    };
    let store = Store::open_for_writing(
        ports,
        declarations(),
        vec![Notes::rule()],
        "writer",
        Box::new(|text: &str| text.to_owned()),
    )
    .unwrap();
    Clone_ { store, whole }
}

fn append(clone: &mut Clone_, minute: u64, text: &str) {
    let event = EventInput {
        event_type: "sample.noted".into(),
        schema_version: 1,
        payload: json!({ "note": text }),
        ts: format!("2026-01-01T{:02}:{:02}:00.000Z", minute / 60, minute % 60),
    };
    clone
        .store
        .ledger(&alpha())
        .unwrap()
        .append(&[event])
        .unwrap();
}

fn top_of_each_writer(events: &[Envelope]) -> Vec<Envelope> {
    let mut tops = std::collections::BTreeMap::new();
    for event in events {
        tops.insert(stream_key(event), event.clone());
    }
    tops.into_values().collect()
}

/// What `from` has that `to` lacks, with the last held event of each writer again, as a sync hands it over.
fn hand_over(from: &Clone_, to: &mut Clone_) -> fgos_store_core::store::Accepted {
    let held = to.store.held().unwrap();
    let mut events = top_of_each_writer(&to.store.outgoing(&Positions::new()).unwrap());
    events.extend(from.store.outgoing(&held).unwrap());
    let offered: std::collections::BTreeSet<String> = from
        .store
        .outgoing(&Positions::new())
        .unwrap()
        .into_iter()
        .map(|e| e.h)
        .collect();
    events.retain(|e| offered.contains(&e.h));
    to.store.receive(&events).unwrap()
}

/// The kept rows, the order of a whole read, and the rows a fresh clone folds from the same events.
fn assert_as_judged_whole(clone: &mut Clone_) {
    let everything = clone.store.outgoing(&Positions::new()).unwrap();
    let mut fresh = open(99);
    fresh.store.receive(&everything).unwrap();
    let state = |clone: &mut Clone_| {
        let mut ledger = clone.store.ledger(&alpha()).unwrap();
        let rows = ledger.state("notes").unwrap().rows;
        let read = ledger.read(&Positions::new()).unwrap();
        let order: Vec<String> = read.events.into_iter().map(|e| e.h).collect();
        (rows, order, read.positions)
    };
    assert_eq!(state(clone), state(&mut fresh));
}

/// Two clones write in turns over a long history; each hand-over reads no whole ledger once a first one has judged
/// the copy.
#[test]
fn clones_writing_in_turns_take_each_other_in_without_reading_the_ledger() {
    let (mut one, mut two) = (open(1), open(2));
    for turn in 0..300 {
        append(&mut one, 2 * turn, &format!("one {turn}"));
        hand_over(&one, &mut two);
        append(&mut two, 2 * turn + 1, &format!("two {turn}"));
        let before = one.whole.get();
        assert_eq!(hand_over(&two, &mut one).stored, 1);
        // Nothing new: only the tops come again.
        assert_eq!(hand_over(&two, &mut one).stored, 0);
        if turn > 2 {
            assert_eq!(one.whole.get(), before, "turn {turn}");
        }
    }
    let before = one.whole.get();
    assert!(one.store.declared_lost().unwrap().is_empty());
    one.store
        .due_for_durable(&one.store.held().unwrap())
        .unwrap();
    assert_eq!(one.whole.get(), before);
    assert_as_judged_whole(&mut one);
    assert_as_judged_whole(&mut two);
}

/// An event written before what is already folded takes its place in the order, waiting ones too.
#[test]
fn events_that_arrive_late_or_above_a_gap_land_where_a_whole_read_puts_them() {
    let (mut one, mut two) = (open(1), open(2));
    for turn in 0..50 {
        append(&mut two, turn, &format!("two {turn}"));
    }
    for turn in 0..50 {
        append(&mut one, 100 + turn, &format!("one {turn}"));
    }
    let theirs = two.store.outgoing(&Positions::new()).unwrap();
    one.store.receive(&theirs[..10]).unwrap();
    one.store.receive(&theirs[20..]).unwrap();
    assert_as_judged_whole(&mut one);
    one.store.receive(&theirs[10..20]).unwrap();
    assert_as_judged_whole(&mut one);
    assert_eq!(one.store.held().unwrap().values().sum::<u64>(), 100);
}

/// Another event at a number already held is set aside however long the history, and a clone shown something under
/// its own id closes that id; plain events after the closing are cheap again.
#[test]
fn a_divergence_in_a_long_history_is_still_seen_and_closed() {
    let (mut one, mut two) = (open(1), open(2));
    for turn in 0..200 {
        append(&mut one, 2 * turn, &format!("one {turn}"));
        append(&mut two, 2 * turn + 1, &format!("two {turn}"));
        hand_over(&two, &mut one);
        hand_over(&one, &mut two);
    }
    let own = one.store.clone_id().unwrap().unwrap();
    let theirs = two.store.clone_id().unwrap().unwrap();
    let held = one.store.outgoing(&Positions::new()).unwrap();
    let other_at = |origin: &str| {
        let mut event = held
            .iter()
            .filter(|e| e.origin == origin)
            .max_by_key(|e| e.seq)
            .unwrap()
            .clone();
        event.payload = json!({ "note": "another event at this number" });
        event.h = event.compute_hash().unwrap();
        event
    };

    let accepted = one.store.receive(&[other_at(&theirs)]).unwrap();
    assert_eq!(accepted.set_aside.len(), 1);
    assert_eq!(one.store.clone_id().unwrap().unwrap(), own);

    let accepted = one.store.receive(&[other_at(&own)]).unwrap();
    assert!(!accepted.written.is_empty(), "the own id is closed");
    assert_ne!(one.store.clone_id().unwrap().unwrap(), own);

    hand_over(&one, &mut two);
    // What a durable place goes on offering after the closing: the line that was replaced and the events set aside.
    let offered = [other_at(&theirs), other_at(&own), {
        let mut old = held.iter().filter(|e| e.origin == own);
        old.next_back().unwrap().clone()
    }];
    for turn in 200..210 {
        append(&mut two, 2 * turn, &format!("two {turn}"));
        let before = one.whole.get();
        hand_over(&two, &mut one);
        assert_eq!(one.store.receive(&offered).unwrap().stored, 0);
        if turn > 202 {
            assert_eq!(one.whole.get(), before, "turn {turn}");
        }
    }
    assert_as_judged_whole(&mut two);
}

#[path = "incremental/against_the_whole_judging.rs"]
mod against_the_whole_judging;

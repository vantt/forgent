//! The suite of each port. An adapter's tests call the function of its port; it panics on the first behaviour the
//! adapter does not have.
use crate::{
    declaration::LedgerPolicy,
    envelope::{Envelope, Scope},
    error::ErrorCode,
    floor::Floor,
    ledger::{writer_key, LedgerId},
    order::Positions,
    ports::{
        clock::{Clock, Randomness},
        durable::{Batch, DurablePlace},
        local::{Group, Kept, LocalStorage, StateChange},
        lock::Lock,
        peers::{Message, Peers},
        window::{WindowName, WindowPlace},
    },
    state::{Direction, FieldValue, Query, Row},
};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

/// A valid event of clone `clone` (one hex digit) with `seen` as given.
pub fn event(clone: char, ledger: &str, seq: u64, seen: &[(&str, u64)], note: &str) -> Envelope {
    let mut event = Envelope {
        v: 4,
        event_type: "sample.noted".into(),
        scope: Scope::Project,
        origin: clone.to_string().repeat(32),
        stream: ledger.into(),
        seq,
        seen: seen.iter().map(|(w, n)| ((*w).to_owned(), *n)).collect(),
        ts: format!("2026-01-01T00:00:{:02}.000Z", seq % 60),
        src: "conformance".into(),
        schema_version: 1,
        payload: serde_json::json!({ "note": note }),
        h: String::new(),
    };
    event.h = event.compute_hash().expect("a sample event hashes");
    event
}

/// The writer key of [`event`]'s clone in `ledger`.
pub fn writer(clone: char, ledger: &str) -> String {
    writer_key(&clone.to_string().repeat(32), ledger)
}

const ONE: &str = "project:alpha";
const TWO: &str = "project:beta";

fn positions(entries: &[(&str, u64)]) -> Positions {
    entries.iter().map(|(w, n)| ((*w).to_owned(), *n)).collect()
}

fn numbers(events: &[Envelope]) -> Vec<u64> {
    events.iter().map(|e| e.seq).collect()
}

fn row(key: &str, open: bool, rank: i64) -> Row {
    Row {
        key: key.into(),
        value: serde_json::json!({ "name": key }),
        fields: BTreeMap::from([
            ("open".into(), FieldValue::Boolean(open)),
            ("rank".into(), FieldValue::Integer(rank)),
        ]),
    }
}

/// What a taking-in asks for, so that it need not read a whole ledger.
fn lookups(open: &mut dyn FnMut() -> Box<dyn LocalStorage>) {
    let mut store = open();
    let ledger = LedgerId::parse("project:lookups").unwrap();
    let name = ledger.as_str();
    let (a, b) = (writer('a', name), writer('b', name));
    let at = |clone: char, seq: u64, ts: &str, event_type: &str| {
        let mut event = event(clone, name, seq, &[], ts);
        event.ts = ts.into();
        event.event_type = event_type.into();
        event.h = event.compute_hash().unwrap();
        event
    };
    let early = "2026-01-01T00:00:01.000Z";
    let late = "2026-01-01T00:00:09.000Z";
    store
        .commit(Group {
            events: vec![
                at('a', 1, late, "sample.noted"),
                at('a', 2, early, crate::sync::closing::WRITER_CLOSED),
                at('b', 1, early, crate::lost::WRITER_LOST),
                // Above a gap.
                at('b', 3, late, "sample.noted"),
            ],
            ..Group::default()
        })
        .unwrap();

    let places = |events: Vec<Envelope>| {
        let mut places: Vec<(String, u64)> =
            events.into_iter().map(|e| (e.origin, e.seq)).collect();
        places.sort();
        places
    };
    let (first, second) = ("a".repeat(32), "b".repeat(32));
    assert_eq!(
        places(store.statements(&ledger).unwrap()),
        [(first.clone(), 2), (second.clone(), 1)]
    );
    assert_eq!(
        places(store.events_above(&ledger, &positions(&[(&a, 1)])).unwrap()),
        [(first.clone(), 2), (second.clone(), 1), (second.clone(), 3)]
    );
    assert!(store
        .events_above(&ledger, &positions(&[(&a, 2), (&b, 3)]))
        .unwrap()
        .is_empty());
    let latest = |covers: &[(&str, u64)]| store.latest_within(&ledger, &positions(covers)).unwrap();
    assert_eq!(latest(&[]), None);
    assert_eq!(latest(&[(&b, 1)]), Some((early.into(), second.clone(), 1)));
    assert_eq!(latest(&[(&a, 2), (&b, 1)]), Some((late.into(), first, 1)));
    assert_eq!(latest(&[(&a, 2), (&b, 3)]), Some((late.into(), second, 3)));
}

/// `open` gives another handle on the same store each time.
pub fn local_storage(open: &mut dyn FnMut() -> Box<dyn LocalStorage>) {
    let mut store = open();
    let ledger = LedgerId::parse(ONE).unwrap();
    let a = writer('a', ONE);
    assert_eq!(store.clone_id().unwrap(), None);
    assert!(store.ledgers().unwrap().is_empty());
    assert!(store.held(&ledger).unwrap().is_empty());
    assert_eq!(store.kept(&ledger, "items").unwrap(), Kept::Absent);

    let change = |reset, covers: u64, put: Vec<Row>, remove: Vec<String>| StateChange {
        ledger: ledger.clone(),
        fold: "items".into(),
        rule_version: 2,
        covers: positions(&[(&a, covers)]),
        reset,
        put,
        remove,
    };
    let first = [event('a', ONE, 1, &[], "1"), event('a', ONE, 2, &[], "2")];
    store
        .commit(Group {
            clone_id: Some("a".repeat(32)),
            events: first.to_vec(),
            states: vec![change(
                true,
                2,
                vec![row("x", true, 2), row("y", false, 1), row("z", true, 1)],
                Vec::new(),
            )],
            declarations: vec![(ledger.clone(), LedgerPolicy::TODAY)],
            notes: vec![("note".into(), Some(serde_json::json!(7)))],
            ..Group::default()
        })
        .unwrap();

    // What one handle committed, another reads.
    let other = open();
    assert_eq!(other.clone_id().unwrap(), Some("a".repeat(32)));
    assert_eq!(other.ledgers().unwrap(), std::slice::from_ref(&ledger));
    assert_eq!(other.held(&ledger).unwrap(), positions(&[(&a, 2)]));
    assert_eq!(other.policy(&ledger).unwrap(), Some(LedgerPolicy::TODAY));
    assert_eq!(other.note("note").unwrap(), Some(serde_json::json!(7)));
    assert_eq!(
        other.kept(&ledger, "items").unwrap(),
        Kept::Present {
            rule_version: 2,
            covers: positions(&[(&a, 2)])
        }
    );
    assert_eq!(
        other.row(&ledger, "items", "y").unwrap(),
        Some(row("y", false, 1))
    );
    let open_by_rank = Query {
        wanted: vec![("open".into(), FieldValue::Boolean(true))],
        order: vec![("rank".into(), Direction::Ascending)],
        limit: None,
    };
    let keys = |rows: Vec<Row>| rows.into_iter().map(|r| r.key).collect::<Vec<_>>();
    assert_eq!(
        keys(other.rows(&ledger, "items", &open_by_rank).unwrap()),
        ["z", "x"]
    );
    let last = Query {
        order: vec![("rank".into(), Direction::Descending)],
        limit: Some(1),
        ..Query::default()
    };
    assert_eq!(keys(other.rows(&ledger, "items", &last).unwrap()), ["x"]);

    // Numbers above a gap are kept, not counted.
    store
        .commit(Group {
            events: vec![event('a', ONE, 4, &[], "4")],
            ..Group::default()
        })
        .unwrap();
    assert_eq!(store.held(&ledger).unwrap(), positions(&[(&a, 2)]));
    assert!(store.events_from(&a, 3, 10).unwrap().is_empty());
    assert_eq!(numbers(&store.events_from(&a, 4, 10).unwrap()), [4]);
    store
        .commit(Group {
            events: vec![event('a', ONE, 3, &[], "3")],
            ..Group::default()
        })
        .unwrap();
    assert_eq!(store.held(&ledger).unwrap(), positions(&[(&a, 4)]));
    assert_eq!(numbers(&store.events_from(&a, 2, 2).unwrap()), [2, 3]);
    assert_eq!(store.events(&ledger).unwrap().len(), 4);

    // A group with one refused event writes nothing of it; a repeat is ignored.
    let refused = store
        .commit(Group {
            events: vec![
                event('b', ONE, 1, &[], "new"),
                event('a', ONE, 1, &[], "another"),
            ],
            notes: vec![("note".into(), None)],
            ..Group::default()
        })
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::StoreSeqConflict);
    assert_eq!(store.events(&ledger).unwrap().len(), 4);
    assert_eq!(store.note("note").unwrap(), Some(serde_json::json!(7)));
    store
        .commit(Group {
            events: first.to_vec(),
            ..Group::default()
        })
        .unwrap();
    assert_eq!(store.events(&ledger).unwrap().len(), 4);

    let loser = event('a', ONE, 4, &[], "lost the number");
    store
        .commit(Group {
            remove: vec![(a.clone(), 4)],
            set_aside: vec![loser.clone()],
            states: vec![change(
                false,
                3,
                vec![row("y", true, 9)],
                vec!["x".to_owned()],
            )],
            notes: vec![("note".into(), None)],
            ..Group::default()
        })
        .unwrap();
    assert_eq!(store.held(&ledger).unwrap(), positions(&[(&a, 3)]));
    assert_eq!(store.set_aside(&ledger).unwrap(), [loser]);
    assert_eq!(store.note("note").unwrap(), None);
    assert_eq!(
        keys(store.rows(&ledger, "items", &Query::default()).unwrap()),
        ["y", "z"]
    );
    store
        .commit(Group {
            states: vec![change(true, 3, vec![row("w", true, 1)], Vec::new())],
            ..Group::default()
        })
        .unwrap();
    assert_eq!(
        keys(store.rows(&ledger, "items", &Query::default()).unwrap()),
        ["w"]
    );

    // A floor deletes what it covers and still counts as held.
    let floor = Floor {
        ledger: ledger.clone(),
        covers: positions(&[(&a, 2)]),
        hashes: BTreeMap::from([(
            a.clone(),
            first.iter().map(|e| (e.seq, e.h.clone())).collect(),
        )]),
        states: Vec::new(),
        step: 5,
        dropped: Positions::new(),
    };
    store
        .commit(Group {
            floor: Some(floor.clone()),
            ..Group::default()
        })
        .unwrap();
    assert_eq!(open().floor(&ledger).unwrap(), Some(floor));
    assert_eq!(numbers(&store.events(&ledger).unwrap()), [3]);
    assert_eq!(store.held(&ledger).unwrap(), positions(&[(&a, 3)]));
    assert_eq!(store.ledgers().unwrap(), [ledger]);
    lookups(open);
}

/// `open` gives another handle on the same lock each time.
pub fn lock(open: &dyn Fn() -> Box<dyn Lock + Send>) {
    let first = open();
    let second = open();
    let released = AtomicBool::new(false);
    let guard = first.acquire().unwrap();
    let seen = &released;
    std::thread::scope(|scope| {
        let waiter = scope.spawn(move || {
            let _guard = second.acquire().unwrap();
            seen.load(Ordering::SeqCst)
        });
        std::thread::sleep(Duration::from_millis(100));
        released.store(true, Ordering::SeqCst);
        drop(guard);
        assert!(
            waiter.join().unwrap(),
            "a second holder got the lock while the first held it"
        );
    });
    drop(first.acquire().unwrap());
}

/// `open` gives another clone's view of the same far side each time; `down` cuts it off.
pub fn durable_place(open: &mut dyn FnMut() -> Box<dyn DurablePlace>, down: &dyn Fn(bool)) {
    let (mut here, mut there) = (open(), open());
    let (a, b, c, d) = (
        writer('a', ONE),
        writer('b', TWO),
        writer('c', ONE),
        writer('d', TWO),
    );
    let batch = |writer: &str, events: Vec<Envelope>| Batch {
        writer: writer.into(),
        events,
    };
    let own = |seq| event('a', ONE, seq, &[], "a");

    let taken = here.take(&[batch(&a, vec![own(1), own(2)])]).unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    assert_eq!(taken.held, positions(&[(&a, 2)]));
    let taken = here
        .take(&[batch(&a, vec![own(1), own(2), own(3)])])
        .unwrap();
    assert_eq!(taken.held, positions(&[(&a, 3)]), "a repeat is fine");

    // Two ledgers in one call; one bad batch does not stop the other.
    let gap = here
        .take(&[
            batch(&a, vec![own(5)]),
            batch(&b, vec![event('b', TWO, 1, &[(&a, 3)], "b")]),
        ])
        .unwrap();
    assert_eq!(gap.refused.len(), 1);
    assert_eq!(gap.refused[0].missing, [(a.clone(), 4)]);
    assert_eq!(gap.held.get(&b), Some(&1));

    // What an event was written after has to be there, or come along.
    let after_d = event('c', ONE, 1, &[(&d, 1)], "c");
    let refused = here.take(&[batch(&c, vec![after_d.clone()])]).unwrap();
    assert_eq!(refused.refused[0].missing, [(d.clone(), 1)]);
    let both = here
        .take(&[
            batch(&c, vec![after_d]),
            batch(&d, vec![event('d', TWO, 1, &[], "d")]),
        ])
        .unwrap();
    assert!(both.refused.is_empty(), "{:?}", both.refused);

    let other = event('a', ONE, 3, &[], "another");
    let conflict = here.take(&[batch(&a, vec![other])]).unwrap();
    assert_eq!(conflict.refused[0].code, ErrorCode::StoreSeqConflict);

    // Another clone learns it, and may carry this writer's next events, which the writer takes back.
    let learnt = there.refresh().unwrap();
    assert!(learnt.refused.is_empty(), "{:?}", learnt.refused);
    assert_eq!(learnt.held.get(&a), Some(&3));
    assert_eq!(numbers(&there.give(&a, 2, 10).unwrap()), [2, 3]);
    assert_eq!(numbers(&there.give(&a, 2, 1).unwrap()), [2]);
    let carried = there.take(&[batch(&a, vec![own(4)])]).unwrap();
    assert!(carried.refused.is_empty());
    assert_eq!(here.held().unwrap().get(&a), Some(&3), "asks nobody");
    here.refresh().unwrap();
    assert_eq!(here.give(&a, 4, 10).unwrap(), [own(4)]);

    down(true);
    assert!(here.take(&[batch(&a, vec![own(5)])]).is_err());
    assert!(here.refresh().is_err());
    assert_eq!(here.held().unwrap().get(&a), Some(&4));
    down(false);
    assert_eq!(
        here.take(&[batch(&a, vec![own(5)])]).unwrap().held,
        positions(&[(&a, 5)])
    );
}

/// `open` gives the window place of the machine named, over one far side; `down` cuts and restores that side.
pub fn window_place(open: &mut dyn FnMut(&str) -> Box<dyn WindowPlace>, down: &dyn Fn(bool)) {
    let (one, two) = ("1".repeat(32), "2".repeat(32));
    let (mut here, mut there) = (open(&one), open(&two));
    assert_eq!(here.machine(), one);
    let ledger = LedgerId::parse(ONE).unwrap();
    let own = |seq| event('a', ONE, seq, &[], "windowed");
    let snapshot = |covers: u64| Floor {
        ledger: ledger.clone(),
        covers: positions(&[(&writer('a', ONE), covers)]),
        hashes: BTreeMap::new(),
        states: Vec::new(),
        step: covers,
        dropped: positions(&[(&writer('a', ONE), covers)]),
    };
    let name = WindowName::new(&ledger, 21, &one).unwrap();

    assert!(here.refresh(&ledger).unwrap().refs.is_empty());
    assert!(
        here.append(&ledger, 21, None, &[own(1)]).is_err(),
        "no ref starts without a snapshot"
    );
    let first = here
        .append(&ledger, 21, Some(&snapshot(1)), &[own(2)])
        .unwrap();
    assert_eq!(first.name, name);
    let second = here.append(&ledger, 21, None, &[own(3)]).unwrap();
    let third = here.append(&ledger, 21, Some(&snapshot(3)), &[]).unwrap();
    assert!(first.tip != second.tip && second.tip != third.tip);

    let listed = there.refresh(&ledger).unwrap();
    assert_eq!(listed.refs, std::slice::from_ref(&third));
    assert_eq!(there.mirrored(&ledger).unwrap().refs, listed.refs);
    let content = there.read(&third).unwrap();
    assert_eq!(content.snapshots, [snapshot(1), snapshot(3)]);
    assert_eq!(content.events, [own(2), own(3)]);
    let other = LedgerId::parse(TWO).unwrap();
    assert!(there.refresh(&other).unwrap().refs.is_empty());

    down(true);
    assert!(there.refresh(&ledger).is_err());
    assert!(here.append(&ledger, 21, None, &[own(4)]).is_err());
    assert!(there.delete(&third).is_err());
    down(false);

    assert!(!there.delete(&second).unwrap(), "the ref has moved");
    assert!(there.delete(&third).unwrap());
    assert!(there.delete(&third).unwrap(), "already gone");
    assert!(there.mirrored(&ledger).unwrap().refs.is_empty());
    assert!(here.refresh(&ledger).unwrap().refs.is_empty());
}

/// Two endpoints that start linked; `cut` breaks and restores the link.
pub fn peers(a_name: &str, a: &mut dyn Peers, b_name: &str, b: &mut dyn Peers, cut: &dyn Fn(bool)) {
    assert_eq!(a.linked().unwrap(), [b_name]);
    let messages = [
        Message::Numbers {
            held: positions(&[("w", 2)]),
            hashes: BTreeMap::from([("w".into(), "h".into())]),
        },
        Message::Want {
            writer: "w".into(),
            from: 3,
        },
        Message::Events {
            events: vec![event('a', ONE, 1, &[], "sent")],
        },
    ];
    for message in &messages {
        a.send(b_name, message).unwrap();
    }
    let received = b.receive().unwrap();
    assert!(received.iter().all(|r| r.from == a_name));
    for message in &messages {
        assert!(received.iter().any(|r| r.message == *message));
    }
    assert!(
        b.receive().unwrap().is_empty(),
        "each arrival is given once"
    );
    assert!(a.receive().unwrap().is_empty());

    cut(true);
    assert!(a.linked().unwrap().is_empty());
    a.send(b_name, &messages[1]).unwrap();
    cut(false);
    assert!(b.receive().unwrap().is_empty(), "sent while cut is lost");
}

pub fn clock(clock: &dyn Clock) {
    let (first, at) = (clock.millis(), clock.timestamp());
    assert!(crate::envelope::valid_timestamp(&at), "{at}");
    assert!(clock.millis() >= first);
}

pub fn randomness(random: &dyn Randomness) {
    let (mut a, mut b) = ([0u8; 16], [0u8; 16]);
    random.fill(&mut a).unwrap();
    random.fill(&mut b).unwrap();
    assert_ne!(a, b);
}

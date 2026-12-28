//! The core needs no git clone and no project: two stores, run from a plain directory, write, exchange their events
//! over the in-memory link and reach the same state.
#[path = "common/mod.rs"]
mod common;

use common::{alpha, note, Machine};
use fgos_store_core::{
    memory::MemoryNet,
    ports::{
        ledger::Ledger,
        peers::{Message, Peers},
    },
    store::Store,
};

/// What `from` holds that `to` lacks, carried over the link and written.
fn hand_over(
    from: &Store,
    from_peer: &mut dyn Peers,
    to: &mut Store,
    to_peer: &mut dyn Peers,
    to_name: &str,
) {
    let events = from.outgoing(&to.held().unwrap()).unwrap();
    from_peer
        .send(to_name, &Message::Events { events })
        .unwrap();
    for received in to_peer.receive().unwrap() {
        if let Message::Events { events } = received.message {
            to.receive(&events).unwrap();
        }
    }
}

#[test]
fn two_stores_in_plain_directories_reach_the_same_state() {
    let directory = fgos_process::test_support::temp_dir()
        .join(format!("fgos_store_no_project_{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    assert!(directory
        .ancestors()
        .all(|dir| !dir.join(".git").exists() && !dir.join(".fgos").exists()));
    std::env::set_current_dir(&directory).unwrap();

    let (mut a, mut b) = (Machine::new(1).open("a"), Machine::new(2).open("b"));
    let net = MemoryNet::new();
    net.link("a", "b");
    let (mut to_b, mut to_a) = (net.endpoint("a"), net.endpoint("b"));
    a.ledger(&alpha())
        .unwrap()
        .append(&[note("from a")])
        .unwrap();
    b.ledger(&alpha())
        .unwrap()
        .append(&[note("from b")])
        .unwrap();
    assert_ne!(a.clone_id().unwrap(), b.clone_id().unwrap());

    hand_over(&a, &mut to_b, &mut b, &mut to_a, "b");
    hand_over(&b, &mut to_a, &mut a, &mut to_b, "a");

    let state = |store: &mut Store| {
        let mut ledger = store.ledger(&alpha()).unwrap();
        let order: Vec<String> = ledger
            .read(&Default::default())
            .unwrap()
            .events
            .into_iter()
            .map(|e| e.h)
            .collect();
        (order, ledger.state("notes").unwrap().rows)
    };
    let (mine, theirs) = (state(&mut a), state(&mut b));
    assert_eq!(mine.0.len(), 2);
    assert_eq!(mine, theirs);
    assert!(
        std::fs::read_dir(&directory).unwrap().next().is_none(),
        "the core wrote a file"
    );
    std::env::set_current_dir("/").unwrap();
    std::fs::remove_dir_all(&directory).unwrap();
}

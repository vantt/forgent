//! One store holding a ledger kept on git, one with no durable place and one of this machine only: each goes only
//! where its declaration says.
#![cfg(unix)]
mod common;

use common::*;
use fgos_holder_lock::port::{acquire, Acquire, Mode, Resource, Wait};
use fgos_message_bus::outbox::Outbox;
use fgos_store_core::ports::{durable::DurablePlace, ledger::Ledger};
use fgos_store_open::{open_for_writing, Arrived};

/// Takes of `project:sample`'s types; the place and the reach are each ledger's own.
const MIXED: &str = r#"{"v":1,"types":[],"ledgers":[
  {"ledger":"project:offgit","durable":"none","folds":[]},
  {"ledger":"project:here","sync":"machine","durable":"none","folds":[]}]}"#;

#[test]
fn a_ledger_of_this_machine_sends_no_packet_and_only_the_git_one_reaches_git() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let bus = world.root.join("message-bus-open.lock");
    let resource = Resource::new("message-bus-open", &bus);
    let Acquire::Acquired(_accepting) = acquire(&resource, Mode::Ex, Wait::Try, 0) else {
        panic!("the lock is free")
    };
    let mut given = setup(&dir);
    given.link = Some(bus);
    given.declarations.add_document(MIXED).unwrap();
    let mut store = open_for_writing(&dir, given, writer()).unwrap().unwrap();
    for (ledger, key) in [
        (LEDGER, "shared"),
        ("project:offgit", "linked"),
        ("project:here", "kept-here"),
    ] {
        store.ledger(ledger).unwrap().append(&[input(key)]).unwrap();
    }
    // The link comes up, which makes the store send what it holds by itself.
    let up = Arrived {
        from: "machine-b".into(),
        clone: None,
        body: serde_json::json!({"kind": "link", "up": true}),
    };
    store.deliver(&[up], 1).unwrap();

    let outbox = Outbox::of_checkout(&dir);
    let sent: String = outbox
        .list()
        .iter()
        .filter_map(|entry| outbox.take(entry))
        .map(|item| item.body.to_string())
        .collect();
    assert!(sent.contains("shared") && sent.contains("linked"), "{sent}");
    assert!(
        !sent.contains("project:here") && !sent.contains("kept-here"),
        "{sent}"
    );

    let place = store.durable_place().unwrap();
    let due = store
        .store()
        .due_for_durable(&place.held().unwrap())
        .unwrap();
    let streams: Vec<&str> = due
        .iter()
        .flat_map(|batch| batch.events.iter().map(|event| event.stream.as_str()))
        .collect();
    assert_eq!(streams, [LEDGER]);
}

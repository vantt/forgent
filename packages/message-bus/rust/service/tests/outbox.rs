//! The sender's door and the outbox behind it, on a temporary checkout.

use fgos_holder_lock::port::{acquire, Acquire, Mode, Resource, Wait};
use fgos_message_bus::declare::Declared;
use fgos_message_bus::item::{channel, channels, Item, Refusal};
use fgos_message_bus::outbox::{
    submit, submit_event, submit_lasting, submit_routed, Outbox, Route,
};
use serde_json::{json, Value};
use std::path::PathBuf;

struct Checkout {
    root: PathBuf,
}

impl Checkout {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("mbus-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn outbox(&self) -> Outbox {
        Outbox::of_checkout(&self.root)
    }

    fn lock(&self) -> PathBuf {
        self.root.join("message-bus-open.lock")
    }
}

impl Drop for Checkout {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn item(channel: &str, id: &str, created_at_ms: u64) -> Item {
    Item {
        name: None,
        level: None,
        v: 1,
        id: id.to_owned(),
        channel: channel.to_owned(),
        to: None,
        from: None,
        clone: None,
        to_clone: None,
        catch_up: false,
        cancels: None,
        created_at_ms,
        deadline_ms: created_at_ms + 1000,
        body: json!({}),
    }
}

fn ids(outbox: &Outbox) -> Vec<String> {
    outbox
        .list()
        .iter()
        .filter_map(|entry| outbox.take(entry))
        .map(|item| item.id)
        .collect()
}

#[test]
fn a_sender_writes_only_while_a_bus_accepts_items() {
    let checkout = Checkout::new("open");
    let outbox = checkout.outbox();
    let send = || {
        submit(
            &checkout.lock(),
            &outbox,
            "mail",
            Some("peer"),
            json!({}),
            5,
        )
    };
    assert_eq!(send(), Err(Refusal::NotRunning));
    assert!(!outbox.dir().exists(), "nothing piles up while no bus runs");

    let held = acquire(
        &Resource::new("message-bus-open", checkout.lock()),
        Mode::Ex,
        Wait::Try,
        0,
    );
    assert!(matches!(held, Acquire::Acquired(_)), "{held:?}");
    let id = send().unwrap();
    let written = outbox.take(&outbox.list()[0]).unwrap();
    assert_eq!(
        (written.id, written.to.as_deref(), written.deadline_ms),
        (id, Some("peer"), 5 + 30_000)
    );
    assert!(outbox.list().is_empty(), "a taken item is gone");
}

#[test]
fn a_sender_is_refused_by_the_contract_s_words() {
    let checkout = Checkout::new("words");
    let outbox = checkout.outbox();
    let send = |channel: &str, body: Value| {
        submit(&checkout.lock(), &outbox, channel, None, body, 1).unwrap_err()
    };
    assert_eq!(send("video", json!({})), Refusal::UnknownChannel);
    assert_eq!(
        send("broadcast", json!("x".repeat(5000))),
        Refusal::TooLarge
    );

    let contract: Value =
        serde_json::from_str(include_str!("../../../contracts/channels.v1.json")).unwrap();
    let mut declared: Vec<&str> = contract["refusals"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut spoken: Vec<&str> = Refusal::ALL.iter().map(|word| word.as_str()).collect();
    declared.sort_unstable();
    spoken.sort_unstable();
    assert_eq!(spoken, declared);
    let names: Vec<&str> = channels().iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "mail",
            "broadcast",
            "fleet-query",
            "fleet-command",
            "store-sync"
        ]
    );
}

#[test]
fn items_are_listed_oldest_first_and_expire_at_their_deadline() {
    let checkout = Checkout::new("order");
    let outbox = checkout.outbox();
    for (channel, id, at) in [
        ("broadcast", "late", 3000),
        ("mail", "early", 40),
        ("broadcast", "mid", 500),
    ] {
        outbox.write(&item(channel, id, at)).unwrap();
    }
    std::fs::write(outbox.dir().join(".durable-file-1-1.tmp"), "{").unwrap();
    std::fs::write(outbox.dir().join("0000000000001.cast.bad.json"), "{").unwrap();

    let expired: Vec<String> = outbox
        .expire(1500)
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert_eq!(expired, ["early", "mid"]);
    assert_eq!(
        ids(&outbox),
        ["late"],
        "a broken file is dropped, not returned"
    );
}

fn cap(name: &str) -> u64 {
    channel(name).unwrap().outbox_cap as u64
}

#[test]
fn a_full_channel_drops_its_own_oldest_cast_and_never_a_call() {
    let checkout = Checkout::new("cap");
    let outbox = checkout.outbox();
    outbox.write(&item("store-sync", "other", 0)).unwrap();
    for at in 1..=cap("broadcast") + 1 {
        outbox
            .write(&item("broadcast", &format!("cast-{at}"), at))
            .unwrap();
    }
    let held = ids(&outbox);
    assert_eq!(held.len() as u64, cap("broadcast") + 1);
    assert_eq!((held[0].as_str(), held[1].as_str()), ("other", "cast-2"));

    for at in 0..cap("mail") {
        outbox
            .write(&item("mail", &format!("call-{at}"), at))
            .unwrap();
    }
    assert_eq!(
        outbox.write(&item("mail", "one-more", 9001)),
        Err(Refusal::QueueFull)
    );
    outbox.write(&item("broadcast", "beside", 9002)).unwrap();
    assert_eq!(outbox.list().len() as u64, cap("mail") + 1);
}

#[test]
fn catching_up_pushes_no_notice_out_of_the_outbox() {
    let checkout = Checkout::new("catch-up");
    let outbox = checkout.outbox();
    outbox.write(&item("broadcast", "kept", 0)).unwrap();
    for at in 1..=cap("store-sync") + 10 {
        outbox
            .write(&item("store-sync", &format!("e-{at}"), at))
            .unwrap();
    }
    let held = ids(&outbox);
    assert_eq!(held.len() as u64, cap("store-sync") + 1);
    assert_eq!((held[0].as_str(), held[1].as_str()), ("kept", "e-11"));
}

#[test]
fn a_sender_that_names_its_clone_leaves_it_for_the_bus_to_route_by() {
    let checkout = Checkout::new("clone");
    let outbox = checkout.outbox();
    let held = acquire(
        &Resource::new("message-bus-open", checkout.lock()),
        Mode::Ex,
        Wait::Try,
        0,
    );
    assert!(matches!(held, Acquire::Acquired(_)), "{held:?}");
    assert_eq!(outbox.clone_id(), None);
    let route = Route {
        to: None,
        to_clone: Some("theirs"),
        clone: Some("mine"),
        catch_up: true,
    };
    submit_routed(&checkout.lock(), &outbox, "store-sync", route, json!({}), 5).unwrap();
    assert_eq!(outbox.clone_id().as_deref(), Some("mine"));
    let written = outbox.take(&outbox.list()[0]).unwrap();
    assert_eq!(
        (
            written.clone.as_deref(),
            written.to_clone.as_deref(),
            written.catch_up
        ),
        (Some("mine"), Some("theirs"), true)
    );
}

#[test]
fn an_event_goes_on_its_declared_channel_and_an_undeclared_name_is_refused() {
    let checkout = Checkout::new("declared");
    let outbox = checkout.outbox();
    let _bus = acquire(
        &Resource::new("message-bus-open", checkout.lock()),
        Mode::Ex,
        Wait::Try,
        0,
    );
    let declared = Declared::parse(
        &[r#"{"events":[{"name":"land.main-moved","channel":"broadcast"}]}"#],
        &[],
    )
    .unwrap();
    let send = |name: &str| {
        submit_event(
            &checkout.lock(),
            &outbox,
            &declared,
            (name, Some("warn")),
            Route::default(),
            json!({}),
            5,
        )
    };
    assert_eq!(send("land.unsaid").unwrap_err(), Refusal::UndeclaredName);
    assert!(outbox.list().is_empty());
    send("land.main-moved").unwrap();
    let written = outbox.take(&outbox.list()[0]).unwrap();
    assert_eq!(
        (
            written.channel.as_str(),
            written.name.as_deref(),
            written.level.as_deref()
        ),
        ("broadcast", Some("land.main-moved"), Some("warn"))
    );
}

#[test]
fn a_full_merged_channel_gives_up_the_older_item_of_the_same_name_first() {
    let checkout = Checkout::new("merged");
    let outbox = checkout.outbox();
    let cap = channel("broadcast").unwrap().outbox_cap;
    let named = |id: usize, name: &str| Item {
        name: Some(name.to_owned()),
        ..item("broadcast", &format!("{id:04}"), id as u64)
    };
    outbox.write(&named(0, "rare")).unwrap();
    for id in 1..=cap {
        outbox.write(&named(id, "often")).unwrap();
    }
    let held = ids(&outbox);
    assert_eq!((held.len(), held[0].as_str()), (cap, "0000"));
}

#[test]
fn a_sender_bounds_how_long_its_item_lives_and_never_past_the_channel() {
    let checkout = Checkout::new("lifetime");
    let outbox = checkout.outbox();
    let held = acquire(
        &Resource::new("message-bus-open", checkout.lock()),
        Mode::Ex,
        Wait::Try,
        0,
    );
    assert!(matches!(held, Acquire::Acquired(_)), "{held:?}");
    for (lifetime_ms, lives) in [(30_000, 30_000), (u64::MAX, 600_000)] {
        let route = Route {
            to: Some("peer"),
            ..Route::default()
        };
        let (lock, channel) = (checkout.lock(), "fleet-command");
        submit_lasting(&lock, &outbox, channel, route, lifetime_ms, json!({}), 5).unwrap();
        let written = outbox.take(&outbox.list()[0]).unwrap();
        assert_eq!(written.deadline_ms - written.created_at_ms, lives);
    }
}

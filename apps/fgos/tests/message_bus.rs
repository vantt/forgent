//! Mail over the whole path on one machine: `fgos mailbox send` on one machine, the bus processes, the other
//! machine's release, its mailbox record and the answer back; and that nothing is lost when a part of the path is
//! gone, because the same mail travels through Git.
#![cfg(target_os = "linux")]

mod message_bus_world;

use message_bus_world::*;
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn bus_child() {
    bus_child_body();
}

/// Heads on the second machine, published to the first, and both mail records ready to take mail.
fn mail_ready(world: &mut World, heads: usize) -> Vec<String> {
    let targets: Vec<String> = (0..heads)
        .map(|index| {
            world.b.head(index);
            world.b.head_id(index)
        })
        .collect();
    world.b.sync_mail();
    world.a.sync_mail();
    targets
}

/// Sends one mail and returns when it started and the id the record gave it.
fn send(world: &World, sender: usize, to: &str, body: &str) -> (u64, String) {
    let started = now_ms();
    let args = ["mailbox", "send", "--to", to, body];
    let out = if sender < 10 {
        world.a.run_as(&format!("sender-{sender}"), &args)
    } else {
        world.a.run_as_head(sender, &args)
    };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let id = text
        .strip_prefix("recorded ")
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap_or_else(|| panic!("not recorded: {out:?}"));
    (started, id.to_owned())
}

/// How long each send of `sends` took until the sender held the answer.
fn answered(world: &World, sends: &[(u64, String)]) -> Vec<u64> {
    eventually("every answer", Duration::from_secs(40), || {
        let receipts = world.a.receipts();
        sends
            .iter()
            .map(|(started, id)| {
                receipts
                    .iter()
                    .find(|receipt| receipt["id"] == id.as_str())?["receivedAtMs"]
                    .as_u64()
                    .map(|at| at.saturating_sub(*started))
            })
            .collect()
    })
}

/// Median, 99th percentile and longest of `took`.
fn percentiles(mut took: Vec<u64>) -> (u64, u64, u64) {
    took.sort_unstable();
    let at = |percent: usize| took[(took.len() * percent).div_ceil(100) - 1];
    (at(50), at(99), at(100))
}

/// How long each of `sends` took from the item being handed to the bus, whose id starts with that instant.
fn since_hand_off(world: &World, sends: &[(u64, String)]) -> Vec<u64> {
    let receipts = world.a.receipts();
    sends
        .iter()
        .map(|(_, id)| {
            let receipt = receipts
                .iter()
                .find(|receipt| receipt["id"] == id.as_str())
                .unwrap();
            let item = receipt["item"].as_str().unwrap();
            let handed = u64::from_str_radix(item.split('-').next().unwrap(), 16).unwrap();
            receipt["receivedAtMs"].as_u64().unwrap() - handed
        })
        .collect()
}

/// Every one of `bodies` is in the second machine's record, once.
fn there_once(world: &World, bodies: &[String]) {
    let held = world.b.bodies();
    for body in bodies {
        let times = held.iter().filter(|held| *held == body).count();
        assert_eq!(times, 1, "{body} of {} held", held.len());
    }
}

/// Git carries what is left: the sender pushes, the receiver takes.
fn let_git_carry(world: &World) {
    world.a.sync_mail();
    world.b.sync_mail();
}

fn mails_are_answered_fast(body_ref: bool) {
    let mut world = World::new(if body_ref { "ref" } else { "in" }, json!({}));
    if body_ref {
        for host in [&world.a, &world.b] {
            std::fs::write(
                host.main().join(".fgos/config.json"),
                json!({ "mailbox": { "crossMachine": { "enabled": true }, "remote": { "bodyRef": true } } })
                    .to_string(),
            )
            .unwrap();
        }
    }
    world.connect();
    let targets = mail_ready(&mut world, 5);
    // Ten registered senders: a session the record does not know shares one send budget with the others.
    for sender in 10..20 {
        world.a.head(sender);
    }
    // With bodies by reference one `send` pushes the body to the origin before it records, which takes seconds of
    // its own: that variant sends fewer mails and bounds what the link adds, from the hand-off to the answer.
    let count = if body_ref { 20 } else { 100 };
    let mut sends = Vec::new();
    let mut bodies = Vec::new();
    for mail in 0..count {
        let body = format!("mail {mail}");
        sends.push(send(
            &world,
            10 + mail % 10,
            &targets[(mail / 10) % 5],
            &body,
        ));
        bodies.push(body);
    }
    let from_send = percentiles(answered(&world, &sends));
    let from_hand_off = percentiles(since_hand_off(&world, &sends));
    for (from, (median, p99, max)) in [("send", from_send), ("hand-off", from_hand_off)] {
        eprintln!(
            "criterion 1 (bodyRef {body_ref}), {count} mails from the {from}: median {median} ms, p99 {p99} ms, max {max} ms"
        );
    }
    let p99 = if body_ref {
        from_hand_off.1
    } else {
        from_send.1
    };
    assert!(p99 < 2000, "p99 {p99} ms");
    // All of them came over the link: nothing on this side has read the log since.
    if !body_ref {
        there_once(&world, &bodies);
    }
    // The same mail through Git afterwards adds nothing.
    let_git_carry(&world);
    there_once(&world, &bodies);
    assert_eq!(world.b.bodies().len(), count);
}

#[test]
// The bound is a property of the release build; the message-bus workflow runs it there.
#[cfg_attr(debug_assertions, ignore = "speed bound: judged on a release build")]
fn a_hundred_mails_are_received_and_answered_in_under_two_seconds() {
    mails_are_answered_fast(false);
}

#[test]
// The same bound, judged on the same build: a debug build takes about twice as long over it.
#[cfg_attr(debug_assertions, ignore = "speed bound: judged on a release build")]
fn mails_with_bodies_kept_by_reference_are_answered_within_two_seconds_of_the_hand_off() {
    mails_are_answered_fast(true);
}

#[test]
fn a_stopped_bus_a_cut_link_and_a_receiver_killed_before_answering_lose_no_mail() {
    let mut world = World::new("lost", json!({}));
    // Both directions of the link pass a relay of their own.
    let (port_a, port_b) = (free_port(), free_port());
    let to_a = relay(([127, 0, 0, 1], port_a).into());
    let to_b = relay(([127, 0, 0, 1], port_b).into());
    world.a.publish_through(to_a.address, port_a);
    world.b.publish_through(to_b.address, port_b);
    world.connect();
    let targets = mail_ready(&mut world, 3);
    let mut bodies = Vec::new();
    let mut sent = |world: &World, mail: usize, what: &str| {
        let body = format!("{what} {mail}");
        let sent = send(world, mail % 10, &targets[mail % 3], &body);
        bodies.push(body);
        sent
    };

    // The receiving bus stops while mails are being sent.
    let mut over_link = vec![sent(&world, 0, "before the stop")];
    answered(&world, &over_link);
    world.b.kill();
    for mail in 1..4 {
        sent(&world, mail, "while stopped");
    }
    world.b.start();
    world.b.accepting();
    world.a.wait_link(&world.b.machine, true);
    over_link.push(sent(&world, 4, "after the start"));
    answered(&world, &over_link[1..]);

    // The sending bus stops: nothing is written for it.
    world.a.kill();
    for mail in 5..7 {
        sent(&world, mail, "no bus to send");
    }
    world.a.start();
    world.a.accepting();
    world.a.wait_link(&world.b.machine, true);

    // The link is cut with mails in flight.
    to_a.blocked
        .store(true, std::sync::atomic::Ordering::SeqCst);
    to_b.blocked
        .store(true, std::sync::atomic::Ordering::SeqCst);
    for mail in 7..10 {
        sent(&world, mail, "into the cut");
    }
    std::thread::sleep(Duration::from_secs(5));
    to_a.blocked
        .store(false, std::sync::atomic::Ordering::SeqCst);
    to_b.blocked
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let opened = Instant::now();
    world.a.wait_link(&world.b.machine, true);
    let after = vec![sent(&world, 10, "after the cut")];
    answered(&world, &after);
    eprintln!("answered {:?} after the path opened", opened.elapsed());

    // The receiving side is killed after it recorded and before it answered.
    world.b.release_mode("hold-answers");
    let held = sent(&world, 11, "killed before the answer");
    recorded(&world, "killed before the answer 11");
    world.b.kill();
    world.b.release_mode("");
    world.b.start();
    world.b.accepting();
    world.a.wait_link(&world.b.machine, true);
    let next = vec![sent(&world, 12, "the next mail")];
    // Only an answer over the link is held by the sender, so this shows the link is used again. How fast is judged
    // elsewhere, on many mails of a release build and by the link's own recovery proof.
    let took = answered(&world, &next);
    eprintln!("the next mail used the link again: {took:?} ms");
    there_once(&world, &["the next mail 12".to_owned()]);
    assert!(
        world
            .a
            .receipts()
            .iter()
            .all(|r| r["id"] != held.1.as_str() || r["receivedAtMs"].is_null()),
        "the killed bus answered nothing for the held mail"
    );

    let_git_carry(&world);
    there_once(&world, &bodies);
    assert_eq!(world.b.bodies().len(), bodies.len());
}

/// How long a step that must happen may take on a machine busy with other tests. Only the failure is slower.
const PATIENCE: Duration = Duration::from_secs(60);

/// Waits until the second machine's record holds `body`.
fn recorded(world: &World, body: &str) {
    eventually("the mail recorded", Duration::from_secs(20), || {
        world
            .b
            .bodies()
            .iter()
            .any(|held| held == body)
            .then_some(())
    })
}

#[test]
fn an_older_release_and_a_switched_off_bus_leave_the_mail_to_git() {
    let mut world = World::new("old", json!({}));
    world.connect();
    let targets = mail_ready(&mut world, 2);
    let mut bodies = Vec::new();
    let mut sent = |world: &World, mail: usize, what: &str| {
        let body = format!("{what} {mail}");
        let sent = send(world, mail, &targets[mail % 2], &body);
        bodies.push(body);
        sent
    };
    let not_over_link = |world: &World, id: &str| {
        std::thread::sleep(Duration::from_secs(2));
        let receipts = world.a.receipts();
        assert!(
            receipts
                .iter()
                .all(|r| r["id"] != id || r["receivedAtMs"].is_null()),
            "{receipts:?}"
        );
    };

    // A release that knows no `mail` channel, then one with no delivery door at all.
    for (mail, mode) in [(0, "unknown-channel"), (1, "no-door")] {
        world.b.release_mode(mode);
        let (_, id) = sent(&world, mail, mode);
        eventually("the release to be asked", PATIENCE, || {
            (world.b.deliveries().iter())
                .filter(|(_, channel, said)| channel == "mail" && said == "start")
                .nth(mail)
                .map(drop)
        });
        not_over_link(&world, &id);
        assert!(!world.b.bodies().contains(&format!("{mode} {mail}")));
    }
    world.b.release_mode("");

    // The bus switched off on the receiving machine, then on the sending one.
    world.b.global_config("messageBus:\n  enabled: false\n");
    eventually("the bus to say disabled", PATIENCE, || {
        (world.b.status()["state"] == "disabled").then_some(())
    });
    let (_, id) = sent(&world, 2, "receiver disabled");
    not_over_link(&world, &id);
    world.a.global_config("messageBus:\n  enabled: false\n");
    eventually("the sender's bus to say disabled", PATIENCE, || {
        (world.a.status()["state"] == "disabled").then_some(())
    });
    let before = world.a.receipts().len();
    sent(&world, 3, "sender disabled");
    assert_eq!(
        world.a.receipts().len(),
        before,
        "nothing is handed to a disabled bus"
    );

    let_git_carry(&world);
    there_once(&world, &bodies);
}

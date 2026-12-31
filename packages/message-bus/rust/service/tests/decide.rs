//! The service rules, with the clock passed in and the link stood in by the frames the bus asks to send.

use fgos_message_bus::decide::{
    Action, Bus, Carried, End, Frame, Peer, Project, Run, EVENT_WINDOW, PEER_QUEUE,
};
use fgos_message_bus::item::{channel, Answer, Item, Reply};
use serde_json::json;
use std::path::{Path, PathBuf};

fn project(dir: &str, id: &str) -> Project {
    Project {
        dir: PathBuf::from(dir),
        id: id.to_owned(),
        env: Default::default(),
        clone: None,
    }
}

fn peer(machine: &str, projects: &[&str]) -> Peer {
    Peer {
        machine: machine.to_owned(),
        projects: projects.iter().map(|id| (*id).to_owned()).collect(),
    }
}

/// A bus on a machine with these `(dir, project)` entries and one peer `b` that shares every project.
fn bus(entries: &[(&str, &str)]) -> Bus {
    let mut bus = Bus::new();
    let ids: Vec<&str> = entries.iter().map(|entry| entry.1).collect();
    bus.set_world(
        entries.iter().map(|(dir, id)| project(dir, id)).collect(),
        vec![peer("b", &ids)],
    );
    bus
}

fn item(channel: &str, id: &str, at: u64) -> Item {
    Item {
        name: None,
        level: None,
        v: 1,
        id: id.to_owned(),
        channel: channel.to_owned(),
        to: (channel == "mail").then(|| "b".to_owned()),
        from: None,
        clone: None,
        to_clone: None,
        catch_up: false,
        cancels: None,
        created_at_ms: at,
        deadline_ms: at + 30_000,
        body: json!({}),
    }
}

fn arrive(bus: &mut Bus, channel: &str, id: &str, project: &str, now: u64) -> Vec<Action> {
    let frame = Frame::Item {
        project: project.to_owned(),
        item: item(channel, id, now),
    };
    bus.receive("b", frame, now)
}

fn runs(actions: &[Action]) -> Vec<Run> {
    actions
        .iter()
        .filter_map(|action| match action {
            Action::Start(run) => Some(run.clone()),
            Action::Send { .. } | Action::Stop(_) => None,
        })
        .collect()
}

fn one_run(actions: &[Action]) -> Run {
    let mut found = runs(actions);
    assert_eq!(found.len(), 1, "{actions:?}");
    found.remove(0)
}

/// The words answered to the peer, per item id.
fn told(actions: &[Action]) -> Vec<(String, String)> {
    actions
        .iter()
        .filter_map(|action| match action {
            Action::Send {
                frame: Frame::Answer { answer, .. },
                ..
            } => Some((answer.id.clone(), answer.answer.clone())),
            _ => None,
        })
        .collect()
}

fn sent_items(actions: &[Action]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|action| match action {
            Action::Send {
                frame: Frame::Item { item, .. },
                ..
            } => Some(item.id.clone()),
            _ => None,
        })
        .collect()
}

fn pair(id: &str, word: &str) -> (String, String) {
    (id.to_owned(), word.to_owned())
}

fn say(bus: &mut Bus, run: &Run, id: &str, word: &str, now: u64) -> Vec<Action> {
    let answer = Answer {
        id: id.to_owned(),
        answer: word.to_owned(),
        code: None,
    };
    bus.answered(run.id, answer, now)
}

/// The `(id, answer)` of the items a delivery to the sender's component carries.
fn given_back(run: &Run) -> Vec<(String, String)> {
    run.items
        .iter()
        .map(|item| {
            (
                item.id.clone(),
                item.body["answer"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_call_is_sent_again_every_two_seconds_until_confirmed_and_its_answer_returns_to_its_directory()
{
    let mut bus = bus(&[("/one", "p"), ("/two", "q")]);
    let first = bus.offer(Path::new("/two"), item("mail", "m", 0), 0);
    assert_eq!(sent_items(&first), ["m"]);
    assert!(sent_items(&bus.tick(1_999)).is_empty());
    assert_eq!(sent_items(&bus.tick(2_000)), ["m"]);
    bus.confirmed("b", &Carried::Item("m".to_owned()));
    assert!(sent_items(&bus.tick(10_000)).is_empty());

    let answer = Frame::Answer {
        project: "q".to_owned(),
        clone: None,
        answer: Answer {
            id: "m".to_owned(),
            answer: "received".to_owned(),
            code: None,
        },
    };
    let back = one_run(&bus.receive("b", answer.clone(), 11_000));
    assert_eq!(back.project.dir, Path::new("/two"));
    assert_eq!(back.items[0].from.as_deref(), Some("b"));
    assert_eq!(given_back(&back), [pair("m", "received")]);
    assert!(
        runs(&bus.receive("b", answer, 11_001)).is_empty(),
        "an answer nobody waits for delivers nothing"
    );
}

#[test]
fn an_answer_is_sent_again_until_the_peer_confirms_it() {
    let mut bus = bus(&[("/one", "p")]);
    let run = one_run(&arrive(&mut bus, "mail", "m", "p", 0));
    assert_eq!(
        told(&say(&mut bus, &run, "m", "received", 10)),
        [pair("m", "received")]
    );
    assert!(told(&bus.tick(2_009)).is_empty());
    assert_eq!(told(&bus.tick(2_010)), [pair("m", "received")]);
    // The confirmation of an item of the same id is not one of the answer.
    bus.confirmed("b", &Carried::Item("m".to_owned()));
    assert_eq!(told(&bus.tick(4_010)), [pair("m", "received")]);
    bus.confirmed("b", &Carried::Answer("m".to_owned()));
    assert!(told(&bus.tick(6_010)).is_empty());

    // With no confirmation at all it stops once the caller no longer waits.
    let run = one_run(&arrive(&mut bus, "mail", "n", "p", 10_000));
    say(&mut bus, &run, "n", "received", 10_000);
    assert!(told(&bus.tick(70_000)).is_empty());
}

#[test]
fn a_call_that_cannot_be_delivered_tells_its_sender() {
    let mut bus = bus(&[("/one", "p"), ("/two", "q")]);
    bus.set_world(
        vec![project("/one", "p"), project("/two", "q")],
        vec![peer("b", &["p"])],
    );
    let unshared = bus.offer(Path::new("/two"), item("mail", "m1", 0), 0);
    assert!(
        sent_items(&unshared).is_empty(),
        "a project not shared with the peer"
    );
    assert_eq!(given_back(&one_run(&unshared)), [pair("m1", "unreachable")]);

    let mut bus = self::bus(&[("/one", "p")]);
    bus.offer(Path::new("/one"), item("mail", "m2", 0), 0);
    let late = bus.tick(30_000);
    assert!(sent_items(&late).is_empty());
    let back = runs(&late)
        .into_iter()
        .find(|run| run.channel == "mail")
        .unwrap();
    assert_eq!(given_back(&back), [pair("m2", "unreachable")]);

    let mut bus = self::bus(&[("/one", "p")]);
    for n in 0..PEER_QUEUE {
        bus.offer(Path::new("/one"), item("mail", &format!("q{n}"), 0), 0);
    }
    let over = bus.offer(Path::new("/one"), item("mail", "over", 0), 0);
    assert!(sent_items(&over).is_empty());
    assert_eq!(given_back(&one_run(&over)), [pair("over", "queue-full")]);

    // The queue is of one project: another still calls the same machine.
    let mut bus = self::bus(&[("/one", "p"), ("/two", "q")]);
    for n in 0..PEER_QUEUE {
        bus.offer(Path::new("/one"), item("mail", &format!("q{n}"), 0), 0);
    }
    let other = bus.offer(Path::new("/two"), item("mail", "of-q", 0), 0);
    assert_eq!(sent_items(&other), ["of-q"]);
}

#[test]
fn a_peer_reaches_only_shared_projects_and_known_channels() {
    let mut bus = bus(&[("/one", "p"), ("/two", "q")]);
    bus.set_world(
        vec![project("/one", "p"), project("/two", "q")],
        vec![peer("b", &["p"])],
    );
    let refused = arrive(&mut bus, "mail", "m", "q", 0);
    assert!(runs(&refused).is_empty());
    assert_eq!(told(&refused), [pair("m", "not-ready")]);
    assert!(runs(&arrive(&mut bus, "broadcast", "n", "q", 0)).is_empty());

    let unknown = arrive(&mut bus, "video", "v", "p", 0);
    assert!(runs(&unknown).is_empty());
    assert_eq!(told(&unknown), [pair("v", "unknown-channel")]);

    let stranger = Frame::Item {
        project: "p".to_owned(),
        item: item("mail", "s", 0),
    };
    assert!(bus.receive("c", stranger, 0).is_empty());

    let run = one_run(&arrive(&mut bus, "mail", "ok", "p", 0));
    assert_eq!(run.items[0].from.as_deref(), Some("b"));
}

#[test]
fn a_running_mail_is_not_delivered_twice_and_mail_batches_into_four_processes() {
    let dirs: Vec<String> = (0..5).map(|n| format!("/d{n}")).collect();
    let entries: Vec<(&str, &str)> = dirs.iter().map(|d| (d.as_str(), d.as_str())).collect();
    let mut bus = bus(&entries);
    let started: Vec<Run> = dirs[..4]
        .iter()
        .map(|dir| one_run(&arrive(&mut bus, "mail", &format!("first{dir}"), dir, 0)))
        .collect();
    assert!(runs(&arrive(&mut bus, "mail", "first/d0", "/d0", 2_000)).is_empty());
    for n in 0..25 {
        let waiting = arrive(&mut bus, "mail", &format!("w{n}"), "/d4", 2_000);
        assert!(runs(&waiting).is_empty(), "four run already");
    }
    let next = bus.ended(started[0].id, End::Done, 2_001);
    assert_eq!(told(&next), [pair("first/d0", "not-ready")]);
    assert_eq!(one_run(&next).items.len(), 20);
}

#[test]
fn a_slow_delivery_and_waiting_notices_hold_up_no_other_channel() {
    let entries = [("/a", "a"), ("/b", "b"), ("/c", "c"), ("/d", "d")];
    let mut bus = bus(&entries);
    for (_, id) in entries {
        let run = one_run(&arrive(&mut bus, "broadcast", id, id, 0));
        say(&mut bus, &run, id, "began", 1);
        assert!(runs(&arrive(&mut bus, "broadcast", "again", id, 2)).is_empty());
    }
    // The first mail takes five seconds; the others pass it.
    let slow = one_run(&arrive(&mut bus, "mail", "slow", "a", 10));
    let quick = one_run(&arrive(&mut bus, "mail", "quick", "b", 20));
    assert_eq!(
        told(&say(&mut bus, &quick, "quick", "received", 30)),
        [pair("quick", "received")]
    );
    assert_eq!(
        told(&say(&mut bus, &slow, "slow", "received", 5_010)),
        [pair("slow", "received")]
    );
}

#[test]
fn many_notices_make_one_run_before_it_began_and_one_more_after() {
    let mut bus = bus(&[("/one", "p")]);
    let first = one_run(&arrive(&mut bus, "broadcast", "n0", "p", 0));
    for n in 1..10 {
        assert!(runs(&arrive(&mut bus, "broadcast", &format!("n{n}"), "p", n)).is_empty());
    }
    assert!(runs(&bus.ended(first.id, End::Done, 100)).is_empty());

    let second = one_run(&arrive(&mut bus, "broadcast", "m0", "p", 200));
    say(&mut bus, &second, "m0", "began", 201);
    for n in 1..11 {
        assert!(runs(&arrive(
            &mut bus,
            "broadcast",
            &format!("m{n}"),
            "p",
            201 + n
        ))
        .is_empty());
    }
    say(&mut bus, &second, "m0", "done", 90_000);
    let third = one_run(&bus.ended(second.id, End::Done, 90_000));
    assert_eq!(third.items.len(), 1, "a long run loses no notice");
    assert!(runs(&bus.ended(third.id, End::Done, 90_001)).is_empty());
}

#[test]
fn after_three_runs_in_half_a_minute_notices_start_five_seconds_apart() {
    let mut bus = bus(&[("/one", "p")]);
    for at in [0, 100, 200] {
        let run = one_run(&arrive(&mut bus, "broadcast", &format!("n{at}"), "p", at));
        bus.ended(run.id, End::Done, at + 1);
    }
    assert!(runs(&arrive(&mut bus, "broadcast", "fourth", "p", 300)).is_empty());
    assert!(runs(&bus.tick(5_199))
        .iter()
        .all(|r| r.channel != "broadcast"));
    let due = runs(&bus.tick(5_200));
    assert!(due.iter().any(|r| r.items[0].id == "fourth"), "{due:?}");
}

#[test]
fn mail_tries_each_clone_and_a_notice_goes_to_every_one() {
    let mut bus = bus(&[("/one", "p"), ("/two", "p")]);
    let notices = runs(&arrive(&mut bus, "broadcast", "n", "p", 0));
    let dirs: Vec<&Path> = notices.iter().map(|r| r.project.dir.as_path()).collect();
    assert_eq!(dirs, [Path::new("/one"), Path::new("/two")]);

    let first = one_run(&arrive(&mut bus, "mail", "m", "p", 1));
    assert_eq!(first.project.dir, Path::new("/one"));
    let next = say(&mut bus, &first, "m", "not-ready", 2);
    assert!(
        told(&next).is_empty(),
        "the peer hears once a clone is left"
    );
    let second = one_run(&next);
    assert_eq!(second.project.dir, Path::new("/two"));
    assert_eq!(
        told(&say(&mut bus, &second, "m", "not-ready", 3)),
        [pair("m", "not-ready")]
    );
}

#[test]
fn a_failed_delivery_rests_its_directory_for_half_a_minute() {
    let mut bus = bus(&[("/one", "p")]);
    let crashed = one_run(&arrive(&mut bus, "mail", "m1", "p", 0));
    assert_eq!(
        told(&bus.ended(crashed.id, End::Failed, 10)),
        [pair("m1", "not-ready")]
    );
    let resting = arrive(&mut bus, "mail", "m2", "p", 20_000);
    assert!(runs(&resting).is_empty());
    assert_eq!(told(&resting), [pair("m2", "not-ready")]);

    let again = one_run(&arrive(&mut bus, "mail", "m3", "p", 30_010));
    assert_eq!(
        told(&say(&mut bus, &again, "m3", "received", 30_020)),
        [pair("m3", "received")]
    );

    // A release without the door is remembered by the delivery itself, so the directory does not rest.
    bus.ended(again.id, End::Done, 30_030);
    let old = one_run(&arrive(&mut bus, "mail", "m4", "p", 30_040));
    bus.ended(old.id, End::NoDoor, 30_050);
    one_run(&arrive(&mut bus, "mail", "m5", "p", 30_060));
}

#[test]
fn a_peer_over_its_rate_is_answered_queue_full() {
    let mut bus = bus(&[("/one", "p")]);
    for n in 0..100 {
        let taken = arrive(&mut bus, "mail", &format!("m{n}"), "p", 0);
        assert!(told(&taken).is_empty());
    }
    assert_eq!(
        told(&arrive(&mut bus, "mail", "over", "p", 0)),
        [pair("over", "queue-full")]
    );
    // Twenty a second come back.
    assert!(told(&arrive(&mut bus, "mail", "later", "p", 50)).is_empty());
}

#[test]
fn link_states_are_told_at_start_each_minute_and_on_change_the_latest_winning() {
    let mut bus = bus(&[("/one", "p")]);
    let start = one_run(&bus.tick(0));
    assert_eq!(start.channel, "broadcast");
    assert_eq!(start.items[0].body, json!({ "kind": "link", "up": false }));
    assert_eq!(start.items[0].from.as_deref(), Some("b"));

    // While that one runs, up and lost wait as one.
    assert!(runs(&bus.link("b", Some(1), 1)).is_empty());
    assert!(runs(&bus.link("b", None, 2)).is_empty());
    assert!(runs(&bus.link("b", Some(1), 3)).is_empty());
    let next = one_run(&bus.ended(start.id, End::Done, 4));
    assert_eq!(next.items.len(), 1);
    assert_eq!(next.items[0].body["up"], true);
    bus.ended(next.id, End::Done, 5);

    assert!(runs(&bus.tick(59_999)).is_empty());
    assert_eq!(one_run(&bus.tick(60_000)).items[0].body["up"], true);

    // A new process tells it afresh.
    let again = one_run(&self::bus(&[("/one", "p")]).tick(70_000));
    assert_eq!(again.items[0].body["up"], false);
}

#[test]
fn the_store_of_each_shared_project_is_told_to_compare_when_the_link_comes_up_or_the_peer_has_restarted_and_each_minute(
) {
    let mut bus = event_bus(&[("/one", "p")]);
    let events = |actions: &[Action]| -> Vec<Run> {
        runs(actions)
            .into_iter()
            .filter(|run| run.channel == "store-sync")
            .collect()
    };
    assert!(
        events(&bus.tick(0)).is_empty(),
        "nothing while the link is down"
    );
    let up = events(&bus.link("b", Some(1), 1));
    assert_eq!(dirs(&up), [Path::new("/one")]);
    assert_eq!(up[0].items[0].body, json!({ "kind": "link", "up": true }));
    assert_eq!(up[0].items[0].from.as_deref(), Some("b"));
    bus.ended(up[0].id, End::Done, 2);
    assert!(events(&bus.tick(59_000)).is_empty());
    let minute = events(&bus.tick(60_001));
    assert_eq!(minute.len(), 1);
    bus.ended(minute[0].id, End::Done, 60_002);

    // The peer restarted and came back before its old connection was dropped, so the link was never seen down.
    assert!(events(&bus.link("b", Some(1), 60_003)).is_empty());
    assert_eq!(
        dirs(&events(&bus.link("b", Some(2), 60_004))),
        [Path::new("/one")]
    );

    // A peer that takes no events has no store to compare with.
    let mut silent = self::bus(&[("/one", "p")]);
    assert!(events(&silent.link("b", Some(1), 1)).is_empty());
}

#[test]
fn a_waiting_event_of_a_machine_and_name_is_replaced_by_its_newer_one() {
    let mut bus = bus(&[("/one", "p")]);
    let said = |id: &str| Frame::Item {
        project: "p".to_owned(),
        item: Item {
            body: json!(id),
            ..item("broadcast", id, 0)
        },
    };
    let first = one_run(&bus.receive("b", said("s1"), 0));
    for id in ["s2", "s3"] {
        assert!(runs(&bus.receive("b", said(id), 1)).is_empty());
    }
    let next = one_run(&bus.ended(first.id, End::Done, 2));
    assert_eq!(delivered_ids(&next), ["s3"]);
}

/// A bus whose peer `b` lists `store-sync` in its hello.
fn event_bus(entries: &[(&str, &str)]) -> Bus {
    let mut bus = bus(entries);
    bus.hello("b", listed(&["mail", "broadcast", "store-sync"]), 0);
    bus
}

fn listed(channels: &[&str]) -> std::collections::BTreeSet<String> {
    channels.iter().map(|name| (*name).to_owned()).collect()
}

fn event(id: &str, catch_up: bool, at: u64) -> Item {
    Item {
        catch_up,
        deadline_ms: at + 60_000,
        ..item("store-sync", id, at)
    }
}

fn hand_in(bus: &mut Bus, item: Item, project: &str, now: u64) -> Vec<Action> {
    let frame = Frame::Item {
        project: project.to_owned(),
        item,
    };
    bus.receive("b", frame, now)
}

fn dirs(runs: &[Run]) -> Vec<&Path> {
    runs.iter().map(|run| run.project.dir.as_path()).collect()
}

#[test]
fn a_project_catching_up_keeps_a_send_window_and_holds_up_no_other_project() {
    let mut bus = event_bus(&[("/a", "a"), ("/b", "b")]);
    let mut sent = Vec::new();
    for n in 0..1_000 {
        sent.extend(sent_items(&bus.offer(
            Path::new("/a"),
            event(&format!("a{n}"), true, 0),
            0,
        )));
    }
    assert_eq!(sent.len(), EVENT_WINDOW, "nothing is confirmed yet");
    assert_eq!(
        sent_items(&bus.offer(Path::new("/b"), event("b0", false, 0), 0)),
        ["b0"],
        "at once, with 968 items of the other project waiting"
    );
    assert!(sent_items(&bus.tick(1_000)).is_empty());

    // A confirmed place takes the next one, no faster than the receiver allows.
    bus.confirmed("b", &Carried::Item("a0".to_owned()));
    assert_eq!(sent_items(&bus.tick(1_000)), [format!("a{EVENT_WINDOW}")]);
    let mut now = 1_000;
    let mut unconfirmed: Vec<String> = sent.split_off(1);
    unconfirmed.push(format!("a{EVENT_WINDOW}"));
    let mut total = EVENT_WINDOW + 1;
    while now < 59_000 {
        for id in unconfirmed.drain(..) {
            bus.confirmed("b", &Carried::Item(id));
        }
        now += 1_000;
        unconfirmed = sent_items(&bus.tick(now));
        assert!(unconfirmed.len() <= EVENT_WINDOW, "{}", unconfirmed.len());
        total += unconfirmed.len();
        let allowed = EVENT_WINDOW + 20 * (now as usize / 1_000);
        assert!(total <= allowed, "{total} sent by {now} ms");
    }
    assert_eq!(total, 1_000);
}

#[test]
fn a_place_in_the_send_window_frees_at_the_deadline_or_once_the_link_it_was_sent_over_is_gone() {
    // A peer that restarted, or whose link is lost, confirms nothing it was sent before.
    for gone in [Some(2), None] {
        let mut bus = event_bus(&[("/a", "a")]);
        bus.link("b", Some(1), 0);
        for n in 0..EVENT_WINDOW {
            bus.offer(Path::new("/a"), event(&format!("lost{n}"), false, 0), 0);
        }
        assert!(sent_items(&bus.offer(Path::new("/a"), event("next", false, 0), 0)).is_empty());
        let mut sent = sent_items(&bus.link("b", gone, 1_000));
        if gone.is_none() {
            assert!(sent.is_empty(), "nothing goes out on a lost link");
            sent = sent_items(&bus.hello("b", listed(&["store-sync"]), 2_000));
        }
        assert_eq!(sent, ["next"]);
    }

    let mut bus = event_bus(&[("/a", "a")]);
    for n in 0..EVENT_WINDOW {
        bus.offer(Path::new("/a"), event(&format!("lost{n}"), false, 0), 0);
    }
    assert!(
        sent_items(&bus.offer(Path::new("/a"), event("next", false, 30_000), 30_000)).is_empty()
    );
    assert_eq!(sent_items(&bus.tick(60_000)), ["next"]);
}

#[test]
fn projects_take_turns_on_one_link_and_events_never_overfill_its_queue() {
    let names: Vec<String> = (0..8).map(|n| format!("/p{n}")).collect();
    let entries: Vec<(&str, &str)> = names.iter().map(|d| (d.as_str(), d.as_str())).collect();
    let mut bus = bus(&entries);
    for name in &names {
        for n in 0..EVENT_WINDOW {
            bus.offer(Path::new(name), event(&format!("{name}-{n}"), true, 0), 0);
        }
    }
    let first = sent_items(&bus.hello("b", listed(&["store-sync"]), 0));
    assert_eq!(first.len(), channel("store-sync").unwrap().peer_queue);
    let heads: Vec<&str> = first[..8].iter().map(|id| &id[..3]).collect();
    assert_eq!(heads, names, "one of each in turn");
    assert_eq!(first[8], "/p0-1");
}

#[test]
fn in_one_project_new_events_go_before_those_catching_up() {
    let mut bus = bus(&[("/a", "a")]);
    for (id, catch_up) in [("old1", true), ("old2", true), ("new", false)] {
        bus.offer(Path::new("/a"), event(id, catch_up, 0), 0);
    }
    assert_eq!(
        sent_items(&bus.hello("b", listed(&["store-sync"]), 0)),
        ["new", "old1", "old2"]
    );

    let first = one_run(&hand_in(&mut bus, event("c0", true, 0), "a", 0));
    assert!(runs(&hand_in(&mut bus, event("c1", true, 0), "a", 0)).is_empty());
    assert!(runs(&hand_in(&mut bus, event("n1", false, 0), "a", 0)).is_empty());
    let next = one_run(&bus.ended(first.id, End::Done, 1));
    let ids: Vec<&str> = next.items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["n1", "c1"]);
}

#[test]
fn items_catching_up_never_fill_the_room_of_new_ones_or_of_other_channels() {
    let mut bus = event_bus(&[("/a", "a")]);
    let cap = channel("store-sync").unwrap().peer_queue;
    let running = one_run(&hand_in(&mut bus, event("run", true, 0), "a", 0));
    for n in 0..2_000 {
        hand_in(&mut bus, event(&format!("c{n}"), true, 0), "a", n * 50);
    }
    let now = 100_000;
    hand_in(&mut bus, event("new", false, now), "a", now);
    let next = one_run(&bus.ended(running.id, End::Done, now));
    assert_eq!(next.items[0].id, "new");
    assert!(cap < 2_000);

    // The allowance the events used up is theirs alone.
    let mut bus = event_bus(&[("/a", "a"), ("/b", "b")]);
    for n in 0..200 {
        hand_in(&mut bus, event(&format!("c{n}"), true, 0), "a", 0);
    }
    let mail = arrive(&mut bus, "mail", "m", "a", 0);
    assert!(told(&mail).is_empty());
    assert_eq!(one_run(&mail).channel, "mail");
    assert_eq!(
        one_run(&arrive(&mut bus, "broadcast", "n", "a", 0)).channel,
        "broadcast"
    );
    assert_eq!(
        one_run(&hand_in(&mut bus, event("e", false, 0), "b", 0))
            .project
            .dir,
        Path::new("/b")
    );
}

#[test]
fn events_have_a_delivery_of_their_own_for_each_directory() {
    let entries: Vec<(String, String)> = (0..5)
        .map(|n| (format!("/d{n}"), format!("p{n}")))
        .collect();
    let entries: Vec<(&str, &str)> = entries
        .iter()
        .map(|(d, p)| (d.as_str(), p.as_str()))
        .collect();
    let mut bus = event_bus(&entries);
    for n in 0..4 {
        one_run(&arrive(
            &mut bus,
            "mail",
            &format!("m{n}"),
            &format!("p{n}"),
            0,
        ));
    }
    let first = one_run(&hand_in(&mut bus, event("e0", false, 0), "p0", 0));
    assert_eq!(first.channel, "store-sync");
    assert!(runs(&hand_in(&mut bus, event("e1", false, 0), "p0", 0)).is_empty());
    assert_eq!(
        one_run(&hand_in(&mut bus, event("e2", false, 0), "p1", 0))
            .project
            .dir,
        Path::new("/d1")
    );
    // No mail slot is taken by them.
    assert!(runs(&arrive(&mut bus, "mail", "m4", "p4", 0)).is_empty());
    assert_eq!(
        one_run(&bus.ended(first.id, End::Done, 1)).items[0].id,
        "e1"
    );
}

#[test]
fn an_item_reaches_the_clone_it_names_and_else_every_clone() {
    let mut bus = Bus::new();
    let clone = |dir: &str, id: Option<&str>| Project {
        clone: id.map(str::to_owned),
        ..project(dir, "p")
    };
    bus.set_world(
        vec![clone("/one", Some("c1")), clone("/two", Some("c2"))],
        vec![peer("b", &["p"])],
    );
    let every = runs(&hand_in(&mut bus, event("e1", false, 0), "p", 0));
    assert_eq!(dirs(&every), [Path::new("/one"), Path::new("/two")]);
    for run in every {
        bus.ended(run.id, End::Done, 1);
    }

    let named = Item {
        to_clone: Some("c2".to_owned()),
        clone: Some("theirs".to_owned()),
        ..event("e2", false, 1)
    };
    let run = one_run(&hand_in(&mut bus, named, "p", 1));
    assert_eq!(run.project.dir, Path::new("/two"));
    assert_eq!(run.items[0].clone.as_deref(), Some("theirs"));
    bus.ended(run.id, End::Done, 2);

    let gone = Item {
        to_clone: Some("c3".to_owned()),
        ..event("e3", false, 2)
    };
    assert!(runs(&hand_in(&mut bus, gone, "p", 2)).is_empty());

    // A directory that has not said which clone it is may be the one named.
    bus.set_world(
        vec![clone("/one", Some("c1")), clone("/two", None)],
        vec![peer("b", &["p"])],
    );
    let unknown = Item {
        to_clone: Some("c3".to_owned()),
        ..event("e4", false, 3)
    };
    assert_eq!(
        one_run(&hand_in(&mut bus, unknown, "p", 3)).project.dir,
        Path::new("/two")
    );

    // A clone id is the sender's word and grants nothing.
    let claimed = Item {
        clone: Some("c1".to_owned()),
        ..event("e5", false, 3)
    };
    assert!(runs(&hand_in(&mut bus, claimed, "unshared", 3)).is_empty());
}

#[test]
fn an_answer_says_which_clone_gave_it() {
    let mut bus = Bus::new();
    let here = Project {
        clone: Some("c1".to_owned()),
        ..project("/one", "p")
    };
    bus.set_world(vec![here], vec![peer("b", &["p"])]);
    let run = one_run(&arrive(&mut bus, "mail", "m", "p", 0));
    let said = say(&mut bus, &run, "m", "received", 1);
    let Some(Action::Send {
        frame: frame @ Frame::Answer { clone, .. },
        ..
    }) = said.first()
    else {
        panic!("{said:?}");
    };
    assert_eq!(clone.as_deref(), Some("c1"));

    bus.offer(Path::new("/one"), item("mail", "out", 2), 2);
    let mut back = frame.clone();
    if let Frame::Answer { answer, .. } = &mut back {
        answer.id = "out".to_owned();
    }
    let delivered = one_run(&bus.receive("b", back, 3));
    assert_eq!(delivered.items[0].clone.as_deref(), Some("c1"));
}

#[test]
fn a_peer_that_does_not_list_events_is_sent_none() {
    let mut bus = bus(&[("/a", "a")]);
    bus.hello("b", listed(&["mail", "broadcast"]), 0);
    assert!(sent_items(&bus.offer(Path::new("/a"), event("e1", false, 0), 0)).is_empty());
    assert_eq!(
        sent_items(&bus.offer(Path::new("/a"), item("broadcast", "n", 0), 0)),
        ["n"]
    );
    assert_eq!(
        sent_items(&bus.offer(Path::new("/a"), item("mail", "m", 0), 0)),
        ["m"]
    );
    assert_eq!(
        sent_items(&bus.hello("b", listed(&["store-sync"]), 1)),
        ["e1"],
        "a newer bus takes what still waits"
    );
    bus.link("b", Some(1), 1);
    bus.link("b", None, 2);
    assert!(sent_items(&bus.offer(Path::new("/a"), event("e2", false, 2), 2)).is_empty());
}

#[test]
fn a_frame_without_a_clone_is_still_read_and_the_largest_events_item_fits_one() {
    let old = r#"{"frame":"item","project":"p","item":{"v":1,"id":"m","channel":"mail","createdAtMs":1,"deadlineMs":2,"body":{}}}"#;
    let Ok(Frame::Item { item, .. }) = serde_json::from_str::<Frame>(old) else {
        panic!("not read");
    };
    assert_eq!(
        (item.clone, item.to_clone, item.catch_up),
        (None, None, false)
    );

    let row = channel("store-sync").unwrap();
    let id = "f".repeat(64);
    let frame = Frame::Item {
        project: id.clone(),
        item: Item {
            to: Some(id.clone()),
            clone: Some(id.clone()),
            to_clone: Some(id.clone()),
            body: json!("x".repeat(row.max_bytes - 2)),
            ..event(&id, true, u64::MAX / 2)
        },
    };
    assert!(serde_json::to_vec(&frame).unwrap().len() <= 65_536);
}

#[test]
fn events_of_a_project_the_peer_does_not_have_are_never_sent_to_it() {
    let mut bus = bus(&[("/a", "a"), ("/b", "b")]);
    bus.set_world(
        vec![project("/a", "a"), project("/b", "b")],
        vec![peer("b", &["a"])],
    );
    bus.hello("b", listed(&["store-sync"]), 0);
    let unshared = bus.offer(Path::new("/b"), event("of-b", false, 0), 0);
    assert!(sent_items(&unshared).is_empty());
    assert!(
        sent_items(&bus.tick(1_000)).is_empty(),
        "nor held for later"
    );
    let shared = bus.offer(Path::new("/a"), event("of-a", false, 1_000), 1_000);
    assert_eq!(sent_items(&shared), ["of-a"]);
}

/// Two machines `a` and `b` that share project `p`, and the frames between them.
fn pair_of_buses() -> (Bus, Bus) {
    let (mut a, mut b) = (Bus::new(), Bus::new());
    a.set_world(vec![project("/a", "p")], vec![peer("b", &["p"])]);
    b.set_world(vec![project("/b", "p")], vec![peer("a", &["p"])]);
    a.link("b", Some(1), 0);
    b.link("a", Some(1), 0);
    (a, b)
}

fn frames(actions: &[Action]) -> Vec<Frame> {
    actions
        .iter()
        .filter_map(|action| match action {
            Action::Send { frame, .. } => Some(frame.clone()),
            _ => None,
        })
        .collect()
}

fn asked(id: &str) -> Item {
    Item {
        to: Some("b".to_owned()),
        deadline_ms: 600_000,
        ..item("fleet-query", id, 0)
    }
}

/// `a` asks, `b` starts its receiver.
fn serving(a: &mut Bus, b: &mut Bus, id: &str) -> Run {
    let sent = frames(&a.offer(Path::new("/a"), asked(id), 0));
    let run = one_run(&b.receive("a", sent[0].clone(), 0));
    a.confirmed("b", &sent[0].carried());
    run
}

fn line(id: &str, word: &str, body: u32) -> Reply {
    Reply {
        answer: Answer {
            id: id.to_owned(),
            answer: word.to_owned(),
            code: None,
        },
        body: Some(json!(body)),
    }
}

/// `(answer, body)` of the reply items handed to the caller's component.
fn heard(actions: &[Action]) -> Vec<(String, Option<u64>)> {
    runs(actions)
        .iter()
        .flat_map(|run| &run.items)
        .filter_map(|item| {
            Some((
                item.body["answer"].as_str()?.to_owned(),
                item.body["body"].as_u64(),
            ))
        })
        .collect()
}

fn told_of(word: &str) -> (String, Option<u64>) {
    (word.to_owned(), None)
}

#[test]
fn the_parts_of_a_reply_reach_the_caller_in_order_and_once_though_frames_are_lost_and_late() {
    let (mut a, mut b) = pair_of_buses();
    let run = serving(&mut a, &mut b, "q");
    let first = frames(&b.answered(run.id, line("q", "part", 1), 1));
    let second = frames(&b.answered(run.id, line("q", "part", 2), 2));
    let last = frames(&b.answered(run.id, line("q", "done", 3), 3));
    assert!(runs(&a.receive("b", last[0].clone(), 4)).is_empty());
    assert!(runs(&a.receive("b", second[0].clone(), 5)).is_empty());
    // The first was lost; it is sent again until confirmed.
    let again = frames(&b.tick(3_000));
    assert!(again.contains(&first[0]), "{again:?}");
    let delivered = a.receive("b", first[0].clone(), 3_001);
    let run = one_run(&delivered);
    assert_eq!(
        heard(&delivered),
        [
            ("part".to_owned(), Some(1)),
            ("part".to_owned(), Some(2)),
            ("done".to_owned(), Some(3))
        ]
    );
    assert_eq!(run.items[0].body["id"], "q");
    a.ended(run.id, End::Done, 3_002);
    assert!(runs(&a.receive("b", first[0].clone(), 3_003)).is_empty());
}

#[test]
fn a_cancelled_call_is_answered_cancelled_its_receiver_stopped_and_never_served_again() {
    let (mut a, mut b) = pair_of_buses();
    let call = frames(&a.offer(Path::new("/a"), asked("q"), 0));
    let run = one_run(&b.receive("a", call[0].clone(), 0));
    let cancel = Item {
        cancels: Some("q".to_owned()),
        ..asked("cancel-q")
    };
    let mut actions = a.offer(Path::new("/a"), cancel, 1);
    assert_eq!(heard(&actions), [told_of("cancelled")]);
    actions.extend(a.tick(2));
    let told = frames(&actions);
    let stopped = b.receive("a", told[0].clone(), 3);
    assert!(stopped.contains(&Action::Stop(run.id)), "{stopped:?}");
    assert!(frames(&b.answered(run.id, line("q", "part", 1), 4)).is_empty());
    b.ended(run.id, End::Done, 5);
    assert!(runs(&b.receive("a", call[0].clone(), 6)).is_empty());
}

#[test]
fn a_link_lost_briefly_loses_nothing_and_lost_for_long_ends_both_sides() {
    let (mut a, mut b) = pair_of_buses();
    let run = serving(&mut a, &mut b, "q");
    for bus in [(&mut a, "b"), (&mut b, "a")] {
        bus.0.link(bus.1, Some(1), 0);
        bus.0.link(bus.1, None, 1_000);
    }
    let part = frames(&b.answered(run.id, line("q", "part", 1), 2_000));
    assert!(heard(&a.tick(10_000))
        .iter()
        .all(|(word, _)| word != "unreachable"));
    a.link("b", Some(1), 11_000);
    b.link("a", Some(1), 11_000);
    let delivered = a.receive("b", part[0].clone(), 11_001);
    assert_eq!(heard(&delivered), [("part".to_owned(), Some(1))]);
    for run in runs(&delivered) {
        a.ended(run.id, End::Done, 11_002);
    }

    a.link("b", None, 20_000);
    b.link("a", None, 20_000);
    let gone = a.tick(35_000);
    assert!(
        heard(&gone).contains(&told_of("unreachable")),
        "{:?}",
        heard(&gone)
    );
    assert!(b.tick(35_000).contains(&Action::Stop(run.id)));
}

#[test]
fn a_machine_whose_bus_has_no_such_channel_is_not_sent_the_call_and_the_caller_hears_at_once() {
    let (mut a, _) = pair_of_buses();
    let old = ["mail", "notice", "status", "store-sync"];
    a.hello("b", old.iter().map(|name| (*name).to_owned()).collect(), 0);
    let actions = a.offer(Path::new("/a"), asked("q"), 1);
    assert!(sent_items(&actions).is_empty());
    assert_eq!(heard(&actions), [told_of("unknown-channel")]);
}

#[test]
fn a_reply_over_its_limits_or_past_its_deadline_ends_the_call() {
    let (mut a, mut b) = pair_of_buses();
    let run = serving(&mut a, &mut b, "q");
    let long = Reply {
        body: Some(json!("x".repeat(40_000))),
        ..line("q", "part", 0)
    };
    let actions = b.answered(run.id, long, 1);
    assert!(actions.contains(&Action::Stop(run.id)));
    assert!(
        matches!(&frames(&actions)[..], [Frame::Reply { answer, .. }] if answer == "too-large")
    );

    let run = serving(&mut a, &mut b, "r");
    for part in 0..256 {
        b.answered(run.id, line("r", "part", part), 2);
    }
    let over = b.answered(run.id, line("r", "part", 256), 2);
    assert!(matches!(&frames(&over)[..], [Frame::Reply { answer, .. }] if answer == "queue-full"));

    serving(&mut a, &mut b, "s");
    assert!(heard(&a.tick(600_000)).contains(&told_of("expired")));
}

#[test]
fn a_reply_nobody_waits_for_is_answered_with_a_cancel() {
    let (mut a, mut b) = pair_of_buses();
    let run = serving(&mut a, &mut b, "q");
    let part = frames(&b.answered(run.id, line("q", "part", 1), 1));
    let (mut restarted, _) = pair_of_buses();
    let actions = restarted.receive("b", part[0].clone(), 2);
    assert!(matches!(&frames(&actions)[..], [Frame::Cancel { id, .. }] if id == "q"));
}

fn named(channel: &str, id: &str, name: &str, project: &str) -> Frame {
    Frame::Item {
        project: project.to_owned(),
        item: Item {
            name: Some(name.to_owned()),
            ..item(channel, id, 0)
        },
    }
}

fn delivered_ids(run: &Run) -> Vec<&str> {
    run.items.iter().map(|item| item.id.as_str()).collect()
}

#[test]
fn waiting_events_merge_by_machine_project_and_name_and_no_name_overwrites_another() {
    let mut bus = bus(&[("/one", "p")]);
    let first = one_run(&bus.receive("b", named("broadcast", "n0", "x.start", "p"), 0));
    for (id, name) in [("n1", "x.moved"), ("n2", "x.answered"), ("n3", "x.moved")] {
        assert!(runs(&bus.receive("b", named("broadcast", id, name, "p"), 1)).is_empty());
    }
    let next = one_run(&bus.ended(first.id, End::Done, 2));
    assert_eq!(delivered_ids(&next), ["n2", "n3"]);

    // Each project waits apart, so the same name of two projects is two events.
    let mut bus = self::bus(&[("/one", "p"), ("/two", "q")]);
    let busy = [("s0", "p"), ("t0", "q")].map(|(id, project)| {
        one_run(&bus.receive("b", named("broadcast", id, "x.first", project), 0))
    });
    for (id, name, project) in [
        ("s1", "x.load", "p"),
        ("s2", "x.load", "q"),
        ("s3", "x.health", "p"),
        ("s4", "x.load", "p"),
    ] {
        bus.receive("b", named("broadcast", id, name, project), 1);
    }
    let mut seen = Vec::new();
    for run in busy {
        for next in runs(&bus.ended(run.id, End::Done, 2)) {
            seen.extend(delivered_ids(&next).into_iter().map(str::to_owned));
        }
    }
    seen.sort();
    assert_eq!(seen, ["s2", "s3", "s4"]);
}

#[test]
fn what_happens_to_each_name_is_counted() {
    let mut bus = bus(&[("/one", "p")]);
    let offered = Item {
        name: Some("x.said".to_owned()),
        ..item("broadcast", "o", 0)
    };
    bus.offer(Path::new("/one"), offered, 0);
    let run = one_run(&bus.receive("b", named("broadcast", "n", "x.heard", "p"), 1));
    let filtered = Answer {
        id: "n".to_owned(),
        answer: "done".to_owned(),
        code: Some("filtered".to_owned()),
    };
    bus.answered(run.id, filtered, 2);
    bus.ended(run.id, End::Done, 3);
    let run = one_run(&bus.receive("b", named("broadcast", "m", "x.heard", "p"), 4));
    bus.ended(run.id, End::Failed, 5);
    let counts = bus.counts();
    assert_eq!((counts["x.said"].sent, counts["x.said"].delivered), (1, 0));
    let heard = counts["x.heard"];
    assert_eq!(
        (heard.filtered, heard.failed, heard.delivered, heard.last_ms),
        (1, 1, 0, 5)
    );
}

#[test]
fn a_call_not_yet_confirmed_reaches_the_receiver_again_with_its_id_after_its_bus_restarts() {
    let (mut a, mut b) = pair_of_buses();
    let call = frames(&a.offer(Path::new("/a"), asked("q"), 0));
    let first = one_run(&b.receive("a", call[0].clone(), 0));
    // The confirmation is lost and the bus of `b` restarts, so it remembers nothing.
    let (_, mut restarted) = pair_of_buses();
    let again = frames(&a.tick(2_000));
    let resent = again
        .iter()
        .find(|frame| matches!(frame, Frame::Item { .. }))
        .unwrap();
    let second = one_run(&restarted.receive("a", resent.clone(), 2_000));
    assert_eq!(delivered_ids(&second), delivered_ids(&first));
    assert_eq!(second.items[0].body, first.items[0].body);
}

#[test]
fn any_query_channel_of_the_table_behaves_as_one_whatever_its_name() {
    let mut table: Vec<_> = fgos_message_bus::item::channels().to_vec();
    let mut other = channel("fleet-query").unwrap().clone();
    other.name = "other-query".to_owned();
    table.push(other);
    let table: &'static [_] = table.leak();
    let (mut a, mut b) = (Bus::with_channels(table), Bus::with_channels(table));
    a.set_world(vec![project("/a", "p")], vec![peer("b", &["p"])]);
    b.set_world(vec![project("/b", "p")], vec![peer("a", &["p"])]);
    a.link("b", Some(1), 0);
    let asked = Item {
        channel: "other-query".to_owned(),
        ..asked("q")
    };
    let call = frames(&a.offer(Path::new("/a"), asked, 0));
    let run = one_run(&b.receive("a", call[0].clone(), 0));
    let reply = frames(&b.answered(run.id, line("q", "done", 7), 1));
    assert_eq!(
        heard(&a.receive("b", reply[0].clone(), 2)),
        [("done".to_owned(), Some(7))]
    );
}

#[test]
fn an_older_machine_is_sent_no_event_and_still_gets_what_carries_the_facts() {
    let mut bus = bus(&[("/a", "a")]);
    let old = ["mail", "notice", "status", "store-sync"];
    bus.hello("b", listed(&old), 0);
    // An event only hastens: what it says travels in the Store's events and in mail, which the old machine still takes.
    let moved = Item {
        name: Some("land.main-moved".to_owned()),
        ..item("broadcast", "n", 0)
    };
    assert!(sent_items(&bus.offer(Path::new("/a"), moved, 0)).is_empty());
    assert_eq!(
        sent_items(&bus.offer(Path::new("/a"), event("e1", false, 0), 0)),
        ["e1"]
    );
    assert_eq!(
        sent_items(&bus.offer(Path::new("/a"), item("mail", "m", 0), 0)),
        ["m"]
    );
    // What the old machine says on the channels this release no longer has is answered, never run.
    let actions = arrive(&mut bus, "notice", "old", "a", 1);
    assert!(runs(&actions).is_empty());
    assert_eq!(told(&actions), [pair("old", "unknown-channel")]);
}

#[test]
fn a_hung_receiver_does_not_block_the_next_delivery_and_loses_no_event() {
    let row = channel("broadcast").unwrap();
    let mut bus = bus(&[("/one", "p")]);
    let stops = |actions: &[Action]| -> Vec<u64> {
        actions
            .iter()
            .filter_map(|action| match action {
                Action::Stop(run) => Some(*run),
                _ => None,
            })
            .collect()
    };
    // Never says `began`: stopped at the limit, not done, and run again with what arrived meanwhile.
    let hung = one_run(&bus.receive("b", named("broadcast", "a", "x.load", "p"), 0));
    bus.receive("b", named("broadcast", "b", "x.moved", "p"), 1);
    assert_eq!(stops(&bus.tick(row.limit_ms)), [hung.id]);
    let next = one_run(&bus.ended(hung.id, End::Done, row.limit_ms + 1));
    // The bus's own link report shares the channel.
    let sent = |run: &Run| {
        let mut ids: Vec<String> = delivered_ids(run).into_iter().map(str::to_owned).collect();
        ids.retain(|id| !id.starts_with("link-"));
        ids
    };
    assert_eq!(sent(&next), ["b", "a"]);

    // Said `began` and hangs: the next pass starts beside it after the limit, and it is stopped at the long one.
    let began_at = row.limit_ms + 1;
    say(&mut bus, &next, "b", "began", began_at);
    assert!(runs(&bus.receive("b", named("broadcast", "c", "x.other", "p"), began_at)).is_empty());
    let beside = bus.tick(began_at + row.limit_ms);
    assert!(stops(&beside).is_empty());
    assert_eq!(sent(&one_run(&beside)), ["c"]);
    let late = bus.tick(began_at + row.begun_limit_ms);
    assert!(stops(&late).contains(&next.id));
}

#[test]
fn a_call_to_a_machine_that_is_not_connected_is_unreachable_at_once() {
    let mut never = Bus::new();
    never.set_world(vec![project("/a", "p")], vec![peer("b", &["p"])]);
    let (mut lost, _) = pair_of_buses();
    lost.link("b", None, 1);
    for (mut bus, channel) in [(never, "fleet-query"), (lost, "fleet-command")] {
        let call = Item {
            channel: channel.to_owned(),
            ..asked("q")
        };
        let actions = bus.offer(Path::new("/a"), call, 2);
        assert!(sent_items(&actions).is_empty());
        assert_eq!(heard(&actions), [told_of("unreachable")]);
    }
}

#[test]
fn a_late_resend_and_a_queued_call_expire_with_the_sender() {
    let (mut a, mut b) = pair_of_buses();
    let call = |id: &str| Item {
        channel: "fleet-command".to_owned(),
        deadline_ms: 30_000,
        ..asked(id)
    };
    // Four calls take every slot of the receiver.
    let busy: Vec<Run> = ["1", "2", "3", "4"]
        .iter()
        .map(|id| {
            let sent = frames(&a.offer(Path::new("/a"), call(id), 0));
            a.confirmed("b", &sent[0].carried());
            one_run(&b.receive("a", sent[0].clone(), 0))
        })
        .collect();
    // The first frame of the fifth is lost; the resend arrives near the sender's deadline.
    a.offer(Path::new("/a"), call("late"), 0);
    let again = frames(&a.tick(28_000));
    let resent = again
        .iter()
        .find(|frame| matches!(frame, Frame::Item { .. }))
        .unwrap();
    // The receiver's clock is its own.
    assert!(runs(&b.receive("a", resent.clone(), 100_000)).is_empty());
    let freed = b.ended(busy[0].id, End::Done, 102_000);
    assert!(
        runs(&freed).is_empty(),
        "a call past its deadline is not started"
    );
    assert!(frames(&b.tick(102_000)).iter().any(|frame| matches!(
        frame,
        Frame::Reply { id, answer, .. } if id == "late" && answer == "expired"
    )));
}

#[test]
fn a_running_call_expires_on_the_receiver_though_no_cancel_arrives() {
    let (mut a, mut b) = pair_of_buses();
    let short = |id: &str| Item {
        deadline_ms: 1_000,
        ..asked(id)
    };
    let mut start = |id: &str| {
        let sent = frames(&a.offer(Path::new("/a"), short(id), 0));
        one_run(&b.receive("a", sent[0].clone(), 0))
    };
    let (run, late) = (start("q"), start("r"));
    // An answer past the deadline that beats the tick is not sent on.
    let answered = b.answered(late.id, line("r", "done", 1), 1_000);
    assert!(matches!(&frames(&answered)[..], [Frame::Reply { answer, .. }] if answer == "expired"));

    let ticked = b.tick(1_000);
    assert!(ticked.contains(&Action::Stop(run.id)));
    assert!(frames(&ticked).iter().any(|frame| matches!(
        frame,
        Frame::Reply { id, answer, .. } if id == "q" && answer == "expired"
    )));
    assert!(frames(&b.answered(run.id, line("q", "done", 1), 1_500)).is_empty());
}

#[test]
fn a_delivery_ended_at_the_deadline_is_expired_and_cools_nothing() {
    let (mut a, mut b) = pair_of_buses();
    let start = |a: &mut Bus, b: &mut Bus, id: &str, now_ms: u64| {
        let short = Item {
            deadline_ms: now_ms + 1_000,
            ..asked(id)
        };
        let sent = frames(&a.offer(Path::new("/a"), short, now_ms));
        one_run(&b.receive("a", sent[0].clone(), now_ms))
    };
    // The delivery's own limit can end it before the tick, and the tick can stop it before its end is heard.
    let first = start(&mut a, &mut b, "q", 0);
    let ended = b.ended(first.id, End::Failed, 1_000);
    assert!(matches!(&frames(&ended)[..], [Frame::Reply { answer, .. }] if answer == "expired"));

    let second = start(&mut a, &mut b, "r", 1_000);
    b.tick(2_000);
    b.ended(second.id, End::Failed, 2_000);

    // A final answer past the deadline still stops its delivery, whose failed end then says nothing either.
    let third = start(&mut a, &mut b, "s", 2_000);
    let answered = b.answered(third.id, line("s", "done", 1), 3_000);
    assert!(answered.contains(&Action::Stop(third.id)));
    b.ended(third.id, End::Failed, 3_000);

    start(&mut a, &mut b, "t", 3_000);
}

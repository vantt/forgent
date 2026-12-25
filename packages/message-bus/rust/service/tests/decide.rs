//! The service rules, with the clock passed in and the link stood in by the frames the bus asks to send.

use fgos_message_bus::decide::{Action, Bus, Carried, End, Frame, Peer, Project, Run, PEER_QUEUE};
use fgos_message_bus::item::{Answer, Item};
use serde_json::json;
use std::path::{Path, PathBuf};

fn project(dir: &str, id: &str) -> Project {
    Project {
        dir: PathBuf::from(dir),
        id: id.to_owned(),
        env: Default::default(),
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
        v: 1,
        id: id.to_owned(),
        channel: channel.to_owned(),
        to: (channel == "mail").then(|| "b".to_owned()),
        from: None,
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
            Action::Send { .. } => None,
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
    assert!(runs(&arrive(&mut bus, "notice", "n", "q", 0)).is_empty());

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
        let run = one_run(&arrive(&mut bus, "notice", id, id, 0));
        say(&mut bus, &run, id, "began", 1);
        assert!(runs(&arrive(&mut bus, "notice", "again", id, 2)).is_empty());
    }
    // The first mail takes five seconds; the others pass it.
    let slow = one_run(&arrive(&mut bus, "mail", "slow", "a", 10));
    let quick = one_run(&arrive(&mut bus, "mail", "quick", "b", 20));
    assert_eq!(
        told(&say(&mut bus, &quick, "quick", "received", 30)),
        [pair("quick", "received")]
    );
    assert_eq!(
        one_run(&arrive(&mut bus, "status", "s", "a", 40)).channel,
        "status"
    );
    assert_eq!(
        told(&say(&mut bus, &slow, "slow", "received", 5_010)),
        [pair("slow", "received")]
    );
}

#[test]
fn many_notices_make_one_run_before_it_began_and_one_more_after() {
    let mut bus = bus(&[("/one", "p")]);
    let first = one_run(&arrive(&mut bus, "notice", "n0", "p", 0));
    for n in 1..10 {
        assert!(runs(&arrive(&mut bus, "notice", &format!("n{n}"), "p", n)).is_empty());
    }
    assert!(runs(&bus.ended(first.id, End::Done, 100)).is_empty());

    let second = one_run(&arrive(&mut bus, "notice", "m0", "p", 200));
    say(&mut bus, &second, "m0", "began", 201);
    for n in 1..11 {
        assert!(runs(&arrive(&mut bus, "notice", &format!("m{n}"), "p", 201 + n)).is_empty());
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
        let run = one_run(&arrive(&mut bus, "notice", &format!("n{at}"), "p", at));
        bus.ended(run.id, End::Done, at + 1);
    }
    assert!(runs(&arrive(&mut bus, "notice", "fourth", "p", 300)).is_empty());
    assert!(runs(&bus.tick(5_199)).iter().all(|r| r.channel != "notice"));
    let due = runs(&bus.tick(5_200));
    assert!(due.iter().any(|r| r.items[0].id == "fourth"), "{due:?}");
}

#[test]
fn mail_tries_each_clone_and_a_notice_goes_to_every_one() {
    let mut bus = bus(&[("/one", "p"), ("/two", "p")]);
    let notices = runs(&arrive(&mut bus, "notice", "n", "p", 0));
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
    assert_eq!(start.channel, "status");
    assert_eq!(start.items[0].body, json!({ "kind": "link", "up": false }));
    assert_eq!(start.items[0].from.as_deref(), Some("b"));

    // While that one runs, up and lost wait as one.
    assert!(runs(&bus.link("b", true, 1)).is_empty());
    assert!(runs(&bus.link("b", false, 2)).is_empty());
    assert!(runs(&bus.link("b", true, 3)).is_empty());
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
fn a_waiting_status_of_a_machine_is_replaced_by_its_newer_one() {
    let mut bus = bus(&[("/one", "p")]);
    let first = one_run(&arrive(&mut bus, "status", "s1", "p", 0));
    for id in ["s2", "s3"] {
        assert!(runs(&arrive(&mut bus, "status", id, "p", 1)).is_empty());
    }
    let next = one_run(&bus.ended(first.id, End::Done, 2));
    let ids: Vec<&str> = next.items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["s3"]);
}

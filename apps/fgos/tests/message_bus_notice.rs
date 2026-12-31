//! Notices and status over the whole path on one machine: what a `land` or an answered question on one machine
//! starts on the other, how many runs many notices cause, and what reaches the other machine's register.
#![cfg(target_os = "linux")]

mod message_bus_world;

use fgos_fgosd::files::Machine;
use fgos_holder_lock::{Acquire, Mode, Wait};
use fgos_message_bus::outbox::{submit, Outbox};
use message_bus_world::*;
use serde_json::{json, Value};
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[test]
fn bus_child() {
    bus_child_body();
}

/// A world whose second machine runs the watcher. Both checkouts hold a plan a question can name.
fn watching(tag: &str) -> World {
    let world = World::new(tag, json!({}));
    world.b.global_config("watcher:\n  enabled: true\n");
    for host in [&world.a, &world.b] {
        let plan = host.main().join("plans/p");
        std::fs::create_dir_all(&plan).unwrap();
        std::fs::write(plan.join("plan.md"), "plan\n").unwrap();
    }
    world
}

const QUESTION: &str = r#"{"stage":"planning","headline":"Which store do we use?","blocks":"plan p phase 3","parts":{"what":"choose a store","cause":"two stores exist","options":[{"label":"keep both","does":"d","gain":"g","harm":"h","cost":"c"},{"label":"fold into one","does":"d","gain":"g","harm":"h","cost":"c","recommended":true}],"recommendation":"fold into one","default":"fold into one after two days","scope":{"allows":"one store for this plan","forbids":"changing other plans"}}}"#;

/// Asks and answers a question on `host`, on the owner's word; returns the id and when the answer was given.
fn answer_a_question(host: &Host) -> (String, u64) {
    let asked = host.ok_with(
        &["questions", "ask", "--ref", "plan:p", "--input", "-"],
        QUESTION,
    );
    let id = String::from_utf8(asked.stdout).unwrap().trim().to_owned();
    let answered = now_ms();
    host.ok(&[
        "questions",
        "answer",
        &id,
        "--option",
        "A",
        "--on-word-of",
        "the owner's chat",
    ]);
    (id, answered)
}

/// The first tick a notice began on `host` after the `seen` ones.
fn next_tick(host: &Host, seen: usize) -> u64 {
    eventually("a tick", Duration::from_secs(30), || {
        host.ticks_begun().get(seen).copied()
    })
}

/// Takes the lock file at `path`, as the program that holds that lock does; `None` while another holds it.
fn try_lock(path: &Path) -> Option<fgos_holder_lock::Handle> {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let resource = fgos_holder_lock::Resource::new("message-bus-test", path);
    match fgos_holder_lock::acquire(&resource, Mode::Ex, Wait::Try, 0) {
        Acquire::Acquired(handle) => Some(handle),
        _ => None,
    }
}

/// Starts the watcher tick as the scheduler does and holds it while it holds the watcher's lock: the state file it
/// reads right after taking the lock is a pipe, so it waits there until the returned writer is released, however
/// long the test takes to look. Every other job of the table is kept from starting by holding its job lock, as a run
/// of it would.
fn held_scheduled_tick(host: &Host) -> HeldTick {
    let locks = host.main().join(".fgos/locks");
    let jobs = host.ok(&["scheduler", "jobs", "--json"]);
    let jobs: Value = serde_json::from_slice(&jobs.stdout).unwrap();
    let _others: Vec<_> = jobs["data"]["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|job| job["name"].as_str())
        .filter(|name| *name != "detect")
        .map(|name| try_lock(&locks.join(format!("scheduler-job-{name}.lock"))).unwrap())
        .collect();
    let state = host.main().join(".fgos/runtime/watcher/state.json");
    std::fs::create_dir_all(state.parent().unwrap()).unwrap();
    let _ = std::fs::remove_file(&state);
    assert!(Command::new("mkfifo")
        .arg(&state)
        .status()
        .unwrap()
        .success());
    let pulse = host.ok(&["scheduler", "pulse", "--json"]);
    let pulse: Value = serde_json::from_slice(&pulse.stdout).unwrap();
    assert_eq!(pulse["data"]["started"], json!(["detect"]), "{pulse}");
    // Opening for writing without waiting succeeds only once the tick is waiting to read.
    let writer = eventually("the tick to hold its lock", Duration::from_secs(60), || {
        std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&state)
            .ok()
    });
    assert!(
        try_lock(&locks.join("watcher.lock")).is_none(),
        "the waiting tick holds the watcher's lock"
    );
    HeldTick { writer, state }
}

struct HeldTick {
    writer: std::fs::File,
    state: std::path::PathBuf,
}

impl HeldTick {
    /// Lets the tick go on as if it had no earlier state.
    fn release(mut self) {
        std::fs::remove_file(&self.state).unwrap();
        self.writer.write_all(b"{}").unwrap();
    }
}

#[test]
fn a_land_and_an_answered_question_start_the_other_machines_tick() {
    let mut world = watching("land");
    world.connect();
    let main = world.a.main();
    git(&main, &["checkout", "-q", "-b", "topic"]);
    std::fs::write(main.join("src.txt"), "topic\n").unwrap();
    git(&main, &["add", "src.txt"]);
    git(&main, &["commit", "-q", "-m", "topic"]);
    git(&main, &["checkout", "-q", "main"]);

    assert_eq!(world.b.ticks_begun(), Vec::<u64>::new());
    world.a.ok(&["land", "topic", "--json"]);
    let landed = now_ms();
    let took = next_tick(&world.b, 0).saturating_sub(landed);
    eprintln!("criterion 2: a tick began {took} ms after the land returned");
    assert!(took < 2000, "{took} ms");

    // An answered question is pushed by a detached child, which then says so.
    eventually("the first tick to end", Duration::from_secs(30), || {
        world
            .b
            .deliveries()
            .iter()
            .any(|(_, channel, said)| channel == "broadcast" && said.contains("\"done\""))
            .then_some(())
    });
    let (id, answered) = answer_a_question(&world.a);
    let began = next_tick(&world.b, 1);
    eprintln!(
        "a tick began {} ms after the answer was given",
        began.saturating_sub(answered)
    );
    eventually(
        "the answer to be on the other machine",
        Duration::from_secs(30),
        || {
            let shown = world.b.run(&["questions", "show", &id]);
            (shown.status.success()
                && String::from_utf8_lossy(&shown.stdout).contains("fold into one"))
            .then_some(())
        },
    );
}

#[test]
fn an_answer_given_while_another_sync_runs_is_told_once_that_sync_ends() {
    let mut world = watching("busy");
    world.connect();
    let asked = world.a.ok_with(
        &["questions", "ask", "--ref", "plan:p", "--input", "-"],
        QUESTION,
    );
    let id = String::from_utf8(asked.stdout).unwrap().trim().to_owned();
    // What another sync of this clone holds while it runs.
    let held = try_lock(&world.a.sync_lock()).unwrap();
    world.a.ok(&[
        "questions",
        "answer",
        &id,
        "--option",
        "A",
        "--on-word-of",
        "the owner's chat",
    ]);
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(
        world.b.ticks_begun(),
        Vec::<u64>::new(),
        "nothing is said before the answer is pushed"
    );
    drop(held);
    next_tick(&world.b, 0);
}

#[test]
fn ten_notices_during_a_tick_the_scheduler_started_cause_exactly_one_more() {
    let mut world = watching("ten");
    world.connect();
    let tick = held_scheduled_tick(&world.b);

    let lock = Machine::of_home(&world.a.root.join("home"))
        .lock_root()
        .join("message-bus-open.lock");
    let outbox = Outbox::of_checkout(&world.a.main());
    for _ in 0..10 {
        let body = json!({ "kind": "main-moved" });
        submit(&lock, &outbox, "broadcast", None, body, now_ms()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(world.b.ticks_begun(), Vec::<u64>::new(), "the lock is held");

    tick.release();
    next_tick(&world.b, 0);
    // Past the spacing of a second run, had one been waiting.
    std::thread::sleep(Duration::from_secs(8));
    assert_eq!(world.b.ticks_begun().len(), 1, "{:?}", world.b.deliveries());
}

#[test]
fn a_machines_status_and_a_lost_link_reach_the_others_register() {
    let mut world = World::new("status", json!({}));
    world.connect();
    let a = world.a.machine.clone();
    let held = |world: &World| fgos_identity::live::read(&world.b.state(), &a);

    world.a.ok(&["presence", "heartbeat"]);
    let status = eventually("the status", Duration::from_secs(20), || {
        held(&world)?.status
    });
    assert!(status.status.sent_at_ms > 0, "{status:?}");
    eventually("the link up", Duration::from_secs(20), || {
        held(&world)?.link.filter(|link| link.up).map(drop)
    });

    world.a.kill();
    eventually("the lost link", Duration::from_secs(60), || {
        held(&world)?.link.filter(|link| !link.up).map(drop)
    });
}

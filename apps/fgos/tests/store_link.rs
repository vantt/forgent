//! The store over the link between three machines and two projects: the first machine is linked to the second, the
//! second to the third, the first not to the third. The origins are cut off after the machines have found each other,
//! so what arrives afterwards came over the link.
#![cfg(target_os = "linux")]

mod message_bus_world;

use fgos_holder_lock::port::{acquire, Acquire, Mode, Resource, Wait};
use fgos_identity::{pins, signing};
use fgos_message_bus::outbox::Outbox;
use message_bus_world::*;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const PROJECT_B: &str = "fedcba9876543210fedcba9876543210";
/// A minute between two comparisons of numbers, and some room.
const PULSE: Duration = Duration::from_secs(100);

#[test]
fn bus_child() {
    bus_child_body();
}

/// The world's two machines and the third one.
struct Three {
    world: World,
    c: Host,
}

impl Drop for Three {
    fn drop(&mut self) {
        self.c.stop_everything();
    }
}

/// Git carries nothing by itself here: the timer is off.
fn config() -> Value {
    json!({
        "mailbox": { "crossMachine": { "enabled": true } },
        "store": { "sync": { "intervalSec": 0 } },
    })
}

fn three(tag: &str) -> Three {
    let world = World::new(tag, config());
    world.a.configure(config());
    let origin = world.root().join("origin.git");
    let c = Host::new(&world.root().join("c"), "gamma", &origin, false);
    c.configure(config());
    for (one, other) in [(&world.b, &c), (&c, &world.b)] {
        let key = signing::own_public_key(&other.state()).unwrap();
        let print = signing::key_fingerprint(&other.state()).unwrap().unwrap();
        let pin = pins::Pin::new(&other.machine, &key, &print, "2026-01-01T00:00:00Z");
        pins::record(&one.state(), &pin).unwrap();
        pins::confirm(&one.state(), &other.machine, &print).unwrap();
    }
    Three { world, c }
}

/// Starts the three buses, lets each project's clones find each other through git, and then cuts their origins.
/// `checkouts` are those of each machine beside `main`.
fn connect(three: &mut Three, checkouts: [&[PathBuf]; 3]) {
    let Three { world, c } = three;
    let mut hosts = [&mut world.a, &mut world.b, c];
    for host in &mut hosts {
        host.start();
    }
    for host in &hosts {
        eventually("an endpoint", Duration::from_secs(20), || {
            host.state()
                .join("message-bus/endpoint.json")
                .is_file()
                .then_some(())
        });
    }
    let dirs = |at: usize| -> Vec<PathBuf> {
        let mut dirs = checkouts[at].to_vec();
        dirs.push(hosts[at].main());
        dirs
    };
    for _ in 0..2 {
        for (at, host) in hosts.iter().enumerate() {
            for dir in dirs(at) {
                host.ok_in(&dir, &["presence", "heartbeat"]);
                host.ok_in(&dir, &["store", "sync"]);
            }
        }
    }
    // A heartbeat is what makes a bus read the records that have arrived.
    for (at, host) in hosts.iter().enumerate() {
        for dir in dirs(at) {
            host.ok_in(&dir, &["presence", "heartbeat"]);
        }
    }
    let [a, b, c] = [
        &hosts[0].machine.clone(),
        &hosts[1].machine.clone(),
        &hosts[2].machine.clone(),
    ];
    hosts[0].wait_link(b, true);
    hosts[1].wait_link(a, true);
    hosts[1].wait_link(c, true);
    hosts[2].wait_link(b, true);
    for (at, host) in hosts.iter().enumerate() {
        host.accepting();
        for dir in dirs(at) {
            git(&dir, &["remote", "set-url", "origin", "/nonexistent"]);
        }
    }
    assert_ne!(hosts[0].status()["peers"][c.as_str()]["up"], true);
    for (host, others) in [(0, vec![b]), (1, vec![a, c]), (2, vec![b])] {
        for other in others {
            let host = &hosts[host];
            eventually("numbers exchanged", PULSE, || {
                store_fixture::peers(&host.state(), &host.main(), now_ms())
                    .iter()
                    .any(|peer| peer.machine == *other && peer.reachable)
                    .then_some(())
            });
        }
    }
}

/// Writes one event per id to the project ledger of the clone at `dir`, as one batch, by a program of `host`.
fn write(host: &Host, dir: &Path, ids: &[String]) {
    let events = ids
        .iter()
        .map(|id| ("work.add", json!({ "id": id })))
        .collect();
    store_fixture::append_linked(
        &host.state(),
        dir,
        &host.bus_lock(),
        "project",
        "writer",
        events,
    );
}

fn write_one(host: &Host, id: &str) {
    write(host, &host.main(), &[id.to_owned()]);
}

/// The ids of the events the clone at `dir` holds, in the store's order; only those this file writes.
fn held(host: &Host, dir: &Path) -> Vec<String> {
    store_fixture::events(&host.state(), dir, "project")
        .iter()
        .filter_map(|event| event.payload["id"].as_str())
        .filter(|id| id.starts_with("w-"))
        .map(str::to_owned)
        .collect()
}

fn has(host: &Host, id: &str) -> bool {
    held(host, &host.main()).iter().any(|held| held == id)
}

/// Every one of the three holds `count` events, the same ones in one order.
fn agree(three: &Three, count: usize) {
    let (a, b, c) = (&three.world.a, &three.world.b, &three.c);
    eventually("three clones alike", PULSE, || {
        let first = held(a, &a.main());
        (first.len() == count && held(b, &b.main()) == first && held(c, &c.main()) == first)
            .then_some(())
    });
}

fn p95(mut took: Vec<Duration>) -> Duration {
    took.sort_unstable();
    took[(took.len() * 95).div_ceil(100) - 1]
}

#[test]
fn three_machines_hold_the_same_events_in_one_order_through_the_middle_one() {
    let mut three = three("chain");
    let ports = [free_port(), free_port(), free_port()];
    let relays = ports.map(|port| relay(([127, 0, 0, 1], port).into()));
    three.world.a.publish_through(relays[0].address, ports[0]);
    three.world.b.publish_through(relays[1].address, ports[1]);
    three.c.publish_through(relays[2].address, ports[2]);
    connect(&mut three, [&[], &[], &[]]);

    let took: Vec<Duration> = (0..100)
        .map(|n| {
            let id = format!("w-fast-{n}");
            let started = Instant::now();
            write_one(&three.world.a, &id);
            eventually("the write on the others", Duration::from_secs(30), || {
                (has(&three.world.b, &id) && has(&three.c, &id)).then_some(())
            });
            started.elapsed()
        })
        .collect();
    let slowest = p95(took);
    println!("p95 over 100 writes, to both other machines: {slowest:?}");
    assert!(slowest < Duration::from_secs(5), "{slowest:?}");
    agree(&three, 100);

    // A machine off.
    three.c.kill();
    for n in 0..5 {
        write_one(&three.world.a, &format!("w-off-{n}"));
        write_one(&three.world.b, &format!("w-off-b-{n}"));
    }
    three.c.start();
    agree(&three, 110);

    // Every link cut, writes on both ends, and the link restored.
    let cut = |blocked: bool| {
        for relay in &relays {
            relay
                .blocked
                .store(blocked, std::sync::atomic::Ordering::SeqCst);
        }
    };
    cut(true);
    write_one(&three.world.a, "w-cut-a");
    write_one(&three.c, "w-cut-c");
    std::thread::sleep(Duration::from_secs(3));
    assert!(!has(&three.world.b, "w-cut-a") && !has(&three.world.b, "w-cut-c"));
    cut(false);
    agree(&three, 112);

    lost_repeated_and_reordered(&mut three);
}

/// With every bus stopped, what the first machine would have sent is taken from its outbox and handed to the third
/// by hand: first only the last item, then all of them out of order and twice.
fn lost_repeated_and_reordered(three: &mut Three) {
    for host in [&mut three.world.a, &mut three.world.b, &mut three.c] {
        host.kill();
    }
    let a = &three.world.a;
    let outbox = Outbox::of_checkout(&a.main());
    for entry in outbox.list() {
        outbox.take(&entry);
    }
    let lock = a.bus_lock();
    let resource = Resource::new("message-bus-open", &lock);
    let Acquire::Acquired(accepting) = acquire(&resource, Mode::Ex, Wait::Ms(5000), 2000) else {
        panic!("no bus holds the lock")
    };
    let items: Vec<String> = ["w-hand-1", "w-hand-2", "w-hand-3"]
        .iter()
        .map(|id| {
            write_one(a, id);
            let taken: Vec<_> = outbox
                .list()
                .iter()
                .filter_map(|entry| outbox.take(entry))
                .collect();
            assert_eq!(taken.len(), 1, "one write, one item");
            let mut item = taken.into_iter().next().unwrap();
            item.from = Some(a.machine.clone());
            serde_json::to_string(&item).unwrap()
        })
        .collect();
    drop(accepting);

    let c = &three.c;
    let dir = c.main();
    let deliver = |order: &[usize]| {
        let input: String = order.iter().map(|at| format!("{}\n", items[*at])).collect();
        let args = [
            "internal",
            "message-bus",
            "deliver",
            "--channel",
            "store-sync",
            "--dir",
            dir.to_str().unwrap(),
        ];
        c.ok_with(&args, &input);
    };
    deliver(&[2]);
    let reading = store_fixture::reading(&c.state(), &dir, "project");
    let held_back: Vec<&str> = reading
        .deferred
        .iter()
        .filter_map(|event| event.payload["id"].as_str())
        .collect();
    assert_eq!(held_back, ["w-hand-3"]);
    let third = &reading.deferred[0];
    // It says from which number it lacks the writer's events.
    assert!(
        reading
            .missing
            .iter()
            .any(|(_, number)| *number == third.seq - 2 || *number == third.seq - 1),
        "{:?}",
        reading.missing
    );
    deliver(&[1, 0, 2, 1, 0]);
    let mine: Vec<String> = held(c, &dir)
        .into_iter()
        .filter(|id| id.starts_with("w-hand"))
        .collect();
    assert_eq!(mine, ["w-hand-1", "w-hand-2", "w-hand-3"]);

    for host in [&mut three.world.a, &mut three.world.b, &mut three.c] {
        host.start();
    }
    agree(three, 115);
}

#[test]
fn a_second_project_stays_off_the_third_machine_and_two_clones_of_one_never_mix_numbers() {
    let mut three = three("two");
    let root = three.world.root().to_owned();
    let origin_b = root.join("origin-b.git");
    git(
        &root,
        &["init", "--bare", "-q", "-b", "main", "origin-b.git"],
    );
    let other = |host: &Host, first: bool, event: &str| {
        host.add_checkout(Checkout {
            name: "other",
            stem: "other",
            origin: &origin_b,
            project_id: PROJECT_B,
            first,
            event,
        })
    };
    let a_b = other(&three.world.a, true, "b-of-a");
    let b_b = other(&three.world.b, false, "b-of-b");
    let second = three.world.a.add_checkout(Checkout {
        name: "second",
        stem: "second",
        origin: &root.join("origin.git"),
        project_id: PROJECT_ID,
        first: false,
        event: "second",
    });
    for (host, dir) in [
        (&three.world.a, &a_b),
        (&three.world.b, &b_b),
        (&three.world.a, &second),
    ] {
        std::fs::write(dir.join(".fgos/config.json"), config().to_string())
            .unwrap_or_else(|e| panic!("{}: {e}", host.machine));
    }
    connect(
        &mut three,
        [
            &[a_b.clone(), second.clone()],
            std::slice::from_ref(&b_b),
            &[],
        ],
    );

    // While the second machine catches up with much of project A, what is new in project B passes.
    three.world.b.kill();
    // Both neighbours must see the link go before it comes back: a link that comes up is what makes them compare
    // numbers at once. A restart they never noticed waits for the next minute's comparison, so B's writes would not
    // meet a catch-up at all, and the third machine could get A's events two minutes late.
    let gone = three.world.b.machine.clone();
    three.world.a.wait_link(&gone, false);
    three.c.wait_link(&gone, false);
    let filler = "x".repeat(900);
    let much: Vec<String> = (0..3000).map(|n| format!("w-much-{n}-{filler}")).collect();
    for part in much.chunks(100) {
        write(&three.world.a, &three.world.a.main(), part);
    }
    three.world.b.start();
    three.world.b.accepting();
    three.world.a.wait_link(&three.world.b.machine, true);
    let mut behind = 0;
    let took: Vec<Duration> = (0..20)
        .map(|n| {
            let id = format!("w-project-b-{n}");
            let started = Instant::now();
            write(&three.world.a, &a_b, std::slice::from_ref(&id));
            eventually("project B's write", Duration::from_secs(60), || {
                held(&three.world.b, &b_b).contains(&id).then_some(())
            });
            let took = started.elapsed();
            if held(&three.world.b, &three.world.b.main()).len() < much.len() {
                behind += 1;
            }
            took
        })
        .collect();
    let slowest = p95(took);
    println!("p95 of project B's writes while project A catches up: {slowest:?}, {behind} behind");
    assert!(slowest < Duration::from_secs(5), "{slowest:?}");
    agree(&three, much.len());

    // Neither mixed into project A nor on the machine that has only project A.
    let of_b = |id: &String| id.starts_with("w-project-b");
    assert_eq!(held(&three.world.b, &b_b).len(), 20);
    for (host, dir) in [
        (&three.world.a, three.world.a.main()),
        (&three.world.a, second.clone()),
        (&three.world.b, three.world.b.main()),
        (&three.c, three.c.main()),
    ] {
        assert!(!held(host, &dir).iter().any(of_b), "{}", dir.display());
    }

    // Two clones of project A on one machine write at the same time.
    let a = &three.world.a;
    for n in 0..5 {
        write_one(a, &format!("w-one-{n}"));
        write(a, &second, &[format!("w-two-{n}")]);
    }
    let count = much.len() + 10;
    agree(&three, count);
    eventually("the second clone's events in the first", PULSE, || {
        (held(a, &a.main()) == held(&three.c, &three.c.main())).then_some(())
    });
    let numbers: Vec<(String, u64)> =
        store_fixture::events(&three.c.state(), &three.c.main(), "project")
            .into_iter()
            .map(|event| (event.origin, event.seq))
            .collect();
    let distinct: BTreeSet<&(String, u64)> = numbers.iter().collect();
    assert_eq!(distinct.len(), numbers.len(), "a number was used twice");
    assert_ne!(
        store_fixture::clone_id(&a.state(), &a.main()),
        store_fixture::clone_id(&a.state(), &second)
    );
}

/// The second machine still runs the release before the verbs and the channel took the Store's name. The two buses
/// keep their link, carry nothing of the store over it, and git carries every event both ways. Needs an installed
/// release:
/// `FGOS_PREVIOUS_RELEASE=<release dir> cargo test -p fgos --test all previous_release -- --ignored`.
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn a_machine_on_the_previous_release_gets_every_event_over_git() {
    let previous = PathBuf::from(
        std::env::var_os("FGOS_PREVIOUS_RELEASE").expect("FGOS_PREVIOUS_RELEASE names the release"),
    );
    let mut world = World::new("prev", config());
    world.a.configure(config());
    world.b.install_previous(&previous);
    world.a.start();
    world.b.start();
    world.exchange_endpoints();
    let exchange = |world: &World| {
        world.b.ok(&["events", "sync"]);
        world.a.ok(&["store", "sync"]);
        world.b.ok(&["events", "sync"]);
    };
    for _ in 0..2 {
        world.a.ok(&["presence", "heartbeat"]);
        world.b.ok(&["presence", "heartbeat"]);
        exchange(&world);
    }
    world.a.ok(&["presence", "heartbeat"]);
    world.b.ok(&["presence", "heartbeat"]);
    world.a.wait_link(&world.b.machine, true);
    world.b.wait_link(&world.a.machine, true);
    world.a.accepting();
    world.b.accepting();
    let channels =
        |host: &Host, other: &Host| host.status()["peers"][&other.machine]["channels"].clone();
    assert_eq!(channels(&world.a, &world.b)[0], "events");
    assert_eq!(
        channels(&world.b, &world.a),
        json!(["mail", "notice", "status", "store-sync"])
    );

    // Written after both know each other: what this build sends over the link has nobody to take it.
    let ids: Vec<String> = (0..40).map(|at| format!("p-new-{at}")).collect();
    write(&world.a, &world.a.main(), &ids);
    world.b.ok(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-help",
        "--ref",
        "plan:demo",
        "--reason",
        "raised on the previous release",
    ]);
    let export = |world: &World, host: &Host, verb: &str, name: &str| -> String {
        let out = world.root().join(name);
        std::fs::create_dir_all(&out).unwrap();
        let mut all = String::new();
        for stream in ["project", "project:supervision"] {
            let out = out.join(stream.replace(':', "-"));
            host.ok(&[
                verb,
                "export",
                "--out",
                out.to_str().unwrap(),
                "--stream",
                stream,
            ]);
            all.push_str(&std::fs::read_to_string(out.join("events.jsonl")).unwrap_or_default());
        }
        all
    };
    std::thread::sleep(Duration::from_secs(5));
    let before = export(&world, &world.b, "events", "before");
    assert!(!before.contains("p-new-0"), "carried without git: {before}");

    exchange(&world);
    let on_previous = export(&world, &world.b, "events", "previous");
    for id in &ids {
        assert!(
            on_previous.contains(&format!("\"{id}\"")),
            "{id} is missing"
        );
    }
    let on_this = export(&world, &world.a, "store", "this");
    assert!(
        on_this.contains("raised on the previous release"),
        "{on_this}"
    );
}

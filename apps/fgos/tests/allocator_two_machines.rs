//! Two machines and one origin: two clones, each with its own HOME, state root and machine id, over one bare remote.
//! A start takes its claim on origin before anything of it exists, so the second machine starts nothing. The states a
//! killed start leaves behind are each recovered: a claim ref the record never got (claimed from a second clone of the
//! same machine, whose record is its own), a worker still running after its start was killed (a real kill), and a
//! landed discussion whose claim was not given back (origin refusing the delete). The git driver runs no hook of a
//! remote, so a push cannot be interrupted from one. No head session is started; the discovery worker is a script.
#![cfg(target_os = "linux")]

#[path = "support/allocation_ledger.rs"]
mod allocation_ledger;
#[path = "support/two_machines.rs"]
mod two_machines;

use serde_json::{json, Value};
use std::fs;
use std::time::{Duration, Instant};
use two_machines::{data, git, said, yaml, Machine, World};

#[test]
fn a_claim_pushed_and_never_recorded_keeps_the_other_machine_out_and_is_adopted() {
    let world = World::new("adopt");
    world.claim_unrecorded();
    // The start that pushed it had moved its own ref first.
    let name = format!("refs/fgos/claims/discussion/{}", world.item);
    git(
        &world.a.root,
        &["fetch", "-q", "origin", &format!("{name}:{name}")],
    );
    world.b_is_refused();

    // The same machine's next start finds its own claim and carries on.
    let answer = data(&world.a.discover(&world.item));
    assert_eq!(answer["verdict"], "clear", "{answer}");
    assert_eq!(world.claim_ref(&world.item), None, "the end gives it back");
    world.b_finds_it_done();
}

#[test]
fn a_claim_pushed_and_never_recorded_is_given_back_by_its_machines_keeper() {
    let world = World::new("sweep");
    world.claim_unrecorded();
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");
    assert_eq!(world.a.started(), 0, "{report}");
}

#[test]
fn a_start_killed_while_its_worker_runs_keeps_its_claim_until_the_run_is_over() {
    let world = World::new("running");
    let mut start = world.a.discover_slowly(&world.item, 20);
    start.kill().unwrap();
    start.wait().unwrap();
    assert!(
        world.claim_ref(&world.item).is_some(),
        "the record holds it"
    );
    world.b_is_refused();
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        let report = world.a.keep();
        if world.claim_ref(&world.item).is_none() {
            break;
        }
        assert!(Instant::now() < until, "never given back: {report}");
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[test]
fn a_landed_discovery_whose_claim_was_left_starts_nothing_on_the_machine_whose_trunk_is_behind() {
    let world = World::new("land");
    let start = world.a.discover_slowly(&world.item, 5);
    // Another writer's lock on the claim ref: origin refuses the delete the end of the start asks for.
    let lock = world
        .remote
        .join(format!("refs/fgos/claims/discussion/{}.lock", world.item));
    fs::write(&lock, "").unwrap();
    let answer = data(&start.wait_with_output().unwrap());
    assert_eq!(answer["verdict"], "clear", "{answer}");
    assert!(world.claim_ref(&world.item).is_some(), "not given back");
    world.b_is_refused();

    fs::remove_file(&lock).unwrap();
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");
    world.b_finds_it_done();
}

// A claim no write ended: the plan of its discussion already left the planner's hands when the claim was found.
#[test]
fn a_keeper_run_gives_back_a_gone_planners_claim_once_its_plan_left_its_hands() {
    let world = World::new("planner");
    let dir = "ds-aaaaaaaaaa-door";
    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "settled",
        "--json",
    ]));
    assert_eq!(
        world.a.claim_head(dir, "head:planner-door")["claim"],
        "claimed"
    );
    let report = world.a.keep();
    assert!(world.claim_ref(dir).is_some(), "no plan yet: {report}");

    let plan = world.a.root.join("plans/261226-0000-door");
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        format!(
            "---\ncontract: plan-v1\ntitle: door\nstatus: done\npriority: P2\nsource:\n  - plans/discussions/{dir}/DISCUSSION.md\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Door\n"
        ),
    )
    .unwrap();
    git(&world.a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&world.a.root, &["add", "plans/261226-0000-door"]);
    git(&world.a.root, &["commit", "-q", "-m", "plan"]);
    git(&world.a.root, &["push", "-q", "origin", "HEAD:main"]);
    let report = world.a.keep();
    assert_eq!(world.claim_ref(dir), None, "{report}");
}

// The pin sits on the row only: its discussion address carries none of its own.
#[test]
fn a_row_pinned_elsewhere_refuses_the_claim_of_its_discussion_address() {
    let world = World::new("pin");
    world.a.knows(&world.b, &world.b.id);
    data(&world.a.run(&[
        "backlog",
        "set",
        &world.item,
        "--host",
        &world.b.id,
        "--json",
    ]));
    let pinned = format!("held-other-machine:{}", world.b.id);
    let out = world.a.discover(&world.item);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(said(&out).contains(&pinned), "{}", said(&out));
    let refused = world.a.claim_head(&world.item, "head:shaper-door");
    assert_eq!(refused["code"], pinned, "{refused}");
    assert_eq!(world.claim_ref(&world.item), None);
    assert_eq!(world.a.started(), 0);
}

#[test]
fn a_shaper_claim_excludes_the_other_machine_until_its_discussion_is_paused() {
    let world = World::new("shaper");
    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    assert_eq!(world.a.claim_head(dir, "head:shaper-door")["claim"], "ours");
    let refused = world.b.claim_head(dir, "head:shaper-other");
    assert_eq!(
        refused["code"],
        format!("held-other-machine:{}", world.a.id),
        "{refused}"
    );
    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "paused",
        "--json",
    ]));
    assert_eq!(world.claim_ref(dir), None);
    assert_eq!(
        world.b.claim_head(dir, "head:shaper-other")["claim"],
        "claimed"
    );
}

#[test]
fn a_heartbeat_publishes_what_the_machine_can_take_for_the_other_to_read() {
    let world = World::new("rooms");
    data(&world.a.run(&["identity", "project", "--init", "--json"]));
    // The watcher is switched on for the machine, in its own config.
    let config = world.a.home.join(".fgos/config.yaml");
    let text = fs::read_to_string(&config).unwrap();
    let mut doc: Value = serde_json::from_str(text.split_once("\n\n").unwrap().1).unwrap();
    doc["watcher"] = json!({ "enabled": true });
    fs::write(&config, yaml(&doc)).unwrap();

    data(&world.a.run(&["presence", "heartbeat", "--json"]));

    let message = git(
        &world.remote,
        &[
            "log",
            "-1",
            "--format=%B",
            &format!("refs/fgos/presence/{}", world.a.id),
        ],
    );
    let record: Value = serde_json::from_str(&message).unwrap_or_else(|_| panic!("{message}"));
    for kind in ["lead", "fast-lead", "planner", "worker", "session"] {
        assert!(record["rooms"][kind].is_u64(), "{kind}: {record}");
    }
    assert!(record["plannersAndLeads"].is_u64(), "{record}");
    assert!(record["freeLeads"].is_u64(), "{record}");
    // The fast-lane reserve is apart from the lead places, and nothing runs.
    assert!(record["rooms"]["fast-lead"].as_u64() > Some(0), "{record}");
}

fn ledger(machine: &Machine) -> Vec<fgos_supervision::ledger::Event> {
    allocation_ledger::events(&machine.root, &machine.state)
}

fn entries(machine: &Machine) -> Vec<fgos_supervision::ledger::Entry> {
    allocation_ledger::entries(&machine.root, &machine.state)
}

impl World {
    /// The machine the seat on origin names.
    fn seat_holder(&self) -> Option<String> {
        let reference = "refs/fgos/allocator/seat";
        if git(&self.remote, &["for-each-ref", reference]).is_empty() {
            return None;
        }
        let commit = git(&self.remote, &["cat-file", "commit", reference]);
        let doc: Value = serde_json::from_str(commit.split_once("\n\n")?.1).unwrap();
        doc["host"].as_str().map(str::to_owned)
    }
}

#[test]
fn one_machine_holds_the_seat_and_a_claim_has_one_entry_until_it_ends() {
    use fgos_supervision::ledger::Status;
    let world = World::new("entries");
    world.a.watch();
    world.b.watch();
    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    let open = entries(&world.a);
    assert_eq!(open.len(), 1, "the claim door wrote it: {open:?}");
    assert_eq!(
        (open[0].status, open[0].machine.as_str(), open[0].adopted),
        (Status::Running, world.a.id.as_str(), false)
    );
    assert_eq!(open[0].phase.artifact, format!("discussion:{dir}"));
    // A rotation or a wake of the same head takes its claim again through the same door: no second entry.
    assert_eq!(world.a.claim_head(dir, "head:shaper-door")["claim"], "ours");
    assert_eq!(entries(&world.a), open);

    let report = world.a.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()), "{report}");
    let written = ledger(&world.a).len();
    let report = world.a.keep();
    assert_eq!(
        ledger(&world.a).len(),
        written,
        "an unchanged decision appends nothing: {report}"
    );

    // The other machine writes no assignment while the first holds the seat.
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()), "{report}");
    assert!(ledger(&world.b)
        .iter()
        .all(|e| !matches!(e.body, fgos_supervision::ledger::Body::Assigned(_))));

    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "paused",
        "--json",
    ]));
    let ended = entries(&world.a);
    assert_eq!(ended.len(), 1, "{ended:?}");
    assert_eq!(ended[0].status, Status::Done);
}

#[test]
fn a_discovery_leaves_one_entry_that_ends_as_its_work_did() {
    use fgos_supervision::ledger::{FailReason, Status};
    let world = World::new("discovery-entry");
    // Its start and its worker are cut off: the keeper gives the claim back as failed work.
    let mut start = world.a.discover_slowly(&world.item, 3);
    start.kill().unwrap();
    start.wait().unwrap();
    let open = entries(&world.a);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].phase.item, world.item);
    assert_eq!(open[0].status, Status::Running);
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        let report = world.a.keep();
        if world.claim_ref(&world.item).is_none() {
            break;
        }
        assert!(Instant::now() < until, "never given back: {report}");
        std::thread::sleep(Duration::from_secs(2));
    }
    let ended = entries(&world.a);
    assert_eq!(ended.len(), 1, "{ended:?}");
    assert_eq!(ended[0].status, Status::Failed);
    assert_eq!(ended[0].reason, Some(FailReason::Error));

    world.a.judge("");
    let answer = data(&world.a.discover(&world.item));
    assert_eq!(answer["verdict"], "clear", "{answer}");
    // The case and its activities ran, and none of them has an entry of its own: one for each claim of the phase.
    assert!(world.a.started() > 1, "the case and its activity runs");
    let after = entries(&world.a);
    assert_eq!(after.len(), 2, "{after:?}");
    assert!(
        after.iter().all(|e| e.phase.item == world.item),
        "{after:?}"
    );
    assert_eq!(
        after.iter().filter(|e| e.status == Status::Done).count(),
        1,
        "{after:?}"
    );
}

#[test]
fn the_seat_holder_records_what_it_decides_and_the_start_runs_under_that_entry() {
    let world = World::new("decides");
    world.a.watch();
    data(
        &world
            .a
            .run(&["backlog", "set", &world.item, "--ceiling", "plan", "--json"]),
    );
    let report = world.a.keep();
    let events = ledger(&world.a);
    let listed: Vec<_> = events
        .iter()
        .filter_map(|e| match &e.body {
            fgos_supervision::ledger::Body::Assigned(a) => Some(a),
            _ => None,
        })
        .collect();
    assert_eq!(listed.len(), 1, "{report} {events:?}");
    assert_eq!(listed[0].machine, world.a.id);
    let digest = listed[0].decision.snapshot.clone().unwrap();
    let kept = world
        .a
        .root
        .join(format!(".fgos/runtime/allocator/snapshots/{digest}.json"));
    assert!(kept.is_file(), "the snapshot it was decided on is kept");
}

// A holder that is alive but cannot decide does not renew its seat, and another machine takes it.
#[test]
fn a_holder_whose_run_fails_loses_the_seat() {
    let world = World::new("fails");
    // Without the project's committed id the person cannot be counted: every run of `a` fails after the seat.
    world.a.enable_watcher();
    world.b.watch();
    world.a.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()));
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()), "{report}");

    // The takeover limit passes on `b`'s own clock: its first sight of the value is dated back past it.
    let seen = world.b.state.join("supervision/seat-seen.d");
    let mark = fs::read_dir(seen).unwrap().flatten().next().unwrap().path();
    let text = fs::read_to_string(&mark).unwrap();
    let (tip, at) = text.trim().split_once(' ').unwrap();
    fs::write(
        &mark,
        format!("{tip} {}\n", at.parse::<u64>().unwrap() - 7200),
    )
    .unwrap();
    world.a.keep();
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.b.id.clone()), "{report}");

    // A machine that knows it runs none gives the seat up at once.
    let path = world.b.home.join(".fgos/config.yaml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replace("\"enabled\": true", "\"enabled\": false"),
    )
    .unwrap();
    world.b.keep();
    assert_eq!(world.seat_holder(), Some(String::new()));
}

#[test]
fn two_projects_keep_their_own_seat_and_ledger() {
    let (one, two) = (World::new("project-one"), World::new("project-two"));
    one.a.watch();
    two.b.watch();
    let dir = "ds-aaaaaaaaaa-door";
    one.a.claim_head(dir, "head:shaper-door");
    one.a.keep();
    two.b.keep();
    assert_eq!(one.seat_holder(), Some(one.a.id.clone()));
    assert_eq!(two.seat_holder(), Some(two.b.id.clone()));
    assert_eq!(entries(&one.a).len(), 1);
    assert_eq!(entries(&two.b), []);
}

#[test]
fn a_takeover_ends_the_gone_machines_entry_as_machine_lost_and_opens_one() {
    use fgos_supervision::ledger::{FailReason, Status};
    let world = World::new("takeover");
    world.a.watch();
    world.b.watch();
    let dir = "ds-aaaaaaaaaa-door";
    let address = format!("discussion:{dir}");
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    data(&world.a.run(&["presence", "heartbeat", "--json"]));
    // The entry of `a` reaches `b` as any event does.
    world.a.map_events();
    world.b.map_events();
    data(&world.a.run(&["events", "sync", "--json"]));
    data(&world.b.run(&["events", "sync", "--json"]));
    let take = || {
        world.b.run(&[
            "backlog",
            "claim",
            &address,
            "--holder",
            "head:shaper-other",
            "--take-over",
            "--json",
        ])
    };
    // The first look is what the limit counts from, on `b`'s own clock; date it back past the limit.
    let out = take();
    assert!(said(&out).contains("holder-fresh"), "{}", said(&out));
    let mut dated = 0;
    for origin in fs::read_dir(world.b.state.join("identity/presence-seen")).unwrap() {
        let path = origin.unwrap().path().join(&world.a.id);
        let mut seen: fgos_identity::presence::Seen =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        seen.first_seen_secs -= 7200;
        fs::write(&path, serde_json::to_vec(&seen).unwrap()).unwrap();
        dated += 1;
    }
    assert!(dated > 0, "nothing to date back");
    data(&take());

    let after = entries(&world.b);
    let told: Vec<_> = after
        .iter()
        .map(|e| (e.machine.clone(), e.status, e.reason))
        .collect();
    assert_eq!(after.len(), 2, "{told:?}");
    assert!(
        told.contains(&(
            world.a.id.clone(),
            Status::Failed,
            Some(FailReason::MachineLost)
        )),
        "{told:?}"
    );
    assert!(
        told.contains(&(world.b.id.clone(), Status::Running, None)),
        "{told:?}"
    );
}

// An event this release cannot read makes the history unreadable as a whole.
#[test]
fn an_unreadable_history_gives_no_decision_and_leaves_the_seat_to_another_machine() {
    use fgos_store_core::ports::ledger::{EventInput, Ledger as _};
    let world = World::new("unreadable");
    world.a.watch();
    world.b.watch();
    data(
        &world
            .a
            .run(&["backlog", "set", &world.item, "--ceiling", "plan", "--json"]),
    );
    allocation_ledger::open_unfolded(&world.a.root, &world.a.state)
        .append(&[EventInput {
            event_type: fgos_supervision::ledger::ENTRY.to_owned(),
            schema_version: 1,
            payload: json!({}),
            ts: fgos_identity::text::iso_utc_now(),
        }])
        .unwrap();

    let report = world.a.keep();
    assert_eq!(world.seat_holder(), None, "{report}");
    let queue = data(&world.a.run(&["supervisor", "queue", "--json"])).to_string();
    assert!(
        queue.contains("allocator failed: store-integrity"),
        "{queue} {report}"
    );
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.b.id.clone()), "{report}");
}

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
use std::path::Path;
use std::time::{Duration, Instant};
use two_machines::{data, git, repo_root, said, yaml, Machine, World};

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

// A close appends the release before it deletes the claim ref: a delete origin refuses, or a process that dies
// between the two, leaves a ref no claim of the record names.
#[test]
fn close_plan_claim_ref_left_on_origin_is_given_back_by_the_keeper() {
    let world = World::new("close-left");
    let dir = "261226-0000-door";
    let address = format!("plan:{dir}");
    let plan = world.a.root.join("plans").join(dir);
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        "---\ncontract: plan-v1\nstatus: running\nsource: []\n---\n\n# Door\n",
    )
    .unwrap();
    git(&world.a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&world.a.root, &["add", "plans/261226-0000-door"]);
    git(&world.a.root, &["commit", "-q", "-m", "plan"]);
    git(&world.a.root, &["push", "-q", "origin", "HEAD:main"]);
    data(&world.a.run(&[
        "backlog", "claim", &address, "--holder", "lead:S1", "--json",
    ]));
    let reference = format!("refs/fgos/claims/plan/{dir}");
    let held = || git(&world.remote, &["for-each-ref", &reference]);
    let lock = world.remote.join(format!("{reference}.lock"));
    fs::write(&lock, "").unwrap();

    let answer = data(
        &world
            .a
            .run(&["backlog", "set", &address, "--status", "done", "--json"]),
    );
    assert!(answer["claimRefLeft"].is_string(), "{answer}");
    assert!(!held().is_empty(), "the ref is left");

    fs::remove_file(&lock).unwrap();
    let report = world.a.keep();
    assert_eq!(held(), "", "{report}");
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

// The pin sits in the plan's file only: the record holds none of the plan or of its row.
#[test]
fn a_ready_plan_pinned_only_in_its_file_is_listed_on_its_machine_alone_and_refused_elsewhere() {
    let world = World::new("file-pin");
    let (a, b, item) = (&world.a, &world.b, world.item.as_str());
    a.watch();
    b.watch();
    a.knows(b, &b.id);
    b.knows(a, &a.id);
    data(&b.run(&["presence", "heartbeat", "--json"]));
    data(&a.run(&["backlog", "set", item, "--ceiling", "execute", "--json"]));
    // Both have the same rooms, and a tie goes to the lower id: only the pin sends the plan to the higher one.
    let (near, far) = if a.id < b.id { (a, b) } else { (b, a) };

    let plan = "261227-0000-door";
    let address = format!("plan:{plan}");
    fs::create_dir_all(a.root.join("plans").join(plan)).unwrap();
    fs::write(
        a.root.join("plans").join(plan).join("plan.md"),
        format!(
            "---\ncontract: plan-v1\ntitle: door\nstatus: ready\npriority: P2\nhost: {}\nsource:\n  - {item}\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Door\n\n## Phases\n\n| id | title | depends-on | footprint | status |\n| --- | --- | --- | --- | --- |\n| 1 | Door | - | src/** | draft |\n",
            far.id
        ),
    )
    .unwrap();
    git(&a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&a.root, &["add", "plans/261227-0000-door"]);
    git(&a.root, &["commit", "-q", "-m", "plan"]);
    git(&a.root, &["push", "-q", "origin", "HEAD:main"]);
    data(&a.run(&["backlog", "set", &address, "--status", "ready", "--json"]));

    let report = a.keep();
    let listed: Vec<String> = entries(a)
        .into_iter()
        .filter(|e| e.phase.artifact == address)
        .map(|e| e.machine)
        .collect();
    assert_eq!(listed, std::slice::from_ref(&far.id), "{report}");

    git(&near.root, &["pull", "-q", "--rebase", "origin", "main"]);
    let out = near.run(&[
        "backlog",
        "claim",
        &address,
        "--holder",
        "head:lead-door",
        "--json",
    ]);
    assert!(
        said(&out).contains(&format!("held-other-machine:{}", far.id)),
        "{}",
        said(&out)
    );
    // Listed for the seat's own machine, the run that listed it admitted it; listed for the other, nothing took it.
    let claims = git(&world.remote, &["for-each-ref", "refs/fgos/claims/plan"]);
    assert_eq!(!claims.is_empty(), far.id == a.id, "{claims}");
}

// The test above stops at the list; this one proves the listed machine acts on it with no event to wake it.
#[test]
fn a_plan_the_seat_listed_for_the_other_machine_is_admitted_there_with_no_event() {
    let world = World::new("listed");
    let (a, b, item) = (&world.a, &world.b, world.item.as_str());
    for machine in [a, b] {
        machine.watch();
        machine.map_events();
    }
    a.knows(b, &b.id);
    b.knows(a, &a.id);
    // `a` takes the seat before there is anything to list.
    a.keep();
    assert_eq!(world.seat_holder(), Some(a.id.clone()));
    data(&b.run(&["presence", "heartbeat", "--json"]));
    data(&a.run(&["backlog", "set", item, "--ceiling", "execute", "--json"]));

    let plan = "261227-0000-door";
    let address = format!("plan:{plan}");
    fs::create_dir_all(a.root.join("plans").join(plan)).unwrap();
    fs::write(
        a.root.join("plans").join(plan).join("plan.md"),
        format!(
            "---\ncontract: plan-v1\ntitle: door\nstatus: ready\npriority: P2\nhost: {}\nsource:\n  - {item}\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Door\n\n## Phases\n\n| id | title | depends-on | footprint | status |\n| --- | --- | --- | --- | --- |\n| 1 | Door | - | src/** | draft |\n",
            b.id
        ),
    )
    .unwrap();
    git(&a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&a.root, &["add", "plans/261227-0000-door"]);
    git(&a.root, &["commit", "-q", "-m", "plan"]);
    git(&a.root, &["push", "-q", "origin", "HEAD:main"]);
    data(&a.run(&["backlog", "set", &address, "--status", "ready", "--json"]));
    a.keep();
    exchange(&world);
    git(&b.root, &["pull", "-q", "--rebase", "origin", "main"]);
    let claimed = || {
        let reference = format!("refs/fgos/claims/plan/{plan}");
        !git(&world.remote, &["for-each-ref", &reference]).is_empty()
    };
    assert!(!claimed(), "the seat's machine starts nothing of it");
    let queued = data(&b.run(&["supervisor", "queue", "--json"]));

    let report = b.keep();
    assert!(claimed(), "queue before: {queued}\n{report}");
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

// Why no existing test proves it: a shaper's claim of a row is the reservation against discovery, and it ends on the
// discussions that shaper claimed, not on a status of its own.
#[test]
fn a_shapers_row_claim_keeps_discovery_off_it_until_the_discussion_that_shaper_claimed_is_paused() {
    let world = World::new("shaper-row");
    let claim_row = |machine: &Machine| {
        let out = machine.run(&[
            "internal",
            "claim-head",
            "--row",
            &world.item,
            "--head",
            "head:shaper-door",
            "--json",
        ]);
        serde_json::from_slice::<Value>(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)))
    };
    assert_eq!(claim_row(&world.a)["claim"], "claimed");
    assert_eq!(claim_row(&world.a)["claim"], "ours");
    assert_eq!(
        claim_row(&world.b)["code"],
        format!("held-other-machine:{}", world.a.id)
    );
    let out = world.a.discover(&world.item);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(
        said(&out).contains("held-claimed:head:shaper-door"),
        "{}",
        said(&out)
    );
    world.b_is_refused();

    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    let report = world.a.keep();
    assert!(world.claim_ref(&world.item).is_some(), "open: {report}");
    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "paused",
        "--json",
    ]));
    assert_eq!(world.claim_ref(dir), None, "the write gives it back");
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");
    assert_eq!(world.a.started(), 0, "{report}");
}

/// `internal claim-head` with `args`, for `head`: the one JSON line.
fn claim_as(machine: &Machine, args: &[&str], head: &str) -> Value {
    let mut argv = vec!["internal", "claim-head"];
    argv.extend_from_slice(args);
    argv.extend(["--head", head, "--json"]);
    let out = machine.run(&argv);
    serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)))
}

/// Gives back the claim `head` holds on `discussion:<name>`.
fn release_as(machine: &Machine, name: &str, head: &str) {
    data(&machine.run(&[
        "backlog",
        "claim",
        &format!("discussion:{name}"),
        "--holder",
        head,
        "--release",
        "--reason",
        "test",
        "--json",
    ]));
}

fn set_discussion(machine: &Machine, dir: &str, status: &str) {
    data(&machine.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        status,
        "--json",
    ]));
}

// Why no existing test proves it: a head bound to a discussion of the row it opened on holds two claims, taken and
// given back together.
#[test]
fn a_head_bound_to_a_discussion_of_its_row_claims_both_or_neither_and_the_row_ends_with_the_discussion(
) {
    let world = World::new("row-both");
    let head = "head:shaper-door";
    let both = |dir: &str| claim_as(&world.a, &["--row", &world.item, "--discussion", dir], head);
    let taken = "ds-bbbbbbbbbb-taken";
    world.a.claim_head(taken, "head:shaper-other");

    let refused = both(taken);
    assert_eq!(
        refused["code"], "held-claimed:head:shaper-other",
        "{refused}"
    );
    assert_eq!(world.claim_ref(&world.item), None, "the row is given back");

    claim_as(&world.a, &["--row", &world.item], head);
    assert_eq!(both(taken)["code"], "held-claimed:head:shaper-other");
    assert!(
        world.claim_ref(&world.item).is_some(),
        "a row the head already held is kept"
    );
    release_as(&world.a, &world.item, head);

    // A head that already holds its discussion takes the row: the row still ends with that discussion.
    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(world.a.claim_head(dir, head)["claim"], "claimed");
    assert_eq!(both(dir)["claim"], "claimed");
    assert_eq!(both(dir)["claim"], "ours");
    assert_eq!(
        claim_as(&world.b, &["--row", &world.item], head)["code"],
        format!("held-other-machine:{}", world.a.id)
    );
    let recorded = git(
        &world.remote,
        &[
            "log",
            "-1",
            "--format=%B",
            &format!("refs/fgos/claims/discussion/{}", world.item),
        ],
    );
    assert!(
        recorded.contains(&format!("discussion:{dir}")),
        "{recorded}"
    );
    let report = world.a.keep();
    assert!(world.claim_ref(&world.item).is_some(), "open: {report}");
    set_discussion(&world.a, dir, "paused");
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");

    let settled = "ds-cccccccccc-settled";
    set_discussion(&world.a, settled, "settled");
    let refused = both(settled);
    assert_eq!(refused["code"], "discussion-not-open", "{refused}");
    assert_eq!(world.claim_ref(&world.item), None, "the row is given back");
}

// Why no existing test proves it: a release cut off after its ref delete leaves the record naming a holder origin
// does not, and a start must not take that record for a reservation.
#[test]
fn a_recorded_claim_origin_no_longer_holds_is_taken_again_or_refused() {
    let world = World::new("claim-lapsed");
    let dir = "ds-aaaaaaaaaa-door";
    let head = "head:shaper-door";
    for (flag, address) in [("--row", world.item.as_str()), ("--discussion", dir)] {
        let args = [flag, address];
        let reference = format!("refs/fgos/claims/discussion/{address}");
        let lose = || git(&world.remote, &["update-ref", "-d", &reference]);
        assert_eq!(claim_as(&world.a, &args, head)["claim"], "claimed");

        lose();
        assert_eq!(claim_as(&world.a, &args, head)["claim"], "claimed");
        assert!(world.claim_ref(address).is_some(), "the ref is back");

        lose();
        assert_eq!(claim_as(&world.b, &args, head)["claim"], "claimed");
        assert_eq!(
            claim_as(&world.a, &args, head)["code"],
            format!("held-other-machine:{}", world.b.id),
            "{address}"
        );
    }
}

// Why no existing test proves it: one row whose claim cannot be read must not keep every other ended claim held.
#[test]
fn a_row_claim_the_keeper_cannot_read_is_reported_and_the_other_ended_claims_are_still_given_back()
{
    let world = World::new("row-unreadable");
    claim_as(&world.a, &["--row", &world.item], "head:shaper-door");
    // Sorts after every row address, so the pass reaches it after the row that fails.
    data(&world.a.run(&[
        "backlog",
        "claim",
        "discussion:zz-later",
        "--holder",
        "discover:zz-later",
        "--why",
        "test",
        "--json",
    ]));
    let commit = git(&world.remote, &["rev-parse", "main"]);
    git(
        &world.remote,
        &[
            "update-ref",
            &format!("refs/fgos/claims/discussion/{}", world.item),
            &commit,
        ],
    );
    let report = world.a.keep();
    assert_eq!(world.claim_ref("zz-later"), None, "{report}");
    assert!(report.to_string().contains(&world.item), "{report}");
}

// Why no existing test proves it: which head opens on a row is read from the workflow and its route table, so the
// same binary answers differently for a project that declares otherwise.
#[test]
fn which_head_opens_on_a_row_follows_the_runner_and_route_the_project_declares() {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap().flatten() {
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let shipped = repo_root().join("domains/coding");
    let shape = fs::read_to_string(shipped.join("workflows/shape.yaml")).unwrap();
    let registry = fs::read_to_string(shipped.join("registry.yaml")).unwrap();
    let runner = "runner: { kind: role, ref: shaper,";
    let route = "discuss: coding/shape";
    assert!(shape.contains(runner) && registry.contains(route));
    for (tag, file, text, coach_opens) in [
        (
            "runner",
            "workflows/shape.yaml",
            shape.replace(runner, "runner: { kind: role, ref: coach,"),
            true,
        ),
        (
            "route",
            "registry.yaml",
            registry.replace(route, "discuss: coding/plan"),
            false,
        ),
    ] {
        let world = World::new(&format!("row-{tag}"));
        let row = ["--row", world.item.as_str()];
        let domain = world.a.root.join("domains/coding");
        copy(&shipped, &domain);
        fs::write(domain.join(file), text).unwrap();
        if coach_opens {
            // The shaper stays bound to the owner's approval through a workflow no word leads to; without it the
            // move would loosen a law and need the owner to compile.
            let kept = shape.replace("\nid: coding/shape\n", "\nid: coding/shape-kept\n");
            assert_ne!(kept, shape);
            fs::write(domain.join("workflows/shape-kept.yaml"), kept).unwrap();
        }
        // Compiled by the binary itself, against the same payload it reads.
        data(&world.a.run(&["workflow", "compile", "--json"]));

        let refused = claim_as(&world.a, &row, "head:shaper-door");
        assert_eq!(refused["code"], "claim-usage", "{tag}: {refused}");
        // Only a head that opens on rows may claim a row together with its discussion.
        let pair = [
            "--row",
            world.item.as_str(),
            "--discussion",
            "ds-aaaaaaaaaa-door",
        ];
        let coach = claim_as(&world.a, &pair, "head:coach-door");
        let expected = if coach_opens {
            let row = format!("discussion:{}", world.item);
            json!({ "claim": "claimed", "taken": [row, "discussion:ds-aaaaaaaaaa-door"] })
        } else {
            json!({ "code": "claim-usage" })
        };
        assert_eq!(coach, expected, "{tag}");
        if coach_opens {
            release_as(&world.a, &world.item, "head:coach-door");
        }
        // The same row, the same binary, the shipped declarations: the shaper's.
        fs::remove_dir_all(world.a.root.join("domains")).unwrap();
        assert_eq!(
            claim_as(&world.a, &row, "head:shaper-door")["claim"],
            "claimed",
            "{tag}"
        );
    }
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
    data(&world.a.run(&["store", "sync", "--json"]));
    data(&world.b.run(&["store", "sync", "--json"]));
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

/// The ledger's kept rows: what a clone holds, whether it came as events or as a snapshot.
fn kept(machine: &Machine) -> Vec<(String, Value)> {
    use fgos_store_core::ports::ledger::Ledger as _;
    allocation_ledger::open(&machine.root, &machine.state)
        .select(fgos_supervision::ledger_rule::FOLD, &Default::default())
        .unwrap()
        .rows
        .into_iter()
        .map(|row| (row.key, row.value))
        .collect()
}

fn refs(at: &std::path::Path, family: &str) -> Vec<String> {
    git(at, &["for-each-ref", "--format=%(refname)", family])
        .lines()
        .map(str::to_owned)
        .collect()
}

// The allocation ledger is a window ledger: git holds it on refs of its own, and a clone that comes late takes the
// state from a snapshot.
#[test]
fn two_clones_meet_through_window_refs_and_a_snapshot_and_no_event_ref_holds_an_allocation() {
    let world = World::new("window");
    let (a, b) = (&world.a, &world.b);
    a.watch();
    b.watch();
    a.knows(b, &b.id);
    b.knows(a, &a.id);
    a.map_events();
    b.map_events();
    let row = data(&a.run(&["backlog", "set", &world.item, "--ceiling", "plan", "--json"]));
    assert!(row.is_object(), "{row}");
    a.keep();
    data(&a.run(&["store", "sync", "--json"]));

    // The period of `a`'s ref is long over: the next pass puts its state in a snapshot and deletes it.
    let published = refs(&world.remote, "refs/fgos/window/");
    let [first] = &published[..] else {
        panic!("one ref of one machine: {published:?}");
    };
    let (slug, rest) = first.split_once('.').unwrap();
    let (end, machine) = rest.split_once('.').unwrap();
    let old = format!("{slug}.{}.{machine}", end.parse::<u64>().unwrap() - 70);
    git(&world.remote, &["update-ref", &old, first]);
    git(&world.remote, &["update-ref", "-d", first]);
    data(&a.run(&["store", "sync", "--json"]));
    let left = refs(&world.remote, "refs/fgos/window/");
    assert_eq!(
        left,
        std::slice::from_ref(first),
        "a fresh ref, the old gone"
    );

    data(&b.run(&["store", "sync", "--json"]));
    assert!(ledger(b).is_empty(), "`b` got a snapshot and no event");
    assert!(kept(a).iter().any(|(key, _)| key.starts_with("record/")));
    assert_eq!(kept(b), kept(a));
    git(&b.root, &["pull", "-q", "--rebase", "origin", "main"]);
    assert_eq!(
        board_row(b, &world.item)["status"],
        board_row(a, &world.item)["status"],
    );

    for reference in refs(&world.remote, "refs/fgos/events/") {
        let log = git(&world.remote, &["log", "-p", &reference]);
        assert!(!log.contains("supervision.ledger-"), "{reference}: {log}");
    }
}

/// Writes the record of one machine to the other, as the store sync of either does.
fn exchange(world: &World) {
    for machine in [&world.a, &world.b, &world.a] {
        data(&machine.run(&["store", "sync", "--json"]));
    }
}

/// Appends one record of `event_type` to the allocation ledger of `machine`.
fn record(machine: &Machine, event_type: &str, payload: Value) {
    use fgos_store_core::ports::ledger::{Decision, EventInput, Ledger as _};
    let mut ledger = allocation_ledger::open(&machine.root, &machine.state);
    let covers = ledger.read(&Default::default()).unwrap().positions;
    ledger
        .append_after(&covers, &mut |_| {
            Ok(Decision::Write(vec![EventInput {
                event_type: event_type.to_owned(),
                schema_version: 1,
                payload: allocation_ledger::named(payload.clone()),
                ts: fgos_identity::text::iso_utc_now(),
            }]))
        })
        .unwrap();
}

/// The row of `item` on the board `machine` prints.
fn board_row(machine: &Machine, item: &str) -> Value {
    let board = data(&machine.run(&["supervisor", "board", "--json"]));
    board["rows"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["item"] == item))
        .cloned()
        .unwrap_or(Value::Null)
}

/// Every entry of `item` as `machine` reads them: the artifact, the machine, the status and why it failed.
fn told(
    machine: &Machine,
    item: &str,
) -> Vec<(
    String,
    String,
    fgos_supervision::ledger::Status,
    Option<fgos_supervision::ledger::FailReason>,
)> {
    entries(machine)
        .into_iter()
        .filter(|e| e.phase.item == item)
        .map(|e| (e.phase.artifact, e.machine, e.status, e.reason))
        .collect()
}

// The one story over every phase: one item from its row to its plan's last lead, on two machines.
#[test]
fn an_item_goes_through_every_phase_across_two_machines() {
    use fgos_supervision::ledger::{FailReason, Status};
    let world = World::new("story");
    let (a, b, item) = (&world.a, &world.b, world.item.as_str());
    a.watch();
    b.watch();
    a.knows(b, &b.id);
    b.knows(a, &a.id);
    a.map_events();
    b.map_events();
    // Discovery, pinned before the first keeper run, which would otherwise start it where it lists it.
    data(&b.run(&["presence", "heartbeat", "--json"]));
    let row = data(&a.run(&[
        "backlog",
        "set",
        item,
        "--ceiling",
        "execute",
        "--host",
        &b.id,
        "--json",
    ]));
    assert!(row.is_object(), "{row}");
    a.keep();
    assert_eq!(world.seat_holder(), Some(a.id.clone()));
    assert_eq!(
        board_row(a, item)["status"],
        "next",
        "{}",
        board_row(a, item)
    );

    // The other machine is refused and the pinned one runs it.
    exchange(&world);
    let refused = a.discover(item);
    assert!(
        said(&refused).contains(&format!("held-other-machine:{}", b.id)),
        "{}",
        said(&refused)
    );
    // The discovery leaves a point open, so the discussion is one to shape.
    b.judge(
        r##"dir=$(dirname "$target"); [ -d "$dir/worker-output/outbox" ] && dir="$dir/worker-output/outbox"; mkdir -p "$dir"
printf '# Report\nThe request was checked against the repository in full detail here.\n' > "$dir/report-1.md"
echo '{"status":"done","summary":"Open","discovery":{"verdict":"unclear","summary":"One point is open","missing":"Which side the door opens to","decisions":["Extend the door"],"evidence":["src/door.rs:1 - the door"],"valueFacts":"value-facts: effort=S risk=low level=researched evidence=one file, no contract changes"}}' > "$dir/result-1.json"
exit 0"##,
    );
    let answer = data(&b.discover(item));
    assert_eq!(answer["verdict"], "unclear", "{answer}");
    let path = answer["discussion"].as_str().expect("a discussion");
    let dir = path
        .split('/')
        .rev()
        .nth(1)
        .expect("a discussion directory")
        .to_owned();
    exchange(&world);
    git(&a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    let discussion = format!("discussion:{dir}");

    // Shaping on the pinned machine; the pin is then lifted.
    git(&b.root, &["pull", "-q", "--rebase", "origin", "main"]);
    let shaping = b.claim_head(&dir, "head:shaper-door");
    assert_eq!(shaping["claim"], "claimed", "{shaping}");
    exchange(&world);
    let other = a.claim_head(&dir, "head:shaper-wall");
    assert_eq!(
        other["code"],
        format!("held-other-machine:{}", b.id),
        "{other}"
    );
    data(&b.run(&[
        "backlog",
        "set",
        &discussion,
        "--status",
        "settled",
        "--json",
    ]));
    assert_eq!(world.claim_ref(&dir), None);
    data(&b.run(&["backlog", "set", item, "--no-host", "--json"]));
    exchange(&world);

    // Planning on the first machine.
    assert_eq!(a.claim_head(&dir, "head:planner-door")["claim"], "claimed");
    let plan = "261227-0000-door";
    let address = format!("plan:{plan}");
    fs::create_dir_all(a.root.join("plans").join(plan)).unwrap();
    fs::write(
        a.root.join("plans").join(plan).join("plan.md"),
        format!(
            "---\ncontract: plan-v1\ntitle: door\nstatus: ready\npriority: P2\nhost: {host}\nsource:\n  - {item}\n  - plans/discussions/{dir}/DISCUSSION.md\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Door\n\n## Phases\n\n| id | title | depends-on | footprint | status |\n| --- | --- | --- | --- | --- |\n| 1 | Door | - | src/** | draft |\n",
            // The second machine leads it, so the first one's keeper run must not admit it.
            host = b.id
        ),
    )
    .unwrap();
    git(&a.root, &["add", "plans"]);
    git(&a.root, &["commit", "-q", "-m", "plan"]);
    git(&a.root, &["push", "-q", "origin", "HEAD:main"]);
    data(&a.run(&["backlog", "set", &address, "--status", "ready", "--json"]));
    a.keep();
    exchange(&world);
    git(&b.root, &["pull", "-q", "--rebase", "origin", "main"]);

    // A hold stops the plan's start by another agent's hand; released, the second machine leads it. The ledger holds
    // the hold the owner placed: who may place one is proved where the verb is.
    let claim = |machine: &Machine, holder: &str, vars: &[(&str, &str)], more: &[&str]| {
        let mut args = vec!["backlog", "claim", &address, "--holder", holder];
        args.extend(more);
        args.push("--json");
        let mut command = machine.command(&args);
        command.envs(vars.iter().copied()).output().unwrap()
    };
    // A person passes a hold, so the start it bars is a lead head's, whoever runs this test. It is the one session
    // of this process on `b`: Identity takes a second one as the first renamed and moves its roles.
    let pid = std::process::id();
    let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
        .unwrap()
        .start_time;
    fgos_identity::directory::register_writer(
        &b.state,
        None,
        &fgos_identity::WriterKey {
            source: "FGOS_SESSION_ID",
            value: "lead",
        },
        &fgos_identity::HeadRef { pid, start_time },
        &["head:lead-door".to_owned()],
        false,
        None,
    )
    .unwrap();
    let lead = [("FGOS_SESSION_ID", "lead"), ("FGOS_HEAD_PERSONA", "lead")];
    record(
        b,
        "supervision.ledger-hold",
        json!({ "step": 1000, "hold": "h-night", "scope": { "kind": "all" }, "level": "no-new",
            "reason": "quiet night", "by": "owner", "since": fgos_identity::text::iso_utc_now() }),
    );
    let barred = claim(b, "head:lead-door", &lead, &[]);
    assert!(
        said(&barred).contains("held-by-hold:h-night"),
        "{}",
        said(&barred)
    );
    let claims = git(&world.remote, &["for-each-ref", "refs/fgos/claims/plan"]);
    assert!(claims.is_empty(), "{claims}");
    record(
        b,
        "supervision.ledger-hold-ended",
        json!({ "step": 1001, "hold": "h-night" }),
    );
    data(&claim(b, "head:lead-door", &lead, &[]));
    data(&b.run(&["backlog", "set", &address, "--status", "running", "--json"]));
    data(&b.run(&["presence", "heartbeat", "--json"]));
    exchange(&world);

    // The item waits for another one.
    let other_row = a.root.join("other.json");
    fs::write(
        &other_row,
        json!({ "title": "Oil the hinge", "why": "It sticks.", "doneWhen": "It turns.",
            "notes": "fixture", "area": "workflow" })
        .to_string(),
    )
    .unwrap();
    let added = data(&a.run(&[
        "backlog",
        "add",
        "--input",
        other_row.to_str().unwrap(),
        "--json",
    ]));
    let hinge = added["id"].as_str().expect("a row id").to_owned();
    exchange(&world);
    data(&b.run(&[
        "supervisor",
        "wait",
        item,
        "--for",
        &hinge,
        "--until",
        "main",
        "--json",
    ]));
    exchange(&world);
    a.keep();
    assert!(
        board_row(a, item).to_string().contains(&hinge),
        "{}",
        board_row(a, item)
    );

    // The leading machine dies: the other takes the plan over and finishes it.
    let take = || claim(a, "head:lead-wall", &[], &["--take-over"]);
    let out = take();
    assert!(said(&out).contains("holder-fresh"), "{}", said(&out));
    for origin in fs::read_dir(a.state.join("identity/presence-seen")).unwrap() {
        let path = origin.unwrap().path().join(&b.id);
        let Ok(bytes) = fs::read(&path) else { continue };
        let mut seen: fgos_identity::presence::Seen = serde_json::from_slice(&bytes).unwrap();
        seen.first_seen_secs -= 7200;
        fs::write(&path, serde_json::to_vec(&seen).unwrap()).unwrap();
    }
    data(&take());
    let lead = told(a, item);
    assert!(
        lead.contains(&(
            address.clone(),
            b.id.clone(),
            Status::Failed,
            Some(FailReason::MachineLost)
        )),
        "{lead:?}"
    );
    assert!(
        lead.contains(&(address.clone(), a.id.clone(), Status::Running, None)),
        "{lead:?}"
    );

    // The plan ends: its claim and the planner's are given back and nothing of the item is left open.
    data(&a.run(&["supervisor", "wait", item, "--end", "--json"]));
    data(&a.run(&["backlog", "set", &address, "--status", "done", "--json"]));
    let path = a.root.join("plans").join(plan).join("plan.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("status: ready", "status: done")).unwrap();
    git(&a.root, &["add", "plans"]);
    git(&a.root, &["commit", "-q", "-m", "plan done"]);
    git(&a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&a.root, &["push", "-q", "origin", "HEAD:main"]);
    let report = a.keep();
    let ended = told(a, item);
    // One entry for each start of a phase, and none left open.
    let count = |artifact: &str| {
        ended
            .iter()
            .filter(|e| e.0 == artifact && e.3 != Some(FailReason::Cancelled))
            .count()
    };
    assert_eq!(count(&format!("discussion:{item}")), 1, "{ended:?}");
    assert_eq!(count(&discussion), 2, "shaping and planning: {ended:?}");
    assert_eq!(count(&address), 2, "the lost lead and its heir: {ended:?}");
    assert!(
        ended
            .iter()
            .all(|e| matches!(e.2, Status::Done | Status::Failed)),
        "{ended:?} {report}"
    );
}

// No proof owns a claim no write ended: its plan is closed by a machine that does not hold it, before the claim was
// taken, or while the claim is one written before claims carried an epoch.
#[test]
fn a_claim_of_closed_work_is_given_back_at_its_machines_next_keeper_run() {
    let world = World::new("closed");
    let a = &world.a;
    for machine in [a, &world.b] {
        machine.watch();
        machine.map_events();
    }
    let plan = |n: u8| format!("261229-000{n}-door");
    let address = |n: u8| format!("plan:{}", plan(n));
    let set = |machine: &Machine, n: u8, status: &str, more: &[&str]| {
        let address = address(n);
        let mut args = vec![
            "backlog",
            "set",
            address.as_str(),
            "--status",
            status,
            "--json",
        ];
        args.extend(more);
        data(&machine.run(&args));
    };
    let claim = |n: u8| {
        let address = address(n);
        data(&a.run(&[
            "backlog", "claim", &address, "--holder", "lead:S1", "--why", "taken", "--json",
        ]));
    };
    let claimed = |n: u8| {
        let reference = format!("refs/fgos/claims/plan/{}", plan(n));
        !git(&world.remote, &["for-each-ref", &reference]).is_empty()
    };
    let running = |n: u8| {
        entries(a).iter().any(|e| {
            e.phase.artifact == address(n) && e.status == fgos_supervision::ledger::Status::Running
        })
    };
    // 1 is closed on the other machine, 2 before its claim, 3 has a legacy ref; 4 to 6 stay open, 7 is reopened.
    // A plan is closed only from its file on the trunk.
    git(&a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    for n in [1, 2, 7, 8] {
        let dir = a.root.join("plans").join(plan(n));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plan.md"),
            "---\ncontract: plan-v1\ntitle: door\nstatus: running\nsource: []\n---\n\n# Door\n",
        )
        .unwrap();
    }
    git(&a.root, &["add", "plans"]);
    git(&a.root, &["commit", "-q", "-m", "plans"]);
    git(&a.root, &["push", "-q", "origin", "HEAD:main"]);
    set(a, 1, "running", &[]);
    set(a, 4, "running", &[]);
    set(a, 5, "draft", &[]);
    set(a, 6, "running", &[]);
    let parked = format!("{}#phase-1", address(6));
    data(&a.run(&[
        "backlog",
        "set",
        &parked,
        "--status",
        "parked",
        "--reason",
        "waits",
        "--lifts",
        "p-aaaaaaaaaa",
        "--json",
    ]));
    set(a, 7, "done", &[]);
    set(a, 7, "draft", &[]);
    for n in [1, 4, 5, 6, 7] {
        claim(n);
    }
    assert!(running(1), "the claim opens an entry: {:?}", entries(a));

    // Claimed once it is closed: no write is left that would end this claim.
    set(a, 2, "done", &[]);
    claim(2);
    let held = data(&a.run(&["backlog", "show", &address(2), "--json"]));
    assert_eq!(held["status"], "done", "{held}");
    assert!(claimed(2), "the claim stands until the keeper run");

    let tree = git(&a.root, &["hash-object", "-t", "tree", "/dev/null"]);
    let message = json!({ "holder": "lead:S1", "host": a.id, "base": "old",
        "at": "2026-01-01T00:00:00Z", "nonce": "x" });
    let commit = git(&a.root, &["commit-tree", &tree, "-m", &message.to_string()]);
    let legacy = format!("{commit}:refs/fgos/claims/plan/{}", plan(3));
    git(&a.root, &["push", "-q", "origin", &legacy]);
    set(a, 3, "withdrawn", &[]);

    exchange(&world);
    set(&world.b, 1, "done", &[]);
    exchange(&world);
    assert!(claimed(1), "another machine does not give it back");
    let held = data(&a.run(&["backlog", "show", &address(1), "--json"]));
    assert_eq!(
        held["status"], "done",
        "the close reaches the holder: {held}"
    );

    let report = a.keep();
    for n in [1, 2, 3] {
        assert!(!claimed(n), "plan {n}: {report}");
        assert!(!running(n), "plan {n}: {:?}", entries(a));
    }
    for n in [4, 5, 6, 7] {
        assert!(claimed(n), "plan {n}: {report}");
    }
    let stands = || {
        let claims = git(&world.remote, &["for-each-ref", "refs/fgos/claims"]);
        (claims, entries(a))
    };
    let before = stands();
    a.keep();
    assert_eq!(stands(), before);

    // Work opened again and claimed between the keeper's judgement and its release keeps the new claim. The keeper
    // releases in address order: the first claim gone says it has judged them all, and it then waits for the lock
    // of the second, held here, so the later ones are reopened and claimed again while it waits.
    let talk = |id: &str| format!("discussion:ds-{id}");
    let run = |args: &[&str]| data(&a.run(args));
    let status = |address: &str, status: &str| {
        run(&["backlog", "set", address, "--status", status, "--json"]);
    };
    // A shaper's claim has ended once its discussion is paused; a plan's once the plan is done.
    let holder = |address: &str| {
        if address.starts_with("plan:") {
            "lead:S1"
        } else {
            "head:shaper-door"
        }
    };
    let take = |address: &str| {
        run(&[
            "backlog",
            "claim",
            address,
            "--holder",
            holder(address),
            "--why",
            "taken",
            "--json",
        ]);
    };
    let held = |family: &str, name: &str| {
        let reference = format!("refs/fgos/claims/{family}/{name}");
        !git(&world.remote, &["for-each-ref", &reference]).is_empty()
    };
    fs::create_dir_all(a.root.join("plans/discussions/ds-dddddddddd-topic")).unwrap();
    // The statuses go under the short address; the claim of the last one is under the long one.
    let short = talk("cccccccccc");
    let (long_short, long) = (talk("dddddddddd"), talk("dddddddddd-topic"));
    let plan_again = address(8);
    for address in [
        &talk("aaaaaaaaaa"),
        &talk("bbbbbbbbbb"),
        &short,
        &long_short,
        &plan_again,
    ] {
        let closed = if address.starts_with("plan:") {
            "done"
        } else {
            "paused"
        };
        status(address, closed);
    }
    take(&talk("aaaaaaaaaa"));
    take(&talk("bbbbbbbbbb"));
    take(&short);
    take(&long);
    take(&plan_again);
    // A claim only origin holds, under the short name, of work whose record is under the long one: given back.
    fs::create_dir_all(a.root.join("plans/discussions/ds-eeeeeeeeee-topic")).unwrap();
    status(&talk("eeeeeeeeee-topic"), "paused");
    let shaper = json!({ "holder": "head:shaper-door", "host": a.id, "base": "old",
        "at": "2026-01-01T00:00:00Z", "nonce": "y" });
    let commit = git(&a.root, &["commit-tree", &tree, "-m", &shaper.to_string()]);
    let only_origin = format!("{commit}:refs/fgos/claims/discussion/ds-eeeeeeeeee");
    git(&a.root, &["push", "-q", "origin", &only_origin]);

    let mut blocker =
        fgos_holder_lock::LockScope::seeded(Vec::new()).expect("a lock scope of this process");
    let params = std::collections::BTreeMap::from([
        (
            "fgosDir".to_owned(),
            a.root.join(".fgos").to_string_lossy().into_owned(),
        ),
        ("key".to_owned(), "discussion-ds-bbbbbbbbbb".to_owned()),
    ]);
    blocker
        .acquire(
            "work-item-effect",
            &params,
            fgos_holder_lock::Wait::Ms(1000),
        )
        .unwrap();
    let report = std::thread::scope(|scope| {
        let keeper = scope.spawn(|| a.keep());
        let until = Instant::now() + Duration::from_secs(120);
        while held("discussion", "ds-aaaaaaaaaa") {
            assert!(Instant::now() < until, "the first claim was never released");
            std::thread::sleep(Duration::from_millis(20));
        }
        for (claimed, set, open) in [
            (&short, &short, "open"),
            (&long, &long_short, "open"),
            (&plan_again, &plan_again, "draft"),
        ] {
            run(&[
                "backlog",
                "claim",
                claimed,
                "--holder",
                holder(claimed),
                "--release",
                "--json",
            ]);
            status(set, open);
            take(claimed);
        }
        assert!(held("discussion", "ds-bbbbbbbbbb"), "the keeper is waiting");
        drop(blocker);
        keeper.join().unwrap()
    });
    for (family, name, claimed) in [
        ("discussion", "ds-cccccccccc", &short),
        ("discussion", "ds-dddddddddd-topic", &long),
        ("plan", "261229-0008-door", &plan_again),
    ] {
        assert!(held(family, name), "{claimed} on origin: {report}");
        let shown = run(&["backlog", "show", claimed, "--json"]);
        assert_eq!(
            shown["claim"]["holder"],
            holder(claimed),
            "{claimed}: {report}"
        );
    }
    assert!(!held("discussion", "ds-eeeeeeeeee"), "{report}");
}

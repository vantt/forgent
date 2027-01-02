//! `fgos fleet start|stop` and the door that answers it: what runs once, what is refused, and what is recorded.
#![cfg(target_os = "linux")]

mod message_bus_world;

#[path = "support/allocation_ledger.rs"]
#[allow(dead_code)]
mod allocation_ledger;

#[path = "support/release.rs"]
mod release_fixture;

use fgos_fgosd::files::{Machine as Account, ProjectEntry};
use message_bus_world::*;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;

const LEDGER: &str = "project:fleet-coordination";
const START: &str = "session-host.start";
const STOP: &str = "session-host.stop";
const SWITCH_ON: &str = "fleetCoordination:\n  commands:\n    enabled: true\n";
const SETTLE: Duration = Duration::from_secs(60);

#[test]
fn bus_child() {
    bus_child_body();
}

fn command_body(op: &str, persona: &str, name: &str) -> Value {
    json!({ "op": op, "args": { "persona": persona, "name": name }, "requestedBy": "owner" })
}

/// Hands one command to the receiving door of `dir`, as a bus would; `late` is a call past its lifetime.
fn deliver(world: &World, dir: &Path, id: &str, body: Value, late: bool) -> Vec<Value> {
    let deadline = if late { 2 } else { now_ms() + 30_000 };
    let item = json!({ "v": 1, "id": id, "channel": "fleet-command", "from": world.a.machine,
        "createdAtMs": 1, "deadlineMs": deadline, "body": body });
    let mut command = world.b.command(
        &[
            "internal",
            "message-bus",
            "deliver",
            "--channel",
            "fleet-command",
            "--dir",
            dir.to_str().unwrap(),
        ],
        "unused",
    );
    command
        .env_remove("FGOS_SESSION_ID")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    writeln!(child.stdin.take().unwrap(), "{item}").unwrap();
    let out = child.wait_with_output().unwrap();
    let lines: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(!lines.is_empty(), "{out:?}");
    lines
}

/// The refusal word of a command the door refused.
fn refused(world: &World, id: &str, body: Value) -> String {
    let lines = deliver(world, &world.b.main(), id, body, false);
    assert_eq!(lines[0]["answer"], "refused", "{lines:?}");
    lines[0]["code"].as_str().unwrap().to_owned()
}

/// What the door said of a command it took: the ticket and the outcome.
fn taken(lines: &[Value]) -> Value {
    assert_eq!(lines.last().unwrap()["answer"], "done", "{lines:?}");
    lines[0]["body"].clone()
}

/// The events of one type in the record of the checkout `main`, as `(call id, outcome)`.
fn record(world: &World, main: &Path, event: &str) -> Vec<(String, String)> {
    store_fixture::events(&world.b.state(), main, LEDGER)
        .into_iter()
        .filter(|e| e.event_type == format!("fleet-coordination.{event}"))
        .map(|e| {
            let text = |field: &str| e.payload[field].as_str().unwrap_or_default().to_owned();
            (text("callId"), text("outcome"))
        })
        .collect()
}

fn ticket_file(world: &World, main: &Path, id: &str) -> PathBuf {
    main.join(format!(
        ".fgos/runtime/head-tickets/fleet-{}/{id}.json",
        world.a.machine
    ))
}

/// Whether this test runs inside a cage, where `session start|stop` refuse to run without a head's socket. What a
/// command itself does is not proven there: each test says what it skips.
fn confined() -> bool {
    fgos_identity::confined_by_os() == Some(true)
}

/// What the command printed, as its ticket kept it.
fn answer_of(ticket: &Value) -> &Value {
    ticket["result"].get("data").unwrap_or(&ticket["result"])
}

fn settled(world: &World, main: &Path, id: &str) -> Value {
    eventually("the command to end", SETTLE, || {
        let ticket: Value =
            serde_json::from_slice(&std::fs::read(ticket_file(world, main, id)).ok()?).ok()?;
        (ticket["state"] != "running").then_some(ticket)
    })
}

/// The ticket of `id` as a query delivered in `dir` answers it.
fn read_ticket(world: &World, dir: &Path, call: &str, id: &str) -> Value {
    let item = json!({ "v": 1, "id": call, "channel": "fleet-query", "from": world.a.machine,
        "createdAtMs": 1, "deadlineMs": 2,
        "body": { "op": "session-host.ticket", "args": { "id": id }, "requestedBy": "owner" } });
    let mut command = world.b.command(
        &[
            "internal",
            "message-bus",
            "deliver",
            "--channel",
            "fleet-query",
            "--dir",
            dir.to_str().unwrap(),
        ],
        "unused",
    );
    command
        .env_remove("FGOS_SESSION_ID")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child = command.spawn().unwrap();
    writeln!(child.stdin.take().unwrap(), "{item}").unwrap();
    let out = child.wait_with_output().unwrap();
    let first = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .unwrap();
    first["body"].clone()
}

/// A second clone of the project on the second machine.
fn second_clone(world: &World) -> PathBuf {
    let dir = world.b.add_checkout(Checkout {
        name: "other",
        stem: "other",
        origin: &world.root().join("origin.git"),
        project_id: PROJECT_ID,
        first: false,
        event: "other",
    });
    std::fs::copy(
        world.b.main().join(".fgos/config.json"),
        dir.join(".fgos/config.json"),
    )
    .unwrap();
    dir
}

fn write_plan(dir: &Path, name: &str, status: &str) {
    let folder = dir.join("plans").join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let text = format!(
        "---\ncontract: plan-v1\ntitle: \"p\"\nstatus: {status}\nlane: fast\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# p\n\n| id | title | dependson | footprint | wave | status |\n|---|---|---|---|---|---|\n| 1 | one | - | `src/**` | 1 | ready |\n"
    );
    std::fs::write(folder.join("plan.md"), text).unwrap();
    git(dir, &["add", "-f", "plans"]);
    git(dir, &["commit", "-q", "-m", "plan"]);
    git(dir, &["push", "-q", "origin", "main"]);
}

#[test]
fn a_command_needs_the_machines_own_switch_and_runs_once_across_clones_and_redeliveries() {
    // A project file that says on does not turn it on.
    let world = World::new(
        "fleet-once",
        json!({ "fleetCoordination": { "commands": { "enabled": true } } }),
    );
    let main = world.b.main();
    let stop = || command_body(STOP, "secretary", "miu");
    assert_eq!(refused(&world, "c-off", stop()), "commands-off");
    let patch = world.b.run(&[
        "config",
        "patch",
        "--project-only",
        "--value",
        r#"{"fleetCoordination":{"commands":{"enabled":true}}}"#,
    ]);
    assert!(!patch.status.success(), "{patch:?}");
    world.b.global_config(SWITCH_ON);

    // A checkout with no Store claims nothing, so the next one takes the call, and runs it once.
    let bare = deliver(&world, world.root(), "c-1", stop(), false);
    assert_eq!(bare[0]["answer"], "not-ready", "{bare:?}");
    let first = taken(&deliver(&world, &main, "c-1", stop(), false));
    assert_eq!(first, json!({ "ticket": "c-1", "outcome": "accepted" }));
    let ticket = settled(&world, &main, "c-1");
    assert_eq!(ticket["argv"][1], "stop", "{ticket}");
    // However the command ended, the repeats below answer that same end.
    let ended = ticket["state"].as_str().unwrap().to_owned();
    if confined() {
        eprintln!("skip (cage): that the stop itself succeeds is not proven here");
    } else {
        assert_eq!(ended, "done", "{ticket}");
        assert_eq!(answer_of(&ticket)["stopped"], false, "{ticket}");
    }

    // The same id again, here and in another clone: the ticket is answered and nothing runs.
    let other = second_clone(&world);
    for dir in [&main, &other] {
        let again = taken(&deliver(&world, dir, "c-1", stop(), false));
        assert_eq!(again, json!({ "ticket": "c-1", "outcome": ended }));
    }
    assert!(!ticket_file(&world, &other, "c-1").exists());
    assert_eq!(
        read_ticket(&world, &other, "q-1", "c-1")["state"],
        ticket["state"]
    );
    assert_eq!(
        record(&world, &main, "command-accepted"),
        [("c-1".to_owned(), "accepted".to_owned())]
    );
    let settled_as = record(&world, &main, "command-settled");
    assert_eq!(settled_as.len(), 1, "{settled_as:?}");
    assert!(settled_as[0].1.starts_with(&ended), "{settled_as:?}");
    assert_eq!(record(&world, &other, "command-accepted"), []);

    // Delivered again past its lifetime, a taken command still answers its ticket.
    let late_again = taken(&deliver(&world, &main, "c-1", stop(), true));
    assert_eq!(late_again, json!({ "ticket": "c-1", "outcome": ended }));

    // A command past its lifetime never runs, and is recorded.
    let late = deliver(&world, &main, "c-late", stop(), true);
    assert_eq!(late[0]["code"], "expired", "{late:?}");
    assert!(!ticket_file(&world, &main, "c-late").exists());

    // The keeper settles a dead runner's ticket; how far it got stays unknown.
    let file = ticket_file(&world, &main, "c-1");
    let mut gone = ticket.clone();
    gone["state"] = json!("failed");
    gone["code"] = json!("runner-gone");
    std::fs::write(&file, gone.to_string()).unwrap();
    assert_eq!(read_ticket(&world, &main, "q-2", "c-1")["state"], "unknown");
    // Nor is a command whose runner never recorded itself, long after the hand-off, shown as running.
    gone["state"] = json!("running");
    gone["code"] = Value::Null;
    gone["runner"] = Value::Null;
    gone["startedAt"] = json!("2026-01-01T00:00:00Z");
    std::fs::write(&file, gone.to_string()).unwrap();
    assert_eq!(read_ticket(&world, &main, "q-3", "c-1")["state"], "unknown");

    // Two clones write the ledger in turn; each keeps its own events and reads them back.
    world.b.global_config("");
    for (n, dir) in [&main, &other, &main, &other].into_iter().enumerate() {
        deliver(&world, dir, &format!("w-{n}"), stop(), false);
    }
    let words = |dir: &Path| -> Vec<String> {
        record(&world, dir, "command-refused")
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    };
    assert_eq!(words(&other), ["w-1", "w-3"]);
    assert_eq!(words(&main), ["c-off", "c-late", "w-0", "w-2"]);
    let out = world.b.run(&["fleet", "record", "--json"]);
    let said: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(said["data"]["total"], 5, "{said}");

    // A command recorded as accepted whose ticket cannot be written is recorded as ended and keeps its claim.
    world.b.global_config(SWITCH_ON);
    let blocked = ticket_file(&world, &other, "c-block");
    let folder = blocked.parent().unwrap();
    std::fs::create_dir_all(folder.parent().unwrap()).unwrap();
    std::fs::write(folder, "").unwrap();
    let answer = deliver(&world, &other, "c-block", stop(), false);
    assert_eq!(taken(&answer)["outcome"], "failed:no-ticket", "{answer:?}");
    assert_eq!(
        record(&world, &other, "command-settled"),
        [("c-block".to_owned(), "failed:no-ticket".to_owned())]
    );
    std::fs::remove_file(folder).unwrap();
    for dir in [&other, &main] {
        let again = taken(&deliver(&world, dir, "c-block", stop(), false));
        assert_eq!(again["outcome"], "unknown", "{again}");
    }
    assert_eq!(record(&world, &other, "command-accepted").len(), 1);
    assert!(!ticket_file(&world, &other, "c-block").exists());
}

#[test]
fn the_keeper_records_the_end_it_gives_a_command_and_old_runner_files_stay_bounded() {
    let world = World::new("fleet-tidy", json!({}));
    let main = world.b.main();
    world.b.global_config(SWITCH_ON);
    let stop = || command_body(STOP, "secretary", "miu");
    taken(&deliver(&world, &main, "t-1", stop(), false));
    let mut ticket = settled(&world, &main, "t-1");

    // The ticket as a runner that was killed leaves it: the keeper closes it and records that end.
    ticket["state"] = json!("running");
    ticket["runner"] = Value::Null;
    ticket["startedAt"] = json!("2026-01-01T00:00:00Z");
    let file = ticket_file(&world, &main, "t-1");
    std::fs::write(&file, ticket.to_string()).unwrap();
    world.b.ok(&["keeper", "run", "--json"]);
    let ends = record(&world, &main, "command-settled");
    assert!(
        ends.contains(&("t-1".to_owned(), "failed:runner-gone".to_owned())),
        "{ends:?}"
    );

    // The next command removes a settled ticket older than the claims and rolls a full log aside.
    let old = std::time::SystemTime::now() - Duration::from_secs(25 * 60 * 60);
    let settled_file = std::fs::OpenOptions::new().write(true).open(&file).unwrap();
    settled_file.set_modified(old).unwrap();
    let log = main.join(".fgos/runtime/fleet/run.log");
    std::fs::write(&log, vec![b'x'; 300 * 1024]).unwrap();
    taken(&deliver(&world, &main, "t-2", stop(), false));
    settled(&world, &main, "t-2");
    assert!(!file.exists(), "the old settled ticket stayed");
    assert!(log.with_extension("log.1").exists());
    assert!(std::fs::metadata(&log).unwrap().len() < 300 * 1024);
}

#[test]
fn a_remote_start_passes_no_plan_rule_or_hold_and_each_refusal_is_recorded() {
    let world = World::new("fleet-rules", json!({}));
    let main = world.b.main();
    // The watcher is on, so an automatic start is possible and the admission itself is what refuses.
    world
        .b
        .global_config(&format!("{SWITCH_ON}watcher:\n  enabled: true\n"));
    write_plan(&main, "261201-0000-draft", "draft");
    write_plan(&main, "261202-0000-finished", "done");
    write_plan(&main, "261203-0000-ready", "ready");
    write_plan(&main, "261204-0000-running", "running");
    // The record, not the file, is what makes a plan ready or running.
    for (dir, status) in [
        ("261203-0000-ready", "ready"),
        ("261204-0000-running", "running"),
    ] {
        let address = format!("plan:{dir}");
        world
            .b
            .ok(&["backlog", "set", &address, "--status", status]);
    }
    let discussion = main.join("plans/discussions/ds-aaaaaaaaaa-talk");
    std::fs::create_dir_all(&discussion).unwrap();
    std::fs::write(
        discussion.join("DISCUSSION.md"),
        "discussion: settled\n\n# t\n",
    )
    .unwrap();
    // A backlog row, as `session start` reads one.
    std::fs::create_dir_all(main.join("plans/backlog")).unwrap();
    std::fs::write(main.join("plans/backlog/p-abcdefghij-t.md"), "# t\n").unwrap();
    let cases = [
        ("lead", "demo-261201-0000-draft", "plan-not-approved"),
        ("lead", "demo-261202-0000-finished", "plan-not-approved"),
        // This machine's list names no plan, so no automatic start would take it.
        ("lead", "demo-261203-0000-ready", "not-admitted"),
        // No keeper would restart the lead of a running plan that names none.
        ("lead", "demo-261204-0000-running", "not-admitted"),
        ("lead", "demo-nothing", "fact-unknown"),
        ("planner", "demo-talk", "not-a-plan"),
        ("planner", "demo-p-abcdefghij", "not-a-plan"),
        ("planner", "demo-p-zzzzzzzzzz", "fact-unknown"),
        // `session start` refuses a shaper with no discussion, so the door cannot judge one.
        ("shaper", "demo-nothing", "fact-unknown"),
    ];
    for (n, (persona, name, word)) in cases.into_iter().enumerate() {
        let got = refused(
            &world,
            &format!("r-{n}"),
            command_body(START, persona, name),
        );
        assert_eq!(got, word, "{persona} {name}");
    }
    // Once the allocator lists the plan for this machine, the same admission takes it, and the remote start with it.
    list(&world, "261203-0000-ready");
    // A claim only origin knows of leaves the plan listed, and the automatic take would still refuse it.
    let other_machine = world.a.main();
    git(&other_machine, &["pull", "-q", "origin", "main"]);
    let claim = [
        "backlog",
        "claim",
        "plan:261203-0000-ready",
        "--holder",
        "head:lead-other",
    ];
    world.a.ok(&claim);
    let claimed = command_body(START, "lead", "demo-261203-0000-ready");
    assert_eq!(refused(&world, "r-claimed", claimed), "not-admitted");
    git(
        &world.root().join("origin.git"),
        &[
            "update-ref",
            "-d",
            "refs/fgos/claims/plan/261203-0000-ready",
        ],
    );
    let start = command_body(START, "lead", "demo-261203-0000-ready");
    let admitted = taken(&deliver(&world, &main, "r-admitted", start, false));
    assert_eq!(admitted["outcome"], "accepted", "{admitted}");
    let ticket = settled(&world, &main, "r-admitted");
    assert_eq!(ticket["argv"][2], "lead", "{ticket}");
    // A hold the owner places bars a start that the plan rules would take.
    hold_everything(&world);
    assert_eq!(
        refused(
            &world,
            "r-held",
            command_body(START, "planner", "demo-261201-0000-draft")
        ),
        "held"
    );
    // No shaper start passes the hold, whether or not it names a discussion.
    let shaper = command_body(START, "shaper", "demo-talk");
    assert_eq!(refused(&world, "r-shaper", shaper), "held");
    let bare = command_body(START, "shaper", "demo-nothing");
    assert_eq!(refused(&world, "r-bare", bare), "fact-unknown");
    let words: Vec<String> = record(&world, &main, "command-refused")
        .into_iter()
        .map(|(_, word)| word)
        .collect();
    assert_eq!(words.len(), 13, "{words:?}");
    assert_eq!(words[10..], ["held", "held", "fact-unknown"]);
}

/// Puts the plan `dir` on the second machine's list, as its allocator's seat does.
fn list(world: &World, dir: &str) {
    use fgos_store_core::ports::ledger::{EventInput, Ledger as _};
    let payload = json!({ "step": 1, "entry": "e-1", "item": dir, "workflow": "coding/deliver",
        "artifact": format!("plan:{dir}"), "machine": world.b.machine, "seatEpoch": 1,
        "rule": "by-hand" });
    allocation_ledger::open(&world.b.main(), &world.b.state())
        .append(&[EventInput {
            event_type: fgos_supervision::ledger::ASSIGNED.to_owned(),
            schema_version: 1,
            payload: allocation_ledger::named(payload),
            ts: fgos_identity::text::iso_utc_now(),
        }])
        .unwrap();
}

/// Has the secretary of the second machine hold every new start.
fn hold_everything(world: &World) {
    let pid = std::process::id();
    let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
        .unwrap()
        .start_time;
    fgos_identity::directory::register_writer(
        &world.b.state(),
        None,
        &fgos_identity::WriterKey {
            source: "FGOS_SESSION_ID",
            value: "secretary",
        },
        &fgos_identity::HeadRef { pid, start_time },
        &["head:secretary-door".to_owned()],
        false,
        None,
    )
    .unwrap();
    let out = world
        .b
        .command(
            &["supervisor", "hold", "--all", "--reason", "quiet", "--json"],
            "secretary",
        )
        .env("FGOS_HEAD_PERSONA", "secretary")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}

fn said(out: &Output) -> Value {
    assert!(out.status.success(), "{out:?}");
    let value: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {out:?}"));
    value.get("data").cloned().unwrap_or(value)
}

/// `fleet start|stop` on the first machine, asked by a head of `role` (an agent session with none when empty).
fn order(world: &World, role: &str, sub: &str, persona: &str, name: &str) -> Output {
    let mut command = world.a.command(
        &[
            "fleet",
            sub,
            &world.b.machine,
            "--persona",
            persona,
            "--name",
            name,
            "--json",
        ],
        "test-operator",
    );
    if !role.is_empty() {
        command.env("FGOS_HEAD_ROLE", role);
    }
    command.output().unwrap()
}

/// `fgos fleet ask` for the ticket `id` on the second machine.
fn asked_ticket(world: &World, id: &str) -> Value {
    said(&world.a.run(&[
        "fleet",
        "ask",
        &world.b.machine,
        "session-host.ticket",
        "--arg",
        &format!("id={id}"),
        "--json",
    ]))
}

/// One order of the supervisor head that the second machine takes: its settled ticket, which the asker reads too.
fn ordered(world: &World, sub: &str, persona: &str, name: &str) -> Value {
    let reply = said(&order(world, "head:supervisor-main", sub, persona, name));
    assert_eq!(reply["answer"], "done", "{reply}");
    assert_eq!(reply["result"]["outcome"], "accepted", "{reply}");
    let id = reply["ticket"].as_str().unwrap();
    assert!(
        reply["readTicket"].as_str().unwrap().contains(id),
        "{reply}"
    );
    let ticket = settled(world, &world.b.main(), id);
    assert_eq!(ticket["argv"][1], sub, "{ticket}");
    let read = asked_ticket(world, id);
    assert_eq!(read["result"]["state"], ticket["state"], "{read}");
    ticket
}

#[test]
fn a_supervisor_head_orders_another_machine_and_no_one_else_may() {
    let mut world = World::new("fleet-order", json!({}));
    world.b.global_config(SWITCH_ON);

    // Every other caller is refused before anything is sent: a lead head, a plain agent session.
    for role in ["head:lead-demo-x", ""] {
        let out = order(&world, role, "start", "secretary", "miu");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && stderr.contains("fleet-sender-refused"),
            "{role}: {out:?}"
        );
    }
    let away = said(&order(
        &world,
        "head:supervisor-main",
        "start",
        "secretary",
        "miu",
    ));
    assert_eq!(away["answer"], "unreachable", "{away}");

    // The order, the reply and the ticket over the bus. What the stop does is the next test's.
    world.connect();
    ordered(&world, "stop", "secretary", "gone");
}

/// Stops the stand-in agents the fake terminal of `dir` started.
struct Panes(PathBuf);

impl Drop for Panes {
    fn drop(&mut self) {
        for entry in std::fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("script") && name.ends_with(".pid") {
                if let Ok(pid) = std::fs::read_to_string(entry.path()) {
                    let _ = std::process::Command::new("kill").arg(pid.trim()).status();
                }
            }
        }
    }
}

/// What a real `session start` needs on the second machine, as `supervision_verbs` serves its heads: the persona,
/// the rule set, a stand-in `claude` as the one bwrap-confined executor and a fake terminal whose panes run it.
fn serve_heads(world: &World) -> Panes {
    use std::os::unix::fs::PermissionsExt as _;
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let main = world.b.main();
    let agents = main.join("fgos/agents");
    std::fs::create_dir_all(&agents).unwrap();
    std::fs::copy(
        repo.join("core/agents/supervisor.yaml"),
        agents.join("supervisor.yaml"),
    )
    .unwrap();
    let rules = main.join(".fgos/instructions/effective");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::copy(
        repo.join("packages/agent-context-engine/contracts/vectors/effective-set.json"),
        rules.join("rules.json"),
    )
    .unwrap();
    // A head is launched only in a project that has every path its confinement names.
    std::fs::create_dir_all(main.join("plans")).unwrap();
    // Under the cargo target, not the world's temp dir: a confined launch's /tmp is private to it.
    let bin = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(world.root().file_name().unwrap())
        .join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    fgos_process::test_support::install_script(&bin.join("claude"), b"#!/bin/sh\nexec sleep 300\n");
    let tiers = ["nano", "mini", "standard", "advanced", "frontier"];
    let policies: String = tiers
        .iter()
        .map(|t| format!("      {t}: stub-model\n"))
        .collect();
    let fallback: String = tiers.iter().map(|t| format!("    {t}: [stub]\n")).collect();
    world.b.global_config(&format!(
        "# @fgos:v1\n{SWITCH_ON}runner:\n  executors:\n    stub:\n      kind: agent\n      providerModel: stub\n      allowCrossProvider: true\n      invocations:\n        - id: stub-cli\n          via: cli\n          adapter: cli-spawn\n          command: {}\n          args: [\"{{prompt}}\"]\n          confinement:\n            backend: bwrap\n  capabilities:\n    execute:\n      prefer: stub\n  modelPolicies:\n    stub:\n{policies}  tierFallback:\n{fallback}",
        bin.join("claude").display()
    ));
    let home = world.b.root.join("home/.fgos");
    for (path, mode) in [(home.clone(), 0o700), (home.join("config.yaml"), 0o600)] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    let homes = world.root().join("homes");
    std::fs::write(
        home.join("confinement-backends.json"),
        json!({
            "contract": "confinement-backend-registry.v1",
            "confinementBackends": { "bwrap": { "type": "bwrap", "enabled": true, "executable": "/usr/bin/bwrap",
                "tempRoot": homes, "privateHomeRoot": homes } },
        })
        .to_string(),
    )
    .unwrap();

    let dir = world.root().join("herdr");
    std::fs::create_dir_all(&dir).unwrap();
    let socket = dir.join("herdr.sock");
    // Kept open for the life of the test binary: the driver only checks that the socket is there.
    std::mem::forget(std::os::unix::net::UnixListener::bind(&socket).unwrap());
    std::fs::write(
        dir.join("explain.json"),
        r#"{"agent":"claude","state":"idle","visible_idle":true,"visible_working":false,"visible_blocker":false}"#,
    )
    .unwrap();
    // A working agent once the brief is typed: a head whose brief stays unconfirmed is cancelled.
    std::fs::write(
        dir.join("screen.after-brief.txt"),
        "Working... (esc to interrupt)\n",
    )
    .unwrap();
    let fake = repo.join("packages/run-supervisor/rust/tests/fixtures/fake-herdr-pane.py");
    let wrapper = dir.join("herdr-bin");
    fgos_process::test_support::install_script(
        &wrapper,
        format!(
            "#!/bin/sh\nFAKE_HERDR_DIR='{}' exec python3 '{}' \"$@\"\n",
            dir.display(),
            fake.display()
        )
        .as_bytes(),
    );
    // The environment the machine daemon lends the project's deliveries names the terminal.
    // A test binary has no release beside it, so the head it starts is pointed at a fake one.
    release_fixture::release(world.root(), &[]);
    let release = world.root().join("release");
    let env = [
        ("FGOS_ACTIVE_RELEASE_PATH", release.to_str().unwrap()),
        ("FGOS_HERDR_BIN", wrapper.to_str().unwrap()),
        ("FAKE_HERDR_DIR", dir.to_str().unwrap()),
        ("HERDR_SOCKET_PATH", socket.to_str().unwrap()),
    ];
    Account::of_home(&world.b.root.join("home"))
        .write_entry(&ProjectEntry {
            stem: "demo".into(),
            directory: main,
            env: env
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
        })
        .unwrap();
    Panes(dir)
}

#[test]
fn a_remote_start_creates_a_head_and_a_remote_stop_ends_it() {
    if confined() {
        eprintln!("skip (cage): session start and stop refuse to run in a cage; a remote start of a new head and a remote stop of that live head are NOT proven here");
        return;
    }
    let mut world = World::new("fleet-live", json!({}));
    let _panes = serve_heads(&world);
    world.connect();

    let started = ordered(&world, "start", "supervisor", "nova");
    assert_eq!(started["state"], "done", "{started}");
    assert_eq!(answer_of(&started)["already"], false, "{started}");
    assert_eq!(
        answer_of(&started)["role"],
        "head:supervisor-nova",
        "{started}"
    );
    let stopped = ordered(&world, "stop", "supervisor", "nova");
    assert_eq!(stopped["state"], "done", "{stopped}");
    assert_eq!(answer_of(&stopped)["stopped"], true, "{stopped}");
}

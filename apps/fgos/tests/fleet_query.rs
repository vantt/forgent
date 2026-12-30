//! `fgos fleet ask` over the whole path: two machines, their buses and the receiving project's release, with no
//! agent session on the receiving side.
#![cfg(target_os = "linux")]

mod message_bus_world;

use fgos_fgosd::files::{InstalledBinary, Machine as Account, ProcessRef, Status, StatusWriter};
use message_bus_world::*;
use serde_json::{json, Value};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::process::{Output, Stdio};

const BUILDS: &str = "distribution.running-builds";
const LEDGER: &str = "project:fleet-coordination";
const SECOND_ID: &str = "abcdef0123456789abcdef0123456789";

#[test]
fn bus_child() {
    bus_child_body();
}

fn said(out: &Output) -> Value {
    assert!(out.status.success(), "{out:?}");
    let value: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {out:?}"));
    match value.get("data") {
        Some(data) => data.clone(),
        None => value,
    }
}

fn ask(world: &World, more: &[&str]) -> Value {
    let mut args = vec!["fleet", "ask", &world.b.machine];
    args.extend_from_slice(more);
    args.push("--json");
    said(&world.a.run(&args))
}

/// The refusal words the second machine's record holds, oldest first.
fn refusals(world: &World) -> Vec<String> {
    store_fixture::events(&world.b.state(), &world.b.main(), LEDGER)
        .into_iter()
        .filter(|event| event.event_type == "fleet-coordination.query-refused")
        .map(|event| event.payload["outcome"].as_str().unwrap().to_owned())
        .collect()
}

/// Hands one request to the receiving door itself, as a bus would, and returns its lines.
fn deliver_lines(
    world: &World,
    dir: &Path,
    channel: &str,
    item: Value,
    session: Option<&str>,
) -> Vec<Value> {
    let mut command = world.b.command(
        &[
            "internal",
            "message-bus",
            "deliver",
            "--channel",
            channel,
            "--dir",
            dir.to_str().unwrap(),
        ],
        "unused",
    );
    match session {
        Some(id) => command.env("FGOS_SESSION_ID", id),
        None => command.env_remove("FGOS_SESSION_ID"),
    };
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{item}").unwrap();
    let out = child.wait_with_output().unwrap();
    let lines: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(!lines.is_empty(), "{out:?}");
    lines
}

/// The last line: the answer of the call.
fn deliver(world: &World, dir: &Path, channel: &str, item: Value, session: Option<&str>) -> Value {
    deliver_lines(world, dir, channel, item, session)
        .pop()
        .unwrap()
}

fn request(id: &str, from: &str, body: Value) -> Value {
    json!({ "v": 1, "id": id, "channel": "fleet-query", "from": from,
            "createdAtMs": 1, "deadlineMs": 2, "body": body })
}

#[test]
fn a_machine_answers_what_it_runs_with_no_agent_session_and_no_path() {
    let mut world = World::new("fleet-builds", json!({}));
    world.connect();

    let reply = ask(&world, &[BUILDS]);
    assert_eq!(reply["answer"], "done", "{reply}");
    let result = &reply["result"];
    assert_eq!(result["messageBus"]["state"], "running", "{reply}");
    assert_eq!(result["fgosd"]["version"], "unknown", "{reply}");
    let project = &result["projects"][0];
    assert_eq!(project["id"], PROJECT_ID, "{reply}");
    assert_eq!(project["name"], "demo", "{reply}");
    assert_eq!(
        project["artifactDigest"],
        format!("sha256:{}", "a".repeat(64))
    );
    // The activation record of this world names no source revision and no instant.
    assert_eq!(project["sourceRevision"], "unknown");
    assert_eq!(project["activatedAt"], "unknown");
    let root = world.root().to_str().unwrap().to_owned();
    assert!(!result.to_string().contains(&root), "{reply}");

    let listed = ask(&world, &["config.patch"]);
    assert_eq!(
        (&listed["answer"], &listed["code"]),
        (&json!("refused"), &json!("not-listed")),
        "{listed}"
    );
    let malformed = ask(&world, &["session-host.ticket", "--arg", "id=../x"]);
    assert_eq!(malformed["code"], "bad-fields", "{malformed}");
    assert_eq!(refusals(&world), ["not-listed", "bad-fields"]);

    let away = said(
        &world
            .a
            .run(&["fleet", "ask", "gamma-abcdef", BUILDS, "--json"]),
    );
    assert_eq!(away["answer"], "unreachable", "{away}");

    // A second project both machines have: the first one's release turns older, so the next one carries the call.
    let origin = world.root().join("second.git");
    git(
        world.root(),
        &["init", "--bare", "-q", "-b", "main", "second.git"],
    );
    let mut seconds = Vec::new();
    for (host, first) in [(&world.a, true), (&world.b, false)] {
        let dir = host.add_checkout(Checkout {
            name: "second",
            stem: "second",
            origin: &origin,
            project_id: SECOND_ID,
            first,
            event: if first { "one" } else { "two" },
        });
        std::fs::copy(
            host.main().join(".fgos/config.json"),
            dir.join(".fgos/config.json"),
        )
        .unwrap();
        seconds.push(dir);
    }
    world.a.ok_in(&seconds[0], &["presence", "heartbeat"]);
    world.b.ok_in(&seconds[1], &["presence", "heartbeat"]);
    world.a.ok_in(&seconds[0], &["store", "sync"]);
    world.a.ok_in(&seconds[0], &["presence", "heartbeat"]);

    // The buses take the new project up on their own time.
    eventually(
        "the second project to carry a call",
        std::time::Duration::from_secs(40),
        || {
            (ask(&world, &[BUILDS, "--target-project", SECOND_ID])["answer"] == "done")
                .then_some(())
        },
    );

    let launcher = world.b.fgos().with_file_name("fgos");
    let text = std::fs::read_to_string(&launcher).unwrap();
    let older = text.replace(
        "case \"$(cat",
        "case \"$project\" in */main) exec \"$real\" internal message-bus deliver --channel not-a-channel --dir \"$project\" ;; esac\ncase \"$(cat",
    );
    assert_ne!(older, text);
    std::fs::write(&launcher, &older).unwrap();
    let skipped = ask(&world, &[BUILDS]);
    assert_eq!(skipped["answer"], "done", "{skipped}");
    assert_eq!(skipped["project"], SECOND_ID, "{skipped}");

    std::fs::write(&launcher, older.replace("*/main)", "*)")).unwrap();
    let none = ask(&world, &[BUILDS]);
    assert_eq!(none["answer"], "not-supported", "{none}");
}

#[test]
fn the_receiving_door_refuses_with_one_word_per_fault_and_serves_no_agent() {
    let world = World::new("fleet-door", json!({}));
    let (from, main) = (world.a.machine.clone(), world.b.main());
    let body = |op: &str| json!({ "op": op, "args": {}, "requestedBy": "owner" });
    let cases = [
        (from.as_str(), json!({ "op": BUILDS }), "bad-request"),
        (from.as_str(), body("session-host.start"), "wrong-channel"),
        ("Not A Machine", body(BUILDS), "bad-id"),
    ];
    for (n, (sender, body, word)) in cases.into_iter().enumerate() {
        let item = request(&format!("c-{n}"), sender, body);
        let line = deliver(&world, &main, "fleet-query", item, None);
        assert_eq!(
            (&line["answer"], &line["code"]),
            (&json!("refused"), &json!(word))
        );
    }
    assert_eq!(refusals(&world), ["bad-request", "wrong-channel", "bad-id"]);
    // A directory with no Store: the query is still refused and nothing is recorded.
    let line = deliver(
        &world,
        world.root(),
        "fleet-query",
        request("c-9", &from, body("config.patch")),
        None,
    );
    assert_eq!(line["code"], "not-listed", "{line}");
    let line = deliver(
        &world,
        world.root(),
        "fleet-query",
        request("c-11", &from, body(BUILDS)),
        None,
    );
    assert_eq!(line["code"], "no-project", "{line}");
    // Listed, and answered by no release yet.
    let line = deliver(
        &world,
        &main,
        "fleet-query",
        request("c-12", &from, body("supervision.room")),
        None,
    );
    assert_eq!(line["code"], "not-supported", "{line}");
    assert_eq!(refusals(&world).last().unwrap(), "not-supported");
    let line = deliver(
        &world,
        &main,
        "fleet-query",
        request("c-10", &from, body(BUILDS)),
        Some("an-agent"),
    );
    assert_eq!(line["answer"], "not-ready", "{line}");
}

/// What the second machine says its `fgosd` and message bus are.
fn programs(world: &World) -> Value {
    let item = request(
        "c-20",
        &world.a.machine,
        json!({ "op": BUILDS, "args": {}, "requestedBy": "owner" }),
    );
    let lines = deliver_lines(world, &world.b.main(), "fleet-query", item, None);
    let body = &lines[0]["body"];
    json!([body["fgosd"], body["messageBus"]])
}

fn build(version: &str, state: &str) -> Value {
    json!({ "version": version, "state": state })
}

#[test]
fn a_build_is_named_only_when_the_process_or_the_install_record_proves_it() {
    let world = World::new("fleet-programs", json!({}));
    let account = Account::of_home(&world.b.root.join("home"));
    let digest = |c: &str| format!("sha256:{}", c.repeat(64));
    let (old, new, bus) = (digest("1"), digest("2"), digest("3"));
    let me = fgos_process::facts::self_identity().unwrap();
    let mut status = Status {
        at: "2026-01-01T00:00:00Z".into(),
        started_at: "2026-01-01T00:00:00Z".into(),
        version: "0.1.0".into(),
        digest: old.clone(),
        boot_id: fgos_process::facts::boot_id(),
        worker: Some(ProcessRef {
            pid: me.pid.0,
            start_time: "not the one of this process".into(),
        }),
        ..Status::default()
    };
    let mut writer = StatusWriter::default();
    std::fs::create_dir_all(account.dir()).unwrap();
    writer.write(&account, &status).unwrap();
    let bus_status = world.b.state().join("message-bus");
    std::fs::create_dir_all(&bus_status).unwrap();
    std::fs::write(bus_status.join("status.json"), r#"{"version":"0.1.0"}"#).unwrap();

    // Nothing installed and nothing running: what a gone process wrote is not the machine's build.
    let missing = build("unknown", "missing");
    assert_eq!(programs(&world), json!([missing, missing]));

    // Stopped after its binary was replaced: only the installed record speaks.
    account
        .write_installed(&InstalledBinary {
            digest: new.clone(),
            source_time: None,
            good: true,
            rejected: Vec::new(),
            path: None,
            previous: None,
        })
        .unwrap();
    let record = account.dir().join("message-bus.json");
    std::fs::write(&record, json!({ "digest": bus }).to_string()).unwrap();
    assert_eq!(
        programs(&world),
        json!([build(&new, "installed"), build(&bus, "installed")])
    );

    // Running, and the status is still the gone worker's: the build that runs is not known yet.
    std::fs::create_dir_all(account.lock_root()).unwrap();
    let lock = account.lock_root().join("fgosd.lock");
    let held = std::fs::File::create(&lock).unwrap();
    assert_eq!(unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) }, 0);
    assert_eq!(programs(&world)[0], build(&new, "installed"));
    std::fs::remove_file(account.dir().join("installed.json")).unwrap();
    assert_eq!(programs(&world)[0], build("unknown", "running"));
    status.worker = Some(ProcessRef {
        pid: me.pid.0,
        start_time: me.start_time.clone(),
    });
    writer.write(&account, &status).unwrap();
    assert_eq!(programs(&world)[0], build(&old, "running"));
    drop(held);

    // A record that cannot be read is neither installed nor missing.
    std::fs::write(account.dir().join("installed.json"), "not json").unwrap();
    std::fs::write(&record, "not json").unwrap();
    let unknown = build("unknown", "unknown");
    assert_eq!(programs(&world), json!([unknown, unknown]));

    // A lock that cannot be read says neither running nor stopped.
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    std::fs::create_dir_all(account.lock_root().join("message-bus.lock")).unwrap();
    std::fs::write(&record, json!({ "digest": bus }).to_string()).unwrap();
    assert_eq!(programs(&world), json!([unknown, unknown]));
}

#[test]
fn an_asker_that_stops_waiting_cancels_the_call_and_the_receiver_is_stopped() {
    let mut world = World::new("fleet-cancel", json!({}));
    world.connect();
    std::fs::write(world.b.root.join("release-mode"), "hold-answers").unwrap();
    let reply = ask(&world, &[BUILDS]);
    assert_eq!(reply["answer"], "expired", "{reply}");
    let main = world.b.main();
    eventually(
        "the held receiver to be stopped",
        std::time::Duration::from_secs(20),
        || {
            world
                .b
                .running(&["--channel", "fleet-query", "--dir", main.to_str().unwrap()])
                .is_empty()
                .then_some(())
        },
    );
}

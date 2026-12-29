//! `fgos fleet ask` over the whole path: two machines, their buses and the receiving project's release, with no
//! agent session on the receiving side.
#![cfg(target_os = "linux")]

mod message_bus_world;

use message_bus_world::*;
use serde_json::{json, Value};
use std::io::Write;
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
fn deliver(world: &World, dir: &Path, channel: &str, item: Value, session: Option<&str>) -> Value {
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
    let text = String::from_utf8_lossy(&out.stdout);
    let last = text.lines().last().unwrap_or_else(|| panic!("{out:?}"));
    serde_json::from_str(last).unwrap()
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

//! The recovery matrix of the adopt door, each row on a real attempt directory
//! with a real kernel lock, driven through the route as the host runs it.
#![cfg(target_os = "linux")]

use crate::support;

use std::fs;
use std::process::{Command, Stdio};

use crate::support::adopt_fixture::{
    adopt, adopt_with, attempt, dead_tuple, hold_lock, live_process, lock_is_free, not_started,
};
use crate::support::herdr::FakeHerdr;
use crate::support::supervisor::internal_harness;
use fgos_holder_lock::{acquire, predecessor, Acquire, Mode, Resource, Wait};
use fgos_process::Domain;
use fgos_run_supervisor::machine_capacity::{write_level, LevelRecord};
use serde_json::json;

const STEPS: [&str; 2] = ["settle-attempt", "finalize-home"];

#[test]
fn adopt_no_binding_and_no_receipt_is_abandoned_not_started_and_the_steps_run_once() {
    let a = attempt("matrix-unbound", &STEPS);
    let first = adopt(&a.dir, &[]);
    assert_eq!(first["state"], "adopted", "{first}");
    assert_eq!(first["outcome"], "abandoned-not-started");
    let receipt = a.json("receipt.json").unwrap();
    assert_eq!(receipt["outcome"], "abandoned-not-started");
    assert_eq!(receipt["synthesizedBy"], "adopt");
    assert!(receipt.get("gateExit").is_none());
    assert_eq!(a.json("closed.json").unwrap()["closedBy"], "adopt");
    assert!(
        !a.path("adopting.json").exists(),
        "the marker goes with the lock"
    );
    assert!(lock_is_free(&a.dir));
    assert_eq!(
        (a.runs_of("settle-attempt"), a.runs_of("finalize-home")),
        (1, 1)
    );

    let again = adopt(&a.dir, &[]);
    assert_eq!(again["state"], "closed");
    assert_eq!(
        (a.runs_of("settle-attempt"), a.runs_of("finalize-home")),
        (1, 1),
        "no step ran again"
    );
}

#[test]
fn adopt_a_lock_and_an_intent_without_an_envelope_is_closed_as_not_started_and_the_steps_run_once()
{
    let a = not_started("matrix-intent", &STEPS);
    let before = a.snapshot();
    let probe = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (probe["state"].as_str(), probe["reason"].as_str()),
        (Some("needs-adopt"), Some("no-envelope")),
        "{probe}"
    );
    assert_eq!(a.snapshot(), before, "a probe writes nothing");

    let line = adopt(&a.dir, &[]);
    assert_eq!(line["state"], "adopted", "{line}");
    assert_eq!(line["outcome"], "abandoned-not-started");
    assert_eq!(line["reason"], "start-refused:no-envelope");
    let envelope = a.json("envelope.json").unwrap();
    assert_eq!(envelope["origin"], "adopt-not-started");
    assert_eq!(envelope["attemptId"], a.attempt_id.as_str());
    assert!(envelope["launch"].get("command").is_none());
    let receipt = a.json("receipt.json").unwrap();
    assert_eq!(receipt["outcome"], "abandoned-not-started");
    assert_eq!(receipt["reason"], "start-refused:no-envelope");
    assert_eq!(receipt["synthesizedBy"], "adopt");
    assert_eq!(a.json("closed.json").unwrap()["closedBy"], "adopt");
    assert!(lock_is_free(&a.dir) && !a.path("adopting.json").exists());
    assert_eq!(
        (a.runs_of("settle-attempt"), a.runs_of("finalize-home")),
        (1, 1)
    );

    assert_eq!(adopt(&a.dir, &[])["state"], "closed");
    assert_eq!(
        (a.runs_of("settle-attempt"), a.runs_of("finalize-home")),
        (1, 1),
        "no step ran again"
    );
}

#[test]
fn adopt_an_intent_is_closed_only_while_its_controller_is_gone_and_only_when_it_names_this_directory(
) {
    let held = not_started("matrix-intent-held", &STEPS);
    let _lock = hold_lock(&held.dir);
    let before = held.snapshot();
    assert_eq!(adopt(&held.dir, &[])["state"], "running");
    assert_eq!(
        held.snapshot(),
        before,
        "a live controller keeps its attempt"
    );

    let elsewhere = not_started("matrix-intent-elsewhere", &STEPS);
    let mut intent = elsewhere.json("attempt-intent.json").unwrap();
    intent["runDir"] = json!(held.dir);
    fs::write(elsewhere.path("attempt-intent.json"), intent.to_string()).unwrap();
    let before = elsewhere.snapshot();
    assert_eq!(adopt(&elsewhere.dir, &[])["state"], "legacy-run");
    assert_eq!(elsewhere.snapshot(), before);

    let old = not_started("matrix-intent-pre-supervisor", &STEPS);
    fs::create_dir_all(old.path("controller/commands")).unwrap();
    let before = old.snapshot();
    assert_eq!(adopt(&old.dir, &[])["state"], "legacy-run");
    assert_eq!(old.snapshot(), before);
}

#[test]
fn adopt_names_why_a_supervisor_never_bound() {
    let a = attempt("matrix-start-refused", &STEPS);
    let note = json!({"v": 1, "attemptId": a.attempt_id, "code": "lock-held", "why": "attempt: kernel-lock-held", "at": "2026-10-18T00:00:00.000Z"});
    fs::write(
        a.path("start-refused.json"),
        serde_json::to_vec(&note).unwrap(),
    )
    .unwrap();

    let probe = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (probe["state"].as_str(), probe["reason"].as_str()),
        (Some("needs-adopt"), Some("start-refused:lock-held")),
        "{probe}"
    );

    let adopted = adopt(&a.dir, &[]);
    assert_eq!(adopted["state"], "adopted", "{adopted}");
    assert_eq!(adopted["outcome"], "abandoned-not-started");
    assert_eq!(adopted["reason"], "start-refused:lock-held");
    assert_eq!(
        a.json("receipt.json").unwrap()["reason"],
        "start-refused:lock-held"
    );
}

#[test]
fn adopt_ignores_a_start_refusal_of_another_attempt() {
    let a = attempt("matrix-start-refused-other", &STEPS);
    let note = json!({"v": 1, "attemptId": "att_someone_else", "code": "lock-held", "why": "x", "at": "2026-10-18T00:00:00.000Z"});
    fs::write(
        a.path("start-refused.json"),
        serde_json::to_vec(&note).unwrap(),
    )
    .unwrap();
    let adopted = adopt(&a.dir, &[]);
    assert_eq!(adopted["state"], "adopted", "{adopted}");
    assert!(adopted.get("reason").is_none(), "{adopted}");
}

#[test]
fn adopt_a_binding_without_gate_exit_is_gate_lost_and_records_the_outbox() {
    for (name, outbox) in [("matrix-lost-bare", false), ("matrix-lost-outbox", true)] {
        let a = attempt(name, &STEPS);
        a.bind(&dead_tuple());
        if outbox {
            a.outbox_result();
        }
        let line = adopt(&a.dir, &[]);
        assert_eq!(line["state"], "adopted", "{line}");
        assert_eq!(line["outcome"], "gate-lost");
        let receipt = a.json("receipt.json").unwrap();
        assert_eq!(receipt["outcome"], "gate-lost");
        assert_eq!(receipt["outboxPresent"], outbox);
        assert_eq!(receipt["synthesizedBy"], "adopt");
    }
}

#[test]
fn adopt_a_gate_exit_without_receipt_becomes_the_receipt() {
    for (stopped_by, outcome) in [
        ("agent", "exited"),
        ("idle", "timeout"),
        ("hard-ceiling", "timeout"),
        ("cancel", "cancelled"),
    ] {
        let a = attempt(&format!("matrix-exit-{stopped_by}"), &STEPS);
        a.bind(&dead_tuple());
        a.gate_exit(stopped_by);
        a.outbox_result();
        let line = adopt(&a.dir, &[]);
        assert_eq!(line["outcome"], outcome, "{line}");
        let receipt = a.json("receipt.json").unwrap();
        assert_eq!(receipt["gateExit"]["stoppedBy"], stopped_by);
        assert_eq!(
            receipt["outboxPresent"], true,
            "the outbox is recorded whatever stopped the gate"
        );
        assert_eq!(receipt["synthesizedBy"], "adopt");
    }
}

#[test]
fn adopt_a_receipt_that_exists_stands_and_only_the_missing_steps_run() {
    let a = attempt("matrix-receipt", &STEPS);
    a.bind(&dead_tuple());
    let receipt = json!({"v": 1, "attemptId": a.attempt_id, "outcome": "exited", "captureDigests": {"stdout": null, "stderr": null}, "outboxPresent": true, "synthesizedBy": "supervisor", "publishedAt": "2026-10-18T00:00:00.000Z"});
    fs::write(a.path("receipt.json"), receipt.to_string()).unwrap();
    fs::create_dir_all(a.path("steps")).unwrap();
    fs::write(a.path("steps/settle-attempt.json"), "{}").unwrap();
    let line = adopt(&a.dir, &[]);
    assert_eq!(line["state"], "adopted");
    assert_eq!(line["outcome"], "exited");
    assert_eq!(
        a.json("receipt.json").unwrap()["synthesizedBy"],
        "supervisor",
        "the receipt was not rewritten"
    );
    assert_eq!(
        (a.runs_of("settle-attempt"), a.runs_of("finalize-home")),
        (0, 1)
    );
}

#[test]
fn adopt_a_step_that_asks_for_a_retry_leaves_the_attempt_open_for_the_next_adopter() {
    let a = attempt("matrix-retry", &[]);
    // Rewrite the envelope with a step that retries until a flag file exists.
    let flag = a.path("go-ahead");
    let script = format!("if [ -e {0} ]; then echo x >> {1}/ran-settle-attempt; else echo '{{\"result\":\"retry\",\"reason\":\"not-yet\"}}'; exit 75; fi", flag.display(), a.dir.display());
    let mut envelope: serde_json::Value = a.json("envelope.json").unwrap();
    envelope["steps"] = json!([support::supervisor::shell_step(
        &a.dir,
        "settle-attempt",
        &script,
        10_000
    )]);
    envelope.as_object_mut().unwrap().remove("digest");
    let digest = fgos_run_supervisor::envelope::digest(&envelope).unwrap();
    envelope["digest"] = json!(digest);
    fs::write(a.path("envelope.json"), envelope.to_string()).unwrap();

    let first = adopt(&a.dir, &[]);
    assert_eq!(first["state"], "open", "{first}");
    assert_eq!(first["pendingStep"], "settle-attempt");
    assert_eq!(first["reason"], "not-yet");
    assert!(!a.path("closed.json").exists() && a.path("receipt.json").exists());
    assert!(lock_is_free(&a.dir) && !a.path("adopting.json").exists());

    fs::write(&flag, "").unwrap();
    let second = adopt(&a.dir, &[]);
    assert_eq!(second["state"], "adopted", "{second}");
    assert_eq!(a.runs_of("settle-attempt"), 1);
}

#[test]
fn adopt_a_held_lock_is_running_and_an_adopting_marker_makes_it_being_adopted() {
    let a = attempt("matrix-held", &STEPS);
    let _lock = hold_lock(&a.dir);
    let before = a.snapshot();
    assert_eq!(adopt(&a.dir, &[])["state"], "running");
    assert_eq!(adopt(&a.dir, &["--probe-only"])["state"], "running");
    fs::write(a.path("adopting.json"), "{}").unwrap();
    let before_marker = a.snapshot();
    assert_eq!(adopt(&a.dir, &[])["state"], "being-adopted");
    assert_eq!(a.snapshot(), before_marker, "nothing changed");
    fs::remove_file(a.path("adopting.json")).unwrap();
    assert_eq!(a.snapshot(), before);
    assert_eq!(
        (a.runs_of("settle-attempt"), a.runs_of("finalize-home")),
        (0, 0)
    );
}

#[test]
fn adopt_a_run_dir_without_the_v3_layout_is_legacy_and_nothing_changes() {
    let none = attempt("matrix-legacy-nolock", &STEPS);
    fs::remove_file(none.path("attempt.lock")).unwrap();
    let before = none.snapshot();
    assert_eq!(adopt(&none.dir, &[])["state"], "legacy-run");
    assert_eq!(none.snapshot(), before);

    let old = attempt("matrix-legacy-v2", &STEPS);
    let mut envelope = old.json("envelope.json").unwrap();
    envelope["v"] = json!(2);
    fs::write(old.path("envelope.json"), envelope.to_string()).unwrap();
    let before = old.snapshot();
    assert_eq!(adopt(&old.dir, &[])["state"], "legacy-run");
    assert_eq!(old.snapshot(), before);
}

#[test]
fn adopt_probe_only_reports_without_writing_or_running_anything() {
    let a = attempt("matrix-probe", &STEPS);
    a.bind(&dead_tuple());
    a.gate_exit("agent");
    let before = a.snapshot();
    let line = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(line["state"], "needs-adopt", "{line}");
    assert_eq!(a.snapshot(), before);

    let (mut child, tuple) = live_process();
    a.bind(&tuple);
    let before = a.snapshot();
    let line = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (line["state"].as_str(), line["reason"].as_str()),
        (Some("running"), Some("gate-alive"))
    );
    assert_eq!(a.snapshot(), before);
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn adopt_a_domain_that_a_dead_gate_left_behind_is_ended_before_the_attempt_goes_on() {
    let a = attempt("matrix-domain", &STEPS);
    let (mut child, tuple) = live_process();
    a.bind_domain(
        &dead_tuple(),
        &predecessor::domain_json(&Domain::LinuxGate(tuple.clone())),
    );
    a.declare(&tuple);
    a.gate_exit("agent");
    let line = adopt(&a.dir, &[]);
    assert_eq!(line["state"], "adopted", "{line}");
    let status = child.wait().unwrap();
    assert!(
        !status.success(),
        "the remaining process of the domain was ended"
    );
    assert!(
        !a.path("attempt.lock.predecessor.json").exists(),
        "the record was cleared by the rule"
    );
    assert_eq!(a.runs_of("settle-attempt"), 1);
}

#[test]
fn adopt_a_domain_that_cannot_be_judged_stays_held_and_nothing_else_happens() {
    let a = attempt("matrix-held-domain", &STEPS);
    // A Windows job on Linux: no driver can say it is empty or end it, so it must not count as empty.
    let (mut child, me) = live_process();
    let record = json!({
        "domainKind": "windows-job",
        "domainId": {
            "job": "Local\\fgos-test-job",
            "sessionId": "1",
            "declaredAt": "1",
            "holder": {"host": me.host, "pid": me.pid.0, "startTime": me.start_time},
            "keeper": null,
        },
    });
    a.bind_domain(&dead_tuple(), &record);
    a.declare_record(&record);
    let line = adopt(&a.dir, &["--kill-wait-ms", "100"]);
    assert_eq!(
        (line["state"].as_str(), line["reason"].as_str()),
        (Some("held"), Some("predecessor-domain-not-empty")),
        "{line}"
    );
    assert!(!a.path("receipt.json").exists() && !a.path("adopting.json").exists());
    assert_eq!(a.runs_of("settle-attempt"), 0);
    assert!(lock_is_free(&a.dir), "the lock was given back");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn adopt_a_declared_domain_without_a_binding_is_not_called_empty() {
    let a = attempt("matrix-declared-only", &STEPS);
    let (mut child, tuple) = live_process();
    a.declare(&tuple);
    let line = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (line["state"].as_str(), line["reason"].as_str()),
        (Some("running"), Some("domain-not-empty")),
        "{line}"
    );
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn adopt_a_best_effort_attempt_with_a_live_agent_outside_its_domain_ends_the_agent_before_closing()
{
    let a = attempt("matrix-agent-outside", &STEPS);
    // The gate is dead and its group empty, but the agent leads a group of its own and still runs.
    let (mut agent, tuple) = live_process();
    a.bind(&dead_tuple());
    a.best_effort_agent(&tuple);
    a.gate_exit("agent");

    let probe = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (probe["state"].as_str(), probe["reason"].as_str()),
        (Some("running"), Some("domain-not-empty")),
        "{probe}"
    );
    let scan = adopt_with(&["--scan"], &format!("{}\n", a.dir.display())).1;
    assert_eq!(
        (scan[0]["state"].as_str(), scan[0]["reason"].as_str()),
        (Some("running"), Some("domain-not-empty")),
        "{scan:?}"
    );
    assert_eq!(a.runs_of("settle-attempt"), 0);

    let line = adopt(&a.dir, &[]);
    assert_eq!(line["state"], "adopted", "{line}");
    assert!(
        !agent.wait().unwrap().success(),
        "the agent was ended by identity"
    );
    assert_eq!(a.runs_of("settle-attempt"), 1);
}

/// The level bounds new takers only: an agent that is already running is seated above it.
#[test]
fn adopt_seats_a_live_agent_above_the_level() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-adopt-level-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    write_level(
        &root,
        &LevelRecord {
            level: 1,
            changed_at: now,
            measured_at: now,
            unreadable_since: None,
        },
    )
    .unwrap();
    let pool = root.join("locks").join("lane");
    fs::create_dir_all(&pool).unwrap();
    let _seat = match acquire(
        &Resource::new("lane", pool.join("0.lock")),
        Mode::Ex,
        Wait::Try,
        0,
    ) {
        Acquire::Acquired(handle) => handle,
        other => panic!("{other:?}"),
    };
    let a = attempt("matrix-above-level", &STEPS);
    let (mut agent, tuple) = live_process();
    a.bind(&dead_tuple());
    a.best_effort_agent(&tuple);
    a.gate_exit("agent");
    let mut envelope = a.json("envelope.json").expect("envelope.json");
    envelope["lanes"] = json!({"ceiling": 4, "waitMs": 0, "project": "p1", "kind": "worker"});
    envelope["digest"] = serde_json::Value::Null;
    envelope["digest"] = json!(fgos_run_supervisor::envelope::digest(&envelope).unwrap());
    fs::write(a.path("envelope.json"), envelope.to_string()).unwrap();

    let child = Command::new(internal_harness())
        .args(["internal", "adopt", "--protocol", "1", "--run-dir"])
        .arg(&a.dir)
        .env_clear()
        .env("FGOS_STATE_ROOT", &root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (code, lines) = crate::support::adopt_fixture::adopt_finish(child);
    assert_eq!(code, 0, "{lines:?}");
    assert_eq!(lines[0]["lane"], "lane-pool-over", "{lines:?}");
    let note = fs::read_to_string(pool.join("1.holder.json")).expect("a seat above the level");
    assert!(note.contains("p1"), "{note}");
    let _ = agent.wait();
}

/// The intent of a terminal attempt whose controller died after it named the pane it was about to allocate.
fn intent_names_its_pane(a: &support::adopt_fixture::Fixture) {
    let mut intent = a.json("attempt-intent.json").unwrap();
    intent["mode"] = json!("terminal");
    intent["terminal"] = json!({
        "slot": {"key": a.attempt_id, "groupKey": "g"},
        "endpointEnv": {"FGOS_HERDR_BIN": FakeHerdr::bin()},
    });
    fs::write(a.path("attempt-intent.json"), intent.to_string()).unwrap();
}

/// `fgos internal adopt` of one directory, in reach of the herdr the controller used; its one line.
fn adopt_in_reach_of(herdr: &FakeHerdr, a: &support::adopt_fixture::Fixture) -> serde_json::Value {
    let out = Command::new(internal_harness())
        .args(["internal", "adopt", "--protocol", "1", "--run-dir"])
        .arg(&a.dir)
        .env_clear()
        .envs(herdr.env())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).expect("one adopt line")
}

/// A controller that opened a pane for its attempt and died before it wrote the envelope leaves the pane
/// with nobody who knows its key: the attempt-intent names no slot, so the envelope adopt publishes has
/// none and no step ever decides what becomes of the pane. The intent states the slot the controller
/// allocated (the key is the attempt id), and adopt hands it to the existing `release-slot` step.
#[test]
fn adopt_an_intent_whose_controller_opened_a_pane_decides_what_becomes_of_that_pane() {
    let herdr = FakeHerdr::new("adopt-intent-pane");
    let a = not_started("matrix-intent-pane", &STEPS);
    herdr.allocate(&a.attempt_id);
    intent_names_its_pane(&a);

    let line = adopt_in_reach_of(&herdr, &a);
    assert_eq!(line["state"], "adopted", "{line}");
    assert_eq!(line["outcome"], "abandoned-not-started");

    assert!(
        a.path("steps/release-slot.json").exists(),
        "adopt closed the attempt and never decided what becomes of its pane (calls: {:?})",
        herdr.calls_starting("pane")
    );
}

/// A controller can die after it named the pane and before terminal-control recorded it. No incarnation
/// knows the key, so no pane was ever allocated for it: the attempt closes with nothing to release,
/// instead of asking terminal-control about that key forever.
#[test]
fn adopt_an_intent_whose_pane_was_never_allocated_closes_with_nothing_to_release() {
    let herdr = FakeHerdr::new("adopt-intent-no-pane");
    let a = not_started("matrix-intent-no-pane", &STEPS);
    intent_names_its_pane(&a);

    let line = adopt_in_reach_of(&herdr, &a);
    assert_eq!(line["state"], "adopted", "{line}");
    let receipt = a
        .json("steps/release-slot.json")
        .expect("release-slot receipt");
    assert_eq!(receipt["detail"]["noRecord"], true, "{receipt}");
    assert!(herdr.calls_starting("pane close").is_empty());
}

#[test]
fn adopt_probe_answers_stuck_and_adoptable_when_the_release_that_wrote_the_envelope_is_there() {
    let a = attempt("matrix-probe-adoptable", &STEPS);
    a.bind_release(&internal_harness());
    let before = a.snapshot();
    let line = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (line["state"].as_str(), line["adoptable"].as_bool()),
        (Some("needs-adopt"), Some(true)),
        "{line}"
    );
    assert!(line.get("gone").is_none(), "{line}");
    assert_eq!(a.snapshot(), before, "a probe writes nothing");
}

#[test]
fn adopt_probe_names_what_is_gone_when_the_release_that_wrote_the_envelope_was_removed() {
    let a = attempt("matrix-probe-gone", &STEPS);
    let missing_host = a.path("removed-host");
    a.bind_release(&missing_host);
    let line = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(
        (line["state"].as_str(), line["adoptable"].as_bool()),
        (Some("needs-adopt"), Some(false)),
        "{line}"
    );
    assert_eq!(line["gone"], json!([missing_host]));
}

#[test]
fn adopt_probe_takes_no_lock_and_answers_nothing_about_adoption_while_the_attempt_runs() {
    let a = attempt("matrix-probe-held", &STEPS);
    a.bind_release(&a.path("removed-host"));
    let _lock = hold_lock(&a.dir);
    let line = adopt(&a.dir, &["--probe-only"]);
    assert_eq!(line["state"], "running", "{line}");
    assert!(
        line.get("adoptable").is_none() && line.get("gone").is_none(),
        "{line}"
    );
}

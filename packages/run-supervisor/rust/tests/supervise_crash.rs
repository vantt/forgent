//! The supervisor can die at any time; the gate keeps the agent's IO and the
//! lock until the agent is done.
#![cfg(target_os = "linux")]

mod shared;
mod support;

use std::fs;
use std::time::{Duration, Instant};

use fgos_process::containment::{select, SelectEnv};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts;
use fgos_process::ProcId;
use serde_json::json;
use support::supervisor::*;
use support::*;

#[test]
fn a_supervisor_killed_midway_leaves_the_agent_running_and_the_lock_held_until_the_gate_exits() {
    let Some(_driver) = bwrap_driver("supervise-crash") else {
        return;
    };
    let mut run = SupRun::new("crash", &RunOpts::agent(2_500));
    let supervisor = run.start();
    let tuple = facts::identity_of(ProcId(supervisor.id())).expect("supervisor identity");
    wait_until(Duration::from_secs(30), "the agent binding", || {
        run.path("agent-binding.json").exists()
    });

    signal_by_identity(&tuple, Signal::Kill);
    let mut supervisor = supervisor;
    let _ = supervisor.wait();

    assert!(
        !run.path("gate-exit.json").exists(),
        "the agent is still running"
    );
    assert!(
        !lock_is_free(&run.path("attempt.lock")),
        "the gate keeps the attempt lock after its supervisor died"
    );

    wait_until(
        Duration::from_secs(30),
        "the gate to end the attempt",
        || run.path("gate-exit.json").exists(),
    );
    let exit = run.json("gate-exit.json").unwrap();
    assert_eq!(exit["stoppedBy"], "agent");
    assert_eq!(exit["exitCode"], 0, "the agent never saw EPIPE or SIGPIPE");
    assert!(
        run.outbox.join("result-1.json").exists(),
        "the agent finished its work"
    );
    assert!(fs::read_to_string(&run.stdout).unwrap().contains("tick"));
    wait_until(
        Duration::from_secs(5),
        "the lock to be free after the gate exits",
        || lock_is_free(&run.path("attempt.lock")),
    );
    assert!(
        !run.path("receipt.json").exists(),
        "no supervisor, no receipt: adopt synthesizes it"
    );
}

// `a_supervisor_killed_midway_leaves_the_agent_running_and_the_lock_held_until_the_gate_exits` kills
// the supervisor while the worker keeps running to produce an outbox result; no existing crash test
// kills or exits the worker itself without a claim under long deadlines to prove the attempt settles
// early as infrastructure (`gateExit.stoppedBy == "agent"`, `outboxPresent == false`, which settlement
// turns into `infra-exec-failed` or `infra-no-report`) within 60 s and well before its ceiling.
#[test]
fn a_worker_that_dies_without_a_report_ends_its_attempt_within_a_minute() {
    let preferred = match select(&SelectEnv::default()).expect("select").name() {
        "bwrap-pidns" => "linux-gate",
        other => other,
    };
    for (case, action, expected_code, expected_signal) in [
        (
            "dead-worker-sigkill",
            "kill -KILL $$",
            None,
            Some("SIGKILL"),
        ),
        ("dead-worker-exit0", "exit 0", Some(0), None),
    ] {
        let mut opts = RunOpts::agent(0);
        opts.preferred = preferred.into();
        opts.soft_ms = Some(300_000);
        opts.idle_ms = Some(300_000);
        opts.ceiling_in_ms = 600_000;
        let script =
            format!("echo $$ > agent.up; while [ ! -f die.now ]; do sleep 0.05; done; {action}");
        let mut run = SupRun::new_with(case, &opts, |e| {
            e["launch"]["command"] = json!("/bin/sh");
            e["launch"]["args"] = json!(["-c", script]);
        });
        let supervisor = run.start();
        wait_until(
            Duration::from_secs(30),
            "the worker to bind and enter the wait loop",
            || run.path("agent-binding.json").exists() && run.path("agent.up").exists(),
        );

        let died_at = Instant::now();
        fs::write(run.path("die.now"), "1").unwrap();

        let (code, line) = finish(supervisor, Duration::from_secs(60));
        assert!(
            died_at.elapsed() < Duration::from_secs(60),
            "{case}: settled in {:?}, expected within 60 s",
            died_at.elapsed()
        );
        assert_eq!(code, 0, "{case}: {}", run.log());
        assert_eq!(line["result"], "closed", "{case}: {line}");
        assert_eq!(line["outcome"], "exited", "{case}: {line}");
        assert!(
            !run.path("stop-requested.json").exists(),
            "{case}: settled from worker death, not soft-deadline/idle ceiling"
        );

        let receipt = run.json("receipt.json").expect("receipt.json");
        assert_eq!(receipt["outcome"], "exited", "{case}: {receipt}");
        assert_eq!(receipt["outboxPresent"], false, "{case}: {receipt}");
        assert!(receipt["outboxResult"].is_null(), "{case}: {receipt}");
        assert_eq!(
            receipt["gateExit"]["stoppedBy"], "agent",
            "{case}: {receipt}"
        );
        if let Some(exit_code) = expected_code {
            assert_eq!(
                receipt["gateExit"]["exitCode"], exit_code,
                "{case}: {receipt}"
            );
        }
        if let Some(sig) = expected_signal {
            assert_eq!(receipt["gateExit"]["signal"], sig, "{case}: {receipt}");
        }
        assert!(
            lock_is_free(&run.path("attempt.lock")),
            "{case}: attempt lock must be free after settle"
        );
    }
}

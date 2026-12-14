//! A second supervisor for an attempt whose first supervisor died must refuse before it touches the lock:
//! taking it would end the still-live domain the design promises to keep alive. The attempt is left to adopt.
#![cfg(target_os = "linux")]


use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::time::Duration;

use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::mapped::{spawn_mapped, MappedLead, MappedSpawn, MappedStdio};
use fgos_process::{facts, FdSlot, ProcId};
use crate::support::supervisor::*;
use crate::support::*;

#[test]
fn a_second_supervisor_refuses_a_bound_attempt_and_leaves_the_live_agent_alone() {
    let Some(_driver) = bwrap_driver("supervise-guard") else {
        return;
    };
    let mut run = SupRun::new("guard", &RunOpts::agent(2_500));
    let first = run.start();
    let tuple = facts::identity_of(ProcId(first.id())).expect("supervisor identity");
    wait_until(Duration::from_secs(30), "the agent binding", || {
        run.path("agent-binding.json").exists()
    });
    signal_by_identity(&tuple, Signal::Kill);
    let mut first = first;
    let _ = first.wait();
    assert!(
        !lock_is_free(&run.path("attempt.lock")),
        "the gate keeps the lock after its supervisor died"
    );

    // The second start gets a description of the lock file, as a controller restart would.
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(run.path("attempt.lock"))
        .unwrap();
    let request = MappedSpawn {
        argv: vec![
            internal_harness().into_os_string(),
            "internal".into(),
            "supervise".into(),
            "--protocol".into(),
            "1".into(),
            "--envelope".into(),
            run.envelope.clone().into_os_string(),
        ],
        env: Vec::new(),
        clear_env: true,
        cwd: None,
        lead: MappedLead::Session,
        stdio: [MappedStdio::Null, MappedStdio::Piped, MappedStdio::Null],
    };
    let second = spawn_mapped(&request, &[(FdSlot(3), &lock)]).expect("second supervisor starts");
    let (code, line) = finish(second, Duration::from_secs(20));
    assert_eq!(code, 71, "{line}");
    assert_eq!(line["code"], "attempt-already-bound");
    assert!(
        !run.path("start-refused.json").exists(),
        "the refusal is not a failed start of the attempt"
    );

    // The agent was not touched: it finishes by itself and the gate ends the attempt.
    wait_until(
        Duration::from_secs(30),
        "the gate to end the attempt",
        || run.path("gate-exit.json").exists(),
    );
    let exit = run.json("gate-exit.json").unwrap();
    assert_eq!(exit["stoppedBy"], "agent");
    assert_eq!(exit["exitCode"], 0);
    assert!(
        run.outbox.join("result-1.json").exists(),
        "the agent finished its work"
    );
}

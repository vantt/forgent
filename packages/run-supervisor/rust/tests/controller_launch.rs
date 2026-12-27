//! The controller's launch half against the vectors recorded from `direct-launch.mjs`
//! (`contracts/controller/launch.v1.json`), plus the files, locks and waits the vectors cannot carry.

use fgos_process::vector_paths::{posix, posix_str};
use fgos_run_supervisor::controller::launch::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const VECTOR: &str = include_str!("../../contracts/controller/launch.v1.json");

fn vector() -> Value {
    serde_json::from_str(VECTOR).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-controller-launch-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn host() -> AttemptHost {
    AttemptHost {
        host_bin: "/h/fgos".into(),
        payload_root: "/h/payload".into(),
    }
}

/// The recorder's normalisation: clock fields become an offset from `createdAt` in whole seconds.
fn normalised(envelope: &Value) -> Value {
    let created = envelope["createdAt"]["boottimeNs"].as_i64().unwrap();
    let secs =
        |at: &Value| ((at["boottimeNs"].as_i64().unwrap() - created) as f64 / 1e9).round() as i64;
    let mut out = envelope.clone();
    out["createdAt"] = json!({"bootId": "<boot>"});
    if !envelope["deadlines"]["softAt"].is_null() {
        out["deadlines"]["softAt"] =
            json!({"bootId": "<boot>", "afterSec": secs(&envelope["deadlines"]["softAt"])});
    }
    out["deadlines"]["hardCeiling"] =
        json!({"bootId": "<boot>", "afterSec": secs(&envelope["deadlines"]["hardCeiling"])});
    out
}

struct Case {
    mutating: bool,
    cwd_lease_file: Option<&'static str>,
    confined: Option<Vec<String>>,
    max_output: Option<u64>,
    idle: u64,
    timeout: u64,
    lanes: bool,
    terminal: bool,
    extra: Vec<String>,
    session: Option<Value>,
    ceiling: Option<u64>,
}

impl Case {
    fn base() -> Self {
        Case {
            mutating: true,
            cwd_lease_file: Some("/l/cwd.lock"),
            confined: Some(vec!["--unshare-pid".into(), "--".into()]),
            max_output: Some(4096),
            idle: 500,
            timeout: 1000,
            lanes: false,
            terminal: false,
            extra: vec![],
            session: None,
            ceiling: None,
        }
    }
}

fn build(case: &Case) -> Result<Value, fgos_run_supervisor::controller::error::DispatchError> {
    let host = host();
    let attempt = AttemptLaunch {
        command: "/bin/agent".into(),
        args: if case.confined.is_some() {
            vec!["-p".into()]
        } else {
            vec![]
        },
        env: if case.confined.is_some() {
            Map::from_iter([("A".to_string(), json!("1"))])
        } else {
            Map::new()
        },
        bwrap_prefix: case.confined.clone(),
        bwrap_executable: case.confined.as_ref().map(|_| "/usr/bin/bwrap".to_string()),
    };
    let step_env = Map::from_iter([("PATH".to_string(), json!("/bin"))]);
    let cli = json!("claude");
    let terminal = TerminalInput {
        brief_path: "/r/brief.md".into(),
        outbox_dir: Some("/r/out".into()),
        group_key: "g1".into(),
        socket_path: "/run/u/fgos/abc.sock".into(),
        exit_command: None,
        orphan_settle_ms: 100,
        retain_failed_pane_ms: Some(json!(5000)),
    };
    let lanes = lane_transport(
        Some(&LaneSettings {
            ceiling: Some(4),
            lane_wait_sec: 3,
        }),
        0,
        None,
    );
    build_envelope(&EnvelopeInput {
        attempt_id: "att-1",
        unit_run_id: "ur-1",
        run_dir: Path::new("/r/run"),
        host: &host,
        cwd: "/w",
        mutating: case.mutating,
        attempt: &attempt,
        timeout_ms: case.timeout,
        idle_timeout_ms: case.idle,
        max_output_bytes: case.max_output,
        cli: &cli,
        step_env: &step_env,
        gate_kill_grace_ms: 2000,
        kill_wait_ms: 300,
        cwd_lease_file: case.cwd_lease_file,
        cwd_lease_owner: None,
        identity: None,
        terminal: case.terminal.then_some(&terminal),
        extra_steps: &case.extra,
        session: case.session.as_ref(),
        ceiling_ms: case.ceiling,
        lanes: case.lanes.then_some(&lanes).and_then(|l| l.as_ref()),
    })
}

#[test]
fn a_leads_session_envelope_carries_its_seat_and_another_sessions_does_not() {
    for (persona, carried) in [("lead", true), ("planner", true), ("shaper", false)] {
        let envelope = build(&Case {
            terminal: true,
            session: Some(json!({"role": "head:x-y", "persona": persona, "verbs": []})),
            ceiling: Some(9000),
            lanes: true,
            ..Case::base()
        })
        .unwrap();
        assert_eq!(envelope.get("lanes").is_some(), carried, "{persona}");
    }
}

#[test]
fn every_recorded_envelope_and_refusal_is_built_as_the_node_launcher_built_it() {
    let session = Some(json!({"role": "head:a-b", "verbs": []}));
    let cases: Vec<(&str, Case)> = vec![
        ("direct-confined-mutating", Case::base()),
        (
            "direct-readonly-unconfined",
            Case {
                mutating: false,
                cwd_lease_file: None,
                confined: None,
                max_output: Some(0),
                idle: 0,
                timeout: 0,
                ..Case::base()
            },
        ),
        (
            "direct-lanes",
            Case {
                lanes: true,
                ..Case::base()
            },
        ),
        (
            "terminal-lanes-extra-step",
            Case {
                terminal: true,
                extra: vec!["cleanup-trust".into()],
                lanes: true,
                ..Case::base()
            },
        ),
        (
            "session",
            Case {
                terminal: true,
                session: session.clone(),
                ceiling: Some(9000),
                lanes: true,
                ..Case::base()
            },
        ),
        (
            "session-needs-terminal",
            Case {
                session: session.clone(),
                ceiling: Some(9000),
                ..Case::base()
            },
        ),
        (
            "session-needs-ceiling",
            Case {
                terminal: true,
                session: session.clone(),
                ..Case::base()
            },
        ),
        (
            "too-many-steps",
            Case {
                extra: vec!["a".into(), "b".into()],
                ..Case::base()
            },
        ),
        (
            "pid-namespace-required",
            Case {
                confined: Some(vec!["--ro-bind".into(), "--".into()]),
                ..Case::base()
            },
        ),
    ];
    let recorded = vector();
    let recorded = recorded["envelopes"].as_array().unwrap();
    assert_eq!(recorded.len(), cases.len());
    for ((label, case), want) in cases.iter().zip(recorded) {
        assert_eq!(want["label"], *label);
        match build(case) {
            Ok(body) => {
                // The recording was made on Linux, where the plain process-tree driver is `linux-pgroup`; each
                // platform names its own.
                let mut want = want["envelope"].clone();
                if cfg!(target_os = "macos") && want["containment"]["preferred"] == "linux-pgroup" {
                    want["containment"]["preferred"] = json!("macos-tree");
                }
                if cfg!(windows) && want["containment"]["preferred"] == "linux-pgroup" {
                    want["containment"]["preferred"] = json!("windows-job");
                }
                // The recording joins paths with `/`; a platform with drives and `\` is read through `posix`.
                assert_eq!(posix(normalised(&body)), posix(want), "envelope {label}")
            }
            Err(error) => {
                assert_eq!(
                    json!({"code": error.code, "message": error.message, "runDir": error.detail["runDir"]}),
                    want["error"],
                    "refusal {label}"
                );
            }
        }
    }
}

#[test]
fn paths_gate_commands_lane_transport_and_waits_match_the_recorded_answers() {
    let v = vector();
    let paths = attempt_paths(Path::new("/r/run"), "a1");
    let want = &v["paths"];
    assert_eq!(
        posix_str(paths.run_dir.to_str().unwrap()),
        posix_str(want["runDir"].as_str().unwrap())
    );
    assert_eq!(
        posix_str(paths.side_file.to_str().unwrap()),
        posix_str(want["sideFile"].as_str().unwrap())
    );
    assert_eq!(
        posix_str(paths.capture_dir.to_str().unwrap()),
        posix_str(want["captureDir"].as_str().unwrap())
    );
    assert_eq!(
        posix_str(paths.stdout.to_str().unwrap()),
        posix_str(want["stdout"].as_str().unwrap())
    );
    assert_eq!(
        posix_str(paths.stderr.to_str().unwrap()),
        posix_str(want["stderr"].as_str().unwrap())
    );
    assert_eq!(
        posix_str(paths.gate_exit.to_str().unwrap()),
        posix_str(want["gateExit"].as_str().unwrap())
    );
    assert_eq!(
        posix_str(paths.outbox_dir.to_str().unwrap()),
        posix_str(want["outboxDir"].as_str().unwrap())
    );
    assert_eq!(
        posix(json!(attempt_gate_command(
            "/h/fgos",
            Path::new("/r/run"),
            None
        ))),
        posix(v["gate"]["direct"].clone())
    );
    assert_eq!(
        posix(json!(attempt_gate_command(
            "/h/fgos",
            Path::new("/r/run"),
            Some("/run/u/s.sock")
        ))),
        posix(v["gate"]["terminal"].clone())
    );
    for row in v["laneTransport"].as_array().unwrap() {
        let lanes = (!row["lanes"].is_null()).then(|| LaneSettings {
            ceiling: row["lanes"]["ceiling"].as_u64(),
            lane_wait_sec: row["lanes"]["laneWaitSec"].as_u64().unwrap(),
        });
        let got = lane_transport(lanes.as_ref(), row["depth"].as_u64().unwrap(), None);
        assert_eq!(got.unwrap_or(Value::Null), row["out"], "{row}");
    }
    for row in v["waits"].as_array().unwrap() {
        let envelope = &row["envelope"];
        assert_eq!(
            lane_wait_budget_ms(envelope),
            row["laneWaitMs"].as_u64().unwrap()
        );
        assert_eq!(
            binding_wait_ms(envelope),
            row["bindingWaitMs"].as_u64().unwrap()
        );
        assert_eq!(
            settlement_ceiling_ms(envelope, 1000, 500),
            row["settlementCeilingMs"].as_u64().unwrap()
        );
    }
}

#[test]
fn the_step_environment_passes_the_allow_list_and_fgos_variables_but_never_a_lock_descriptor() {
    let env = std::collections::BTreeMap::from_iter(
        [
            ("PATH", "/bin"),
            ("HOME", "/home/u"),
            ("FGOS_X", "1"),
            ("FGOS_LOCK_FD", "x"),
            ("FGOS_LOCK_JOB", "j"),
            ("OTHER", "z"),
            ("XDG_RUNTIME_DIR", "/run/u"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string())),
    );
    let out = attempt_step_env(&env);
    for kept in ["PATH", "HOME", "FGOS_X", "XDG_RUNTIME_DIR"] {
        assert!(out.contains_key(kept), "{kept}");
    }
    for dropped in ["FGOS_LOCK_FD", "FGOS_LOCK_JOB", "OTHER"] {
        assert!(!out.contains_key(dropped), "{dropped}");
    }
    assert!(out["FGOS_STATE_ROOT"]
        .as_str()
        .is_some_and(|s| s.starts_with('/')));
}

#[test]
fn an_attempts_writer_id_replaces_what_the_controller_carried() {
    let env = Map::from_iter([
        ("FGOS_SESSION_ID".to_string(), json!("old")),
        ("A".to_string(), json!("1")),
    ]);
    let out = with_identity_env(
        &env,
        Some(&json!({"writerId": "w1", "parentWriterId": "p1"})),
    );
    assert_eq!(out["FGOS_SESSION_ID"], "w1");
    assert_eq!(out["FGOS_PARENT_WRITER_ID"], "p1");
    assert_eq!(out["A"], "1");
    assert_eq!(with_identity_env(&env, None), env);
}

#[test]
fn the_envelope_and_the_side_file_are_each_written_once_and_the_digest_verifies() {
    let dir = scratch("files");
    let run_dir = dir.join("run");
    std::fs::create_dir_all(&run_dir).unwrap();
    let mut body = build(&Case::base()).unwrap();
    body["runDir"] = run_dir.to_str().unwrap().into();
    body["sideFile"] = run_dir
        .join("protected")
        .join("attempt-secrets.json")
        .to_str()
        .unwrap()
        .into();
    let written = write_attempt_files(&run_dir, &body, &json!({"S": "secret"}), 2, "tok").unwrap();
    assert!(written["digest"].as_str().unwrap().starts_with("sha256:"));
    let verified =
        fgos_run_supervisor::envelope::read_verified(&run_dir.join("envelope.json")).unwrap();
    assert_eq!(verified["digest"], written["digest"]);
    let side: Value = serde_json::from_str(
        &std::fs::read_to_string(run_dir.join("protected/attempt-secrets.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        side,
        json!({"v": 1, "attemptId": "att-1", "env": {"S": "secret"}, "controlEpoch": 2, "controlToken": "tok"})
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(run_dir.join("protected/attempt-secrets.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(run_dir.join("protected"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
    }
    assert!(
        write_attempt_files(&run_dir, &body, &json!({}), 2, "tok").is_err(),
        "a second write finds the side file and the envelope"
    );
}

#[test]
fn the_intent_names_the_steps_and_a_pane_and_is_taken_back() {
    let dir = scratch("intent");
    let step_env = Map::new();
    let pane = json!({"slot": {"key": "att-1", "groupKey": "g1"}, "endpointEnv": {"E": "1"}});
    write_attempt_intent(&IntentInput {
        run_dir: &dir,
        attempt_id: "att-1",
        unit_run_id: "ur-1",
        terminal: true,
        cwd: "/w",
        host: &host(),
        step_env: &step_env,
        pane: Some(&pane),
        session: false,
    })
    .unwrap();
    let intent: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("attempt-intent.json")).unwrap())
            .unwrap();
    let ids: Vec<&str> = intent["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["stepId"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["settle-attempt", "finalize-home", "cleanup-trust"]);
    assert_eq!(intent["host"], "terminal");
    assert_eq!(intent["terminal"], pane);
    write_attempt_intent(&IntentInput {
        run_dir: &dir,
        attempt_id: "att-1",
        unit_run_id: "ur-1",
        terminal: false,
        cwd: "/w",
        host: &host(),
        step_env: &step_env,
        pane: None,
        session: true,
    })
    .unwrap();
    let intent: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("attempt-intent.json")).unwrap())
            .unwrap();
    assert_eq!(intent["steps"].as_array().unwrap().len(), 1);
    assert!(intent.get("terminal").is_none());
    remove_attempt_intent(&dir);
    assert!(!dir.join("attempt-intent.json").exists());
}

#[test]
fn attempt_files_exist_empty_before_the_gate_runs_and_the_tail_holds_back_half_a_character() {
    let dir = scratch("tail");
    let binds = prepare_attempt_files(&dir, "a1").unwrap();
    assert_eq!(binds.len(), 3);
    assert!(binds.iter().all(|f| f.metadata().unwrap().len() == 0));
    let paths = attempt_paths(&dir, "a1");
    let mut tail = capture_tail(&paths);
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut take = |tail: &mut CaptureTail| {
        tail.follow(&mut |stream, text| seen.push((stream.to_string(), text.to_string())))
    };
    std::fs::write(
        &paths.stdout,
        [b"ab".as_slice(), &"é".as_bytes()[..1]].concat(),
    )
    .unwrap();
    take(&mut tail);
    std::fs::write(&paths.stdout, [b"ab".as_slice(), "é!".as_bytes()].concat()).unwrap();
    std::fs::write(&paths.stderr, "err").unwrap();
    take(&mut tail);
    assert_eq!(
        seen,
        vec![
            ("stdout".into(), "ab".into()),
            ("stdout".into(), "é!".into()),
            ("stderr".into(), "err".into())
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_second_attempt_lock_is_refused_by_name_and_a_mutating_attempt_also_takes_the_cwd_lease() {
    let dir = scratch("locks");
    let fgos_dir = dir.join(".fgos");
    let cwd = dir.join("work");
    std::fs::create_dir_all(&cwd).unwrap();
    let assignment = dir.join("assignment");
    let lock = |attempt: &str, mutating: bool| {
        acquire_attempt_locks(AttemptLockRequest {
            fgos_dir: &fgos_dir,
            assignment_dir: &assignment,
            attempt_str: attempt,
            cwd: &cwd,
            mutating,
            custody: None,
            executor_id: None,
            capability: None,
        })
    };
    let mut first = lock("01", true).unwrap();
    assert!(first.attempt.is_some() && first.cwd_lease.is_some());
    let refused = lock("01", false).unwrap_err();
    assert_eq!(refused.code, "attempt-in-flight");
    let second_cwd = lock("02", true).unwrap_err();
    assert_eq!(second_cwd.code, "dispatch-in-flight");
    let read_only = lock("03", false).unwrap();
    assert!(read_only.cwd_lease.is_none());
    drop(read_only);
    first.release();
    assert!(first.attempt.is_none() && first.cwd_lease.is_none());
    lock("01", true).expect("released locks can be taken again");
}

#[test]
fn a_seat_start_is_held_below_the_configured_floor_naming_value_and_floor_and_admitted_above_it() {
    let dir = scratch("capacity-hold");
    let fgos_dir = dir.join(".fgos");
    std::fs::create_dir_all(&fgos_dir).unwrap();
    let cwd = dir.join("work");
    std::fs::create_dir_all(&cwd).unwrap();
    let assignment = dir.join("assignment");
    let start = |attempt: &str| {
        acquire_attempt_locks(AttemptLockRequest {
            fgos_dir: &fgos_dir,
            assignment_dir: &assignment,
            attempt_str: attempt,
            cwd: &cwd,
            mutating: false,
            custody: None,
            executor_id: None,
            capability: None,
        })
    };
    // A nonzero floor the machine's measured free memory and disk are above: the same start goes through.
    std::fs::write(
        fgos_dir.join("config.yaml"),
        "# @fgos:v1\nsupervisor:\n  memoryFreeFloorMb: 1\n  diskFreeFloorGb: 1\n",
    )
    .unwrap();
    drop(start("01").expect("a start above a nonzero floor is admitted"));
    // No machine has this much free memory, so the floor is never met.
    std::fs::write(
        fgos_dir.join("config.yaml"),
        "# @fgos:v1\nsupervisor:\n  memoryFreeFloorMb: 999999999\n",
    )
    .unwrap();
    let refused = start("02").unwrap_err();
    assert_eq!(refused.code, "capacity-held");
    assert!(
        refused
            .message
            .contains("MiB available, floor 999999999 MiB"),
        "{}",
        refused.message
    );
    assert!(
        !assignment.join("runs/02").exists(),
        "a held start takes no lock"
    );
}

#[cfg(unix)]
#[test]
fn under_custody_the_callers_lease_is_lent_to_the_supervisor_which_survives_a_borrow_and_the_callers_drop(
) {
    use fgos_run_supervisor::controller::cwd_lock::acquire_dispatch_cwd_lock;
    let dir = scratch("custody");
    let fgos_dir = dir.join(".fgos");
    let (cwd, other) = (dir.join("work"), dir.join("other"));
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    let assignment = dir.join("assignment");
    let custody = acquire_dispatch_cwd_lock(&fgos_dir, &cwd).unwrap();
    let lock = |attempt: &str, custody| {
        acquire_attempt_locks(AttemptLockRequest {
            fgos_dir: &fgos_dir,
            assignment_dir: &assignment,
            attempt_str: attempt,
            cwd: &cwd,
            mutating: true,
            custody,
            executor_id: None,
            capability: None,
        })
    };
    let mut locks = lock("01", Some(&custody)).unwrap();
    assert!(locks.cwd_lease.is_none() && locks.cwd_lease_is_custody);
    assert_eq!(locks.cwd_lease_file().as_deref(), Some(custody.path()));
    // The caller's handle is lent: until the child it went to is recorded, it is no borrow source.
    let copy = locks
        .custody_copy
        .take()
        .expect("descriptor 4 is a copy of the caller's lease");
    assert!(fgos_holder_lock::validate(&custody).is_err());
    let mut supervisor = std::process::Command::new("sleep")
        .arg("30")
        .stdin(std::process::Stdio::from(copy))
        .spawn()
        .unwrap();
    custody.lent_to(
        fgos_process::facts::identity_of_child(fgos_process::ProcId(supervisor.id())).unwrap(),
    );
    // A verify under custody borrows the lease while the supervisor holds its copy, and the supervisor lives on.
    let io = fgos_holder_lock::BorrowIo {
        stdin: Vec::new(),
        stdout_limit: 1024,
        stderr_limit: 1024,
        deadline: std::time::Instant::now() + std::time::Duration::from_secs(20),
    };
    let spec = fgos_holder_lock::BorrowSpec {
        argv: vec!["sh".into(), "-c".into(), "exit 0".into()],
        ..Default::default()
    };
    let verified = fgos_holder_lock::run_borrowed_io(
        &custody,
        &spec,
        &io,
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(verified.outcome.exit, Some(0));
    assert!(
        supervisor.try_wait().unwrap().is_none(),
        "the supervisor survives the borrow"
    );
    locks.release();
    assert_eq!(
        acquire_dispatch_cwd_lock(&fgos_dir, &cwd).unwrap_err().code,
        "dispatch-in-flight",
        "the caller keeps its lease after the attempt lets go"
    );
    let elsewhere = acquire_dispatch_cwd_lock(&fgos_dir, &other).unwrap();
    assert_eq!(
        lock("02", Some(&elsewhere)).unwrap_err().code,
        "custody-required"
    );
    // The caller's handle drops while the supervisor lives: it only closes, no wait and no kill.
    let dropping = std::time::Instant::now();
    drop(custody);
    assert!(
        dropping.elapsed()
            < std::time::Duration::from_millis(fgos_holder_lock::DEFAULT_KILL_WAIT_MS / 4)
    );
    assert!(
        supervisor.try_wait().unwrap().is_none(),
        "the supervisor survives the drop"
    );
    assert_eq!(
        acquire_dispatch_cwd_lock(&fgos_dir, &cwd).unwrap_err().code,
        "dispatch-in-flight",
        "the supervisor's copy still holds the lease"
    );
    supervisor.kill().unwrap();
    supervisor.wait().unwrap();
    assert!(
        acquire_dispatch_cwd_lock(&fgos_dir, &cwd).is_ok(),
        "the lease ends with the last copy"
    );
}

#[cfg(unix)]
#[test]
fn a_supervisor_that_binds_is_seen_bound_one_that_exits_is_seen_exited_and_a_failed_start_removes_the_secrets(
) {
    use fgos_run_supervisor::controller::scope::FailureDomain;
    let dir = scratch("supervisor");
    let run_dir = dir.join("run");
    std::fs::create_dir_all(run_dir.join("protected")).unwrap();
    let script = dir.join("host.sh");
    fgos_process::test_support::install_script(&script, b"#!/bin/sh\nif [ \"$2\" = supervise ]; then :; fi\ncase \"$(cat \"$(dirname \"$4\")/mode\")\" in bind) : > \"$(dirname \"$4\")/supervisor-binding.json\"; sleep 1;; exit) exit 7;; esac\n");
    let side = run_dir.join("protected/attempt-secrets.json");
    std::fs::write(&side, "{}").unwrap();
    let envelope = json!({"runDir": run_dir.to_str().unwrap(), "hostBin": script.to_str().unwrap(), "sideFile": side.to_str().unwrap()});
    let step_env = Map::new();
    let pinned_domain = FailureDomain::Inherited {
        reason: "pinned-test".to_string(),
    };
    std::fs::write(run_dir.join("mode"), "bind").unwrap();
    let mut started =
        start_supervisor_in(&envelope, &[], &step_env, &Map::new(), &pinned_domain, None).unwrap();
    assert!(started.hands_over_locks);
    assert_eq!(
        wait_for_binding(&run_dir, &mut started.child, 5000),
        Binding::Bound
    );
    let _ = started.child.wait();
    std::fs::remove_file(run_dir.join("supervisor-binding.json")).unwrap();
    std::fs::write(run_dir.join("mode"), "exit").unwrap();
    let mut gone =
        start_supervisor_in(&envelope, &[], &step_env, &Map::new(), &pinned_domain, None).unwrap();
    assert_eq!(
        wait_for_binding(&run_dir, &mut gone.child, 5000),
        Binding::Exited {
            exit: Some(7),
            signal: None
        }
    );
    let missing = json!({"runDir": run_dir.to_str().unwrap(), "hostBin": dir.join("nope").to_str().unwrap(), "sideFile": side.to_str().unwrap()});
    assert!(
        start_supervisor_in(&missing, &[], &step_env, &Map::new(), &pinned_domain, None).is_err()
    );
    assert!(!side.exists(), "secrets with no reader do not stay on disk");
}

#[cfg(unix)]
#[test]
fn a_result_that_never_comes_is_judged_by_the_adopt_door_and_read_once_more() {
    let dir = scratch("await");
    use fgos_process::mapped::{spawn_mapped, MappedLead, MappedSpawn, MappedStdio};
    let request = MappedSpawn {
        argv: vec![
            std::env::current_exe().unwrap().into_os_string(),
            "--list".into(),
        ],
        env: Vec::new(),
        clear_env: false,
        cwd: None,
        lead: MappedLead::Caller,
        stdio: [
            MappedStdio::Inherit,
            MappedStdio::Null,
            MappedStdio::Inherit,
        ],
    };
    let mut child = spawn_mapped(&request, &[]).unwrap();
    child.wait().unwrap();
    let judged = std::cell::Cell::new(0);
    let mut chunks = |_: &str, _: &str| {};
    let none = await_settled_result(&dir, "a1", &mut child, 0, &mut chunks, &|_| None, &|_| {
        judged.set(judged.get() + 1);
        Ok("closed".into())
    });
    assert!(none.is_none());
    assert_eq!(judged.get(), 1);
    let found = await_settled_result(
        &dir,
        "a1",
        &mut child,
        0,
        &mut chunks,
        &|_| Some(json!({"outcome": "ok"})),
        &|_| unreachable!(),
    );
    assert_eq!(found, Some(json!({"outcome": "ok"})));
}

#[test]
fn launch_path_builds_scoped_and_plain_commands_and_binding_carries_failure_domain() {
    #[cfg_attr(not(unix), allow(unused_imports))]
    use fgos_run_supervisor::controller::scope::FailureDomain;

    let dir = scratch("scope-launch");
    let run_dir = dir.join("run");
    std::fs::create_dir_all(&run_dir).unwrap();
    let envelope = json!({
        "attemptId": "att-scope-1",
        "runDir": run_dir.to_str().unwrap(),
        "digest": "sha256-abc",
        "hostBin": "/bin/fgos",
        "cwd": "/w",
    });

    // 1. Wiring: a scope domain launches the absolute systemd-run it carries, wrapping the supervisor argv,
    // with the probed runtime directory in the child environment. The argv shapes are owned by scope.rs.
    #[cfg(unix)]
    {
        let fake = dir.join("systemd-run");
        fgos_process::test_support::install_script(&fake, b"#!/bin/sh\n{ echo \"$0\"; for a in \"$@\"; do echo \"$a\"; done; echo \"XDG=$XDG_RUNTIME_DIR\"; echo \"PATH=$PATH\"; } > argv.txt\n");
        let scope_domain = FailureDomain::SystemdScope {
            unit: "fgos-run-att-scope-1".into(),
            systemd_run_dir: dir.clone(),
            runtime_dir: "/probed/runtime".into(),
        };
        let mut started = start_supervisor_in(
            &envelope,
            &[],
            &Map::new(),
            &Map::new(),
            &scope_domain,
            None,
        )
        .unwrap();
        let _ = started.child.wait();
        let recorded = std::fs::read_to_string(run_dir.join("argv.txt")).unwrap();
        let lines: Vec<&str> = recorded.lines().collect();
        let env_path = run_dir.join("envelope.json").to_string_lossy().to_string();
        assert_eq!(lines[0], fake.to_str().unwrap());
        let supervisor_argv = [
            "/bin/fgos",
            "internal",
            "supervise",
            "--envelope",
            env_path.as_str(),
            "--protocol",
            "1",
        ];
        assert_eq!(
            &lines[lines.len() - 2 - supervisor_argv.len()..lines.len() - 2],
            supervisor_argv
        );
        assert_eq!(lines[lines.len() - 2], "XDG=/probed/runtime");
        assert!(lines[lines.len() - 1].starts_with(&format!("PATH={}:", dir.display())));
    }

    // 4. Real binding write carries failureDomain (exercise write_supervisor_binding)
    let me = fgos_process::facts::self_identity().unwrap();
    let gate = me.clone();
    let declared = json!({ "domainKind": "linux-gate", "domainId": "dom-1" });
    let fd_val = json!({ "kind": "systemd-scope", "unit": "fgos-run-att-scope-1" });
    fgos_run_supervisor::supervise::write_supervisor_binding(
        &run_dir, &envelope, &me, &gate, &declared, &fd_val, true,
    )
    .unwrap();
    let binding_file = run_dir.join("supervisor-binding.json");
    assert!(binding_file.exists());
    let binding_content: Value =
        serde_json::from_str(&std::fs::read_to_string(&binding_file).unwrap()).unwrap();
    assert_eq!(binding_content["failureDomain"], fd_val);

    // 5. Unrecorded fallback for unparsable/missing failure domain
    use fgos_run_supervisor::supervise::resolve_failure_domain;
    assert_eq!(
        resolve_failure_domain(None),
        json!({ "kind": "inherited", "reason": "unrecorded" })
    );
    assert_eq!(
        resolve_failure_domain(Some("not-json")),
        json!({ "kind": "inherited", "reason": "unrecorded" })
    );
    assert_eq!(
        resolve_failure_domain(Some("{\"kind\":\"inherited\",\"reason\":\"not-linux\"}")),
        json!({ "kind": "inherited", "reason": "not-linux" })
    );
    assert_eq!(
        resolve_failure_domain(Some("{\"kind\":\"systemd-scope\",\"unit\":\"u\"}")),
        json!({ "kind": "systemd-scope", "unit": "u" })
    );
    assert_eq!(
        resolve_failure_domain(Some("{\"kind\":\"bogus\"}")),
        json!({ "kind": "inherited", "reason": "unrecorded" })
    );
}

#[cfg(unix)]
#[test]
fn another_linked_worktree_counts_for_the_trim_floor_and_not_for_a_start() {
    let dir = std::fs::canonicalize(scratch("start-dirs")).unwrap();
    let main = dir.join("proj");
    let elsewhere = dir.join("elsewhere");
    std::fs::create_dir_all(&main).unwrap();
    let git = |args: &[&str]| {
        let done = std::process::Command::new("git")
            .current_dir(&main)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(done.status.success(), "{args:?}: {done:?}");
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    git(&["worktree", "add", "-q", elsewhere.to_str().unwrap()]);

    let start = start_write_dirs(&main);
    assert!(start.contains(&main));
    assert!(start.contains(&dir.join("proj-worktrees/targets")));
    assert!(!start.contains(&elsewhere));
    assert!(disk_protected_dirs(&main).contains(&elsewhere));
}

//! A head session launched through the host's attempt driver: engine `launch_session_attempt` over
//! [`super::super::session_attempt::HostSessionDriver`], the assignment runner's machine, a fake pane route (no herdr
//! is started) and a stub supervisor that binds and records what it was given (no agent seat starts). The seat is
//! confined (bwrap, from the machine's backend registry), as every head is.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use fgos_run_supervisor::controller::launch::AttemptHost;
use serde_json::{json, Value};

use super::super::session_attempt::{launch_session, SessionRequest};
use super::run_unit::{hermetic, runner, stub_bin};
use super::terminal::{FakeRoute, Seen};
use super::{repo as bare_repo, Scratch};

/// The scratch repository as a real project on whatever disk the temp directory sits on, which may be smaller than
/// the shipped free-disk floor: its project config sets both capacity floors to 0.
fn repo(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let (main, tree) = bare_repo(scratch);
    std::fs::create_dir_all(main.join(".fgos")).unwrap();
    std::fs::write(
        main.join(".fgos/config.yaml"),
        "# @fgos:v1\ncleanup:\n  diskFreeFloorGb: 0\nsupervisor:\n  memoryFreeFloorMb: 0\n",
    )
    .unwrap();
    (main, tree)
}

#[test]
fn a_head_session_is_launched_confined_in_its_pane_and_handed_to_a_supervisor_that_binds_it() {
    hermetic(
        module_path!(),
        "a_head_session_is_launched_confined_in_its_pane_and_handed_to_a_supervisor_that_binds_it",
        true,
        session_launch,
    );
}

#[test]
fn a_launch_with_workdir_opens_its_attempt_with_cwd_and_sandbox_root_in_the_worktree_and_fgos_in_the_project_root(
) {
    hermetic(
        module_path!(),
        "a_launch_with_workdir_opens_its_attempt_with_cwd_and_sandbox_root_in_the_worktree_and_fgos_in_the_project_root",
        true,
        session_launch_workdir,
    );
}

#[test]
fn a_workdir_that_is_not_a_linked_worktree_is_refused_by_name() {
    hermetic(
        module_path!(),
        "a_workdir_that_is_not_a_linked_worktree_is_refused_by_name",
        false,
        session_refuse_unlinked_workdir,
    );
}

#[test]
fn a_seeded_launch_for_an_executor_without_resume_args_is_refused_by_name_and_a_seed_of_the_wrong_shape_is_refused_at_parse(
) {
    hermetic(
        module_path!(),
        "a_seeded_launch_for_an_executor_without_resume_args_is_refused_by_name_and_a_seed_of_the_wrong_shape_is_refused_at_parse",
        false,
        session_seed_refusals,
    );
}

#[test]
fn a_bad_seed_is_refused_seed_failed_so_the_caller_starts_fresh_in_the_same_call() {
    hermetic(
        module_path!(),
        "a_bad_seed_is_refused_seed_failed_so_the_caller_starts_fresh_in_the_same_call",
        false,
        session_seed_failed,
    );
}

#[test]
fn a_seeded_launch_appends_the_resume_args_as_one_argv_element_and_copies_the_kept_transcript_into_the_new_home(
) {
    hermetic(
        module_path!(),
        "a_seeded_launch_appends_the_resume_args_as_one_argv_element_and_copies_the_kept_transcript_into_the_new_home",
        true,
        session_seeded_launch,
    );
}

fn session_seeded_launch() {
    let scratch = Scratch::new("session-seeded");
    let (main, _) = repo(&scratch);
    let (bin, _) = stub_bin(&scratch);
    let host_bin = binding_supervisor(&scratch);
    let kept = main.join(".fgos/assignments/head-old/runs/01/protected/session");
    std::fs::create_dir_all(kept.join("proj")).unwrap();
    std::fs::write(kept.join("proj/s.jsonl"), "kept turn\n").unwrap();
    let mut config = runner(&bin);
    let invocation = &mut config["executors"]["stub"]["invocations"][0];
    invocation["credentialStore"] = json!({
        "use": "stub", "homeEnv": "STUB_HOME", "sessionDir": "projects",
        "resumeArgs": ["--resume", "{sessionId}"],
    });
    // A session id with a space-free token is one argv element; the substitution never splits it.
    let request = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": config,
        "key": "head-planner-seeded-1",
        "role": "head:planner-p",
        "grant": { "writes": [] },
        "opening": "wake",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "planner", "FGOS_HEAD_NAME": "p", "FGOS_HEAD_GEN": "2" },
        "projectRoot": main,
        "seedSession": { "from": kept, "sessionId": "sess-1_a" },
    }))
    .unwrap();
    let placed = launch_session(
        &request,
        AttemptHost {
            host_bin: host_bin.to_string_lossy().into(),
            payload_root: env!("CARGO_MANIFEST_DIR").replace("/apps/fgos", ""),
        },
        Some(Arc::new(FakeRoute(Arc::new(Mutex::new(Seen::default()))))),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));

    let envelope = read(&main.join(".fgos/assignments/head-planner-seeded-1/seen-envelope.json"));
    let args: Vec<&str> = envelope["launch"]["args"]
        .as_array()
        .unwrap_or_else(|| panic!("{envelope}"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let at = args
        .windows(2)
        .position(|pair| pair == ["--resume", "sess-1_a"])
        .unwrap_or_else(|| panic!("resume args missing from {args:?}"));
    assert_eq!(args.len(), at + 2, "the resume args come last: {args:?}");

    // The kept transcript is in the new home's session folder before the CLI starts.
    let finalization = std::fs::read_dir(placed.run_dir.join("protected/confinement-finalization"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let descriptor = read(&finalization);
    let home = descriptor["resources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|res| res["resourceId"] == "private-home")
        .unwrap_or_else(|| panic!("{descriptor}"));
    let root = home["pathRef"].as_str().or(home["path"].as_str()).unwrap();
    let copied = std::path::Path::new(root)
        .join(home["sessionDir"].as_str().unwrap())
        .join("proj/s.jsonl");
    assert_eq!(std::fs::read_to_string(copied).unwrap(), "kept turn\n");
}

fn session_seed_refusals() {
    let scratch = Scratch::new("session-seed");
    let (main, _) = repo(&scratch);
    let (bin, _) = stub_bin(&scratch);
    let host = AttemptHost {
        host_bin: "/bin/true".into(),
        payload_root: env!("CARGO_MANIFEST_DIR").replace("/apps/fgos", ""),
    };
    let request = |seed: Value| {
        SessionRequest::from_json(&json!({
            "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
            "runnerConfig": runner(&bin),
            "key": "head-planner-seed-1",
            "role": "head:planner-p",
            "grant": { "writes": [] },
            "opening": "wake",
            "ceilingMs": 3_600_000,
            "env": { "FGOS_HEAD_PERSONA": "planner", "FGOS_HEAD_NAME": "p", "FGOS_HEAD_GEN": "1" },
            "projectRoot": main,
            "seedSession": seed,
        }))
    };
    let kept = main.join(".fgos/assignments/head-old/runs/01/protected/session");
    // A seed's own shape is refused at parse: a missing field, or a value of the wrong type.
    assert!(request(json!({ "sessionId": "sess-1" })).is_err());
    assert!(request(json!({ "from": kept })).is_err());
    assert!(request(json!({ "from": 7, "sessionId": "sess-1" })).is_err());
    assert!(request(json!({ "from": kept, "sessionId": 7 })).is_err());
    // Whether the folder is a kept transcript and the id a CLI session id is the launch's refusal
    // (`seed-failed`), so the parse takes any string and never decides it (see `session_seed_failed`).
    let seeded = request(json!({ "from": kept, "sessionId": "sess-1" })).unwrap();
    assert_eq!(seeded.seed_session.as_ref().unwrap().session_id, "sess-1");
    let err = launch_session(&seeded, host, None).unwrap_err();
    assert_eq!(err.code, "resume-unsupported", "{err:?}");
}

/// A seed the launch refuses is refused `seed-failed` before anything is opened, so a woken head that cannot
/// resume starts fresh in the same `session start` call (head-start's fallback) instead of failing the start.
fn session_seed_failed() {
    let scratch = Scratch::new("session-seed-failed");
    let (main, _) = repo(&scratch);
    let (bin, _) = stub_bin(&scratch);
    let host = AttemptHost {
        host_bin: "/bin/true".into(),
        payload_root: env!("CARGO_MANIFEST_DIR").replace("/apps/fgos", ""),
    };
    let request = |seed: Value| {
        SessionRequest::from_json(&json!({
            "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
            "runnerConfig": runner(&bin),
            "key": "head-planner-seed-failed-1",
            "role": "head:planner-p",
            "grant": { "writes": [] },
            "opening": "wake",
            "ceilingMs": 3_600_000,
            "env": { "FGOS_HEAD_PERSONA": "planner", "FGOS_HEAD_NAME": "p", "FGOS_HEAD_GEN": "1" },
            "projectRoot": main,
            "seedSession": seed,
        }))
        .unwrap()
    };
    let run = main.join(".fgos/assignments/head-old/runs/01");
    let kept = run.join("protected/session");
    // A folder that is not the old run's kept transcript: relative, outside the project, a sibling folder, parent steps.
    for from in [
        PathBuf::from("relative"),
        main.join("kept"),
        scratch.0.join("kept"),
        run.join("protected/session/../../../../../x"),
        run.join("worker-output"),
    ] {
        let err = launch_session(
            &request(json!({ "from": from, "sessionId": "sess-1" })),
            host.clone(),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, "seed-failed", "{from:?}: {err:?}");
        assert!(
            err.message.contains("kept session folder"),
            "{from:?}: {err:?}"
        );
    }
    // An id that could be read as a CLI flag, or that is empty, spaced, a path or too long, is refused too.
    std::fs::create_dir_all(kept.join("proj")).unwrap();
    for bad in ["", "--help", "-x", "a b", "a/b", "a=b", &"a".repeat(129)] {
        let err = launch_session(
            &request(json!({ "from": kept, "sessionId": bad })),
            host.clone(),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, "seed-failed", "{bad}: {err:?}");
    }
    // Nothing was opened: the refusal comes before the attempt directory is made, so the key is still unused.
    assert!(!main
        .join(".fgos/assignments/head-planner-seed-failed-1")
        .exists());
}

/// The stub supervisor: binds the attempt, keeps the envelope and the herdr endpoint it was started with, and ends.
fn binding_supervisor(scratch: &Scratch) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let host = scratch.0.join("bin").join("session-host.sh");
    std::fs::write(
        &host,
        "#!/bin/sh\nrun=$(dirname \"$4\")\ncp \"$4\" \"$run/../../seen-envelope.json\"\nprintf '%s' \"$FGOS_HERDR_BIN\" > \"$run/../../seen-herdr-bin\"\n: > \"$run/supervisor-binding.json\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&host, std::fs::Permissions::from_mode(0o755)).unwrap();
    host
}

fn read(file: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

fn session_launch() {
    let scratch = Scratch::new("session");
    let (main, _) = repo(&scratch);
    let (bin, _) = stub_bin(&scratch);
    let host_bin = binding_supervisor(&scratch);
    let request = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-planner-p-1",
        "role": "head:planner-p",
        "grant": { "writes": [] },
        "opening": "read the portfolio",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "planner", "FGOS_HEAD_NAME": "p", "FGOS_HEAD_GEN": "1" },
        "projectRoot": main,
        "display": { "id": "p", "title": "planner" },
    }))
    .unwrap();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let placed = launch_session(
        &request,
        AttemptHost {
            host_bin: host_bin.to_string_lossy().into(),
            payload_root: env!("CARGO_MANIFEST_DIR").replace("/apps/fgos", ""),
        },
        Some(Arc::new(FakeRoute(seen.clone()))),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));

    assert_eq!(placed.host, "terminal");
    assert_eq!(placed.key, placed.attempt_id);
    let assignment = main.join(".fgos/assignments/head-planner-p-1");
    assert_eq!(placed.run_dir, assignment.join("runs/01"));

    // The supervisor got the attempt's envelope: a session of the role its grant names, with its request socket and
    // the head its environment names, bounded by its ceiling, confined, and with no settle step.
    let envelope = read(&assignment.join("seen-envelope.json"));
    assert_eq!(envelope["attemptId"], placed.attempt_id.as_str());
    assert_eq!(envelope["session"]["role"], "head:planner-p");
    assert_eq!(envelope["session"]["persona"], "planner");
    assert!(envelope["session"]["requestSocketPath"].is_string());
    assert!(
        envelope["containment"]["bwrapPrefix"].is_array(),
        "{envelope}"
    );
    let steps: Vec<&str> = envelope["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["stepId"].as_str())
        .collect();
    assert!(!steps.contains(&"settle-attempt"), "{steps:?}");
    // The supervisor is started with the endpoint of the pane (its environment is otherwise only the step's).
    assert!(!std::fs::read_to_string(assignment.join("seen-herdr-bin"))
        .unwrap()
        .is_empty());
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.allocated.len(), 1);
        assert_eq!(seen.allocated[0].1.key, placed.attempt_id);
        assert!(seen.released.is_empty(), "a bound session keeps its pane");
    }
    // Handed over and bound: this controller holds the attempt no more.
    let intent = read(&placed.run_dir.join("attempt-intent.json"));
    assert_eq!(intent["attemptId"], placed.attempt_id.as_str());
    let lock = fgos_run_supervisor::controller::launch::acquire_attempt_locks(
        fgos_run_supervisor::controller::launch::AttemptLockRequest {
            fgos_dir: &main.join(".fgos"),
            assignment_dir: &assignment,
            attempt_str: "01",
            cwd: &main,
            mutating: false,
            custody: None,
            executor_id: Some("stub"),
            capability: Some("execute"),
        },
    );
    assert!(lock.is_ok(), "the attempt lock is free: {lock:?}");
}

fn session_launch_workdir() {
    let scratch = Scratch::new("session-workdir");
    let (main, tree) = repo(&scratch);
    let (bin, _) = stub_bin(&scratch);
    let host_bin = binding_supervisor(&scratch);
    // Write grant target directory in worktree
    std::fs::create_dir_all(tree.join("plans/discussions/test")).unwrap();

    let request = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-shaper-s-1",
        "role": "head:shaper-s",
        "grant": { "writes": ["plans/discussions/test"] },
        "opening": "read the discussion",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "shaper", "FGOS_HEAD_NAME": "s", "FGOS_HEAD_GEN": "1" },
        "projectRoot": main,
        "workdir": tree,
        "display": { "id": "s", "title": "shaper" },
    }))
    .unwrap();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let placed = launch_session(
        &request,
        AttemptHost {
            host_bin: host_bin.to_string_lossy().into(),
            payload_root: env!("CARGO_MANIFEST_DIR").replace("/apps/fgos", ""),
        },
        Some(Arc::new(FakeRoute(seen.clone()))),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));

    assert_eq!(placed.host, "terminal");
    assert_eq!(placed.key, placed.attempt_id);

    // .fgos remains in the project root
    let assignment = main.join(".fgos/assignments/head-shaper-s-1");
    assert_eq!(placed.run_dir, assignment.join("runs/01"));
    assert!(main.join(".fgos").exists());
    assert!(!tree.join(".fgos").exists());

    // Cwd of the allocated pane is in the worktree
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.allocated.len(), 1);
        assert_eq!(
            seen.allocated[0].1.cwd.as_deref(),
            Some(tree.to_str().unwrap())
        );
    }

    // Envelope shows attempt cwd in worktree and sandbox root/bindings in worktree
    let envelope = read(&assignment.join("seen-envelope.json"));
    assert_eq!(envelope["attemptId"], placed.attempt_id.as_str());
    assert_eq!(envelope["session"]["role"], "head:shaper-s");
    assert_eq!(envelope["session"]["persona"], "shaper");
    let bwrap_prefix = envelope["containment"]["bwrapPrefix"].as_array().unwrap();
    let binds_tree = bwrap_prefix.iter().any(|v| {
        v.as_str()
            .is_some_and(|s| s.contains(tree.to_str().unwrap()))
    });
    assert!(
        binds_tree,
        "bwrap prefix must bind paths in the worktree: {bwrap_prefix:?}"
    );
}

fn session_refuse_unlinked_workdir() {
    let scratch = Scratch::new("session-refuse");
    let (main, tree) = repo(&scratch);
    let (bin, _) = stub_bin(&scratch);
    let host = AttemptHost {
        host_bin: "/bin/true".into(),
        payload_root: env!("CARGO_MANIFEST_DIR").replace("/apps/fgos", ""),
    };

    // 1. Project root itself is refused as workdir
    let request_main = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-shaper-refuse-1",
        "role": "head:shaper-s",
        "grant": { "writes": [] },
        "opening": "test",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "shaper" },
        "projectRoot": main,
        "workdir": main,
    }))
    .unwrap();
    let err = launch_session(&request_main, host.clone(), None).unwrap_err();
    assert_eq!(err.code, "workdir-not-linked");
    assert_eq!(
        err.extra.get("workdir").and_then(Value::as_str),
        Some(main.to_str().unwrap())
    );

    // 2. Directory outside any git repo is refused
    let not_repo = scratch.0.join("not-repo");
    std::fs::create_dir_all(&not_repo).unwrap();
    let request_not_repo = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-shaper-refuse-2",
        "role": "head:shaper-s",
        "grant": { "writes": [] },
        "opening": "test",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "shaper" },
        "projectRoot": main,
        "workdir": not_repo,
    }))
    .unwrap();
    let err = launch_session(&request_not_repo, host.clone(), None).unwrap_err();
    assert_eq!(err.code, "workdir-not-linked");
    assert_eq!(
        err.extra.get("workdir").and_then(Value::as_str),
        Some(not_repo.to_str().unwrap())
    );

    // 3. Worktree of another repository is refused
    let other_scratch = Scratch::new("other-repo");
    let (_, other_tree) = repo(&other_scratch);
    let request_other_tree = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-shaper-refuse-3",
        "role": "head:shaper-s",
        "grant": { "writes": [] },
        "opening": "test",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "shaper" },
        "projectRoot": main,
        "workdir": other_tree,
    }))
    .unwrap();
    let err = launch_session(&request_other_tree, host, None).unwrap_err();
    assert_eq!(err.code, "workdir-not-linked");
    assert_eq!(
        err.extra.get("workdir").and_then(Value::as_str),
        Some(other_tree.to_str().unwrap())
    );

    // 4. Valid linked worktree parses successfully
    let request_valid = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-shaper-valid",
        "role": "head:shaper-s",
        "grant": { "writes": [] },
        "opening": "test",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "shaper" },
        "projectRoot": main,
        "workdir": tree,
    }))
    .unwrap();
    assert_eq!(request_valid.workdir.as_deref(), Some(tree.as_path()));
    assert_eq!(request_valid.working_checkout(), tree.as_path());

    // 5. Relative workdir is refused at parse time
    let relative_err = SessionRequest::from_json(&json!({
        "binding": { "executor": "stub", "invocation": "stub-cli", "model": "stub-model", "tier": "standard" },
        "runnerConfig": runner(&bin),
        "key": "head-shaper-rel",
        "role": "head:shaper-s",
        "grant": { "writes": [] },
        "opening": "test",
        "ceilingMs": 3_600_000,
        "env": { "FGOS_HEAD_PERSONA": "shaper" },
        "projectRoot": main,
        "workdir": "relative/tree",
    }))
    .unwrap_err();
    assert_eq!(relative_err, "workdir must be an absolute path");
}

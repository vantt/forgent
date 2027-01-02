//! The machine's lane pool: a top-level worker seat takes one lane before its agent starts and frees it with its
//! supervisor; a session, an envelope without `lanes` and an unarmed pool take none.
#![cfg(target_os = "linux")]

use crate::support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::support::supervisor::*;
use crate::support::*;
use fgos_holder_lock::{acquire, Acquire, Handle, Mode, Resource, Wait};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts;
use fgos_process::ProcId;
use fgos_run_supervisor::lanes::{
    self, Lane, RefusedBy, SeatError, SeatRequest, TakeError, Waiter,
};
use fgos_run_supervisor::machine_capacity::{seats_held, write_level, LevelRecord};
use serde_json::{json, Value};

/// A state root of its own; the supervisor and this test both resolve the lane directory under it.
fn state_root(name: &str) -> PathBuf {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-lanes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn lock_root(root: &Path) -> PathBuf {
    root.join("locks")
}

fn env_of_root(root: &Path) -> Vec<(String, String)> {
    vec![(
        "FGOS_STATE_ROOT".into(),
        root.to_string_lossy().into_owned(),
    )]
}

/// Hold seat `k` of the worker pool the way a seat of the pool is held.
fn hold(root: &Path, k: u64) -> Handle {
    let dir = lock_root(root).join(lanes::WORKER_POOL);
    std::fs::create_dir_all(&dir).unwrap();
    match acquire(
        &Resource::new(lanes::WORKER_POOL, dir.join(format!("{k}.lock"))),
        Mode::Ex,
        Wait::Try,
        0,
    ) {
        Acquire::Acquired(handle) => handle,
        other => panic!("seat {k} not taken: {other:?}"),
    }
}

fn with_lanes(ceiling: Value, wait_ms: u64) -> impl FnOnce(&mut Value) {
    move |envelope| envelope["lanes"] = json!({"ceiling": ceiling, "waitMs": wait_ms})
}

#[test]
fn a_full_pool_ends_a_top_level_attempt_not_started_after_it_waited() {
    let root = state_root("full");
    let (_a, _b) = (hold(&root, 0), hold(&root, 1));
    let mut run = SupRun::new_with("lane-full", &RunOpts::agent(500), with_lanes(json!(2), 400));
    let started = Instant::now();
    let child = run.start_with_env(&env_of_root(&root));
    let (code, line) = finish(child, Duration::from_secs(30));
    assert_eq!(code, 0, "{line} {}", run.log());
    assert!(
        started.elapsed() >= Duration::from_millis(400),
        "it waited the whole wait"
    );
    assert_eq!(line["outcome"], "abandoned-not-started", "{line}");
    let refusal = run.json("start-refused.json").expect("start-refused.json");
    assert_eq!(refusal["code"], "lane-pool-full");
    assert_eq!(refusal["why"], "2 seats are held on this machine");
    assert!(
        !run.path("agent-binding.json").exists(),
        "no agent was started"
    );
}

#[test]
fn a_seat_freed_during_the_wait_lets_the_attempt_start_and_hold_it_until_it_ends() {
    let Some(_driver) = bwrap_driver("lane-freed") else {
        return;
    };
    let root = state_root("freed");
    let seat = hold(&root, 0);
    let mut run = SupRun::new_with(
        "lane-freed",
        &RunOpts::agent(1_500),
        with_lanes(json!(1), 20_000),
    );
    let child = run.start_with_env(&env_of_root(&root));
    std::thread::sleep(Duration::from_millis(400));
    assert!(
        !run.path("agent-binding.json").exists(),
        "still waiting for a lane"
    );
    drop(seat);
    wait_until(Duration::from_secs(30), "the agent to start", || {
        run.path("agent-binding.json").exists()
    });
    assert_eq!(
        lanes::snapshot(&lock_root(&root), 1).live,
        1,
        "the attempt holds the freed seat"
    );
    let (code, line) = finish(child, Duration::from_secs(60));
    assert_eq!(code, 0, "{line} {}", run.log());
    assert_ne!(line["outcome"], "abandoned-not-started", "{line}");
    assert_eq!(
        lanes::snapshot(&lock_root(&root), 1).live,
        0,
        "the lane went with the supervisor"
    );
}

#[test]
fn an_envelope_without_lanes_starts_with_every_seat_held() {
    let Some(_driver) = bwrap_driver("lane-none") else {
        return;
    };
    let root = state_root("none");
    let _seats = [hold(&root, 0), hold(&root, 1)];
    let mut run = SupRun::new("lane-none", &RunOpts::agent(300));
    let child = run.start_with_env(&env_of_root(&root));
    let (code, line) = finish(child, Duration::from_secs(60));
    assert_eq!(code, 0, "{line} {}", run.log());
    assert_ne!(line["outcome"], "abandoned-not-started", "{line}");
    assert!(!run.path("start-refused.json").exists());
}

#[test]
fn of_the_sessions_only_a_lead_or_a_planner_takes_a_seat_and_it_never_waits() {
    let other = json!({"session": {"role": "head:shaper-probe", "persona": "shaper"}, "lanes": {"ceiling": 1, "waitMs": 0}});
    assert_eq!(lanes::config_of(&other), None);
    let lead = json!({
        "session": {"role": "head:lead-probe", "persona": "lead"},
        "lanes": {"ceiling": 1, "waitMs": 900, "project": "p1", "kind": "lead", "replaces": true},
    });
    assert_eq!(
        lanes::config_of(&lead),
        Some(lanes::LaneConfig {
            ceiling: Some(1),
            wait_ms: 0,
            project: "p1".into(),
            kind: "lead".into(),
            replaces: true,
        })
    );
    let top = json!({"lanes": {"ceiling": 1, "waitMs": 250}});
    assert_eq!(
        lanes::config_of(&top),
        Some(lanes::LaneConfig {
            ceiling: Some(1),
            wait_ms: 250,
            kind: lanes::WORKER_KIND.into(),
            ..Default::default()
        })
    );
    assert_eq!(lanes::config_of(&json!({})), None);
}

#[test]
fn a_supervisor_killed_with_sigkill_frees_its_lane() {
    let Some(_driver) = bwrap_driver("lane-kill") else {
        return;
    };
    let root = state_root("kill");
    let mut run = SupRun::new_with("lane-kill", &RunOpts::agent(3_000), with_lanes(json!(1), 0));
    let supervisor = run.start_with_env(&env_of_root(&root));
    let tuple = facts::identity_of(ProcId(supervisor.id())).expect("supervisor identity");
    wait_until(Duration::from_secs(30), "the agent binding", || {
        run.path("agent-binding.json").exists()
    });
    assert_eq!(lanes::snapshot(&lock_root(&root), 1).live, 1);
    signal_by_identity(&tuple, Signal::Kill);
    let mut supervisor = supervisor;
    let _ = supervisor.wait();
    assert_eq!(
        lanes::snapshot(&lock_root(&root), 1).live,
        0,
        "neither the gate nor the agent inherited the lane"
    );
    wait_until(
        Duration::from_secs(30),
        "the gate to end the attempt",
        || run.path("gate-exit.json").exists(),
    );
}

#[test]
fn lowering_the_ceiling_keeps_the_live_seats_above_it_counted() {
    let root = state_root("lowered");
    let lock_root = lock_root(&root);
    let taken: Vec<Lane> = (0..3)
        .map(|_| lanes::take(&lock_root, lanes::WORKER_POOL, Some(3), 0).unwrap())
        .collect();
    assert_eq!(
        lanes::take(&lock_root, lanes::WORKER_POOL, Some(3), 0).unwrap_err(),
        TakeError::PoolFull(lanes::LanePoolFull { ceiling: 3 })
    );
    let lowered = lanes::snapshot(&lock_root, 1);
    assert_eq!((lowered.ceiling, lowered.live, lowered.free), (1, 3, 0));
    assert_eq!(
        lowered.seats.iter().map(|s| s.k).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    let raised = lanes::snapshot(&lock_root, 5);
    assert_eq!((raised.live, raised.free), (3, 2));
    drop(taken);
    assert_eq!(lanes::snapshot(&lock_root, 3).live, 0);
}

#[test]
fn a_null_ceiling_takes_no_lock_and_touches_no_file() {
    let root = state_root("null");
    let lane = lanes::take(&lock_root(&root), lanes::WORKER_POOL, None, 5_000).unwrap();
    assert!(matches!(lane, Lane::None));
    assert!(!lock_root(&root).join("lane").exists());
    let envelope = json!({"lanes": {"ceiling": null, "waitMs": 5000}});
    assert!(matches!(
        lanes::take_for(&lock_root(&root), &root, &envelope).unwrap(),
        Lane::None
    ));
    assert!(!lock_root(&root).join("lane").exists());
}

#[test]
fn an_adopted_worker_always_holds_a_lane_and_one_over_a_full_pool_reports_lane_pool_over() {
    let root = state_root("adopt");
    let lock_root = lock_root(&root);
    let envelope = json!({"lanes": {"ceiling": 1, "waitMs": 0}});
    let (lane, note) = lanes::adopt(&lock_root, &root, Some(&envelope));
    assert!(matches!(lane, Lane::Held { k: 0, .. }));
    assert_eq!(note, None);
    assert_eq!(
        lanes::snapshot(&lock_root, 1).live,
        1,
        "the adopted worker is counted"
    );
    let (over, note) = lanes::adopt(&lock_root, &root, Some(&envelope));
    assert!(matches!(over, Lane::Held { k: 1, .. }), "{over:?}");
    assert_eq!(note, Some("lane-pool-over"));
    assert_eq!(
        lanes::snapshot(&lock_root, 1).live,
        2,
        "both running workers are counted"
    );
    drop((lane, over));
    // An envelope without the field takes nothing.
    let (none, note) = lanes::adopt(&lock_root, &root, Some(&json!({})));
    assert!(matches!(none, Lane::None) && note.is_none());
}

// ---- the seat pool ----------------------------------------------------------------------------------------

fn worker<'a>(project: &'a str, attempt: &'a str) -> SeatRequest<'a> {
    SeatRequest {
        project,
        kind: lanes::WORKER_KIND,
        role: None,
        attempt_id: attempt,
        ceiling: 4,
        replaces: false,
    }
}

fn lead<'a>(project: &'a str, role: &'a str) -> SeatRequest<'a> {
    SeatRequest {
        kind: "lead",
        role: Some(role),
        ..worker(project, role)
    }
}

fn take(root: &Path, request: &SeatRequest) -> Result<Lane, SeatError> {
    lanes::take_seat(&lock_root(root), root, request, 0)
}

fn ask(root: &Path, request: &SeatRequest) -> Result<(), SeatError> {
    lanes::ask_seat(&lock_root(root), root, request)
}

fn refused_by(answer: Result<(), SeatError>) -> RefusedBy {
    match answer {
        Err(SeatError::Refused { by: Some(by), .. }) => by,
        other => panic!("not refused: {other:?}"),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn set_level(root: &Path, level: u64, unreadable_secs_ago: Option<u64>, measured_secs_ago: u64) {
    let now = now_ms() / 1000;
    write_level(
        root,
        &LevelRecord {
            level,
            changed_at: now - measured_secs_ago,
            measured_at: now - measured_secs_ago,
            unreadable_since: unreadable_secs_ago.map(|ago| now - ago),
        },
    )
    .unwrap();
}

fn total_held(root: &Path) -> u64 {
    seats_held(&lock_root(root)).total().unwrap()
}

/// A waiter of `project` as another process would have left it.
fn waiting(root: &Path, project: &str, kind: &str, since: u64, fresh_until: u64, by: RefusedBy) {
    let waiter = Waiter {
        project: project.into(),
        kind: kind.into(),
        role: None,
        attempt_id: "other".into(),
        since,
        fresh_until,
        refused_by: by,
    };
    let id = lanes::waiter_id(project, kind);
    lanes::write_waiter(&lock_root(root), &id, &waiter).unwrap();
}

#[test]
fn two_projects_never_hold_more_seats_than_the_level_and_the_last_one_goes_to_exactly_one() {
    let root = state_root("race");
    set_level(&root, 3, None, 0);
    let held: Vec<Lane> = std::thread::scope(|scope| {
        let takers: Vec<_> = (0..8)
            .map(|n| {
                let root = &root;
                scope.spawn(move || {
                    let project = if n % 2 == 0 { "a" } else { "b" };
                    let attempt = format!("w{n}");
                    lanes::take_seat(&lock_root(root), root, &worker(project, &attempt), 3_000)
                })
            })
            .collect();
        takers
            .into_iter()
            .filter_map(|taker| taker.join().unwrap().ok())
            .collect()
    });
    assert_eq!(held.len(), 3, "every seat of the level is taken, none more");
    assert_eq!(total_held(&root), 3);
}

#[test]
fn the_free_seat_goes_to_the_project_with_fewest_agents_then_to_the_longer_wait() {
    let root = state_root("order");
    set_level(&root, 2, None, 0);
    let first = take(&root, &worker("a", "w1")).unwrap();
    let now = now_ms();
    // "b" holds nothing and waits: the one free seat is not "a"'s, however long "a" waited.
    waiting(&root, "b", "worker", now, now + 60_000, RefusedBy::Level);
    assert_eq!(refused_by(ask(&root, &worker("a", "w2"))), RefusedBy::Order);
    let view = lanes::view(&lock_root(&root), &root).unwrap();
    assert_eq!((view.level, view.held_by("a", false)), (Some(2), 1));
    assert_eq!(view.free_for("a", false, 4), Some(0));
    assert_eq!(view.free_for("b", false, 4), Some(1));
    assert_eq!(view.free_for("b", true, 4), Some(1));
    drop(first);

    // Both hold nothing and one seat is free: the longer wait wins.
    let root = state_root("order-tie");
    set_level(&root, 2, None, 0);
    let head = take(&root, &lead("h", "head:lead-h")).unwrap();
    let now = now_ms();
    waiting(
        &root,
        "b",
        "worker",
        now - 10_000,
        now + 60_000,
        RefusedBy::Order,
    );
    assert_eq!(refused_by(ask(&root, &worker("a", "w1"))), RefusedBy::Order);
    waiting(
        &root,
        "c",
        "worker",
        now + 60_000,
        now + 60_000,
        RefusedBy::Order,
    );
    assert!(
        take(&root, &worker("b", "w2")).is_ok(),
        "the longest waiting one"
    );
    drop(head);

    // Three seats are free but only one of them for a head: two projects wait with a head, the later one asks first.
    let root = state_root("order-head");
    set_level(&root, 4, None, 0);
    let _head = take(&root, &lead("h", "head:lead-h")).unwrap();
    let now = now_ms();
    waiting(
        &root,
        "a",
        "lead",
        now - 10_000,
        now + 60_000,
        RefusedBy::Order,
    );
    let later = lead("b", "head:lead-b");
    let marker_of_b = || {
        let id = lanes::waiter_id("b", "head:lead-b");
        lanes::read_waiters(&lock_root(&root))
            .into_iter()
            .find(|(other, _)| *other == id)
            .map(|(_, waiter)| waiter.refused_by)
    };
    assert_eq!(refused_by(ask(&root, &later)), RefusedBy::Order);
    assert_eq!(marker_of_b(), Some(RefusedBy::Order));
    let view = lanes::view(&lock_root(&root), &root).unwrap();
    assert_eq!(view.free_for("a", true, 4), Some(1));
    assert_eq!(view.free_for("b", true, 4), Some(0));
    assert!(
        ask(&root, &worker("b", "w1")).is_ok(),
        "a head waiter keeps no worker out of the other seats"
    );
    let _earlier = take(&root, &lead("a", "head:lead-a")).unwrap();
    assert_eq!(refused_by(ask(&root, &later)), RefusedBy::Level);
    assert_eq!(marker_of_b(), Some(RefusedBy::Level));

    // A project's wait is its oldest marker's, whichever kind: the view and the ask agree.
    let root = state_root("order-other-kind");
    set_level(&root, 2, None, 0);
    let _worker = take(&root, &worker("h", "w0")).unwrap();
    let now = now_ms();
    waiting(
        &root,
        "a",
        "lead",
        now - 20_000,
        now + 60_000,
        RefusedBy::Order,
    );
    waiting(
        &root,
        "b",
        "worker",
        now - 10_000,
        now + 60_000,
        RefusedBy::Order,
    );
    let view = lanes::view(&lock_root(&root), &root).unwrap();
    assert_eq!(view.free_for("a", false, 4), Some(1));
    assert!(ask(&root, &worker("a", "w1")).is_ok());
}

#[test]
fn a_marker_past_its_time_or_refused_by_a_floor_or_of_a_head_the_half_rule_blocks_keeps_nobody_out()
{
    let root = state_root("ignored-markers");
    set_level(&root, 2, None, 0);
    let _head = take(&root, &lead("h", "head:lead-h")).unwrap();
    let now = now_ms();
    waiting(
        &root,
        "expired",
        "worker",
        now - 60_000,
        now - 1,
        RefusedBy::Level,
    );
    waiting(
        &root,
        "floored",
        "worker",
        now - 60_000,
        now + 60_000,
        RefusedBy::Floor,
    );
    // One head already holds a seat, the most at level 2: this one could not sit down.
    waiting(
        &root,
        "blocked",
        "lead",
        now - 60_000,
        now + 60_000,
        RefusedBy::Level,
    );
    assert!(take(&root, &worker("a", "w1")).is_ok());
    let left: Vec<String> = lanes::read_waiters(&lock_root(&root))
        .into_iter()
        .map(|(_, waiter)| waiter.project)
        .collect();
    assert_eq!(
        left.len(),
        3,
        "none was deleted by another project: {left:?}"
    );

    // A head's refused ask never makes its own marker, fresh for longer, less fresh.
    let id = lanes::waiter_id("a", "head:lead-a");
    let kept = Waiter {
        project: "a".into(),
        kind: "lead".into(),
        role: Some("head:lead-a".into()),
        attempt_id: "other".into(),
        since: now - 30_000,
        fresh_until: now + 900_000,
        refused_by: RefusedBy::Order,
    };
    lanes::write_waiter(&lock_root(&root), &id, &kept).unwrap();
    assert_eq!(
        refused_by(ask(&root, &lead("a", "head:lead-a"))),
        RefusedBy::Level
    );
    let after = lanes::read_waiters(&lock_root(&root))
        .into_iter()
        .find(|(other, _)| *other == id)
        .map(|(_, waiter)| waiter)
        .expect("the marker");
    assert_eq!(
        (after.since, after.fresh_until, after.refused_by),
        (kept.since, kept.fresh_until, RefusedBy::Level)
    );
}

#[test]
fn with_every_seat_held_by_heads_one_worker_runs_at_a_time_and_the_projects_take_turns() {
    let root = state_root("turns");
    set_level(&root, 2, None, 0);
    let replacing = |project, role| SeatRequest {
        replaces: true,
        ..lead(project, role)
    };
    let _heads = [
        take(&root, &replacing("a", "head:lead-a")).unwrap(),
        take(&root, &replacing("b", "head:lead-b")).unwrap(),
    ];
    let first = take(&root, &worker("a", "a1")).unwrap();
    assert_eq!(refused_by(ask(&root, &worker("b", "b1"))), RefusedBy::Level);
    drop(first);
    // "b" has waited longer than the next worker of "a".
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(refused_by(ask(&root, &worker("a", "a2"))), RefusedBy::Order);
    let second = take(&root, &worker("b", "b1")).unwrap();
    assert_eq!(refused_by(ask(&root, &worker("a", "a2"))), RefusedBy::Level);
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(refused_by(ask(&root, &worker("b", "b2"))), RefusedBy::Level);
    drop(second);
    assert_eq!(refused_by(ask(&root, &worker("b", "b2"))), RefusedBy::Order);
    assert!(take(&root, &worker("a", "a2")).is_ok());
}

#[test]
fn a_lower_level_stops_nobody_and_new_takers_wait() {
    let root = state_root("shrink");
    set_level(&root, 3, None, 0);
    let _held: Vec<Lane> = (0..3)
        .map(|n| take(&root, &worker("a", &format!("w{n}"))).unwrap())
        .collect();
    set_level(&root, 1, None, 0);
    assert_eq!(
        refused_by(ask(&root, &worker("a", "late"))),
        RefusedBy::Level
    );
    assert_eq!(total_held(&root), 3);
}

#[test]
fn without_a_level_workers_stop_at_the_ceiling_and_heads_are_not_limited() {
    for (name, unreadable) in [("no-level", None), ("unreadable", Some(600))] {
        let root = state_root(name);
        if let Some(ago) = unreadable {
            set_level(&root, 1, Some(ago), 0);
        }
        let _workers: Vec<Lane> = (0..4)
            .map(|n| take(&root, &worker("a", &format!("w{n}"))).unwrap())
            .collect();
        assert_eq!(refused_by(ask(&root, &worker("b", "w9"))), RefusedBy::Level);
        let _heads: Vec<Lane> = (0..5)
            .map(|n| take(&root, &lead("a", &format!("head:lead-{n}"))).unwrap())
            .collect();
        assert_eq!(total_held(&root), 9, "{name}");
    }
    // The level a stopped job measured long ago still counts.
    let root = state_root("old-level");
    set_level(&root, 1, None, 86_400);
    let _one = take(&root, &worker("a", "w1")).unwrap();
    assert_eq!(refused_by(ask(&root, &worker("a", "w2"))), RefusedBy::Level);
}

#[test]
fn a_replacing_head_is_seated_above_the_level_and_a_head_without_the_flag_is_not() {
    let root = state_root("replace");
    set_level(&root, 2, None, 0);
    let envelope = |replaces: bool| {
        json!({
            "attemptId": "cmd_1",
            "session": {"role": "head:lead-x", "persona": "lead"},
            "lanes": {"ceiling": 4, "waitMs": 0, "project": "p", "kind": "lead", "replaces": replaces},
        })
    };
    let take_envelope = |e: Value| lanes::take_for(&lock_root(&root), &root, &e);
    let first = take_envelope(envelope(false)).unwrap();
    assert!(matches!(
        take_envelope(envelope(false)),
        Err(SeatError::Refused { .. })
    ));
    let successor = take_envelope(envelope(true)).unwrap();
    assert!(
        matches!(successor, Lane::Held { k: 1, .. }),
        "{successor:?}"
    );
    assert_eq!(total_held(&root), 2);
    drop(first);
}

#[test]
fn a_held_head_seat_leaves_every_worker_seat_free_for_a_sweep_of_the_old_form() {
    let root = state_root("separate");
    let _head = take(&root, &lead("a", "head:lead-a")).unwrap();
    let old: Vec<Lane> = (0..2)
        .map(|_| lanes::take(&lock_root(&root), lanes::WORKER_POOL, Some(2), 0).unwrap())
        .collect();
    assert_eq!(old.len(), 2);
    assert!(lock_root(&root)
        .join(lanes::HEAD_POOL)
        .join("0.lock")
        .exists());
}

#[test]
fn a_free_seat_a_reader_holds_for_an_instant_is_still_taken() {
    let root = state_root("reader");
    let dir = lock_root(&root).join(lanes::WORKER_POOL);
    std::fs::create_dir_all(&dir).unwrap();
    // A probe takes the shared lock, so the count reads the seat free while the sweep cannot lock it.
    let reader = match acquire(
        &Resource::new(lanes::WORKER_POOL, dir.join("0.lock")),
        Mode::Sh,
        Wait::Try,
        0,
    ) {
        Acquire::Acquired(handle) => handle,
        other => panic!("{other:?}"),
    };
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(40));
        drop(reader);
    });
    let request = SeatRequest {
        ceiling: 1,
        ..worker("a", "w1")
    };
    assert!(take(&root, &request).is_ok());
    release.join().unwrap();
}

#[test]
fn a_busy_door_is_waited_for_and_one_held_too_long_refuses_a_head_by_name() {
    let root = state_root("door");
    let door = lanes::door(&lock_root(&root), 0)
        .unwrap()
        .expect("the door");
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(door);
    });
    assert!(take(&root, &lead("a", "head:lead-a")).is_ok());
    release.join().unwrap();

    let _door = lanes::door(&lock_root(&root), 0)
        .unwrap()
        .expect("the door");
    match take(&root, &lead("b", "head:lead-b")) {
        Err(SeatError::Refused { by: None, why }) => assert!(why.contains("door"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_sidecar_of_a_seat_nobody_holds_counts_for_nothing() {
    let root = state_root("stale-note");
    let dir = lock_root(&root).join(lanes::WORKER_POOL);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("0.lock"), "").unwrap();
    std::fs::write(
        dir.join("0.holder.json"),
        r#"{"project":"a","attemptId":"gone","since":1}"#,
    )
    .unwrap();
    let view = lanes::view(&lock_root(&root), &root).unwrap();
    assert!(view.holders.is_empty(), "{:?}", view.holders);
    let request = SeatRequest {
        ceiling: 1,
        ..worker("b", "w1")
    };
    assert!(take(&root, &request).is_ok());
}

#[test]
fn a_head_of_one_role_in_two_projects_has_two_markers_with_file_safe_names() {
    let (a, b) = (
        lanes::waiter_id("/work/a", "head:lead-x"),
        lanes::waiter_id("/work/b", "head:lead-x"),
    );
    assert_ne!(a, b);
    for id in [a, b] {
        assert!(id.bytes().all(|c| c.is_ascii_hexdigit()), "{id}");
    }
}

#[test]
fn two_pools_seat_separately_so_a_full_worker_pool_leaves_the_gate_pool_free() {
    let root = state_root("pools");
    let lock_root = lock_root(&root);
    let workers: Vec<Lane> = (0..2)
        .map(|_| lanes::take(&lock_root, lanes::WORKER_POOL, Some(2), 0).unwrap())
        .collect();
    assert_eq!(
        lanes::take(&lock_root, lanes::WORKER_POOL, Some(2), 0).unwrap_err(),
        TakeError::PoolFull(lanes::LanePoolFull { ceiling: 2 })
    );
    let gate = lanes::take(&lock_root, lanes::GATE_POOL, Some(1), 0).unwrap();
    assert!(matches!(gate, Lane::Held { k: 0, .. }), "{gate:?}");
    assert_eq!(
        lanes::take(&lock_root, lanes::GATE_POOL, Some(1), 0).unwrap_err(),
        TakeError::PoolFull(lanes::LanePoolFull { ceiling: 1 })
    );
    assert!(
        lock_root.join("lane").join("0.lock").exists()
            && lock_root.join("gate").join("0.lock").exists(),
        "each pool holds its own seat files"
    );
    assert_eq!(
        lanes::snapshot(&lock_root, 2).live,
        2,
        "a gate is no worker"
    );
    drop(gate);
    assert!(matches!(
        lanes::take(&lock_root, lanes::GATE_POOL, Some(1), 0).unwrap(),
        Lane::Held { k: 0, .. }
    ));
    assert_eq!(
        lanes::snapshot(&lock_root, 2).live,
        2,
        "the workers still hold theirs"
    );
    drop(workers);
}

/// Rewrites the fixture's envelope with a lane pool of `ceiling` seats, digest kept valid.
fn name_lane_pool(a: &support::adopt_fixture::Fixture, ceiling: u64) {
    let mut envelope = a.json("envelope.json").expect("envelope.json");
    envelope["lanes"] = json!({"ceiling": ceiling, "waitMs": 0});
    envelope["digest"] = Value::Null;
    envelope["digest"] = json!(fgos_run_supervisor::envelope::digest(&envelope).unwrap());
    std::fs::write(a.path("envelope.json"), envelope.to_string()).unwrap();
}

fn adopt_with_state_root(root: &Path, dir: &Path) -> Value {
    let child = std::process::Command::new(internal_harness())
        .args(["internal", "adopt", "--protocol", "1", "--run-dir"])
        .arg(dir)
        .env_clear()
        .env("FGOS_STATE_ROOT", root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let (code, mut lines) = support::adopt_fixture::adopt_finish(child);
    assert_eq!(code, 0, "{lines:?}");
    lines.remove(0)
}

#[test]
fn the_adopt_door_takes_a_lane_for_a_live_worker_and_a_full_pool_reports_lane_pool_over() {
    use crate::support::adopt_fixture::{attempt, dead_tuple, live_process};
    let root = state_root("adopt-door");
    let seat = hold(&root, 0);
    let a = attempt("lane-adopt-door", &["settle-attempt"]);
    let (mut agent, tuple) = live_process();
    a.bind(&dead_tuple());
    a.best_effort_agent(&tuple);
    a.gate_exit("agent");
    name_lane_pool(&a, 1);
    let line = adopt_with_state_root(&root, &a.dir);
    assert_eq!(line["lane"], "lane-pool-over", "{line}");
    let _ = agent.wait();
    drop(seat);

    // With a free seat the adopter takes it and reports nothing.
    let free_root = state_root("adopt-door-free");
    let b = attempt("lane-adopt-door-free", &["settle-attempt"]);
    let (mut agent, tuple) = live_process();
    b.bind(&dead_tuple());
    b.best_effort_agent(&tuple);
    b.gate_exit("agent");
    name_lane_pool(&b, 1);
    let line = adopt_with_state_root(&free_root, &b.dir);
    assert!(line.get("lane").is_none(), "{line}");
    let _ = agent.wait();
    assert_eq!(lanes::snapshot(&lock_root(&free_root), 1).live, 0);
}

#[test]
fn the_adopt_door_takes_no_lane_for_a_worker_the_lock_admission_ended_and_a_full_pool_does_not_refuse_it(
) {
    use crate::support::adopt_fixture::{attempt, dead_tuple, live_process};
    let root = state_root("adopt-door-orphan");
    let seat = hold(&root, 0);
    let a = attempt("lane-adopt-door-orphan", &["settle-attempt"]);
    // A dead gate left its domain behind: the recorded process still lives until the lock's admission ends it.
    let (mut orphan, tuple) = live_process();
    a.bind_domain(
        &dead_tuple(),
        &fgos_holder_lock::predecessor::domain_json(&fgos_process::Domain::LinuxGate(
            tuple.clone(),
        )),
    );
    a.declare(&tuple);
    a.gate_exit("agent");
    name_lane_pool(&a, 1);
    let line = adopt_with_state_root(&root, &a.dir);
    assert_eq!(line["state"], "adopted", "{line}");
    assert!(
        line.get("lane").is_none(),
        "a worker the admission ended takes no lane, so a full pool reports nothing: {line}"
    );
    assert!(
        !orphan.wait().unwrap().success(),
        "the admission ended the domain"
    );
    drop(seat);
}

#[test]
fn a_seat_gives_back_the_lane_wait_it_did_not_spend() {
    let armed = json!({"lanes": {"ceiling": 4, "waitMs": 900_000}});
    let ms = Duration::from_millis;
    assert_eq!(
        lanes::unused_wait(&armed, ms(0)),
        ms(900_000),
        "a free lane at once keeps the bare budget"
    );
    assert_eq!(
        lanes::unused_wait(&armed, ms(30_000)),
        ms(870_000),
        "a waited lane keeps the time waited"
    );
    assert_eq!(lanes::unused_wait(&armed, ms(950_000)), ms(0));
    let unarmed = json!({"lanes": {"ceiling": null, "waitMs": 900_000}});
    assert_eq!(
        lanes::unused_wait(&unarmed, ms(0)),
        ms(0),
        "an unarmed pool added no wait"
    );
    assert_eq!(
        lanes::unused_wait(&json!({}), ms(0)),
        ms(0),
        "no lanes field added no wait"
    );
    let session = json!({"session": {"id": "s"}, "lanes": {"ceiling": 4, "waitMs": 900_000}});
    assert_eq!(
        lanes::unused_wait(&session, ms(0)),
        ms(0),
        "a session takes no lane"
    );
}

// The hard ceiling the envelope seals counts the whole lane wait as spent; a run that waited less gets a
// ceiling that adds only the wait it spent.
#[test]
fn the_hard_ceiling_adds_only_the_lane_wait_spent() {
    let sealed = Some(("boot".to_string(), 100_000_000_000u64));
    let armed = json!({"lanes": {"ceiling": 2, "waitMs": 60_000}});
    // Waited 20 s of a 60 s budget: 40 s come off, so the ceiling holds only the 20 s spent.
    let unused = lanes::unused_wait(&armed, Duration::from_secs(20));
    assert_eq!(unused, Duration::from_secs(40));
    assert_eq!(
        fgos_run_supervisor::gate::ceiling_after_unused_wait(sealed.clone(), unused),
        Some(("boot".to_string(), 60_000_000_000))
    );
    // Waited the whole budget: unchanged.
    let none = lanes::unused_wait(&armed, Duration::from_secs(60));
    assert_eq!(
        fgos_run_supervisor::gate::ceiling_after_unused_wait(sealed.clone(), none),
        sealed
    );
}

// The real chain: the supervisor's watch gives the unused wait back (it writes `lane-wait-unused.json`
// because the wait is unknown when launch seals the hard ceiling), and the gate's config load reads it
// for that run directory and attempt.
#[test]
fn the_gate_loads_a_hard_ceiling_lowered_by_exactly_the_wait_the_supervisor_gave_back() {
    let run = SupRun::new_with(
        "lane-ceiling-chain",
        &RunOpts::agent(500),
        with_lanes(json!(2), 60_000),
    );
    let envelope: Value = serde_json::from_slice(&std::fs::read(&run.envelope).unwrap()).unwrap();
    let sealed = fgos_run_supervisor::gate::load_config(&run.envelope)
        .unwrap()
        .ceiling
        .expect("the envelope seals a hard ceiling");

    let unused = lanes::unused_wait(&envelope, Duration::from_secs(20));
    assert_eq!(unused, Duration::from_secs(40));
    let mut watch = fgos_run_supervisor::supervise::Watch::from(&envelope, &run.dir).unwrap();
    watch.give_back(unused);
    assert!(run.path("lane-wait-unused.json").exists());

    let loaded = fgos_run_supervisor::gate::load_config(&run.envelope)
        .unwrap()
        .ceiling
        .unwrap();
    assert_eq!(loaded.0, sealed.0);
    assert_eq!(loaded.1, sealed.1 - 40_000_000_000);

    // A record for another attempt lowers nothing.
    std::fs::write(
        run.path("lane-wait-unused.json"),
        json!({"attemptId": "someone-else", "unusedMs": 40_000}).to_string(),
    )
    .unwrap();
    let other = fgos_run_supervisor::gate::load_config(&run.envelope).unwrap();
    assert_eq!(other.ceiling, Some(sealed));
}

/// A run whose agent streams like pi: the fixture's lines, `deltas` more thinking_delta lines, `real` bytes of
/// ordinary output. The byte limit is 10 000.
fn pi_stream_run(name: &str, deltas: u64, real: u64) -> (SupRun, Value) {
    pi_stream_run_with(name, &fixture("pi-stream-sample.jsonl"), deltas, real)
}

fn pi_stream_run_with(name: &str, sample: &str, deltas: u64, real: u64) -> (SupRun, Value) {
    let mut opts = RunOpts::agent(0);
    opts.cli = "pi".into();
    // No namespace needed: the output check belongs to the supervisor, not the containment driver.
    opts.preferred = "linux-pgroup".into();
    opts.max_output = Some(10_000);
    let agent = fixture("pi-stream-agent.mjs");
    let (deltas, real) = (deltas.to_string(), real.to_string());
    let mut run = SupRun::new_with(name, &opts, |envelope| {
        envelope["launch"]["args"] = json!([
            agent,
            "--sample",
            sample.to_string(),
            "--deltas",
            deltas,
            "--real-bytes",
            real
        ]);
    });
    let (code, line) = finish(run.start(), Duration::from_secs(60));
    assert_eq!(code, 0, "{line} {}", run.log());
    (run, line)
}

#[test]
fn streamed_delta_lines_do_not_stop_a_run_but_real_output_past_the_limit_does() {
    // Far more streamed bytes than the limit, a little real output: the run is not stopped. The sample also holds
    // each completed-event shape pi repeats (message_start, thinking_end, tool_execution_update, a tool result's
    // message_end, turn_end, agent_end), each carrying a copy of text another line holds once: together they pass
    // the limit, and they must not count.
    let (run, line) = pi_stream_run("pi-deltas", 2_000, 100);
    let printed = std::fs::metadata(&run.stdout).unwrap().len();
    assert!(
        printed > 50_000,
        "the stream is well past the limit: {printed} bytes"
    );
    assert_ne!(line["outcome"], "output-limit", "{line}");
    assert!(run.json("stop-requested.json").is_none());

    // The same stream with real output past the limit is stopped.
    let (run, line) = pi_stream_run("pi-real", 2_000, 20_000);
    assert_eq!(line["outcome"], "output-limit", "{line} {}", run.log());
    assert_eq!(
        run.json("stop-requested.json").unwrap()["cause"],
        "output-limit"
    );
}

#[test]
fn completed_pi_events_with_real_content_still_count_and_stop_the_run() {
    // Plain text is not enough to prove the meter keeps JSON lines that carry content: an over-limit assistant
    // message_end and a tool_execution_end each stop the run on their own, with no real output printed.
    let delta = r#"{"type":"message_update","assistantMessageEvent":{"type":"thinking_delta","contentIndex":0,"delta":"d"}}"#;
    let big = "q".repeat(12_000);
    let cases = [
        (
            "assistant-message-end",
            format!(
                r#"{{"type":"message_end","message":{{"role":"assistant","content":[{{"type":"text","text":"{big}"}}]}}}}"#
            ),
        ),
        (
            "tool-execution-end",
            format!(
                r#"{{"type":"tool_execution_end","toolCallId":"t1","toolName":"bash","result":{{"content":[{{"type":"text","text":"{big}"}}]}}}}"#
            ),
        ),
    ];
    for (name, counted) in cases {
        let sample = fgos_process::test_support::temp_dir().join(format!(
            "fgos-pi-sample-{}-{name}.jsonl",
            std::process::id()
        ));
        std::fs::write(&sample, format!("{delta}\n{counted}\n")).unwrap();
        let (run, line) = pi_stream_run_with(
            &format!("pi-counted-{name}"),
            sample.to_str().unwrap(),
            0,
            0,
        );
        let _ = std::fs::remove_file(&sample);
        assert_eq!(
            line["outcome"],
            "output-limit",
            "{name}: {line} {}",
            run.log()
        );
        assert_eq!(
            run.json("stop-requested.json").unwrap()["cause"],
            "output-limit"
        );
    }
}

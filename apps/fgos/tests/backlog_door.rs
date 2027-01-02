//! The grown `fgos backlog` door (`wiring/backlog_door.rs`, compiled here from its source): the view folded from the
//! work-item stream, the writes that make no commit, and the cross-machine claim ref. The stream is the crate's
//! `ItemLog` port; the Store adapter of that port and Identity's answer for a process are proved where they
//! live. What the door does with them is proved here.
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/allocator_seat.rs"]
mod allocator_seat;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_door.rs"]
mod backlog_door;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_host.rs"]
mod backlog_host;
#[allow(dead_code)]
#[path = "../src/wiring/branch_refresh.rs"]
mod branch_refresh;
#[allow(dead_code)]
#[path = "../src/wiring/identity_log.rs"]
mod identity_log;
#[allow(dead_code)]
#[path = "../src/wiring/origin_ref.rs"]
mod origin_ref;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;
#[allow(dead_code)]
#[path = "../src/wiring/presence.rs"]
mod presence;
#[allow(dead_code)]
#[path = "../src/wiring/store_host.rs"]
mod store_host;
#[path = "support/two_machines.rs"]
mod two_machines;

#[path = "../src/wiring/strategic_themes.rs"]
mod strategic_themes;
#[path = "../src/wiring/value_signals.rs"]
mod value_signals;
#[path = "../src/wiring/workflow_laws.rs"]
mod workflow_laws;

use backlog_door::{
    CompiledRegistry, Door, GitClaims, LensInputs, LensQuery, LinkOp, NewRow, SetItem, SystemClock,
    WriteOpts,
};
use fgos_host_runtime::contracts::CategorisedRefusal;
use fgos_supervision::pending::PendingFileStore;
use fgos_work_item::model::value::{Fact, ValueFacts};
use fgos_work_item::model::view::View;
use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, Clock, Event, ItemLog, Refusal};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const PLAN: &str = "plan:261201-0000-example";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[derive(Clone, Default)]
struct MemoryLog(Arc<Mutex<Vec<(u64, Event)>>>);

impl ItemLog for MemoryLog {
    fn append_all_onto(
        &self,
        view: &mut View,
        list: &[Event],
        holds: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal> {
        let mut events = self.0.lock().unwrap();
        *view = View::fold_converging(events.clone());
        if !holds(view) || !view.apply_all_converging(list) {
            return Ok(false);
        }
        for event in list {
            let sequence = events.len() as u64 + 1;
            events.push((sequence, event.clone()));
        }
        Ok(true)
    }
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        let mut events = self.0.lock().unwrap();
        let sequence = events.len() as u64 + 1;
        events.push((sequence, event.clone()));
        Ok(())
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|(s, _)| *s > sequence)
            .cloned()
            .collect())
    }
}

/// The claim refs of one origin, held in memory: `create` is the compare-and-swap (the first holder wins, a second
/// creator is told the ref exists). The git push that realises it on origin is the publication port's, not the door's.
#[derive(Clone, Default)]
struct MemoryClaims(Arc<Mutex<std::collections::HashMap<String, ClaimHolder>>>);

impl ClaimRef for MemoryClaims {
    fn create(
        &self,
        artifact: &str,
        holder: &str,
        host: &str,
        base: &str,
    ) -> Result<ClaimHolder, Refusal> {
        let mut held = self.0.lock().unwrap();
        if held.contains_key(artifact) {
            return Err(Refusal::new(backlog_door::CLAIM_EXISTS));
        }
        let claim = ClaimHolder {
            holder: holder.into(),
            host: host.into(),
            handle: String::new(),
            epoch: 1,
            base: base.into(),
            claim_ref: format!("refs/fgos/claims/{artifact}"),
            id: String::new(),
        };
        held.insert(artifact.into(), claim.clone());
        Ok(claim)
    }
    fn advance(&self, artifact: &str, holder: &str, base: &str) -> Result<ClaimHolder, Refusal> {
        let mut held = self.0.lock().unwrap();
        let claim = held
            .get_mut(artifact)
            .ok_or_else(|| Refusal::new("claim-not-held"))?;
        claim.holder = holder.into();
        claim.base = base.into();
        Ok(claim.clone())
    }
    fn read_holder(&self, artifact: &str) -> Result<Option<ClaimHolder>, Refusal> {
        Ok(self.0.lock().unwrap().get(artifact).cloned())
    }
    fn delete(&self, artifact: &str, holder: &str) -> Result<(), Refusal> {
        let mut held = self.0.lock().unwrap();
        match held.get(artifact) {
            Some(c) if c.holder != holder => Err(Refusal::new("claim-not-held")),
            _ => {
                held.remove(artifact);
                Ok(())
            }
        }
    }
}

struct Who(CallerInfo);

impl Caller for Who {
    fn caller(&self) -> Result<CallerInfo, Refusal> {
        Ok(self.0.clone())
    }
}

fn who(machine: &str, agent: bool) -> Who {
    Who(CallerInfo {
        handle: "sam".into(),
        roles: vec!["lead".into()],
        machine: machine.into(),
        is_agent: agent,
    })
}

fn fixture_fence(root: &Path) {
    let fence = root.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
}

/// The machine state root of `machine` under `base`: its id is `machine` and it holds a key, so the refs it writes
/// carry a signature that checks against the host they name. Made once; every call answers the same directory.
fn machine_state(base: &Path, machine: &str) -> PathBuf {
    let dir = base.join(format!("state-{machine}"));
    if !dir.join("machine-id").exists() {
        fs::create_dir_all(&dir).unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(dir.join("machine-id"), format!("{machine}\n")).unwrap();
        fgos_identity::signing::mint_key(&dir).unwrap();
    }
    dir
}

fn scratch(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-backlog-door-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    fs::canonicalize(dir).unwrap()
}

/// A repository with a bare origin, one commit pushed.
struct Scene {
    base: PathBuf,
    project: PathBuf,
    remote: PathBuf,
    log: MemoryLog,
    claims: MemoryClaims,
    registry: CompiledRegistry,
}

impl Scene {
    fn new(label: &str) -> Self {
        let base = scratch(label);
        let (project, remote) = (base.join("project"), base.join("remote.git"));
        git(
            &base,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=trunk",
                "remote.git",
            ],
        );
        git(&base, &["init", "-q", "--initial-branch=trunk", "project"]);
        git(&project, &["config", "user.name", "Fixture"]);
        git(
            &project,
            &["config", "user.email", "fixture@example.invalid"],
        );
        // The runtime directory is ignored in a real project, as it is here.
        fs::write(project.join(".git/info/exclude"), ".fgos/\n").unwrap();
        fs::write(project.join("README"), "x\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-qm", "base"]);
        git(
            &project,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        let driver = fgos_git::GitDriver::new(&base).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) =
            driver.resolve_repo(&project, &project).unwrap()
        else {
            panic!("fixture repo");
        };
        fixture_fence(&project);
        let reference = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
        let receipt = driver
            .push_refs(
                &repo,
                vec![],
                &fgos_git::RemoteGrant {
                    name: "origin".into(),
                    pinned_url: remote.to_str().unwrap().into(),
                },
                &[fgos_git::RefMapping {
                    source: reference.clone(),
                    destination: reference,
                }],
                "fixture",
                "fixture-base",
            )
            .unwrap();
        assert!(matches!(receipt.remote, fgos_git::Remote::Acknowledged));
        Self {
            base,
            project,
            remote,
            log: MemoryLog::default(),
            claims: MemoryClaims::default(),
            registry: CompiledRegistry {
                root: Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
            },
        }
    }

    /// The door over this scene; `_session` names the session the door stands for (the door keeps no per-session state).
    fn door<'a>(
        &'a self,
        caller: &'a Who,
        claims: &'a MemoryClaims,
        _session: &'a Path,
        pending: &'a PendingFileStore,
    ) -> Door<'a> {
        Door {
            log: &self.log,
            caller,
            registry: &self.registry,
            clock: &SystemClock,
            claims,
            pending,
        }
    }

    fn claims(&self) -> MemoryClaims {
        self.claims.clone()
    }

    fn head(&self) -> String {
        git(&self.project, &["rev-parse", "HEAD"])
    }

    /// A scene whose clone can open its Store and take a write: this process's machine state root and HOME are
    /// pinned under the scene (a child process, so the tests beside it keep theirs), an identity is minted there, and
    /// the store's lock directory exists.
    fn with_store(label: &str) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let scene = Self::new(label);
        let (state, home) = (scene.base.join("state"), scene.base.join("home"));
        fs::create_dir_all(&state).unwrap();
        fs::create_dir_all(&home).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        fgos_identity::machine::mint_here(&state).unwrap();
        std::env::set_var("FGOS_STATE_ROOT", &state);
        std::env::set_var("HOME", &home);
        git(&scene.project, &["config", "fgos.machineid", "m1"]);
        fs::set_permissions(
            scene.project.join(".git"),
            fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        let locks = scene.project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [".git/fgos", ".git/fgos/events", ".git/fgos/events/locks"] {
            fs::set_permissions(scene.project.join(dir), fs::Permissions::from_mode(0o700))
                .unwrap();
        }
        scene
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn row(id: &str) -> NewRow {
    NewRow {
        id: id.into(),
        title: "A row".into(),
        priority: "P2".into(),
        area: "supervision".into(),
        domain: "coding".into(),
        work_type: "task".into(),
        path: format!("plans/backlog/{id}-a-row.md"),
        prose: "# Why\n\nbecause\n".into(),
        discovered_from: None,
        value: None,
    }
}

#[test]
fn view_rebuilds_from_replay() {
    let scene = Scene::new("replay");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            status: Some("todo".into()),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    let live = serde_json::to_value(door.view().unwrap()).unwrap();
    let status_key = door.view().unwrap().version("p-aaaaaaaaaa").to_owned();
    assert_eq!(
        live["versions"]["p-aaaaaaaaaa"], status_key,
        "a version is the key of the last accepted event on the target"
    );
    assert!(!status_key.is_empty());
    let fresh = backlog_door_view_of(&scene.log);
    assert_eq!(
        serde_json::to_value(fresh).unwrap(),
        live,
        "the door's view equals a fresh fold of the stream"
    );
    assert!(
        !scene.base.join("work-items.json").exists(),
        "no view file is kept between reads"
    );
}

fn backlog_door_view_of(log: &MemoryLog) -> fgos_work_item::model::view::View {
    fgos_work_item::model::view::View::fold_converging(log.read_since(0).unwrap())
}

/// A log whose order can put an event before the ones already read, as the store's order does when another machine's
/// events are fetched.
#[derive(Clone, Default)]
struct ReorderingLog(Arc<Mutex<Vec<Event>>>);

impl ItemLog for ReorderingLog {
    fn append_all_onto(
        &self,
        _: &mut View,
        _: &[Event],
        _: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal> {
        Err(Refusal::new("store-append-failed"))
    }
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        self.0.lock().unwrap().push(event.clone());
        Ok(())
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        let events = self.0.lock().unwrap();
        Ok(events
            .iter()
            .cloned()
            .enumerate()
            .map(|(at, e)| (at as u64 + 1, e))
            .filter(|(s, _)| *s > sequence)
            .collect())
    }
}

#[test]
fn an_event_ordered_before_events_already_read_leaves_the_view_equal_to_a_fresh_fold() {
    let scene = Scene::new("reorder");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let log = ReorderingLog::default();
    let door = Door {
        log: &log,
        caller: &me,
        registry: &scene.registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            ceiling: Some("plan".into()),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    let before = door.view().unwrap();
    // Another machine's create of a different item sorts first in the store's order.
    let other = {
        let remote_log = ReorderingLog::default();
        Door {
            log: &remote_log,
            caller: &me,
            registry: &scene.registry,
            clock: &SystemClock,
            claims: &claims,
            pending: &pending,
        }
        .add(&row("p-bbbbbbbbbb"), &WriteOpts::default())
        .unwrap();
        let first = remote_log.0.lock().unwrap()[0].clone();
        first
    };
    log.0.lock().unwrap().insert(0, other);
    let after = door.view().unwrap();
    let fresh = fgos_work_item::model::view::View::fold_converging(log.read_since(0).unwrap());
    assert_eq!(
        serde_json::to_value(&after).unwrap(),
        serde_json::to_value(&fresh).unwrap()
    );
    assert!(after.items.contains_key("p-bbbbbbbbbb"));
    assert_eq!(
        after.version("p-aaaaaaaaaa"),
        before.version("p-aaaaaaaaaa"),
        "versions do not move with positions"
    );
}

#[test]
fn two_writers_with_one_base_end_with_one_winner() {
    let scene = Scene::new("one-winner");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    let base = door.view().unwrap().version("p-aaaaaaaaaa").to_owned();
    let first = door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            ceiling: Some("plan".into()),
            ..Default::default()
        },
        &WriteOpts {
            base: Some(base.clone()),
            key: None,
        },
    );
    assert!(first.is_ok());
    let second = door
        .set(
            "p-aaaaaaaaaa",
            &SetItem {
                ceiling: Some("execute".into()),
                ..Default::default()
            },
            &WriteOpts {
                base: Some(base),
                key: None,
            },
        )
        .unwrap_err();
    assert_eq!(
        second.code, "stale-base-version",
        "the check at write time refuses the loser"
    );
    // The loser's event reaches the stream anyway when it raced past the check (another machine): the fold drops it.
    let loser = {
        let mut events = scene.log.read_since(0).unwrap();
        let (_, mut late) = events.pop().unwrap();
        if let Event::CeilingSet(e) = &mut late {
            e.ceiling = Some("execute".into());
            e.envelope.idempotency_key = "raced".into();
        }
        late
    };
    scene.log.append(&loser).unwrap();
    let view = door.view().unwrap();
    assert_eq!(
        view.items["p-aaaaaaaaaa"].ceiling.as_deref(),
        Some("plan"),
        "one winner on every machine"
    );
    assert!(!view.key_seen("p-aaaaaaaaaa", "raced"));
}

#[test]
fn a_ceiling_written_under_the_old_word_is_recorded_as_shape() {
    let scene = Scene::new("old-ceiling");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            ceiling: Some("exploring".into()),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    assert_eq!(door.show("p-aaaaaaaaaa").unwrap()["ceiling"], "shape");
}

#[test]
fn fact_write_makes_no_commit() {
    let scene = Scene::new("fact");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    let (head, remote) = (
        scene.head(),
        git(&scene.remote, &["rev-parse", "refs/heads/trunk"]),
    );
    door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            status: Some("todo".into()),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    door.link(
        "p-aaaaaaaaaa",
        "source",
        "a note",
        &LinkOp::Add { evidence: None },
        &WriteOpts::default(),
    )
    .unwrap();
    assert_eq!(scene.head(), head);
    assert_eq!(
        git(&scene.remote, &["rev-parse", "refs/heads/trunk"]),
        remote
    );
    assert_eq!(
        git(&scene.project, &["status", "--porcelain"]),
        "",
        "the working tree stays clean"
    );
    assert_eq!(door.show("p-aaaaaaaaaa").unwrap()["status"], "todo");
}

#[test]
fn second_session_sees_write() {
    let scene = Scene::new("second");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let (cache_a, cache_b) = (scene.base.join("a.json"), scene.base.join("b.json"));
    scene
        .door(&me, &claims, &cache_a, &pending)
        .add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    let other = scene.door(&me, &claims, &cache_b, &pending);
    assert_eq!(other.show("p-aaaaaaaaaa").unwrap()["title"], "A row");
    scene
        .door(&me, &claims, &cache_a, &pending)
        .set(
            "p-aaaaaaaaaa",
            &SetItem {
                status: Some("todo".into()),
                ..Default::default()
            },
            &WriteOpts::default(),
        )
        .unwrap();
    assert_eq!(
        other.show("p-aaaaaaaaaa").unwrap()["status"],
        "todo",
        "the second session folds only the tail"
    );
}

#[test]
fn stale_base_refused() {
    let scene = Scene::new("stale");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            ceiling: Some("plan".into()),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    let refused = door
        .set(
            "p-aaaaaaaaaa",
            &SetItem {
                ceiling: Some("execute".into()),
                ..Default::default()
            },
            &WriteOpts {
                base: Some("not-the-last-key".into()),
                key: None,
            },
        )
        .unwrap_err();
    assert_eq!(refused.code, "stale-base-version");
    assert_eq!(door.show("p-aaaaaaaaaa").unwrap()["ceiling"], "plan");
}

#[test]
fn replayed_key_refused() {
    let scene = Scene::new("replay-key");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    let opts = WriteOpts {
        base: None,
        key: Some("once".into()),
    };
    door.link(
        "p-aaaaaaaaaa",
        "source",
        "n",
        &LinkOp::Add { evidence: None },
        &opts,
    )
    .unwrap();
    let refused = door
        .link(
            "p-aaaaaaaaaa",
            "source",
            "n",
            &LinkOp::Add { evidence: None },
            &opts,
        )
        .unwrap_err();
    assert_eq!(refused.code, "replayed-key");
}

/// A log that refuses one append when the count of appends it still lets through reaches zero.
struct FailingLog {
    inner: MemoryLog,
    lets_through: Mutex<Option<usize>>,
}

impl ItemLog for FailingLog {
    fn append_all_onto(
        &self,
        _: &mut View,
        _: &[Event],
        _: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal> {
        Err(Refusal::new("store-append-failed"))
    }
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        let mut armed = self.lets_through.lock().unwrap();
        match *armed {
            Some(0) => {
                *armed = None;
                return Err(Refusal::new("store-open-failed"));
            }
            Some(n) => *armed = Some(n - 1),
            None => {}
        }
        drop(armed);
        self.inner.append(event)
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        self.inner.read_since(sequence)
    }
}

#[test]
fn a_multi_part_set_retried_under_one_key_after_a_failed_part_writes_the_rest_and_nothing_twice() {
    let scene = Scene::new("retry-parts");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let log = FailingLog {
        inner: MemoryLog::default(),
        lets_through: Mutex::new(None),
    };
    let door = Door {
        log: &log,
        caller: &me,
        registry: &scene.registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    // Two parts (a ceiling, a goal rank); the second append fails once, after part 0 is recorded.
    let what = SetItem {
        ceiling: Some("plan".into()),
        goal_rank: Some(2),
        ..Default::default()
    };
    let opts = WriteOpts {
        base: None,
        key: Some("retry".into()),
    };
    *log.lets_through.lock().unwrap() = Some(1);
    door.set("p-aaaaaaaaaa", &what, &opts)
        .expect_err("part 1 fails to append");
    let view = door.view().unwrap();
    assert_eq!(view.items["p-aaaaaaaaaa"].ceiling.as_deref(), Some("plan"));
    assert_eq!(view.items["p-aaaaaaaaaa"].goal_rank, None);

    let answer = door.set("p-aaaaaaaaaa", &what, &opts).unwrap();
    assert_eq!(
        answer["versions"],
        serde_json::json!(["retry#1"]),
        "only the part not yet recorded is written, and its key is the new version"
    );
    let view = door.view().unwrap();
    assert_eq!(view.items["p-aaaaaaaaaa"].goal_rank, Some(2));
    assert_eq!(view.version("p-aaaaaaaaaa"), "retry#1");
    let keys: Vec<String> = log
        .read_since(0)
        .unwrap()
        .iter()
        .map(|(_, e)| e.envelope().idempotency_key.clone())
        .collect();
    assert_eq!(keys.len(), 3, "created, part 0 and part 1, nothing twice");
    assert_eq!(&keys[1..], ["retry", "retry#1"]);
    assert_eq!(
        door.set("p-aaaaaaaaaa", &what, &opts).unwrap_err().code,
        "replayed-key",
        "a retry with nothing left to write is a replay"
    );
}

#[test]
fn a_layer_c_and_a_date_set_without_a_status_write_both_facts() {
    let scene = Scene::new("layer-c-and-date");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    let item = door.view().unwrap().items["p-aaaaaaaaaa"].clone();
    use fgos_work_item::Registry;
    let layer_c = scene
        .registry
        .domain("coding")
        .unwrap()
        .default_layer_c(&item.work_type, &item.status);
    let before = scene.log.read_since(0).unwrap().len();
    door.set(
        "p-aaaaaaaaaa",
        &SetItem {
            status_c: Some(layer_c.clone()),
            not_before: Some("2026-12-31".into()),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    let after = door.view().unwrap();
    let item = &after.items["p-aaaaaaaaaa"];
    assert_eq!(item.status_c.as_deref(), Some(layer_c.as_str()));
    assert_eq!(item.not_before.as_deref(), Some("2026-12-31"));
    assert_eq!(
        scene.log.read_since(0).unwrap().len() - before,
        2,
        "a layer-c event and a facts event"
    );
}

#[test]
fn a_row_goes_to_done_only_with_a_closing_plan_and_the_reason_names_that_plan() {
    let scene = Scene::new("plan-closed");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    let done = |closed_by_plan: Option<&str>, reason: Option<&str>| SetItem {
        status: Some("done".into()),
        reason: reason.map(str::to_owned),
        closed_by_plan: closed_by_plan.map(str::to_owned),
        ..Default::default()
    };

    let refusal = door
        .set("p-aaaaaaaaaa", &done(None, None), &WriteOpts::default())
        .unwrap_err();
    assert_eq!(refusal.code, "transition-not-allowed");
    assert_eq!(refusal.carries["condition"], "plan-closed");
    assert_ne!(
        door.show("p-aaaaaaaaaa").unwrap()["status"],
        "done",
        "a refused close leaves the row as it was"
    );

    door.set(
        "p-aaaaaaaaaa",
        &done(Some("261215-0000-closer"), None),
        &WriteOpts::default(),
    )
    .unwrap();
    let shown = door.show("p-aaaaaaaaaa").unwrap();
    assert_eq!(shown["status"], "done");
    let events = scene.log.read_since(0).unwrap();
    let reason = events.iter().find_map(|(_, e)| match e {
        Event::StatusSet(s) if s.status == "done" => s.reason.clone(),
        _ => None,
    });
    assert_eq!(reason.as_deref(), Some("closed by plan:261215-0000-closer"));
}

#[test]
fn value_facts_are_set_with_evidence_shown_and_corrected_by_a_later_set() {
    use fgos_work_item::model::value::{Fact, ValueFacts};
    let scene = Scene::new("value-facts");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.add(&row("p-rrrrrrrrrr"), &WriteOpts::default())
        .unwrap();
    let fact = |value: &str, evidence: &str| {
        Some(Fact {
            value: value.into(),
            evidence: evidence.into(),
            source: "set".into(),
        })
    };
    let set = |value: ValueFacts| SetItem {
        value: Some(value),
        ..Default::default()
    };
    let refused = door
        .set(
            "p-rrrrrrrrrr",
            &set(ValueFacts {
                tier: fact("dod", ""),
                ..Default::default()
            }),
            &WriteOpts::default(),
        )
        .unwrap_err();
    assert_eq!(refused.code, "value-fact-evidence-required");
    door.set(
        "p-rrrrrrrrrr",
        &set(ValueFacts {
            tier: fact("dod", "first read"),
            effort: fact("M", "two files"),
            ..Default::default()
        }),
        &WriteOpts::default(),
    )
    .unwrap();
    door.set(
        "p-rrrrrrrrrr",
        &set(ValueFacts {
            tier: fact("ship-faster", "the owner said so"),
            ..Default::default()
        }),
        &WriteOpts::default(),
    )
    .unwrap();
    let shown = door.show("p-rrrrrrrrrr").unwrap();
    assert_eq!(shown["value"]["tier"]["value"], "ship-faster");
    assert_eq!(shown["value"]["tier"]["evidence"], "the owner said so");
    assert_eq!(shown["value"]["tier"]["source"], "set");
    assert_eq!(shown["value"]["effort"]["value"], "M");
    let no_goal = door
        .set(
            "p-rrrrrrrrrr",
            &set(ValueFacts {
                done_when_facet: Some(Some("proof".into())),
                ..Default::default()
            }),
            &WriteOpts::default(),
        )
        .unwrap_err();
    assert_eq!(no_goal.code, "facet-needs-goal");

    // The same write as the real argv names it: `--fact-source decide` is the stored source, and a later set
    // without the flag corrects the fact and its source.
    let set_from_argv = |flags: &[&str]| {
        let args: Vec<std::ffi::OsString> = ["backlog", "set", "p-rrrrrrrrrr"]
            .iter()
            .chain(flags)
            .map(std::ffi::OsString::from)
            .collect();
        let call = portfolio::project_backlog_request(&args, PathBuf::from("."), None)
            .unwrap()
            .door
            .unwrap();
        door.set(
            "p-rrrrrrrrrr",
            &set(call.value.unwrap()),
            &WriteOpts::default(),
        )
        .unwrap();
        door.show("p-rrrrrrrrrr").unwrap()["value"]["tier"].clone()
    };
    let decided = set_from_argv(&[
        "--tier",
        "polish",
        "--evidence",
        "the model",
        "--fact-source",
        "decide",
    ]);
    assert_eq!(
        (&decided["value"], &decided["source"]),
        (&"polish".into(), &"decide".into())
    );
    let corrected = set_from_argv(&["--tier", "dod", "--evidence", "read again"]);
    assert_eq!(
        (&corrected["value"], &corrected["source"]),
        (&"dod".into(), &"set".into())
    );
}

#[test]
fn an_add_with_a_value_block_records_the_facts_with_the_row_and_a_refused_fact_records_nothing() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_ADD_VALUE";
    if in_child_process(
        "an_add_with_a_value_block_records_the_facts_with_the_row_and_a_refused_fact_records_nothing",
        CHILD,
    ) {
        return;
    }
    use serde_json::json;

    let scene = Scene::with_store("add-value");
    let shipped = || Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let env = portfolio::BacklogAddEnv {
        hold: Arc::new(backlog_host::hold_add),
        record: Arc::new(move |root, row, caller| {
            backlog_host::record_row(root, shipped, row, caller)
        }),
        near: Arc::new(|_, _, _, _, _| Err("off in this test".to_owned())),
        recorded: Arc::new(backlog_host::recorded_rows),
    };
    let add = |title: &str, value: Option<Value>| {
        let mut input = json!({
            "title": title, "why": "w", "doneWhen": "d", "notes": "n", "area": "supervision",
        });
        if let Some(value) = value {
            input["value"] = value;
        }
        let caller = portfolio::AddCaller {
            persona: "lead".into(),
            handle: "sam".into(),
            writer: "m1/sam".into(),
            machine: "m1".into(),
            is_agent: false,
        };
        portfolio::add_backlog_row(
            &scene.project,
            input.to_string().as_bytes(),
            || Ok(caller),
            &env,
            "2026-12-22",
        )
    };
    let events = || {
        backlog_host::StoreItemLog::open(&scene.project, "reader")
            .unwrap()
            .read_since(0)
            .unwrap()
    };
    let facts_of = |answer: &Value| {
        let view = fgos_work_item::model::view::View::fold_converging(events());
        let id = answer["id"].as_str().unwrap();
        assert_eq!(answer["version"], view.version(id), "the last event's key");
        serde_json::to_value(&view.items[id]).unwrap()["value"].clone()
    };
    let fact = |value: &str| json!({ "value": value, "evidence": "read at intake" });
    let held =
        |value: &str| json!({ "value": value, "evidence": "read at intake", "source": "set" });

    let full = add(
        "All four",
        Some(json!({
            "mission": fact("project"), "tier": fact("dod"),
            "effort": fact("M"), "risk": fact("low"),
        })),
    )
    .unwrap();
    let shown = facts_of(&full);
    assert_eq!(shown["mission"], held("project"));
    assert_eq!(shown["tier"], held("dod"));
    assert_eq!(shown["effort"], held("M"));
    assert_eq!(shown["risk"], held("low"));
    assert_eq!(events().len(), 2, "the created event and one facts event");

    let one = add("Only a tier", Some(json!({ "tier": fact("polish") }))).unwrap();
    let shown = facts_of(&one);
    assert_eq!(shown["tier"], held("polish"));
    for absent in ["mission", "effort", "risk"] {
        assert!(shown[absent].is_null(), "{absent}: {shown}");
    }

    let before = events().len();
    add("No block", None).unwrap();
    assert_eq!(events().len(), before + 1, "without the block: one event");

    let pending = PendingFileStore::under(&scene.project);
    let (recorded, files) = (events().len(), pending.list().unwrap().len());
    for (value, code) in [
        (json!({ "tier": fact("urgent") }), "value-fact-unknown"),
        (
            json!({ "mission": fact("self"), "risk": { "value": "low", "evidence": " " } }),
            "value-fact-evidence-required",
        ),
        (
            json!({ "risk": { "value": "low" } }),
            "value-fact-evidence-required",
        ),
        (
            json!({ "tier": { "evidence": "read at intake" } }),
            "value-fact-unknown",
        ),
        (json!({ "domain": fact("coding") }), "input-invalid"),
        (
            json!({ "tier": { "value": "dod", "evidence": "e", "note": "n" } }),
            "input-invalid",
        ),
        (
            json!({ "tier": { "value": "dod", "evidence": "e", "source": "decide" } }),
            "input-invalid",
        ),
        (json!({ "tier": "dod" }), "input-invalid"),
        (json!("dod"), "input-invalid"),
    ] {
        let refused = add("Refused", Some(value.clone())).unwrap_err();
        assert_eq!(refused.code, code, "{value}");
        let category = CategorisedRefusal::from(refused).category;
        assert_eq!(category, "validation", "{value}");
    }
    assert_eq!(events().len(), recorded, "a refused add records no row");
    assert_eq!(pending.list().unwrap().len(), files, "and no row file");

    // The facts append fails after the row is recorded: the row stays, and the refusal names it.
    let half = Scene::new("add-value-half");
    let (me, claims, pending) = (
        who("m1", false),
        half.claims(),
        PendingFileStore::under(&half.project),
    );
    let log = OneAppendLog::default();
    let door = Door {
        log: &log,
        caller: &me,
        registry: &half.registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    let mut new_row = row("p-aaaaaaaaaa");
    new_row.value = Some(ValueFacts {
        tier: Some(Fact {
            value: "dod".into(),
            evidence: "read at intake".into(),
            source: "set".into(),
        }),
        ..Default::default()
    });
    let refused = door.add(&new_row, &WriteOpts::default()).unwrap_err();
    assert_eq!(refused.code, "store-append-failed");
    let carried = format!("{refused:?}");
    assert!(carried.contains("p-aaaaaaaaaa"), "{carried}");
    assert!(door.view().unwrap().items.contains_key("p-aaaaaaaaaa"));
    assert!(pending.list().unwrap().is_empty(), "and no row file");
}

/// A log that takes one event and fails every later append.
#[derive(Default)]
struct OneAppendLog(MemoryLog);

impl ItemLog for OneAppendLog {
    fn append_all_onto(
        &self,
        _: &mut View,
        _: &[Event],
        _: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal> {
        Err(Refusal::new("store-append-failed"))
    }
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        if !self.0.read_since(0)?.is_empty() {
            return Err(Refusal::new("store-append-failed"));
        }
        self.0.append(event)
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        self.0.read_since(sequence)
    }
}

// Criterion 1 (wiring): `ready` and `order` are the one value order, each row with its reasons on one line.
#[test]
fn ready_and_order_give_the_same_relative_order_and_print_reasons_and_a_lens_changes_only_the_order(
) {
    use fgos_work_item::model::value::{Fact, ValueFacts};
    let scene = Scene::new("value-order");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let ids = ["p-aaaaaaaaaa", "p-bbbbbbbbbb", "p-cccccccccc"];
    for (n, id) in ids.iter().enumerate() {
        door.add(&row(id), &WriteOpts::default()).unwrap();
        door.set(
            id,
            &SetItem {
                status: Some("todo".into()),
                // The later rows are the better tier, so the order is not the creation order.
                value: Some(ValueFacts {
                    tier: Some(Fact {
                        value: ["polish", "dod", "ship-faster"][n].into(),
                        evidence: "test".into(),
                        source: "set".into(),
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            },
            &WriteOpts::default(),
        )
        .unwrap();
    }
    let ready = door
        .query_ordered("ready", &LensQuery::default(), &|_| LensInputs::default())
        .unwrap();
    let order = door
        .query_ordered("order", &LensQuery::default(), &|_| LensInputs::default())
        .unwrap();
    let ready_ids: Vec<&str> = ready["ready"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let order_ids: Vec<&str> = order["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ready_ids,
        vec!["p-cccccccccc", "p-bbbbbbbbbb", "p-aaaaaaaaaa"]
    );
    assert_eq!(order_ids, ready_ids);
    for item in order["items"].as_array().unwrap() {
        let line = item["line"].as_str().unwrap();
        assert!(line.contains("tier ") && line.contains("age "), "{line}");
        assert!(item["vector"]["tier"].is_string());
    }
    assert_eq!(order["lens"], "owner");
    // The agent lens reads the same vectors in the order it is given, and filters narrow without reordering.
    let by_age = door
        .query_ordered(
            "order",
            &LensQuery {
                criteria: Some(vec!["age".into()]),
                ..Default::default()
            },
            &|_| LensInputs::default(),
        )
        .unwrap();
    assert_eq!(by_age["items"][0]["id"], "p-aaaaaaaaaa");
    let none = door
        .query_ordered(
            "order",
            &LensQuery {
                area: Some("no-such-area".into()),
                ..Default::default()
            },
            &|_| LensInputs::default(),
        )
        .unwrap();
    assert!(none["items"].as_array().unwrap().is_empty());
    let unknown = door
        .query_ordered(
            "order",
            &LensQuery {
                criteria: Some(vec!["vibes".into()]),
                ..Default::default()
            },
            &|_| LensInputs::default(),
        )
        .unwrap_err();
    assert_eq!(unknown.code, "unknown-criterion");
}

// Criterion 9 (VO-D5): a take the order does not advise records advice, choice and why; the advised take, an advance
// and a release record none.
#[test]
fn a_take_other_than_the_advised_one_needs_a_why_and_records_it_and_an_advance_records_none() {
    let scene = Scene::new("deviation");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    for (id, tier) in [("p-aaaaaaaaaa", "dod"), ("p-bbbbbbbbbb", "ship-faster")] {
        door.add(&row(id), &WriteOpts::default()).unwrap();
        let tier = fgos_work_item::model::value::Fact {
            value: tier.into(),
            evidence: "test".into(),
            source: "set".into(),
        };
        door.set(
            id,
            &SetItem {
                status: Some("todo".into()),
                ceiling: Some("execute".into()),
                value: Some(fgos_work_item::model::value::ValueFacts {
                    tier: Some(tier),
                    ..Default::default()
                }),
                ..Default::default()
            },
            &WriteOpts::default(),
        )
        .unwrap();
    }
    let none = |_: &fgos_work_item::model::view::View| LensInputs::default();
    let advise = |answered: &[&str], why: Option<&str>| {
        let answered: Vec<String> = answered.iter().map(|s| s.to_string()).collect();
        door.claim_deviation(PLAN, &answered, why, &none)
    };
    // The better tier is advised: taking it records nothing, taking the other asks for a reason first.
    assert_eq!(advise(&["p-bbbbbbbbbb"], None).unwrap(), None);
    let refused = advise(&["p-aaaaaaaaaa"], None).unwrap_err();
    assert_eq!(refused.code, "deviation-why-required");
    assert_eq!(refused.carries["advised"], "p-bbbbbbbbbb");
    let deviation = advise(&["p-aaaaaaaaaa"], Some("the owner asked for it"))
        .unwrap()
        .unwrap();
    assert_eq!(
        (deviation.advised.as_str(), deviation.chosen.as_str()),
        ("p-bbbbbbbbbb", "p-aaaaaaaaaa")
    );
    door.claim(PLAN, "lead", None, Some(deviation), &WriteOpts::default())
        .unwrap();
    door.claim(PLAN, "second", None, None, &WriteOpts::default())
        .unwrap_err();
    let listed = door.deviations(None).unwrap();
    assert_eq!(listed["deviations"].as_array().unwrap().len(), 1);
    assert_eq!(listed["deviations"][0]["why"], "the owner asked for it");
    assert_eq!(listed["deviations"][0]["chosen"], "p-aaaaaaaaaa");
    assert!(door.deviations(Some("9999")).unwrap()["deviations"]
        .as_array()
        .unwrap()
        .is_empty());
    // A successor take records no deviation of its own.
    door.advance(PLAN, "next", "", &WriteOpts::default())
        .unwrap();
    assert_eq!(
        door.deviations(None).unwrap()["deviations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn goal_list_round_trip() {
    let scene = Scene::new("goals");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let mut goal = row("p-gggggggggg");
    goal.work_type = "goal".into();
    door.add(&goal, &WriteOpts::default()).unwrap();
    door.set(
        "p-gggggggggg",
        &SetItem {
            goal_rank: Some(1),
            reviewed: Some("2026-12-10".into()),
            active: Some(true),
            ..Default::default()
        },
        &WriteOpts::default(),
    )
    .unwrap();
    let goals = door.query("goals", None, &[]).unwrap();
    assert_eq!(goals["goals"][0]["id"], "p-gggggggggg");
    assert_eq!(goals["goals"][0]["goalRank"], 1);
    assert_eq!(goals["goals"][0]["active"], true);

    // A row names its goal; only a goal item is accepted, and `query goal` then lists the row.
    door.add(&row("p-rrrrrrrrrr"), &WriteOpts::default())
        .unwrap();
    let serve = |goal: &str| SetItem {
        goal: Some(goal.into()),
        ..Default::default()
    };
    assert_eq!(
        door.set(
            "p-rrrrrrrrrr",
            &serve("p-rrrrrrrrrr"),
            &WriteOpts::default()
        )
        .unwrap_err()
        .code,
        "not-a-goal"
    );
    door.set(
        "p-rrrrrrrrrr",
        &serve("p-gggggggggg"),
        &WriteOpts::default(),
    )
    .unwrap();
    let scope = door.query("goal", Some("p-gggggggggg"), &[]).unwrap();
    assert!(scope["scope"].to_string().contains("p-rrrrrrrrrr"));
    door.set("p-rrrrrrrrrr", &serve(""), &WriteOpts::default())
        .unwrap();
    assert_eq!(door.view().unwrap().items["p-rrrrrrrrrr"].goal, None);

    // A goal names a strategic theme from the list the host read; an unknown one and a non-goal are refused.
    let theme = |id: &str, ids: Option<Vec<String>>| SetItem {
        strategic_theme: Some(id.into()),
        strategic_theme_ids: ids,
        ..Default::default()
    };
    let known = Some(vec!["GA".to_string(), "GB".to_string()]);
    let refused =
        |id: &str, what: SetItem| door.set(id, &what, &WriteOpts::default()).unwrap_err().code;
    assert_eq!(
        refused("p-gggggggggg", theme("GZ", known.clone())),
        "strategic-theme-unknown"
    );
    assert_eq!(
        refused("p-gggggggggg", theme("GB", None)),
        "strategic-theme-unknown"
    );
    assert_eq!(
        refused("p-rrrrrrrrrr", theme("GB", known.clone())),
        "not-a-goal"
    );
    door.set("p-gggggggggg", &theme("GB", known), &WriteOpts::default())
        .unwrap();
    let themes = vec!["GA".to_string(), "GB".to_string()];
    let goals = door.query("goals", None, &themes).unwrap();
    assert_eq!(goals["goals"][0]["strategicTheme"], "GB");
    assert_eq!(
        goals["strategicThemesWithoutGoal"],
        serde_json::json!(["GA"])
    );
    assert_eq!(goals["withoutStrategicTheme"], serde_json::json!([]));
}

#[test]
fn a_proposed_edge_changes_nothing_until_accepted_and_goes_stale_when_a_title_moves() {
    let scene = Scene::new("proposed-edge");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let (first, second) = ("p-aaaaaaaaaa", "p-bbbbbbbbbb");
    for id in [first, second] {
        door.add(&row(id), &WriteOpts::default()).unwrap();
        let todo = SetItem {
            status: Some("todo".into()),
            ..Default::default()
        };
        door.set(id, &todo, &WriteOpts::default()).unwrap();
    }
    let ready = |door: &Door| {
        door.query_ordered("ready", &LensQuery::default(), &|_| LensInputs::default())
            .unwrap()["ready"]
            .clone()
    };
    let before = ready(&door);
    let propose = LinkOp::Propose {
        evidence: "the text names it".into(),
    };
    door.link(second, "waitsFor", first, &propose, &WriteOpts::default())
        .unwrap();
    assert_eq!(ready(&door), before, "a proposed edge blocks nothing");
    let shown = door.show(second).unwrap();
    assert_eq!(
        shown["links"]["proposed"][0]["evidence"],
        "the text names it"
    );
    assert_eq!(shown["links"]["proposed"][0]["stale"], false);

    // A title edit reaches the record as a facts event (the `set` verb has no title flag), written as the importer does.
    let version = door.show(first).unwrap()["version"]
        .as_str()
        .unwrap()
        .to_owned();
    scene
        .log
        .append(&Event::FactsSet(fgos_work_item::model::event::FactsSet {
            host: None,
            prefer_host: None,
            id: first.into(),
            title: Some("A different title".into()),
            text: None,
            note_append: None,
            copied: false,
            domain: None,
            work_type: None,
            priority: None,
            area: None,
            park_reason: None,
            not_before: None,
            waiting_on: None,
            value: None,
            intent: None,
            envelope: fgos_work_item::model::event::Envelope {
                writer: fgos_work_item::model::event::Writer {
                    kind: None,
                    session_id: None,
                    handle: "sam".into(),
                    roles: vec![],
                    persona: None,
                    pane: None,
                    machine: "m1".into(),
                    author: None,
                    commit: None,
                },
                base_version: version,
                idempotency_key: "retitle".into(),
                at: "2026-12-20T00:00:00Z".into(),
                claim_epoch: None,
            },
        }))
        .unwrap();
    let shown = door.show(second).unwrap();
    assert_eq!(shown["links"]["proposed"][0]["stale"], true);

    let accept = door.link(
        first,
        "waitsFor",
        second,
        &LinkOp::Accept,
        &WriteOpts::default(),
    );
    assert_eq!(accept.unwrap_err().code, "not-proposed");
    door.link(
        second,
        "waitsFor",
        first,
        &LinkOp::Accept,
        &WriteOpts::default(),
    )
    .unwrap();
    let after = ready(&door);
    assert!(
        !after.as_array().unwrap().contains(&Value::from(second)),
        "{after}"
    );
    let shown = door.show(second).unwrap();
    assert_eq!(shown["links"]["waitsFor"][0], first);
    assert!(shown["links"].get("proposed").is_none());
}

#[test]
fn query_suggest_answers_candidate_edges_and_writes_no_event() {
    let scene = Scene::new("suggest");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    for id in ["p-aaaaaaaaaa", "p-bbbbbbbbbb"] {
        door.add(&row(id), &WriteOpts::default()).unwrap();
    }
    let texts = std::collections::BTreeMap::from([(
        "p-bbbbbbbbbb".to_owned(),
        "This waits for p-aaaaaaaaaa".to_owned(),
    )]);
    let events = scene.log.read_since(0).unwrap().len();
    let answer = door.suggest(&texts, Some("p-bbbbbbbbbb")).unwrap();
    let first = &answer["suggestions"][0];
    assert_eq!(first["to"], "p-aaaaaaaaaa", "{answer}");
    assert_eq!(first["relation"], "dependsOn");
    assert_eq!(first["blocking"], true);
    assert_eq!(
        scene.log.read_since(0).unwrap().len(),
        events,
        "a read writes nothing"
    );
    assert_eq!(
        door.suggest(&texts, Some("p-gone")).unwrap_err().code,
        "unknown-item"
    );
}

#[test]
fn query_health_reads_the_graph_numbers_and_writes_no_event() {
    let scene = Scene::new("health");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let (first, second) = ("p-aaaaaaaaaa", "p-bbbbbbbbbb");
    for id in [first, second] {
        door.add(&row(id), &WriteOpts::default()).unwrap();
    }
    let propose = LinkOp::Propose {
        evidence: "the text names it".into(),
    };
    door.link(second, "dependsOn", first, &propose, &WriteOpts::default())
        .unwrap();
    let events = scene.log.read_since(0).unwrap().len();
    let health = door.query("health", None, &[]).unwrap()["health"].clone();
    assert_eq!(health["openRows"], 2, "{health}");
    assert_eq!(
        health["rowsWithNoEdge"], 2,
        "a proposed edge is no edge: {health}"
    );
    assert_eq!(health["proposedWaiting"], 1);
    assert_eq!(health["staleProposed"], 0);
    assert_eq!(
        scene.log.read_since(0).unwrap().len(),
        events,
        "a read writes nothing"
    );
}

#[test]
fn add_makes_no_commit() {
    let scene = Scene::new("add");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let (cache_a, cache_b) = (scene.base.join("a.json"), scene.base.join("b.json"));
    let head = scene.head();
    let out = scene
        .door(&me, &claims, &cache_a, &pending)
        .add(&row("p-aaaaaaaaaa"), &WriteOpts::default())
        .unwrap();
    assert_eq!(out["id"], "p-aaaaaaaaaa");
    assert_eq!(scene.head(), head, "no new commit on main");
    assert!(
        !scene
            .project
            .join("plans/backlog/p-aaaaaaaaaa-a-row.md")
            .exists(),
        "no row file in the working tree"
    );
    let shown = scene
        .door(&me, &claims, &cache_b, &pending)
        .show("p-aaaaaaaaaa")
        .unwrap();
    assert_eq!(
        shown["title"], "A row",
        "the row is visible to a second session"
    );
    let text = scene.log.text_row("p-aaaaaaaaaa").unwrap();
    assert_eq!(
        text.why.as_deref(),
        Some("because"),
        "the record holds its text"
    );
    assert!(pending.list().unwrap().is_empty(), "no pending file");
}

#[test]
fn artifact_fact_write_makes_no_commit() {
    let scene = Scene::new("artifact");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let head = scene.head();
    door.set_artifact(PLAN, "ready", None, None, &WriteOpts::default())
        .unwrap();
    door.set_artifact(
        "discussion:ds-abc",
        "settled",
        None,
        None,
        &WriteOpts::default(),
    )
    .unwrap();
    assert_eq!(scene.head(), head);
    assert_eq!(git(&scene.project, &["status", "--porcelain"]), "");
    assert_eq!(door.show(PLAN).unwrap()["status"], "ready");
    let refused = door
        .set_artifact(PLAN, "running", None, None, &WriteOpts::default())
        .unwrap_err();
    assert_eq!(
        refused.code, "claim-not-held",
        "a plan runs only under a claim"
    );
}

#[test]
fn a_plan_set_ready_by_the_holder_of_its_claim_releases_that_claim() {
    let scene = Scene::new("ready-releases");
    let (holder, other, claims, pending) = (
        who("m1", true),
        Who(CallerInfo {
            handle: "kim".into(),
            roles: vec!["secretary".into()],
            machine: "m1".into(),
            is_agent: true,
        }),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let by_holder = scene.door(&holder, &claims, &cache, &pending);
    let by_other = scene.door(&other, &claims, &cache, &pending);
    by_holder
        .claim(PLAN, "lead:S6A", None, None, &WriteOpts::default())
        .unwrap();

    by_other
        .set_artifact(PLAN, "ready", None, None, &WriteOpts::default())
        .unwrap();
    assert!(
        claims.read_holder(PLAN).unwrap().is_some(),
        "a ready set by another writer leaves the claim held"
    );

    by_holder
        .set_artifact(PLAN, "draft", None, None, &WriteOpts::default())
        .unwrap();
    by_holder
        .set_artifact(PLAN, "ready", None, None, &WriteOpts::default())
        .unwrap();
    assert!(
        claims.read_holder(PLAN).unwrap().is_none(),
        "the holder's ready deleted the claim ref"
    );
    let shown = by_holder.show(PLAN).unwrap();
    assert_eq!(shown["status"], "ready");
    assert!(
        by_holder.view().unwrap().artifacts[PLAN].claim.is_none(),
        "the view folds the release"
    );
    by_holder
        .claim(PLAN, "lead:next", None, None, &WriteOpts::default())
        .expect("admission can take a fresh claim");
}

#[test]
fn a_plan_that_goes_done_or_withdrawn_releases_the_claim_this_machine_holds_whoever_writes_it() {
    for (status, other_writer) in [("done", false), ("withdrawn", false), ("done", true)] {
        let scene = Scene::new(&format!("closing-releases-{status}-{other_writer}"));
        let (holder, other, claims, pending) = (
            who("m1", true),
            Who(CallerInfo {
                handle: "kim".into(),
                roles: vec!["secretary".into()],
                machine: "m1".into(),
                is_agent: true,
            }),
            scene.claims(),
            PendingFileStore::under(&scene.project),
        );
        let cache = scene.base.join("c.json");
        let by_holder = scene.door(&holder, &claims, &cache, &pending);
        let by_other = scene.door(&other, &claims, &cache, &pending);
        by_holder
            .claim(PLAN, "lead", None, None, &WriteOpts::default())
            .unwrap();
        by_holder
            .set_artifact(PLAN, "running", None, None, &WriteOpts::default())
            .unwrap();
        let closer = if other_writer { &by_other } else { &by_holder };
        closer
            .set_artifact(PLAN, status, Some("closed"), None, &WriteOpts::default())
            .unwrap();
        assert!(
            claims.read_holder(PLAN).unwrap().is_none(),
            "{status}: the claim ref is gone"
        );
        assert!(
            by_holder.view().unwrap().artifacts[PLAN].claim.is_none(),
            "{status}: the view folds the release"
        );
    }
}

#[test]
fn a_signed_claim_ref_carries_handle_and_epoch_and_a_forged_or_legacy_ref_is_judged_on_read() {
    let scene = Scene::new("signed-claims");
    let reference = "refs/fgos/claims/plan/261201-0000-example";
    let open = |machine: &str| {
        GitClaims::open(
            &scene.project,
            &machine_state(&scene.base, machine),
            machine,
            machine,
        )
        .unwrap()
        .with_handle("sam")
    };
    let (m1, m2) = (open("m1"), open("m2"));
    let made = m1.create(PLAN, "lead", "m1", "base").unwrap();
    assert_eq!((made.epoch, made.handle.as_str()), (1, "sam"));
    let message = git(&scene.remote, &["show", "-s", "--format=%B", reference]);
    let doc: Value = serde_json::from_str(&message).unwrap();
    assert_eq!(doc["epoch"], 1);
    assert_eq!(doc["handle"], "sam");
    assert_eq!(doc["sig"]["machineId"], "m1");
    // Another machine reads it: the signature holds and names the host.
    let read = m2.read_holder(PLAN).unwrap().unwrap();
    assert_eq!((read.host.as_str(), read.epoch), ("m1", 1));
    // The claim's id is the commit that made it.
    assert_eq!(made.id, git(&scene.remote, &["rev-parse", reference]));
    assert_eq!(read.id, made.id);
    // An advance by the same machine keeps the epoch and the claim.
    let next = m1.advance(PLAN, "successor", "base-2").unwrap();
    assert_eq!((next.epoch, next.id.as_str()), (1, made.id.as_str()));
    assert_ne!(git(&scene.remote, &["rev-parse", reference]), made.id);
    let moved = m1.handoff(PLAN, "successor", "m2").unwrap();
    assert_eq!((moved.epoch, moved.id.as_str()), (2, made.id.as_str()));
    let back = m2.handoff(PLAN, "successor", "m1").unwrap();
    assert_eq!(back.id, made.id);
    // Claimed again after a release, the epoch starts over and the id does not repeat.
    m1.delete(PLAN, "successor").unwrap();
    let again = m1.create(PLAN, "lead", "m1", "base").unwrap();
    assert_eq!(again.epoch, 1);
    assert_ne!(again.id, made.id);

    // Publish a ref commit by hand, forced over the claim: `message` is its whole text.
    let publish = |message: &str| {
        let tree = git(&scene.project, &["hash-object", "-t", "tree", "/dev/null"]);
        let commit = git(&scene.project, &["commit-tree", &tree, "-m", message]);
        git(
            &scene.project,
            &[
                "push",
                "-q",
                "--force",
                "origin",
                &format!("{commit}:{reference}"),
            ],
        );
    };
    // Changing a signed field breaks the signature.
    let mut forged: Value = serde_json::from_str(&git(
        &scene.remote,
        &["show", "-s", "--format=%B", reference],
    ))
    .unwrap();
    forged["holder"] = "intruder".into();
    publish(&forged.to_string());
    assert_eq!(
        m2.read_holder(PLAN).unwrap_err().code,
        "claim-signature-invalid"
    );
    // A signature by m1 on a ref that names m2 as its host is refused too.
    let mut other_host = forged.clone();
    other_host["holder"] = "successor".into();
    other_host["host"] = "m2".into();
    publish(&other_host.to_string());
    assert_eq!(
        m1.read_holder(PLAN).unwrap_err().code,
        "claim-signature-invalid"
    );
    // A ref written before signatures has no epoch, handle or signature: it reads as epoch 0 and still works.
    publish(
        r#"{"holder":"lead","host":"m1","base":"old","at":"2026-01-01T00:00:00Z","nonce":"x"}"#,
    );
    let legacy = m2.read_holder(PLAN).unwrap().unwrap();
    assert_eq!((legacy.epoch, legacy.handle.as_str()), (0, ""));
    let advanced = m1.advance(PLAN, "lead", "new").unwrap();
    assert_eq!(advanced.epoch, 0, "an advance keeps even the legacy epoch");
    m1.delete(PLAN, "lead").unwrap();
}

#[test]
fn presence_refs_round_trip_through_origin_between_two_machines_and_a_retirement_replaces_one() {
    use fgos_identity::presence::{Found, PresenceDoor, PresenceRecord};
    let scene = Scene::new("presence");
    let clone = |name: &str| {
        let dir = scene.base.join(name);
        git(
            &scene.base,
            &[
                "clone",
                "-q",
                scene.remote.to_str().unwrap(),
                dir.to_str().unwrap(),
            ],
        );
        fixture_fence(&dir);
        dir
    };
    let (c1, c2) = (clone("c1"), clone("c2"));
    let (s1, s2) = (
        machine_state(&scene.base, "m1"),
        machine_state(&scene.base, "m2"),
    );
    let (one, two) = (
        presence::OriginPresence::at(c1, s1.clone()),
        presence::OriginPresence::at(c2, s2.clone()),
    );
    let ask = |door: &presence::OriginPresence, machine: &str| {
        door.read(&[machine.to_owned()]).unwrap().remove(0)
    };
    assert_eq!(
        ask(&two, "m1"),
        Found::Absent,
        "a machine never seen has no presence"
    );
    one.heartbeat("one", None).unwrap();
    one.heartbeat("one", None).unwrap();
    let Found::Record(seen) = ask(&two, "m1") else {
        panic!("m2 reads m1's presence")
    };
    assert_eq!((seen.machine.as_str(), seen.seq), ("m1", 2));
    // m2 retires m1: its marker goes where m1's presence was, one past m1's last sequence.
    let marker = PresenceRecord::retirement(&s2, "m1", seen.seq + 1, "gone").unwrap();
    two.publish(&marker).unwrap();
    let Found::Record(after) = ask(&one, "m1") else {
        panic!("m1 reads its own retirement")
    };
    assert_eq!(after.retired.unwrap().by, "m2");
}

#[test]
fn one_projects_presence_publish_leaves_another_projects_due() {
    use fgos_identity::presence::{Found, PresenceDoor};
    let (a, b) = (Scene::new("due-a"), Scene::new("due-b"));
    let state = machine_state(&a.base, "m1");
    let due =
        |scene: &Scene| presence::heartbeat_if_due(&scene.project, &state, 0, &|| None).unwrap();
    for scene in [&a, &b] {
        assert!(due(scene), "each origin has its own mark");
        let door = presence::OriginPresence::at(scene.project.clone(), state.clone());
        assert!(matches!(
            door.read(&["m1".into()]).unwrap().pop(),
            Some(Found::Record(_))
        ));
    }
    assert!(!due(&a), "the same clone within the interval is not due");
    assert!(!due(&b));
}

#[test]
fn two_machine_claims_end_with_one_holder() {
    let scene = Scene::new("claims");
    // Replaces the memory-table exclusion proof: only a real remote rejection can prove this boundary.
    let first = scene.base.join("first");
    let second = scene.base.join("second");
    for clone in [&first, &second] {
        git(
            &scene.base,
            &[
                "clone",
                "-q",
                scene.remote.to_str().unwrap(),
                clone.to_str().unwrap(),
            ],
        );
        fixture_fence(clone);
    }
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let results: Vec<Result<Value, Refusal>> = std::thread::scope(|s| {
        let handles: Vec<_> = [
            ("m1", first.clone(), "a.json"),
            ("m2", scene.base.join("second"), "b.json"),
        ]
        .into_iter()
        .map(|(machine, root, cache)| {
            let (log, registry, base) = (scene.log.clone(), &scene.registry, &scene.base);
            let (barrier, state) = (barrier.clone(), machine_state(base, machine));
            s.spawn(move || {
                let claims = GitClaims::open(&root, &state, machine, machine).unwrap();
                let (me, pending) = (who(machine, true), PendingFileStore::under(&root));
                barrier.wait();
                let cache = base.join(cache);
                let _ = &cache;
                let door = Door {
                    log: &log,
                    caller: &me,
                    registry,
                    clock: &SystemClock,
                    claims: &claims,
                    pending: &pending,
                };
                door.claim(PLAN, "lead", Some("abc"), None, &WriteOpts::default())
            })
        })
        .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let won = results.iter().filter(|r| r.is_ok()).count();
    assert_eq!(won, 1, "exactly one claim succeeds: {results:?}");
    let refused = results.iter().find_map(|r| r.as_ref().err()).unwrap();
    assert_eq!(refused.code, "held-other-machine");
    assert!(refused.carries["host"] == "m1" || refused.carries["host"] == "m2");
    let view = scene.log.read_since(0).unwrap();
    let view = fgos_work_item::model::view::View::fold_converging(view);
    let view = serde_json::to_value(&view.artifacts[PLAN]).unwrap();
    let claims = GitClaims::open(
        &scene.project,
        &machine_state(&scene.base, "m1"),
        "m1",
        "reader",
    )
    .unwrap();
    assert_eq!(
        view["claim"]["holder"], "lead",
        "one claim fact in the store"
    );
    assert!(
        claims.read_holder(PLAN).unwrap().is_some(),
        "one claim ref on origin"
    );
    let host = refused.carries["host"].as_str().unwrap();
    assert_eq!(
        backlog_door::refusal_text(refused),
        format!("held-other-machine:{host}")
    );
    let (winning_root, losing_root, loser) = if host == "m1" {
        (&first, &second, "m2")
    } else {
        (&second, &first, "m1")
    };
    let winner =
        GitClaims::open(winning_root, &machine_state(&scene.base, host), host, host).unwrap();
    let loser = GitClaims::open(
        losing_root,
        &machine_state(&scene.base, loser),
        loser,
        loser,
    )
    .unwrap();
    assert_eq!(
        loser.advance(PLAN, "successor", "base").unwrap_err().code,
        "held-other-machine"
    );
    assert_eq!(
        loser.delete(PLAN, "lead").unwrap_err().code,
        "held-other-machine"
    );
    let reference = "refs/fgos/claims/plan/261201-0000-example";
    let initial = git(&scene.remote, &["rev-parse", reference]);
    assert_eq!(
        git(&scene.remote, &["show", "-s", "--format=%P", reference]),
        "",
        "initial claim is parentless"
    );
    let next_writer = GitClaims::open(
        winning_root,
        &machine_state(&scene.base, host),
        host,
        "new-session",
    )
    .unwrap();
    let successor = next_writer.advance(PLAN, "successor", "new-base").unwrap();
    assert_eq!(successor.host, host);
    assert_eq!(
        winner.read_holder(PLAN).unwrap().unwrap().holder,
        "successor"
    );
    assert_eq!(
        git(&scene.remote, &["show", "-s", "--format=%P", reference]),
        initial,
        "successor fast-forwards the winning claim"
    );
    assert_eq!(
        scene.log.read_since(0).unwrap().len(),
        1,
        "losing claims never record facts"
    );
}

#[test]
fn a_claim_that_is_publishing_its_ref_leaves_other_writes_the_record_lock() {
    let scene = Scene::new("claim-without-record-lock");
    let state = machine_state(&scene.base, "m1");
    git(&scene.project, &["config", "fgos.machineid", "m1"]);
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "host-writer".into(),
        machine: "m1".into(),
        is_agent: true,
    };
    let call = portfolio::DoorCall {
        sub: "claim".into(),
        positional: vec![PLAN.into()],
        holder: Some("lead".into()),
        claim_base: Some(scene.head()),
        ..Default::default()
    };
    // Holding the claim refs' lock stops the claim inside its ref publication, which needs it.
    let stall = hold_ref_lock(&scene.project, "claim-ref");
    let holder = scene.project.join(format!(
        ".fgos/locks/work-item-effect--{}.lock.holder.json",
        PLAN.replace(':', "-")
    ));
    std::thread::scope(|threads| {
        let claim = threads.spawn(|| {
            let payload = || Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
            backlog_host::run_call_with_state_root(&scene.project, payload, &call, &caller, &state)
        });
        let started = std::time::Instant::now();
        while !holder.exists() {
            assert!(started.elapsed().as_secs() < 5, "the claim never started");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(!claim.is_finished(), "the claim is stopped at the ref lock");
        let asked = std::time::Instant::now();
        drop(backlog_host::hold_write(&scene.project).expect("the record lock is free"));
        assert!(
            asked.elapsed().as_secs() < 3,
            "the publishing claim held the record lock for {:?}",
            asked.elapsed()
        );
        fgos_holder_lock::release(stall);
        claim.join().unwrap().expect("the claim lands");
    });
}

#[test]
fn host_claim_publication_and_release_obey_the_record_lock_order() {
    // Direct adapter proofs do not hold the host's record mutex. This wiring
    // proof carries that real mutex through ref lock and Remote admission to the origin.
    let scene = Scene::new("host-claim-locks");
    let state = machine_state(&scene.base, "m1");
    git(&scene.project, &["config", "fgos.machineid", "m1"]);
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "host-writer".into(),
        machine: "m1".into(),
        is_agent: true,
    };
    let payload = || Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let mut call = portfolio::DoorCall {
        sub: "claim".into(),
        positional: vec![PLAN.into()],
        holder: Some("lead".into()),
        claim_base: Some(scene.head()),
        ..Default::default()
    };
    backlog_host::run_call_with_state_root(&scene.project, payload, &call, &caller, &state)
        .unwrap();
    let reference = "refs/fgos/claims/plan/261201-0000-example";
    assert!(!git(&scene.remote, &["rev-parse", reference]).is_empty());
    call.advance = true;
    call.holder = Some("reviewer".into());
    backlog_host::run_call_with_state_root(&scene.project, payload, &call, &caller, &state)
        .unwrap();
    call.advance = false;
    call.release = true;
    backlog_host::run_call_with_state_root(&scene.project, payload, &call, &caller, &state)
        .unwrap();
    assert!(git(&scene.remote, &["for-each-ref", reference]).is_empty());
    use fgos_work_item::ItemLog;
    let events = backlog_host::StoreItemLog::open(&scene.project, "reader")
        .unwrap()
        .read_since(0)
        .unwrap();
    assert_eq!(
        events.len(),
        3,
        "acknowledged claim, successor and release facts"
    );
    // Every call released the record mutex, not merely hid its descriptor from Git.
    let guard = backlog_host::hold_write(&scene.project).unwrap();
    drop(guard);
}

#[test]
fn a_released_claim_frees_the_ref_for_another_holder() {
    let scene = Scene::new("release");
    let (me, claims, pending) = (
        who("m1", true),
        GitClaims::open(
            &scene.project,
            &machine_state(&scene.base, "m1"),
            "m1",
            "writer",
        )
        .unwrap(),
        PendingFileStore::under(&scene.project),
    );
    let door = Door {
        log: &scene.log,
        caller: &me,
        registry: &scene.registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    door.claim(PLAN, "lead", None, None, &WriteOpts::default())
        .unwrap();
    let same_machine_other = door
        .claim(PLAN, "planner", None, None, &WriteOpts::default())
        .unwrap_err();
    assert_eq!(
        same_machine_other.code, "held-claimed",
        "{same_machine_other:?}"
    );
    assert_eq!(
        backlog_door::refusal_text(&same_machine_other),
        "held-claimed:lead"
    );
    assert_eq!(
        door.release(PLAN, "planner", None, &WriteOpts::default())
            .unwrap_err()
            .code,
        "claim-not-held"
    );
    door.release(PLAN, "lead", Some("done"), &WriteOpts::default())
        .unwrap();
    assert!(
        claims.read_holder(PLAN).unwrap().is_none(),
        "the released ref is gone"
    );
    door.claim(PLAN, "planner", None, None, &WriteOpts::default())
        .unwrap();
    // A ref that is already gone does not leave the claim in the record for ever.
    claims.delete(PLAN, "planner").unwrap();
    door.release(PLAN, "planner", None, &WriteOpts::default())
        .unwrap();
    assert_eq!(
        door.release(PLAN, "planner", None, &WriteOpts::default())
            .unwrap_err()
            .code,
        "claim-not-held",
        "the release was recorded"
    );
    door.claim(PLAN, "planner", None, None, &WriteOpts::default())
        .unwrap();

    // Extend the owning release proof: replace the checked tip before push's own
    // advertisement. A server-hook race alone would also reject a plain delete.
    let reference = "refs/fgos/claims/plan/261201-0000-example";
    let real_git = git(&scene.project, &["--exec-path"]);
    let real_git = Path::new(&real_git).join("git");
    assert!(real_git.is_file());
    for (machine, expected) in [
        ("m2", "held-other-machine:m2"),
        ("m1", "held-claimed:reviewer"),
    ] {
        let replacement = GitClaims::open(
            &scene.project,
            &machine_state(&scene.base, machine),
            machine,
            "replacement",
        )
        .unwrap();
        replacement
            .create("discussion:replacement", "reviewer", machine, "new-base")
            .unwrap();
        let next = git(
            &scene.remote,
            &["rev-parse", "refs/fgos/claims/discussion/replacement"],
        );
        let checked = git(&scene.remote, &["rev-parse", reference]);
        let wrapper = scene.base.join(format!("git-race-{machine}"));
        fgos_process::test_support::install_script(&wrapper, format!(
            "#!/bin/sh\nfor arg do\n  if [ \"$arg\" = ':{reference}' ]; then\n    '{}' -C '{}' update-ref '{reference}' '{next}' '{checked}' || exit 99\n  fi\ndone\nexec '{}' \"$@\"\n",
            real_git.display(), scene.remote.display(), real_git.display(),
        ).as_bytes());
        let driver = fgos_git::GitDriver::new(&scene.base)
            .unwrap()
            .with_git_program(&wrapper)
            .unwrap();
        let releasing = GitClaims::open_with_driver(
            &scene.project,
            driver,
            &machine_state(&scene.base, "m1"),
            "m1",
            "release-race",
        )
        .unwrap();
        let before = scene.log.read_since(0).unwrap().len();
        let race_door = Door {
            claims: &releasing,
            ..door
        };
        let refusal = race_door
            .release(PLAN, "planner", None, &WriteOpts::default())
            .unwrap_err();
        assert_eq!(backlog_door::refusal_text(&refusal), expected);
        assert_eq!(
            git(&scene.remote, &["rev-parse", reference]),
            next,
            "the replacement survives"
        );
        assert_eq!(
            scene.log.read_since(0).unwrap().len(),
            before,
            "refused release records no fact"
        );
        replacement
            .delete("discussion:replacement", "reviewer")
            .unwrap();
        git(&scene.remote, &["update-ref", reference, &checked, &next]);
    }
}

/// A `git` ahead of the real one on PATH that appends each argv to `log`; the driver reads PATH when it is built, so
/// this is installed before the first call.
fn logging_git(dir: &Path, log: &Path) {
    let real = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_owned();
    fs::create_dir_all(dir).unwrap();
    let script = dir.join("git");
    fgos_process::test_support::install_script(
        &script,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{real}' \"$@\"\n",
            log.display()
        )
        .as_bytes(),
    );
    let mut paths = vec![dir.to_path_buf()];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
}

#[test]
fn a_read_verb_folds_the_stream_once_so_show_starts_no_more_git_children_than_query() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_READ_CHILDREN";
    if in_child_process(
        "a_read_verb_folds_the_stream_once_so_show_starts_no_more_git_children_than_query",
        CHILD,
    ) {
        return;
    }
    let scene = Scene::with_store("read-children");
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: false,
    };
    let shipped = || Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let new_row = portfolio::NewBacklogRow {
        id: "p-aaaaaaaaaa".into(),
        title: "A row".into(),
        priority: "P2".into(),
        area: "supervision".into(),
        path: "plans/backlog/p-aaaaaaaaaa-a-row.md".into(),
        prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
        discovered_from: None,
        value: None,
        work_type: None,
    };
    backlog_host::record_row(&scene.project, shipped, &new_row, &caller).unwrap();

    let (bin, log) = (scene.base.join("logbin"), scene.base.join("argv.log"));
    logging_git(&bin, &log);
    let call = |sub: &str, positional: Vec<String>| portfolio::DoorCall {
        sub: sub.into(),
        positional,
        ..Default::default()
    };
    let children = |call: &portfolio::DoorCall| {
        let count = || {
            fs::read_to_string(&log)
                .map(|t| t.lines().count())
                .unwrap_or(0)
        };
        let before = count();
        backlog_host::run_call(&scene.project, shipped, call, &caller).unwrap();
        count() - before
    };
    // A read verb folds the stream once: `top-unblock` reads the record alone (`ready` also reads the question and
    // friction streams for its waiting signals, which are other stores).
    let query = call("query", vec!["top-unblock".into()]);
    let show = call("show", vec!["p-aaaaaaaaaa".into()]);
    // The first call fills the cross-process Git fact memo; the count of a warm call is the contract.
    children(&query);
    let (queried, shown) = (children(&query), children(&show));
    let all = fs::read_to_string(&log).unwrap_or_default();
    // The store is a database, so a warm read may start none at all; the log still proves git is observed.
    assert!(!all.is_empty(), "no git child was observed");
    assert_eq!(
        shown, queried,
        "show reads the stream once, as query does:\n{all}"
    );
}

#[test]
fn the_clock_gives_a_utc_timestamp() {
    assert!(SystemClock.now().ends_with('Z'));
}

/// Whether this process is the child that runs `test`: the parent starts the same test again in a child of this
/// binary (where `marker` is set) and answers with the child's own verdict. A test that pins the machine's state root
/// and HOME does this so it decides neither for the tests that run beside it in one process.
fn in_child_process(test: &str, marker: &str) -> bool {
    if std::env::var_os(marker).is_some() {
        return false;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(marker, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    true
}

/// A row file as the frozen backlog has it on disk: the fields the renderer writes, and the prose under them.
const FROZEN_ROW: &str = "\
---
id: p-ffffffffff
title: A frozen row
status: proposed
priority: P1
area: platform
created: 2026-11-20
---

# Why

because

# Done when

done
";

#[test]
fn the_import_of_a_row_the_record_does_not_hold_creates_it_and_show_answers_with_its_facts() {
    let scene = Scene::new("import-creates");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let id = "p-ffffffffff";

    let answered = door
        .import(id, "", FROZEN_ROW, &WriteOpts::default())
        .unwrap();
    assert!(
        !answered["fields"].as_array().unwrap().is_empty(),
        "the initial load answers every field it created: {answered}"
    );

    let shown = door.show(id).unwrap();
    assert_eq!(shown["title"], "A frozen row", "{shown}");
    assert_eq!(
        shown["status"], "backlog",
        "the record keeps the layer-a status: {shown}"
    );
    assert_eq!(
        shown["status_b"], "proposed",
        "the name the file shows is the layer-b one: {shown}"
    );
    // The frozen file names P1, a retired priority: it folds to none (VO-D10).
    assert_eq!(shown["priority"], "", "{shown}");
    assert_eq!(shown["area"], "platform", "{shown}");
    assert_eq!(shown["created"], "2026-11-20", "{shown}");
    assert_eq!(
        shown["imported_blob"],
        fgos_work_item::render::blob_sha(FROZEN_ROW),
        "the file's blob sha is recorded with the load: {shown}"
    );
    assert!(
        shown["stage"].as_str().is_some_and(|s| !s.is_empty()),
        "the stage is derived, not left empty: {shown}"
    );

    // The file renders back to itself: the record carries exactly what the row said.
    let view = door.view().unwrap();
    let last_render = fgos_work_item::render::render_item_over(&view, id, FROZEN_ROW)
        .unwrap()
        .text;
    let again = door
        .import(id, &last_render, FROZEN_ROW, &WriteOpts::default())
        .unwrap();
    assert_eq!(
        again["fields"].as_array().unwrap().len(),
        0,
        "importing the unchanged row writes nothing: {again}"
    );
    assert_eq!(
        door.view().unwrap().version(id),
        view.version(id),
        "the unchanged re-import leaves the version where it was"
    );

    // A hand edit lands against the item the load created, as any import of an item the record holds.
    let edited = FROZEN_ROW.replace("title: A frozen row", "title: A hand edit");
    let landed = door
        .import(id, &last_render, &edited, &WriteOpts::default())
        .unwrap();
    assert_eq!(landed["fields"][0]["field"], "title", "{landed}");
    assert_eq!(landed["fields"][0]["verdict"], "import", "{landed}");
    assert_eq!(door.show(id).unwrap()["title"], "A hand edit");
}

// Why no existing test proves it: `model/transitions` owns the rule that only a person resumes a paused row; only the
// door can show that an import judges it by its own caller, and that the refused field writes nothing.
#[test]
fn an_import_resumes_a_paused_row_for_a_person_and_refuses_an_agent() {
    let scene = Scene::new("import-person-only");
    let (person, agent, claims, pending) = (
        who("m1", false),
        who("m1", true),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&person, &claims, &cache, &pending);
    let id = "p-aaaaaaaaaa";
    door.add(&row(id), &WriteOpts::default()).unwrap();
    for status in ["todo", "paused"] {
        let set = SetItem {
            status: Some(status.into()),
            ..Default::default()
        };
        door.set(id, &set, &WriteOpts::default()).unwrap();
    }
    let view = door.view().unwrap();
    let file = "---\nid: p-aaaaaaaaaa\n---\n\n# Why\n\nbecause\n";
    let last_render = fgos_work_item::render::render_item_over(&view, id, file)
        .unwrap()
        .text;
    let edited = last_render.replace("status: paused", "status: in-flight");
    assert_ne!(edited, last_render, "{last_render}");

    let refused = scene
        .door(&agent, &claims, &cache, &pending)
        .import(id, &last_render, &edited, &WriteOpts::default())
        .unwrap();
    assert_eq!(
        refused["fields"][0]["verdict"], "refused:transition-not-allowed",
        "{refused}"
    );
    assert_eq!(door.show(id).unwrap()["status"], "paused");

    let landed = door
        .import(id, &last_render, &edited, &WriteOpts::default())
        .unwrap();
    assert_eq!(landed["fields"][0]["verdict"], "import", "{landed}");
    // A change of the status alone leaves nothing for an `imported` event, which takes no empty `fields`.
    assert!(
        !scene
            .log
            .read_since(0)
            .unwrap()
            .iter()
            .any(|(_, event)| matches!(event, Event::Imported(_))),
        "a status move is written as `set` writes it, and nothing else"
    );
    let resumed = door.show(id).unwrap();
    assert_eq!(resumed["status"], "todo", "{resumed}");

    // The same move made by `set` on a second row is the measure of every derived field.
    let twin = "p-bbbbbbbbbb";
    door.add(&row(twin), &WriteOpts::default()).unwrap();
    for status in ["todo", "paused", "in-flight"] {
        let set = SetItem {
            status: Some(status.into()),
            ..Default::default()
        };
        door.set(twin, &set, &WriteOpts::default()).unwrap();
    }
    let by_set = door.show(twin).unwrap();
    for field in [
        "status",
        "status_category",
        "status_b",
        "status_c",
        "stage",
        "step",
    ] {
        assert!(by_set.get(field).is_some(), "{field}: {by_set}");
        assert_eq!(resumed[field], by_set[field], "{field}: {resumed} {by_set}");
    }

    // Another word of the same status renames the layer-b status alone.
    let view = door.view().unwrap();
    let last_render = fgos_work_item::render::render_item_over(&view, id, &edited)
        .unwrap()
        .text;
    let renamed = last_render.replace("status: in-flight", "status: todo");
    assert_ne!(renamed, last_render, "{last_render}");
    door.import(id, &last_render, &renamed, &WriteOpts::default())
        .unwrap();
    let shown = door.show(id).unwrap();
    assert_eq!(
        (&shown["status"], &shown["status_b"]),
        (&resumed["status"], &resumed["status"]),
        "{shown}"
    );
}

// Why no existing test proves it: `delivered` to `done` asks for the last stage, which only `set`'s derivation
// knows; the import tests beside it move a status that asks for no stage.
#[test]
fn an_import_closes_a_delivered_row_at_its_last_stage_as_set_does() {
    let scene = two_rows("import-delivered-done");
    let pending = PendingFileStore::under(&scene.project);
    let (caller, claims) = (who("m1", false), scene.claims());
    let registry = TwoDomains(CompiledRegistry {
        root: scene.registry.root.clone(),
    });
    let door = Door {
        log: &scene.log,
        caller: &caller,
        registry: &registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    let id = ROW_A;
    let staged = SetItem {
        domain: Some("staged".into()),
        ..SetItem::default()
    };
    door.set(id, &staged, &WriteOpts::default()).unwrap();
    for status in ["todo", "awaiting-approval", "delivered"] {
        let set = SetItem {
            status: Some(status.into()),
            ..Default::default()
        };
        door.set(id, &set, &WriteOpts::default()).unwrap();
    }
    let view = door.view().unwrap();
    let file = format!("---\nid: {id}\n---\n\n# Why\n\nbecause\n");
    let last_render = fgos_work_item::render::render_item_over(&view, id, &file)
        .unwrap()
        .text;
    let edited = last_render.replace("status: delivered", "status: done");
    assert_ne!(edited, last_render, "{last_render}");
    let landed = door
        .import(id, &last_render, &edited, &WriteOpts::default())
        .unwrap();
    assert_eq!(landed["fields"][0]["verdict"], "import", "{landed}");
    assert_eq!(door.show(id).unwrap()["status"], "done");
}

// Why no existing test proves it: a layer-a word that a domain's layer b does not map passes the transition table
// and is refused only by `set`'s derivation, while the file's other fields must still land.
#[test]
fn an_import_refuses_a_status_word_the_domain_does_not_map_and_keeps_the_other_fields() {
    let scene = two_rows("import-unmapped");
    let pending = PendingFileStore::under(&scene.project);
    let (caller, claims) = (who("m1", false), scene.claims());
    let registry = TwoDomains(CompiledRegistry {
        root: scene.registry.root.clone(),
    });
    let door = Door {
        log: &scene.log,
        caller: &caller,
        registry: &registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    let moved = SetItem {
        domain: Some("other".into()),
        ..SetItem::default()
    };
    door.set(ROW_A, &moved, &WriteOpts::default()).unwrap();
    let held = door.view().unwrap().items[ROW_A].status.clone();
    // `todo` is a layer-a status that the domain `other` names `queued`; the second word is the layer-a status the
    // row already has, which the domain does not name either.
    for (word, title_now) in [("todo", "A hand edit"), (held.as_str(), "Another edit")] {
        let view = door.view().unwrap();
        let file = format!("---\nid: {ROW_A}\n---\n\n# Why\n\nbecause\n");
        let last_render = fgos_work_item::render::render_item_over(&view, ROW_A, &file)
            .unwrap()
            .text;
        let (status, title) = (&view.items[ROW_A].status_b, &view.items[ROW_A].title);
        let edited = last_render
            .replace(
                &format!("status: {}", status.as_deref().unwrap()),
                &format!("status: {word}"),
            )
            .replace(&format!("title: {title}"), &format!("title: {title_now}"));
        assert!(edited.contains(&format!("status: {word}")), "{last_render}");
        let landed = door
            .import(ROW_A, &last_render, &edited, &WriteOpts::default())
            .unwrap();
        let verdict = |field: &str| {
            landed["fields"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["field"] == field)
                .map(|f| f["verdict"].clone())
        };
        assert_eq!(
            verdict("status"),
            Some("refused:transition-not-allowed".into()),
            "{word}: {landed}"
        );
        assert_eq!(verdict("title"), Some("import".into()), "{landed}");
        let shown = door.show(ROW_A).unwrap();
        assert_eq!(shown["title"], title_now, "{shown}");
        assert_eq!(shown["status"], "backlog", "{shown}");
    }
}

#[test]
fn the_import_of_an_address_that_is_not_a_row_id_is_refused() {
    // `plan:<dir>` names a plan record, not a row: loading one as an item would create an item no backlog row
    // names, so the door refuses the id's shape before it reads the file.
    let scene = Scene::new("import-address");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);

    let refused = door
        .import("plan:alpha", "", FROZEN_ROW, &WriteOpts::default())
        .unwrap_err();
    assert_eq!(refused.code, "invalid-field", "{refused:?}");
    assert!(
        door.view().unwrap().items.is_empty(),
        "the refused load writes no item"
    );
}

#[test]
fn the_first_status_of_a_plan_a_discussion_and_a_phase_is_the_fact_its_file_names() {
    let scene = Scene::new("first-status");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);

    // A plan whose file says `running` enters the record running; the claim is a separate fact that follows.
    door.set_artifact(PLAN, "running", None, None, &WriteOpts::default())
        .unwrap();
    assert_eq!(door.show(PLAN).unwrap()["status"], "running");
    let phase = format!("{PLAN}#phase-3");
    door.set_artifact(&phase, "done", None, None, &WriteOpts::default())
        .unwrap();
    assert_eq!(door.show(&phase).unwrap()["status"], "done");
    let discussion = "discussion:ds-que32ftgg6-ready-plan-runs-unattended";
    door.set_artifact(discussion, "settled", None, None, &WriteOpts::default())
        .unwrap();
    assert_eq!(door.show(discussion).unwrap()["status"], "settled");

    // The first fact is not a transition; a later move is still held to the plan's rule.
    door.set_artifact(PLAN, "draft", None, None, &WriteOpts::default())
        .unwrap();
    let refused = door
        .set_artifact(PLAN, "running", None, None, &WriteOpts::default())
        .unwrap_err();
    assert_eq!(refused.code, "claim-not-held", "{refused:?}");
}

/// This repository as the running release: its compiled workflows are the shipped form.
fn repo_payload_root() -> Result<PathBuf, String> {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).map_err(|e| e.to_string())
}

/// The door's `set --status` as a head of `persona` calls it, over the scene's Store.
fn set_status(
    scene: &Scene,
    persona: &str,
    address: &str,
    status: &str,
) -> Result<Value, portfolio::AddRefusal> {
    set_status_from(scene, repo_payload_root, persona, address, status)
}

/// [`set_status`] on the release `payload_root` answers.
fn set_status_from(
    scene: &Scene,
    payload_root: fn() -> Result<PathBuf, String>,
    persona: &str,
    address: &str,
    status: &str,
) -> Result<Value, portfolio::AddRefusal> {
    let caller = portfolio::AddCaller {
        persona: persona.into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: persona != "lead",
    };
    let call = portfolio::DoorCall {
        sub: "set".into(),
        positional: vec![address.into()],
        status: Some(status.into()),
        ..Default::default()
    };
    backlog_host::run_call(&scene.project, payload_root, &call, &caller)
}

/// How one approval question stands: what it asks about, when it was asked, and the answer it got, if any.
struct Approval<'a> {
    id: &'a str,
    reference: &'a str,
    asked_at: &'a str,
    /// The question's `scope.allows`: what `Approve` allows.
    allows: &'a str,
    /// (option label, free text, route)
    answer: Option<(Option<&'a str>, Option<&'a str>, Option<&'a str>)>,
}

/// What an approval of a plan allows: the frame line the door and the footprint read.
const FRAMED: &str = "ready. Run frame: dispatches=6, mutatingDispatches=2, rigorFloor=standard.";

/// Appends the question (and its answer) to the clone's owner-question stream, as the questions verbs would.
fn ask(scene: &Scene, question: Approval<'_>) {
    use fgos_identity::shared::EntryLog;
    use fgos_questions::record::{Answered, Asked, Asker, Parts, QuestionOption, Ref, Scope};
    let log = identity_log::StoreLogDoor
        .open_stream(&scene.project, "m1/sam", fgos_questions::record::STREAM)
        .unwrap()
        .unwrap();
    let append =
        |kind: &str, payload: Value| EntryLog::append(log.as_ref(), kind, payload).unwrap();
    let option = |label: &str| QuestionOption {
        label: label.into(),
        does: "d".into(),
        gain: "g".into(),
        harm: "h".into(),
        cost: "c".into(),
        recommended: None,
    };
    let asked = Asked {
        id: question.id.into(),
        to: None,
        asked_at: question.asked_at.into(),
        asker: Asker {
            session_id: "m1/sam".into(),
            handle: "sam".into(),
            roles: vec!["head:planner-sam".into()],
            persona: Some("planner".into()),
            pane: None,
            machine: "m1".into(),
        },
        stage: "approve-end-state".into(),
        origin: Ref {
            value: question.reference.into(),
            branch: "trunk".into(),
            commit: "0".repeat(40),
        },
        headline: "Approve?".into(),
        blocks: "the end state".into(),
        parts: Parts {
            what: "w".into(),
            cause: "c".into(),
            options: vec![option("Approve"), option("Change")],
            recommendation: "Approve".into(),
            default: Some("nothing happens".into()),
            scope: Scope {
                allows: question.allows.into(),
                forbids: "f".into(),
            },
        },
        migrated: false,
        supersedes: None,
        deadline: None,
        boundary: None,
    };
    append(
        fgos_questions::record::ASKED,
        serde_json::to_value(&asked).unwrap(),
    );
    if let Some((chosen, text, via)) = question.answer {
        let answered = Answered {
            id: question.id.into(),
            option: chosen.map(str::to_owned),
            text: text.map(str::to_owned),
            by: "owner".into(),
            via: via.map(str::to_owned),
            answered_at: question.asked_at.into(),
            answerer: None,
            channel: None,
            untrusted: false,
            writer: None,
            on_word_of: None,
        };
        append(
            fgos_questions::record::ANSWERED,
            serde_json::to_value(&answered).unwrap(),
        );
    }
}

/// How many events the work-item record holds.
fn recorded(scene: &Scene) -> usize {
    backlog_host::StoreItemLog::open(&scene.project, "reader")
        .unwrap()
        .read_since(0)
        .unwrap()
        .len()
}

#[track_caller]
fn refused_unapproved(scene: &Scene, persona: &str, address: &str, status: &str) -> String {
    let before = recorded(scene);
    let refused = set_status(scene, persona, address, status).unwrap_err();
    assert_eq!(refused.code, "end-state-not-approved", "{refused:?}");
    assert_eq!(recorded(scene), before, "a refusal appends no event");
    refused.detail
}

#[test]
fn a_planner_sets_a_plan_ready_only_on_the_owners_newest_approve_asked_since_it_was_reopened() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_APPROVE_PLAN";
    if in_child_process(
        "a_planner_sets_a_plan_ready_only_on_the_owners_newest_approve_asked_since_it_was_reopened",
        CHILD,
    ) {
        return;
    }
    std::env::remove_var("FGOS_HEAD_ROLE");
    let scene = Scene::with_store("approve-plan");
    let other = "plan:261201-0000-other";
    set_status(&scene, "lead", PLAN, "draft").unwrap();
    let refused = || refused_unapproved(&scene, "planner", PLAN, "ready");

    let detail = refused();
    for named in [PLAN, "approve-end-state", "Approve"] {
        assert!(detail.contains(named), "{detail}");
    }
    let question = |id, reference, asked_at, answer| {
        ask(
            &scene,
            Approval {
                id,
                reference,
                asked_at,
                allows: FRAMED,
                answer,
            },
        )
    };
    let approve = Some((Some("Approve"), None, None));
    question("q-other", other, "2100-01-01T00:00:00Z", approve);
    refused();
    question("q-open", PLAN, "2100-01-02T00:00:00Z", None);
    refused();
    question(
        "q-change",
        PLAN,
        "2100-01-03T00:00:00Z",
        Some((Some("Change"), None, None)),
    );
    refused();
    question(
        "q-text",
        PLAN,
        "2100-01-04T00:00:00Z",
        Some((None, Some("Approve"), None)),
    );
    refused();
    // An agent's or a shaper's record of the owner's word is not the owner's own choice.
    for (id, asked_at, via) in [
        ("q-agent", "2100-01-05T00:00:00Z", "agent"),
        ("q-shaper", "2100-01-06T00:00:00Z", "shaper"),
    ] {
        question(id, PLAN, asked_at, Some((Some("Approve"), None, Some(via))));
        refused();
    }

    // A head whose persona did not resolve could be the planner; a person's own agent session is not a head.
    std::env::set_var("FGOS_HEAD_ROLE", "head:planner-sam");
    refused_unapproved(&scene, "agent", PLAN, "ready");
    std::env::remove_var("FGOS_HEAD_ROLE");

    question("q-yes", PLAN, "2100-01-07T00:00:00Z", approve);
    set_status(&scene, "planner", PLAN, "ready").unwrap();

    // Reopening spends the approval: one asked before it no longer counts.
    set_status(&scene, "lead", PLAN, "draft").unwrap();
    question("q-before", PLAN, "2100-01-08T00:00:00Z", None);
    let reopened = "plan:261201-0000-reopened";
    question("q-early", reopened, "2000-01-01T00:00:00Z", approve);
    for status in ["ready", "draft"] {
        set_status(&scene, "lead", reopened, status).unwrap();
    }
    let detail = refused_unapproved(&scene, "planner", reopened, "ready");
    assert!(detail.contains("reopened"), "{detail}");

    // The supervisor's own writes need no approval.
    set_status(&scene, "supervisor", PLAN, "ready").unwrap();
}

// The plan approval is the frame approval. The test above proves who may approve; none of it reads what was approved.
#[test]
fn a_plan_goes_ready_only_on_an_approve_that_states_its_run_frame_and_only_the_owners_approve_raises_it(
) {
    const CHILD: &str = "FGOS_TEST_BACKLOG_APPROVED_FRAME";
    if in_child_process(
        "a_plan_goes_ready_only_on_an_approve_that_states_its_run_frame_and_only_the_owners_approve_raises_it",
        CHILD,
    ) {
        return;
    }
    std::env::remove_var("FGOS_HEAD_ROLE");
    let scene = Scene::with_store("approve-frame");
    let dir = PLAN.strip_prefix("plan:").unwrap();
    set_status(&scene, "lead", PLAN, "draft").unwrap();
    let approve = Some((Some("Approve"), None, None));
    let question = |id, asked_at, allows, answer| {
        ask(
            &scene,
            Approval {
                id,
                reference: PLAN,
                asked_at,
                allows,
                answer,
            },
        )
    };
    let frame = || backlog_host::approved_frame(&scene.project, dir, "m1/sam").unwrap();

    for (id, asked_at, allows) in [
        ("q-none", "2100-01-01T00:00:00Z", "ready"),
        (
            "q-partial",
            "2100-01-02T00:00:00Z",
            "Run frame: dispatches=6, rigorFloor=standard",
        ),
        (
            "q-twice",
            "2100-01-03T00:00:00Z",
            "Run frame: dispatches=6, mutatingDispatches=2, rigorFloor=standard. Run frame: dispatches=60, mutatingDispatches=20, rigorFloor=light",
        ),
    ] {
        question(id, asked_at, allows, approve);
        let detail = refused_unapproved(&scene, "planner", PLAN, "ready");
        assert!(detail.contains("Run frame:"), "{id}: {detail}");
        assert_eq!(frame(), None, "{id}");
    }

    question("q-frame", "2100-01-04T00:00:00Z", FRAMED, approve);
    set_status(&scene, "planner", PLAN, "ready").unwrap();
    let approved = |id: &str, dispatches, floors: &[&str]| {
        Some((
            id.to_owned(),
            backlog_host::RunFrame {
                dispatches,
                mutating_dispatches: 2,
                rigor_floors: floors.iter().map(|f| (*f).to_owned()).collect(),
            },
        ))
    };
    let first = approved("q-frame", 6, &["standard", "high", "critical"]);
    assert_eq!(frame(), first);

    // A head asking for more holds nothing until the owner approves in person.
    let more = "Run frame: dispatches=40, mutatingDispatches=2, rigorFloor=high";
    question("q-more-open", "2100-01-05T00:00:00Z", more, None);
    question(
        "q-more-agent",
        "2100-01-06T00:00:00Z",
        more,
        Some((Some("Approve"), None, Some("agent"))),
    );
    assert_eq!(frame(), first);
    question("q-more", "2100-01-07T00:00:00Z", more, approve);
    assert_eq!(frame(), approved("q-more", 40, &["high", "critical"]));
}

#[test]
fn a_shaper_settles_a_discussion_only_after_an_approve_asked_by_its_topic_or_directory() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_APPROVE_DISCUSSION";
    if in_child_process(
        "a_shaper_settles_a_discussion_only_after_an_approve_asked_by_its_topic_or_directory",
        CHILD,
    ) {
        return;
    }
    let scene = Scene::with_store("approve-discussion");
    for name in ["ds-aaaaaaaaaa-topic", "ds-bbbbbbbbbb-second"] {
        fs::create_dir_all(scene.project.join("plans/discussions").join(name)).unwrap();
    }
    for (address, reference, id) in [
        ("discussion:ds-aaaaaaaaaa", "discussion:topic#Q1", "q-topic"),
        (
            "discussion:ds-bbbbbbbbbb",
            "discussion:ds-bbbbbbbbbb-second#Q2",
            "q-dir",
        ),
    ] {
        set_status(&scene, "lead", address, "open").unwrap();
        refused_unapproved(&scene, "shaper", address, "settled");
        // Pausing starts nothing downstream, so it asks for no approval.
        set_status(&scene, "shaper", address, "paused").unwrap();
        ask(
            &scene,
            Approval {
                id,
                reference,
                asked_at: "2100-01-01T00:00:00Z",
                allows: "settled",
                answer: Some((Some("Approve"), None, Some("hook:claude"))),
            },
        );
        set_status(&scene, "shaper", address, "settled").unwrap();
    }
}

const LAW_SOURCE: &str = "domains/coding/workflows/shape.yaml";
const LAW_COMPILED: &str = "domains/coding/compiled.json";

/// Compiles the scene project's workflows against this repository as the release, `question` allowing what loosens.
fn compile_project(scene: &Scene, question: &str) {
    use fgos_workflow::definition::compile::{compile, Compile};
    let payload = repo_payload_root().unwrap();
    compile(&Compile {
        root: &scene.project,
        main_root: &scene.project,
        payload: Some(&payload),
        source_checkout: false,
        check: false,
        loosened_by: Some(question),
        approve: &|_, _| Ok(()),
        resolves: &|_| Ok(()),
        only: None,
    })
    .unwrap();
}

/// Recompiles `source` as if no loosening had been recorded yet, naming `question`.
fn compile_again(scene: &Scene, source: &str, question: &str) {
    fs::remove_file(scene.project.join(LAW_COMPILED)).unwrap();
    fs::write(scene.project.join(LAW_SOURCE), source).unwrap();
    compile_project(scene, question);
}

/// Which of `personas` may settle the open discussion with no approval question of its own.
fn settles(
    scene: &Scene,
    payload_root: fn() -> Result<PathBuf, String>,
    personas: &[&str],
) -> Vec<bool> {
    const ADDRESS: &str = "discussion:ds-aaaaaaaaaa";
    personas
        .iter()
        .map(|persona| {
            set_status(scene, "lead", ADDRESS, "open").unwrap();
            match set_status_from(scene, payload_root, persona, ADDRESS, "settled") {
                Ok(_) => true,
                Err(refused) => {
                    assert_eq!(
                        refused.code, "end-state-not-approved",
                        "{persona}: {refused:?}"
                    );
                    false
                }
            }
        })
        .collect()
}

#[test]
fn who_needs_the_owner_is_read_from_the_workflows_and_any_doubt_about_them_refuses_every_head() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_APPROVER_FROM_WORKFLOW";
    if in_child_process(
        "who_needs_the_owner_is_read_from_the_workflows_and_any_doubt_about_them_refuses_every_head",
        CHILD,
    ) {
        return;
    }
    std::env::remove_var("FGOS_HEAD_ROLE");
    let scene = Scene::with_store("approver-from-workflow");
    const HEADS: [&str; 4] = ["planner", "shaper", "secretary", "supervisor"];
    // A caller that is no head, the keeper among them.
    const NO_HEAD: [&str; 1] = ["agent"];
    let shipped_law = [false, false, true, true];
    let doubt = [false; 4];
    assert_eq!(settles(&scene, repo_payload_root, &HEADS), shipped_law);

    let shipped = fs::read_to_string(repo_payload_root().unwrap().join(LAW_SOURCE)).unwrap();
    let source = scene.project.join(LAW_SOURCE);
    let compiled = scene.project.join(LAW_COMPILED);
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, &shipped).unwrap();
    compile_project(&scene, "q-none");
    assert_eq!(settles(&scene, repo_payload_root, &HEADS), shipped_law);
    let good = fs::read_to_string(&compiled).unwrap();

    let hand_edited = good.replace(r#""acceptedBy": "owner""#, r#""acceptedBy": "reviewer""#);
    assert_ne!(hand_edited, good);
    let stale = shipped.replace("acceptedBy: owner", "acceptedBy: reviewer");
    assert_ne!(stale, shipped);
    for (how, compiled_bytes, source_text) in [
        ("hand-edited", Some(hand_edited.as_str()), &shipped),
        ("behind its source", Some(good.as_str()), &stale),
        ("missing", None, &shipped),
        ("unreadable", Some("not json"), &shipped),
    ] {
        fs::write(&source, source_text).unwrap();
        match compiled_bytes {
            Some(bytes) => fs::write(&compiled, bytes).unwrap(),
            None => fs::remove_file(&compiled).unwrap(),
        }
        assert_eq!(settles(&scene, repo_payload_root, &HEADS), doubt, "{how}");
        assert_eq!(
            settles(&scene, repo_payload_root, &NO_HEAD),
            [true],
            "{how}"
        );
    }
    fs::write(&source, &shipped).unwrap();
    fs::write(&compiled, &good).unwrap();
    assert_eq!(settles(&scene, unverified_payload_root, &HEADS), doubt);
    assert_eq!(settles(&scene, unverified_payload_root, &NO_HEAD), [true]);

    // The same binary, another `acceptedBy`: it opens the gate only with the owner's recorded Approve.
    let loosen = |id, asked_at, answer| {
        ask(
            &scene,
            Approval {
                id,
                reference: "plan:261201-0000-loosen",
                asked_at,
                allows: "a weaker approver",
                answer,
            },
        )
    };
    // Until the record's question is approved, the weaker form is a doubt for every head.
    compile_again(&scene, &stale, "q-absent");
    assert_eq!(
        settles(&scene, repo_payload_root, &HEADS),
        doubt,
        "no such question"
    );
    loosen("q-open", "2100-01-01T00:00:00Z", None);
    compile_again(&scene, &stale, "q-open");
    assert_eq!(
        settles(&scene, repo_payload_root, &HEADS),
        doubt,
        "unanswered"
    );
    loosen(
        "q-rejected",
        "2100-01-02T00:00:00Z",
        Some((Some("Change"), None, None)),
    );
    compile_again(&scene, &stale, "q-rejected");
    assert_eq!(
        settles(&scene, repo_payload_root, &HEADS),
        doubt,
        "rejected"
    );
    loosen(
        "q-yes",
        "2100-01-03T00:00:00Z",
        Some((Some("Approve"), None, None)),
    );
    compile_again(&scene, &stale, "q-yes");
    assert_eq!(
        settles(&scene, repo_payload_root, &HEADS),
        [false, true, true, true],
        "only the persona the record names is released"
    );
}

/// A `domains/<domain>/compiled.json` under `root` as the compiler writes one: its work types under the
/// classification's `kind`, which is what the door reads a domain's work types from.
fn write_domain_registry(root: &Path, domain: &str, work_types: &[&str]) {
    let dir = root.join("domains").join(domain);
    fs::create_dir_all(&dir).unwrap();
    let compiled = serde_json::json!({
        "registry": {
            "classification": { "kind": work_types },
            "statusLayerB": {},
        },
    });
    fs::write(
        dir.join("compiled.json"),
        serde_json::to_vec(&compiled).unwrap(),
    )
    .unwrap();
}

/// How often this process asked for the active release's payload root: a verb that answers from what the project
/// itself carries resolves none.
static PAYLOAD_RESOLUTIONS: AtomicUsize = AtomicUsize::new(0);

/// The payload root of a release that fails its own file verification, because one of its declared files was
/// changed after the digest was taken. That is the answer `resolve_payload` gives such a release; the refusal itself
/// is proved in `tests/cli_tests.rs` (`test_host_rejects_full_manifest_with_mismatched_file_digest` and
/// `test_host_rejects_tampered_native_addon_byte`), whose cases point `FGOS_ACTIVE_RELEASE_PATH` at a tampered
/// release. This stand-in answers the same error while counting the resolutions, so a query that still answers never
/// paid for one.
fn unverified_payload_root() -> Result<PathBuf, String> {
    PAYLOAD_RESOLUTIONS.fetch_add(1, Ordering::SeqCst);
    Err("manifest file verification failed: file digest mismatch".to_owned())
}

/// The payload root this process's fallback reads: a release that ships some domains.
static SHIPPED_PAYLOAD: OnceLock<PathBuf> = OnceLock::new();

fn shipped_payload_root() -> Result<PathBuf, String> {
    SHIPPED_PAYLOAD
        .get()
        .cloned()
        .ok_or_else(|| "this process pins no shipped payload".to_owned())
}

#[test]
fn a_read_only_backlog_query_in_a_project_with_its_own_domain_registry_answers_without_verifying_the_release_payload(
) {
    const CHILD: &str = "FGOS_TEST_BACKLOG_QUERY_OWN_REGISTRY";
    if in_child_process(
        "a_read_only_backlog_query_in_a_project_with_its_own_domain_registry_answers_without_verifying_the_release_payload",
        CHILD,
    ) {
        return;
    }

    let scene = Scene::with_store("query-own-registry");
    // A query never asks the registry, so it resolves no payload at all; the project's own registry is written only
    // so this scene matches the brief's case (a project holding its own registry for the domain).
    write_domain_registry(&scene.project, "coding", &["task"]);
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: false,
    };
    let query = portfolio::DoorCall {
        sub: "query".into(),
        positional: vec!["ready".into()],
        ..Default::default()
    };

    let answer =
        backlog_host::run_call(&scene.project, unverified_payload_root, &query, &caller).unwrap();
    assert_eq!(answer["ready"], serde_json::json!([]), "{answer}");
    assert_eq!(
        PAYLOAD_RESOLUTIONS.load(Ordering::SeqCst),
        0,
        "a read verb of a project with its own registry resolves no release payload: {answer}"
    );
}

#[test]
fn the_host_closes_a_row_through_the_plan_files_of_the_checkout_and_refuses_without_them() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_SET_DONE_THROUGH_PLAN_FILES";
    if in_child_process(
        "the_host_closes_a_row_through_the_plan_files_of_the_checkout_and_refuses_without_them",
        CHILD,
    ) {
        return;
    }

    let scene = Scene::with_store("set-done-plan-files");
    SHIPPED_PAYLOAD
        .set(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .unwrap();
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: false,
    };
    let new_row = portfolio::NewBacklogRow {
        id: "p-dddddddddd".into(),
        title: "A row".into(),
        priority: "P2".into(),
        area: "supervision".into(),
        path: "plans/backlog/p-dddddddddd-a-row.md".into(),
        prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
        discovered_from: None,
        value: None,
        work_type: None,
    };
    backlog_host::record_row(&scene.project, shipped_payload_root, &new_row, &caller).unwrap();
    let set_done = portfolio::DoorCall {
        sub: "set".into(),
        positional: vec!["p-dddddddddd".into()],
        status: Some("done".into()),
        ..Default::default()
    };
    let plan = |status: &str, keep_open: &str| {
        let dir = scene.project.join("plans/261215-0000-closer");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plan.md"),
            format!(
                "---\ncontract: plan-v1\nstatus: {status}\nsource:\n  - p-dddddddddd\n{keep_open}---\n\n# Closer\n"
            ),
        )
        .unwrap();
    };

    plan("done", "keepOpen:\n  - p-dddddddddd\n");
    let kept = backlog_host::run_call(&scene.project, shipped_payload_root, &set_done, &caller)
        .unwrap_err();
    assert!(
        format!("{kept:?}").contains("plan-closed"),
        "a row the plan keeps open is refused with the condition: {kept:?}"
    );
    plan("running", "");
    backlog_host::run_call(&scene.project, shipped_payload_root, &set_done, &caller)
        .expect_err("a plan that is not done closes nothing");

    plan("done", "");
    let show = portfolio::DoorCall {
        sub: "show".into(),
        positional: vec!["p-dddddddddd".into()],
        ..Default::default()
    };
    let status_of = |root: &Path| {
        backlog_host::run_call(root, shipped_payload_root, &show, &caller).unwrap()["status"]
            .clone()
    };
    assert_ne!(status_of(&scene.project), "done");
    backlog_host::run_call(&scene.project, shipped_payload_root, &set_done, &caller).unwrap();
    assert_eq!(status_of(&scene.project), "done");
}

fn keep_open_of(label: &str, front: &str) -> (Vec<String>, Vec<String>) {
    let dir = scratch(label);
    let plan = dir.join("plans/261215-0000-closer");
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        format!("---\ncontract: plan-v1\nstatus: done\n{front}---\n\n# Closer\n"),
    )
    .unwrap();
    let (_, plans) = portfolio::citing_of(&dir, &View::default());
    assert_eq!(plans.len(), 1);
    let _ = fs::remove_dir_all(&dir);
    (plans[0].source.clone(), plans[0].keep_open.clone())
}

#[test]
fn a_plan_keeps_rows_open_by_a_block_flow_or_commented_keep_open_list() {
    let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (source, keep) = keep_open_of(
        "keep-block",
        "source:\n  - p-a\n  - p-b\nkeepOpen:\n  - p-b\n",
    );
    assert_eq!((source, keep), (ids(&["p-a", "p-b"]), ids(&["p-b"])));
    let (source, keep) = keep_open_of("keep-flow", "source: [p-a, p-b]\nkeepOpen: [p-b]\n");
    assert_eq!((source, keep), (ids(&["p-a", "p-b"]), ids(&["p-b"])));
    let (_, keep) = keep_open_of(
        "keep-comment",
        "source:\n  - p-a\n  - p-b\nkeepOpen:\n  - p-b # still wanted\n",
    );
    assert_eq!(keep, ids(&["p-b"]));
    let (_, keep) = keep_open_of("keep-absent", "source:\n  - p-a\n");
    assert!(keep.is_empty());
}

#[test]
fn a_plan_whose_keep_open_cannot_be_read_keeps_every_source_row_open() {
    let (source, keep) = keep_open_of(
        "keep-unreadable",
        "source:\n  - p-a\n  - p-b\nkeepOpen: p-b\n",
    );
    assert_eq!(keep, source);
    assert_eq!(keep.len(), 2);
}

#[test]
fn the_host_reads_the_closing_plan_from_the_main_checkout_not_a_linked_worktree() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_SET_DONE_MAIN_CHECKOUT_PLAN";
    if in_child_process(
        "the_host_reads_the_closing_plan_from_the_main_checkout_not_a_linked_worktree",
        CHILD,
    ) {
        return;
    }

    let scene = Scene::with_store("set-done-main-plan");
    SHIPPED_PAYLOAD
        .set(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .unwrap();
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: false,
    };
    for (id, slug) in [("p-eeeeeeeeee", "one"), ("p-ffffffffff", "two")] {
        let row = portfolio::NewBacklogRow {
            id: id.into(),
            title: format!("Row {slug}"),
            priority: "P2".into(),
            area: "supervision".into(),
            path: format!("plans/backlog/{id}-row-{slug}.md"),
            prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
            discovered_from: None,
            value: None,
            work_type: None,
        };
        backlog_host::record_row(&scene.project, shipped_payload_root, &row, &caller).unwrap();
    }
    let linked = scene.base.join("linked");
    git(
        &scene.project,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "linked",
            linked.to_str().unwrap(),
        ],
    );
    let write_plan = |root: &Path, id: &str, status: &str| {
        let dir = root.join("plans/261215-0001-closer");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plan.md"),
            format!(
                "---\ncontract: plan-v1\nstatus: {status}\nsource:\n  - {id}\n---\n\n# Closer\n"
            ),
        )
        .unwrap();
    };
    let set_done = |id: &str| portfolio::DoorCall {
        sub: "set".into(),
        positional: vec![id.into()],
        status: Some("done".into()),
        ..Default::default()
    };

    // The caller's own tree says done; the main checkout does not: refused.
    write_plan(&linked, "p-eeeeeeeeee", "done");
    write_plan(&scene.project, "p-eeeeeeeeee", "running");
    let refused = backlog_host::run_call(
        &linked,
        shipped_payload_root,
        &set_done("p-eeeeeeeeee"),
        &caller,
    )
    .unwrap_err();
    assert!(
        format!("{refused:?}").contains("plan-closed"),
        "{refused:?}"
    );

    // The main checkout says done; the caller's tree does not: accepted.
    write_plan(&scene.project, "p-ffffffffff", "done");
    write_plan(&linked, "p-ffffffffff", "running");
    backlog_host::run_call(
        &linked,
        shipped_payload_root,
        &set_done("p-ffffffffff"),
        &caller,
    )
    .unwrap();
}

#[test]
fn a_project_without_its_own_registry_still_reads_the_shipped_one() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_SHIPPED_REGISTRY";
    if in_child_process(
        "a_project_without_its_own_registry_still_reads_the_shipped_one",
        CHILD,
    ) {
        return;
    }

    let scene = Scene::with_store("shipped-registry");
    // The release ships the coding domain; the clone has no `domains/` of its own to answer with.
    let release = scene.base.join("release");
    write_domain_registry(&release, "coding", &["task"]);
    SHIPPED_PAYLOAD.set(release).unwrap();
    let caller = portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: false,
    };
    let new_row = portfolio::NewBacklogRow {
        id: "p-cccccccccc".into(),
        title: "A row".into(),
        priority: "P2".into(),
        area: "supervision".into(),
        path: "plans/backlog/p-cccccccccc-a-row.md".into(),
        prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
        discovered_from: None,
        value: None,
        work_type: None,
    };

    // The add names `coding`/`task`, which only the shipped registry classifies here: the door answers the row.
    backlog_host::record_row(&scene.project, shipped_payload_root, &new_row, &caller)
        .expect("the shipped registry classifies the row");
    let recorded = backlog_host::StoreItemLog::open(&scene.project, "reader")
        .unwrap()
        .read_since(0)
        .unwrap();
    assert_eq!(recorded.len(), 1, "the classified row is recorded");
}

#[test]
fn the_strategic_theme_list_is_read_from_the_frontmatter_and_from_the_fgos_theme_file() {
    let text = "---\nstrategicThemes:\n  - {id: GA, rank: 1, status: active, review: 2027-03-20, title: x}\n  - {id: GB, rank: 2, status: paused, review: 2027-03-20, title: y}\n---\n\n# prose\n";
    let themes = strategic_themes::parse(text).unwrap();
    assert_eq!(strategic_themes::ids(&themes), vec!["GA", "GB"]);
    assert_eq!(strategic_themes::active_ids(&themes), vec!["GA"]);
    assert_eq!(strategic_themes::parse("no frontmatter"), None);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ours = strategic_themes::read(&root).unwrap();
    assert_eq!(
        strategic_themes::ids(&ours),
        vec!["GA", "GB", "GC", "GD", "GF", "GE"]
    );
}

#[test]
fn a_claim_taken_over_on_origin_refuses_advance_and_release_as_claim_lost_and_a_status_fact_carries_the_epoch(
) {
    let scene = Scene::new("claim-lost");
    let (holder, claims, pending) = (
        who("m1", true),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&holder, &claims, &cache, &pending);
    door.claim(PLAN, "lead", None, None, &WriteOpts::default())
        .unwrap();
    // The claim still stands: advance passes, and a status fact records the epoch the writer saw.
    door.advance(PLAN, "lead", "base-2", &WriteOpts::default())
        .unwrap();
    door.set_artifact(PLAN, "running", None, None, &WriteOpts::default())
        .unwrap();
    let shown = door.show(PLAN).unwrap();
    assert_eq!(shown["claim"]["epoch"], 1);
    // Another machine takes it over: origin now names it at a higher epoch.
    {
        let mut held = claims.0.lock().unwrap();
        let taken = held.get_mut(PLAN).unwrap();
        taken.host = "m2".into();
        taken.epoch = 2;
    }
    for refusal in [
        door.advance(PLAN, "lead", "base-3", &WriteOpts::default())
            .unwrap_err(),
        door.release(PLAN, "lead", None, &WriteOpts::default())
            .unwrap_err(),
    ] {
        assert_eq!(refusal.code, "claim-lost");
    }
    assert_eq!(
        claims.read_holder(PLAN).unwrap().unwrap().host,
        "m2",
        "the new holder's claim is untouched"
    );
}

#[test]
fn a_pin_and_a_preference_are_set_and_cleared_on_a_row_and_a_plan_and_a_pin_refuses_a_claim_elsewhere(
) {
    use fgos_work_item::HostFacts;
    let scene = Scene::new("pin-hint");
    let (on_m1, on_m2, claims, pending) = (
        who("m1", true),
        who("m2", true),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door1 = scene.door(&on_m1, &claims, &cache, &pending);
    let door2 = scene.door(&on_m2, &claims, &cache, &pending);
    let hosts = |host: Option<Option<&str>>, prefer: Option<Option<&str>>| HostFacts {
        host: host.map(|h| h.map(str::to_owned)),
        prefer_host: prefer.map(|h| h.map(str::to_owned)),
    };
    let opts = WriteOpts::default();

    // A row: set both, then clear the preference.
    door1.add(&row("p-aaaaaaaaaa"), &opts).unwrap();
    let set_row = |door: &Door, h: HostFacts| {
        door.set(
            "p-aaaaaaaaaa",
            &SetItem {
                hosts: h,
                ..Default::default()
            },
            &WriteOpts::default(),
        )
    };
    set_row(&door1, hosts(Some(Some("m1")), Some(Some("m2")))).unwrap();
    let shown = door1.show("p-aaaaaaaaaa").unwrap();
    assert_eq!(
        (shown["host"].as_str(), shown["preferHost"].as_str()),
        (Some("m1"), Some("m2"))
    );
    set_row(&door1, hosts(None, Some(None))).unwrap();
    let shown = door1.show("p-aaaaaaaaaa").unwrap();
    assert_eq!(
        (shown["host"].as_str(), shown.get("preferHost")),
        (Some("m1"), None)
    );

    // A machine id that is not one is refused, and nothing is written.
    let invalid = door1
        .set_artifact_hosts(PLAN, &hosts(Some(Some("Not A Machine")), None), &opts)
        .unwrap_err();
    assert_eq!(invalid.code, "host-invalid");

    // A plan pinned to m1: m2 cannot claim it (the text of a claim held there), m1 can.
    door1
        .set_artifact_hosts(PLAN, &hosts(Some(Some("m1")), Some(Some("m2"))), &opts)
        .unwrap();
    let refused = door2.claim(PLAN, "lead", None, None, &opts).unwrap_err();
    assert_eq!(
        backlog_door::refusal_text(&refused),
        "held-other-machine:m1"
    );
    door1.claim(PLAN, "lead", None, None, &opts).unwrap();
    door1
        .set_artifact(PLAN, "running", None, None, &opts)
        .unwrap();

    // Running and held on m1: m2 may not move the pin, but the hint is its own to change.
    let moved = door2
        .set_artifact_hosts(PLAN, &hosts(Some(Some("m2")), None), &opts)
        .unwrap_err();
    assert_eq!(moved.code, "host-change-refused");
    door2
        .set_artifact_hosts(PLAN, &hosts(None, Some(None)), &opts)
        .unwrap();
    let plan = door1.show(PLAN).unwrap();
    assert_eq!(
        (plan["host"].as_str(), plan.get("preferHost")),
        (Some("m1"), None)
    );
    // The pin clears from the machine that runs it.
    door1
        .set_artifact_hosts(PLAN, &hosts(Some(None), None), &opts)
        .unwrap();
    assert!(door1.show(PLAN).unwrap().get("host").is_none());
}

#[test]
fn a_host_a_plan_file_writes_pins_the_plan_unless_a_claim_wrote_it_or_the_record_pins_it() {
    let scene = Scene::new("pin-in-file");
    let (me, claims, pending) = (
        who("m1", true),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let dir = scene
        .project
        .join("plans")
        .join(PLAN.strip_prefix("plan:").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let written = |status: &str, front: &str| {
        std::fs::write(
            dir.join("plan.md"),
            format!("---\nstatus: {status}\n{front}---\n"),
        )
        .unwrap();
        backlog_host::Pins::read(&scene.project).of(&door.view().unwrap(), PLAN)
    };
    let pinned = |front: &str| written("ready", front);

    assert_eq!(pinned("host: m9\n").as_deref(), Some("m9"));
    assert_eq!(pinned(""), None);
    // A comment is no part of the value.
    assert_eq!(pinned("host: m9 # why\n").as_deref(), Some("m9"));
    assert_eq!(pinned("lead: a # x\nhost: m9\n"), None);
    // The lines a claim rendered, still in the file after the claim ended.
    assert_eq!(pinned("lead: lead\nhost: m9\nbase: b\n"), None);
    assert_eq!(written("running", "host: m9\n"), None, "a running plan");

    door.claim(PLAN, "lead", None, None, &WriteOpts::default())
        .unwrap();
    assert_eq!(pinned("host: m9\n"), None, "a claimed plan");

    let pin = fgos_work_item::HostFacts {
        host: Some(Some("m1".to_owned())),
        prefer_host: None,
    };
    door.set_artifact_hosts(PLAN, &pin, &WriteOpts::default())
        .unwrap();
    assert_eq!(pinned("host: m9\n").as_deref(), Some("m1"));
}

/// Three machines over one origin and one record: a clone and a claim door per machine.
struct Fleet<'a> {
    scene: &'a Scene,
    roots: Vec<(String, PathBuf)>,
}

impl<'a> Fleet<'a> {
    fn new(scene: &'a Scene, machines: &[&str]) -> Self {
        let roots = machines
            .iter()
            .map(|m| {
                let dir = scene.base.join(format!("clone-{m}"));
                git(
                    &scene.base,
                    &[
                        "clone",
                        "-q",
                        scene.remote.to_str().unwrap(),
                        dir.to_str().unwrap(),
                    ],
                );
                fixture_fence(&dir);
                (m.to_string(), dir)
            })
            .collect();
        Self { scene, roots }
    }

    fn claims(&self, machine: &str) -> GitClaims<'static> {
        let root = &self.roots.iter().find(|(m, _)| m == machine).unwrap().1;
        GitClaims::open(
            root,
            &machine_state(&self.scene.base, machine),
            machine,
            machine,
        )
        .unwrap()
        .with_handle(machine)
    }

    fn run<T>(&self, machine: &str, serve: impl FnOnce(&Door) -> T) -> T {
        let (me, claims) = (who(machine, true), self.claims(machine));
        let pending = PendingFileStore::under(&self.scene.project);
        serve(&Door {
            log: &self.scene.log,
            caller: &me,
            registry: &self.scene.registry,
            clock: &SystemClock,
            claims: &claims,
            pending: &pending,
        })
    }
}

fn standing(
    of: fgos_work_item::Standing,
) -> impl Fn(&str) -> Result<fgos_work_item::Standing, Refusal> {
    move |_| Ok(of)
}

#[test]
fn a_stale_or_retired_holders_unpinned_claim_is_taken_over_one_epoch_higher_and_the_old_holder_is_fenced(
) {
    use fgos_work_item::Standing::{Fresh, Retired, Stale, Unknown};
    for gone in [Stale, Retired] {
        let scene = Scene::new("takeover");
        let fleet = Fleet::new(&scene, &["m1", "m2"]);
        let opts = WriteOpts::default();
        fleet
            .run("m1", |d| d.claim(PLAN, "lead", Some("b"), None, &opts))
            .unwrap();
        // A fresh or never-seen holder keeps its claim.
        for held in [Fresh, Unknown] {
            let refused = fleet
                .run("m2", |d| {
                    d.take_over(PLAN, "lead", Some("r"), &standing(held), &opts)
                })
                .unwrap_err();
            assert_eq!(refused.code, "holder-fresh");
        }
        let answer = fleet
            .run("m2", |d| {
                d.take_over(PLAN, "lead", Some("silent"), &standing(gone), &opts)
            })
            .unwrap();
        assert_eq!(answer["tookOver"]["from"], "m1");
        assert_eq!(answer["tookOver"]["epoch"], 2);
        let origin = fleet.claims("m1").read_holder(PLAN).unwrap().unwrap();
        assert_eq!((origin.host.as_str(), origin.epoch), ("m2", 2));
        let claim = fleet.run("m2", |d| d.view()).unwrap().artifacts[PLAN]
            .claim
            .clone()
            .unwrap();
        assert_eq!((claim.host.as_str(), claim.epoch), ("m2", 2));
        // The machine that lost the claim is refused `claim-lost` on every claim verb and the new holder is named.
        let lost = fleet
            .run("m1", |d| d.advance(PLAN, "lead", "b2", &opts))
            .unwrap_err();
        assert_eq!(lost.code, "claim-lost");
        assert_eq!(lost.carries["host"], "m2");
        assert_eq!(
            fleet
                .run("m1", |d| d.release(PLAN, "lead", None, &opts))
                .unwrap_err()
                .code,
            "claim-lost"
        );
        // A holder never takes over its own claim.
        assert_eq!(
            fleet
                .run("m2", |d| d.take_over(
                    PLAN,
                    "lead",
                    None,
                    &standing(gone),
                    &opts
                ))
                .unwrap_err()
                .code,
            "held-claimed"
        );
    }
}

#[test]
fn a_pinned_item_is_never_taken_over_even_from_a_silent_holder() {
    let scene = Scene::new("takeover-pinned");
    let fleet = Fleet::new(&scene, &["m1", "m2"]);
    let opts = WriteOpts::default();
    fleet
        .run("m1", |d| d.claim(PLAN, "lead", None, None, &opts))
        .unwrap();
    let pin = fgos_work_item::HostFacts {
        host: Some(Some("m1".into())),
        prefer_host: None,
    };
    fleet
        .run("m1", |d| d.set_artifact_hosts(PLAN, &pin, &opts))
        .unwrap();
    let refused = fleet
        .run("m2", |d| {
            d.take_over(
                PLAN,
                "lead",
                None,
                &standing(fgos_work_item::Standing::Stale),
                &opts,
            )
        })
        .unwrap_err();
    assert_eq!(
        (refused.code.as_str(), refused.carries["host"].as_str()),
        ("item-pinned", Some("m1"))
    );
    assert_eq!(
        fleet.claims("m2").read_holder(PLAN).unwrap().unwrap().host,
        "m1"
    );
}

#[test]
fn a_handoff_gives_the_claim_to_the_named_machine_one_epoch_higher_and_only_the_holder_may_make_it()
{
    let scene = Scene::new("handoff");
    let fleet = Fleet::new(&scene, &["m1", "m2", "m3"]);
    let opts = WriteOpts::default();
    fleet
        .run("m1", |d| d.claim(PLAN, "lead", Some("b"), None, &opts))
        .unwrap();
    // Not the holder: refused, and the claim stays where it was.
    assert!(fleet
        .run("m3", |d| d.handoff(PLAN, "lead", "m2", None, &opts))
        .is_err());
    // Not a machine id, or the machine itself.
    for bad in ["Not A Machine", "m1"] {
        assert_eq!(
            fleet
                .run("m1", |d| d.handoff(PLAN, "lead", bad, None, &opts))
                .unwrap_err()
                .code,
            "host-invalid"
        );
    }
    assert_eq!(
        fleet.claims("m3").read_holder(PLAN).unwrap().unwrap().host,
        "m1"
    );

    let answer = fleet
        .run("m1", |d| {
            d.handoff(PLAN, "lead", "m2", Some("moving"), &opts)
        })
        .unwrap();
    assert_eq!(answer["handedOff"]["epoch"], 2);
    // The receiver reads a ref signed by the giver, naming it as `from`, and holds the claim at the new epoch.
    let origin = fleet.claims("m2").read_holder(PLAN).unwrap().unwrap();
    assert_eq!(
        (origin.host.as_str(), origin.epoch, origin.base.as_str()),
        ("m2", 2, "b")
    );
    let claim = fleet.run("m2", |d| d.view()).unwrap().artifacts[PLAN]
        .claim
        .clone()
        .unwrap();
    assert_eq!((claim.host.as_str(), claim.epoch), ("m2", 2));
    fleet
        .run("m2", |d| d.advance(PLAN, "successor", "b2", &opts))
        .expect("the receiver goes on with the claim");
    assert_eq!(
        fleet
            .run("m1", |d| d.release(PLAN, "successor", None, &opts))
            .unwrap_err()
            .code,
        "claim-lost",
        "the giver no longer holds it"
    );
}

#[test]
fn a_handoff_of_a_pinned_item_goes_only_to_its_pin() {
    let scene = Scene::new("handoff-pinned");
    let fleet = Fleet::new(&scene, &["m1", "m2", "m3"]);
    let opts = WriteOpts::default();
    fleet
        .run("m1", |d| d.claim(PLAN, "lead", None, None, &opts))
        .unwrap();
    let pin = fgos_work_item::HostFacts {
        host: Some(Some("m2".into())),
        prefer_host: None,
    };
    // The pin names another machine than the holder; the claim was taken before it, as a pin set later may be.
    fleet
        .run("m1", |d| d.set_artifact_hosts(PLAN, &pin, &opts))
        .unwrap();
    assert_eq!(
        fleet
            .run("m1", |d| d.handoff(PLAN, "lead", "m3", None, &opts))
            .unwrap_err()
            .code,
        "item-pinned"
    );
    fleet
        .run("m1", |d| d.handoff(PLAN, "lead", "m2", None, &opts))
        .expect("to the pinned machine");
}

#[test]
fn two_machines_taking_over_one_stale_claim_end_with_one_holder() {
    let scene = Scene::new("takeover-race");
    let fleet = Fleet::new(&scene, &["m1", "m2", "m3"]);
    let opts = WriteOpts::default();
    fleet
        .run("m1", |d| d.claim(PLAN, "lead", None, None, &opts))
        .unwrap();
    let barrier = std::sync::Barrier::new(2);
    let results: Vec<Result<Value, Refusal>> = std::thread::scope(|s| {
        let handles: Vec<_> = ["m2", "m3"]
            .into_iter()
            .map(|machine| {
                let (fleet, barrier, opts) = (&fleet, &barrier, &opts);
                s.spawn(move || {
                    barrier.wait();
                    fleet.run(machine, |d| {
                        d.take_over(
                            PLAN,
                            "lead",
                            None,
                            &standing(fgos_work_item::Standing::Stale),
                            opts,
                        )
                    })
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(
        results.iter().filter(|r| r.is_ok()).count(),
        1,
        "{results:?}"
    );
    let refused = results.iter().find_map(|r| r.as_ref().err()).unwrap();
    assert_eq!(refused.code, "held-other-machine");
    let origin = fleet.claims("m1").read_holder(PLAN).unwrap().unwrap();
    assert_eq!(origin.epoch, 2, "one takeover, one epoch step");
    assert_eq!(refused.carries["host"], origin.host);
}

#[test]
fn the_staleness_threshold_is_the_config_key_and_a_retired_machine_judges_retired_at_once() {
    use fgos_identity::presence::{PresenceDoor, PresenceRecord, Verdict};
    let scene = Scene::new("threshold");
    let fleet = Fleet::new(&scene, &["m1", "m2"]);
    let root = |m: &str| fleet.roots.iter().find(|(n, _)| n == m).unwrap().1.clone();
    let (s1, s2) = (
        machine_state(&scene.base, "m1"),
        machine_state(&scene.base, "m2"),
    );
    let (one, two) = (
        presence::OriginPresence::at(root("m1"), s1.clone()),
        presence::OriginPresence::at(root("m2"), s2.clone()),
    );
    // The default lives in the config standard; the project's own value replaces it.
    assert_eq!(one.stale_after_secs().unwrap(), 1800);
    fs::create_dir_all(root("m1").join(".fgos")).unwrap();
    fs::write(
        root("m1").join(".fgos/config.yaml"),
        "supervisor:\n  claimTakeoverAfterSec: 600\n",
    )
    .unwrap();
    assert_eq!(one.stale_after_secs().unwrap(), 600);

    // m2 knows m1 (it read a claim of it), m1 beats; m2 judges it fresh, then retires it: judged retired at once,
    // with no waiting for T, even though the heartbeat is the newest thing m2 has seen.
    fleet
        .run("m1", |d| {
            d.claim(PLAN, "lead", None, None, &WriteOpts::default())
        })
        .unwrap();
    fleet.claims("m2").read_holder(PLAN).unwrap();
    one.heartbeat("one", None).unwrap();
    let verdict = |state: &Path, root: &Path| {
        presence::standings(root, state)
            .unwrap()
            .into_iter()
            .find(|l| l.machine == "m1")
            .map(|l| l.verdict)
            .unwrap()
    };
    assert!(matches!(verdict(&s2, &root("m2")), Verdict::Fresh { .. }));
    let Some(fgos_identity::presence::Found::Record(seen)) =
        two.read(&["m1".into()]).unwrap().pop()
    else {
        panic!("m1 published")
    };
    two.publish(&PresenceRecord::retirement(&s2, "m1", seen.seq + 1, "gone").unwrap())
        .unwrap();
    assert!(matches!(verdict(&s2, &root("m2")), Verdict::Retired { .. }));
}

/// Takes a ref family's lock of `project`'s clone, as another writer of those refs would hold it.
fn hold_ref_lock(project: &Path, lock: &str) -> fgos_holder_lock::Handle {
    use std::os::unix::fs::DirBuilderExt;
    let locks = project.join(".git/fgos/git/locks");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&locks)
        .unwrap();
    match fgos_holder_lock::acquire(
        &fgos_holder_lock::Resource::new(lock, locks.join(format!("{lock}.lock"))),
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Try,
        2000,
    ) {
        fgos_holder_lock::Acquire::Acquired(handle) => handle,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_sync_stalled_on_a_silent_remote_does_not_delay_a_claim() {
    let scene = Scene::new("silent-remote");
    let state = machine_state(&scene.base, "m1");
    // A remote that takes the connection and never answers.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://{}/silent.git", listener.local_addr().unwrap());
    git(&scene.project, &["remote", "add", "silent", &url]);
    let driver = fgos_git::GitDriver::new(&state).unwrap();
    let fgos_git::ResolveRepo::Repository(repo) =
        driver.resolve_repo(&scene.project, &scene.project).unwrap()
    else {
        panic!("a repository");
    };
    fgos_git::RepositoryConfig::ensure_fetch_mapping(
        &driver,
        &repo,
        "silent",
        &fgos_git::publication_fetch_mappings("silent").unwrap(),
        "approve-silent",
    )
    .unwrap();
    let layout = fgos_store_open::Layout::new(repo.common_dir()).unwrap();
    fgos_store_open::prepare_directories(&layout).unwrap();
    let claims = GitClaims::open(&scene.project, &state, "m1", "writer").unwrap();
    std::thread::scope(|threads| {
        let sync = threads.spawn(|| {
            let given = fgos_store_open::Setup {
                state_root: Some(state.clone()),
                ..store_host::setup().unwrap()
            };
            let writer = fgos_store_open::Writer::named("writer");
            let mut store = fgos_store_open::open_for_writing(&scene.project, given, writer)
                .unwrap()
                .unwrap();
            store
                .sync(fgos_store_open::SyncRequest {
                    remote: "silent",
                    no_push: false,
                    opportunistic: false,
                })
                .map(drop)
        });
        let (connection, _) = listener.accept().unwrap();
        assert!(
            matches!(
                fgos_holder_lock::probe(&fgos_store_open::publication_lock(&layout.common_dir)),
                Ok(fgos_holder_lock::Probe::Held)
            ),
            "the stalled sync holds the event seal"
        );
        let asked = std::time::Instant::now();
        claims.create(PLAN, "lead", "m1", &scene.head()).unwrap();
        let held = claims.read_holder(PLAN).unwrap().unwrap();
        assert_eq!(held.holder, "lead");
        claims.advance(PLAN, "successor", &scene.head()).unwrap();
        assert!(
            !sync.is_finished(),
            "the sync is still waiting on its remote"
        );
        assert!(
            asked.elapsed().as_secs() < 8,
            "the claim waited {:?}",
            asked.elapsed()
        );
        drop(connection);
        drop(listener);
        let _ = sync.join().unwrap();
    });
}

/// An earlier release published claim refs holding `event-seal` and could leave its record behind.
#[test]
fn a_claim_record_left_under_event_seal_does_not_stop_the_next_claim_write() {
    use fgos_git::{ExpectedTip, Publication};
    let scene = Scene::new("earlier-claim-record");
    let state = machine_state(&scene.base, "m1");
    let claims = GitClaims::open(&scene.project, &state, "m1", "writer").unwrap();
    claims.create(PLAN, "lead", "m1", &scene.head()).unwrap();
    const EARLIER: &[fgos_git::RefFamily] = &[fgos_git::RefFamily {
        remote: true,
        ..fgos_git::RefFamily::local("refs/fgos/claims/plan/", "event-seal")
    }];
    let driver = fgos_git::GitDriver::new(&state).unwrap();
    let fgos_git::ResolveRepo::Repository(repo) =
        driver.resolve_repo(&scene.project, &scene.project).unwrap()
    else {
        panic!("a repository");
    };
    let layout = fgos_store_open::Layout::new(repo.common_dir()).unwrap();
    fgos_store_open::prepare_directories(&layout).unwrap();
    let reference = fgos_git::RefName::parse("refs/fgos/claims/plan/261201-0000-example").unwrap();
    {
        let seal = fgos_store_open::publication_lock(&layout.common_dir).path;
        let fgos_holder_lock::Acquire::Acquired(mut handle) = fgos_holder_lock::acquire(
            &fgos_holder_lock::Resource::new("event-seal", &seal),
            fgos_holder_lock::Mode::Ex,
            fgos_holder_lock::Wait::Try,
            2000,
        ) else {
            panic!("the seal is free");
        };
        let authority = fgos_git::HolderAuthority::new(
            &repo,
            &mut handle,
            &seal,
            EARLIER,
            reference.clone(),
            "earlier-session",
        )
        .unwrap();
        let port = fgos_git::PublicationPort::new(&driver, authority);
        let ExpectedTip::Oid(tip) = driver
            .resolve_commit_ref(&repo, reference.as_str())
            .unwrap()
            .map_or(ExpectedTip::Absent, ExpectedTip::Oid)
        else {
            panic!("the claim ref is there");
        };
        // A finished record: the earlier release died before compacting it.
        port.compare_and_swap(
            &repo,
            &reference,
            &ExpectedTip::Oid(tip.clone()),
            &ExpectedTip::Oid(tip),
            "earlier-record",
        )
        .unwrap();
        fgos_holder_lock::release(handle);
    }
    claims.advance(PLAN, "successor", &scene.head()).unwrap();
    assert_eq!(
        claims.read_holder(PLAN).unwrap().unwrap().holder,
        "successor"
    );
}

#[test]
fn drain_ref_chains_leaves_no_record_of_a_claim_publication() {
    use fgos_git::{ExpectedTip, Publication};
    let scene = Scene::new("drain-verb");
    let state = machine_state(&scene.base, "m1");
    GitClaims::open(&scene.project, &state, "m1", "writer")
        .unwrap()
        .create(PLAN, "lead", "m1", &scene.head())
        .unwrap();
    let driver = fgos_git::GitDriver::new(&state).unwrap();
    let fgos_git::ResolveRepo::Repository(repo) =
        driver.resolve_repo(&scene.project, &scene.project).unwrap()
    else {
        panic!("a repository");
    };
    let reference = fgos_git::RefName::parse("refs/fgos/claims/plan/261201-0000-example").unwrap();
    // A record kept under this release's lock, which a release that binds `event-seal` would be refused by.
    {
        let resource = fgos_git::ref_lock(&repo, &[backlog_door::PLAN_CLAIMS], &reference).unwrap();
        let mut handle = hold_ref_lock(&scene.project, "claim-ref");
        let authority = fgos_git::HolderAuthority::new(
            &repo,
            &mut handle,
            &resource.path,
            &[backlog_door::PLAN_CLAIMS],
            reference.clone(),
            "writer",
        )
        .unwrap();
        let tip = ExpectedTip::Oid(
            driver
                .resolve_commit_ref(&repo, reference.as_str())
                .unwrap()
                .unwrap(),
        );
        fgos_git::PublicationPort::new(&driver, authority)
            .compare_and_swap(&repo, &reference, &tip, &tip, "kept-record")
            .unwrap();
        fgos_holder_lock::release(handle);
    }
    let mut drain_verb = Command::new(env!("CARGO_BIN_EXE_fgos"));
    drain_verb
        .args(["internal", "git", "drain-ref-chains"])
        .current_dir(&scene.project);
    drain_verb.env("FGOS_STATE_HOME", &state);
    let out = drain_verb.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let drain: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(drain["left"], serde_json::json!([]), "{text}");
    assert!(
        drain["compacted"].to_string().contains("kept-record"),
        "{text}"
    );
}

const SHORT_TALK: &str = "discussion:ds-aaaaaaaaaa";
const LONG_TALK: &str = "discussion:ds-aaaaaaaaaa-topic";
const SHORT_REF: &str = "refs/fgos/claims/discussion/ds-aaaaaaaaaa";
const LONG_REF: &str = "refs/fgos/claims/discussion/ds-aaaaaaaaaa-topic";

/// A scene whose checkout holds the discussion's directory, and the host's door as machine `m1`.
struct Talk {
    scene: Scene,
    state: PathBuf,
}

impl Talk {
    fn new(label: &str) -> Self {
        let scene = Scene::new(label);
        fs::create_dir_all(scene.project.join("plans/discussions/ds-aaaaaaaaaa-topic")).unwrap();
        let state = machine_state(&scene.base, "m1");
        git(&scene.project, &["config", "fgos.machineid", "m1"]);
        // A read before the first write finds the Store's directories.
        let common = scene
            .project
            .join(git(&scene.project, &["rev-parse", "--git-common-dir"]));
        let layout = fgos_store_open::Layout::new(&common).unwrap();
        fgos_store_open::prepare_directories(&layout).unwrap();
        Self { scene, state }
    }

    /// The claims of another machine, or of an earlier release, which publishes the address it is given.
    fn raw(&self, machine: &str) -> GitClaims<'static> {
        GitClaims::open(
            &self.scene.project,
            &machine_state(&self.scene.base, machine),
            machine,
            machine,
        )
        .unwrap()
    }

    fn call(&self, call: portfolio::DoorCall) -> Result<Value, String> {
        let caller = portfolio::AddCaller {
            persona: "planner".into(),
            handle: "sam".into(),
            writer: "host-writer".into(),
            machine: "m1".into(),
            is_agent: false,
        };
        let payload = || Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        backlog_host::run_call_with_state_root(
            &self.scene.project,
            payload,
            &call,
            &caller,
            &self.state,
        )
        .map_err(|refusal| refusal.detail)
    }

    fn claim(&self, address: &str) -> Result<Value, String> {
        self.call(portfolio::DoorCall {
            sub: "claim".into(),
            positional: vec![address.into()],
            holder: Some("planner".into()),
            claim_base: Some(self.scene.head()),
            ..Default::default()
        })
    }

    fn release(&self, address: &str) -> Result<Value, String> {
        self.call(portfolio::DoorCall {
            sub: "claim".into(),
            positional: vec![address.into()],
            holder: Some("planner".into()),
            release: true,
            ..Default::default()
        })
    }

    fn show(&self, address: &str) -> Value {
        self.call(portfolio::DoorCall {
            sub: "show".into(),
            positional: vec![address.into()],
            ..Default::default()
        })
        .unwrap()
    }

    fn status(&self, address: &str, status: &str) {
        self.call(portfolio::DoorCall {
            sub: "set".into(),
            positional: vec![address.into()],
            status: Some(status.into()),
            ..Default::default()
        })
        .unwrap();
    }

    fn refs(&self) -> Vec<String> {
        git(
            &self.scene.remote,
            &["for-each-ref", "--format=%(refname)", "refs/fgos/claims"],
        )
        .lines()
        .map(str::to_owned)
        .collect()
    }
}

// Why no existing test proves it: none writes a status with a claim, or releases a claim judged before the next one.
#[test]
fn a_reopening_claim_writes_the_status_first_and_a_stale_release_keeps_the_claim() {
    let talk = Talk::new("reopening-claim");
    let call = |sub: &str, status: Option<&str>, judged: Option<portfolio::Judged>| {
        talk.call(portfolio::DoorCall {
            sub: sub.into(),
            positional: vec![SHORT_TALK.into()],
            holder: Some("planner".into()),
            status: status.map(str::to_owned),
            release: judged.is_some(),
            // Every plain take carries one replay key, so a key never tells two claims apart.
            key: (sub == "claim" && status.is_none() && judged.is_none()).then(|| "same".into()),
            claim_base: Some(talk.scene.head()),
            judged,
            ..Default::default()
        })
    };
    let judge = || {
        let shown = talk.show(SHORT_TALK);
        portfolio::Judged {
            claim: (
                shown["claim"]["id"].as_str().map(str::to_owned),
                shown["claim"]["epoch"].as_u64().unwrap(),
            ),
            status: shown["status"].as_str().map(str::to_owned),
        }
    };
    call("set", Some("paused"), None).unwrap();

    let other = talk.raw("m2");
    other.create(SHORT_TALK, "planner", "m2", "base").unwrap();
    assert_eq!(
        call("claim", Some("open"), None).unwrap_err(),
        "held-other-machine:m2"
    );
    assert_eq!(talk.show(SHORT_TALK)["status"], "paused");
    other.delete(SHORT_TALK, "planner").unwrap();

    // A status that cannot be written gives the ref back: nothing of the take is left.
    call("claim", Some("not-a-status"), None).unwrap_err();
    assert!(talk.refs().is_empty(), "{:?}", talk.refs());
    assert!(talk.show(SHORT_TALK)["claim"].is_null());

    call("claim", Some("open"), None).unwrap();
    assert_eq!(talk.show(SHORT_TALK)["status"], "open");
    talk.release(SHORT_TALK).unwrap();

    // The same holder takes the claim again with the same replay key. A key is refused twice on one address, so the
    // second take goes under the short one, which a claim keeps once two directories name the discussion.
    call("claim", None, None).unwrap();
    let before = judge();
    talk.release(SHORT_TALK).unwrap();
    fs::create_dir(
        talk.scene
            .project
            .join("plans/discussions/ds-aaaaaaaaaa-other"),
    )
    .unwrap();
    call("claim", None, None).unwrap();
    let refused = call("claim", None, Some(before)).unwrap_err();
    assert!(refused.contains("judged-claim-changed"), "{refused}");
    // The judged claim, under another status than the judged one.
    let before = judge();
    call("set", Some("paused"), None).unwrap();
    let refused = call("claim", None, Some(before)).unwrap_err();
    assert!(refused.contains("judged-claim-changed"), "{refused}");
    assert_eq!(talk.refs().len(), 1);
    assert_eq!(talk.show(SHORT_TALK)["claim"]["holder"], "planner");

    call("claim", None, Some(judge())).unwrap();
    assert!(talk.refs().is_empty());

    // A status written while a release deletes the ref waits for that release. Origin holds the delete open here.
    talk.claim(SHORT_TALK).unwrap();
    git(
        &talk.scene.remote,
        &["config", "core.filesRefLockTimeout", "60000"],
    );
    // Two directories name the discussion by now, so the claim is under the short address.
    let lock = talk.scene.remote.join(format!("{SHORT_REF}.lock"));
    fs::write(&lock, "").unwrap();
    let (held, during) = std::thread::scope(|scope| {
        let pause = || std::thread::sleep(std::time::Duration::from_secs(3));
        let release = scope.spawn(|| talk.release(SHORT_TALK));
        pause();
        let reopen = scope.spawn(|| talk.status(SHORT_TALK, "open"));
        pause();
        let held = !release.is_finished();
        let during = talk.show(SHORT_TALK)["status"].clone();
        fs::remove_file(&lock).unwrap();
        release.join().unwrap().unwrap();
        reopen.join().unwrap();
        (held, during)
    });
    assert!(held, "the delete was not held open");
    assert_eq!(during, "paused");
    assert_eq!(talk.show(SHORT_TALK)["status"], "open");
}

#[test]
fn an_earlier_releases_planner_claim_excludes_a_claim_under_the_short_address() {
    let talk = Talk::new("old-claims-first");
    talk.raw("m2")
        .create(LONG_TALK, "planner", "m2", "base")
        .unwrap();
    for address in [SHORT_TALK, LONG_TALK] {
        assert_eq!(
            talk.claim(address).unwrap_err(),
            "held-other-machine:m2",
            "{address}"
        );
    }
    assert_eq!(talk.refs(), [LONG_REF]);
}

#[test]
fn a_claim_under_the_short_address_excludes_an_earlier_releases_planner_claim() {
    let talk = Talk::new("new-claims-first");
    talk.claim(SHORT_TALK).unwrap();
    // The ref keeps the directory form, the one an earlier release writes.
    assert_eq!(talk.refs(), [LONG_REF]);
    let lost = talk
        .raw("m2")
        .create(LONG_TALK, "planner", "m2", "base")
        .unwrap_err();
    assert_eq!(backlog_door::refusal_text(&lost), "held-other-machine:m1");
    // One claim, read and released under either form; its id is recorded with its epoch.
    let made = git(&talk.scene.remote, &["rev-parse", LONG_REF]);
    for address in [SHORT_TALK, LONG_TALK] {
        let shown = talk.show(address);
        assert_eq!(shown["claim"]["id"], made.as_str(), "{address}");
        assert_eq!(shown["claim"]["epoch"], 1, "{address}");
    }
    assert_eq!(talk.claim(LONG_TALK).unwrap_err(), "held-claimed:planner");
    talk.release(SHORT_TALK).unwrap();
    assert!(talk.refs().is_empty());
    assert_eq!(talk.show(LONG_TALK)["claim"], Value::Null);
}

#[test]
fn a_claim_left_under_the_short_ref_is_honoured_and_released_under_its_own_name() {
    let talk = Talk::new("short-ref");
    talk.raw("m2")
        .create(SHORT_TALK, "planner", "m2", "base")
        .unwrap();
    for address in [SHORT_TALK, LONG_TALK] {
        assert_eq!(
            talk.claim(address).unwrap_err(),
            "held-other-machine:m2",
            "{address}"
        );
    }
    assert_eq!(talk.refs(), [SHORT_REF]);
    // Its holder, asked under the directory form, moves and releases that same ref.
    let holder = talk.raw("m2");
    assert_eq!(
        holder.read_holder(LONG_TALK).unwrap().unwrap().claim_ref,
        SHORT_REF
    );
    holder.advance(LONG_TALK, "planner", "next").unwrap();
    assert_eq!(talk.refs(), [SHORT_REF]);
    holder.delete(LONG_TALK, "planner").unwrap();
    assert!(talk.refs().is_empty());
}

#[test]
fn the_latest_status_of_a_discussion_reads_under_both_address_forms() {
    let talk = Talk::new("latest-status");
    talk.status(SHORT_TALK, "open");
    assert_eq!(talk.show(LONG_TALK)["status"], "open");
    talk.status(LONG_TALK, "paused");
    assert_eq!(talk.show(SHORT_TALK)["status"], "paused");
    talk.status(SHORT_TALK, "open");
    assert_eq!(talk.show(LONG_TALK)["status"], "open");
}

/// The seat as one machine reaches it from its own clone at `now`.
fn seat_of(scene: &Scene, machine: &str, now: u64) -> allocator_seat::OriginSeat {
    let clone = scene.base.join(format!("clone-{machine}"));
    if !clone.exists() {
        git(
            &scene.base,
            &[
                "clone",
                "-q",
                scene.remote.to_str().unwrap(),
                clone.to_str().unwrap(),
            ],
        );
        fixture_fence(&clone);
    }
    let state = machine_state(&scene.base, machine);
    allocator_seat::OriginSeat::new(&clone, &state, machine, machine, now)
}

const SEAT_REF: &str = "refs/fgos/allocator/seat";
/// The default of `supervisor.claimTakeoverAfterSec`.
const TAKEOVER: u64 = 1800;

fn seat_tip(scene: &Scene) -> String {
    git(&scene.remote, &["rev-parse", SEAT_REF])
}

fn holder(seat: &fgos_supervision::allocator::snapshot::SeatState) -> (&str, u64) {
    (seat.holder.as_deref().unwrap_or(""), seat.epoch)
}

#[test]
fn two_machines_racing_for_an_absent_seat_leave_one_holder_above_the_ledger() {
    use fgos_supervision::allocator::ports::Seat;
    let scene = Scene::new("seat-race");
    let seats = [seat_of(&scene, "m1", 100), seat_of(&scene, "m2", 100)];
    let barrier = std::sync::Barrier::new(2);
    let held: Vec<_> = std::thread::scope(|threads| {
        let running: Vec<_> = seats
            .iter()
            .map(|seat| {
                let barrier = &barrier;
                threads.spawn(move || {
                    barrier.wait();
                    seat.hold(7).unwrap()
                })
            })
            .collect();
        running.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert_eq!(holder(&held[0]), holder(&held[1]), "{held:?}");
    assert_eq!(held[0].epoch, 8);
    let doc: Value = serde_json::from_str(&git(
        &scene.remote,
        &["show", "-s", "--format=%B", SEAT_REF],
    ))
    .unwrap();
    assert_eq!(doc["host"], holder(&held[0]).0);
    assert_eq!(doc["sig"]["machineId"], doc["host"]);
}

#[test]
fn a_seat_that_stands_past_the_limit_is_taken_once_even_from_a_present_holder() {
    use fgos_supervision::allocator::ports::Seat;
    let scene = Scene::new("seat-stale");
    let first = seat_of(&scene, "m1", 100).hold(0).unwrap();
    assert_eq!(holder(&first), ("m1", 1));
    // The holder is alive (its presence is fresh), its runs just never succeed.
    presence::OriginPresence::at(
        scene.base.join("clone-m1"),
        machine_state(&scene.base, "m1"),
    )
    .heartbeat("one", None)
    .unwrap();
    // The other machine counts on its own clock, from when it first saw the value.
    for now in [50_000, 50_000 + TAKEOVER] {
        assert_eq!(
            holder(&seat_of(&scene, "m2", now).hold(0).unwrap()),
            ("m1", 1),
            "{now}"
        );
    }
    let taken = seat_of(&scene, "m2", 50_001 + TAKEOVER).hold(0).unwrap();
    assert_eq!(holder(&taken), ("m2", 2));
    let tip = seat_tip(&scene);
    // The old holder sees the new one, can no longer renew, and does not take the seat straight back.
    let late = seat_of(&scene, "m1", 50_002 + TAKEOVER);
    assert_eq!(holder(&late.hold(0).unwrap()), ("m2", 2));
    assert!(late.succeeded(&first).is_err());
    assert_eq!(seat_tip(&scene), tip);
}

#[test]
fn a_successful_run_renews_the_seat_at_most_every_sixth_of_the_limit_and_keeps_it() {
    use fgos_supervision::allocator::ports::Seat;
    let scene = Scene::new("seat-renew");
    let seat = seat_of(&scene, "m1", 100).hold(0).unwrap();
    seat_of(&scene, "m1", 100).succeeded(&seat).unwrap();
    let renewed = seat_tip(&scene);
    assert_eq!(
        seat_of(&scene, "m2", 100).hold(0).unwrap().succeeded_at,
        Some(100)
    );
    seat_of(&scene, "m1", 99 + TAKEOVER / 6)
        .succeeded(&seat)
        .unwrap();
    assert_eq!(seat_tip(&scene), renewed, "too soon to write again");
    seat_of(&scene, "m1", 100 + TAKEOVER / 6)
        .succeeded(&seat)
        .unwrap();
    assert_ne!(seat_tip(&scene), renewed);
    // The other machine saw the older value long ago; the renewed one starts its count again.
    let other = seat_of(&scene, "m2", 101 + TAKEOVER).hold(0).unwrap();
    assert_eq!(holder(&other), ("m1", 1));
}

#[test]
fn a_given_up_seat_is_kept_without_a_holder_and_taken_at_once_above_both_epochs() {
    use fgos_supervision::allocator::ports::Seat;
    let scene = Scene::new("seat-given-up");
    seat_of(&scene, "m1", 100).hold(3).unwrap();
    // Only the holder gives it up.
    let tip = seat_tip(&scene);
    seat_of(&scene, "m2", 100).give_up().unwrap();
    assert_eq!(seat_tip(&scene), tip);
    seat_of(&scene, "m1", 101).give_up().unwrap();
    assert_ne!(seat_tip(&scene), tip, "the ref stays, rewritten");
    let taken = seat_of(&scene, "m2", 102).hold(2).unwrap();
    assert_eq!(holder(&taken), ("m2", 5));
}

#[test]
fn a_busy_seat_lock_skips_the_run_instead_of_finding_no_holder() {
    use fgos_supervision::allocator::ports::Seat;
    let scene = Scene::new("seat-busy");
    seat_of(&scene, "m1", 100).hold(0).unwrap();
    let tip = seat_tip(&scene);
    let other = seat_of(&scene, "m2", 100);
    let clone = scene.base.join("clone-m2");
    // The claim refs' lock is another family's: it does not stop the seat.
    let claims = hold_ref_lock(&clone, "claim-ref");
    assert_eq!(holder(&other.hold(0).unwrap()), ("m1", 1));
    fgos_holder_lock::release(claims);
    let busy = hold_ref_lock(&clone, "allocator-seat-ref");
    let asked = std::time::Instant::now();
    let refused = other.hold(0).unwrap_err();
    assert!(refused.detail.starts_with("lock-busy"), "{refused}");
    assert!(asked.elapsed().as_secs() < 8, "{:?}", asked.elapsed());
    fgos_holder_lock::release(busy);
    assert_eq!(seat_tip(&scene), tip);
}

#[test]
fn claims_of_origin_are_read_in_as_many_remote_calls_for_six_as_for_one() {
    let scene = Scene::new("claims-batch");
    let writer_state = machine_state(&scene.base, "m2");
    let writer = GitClaims::open(&scene.project, &writer_state, "m2", "writer").unwrap();
    let real = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let (log, wrapper) = (scene.base.join("git.log"), scene.base.join("git-logged"));
    fgos_process::test_support::install_script(
        &wrapper,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.trim()
        )
        .as_bytes(),
    );
    let driver = fgos_git::GitDriver::new(&scene.base)
        .unwrap()
        .with_git_program(&wrapper)
        .unwrap();
    let reader = GitClaims::open_with_driver(
        &scene.project,
        driver,
        &machine_state(&scene.base, "m1"),
        "m1",
        "reader",
    )
    .unwrap();
    let read = |wanted: &dyn Fn(&str) -> bool| {
        fs::write(&log, "").unwrap();
        let mut found: Vec<String> = reader
            .claims_on_origin(wanted)
            .unwrap()
            .into_iter()
            .map(|(address, held)| format!("{address} {} {}", held.holder, held.host))
            .collect();
        found.sort();
        let remote = fs::read_to_string(&log)
            .unwrap()
            .lines()
            .filter(|l| l.contains(" ls-remote ") || l.contains(" fetch "))
            .count();
        (found, remote)
    };
    let claim = |id: &str| {
        writer
            .create(&format!("discussion:{id}"), "lead", "m2", "base")
            .unwrap();
    };
    claim("ds-0");
    let (found, one) = read(&|_| true);
    assert_eq!(found, ["discussion:ds-0 lead m2"]);
    for n in 1..6 {
        claim(&format!("ds-{n}"));
    }
    // A ref whose document no longer matches its signature answers for itself alone.
    let signed = "refs/fgos/claims/discussion/ds-0";
    let commit = git(&scene.remote, &["cat-file", "commit", signed]);
    let forged = commit
        .split_once("\n\n")
        .unwrap()
        .1
        .replace("\"lead\"", "\"reviewer\"");
    let tree = format!("{signed}^{{tree}}");
    let forged = git(
        &scene.remote,
        &[
            "-c",
            "user.name=x",
            "-c",
            "user.email=x@x",
            "commit-tree",
            &tree,
            "-m",
            &forged,
        ],
    );
    git(
        &scene.remote,
        &["update-ref", "refs/fgos/claims/discussion/forged", &forged],
    );
    let (found, six) = read(&|_| true);
    assert_eq!(
        found,
        (0..6)
            .map(|n| format!("discussion:ds-{n} lead m2"))
            .collect::<Vec<_>>()
    );
    assert_eq!((one, six), (2, 2), "one listing and one fetch");
    let (found, _) = read(&|address| address == "discussion:ds-3");
    assert_eq!(found, ["discussion:ds-3 lead m2"]);
    assert_eq!(
        read(&|_| false),
        (vec![], 1),
        "nothing wanted is not fetched"
    );
    let refused = reader.read_holder("discussion:forged").unwrap_err();
    assert_eq!(refused.code, "claim-signature-invalid", "{refused:?}");
    let unreadable: Vec<String> = reader
        .claim_refs_on_origin(|_| true)
        .unwrap()
        .into_iter()
        .filter_map(|(address, held)| held.is_none().then_some(address))
        .collect();
    assert_eq!(unreadable, ["discussion:forged"]);
}

/// The built binary over two machines and one origin: how a machine is named, and what a pin answers.
mod pins_in_words {
    use super::two_machines::{data, git, said, Machine, World};
    use serde_json::Value;

    fn alias(machine: &Machine, name: &str) {
        data(&machine.run(&["identity", "machine", "--alias", name, "--json"]));
    }

    fn set(machine: &Machine, address: &str, flags: &[&str]) -> Value {
        data(&machine.run(&[&["backlog", "set", address], flags, &["--json"]].concat()))
    }

    fn show(machine: &Machine, address: &str) -> Value {
        data(&machine.run(&["backlog", "show", address, "--json"]))
    }

    fn placement(answer: &Value) -> &str {
        answer["placement"]
            .as_str()
            .unwrap_or_else(|| panic!("{answer}"))
    }

    /// Both machines named, `b` published on origin, `a` a project the allocator's view can be read in.
    fn world(tag: &str) -> World {
        let world = World::new(tag);
        alias(&world.a, "alpha");
        alias(&world.b, "beta");
        data(&world.b.run(&["presence", "heartbeat", "--json"]));
        world.a.knows(&world.b, &world.b.id);
        world.a.watch();
        world
    }

    #[test]
    fn a_machine_is_named_by_its_short_name_or_id_and_an_unknown_or_shared_name_writes_nothing() {
        let world = world("named");
        let (a, b, item) = (&world.a, &world.b, world.item.as_str());
        assert!(show(a, item).get("placement").is_none());

        set(a, item, &["--host", "beta"]);
        assert_eq!(show(a, item)["host"], b.id.as_str());
        set(a, item, &["--prefer-host", &a.id]);
        assert_eq!(show(a, item)["preferHost"], a.id.as_str());
        set(a, item, &["--prefer-host", "alpha"]);
        assert_eq!(show(a, item)["preferHost"], a.id.as_str());

        let refused = |flags: &[&str], code: &str, carries: &[&str]| {
            let before = show(a, item)["version"].clone();
            let out = a.run(&[&["backlog", "set", item], flags, &["--json"]].concat());
            assert!(!out.status.success(), "{}", said(&out));
            for part in [code].iter().chain(carries) {
                assert!(said(&out).contains(part), "{part}: {}", said(&out));
            }
            assert_eq!(show(a, item)["version"], before, "nothing is written");
        };
        refused(
            &["--host", "gamma"],
            "host-unknown",
            &["alpha", "beta", &a.id, &b.id],
        );
        refused(&["--prefer-host", "fg-gone-000000"], "host-unknown", &[]);
        alias(a, "beta");
        refused(&["--host", "beta"], "host-ambiguous", &[&a.id, &b.id]);
    }

    #[test]
    fn a_pin_answers_in_words_the_machine_the_items_ahead_what_runs_elsewhere_and_the_undo() {
        let world = world("words");
        let (a, b, item) = (&world.a, &world.b, world.item.as_str());
        let row = a.root.join("second.json");
        std::fs::write(
            &row,
            serde_json::json!({ "title": "Paint the door", "why": "It peels.",
                "doneWhen": "It is painted.", "notes": "fixture", "area": "workflow" })
            .to_string(),
        )
        .unwrap();
        let added = data(&a.run(&["backlog", "add", "--input", row.to_str().unwrap(), "--json"]));
        let second = added["id"].as_str().unwrap();
        for id in [item, second] {
            set(a, id, &["--ceiling", "execute"]);
        }

        // A discovery runs here while the owner sends the item to the other machine.
        let mut running = a.discover_slowly(item, 20);
        let answer = set(a, item, &["--host", "beta"]);
        let words = placement(&answer);
        for part in [
            format!("{item} is pinned to beta ({}).", b.id),
            "No item is ahead of it there.".to_owned(),
            format!(
                "discussion:{item} still runs on alpha ({}) and ends there.",
                a.id
            ),
            format!("To undo: fgos backlog set {item} --no-host"),
        ] {
            assert!(words.contains(&part), "{part}: {words}");
        }
        running.wait().unwrap();

        set(a, second, &["--host", "beta"]);
        let shown = show(a, second);
        let words = placement(&shown);
        let behind = placement(&show(a, item)).contains("1 item is ahead of it there.");
        assert!(
            behind || words.contains("1 item is ahead of it there."),
            "one of the two waits behind the other: {words}"
        );

        // A machine known by its key and never heard from.
        let silent = "fg-silent-abc123";
        a.knows(b, silent);
        let answer = set(a, second, &["--host", silent]);
        let words = placement(&answer);
        assert!(
            words.contains(&format!("{silent} has not been heard from.")),
            "{words}"
        );

        // A pin only the plan's file writes: the record's command clears nothing, so the line is named.
        set(a, second, &["--no-host"]);
        let dir = "261227-0000-paint";
        std::fs::create_dir_all(a.root.join("plans").join(dir)).unwrap();
        std::fs::write(
            a.root.join("plans").join(dir).join("plan.md"),
            format!("---\ncontract: plan-v1\ntitle: paint\nstatus: draft\npriority: P2\nhost: {silent}\nsource:\n  - {second}\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Paint\n"),
        )
        .unwrap();
        // The allocator reads the plans trunk holds.
        git(&a.root, &["add", "plans"]);
        git(&a.root, &["commit", "-q", "-m", "plan"]);
        git(&a.root, &["pull", "-q", "--rebase", "origin", "main"]);
        git(&a.root, &["push", "-q", "origin", "HEAD:main"]);
        let answer = set(a, &format!("plan:{dir}"), &["--no-host"]);
        let words = placement(&answer);
        assert!(
            words.contains(&format!("remove the `host:` line of plans/{dir}/plan.md")),
            "{words}"
        );
        assert!(!words.contains("--no-host"), "{words}");
    }
}

#[test]
fn an_owners_intent_is_recorded_first_and_raises_the_ceiling_to_its_stage_but_never_lowers_it() {
    let scene = Scene::new("intent-ceiling");
    let (me, claims, pending) = (
        who("m1", false),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("work-items.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    let id = "p-aaaaaaaaaa";
    door.add(&row(id), &WriteOpts::default()).unwrap();
    let intend = |word: &str, ceiling: Option<&str>| {
        door.set(
            id,
            &SetItem {
                intent: Some(word.into()),
                intent_by_owner: true,
                ceiling: ceiling.map(str::to_owned),
                ..Default::default()
            },
            &WriteOpts::default(),
        )
    };
    let held = || {
        let view = door.view().unwrap();
        let item = &view.items[id];
        (
            item.intent.as_ref().map(|i| format!("{} {}", i.word, i.by)),
            item.ceiling.clone(),
        )
    };
    let expect = |word: &str, ceiling: &str| (Some(format!("{word} owner")), Some(ceiling.into()));

    // Absent: raised to the word's stage, after the intent is written.
    let answer = intend("discuss", None).unwrap();
    assert_eq!(answer["versions"].as_array().unwrap().len(), 2, "{answer}");
    assert_eq!(held(), expect("discuss", "shape"));
    let events = scene.log.0.lock().unwrap().clone();
    assert!(
        matches!(&events[events.len() - 2].1, Event::FactsSet(f) if f.intent.is_some())
            && matches!(&events[events.len() - 1].1, Event::CeilingSet(_))
    );
    // Lower: raised. Higher: kept.
    intend("plan", None).unwrap();
    assert_eq!(held(), expect("plan", "plan"));
    let answer = intend("investigate", None).unwrap();
    assert_eq!(answer["versions"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(held(), expect("investigate", "plan"));
    // A lower ceiling named in the same call does not undercut the word's stage.
    intend("plan", Some("discover")).unwrap();
    assert_eq!(held(), expect("plan", "plan"));
    // Nor does it lower a higher ceiling already held, even when it names the word's own stage.
    intend("discuss", Some("shape")).unwrap();
    assert_eq!(held(), expect("discuss", "plan"));
    // A ceiling that names no stage is refused, never replaced by the word's stage.
    let before = door.view().unwrap().version(id).to_owned();
    assert_eq!(
        intend("plan", Some("nowhere")).unwrap_err().code,
        "invalid-ceiling"
    );
    assert_eq!(door.view().unwrap().version(id), before);
    intend("plan", None).unwrap();
    // An empty word clears the intent and leaves the ceiling.
    intend("", None).unwrap();
    assert_eq!(held(), (None, Some("plan".into())));

    let before = door.view().unwrap().version(id).to_owned();
    assert_eq!(intend("ship", None).unwrap_err().code, "intent-unknown");
    let refused = door
        .set(
            id,
            &SetItem {
                intent: Some("plan".into()),
                intent_by_owner: true,
                intent_input_missing: true,
                ..Default::default()
            },
            &WriteOpts::default(),
        )
        .unwrap_err();
    assert_eq!(refused.code, "intent-needs-done-when");
    assert_eq!(door.view().unwrap().version(id), before);
}

#[test]
fn only_a_person_or_the_secretary_writes_an_intent_and_a_refused_call_writes_nothing() {
    const NAME: &str =
        "only_a_person_or_the_secretary_writes_an_intent_and_a_refused_call_writes_nothing";
    if in_child_process(NAME, "FGOS_TEST_INTENT_CALLERS") {
        return;
    }
    // A person's terminal has no head behind it, whatever started this test run.
    std::env::remove_var("FGOS_HEAD_ROLE");
    let talk = Talk::new("intent-callers");
    let id = "p-aaaaaaaaaa";
    let bare = "p-bbbbbbbbbb";
    let file = |id: &str, body: &str| {
        let path = format!("plans/backlog/{id}-a-row.md");
        let text = format!(
            "---\nid: {id}\ntitle: Row {id}\nstatus: proposed\narea: platform\ncreated: 2026-11-20\n---\n\n{body}"
        );
        fs::create_dir_all(talk.scene.project.join("plans/backlog")).unwrap();
        fs::write(talk.scene.project.join(&path), text).unwrap();
        path
    };
    let paths = [
        file(id, "# Why\n\nbecause\n\n# Done when\n\ndone\n"),
        file(bare, "# Why\n\nbecause\n"),
    ];
    let call = |persona: &str, is_agent: bool, call: portfolio::DoorCall| {
        let caller = portfolio::AddCaller {
            persona: persona.into(),
            handle: "sam".into(),
            writer: "host-writer".into(),
            machine: "m1".into(),
            is_agent,
        };
        let payload = || Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        backlog_host::run_call_with_state_root(
            &talk.scene.project,
            payload,
            &call,
            &caller,
            &talk.state,
        )
        .map_err(|refusal| refusal.code)
    };
    for path in paths {
        let import = portfolio::DoorCall {
            sub: "import".into(),
            positional: vec![path],
            ..Default::default()
        };
        call("secretary", true, import).unwrap();
    }
    let set = |target: &str, word: &str| portfolio::DoorCall {
        sub: "set".into(),
        positional: vec![target.into()],
        intent: Some(word.into()),
        ..Default::default()
    };
    let show = |target: &str| {
        let show = portfolio::DoorCall {
            sub: "show".into(),
            positional: vec![target.into()],
            ..Default::default()
        };
        call("reader", false, show).unwrap()
    };

    let untouched = show(id)["version"].clone();
    for (persona, is_agent) in [
        ("lead", true),
        ("planner", true),
        ("shaper", true),
        ("supervisor", true),
        ("agent", true),
        ("planner", false),
    ] {
        assert_eq!(
            call(persona, is_agent, set(id, "discuss")).unwrap_err(),
            "intent-owner-only",
            "{persona}"
        );
    }
    let shown = show(id);
    assert_eq!(shown["version"], untouched, "nothing is written: {shown}");
    assert_eq!(shown.get("intent"), None, "{shown}");

    call("agent", false, set(id, "discuss")).unwrap();
    assert_eq!(show(id)["intent"]["word"], "discuss");
    call("secretary", true, set(id, "plan")).unwrap();
    let shown = show(id);
    assert_eq!(shown["intent"]["word"], "plan", "{shown}");
    assert_eq!(shown["intent"]["by"], "owner", "{shown}");
    assert_eq!(shown["ceiling"], "plan", "{shown}");

    assert_eq!(
        call("secretary", true, set(bare, "plan")).unwrap_err(),
        "intent-needs-done-when"
    );
    assert_eq!(show(bare).get("intent"), None);
    assert_eq!(
        call("secretary", true, set(SHORT_TALK, "discuss")).unwrap_err(),
        "intent-item-only"
    );
}

// ---- closing a plan with its rows ------------------------------------------------------------------------------
// Why no existing test proves these: the single row's `done` is proved above; no test wrote a plan's end with its rows.

const CLOSING: &str = "261231-0000-closing";
const ROW_A: &str = "p-aaaaaaaaaa";
const ROW_B: &str = "p-bbbbbbbbbb";

/// The caller of a close on the scene's machine: the lead that holds the plan.
fn closer() -> portfolio::AddCaller {
    portfolio::AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "m1/sam".into(),
        machine: "m1".into(),
        is_agent: true,
    }
}

/// A scene with a Store, a shipped payload and the backlog rows `rows`.
fn closing_scene(label: &str, rows: &[&str]) -> Scene {
    let scene = Scene::with_store(label);
    SHIPPED_PAYLOAD
        .set(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .unwrap();
    for id in rows {
        let row = portfolio::NewBacklogRow {
            id: (*id).into(),
            title: format!("Row {id}"),
            priority: "P2".into(),
            area: "supervision".into(),
            path: format!("plans/backlog/{id}-row.md"),
            prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
            discovered_from: None,
            value: None,
            work_type: None,
        };
        backlog_host::record_row(&scene.project, shipped_payload_root, &row, &closer()).unwrap();
    }
    scene
}

/// Writes `plans/<CLOSING>/plan.md` with `front` and publishes it on origin's trunk.
fn publish_plan(scene: &Scene, front: &str) {
    publish_plan_at(scene, CLOSING, front);
}

fn publish_plan_at(scene: &Scene, plan: &str, front: &str) {
    let dir = scene.project.join("plans").join(plan);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("plan.md"),
        format!("---\ncontract: plan-v1\nstatus: running\n{front}---\n\n# Closing\n"),
    )
    .unwrap();
    git(&scene.project, &["add", "plans"]);
    git(&scene.project, &["commit", "-qm", "plan"]);
    git(&scene.project, &["push", "-q", "origin", "trunk"]);
}

fn door_call(scene: &Scene, call: portfolio::DoorCall) -> Result<Value, portfolio::AddRefusal> {
    backlog_host::run_call_with_state_root(
        &scene.project,
        shipped_payload_root,
        &call,
        &closer(),
        &machine_state(&scene.base, "m1"),
    )
}

fn set_call(address: &str, status: &str) -> portfolio::DoorCall {
    portfolio::DoorCall {
        sub: "set".into(),
        positional: vec![address.into()],
        status: Some(status.into()),
        ..Default::default()
    }
}

fn close(scene: &Scene) -> Result<Value, portfolio::AddRefusal> {
    door_call(scene, set_call(&format!("plan:{CLOSING}"), "done"))
}

fn claim_closing(scene: &Scene) {
    door_call(
        scene,
        portfolio::DoorCall {
            sub: "claim".into(),
            positional: vec![format!("plan:{CLOSING}")],
            holder: Some("lead:S1".into()),
            ..Default::default()
        },
    )
    .unwrap();
}

/// Origin's claim ref of the closing plan, empty when there is none.
fn closing_ref(scene: &Scene) -> String {
    git(
        &scene.remote,
        &["for-each-ref", &format!("refs/fgos/claims/plan/{CLOSING}")],
    )
}

fn record_view(scene: &Scene) -> View {
    backlog_host::view(&scene.project, "reader").unwrap()
}

fn row_status(scene: &Scene, id: &str) -> String {
    record_view(scene).items[id].status.clone()
}

fn plan_on(view: &View) -> Option<String> {
    view.artifacts
        .get(&format!("plan:{CLOSING}"))
        .and_then(|a| a.status.clone())
}

#[test]
fn close_plan_writes_the_status_every_cited_row_and_the_claim_release_together() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_ALL";
    if in_child_process(
        "close_plan_writes_the_status_every_cited_row_and_the_claim_release_together",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-all", &[ROW_A, ROW_B]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n  - {ROW_B}\n"));
    claim_closing(&scene);

    let answer = close(&scene).unwrap();

    assert_eq!(
        answer["closed"],
        serde_json::json!([ROW_A, ROW_B]),
        "{answer}"
    );
    assert_eq!(
        answer.get("planRead"),
        None,
        "read at origin's tip: {answer}"
    );
    assert_eq!(answer.get("claimRefLeft"), None, "{answer}");
    let view = record_view(&scene);
    assert_eq!(plan_on(&view).as_deref(), Some("done"));
    assert!(view.claim_of(&format!("plan:{CLOSING}")).is_none());
    for id in [ROW_A, ROW_B] {
        assert_eq!(view.items[id].status, "done");
        assert_eq!(
            view.items[id].reason.as_deref(),
            Some(format!("closed by plan:{CLOSING}").as_str())
        );
    }
    assert_eq!(closing_ref(&scene), "", "the ref goes after the append");
    let again = close(&scene).unwrap_err();
    assert_eq!(again.code, "nothing-to-set", "{again:?}");
}

#[test]
fn close_plan_one_row_that_cannot_close_refuses_every_row_and_writes_nothing() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_REFUSED";
    if in_child_process(
        "close_plan_one_row_that_cannot_close_refuses_every_row_and_writes_nothing",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-refused", &[ROW_A, ROW_B]);
    for status in ["todo", "blocked"] {
        door_call(&scene, set_call(ROW_B, status)).unwrap();
    }
    publish_plan(
        &scene,
        &format!("source:\n  - {ROW_A}\n  - {ROW_B}\n  - p-cccccccccc\n"),
    );
    let before = recorded(&scene);

    let refused = close(&scene).unwrap_err();

    assert_eq!(refused.code, "plan-rows-not-closable", "{refused:?}");
    for named in [
        ROW_B,
        &format!("fgos backlog set {ROW_B} --status todo"),
        "p-cccccccccc",
        "keepOpen",
    ] {
        assert!(
            refused.detail.contains(named),
            "{named}: {}",
            refused.detail
        );
    }
    assert_eq!(recorded(&scene), before, "nothing is written");
    assert_eq!(row_status(&scene, ROW_A), "backlog");
    assert_eq!(plan_on(&record_view(&scene)), None);
}

#[test]
fn close_plan_refused_leaves_the_claim_and_its_ref_on_origin() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_REFUSED_CLAIM";
    if in_child_process(
        "close_plan_refused_leaves_the_claim_and_its_ref_on_origin",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-refused-claim", &[ROW_A]);
    for status in ["todo", "blocked"] {
        door_call(&scene, set_call(ROW_A, status)).unwrap();
    }
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    claim_closing(&scene);
    let held = closing_ref(&scene);
    assert!(!held.is_empty());

    close(&scene).unwrap_err();

    assert_eq!(closing_ref(&scene), held);
    assert!(record_view(&scene)
        .claim_of(&format!("plan:{CLOSING}"))
        .is_some());
}

#[test]
fn close_plan_leaves_a_keep_open_row_open() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_KEEP_OPEN";
    if in_child_process("close_plan_leaves_a_keep_open_row_open", CHILD) {
        return;
    }
    let scene = closing_scene("close-keep", &[ROW_A, ROW_B]);
    publish_plan(
        &scene,
        &format!("source:\n  - {ROW_A}\n  - {ROW_B}\nkeepOpen:\n  - {ROW_B}\n"),
    );

    let answer = close(&scene).unwrap();

    assert_eq!(answer["closed"], serde_json::json!([ROW_A]), "{answer}");
    assert_eq!(row_status(&scene, ROW_B), "backlog");
}

#[test]
fn close_plan_reads_origins_tip_and_no_working_file_of_main() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_TIP";
    if in_child_process(
        "close_plan_reads_origins_tip_and_no_working_file_of_main",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-tip", &[ROW_A, ROW_B]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    // An uncommitted edit of the working file, which still says `running`, is no part of the plan.
    fs::write(
        scene.project.join(format!("plans/{CLOSING}/plan.md")),
        format!("---\nstatus: running\nsource:\n  - {ROW_B}\n---\n"),
    )
    .unwrap();

    let answer = close(&scene).unwrap();

    assert_eq!(answer["closed"], serde_json::json!([ROW_A]), "{answer}");
    assert_eq!(row_status(&scene, ROW_B), "backlog");
}

#[test]
fn close_plan_without_origin_reads_the_last_fetched_tip_and_says_so() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_OFFLINE";
    if in_child_process(
        "close_plan_without_origin_reads_the_last_fetched_tip_and_says_so",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-offline", &[ROW_A]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    git(&scene.project, &["fetch", "-q", "origin"]);
    fs::rename(&scene.remote, scene.base.join("gone.git")).unwrap();

    let answer = close(&scene).unwrap();

    assert!(
        answer["planRead"]
            .as_str()
            .is_some_and(|note| note.contains("last fetched tip")),
        "{answer}"
    );
    assert_eq!(row_status(&scene, ROW_A), "done");
}

#[test]
fn close_plan_refuses_a_plan_the_trunk_does_not_hold() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_ABSENT";
    if in_child_process("close_plan_refuses_a_plan_the_trunk_does_not_hold", CHILD) {
        return;
    }
    let scene = closing_scene("close-absent", &[]);
    let before = recorded(&scene);
    let refused = close(&scene).unwrap_err();
    assert_eq!(refused.code, "plan-not-on-trunk", "{refused:?}");
    assert_eq!(recorded(&scene), before);
}

#[test]
fn close_plan_repeated_under_one_key_answers_the_first_result() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_KEY";
    if in_child_process(
        "close_plan_repeated_under_one_key_answers_the_first_result",
        CHILD,
    ) {
        return;
    }
    const OTHER: &str = "261231-0002-other";
    let scene = closing_scene("close-key", &[ROW_A, ROW_B]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    publish_plan_at(&scene, OTHER, &format!("source:\n  - {ROW_B}\n"));
    claim_closing(&scene);
    let keyed = |plan: &str, key: &str| portfolio::DoorCall {
        key: Some(key.into()),
        ..set_call(&format!("plan:{plan}"), "done")
    };

    let first = door_call(&scene, keyed(CLOSING, "close-1")).unwrap();
    let written = recorded(&scene);
    assert_eq!(door_call(&scene, keyed(CLOSING, "close-1")).unwrap(), first);
    assert_eq!(recorded(&scene), written);

    // The same key on another plan is that plan's own close.
    let other = door_call(&scene, keyed(OTHER, "close-1")).unwrap();
    assert_eq!(other["closed"], serde_json::json!([ROW_B]), "{other}");
    assert_eq!(row_status(&scene, ROW_B), "done");
    assert_eq!(door_call(&scene, keyed(OTHER, "close-1")).unwrap(), other);

    // A close that only releases a claim is found by its key too.
    claim_closing(&scene);
    let released = door_call(&scene, keyed(CLOSING, "close-2")).unwrap();
    assert_eq!(released["closed"], serde_json::json!([]), "{released}");
    assert_eq!(
        door_call(&scene, keyed(CLOSING, "close-2")).unwrap(),
        released
    );

    // What the plan's file became afterwards does not change the answer.
    publish_plan(&scene, "source: [\n");
    assert_eq!(door_call(&scene, keyed(CLOSING, "close-1")).unwrap(), first);
    git(&scene.project, &["rm", "-qr", &format!("plans/{CLOSING}")]);
    git(&scene.project, &["commit", "-qm", "plan removed"]);
    git(&scene.project, &["push", "-q", "origin", "trunk"]);
    assert_eq!(door_call(&scene, keyed(CLOSING, "close-1")).unwrap(), first);
}

// Why no existing test proves it: the offline test above has a fetched tip to fall back on.
#[test]
fn close_plan_refuses_where_a_remote_is_configured_and_no_tip_of_origin_is_known() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_NO_TIP";
    if in_child_process(
        "close_plan_refuses_where_a_remote_is_configured_and_no_tip_of_origin_is_known",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-no-tip", &[ROW_A]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    claim_closing(&scene);
    git(
        &scene.project,
        &["update-ref", "-d", "refs/remotes/origin/trunk"],
    );
    fs::rename(&scene.remote, scene.base.join("gone.git")).unwrap();
    let before = recorded(&scene);

    // Whatever the remote is called, its tip is what counts, and none is known.
    for (from, to) in [("origin", "upstream"), ("upstream", "origin")] {
        let refused = close(&scene).unwrap_err();
        assert_eq!(refused.code, "trunk-unreadable", "{refused:?}");
        assert!(refused.detail.contains("is not known"), "{refused:?}");
        git(&scene.project, &["remote", "rename", from, to]);
    }
    assert_eq!(recorded(&scene), before, "nothing is written");
    assert!(record_view(&scene)
        .claim_of(&format!("plan:{CLOSING}"))
        .is_some());
}

#[test]
fn close_plan_reads_the_local_trunk_of_a_repository_with_no_remote() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_NO_REMOTE";
    if in_child_process(
        "close_plan_reads_the_local_trunk_of_a_repository_with_no_remote",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-no-remote", &[ROW_A]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    git(&scene.project, &["remote", "remove", "origin"]);

    let answer = close(&scene).unwrap();

    assert!(
        answer["planRead"]
            .as_str()
            .is_some_and(|note| note.contains("local trunk")),
        "{answer}"
    );
    assert_eq!(row_status(&scene, ROW_A), "done");
}

#[test]
fn close_plan_refuses_a_malformed_source_and_closes_no_row_the_other_shapes_name() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_SOURCES";
    if in_child_process(
        "close_plan_refuses_a_malformed_source_and_closes_no_row_the_other_shapes_name",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-sources", &[ROW_A, ROW_B]);
    door_call(&scene, set_call(ROW_A, "wontfix")).unwrap();
    let before = recorded(&scene);
    publish_plan(&scene, &format!("source:\n  - {ROW_B}\n  - p-short\n"));
    let refused = close(&scene).unwrap_err();
    assert_eq!(refused.code, "plan-source-invalid", "{refused:?}");
    assert!(refused.detail.contains("p-short"), "{refused:?}");
    publish_plan(
        &scene,
        &format!("source:\n  - {ROW_B}\nkeepOpen:\n  - p-cccccccccc\n"),
    );
    let refused = close(&scene).unwrap_err();
    assert_eq!(refused.code, "plan-keep-open-invalid", "{refused:?}");

    // A legacy id the record lacks but the trunk has a file of must be imported first.
    fs::create_dir_all(scene.project.join("plans/backlog")).unwrap();
    let legacy = "plans/backlog/p-0123abcd-legacy.md";
    fs::write(
        scene.project.join(legacy),
        "---\nid: p-0123abcd\nstatus: proposed\n---\n",
    )
    .unwrap();
    publish_plan(&scene, &format!("source:\n  - {ROW_B}\n  - p-0123abcd\n"));
    let refused = close(&scene).unwrap_err();
    assert!(
        refused
            .detail
            .contains(&format!("fgos backlog import {legacy}")),
        "{refused:?}"
    );
    assert_eq!(recorded(&scene), before);

    // `p-aaaaaaaa` is a legacy shape that prefixes row A's file: with no file of its own it names nothing.
    publish_plan(
        &scene,
        &format!("source:\n  - {ROW_A}\n  - {ROW_B}\n  - pbi-12\n  - p-aaaaaaaa\n"),
    );
    let answer = close(&scene).unwrap();
    assert_eq!(answer["closed"], serde_json::json!([ROW_B]), "{answer}");
    assert_eq!(row_status(&scene, ROW_A), "wontfix");
}

// Why no existing test proves it: the plan-closed tests above have only the file's word for the plan's status.
#[test]
fn close_plan_status_in_the_record_wins_over_the_file_for_a_single_rows_done() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_RECORD_WINS";
    if in_child_process(
        "close_plan_status_in_the_record_wins_over_the_file_for_a_single_rows_done",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-record", &[ROW_A]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    let file = scene.project.join(format!("plans/{CLOSING}/plan.md"));
    let says_done = fs::read_to_string(&file)
        .unwrap()
        .replace("status: running", "status: done");
    fs::write(&file, &says_done).unwrap();
    door_call(&scene, set_call(&format!("plan:{CLOSING}"), "draft")).unwrap();

    let refused = door_call(&scene, set_call(ROW_A, "done")).unwrap_err();

    assert!(refused.detail.contains("plan-closed"), "{refused:?}");
}

// Step 7 of the phase: what the next one reaches the record through.
#[test]
fn close_plan_leftovers_and_widens_are_listed_for_a_done_plan() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_DOORS";
    if in_child_process(
        "close_plan_leftovers_and_widens_are_listed_for_a_done_plan",
        CHILD,
    ) {
        return;
    }
    use fgos_work_item::model::event::{Widen, WidenOp};
    let scene = closing_scene("close-doors", &[ROW_A]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    let address = format!("plan:{CLOSING}");
    let widen = |op, paths: &[&str]| {
        backlog_host::record_widen(
            &scene.project,
            shipped_payload_root,
            &closer(),
            &address,
            Widen {
                op,
                phase: "1".into(),
                paths: paths.iter().map(|p| (*p).to_owned()).collect(),
                reason: "needed".into(),
            },
            None,
        )
        .unwrap();
    };
    widen(WidenOp::Add, &["a.rs", "b.rs"]);
    widen(WidenOp::Withdraw, &["a.rs"]);
    let live = backlog_host::live_widens(&scene.project, "reader", &address).unwrap();
    assert_eq!(
        live.iter().map(|w| w.path.as_str()).collect::<Vec<_>>(),
        ["b.rs"]
    );

    let left = || backlog_host::rows_left_open(&scene.project, "m1/sam", CLOSING).unwrap();
    assert!(left().is_empty(), "a plan that is not done leaves nothing");
    // A `done` written with no row of it, as a landed file's import writes it.
    let log = backlog_host::StoreItemLog::open(&scene.project, "m1/sam").unwrap();
    let envelope = fgos_work_item::model::event::Envelope {
        writer: fgos_work_item::model::event::Writer {
            kind: Some("agent".into()),
            session_id: None,
            handle: "sam".into(),
            roles: vec!["lead".into()],
            persona: None,
            pane: None,
            machine: "m1".into(),
            author: None,
            commit: None,
        },
        base_version: record_view(&scene).version(&address).to_owned(),
        idempotency_key: "bare-done".into(),
        at: SystemClock.now(),
        claim_epoch: None,
    };
    log.append(&Event::ArtifactStatusSet(
        fgos_work_item::model::event::ArtifactStatusSet {
            artifact: address.clone(),
            status: "done".into(),
            reason: None,
            lifts: None,
            envelope,
        },
    ))
    .unwrap();
    assert_eq!(left(), [ROW_A]);
    let answer = close(&scene).unwrap();
    assert_eq!(answer["closed"], serde_json::json!([ROW_A]), "{answer}");
    assert_eq!(answer["versions"], serde_json::json!([]), "{answer}");
    assert!(left().is_empty());
}

// ---- the races of a close, over the crate's own port ------------------------------------------------------------

type Write = Box<dyn FnOnce(&MemoryLog) + Send>;

/// A log where another writer's `before` lands between the judge and the append, once.
struct RacingLog {
    log: MemoryLog,
    before: Mutex<Option<Write>>,
}

impl ItemLog for RacingLog {
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        self.log.append(event)
    }
    fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
        self.log.read_since(sequence)
    }
    fn append_all_onto(
        &self,
        view: &mut View,
        events: &[Event],
        holds: &dyn Fn(&View) -> bool,
    ) -> Result<bool, Refusal> {
        if let Some(write) = self.before.lock().unwrap().take() {
            write(&self.log);
        }
        self.log.append_all_onto(view, events, holds)
    }
}

/// Runs `serve` with the door of `scene` over `log`.
fn with_log_door<T>(scene: &Scene, log: &dyn ItemLog, serve: impl FnOnce(&Door) -> T) -> T {
    let pending = PendingFileStore::under(&scene.project);
    let (caller, claims) = (who("m1", true), scene.claims());
    serve(&Door {
        log,
        caller: &caller,
        registry: &scene.registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    })
}

fn close_over(scene: &Scene, log: &dyn ItemLog) -> Result<Value, Refusal> {
    close_over_with(scene, log, &WriteOpts::default())
}

fn close_over_with(scene: &Scene, log: &dyn ItemLog, opts: &WriteOpts) -> Result<Value, Refusal> {
    let cited = [ROW_A, ROW_B].map(|id| backlog_door::CitedRow {
        id: id.into(),
        minted: true,
        file: None,
    });
    let address = format!("plan:{CLOSING}");
    with_log_door(scene, log, |door| {
        door.close_plan(&address, &cited, None, opts)
    })
}

fn two_rows(label: &str) -> Scene {
    let scene = Scene::new(label);
    with_log_door(&scene, &scene.log, |door| {
        for id in [ROW_A, ROW_B] {
            door.add(&row(id), &WriteOpts::default()).unwrap();
        }
    });
    scene
}

fn move_row(scene: &Scene, log: &dyn ItemLog, id: &str, status: &str) {
    let what = SetItem {
        status: Some(status.into()),
        ..SetItem::default()
    };
    with_log_door(scene, log, |door| {
        door.set(id, &what, &WriteOpts::default()).unwrap();
    });
}

/// The rows of `scene` with a write of row A's status landing between the close's check and its append.
fn racing(scene: &Scene, statuses: &'static [&'static str]) -> RacingLog {
    let root = scene.project.clone();
    let write: Write = Box::new(move |log| {
        let pending = PendingFileStore::under(&root);
        let (caller, claims) = (who("m2", false), MemoryClaims::default());
        let registry = CompiledRegistry {
            root: Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        };
        let other = Door {
            log,
            caller: &caller,
            registry: &registry,
            clock: &SystemClock,
            claims: &claims,
            pending: &pending,
        };
        for status in statuses {
            let what = SetItem {
                status: Some((*status).into()),
                ..SetItem::default()
            };
            other.set(ROW_A, &what, &WriteOpts::default()).unwrap();
        }
    });
    RacingLog {
        log: scene.log.clone(),
        before: Mutex::new(Some(write)),
    }
}

#[test]
fn close_plan_judges_again_when_another_write_lands_between_its_check_and_its_append() {
    let scene = two_rows("close-race");
    let answer = close_over(&scene, &racing(&scene, &["todo"])).unwrap();
    assert_eq!(answer["closed"], serde_json::json!([ROW_A, ROW_B]));
    let view = backlog_door_view_of(&scene.log);
    assert_eq!(view.items[ROW_A].status, "done");
    assert_eq!(view.items[ROW_B].status, "done");
}

#[test]
fn close_plan_writes_nothing_when_the_other_write_left_a_row_unclosable() {
    let scene = two_rows("close-race-blocked");
    let refused = close_over(&scene, &racing(&scene, &["todo", "blocked"])).unwrap_err();
    assert_eq!(refused.code, "plan-rows-not-closable");
    let view = backlog_door_view_of(&scene.log);
    assert_eq!(view.items[ROW_B].status, "backlog");
    assert_eq!(plan_on(&view), None);
}

// A plan already `done` gets no status event from the close, so no version of the plan guards the rows' append.
#[test]
fn close_plan_leftover_writes_nothing_when_a_reopen_lands_between_its_check_and_its_append() {
    let scene = two_rows("close-reopen-race");
    let address = format!("plan:{CLOSING}");
    let set_plan = |log: &dyn ItemLog, status: &str| {
        with_log_door(&scene, log, |door| {
            door.set_artifact(&address, status, None, None, &WriteOpts::default())
                .unwrap();
        });
    };
    set_plan(&scene.log, "draft");
    let mut done = scene.log.read_since(0).unwrap().pop().unwrap().1;
    if let Event::ArtifactStatusSet(e) = &mut done {
        e.status = "done".into();
        e.envelope.base_version = e.envelope.idempotency_key.clone();
        e.envelope.idempotency_key = "bare-done".into();
    }
    scene.log.append(&done).unwrap();
    let reopened = {
        let mut reopened = done.clone();
        if let Event::ArtifactStatusSet(e) = &mut reopened {
            e.status = "draft".into();
            e.envelope.base_version = "bare-done".into();
            e.envelope.idempotency_key = "reopened".into();
        }
        reopened
    };
    let racing = RacingLog {
        log: scene.log.clone(),
        before: Mutex::new(Some(Box::new(move |log: &MemoryLog| {
            log.append(&reopened).unwrap();
        }))),
    };
    let before = scene.log.read_since(0).unwrap().len();
    let cited = [ROW_A, ROW_B].map(|id| backlog_door::CitedRow {
        id: id.into(),
        minted: true,
        file: None,
    });

    let answer = with_log_door(&scene, &racing, |door| {
        door.close_rows_of_done_plan(&address, &cited)
    })
    .unwrap();

    assert_eq!(answer["closed"], serde_json::json!([]), "{answer}");
    let view = backlog_door_view_of(&scene.log);
    assert_eq!(plan_on(&view).as_deref(), Some("draft"));
    assert_eq!(view.items[ROW_A].status, "backlog");
    assert_eq!(view.items[ROW_B].status, "backlog");
    assert_eq!(scene.log.read_since(0).unwrap().len(), before + 1);
}

// The other machine wrote before our append and its event arrives after it: it sorts first, so the fold drops our
// row's `done` while the plan's stands.
#[test]
fn close_plan_repeated_closes_the_row_whose_done_lost_to_the_other_machine() {
    let scene = two_rows("close-lost");
    let theirs = MemoryLog(Arc::new(Mutex::new(scene.log.0.lock().unwrap().clone())));
    let known = theirs.read_since(0).unwrap().len();
    move_row(&scene, &theirs, ROW_B, "todo");
    close_over(&scene, &scene.log).unwrap();
    {
        let arrived = theirs.read_since(known as u64).unwrap();
        let mut ours = scene.log.0.lock().unwrap();
        for (at, entry) in arrived.into_iter().enumerate() {
            ours.insert(known + at, entry);
        }
        for (at, entry) in ours.iter_mut().enumerate() {
            entry.0 = at as u64 + 1;
        }
    }
    let view = backlog_door_view_of(&scene.log);
    assert_eq!(view.items[ROW_B].status, "todo", "our done lost");
    assert_eq!(plan_on(&view).as_deref(), Some("done"));

    let keyed = WriteOpts {
        key: Some("repair".into()),
        ..WriteOpts::default()
    };
    let answer = close_over_with(&scene, &scene.log, &keyed).unwrap();

    assert_eq!(answer["closed"], serde_json::json!([ROW_B]), "{answer}");
    assert_eq!(backlog_door_view_of(&scene.log).items[ROW_B].status, "done");
    let again = close_over_with(&scene, &scene.log, &keyed).unwrap();
    assert_eq!(again, answer, "a repeat of the repair finds it");
}

// ---- the text of a row: two clones of one remote, each with its own Store, through the host's door ---------------

mod text {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const ROW: &str = "p-aaaaaaaaaa";
    /// What a shell or a renderer would mangle: it reads back as written.
    const HARD: &str =
        "Run `git log` for $HOME.\n\n| a | b |\n|---|---|\n| 1 | $(x) |\n\n```sh\n# not a heading\necho \"$1\"\n```";

    /// Two clones of one remote, `m1` and `m2`, each with its own Store.
    struct Two {
        scene: Scene,
        other: PathBuf,
    }

    fn admit(state: &Path, clone: &Path, machine: &str) {
        git(clone, &["config", "user.name", "Fixture"]);
        git(clone, &["config", "user.email", "fixture@example.invalid"]);
        git(clone, &["config", "fgos.machineid", machine]);
        fs::write(clone.join(".git/info/exclude"), ".fgos/\n").unwrap();
        fixture_fence(clone);
        fs::create_dir_all(clone.join(".git/fgos/events/locks")).unwrap();
        for dir in [
            ".git",
            ".git/fgos",
            ".git/fgos/events",
            ".git/fgos/events/locks",
        ] {
            fs::set_permissions(clone.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
        }
        use fgos_git::RepositoryConfig;
        let driver = fgos_git::GitDriver::new(state).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) = driver.resolve_repo(clone, clone).unwrap()
        else {
            panic!("a repository")
        };
        let mappings = fgos_git::publication_fetch_mappings("origin").unwrap();
        driver
            .ensure_fetch_mapping(&repo, "origin", &mappings, "test-mapping")
            .unwrap();
    }

    fn two(label: &str) -> Two {
        let scene = Scene::with_store(label);
        let state = scene.base.join("state");
        fgos_identity::signing::mint_key(&state).unwrap();
        admit(&state, &scene.project, "m1");
        git(&scene.base, &["clone", "-q", "remote.git", "other"]);
        let other = scene.base.join("other");
        admit(&state, &other, "m2");
        Two { scene, other }
    }

    fn caller(machine: &str) -> portfolio::AddCaller {
        portfolio::AddCaller {
            persona: "lead".into(),
            handle: "sam".into(),
            writer: format!("att-{machine}"),
            machine: machine.into(),
            is_agent: true,
        }
    }

    impl Two {
        fn clone_of(&self, machine: &str) -> &Path {
            if machine == "m1" {
                &self.scene.project
            } else {
                &self.other
            }
        }

        /// Both clones hold every event either wrote.
        fn sync(&self) {
            for clone in ["m1", "m2", "m1"] {
                identity_log::sync_events(self.clone_of(clone), "origin", false, false).unwrap();
            }
        }

        fn add(&self, id: &str, body: &str) {
            let row = portfolio::NewBacklogRow {
                id: id.into(),
                title: format!("row {id}"),
                priority: String::new(),
                area: "supervision".into(),
                path: format!("plans/backlog/{id}-a.md"),
                prose: format!("---\nid: {id}\n---\n{body}"),
                discovered_from: None,
                value: None,
                work_type: None,
            };
            backlog_host::record_row(&self.scene.project, repo_payload_root, &row, &caller("m1"))
                .unwrap();
        }

        /// One `fgos backlog` call on `machine`, read by the verb's own projector.
        fn run(
            &self,
            machine: &str,
            words: &[&str],
            stdin: &str,
        ) -> Result<Value, portfolio::AddRefusal> {
            let args: Vec<std::ffi::OsString> = std::iter::once("backlog")
                .chain(words.iter().copied())
                .map(std::ffi::OsString::from)
                .collect();
            let request = portfolio::project_backlog_request(
                &args,
                self.clone_of(machine).to_path_buf(),
                Some(stdin.as_bytes().to_vec()),
            )
            .unwrap();
            backlog_host::run_call(
                self.clone_of(machine),
                repo_payload_root,
                &request.door.unwrap(),
                &caller(machine),
            )
        }

        fn ok(&self, machine: &str, words: &[&str], stdin: &str) -> Value {
            self.run(machine, words, stdin)
                .unwrap_or_else(|e| panic!("{words:?}: {e:?}"))
        }

        fn section(&self, machine: &str, id: &str, section: &str) -> String {
            let shown = self.ok(machine, &["show", id, "--section", section], "");
            shown["text"].as_str().unwrap_or_default().to_owned()
        }

        fn replace(
            &self,
            machine: &str,
            section: &str,
            old: &str,
            new: &str,
        ) -> Result<Value, portfolio::AddRefusal> {
            let stdin = serde_json::json!({ "old": old, "new": new }).to_string();
            self.run(machine, &["set", ROW, "--replace", section], &stdin)
        }

        fn events(&self) -> usize {
            backlog_host::StoreItemLog::open(&self.scene.project, "reader")
                .unwrap()
                .read_since(0)
                .unwrap()
                .len()
        }

        fn row_file(&self, id: &str, body: &str) {
            let dir = self.scene.project.join("plans/backlog");
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join(format!("{id}-a.md")),
                format!("---\nid: {id}\ntitle: row\nstatus: proposed\narea: supervision\ncreated: 2026-12-01\n---\n{body}"),
            )
            .unwrap();
        }
    }

    const BODY: &str = "\n# Why\n\nbecause\n\n# Done when\n\nit works\n\n# Notes\n\nfirst\n";

    /// `import <path>` judges its fields and its text before it writes either.
    #[test]
    fn text_import_refusals_write_nothing() {
        if in_child_process(
            "text::text_import_refusals_write_nothing",
            "FGOS_TEST_TEXT_IMPORT_ATOMIC",
        ) {
            return;
        }
        let uncopied = "p-bbbbbbbbbb";
        let two = two("text-import-atomic");
        two.add(ROW, BODY);
        two.add(uncopied, "");
        let open = "\n# Why\n\n```\nopen\n";
        for id in [ROW, uncopied] {
            two.row_file(id, open);
            let before = two.events();
            let file = format!("plans/backlog/{id}-a.md");
            let refused = two.run("m1", &["import", &file], "").unwrap_err();
            assert_eq!(refused.code, "text-unclosed-fence", "{id}: {refused:?}");
            assert_eq!(two.events(), before, "{id}");
        }
        // The row as the record renders it, with one sentence edited: only its text differs from the record.
        let file = format!("plans/backlog/{ROW}-a.md");
        let recorded = backlog_host::recorded_rows(&two.scene.project).unwrap();
        let held = recorded.rows.into_iter().find(|row| row.id == ROW).unwrap();
        let edited = String::from_utf8(held.text.unwrap())
            .unwrap()
            .replace("because", "edited");
        fs::write(two.scene.project.join(&file), edited).unwrap();
        let before = two.events();
        let refused = two
            .run("m1", &["import", &file, "--base", "stale"], "")
            .unwrap_err();
        assert_eq!(refused.code, "stale-base-version", "{refused:?}");
        assert_eq!(two.events(), before);
    }

    #[test]
    fn text_copy_of_one_row_ignores_a_broken_file_of_a_longer_id() {
        if in_child_process(
            "text::text_copy_of_one_row_ignores_a_broken_file_of_a_longer_id",
            "FGOS_TEST_TEXT_LONGER_ID",
        ) {
            return;
        }
        let two = two("text-longer-id");
        two.add(ROW, "");
        two.row_file(ROW, BODY);
        fs::write(
            two.scene.project.join(format!("plans/backlog/{ROW}a-a.md")),
            "no frontmatter\n",
        )
        .unwrap();
        two.ok("m1", &["set", ROW, "--append-note"], "appended");
        assert_eq!(two.section("m1", ROW, "why"), "because");
    }

    #[test]
    fn text_on_the_other_machine_shows_in_full_with_no_file() {
        if in_child_process(
            "text::text_on_the_other_machine_shows_in_full_with_no_file",
            "FGOS_TEST_TEXT_OTHER_MACHINE",
        ) {
            return;
        }
        let two = two("text-other");
        two.add(ROW, BODY);
        two.sync();
        let shown = two.ok("m2", &["show", ROW], "");
        assert_eq!(shown["textSource"], "record", "{shown}");
        assert_eq!(
            shown["text"],
            serde_json::json!({ "why": "because", "doneWhen": "it works", "notes": "first" })
        );
        assert!(!two.other.join("plans/backlog").exists(), "no row file");
    }

    #[test]
    fn text_commands_write_each_section_and_read_it_back_unchanged() {
        if in_child_process(
            "text::text_commands_write_each_section_and_read_it_back_unchanged",
            "FGOS_TEST_TEXT_COMMANDS",
        ) {
            return;
        }
        let two = two("text-commands");
        two.add(ROW, BODY);
        two.ok(
            "m1",
            &["set", ROW, "--rewrite", "why"],
            &format!("{HARD}\n"),
        );
        assert_eq!(two.section("m1", ROW, "why"), HARD);
        two.replace("m1", "done-when", "it works", HARD).unwrap();
        assert_eq!(two.section("m1", ROW, "done-when"), HARD);
        two.ok("m1", &["set", ROW, "--append-note"], HARD);
        assert_eq!(two.section("m1", ROW, "notes"), format!("first\n\n{HARD}"));
        // A notes change stands for the appended notes it read: none is repeated after it.
        two.replace("m1", "notes", "first", "second").unwrap();
        assert_eq!(two.section("m1", ROW, "notes"), format!("second\n\n{HARD}"));
        two.ok("m1", &["set", ROW, "--rewrite", "notes"], "# Heading\n");
        assert_eq!(two.section("m1", ROW, "notes"), "## Heading");

        let shown = two.ok("m1", &["show", ROW, "--section", "why", "--history"], "");
        assert_eq!(shown["history"]["why"][0]["was"], "because", "{shown}");

        let before = two.events();
        for (words, stdin, code) in [
            (
                &["set", ROW, "--rewrite", "why"][..],
                "```\nopen",
                "text-unclosed-fence",
            ),
            (&["set", ROW, "--append-note"][..], "  \n", "text-empty"),
            (
                &["set", ROW, "--replace", "why"][..],
                "not json",
                "input-invalid",
            ),
        ] {
            assert_eq!(two.run("m1", words, stdin).unwrap_err().code, code);
        }
        assert_eq!(two.events(), before, "a refused command writes nothing");
        // Text never comes as an argument, and a text command is alone in its call.
        for words in [
            &["backlog", "set", ROW, "--append-note", "a note"][..],
            &["backlog", "set", ROW, "--append-note", "--rewrite", "why"][..],
            &["backlog", "set", ROW, "--append-note", "--status", "done"][..],
            &["backlog", "set", ROW, "--append-note", "--base", "k"][..],
        ] {
            let args: Vec<std::ffi::OsString> =
                words.iter().map(std::ffi::OsString::from).collect();
            assert!(
                portfolio::project_backlog_request(&args, two.scene.project.clone(), None).is_err(),
                "{words:?}"
            );
        }
        let facts = ["set", ROW, "--title", "A new title", "--area", "work-item"];
        two.ok("m1", &facts, "");
        let shown = two.ok("m1", &["show", ROW], "");
        assert_eq!(shown["title"], "A new title");
        assert_eq!(shown["area"], "work-item");
    }

    #[test]
    fn sentence_moved_on_the_other_machine_refuses_the_replace_and_shows_the_section() {
        if in_child_process(
            "text::sentence_moved_on_the_other_machine_refuses_the_replace_and_shows_the_section",
            "FGOS_TEST_TEXT_MOVED",
        ) {
            return;
        }
        let two = two("text-moved");
        two.add(ROW, BODY);
        two.sync();
        two.replace("m2", "why", "because", "since `then`").unwrap();
        two.sync();
        let before = two.events();
        let refused = two.replace("m1", "why", "because", "as").unwrap_err();
        assert_eq!(refused.code, "text-moved");
        assert!(refused.detail.ends_with("\nsince `then`"), "{refused:?}");
        two.ok("m1", &["set", ROW, "--rewrite", "why"], "twice twice");
        let refused = two.replace("m1", "why", "twice", "once").unwrap_err();
        assert_eq!(refused.code, "text-ambiguous");
        assert!(refused.detail.ends_with("\ntwice twice"), "{refused:?}");
        assert_eq!(two.events(), before + 1, "only the rewrite was written");

        // Both machines rewrite one section before either hears of the other: one wins, the other is shown.
        two.sync();
        two.ok("m1", &["set", ROW, "--rewrite", "done-when"], "from m1");
        two.ok("m2", &["set", ROW, "--rewrite", "done-when"], "from m2");
        two.sync();
        let shown = two.ok("m1", &["show", ROW], "");
        let mut both = [
            shown["text"]["doneWhen"].as_str().unwrap(),
            shown["notApplied"][0]["now"].as_str().unwrap(),
        ];
        both.sort_unstable();
        assert_eq!(both, ["from m1", "from m2"], "{shown}");
    }

    /// Why the fold's own proof does not cover it: the door is what names the notes a rewrite saw.
    #[test]
    fn text_on_the_other_machine_keeps_a_note_appended_while_the_notes_are_rewritten() {
        if in_child_process(
            "text::text_on_the_other_machine_keeps_a_note_appended_while_the_notes_are_rewritten",
            "FGOS_TEST_TEXT_SEEN",
        ) {
            return;
        }
        let two = two("text-seen");
        two.add(ROW, BODY);
        two.ok("m1", &["set", ROW, "--append-note"], "from m1");
        two.sync();
        two.ok("m2", &["set", ROW, "--append-note"], "from m2");
        two.ok("m1", &["set", ROW, "--rewrite", "notes"], "rewritten");
        two.sync();
        for machine in ["m1", "m2"] {
            assert_eq!(two.section(machine, ROW, "notes"), "rewritten\n\nfrom m2");
        }
    }

    #[test]
    fn long_row_is_written_with_a_reminder_and_one_section_reads_alone() {
        if in_child_process(
            "text::long_row_is_written_with_a_reminder_and_one_section_reads_alone",
            "FGOS_TEST_TEXT_LONG",
        ) {
            return;
        }
        let two = two("text-long");
        two.add(ROW, BODY);
        let long = "n".repeat(11 * 1024);
        let answer = two.ok("m1", &["set", ROW, "--append-note"], &long);
        assert!(
            answer["warnings"][0]
                .as_str()
                .unwrap()
                .starts_with("text-large: "),
            "{answer}"
        );
        let shown = two.ok("m1", &["show", ROW, "--section", "why"], "");
        assert_eq!(shown["text"], "because");
        assert!(shown.get("title").is_none(), "one section alone: {shown}");
        assert!(two.section("m1", ROW, "notes").ends_with(&long));
    }

    #[test]
    fn text_copy_takes_each_row_file_once_and_replaces_no_text_the_record_holds() {
        if in_child_process(
            "text::text_copy_takes_each_row_file_once_and_replaces_no_text_the_record_holds",
            "FGOS_TEST_TEXT_COPY",
        ) {
            return;
        }
        let (second, third, broken) = ("p-bbbbbbbbbb", "p-cccccccccc", "p-dddddddddd");
        let two = two("text-copy");
        for id in [ROW, second, third, broken] {
            two.add(id, "");
        }
        two.row_file(
            ROW,
            "\n# Why\n\nbecause\n\n# Extra\n\nmore\n\n# Done when\n\nit works\n\n# Notes\n",
        );
        two.row_file(second, BODY);
        let pending = format!("---\nid: {third}\n---\n{BODY}");
        // A pending row file as an earlier release left it.
        let left = two.scene.project.join(".fgos/runtime/pending-files");
        fs::create_dir_all(&left).unwrap();
        let entry = serde_json::json!({
            "path": format!("plans/backlog/{third}-a.md"),
            "bytes": pending.into_bytes(),
        });
        fs::write(left.join("1.json"), entry.to_string()).unwrap();
        fs::write(
            two.scene
                .project
                .join(format!("plans/backlog/{broken}-a.md")),
            "no frontmatter\n",
        )
        .unwrap();
        let version = |id: &str| two.ok("m1", &["show", id], "")["version"].clone();
        let versions = [version(ROW), version(second)];

        let before = two.events();
        let checked = two.ok("m1", &["import", "--text", "--check"], "");
        assert_eq!(
            checked["counts"],
            serde_json::json!({ "copied": 3, "already": 0, "unmatched": 0, "broken": 1 }),
            "{checked}"
        );
        assert_eq!(two.events(), before, "--check writes nothing");

        let copied = two.ok("m1", &["import", "--text"], "");
        assert_eq!(copied["counts"], checked["counts"], "{copied}");
        assert_eq!(two.events(), before + 3, "one event per row");
        assert_eq!(two.section("m1", ROW, "why"), "because\n\n## Extra\n\nmore");
        assert_eq!(two.section("m1", third, "done-when"), "it works");
        assert_eq!(
            [version(ROW), version(second)],
            versions,
            "no version moved"
        );

        // A note appended after the copy leaves the row holding all its file says.
        two.ok("m1", &["set", second, "--append-note"], "later");
        two.row_file(ROW, "\n# Why\n\nedited\n");
        let again = two.ok("m1", &["import", "--text"], "");
        assert_eq!(
            again["counts"],
            serde_json::json!({ "copied": 0, "already": 2, "unmatched": 1, "broken": 1 }),
            "{again}"
        );
        let unmatched = again["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["verdict"] == "unmatched")
            .unwrap();
        assert_eq!(
            (unmatched["id"].as_str(), unmatched["line"].as_str()),
            (Some(ROW), Some("edited"))
        );
        assert_eq!(two.section("m1", ROW, "why"), "because\n\n## Extra\n\nmore");
    }

    #[test]
    fn text_commands_copy_a_row_not_copied_yet_and_import_takes_a_hand_edit() {
        if in_child_process(
            "text::text_commands_copy_a_row_not_copied_yet_and_import_takes_a_hand_edit",
            "FGOS_TEST_TEXT_FIRST",
        ) {
            return;
        }
        let two = two("text-first");
        two.add(ROW, "");
        two.row_file(ROW, BODY);
        let shown = two.ok("m1", &["show", ROW], "");
        assert_eq!(shown["textSource"], "file", "{shown}");
        let before = two.events();
        assert_eq!(
            two.replace("m1", "why", "absent", "x").unwrap_err().code,
            "text-moved"
        );
        assert_eq!(two.events(), before, "a refused replace copies nothing");
        let answer = two.ok("m1", &["set", ROW, "--append-note"], "appended");
        assert_eq!(answer["copied"], true, "{answer}");
        assert_eq!(two.events(), before + 2, "the copy and the note, together");
        assert_eq!(two.section("m1", ROW, "why"), "because");
        assert_eq!(two.section("m1", ROW, "notes"), "first\n\nappended");

        // The file, edited by hand, never saw the appended note: the note stays after the file's notes.
        two.row_file(
            ROW,
            "\n# Why\n\nedited\n\n# Done when\n\nit works\n\n# Notes\n\nfirst, edited\n",
        );
        let file = format!("plans/backlog/{ROW}-a.md");
        let imported = two.ok("m1", &["import", &file], "");
        assert_eq!(
            imported["text"],
            serde_json::json!([
                { "section": "why", "verdict": "import" },
                { "section": "done-when", "verdict": "same" },
                { "section": "notes", "verdict": "import" },
            ]),
            "{imported}"
        );
        assert_eq!(two.section("m1", ROW, "notes"), "first, edited\n\nappended");

        // A file that holds a text the record has since changed does not bring it back.
        two.replace("m1", "why", "edited", "newer").unwrap();
        let stale = two.ok("m1", &["import", &file], "");
        assert_eq!(
            stale["text"][0]["verdict"], "refused:text-behind-record",
            "{stale}"
        );
        assert_eq!(two.section("m1", ROW, "why"), "newer");
    }
}

// ---- which record a decision is read from ----------------------------------------------------------------------

/// A head may admit a `lane: fast` plan on an approval with no run frame, whatever status its file prints.
#[test]
fn a_fast_plan_keeps_its_lane_when_its_file_prints_an_unknown_status() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_FAST_UNKNOWN_STATUS";
    if in_child_process(
        "a_fast_plan_keeps_its_lane_when_its_file_prints_an_unknown_status",
        CHILD,
    ) {
        return;
    }
    std::env::remove_var("FGOS_HEAD_ROLE");
    let scene = Scene::with_store("fast-unknown-status");
    let dir = PLAN.strip_prefix("plan:").unwrap();
    let dir = scene.project.join("plans").join(dir);
    fs::create_dir_all(&dir).unwrap();
    let plan = "---\ncontract: plan-v1\nstatus: not-a-status\nlane: fast\n---\n";
    fs::write(dir.join("plan.md"), plan).unwrap();
    set_status(&scene, "lead", PLAN, "draft").unwrap();
    ask(
        &scene,
        Approval {
            id: "q-fast",
            reference: PLAN,
            asked_at: "2100-01-01T00:00:00Z",
            allows: "ready.",
            answer: Some((Some("Approve"), None, None)),
        },
    );
    let answer = set_status(&scene, "planner", PLAN, "ready");
    assert!(
        !matches!(&answer, Err(refused) if refused.code == "end-state-not-approved"),
        "{answer:?}"
    );
}

/// The keeper lists the rows of a done plan, then closes them: a reopen in between leaves them alone.
#[test]
fn close_plan_leftover_of_a_reopened_plan_writes_nothing() {
    const CHILD: &str = "FGOS_TEST_CLOSE_PLAN_REOPENED";
    if in_child_process(
        "close_plan_leftover_of_a_reopened_plan_writes_nothing",
        CHILD,
    ) {
        return;
    }
    let scene = closing_scene("close-reopened", &[ROW_A]);
    publish_plan(&scene, &format!("source:\n  - {ROW_A}\n"));
    let address = format!("plan:{CLOSING}");
    door_call(&scene, set_call(&address, "draft")).unwrap();
    let plans = backlog_host::recorded_rows(&scene.project).unwrap().plans;
    assert_eq!(
        plans.get(&address).map(String::as_str),
        Some("draft"),
        "the row search reads the recorded plan status"
    );
    let before = recorded(&scene);
    backlog_host::close_row_left_open(
        &scene.project,
        shipped_payload_root,
        &closer(),
        CLOSING,
        ROW_A,
    )
    .unwrap();
    assert_eq!(recorded(&scene), before);
    assert_eq!(plan_on(&record_view(&scene)).as_deref(), Some("draft"));
}

/// Domain `coding` as shipped, and `other`, which alone names `todo` `queued`.
struct TwoDomains(CompiledRegistry);

impl fgos_work_item::Registry for TwoDomains {
    fn domain(&self, domain: &str) -> Option<fgos_work_item::DomainSpec> {
        let mut spec = fgos_work_item::Registry::domain(&self.0, "coding")?;
        match domain {
            "coding" => {}
            // A workflow that declares its stages, so a delivered row reaches its last one.
            "staged" => {
                spec.workflows.clear();
                spec.default_workflow = ["execute", "retrospective"]
                    .map(|stage| fgos_work_item::model::stage::StageDecl::new(stage, &[]))
                    .into();
            }
            "other" => {
                spec.layer_b = [("queued".to_owned(), "todo".to_owned())].into();
                spec.layer_c.clear();
                spec.default_c.clear();
            }
            _ => return None,
        }
        Some(spec)
    }
}

#[test]
fn set_domain_with_a_status_judges_the_status_against_the_new_domain() {
    let scene = two_rows("set-domain");
    let pending = PendingFileStore::under(&scene.project);
    let (caller, claims) = (who("m1", true), scene.claims());
    let registry = TwoDomains(CompiledRegistry {
        root: scene.registry.root.clone(),
    });
    let door = Door {
        log: &scene.log,
        caller: &caller,
        registry: &registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    let what = SetItem {
        domain: Some("other".into()),
        status: Some("queued".into()),
        ..SetItem::default()
    };
    door.set(ROW_A, &what, &WriteOpts::default()).unwrap();
    let view = backlog_door_view_of(&scene.log);
    assert_eq!(view.items[ROW_A].domain, "other");
    assert_eq!(view.items[ROW_A].status, "todo");
}

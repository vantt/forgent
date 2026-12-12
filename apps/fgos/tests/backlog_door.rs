//! The grown `fgos backlog` door (`wiring/backlog_door.rs`, compiled here from its source): the view folded from the
//! work-item stream, the writes that make no commit, and the cross-machine claim ref. The stream is the crate's
//! `ItemLog` port; the Event Store adapter of that port and Identity's answer for a process are proved where they
//! live. What the door does with them is proved here.
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/authority_model_dir.rs"]
mod authority_model_dir;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_door.rs"]
mod backlog_door;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_host.rs"]
mod backlog_host;
#[allow(dead_code)]
#[path = "../src/wiring/event_store_clone.rs"]
mod event_store_clone;
#[allow(dead_code)]
#[path = "../src/wiring/identity_log.rs"]
mod identity_log;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;

use backlog_door::{CompiledRegistry, Door, NewRow, SetItem, SystemClock, WriteOpts};
use fgos_supervision::pending::PendingFileStore;
use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, Clock, Event, ItemLog, Refusal};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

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
            base: base.into(),
            claim_ref: format!("refs/fgos/claims/{artifact}"),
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

fn scratch(label: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("fgos-backlog-door-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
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
        git(&project, &["push", "-q", "-u", "origin", "trunk"]);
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
        false,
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
    door.link("p-aaaaaaaaaa", "source", "n", false, &opts)
        .unwrap();
    let refused = door
        .link("p-aaaaaaaaaa", "source", "n", false, &opts)
        .unwrap_err();
    assert_eq!(refused.code, "replayed-key");
}

/// A log that refuses one append when the count of appends it still lets through reaches zero.
struct FailingLog {
    inner: MemoryLog,
    lets_through: Mutex<Option<usize>>,
}

impl ItemLog for FailingLog {
    fn append(&self, event: &Event) -> Result<(), Refusal> {
        let mut armed = self.lets_through.lock().unwrap();
        match *armed {
            Some(0) => {
                *armed = None;
                return Err(Refusal::new("event-store-unavailable"));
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
    let goals = door.query("goals", None).unwrap();
    assert_eq!(goals["goals"][0]["id"], "p-gggggggggg");
    assert_eq!(goals["goals"][0]["goalRank"], 1);
    assert_eq!(goals["goals"][0]["active"], true);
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
    assert_eq!(out["pending"], true);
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
    assert_eq!(
        shown["pendingFile"], "plans/backlog/p-aaaaaaaaaa-a-row.md",
        "show names the pending file"
    );
    let held = pending
        .find("plans/backlog/p-aaaaaaaaaa-a-row.md")
        .unwrap()
        .unwrap();
    assert_eq!(held.bytes, b"# Why\n\nbecause\n");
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
fn concurrent_claims_on_one_ref_end_with_one_holder() {
    let scene = Scene::new("claims");
    // Two doors share one in-memory claim table (the compare-and-swap of one ref); the two-clone proof over a bare
    // origin comes with the git claim adapter.
    let results: Vec<Result<Value, Refusal>> = std::thread::scope(|s| {
        let handles: Vec<_> = [
            ("m1", scene.project.clone(), "a.json"),
            ("m2", scene.base.join("second"), "b.json"),
        ]
        .into_iter()
        .map(|(machine, root, cache)| {
            let (log, registry, base) = (scene.log.clone(), &scene.registry, &scene.base);
            let origin = scene.claims.clone();
            s.spawn(move || {
                let (me, claims, pending) =
                    (who(machine, true), origin, PendingFileStore::under(&root));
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
                door.claim(PLAN, "lead", Some("abc"), &WriteOpts::default())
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
    let (me, claims, pending) = (
        who("m1", true),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let view = scene
        .door(&me, &claims, &cache, &pending)
        .show(PLAN)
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
}

#[test]
fn a_released_claim_frees_the_ref_for_another_holder() {
    let scene = Scene::new("release");
    let (me, claims, pending) = (
        who("m1", true),
        scene.claims(),
        PendingFileStore::under(&scene.project),
    );
    let cache = scene.base.join("c.json");
    let door = scene.door(&me, &claims, &cache, &pending);
    door.claim(PLAN, "lead", None, &WriteOpts::default())
        .unwrap();
    let same_machine_other = door
        .claim(PLAN, "planner", None, &WriteOpts::default())
        .unwrap_err();
    assert_eq!(same_machine_other.code, "held-claimed");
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
    door.claim(PLAN, "planner", None, &WriteOpts::default())
        .unwrap();
}

#[test]
fn the_clock_gives_a_utc_timestamp() {
    assert!(SystemClock.now().ends_with('Z'));
}

#[test]
fn show_reports_unrendered_sha_for_a_foreign_push_with_an_empty_ledger_and_imports_nothing() {
    const CHILD: &str = "FGOS_TEST_BACKLOG_SHOW_UNRENDERED";
    if std::env::var_os(CHILD).is_none() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "show_reports_unrendered_sha_for_a_foreign_push_with_an_empty_ledger_and_imports_nothing",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }

    use fgos_work_item::ItemLog;
    use std::os::unix::fs::PermissionsExt;

    let scene = Scene::new("show-unrendered");
    let state = scene.base.join("state");
    let home = scene.base.join("home");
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
        fs::set_permissions(scene.project.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
    }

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
    };
    backlog_host::record_row(&scene.project, shipped, &new_row, &caller).unwrap();

    // Render as another clone would have landed it, with an empty ledger on this machine.
    let log = backlog_host::StoreItemLog::open(&scene.project, "reader").unwrap();
    let view = fgos_work_item::model::view::View::fold_converging(log.read_since(0).unwrap());
    let rendered =
        fgos_work_item::render::render_item_over(&view, "p-aaaaaaaaaa", &new_row.prose).unwrap();
    let item_path = scene.project.join(&new_row.path);
    fs::create_dir_all(item_path.parent().unwrap()).unwrap();
    fs::write(&item_path, &rendered.text).unwrap();
    assert!(!scene.project.join(".fgos/cache/work-render.json").exists());

    let show_call = portfolio::DoorCall {
        sub: "show".into(),
        positional: vec!["p-aaaaaaaaaa".into()],
        status: None,
        reason: None,
        lifts: None,
        layer_c: None,
        work_type: None,
        ceiling: None,
        goal_rank: None,
        reviewed: None,
        active: None,
        not_before: None,
        waiting_on: None,
        relations: Vec::new(),
        remove: false,
        base: None,
        key: None,
    };
    let clean = backlog_host::run_call(&scene.project, shipped, &show_call, &caller).unwrap();
    assert!(clean.get("unrenderedSha").is_none(), "{clean}");

    // A foreign push edits the file on disk; this clone still has an empty ledger.
    let foreign = rendered.text.replace("title: A row", "title: Foreign push");
    fs::write(&item_path, &foreign).unwrap();
    let expected_sha = fgos_work_item::render::blob_sha(&foreign);
    let shown = backlog_host::run_call(&scene.project, shipped, &show_call, &caller).unwrap();
    assert_eq!(shown["unrenderedSha"], expected_sha, "{shown}");
    assert_eq!(shown["unrenderedPath"], new_row.path, "{shown}");
    assert_eq!(shown["title"], "A row", "show must import nothing: {shown}");
    assert_eq!(
        log.read_since(0).unwrap().len(),
        1,
        "no import event recorded by show"
    );
}

#[test]
fn show_reports_corrupt_render_ledger_without_overwriting_it() {
    let scene = Scene::new("show-corrupt-ledger");
    let log = MemoryLog::default();
    let pending = PendingFileStore::under(&scene.project);
    let caller = who("m1", false);
    let claims = MemoryClaims::default();
    let door = Door {
        log: &log,
        caller: &caller,
        registry: &scene.registry,
        clock: &SystemClock,
        claims: &claims,
        pending: &pending,
    };
    door.add(
        &NewRow {
            id: "p-bbbbbbbbbb".into(),
            title: "Row".into(),
            priority: "P2".into(),
            area: "supervision".into(),
            domain: "coding".into(),
            work_type: "task".into(),
            path: "plans/backlog/p-bbbbbbbbbb-row.md".into(),
            prose: "# Why\n\nbecause\n".into(),
        },
        &WriteOpts::default(),
    )
    .unwrap();
    let ledger_path = scene.project.join(".fgos/cache/work-render.json");
    fs::create_dir_all(ledger_path.parent().unwrap()).unwrap();
    fs::write(&ledger_path, b"{not valid json").unwrap();

    let mut out = door.show("p-bbbbbbbbbb").unwrap();
    let view = door.view().unwrap();
    backlog_host::note_unrendered(&scene.project, "p-bbbbbbbbbb", Some(&view), &mut out);
    assert!(
        out["renderLedgerWarning"]
            .as_str()
            .is_some_and(|w| w.contains("corrupt render ledger")),
        "corrupt ledger must be reported: {out}"
    );
    let err = backlog_host::RenderLedger::record(
        &scene.project,
        &[fgos_supervision::land::RenderedBlob {
            target: "p-bbbbbbbbbb".into(),
            path: "plans/backlog/p-bbbbbbbbbb-row.md".into(),
            sha: "0".repeat(40),
            text: "x".into(),
            version: "v1".into(),
            position: 1,
        }],
    )
    .unwrap_err();
    assert!(err.contains("corrupt render ledger"), "{err}");
    assert_eq!(fs::read_to_string(&ledger_path).unwrap(), "{not valid json");
}

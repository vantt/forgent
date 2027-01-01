//! Walks `packages/session-host/contracts/head-session-refusals.v1.json`: every refusal the Node `session start`,
//! `stop` and `rotate` use cases and the successor's `session answered` gave is given by the native ones, under the
//! same code and exit category (the `relay` vectors are walked by the run supervisor's `head_request` tests).

use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use fgos_execution_engine::transport_round::session_attempt::SessionLaunchError;

use super::rotate::{self, Answer, LastRead, RotateConfig, RotatePorts};
use super::start::{self, StartArgs, StartPorts};
use super::stop::{self, StopArgs, StopPorts};
use super::{head_role, lineage_of, HeadRefusal};
use crate::wiring::head_relay::Task;

const VECTORS: &str =
    include_str!("../../../../../packages/session-host/contracts/head-session-refusals.v1.json");

struct World {
    w: Value,
    ends: RefCell<Vec<Value>>,
    /// The start requests the opening was asked for, in order.
    opened: RefCell<Vec<Value>>,
    /// The launch requests, in order.
    launched: RefCell<Vec<Value>>,
    /// The rigor each seat was asked at, in order.
    bound: RefCell<Vec<String>>,
    /// The claims and worktrees asked for, in order.
    asked: RefCell<Vec<String>>,
}

impl World {
    fn text(&self, key: &str) -> Option<&str> {
        self.w[key].as_str()
    }
    fn refuse(&self, key: &str) -> Result<(), HeadRefusal> {
        match self.text(key) {
            Some(code) => Err(HeadRefusal::new(code, format!("{key} refused"))),
            None => Ok(()),
        }
    }
}

/// A text field of a world object; empty when the vector leaves it out.
fn world_text(object: &serde_json::Map<String, Value>, key: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

impl StartPorts for World {
    fn rotation_holds(&self, _: &str, _: &str) -> bool {
        self.w["rotationHolds"] == json!(true)
    }
    fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
        // What Identity says once a launch was tried: a session that came up behind a failed answer, or nothing it
        // can tell.
        if !self.launched.borrow().is_empty() {
            match self.w.get("holderAfterLaunch") {
                Some(Value::Null) => {
                    return Err(HeadRefusal::new("identity-unavailable", "no answer"))
                }
                Some(holder) => return Ok(Some(holder.clone())),
                None => {}
            }
        }
        Ok(self.w.get("holder").cloned())
    }
    fn front(&self, _: &str) -> Result<(), String> {
        self.text("front").map_or(Ok(()), |c| Err(c.to_owned()))
    }
    fn task(&self, _: &str, name: &str) -> Result<Option<Task>, HeadRefusal> {
        let t = &self.w["task"];
        if let Some(code) = t["refused"].as_str() {
            return Err(HeadRefusal::new(code, "no task"));
        }
        let kind = match t["kind"].as_str() {
            Some("plan") => "plan",
            Some("discussion") => "discussion",
            Some("backlog") => "backlog",
            _ => {
                return Ok(Some(Task {
                    kind: "plan",
                    dir: name.into(),
                    path: format!("plans/{name}/plan.md"),
                    domain: None,
                    row: None,
                }))
            }
        };
        Ok(Some(Task {
            kind,
            dir: t["dir"].as_str().unwrap_or_default().into(),
            path: t["path"].as_str().unwrap_or_default().into(),
            domain: None,
            row: t["row"].as_str().map(str::to_owned),
        }))
    }
    fn choose_domain(&self, _: &Task) -> Option<String> {
        self.text("chooseDomain").map(str::to_owned)
    }
    fn held(&self, _: &Task, _: &str) -> Result<Option<String>, HeadRefusal> {
        self.refuse("held")?;
        Ok(self.text("told").map(str::to_owned))
    }
    fn claim_head(&self, task: &Task, _: &str) -> Result<Vec<(String, String)>, HeadRefusal> {
        self.asked.borrow_mut().push(format!(
            "claim {} {} row={}",
            task.kind,
            task.dir,
            task.row.as_deref().unwrap_or("-")
        ));
        self.refuse("claim")?;
        let taken = self.w["taken"].as_array().into_iter().flatten();
        let claim = |address: &str| (address.to_owned(), format!("claim-of-{address}"));
        Ok(taken.filter_map(Value::as_str).map(claim).collect())
    }
    fn give_back(&self, role: &str, claims: &[(String, String)]) -> Result<(), String> {
        let addresses: Vec<&str> = claims.iter().map(|(address, _)| address.as_str()).collect();
        self.asked
            .borrow_mut()
            .push(format!("give back {role} {}", addresses.join(" ")));
        self.text("giveBack")
            .map_or(Ok(()), |why| Err(why.to_owned()))
    }
    fn owe(&self, role: &str, claims: &[(String, String)]) -> Result<(), String> {
        let addresses: Vec<&str> = claims.iter().map(|(address, _)| address.as_str()).collect();
        self.asked
            .borrow_mut()
            .push(format!("owe {role} {}", addresses.join(" ")));
        Ok(())
    }
    fn origin_claim(&self, _: &str) -> Result<Option<start::OriginClaim>, String> {
        match &self.w["origin"] {
            Value::String(_) => Err("unreadable".into()),
            Value::Object(claim) => Ok(Some(start::OriginClaim {
                host: world_text(claim, "host"),
                holder: world_text(claim, "lead"),
                running: world_text(claim, "status") == "running",
            })),
            _ => Ok(None),
        }
    }
    fn this_machine(&self) -> Result<(String, String), String> {
        let m = &self.w["machine"];
        Ok((
            m[0].as_str().unwrap_or("m1").into(),
            m[1].as_str().unwrap_or("box1").into(),
        ))
    }
    fn ensure_worktree(
        &self,
        path: &Path,
        branch: &str,
        _: Option<&start::Usable<'_>>,
    ) -> Result<Vec<String>, HeadRefusal> {
        self.asked
            .borrow_mut()
            .push(format!("worktree {} {branch}", path.display()));
        self.refuse("worktree").map(|()| Vec::new())
    }
    fn pin(&self, _: &str) -> Result<(), HeadRefusal> {
        self.refuse("pin")
    }
    fn handoff(&self, _: &str, _: &str) -> Option<String> {
        None
    }
    fn runner_config(&self) -> Result<Value, HeadRefusal> {
        Ok(self.w.get("runner").cloned().unwrap_or_else(|| json!({})))
    }
    fn persona_rigor(&self, _: &str) -> Option<String> {
        self.text("personaRigor").map(str::to_owned)
    }
    fn bind(&self, _: &str, _: &str, rigor: &str, _: &Value) -> Result<Value, HeadRefusal> {
        self.bound.borrow_mut().push(rigor.to_owned());
        self.refuse("bind")
            .map(|()| json!({ "executor": "claude", "cli": "claude" }))
    }
    fn soft(&self, _: &str) -> Result<f64, HeadRefusal> {
        Ok(0.5)
    }
    fn kept_transcript(&self, _: &str) -> Option<String> {
        self.text("kept").map(str::to_owned)
    }
    fn opening(&self, request: &Value) -> Result<String, HeadRefusal> {
        self.opened.borrow_mut().push(request.clone());
        Ok("hello".into())
    }
    fn launch(&self, request: &Value) -> Result<Value, SessionLaunchError> {
        self.launched.borrow_mut().push(request.clone());
        match self.text("launch") {
            Some(code) => {
                let refused = SessionLaunchError::new(code, "no launch");
                Err(match self.text("launchState") {
                    Some(state) => refused.with("launchState", json!(state)),
                    None => refused,
                })
            }
            None => {
                Ok(json!({ "placement": { "host": "terminal", "key": "k9" }, "runDir": "/r/01" }))
            }
        }
    }
    fn resume_held(&self, _: &str) -> bool {
        true
    }
    fn role_refusal(&self, _: &str) -> Option<(String, String)> {
        self.text("roleRefusal")
            .map(|c| (c.to_owned(), "the role".to_owned()))
    }
    fn next_gen(&self, _: &str, _: &str) -> u64 {
        1
    }
    fn activation_id(&self) -> Option<String> {
        None
    }
    fn now_ms(&self) -> i64 {
        0
    }
}

impl StopPorts for World {
    fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
        Ok(self.w.get("holder").cloned())
    }
    fn now_ms(&self) -> i64 {
        0
    }
    fn keep(&self) -> Result<usize, String> {
        self.text("keep").map_or(Ok(10), |why| Err(why.to_owned()))
    }
    fn supervisor_alive(&self, _: &Path) -> bool {
        self.w["alive"] != json!(false)
    }
    fn end_attempt(&self, _: &Path, _: Option<&str>) -> Value {
        let mut ends = self.ends.borrow_mut();
        if ends.is_empty() {
            json!({ "adopt": { "state": "closed" } })
        } else {
            ends.remove(0)
        }
    }
    fn request_stop(&self, _: &Path) -> bool {
        self.w["requestStop"] != json!(false)
    }
    fn closed(&self, _: &Path) -> bool {
        false
    }
    fn close_wait(&self) -> (Duration, Duration) {
        (Duration::ZERO, Duration::ZERO)
    }
    fn retire(&self, _: &str, _: Option<&Path>) -> Result<(), String> {
        self.text("retire").map_or(Ok(()), |c| Err(c.to_owned()))
    }
    fn end_cli(&self, _: &Value) {}
    fn work_ended(&self, _: &str, _: &str) -> bool {
        false
    }
    fn free_builds(&self, _: &str, _: Option<(&str, &str)>, _: Option<&Value>) {}
}

impl RotatePorts for World {
    fn now_ms(&self) -> i64 {
        0
    }
    fn sleep(&self, _: Duration) {}
    fn poll(&self) -> Duration {
        Duration::ZERO
    }
    fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
        Ok(self.w.get("holder").cloned())
    }
    fn lock(&self, _: &str, _: &str) -> Option<Box<dyn std::any::Any>> {
        (self.w["lockBusy"] != json!(true)).then(|| Box::new(()) as Box<dyn std::any::Any>)
    }
    fn holds(&self, _: &str, _: &str) -> bool {
        self.w["rotationHolds"] == json!(true)
    }
    fn judge(&self, _: &Value) -> &'static str {
        match self.text("executor") {
            Some("dead") => "dead",
            Some("alive") => "alive",
            _ => "unknown",
        }
    }
    fn self_record(&self) -> Value {
        Value::Null
    }
    fn end(&self, _: &str) -> bool {
        true
    }
    fn closed(&self, _: &str) -> bool {
        true
    }
    fn stopped(&self, _: &str) -> bool {
        false
    }
    fn logged_out(&self, _: &str) -> bool {
        false
    }
    fn last_message(&self, _: &str, _: Option<&str>) -> LastRead {
        LastRead::NoFolder
    }
    fn final_turn_wait_ms(&self) -> i64 {
        0
    }
    fn task_path(&self, _: &str, _: &str) -> Result<Option<String>, HeadRefusal> {
        Ok(None)
    }
    fn config(&self, _: &str) -> Result<RotateConfig, HeadRefusal> {
        Ok(RotateConfig {
            keep: 10,
            ..Default::default()
        })
    }
    fn exists(&self, _: &str) -> bool {
        true
    }
    fn next_gen(&self, _: &str, _: &str) -> u64 {
        2
    }
    fn place(&self, _: &str, _: &str, _: Option<&str>, _: u64) -> Result<Value, HeadRefusal> {
        Err(HeadRefusal::new("start-refused", "no place"))
    }
    fn restore_role(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn lease(&self, _: &str, _: &str, _: Option<u64>) -> Option<(String, String)> {
        None
    }
    fn quarantine(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn orphan_successor(&self, _: &str, _: &str) -> Option<Value> {
        None
    }
    fn activation_id(&self) -> Option<String> {
        None
    }
    fn spawn_executor(&self, _: &Path, _: &Path) -> Result<u32, String> {
        self.text("spawn").map_or(Ok(42), |why| Err(why.to_owned()))
    }
    fn random_hex(&self, bytes: usize) -> String {
        "a".repeat(bytes * 2)
    }
}

fn text(args: &Value, key: &str) -> Option<String> {
    args[key].as_str().map(str::to_owned)
}

// No vector can say it: only a successor is given a generation, and only it may start on a settled discussion.
#[test]
fn a_shapers_successor_starts_although_its_settled_discussion_takes_no_claim() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("head-session-successor-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let world = World {
        w: json!({ "claim": "discussion-not-open", "task": { "kind": "discussion", "dir": "ds-aaaaaaaaaa-d",
            "path": "plans/discussions/ds-aaaaaaaaaa-d/DISCUSSION.md" } }),
        ends: Default::default(),
        opened: Default::default(),
        launched: Default::default(),
        bound: Default::default(),
        asked: Default::default(),
    };
    let args = start::StartArgs {
        persona: "shaper".into(),
        name: "t-d".into(),
        for_question: None,
        beside: None,
    };
    let place = |gen| start::place_head(&root, &args, gen, None, false, &world);
    assert_eq!(place(None).unwrap_err().code, "discussion-not-open");
    place(Some(2)).expect("the successor is placed");
    let _ = std::fs::remove_dir_all(&root);
}

// No vector can say it: the hold is read before anything of the start exists, and whoever may pass it is told.
#[test]
fn a_held_start_is_refused_before_its_claim_and_one_that_may_pass_is_told_of_the_hold() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("head-session-held-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let task = json!({ "kind": "discussion", "dir": "ds-aaaaaaaaaa-d",
        "path": "plans/discussions/ds-aaaaaaaaaa-d/DISCUSSION.md" });
    let world = |w: Value| World {
        w,
        ends: Default::default(),
        opened: Default::default(),
        launched: Default::default(),
        bound: Default::default(),
        asked: Default::default(),
    };
    let args = StartArgs {
        persona: "shaper".into(),
        name: "t-d".into(),
        ..Default::default()
    };
    let held = world(json!({ "held": "held-by-hold", "claim": "not-reached", "task": task }));
    let refused = start::start(&root, &args, &held).unwrap_err();
    assert_eq!(refused.code, "held-by-hold");
    let passing = world(json!({ "told": "The hold h is on everything", "task": task }));
    let answer = start::start(&root, &args, &passing).unwrap();
    let warnings = answer["warnings"].to_string();
    assert!(warnings.contains("The hold h"), "{answer}");
    let _ = std::fs::remove_dir_all(&root);
}

// Why no existing test proves it: a plain restart goes through neither the generation a rotation gives nor the slept
// record a wake reads. The task's own resolution from the claim is `head_claim`'s proof.
#[test]
fn a_rotation_and_a_wake_of_a_row_head_give_the_worktree_branch_claims_and_opening_of_its_start() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("head-session-row-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    let row = "p-aaaaaaaaaa";
    for (task, tree) in [
        (
            json!({ "kind": "backlog", "dir": row, "path": "plans/backlog/x.md", "row": row }),
            row,
        ),
        (
            json!({ "kind": "discussion", "dir": "ds-aaaaaaaaaa-d", "row": row,
                "path": "plans/discussions/ds-aaaaaaaaaa-d/DISCUSSION.md" }),
            "ds-aaaaaaaaaa-d",
        ),
    ] {
        let args = StartArgs {
            persona: "shaper".into(),
            name: format!("t-{row}"),
            ..Default::default()
        };
        let slept = json!({});
        let placed = |gen, wake_from: Option<&Value>| {
            let world = World {
                w: json!({ "task": task }),
                ends: Default::default(),
                opened: Default::default(),
                launched: Default::default(),
                bound: Default::default(),
                asked: Default::default(),
            };
            start::place_head(&project, &args, gen, wake_from, false, &world).unwrap();
            let payloads = world.opened.borrow()[0]["payloads"].clone();
            (world.asked.into_inner(), payloads)
        };
        let started = placed(None, None);
        let kind = task["kind"].as_str().unwrap();
        let dir = task["dir"].as_str().unwrap();
        assert_eq!(
            started.0,
            [
                format!("claim {kind} {dir} row={row}"),
                format!(
                    "worktree {} discussion/{tree}",
                    root.join("project-worktrees").join(tree).display()
                ),
            ]
        );
        assert_eq!(placed(Some(2), None), started, "rotation");
        assert_eq!(placed(None, Some(&slept)), started, "wake");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn every_recorded_refusal_of_session_start_stop_rotate_and_answered_is_given_under_its_code() {
    let file: Value = serde_json::from_str(VECTORS).unwrap();
    let mut codes = std::collections::BTreeSet::new();
    for (i, v) in file["vectors"].as_array().unwrap().iter().enumerate() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("head-session-vec-{}-{i}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let world = World {
            w: v["world"].clone(),
            ends: RefCell::new(v["world"]["end"].as_array().cloned().unwrap_or_default()),
            opened: RefCell::new(Vec::new()),
            launched: RefCell::new(Vec::new()),
            bound: RefCell::new(Vec::new()),
            asked: Default::default(),
        };
        let a = &v["args"];
        let answered = match v["verb"].as_str().unwrap() {
            "relay" => {
                let _ = std::fs::remove_dir_all(&root);
                continue;
            }
            "rotate" => rotate::request_rotation(&root, a, &world),
            "answered" => {
                let lineage = lineage_of(&root, "secretary", "miu").unwrap();
                if let Some(pending) = v["world"].get("pending") {
                    fgos_session_host::rotation::request::write_json(
                        &lineage,
                        "rotation.json",
                        pending,
                    )
                    .unwrap();
                }
                let t = |k: &str| text(a, k).unwrap_or_default();
                let answer = Answer {
                    persona: t("persona"),
                    name: t("name"),
                    key: t("key"),
                    session_id: t("sessionId"),
                    rotation_id: t("rotationId"),
                    message: t("message"),
                };
                rotate::mark_answered(&root, &answer, &world)
            }
            "start" => start::start(
                &root,
                &StartArgs {
                    persona: text(a, "persona").unwrap_or_default(),
                    name: text(a, "name").unwrap_or_default(),
                    for_question: text(a, "forQuestion"),
                    beside: None,
                },
                &world,
            ),
            _ => {
                let args = StopArgs {
                    persona: text(a, "persona"),
                    name: text(a, "name"),
                    role: text(a, "role"),
                    reason: text(a, "reason"),
                    wake_at: text(a, "wakeAt"),
                    plan: text(a, "plan"),
                    phase: text(a, "phase"),
                };
                if let (Some(record), Some(p), Some(n)) =
                    (v["world"].get("record"), &args.persona, &args.name)
                {
                    let mut record = record.clone();
                    record["role"] = json!(head_role(p, n));
                    record["placement"] = json!({ "host": "terminal", "key": "k1" });
                    fgos_session_host::placement::write(&lineage_of(&root, p, n).unwrap(), &record)
                        .unwrap();
                }
                stop::stop(&root, &args, &world)
            }
        };
        let name = v["name"].as_str().unwrap();
        match (v.get("code"), answered) {
            (Some(code), Err(refused)) => {
                assert_eq!(
                    refused.code,
                    code.as_str().unwrap(),
                    "{name}: {}",
                    refused.message
                );
                codes.insert(refused.code);
            }
            (Some(code), Ok(answer)) => panic!("{name}: answered {answer}, wanted {code}"),
            (None, Err(refused)) => panic!("{name}: refused {refused:?}"),
            (None, Ok(answer)) => {
                for (key, want) in v["answer"].as_object().unwrap() {
                    match (key.as_str(), want) {
                        ("warnings", Value::Number(n)) => {
                            assert_eq!(
                                answer["warnings"].as_array().map(Vec::len),
                                n.as_u64().map(|n| n as usize),
                                "{name}"
                            )
                        }
                        _ => assert_eq!(&answer[key], want, "{name}: {key} of {answer}"),
                    }
                }
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(
        codes.len() >= 32,
        "every recorded code is walked: {codes:?}"
    );
}

#[test]
fn a_waking_head_refused_a_seat_launches_once_and_the_next_start_still_resumes() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("head-session-pool-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let store = json!({ "use": "anthropic", "resumeArgs": ["--resume", "{sessionId}"] });
    let mut w = json!({
        "runner": { "executors": { "claude": { "invocations": [{ "command": "claude", "credentialStore": store }] } } },
        "kept": "/r/kept",
        "launch": "lane-pool-full",
    });
    let slept = json!({
        "role": head_role("secretary", "miu"), "retiredReason": "sleep", "contextFraction": 0.1,
        "provider": "anthropic", "cliSessionId": "abc", "runDir": "/r/01",
        "placement": { "host": "terminal", "key": "k1" },
    });
    let lineage = lineage_of(&root, "secretary", "miu").unwrap();
    fgos_session_host::placement::write(&lineage, &slept).unwrap();
    let args = StartArgs {
        persona: "secretary".into(),
        name: "miu".into(),
        ..Default::default()
    };
    let world = |w: Value| World {
        w,
        ends: RefCell::new(Vec::new()),
        opened: RefCell::new(Vec::new()),
        launched: RefCell::new(Vec::new()),
        bound: RefCell::new(Vec::new()),
        asked: Default::default(),
    };
    let full = world(w.clone());
    let refused = start::start(&root, &args, &full).unwrap_err();
    assert_eq!(refused.code, "lane-pool-full");
    assert_eq!(
        full.launched.borrow().len(),
        1,
        "no second, fresh, start after the refused resume"
    );
    assert_eq!(
        fgos_session_host::placement::read(&lineage).unwrap(),
        Some(slept),
        "the slept record stays as it was"
    );
    w.as_object_mut().unwrap().remove("launch");
    let answer = start::start(&root, &args, &world(w)).unwrap();
    assert_eq!(answer["wake"]["mode"], "resume", "{answer}");
    let _ = std::fs::remove_dir_all(&root);
}

// No vector can say it: the vectors compare refusals, and this is what a refused start leaves claimed.
#[test]
fn a_failed_start_gives_back_only_what_it_took_and_only_when_no_head_can_come_of_it() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("head-session-give-back-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let address = "discussion:ds-aaaaaaaaaa-d";
    let given = vec![format!("give back head:shaper-t-d {address}")];
    let kept: Vec<String> = Vec::new();
    let cases = [
        (
            "before-the-launch",
            json!({ "pin": "persona-not-found" }),
            &given,
        ),
        (
            "refused-unlaunched",
            json!({ "launch": "lease-refused" }),
            &given,
        ),
        (
            "exited",
            json!({ "launch": "launch-unknown", "launchState": "exited" }),
            &given,
        ),
        (
            "outcome-unknown",
            json!({ "launch": "launch-unknown", "launchState": "unknown" }),
            &kept,
        ),
        ("key-in-use", json!({ "launch": "head-key-used" }), &kept),
        (
            "a-session-lives",
            json!({ "launch": "error", "holderAfterLaunch": { "ids": {} } }),
            &kept,
        ),
        (
            "cannot-be-judged",
            json!({ "launch": "error", "holderAfterLaunch": null }),
            &kept,
        ),
        (
            "held-before",
            json!({ "launch": "error", "taken": [] }),
            &kept,
        ),
        ("placement-pending", json!({ "launch": "error" }), &kept),
    ];
    for (tag, mut w, expected) in cases {
        let project = root.join(tag);
        std::fs::create_dir_all(&project).unwrap();
        if tag == "placement-pending" {
            let lineage = super::lineage_of(&project, "shaper", "t-d").unwrap();
            std::fs::create_dir_all(&lineage).unwrap();
            std::fs::write(
                lineage.join("placement.json"),
                r#"{"placement":{"host":"terminal","key":"k"},"runDir":"/none"}"#,
            )
            .unwrap();
        }
        w["task"] = json!({ "kind": "discussion", "dir": "ds-aaaaaaaaaa-d",
            "path": "plans/discussions/ds-aaaaaaaaaa-d/DISCUSSION.md" });
        if w.get("taken").is_none() {
            w["taken"] = json!([address]);
        }
        let world = World {
            w,
            ends: Default::default(),
            opened: Default::default(),
            launched: Default::default(),
            bound: Default::default(),
            asked: Default::default(),
        };
        let args = StartArgs {
            persona: "shaper".into(),
            name: "t-d".into(),
            ..Default::default()
        };
        start::start(&project, &args, &world).unwrap_err();
        let gave: Vec<String> = world
            .asked
            .borrow()
            .iter()
            .filter(|asked| asked.starts_with("give back"))
            .cloned()
            .collect();
        assert_eq!(&gave, expected, "{tag}");
    }
    // A rotation's placing gives nothing back itself: what it took is noted, unless a head may come of it.
    for (launch, noted) in [
        (
            "lease-refused",
            vec![format!("owe head:shaper-t-d {address}")],
        ),
        ("head-key-used", Vec::new()),
    ] {
        let world = World {
            w: json!({ "launch": launch, "taken": [address],
                "task": { "kind": "discussion", "dir": "ds-aaaaaaaaaa-d",
                    "path": "plans/discussions/ds-aaaaaaaaaa-d/DISCUSSION.md" } }),
            ends: Default::default(),
            opened: Default::default(),
            launched: Default::default(),
            bound: Default::default(),
            asked: Default::default(),
        };
        let args = StartArgs {
            persona: "shaper".into(),
            name: "t-d".into(),
            ..Default::default()
        };
        assert!(start::place_head(&root, &args, Some(2), None, true, &world).is_err());
        let said: Vec<String> = world
            .asked
            .borrow()
            .iter()
            .filter(|asked| asked.starts_with("owe") || asked.starts_with("give back"))
            .cloned()
            .collect();
        assert_eq!(said, noted, "{launch}");
    }
    // A give back that fails is said beside the start's own error.
    let world = World {
        w: json!({ "launch": "lease-refused", "giveBack": "origin is away", "taken": [address],
            "task": { "kind": "discussion", "dir": "ds-aaaaaaaaaa-d",
                "path": "plans/discussions/ds-aaaaaaaaaa-d/DISCUSSION.md" } }),
        ends: Default::default(),
        opened: Default::default(),
        launched: Default::default(),
        bound: Default::default(),
        asked: Default::default(),
    };
    let args = StartArgs {
        persona: "shaper".into(),
        name: "t-d".into(),
        ..Default::default()
    };
    let refused = start::start(&root, &args, &world).unwrap_err();
    assert_eq!(refused.code, "start-refused");
    assert!(
        refused.message.contains("no launch") && refused.message.contains("origin is away"),
        "{}",
        refused.message
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_argument_code_is_validation_a_rotation_conflict_and_any_other_refusal_precondition() {
    assert_eq!(HeadRefusal::new("bad-name", "").category(), "validation");
    assert_eq!(
        HeadRefusal::new("wake-at-invalid", "").category(),
        "validation"
    );
    assert_eq!(
        HeadRefusal::new("rotation-in-progress", "").category(),
        "conflict"
    );
    assert_eq!(
        HeadRefusal::new("held-other-machine:m2", "").category(),
        "precondition"
    );
}

/// What the start request carries as the domain fact when the model port answers `answer` for an item with no domain.
fn domain_fact_for(answer: Option<&str>) -> Value {
    let root = fgos_process::test_support::temp_dir().join(format!(
        "head-session-domain-{}-{}",
        std::process::id(),
        answer.unwrap_or("none")
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let mut w = json!({ "task": { "kind": "plan", "dir": "p", "path": "plans/p/plan.md" } });
    if let Some(domain) = answer {
        w["chooseDomain"] = json!(domain);
    }
    let world = World {
        w,
        ends: RefCell::new(Vec::new()),
        opened: RefCell::new(Vec::new()),
        launched: RefCell::new(Vec::new()),
        bound: RefCell::new(Vec::new()),
        asked: Default::default(),
    };
    let args = StartArgs {
        persona: "lead".into(),
        name: "t-p".into(),
        ..Default::default()
    };
    start::place_head(&root, &args, None, None, false, &world).unwrap();
    let fact = world.opened.borrow()[0]["facts"]["domain"].clone();
    let _ = std::fs::remove_dir_all(&root);
    fact
}

#[test]
fn an_item_with_no_domain_gets_the_domain_fact_only_from_a_sure_model_answer() {
    // The port answers a domain for a sure answer, and nothing for an unsure one or no model (`off`).
    assert_eq!(domain_fact_for(Some("coding")), json!("coding"));
    assert_eq!(domain_fact_for(None), Value::Null);
}

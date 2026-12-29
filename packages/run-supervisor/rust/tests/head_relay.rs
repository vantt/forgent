//! The argument rules of a head's relay verbs, walked over `contracts/head-request-refusals.v1.json`: every vector
//! is run through `head_relay::relay` with ports that answer from the vector's fixture (tickets are real files under
//! a scratch project), and every refusal code the file names has a vector that produces it.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fgos_run_supervisor::head_relay::{
    relay, BranchScope, Caller, CallerPlan, Ceilings, DiscussionScope, FinishFacts, FirstLand,
    FrameApproval, FrameCeiling, PlanFileLand, Refusal, RelayPorts,
};
use fgos_run_supervisor::head_ticket;
use serde_json::{json, Value};

fn contract() -> Value {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/head-request-refusals.v1.json");
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

struct Fake {
    fixture: Value,
    tickets: PathBuf,
    role: String,
    persona: String,
    id: String,
    host: RefCell<Vec<(Vec<String>, Option<String>)>>,
    stops: RefCell<Vec<String>>,
}

impl RelayPorts for Fake {
    fn plan_of_caller(&self) -> Result<CallerPlan, Refusal> {
        match &self.fixture["plan"] {
            Value::Null => Err(Refusal::new("plan-not-found", "no plan")),
            plan => Ok(CallerPlan {
                frame_ceiling: plan["frameCeiling"].as_object().map(|c| FrameCeiling {
                    dispatches: c["dispatches"].as_u64().unwrap(),
                    mutating_dispatches: c["mutatingDispatches"].as_u64().unwrap(),
                    approval: c.get("question").and_then(Value::as_str).map(|question| {
                        FrameApproval {
                            question: question.into(),
                            rigor_floors: serde_json::from_value(c["rigorFloors"].clone()).unwrap(),
                        }
                    }),
                }),
                dir: plan["dir"].as_str().unwrap().into(),
                footprint: serde_json::from_value(plan["footprint"].clone()).unwrap(),
            }),
        }
    }

    /// The host's answer for the two rows that declare a worktree, with the scope the fixture names.
    fn land_scope(&self, _branch: &str) -> Result<BranchScope, Refusal> {
        Ok(match self.persona.as_str() {
            "lead" => BranchScope::Plan,
            "shaper" => {
                let scope = &self.fixture["scope"];
                let list = |key: &str| -> Vec<String> {
                    serde_json::from_value(scope[key].clone()).unwrap_or_default()
                };
                let dirs = match scope["dirs"].is_null() {
                    true => vec![self.fixture["discussion"].as_str().unwrap().to_owned()],
                    false => list("dirs"),
                };
                let branches = match scope["branches"].is_null() {
                    true => dirs.iter().map(|d| format!("discussion/{d}")).collect(),
                    false => list("branches"),
                };
                BranchScope::Discussion(DiscussionScope {
                    branches,
                    dirs,
                    by_claim: scope["byClaim"].as_bool().unwrap_or(false),
                    first: scope["first"]["row"].as_str().map(|row| FirstLand {
                        row: row.to_owned(),
                        naming: serde_json::from_value(scope["first"]["naming"].clone()).unwrap(),
                    }),
                    own: scope["own"].as_bool().unwrap_or(true),
                    new_under: list("newUnder"),
                    changed: list("changed"),
                    held: list("held").into_iter().collect(),
                })
            }
            _ => BranchScope::NoBranch,
        })
    }

    fn claim_discussion(&self, dir: &str) -> Result<(), Refusal> {
        self.host
            .borrow_mut()
            .push((vec![format!("claim {dir}")], None));
        match self.fixture["claimRefuses"].as_str() {
            Some(code) => Err(Refusal::new(code, "refused by the claim door")),
            None => Ok(()),
        }
    }

    fn publishes_by_claim(&self) -> bool {
        self.fixture["byClaim"].as_bool().unwrap_or(false)
    }

    fn plan_bound(&self) -> bool {
        self.persona == "lead"
    }

    fn secretary_ceilings(&self) -> Result<Ceilings, Refusal> {
        let c = &self.fixture["ceilings"];
        Ok(Ceilings {
            max_minutes: c["maxMinutes"].as_u64().unwrap(),
            tier: c["tier"].as_str().unwrap().into(),
        })
    }

    fn linked_worktree(&self, dir: &str) -> bool {
        self.fixture["linkedWorktrees"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w == dir)
    }

    fn host_call(&self, argv: &[String], input: Option<&str>) -> Result<Value, Refusal> {
        self.host
            .borrow_mut()
            .push((argv.to_vec(), input.map(str::to_string)));
        match self.fixture["hostRefuses"].as_str() {
            Some(code) => Err(Refusal::new(code, "refused by the host")),
            None => Ok(json!({ "done": false })),
        }
    }

    fn start_ticket(&self, verb: &str, argv: Vec<String>) -> Result<Value, Refusal> {
        head_ticket::create(
            &self.tickets,
            &self.role,
            &self.id,
            verb,
            &argv,
            "/the/fgos",
            "2026-12-14T10:00:00.000Z",
        )?;
        Ok(json!({ "ticket": self.id, "state": "running", "argv": argv }))
    }

    fn read_tickets(&self, id: Option<&str>, wait_s: f64) -> Result<Value, Refusal> {
        let dir = head_ticket::ticket_dir(&self.tickets, &self.role)?;
        head_ticket::read(
            &dir,
            id,
            wait_s,
            head_ticket::ROUTE_RESULT_WAIT_MAX_S,
            &|_| Value::Null,
            &|_| {},
        )
    }

    fn stop_self(&self, reason: &str) -> bool {
        self.stops.borrow_mut().push(reason.into());
        true
    }

    fn hold_session(&self, release: bool) -> Result<Value, Refusal> {
        self.host
            .borrow_mut()
            .push((vec![format!("hold release={release}")], None));
        Ok(json!({ "held": !release }))
    }

    fn finish_facts(&self) -> FinishFacts {
        let finish = &self.fixture["finish"];
        FinishFacts {
            artifact: finish["artifact"].as_str().unwrap_or_default().into(),
            state: finish["state"].as_str().unwrap_or_default().into(),
            outstanding: serde_json::from_value(finish["outstanding"].clone()).unwrap_or_default(),
        }
    }

    /// Refuses with `planFileRefuses.code` only when the frame asks about exactly `planFileRefuses.when`, so a vector
    /// also proves which plan-file change the frame names.
    fn plan_file_change(&self, land: &PlanFileLand<'_>) -> Result<(), Refusal> {
        let asked = match land {
            PlanFileLand::Paths { paths, footprint } => {
                json!({ "paths": paths, "footprint": footprint })
            }
            PlanFileLand::Branch { branch } => json!({ "branch": branch }),
        };
        let refuses = &self.fixture["planFileRefuses"];
        match refuses["code"].as_str() {
            Some(code) if refuses["when"] == asked => {
                Err(Refusal::new(code, "refused by the guard"))
            }
            _ => Ok(()),
        }
    }
}

fn merged(base: &Value, over: Option<&Value>) -> Value {
    let mut fixture = base.clone();
    for (key, value) in over.and_then(Value::as_object).into_iter().flatten() {
        fixture[key] = value.clone();
    }
    fixture
}

#[test]
fn every_vector_of_the_relay_refusals_is_refused_by_its_code_or_runs_the_argv_it_names() {
    let contract = contract();
    let scratch = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-relay-vectors-{}", std::process::id()));
    let mut failures = Vec::new();
    for (k, vector) in contract["vectors"].as_array().unwrap().iter().enumerate() {
        let fixture = merged(&contract["fixture"], vector.get("fixture"));
        let tickets = scratch.join(k.to_string());
        let _ = std::fs::remove_dir_all(&tickets);
        let role = fixture["role"].as_str().unwrap().to_string();
        let id = vector["id"].as_str().unwrap_or("t1").to_string();
        for used in fixture["tickets"].as_array().unwrap() {
            head_ticket::create(
                &tickets,
                &role,
                used.as_str().unwrap(),
                "land",
                &[],
                "/the/fgos",
                "now",
            )
            .unwrap();
        }
        let writes: Vec<String> = serde_json::from_value(fixture["writes"].clone()).unwrap();
        let root = PathBuf::from(fixture["projectRoot"].as_str().unwrap());
        let fake = Fake {
            fixture: fixture.clone(),
            tickets: tickets.clone(),
            role: role.clone(),
            persona: vector["persona"].as_str().unwrap().into(),
            id: id.clone(),
            host: RefCell::new(Vec::new()),
            stops: RefCell::new(Vec::new()),
        };
        let caller = Caller {
            persona: vector["persona"].as_str().unwrap(),
            role: &role,
            writes: &writes,
            project_root: &root,
            id: &id,
        };
        let answer = relay(
            vector["verb"].as_str().unwrap(),
            &vector["args"],
            &caller,
            &fake,
        );
        let name = vector["name"].as_str().unwrap();
        let host = fake.host.borrow();
        match (vector["code"].as_str(), answer) {
            (Some(code), Err(refused)) if refused.code == code => {}
            (Some(code), other) => failures.push(format!("{name}: expected {code}, got {other:?}")),
            (None, Ok(data)) => {
                if let Some(argv) = vector.get("argv") {
                    if &data["argv"] != argv {
                        failures.push(format!(
                            "{name}: ticket argv {} is not {argv}",
                            data["argv"]
                        ));
                    }
                    let ticket = head_ticket::read_file(
                        &head_ticket::ticket_dir(&tickets, &role)
                            .unwrap()
                            .join(format!("{id}.json")),
                    )
                    .unwrap();
                    if (&ticket["argv"], &ticket["state"]) != (argv, &json!("running")) {
                        failures.push(format!("{name}: stored ticket {ticket}"));
                    }
                }
                if let Some(argv) = vector.get("hostArgv") {
                    let (seen, input) = host.first().cloned().unwrap_or_default();
                    if json!(seen) != *argv || input.as_deref() != vector["hostInput"].as_str() {
                        failures.push(format!("{name}: host ran {seen:?} with {input:?}"));
                    }
                }
            }
            (None, Err(refused)) => failures.push(format!("{name}: refused {refused:?}")),
        }
        if vector.get("code").is_some()
            && vector.get("hostArgv").is_none()
            && !host.is_empty()
            && fixture.get("hostRefuses").is_none()
        {
            failures.push(format!("{name}: a refused request ran the host {host:?}"));
        }
        if vector.get("code").is_some() && !fake.stops.borrow().is_empty() {
            failures.push(format!("{name}: a refused request started a stop"));
        }
        // A refused request starts no ticket (a used id's ticket is the fixture's own).
        let ticket = head_ticket::ticket_dir(&tickets, &role).map(|d| d.join(format!("{id}.json")));
        if vector.get("code").is_some()
            && vector["code"] != "ticket-used"
            && ticket.as_ref().is_ok_and(|t| t.exists())
        {
            failures.push(format!("{name}: a refused request wrote its ticket"));
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// Why no existing test proves it: a vector judges the answer and the ticket, not what was asked of the claim door.
#[test]
fn a_first_land_on_a_row_claims_its_new_discussion_before_the_ticket_and_a_refused_one_claims_nothing(
) {
    let contract = contract();
    let asked = |name: &str, claim_refuses: Option<&str>| {
        let vector = contract["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == name)
            .unwrap();
        let mut fixture = merged(&contract["fixture"], vector.get("fixture"));
        if let Some(code) = claim_refuses {
            fixture["claimRefuses"] = json!(code);
        }
        let tickets = fgos_process::test_support::temp_dir().join(format!(
            "fgos-head-relay-claim-{}-{}",
            std::process::id(),
            claim_refuses.unwrap_or("none")
        ));
        let _ = std::fs::remove_dir_all(&tickets);
        let fake = Fake {
            fixture,
            tickets: tickets.clone(),
            role: "head:shaper-proj-p-aaaaaaaaaa".into(),
            persona: "shaper".into(),
            id: "c1".into(),
            host: RefCell::default(),
            stops: RefCell::default(),
        };
        let writes = vec!["plans/discussions".to_owned()];
        let caller = Caller {
            persona: "shaper",
            role: &fake.role,
            writes: &writes,
            project_root: &tickets,
            id: "c1",
        };
        let answer = relay("land", &vector["args"], &caller, &fake);
        let claims: Vec<String> = fake
            .host
            .borrow()
            .iter()
            .map(|(argv, _)| argv[0].clone())
            .collect();
        let ticket = head_ticket::ticket_dir(&tickets, &fake.role)
            .unwrap()
            .join("c1.json")
            .exists();
        let _ = std::fs::remove_dir_all(&tickets);
        (answer.map(drop).map_err(|r| r.code), claims, ticket)
    };
    let first = "the first land of a head on a row publishes the one new directory that names it";
    assert_eq!(
        asked(first, None),
        (Ok(()), vec!["claim ds-cccccccccc-one".to_owned()], true)
    );
    assert_eq!(
        asked(first, Some("held-other-machine:m2")),
        (
            Err("held-other-machine:m2".to_owned()),
            vec!["claim ds-cccccccccc-one".to_owned()],
            false
        )
    );
}

// Why no existing test proves it: the first-land test claims the one directory a first land makes; this is every
// later publish of such a head, by branch and by listed paths.
#[test]
fn a_head_that_owns_by_claim_claims_each_discussion_it_publishes_and_never_every_discussion_at_once(
) {
    let contract = contract();
    let asked = |case: &str, scope: Value, args: Value| {
        let mut fixture = merged(&contract["fixture"], Some(&json!({ "scope": scope })));
        fixture["byClaim"] = json!(true);
        let tickets = fgos_process::test_support::temp_dir().join(format!(
            "fgos-head-relay-by-claim-{}-{case}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tickets);
        let fake = Fake {
            fixture,
            tickets: tickets.clone(),
            role: "head:shaper-proj-p-aaaaaaaaaa".into(),
            persona: "shaper".into(),
            id: "c1".into(),
            host: RefCell::default(),
            stops: RefCell::default(),
        };
        let writes = vec!["plans/discussions".to_owned()];
        let caller = Caller {
            persona: "shaper",
            role: &fake.role,
            writes: &writes,
            project_root: &tickets,
            id: "c1",
        };
        let answer = relay("land", &args, &caller, &fake);
        let claims: Vec<String> = fake
            .host
            .borrow()
            .iter()
            .map(|(argv, _)| argv[0].clone())
            .collect();
        let _ = std::fs::remove_dir_all(&tickets);
        (answer.map(drop).map_err(|r| r.code), claims)
    };
    let scope = json!({
        "byClaim": true,
        "dirs": ["ds-aaaaaaaaaa-own", "ds-bbbbbbbbbb-untouched"],
        "newUnder": ["plans/discussions"],
        "changed": ["plans/discussions/ds-aaaaaaaaaa-own/DISCUSSION.md"],
    });
    let branch = json!({ "branch": "discussion/ds-aaaaaaaaaa-own" });
    assert_eq!(
        asked("branch", scope, branch),
        (Ok(()), vec!["claim ds-aaaaaaaaaa-own".to_owned()])
    );
    let paths = |path: &str| json!({ "paths": [path], "message": "m" });
    let one = paths("plans/discussions/ds-aaaaaaaaaa-own/DISCUSSION.md");
    assert_eq!(
        asked("paths", json!({}), one),
        (Ok(()), vec!["claim ds-aaaaaaaaaa-own".to_owned()])
    );
    assert_eq!(
        asked("every", json!({}), paths("plans/discussions")),
        (Err("land-branch-not-own".to_owned()), Vec::new())
    );
}

#[test]
fn every_refusal_code_the_vectors_name_is_produced_by_at_least_one_vector_and_none_is_left_unnamed()
{
    let contract = contract();
    let codes: BTreeSet<&str> = contract["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["code"].as_str())
        .collect();
    for code in [
        "bad-args",
        "unknown-verb",
        "path-outside-grant",
        "land-branch-lead-only",
        "land-branch-not-own",
        "land-scope-over-ceiling",
        "land-row-discussion-missing",
        "land-row-discussion-several",
        "write-outside-footprint",
        "plan-not-found",
        "plan-not-own",
        "role-mismatch",
        "run-one-unit",
        "run-ceiling-exceeded",
        "writes-need-linked-worktree",
        "worktree-create-failed",
        "kind-not-allowed",
        "ticket-unknown",
        "ticket-used",
        "bad-role",
        "footprint-change-refused",
        "host-change-refused",
        "plan-contract-marker-removed",
        "lead-run-outside-case",
        "worktree-not-own",
        "frame-over-fast-lane",
    ] {
        assert!(codes.contains(code), "no vector produces {code}");
    }
}

#[test]
fn a_waiting_request_result_returns_when_its_ticket_settles() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-relay-wait-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (file, ticket) = head_ticket::create(
        &root,
        "head:lead-x",
        "w1",
        "land",
        &["land".into()],
        "/the/fgos",
        "2026-12-14T10:00:00.000Z",
    )
    .unwrap();
    let settler = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        let done = head_ticket::settle(
            &ticket,
            &json!({}),
            Some(0),
            "{\"landed\":true}",
            "",
            None,
            None,
            "2026-12-14T10:00:01.000Z",
        );
        head_ticket::write(&file, &done, false).unwrap();
    });
    let dir = head_ticket::ticket_dir(&root, "head:lead-x").unwrap();
    let started = std::time::Instant::now();
    let shown = head_ticket::read(
        &dir,
        Some("w1"),
        5.0,
        head_ticket::ROUTE_RESULT_WAIT_MAX_S,
        &|_| Value::Null,
        &|_| {},
    )
    .unwrap();
    settler.join().unwrap();
    assert_eq!(
        (shown["state"].as_str(), shown["result"]["landed"].as_bool()),
        (Some("done"), Some(true))
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(4));
    let listed = head_ticket::read(&dir, None, 0.0, 0.0, &|_| Value::Null, &|_| {}).unwrap();
    assert_eq!(listed["tickets"][0]["status"], "ticket w1 done 1s");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_runner_admits_only_a_running_ticket_of_a_head_folder_whose_argv_the_head_may_ask_for() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-ticket-admit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = std::fs::canonicalize(&root).unwrap();
    let allows = |role: &str, argv: &[String]| role == "head:lead-x" && argv[0] == "land";
    let land = vec!["land".to_string(), "--json".to_string()];
    let (file, _) = head_ticket::create(
        &root,
        "head:lead-x",
        "t1",
        "land",
        &land,
        "/the/fgos",
        "now",
    )
    .unwrap();
    assert!(head_ticket::admit(&file, &allows).is_ok());
    let (other, _) = head_ticket::create(
        &root,
        "head:lead-x",
        "t2",
        "run",
        &["run".to_string()],
        "/the/fgos",
        "now",
    )
    .unwrap();
    assert_eq!(
        head_ticket::admit(&other, &allows).unwrap_err().code,
        "ticket-argv-not-granted"
    );
    // A copy outside the head-tickets directory, or one that names another project, is never run.
    let stray = root.join("t1.json");
    std::fs::copy(&file, &stray).unwrap();
    assert_eq!(
        head_ticket::admit(&stray, &allows).unwrap_err().code,
        "ticket-outside-head-tickets"
    );
    let mut elsewhere = head_ticket::read_file(&file).unwrap();
    elsewhere["cwd"] = json!("/");
    head_ticket::write(&file, &elsewhere, false).unwrap();
    assert_eq!(
        head_ticket::admit(&file, &allows).unwrap_err().code,
        "ticket-outside-head-tickets"
    );
    let settled = head_ticket::settle(
        &head_ticket::read_file(&other).unwrap(),
        &json!({}),
        Some(0),
        "",
        "",
        None,
        None,
        "now",
    );
    head_ticket::write(&other, &settled, false).unwrap();
    assert_eq!(
        head_ticket::admit(&other, &|_, _| true).unwrap_err().code,
        "ticket-settled"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_head_with_nothing_outstanding_is_answered_finished_and_then_stopped() {
    for persona in ["planner", "shaper"] {
        let role = format!("head:{persona}-x");
        let fake = Fake {
            fixture: json!({ "finish": { "artifact": "plan:261216-0000-own", "state": "ready",
                "outstanding": [] } }),
            tickets: PathBuf::from("/nowhere"),
            role: role.clone(),
            persona: persona.into(),
            id: "f1".into(),
            host: RefCell::new(Vec::new()),
            stops: RefCell::new(Vec::new()),
        };
        let caller = Caller {
            persona,
            role: &role,
            writes: &[],
            project_root: Path::new("/w/proj"),
            id: "f1",
        };
        let answer = relay("session finish", &json!({}), &caller, &fake).unwrap();
        assert_eq!(
            answer,
            json!({ "finished": true, "stopping": true, "line": format!(
                "FINISHED {role}: plan:261216-0000-own is ready, nothing outstanding") })
        );
        assert_eq!(*fake.stops.borrow(), ["finished".to_string()]);
    }
}

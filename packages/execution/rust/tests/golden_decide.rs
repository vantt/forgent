//! Replays the vectors of `packages/execution/contracts/decide.v1.json`: the answer of `fgos dispatch decide`, the
//! config root it reads, the `--repo-root` guard, and the dispatch hook's payload, verdict and answer. The vectors
//! are read, never copied. A vector with `nativeExpect` states the native answer where it differs on purpose.

mod common;

use common::{VectorMachine, VectorProbe};
use fgos_execution::decide::{
    config_root_for, decide_over, guard_cwd_repo_root, run_door_hint, CheckoutFacts, CrateBinder,
    DecideAnswer, DecideFailure, DecideRequest, LoadedRunner, Workspace,
};
use fgos_execution::executor_model::ModelError;
use fgos_execution::hook::{
    dispatch_verdict, hook_answer, normalize_hook_payload, Format, HookCall, Verdict,
};
use fgos_execution::runner_check::check_runner_config;
use serde_json::{json, Value};

/// A main checkout `<main>`, one linked worktree `<worktree>` of it (with a `sub` directory) and `<outside>`.
struct Layout {
    worktree_config: bool,
    process_in: &'static str,
}

impl CheckoutFacts for Layout {
    fn repo_root(&self, dir: &str) -> Result<String, String> {
        match dir {
            "<main>" => Ok("<main>".into()),
            "<worktree>" | "<worktree>/sub" => Ok("<worktree>".into()),
            other => Err(format!("{other} is not inside a repository")),
        }
    }
    fn main_checkout_root(&self, dir: &str) -> Option<String> {
        self.repo_root(dir).ok().map(|_| "<main>".into())
    }
}

impl Workspace for Layout {
    fn process_main_checkout_root(&self) -> Option<String> {
        self.main_checkout_root(self.process_in)
    }
    fn project_config_present(&self, root: &str) -> bool {
        root == "<main>" || (root == "<worktree>" && self.worktree_config)
    }
    fn load_runner(&self, _: &str) -> Result<LoadedRunner, DecideFailure> {
        unreachable!("the layout vectors read no config")
    }
}

fn place(name: &str) -> &'static str {
    match name {
        "main" => "<main>",
        "worktree" => "<worktree>",
        "worktree-sub" => "<worktree>/sub",
        "outside" => "<outside>",
        other => panic!("unknown place {other}"),
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key) == Some(&json!(true))
}

fn refusal(error: &ModelError) -> Value {
    json!({ "error": error.to_json() })
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn decided_of(value: &Value) -> DecideAnswer {
    DecideAnswer {
        mechanism: leak(value["mechanism"].as_str().expect("a mechanism")),
        agent_type: text(value, "agentType"),
        mcp_tool: None,
        command: None,
        stale: false,
        providers: None,
        configured: flag(value, "configured"),
        reason_codes: value["reasonCodes"]
            .as_array()
            .map(|codes| {
                codes
                    .iter()
                    .filter_map(|c| c.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        blocked_reason: value
            .get("blockedReason")
            .map(|r| r.as_str().map(str::to_string)),
        executor_id: text(value, "executorId"),
        binding: None,
    }
}

fn failure_of(value: &Value) -> DecideFailure {
    let code = text(value, "code").unwrap_or_default();
    let message = text(value, "message").unwrap_or_default();
    match value["kind"].as_str() {
        Some("door") => DecideFailure::ConfigDoor { code, message },
        Some("runner") => DecideFailure::Refused(ModelError {
            name: "RunnerConfigError",
            code: value.get("code").and_then(Value::as_str).map(leak),
            message,
        }),
        _ => DecideFailure::Refused(ModelError {
            name: "Error",
            code: None,
            message,
        }),
    }
}

fn call_of(value: &Value) -> HookCall {
    HookCall {
        format: if value["format"] == "agy" {
            Format::Agy
        } else {
            Format::Standard
        },
        tool_name: value.get("toolName").cloned(),
        tool_input: value["toolInput"].as_object().cloned().unwrap_or_default(),
        transcript_path: text(value, "transcriptPath"),
        project_dir: text(value, "projectDir").unwrap_or_default(),
    }
}

fn verdict_json(verdict: &Verdict) -> Value {
    match verdict {
        Verdict::Allow => json!({ "blocked": false }),
        Verdict::Block(reason) => json!({ "blocked": true, "reason": reason }),
    }
}

/// The answer of one vector. Seat Binding binds through the crate's own bind over the machine the vector
/// describes, from the config alone, as `bindWorkSeat` does.
fn evaluate(vector: &Value) -> Value {
    let args = vector.get("args").cloned().unwrap_or(Value::Null);
    let runner = vector.get("runner").cloned().unwrap_or_else(|| json!({}));
    let machine = VectorMachine::of(vector, false);
    let binder = CrateBinder {
        machine: &machine,
        now: 0,
        account_state: None,
    };
    let answer = match vector["fact"].as_str().expect("a fact") {
        "decide" => {
            let request = DecideRequest {
                executor_id: text(&args, "executorId"),
                purpose: text(&args, "for"),
                work_id: text(&args, "workId"),
                work_hint: args.get("workHint").cloned(),
                assignment: text(&args, "assignment"),
                assignment_record: args.get("assignmentItem").cloned(),
                needs_soul: flag(&args, "needsSoul"),
                has_live_task_access: flag(&args, "hasLiveTaskAccess"),
            };
            match check_runner_config(&runner, "vector runner") {
                Err(refused) => refusal(&refused.error),
                Ok(_) => match decide_over(&runner, &request, &VectorProbe::of(vector), &binder) {
                    Ok(answer) => answer.to_json(),
                    Err(DecideFailure::Refused(error)) => refusal(&error),
                    Err(DecideFailure::SeatRefused { code, message }) => json!({
                        "error": { "name": "RunnerConfigError", "code": code, "message": message }
                    }),
                    Err(other) => panic!("a pure decide fails only by refusal: {other:?}"),
                },
            }
        }
        "configRoot" => {
            let layout = Layout {
                worktree_config: flag(&args, "worktreeConfig"),
                process_in: "<main>",
            };
            let cwd = match args["cwd"].as_str() {
                Some("none") | None => None,
                Some(name) => Some(place(name)),
            };
            json!(config_root_for(&layout, cwd, "<main>"))
        }
        "repoRootGuard" => {
            let layout = Layout {
                worktree_config: false,
                process_in: place(args["processIn"].as_str().expect("processIn")),
            };
            let named = |key: &str| args.get(key).and_then(Value::as_str).map(place);
            match guard_cwd_repo_root(&layout, named("cwd"), named("repoRoot"), str::to_string) {
                Ok(()) => json!({ "ok": true }),
                Err(error) => refusal(&error),
            }
        }
        "hookPayload" => normalize_hook_payload(
            args["raw"].as_str().unwrap_or_default(),
            args.get("format").and_then(Value::as_str),
            args.get("env")
                .and_then(|env| env.get("CLAUDE_PROJECT_DIR"))
                .and_then(Value::as_str),
            args["cwd"].as_str().unwrap_or_default(),
        )
        .map_or(Value::Null, |call| call.to_json()),
        "hookVerdict" => {
            let call = call_of(&args["call"]);
            let verdict = dispatch_verdict(
                &call,
                flag(&args, "projectDirExists"),
                |_| match args.get("failure") {
                    Some(failure) => Err(failure_of(failure)),
                    None => Ok(decided_of(&args["decided"])),
                },
                |executor, capability| run_door_hint(Some(&runner), executor, Some(capability)),
            );
            verdict_json(&verdict)
        }
        "hookAnswer" => {
            let verdict = match args["verdict"].get("reason").and_then(Value::as_str) {
                Some(reason) if flag(&args["verdict"], "blocked") => Verdict::Block(reason.into()),
                _ => Verdict::Allow,
            };
            let format = if args["format"] == "agy" {
                Format::Agy
            } else {
                Format::Standard
            };
            let answer = hook_answer(&verdict, format);
            json!({ "exitCode": answer.exit_code, "stdout": answer.stdout, "stderr": answer.stderr })
        }
        other => panic!("vector names the unknown fact {other:?}"),
    };
    answer
}

#[test]
fn every_decide_and_hook_vector_has_the_answer_the_contract_records() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../contracts/decide.v1.json");
    let contract: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the vector file is committed"))
            .expect("the vector file is JSON");
    assert_eq!(contract["version"], "decide.v1");
    let vectors = contract["vectors"].as_array().expect("vectors");
    let mut wrong = Vec::new();
    let mut replayed = 0;
    for vector in vectors {
        let name = vector["name"].as_str().unwrap_or_default();
        let answer = evaluate(vector);
        let expected = vector.get("nativeExpect").unwrap_or(&vector["expect"]);
        if answer == *expected {
            replayed += 1;
        } else {
            wrong.push(format!(
                "{name}\n   got      {answer}\n   expected {expected}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} problems:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert_eq!(replayed, vectors.len());
}

/// The Work seat `decide` binds refuses a bypass invocation for a worker seat with the reason and text Node's
/// `bindWorkSeat` gives (the planning recorder's `workSeat` vectors, recorded from Node). No decide vector pins an
/// executor to a bypass invocation, so this is the owning proof of the refusal; the engine's facade only wires it.
#[test]
fn a_work_seat_pinned_to_a_bypass_invocation_is_refused_as_node_bind_work_seat_refuses_it() {
    use fgos_execution::decide::{BindFailure, SeatBinder, WorkSeatAsk};
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contracts/planning/bind-facade.json"
    );
    let vectors: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the vector file is committed"))
            .expect("the vector file parses");
    let machine = VectorMachine::of(
        &json!({ "machine": { "pathCommands": vectors["pathCommands"] } }),
        false,
    );
    let binder = CrateBinder {
        machine: &machine,
        now: vectors["now"].as_u64().expect("a recording instant"),
        account_state: None,
    };
    let cases: Vec<&Value> = vectors["workSeat"]
        .as_array()
        .expect("work seat cases")
        .iter()
        .filter(|case| case["result"]["error"]["code"] == json!("bypass-invocation-not-allowed"))
        .collect();
    assert!(!cases.is_empty(), "the recorder states a bypass refusal");
    for case in cases {
        let args = &case["args"];
        let ask = WorkSeatAsk {
            unit: args["unit"].clone(),
            role: args["role"].as_str().unwrap_or("producer").into(),
            read_only: args["readOnly"] == json!(true),
            overrides: args["overrides"].as_array().cloned().unwrap_or_default(),
        };
        let want = &case["result"]["error"];
        match binder.bind_work_seat(&args["runnerConfig"], &ask) {
            Err(BindFailure::Refused { code, detail }) => {
                assert_eq!(json!(code), want["code"], "{}", case["name"]);
                assert_eq!(
                    json!(format!("{code}: {detail}")),
                    want["message"],
                    "{}",
                    case["name"]
                );
            }
            other => panic!(
                "{}: expected the bypass refusal, got {other:?}",
                case["name"]
            ),
        }
    }
}

/// A quota stop that quarantines every account of an executor's pool takes the executor out of what `decide`
/// answers, while the same runner without that lease state still binds it. The runner and machine are the
/// recorded bind vector in which one account of the pool is quarantined and the other is picked.
#[test]
fn decide_passes_over_an_executor_whose_every_account_is_quarantined_and_says_why() {
    use fgos_execution::decide::{SeatBinder, WorkSeatAsk};
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../contracts/bind.v1.json");
    let doc: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the vector file is committed"))
            .expect("the vector file parses");
    let vector = doc["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|v| {
            v["name"]
                == json!(
                    "bind: a quarantined account is passed over for the next account of the pool"
                )
        })
        .expect("the recorded quarantine vector");
    let machine = VectorMachine::of(vector, false);
    let now = vector["args"]["now"].as_u64().expect("a recorded instant");
    let ask = WorkSeatAsk {
        unit: vector["args"]["ask"]["unit"].clone(),
        role: "producer".into(),
        read_only: false,
        overrides: vec![],
    };
    let runner = &vector["runner"];
    let reset = now + 123 * 3_600_000;
    let both_out = json!({ "openai-codex": {
        "work": { "sticky": false, "quarantinedUntil": reset, "probeable": false, "probeFailed": false },
        "spare": { "sticky": false, "quarantinedUntil": reset, "probeable": false, "probeFailed": false },
        "team": { "sticky": false, "quarantinedUntil": reset, "probeable": false, "probeFailed": false },
    }});
    let mut both_out = both_out;
    both_out["openai-team"] = both_out["openai-codex"].clone();
    let blind = CrateBinder {
        machine: &machine,
        now,
        account_state: Some(&json!({})),
    };
    let bound = blind
        .bind_work_seat(runner, &ask)
        .expect("with no quarantine the executor binds");
    let out = CrateBinder {
        machine: &machine,
        now,
        account_state: Some(&both_out),
    };
    assert_eq!(
        bound.executor, "openai",
        "no quarantine: the ranked executor"
    );
    let passed_over = out
        .bind_work_seat(runner, &ask)
        .expect("another executor still binds");
    assert_ne!(passed_over.executor, "openai", "every account is out");
    let skipped = passed_over.binding["provenance"]["skipped"]
        .as_array()
        .expect("the binding lists what it passed over");
    let why = skipped
        .iter()
        .find(|s| s["executor"] == json!("openai"))
        .expect("the quarantined executor is named in explain");
    assert_eq!(why["reason"], json!("no-account-available"));
    assert!(
        why["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("quarantined"),
        "{why}"
    );
}

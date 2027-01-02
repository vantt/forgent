//! The run state a ledger folds to: the start event's own fields, each step with its units, the open gate
//! questions, the status and outcome. One fold step per event type, applied in ledger order; an event of another type
//! leaves the state alone. Two reads of entries written by older runners live here and nowhere else: a
//! `unit.complete` written before Execution handed up its own `infrastructure` fact is answered by Execution's
//! derivation, and Workflow's old step outcome `refused` reads as `admission-refused`.

use fgos_execution::js::truthy;
use serde_json::{json, Map, Value};

use super::{event_type, payload};

/// A JSON object key as JavaScript prints a value used as one (`obj[undefined]` is the key `"undefined"`).
pub(crate) fn key_of(value: Option<&Value>) -> String {
    match value {
        None => "undefined".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => fgos_execution::js::json(other),
    }
}

/// `target[key] = value` where `None` stands for `undefined`, which `JSON.stringify` leaves out.
pub(crate) fn assign(target: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    match value {
        Some(v) => {
            target.insert(key.to_string(), v);
        }
        None => {
            target.shift_remove(key);
        }
    }
}

/// `a ?? b`: the value unless absent or null.
pub(crate) fn or_null(value: Option<&Value>) -> Value {
    value
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or(Value::Null)
}

/// `a || fallback`.
fn or_else(value: Option<&Value>, fallback: Value) -> Value {
    if truthy(value) {
        value.cloned().unwrap_or(fallback)
    } else {
        fallback
    }
}

fn step_outcome(value: Option<&Value>) -> Option<Value> {
    match value {
        Some(Value::String(s)) if s == "refused" => Some(json!("admission-refused")),
        other => other.cloned(),
    }
}

/// Whether `resume` may run a completed unit again: Execution said it ended on infrastructure.
fn rerunnable(p: &Value) -> bool {
    match p.get("infrastructure").filter(|v| !v.is_null()) {
        Some(v) => v == &Value::Bool(true),
        None => fgos_execution::outcome::infrastructure(p),
    }
}

fn scheduled_unit(p: &Value) -> Value {
    let mut unit = Map::new();
    assign(&mut unit, "unitId", p.get("unitId").cloned());
    unit.insert("status".into(), json!("running"));
    if truthy(p.get("worktreePath")) {
        unit.insert("worktreePath".into(), p["worktreePath"].clone());
        unit.insert("branch".into(), or_null(p.get("branch")));
    }
    if truthy(p.get("baseRef")) {
        unit.insert("baseRef".into(), p["baseRef"].clone());
        unit.insert("baseSha".into(), or_null(p.get("baseSha")));
    }
    Value::Object(unit)
}

fn reopened_unit(unit: &Value) -> Value {
    let mut out = Map::new();
    assign(&mut out, "unitId", unit.get("unitId").cloned());
    out.insert("status".into(), json!("pending"));
    if truthy(unit.get("worktreePath")) {
        out.insert("worktreePath".into(), unit["worktreePath"].clone());
        assign(&mut out, "branch", unit.get("branch").cloned());
    }
    if truthy(unit.get("baseRef")) {
        out.insert("baseRef".into(), unit["baseRef"].clone());
        assign(&mut out, "baseSha", unit.get("baseSha").cloned());
    }
    assign(&mut out, "unitRunId", unit.get("unitRunId").cloned());
    Value::Object(out)
}

struct Fold {
    head: Map<String, Value>,
    status: Value,
    outcome: Value,
    worktrees: Value,
    steps: Map<String, Value>,
    questions: Vec<Value>,
}

impl Fold {
    fn step(&mut self, p: &Value) -> Option<&mut Map<String, Value>> {
        self.steps
            .get_mut(&key_of(p.get("stepId")))
            .and_then(Value::as_object_mut)
    }

    fn unit(&mut self, p: &Value) -> Option<&mut Map<String, Value>> {
        let unit_key = key_of(p.get("unitId"));
        self.step(p)?
            .get_mut("units")
            .and_then(Value::as_object_mut)?
            .get_mut(&unit_key)
            .and_then(Value::as_object_mut)
    }

    fn apply(&mut self, kind: &str, p: &Value) {
        match kind {
            "workflow.start" => self.start(p),
            "step.start" => self.step_start(p),
            "unit.scheduled" => {
                let unit = scheduled_unit(p);
                let unit_key = key_of(p.get("unitId"));
                if let Some(units) = self
                    .step(p)
                    .and_then(|s| s.get_mut("units"))
                    .and_then(Value::as_object_mut)
                {
                    units.insert(unit_key, unit);
                }
            }
            "unit.started" => {
                if let Some(unit) = self.unit(p) {
                    assign(unit, "unitRunId", p.get("unitRunId").cloned());
                }
            }
            "unit.waiting" => {
                if let Some(unit) = self.unit(p) {
                    assign(unit, "waiting", p.get("reason").cloned());
                }
            }
            "unit.complete" => {
                if let Some(unit) = self.unit(p) {
                    unit.shift_remove("waiting");
                    unit.insert("status".into(), json!("completed"));
                    unit.insert("unitRunId".into(), or_null(p.get("unitRunId")));
                    assign(unit, "outcome", p.get("outcome").cloned());
                    unit.insert("results".into(), or_else(p.get("results"), json!([])));
                    for key in ["outOfScope", "outOfScopeOnBranch"] {
                        if p.get(key)
                            .and_then(Value::as_array)
                            .is_some_and(|a| !a.is_empty())
                            || p.get(key)
                                .and_then(Value::as_str)
                                .is_some_and(|s| !s.is_empty())
                        {
                            unit.insert(key.into(), p[key].clone());
                        }
                    }
                    if rerunnable(p) {
                        unit.insert("rerunnable".into(), json!(true));
                    }
                }
            }
            "gate.park" => {
                if let Some(unit) = self.unit(p) {
                    unit.shift_remove("waiting");
                }
                let step_id = p.get("stepId").cloned();
                if let Some(step) = self.step(p) {
                    step.insert("status".into(), json!("parked"));
                    // A park for a worker's wrong-brief claim names its own answer mode.
                    assign(step, "parkMode", p.get("mode").cloned());
                    let asked = self
                        .questions
                        .iter()
                        .any(|q| q.get("stepId") == step_id.as_ref());
                    if !asked {
                        let mut question = Map::new();
                        assign(&mut question, "stepId", step_id);
                        assign(&mut question, "question", p.get("question").cloned());
                        assign(&mut question, "header", p.get("header").cloned());
                        self.questions.push(Value::Object(question));
                    }
                }
                self.status = json!("parked");
            }
            "gate.answer" => self.gate_answer(p),
            "step.complete" => {
                if let Some(step) = self.step(p) {
                    step.insert("status".into(), json!("completed"));
                    step.insert("outcome".into(), or_else(p.get("outcome"), json!("pass")));
                }
            }
            "step.fail" => {
                if let Some(step) = self.step(p) {
                    step.insert("status".into(), json!("failed"));
                    let outcome = step_outcome(p.get("outcome"));
                    step.insert("outcome".into(), or_else(outcome.as_ref(), json!("failed")));
                    step.insert("reason".into(), or_null(p.get("reason")));
                }
            }
            "workflow.worktrees" => {
                self.worktrees = json!({
                    "removed": or_else(p.get("removed"), json!([])),
                    "kept": or_else(p.get("kept"), json!([])),
                });
            }
            "workflow.fail" => {
                self.status = json!("failed");
                let outcome = step_outcome(p.get("outcome"));
                self.outcome = or_else(outcome.as_ref(), json!("failed"));
            }
            "workflow.complete" => {
                self.status = json!("completed");
                self.outcome = or_else(p.get("outcome"), json!("pass"));
            }
            _ => {}
        }
    }

    fn start(&mut self, p: &Value) {
        for (key, value) in [
            ("workflowId", p.get("workflowId").cloned()),
            ("workflowRunId", p.get("workflowRunId").cloned()),
            ("workflow", p.get("workflow").cloned()),
            ("request", Some(or_null(p.get("request")))),
            (
                "stanceOptions",
                Some(
                    p.get("stanceOptions")
                        .filter(|v| !v.is_null())
                        .cloned()
                        .unwrap_or(json!([])),
                ),
            ),
            (
                "contextRefs",
                Some(
                    p.get("contextRefs")
                        .filter(|v| !v.is_null())
                        .cloned()
                        .unwrap_or(json!([])),
                ),
            ),
            ("seats", Some(or_null(p.get("seats")))),
            ("effort", Some(or_null(p.get("effort")))),
            ("timeoutMs", Some(or_null(p.get("timeoutMs")))),
            ("account", Some(or_null(p.get("account")))),
        ] {
            assign(&mut self.head, key, value);
        }
        let steps = p
            .get("workflow")
            .and_then(|w| w.get("steps"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for s in steps {
            let mut step = Map::new();
            assign(&mut step, "id", s.get("id").cloned());
            step.insert("status".into(), json!("pending"));
            step.insert("dependsOn".into(), or_else(s.get("dependsOn"), json!([])));
            step.insert("kind".into(), or_else(s.get("kind"), json!("standard")));
            step.insert("gate".into(), or_else(s.get("gate"), Value::Null));
            step.insert("units".into(), json!({}));
            step.insert("answer".into(), Value::Null);
            self.steps.insert(key_of(s.get("id")), Value::Object(step));
        }
    }

    // A step started after it failed is a reopening (only `resume` writes one): the run and the step run again,
    // the units that failed on infrastructure wait to run again, and the worktrees settle again.
    fn step_start(&mut self, p: &Value) {
        let questions_open = !self.questions.is_empty();
        let mut reopened = false;
        let Some(step) = self.step(p) else { return };
        if step.get("status") == Some(&json!("failed")) {
            step.shift_remove("outcome");
            step.shift_remove("reason");
            if let Some(units) = step.get_mut("units").and_then(Value::as_object_mut) {
                for unit in units.values_mut() {
                    if truthy(unit.get("rerunnable")) {
                        *unit = reopened_unit(unit);
                    }
                }
            }
            reopened = true;
        }
        step.insert("status".into(), json!("running"));
        if reopened {
            if self.status == json!("failed") {
                self.status = json!(if questions_open { "parked" } else { "running" });
                self.outcome = Value::Null;
            }
            self.worktrees = Value::Null;
        }
    }

    fn gate_answer(&mut self, p: &Value) {
        let step_id = p.get("stepId").cloned();
        let mut leaves = false;
        let mut parks = false;
        if let Some(step) = self.step(p) {
            let wrong_brief = step.get("parkMode").is_some_and(|m| !m.is_null());
            let mode = step
                .get("parkMode")
                .filter(|m| !m.is_null())
                .or_else(|| step.get("gate").and_then(|g| g.get("mode")));
            let consent = !truthy(mode) || mode == Some(&json!("consent"));
            let approved = p.get("approved") == Some(&Value::Bool(true));
            assign(step, "answer", p.get("answer").cloned());
            if consent && !approved {
                // Clarification only: a consent gate stays parked and its question stays active.
                step.insert("status".into(), json!("parked"));
                assign(step, "lastClarification", p.get("answer").cloned());
                parks = true;
            } else {
                // An input gate, or a consent gate explicitly approved: it leaves the active questions.
                step.insert("status".into(), json!("answered"));
                // The answer to a wrong brief leaves the approval of the step's own gate as it is.
                if !wrong_brief {
                    step.insert("approved".into(), json!(approved));
                }
                leaves = true;
            }
        }
        if parks {
            self.status = json!("parked");
        }
        if leaves {
            if let Some(at) = self
                .questions
                .iter()
                .position(|q| q.get("stepId") == step_id.as_ref())
            {
                self.questions.remove(at);
            }
        }
        if self.questions.is_empty() && self.status == json!("parked") {
            self.status = json!("running");
        }
    }
}

/// The state a run's events fold to; no events is a run that has not started.
pub fn project_workflow_state(events: &[Value]) -> Value {
    if events.is_empty() {
        return json!({ "status": "not-started", "steps": {}, "questions": [] });
    }
    let mut head = Map::new();
    for key in ["workflowId", "workflowRunId", "workflow", "request"] {
        head.insert(key.into(), Value::Null);
    }
    head.insert("stanceOptions".into(), json!([]));
    head.insert("contextRefs".into(), json!([]));
    for key in ["seats", "effort", "timeoutMs", "account"] {
        head.insert(key.into(), Value::Null);
    }
    let mut fold = Fold {
        head,
        status: json!("running"),
        outcome: Value::Null,
        worktrees: Value::Null,
        steps: Map::new(),
        questions: Vec::new(),
    };
    for event in events {
        fold.apply(event_type(event), payload(event));
    }

    // The branch and worktree of every unit that writes, in step order.
    let mut write_branches = Vec::new();
    for step in fold.steps.values() {
        for unit in step["units"]
            .as_object()
            .into_iter()
            .flat_map(|u| u.values())
        {
            if !truthy(unit.get("branch")) {
                continue;
            }
            let mut row = Map::new();
            assign(&mut row, "stepId", step.get("id").cloned());
            assign(&mut row, "unitId", unit.get("unitId").cloned());
            row.insert("branch".into(), unit["branch"].clone());
            assign(&mut row, "worktreePath", unit.get("worktreePath").cloned());
            row.insert("baseRef".into(), or_null(unit.get("baseRef")));
            row.insert("baseSha".into(), or_null(unit.get("baseSha")));
            write_branches.push(Value::Object(row));
        }
    }

    let head = &fold.head;
    let mut out = Map::new();
    for key in [
        "workflowRunId",
        "workflowId",
        "workflow",
        "request",
        "stanceOptions",
        "contextRefs",
    ] {
        assign(&mut out, key, head.get(key).cloned());
    }
    for key in ["seats", "effort", "timeoutMs", "account"] {
        if truthy(head.get(key)) {
            out.insert(key.into(), head[key].clone());
        }
    }
    if !write_branches.is_empty() {
        out.insert("writeBranches".into(), Value::Array(write_branches));
    }
    out.insert("status".into(), fold.status);
    out.insert("outcome".into(), fold.outcome);
    out.insert("worktrees".into(), fold.worktrees);
    out.insert("steps".into(), Value::Object(fold.steps));
    out.insert("questions".into(), Value::Array(fold.questions));
    Value::Object(out)
}

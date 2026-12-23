//! Workflow's scheduling source: one record per open activity of every open case, read from the case projection,
//! never a second state machine. A case whose ledger is missing or invalid fails the whole read: a broken ledger
//! never becomes an empty case.

use std::path::Path;

use fgos_execution::case_paths::{is_case_id, runs_root};
use fgos_execution::js::{locale_compare, truthy};
use serde_json::{json, Map, Value};

use crate::definition::catalog::{route_for, NO_ROUTE};
use crate::definition::validate::root_stage_position;
use crate::definition::CatalogEntry;
use crate::ledger::state::key_of;
use crate::ledger::{event_type, fgos_dir, payload};
use crate::projection::{items, read_case_projection, CaseRead};

fn text(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::String(s)) if !s.is_empty())
}

fn is_question_id(id: &str) -> bool {
    id.strip_prefix("q-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

fn by_activity<'a>(list: &'a [Value], key: &str, id: &str) -> impl Iterator<Item = &'a Value> {
    let key = key.to_string();
    let id = id.to_string();
    list.iter()
        .filter(move |r| r.get(&key).and_then(Value::as_str) == Some(id.as_str()))
}

/// The records of one case: one per open activity (eligible, gated or reserved), with what it needs or why the keeper
/// holds it, what it waits on, or how it ended.
///
/// An open activity carries the first of these that fits: `hold: case-failed:<outcome>` when the case's run failed;
/// `hold: case-driver:proposer` when the case is a Playbook, whose steps only its proposer may start; `needs` when the
/// activity binds exactly one capability; else `hold: case-driver:conductor`. A gate with only prose leaves neither
/// `needs` nor `hold` (the keeper raises it for judgement), except that a failed case keeps its hold. An activity
/// with an `outcome` carries no `hold`.
pub fn records_of_case(read: &CaseRead) -> Vec<Value> {
    let (events, state, p) = (&read.events, &read.state, &read.projection);
    if !truthy(p.get("open")) || state.get("status") == Some(&json!("completed")) {
        return Vec::new();
    }
    let gates = items(p.get("openGates"));
    let reservations = items(p.get("reservations"));
    let live = items(p.get("liveReservations"));
    let open: Vec<String> = items(p.get("eligible"))
        .iter()
        .chain(
            gates
                .iter()
                .map(|g| g.get("stepId").unwrap_or(&Value::Null)),
        )
        .chain(
            reservations
                .iter()
                .map(|r| r.get("activity").unwrap_or(&Value::Null)),
        )
        .map(|v| key_of(Some(v)))
        .collect();
    let guide = p.get("guide").unwrap_or(&Value::Null);
    let failed = state.get("status") == Some(&json!("failed"));
    let case_hold = if failed {
        Some(format!("case-failed:{}", key_of(state.get("outcome"))))
    } else if p.get("kind") == Some(&json!("playbook")) {
        Some("case-driver:proposer".to_string())
    } else {
        None
    };
    let mut records = Vec::new();
    for a in items(guide.get("activities")) {
        let id = key_of(a.get("id"));
        if !open.contains(&id) {
            continue;
        }
        let mut record = Map::new();
        record.insert(
            "item".into(),
            p.get("caseId").cloned().unwrap_or(Value::Null),
        );
        record.insert("step".into(), a.get("id").cloned().unwrap_or(Value::Null));
        let capabilities: Vec<String> = match a
            .get("unit")
            .and_then(|u| u.get("capability"))
            .filter(|c| truthy(Some(c)))
        {
            Some(capability) => vec![key_of(Some(capability))],
            None => {
                let step = items(state.get("workflow").and_then(|w| w.get("steps")))
                    .iter()
                    .find(|s| s.get("id").and_then(Value::as_str) == Some(id.as_str()));
                items(step.and_then(|s| s.get("units")))
                    .iter()
                    .filter_map(|u| u.get("template").and_then(|t| t.get("capability")))
                    .filter(|c| text(Some(c)))
                    .map(|c| key_of(Some(c)))
                    .collect()
            }
        };
        let mut unique: Vec<String> = Vec::new();
        for c in capabilities {
            if !unique.contains(&c) {
                unique.push(c);
            }
        }
        if let Some(hold) = &case_hold {
            record.insert("hold".into(), json!(hold));
        } else if unique.len() == 1 {
            let mut needs = Map::new();
            needs.insert("kind".into(), json!("capability"));
            needs.insert("ref".into(), json!(unique[0]));
            if let Some(max) = p
                .get("frame")
                .and_then(|f| f.get("dispatches"))
                .filter(|d| fgos_execution::js::integer(d).is_some_and(|n| n >= 0.0))
            {
                needs.insert("maxRounds".into(), max.clone());
            }
            record.insert("needs".into(), Value::Object(needs));
        } else {
            record.insert("hold".into(), json!("case-driver:conductor"));
        }
        let gate = by_activity(gates, "stepId", &id).next();
        let held = by_activity(live, "activity", &id).next();
        if let Some(gate) = gate {
            // Older gates contain only prose. Never pretend that prose names an owner question.
            let parked = events
                .iter()
                .rev()
                .find(|e| {
                    event_type(e) == "gate.park"
                        && payload(e).get("stepId").and_then(Value::as_str) == Some(id.as_str())
                })
                .map(payload);
            let question = parked
                .and_then(|p| p.get("questionId"))
                .filter(|q| !q.is_null())
                .or_else(|| gate.get("question"));
            match question
                .and_then(Value::as_str)
                .filter(|q| is_question_id(q))
            {
                Some(q) => {
                    record.insert("waitingOn".into(), json!({ "kind": "person", "ref": q }));
                }
                // Only this legacy item needs judgement; never dispatch through its gate.
                None => {
                    record.shift_remove("needs");
                    if !failed {
                        record.shift_remove("hold");
                    }
                }
            }
        } else if let Some(held) = held {
            let reference = held
                .get("unitRunId")
                .filter(|v| !v.is_null())
                .or_else(|| held.get("reservationId"))
                .cloned()
                .unwrap_or(Value::Null);
            record.insert(
                "waitingOn".into(),
                json!({ "kind": "actor", "ref": reference }),
            );
        } else {
            let last = by_activity(reservations, "activity", &id)
                .filter(|r| truthy(r.get("settled")))
                .last();
            let current = items(a.get("produces")).iter().all(|m| {
                p.get("milestones")
                    .and_then(|ms| ms.get(key_of(Some(m))))
                    .and_then(|m| m.get("state"))
                    == Some(&json!("achieved"))
            });
            let outcome = last.and_then(|r| r.get("outcome")).and_then(Value::as_str);
            let step_status = state
                .get("steps")
                .and_then(|s| s.get(&id))
                .and_then(|s| s.get("status"))
                .and_then(Value::as_str);
            if current
                && (matches!(outcome, Some("pass" | "findings"))
                    || matches!(step_status, Some("completed" | "answered")))
            {
                record.insert("outcome".into(), json!("done"));
            } else if let Some(o @ ("cancelled" | "withdrawn" | "wontfix")) = outcome {
                record.insert("outcome".into(), json!(o));
            }
            if record.contains_key("outcome") {
                record.shift_remove("hold");
            }
        }
        records.push(Value::Object(record));
    }
    records
}

/// What the seam reads of one item to choose its next workflow, as plain facts: the crate knows no item record. `item`
/// is the record's subject (the key the keeper reads), `artifact` and `status` the latest artifact the item reached
/// and its status, `work_type` the item's work type (empty when none is known), `ceiling` the root stage it may not go
/// past.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemFacts {
    pub item: String,
    pub work_type: String,
    pub artifact: String,
    pub status: String,
    pub ceiling: Option<String>,
}

/// The step of a record that asks the supervisor to choose among the listed routes.
pub const NEXT_WORKFLOW: &str = "next-workflow";

/// Whether `workflow` enters a root stage past `ceiling`. A ceiling or a stage the vocabulary does not hold never
/// stops an item: an unknown word is not a ceiling.
fn past_ceiling(workflow: &Value, ceiling: Option<&str>) -> bool {
    let at = |stage: Option<&str>| stage.and_then(root_stage_position);
    match (at(workflow["input"]["stage"].as_str()), at(ceiling)) {
        (Some(stage), Some(ceiling)) => stage > ceiling,
        _ => false,
    }
}

/// Whether `artifact:status` ends a hop: some workflow of the catalog puts it out.
fn ends_a_hop(catalog: &[CatalogEntry], artifact: &str, status: &str) -> bool {
    catalog.iter().any(|entry| {
        items(entry.workflow.get("output"))
            .iter()
            .any(|o| o["artifact"] == artifact && o["status"] == status)
    })
}

/// What the seam chose for one item.
#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    /// The scheduling record the keeper reads.
    Record(Value),
    /// Every route the row lists enters a stage past the item's ceiling: nothing is entered, no error, no question;
    /// the item is shown as stopped at its ceiling.
    StoppedAtCeiling,
    /// Nothing to choose: the item is inside a hop, or its row routes to `none`.
    Nothing,
}

/// The next-workflow record of one item (DB3, DB5): the route table's row for its work type (else `*`) at its latest
/// artifact and status, never a guess.
///
/// - A route past the item's ceiling is never entered: no record (the item shows "stopped at ceiling").
/// - One `should` and no `mayInstead`, to a workflow run by a role: `{ item, step: <workflow>, needs: { kind: role,
///   ref: <role>, maxRounds? } }`, `maxRounds` copied from the runner (harvest row 14).
/// - One `should` to a workflow run as a case whose runner states `maxRounds`: `{ item, step: <workflow>, needs: {
///   kind: capability, ref: <runner ref>, maxRounds } }`: `workflow start <step> --item <item>` opens the case. A case
///   runner with no `maxRounds` has no such door: `{ item, step, hold: case-runner:<workflow> }`.
/// - Several routes, `mayInstead`, or no row where a hop ended: `{ item, step }` with no `needs`, which the keeper
///   raises for judgement among the listed routes.
/// - `none`, or no row while the item is inside a hop: no record. New items an output puts out (`discoveredFrom`)
///   are never chained into (DB7): they are items of their own.
pub fn records_of_item(facts: &ItemFacts, routes: &Value, catalog: &[CatalogEntry]) -> Next {
    let judgement = |step: &str| Next::Record(json!({ "item": facts.item, "step": step }));
    let Some(row) = route_for(routes, &facts.work_type, &facts.artifact, &facts.status) else {
        return if ends_a_hop(catalog, &facts.artifact, &facts.status) {
            judgement(NEXT_WORKFLOW)
        } else {
            Next::Nothing
        };
    };
    let workflow = |id: &str| catalog.iter().find(|e| e.id == id).map(|e| &e.workflow);
    let ceiling = facts.ceiling.as_deref();
    let listed: Vec<&str> = items(row.get("should"))
        .iter()
        .chain(items(row.get("mayInstead")))
        .filter_map(Value::as_str)
        .filter(|route| *route != NO_ROUTE)
        .collect();
    let open: Vec<&str> = listed
        .iter()
        .copied()
        .filter(|route| workflow(route).is_some_and(|w| !past_ceiling(w, ceiling)))
        .collect();
    if open.is_empty() {
        return if listed.is_empty() {
            Next::Nothing
        } else {
            Next::StoppedAtCeiling
        };
    }
    // A workflow this binary cannot use has no stage or runner to judge: its item is held by name, never read as
    // stopped at its ceiling.
    let unreadable = |route: &&str| {
        catalog
            .iter()
            .any(|e| e.id == **route && e.refusal.is_some())
    };
    if open.iter().all(unreadable) {
        let id = open[0];
        return Next::Record(json!({
            "item": facts.item, "step": id, "hold": format!("workflow-unreadable:{id}")
        }));
    }
    let should = items(row.get("should"));
    if should.len() != 1 || !items(row.get("mayInstead")).is_empty() || open.len() != 1 {
        return judgement(NEXT_WORKFLOW);
    }
    let id = open[0];
    let Some(workflow) = workflow(id) else {
        return judgement(NEXT_WORKFLOW);
    };
    let runner = &workflow["runner"];
    let kind = match (runner["kind"].as_str(), runner.get("maxRounds")) {
        (Some("role"), _) => "role",
        // A case runner that states a round cap is one the keeper may start for the item.
        (Some("case"), Some(_)) => "capability",
        (Some("case"), None) => {
            // Nothing starts it: the record says why, so the keeper holds it.
            return Next::Record(json!({
                "item": facts.item, "step": id, "hold": format!("case-runner:{id}")
            }));
        }
        _ => return judgement(id),
    };
    let mut needs = Map::new();
    needs.insert("kind".into(), json!(kind));
    needs.insert("ref".into(), runner["ref"].clone());
    if let Some(rounds) = runner.get("maxRounds") {
        needs.insert("maxRounds".into(), rounds.clone());
    }
    Next::Record(json!({ "item": facts.item, "step": id, "needs": needs }))
}

/// Why the records of a project cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordsError(pub String);

impl std::fmt::Display for RecordsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RecordsError {}

/// What the seam chooses from: the items' facts, one domain's route table and the workflow catalog it routes into.
pub struct Seam<'a> {
    pub items: &'a [ItemFacts],
    pub routes: &'a Value,
    pub catalog: &'a [CatalogEntry],
}

/// Every case of the project under `main_root`, then the next-workflow record of every item `seam` names:
/// `{ records, closedItems }`, and with a seam `stoppedAtCeiling`, the items it held at their ceiling. No case directory
/// is no case records.
pub fn workflow_records(main_root: &Path, seam: Option<&Seam>) -> Result<Value, RecordsError> {
    let mut answer = case_records(main_root)?;
    if let Some(seam) = seam {
        let mut stopped = Vec::new();
        let records = answer["records"].as_array_mut().expect("records is a list");
        for item in seam.items {
            match records_of_item(item, seam.routes, seam.catalog) {
                Next::Record(record) => records.push(record),
                Next::StoppedAtCeiling => stopped.push(Value::String(item.item.clone())),
                Next::Nothing => {}
            }
        }
        answer["stoppedAtCeiling"] = Value::Array(stopped);
    }
    Ok(answer)
}

fn case_records(main_root: &Path) -> Result<Value, RecordsError> {
    let root = runs_root(&fgos_dir(main_root));
    let entries = match std::fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({ "records": [], "closedItems": [] }))
        }
        Err(e) => return Err(RecordsError(e.to_string())),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| RecordsError(e.to_string()))?;
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort_by(|a, b| locale_compare(a, b));
    let mut records = Vec::new();
    let mut closed = Vec::new();
    for name in names.into_iter().filter(|n| is_case_id(n)) {
        let read =
            read_case_projection(main_root, &name, true).map_err(|e| RecordsError(e.message))?;
        if read.events.is_empty() {
            return Err(RecordsError(format!("case-ledger-missing: {name}")));
        }
        let p = &read.projection;
        if p.get("caseId").and_then(Value::as_str) != Some(name.as_str()) || !truthy(p.get("guide"))
        {
            return Err(RecordsError(format!("case-ledger-invalid: {name}")));
        }
        if !truthy(p.get("open")) || read.state.get("status") == Some(&json!("completed")) {
            closed.push(Value::String(name));
        } else {
            records.extend(records_of_case(&read));
        }
    }
    Ok(json!({ "records": records, "closedItems": closed }))
}

/// The open gates of the running and parked cases, as what waits for the owner: `{ ref, question, answerDoor }`
/// each. A case whose ledger cannot be read is listed as one gate with no step, never dropped.
pub fn open_gate_questions(main_root: &Path) -> Vec<Value> {
    let root = runs_root(&fgos_dir(main_root));
    let mut ids: Vec<String> = std::fs::read_dir(&root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| is_case_id(n))
        .collect();
    ids.sort();
    let mut gates = Vec::new();
    for id in ids {
        let read = match read_case_projection(main_root, &id, true) {
            Ok(read) => read,
            Err(e) => {
                gates.push(json!({
                    "ref": format!("workflow:{id}"),
                    "question": format!("unreadable workflow case: {}", e.message),
                    "answerDoor": format!("fgos workflow status {id}"),
                }));
                continue;
            }
        };
        let status = read.state.get("status").and_then(Value::as_str);
        if !matches!(status, Some("running" | "parked")) {
            continue;
        }
        for gate in items(read.projection.get("openGates")) {
            let step = key_of(gate.get("stepId"));
            let question = match gate.get("question") {
                None | Some(Value::Null) => String::new(),
                Some(q) => key_of(Some(q)),
            };
            gates.push(json!({
                "ref": format!("workflow:{id}#{step}"),
                "question": question,
                "answerDoor": format!("fgos workflow answer {id} --step {step} --answer \"<answer>\""),
            }));
        }
    }
    gates
}

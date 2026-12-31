//! Workflow's scheduling source: one record per open activity of every open case, read from the case projection,
//! never a second state machine. A case whose ledger is missing or invalid fails the whole read: a broken ledger
//! never becomes an empty case.

use std::path::Path;

use fgos_execution::case_paths::{is_case_id, runs_root};
use fgos_execution::js::{locale_compare, truthy};
use serde_json::{json, Map, Value};

use crate::definition::catalog::{intent_for, route_for, NO_ROUTE};
use crate::definition::validate::root_stage_position;
use crate::definition::CatalogEntry;
use crate::ledger::state::key_of;
use crate::ledger::{event_type, fgos_dir, payload};
use crate::projection::{items, read_case_projection, CaseRead};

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

/// The records of one case: one per open activity (eligible, gated or reserved), with why the keeper holds it, what it waits on, or how it ended.
///
/// A case has one driver, so no open activity carries `needs`: the keeper never starts a step of a case. It carries the
/// first of these that fits: `hold: case-failed:<outcome>` when the case's run failed; `hold: case-driver:proposer`
/// when the case is a Playbook, whose steps only its proposer starts; else `hold: case-driver:conductor`, whose steps
/// only the session leading it starts. A gate with only prose leaves no `hold` (the keeper raises it for judgement),
/// except on a failed case. An activity with an `outcome` carries no `hold`.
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
        let hold = case_hold.as_deref().unwrap_or("case-driver:conductor");
        record.insert("hold".into(), json!(hold));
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

/// What an item is wanted for, as a word of the route table's `onIntent`, and whether the owner said it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Intent {
    pub word: String,
    pub by_owner: bool,
}

/// What the seam reads of one item to choose its next workflow, as plain facts: the crate knows no item record. `item`
/// is the record's subject (the key the keeper reads), `artifact` and `status` the latest artifact the item reached
/// and its status, `work_type` the item's work type (empty when none is known), `ceiling` the root stage it may not go
/// past, `intent` what it is wanted for, `missing_input` why it cannot enter the intent's workflow.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemFacts {
    pub item: String,
    pub work_type: String,
    pub artifact: String,
    pub status: String,
    pub ceiling: Option<String>,
    pub intent: Option<Intent>,
    pub missing_input: Option<String>,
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

/// The record workflow `id` makes for the item: by its runner, or the hold that says why nothing starts it.
fn enter(item: &str, id: &str, catalog: &[CatalogEntry]) -> Next {
    let judgement = || Next::Record(json!({ "item": item, "step": id }));
    let Some(entry) = catalog.iter().find(|e| e.id == id) else {
        return judgement();
    };
    // A workflow this binary cannot use has no runner to judge: its item is held by name.
    if entry.refusal.is_some() {
        return Next::Record(json!({
            "item": item, "step": id, "hold": format!("workflow-unreadable:{id}")
        }));
    }
    let runner = &entry.workflow["runner"];
    let kind = match (runner["kind"].as_str(), runner.get("maxRounds")) {
        (Some("role"), _) => "role",
        // A case runner that states a round cap is one the keeper may start for the item.
        (Some("case"), Some(_)) => "capability",
        (Some("case"), None) => {
            // Nothing starts it: the record says why, so the keeper holds it.
            return Next::Record(json!({
                "item": item, "step": id, "hold": format!("case-runner:{id}")
            }));
        }
        _ => return judgement(),
    };
    let mut needs = Map::new();
    needs.insert("kind".into(), json!(kind));
    needs.insert("ref".into(), runner["ref"].clone());
    if let Some(rounds) = runner.get("maxRounds") {
        needs.insert("maxRounds".into(), rounds.clone());
    }
    Next::Record(json!({ "item": item, "step": id, "needs": needs }))
}

/// What the seam chose and why. The reason stands beside the record, never in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub next: Next,
    pub reason: Option<String>,
}

/// The workflow the head of `persona` runs for the item, for a head someone starts directly. Where the owner's intent
/// applies to the item's state it is the one that intent names, else the one route of the state's row that `persona`
/// runs. `None` when that head runs none of them, when an input is missing or the intent's workflow is past the
/// ceiling: the start then goes on and names no workflow.
pub fn workflow_run_by<'a>(
    facts: &ItemFacts,
    routes: &'a Value,
    catalog: &'a [CatalogEntry],
    persona: &str,
) -> Option<&'a str> {
    let run_by = |id: &&str| {
        catalog.iter().any(|entry| {
            let runner = &entry.workflow["runner"];
            entry.id == **id && runner["kind"] == "role" && runner["ref"] == persona
        })
    };
    let owner = facts.intent.as_ref().filter(|intent| intent.by_owner);
    let words = intent_for(routes, &facts.work_type, &facts.artifact, &facts.status);
    if let Some((intent, words)) = owner.zip(words) {
        let id = words.get(&intent.word)?.as_str()?;
        let past = catalog
            .iter()
            .any(|e| e.id == id && past_ceiling(&e.workflow, facts.ceiling.as_deref()));
        return Some(id).filter(|id| !past && facts.missing_input.is_none() && run_by(id));
    }
    let row = route_for(routes, &facts.work_type, &facts.artifact, &facts.status)?;
    let mut mine = items(row.get("should"))
        .iter()
        .chain(items(row.get("mayInstead")))
        .filter_map(Value::as_str)
        .filter(run_by);
    mine.next().filter(|_| mine.next().is_none())
}

/// The next-workflow record of one item (DB3, DB5): [`choice_of_item`] without its reason.
pub fn records_of_item(facts: &ItemFacts, routes: &Value, catalog: &[CatalogEntry]) -> Next {
    choice_of_item(facts, routes, catalog).next
}

/// The one chooser of an item's next workflow, never a guess. In this order: the fences, the owner's intent, the route
/// table's row for its work type (else `*`) at its latest artifact and status.
///
/// - The owner's intent applies where the table has an `onIntent` row for that state: its word names the workflow. A
///   workflow past the ceiling is not entered; with `missing_input` the item is left to judgement with that reason; a
///   row that lacks the word is left to judgement. An intent the owner did not say is ignored.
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
pub fn choice_of_item(facts: &ItemFacts, routes: &Value, catalog: &[CatalogEntry]) -> Choice {
    let judgement = || Next::Record(json!({ "item": facts.item, "step": NEXT_WORKFLOW }));
    let owner = facts.intent.as_ref().filter(|intent| intent.by_owner);
    let words = intent_for(routes, &facts.work_type, &facts.artifact, &facts.status);
    if let Some((intent, words)) = owner.zip(words) {
        let because = |next, reason: String| Choice {
            next,
            reason: Some(reason),
        };
        let word = &intent.word;
        let Some(id) = words.get(word).and_then(Value::as_str) else {
            return because(
                judgement(),
                format!("no route here for the owner's intent \"{word}\""),
            );
        };
        let past = catalog
            .iter()
            .any(|e| e.id == id && past_ceiling(&e.workflow, facts.ceiling.as_deref()));
        if past {
            return because(
                Next::StoppedAtCeiling,
                format!("the owner's intent \"{word}\" enters {id}, past the ceiling"),
            );
        }
        if let Some(missing) = &facts.missing_input {
            return because(judgement(), missing.clone());
        }
        return because(
            enter(&facts.item, id, catalog),
            format!("the owner's intent \"{word}\""),
        );
    }
    let row = route_for(routes, &facts.work_type, &facts.artifact, &facts.status);
    Choice {
        next: next_of_row(facts, row, catalog),
        reason: row
            .and_then(|row| row["reason"].as_str())
            .map(str::to_string),
    }
}

/// What the route table's row, or its absence, chooses.
fn next_of_row(facts: &ItemFacts, row: Option<&Value>, catalog: &[CatalogEntry]) -> Next {
    let judgement = |step: &str| Next::Record(json!({ "item": facts.item, "step": step }));
    let Some(row) = row else {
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
    enter(&facts.item, open[0], catalog)
}

/// When a phase needs a person: the `person` key of its workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Person {
    /// Worked on together with a person.
    During,
    /// Its result waits for a person.
    After,
}

impl Person {
    fn of(workflow: &Value) -> Option<Person> {
        match workflow["person"].as_str() {
            Some("during") => Some(Person::During),
            Some("after") => Some(Person::After),
            _ => None,
        }
    }
}

/// The phase (one workflow) an item stands in front of, and what follows it.
#[derive(Debug, Clone, PartialEq)]
pub struct PhaseRead {
    /// The workflow [`records_of_item`] names for the item; `None` where it names none (nothing to choose, stopped at
    /// the ceiling, or left to judgement).
    pub phase: Option<String>,
    /// The phase's `runner`, as declared.
    pub runner: Option<Value>,
    /// The phase's `person`; `None` uses only the machine.
    pub person: Option<Person>,
    /// The phases still ahead, this one included, on the longest road the `should` routes lead down without entering
    /// one twice; `0` without a phase. The fewer, the nearer the item is to its end.
    pub hops: usize,
    /// The phases that may come after this one (`should` and `mayInstead` of each output's row). Where the record is
    /// left to judgement, the phases the item may be sent into.
    pub next: Vec<String>,
    /// Whether this phase's result may go to a person: it is `after`, or an output routes to a phase that is `during`.
    pub to_person: bool,
}

/// What one item's phases are read from.
struct Roads<'a> {
    work_type: &'a str,
    ceiling: Option<&'a str>,
    routes: &'a Value,
    catalog: &'a [CatalogEntry],
}

impl<'a> Roads<'a> {
    fn workflow(&self, id: &str) -> Option<&'a Value> {
        self.catalog
            .iter()
            .find(|e| e.id == id)
            .map(|e| &e.workflow)
    }

    /// The phases one route row may enter under `keys`, short of the ceiling.
    fn entered(&self, row: &'a Value, keys: &[&str]) -> Vec<&'a str> {
        keys.iter()
            .flat_map(|key| items(row.get(*key)))
            .filter_map(Value::as_str)
            .filter(|id| {
                self.workflow(id)
                    .is_some_and(|w| !past_ceiling(w, self.ceiling))
            })
            .collect()
    }

    /// The phases the outputs of `phase` route to, each once, in the order the rows list them.
    fn after(&self, phase: &str, keys: &[&str]) -> Vec<&'a str> {
        let mut found = Vec::new();
        let outputs = self.workflow(phase).map(|w| items(w.get("output")));
        for output in outputs.unwrap_or_default() {
            let (Some(artifact), Some(status)) =
                (output["artifact"].as_str(), output["status"].as_str())
            else {
                continue;
            };
            if let Some(row) = route_for(self.routes, self.work_type, artifact, status) {
                for id in self.entered(row, keys) {
                    if !found.contains(&id) {
                        found.push(id);
                    }
                }
            }
        }
        found
    }

    fn hops(&self, phase: &'a str, road: &mut Vec<&'a str>) -> usize {
        road.push(phase);
        let mut longest = 0;
        for next in self.after(phase, &["should"]) {
            if !road.contains(&next) {
                longest = longest.max(self.hops(next, road));
            }
        }
        road.pop();
        longest + 1
    }
}

/// The phase one item stands in front of, read over [`records_of_item`]: the same facts, rows and ceiling, and no
/// choice the seam leaves open is made here.
pub fn phase_of(facts: &ItemFacts, routes: &Value, catalog: &[CatalogEntry]) -> PhaseRead {
    let roads = Roads {
        work_type: &facts.work_type,
        ceiling: facts.ceiling.as_deref(),
        routes,
        catalog,
    };
    let mut read = PhaseRead {
        phase: None,
        runner: None,
        person: None,
        hops: 0,
        next: Vec::new(),
        to_person: false,
    };
    let Next::Record(record) = records_of_item(facts, routes, catalog) else {
        return read;
    };
    let named = record["step"].as_str().unwrap_or_default();
    let Some(entry) = catalog.iter().find(|e| e.id == named) else {
        if let Some(row) = route_for(routes, &facts.work_type, &facts.artifact, &facts.status) {
            read.next = roads
                .entered(row, &["should", "mayInstead"])
                .into_iter()
                .map(str::to_string)
                .collect();
        }
        return read;
    };
    let after = roads.after(&entry.id, &["should", "mayInstead"]);
    read.person = Person::of(&entry.workflow);
    read.to_person = read.person == Some(Person::After)
        || after
            .iter()
            .filter_map(|id| roads.workflow(id))
            .any(|w| Person::of(w) == Some(Person::During));
    read.hops = roads.hops(&entry.id, &mut Vec::new());
    read.next = after.into_iter().map(str::to_string).collect();
    read.runner = entry.workflow.get("runner").cloned();
    read.phase = Some(entry.id.clone());
    read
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
            let choice = choice_of_item(item, seam.routes, seam.catalog);
            match choice.next {
                Next::Record(mut record) => {
                    if let Some(reason) = choice.reason {
                        record["reason"] = Value::String(reason);
                    }
                    records.push(record);
                }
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

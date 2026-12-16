//! What a Unit of a playbook case is handed and what is read of its step afterwards: the hand-off of earlier steps'
//! reports and the owner's gate answers, the question a human gate asks now, the pattern and overrides a Unit
//! implies, the write chain between writing Units, and the report revisions a fresh approval stands behind. Pure
//! reads of the case state and of the reports on disk; the proposer (`proposer.rs`) calls them.

// A unit run's refusal is the `run-unit` error document the engine answers, carried as it stands.
#![allow(clippy::result_large_err)]

use std::path::Path;
use std::time::UNIX_EPOCH;

use fgos_execution::handoff::Accept;
use fgos_execution::handoff::{anonymous_input_name, OWN_PREVIOUS_NAME, SEAT_PLACEHOLDER};
use fgos_execution::handoff_reports::{report_digest_of_seat, resolve_ref};
use fgos_execution::js::{self, truthy};
use fgos_execution::run_request::fold_run_setting;
use fgos_execution::seat_resolver::seat_key_of;
use serde_json::{json, Map, Value};

use crate::definition::seats::LoopOf;
use crate::digests::step_subject_digest;
use crate::ledger::state::key_of;
use crate::ledger::{event_type, payload};
use crate::projection::items;

/// How much of an owner's gate answer the objective quotes on its one line; the rest travels as the answer file.
const GATE_ANSWER_NOTE_CHARS: usize = 200;

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn step_of<'a>(workflow: &'a Value, id: &str) -> Option<&'a Value> {
    items(workflow.get("steps"))
        .iter()
        .find(|s| str_of(s, "id") == Some(id))
}

fn depends_on(step: Option<&Value>) -> Vec<String> {
    items(step.and_then(|s| s.get("dependsOn")))
        .iter()
        .map(|d| key_of(Some(d)))
        .collect()
}

/// Every step `step_id` builds on, directly or not, in the order a depth-first walk meets them.
fn ancestors(workflow: &Value, step_id: &str) -> Vec<String> {
    fn walk(workflow: &Value, cur: &str, seen: &mut Vec<String>) {
        for dep in depends_on(step_of(workflow, cur)) {
            if !seen.contains(&dep) {
                seen.push(dep.clone());
                walk(workflow, &dep, seen);
            }
        }
    }
    let mut seen = Vec::new();
    walk(workflow, step_id, &mut seen);
    seen
}

/// What a Unit is handed beyond its template objective.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handoff {
    pub objective: String,
    pub inputs: Vec<String>,
}

/// What a unit needs beyond its template objective: the owner's request the run was started with, and what the
/// steps it builds on (directly or not) produced. The objective carries only an index of the earlier units, one
/// summary line each; the reports travel as `inputs` (`unit-run:<id>/<seat>`), so nothing is truncated. A template
/// that declares `inputs` names the steps it receives, in order; `anonymizeInputs` names each seat `seat-A`, ... and
/// nothing else. The owner's answers at the gated step and the steps it builds on travel as `gate-answer:` refs with
/// one line each in the objective.
pub fn build_unit_handoff(
    template: &Value,
    state: &Value,
    step: &Value,
    workflow: &Value,
) -> Handoff {
    let mut parts: Vec<String> = vec![js::text(template.get("objective"))];
    if truthy(state.get("request")) {
        parts.push(format!(
            "Owner request:\n{}",
            js::text(state.get("request"))
        ));
    }
    let step_id = str_of(step, "id").unwrap_or_default();
    let wanted = ancestors(workflow, step_id);

    struct Pick<'a> {
        prior: Option<&'a Value>,
        same_seat: bool,
        label: Option<String>,
    }
    let picks: Vec<Pick> = match template.get("inputs").filter(|v| truthy(Some(v))) {
        Some(declared) => items(Some(declared))
            .iter()
            .map(|entry| Pick {
                prior: str_of(entry, "step").and_then(|id| step_of(workflow, id)),
                same_seat: entry.get("sameSeat") == Some(&Value::Bool(true)),
                label: str_of(entry, "label").map(str::to_string),
            })
            .collect(),
        None => items(workflow.get("steps"))
            .iter()
            .filter(|s| wanted.iter().any(|w| Some(w.as_str()) == str_of(s, "id")))
            .map(|prior| Pick {
                prior: Some(prior),
                same_seat: false,
                label: None,
            })
            .collect(),
    };

    let anonymize = template.get("anonymizeInputs") == Some(&Value::Bool(true));
    let mut index: Vec<String> = Vec::new();
    let mut inputs: Vec<String> = items(template.get("contextRefs"))
        .iter()
        .map(|r| key_of(Some(r)))
        .collect();
    if depends_on(Some(step)).is_empty() {
        inputs.extend(
            items(state.get("contextRefs"))
                .iter()
                .map(|r| key_of(Some(r))),
        );
    }
    let mut anonymized = 0usize;
    let label_suffix =
        |label: &Option<String>| label.as_ref().map_or(String::new(), |l| format!(" ({l})"));
    for pick in &picks {
        let Some(prior) = pick.prior else { continue };
        let prior_id = str_of(prior, "id").unwrap_or_default();
        let units = state
            .get("steps")
            .and_then(|s| s.get(prior_id))
            .and_then(|s| s.get("units"))
            .and_then(Value::as_object);
        for (unit_id, unit_state) in units.into_iter().flatten() {
            if !truthy(unit_state.get("unitRunId")) {
                continue;
            }
            let unit_run_id = key_of(unit_state.get("unitRunId"));
            let results: Vec<&Value> = items(unit_state.get("results"))
                .iter()
                .filter(|r| truthy(r.get("runResult")))
                .collect();
            if pick.same_seat {
                inputs.push(format!("unit-run:{unit_run_id}/{SEAT_PLACEHOLDER}"));
                index.push(format!(
                    "### {}\nIt is the file named \"{OWN_PREVIOUS_NAME}\" under Context refs: what you yourself produced in an earlier step.",
                    pick.label.as_deref().unwrap_or("Your own earlier result")
                ));
                continue;
            }
            let seats: Vec<String> = results.iter().map(|r| key_of(seat_key_of(r))).collect();
            let mut distinct: Vec<&String> = Vec::new();
            for seat in &seats {
                if !distinct.contains(&seat) {
                    distinct.push(seat);
                }
            }
            let summary_of = |result: Option<&&Value>| {
                result
                    .and_then(|r| r.get("runResult"))
                    .and_then(|r| r.get("agentClaim"))
                    .and_then(|c| c.get("summary"))
                    .filter(|s| truthy(Some(s)))
                    .map(|s| format!("\nSummary: {}", js::text(Some(s))))
                    .unwrap_or_default()
            };
            if anonymize {
                for seat in distinct {
                    let last = results
                        .iter()
                        .zip(&seats)
                        .filter(|(_, s)| *s == seat)
                        .map(|(r, _)| r)
                        .next_back();
                    index.push(format!(
                        "### {}{}{}",
                        anonymous_input_name(anonymized),
                        label_suffix(&pick.label),
                        summary_of(last)
                    ));
                    anonymized += 1;
                    inputs.push(format!("unit-run:{unit_run_id}/{seat}"));
                }
                continue;
            }
            index.push(format!(
                "### {prior_id} / {unit_id} (unit run {unit_run_id}){}{}",
                label_suffix(&pick.label),
                summary_of(results.last())
            ));
            for seat in distinct {
                inputs.push(format!("unit-run:{unit_run_id}/{seat}"));
            }
        }
    }
    if !index.is_empty() {
        parts.push(format!(
            "Output of earlier steps{} (the full report of every seat is listed under Context refs; read them before answering):\n\n{}",
            if anonymize { ", anonymized" } else { "" },
            index.join("\n\n")
        ));
    }

    let mut notes: Vec<String> = Vec::new();
    for gated in items(workflow.get("steps")) {
        let gated_id = str_of(gated, "id").unwrap_or_default();
        let answer = state
            .get("steps")
            .and_then(|s| s.get(gated_id))
            .and_then(|s| s.get("answer"));
        let Some(answer) = answer.filter(|a| !a.is_null()) else {
            continue;
        };
        if !wanted.iter().any(|w| w == gated_id) && gated_id != step_id {
            continue;
        }
        inputs.push(format!(
            "gate-answer:{}/{gated_id}",
            js::text(state.get("workflowRunId"))
        ));
        let one_line = js::text(Some(answer))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let quoted: String = one_line.chars().take(GATE_ANSWER_NOTE_CHARS).collect();
        notes.push(format!(
            "- {gated_id} (owner's answer at the \"{gated_id}\" gate): {quoted}"
        ));
    }
    if !notes.is_empty() {
        parts.push(format!(
            "The owner's own answers at human gates of this run -- the owner's input, not another agent's output, and it decides what is open at that gate (the full text of each is listed under Context refs; read it before answering):\n{}",
            notes.join("\n")
        ));
    }
    Handoff {
        objective: parts
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n"),
        inputs,
    }
}

/// Why a gate's "missing expertise" could not be quoted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateReportError {
    /// The settled report is not raw JSON and no untouched packet file beside it carries the key.
    InvalidJson,
    /// The producer is not settled, its report cannot be handed over, or the value is no list of names.
    Refused {
        reason: Option<String>,
        message: String,
    },
}

impl GateReportError {
    fn refused(message: &str) -> Self {
        Self::Refused {
            reason: None,
            message: message.to_string(),
        }
    }

    /// What the parked question names as the reason.
    pub fn reason(&self) -> String {
        match self {
            Self::InvalidJson => "invalid JSON".into(),
            Self::Refused { message, .. } => message.clone(),
        }
    }
}

const EXPERTISE_KEYS: [&str; 2] = ["missing expertise", "missing_expertise"];

fn pick_expertise(packet: &Value) -> Option<Value> {
    EXPERTISE_KEYS
        .iter()
        .find_map(|key| packet.get(*key).cloned())
}

fn mtime_ms(path: &Path) -> Option<f64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(modified.duration_since(UNIX_EPOCH).ok()?.as_secs_f64() * 1000.0)
}

/// The producer's packet: its settled report as raw JSON, or else a `packet-*.json` beside it that was not touched
/// after the report settled. Either key spelling is read.
fn read_missing_expertise(
    report: &Path,
    settled_at: &str,
) -> Result<Option<Value>, GateReportError> {
    let report_error =
        match std::fs::read_to_string(report).map(|t| serde_json::from_str::<Value>(&t)) {
            Ok(Ok(packet)) => match pick_expertise(&packet) {
                Some(found) => return Ok(Some(found)),
                None => None,
            },
            Ok(Err(_)) => Some(GateReportError::InvalidJson),
            Err(e) => Some(GateReportError::refused(&e.to_string())),
        };
    let dir = report.parent().unwrap_or(Path::new("."));
    let settled_ms = fgos_host_runtime::civil_time::parse_rfc3339_millis(settled_at);
    let mut siblings: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| GateReportError::refused(&e.to_string()))?
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|name| {
            name.starts_with("packet-") && name.ends_with(".json") && !name[7..].contains('/')
        })
        .collect();
    siblings.sort();
    siblings.reverse();
    for name in siblings {
        let file = dir.join(&name);
        let untouched =
            matches!((mtime_ms(&file), settled_ms), (Some(m), Some(s)) if m <= s as f64);
        if !untouched {
            continue;
        }
        if let Some(found) = std::fs::read_to_string(&file)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|p| pick_expertise(&p))
        {
            return Ok(Some(found));
        }
    }
    match report_error {
        Some(error) => Err(error),
        None => Ok(None),
    }
}

/// The "missing expertise" of the settled producer of `step_id`/`unit_id`, as the JSON text a gate quotes.
fn quoted_expertise(
    step_id: &str,
    unit_id: &str,
    state: &Value,
    main_root: &Path,
) -> Result<String, GateReportError> {
    let unit = state
        .get("steps")
        .and_then(|s| s.get(step_id))
        .and_then(|s| s.get("units"))
        .and_then(|u| u.get(unit_id));
    let unit = unit
        .filter(|u| str_of(u, "status") == Some("completed") && truthy(u.get("unitRunId")))
        .ok_or_else(|| GateReportError::refused("gate report producer is not settled"))?;
    let producer = items(unit.get("results"))
        .iter()
        .rfind(|r| seat_key_of(r).and_then(Value::as_str) == Some("producer"));
    let run_result = producer
        .and_then(|p| p.get("runResult"))
        .filter(|r| !items(r.get("settleReports")).is_empty())
        .ok_or_else(|| GateReportError::refused("gate requires a settled producer report"))?;
    let subject = format!("unit-run:{}/producer", key_of(unit.get("unitRunId")));
    let file = resolve_ref(&subject, main_root, &Accept::Nothing).map_err(|e| {
        GateReportError::Refused {
            reason: Some(e.reason.clone()),
            message: e.to_string(),
        }
    })?;
    let expertise = read_missing_expertise(&file, &js::text(run_result.get("settledAt")))?;
    match expertise {
        Some(Value::Array(list))
            if list
                .iter()
                .all(|e| e.as_str().is_some_and(|s| !js::trim(s).is_empty())) =>
        {
            Ok(js::json(&Value::Array(list)))
        }
        _ => Err(GateReportError::refused(
            "gate report requires \"missing expertise\" as an array of non-empty strings",
        )),
    }
}

/// `{{report:<step>/<unit>:missing expertise}}` at the start of `text`: its step, unit and length.
fn placeholder_at(text: &str) -> Option<(&str, &str, usize)> {
    let rest = text.strip_prefix("{{report:")?;
    let bad = |c: char| matches!(c, '{' | '}' | ':') || c.is_whitespace();
    let slash = rest.find('/')?;
    let step = &rest[..slash];
    if step.is_empty() || step.chars().any(|c| bad(c) || c == '/') {
        return None;
    }
    let after = &rest[slash + 1..];
    let colon = after.find(':')?;
    let unit = &after[..colon];
    if unit.is_empty() || unit.chars().any(bad) {
        return None;
    }
    let tail = after[colon..].strip_prefix(":missing expertise}}")?;
    Some((step, unit, text.len() - tail.len()))
}

/// The text a human gate asks: its question (or the default) with every `{{report:<step>/<unit>:missing expertise}}`
/// replaced by the settled producer's list.
pub fn render_gate_question(
    step: &Value,
    state: &Value,
    main_root: &Path,
) -> Result<String, GateReportError> {
    let gate = step.get("gate").unwrap_or(&Value::Null);
    let question = str_of(gate, "question")
        .filter(|q| !q.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            format!(
                "Approve step \"{}\"?",
                str_of(step, "id").unwrap_or_default()
            )
        });
    let mut out = String::new();
    let mut rest = question.as_str();
    while let Some(at) = rest.find("{{report:") {
        out.push_str(&rest[..at]);
        match placeholder_at(&rest[at..]) {
            Some((step_id, unit_id, len)) => {
                out.push_str(&quoted_expertise(step_id, unit_id, state, main_root)?);
                rest = &rest[at + len..];
            }
            None => {
                out.push_str("{{report:");
                rest = &rest[at + "{{report:".len()..];
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// The question a human gate asks now; a packet that cannot be read parks the gate with a question that says so.
pub fn gate_question_of(step: &Value, state: &Value, main_root: &Path) -> String {
    render_gate_question(step, state, main_root).unwrap_or_else(|e| {
        format!(
            "Cannot read settled producer \"missing expertise\": {}. No expertise decision was inferred. Review the packet manually and answer this gate with your decision and acknowledged limitation.",
            e.reason()
        )
    })
}

/// The pattern a template runs: its name (`solo` when none), or `{ pattern, params }` when it carries params.
pub fn unit_pattern_of(template: &Value) -> Value {
    let name = str_of(template, "pattern")
        .filter(|p| !p.is_empty())
        .unwrap_or("solo");
    match template.get("params").filter(|p| truthy(Some(p))) {
        Some(params) => json!({ "pattern": name, "params": params }),
        None => json!(name),
    }
}

/// The run-level settings a unit's overrides fold in.
#[derive(Clone, Copy, Default)]
pub struct RunSettings<'a> {
    pub effort: Option<&'a Value>,
    pub timeout_ms: Option<&'a Value>,
    pub account: Option<&'a Value>,
}

/// The overrides a unit implies: one persona override per seat a `--seats` run pinned (panel units only), then the
/// run's effort, its timeout (unless the unit has its own) and its account pin, each folded by Execution's rule.
pub fn unit_overrides_of(
    unit: &Value,
    seat_personas: &[Value],
    run: RunSettings<'_>,
    loop_of: LoopOf,
) -> Vec<Value> {
    let template = unit.get("template").unwrap_or(&Value::Null);
    let unit_timeout = unit
        .get("timeoutMs")
        .or_else(|| template.get("timeoutMs"))
        .filter(|v| !v.is_null());
    let panel = loop_of(str_of(template, "pattern")).as_deref() == Some("panel");
    let mut overrides: Vec<Value> = if panel {
        seat_personas
            .iter()
            .map(|p| {
                let mut pin = Map::new();
                for key in ["name", "digest", "text"] {
                    pin.insert(key.into(), p.get(key).cloned().unwrap_or(Value::Null));
                }
                if let Some(identity) = p.get("identity") {
                    pin.insert("identity".into(), identity.clone());
                }
                json!({
                    "scope": { "unit": unit.get("id"), "seat": p.get("seat") },
                    "persona": p.get("name"),
                    "personaPin": pin,
                    "origin": "workflow",
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    let set = |v: Option<&Value>| v.filter(|v| !v.is_null()).cloned();
    if let Some(effort) = set(run.effort) {
        overrides = fold_run_setting(&overrides, "reasoningEffort", &effort);
    }
    if let (None, Some(timeout)) = (unit_timeout, set(run.timeout_ms)) {
        overrides = fold_run_setting(&overrides, "timeoutMs", &timeout);
    }
    let Some(account) = set(run.account) else {
        return overrides;
    };
    fold_run_setting(&overrides, "account", &account)
        .into_iter()
        .map(|mut ov| {
            if !truthy(ov.get("scope")) {
                if let Some(o) = ov.as_object_mut() {
                    o.insert("origin".into(), json!("workflow"));
                }
            }
            ov
        })
        .collect()
}

fn writes(unit: &Value) -> bool {
    !items(unit.get("template").and_then(|t| t.get("writes"))).is_empty()
}

/// The writing unit a writing unit of a step starts from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteBase {
    pub step_id: String,
    pub unit_id: String,
}

/// The nearest writing unit among the steps `step_id` builds on, `Err` with the unit ids when it builds on more than
/// one writing unit none of which builds on another (nothing here merges).
fn write_base_of(workflow: &Value, step_id: &str) -> Result<Option<WriteBase>, Vec<String>> {
    let mut writers: Vec<WriteBase> = Vec::new();
    for id in ancestors(workflow, step_id) {
        for unit in items(step_of(workflow, &id).and_then(|s| s.get("units"))) {
            if writes(unit) {
                writers.push(WriteBase {
                    step_id: id.clone(),
                    unit_id: key_of(unit.get("id")),
                });
            }
        }
    }
    let nearest: Vec<WriteBase> = writers
        .iter()
        .filter(|w| {
            !writers.iter().any(|o| {
                o.step_id != w.step_id && ancestors(workflow, &o.step_id).contains(&w.step_id)
            })
        })
        .cloned()
        .collect();
    if nearest.len() > 1 {
        return Err(nearest.into_iter().map(|w| w.unit_id).collect());
    }
    Ok(nearest.into_iter().next())
}

/// Refuse a units file where a writing unit builds on more than one writing unit, before any run exists.
pub fn assert_write_chains(workflow: &Value) -> Result<(), String> {
    for step in items(workflow.get("steps")) {
        let Some(writer) = items(step.get("units")).iter().find(|u| writes(u)) else {
            continue;
        };
        if let Err(units) = write_base_of(workflow, str_of(step, "id").unwrap_or_default()) {
            return Err(format!(
                "Workflow \"{}\" unit \"{}\" writes and builds on more than one writing unit ({}); merge these units into one, or make one depend on the other so they form a chain",
                js::text(workflow.get("id")),
                key_of(writer.get("id")),
                units.join(", ")
            ));
        }
    }
    Ok(())
}

/// The writing unit a writer of `step_id` starts from, or `None` (HEAD), also when there is more than one.
pub fn single_write_base_of(workflow: &Value, step_id: &str) -> Option<WriteBase> {
    write_base_of(workflow, step_id).ok().flatten()
}

/// The sha256 digests of the settled reports a fresh approval stands behind: for each human gate whose latest approval
/// is bound to the digest its subject has now, every report of the steps it builds on (all or none per step).
pub fn approved_report_digests(events: &[Value], state: &Value, main_root: &Path) -> Vec<String> {
    let workflow = state.get("workflow").unwrap_or(&Value::Null);
    let mut accepted: Vec<String> = Vec::new();
    for step in items(workflow.get("steps")) {
        let id = str_of(step, "id").unwrap_or_default();
        let gate = step.get("gate").unwrap_or(&Value::Null);
        let approved = state
            .get("steps")
            .and_then(|s| s.get(id))
            .and_then(|s| s.get("approved"));
        if !truthy(Some(gate))
            || str_of(gate, "kind") != Some("human")
            || approved != Some(&Value::Bool(true))
        {
            continue;
        }
        let approval = events.iter().rev().find(|e| {
            let p = payload(e);
            event_type(e) == "gate.answer"
                && str_of(p, "stepId") == Some(id)
                && p.get("approved") == Some(&Value::Bool(true))
        });
        let current = approval.and_then(|e| str_of(payload(e), "subjectDigest"));
        let Some(current) = current.filter(|c| !c.is_empty()) else {
            continue;
        };
        if step_subject_digest(state, id, main_root).as_deref() != Some(current) {
            continue;
        }
        let mut digests = Vec::new();
        let mut whole = true;
        'runs: for (unit_run_id, seats) in
            crate::digests::unit_runs_of(state, &depends_on(Some(step))).unwrap_or_default()
        {
            for seat in seats {
                match report_digest_of_seat(&unit_run_id, &seat, main_root) {
                    Ok(report) => digests.push(key_of(report.get("sha256"))),
                    Err(_) => {
                        whole = false;
                        break 'runs;
                    }
                }
            }
        }
        if whole {
            for digest in digests {
                if !accepted.contains(&digest) {
                    accepted.push(digest);
                }
            }
        }
    }
    accepted
}

/// Why a unit's `acceptOutcomes` cannot stand: it is declared on a unit whose pattern is unknown (`unknown-pattern`)
/// or whose loop is not `reviewed`. `None` when the unit declares none or its loop is reviewed.
pub fn accept_outcomes_refusal(
    workflow: &Value,
    step_id: &str,
    unit_id: &str,
    loop_of: LoopOf,
) -> Option<fgos_execution::run_unit_contract::RunUnitError> {
    use fgos_execution::run_unit_contract::RunUnitError;
    let unit = step_of(workflow, step_id)
        .map(|s| items(s.get("units")))
        .and_then(|units| units.iter().find(|u| str_of(u, "id") == Some(unit_id)))?;
    let template = unit.get("template")?;
    if template.get("acceptOutcomes").is_none_or(Value::is_null) {
        return None;
    }
    let pattern = str_of(template, "pattern")
        .filter(|p| !p.is_empty())
        .unwrap_or("solo");
    let wf = js::text(workflow.get("id"));
    match loop_of(Some(pattern)).as_deref() {
        None => Some(RunUnitError::config(
            format!("workflow \"{wf}\" step \"{step_id}\" unit \"{unit_id}\".pattern \"{pattern}\" is unknown: acceptOutcomes requires a known pattern with reviewed loop"),
            Some("unknown-pattern"),
            None,
        )),
        Some("reviewed") => None,
        Some(_) => Some(RunUnitError::config(
            format!("workflow \"{wf}\" step \"{step_id}\" unit \"{unit_id}\".acceptOutcomes requires a reviewed template and unique pass/findings outcomes"),
            None,
            None,
        )),
    }
}

/// The first unit of `workflow` whose `acceptOutcomes` cannot stand, refused before any run exists.
pub fn assert_workflow_accept_outcomes(
    workflow: &Value,
    loop_of: LoopOf,
) -> Result<(), fgos_execution::run_unit_contract::RunUnitError> {
    for step in items(workflow.get("steps")) {
        let step_id = str_of(step, "id").unwrap_or_default();
        for unit in items(step.get("units")) {
            if let Some(refused) = accept_outcomes_refusal(
                workflow,
                step_id,
                str_of(unit, "id").unwrap_or_default(),
                loop_of,
            ) {
                return Err(refused);
            }
        }
    }
    Ok(())
}

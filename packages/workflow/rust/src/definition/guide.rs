//! The one guide model of a Workflow definition.
//!
//! A guide is an operating guide, not a script: milestones with evidence, activities that need some milestones and
//! produce others, decision points with routes, MUST rows that each name one existing check, and what is deliberately
//! not enforced. A file that lists `steps` with runner fields (a playbook) is read into the same model: each step
//! becomes one activity, `dependsOn` its entry milestones, a gate a decision point. The model is data only; every
//! rule is one row naming a check that already exists, never an expression the harness interprets.

use std::collections::{HashMap, HashSet};

use fgos_execution::declared_stamp::READ_ONLY_ROLES;
use fgos_execution::js;
use fgos_execution::run_result::evidence::PROOF_KINDS;
use serde_json::{json, Map, Value};

use super::{is_object, is_text, joined, trimmed, DefinitionError, ErrorClass};

/// The closed catalog of checks a guide's MUST row may name.
pub const GUARD_PRIMITIVES: [&str; 6] = [
    "milestone-reached",
    "human-consent",
    "verify-receipt",
    "write-scope-isolation",
    "independence-blind",
    "frame-allowance",
];

/// Guards the platform already enforces; a MUST row names one as `platform:<name>` and never re-implements it.
pub const PLATFORM_GUARDS: [&str; 10] = [
    "g2",
    "bind-floor",
    "persona-lock",
    "harness-commit",
    "worktree-mutation-gate",
    "confinement",
    "consent-gate",
    "human-only-op",
    "approve-door",
    "lifecycle-transition",
];

const PLATFORM_PREFIX: &str = "platform:";
pub const GUIDE_KINDS: [&str; 2] = ["playbook", "guide"];
const EFFECTS: [&str; 2] = ["none", "writes"];
pub const GATE_MODES: [&str; 2] = ["consent", "input"];
/// Rigor levels from lightest to heaviest; the one vocabulary every layer reads and compares by position.
pub const RIGOR_ORDER: [&str; 4] = ["low", "standard", "high", "critical"];
/// Primitives that check a milestone's subject, so their row must name the milestone.
const SUBJECT_GUARDS: [&str; 4] = [
    "milestone-reached",
    "human-consent",
    "verify-receipt",
    "independence-blind",
];
/// A frame default left for the approver to size.
pub const SET_AT_APPROVAL: &str = "set-at-approval";
const COUNT_DEFAULTS: [&str; 4] = [
    "dispatches",
    "mutatingDispatches",
    "fallbackPerSeat",
    "deviationsBeforeAsk",
];
const FRAME_DEFAULT_KEYS: [&str; 6] = [
    "dispatches",
    "mutatingDispatches",
    "fallbackPerSeat",
    "deviationsBeforeAsk",
    "seatLaunchesPerDispatch",
    "rigorFloor",
];
/// Names that would turn a guide into a rule language; a rule is a row naming a check, never an expression.
const EXPRESSION_KEYS: [&str; 7] = [
    "when",
    "if",
    "unless",
    "expr",
    "expression",
    "condition",
    "predicate",
];
/// The parts of a definition that are guide rules; `steps` and their unit templates are the runner's own data.
const GUIDE_HEAD_KEYS: [&str; 9] = [
    "roles",
    "variants",
    "milestones",
    "activities",
    "decisions",
    "must",
    "unenforced",
    "frameDefaults",
    "closure",
];

type G<T> = Result<T, DefinitionError>;

fn fail<T>(message: impl Into<String>) -> G<T> {
    Err(DefinitionError::new(ErrorClass::Guide, message))
}

fn text(value: Option<&Value>, label: &str) -> G<String> {
    if !is_text(value) {
        return fail(format!("{label} must be a non-empty string"));
    }
    Ok(trimmed(value).unwrap_or_default())
}

/// `null` for an absent or null value, the trimmed text otherwise.
fn optional_text(value: Option<&Value>, label: &str) -> G<Option<String>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        some => text(some, label).map(Some),
    }
}

fn list<'a>(value: Option<&'a Value>, label: &str) -> G<Vec<&'a Value>> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => Ok(items.iter().collect()),
        Some(_) => fail(format!("{label} must be an array")),
    }
}

fn id_list(value: Option<&Value>, label: &str) -> G<Vec<String>> {
    list(value, label)?
        .into_iter()
        .enumerate()
        .map(|(i, entry)| text(Some(entry), &format!("{label}[{i}]")))
        .collect()
}

fn reject_expression_keys(value: Option<&Value>, label: &str) -> G<()> {
    match value {
        Some(Value::Array(items)) => {
            for (i, entry) in items.iter().enumerate() {
                reject_expression_keys(Some(entry), &format!("{label}[{i}]"))?;
            }
        }
        Some(Value::Object(map)) => {
            for (key, child) in map {
                if EXPRESSION_KEYS.contains(&key.as_str()) {
                    return fail(format!(
                        "{label} has \"{key}\": a guide holds no expressions (a rule is one row naming a check from the catalog [{}])",
                        joined(&GUARD_PRIMITIVES)
                    ));
                }
                // A unit template is the runner's own data, not guide rules.
                if key != "unit" {
                    reject_expression_keys(Some(child), &format!("{label}.{key}"))?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn reject_listed_routes_only(row: &Value, label: &str) -> G<()> {
    if row.get("listedRoutesOnly").is_some() {
        return fail(format!(
            "{label} has \"listedRoutesOnly\", which only a decision point may carry"
        ));
    }
    Ok(())
}

fn unique_ids(rows: &[Value], label: &str) -> G<()> {
    let mut seen = HashSet::new();
    for row in rows {
        let id = row["id"].as_str().unwrap_or_default();
        if !seen.insert(id) {
            return fail(format!("{label} has duplicate id \"{id}\""));
        }
    }
    Ok(())
}

fn strings(list: &[String]) -> Value {
    Value::Array(list.iter().cloned().map(Value::String).collect())
}

fn optional(value: Option<String>) -> Value {
    value.map_or(Value::Null, Value::String)
}

fn normalize_roles(raw: Option<&Value>) -> G<Vec<Value>> {
    let mut roles = Vec::new();
    for (i, entry) in list(raw, "roles")?.into_iter().enumerate() {
        let role = match entry {
            Value::String(_) => {
                json!({ "id": text(Some(entry), &format!("roles[{i}]"))?, "consults": [] })
            }
            Value::Object(_) => json!({
                "id": text(entry.get("id"), &format!("roles[{i}].id"))?,
                "consults": strings(&id_list(entry.get("consults"), &format!("roles[{i}].consults"))?),
            }),
            _ => {
                return fail(format!(
                    "roles[{i}] must be a role id or {{ id, consults }}"
                ))
            }
        };
        roles.push(role);
    }
    unique_ids(&roles, "roles")?;
    Ok(roles)
}

fn normalize_milestones(raw: Option<&Value>) -> G<Vec<Value>> {
    let mut milestones = Vec::new();
    for (i, entry) in list(raw, "milestones")?.into_iter().enumerate() {
        let label = format!("milestones[{i}]");
        if !entry.is_object() {
            return fail(format!("{label} must be an object"));
        }
        reject_listed_routes_only(entry, &label)?;
        let mut row = Map::new();
        row.insert(
            "id".into(),
            Value::String(text(entry.get("id"), &format!("{label}.id"))?),
        );
        for key in ["subject", "evidence", "acceptedBy"] {
            let value = optional_text(entry.get(key), &format!("{label}.{key}"))?;
            row.insert(key.into(), optional(value));
        }
        if let Some(settled_by) = entry.get("settledBy") {
            let settled_by = text(Some(settled_by), &format!("{label}.settledBy"))?;
            row.insert("settledBy".into(), Value::String(settled_by));
        }
        milestones.push(Value::Object(row));
    }
    unique_ids(&milestones, "milestones")?;
    Ok(milestones)
}

struct FromSteps {
    activities: Vec<Value>,
    decisions: Vec<Value>,
    step_milestones: Vec<Value>,
}

fn str_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn items<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// The activities a playbook's steps stand for, plus the consent decision of every gated step.
fn activities_from_steps(steps: &[Value], explicit_milestones: &[Value]) -> G<FromSteps> {
    let mut settled_by: HashMap<&str, Vec<Value>> = HashMap::new();
    for milestone in explicit_milestones {
        let Some(step) = milestone.get("settledBy").and_then(Value::as_str) else {
            continue;
        };
        if !steps.iter().any(|s| str_of(s, "id") == step) {
            return fail(format!(
                "milestones \"{}\" is settledBy step \"{step}\", which this workflow does not declare",
                str_of(milestone, "id")
            ));
        }
        settled_by
            .entry(step)
            .or_default()
            .push(milestone["id"].clone());
    }
    let mut out = FromSteps {
        activities: Vec::new(),
        decisions: Vec::new(),
        step_milestones: Vec::new(),
    };
    for step in steps {
        let id = str_of(step, "id");
        // The step's own milestone; for a gated step it is reached once the gate is answered.
        let settled = format!("{id}.settled");
        out.step_milestones.push(json!({
            "id": settled, "subject": format!("unit reports of {id}"), "evidence": "unit-report", "acceptedBy": "runner",
        }));
        let units = items(step, "units");
        let writes = units.iter().any(|unit| {
            unit.get("template")
                .and_then(|t| t.get("writes"))
                .and_then(Value::as_array)
                .is_some_and(|w| !w.is_empty())
        });
        let mut produces = vec![Value::String(settled.clone())];
        produces.extend(settled_by.get(id).cloned().unwrap_or_default());
        let mut activity = Map::new();
        activity.insert("id".into(), Value::String(id.into()));
        activity.insert(
            "entry".into(),
            Value::Array(
                items(step, "dependsOn")
                    .iter()
                    .map(|dep| {
                        Value::String(format!("{}.settled", dep.as_str().unwrap_or_default()))
                    })
                    .collect(),
            ),
        );
        activity.insert("produces".into(), Value::Array(produces));
        activity.insert(
            "effects".into(),
            Value::String(if writes { "writes" } else { "none" }.into()),
        );
        if !units.is_empty() {
            activity.insert(
                "unit".into(),
                json!({ "step": id, "units": units.iter().map(|u| u["id"].clone()).collect::<Vec<_>>() }),
            );
        }
        out.activities.push(Value::Object(activity));
        if let Some(gate) = step.get("gate").filter(|g| !g.is_null()) {
            let mode = str_of(gate, "mode");
            let reason = match gate.get("question") {
                Some(question) if !question.is_null() => question.clone(),
                _ => Value::String(format!("a person answers the {mode} gate of step {id}")),
            };
            out.decisions.push(json!({
                "at": settled,
                "should": [format!("gate:{id}")],
                "reason": reason,
                "mayInstead": [],
                "listedRoutesOnly": true,
                "gate": mode,
            }));
        }
    }
    Ok(out)
}

fn check_known(
    ids: &[String],
    milestone_ids: &HashSet<String>,
    what: impl Fn(&str) -> String,
) -> G<()> {
    match ids.iter().find(|r| !milestone_ids.contains(*r)) {
        Some(unknown) => fail(what(unknown)),
        None => Ok(()),
    }
}

/// An activity's `operation` that names no operation: the harness does the work itself.
const NO_OPERATION: &str = "none";

/// The operation of `steps` that `name` (`<step>/<operation>`) names.
fn step_operation<'a>(steps: &'a [Value], name: &str) -> Option<&'a Value> {
    let (step, operation) = name.split_once('/')?;
    steps
        .iter()
        .filter(|s| str_of(s, "id") == step)
        .flat_map(|s| items(s, "operations"))
        .find(|o| str_of(o, "id") == operation)
}

/// What an activity owes for the operation it names: a `proof` the code can check (or `none`), and no write effect
/// under a role that never writes. The role is the one of the operation in `steps`, so a name `steps` does not hold
/// is refused rather than left unchecked.
fn check_operation(entry: &Value, operation: &str, steps: &[Value], at: &str) -> G<()> {
    let Some(held) = step_operation(steps, operation) else {
        return fail(format!(
            "{at} operation \"{operation}\" is not held by the steps: name it <step>/<operation>, or \"{NO_OPERATION}\""
        ));
    };
    if entry.get("proof").is_none() {
        return fail(format!(
            "{at} names an operation and needs \"proof\": one of [{}]",
            joined(&PROOF_KINDS)
        ));
    }
    let role = str_of(held, "role");
    if str_of(entry, "effects") == "writes" && READ_ONLY_ROLES.contains(&role) {
        return fail(format!(
            "{at} has effects \"writes\", but its operation \"{operation}\" has the read-only role \"{role}\""
        ));
    }
    Ok(())
}

fn normalize_activities(
    raw: Option<&Value>,
    milestone_ids: &HashSet<String>,
    steps: &[Value],
) -> G<Vec<Value>> {
    let mut activities = Vec::new();
    for (i, entry) in list(raw, "activities")?.into_iter().enumerate() {
        let label = format!("activities[{i}]");
        if !entry.is_object() {
            return fail(format!("{label} must be an object"));
        }
        reject_listed_routes_only(entry, &label)?;
        let id = text(entry.get("id"), &format!("{label}.id"))?;
        let entry_ids = id_list(entry.get("entry"), &format!("{label}.entry"))?;
        let produces = id_list(entry.get("produces"), &format!("{label}.produces"))?;
        check_known(&entry_ids, milestone_ids, |r| {
            format!("{label} (\"{id}\") entry names unknown milestone \"{r}\"")
        })?;
        check_known(&produces, milestone_ids, |r| {
            format!("{label} (\"{id}\") produces unknown milestone \"{r}\"")
        })?;
        let effects = entry.get("effects").and_then(Value::as_str);
        if !effects.is_some_and(|e| EFFECTS.contains(&e)) {
            return fail(format!(
                "{label} (\"{id}\") effects must be one of [{}]",
                joined(&EFFECTS)
            ));
        }
        if entry.get("unit").is_some_and(|u| !u.is_object()) {
            return fail(format!("{label} (\"{id}\") unit must be an object"));
        }
        let mut row = Map::new();
        row.insert("id".into(), Value::String(id));
        row.insert("entry".into(), strings(&entry_ids));
        row.insert("produces".into(), strings(&produces));
        row.insert("effects".into(), entry["effects"].clone());
        let at = format!("{label} (\"{}\")", str_of(entry, "id"));
        if let Some(scope) = entry.get("scope") {
            if scope.as_str() != Some(crate::inherit::PLAN_SCOPE) || effects != Some("none") {
                return fail(format!(
                    "{at} scope must be \"plan\", on an activity with effects \"none\""
                ));
            }
            row.insert("scope".into(), scope.clone());
        }
        if let Some(proof) = entry.get("proof") {
            if !proof.as_str().is_some_and(|p| PROOF_KINDS.contains(&p)) {
                return fail(format!(
                    "{at} proof must be one of [{}]",
                    joined(&PROOF_KINDS)
                ));
            }
            row.insert("proof".into(), proof.clone());
        }
        if let Some(operation) = entry.get("operation") {
            let operation = text(Some(operation), &format!("{label}.operation"))?;
            if operation != NO_OPERATION {
                check_operation(entry, &operation, steps, &at)?;
            }
            row.insert("operation".into(), Value::String(operation));
        }
        if let Some(unit) = entry.get("unit") {
            row.insert("unit".into(), unit.clone());
        }
        if let Some(verify) = entry.get("verify") {
            let verify = text(Some(verify), &format!("{label}.verify"))?;
            row.insert("verify".into(), Value::String(verify));
        }
        activities.push(Value::Object(row));
    }
    unique_ids(&activities, "activities")?;
    Ok(activities)
}

fn routes(value: Option<&Value>, label: &str, name: &str) -> G<Vec<String>> {
    let wrapped;
    let value = match value {
        None | Some(Value::Array(_)) => value,
        Some(other) => {
            wrapped = Value::Array(vec![other.clone()]);
            Some(&wrapped)
        }
    };
    let mut out = Vec::new();
    for (r, route) in list(value, &format!("{label}.{name}"))?
        .into_iter()
        .enumerate()
    {
        let at = format!("{label}.{name}[{r}]");
        reject_listed_routes_only(route, &at)?;
        out.push(text(Some(route), &at)?);
    }
    Ok(out)
}

fn normalize_decisions(
    raw: Option<&Value>,
    milestone_ids: &HashSet<String>,
    default_listed_routes_only: bool,
) -> G<Vec<Value>> {
    let mut decisions = Vec::new();
    for (i, entry) in list(raw, "decisions")?.into_iter().enumerate() {
        let label = format!("decisions[{i}]");
        if !entry.is_object() {
            return fail(format!("{label} must be an object"));
        }
        let at = text(entry.get("at"), &format!("{label}.at"))?;
        if !milestone_ids.contains(&at) {
            return fail(format!("{label} is at unknown milestone \"{at}\""));
        }
        let should = routes(entry.get("should"), &label, "should")?;
        let may_instead = routes(entry.get("mayInstead"), &label, "mayInstead")?;
        let listed = entry.get("listedRoutesOnly");
        if listed.is_some_and(|v| !v.is_boolean()) {
            return fail(format!("{label}.listedRoutesOnly must be true or false"));
        }
        let gate = entry.get("gate");
        if gate.is_some_and(|g| !g.as_str().is_some_and(|g| GATE_MODES.contains(&g))) {
            return fail(format!(
                "{label}.gate must be one of [{}]",
                joined(&GATE_MODES)
            ));
        }
        let reason = optional_text(entry.get("reason"), &format!("{label}.reason"))?;
        if !should.is_empty() && reason.is_none() {
            return fail(format!(
                "{label} (at \"{at}\") has a SHOULD route and needs a \"reason\""
            ));
        }
        let mut row = Map::new();
        row.insert("at".into(), Value::String(at.clone()));
        row.insert("should".into(), strings(&should));
        row.insert("reason".into(), optional(reason));
        row.insert("mayInstead".into(), strings(&may_instead));
        row.insert(
            "listedRoutesOnly".into(),
            listed
                .cloned()
                .unwrap_or(Value::Bool(default_listed_routes_only)),
        );
        if let Some(gate) = gate {
            row.insert("gate".into(), gate.clone());
        }
        if let Some(variants) = entry.get("variants") {
            row.insert(
                "variants".into(),
                normalize_decision_variants(variants, &label, &at)?,
            );
        }
        decisions.push(Value::Object(row));
    }
    Ok(decisions)
}

/// The rows a `workType` takes in place of a decision's own `should`, `mayInstead` and `reason`: a keyed lookup by the
/// item's work type, never an expression. Each variant is read like the row itself.
fn normalize_decision_variants(raw: &Value, label: &str, at: &str) -> G<Value> {
    let mut out = Map::new();
    for (work_type, variant) in variant_entries(raw, &format!("{label}.variants"))? {
        let label = format!("{label}.variants.{work_type}");
        out.insert(work_type, normalize_route_row(variant, &label, at, false)?);
    }
    Ok(Value::Object(out))
}

/// One row of routes outside a decision point's own fields (a decision's work-type variant, a route table row): its
/// `should` with the `reason` a SHOULD route needs, its `mayInstead`, and, where `listed` allows it,
/// `listedRoutesOnly`. The routes are read as a decision's are.
pub(crate) fn normalize_route_row(raw: &Value, label: &str, at: &str, listed: bool) -> G<Value> {
    let keys: &[&str] = if listed {
        &["should", "mayInstead", "reason", "listedRoutesOnly"]
    } else {
        &["should", "mayInstead", "reason"]
    };
    let Some(map) = raw.as_object() else {
        return fail(format!("{label} must be an object of {}", keys.join(", ")));
    };
    if let Some(key) = map.keys().find(|k| !keys.contains(&k.as_str())) {
        return fail(format!(
            "{label} has unknown key \"{key}\" (allowed: {})",
            keys.join(", ")
        ));
    }
    let should = routes(map.get("should"), label, "should")?;
    let may_instead = routes(map.get("mayInstead"), label, "mayInstead")?;
    let reason = optional_text(map.get("reason"), &format!("{label}.reason"))?;
    if !should.is_empty() && reason.is_none() {
        return fail(format!(
            "{label} (at \"{at}\") has a SHOULD route and needs a \"reason\""
        ));
    }
    let mut row = Map::new();
    row.insert("should".into(), strings(&should));
    row.insert("reason".into(), optional(reason));
    row.insert("mayInstead".into(), strings(&may_instead));
    if listed {
        let only = map.get("listedRoutesOnly");
        if only.is_some_and(|v| !v.is_boolean()) {
            return fail(format!("{label}.listedRoutesOnly must be true or false"));
        }
        row.insert(
            "listedRoutesOnly".into(),
            only.cloned().unwrap_or(Value::Bool(false)),
        );
    }
    Ok(Value::Object(row))
}

/// A `variants` map's entries, each keyed by a non-empty work type.
fn variant_entries<'a>(raw: &'a Value, label: &str) -> G<Vec<(String, &'a Value)>> {
    let Some(map) = raw.as_object().filter(|m| !m.is_empty()) else {
        return fail(format!(
            "{label} must be a non-empty object keyed by work type"
        ));
    };
    let mut out = Vec::new();
    for (key, value) in map {
        let work_type = js::trim(key).to_string();
        if work_type.is_empty() {
            return fail(format!("{label} has an empty work type key"));
        }
        out.push((work_type, value));
    }
    Ok(out)
}

/// The head's per-work-type variants: today only the `purpose` a work type reads instead of the guide's own.
fn normalize_head_variants(raw: Option<&Value>) -> G<Option<Value>> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let mut out = Map::new();
    for (work_type, variant) in variant_entries(raw, "variants")? {
        let label = format!("variants.{work_type}");
        let Some(map) = variant.as_object() else {
            return fail(format!("{label} must be an object like {{ purpose }}"));
        };
        if let Some(key) = map.keys().find(|k| k.as_str() != "purpose") {
            return fail(format!(
                "{label} has unknown key \"{key}\" (allowed: purpose)"
            ));
        }
        let purpose = text(map.get("purpose"), &format!("{label}.purpose"))?;
        out.insert(work_type, json!({ "purpose": purpose }));
    }
    Ok(Some(Value::Object(out)))
}

fn normalize_must(raw: Option<&Value>, milestone_ids: &HashSet<String>) -> G<Vec<Value>> {
    let mut rows = Vec::new();
    for (i, entry) in list(raw, "must")?.into_iter().enumerate() {
        let label = format!("must[{i}]");
        if !entry.is_object() {
            return fail(format!("{label} must be an object"));
        }
        reject_listed_routes_only(entry, &label)?;
        let id = text(entry.get("id"), &format!("{label}.id"))?;
        let guard = match entry.get("guard") {
            None => None,
            some => Some(text(some, &format!("{label}.guard"))?),
        };
        let named = guard.as_deref().is_some_and(|g| {
            GUARD_PRIMITIVES.contains(&g)
                || g.strip_prefix(PLATFORM_PREFIX)
                    .is_some_and(|name| PLATFORM_GUARDS.contains(&name))
        });
        if !named {
            let what = match &guard {
                None => "names no guard".to_string(),
                Some(g) => format!("names guard \"{g}\", which is not an existing check"),
            };
            return fail(format!(
                "{label} (\"{id}\") {what}: use one of [{}] or platform:<{}>; a hard rule with no check belongs under \"unenforced\" as a SHOULD (no guard, no MUST)",
                joined(&GUARD_PRIMITIVES),
                PLATFORM_GUARDS.join("|")
            ));
        }
        let guard = guard.unwrap_or_default();
        let subject = optional_text(entry.get("subject"), &format!("{label}.subject"))?;
        if SUBJECT_GUARDS.contains(&guard.as_str()) && subject.is_none() {
            return fail(format!(
                "{label} (\"{id}\") guard \"{guard}\" checks a milestone and needs \"subject\""
            ));
        }
        if let Some(subject) = subject.as_ref().filter(|s| !milestone_ids.contains(*s)) {
            return fail(format!(
                "{label} (\"{id}\") subject names unknown milestone \"{subject}\""
            ));
        }
        let reason_source = match entry.get("reason") {
            None | Some(Value::Null) => entry.get("note"),
            some => some,
        };
        let Some(reason) = optional_text(reason_source, &format!("{label}.reason"))? else {
            return fail(format!(
                "{label} (\"{id}\") needs a \"reason\" (a hard rule says why)"
            ));
        };
        let mut row = Map::new();
        row.insert("id".into(), Value::String(id));
        row.insert("guard".into(), Value::String(guard));
        if let Some(subject) = subject {
            row.insert("subject".into(), Value::String(subject));
        }
        row.insert("reason".into(), Value::String(reason));
        rows.push(Value::Object(row));
    }
    unique_ids(&rows, "must")?;
    Ok(rows)
}

fn normalize_unenforced(raw: Option<&Value>) -> G<Vec<Value>> {
    let mut rows = Vec::new();
    for (i, entry) in list(raw, "unenforced")?.into_iter().enumerate() {
        let label = format!("unenforced[{i}]");
        if !entry.is_object() {
            return fail(format!("{label} must be an object"));
        }
        reject_listed_routes_only(entry, &label)?;
        let becomes = optional_text(entry.get("becomes"), &format!("{label}.becomes"))?;
        let note = optional_text(entry.get("note"), &format!("{label}.note"))?;
        if becomes.is_none() && note.is_none() {
            return fail(format!("{label} needs a \"note\" or what it \"becomes\""));
        }
        let mut row = Map::new();
        row.insert(
            "id".into(),
            Value::String(text(entry.get("id"), &format!("{label}.id"))?),
        );
        if let Some(becomes) = becomes {
            row.insert("becomes".into(), Value::String(becomes));
        }
        if let Some(note) = note {
            row.insert("note".into(), Value::String(note));
        }
        rows.push(Value::Object(row));
    }
    unique_ids(&rows, "unenforced")?;
    Ok(rows)
}

fn normalize_frame_defaults(raw: Option<&Value>) -> G<Value> {
    let raw = match raw {
        None | Some(Value::Null) => return Ok(Value::Null),
        Some(Value::Object(map)) => map,
        Some(_) => return fail("frameDefaults must be an object"),
    };
    if raw.contains_key("rigorCeiling") {
        return fail("frameDefaults has \"rigorCeiling\": a frame sets a rigor floor (\"rigorFloor\") and never a ceiling");
    }
    if let Some(key) = raw
        .keys()
        .find(|key| !FRAME_DEFAULT_KEYS.contains(&key.as_str()))
    {
        return fail(format!(
            "frameDefaults has unknown key \"{key}\" (allowed: {})",
            joined(&FRAME_DEFAULT_KEYS)
        ));
    }
    let mut out = Map::new();
    for key in COUNT_DEFAULTS
        .iter()
        .chain(std::iter::once(&"seatLaunchesPerDispatch"))
    {
        let Some(value) = raw.get(*key) else {
            if *key != "seatLaunchesPerDispatch" {
                return fail(format!(
                    "frameDefaults needs \"{key}\" (a count, or \"{SET_AT_APPROVAL}\")"
                ));
            }
            continue;
        };
        let count = js::integer(value).is_some_and(|n| n >= 0.0);
        if value.as_str() != Some(SET_AT_APPROVAL) && !count {
            return fail(format!(
                "frameDefaults.{key} must be a non-negative integer or \"{SET_AT_APPROVAL}\""
            ));
        }
        out.insert((*key).into(), value.clone());
    }
    let floor = raw.get("rigorFloor");
    let floor_ok = floor
        .and_then(Value::as_str)
        .is_some_and(|f| f == SET_AT_APPROVAL || RIGOR_ORDER.contains(&f));
    if !floor_ok {
        return fail(format!(
            "frameDefaults.rigorFloor must be one of [{}] or \"{SET_AT_APPROVAL}\"",
            joined(&RIGOR_ORDER)
        ));
    }
    out.insert("rigorFloor".into(), floor.cloned().unwrap_or(Value::Null));
    Ok(Value::Object(out))
}

/// Build the one guide model of a Workflow.
///
/// `raw` is the raw definition (a file's own head and steps) or an already built definition, whose `guide` is
/// checked again as the model; the output is the same either way. `steps` are the normalized steps.
pub fn normalize_guide(raw: &Value, id: &str, steps: &[Value]) -> G<Value> {
    let head = match raw.get("guide") {
        Some(guide) if is_object(Some(guide)) => guide,
        _ => raw,
    };
    for key in GUIDE_HEAD_KEYS {
        reject_expression_keys(head.get(key), &format!("Workflow \"{id}\" {key}"))?;
    }
    let explicit_milestones = normalize_milestones(head.get("milestones"))?;
    let has_activities = head
        .get("activities")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    let kind = match head.get("kind") {
        None => Value::String(if has_activities { "guide" } else { "playbook" }.into()),
        Some(kind) => kind.clone(),
    };
    if !kind.as_str().is_some_and(|k| GUIDE_KINDS.contains(&k)) {
        return fail(format!(
            "kind must be one of [{}], got \"{}\"",
            joined(&GUIDE_KINDS),
            js::text(head.get("kind"))
        ));
    }

    // Explicit activities are authoritative (the steps then only carry the Work lifecycle); otherwise the steps are
    // the playbook.
    let from_steps = if has_activities {
        None
    } else {
        Some(activities_from_steps(steps, &explicit_milestones)?)
    };
    let step_milestones = from_steps
        .as_ref()
        .map_or(&[][..], |f| f.step_milestones.as_slice());
    for milestone in step_milestones {
        let generated = str_of(milestone, "id");
        if explicit_milestones
            .iter()
            .any(|m| str_of(m, "id") == generated)
        {
            return fail(format!(
                "milestones \"{generated}\" is generated from step \"{}\" and cannot be declared",
                generated.strip_suffix(".settled").unwrap_or(generated)
            ));
        }
    }
    let milestones: Vec<Value> = step_milestones
        .iter()
        .chain(explicit_milestones.iter())
        .cloned()
        .collect();
    unique_ids(&milestones, "milestones")?;
    let milestone_ids: HashSet<String> = milestones
        .iter()
        .map(|m| str_of(m, "id").to_string())
        .collect();

    let (activities, mut decisions) = match from_steps {
        Some(f) => (f.activities, f.decisions),
        None => (
            normalize_activities(head.get("activities"), &milestone_ids, steps)?,
            Vec::new(),
        ),
    };
    let default_listed_routes_only = kind.as_str() == Some("playbook");
    decisions.extend(normalize_decisions(
        head.get("decisions"),
        &milestone_ids,
        default_listed_routes_only,
    )?);
    let closure = id_list(head.get("closure"), "closure")?;
    if let Some(unknown) = closure.iter().find(|r| !milestone_ids.contains(*r)) {
        return fail(format!("closure names unknown milestone \"{unknown}\""));
    }
    let purpose = optional_text(head.get("purpose"), "purpose")?;
    let roles = normalize_roles(head.get("roles"))?;
    let must = normalize_must(head.get("must"), &milestone_ids)?;
    let unenforced = normalize_unenforced(head.get("unenforced"))?;
    let frame_defaults = normalize_frame_defaults(head.get("frameDefaults"))?;
    let variants = normalize_head_variants(head.get("variants"))?;
    let mut guide = Map::new();
    guide.insert("id".into(), Value::String(id.into()));
    guide.insert("kind".into(), kind);
    guide.insert("purpose".into(), optional(purpose));
    guide.insert("roles".into(), Value::Array(roles));
    guide.insert("milestones".into(), Value::Array(milestones));
    guide.insert("activities".into(), Value::Array(activities));
    guide.insert("decisions".into(), Value::Array(decisions));
    guide.insert("must".into(), Value::Array(must));
    guide.insert("unenforced".into(), Value::Array(unenforced));
    guide.insert("frameDefaults".into(), frame_defaults);
    guide.insert("closure".into(), strings(&closure));
    if let Some(variants) = variants {
        guide.insert("variants".into(), variants);
    }
    Ok(Value::Object(guide))
}

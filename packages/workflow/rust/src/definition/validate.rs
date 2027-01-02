//! The Workflow definition contract and its validator: a raw definition (a parsed file, a units file's translation or
//! an already built definition) becomes the normalized definition every reader uses, or the sentence that names the
//! first field it refuses.

use std::collections::BTreeMap;
use std::collections::HashSet;

use fgos_execution::js;
use serde_json::{Map, Value};

use super::guide::{self, GATE_MODES, RIGOR_ORDER};
use super::laws::{NEW_UNDER, OWN};
use super::steps::dependency_order;
use super::{is_object, is_text, joined, text_of, trimmed, DefinitionError, ErrorClass};

/// Who loaded a definition, as the caller says, never a field of the data. Only a units file
/// (`fgos workflow start --units`) is a one-off list of Units, so only its unit templates may carry a soft executor
/// `prefer`; a registered definition is shipped to other projects and keeps the G2 rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Registered,
    UnitsFile,
}

impl Source {
    /// The `source` option Node's callers pass: `units-file`, or none.
    pub fn from_option(source: Option<&str>) -> Source {
        if source == Some("units-file") {
            Source::UnitsFile
        } else {
            Source::Registered
        }
    }
}

const DISALLOWED_G2_FIELDS: [&str; 7] = [
    "executor",
    "provider",
    "model",
    "tier",
    "invocation",
    "prefer",
    "overrides",
];
const VALID_OPERATION_DISPATCH: [&str; 1] = ["human-only"];
const INPUT_ENTRY_KEYS: [&str; 3] = ["step", "sameSeat", "label"];
/// Who runs a workflow that chains by declared artifacts: a head persona role, or units on the case engine.
pub const RUNNER_KINDS: [&str; 2] = ["role", "case"];
/// When a workflow needs a person, as its `person` key says it: worked on together with one, or its result waits for
/// one. A workflow without the key uses only the machine.
pub const PERSON_KINDS: [&str; 2] = ["during", "after"];
/// The only kind of new item an `output` may put out: items discovered while running, never chained into (DB7).
const DISCOVERED_ITEMS: &str = "discoveredFrom";

struct Stages {
    root: Vec<String>,
    /// Old stage words definitions and records may still use, each with the root stage it names now.
    renamed: BTreeMap<String, String>,
}

/// The stages of the Work Item vocabulary contract, as Node read it; the crate that owns it sits above Workflow and
/// is not imported.
fn stages() -> &'static Stages {
    static STAGES: std::sync::OnceLock<Stages> = std::sync::OnceLock::new();
    STAGES.get_or_init(|| {
        let vocabulary: Value = serde_json::from_str(include_str!(
            "../../../../work-item/contracts/work-item-vocabulary.v2.json"
        ))
        .expect("the work-item vocabulary contract is JSON");
        let field = |key: &str| vocabulary[key].clone();
        Stages {
            root: serde_json::from_value(field("rootStages")).expect("rootStages is a list"),
            renamed: serde_json::from_value(field("renamedStages"))
                .expect("renamedStages is a map"),
        }
    })
}

/// The closed root stage list a step's `phase` may name (Clarify belongs to intake and is never stored).
pub fn root_stages() -> &'static [String] {
    &stages().root
}

/// Where `stage` stands in the root stage list, `None` for a word outside it. An old word stands where the stage it
/// was renamed to does.
pub fn root_stage_position(stage: &str) -> Option<usize> {
    let name = stages().renamed.get(stage).map_or(stage, String::as_str);
    root_stages().iter().position(|known| known == name)
}

type R<T> = Result<T, DefinitionError>;

fn fail<T>(message: impl Into<String>) -> R<T> {
    Err(DefinitionError::new(ErrorClass::Definition, message))
}

fn object(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

/// Refuse an infrastructure field on `object`: the one G2 rule for every place a definition can carry one.
fn reject_infra_fields(object: &Value, subject: &str, allow: &[&str], suffix: &str) -> R<()> {
    for field in DISALLOWED_G2_FIELDS {
        if allow.contains(&field) {
            continue;
        }
        if object.get(field).is_some() {
            return fail(format!(
                "{subject} contains disallowed infrastructure field \"{field}\" (G2 constraint{suffix})."
            ));
        }
    }
    Ok(())
}

fn context_ref_is_safe(reference: &Value) -> bool {
    let Some(reference) = reference.as_str() else {
        return false;
    };
    if js::trim(reference).is_empty() {
        return false;
    }
    if reference.starts_with("unit-run:") || reference.starts_with("gate-answer:") {
        let rest = reference.split_once(':').map_or("", |(_, rest)| rest);
        let segment_ok = |part: &str| {
            !part.is_empty()
                && !part
                    .chars()
                    .any(|c| c == '/' || c == '\\' || c == '\0' || js::is_space(c))
        };
        let shaped = rest
            .split_once('/')
            .is_some_and(|(a, b)| segment_ok(a) && segment_ok(b));
        let dotted = reference
            .split([':', '/'])
            .skip(1)
            .any(|part| part == "." || part == "..");
        return shaped && !dotted;
    }
    !(reference.starts_with('/')
        || reference.contains('\\')
        || reference.contains('\0')
        || reference.split('/').any(|part| part == ".."))
}

/// A unit template's `contextRefs`: safe repo-relative paths or `unit-run:`/`gate-answer:` hand-off references.
pub fn normalize_context_refs(raw: Option<&Value>, label: &str) -> R<Value> {
    let empty = Value::Array(Vec::new());
    let raw = raw.unwrap_or(&empty);
    match raw.as_array() {
        Some(list) if list.iter().all(context_ref_is_safe) => Ok(raw.clone()),
        _ => fail(format!(
            "{label} must be an array of safe repo-relative paths or handoff references"
        )),
    }
}

/// One `inputs` entry of a unit template: which earlier step's results the unit receives.
fn normalize_input_entry(raw: &Value, label: &str) -> R<Value> {
    let Some(map) = object(raw) else {
        return fail(format!(
            "{label} must be an object like {{ step: <step id> }}"
        ));
    };
    if let Some(key) = map
        .keys()
        .find(|key| !INPUT_ENTRY_KEYS.contains(&key.as_str()))
    {
        return fail(format!(
            "{label} has unknown key \"{key}\" (allowed: step, sameSeat, label)"
        ));
    }
    let Some(step) = text_of(map.get("step")) else {
        return fail(format!(
            "{label} requires \"step\" (the id of an earlier step)"
        ));
    };
    if map.get("sameSeat").is_some_and(|v| !v.is_boolean()) {
        return fail(format!("{label} sameSeat must be true or false"));
    }
    let entry_label = map.get("label");
    if entry_label.is_some() && !is_text(entry_label) {
        return fail(format!("{label} label must be a non-empty string"));
    }
    let mut out = Map::new();
    out.insert("step".into(), Value::String(step));
    if map.get("sameSeat") == Some(&Value::Bool(true)) {
        out.insert("sameSeat".into(), Value::Bool(true));
    }
    if js::truthy(entry_label) {
        out.insert(
            "label".into(),
            Value::String(trimmed(entry_label).unwrap_or_default()),
        );
    }
    Ok(Value::Object(out))
}

fn normalize_gate(raw: Option<&Value>, step_label: &str) -> R<Value> {
    let raw = match raw {
        None | Some(Value::Null) => return Ok(Value::Null),
        Some(raw) if raw.is_object() => raw,
        Some(_) => return fail(format!("{step_label}.gate must be an object")),
    };
    let mode = match raw.get("mode") {
        Some(mode) => js::trim(&js::text(Some(mode))).to_string(),
        None => "consent".to_string(),
    };
    if !GATE_MODES.contains(&mode.as_str()) {
        let modes: Vec<String> = GATE_MODES.iter().map(|m| format!("\"{m}\"")).collect();
        return fail(format!(
            "{step_label}.gate.mode must be {}, got \"{}\"",
            modes.join(" or "),
            js::text(raw.get("mode"))
        ));
    }
    let mut out = Map::new();
    let kind = if js::truthy(raw.get("kind")) {
        raw["kind"].clone()
    } else {
        Value::String("human".into())
    };
    out.insert("kind".into(), kind);
    out.insert("mode".into(), Value::String(mode));
    for key in ["question", "header"] {
        if let Some(text) = trimmed(raw.get(key)) {
            out.insert(key.into(), Value::String(text));
        }
    }
    Ok(Value::Object(out))
}

fn normalize_write_scope(raw: Option<&Value>, label: &str) -> R<Value> {
    let Some(raw) = raw else {
        return Ok(Value::Array(Vec::new()));
    };
    let refuse = |message: String| fail(format!("{label}.writes: {message}"));
    let Some(list) = raw.as_array() else {
        return refuse("writes must be an array of repo-relative paths.".into());
    };
    if list.is_empty() {
        return Ok(Value::Array(Vec::new()));
    }
    // The Node binding refused a number entry while reading it as JavaScript, before the door saw it.
    if list.iter().any(Value::is_number) {
        return refuse("invalid type: number, expected a string".into());
    }
    let entries: Vec<String> = match serde_json::from_value(raw.clone()) {
        Ok(entries) => entries,
        Err(error) => return refuse(error.to_string()),
    };
    match fgos_write_scope::canonicalize_all(&entries) {
        Ok(scope) => Ok(Value::Array(scope.into_iter().map(Value::String).collect())),
        Err(error) => refuse(error.to_string()),
    }
}

fn normalize_stance_options(raw: Option<&Value>, label: &str) -> R<Option<Value>> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let Some(list) = raw
        .as_array()
        .filter(|list| list.iter().all(|o| is_text(Some(o))))
    else {
        return fail(format!(
            "{label} stanceOptions must be an array of non-empty strings"
        ));
    };
    let options: Vec<String> = list.iter().filter_map(|o| trimmed(Some(o))).collect();
    let unique: HashSet<&String> = options.iter().collect();
    if unique.len() != options.len() || options.iter().any(|o| o == "other") {
        return fail(format!(
            "{label} stanceOptions must be unique; \"other\" is reserved"
        ));
    }
    Ok(Some(Value::Array(
        options.into_iter().map(Value::String).collect(),
    )))
}

fn check_accept_outcomes(raw: Option<&Value>, label: &str) -> R<()> {
    let ok = match raw {
        None => true,
        Some(Value::Array(list)) => {
            let verdicts: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
            let unique: HashSet<&&str> = verdicts.iter().collect();
            !list.is_empty()
                && verdicts.len() == list.len()
                && verdicts
                    .iter()
                    .all(|o| fgos_execution::outcome::is_verdict(o))
                && unique.len() == verdicts.len()
        }
        Some(_) => false,
    };
    if !ok {
        return fail(format!(
            "{label}.acceptOutcomes requires a reviewed template and unique pass/findings outcomes"
        ));
    }
    Ok(())
}

/// The checks on a unit template's declared fields, refusing the first that fails; returns the trimmed rigor.
fn check_template_fields(template: &Value, label: &str) -> R<Option<String>> {
    if !is_text(template.get("capability")) {
        return fail(format!(
            "{label} requires \"capability\" (e.g. domain:verb or verb)"
        ));
    }
    if let Some(timeout) = template.get("timeoutMs") {
        if let Some(problem) =
            fgos_execution::bind::run_timeout_problem(timeout, &format!("{label} timeoutMs"))
        {
            return fail(problem);
        }
    }
    let verify = template.get("verify");
    if verify.is_some() && !is_text(verify) {
        return fail(format!("{label} verify must be a non-empty command string"));
    }
    if let Some(skills) = template.get("skills") {
        let ok = skills
            .as_array()
            .is_some_and(|list| !list.is_empty() && list.iter().all(|s| is_text(Some(s))));
        if !ok {
            return fail(format!(
                "{label} skills must be a non-empty array of non-empty skill names"
            ));
        }
    }
    let rigor = if js::truthy(template.get("rigor")) {
        Some(js::trim(&js::text(template.get("rigor"))).to_string())
    } else {
        None
    };
    if let Some(rigor) = rigor
        .as_deref()
        .filter(|r| !r.is_empty() && !RIGOR_ORDER.contains(r))
    {
        return fail(format!(
            "{label} invalid rigor \"{rigor}\", must be one of [{}]",
            joined(&RIGOR_ORDER)
        ));
    }
    Ok(rigor)
}

fn check_template_shapes(template: &Value, label: &str) -> R<()> {
    if let Some(seats) = template.get("seats") {
        if !seats
            .as_array()
            .is_some_and(|list| list.iter().all(Value::is_object))
        {
            return fail(format!("{label}.seats must be an array of {{ seat, role, persona?, tier? }} (checked in full by validateWorkflowChecked)"));
        }
    }
    if template.get("params").is_some_and(|p| !p.is_object()) {
        return fail(format!(
            "{label} params must be an object (pattern params such as roleTasks)"
        ));
    }
    for flag in ["anonymizeInputs", "blind"] {
        if template.get(flag).is_some_and(|v| !v.is_boolean()) {
            return fail(format!("{label} {flag} must be true or false"));
        }
    }
    if template.get("inputs").is_some_and(|v| !v.is_array()) {
        return fail(format!(
            "{label} inputs must be an array of {{ step, sameSeat?, label? }} entries"
        ));
    }
    Ok(())
}

fn normalize_template(template: &Value, label: &str, allow_prefer: bool) -> R<Value> {
    let rigor = check_template_fields(template, label)?;
    let writes = normalize_write_scope(template.get("writes"), label)?;
    check_template_shapes(template, label)?;
    let stance_options = normalize_stance_options(template.get("stanceOptions"), label)?;
    let context_refs =
        normalize_context_refs(template.get("contextRefs"), &format!("{label}.contextRefs"))?;
    check_accept_outcomes(template.get("acceptOutcomes"), label)?;
    let inputs = match template.get("inputs").and_then(Value::as_array) {
        Some(list) => Some(
            list.iter()
                .enumerate()
                .map(|(i, entry)| normalize_input_entry(entry, &format!("{label}.inputs[{i}]")))
                .collect::<R<Vec<_>>>()?,
        ),
        None => None,
    };
    let get = |key: &str| template.get(key);
    let mut out = Map::new();
    out.insert(
        "capability".into(),
        Value::String(trimmed(get("capability")).unwrap_or_default()),
    );
    for key in ["objective", "pattern"] {
        if let Some(text) = trimmed(get(key)) {
            out.insert(key.into(), Value::String(text));
        }
    }
    if let Some(rigor) = rigor {
        out.insert("rigor".into(), Value::String(rigor));
    }
    if let Some(tier) = get("tier") {
        out.insert("tier".into(), tier.clone());
    }
    out.insert("writes".into(), writes);
    if let Some(task_spec) = trimmed(get("taskSpec")) {
        out.insert("taskSpec".into(), Value::String(task_spec));
    }
    if let Some(persona) = text_of(get("persona")) {
        out.insert("persona".into(), Value::String(persona));
    }
    if let Some(timeout) = get("timeoutMs") {
        out.insert("timeoutMs".into(), timeout.clone());
    }
    if get("verify").is_some() {
        out.insert(
            "verify".into(),
            Value::String(trimmed(get("verify")).unwrap_or_default()),
        );
    }
    if let Some(skills) = get("skills").and_then(Value::as_array) {
        let mut unique: Vec<String> = Vec::new();
        for skill in skills.iter().filter_map(|s| trimmed(Some(s))) {
            if !unique.contains(&skill) {
                unique.push(skill);
            }
        }
        out.insert(
            "skills".into(),
            Value::Array(unique.into_iter().map(Value::String).collect()),
        );
    }
    // The shape of prefer and plan is checked by the Unit contract before a units file gets here and again at run.
    if allow_prefer {
        for key in ["prefer", "plan"] {
            if let Some(value) = get(key) {
                out.insert(key.into(), value.clone());
            }
        }
    }
    if let Some(params) = get("params") {
        out.insert("params".into(), params.clone());
    }
    if let Some(seats) = get("seats") {
        out.insert("seats".into(), seats.clone());
    }
    out.insert("contextRefs".into(), context_refs);
    if let Some(outcomes) = get("acceptOutcomes") {
        out.insert("acceptOutcomes".into(), outcomes.clone());
    } else if get("pattern").and_then(Value::as_str) == Some("reviewed") {
        out.insert(
            "acceptOutcomes".into(),
            Value::Array(vec![Value::String("pass".into())]),
        );
    }
    if let Some(options) = stance_options {
        out.insert("stanceOptions".into(), options);
    }
    for flag in ["anonymizeInputs", "blind"] {
        if get(flag) == Some(&Value::Bool(true)) {
            out.insert(flag.into(), Value::Bool(true));
        }
    }
    if let Some(inputs) = inputs {
        out.insert("inputs".into(), Value::Array(inputs));
    }
    Ok(Value::Object(out))
}

fn normalize_unit(
    raw: &Value,
    index: usize,
    step_label: &str,
    step_id: &str,
    allow_prefer: bool,
) -> R<Value> {
    let label = format!("{step_label}.units[{index}]");
    if !raw.is_object() {
        return fail(format!("{label} must be a non-null object"));
    }
    // `u.template && typeof u.template === 'object'`: an array is an object there too.
    let nested = raw
        .get("template")
        .filter(|t| t.is_object() || t.is_array());
    let template = nested.unwrap_or(raw);
    // A unit's tier is a registered definition's recommendation (a units file is refused it by the checked
    // validation).
    let unit_allow: &[&str] = if nested.is_none() { &["tier"] } else { &[] };
    reject_infra_fields(raw, &label, unit_allow, "")?;
    let template_allow: &[&str] = if allow_prefer {
        &["prefer", "tier"]
    } else {
        &["tier"]
    };
    reject_infra_fields(template, &format!("{label}.template"), template_allow, "")?;
    let id = text_of(raw.get("id")).unwrap_or_else(|| format!("{step_id}-u{}", index + 1));
    let template = normalize_template(template, &label, allow_prefer)?;
    let depends_on: Vec<Value> = match raw.get("dependsOn").and_then(Value::as_array) {
        Some(list) => list
            .iter()
            .map(|d| js::trim(&js::text(Some(d))).to_string())
            .filter(|d| !d.is_empty())
            .map(Value::String)
            .collect(),
        None => Vec::new(),
    };
    let mut out = Map::new();
    out.insert("id".into(), Value::String(id));
    out.insert("template".into(), template);
    out.insert("dependsOn".into(), Value::Array(depends_on));
    Ok(Value::Object(out))
}

fn normalize_step(
    raw: &Value,
    index: usize,
    workflow_id: &str,
    step_ids: &mut Vec<String>,
    allow_prefer: bool,
) -> R<Value> {
    let label = format!("Workflow \"{workflow_id}\" steps[{index}]");
    if !raw.is_object() {
        return fail(format!("{label} must be a non-null object"));
    }
    let shown_id = if js::truthy(raw.get("id")) {
        js::text(raw.get("id"))
    } else {
        index.to_string()
    };
    reject_infra_fields(raw, &format!("{label} (id: \"{shown_id}\")"), &[], "")?;
    let Some(id) = text_of(raw.get("id")) else {
        return fail(format!("{label} requires a non-empty string \"id\""));
    };
    if step_ids.contains(&id) {
        return fail(format!("{label} has duplicate step id \"{id}\""));
    }
    step_ids.push(id.clone());
    let mut depends_on = Vec::new();
    if let Some(list) = raw.get("dependsOn").and_then(Value::as_array) {
        for (d, dep) in list.iter().enumerate() {
            match text_of(Some(dep)) {
                Some(dep) => depends_on.push(Value::String(dep)),
                None => return fail(format!("{label}.dependsOn[{d}] must be a non-empty string")),
            }
        }
    }
    match raw.get("kind") {
        None | Some(Value::Null) => {}
        Some(Value::String(kind)) if kind == "standard" => {}
        Some(Value::String(kind)) if kind == "integrate" => {
            return fail(format!("{label} kind \"integrate\" is no longer a Playbook step kind: a unit's branch is merged at the approve door, not by the Playbook"));
        }
        Some(kind) => {
            return fail(format!(
                "{label} unknown kind {}, the only step kind is \"standard\"",
                js::json(kind)
            ))
        }
    }
    if raw.get("target").is_some_and(|t| !t.is_null()) {
        return fail(format!("{label} \"target\" is not a Playbook step field: a unit's branch is merged at the approve door, not by the Playbook"));
    }
    let gate = normalize_gate(raw.get("gate"), &label)?;
    let machine = normalize_work_step_fields(raw, &label)?;
    let units = match raw.get("units").and_then(Value::as_array) {
        Some(list) => list
            .iter()
            .enumerate()
            .map(|(u, unit)| normalize_unit(unit, u, &label, &id, allow_prefer))
            .collect::<R<Vec<_>>>()?,
        None => Vec::new(),
    };
    let mut out = Map::new();
    let title = match raw.get("title") {
        Some(Value::String(title)) => js::trim(title).to_string(),
        _ => id.clone(),
    };
    out.insert("id".into(), Value::String(id));
    out.insert("title".into(), Value::String(title));
    out.insert("dependsOn".into(), Value::Array(depends_on));
    if let Some(phase) = machine.phase.filter(|p| js::truthy(Some(p))) {
        out.insert("phase".into(), phase);
    }
    if let Some(skill) = machine.skill {
        out.insert("skill".into(), Value::String(skill));
    }
    out.insert("operations".into(), Value::Array(machine.operations));
    out.insert("gate".into(), gate);
    out.insert("units".into(), Value::Array(units));
    Ok(Value::Object(out))
}

fn ids_of(steps: &[Value]) -> Vec<&str> {
    steps
        .iter()
        .map(|s| s["id"].as_str().unwrap_or_default())
        .collect()
}

fn str_list(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Declared steps must exist, not wait on themselves or in a loop; a unit's `inputs` name steps its step builds on.
fn check_step_refs(workflow_id: &str, steps: &[Value]) -> R<()> {
    let step_ids = ids_of(steps);
    for step in steps {
        let id = step["id"].as_str().unwrap_or_default();
        for dep in str_list(&step["dependsOn"]) {
            if !step_ids.contains(&dep) {
                return fail(format!(
                    "Workflow \"{workflow_id}\" step \"{id}\" depends on undeclared step \"{dep}\""
                ));
            }
            if dep == id {
                return fail(format!(
                    "Workflow \"{workflow_id}\" step \"{id}\" cannot depend on itself"
                ));
            }
        }
    }
    let (_, stuck) = dependency_order(steps);
    if !stuck.is_empty() {
        let names: Vec<String> = stuck
            .iter()
            .map(|s| format!("\"{}\"", s["id"].as_str().unwrap_or_default()))
            .collect();
        return fail(format!(
            "Workflow \"{workflow_id}\" steps {} wait on each other",
            names.join(", ")
        ));
    }
    let built_on = |step_id: &str| -> HashSet<String> {
        let mut seen = HashSet::new();
        let mut stack = vec![step_id.to_string()];
        while let Some(current) = stack.pop() {
            let Some(step) = steps.iter().find(|s| s["id"] == current.as_str()) else {
                continue;
            };
            for dep in str_list(&step["dependsOn"]) {
                if seen.insert(dep.to_string()) {
                    stack.push(dep.to_string());
                }
            }
        }
        seen
    };
    for step in steps {
        let id = step["id"].as_str().unwrap_or_default();
        let earlier = built_on(id);
        for unit in step["units"].as_array().into_iter().flatten() {
            let unit_id = unit["id"].as_str().unwrap_or_default();
            let inputs = unit["template"]["inputs"].as_array();
            for (i, entry) in inputs.into_iter().flatten().enumerate() {
                let named = entry["step"].as_str().unwrap_or_default();
                let at = format!(
                    "Workflow \"{workflow_id}\" step \"{id}\" unit \"{unit_id}\" inputs[{i}]"
                );
                if !step_ids.contains(&named) {
                    return fail(format!("{at} names undeclared step \"{named}\""));
                }
                if !earlier.contains(named) {
                    return fail(format!("{at} names step \"{named}\", which this step does not depend on (directly or not)"));
                }
            }
        }
    }
    Ok(())
}

/// Validate a Workflow definition: the normalized definition with its `guide` model, or the refusal that names the
/// first field it does not accept.
pub fn validate_workflow(raw: &Value, source: Source) -> R<Value> {
    if !is_object(Some(raw)) {
        return fail("Workflow definition must be a non-null object");
    }
    let shown = if js::truthy(raw.get("id")) {
        js::text(raw.get("id"))
    } else {
        "unnamed".to_string()
    };
    reject_infra_fields(
        raw,
        &format!("Workflow definition \"{shown}\""),
        &[],
        ": Workflow is non-infrastructure",
    )?;
    let Some(id) = text_of(raw.get("id")) else {
        return fail("Workflow definition requires a non-empty string \"id\"");
    };
    let Some(raw_steps) = raw
        .get("steps")
        .and_then(Value::as_array)
        .filter(|s| !s.is_empty())
    else {
        return fail(format!(
            "Workflow \"{id}\" must declare a non-empty \"steps\" array"
        ));
    };
    let mut step_ids = Vec::new();
    let allow_prefer = source == Source::UnitsFile;
    let steps = raw_steps
        .iter()
        .enumerate()
        .map(|(i, s)| normalize_step(s, i, &id, &mut step_ids, allow_prefer))
        .collect::<R<Vec<_>>>()?;
    check_step_refs(&id, &steps)?;
    let transitions = normalize_transitions(raw.get("transitions"), &id, &step_ids)?;
    let aliases = normalize_aliases(raw.get("aliases"), &id, &step_ids)?;
    let status_skills = normalize_status_skills(raw.get("statusSkills"), &id)?;
    let guide = guide::normalize_guide(raw, &id, &steps).map_err(|error| {
        DefinitionError::new(
            ErrorClass::Definition,
            format!("Workflow \"{id}\" guide: {}", error.message),
        )
    })?;
    let chaining = normalize_chaining(raw, &id)?;
    let text_or = |key: &str, default: &str| match raw.get(key) {
        Some(Value::String(text)) => js::trim(text).to_string(),
        _ => default.to_string(),
    };
    let mut out = Map::new();
    out.insert("id".into(), Value::String(id.clone()));
    out.insert("title".into(), Value::String(text_or("title", &id)));
    out.insert(
        "description".into(),
        Value::String(text_or("description", "")),
    );
    out.insert("steps".into(), Value::Array(steps));
    out.insert("transitions".into(), Value::Array(transitions));
    out.insert("aliases".into(), Value::Object(aliases));
    out.insert("statusSkills".into(), Value::Object(status_skills));
    out.insert("guide".into(), guide);
    out.extend(chaining);
    Ok(Value::Object(out))
}

// ---- Chaining by declared artifacts ----
// A workflow that is one hop of an item's chain declares what it takes in (`input`), what it puts out (`output`) and
// who runs it (`runner`), and when it needs a person (`person`). The keys are optional and written only when present, so a workflow without them normalizes
// to the same JSON and the same digest as before.

/// `{ artifact, status }` with both non-empty, plus `stage` (a root stage) when `with_stage`.
fn normalize_artifact(raw: &Value, label: &str, with_stage: bool) -> R<Value> {
    let Some(map) = object(raw) else {
        return fail(format!(
            "{label} must be an object like {{ artifact, status }}"
        ));
    };
    let allowed: &[&str] = if with_stage {
        &["artifact", "status", "stage"]
    } else {
        &["artifact", "status"]
    };
    if let Some(key) = map.keys().find(|k| !allowed.contains(&k.as_str())) {
        return fail(format!(
            "{label} has unknown key \"{key}\" (allowed: {})",
            allowed.join(", ")
        ));
    }
    let mut out = Map::new();
    for key in ["artifact", "status"] {
        let Some(value) = text_of(map.get(key)) else {
            return fail(format!("{label}.{key} must be a non-empty string"));
        };
        out.insert(key.into(), Value::String(value));
    }
    if with_stage {
        let stage = map.get("stage").and_then(Value::as_str);
        let Some(stage) = stage.filter(|s| root_stage_position(s).is_some()) else {
            return fail(format!(
                "{label}.stage must be the root stage the workflow enters, one of [{}]",
                root_stages().join(", ")
            ));
        };
        out.insert("stage".into(), Value::String(stage.into()));
    }
    Ok(Value::Object(out))
}

fn normalize_output(raw: &Value, label: &str) -> R<Value> {
    let Some(list) = raw.as_array().filter(|l| !l.is_empty()) else {
        return fail(format!(
            "{label} must be a non-empty array of {{ artifact, status }} or {{ items: {DISCOVERED_ITEMS} }}"
        ));
    };
    let mut out = Vec::new();
    for (i, entry) in list.iter().enumerate() {
        let at = format!("{label}[{i}]");
        if let Some(items) = entry.get("items") {
            if items.as_str() != Some(DISCOVERED_ITEMS)
                || entry.as_object().is_some_and(|m| m.len() != 1)
            {
                return fail(format!(
                    "{at} puts out new items only as {{ items: {DISCOVERED_ITEMS} }}"
                ));
            }
            out.push(serde_json::json!({ "items": DISCOVERED_ITEMS }));
        } else {
            out.push(normalize_artifact(entry, &at, false)?);
        }
    }
    Ok(Value::Array(out))
}

fn normalize_runner(raw: &Value, label: &str) -> R<Value> {
    if !raw.is_object() {
        return fail(format!("{label} must be an object like {{ kind, ref }}"));
    }
    reject_infra_fields(
        raw,
        label,
        &[],
        ": a runner names a role or the case engine, never infrastructure",
    )?;
    let kind = raw.get("kind").and_then(Value::as_str);
    let Some(kind) = kind.filter(|k| RUNNER_KINDS.contains(k)) else {
        return fail(format!(
            "{label}.kind must be one of [{}]",
            joined(&RUNNER_KINDS)
        ));
    };
    let Some(reference) = text_of(raw.get("ref")) else {
        return fail(format!(
            "{label}.ref must be a non-empty string (the head role, or the capability a case runs)"
        ));
    };
    let mut out = Map::new();
    out.insert("kind".into(), Value::String(kind.into()));
    out.insert("ref".into(), Value::String(reference));
    if let Some(rounds) = raw.get("maxRounds") {
        if !js::integer(rounds).is_some_and(|n| n >= 0.0) {
            return fail(format!("{label}.maxRounds must be a non-negative integer"));
        }
        out.insert("maxRounds".into(), rounds.clone());
    }
    if let Some(key) = raw.as_object().and_then(|m| {
        m.keys()
            .find(|k| !["kind", "ref", "maxRounds"].contains(&k.as_str()))
    }) {
        return fail(format!(
            "{label} has unknown key \"{key}\" (allowed: kind, ref, maxRounds)"
        ));
    }
    Ok(Value::Object(out))
}

/// A directory a `new:` entry may name: relative, written out, outside `.fgos`.
fn plain_directory(directory: &str) -> bool {
    !directory.contains(['\\', '\0', '*', '?', '['])
        && directory
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".." | ".fgos") && part.trim() == part)
}

/// `land: { scope: [...] }`: what the branch of the workflow's runner may land.
fn normalize_land(raw: &Value, label: &str) -> R<Value> {
    let entries = object(raw)
        .filter(|map| map.keys().all(|key| key == "scope"))
        .and_then(|map| map.get("scope"))
        .and_then(Value::as_array)
        .filter(|list| !list.is_empty());
    let Some(entries) = entries else {
        return fail(format!(
            "{label} must be an object like {{ scope: [own, \"new:<directory>\"] }} with a non-empty list"
        ));
    };
    for entry in entries {
        let known = entry.as_str().is_some_and(|word| {
            word == OWN || word.strip_prefix(NEW_UNDER).is_some_and(plain_directory)
        });
        if !known {
            return fail(format!(
                "{label}.scope entry {} must be \"{OWN}\" or \"{NEW_UNDER}<plain relative directory>\" outside .fgos",
                js::json(entry)
            ));
        }
    }
    Ok(serde_json::json!({ "scope": entries }))
}

/// The declared `input`, `output`, `runner`, `person` and `land` of a workflow, in that order, only those present.
fn normalize_chaining(raw: &Value, workflow_id: &str) -> R<Vec<(String, Value)>> {
    let label = |key: &str| format!("Workflow \"{workflow_id}\" {key}");
    let mut out = Vec::new();
    if let Some(input) = raw.get("input") {
        out.push((
            "input".into(),
            normalize_artifact(input, &label("input"), true)?,
        ));
    }
    if let Some(output) = raw.get("output") {
        out.push(("output".into(), normalize_output(output, &label("output"))?));
    }
    if let Some(runner) = raw.get("runner") {
        out.push(("runner".into(), normalize_runner(runner, &label("runner"))?));
    }
    if let Some(person) = raw.get("person") {
        let Some(person) = person.as_str().filter(|p| PERSON_KINDS.contains(p)) else {
            return fail(format!(
                "{} must be one of [{}]",
                label("person"),
                joined(&PERSON_KINDS)
            ));
        };
        out.push(("person".into(), Value::String(person.into())));
    }
    if let Some(land) = raw.get("land") {
        out.push(("land".into(), normalize_land(land, &label("land"))?));
    }
    Ok(out)
}

// ---- Work step machine ----
// What follows serves the Work step machine's fields (`phase`, `skill`, `operations`, `transitions`, `aliases`,
// `statusSkills`): a file that carries them is refused or accepted as before; the guide and the Playbook read none.

struct WorkStepFields {
    phase: Option<Value>,
    skill: Option<String>,
    operations: Vec<Value>,
}

fn normalize_operation(raw: &Value, label: &str) -> R<Value> {
    if !raw.is_object() {
        return fail(format!("{label} must be a non-null object"));
    }
    let Some(id) = text_of(raw.get("id")) else {
        return fail(format!("{label} requires a non-empty string \"id\""));
    };
    reject_infra_fields(raw, label, &[], "")?;
    let dispatch = raw.get("dispatch");
    if let Some(dispatch) = dispatch {
        if !dispatch
            .as_str()
            .is_some_and(|d| VALID_OPERATION_DISPATCH.contains(&d))
        {
            return fail(format!(
                "{label} invalid dispatch \"{}\", must be one of [{}]",
                js::text(Some(dispatch)),
                joined(&VALID_OPERATION_DISPATCH)
            ));
        }
    }
    let skills = raw.get("skills");
    if let Some(skills) = skills {
        if !skills
            .as_array()
            .is_some_and(|list| list.iter().all(|s| is_text(Some(s))))
        {
            return fail(format!(
                "{label}.skills must be an array of non-empty strings"
            ));
        }
    }
    let policy = match raw.get("policy") {
        None => None,
        Some(policy) if policy.is_object() => {
            reject_infra_fields(policy, &format!("{label}.policy"), &[], "")?;
            Some(policy.clone())
        }
        Some(_) => return fail(format!("{label}.policy must be an object")),
    };
    let mut out = Map::new();
    out.insert("id".into(), Value::String(id.clone()));
    if raw.get("primary") == Some(&Value::Bool(true)) {
        out.insert("primary".into(), Value::Bool(true));
    }
    out.insert(
        "taskSpec".into(),
        Value::String(text_of(raw.get("taskSpec")).unwrap_or(id)),
    );
    for key in ["role", "reason"] {
        if let Some(text) = text_of(raw.get(key)) {
            out.insert(key.into(), Value::String(text));
        }
    }
    if let Some(dispatch) = dispatch.filter(|d| js::truthy(Some(d))) {
        out.insert("dispatch".into(), dispatch.clone());
    }
    if let Some(list) = skills.and_then(Value::as_array) {
        out.insert(
            "skills".into(),
            Value::Array(
                list.iter()
                    .map(|s| Value::String(trimmed(Some(s)).unwrap_or_default()))
                    .collect(),
            ),
        );
    }
    if let Some(policy) = policy {
        out.insert("policy".into(), policy);
    }
    Ok(Value::Object(out))
}

/// A step's coarse `phase`, its `skill`, and its `operations`.
fn normalize_work_step_fields(raw: &Value, label: &str) -> R<WorkStepFields> {
    let phase = raw.get("phase");
    if let Some(phase) = phase {
        if phase.as_str().and_then(root_stage_position).is_none() {
            return fail(format!(
                "{label} unknown phase \"{}\", must be one of [{}]",
                js::text(Some(phase)),
                root_stages().join(", ")
            ));
        }
    }
    let mut operations: Vec<Value> = Vec::new();
    if let Some(list) = raw.get("operations") {
        let Some(list) = list.as_array() else {
            return fail(format!("{label}.operations must be an array"));
        };
        for (o, raw_op) in list.iter().enumerate() {
            let op = normalize_operation(raw_op, &format!("{label}.operations[{o}]"))?;
            if operations.iter().any(|known| known["id"] == op["id"]) {
                return fail(format!(
                    "{label}.operations has duplicate operation id \"{}\"",
                    op["id"].as_str().unwrap_or_default()
                ));
            }
            operations.push(op);
        }
    }
    Ok(WorkStepFields {
        phase: phase.cloned(),
        skill: text_of(raw.get("skill")),
        operations,
    })
}

fn normalize_transitions(
    raw: Option<&Value>,
    workflow_id: &str,
    step_ids: &[String],
) -> R<Vec<Value>> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let Some(list) = raw.as_array() else {
        return fail(format!(
            "Workflow \"{workflow_id}\" transitions must be an array"
        ));
    };
    let declared = |v: Option<&Value>| {
        v.and_then(Value::as_str)
            .is_some_and(|s| step_ids.iter().any(|id| id == s))
    };
    list.iter()
        .enumerate()
        .map(|(t, transition)| {
            // `typeof t === 'object'` admits an array, whose `from` and `to` are absent and fail the same test.
            if !(declared(transition.get("from")) && declared(transition.get("to"))) {
                return fail(format!("Workflow \"{workflow_id}\" transitions[{t}] must name declared steps in \"from\" and \"to\""));
            }
            let mut out = Map::new();
            out.insert("from".into(), transition["from"].clone());
            out.insert("to".into(), transition["to"].clone());
            Ok(Value::Object(out))
        })
        .collect()
}

/// Names an older record may carry for a step that now has a different id.
fn normalize_aliases(
    raw: Option<&Value>,
    workflow_id: &str,
    step_ids: &[String],
) -> R<Map<String, Value>> {
    let Some(raw) = raw else {
        return Ok(Map::new());
    };
    let Some(map) = raw.as_object() else {
        return fail(format!(
            "Workflow \"{workflow_id}\" aliases must be an object of oldName -> stepId"
        ));
    };
    let mut aliases = Map::new();
    for (old_name, target) in map {
        if !target
            .as_str()
            .is_some_and(|t| step_ids.iter().any(|id| id == t))
        {
            return fail(format!(
                "Workflow \"{workflow_id}\" alias \"{old_name}\" points at undeclared step \"{}\"",
                js::text(Some(target))
            ));
        }
        aliases.insert(old_name.clone(), target.clone());
    }
    Ok(aliases)
}

/// The skill and task spec a Work status (not a step) is handled by, e.g. retrospective.
fn normalize_status_skills(raw: Option<&Value>, workflow_id: &str) -> R<Map<String, Value>> {
    let Some(raw) = raw else {
        return Ok(Map::new());
    };
    let Some(map) = raw.as_object() else {
        return fail(format!("Workflow \"{workflow_id}\" statusSkills must be an object of status -> {{ skill, taskSpec }}"));
    };
    let mut out = Map::new();
    for (status, entry) in map {
        let Some(skill) = text_of(entry.get("skill")) else {
            return fail(format!(
                "Workflow \"{workflow_id}\" statusSkills.{status} requires a non-empty \"skill\""
            ));
        };
        let mut row = Map::new();
        row.insert("skill".into(), Value::String(skill));
        if let Some(task_spec) = text_of(entry.get("taskSpec")) {
            row.insert("taskSpec".into(), Value::String(task_spec));
        }
        out.insert(status.clone(), Value::Object(row));
    }
    Ok(out)
}

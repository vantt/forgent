//! A units file (`fgos workflow start --units <file>`) as the one-off Workflow it stands for: one step per Unit, the
//! Unit's `dependsOn` as the step's, so units run in dependency order and each later unit is handed the reports of
//! the ones it builds on.

use std::path::{Component, Path, PathBuf};

use serde_json::{json, Map, Value};

use fgos_execution::hosts::CrateUnitHost;
use fgos_execution::seat_resolver::assert_no_unit_tier;
use fgos_execution::unit::validate_unit;

use super::checked::validate_workflow_checked;
use super::validate::Source;
use super::{text_of, DefinitionError, Result};

/// `path.resolve`: absolute, with `.` and `..` read lexically.
pub(crate) fn resolve(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// A unit id names its step and its branch (`wf/<run>/<id>`), so it must be a safe branch segment.
fn branch_safe(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && !id.contains("..")
        && !id.ends_with(".lock")
        && !id.ends_with('.')
}

/// `path.basename(file, path.extname(file))`: the file name without its last extension (a leading dot is no
/// extension).
fn stem(file_name: &str) -> &str {
    match file_name.rfind('.') {
        Some(dot) if dot > 0 => &file_name[..dot],
        _ => file_name,
    }
}

/// The one-line reason a YAML text is refused, as Node's YAML door words it: `<file>: <rule> (line L, column C)`.
pub(crate) fn yaml_refusal_text(refusal: &fgos_yaml_doc::Refusal, file: &str) -> String {
    format!("{file}: {}{}", refusal.rule, position(refusal))
}

fn position(refusal: &fgos_yaml_doc::Refusal) -> String {
    match (refusal.line, refusal.column) {
        (Some(line), Some(column)) => format!(" (line {line}, column {column})"),
        _ => String::new(),
    }
}

/// `describeYamlError`: the rule with spaces and the 1-based position, as the doctor names a file it cannot parse.
pub(crate) fn describe_yaml_refusal(refusal: &fgos_yaml_doc::Refusal) -> String {
    format!("{}{}", refusal.rule.replace('-', " "), position(refusal))
}

/// A YAML (or JSON) text as the value it means, through the one YAML door with the tool profile.
pub(crate) fn parse_yaml(
    text: &str,
    file: &str,
) -> std::result::Result<Value, fgos_yaml_doc::Refusal> {
    let document = fgos_yaml_doc::parse(text.as_bytes(), fgos_yaml_doc::Profile::Tool, file)?;
    Ok(document.value().to_json())
}

fn config(message: impl Into<String>) -> DefinitionError {
    DefinitionError::config(message)
}

/// The Unit fields a workflow unit carries, in the order Node writes its template.
fn template_of(unit: &Value) -> Value {
    let mut template = Map::new();
    template.insert("capability".into(), unit["capability"].clone());
    template.insert("objective".into(), unit["objective"].clone());
    for key in ["pattern", "rigor"] {
        if let Some(value) = unit.get(key) {
            template.insert(key.into(), value.clone());
        }
    }
    template.insert("writes".into(), unit["writes"].clone());
    for key in [
        "persona",
        "seats",
        "prefer",
        "timeoutMs",
        "verify",
        "skills",
        "plan",
    ] {
        if let Some(value) = unit.get(key) {
            template.insert(key.into(), value.clone());
        }
    }
    template.insert("contextRefs".into(), unit["inputs"].clone());
    if let Some(options) = unit.get("stanceOptions") {
        template.insert("stanceOptions".into(), options.clone());
    }
    for flag in ["anonymizeInputs", "blind"] {
        if unit.get(flag) == Some(&Value::Bool(true)) {
            template.insert(flag.into(), Value::Bool(true));
        }
    }
    Value::Object(template)
}

/// Read a units file and build the Workflow it stands for, id `units/<id or file stem>`.
///
/// The file is YAML or JSON: `{ id?, title?, units: [Unit, ...] }` or a bare list of Units. Every Unit passes the
/// Unit contract first; only the Unit fields a workflow unit carries are copied, so a field the data says about
/// itself has no effect, and the source that lets a template keep `prefer` is given here, never read from the file.
pub fn translate_units_to_workflow(units_path: &Path) -> Result<Value> {
    let resolved = resolve(units_path);
    let shown = resolved.display().to_string();
    let text = std::fs::read_to_string(&resolved)
        .map_err(|error| config(format!("units file not readable at \"{shown}\": {error}")))?;
    let doc = parse_yaml(&text, &shown).map_err(|refusal| {
        config(format!(
            "units file \"{shown}\" is neither YAML nor JSON: {}",
            yaml_refusal_text(&refusal, &shown)
        ))
    })?;
    let raw_units = match &doc {
        Value::Array(list) => Some(list),
        other => other.get("units").and_then(Value::as_array),
    };
    let Some(raw_units) = raw_units.filter(|list| !list.is_empty()) else {
        return Err(config(format!("units file \"{shown}\" must hold at least one unit: {{ units: [...] }} or a list of units")));
    };

    let mut seen: Vec<String> = Vec::new();
    let mut steps = Vec::new();
    for (i, raw) in raw_units.iter().enumerate() {
        assert_no_unit_tier(raw, "a units file")
            .map_err(|error| config(format!("units[{i}]: {}", error.message)))?;
        let unit = validate_unit(raw, &CrateUnitHost)
            .map_err(|error| config(format!("units[{i}]: {}", error.message)))?
            .to_json();
        let id = unit["id"].as_str().unwrap_or_default().to_string();
        if seen.contains(&id) {
            return Err(config(format!("units[{i}] has duplicate unit id \"{id}\"")));
        }
        if !branch_safe(&id) {
            return Err(config(format!("units[{i}] unit id \"{id}\" must be letters, digits, \".\", \"_\" or \"-\", starting with a letter or digit (it names the unit's branch)")));
        }
        seen.push(id.clone());
        if unit.get("syncBase").is_some() {
            return Err(config(format!("units[{i}] \"{id}\": syncBase is not carried by a workflow unit (its worktree starts from its dependency's branch); run that unit with fgos run --unit")));
        }
        if unit["expectedOutputs"]
            .as_array()
            .is_some_and(|o| !o.is_empty())
        {
            return Err(config(format!("units[{i}] \"{id}\": expectedOutputs is not carried by a workflow unit; state it in the objective")));
        }
        steps.push(json!({
            "id": id,
            "title": id,
            "dependsOn": unit["dependsOn"].clone(),
            "units": [{ "id": id, "template": template_of(&unit) }],
        }));
    }

    let file_name = resolved
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = text_of(doc.get("id")).unwrap_or_else(|| stem(&file_name).to_string());
    let id = format!("units/{name}");
    let title = text_of(doc.get("title")).unwrap_or_else(|| id.clone());
    let workflow = json!({
        "id": id,
        "title": title,
        "description": format!("Workflow built from units file {file_name}"),
        "steps": steps,
    });
    validate_workflow_checked(&workflow, Source::UnitsFile)
}

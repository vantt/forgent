//! The one Workflow a follower reads: the definition in force for an id, joined to the route rows that lead to it
//! and leave it, as data ([`show_workflow`]) and as compact text ([`render`]). Read-only; it never answers more than
//! the one Workflow.

use std::fs;
use std::path::Path;

use serde_json::{json, Map, Value};

use super::catalog::{
    load_workflow, route_table, workflow_catalog, CatalogEntry, RootLabel, ANY_WORK_TYPE, ON_INTENT,
};
use super::compile::{hex_sha256, read_compiled, relative, CompiledFile, COMPILE_COMMAND};
use super::units::{parse_yaml, resolve};
use super::Result;

/// The definition `id` names, with its route rows and a warning for each source the form in force is behind. An
/// unknown id is refused with the known ids.
pub fn show_workflow(id: &str, project_root: Option<&Path>, payload_root: &Path) -> Result<Value> {
    let entry = load_workflow(id, project_root, payload_root)?;
    let root = match (entry.source.root, project_root) {
        (RootLabel::Project, Some(project)) => project,
        _ => payload_root,
    };
    let mut warnings = Vec::new();
    stale_sources(root, &entry, &mut warnings);
    let catalog = workflow_catalog(project_root, payload_root, None)?;
    let routes = routes(project_root, payload_root, &entry, &catalog, &mut warnings);
    let definition = match entry.source.root {
        RootLabel::Project => "project",
        RootLabel::Payload => "release",
    };
    let file = relative(root, &entry.source.source_path);
    Ok(json!({
        "id": entry.id,
        "definition": definition,
        "file": file,
        "overridesRelease": entry.overrides_shipped && resolve(root) != resolve(payload_root),
        "workflow": entry.workflow,
        "declared": {
            "input": entry.raw.get("input"),
            "output": entry.raw.get("output"),
            "runner": entry.raw.get("runner"),
            "person": entry.raw.get("person"),
        },
        "routes": routes,
        "warnings": warnings,
    }))
}

/// The directory of the unit that holds `entry` under its root.
fn unit_dir(root: &Path, entry: &CatalogEntry) -> std::path::PathBuf {
    match &entry.source.owning_domain {
        Some(domain) => root.join("domains").join(domain),
        None => root.join("core"),
    }
}

/// A source edited after its compile; a release that ships no sources has nothing to compare.
fn stale_sources(root: &Path, entry: &CatalogEntry, warnings: &mut Vec<String>) {
    let dir = unit_dir(root, entry);
    let CompiledFile::Compiled(doc) = read_compiled(&dir) else {
        return;
    };
    let path = &entry.source.source_path;
    let recorded = doc["sources"]
        .as_object()
        .into_iter()
        .flatten()
        .find(|(_, s)| s["path"].as_str().is_some_and(|p| root.join(p) == *path))
        .and_then(|(_, s)| s["sha256"].as_str());
    let edited = fs::read(path)
        .ok()
        .is_some_and(|bytes| recorded != Some(hex_sha256(&bytes).as_str()));
    let registry = dir.join("registry.yaml");
    let routed = fs::read_to_string(&registry)
        .ok()
        .and_then(|text| parse_yaml(&text, "registry.yaml").ok())
        .is_some_and(|now| {
            let now = if now.is_null() { json!({}) } else { now };
            doc["registry"] != now
        });
    for (stale, file) in [(edited, path.as_path()), (routed, registry.as_path())] {
        if stale {
            let shown = relative(root, file);
            warnings.push(format!(
                "{shown} was edited and not compiled: this is the form in force, without the edit (`{COMPILE_COMMAND}`)"
            ));
        }
    }
}

/// The rows of the owning domain's route table that name `entry` (`to`), and the rows keyed by what it puts out
/// (`from`).
fn routes(
    project_root: Option<&Path>,
    payload_root: &Path,
    entry: &CatalogEntry,
    catalog: &[CatalogEntry],
    warnings: &mut Vec<String>,
) -> Value {
    let none = json!({ "to": [], "from": [] });
    let Some(domain) = &entry.source.owning_domain else {
        return none;
    };
    let Some(dir) = project_root
        .into_iter()
        .chain([payload_root])
        .map(|root| root.join("domains").join(domain))
        .find(|dir| dir.join("registry.yaml").is_file() || dir.join("compiled.json").is_file())
    else {
        return none;
    };
    let table = match route_table(&dir, catalog) {
        Ok(table) => table,
        Err(error) => {
            warnings.push(format!("the route table cannot be read: {}", error.message));
            return none;
        }
    };
    let outputs: Vec<String> = entry
        .raw
        .get("output")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|o| {
            Some(format!(
                "{}:{}",
                o["artifact"].as_str()?,
                o["status"].as_str()?
            ))
        })
        .collect();
    let (mut to, mut from) = (Vec::new(), Vec::new());
    let work_types = table.as_object().into_iter().flatten();
    for (work_type, rows) in work_types.filter(|(name, _)| *name != ON_INTENT) {
        for (key, row) in rows.as_object().into_iter().flatten() {
            let mut found = row.as_object().cloned().unwrap_or_else(Map::new);
            found.insert("workType".into(), json!(work_type));
            found.insert("at".into(), json!(key));
            if ["should", "mayInstead"]
                .iter()
                .any(|k| texts(&row[*k]).contains(&entry.id.as_str()))
            {
                to.push(Value::Object(found.clone()));
            }
            if outputs.contains(key) {
                from.push(Value::Object(found));
            }
        }
    }
    json!({ "to": to, "from": from })
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn texts(value: &Value) -> Vec<&str> {
    list(value).iter().filter_map(Value::as_str).collect()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn joined(value: &Value) -> String {
    texts(value).join(", ")
}

/// `key value` of each member of an object, in its order; a list reads as its items.
fn pairs(value: &Value) -> String {
    let scalar = |v: &Value| match v {
        Value::String(s) => s.clone(),
        Value::Array(_) => joined(v),
        other => other.to_string(),
    };
    value
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| !v.is_null())
        .map(|(k, v)| format!("{k} {}", scalar(v)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `a:b` of an artifact, with its stage.
fn artifact(value: &Value) -> String {
    let mut out = match value["artifact"].as_str() {
        Some(artifact) => format!("{artifact}:{}", text(&value["status"])),
        None => pairs(value),
    };
    if let Some(stage) = value["stage"].as_str() {
        out.push_str(&format!(" (stage {stage})"));
    }
    out
}

fn section(out: &mut Vec<String>, title: &str, lines: Vec<String>) {
    if !lines.is_empty() {
        out.push(format!("{title}:"));
        out.extend(lines.into_iter().map(|line| format!("  {line}")));
    }
}

/// `should X [may Y] (reason)` of a decision or route row.
fn choice(row: &Value) -> String {
    let mut parts = Vec::new();
    for (word, key) in [("should", "should"), ("may instead", "mayInstead")] {
        let routes = joined(&row[key]);
        if !routes.is_empty() {
            parts.push(format!("{word} {routes}"));
        }
    }
    if row["listedRoutesOnly"] == Value::Bool(true) {
        parts.push("listed routes only".into());
    }
    if let Some(gate) = row.get("gate").filter(|g| !g.is_null()) {
        let gate = gate.as_str().map_or_else(|| pairs(gate), str::to_string);
        parts.push(format!("gate {gate}"));
    }
    let mut out = parts.join("; ");
    if let Some(reason) = row["reason"].as_str() {
        out.push_str(&format!(" ({reason})"));
    }
    out
}

/// The operation an activity names, with its step's skill standing in when it names none.
fn operation<'a>(workflow: &'a Value, activity: &Value) -> Option<&'a Value> {
    let (step, id) = text(&activity["operation"]).split_once('/')?;
    list(&workflow["steps"])
        .iter()
        .filter(|s| s["id"] == step)
        .flat_map(|s| list(&s["operations"]))
        .find(|o| o["id"] == id)
}

fn activity_line(workflow: &Value, activity: &Value) -> String {
    let id = text(&activity["id"]);
    let mut parts = Vec::new();
    if let Some(op) = operation(workflow, activity) {
        let mut who = format!("{}, task-spec {}", text(&op["role"]), text(&op["taskSpec"]));
        let skills = joined(&op["skills"]);
        if !skills.is_empty() {
            who.push_str(&format!(", skills {skills}"));
        }
        if let Some(dispatch) = op["dispatch"].as_str() {
            who.push_str(&format!(", dispatch {dispatch}"));
        }
        let policy = pairs(&op["policy"]);
        if !policy.is_empty() {
            who.push_str(&format!(", {policy}"));
        }
        parts.push(who);
    }
    let mut flow = joined(&activity["entry"]);
    if flow.is_empty() {
        flow = "start".into();
    }
    let produces = joined(&activity["produces"]);
    if !produces.is_empty() {
        flow.push_str(&format!(" -> {produces}"));
    }
    parts.push(flow);
    parts.push(format!("effects {}", text(&activity["effects"])));
    if let Some(proof) = activity["proof"].as_str() {
        parts.push(format!("proof {proof}"));
    }
    if let Some(unit) = activity.get("unit").filter(|u| u.is_object()) {
        // A playbook step's activity names its own units, listed under its step.
        if unit.get("step").is_none() {
            parts.push(format!("unit {}", pairs(unit)));
        }
    }
    format!("{id}: {}", parts.join("; "))
}

/// The steps: each one's skill, and for a playbook the units it runs.
fn step_lines(workflow: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for step in list(&workflow["steps"]) {
        let mut line = format!("{}: {}", text(&step["id"]), text(&step["title"]));
        if let Some(skill) = step["skill"].as_str() {
            line.push_str(&format!("; skill {skill}"));
        }
        let after = joined(&step["dependsOn"]);
        if !after.is_empty() {
            line.push_str(&format!("; after {after}"));
        }
        out.push(line);
        for unit in list(&step["units"]) {
            let template = &unit["template"];
            let mut line = format!("  unit {}", text(&unit["id"]));
            for key in ["capability", "pattern", "persona", "taskSpec"] {
                if let Some(value) = template[key].as_str() {
                    line.push_str(&format!("; {key} {value}"));
                }
            }
            out.push(line);
        }
    }
    out
}

/// What [`show_workflow`] answered, as the text a follower reads.
pub fn render(shown: &Value) -> String {
    let workflow = &shown["workflow"];
    let guide = &workflow["guide"];
    let declared = &shown["declared"];
    let mut out = vec![format!(
        "{} — {}",
        text(&shown["id"]),
        text(&workflow["title"])
    )];
    let mut origin = format!(
        "{} definition: {}",
        text(&shown["definition"]),
        text(&shown["file"])
    );
    if shown["overridesRelease"] == Value::Bool(true) {
        origin.push_str(" (wins over the release's)");
    }
    out.push(origin);
    out.extend(
        texts(&shown["warnings"])
            .iter()
            .map(|w| format!("WARNING: {w}")),
    );
    let purpose = guide["purpose"]
        .as_str()
        .unwrap_or_else(|| text(&workflow["description"]));
    if !purpose.is_empty() {
        out.push(format!("purpose: {purpose}"));
    }
    for (work_type, variant) in guide["variants"].as_object().into_iter().flatten() {
        out.push(format!(
            "purpose for a {work_type}: {}",
            text(&variant["purpose"])
        ));
    }
    if !declared["input"].is_null() {
        out.push(format!("input: {}", artifact(&declared["input"])));
    }
    let outputs: Vec<String> = list(&declared["output"]).iter().map(artifact).collect();
    if !outputs.is_empty() {
        out.push(format!("output: {}", outputs.join(", ")));
    }
    if !declared["runner"].is_null() {
        out.push(format!("runner: {}", pairs(&declared["runner"])));
    }
    if let Some(person) = declared["person"].as_str() {
        out.push(format!("person: {person}"));
    }
    section(&mut out, "steps", step_lines(workflow));
    let roles = list(&guide["roles"]).iter().map(pairs).collect();
    section(&mut out, "roles", roles);
    let milestones = list(&guide["milestones"])
        .iter()
        .map(|m| {
            let mut rest = m.as_object().cloned().unwrap_or_default();
            rest.shift_remove("id");
            format!("{}: {}", text(&m["id"]), pairs(&Value::Object(rest)))
                .trim_end_matches([' ', ':'])
                .to_string()
        })
        .collect();
    section(&mut out, "milestones", milestones);
    let activities = list(&guide["activities"])
        .iter()
        .map(|a| activity_line(workflow, a))
        .collect();
    section(&mut out, "activities (entry -> produces)", activities);
    let mut decisions = Vec::new();
    for row in list(&guide["decisions"]) {
        decisions.push(format!("at {}: {}", text(&row["at"]), choice(row)));
        for (work_type, variant) in row["variants"].as_object().into_iter().flatten() {
            decisions.push(format!("  for a {work_type}: {}", choice(variant)));
        }
    }
    section(&mut out, "decisions", decisions);
    let must = list(&guide["must"])
        .iter()
        .map(|m| {
            let subject = m["subject"]
                .as_str()
                .map(|s| format!(" on {s}"))
                .unwrap_or_default();
            format!(
                "{} [{}{subject}]: {}",
                text(&m["id"]),
                text(&m["guard"]),
                text(&m["reason"])
            )
        })
        .collect();
    section(&mut out, "must", must);
    let unenforced = list(&guide["unenforced"]).iter().map(pairs).collect();
    section(&mut out, "not enforced", unenforced);
    let frame = pairs(&guide["frameDefaults"]);
    if !frame.is_empty() {
        out.push(format!("frame: {frame}"));
    }
    let closure = joined(&guide["closure"]);
    if !closure.is_empty() {
        out.push(format!("closure: {closure}"));
    }
    for (title, side) in [("routes to it", "to"), ("routes after it", "from")] {
        let rows = list(&shown["routes"][side])
            .iter()
            .map(|row| {
                let work_type = match text(&row["workType"]) {
                    ANY_WORK_TYPE => String::new(),
                    one => format!(" ({one})"),
                };
                format!("{}{work_type}: {}", text(&row["at"]), choice(row))
            })
            .collect();
        section(&mut out, title, rows);
    }
    out.join("\n") + "\n"
}

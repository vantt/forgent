//! Read helpers over a normalized definition: the dependency order of its steps, a step by id, and the one projection
//! of a unit template into the Unit fields it declares. The Work step machine's helpers (phase, operations, aliases,
//! transitions, status skills) are not here: Work is deleted, not ported; the validator still reads those fields so
//! a file that carries them is refused or accepted exactly as before.

use serde_json::{Map, Value};

/// The id of a node (`{ id, dependsOn }`), empty when it has none.
fn id_of(node: &Value) -> &str {
    node.get("id").and_then(Value::as_str).unwrap_or_default()
}

fn depends_on(node: &Value) -> impl Iterator<Item = &str> {
    node.get("dependsOn")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// `nodes` in an order that respects `dependsOn`, the list's own order otherwise, and the nodes left `stuck` because
/// they wait on each other or on one that does (a cycle the caller names).
pub fn dependency_order(nodes: &[Value]) -> (Vec<&Value>, Vec<&Value>) {
    let mut done: Vec<&str> = Vec::new();
    let mut ordered = Vec::new();
    let mut pending: Vec<&Value> = nodes.iter().collect();
    while !pending.is_empty() {
        let Some(index) = pending
            .iter()
            .position(|node| depends_on(node).all(|dep| done.contains(&dep)))
        else {
            return (ordered, pending);
        };
        let ready = pending.remove(index);
        done.push(id_of(ready));
        ordered.push(ready);
    }
    (ordered, Vec::new())
}

/// The step of `workflow` with id `step_id`.
pub fn step_by_id<'a>(workflow: &'a Value, step_id: &str) -> Option<&'a Value> {
    workflow
        .get("steps")?
        .as_array()?
        .iter()
        .find(|step| step.get("id").and_then(Value::as_str) == Some(step_id))
}

/// The Unit fields a step's unit template declares: the one projection of a template into a Unit, used when a unit
/// starts, by `--seats` and by the doctor when they bind it ahead of a run. The caller adds what only a run knows.
pub fn unit_fields_of_template(template: &Value) -> Map<String, Value> {
    let truthy = |key: &str| fgos_execution::js::truthy(template.get(key));
    let mut out = Map::new();
    if let Some(capability) = template.get("capability") {
        out.insert("capability".into(), capability.clone());
    }
    let pattern = if truthy("pattern") {
        template["pattern"].clone()
    } else {
        Value::String("solo".into())
    };
    out.insert("pattern".into(), pattern);
    if let Some(rigor) = template.get("rigor") {
        out.insert("rigor".into(), rigor.clone());
    }
    let writes = if truthy("writes") {
        template["writes"].clone()
    } else {
        Value::Array(Vec::new())
    };
    out.insert("writes".into(), writes);
    for flag in ["anonymizeInputs", "blind"] {
        if truthy(flag) {
            out.insert(flag.into(), Value::Bool(true));
        }
    }
    for key in ["prefer", "persona", "seats"] {
        if truthy(key) {
            out.insert(key.into(), template[key].clone());
        }
    }
    for key in ["tier", "timeoutMs", "verify", "skills", "taskSpec", "plan"] {
        if let Some(value) = template.get(key) {
            out.insert(key.into(), value.clone());
        }
    }
    out
}

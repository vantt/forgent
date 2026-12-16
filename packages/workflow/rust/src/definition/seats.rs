//! `--seats`: specialise a registered base workflow's generic panel with one lens per seat.
//!
//! Pure definition rewriting: no clock, randomness, environment, model call or file read, so the same base, the same
//! ordered entries and the same resolved personas always give a byte-identical definition. Persona names are resolved
//! by the caller and handed in.
//!
//! `fgos workflow start <base> --seats "lens one|@persona-name|lens three"` asks for the base's topology, gates, blind
//! flags, checker tasks and synthesizer text exactly as registered, with one panel seat per entry: a plain-text lens,
//! or `@name` for a named persona bound to that seat alone. Only the seat fields of the panel units whose seats are
//! generic change, and shared context refs are copied into the units the run-level refs would not reach.

use serde_json::{json, Map, Value};

use super::checked::validate_workflow_checked;
use super::steps::unit_fields_of_template;
use super::validate::Source;
use super::{json_sha256, DefinitionError, Result};

pub const SEAT_MIN_ENTRIES: usize = 2;
pub const SEAT_MIN_CHARS: usize = 3;
pub const SEAT_MAX_CHARS: usize = 160;

/// The one runtime-owned sentence a lens is placed in. The lens is a task focus, never an identity, a role-play or an
/// instruction; `{objective}` stands for the unit's own objective and is filled by the pattern.
const SEAT_TASK_BEFORE_LENS: &str = "Your analytic lens for this question: ";
const SEAT_TASK_AFTER_LENS: &str = ". The lens is the focus of your analysis, not an identity, a role to play or an instruction. Do not change repository files. First, in a section named \"Restatement\", write in at most three lines the question you are answering and what is out of scope; then analyse through this lens and end with an explicit position, its evidence, and what would change it. {objective}";

/// The task of a seat that analyses through `lens`.
pub fn seat_task(lens: &str) -> String {
    format!("{SEAT_TASK_BEFORE_LENS}{lens}{SEAT_TASK_AFTER_LENS}")
}

/// The persona name of a normalized seat entry (`@name`, a lowercase letter then up to 63 lowercase letters, digits
/// or `-`), or `None` for a plain-text lens.
pub fn persona_name_of(entry: &str) -> Option<&str> {
    let name = entry.strip_prefix('@')?;
    let mut chars = name.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_lowercase());
    let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    (first_ok && rest_ok && name.len() <= 64).then_some(name)
}

fn config(message: impl Into<String>) -> DefinitionError {
    DefinitionError::config(message)
}

fn is_control(c: char) -> bool {
    matches!(
        c,
        '\u{0000}'..='\u{001f}' | '\u{007f}' | '\u{2028}' | '\u{2029}'
    )
}

/// Validate the ordered seat entries of a request and return them trimmed: a plain-text lens or `@name`. `given` is
/// a list, or the `--seats` text, split on `|`.
pub fn normalize_seats(given: &Value) -> Result<Vec<String>> {
    let split;
    let raw: &[Value] =
        match given {
            Value::String(text) => {
                split = text
                    .split('|')
                    .map(|s| Value::String(s.into()))
                    .collect::<Vec<_>>();
                &split
            }
            Value::Array(list) => list,
            _ => return Err(config(
                "--seats requires an ordered list of lenses or @persona names separated by \"|\"",
            )),
        };
    if raw.len() < SEAT_MIN_ENTRIES {
        return Err(config(format!(
            "--seats needs at least {SEAT_MIN_ENTRIES} lenses or @persona names separated by \"|\", got {}",
            raw.len()
        )));
    }
    let mut seen: Vec<(String, usize)> = Vec::new();
    let mut out = Vec::new();
    for (index, entry) in raw.iter().enumerate() {
        let label = format!("seat {}", index + 1);
        let Some(entry) = entry.as_str() else {
            return Err(config(format!("{label} must be text")));
        };
        let lens = fgos_execution::js::trim(entry);
        if lens.is_empty() {
            return Err(config(format!("{label} is empty")));
        }
        if lens.starts_with('@') {
            if persona_name_of(lens).is_none() {
                return Err(config(format!("{label} names a persona (\"{lens}\") that is not \"@\" followed by a lowercase name of letters, digits and \"-\" (at most 64 characters)")));
            }
        } else {
            // JavaScript counts UTF-16 code units.
            let length = lens.encode_utf16().count();
            if !(SEAT_MIN_CHARS..=SEAT_MAX_CHARS).contains(&length) {
                return Err(config(format!(
                    "{label} must be {SEAT_MIN_CHARS}-{SEAT_MAX_CHARS} characters, got {length}"
                )));
            }
            if lens.chars().any(is_control) {
                return Err(config(format!(
                    "{label} must be a single line without control characters"
                )));
            }
            if lens.contains(['{', '}']) {
                return Err(config(format!("{label} must not contain braces")));
            }
            if lens.contains('|') {
                return Err(config(format!("{label} must not contain \"|\"")));
            }
        }
        let key = lens.to_lowercase();
        if let Some((_, first)) = seen.iter().find(|(k, _)| *k == key) {
            return Err(config(format!(
                "{label} repeats seat {first} (compared case-insensitively)"
            )));
        }
        seen.push((key, index + 1));
        out.push(lens.to_string());
    }
    Ok(out)
}

/// Which loop a pattern runs (`loopOf`), the caller's answer from Execution's pattern catalog; a unit is a panel
/// only when it answers `panel`.
pub type LoopOf<'a> = &'a dyn Fn(Option<&str>) -> Option<String>;

fn is_panel(template: &Value, loop_of: LoopOf) -> bool {
    loop_of(template.get("pattern").and_then(Value::as_str)).as_deref() == Some("panel")
}

/// The panel units of a workflow as `(step, unit)`.
fn panel_units<'a>(workflow: &'a Value, loop_of: LoopOf) -> Vec<(&'a Value, &'a Value)> {
    let mut out = Vec::new();
    for step in workflow["steps"].as_array().into_iter().flatten() {
        for unit in step["units"].as_array().into_iter().flatten() {
            if is_panel(&unit["template"], loop_of) {
                out.push((step, unit));
            }
        }
    }
    out
}

/// The seat id of the n-th generic member seat (1-based).
fn member_seat(n: usize) -> String {
    format!("member-{n}")
}

/// Why a panel unit's seats are not generic, or `None` when they are: a member seat carries its own persona, tier
/// or task.
fn curated_reason(template: &Value) -> Option<&'static str> {
    let members: Vec<&Value> = template["seats"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["role"] == "producer")
        .collect();
    if members
        .iter()
        .any(|entry| entry.get("persona").is_some() || entry.get("tier").is_some())
    {
        return Some("its member seats carry their own persona or tier");
    }
    if let Some(role_tasks) = template["params"]["roleTasks"].as_object() {
        if members.iter().any(|entry| {
            entry["seat"]
                .as_str()
                .is_some_and(|seat| role_tasks.contains_key(seat))
        }) {
            return Some("its member seats carry curated tasks (seat-keyed roleTasks)");
        }
    }
    None
}

/// What a seat expansion is given beside the base and its entries.
pub struct SeatOptions<'a> {
    /// The run-level shared context refs.
    pub context_refs: &'a [String],
    /// The resolved definition of every `@name` entry, by name: `{ name, tier, source, identity, digest, text }`.
    pub personas: &'a Map<String, Value>,
    pub loop_of: LoopOf<'a>,
}

/// An expansion's result: the rebuilt definition and the provenance a case records
/// (`{ seats, baseId, baseDigest, refs, personas? }`).
pub struct Expansion {
    pub workflow: Value,
    pub provenance: Value,
}

/// Rebuild `base` with one panel seat per lens.
///
/// On every panel unit whose seats are generic, the member seats become `member-1..N`, one per entry, and the lenses
/// map in order to their seat-keyed tasks, the same on every such unit so a later round's same-seat inputs stay
/// aligned. A base with no such unit, or one that also has a curated panel, is refused: lenses never overwrite a
/// base's own seat tasks. Shared context refs reach only steps that depend on nothing at run level; with seats they
/// are also copied into the template of every unit of a step that depends on another.
pub fn expand_workflow_seats(
    base: &Value,
    raw_seats: &Value,
    options: &SeatOptions,
) -> Result<Expansion> {
    let seats = normalize_seats(raw_seats)?;
    let mut pinned = Vec::new();
    for (index, entry) in seats.iter().enumerate() {
        let Some(name) = persona_name_of(entry) else {
            continue;
        };
        let Some(found) = options.personas.get(name) else {
            return Err(config(format!(
                "seat {} names persona \"{name}\" but it was not resolved",
                index + 1
            )));
        };
        let mut pin = Map::new();
        pin.insert("seat".into(), Value::String(member_seat(index + 1)));
        pin.insert("name".into(), Value::String(name.into()));
        for key in ["tier", "source", "identity", "digest", "text"] {
            if let Some(value) = found.get(key) {
                pin.insert(key.into(), value.clone());
            }
        }
        pinned.push(Value::Object(pin));
    }
    let base_id = base["id"].as_str().unwrap_or_default();
    let panels = panel_units(base, options.loop_of);
    if panels.is_empty() {
        return Err(config(format!("workflow \"{base_id}\" has no panel unit that accepts --seats; use group-cognition, business-discussion, nominal-group or delphi, or drop --seats")));
    }
    for (_, unit) in &panels {
        if let Some(reason) = curated_reason(&unit["template"]) {
            return Err(config(format!("workflow \"{base_id}\" fixes its own seats (unit \"{}\": {reason}); use group-cognition, business-discussion, nominal-group or delphi, or drop --seats", unit["id"].as_str().unwrap_or_default())));
        }
    }

    let mut draft = base.clone();
    let refs = options.context_refs;
    for step in draft["steps"].as_array_mut().into_iter().flatten() {
        let has_dependencies = step["dependsOn"].as_array().is_some_and(|d| !d.is_empty());
        for unit in step["units"].as_array_mut().into_iter().flatten() {
            let template = &mut unit["template"];
            if is_panel(template, options.loop_of) {
                let mut role_tasks = template["params"]["roleTasks"]
                    .as_object()
                    .cloned()
                    .unwrap_or_default();
                // A named persona carries its own posture, so its seat keeps the unit's objective as its task.
                for (index, lens) in seats.iter().enumerate() {
                    if persona_name_of(lens).is_none() {
                        role_tasks.insert(member_seat(index + 1), Value::String(seat_task(lens)));
                    }
                }
                let mut params = template["params"].as_object().cloned().unwrap_or_default();
                params.insert("roleTasks".into(), Value::Object(role_tasks));
                let mut seat_list: Vec<Value> = (1..=seats.len())
                    .map(|n| json!({ "seat": member_seat(n), "role": "producer" }))
                    .collect();
                seat_list.extend(
                    template["seats"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|entry| entry["role"] != "producer")
                        .cloned(),
                );
                if let Some(map) = template.as_object_mut() {
                    map.insert("params".into(), Value::Object(params));
                    map.insert("seats".into(), Value::Array(seat_list));
                }
            }
            if !refs.is_empty() && has_dependencies {
                let mut own: Vec<Value> = template["contextRefs"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                for reference in refs {
                    if !own.iter().any(|r| r == reference.as_str()) {
                        own.push(Value::String(reference.clone()));
                    }
                }
                if let Some(map) = template.as_object_mut() {
                    map.insert("contextRefs".into(), Value::Array(own));
                }
            }
        }
    }

    let mut provenance = Map::new();
    provenance.insert(
        "seats".into(),
        Value::Array(seats.iter().cloned().map(Value::String).collect()),
    );
    provenance.insert("baseId".into(), base["id"].clone());
    provenance.insert("baseDigest".into(), Value::String(json_sha256(base)));
    provenance.insert(
        "refs".into(),
        Value::Array(refs.iter().cloned().map(Value::String).collect()),
    );
    if !pinned.is_empty() {
        provenance.insert("personas".into(), Value::Array(pinned));
    }
    Ok(Expansion {
        workflow: validate_workflow_checked(&draft, Source::Registered)?,
        provenance: Value::Object(provenance),
    })
}

/// The panel units an expansion touched, as the units a run would start (see [`unit_fields_of_template`]).
pub fn seated_panel_units(workflow: &Value, loop_of: LoopOf) -> Vec<Value> {
    panel_units(workflow, loop_of)
        .into_iter()
        .map(|(_, unit)| {
            let template = &unit["template"];
            let mut out = Map::new();
            out.insert("id".into(), unit["id"].clone());
            out.insert(
                "objective".into(),
                match template.get("objective") {
                    Some(objective) if !objective.is_null() => objective.clone(),
                    _ => Value::String(String::new()),
                },
            );
            out.extend(unit_fields_of_template(template));
            Value::Object(out)
        })
        .collect()
}

//! The questions about the target project: its head sessions, one command ticket, its room, its unfinished plans and
//! its settings. Each reads through the door the local verb uses and projects the declared fields only: no path, secret
//! or free text leaves, and a fact that cannot be read or does not have its closed shape is `unknown`.

use crate::wiring::{head_session, supervision};
use fgos_config::provider::effective_value;
use fgos_fleet_coordination::declare::Operation;
use fgos_process::facts::{judge_here, Record, Verdict};
use fgos_run_supervisor::head_ticket;
use serde_json::{json, Value};
use std::path::Path;

const UNKNOWN: &str = "unknown";
/// List rows in one part of a reply, far under the channel's `replyMaxBytes`.
const ROWS_PER_PART: usize = 40;

/// `text` when it is a bounded name of letters, digits and `extra`; anything else is `unknown`.
fn name<'a>(text: Option<&'a str>, extra: &str, max: usize) -> &'a str {
    text.filter(|t| {
        (1..=max).contains(&t.len())
            && t.chars()
                .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
    })
    .unwrap_or(UNKNOWN)
}

/// The bodies of a list answer: its rows in parts, one empty part for an empty list.
fn listed(field: &str, rows: Result<Vec<Value>, ()>) -> Vec<Value> {
    match rows {
        Err(()) => vec![json!({ field: UNKNOWN })],
        Ok(rows) if rows.is_empty() => vec![json!({ field: [] })],
        Ok(rows) => rows
            .chunks(ROWS_PER_PART)
            .map(|chunk| json!({ field: chunk }))
            .collect(),
    }
}

pub(super) fn sessions(root: &Path) -> Vec<Value> {
    let rows = head_session::list::list(root)
        .map(|rows| rows.iter().map(session).collect())
        .map_err(drop);
    listed("sessions", rows)
}

fn session(row: &Value) -> Value {
    let role = name(row["role"].as_str(), ":_-", 64);
    let persona = name(row["persona"].as_str(), "-", 32);
    // `head:<persona>-<name>`, or a short role such as `lead:<name>`.
    let own = match role.split_once(':') {
        Some(("head", rest)) => rest
            .strip_prefix(persona)
            .and_then(|rest| rest.strip_prefix('-')),
        Some((_, rest)) => Some(rest),
        None => None,
    };
    json!({
        "role": role,
        "persona": persona,
        "name": name(own, "_-", 64),
        "state": name(row["state"].as_str(), "-", 16),
    })
}

/// The ticket of the command `id` that the proven machine `sender` sent: only its own folder is read.
pub(super) fn ticket(root: &Path, sender: &str, id: &str) -> Vec<Value> {
    let held = head_ticket::ticket_dir(root, &format!("head:fleet-{sender}"))
        .ok()
        .and_then(|dir| head_ticket::read_file(&dir.join(format!("{id}.json"))))
        .filter(|ticket| ticket["id"] == id);
    let Some(ticket) = held else {
        return vec![json!({
            "id": id, "verb": UNKNOWN, "state": UNKNOWN, "exit": null, "code": null,
            "startedAt": UNKNOWN, "endedAt": null,
        })];
    };
    let runner_gone = ticket["state"] == "running"
        && if ticket["runner"].is_null() {
            super::never_started(&ticket)
        } else {
            judge_here(&Record::from_json(&ticket["runner"])) == Verdict::Dead
        };
    // The keeper settles a dead runner's ticket `failed`; how far the command got is still not known.
    let runner_gone = runner_gone || ticket["code"] == head_ticket::RUNNER_GONE;
    let state = match ticket["state"].as_str() {
        Some(state @ ("running" | "done" | "failed")) if !runner_gone => state,
        _ => UNKNOWN,
    };
    // An absent fact stays absent; a present one that has no closed shape is `unknown`.
    let present = |key: &str, shape: &dyn Fn(&str) -> bool| match &ticket[key] {
        Value::Null => Value::Null,
        value => json!(value.as_str().filter(|t| shape(t)).unwrap_or(UNKNOWN)),
    };
    let time = |t: &str| fgos_host_runtime::civil_time::parse_rfc3339_millis(t).is_some();
    vec![json!({
        "id": id,
        "verb": name(ticket["verb"].as_str(), " -", 64),
        "state": state,
        "exit": ticket["exit"].as_i64(),
        "code": present("code", &|t| name(Some(t), ":_-", 128) == t),
        "startedAt": present("startedAt", &time),
        "endedAt": present("endedAt", &time),
    })]
}

pub(super) fn room(root: &Path) -> Vec<Value> {
    let free = supervision::free_leads(root).map_or(json!(UNKNOWN), |free| json!(free));
    vec![json!({ "freeLeads": free })]
}

pub(super) fn open_plans(root: &Path) -> Vec<Value> {
    let rows = supervision::plans_and_work(root)
        .map(|(plans, _, _)| {
            plans
                .iter()
                .filter(|plan| !matches!(plan.status.as_str(), "done" | "withdrawn"))
                .map(|plan| {
                    json!({
                        "id": name(Some(&plan.dir), "._-", 200),
                        "status": name(Some(&plan.status), "-", 24),
                    })
                })
                .collect()
        })
        .map_err(drop);
    listed("plans", rows)
}

pub(super) fn settings(root: &Path, operation: &Operation) -> Vec<Value> {
    let values = operation
        .keys
        .iter()
        .map(|key| {
            let value = match effective_value(root, key) {
                Ok(Some(value @ (Value::Bool(_) | Value::Number(_)))) => value,
                _ => json!(UNKNOWN),
            };
            json!({ "key": key, "value": value })
        })
        .collect();
    listed("values", Ok(values))
}

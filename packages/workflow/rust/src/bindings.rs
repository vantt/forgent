//! Which case owns which worktree, read side. One record file per worktree identity sits in
//! `<runs>/.bindings/<key>.json` beside the ledgers, never as a ledger line; the ledgers' `binding` events say which
//! bindings a case holds. [`inspect_case_bindings`] names where the two disagree; it reads only, and the case's own
//! `advance` hold repairs. The writers arrive with the ledger write side.

use std::path::{Path, PathBuf};

use fgos_execution::case_paths::runs_root;
use serde_json::Value;

use crate::ledger::state::key_of;
use crate::ledger::{event_type, fgos_dir, payload, read_events};
use crate::projection::{guide_of_events, project_case, CurrentDigests};

/// The file that tells a reader it looks at the real bindings directory, not a masked view.
pub const SENTINEL_NAME: &str = ".root";

/// The directory of the binding records.
pub fn bindings_dir(main_root: &Path) -> PathBuf {
    runs_root(&fgos_dir(main_root)).join(".bindings")
}

/// One record file: its key, and the record when it parses as one (`{ caseId: string, generation: integer, ... }`).
#[derive(Debug, Clone)]
pub struct RecordFile {
    pub key: String,
    pub file: PathBuf,
    pub record: Option<Value>,
}

fn parse_record(file: &Path) -> Option<Value> {
    let record: Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    let sound = record.get("caseId").is_some_and(Value::is_string)
        && record
            .get("generation")
            .and_then(fgos_execution::js::integer)
            .is_some();
    sound.then_some(record)
}

/// Every record file, parsed.
pub fn list_binding_records(main_root: &Path) -> Vec<RecordFile> {
    let dir = bindings_dir(main_root);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let key = name.strip_suffix(".json")?.to_string();
            let file = dir.join(&name);
            Some(RecordFile {
                key,
                record: parse_record(&file),
                file,
            })
        })
        .collect()
}

fn binding_key(p: &Value) -> String {
    match p.get("key").filter(|v| !v.is_null()) {
        Some(k) => key_of(Some(k)),
        None => key_of(p.get("worktreeRoot")),
    }
}

/// The bindings a ledger says are held now: the last `binding` event of each key, when it binds.
fn bound_by_ledger<'a>(events: &'a [Value], case_id: &str) -> Vec<&'a Value> {
    let mut latest: Vec<(String, &Value)> = Vec::new();
    for e in events.iter().filter(|e| event_type(e) == "binding") {
        let p = payload(e);
        if p.get("caseId").and_then(Value::as_str) != Some(case_id) {
            continue;
        }
        let key = binding_key(p);
        match latest.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = p,
            None => latest.push((key, p)),
        }
    }
    latest
        .into_iter()
        .map(|(_, p)| p)
        .filter(|p| p.get("state").and_then(Value::as_str) == Some("bound"))
        .collect()
}

fn is_open(events: &[Value]) -> bool {
    let state = crate::ledger::project_workflow_state(events);
    project_case(
        events,
        &CurrentDigests::new(),
        &state,
        &guide_of_events(events),
    )["open"]
        == Value::Bool(true)
}

/// What the bindings check found: plain sentences, and how many record files there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspection {
    pub problems: Vec<String>,
    pub records: usize,
}

/// Where the binding records and the ledgers disagree: a record that does not parse, is unsettled, is not bound on
/// its case's ledger, or belongs to a closed case; an open case bound on its ledger with no record; a ledger that
/// cannot be read.
pub fn inspect_case_bindings(main_root: &Path) -> Inspection {
    let mut problems = Vec::new();
    let mut cases: Vec<(String, Vec<Value>)> = Vec::new();
    let runs = runs_root(&fgos_dir(main_root));
    if let Ok(entries) = std::fs::read_dir(&runs) {
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || !entry.path().is_dir() {
                continue;
            }
            match read_events(main_root, &name, false) {
                Ok(events) if events.iter().any(|e| event_type(e) == "binding") => {
                    cases.push((name, events))
                }
                Ok(_) => {}
                Err(e) => problems.push(format!("ledger unreadable ({name}: {})", e.message)),
            }
        }
    }
    let records = list_binding_records(main_root);
    for RecordFile { key, record, .. } in &records {
        let Some(record) = record else {
            problems.push(format!("record {key} does not parse (binding-unsettled)"));
            continue;
        };
        let case_id = key_of(record.get("caseId"));
        let generation = record.get("generation").cloned().unwrap_or(Value::Null);
        let state = record.get("state").and_then(Value::as_str);
        if state != Some("committed") {
            let shown = key_of(record.get("state"));
            problems.push(format!("record {key} of case {case_id} is {shown} (binding-unsettled); fgos workflow resume {case_id} or close {case_id} settles it"));
            continue;
        }
        let owner = cases.iter().find(|(id, _)| *id == case_id);
        let held = owner.is_some_and(|(_, events)| {
            bound_by_ledger(events, &case_id)
                .iter()
                .any(|b| b.get("generation") == Some(&generation) && binding_key(b) == *key)
        });
        if !held {
            problems.push(format!(
                "record {key} names case {case_id} generation {}, which its ledger does not show as bound",
                fgos_execution::js::json(&generation)
            ));
        } else if !owner.is_some_and(|(_, events)| is_open(events)) {
            problems.push(format!("record {key} belongs to closed case {case_id} and is still held; unbind it once the attempt is quiet"));
        }
    }
    let files: Vec<&str> = records.iter().map(|r| r.key.as_str()).collect();
    for (case_id, events) in &cases {
        if !is_open(events) {
            continue;
        }
        for b in bound_by_ledger(events, case_id) {
            let key = b.get("key").and_then(Value::as_str).unwrap_or("");
            if !files.contains(&key) {
                let root = key_of(b.get("worktreeRoot"));
                problems.push(format!("case {case_id} is bound to {root} on its ledger but has no record; fgos workflow resume {case_id} rebuilds it"));
            }
        }
    }
    let mut unique = files.clone();
    unique.sort_unstable();
    unique.dedup();
    Inspection {
        problems,
        records: unique.len(),
    }
}

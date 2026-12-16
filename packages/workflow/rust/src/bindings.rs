//! Which case owns which worktree. One record file per worktree identity sits in `<runs>/.bindings/<key>.json` beside
//! the ledgers, never as a ledger line; the ledgers' `binding` events say which bindings a case holds. The file is
//! named by the worktree's identity (the custody lease key, so every spelling of one directory is one file).
//! Exclusive create is the cross-case mutex; the case's own `advance` hold orders the rest:
//!
//! exclusive create `{state: pending}` + fsync -> `binding` event + fsync -> rename over the same name as
//! `{state: committed}`.
//!
//! A missing file is the only answer that means `unbound`; anything unreadable, half-made or of another generation is
//! an unsettled binding and refuses. A reader that cannot tell whether it sees the real directory (a confined worker
//! sees it masked) answers `binding-view-unavailable`, never `unbound`. [`inspect_case_bindings`] names where records
//! and ledgers disagree; it reads only, and [`repair_case_bindings`], under the case's own hold, repairs.

use std::path::{Path, PathBuf};

use fgos_execution::case_paths::runs_root;
use fgos_execution::custody::{custody_held, worktree_key};
use serde_json::{json, Value};

use crate::ledger::state::key_of;
use crate::ledger::write::append_event;
use crate::ledger::{event_type, fgos_dir, payload, read_events, LedgerError};
use crate::lock::AdvanceHold;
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

// ---- the writers --------------------------------------------------------------------------------------------

const SENTINEL_TEXT: &[u8] = b"fgos workflow case bindings\n";

fn record_path(main_root: &Path, key: &str) -> PathBuf {
    bindings_dir(main_root).join(format!("{key}.json"))
}

fn io_error(what: String, e: std::io::Error) -> LedgerError {
    LedgerError {
        code: "binding-io",
        message: format!("{what}: {e}"),
    }
}

fn sync_bindings_dir(main_root: &Path) -> Result<(), LedgerError> {
    let dir = bindings_dir(main_root);
    fgos_durable_file::sync_directory(&dir)
        .map_err(|e| io_error(format!("{} cannot be synced", dir.display()), e))
}

/// Write the sentinel that tells a reader it looks at the real bindings directory; whether the directory is real and
/// marked. Only the host (dispatch depth 0) writes it; a nested caller never does.
pub fn ensure_bindings_sentinel(main_root: &Path) -> bool {
    let dir = bindings_dir(main_root);
    let sentinel = dir.join(SENTINEL_NAME);
    if sentinel.exists() {
        return true;
    }
    if fgos_execution::dispatch_env::current_dispatch_depth() != 0.0 {
        return false;
    }
    let written = std::fs::create_dir_all(&dir).is_ok()
        && fgos_durable_file::install_once_with_mode(&dir, SENTINEL_NAME, SENTINEL_TEXT, 0o644)
            .is_ok();
    written || sentinel.exists()
}

/// What a worktree's binding is for a case, read from one file; never opens a ledger.
#[derive(Debug, Clone, PartialEq)]
pub struct BindingRead {
    /// `unbound`, `bound`, `worktree-already-bound`, `binding-unsettled`, `binding-view-unavailable` or
    /// `worktree-missing`.
    pub answer: &'static str,
    pub key: Option<String>,
    pub record: Option<Value>,
}

impl BindingRead {
    fn of(answer: &'static str, key: Option<String>, record: Option<Value>) -> Self {
        Self {
            answer,
            key,
            record,
        }
    }
}

/// The binding of `worktree` as `case_id` sees it.
pub fn read_binding(main_root: &Path, worktree: &Path, case_id: Option<&str>) -> BindingRead {
    let Some(key) = worktree_key(worktree) else {
        return BindingRead::of("worktree-missing", None, None);
    };
    let file = record_path(main_root, &key);
    if !file.exists() {
        let answer = if ensure_bindings_sentinel(main_root) {
            "unbound"
        } else {
            "binding-view-unavailable"
        };
        return BindingRead::of(answer, Some(key), None);
    }
    let record = parse_record(&file);
    let Some(found) = record
        .as_ref()
        .filter(|r| r.get("state").and_then(Value::as_str) == Some("committed"))
    else {
        return BindingRead::of("binding-unsettled", Some(key), record);
    };
    let answer = if found.get("caseId").and_then(Value::as_str) != case_id {
        "worktree-already-bound"
    } else {
        "bound"
    };
    BindingRead::of(answer, Some(key), record)
}

/// What [`create_pending_binding`] did: the record it made, or the binding as it is when another creator won.
#[derive(Debug, Clone, PartialEq)]
pub enum Pending {
    Created { key: String, record: Value },
    NotCreated(BindingRead),
}

/// Exclusive create of the pending record. Exactly one of any number of concurrent creators wins.
pub fn create_pending_binding(
    main_root: &Path,
    case_id: &str,
    generation: i64,
    worktree: &Path,
    common_dir: Option<&Value>,
    reference: Option<&Value>,
) -> Result<Pending, LedgerError> {
    let Some(key) = worktree_key(worktree) else {
        return Ok(Pending::NotCreated(BindingRead::of(
            "worktree-missing",
            None,
            None,
        )));
    };
    if !ensure_bindings_sentinel(main_root) {
        return Ok(Pending::NotCreated(BindingRead::of(
            "binding-view-unavailable",
            Some(key),
            None,
        )));
    }
    let root = std::fs::canonicalize(worktree)
        .map_err(|e| io_error(format!("{} cannot be resolved", worktree.display()), e))?;
    let record = json!({
        "state": "pending",
        "caseId": case_id,
        "generation": generation,
        "worktreeRoot": root.to_string_lossy(),
        "commonDir": common_dir.cloned().unwrap_or(Value::Null),
        "ref": reference.cloned().unwrap_or(Value::Null),
        "key": key,
    });
    let dir = bindings_dir(main_root);
    let name = format!("{key}.json");
    match fgos_durable_file::install_once_with_mode(
        &dir,
        &name,
        record.to_string().as_bytes(),
        0o644,
    ) {
        Ok(fgos_durable_file::Installed::Created) => Ok(Pending::Created { key, record }),
        Ok(_) => Ok(Pending::NotCreated(read_binding(
            main_root,
            worktree,
            Some(case_id),
        ))),
        Err(e) => Err(LedgerError {
            code: "binding-io",
            message: format!("the binding record {name} cannot be made: {e}"),
        }),
    }
}

fn same_owner(record: &Value, case_id: &str, generation: i64) -> bool {
    record.get("caseId").and_then(Value::as_str) == Some(case_id)
        && record
            .get("generation")
            .and_then(fgos_execution::js::integer)
            == Some(generation as f64)
}

/// Turn this case's pending record, of this generation, into a committed one; whether it did. Only its owner may.
pub fn commit_binding(
    main_root: &Path,
    key: &str,
    case_id: &str,
    generation: i64,
) -> Result<bool, LedgerError> {
    let Some(mut record) = parse_record(&record_path(main_root, key)) else {
        return Ok(false);
    };
    if !same_owner(&record, case_id, generation)
        || record.get("state").and_then(Value::as_str) != Some("pending")
    {
        return Ok(false);
    }
    record["state"] = json!("committed");
    let name = format!("{key}.json");
    fgos_durable_file::replace_durably_with_mode(
        &bindings_dir(main_root),
        &name,
        record.to_string().as_bytes(),
        0o644,
    )
    .map_err(|e| LedgerError {
        code: "binding-io",
        message: format!("the binding record {name} cannot be committed: {e}"),
    })?;
    Ok(true)
}

/// The next generation a case's bindings use: one past the highest its ledger has recorded.
fn next_generation(events: &[Value], case_id: &str) -> i64 {
    events
        .iter()
        .filter(|e| event_type(e) == "binding")
        .map(payload)
        .filter(|p| p.get("caseId").and_then(Value::as_str) == Some(case_id))
        .filter_map(|p| p.get("generation").and_then(Value::as_f64))
        .fold(0.0_f64, f64::max) as i64
        + 1
}

/// What [`bind_worktree`] answers: the binding held, or why the worktree cannot be bound.
#[derive(Debug, Clone, PartialEq)]
pub enum Bound {
    Held {
        key: String,
        generation: i64,
        already: bool,
    },
    Refused(BindingRead),
}

/// Bind a worktree to the case `hold` holds: pending record, `binding` event, committed record.
pub fn bind_worktree(
    main_root: &Path,
    hold: &AdvanceHold,
    worktree: &Path,
    common_dir: Option<&Value>,
    reference: Option<&Value>,
) -> Result<Bound, LedgerError> {
    let case_id = hold.case_id();
    let existing = read_binding(main_root, worktree, Some(case_id));
    if existing.answer == "bound" {
        let generation = existing
            .record
            .as_ref()
            .and_then(|r| r.get("generation"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        return Ok(Bound::Held {
            key: existing.key.unwrap_or_default(),
            generation,
            already: true,
        });
    }
    if existing.answer != "unbound" {
        return Ok(Bound::Refused(existing));
    }
    let generation = next_generation(&read_events(main_root, case_id, false)?, case_id);
    let (key, record) = match create_pending_binding(
        main_root, case_id, generation, worktree, common_dir, reference,
    )? {
        Pending::Created { key, record } => (key, record),
        Pending::NotCreated(read) => return Ok(Bound::Refused(read)),
    };
    append_event(
        main_root,
        hold,
        "binding",
        json!({
            "caseId": case_id,
            "generation": generation,
            "key": key,
            "worktreeRoot": record["worktreeRoot"],
            "commonDir": common_dir.cloned().unwrap_or(Value::Null),
            "ref": reference.cloned().unwrap_or(Value::Null),
            "state": "bound",
        }),
    )?;
    commit_binding(main_root, &key, case_id, generation)?;
    Ok(Bound::Held {
        key,
        generation,
        already: false,
    })
}

/// Release a binding of the case `hold` holds once its attempt is quiet, and only the generation asked for, so a late
/// cleanup never removes a newer owner. Quiet means the worktree's custody lease is free; a worktree that is gone has
/// nothing running in it. `Ok(None)` when it was released (or had no record), else why it was kept
/// (`generation-mismatch`, `attempt-not-quiet`).
pub fn unbind_worktree(
    main_root: &Path,
    hold: &AdvanceHold,
    generation: &Value,
    key: &str,
    worktree: Option<&str>,
) -> Result<Option<&'static str>, LedgerError> {
    let case_id = hold.case_id();
    let file = record_path(main_root, key);
    if !file.exists() {
        return Ok(None);
    }
    let Some(record) = parse_record(&file).filter(|r| {
        r.get("caseId").and_then(Value::as_str) == Some(case_id)
            && r.get("generation") == Some(generation)
    }) else {
        return Ok(Some("generation-mismatch"));
    };
    let root = key_of(record.get("worktreeRoot"));
    let quiet_at = worktree.filter(|w| !w.is_empty()).unwrap_or(&root);
    if custody_held(&fgos_dir(main_root), Path::new(quiet_at)) {
        return Ok(Some("attempt-not-quiet"));
    }
    append_event(
        main_root,
        hold,
        "binding",
        json!({ "caseId": case_id, "generation": generation, "key": key, "worktreeRoot": record["worktreeRoot"], "state": "unbound" }),
    )?;
    std::fs::remove_file(&file)
        .map_err(|e| io_error(format!("{} cannot be removed", file.display()), e))?;
    sync_bindings_dir(main_root)?;
    Ok(None)
}

/// Settle what a crash left of the bindings of the case `case_id`, under that case's own hold and nobody else's. It
/// walks the records, so a record of a case that never recorded it is found too: a pending record whose `binding`
/// event is on the ledger is committed, one with no event never reached anything and is removed, a committed one
/// whose ledger's last event for its key is `unbound` at its generation lost only the unlink and is removed; and an
/// open case's bound worktree whose record is missing gets it back. Answers `(key, action)` for each.
pub fn repair_case_bindings(
    main_root: &Path,
    hold: &AdvanceHold,
    events: &[Value],
) -> Result<Vec<(String, &'static str)>, LedgerError> {
    let case_id = hold.case_id();
    let mut actions = Vec::new();
    let records = list_binding_records(main_root);
    let of_case = |e: &&Value| {
        event_type(e) == "binding"
            && payload(e).get("caseId").and_then(Value::as_str) == Some(case_id)
    };
    for RecordFile { key, file, record } in &records {
        let Some(record) = record
            .as_ref()
            .filter(|r| r.get("caseId").and_then(Value::as_str) == Some(case_id))
        else {
            continue;
        };
        let generation = record.get("generation");
        let last = events
            .iter()
            .rev()
            .filter(of_case)
            .find(|e| payload(e).get("key").and_then(Value::as_str) == Some(key.as_str()))
            .map(payload);
        if record.get("state").and_then(Value::as_str) == Some("pending") {
            let recorded = events.iter().filter(of_case).map(payload).any(|p| {
                p.get("generation") == generation
                    && p.get("state").and_then(Value::as_str) == Some("bound")
            });
            if recorded {
                let generation = generation.and_then(Value::as_i64).unwrap_or(0);
                commit_binding(main_root, key, case_id, generation)?;
                actions.push((key.clone(), "committed"));
            } else {
                std::fs::remove_file(file)
                    .map_err(|e| io_error(format!("{} cannot be removed", file.display()), e))?;
                actions.push((key.clone(), "removed"));
            }
        } else if last.is_some_and(|p| {
            p.get("state").and_then(Value::as_str) == Some("unbound")
                && p.get("generation") == generation
        }) {
            std::fs::remove_file(file)
                .map_err(|e| io_error(format!("{} cannot be removed", file.display()), e))?;
            sync_bindings_dir(main_root)?;
            actions.push((key.clone(), "removed"));
        }
    }
    let bound = bound_by_ledger(events, case_id);
    if bound.is_empty() || !is_open(events) {
        return Ok(actions);
    }
    for b in bound {
        let key = key_of(b.get("key"));
        let root = PathBuf::from(key_of(b.get("worktreeRoot")));
        if records.iter().any(|r| r.key == key)
            || !root.exists()
            || worktree_key(&root).as_deref() != Some(key.as_str())
        {
            continue;
        }
        let generation = b.get("generation").and_then(Value::as_i64).unwrap_or(0);
        let made = create_pending_binding(
            main_root,
            case_id,
            generation,
            &root,
            b.get("commonDir").filter(|v| !v.is_null()),
            b.get("ref").filter(|v| !v.is_null()),
        )?;
        if let Pending::Created { key, .. } = made {
            if commit_binding(main_root, &key, case_id, generation)? {
                actions.push((key, "rebuilt"));
            }
        }
    }
    Ok(actions)
}

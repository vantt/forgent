//! `fgos backlog classify [--backfill] [--limit N] [--dry-run]`: runs the value classification pass (VO-D9, VO-D12;
//! the judging is `value_classify.rs`) over the open rows of the record. It is not a door call: the model answers
//! take seconds, so the record lock is never held across the pass. Each sure fact is written afterwards through the
//! one write door, the `backlog set` call of phase 01, one call per row, with `source: decide` and the answer's
//! evidence; a refused write is named in the answer and never stops the rest.
//!
//! A row's title and text reach the model as `state` data only (the untrusted input rule); no executor is named
//! here (the bind door picks the one of capability `choice-model`; `choose.rs` composes the model, the kinds and the
//! log for the verb).
use super::backlog_host;
use super::portfolio::{AddCaller, AddRefusal, DoorCall};
use super::value_classify::{classify, coverage, rows, FactSink, Report, Row};
use fgos_choice::kinds::Kinds;
use fgos_choice::{ChoiceModel, DecisionLog};
use fgos_work_item::model::value::ValueFacts;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type PayloadRoot = fn() -> Result<PathBuf, String>;

/// The fact sink of the pass: one `backlog set` call per row, as the caller.
struct SetDoor<'a> {
    root: &'a Path,
    payload_root: PayloadRoot,
    caller: &'a AddCaller,
}

impl FactSink for SetDoor<'_> {
    fn set(&self, id: &str, facts: ValueFacts) -> Result<(), String> {
        let call = DoorCall {
            sub: "set".to_owned(),
            positional: vec![id.to_owned()],
            value: Some(facts),
            ..DoorCall::default()
        };
        backlog_host::run_call(self.root, self.payload_root, &call, self.caller)
            .map(|_| ())
            .map_err(|r| format!("{}: {}", r.code, r.detail))
    }
}

fn unreadable(r: fgos_work_item::Refusal) -> AddRefusal {
    AddRefusal {
        code: r.code.clone(),
        detail: format!("{r:?}"),
    }
}

/// The rows the call would ask about, read from one fold of the record and the row files of the clone.
fn pending_rows(
    root: &Path,
    call: &DoorCall,
    caller: &AddCaller,
) -> Result<Vec<(Row, ValueFacts)>, AddRefusal> {
    let view = backlog_host::view(root, &caller.writer).map_err(unreadable)?;
    let texts = backlog_host::row_texts(root, &view);
    let limit = call.limit.map(|n| n as usize);
    Ok(rows(view.items.values(), &texts, call.backfill, limit))
}

/// The share of open rows carrying each fact now, for the threshold of criteria 2, 3 and 6.
fn shares(root: &Path, caller: &AddCaller) -> Value {
    let view = backlog_host::view(root, &caller.writer).unwrap_or_default();
    let held: serde_json::Map<String, Value> = coverage(view.items.values())
        .into_iter()
        .map(|(name, (held, of))| (name.to_owned(), json!({"held": held, "of": of})))
        .collect();
    Value::Object(held)
}

fn answer(report: &Report, shares: Value) -> Value {
    json!({
        "dryRun": false,
        "asked": report.rows,
        "written": report.written,
        "unsure": report.unsure,
        "refused": report.refused.iter().map(|(id, why)| json!({"id": id, "why": why})).collect::<Vec<_>>(),
        "coverage": shares,
    })
}

/// The pass over `root` with the model, kinds and decision log the caller hands in (the seam the tests drive with a
/// fake model; the verb passes the bound adapter, the release's kinds and the Event Store log).
pub fn run_with(
    root: &Path,
    payload_root: PayloadRoot,
    call: &DoorCall,
    caller: &AddCaller,
    model: Option<&dyn ChoiceModel>,
    kinds: &Kinds,
    log: &dyn DecisionLog,
) -> Result<Value, AddRefusal> {
    let pending = pending_rows(root, call, caller)?;
    let sink = SetDoor {
        root,
        payload_root,
        caller,
    };
    let report = classify(&pending, call.backfill, model, kinds, log, &sink).map_err(|detail| {
        AddRefusal {
            code: "classify-failed".to_owned(),
            detail,
        }
    })?;
    Ok(answer(&report, shares(root, caller)))
}

/// A dry run: the rows the pass would ask about, and the shares now; nothing is asked or written.
pub fn dry_run(root: &Path, call: &DoorCall, caller: &AddCaller) -> Result<Value, AddRefusal> {
    let pending = pending_rows(root, call, caller)?;
    let ids: Vec<&str> = pending.iter().map(|(row, _)| row.id.as_str()).collect();
    Ok(json!({
        "dryRun": true,
        "pending": ids.len(),
        "ids": ids,
        "coverage": shares(root, caller),
    }))
}

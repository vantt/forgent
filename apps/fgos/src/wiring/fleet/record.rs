//! `fgos fleet record`: what this project's machines took or refused, newest first, read from the ledger fold.

use crate::wiring::store_host;
use fgos_fleet_coordination::record::{FOLD, LEDGER};
use fgos_store_core::ports::ledger::Ledger;
use serde_json::{json, Value};
use std::path::Path;

/// Calls one output holds.
const SHOWN: usize = 50;

pub(super) fn read(root: &Path) -> Result<Value, String> {
    let mut ledger = store_host::ledger(root, LEDGER, "fgos")
        .map_err(|e| e.to_string())?
        .ok_or("fleet record needs a repository with a Store")?;
    let state = ledger.state(FOLD).map_err(|e| e.to_string())?;
    let first = |row: &Value| {
        row["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| entry["ts"].as_str())
            .min()
            .unwrap_or_default()
            .to_owned()
    };
    let mut calls: Vec<Value> = state.rows.into_iter().map(|row| row.value).collect();
    calls.sort_by_key(|row| std::cmp::Reverse(first(row)));
    let total = calls.len();
    calls.truncate(SHOWN);
    Ok(json!({ "total": total, "calls": calls }))
}

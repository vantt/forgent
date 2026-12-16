//! The case ledger, write side. Every line after the first is appended while its writer holds the case's `advance`
//! lock ([`AdvanceHold`]), and is on disk (written whole, then fsynced) before the append returns, so the lock is never
//! released over an event that could still be lost. The only path that shortens a ledger is [`recover_tail`]: it drops
//! an unterminated last line, needs the hold, and leaves a `ledger.recovered` event behind.
//!
//! A line is `JSON.stringify({seq, ts, type, payload})`: `serde_json` with `preserve_order` writes the same bytes for
//! the objects the ledger carries, and `ts` is the ISO instant with milliseconds Node's `toISOString` gives.

use std::io::Write;
use std::path::Path;
use std::time::SystemTime;

use serde_json::{json, Map, Value};

use super::{events_file, read_events, LedgerError};
use crate::lock::AdvanceHold;

fn io_error(file: &Path, what: &str, e: std::io::Error) -> LedgerError {
    LedgerError {
        code: "ledger-io",
        message: format!("Workflow ledger \"{}\" {what}: {e}", file.display()),
    }
}

/// The instant a line is stamped with: `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub fn now_iso() -> String {
    fgos_host_runtime::civil_time::format_system_time_utc(SystemTime::now())
}

/// The bytes of one stored event: its JSON and the newline that ends it.
pub fn line_of(seq: usize, ts: &str, event_type: &str, payload: Value) -> String {
    let mut stored = Map::new();
    stored.insert("seq".into(), json!(seq));
    stored.insert("ts".into(), json!(ts));
    stored.insert("type".into(), json!(event_type));
    stored.insert("payload".into(), payload);
    let mut line = Value::Object(stored).to_string();
    line.push('\n');
    line
}

/// Write `text` at the end of `file` and force it to disk: open, write whole, fsync. A write that stores only part of
/// the line leaves the unterminated tail the next holder of `advance` removes.
fn write_durably(file: &Path, text: &[u8]) -> Result<(), LedgerError> {
    let mut open = std::fs::OpenOptions::new()
        .append(true)
        .open(file)
        .map_err(|e| io_error(file, "cannot be opened for an append", e))?;
    open.write_all(text).map_err(|e| LedgerError {
        code: "ledger-short-write",
        message: format!(
            "Workflow ledger \"{}\" did not store a whole line: {e}",
            file.display()
        ),
    })?;
    open.sync_all()
        .map_err(|e| io_error(file, "cannot be synced", e))
}

/// Append one event to the ledger of the case `hold` holds; answers the stored event with its `seq` and `ts`. A
/// payload of `null` is stored as `{}`.
pub fn append_event(
    main_root: &Path,
    hold: &AdvanceHold,
    event_type: &str,
    payload: Value,
) -> Result<Value, LedgerError> {
    let case_id = hold.case_id();
    let file = events_file(main_root, case_id)?;
    if !file.exists() {
        return Err(LedgerError {
            code: "case-not-found",
            message: format!(
                "Workflow run \"{case_id}\" events file not found at \"{}\"",
                file.display()
            ),
        });
    }
    let existing = read_events(main_root, case_id, false)?;
    let payload = if fgos_execution::js::truthy(Some(&payload)) {
        payload
    } else {
        json!({})
    };
    let ts = now_iso();
    let line = line_of(existing.len() + 1, &ts, event_type, payload);
    write_durably(&file, line.as_bytes())?;
    Ok(serde_json::from_str(line.trim_end()).unwrap_or(Value::Null))
}

/// What [`recover_tail`] did: whether a line was dropped, and how many bytes it had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recovered {
    pub recovered: bool,
    pub dropped_bytes: u64,
}

/// Remove the unterminated last line of the ledger of the case `hold` holds and record that it was removed. A ledger
/// that ends in a newline, is empty or does not exist is left alone.
pub fn recover_tail(main_root: &Path, hold: &AdvanceHold) -> Result<Recovered, LedgerError> {
    let case_id = hold.case_id();
    let file = events_file(main_root, case_id)?;
    let nothing = Recovered {
        recovered: false,
        dropped_bytes: 0,
    };
    let bytes = match std::fs::read(&file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(nothing),
        Err(e) => return Err(io_error(&file, "cannot be read", e)),
    };
    if bytes.last().is_none_or(|b| *b == b'\n') {
        return Ok(nothing);
    }
    let keep = bytes
        .iter()
        .rposition(|b| *b == b'\n')
        .map_or(0, |at| at + 1);
    let open = std::fs::OpenOptions::new()
        .write(true)
        .open(&file)
        .map_err(|e| io_error(&file, "cannot be opened to drop its tail", e))?;
    open.set_len(keep as u64)
        .and_then(|()| open.sync_all())
        .map_err(|e| io_error(&file, "cannot drop its tail", e))?;
    let dropped_bytes = (bytes.len() - keep) as u64;
    append_event(
        main_root,
        hold,
        "ledger.recovered",
        json!({ "droppedBytes": dropped_bytes }),
    )?;
    Ok(Recovered {
        recovered: true,
        dropped_bytes,
    })
}

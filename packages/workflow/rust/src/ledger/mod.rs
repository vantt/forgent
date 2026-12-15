//! The case ledger, read side: `<runDir>/events.jsonl`, one `{seq, ts, type, payload}` line per event, `seq`
//! contiguous from 1. A read fails closed: a non-empty line that is not the next event is a corrupt ledger, and a last
//! line without its newline is an unterminated tail (an append in flight, or one a crash cut short) that only the
//! holder of the case's `advance` lock removes; [`write`] is that holder's side.

pub mod state;
pub mod write;

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fgos_execution::case_paths;
use serde_json::Value;

pub use state::project_workflow_state;

/// A read of a ledger that did not give its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerError {
    /// `workflow-ledger-corrupt`, `workflow-ledger-unterminated`, `invalid-case-id` or `ledger-unreadable`.
    pub code: &'static str,
    pub message: String,
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LedgerError {}

/// The `.fgos` directory of a project root.
pub fn fgos_dir(main_root: &Path) -> PathBuf {
    main_root.join(".fgos")
}

/// The directory of one case; an id that is no case id is refused `invalid-case-id`.
pub fn run_dir(main_root: &Path, case_id: &str) -> Result<PathBuf, LedgerError> {
    case_paths::run_dir_of(&fgos_dir(main_root), case_id).map_err(|e| LedgerError {
        code: "invalid-case-id",
        message: e.to_string(),
    })
}

/// The one place that names a case's own event log.
pub fn events_file(main_root: &Path, case_id: &str) -> Result<PathBuf, LedgerError> {
    Ok(run_dir(main_root, case_id)?.join("events.jsonl"))
}

const TAIL_READS: u32 = 3;
const TAIL_WAIT: Duration = Duration::from_millis(25);

/// Every event of a case, in order; no ledger file is no events. A reader that does not hold `advance` passes
/// `retry_tail`, because it can meet an append in flight: it reads again, up to three reads with a short wait, when
/// the only fault is an unterminated tail.
pub fn read_events(
    main_root: &Path,
    case_id: &str,
    retry_tail: bool,
) -> Result<Vec<Value>, LedgerError> {
    let file = events_file(main_root, case_id)?;
    let mut attempt = 1;
    loop {
        match read_once(&file) {
            Err(e)
                if retry_tail
                    && e.code == "workflow-ledger-unterminated"
                    && attempt < TAIL_READS =>
            {
                attempt += 1;
                std::thread::sleep(TAIL_WAIT);
            }
            other => return other,
        }
    }
}

fn read_once(file: &Path) -> Result<Vec<Value>, LedgerError> {
    let shown = file.display();
    let text = match std::fs::read(file) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(LedgerError {
                code: "ledger-unreadable",
                message: format!("Workflow ledger \"{shown}\" cannot be read: {e}"),
            })
        }
    };
    let mut lines: Vec<&str> = text.split('\n').collect();
    let unterminated = lines.pop().is_some_and(|last| !last.is_empty());
    let corrupt = |line_no: usize, why: String| LedgerError {
        code: "workflow-ledger-corrupt",
        message: format!("Workflow ledger \"{shown}\" is corrupt at line {line_no}: {why}"),
    };
    let mut events = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if fgos_execution::js::trim(line).is_empty() {
            continue;
        }
        let event: Value =
            serde_json::from_str(line).map_err(|e| corrupt(i + 1, format!("not JSON ({e})")))?;
        let next = events.len() as u64 + 1;
        let in_order = event.get("type").is_some_and(Value::is_string)
            && event
                .get("seq")
                .and_then(Value::as_f64)
                .is_some_and(|seq| seq == next as f64);
        if !in_order {
            let head: String = line.chars().take(80).collect();
            return Err(corrupt(
                i + 1,
                format!("expected an event with seq {next}, found {head}"),
            ));
        }
        events.push(event);
    }
    if unterminated {
        return Err(LedgerError {
            code: "workflow-ledger-unterminated",
            message: format!("Workflow ledger \"{shown}\" ends in a line without its newline (an append that did not finish); the next holder of the run's advance lock removes it"),
        });
    }
    Ok(events)
}

/// The payload of an event, `{}` when it carries none (JavaScript's `e.payload || {}`).
pub fn payload(event: &Value) -> &Value {
    static EMPTY: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    match event.get("payload") {
        Some(p) if fgos_execution::js::truthy(Some(p)) => p,
        _ => EMPTY.get_or_init(|| Value::Object(serde_json::Map::new())),
    }
}

/// The type of an event.
pub fn event_type(event: &Value) -> &str {
    event.get("type").and_then(Value::as_str).unwrap_or("")
}

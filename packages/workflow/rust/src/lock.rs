//! The `advance` lock of a case, read side: whether a process advances the case now, and what its detached advance
//! log says. The lock is the holder-lock registry row `advance` on `<runDir>/locks/advance.lock`, so a Node and a
//! Rust holder exclude each other. A status read lists the kernel's holders and takes no lock, so it never makes a
//! concurrent advance see the lock held; the probe, which does, is only for a platform that cannot list holders.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use fgos_holder_lock::{HoldersList, Probe, Resource};
use serde_json::{json, Map, Value};

/// The longest progress line kept, in characters.
pub const PROGRESS_LINE_LIMIT: usize = 300;
const TAIL_LINES: usize = 20;
const TAIL_READ_BYTES: u64 = 64 * 1024;
/// A recorded run whose advance has not taken the lock yet is still starting; past this age with no live holder it
/// is a dead child.
const STALE_MS: i64 = 30 * 1000;

/// The lock of a case's `advance`.
pub fn advance_resource(run_dir: &Path) -> Resource {
    Resource::new("advance", run_dir.join("locks").join("advance.lock"))
}

/// `Some(pid)` of the process advancing the case (`Some(None)` when it cannot be listed), `None` when nothing holds it.
pub fn live_advance_holder(run_dir: &Path) -> Option<Option<u32>> {
    let resource = advance_resource(run_dir);
    // A run whose lock file was never created was never advanced under this lock.
    if !resource.path.exists() {
        return None;
    }
    match fgos_holder_lock::holders(&resource) {
        Ok(HoldersList::List(holders)) => holders.first().map(|h| Some(h.pid.0)),
        _ => match fgos_holder_lock::probe(&resource) {
            Ok(Probe::Free) => None,
            _ => Some(None),
        },
    }
}

/// The last lines of the detached advance log, each cut at [`PROGRESS_LINE_LIMIT`]; none when it cannot be read.
fn tail_log(log: &Path) -> Vec<String> {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut file = std::fs::File::open(log)?;
        let size = file.metadata()?.len();
        let length = size.min(TAIL_READ_BYTES);
        file.seek(SeekFrom::Start(size - length))?;
        let mut buffer = Vec::with_capacity(length as usize);
        file.take(length).read_to_end(&mut buffer)?;
        Ok(buffer)
    };
    let Ok(bytes) = read() else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.split('\n').filter(|l| !l.is_empty()).collect();
    let skip = lines.len().saturating_sub(TAIL_LINES);
    lines[skip..]
        .iter()
        .map(|l| l.chars().take(PROGRESS_LINE_LIMIT).collect())
        .collect()
}

/// What the advance of a case is doing: `{ running, pid, logPath, lastLines?, hint? }`, liveness from the lock holder
/// and the log tail. `now_ms` is the clock the stale hint compares the last event's time with.
pub fn advance_report(
    run_dir: &Path,
    case_id: &str,
    state: &Value,
    events: &[Value],
    now_ms: i64,
) -> Value {
    let holder = live_advance_holder(run_dir);
    let log = run_dir.join("advance.log");
    let mut advance = Map::new();
    advance.insert("running".into(), json!(holder.is_some()));
    advance.insert("pid".into(), json!(holder.flatten()));
    advance.insert("logPath".into(), json!(log.to_string_lossy()));
    let status = state.get("status").and_then(Value::as_str);
    if status != Some("completed") {
        let last = tail_log(&log);
        if !last.is_empty() {
            advance.insert("lastLines".into(), json!(last));
        }
    }
    let last_ts = events
        .last()
        .and_then(|e| e.get("ts"))
        .and_then(Value::as_str)
        .and_then(fgos_host_runtime::civil_time::parse_rfc3339_millis);
    if status == Some("running")
        && holder.is_none()
        && last_ts.is_some_and(|ts| now_ms - ts > STALE_MS)
    {
        advance.insert(
            "hint".into(),
            json!(format!("The advance of this run is not running and nothing was recorded for a while; continue it with: fgos workflow resume {case_id}")),
        );
    }
    Value::Object(advance)
}

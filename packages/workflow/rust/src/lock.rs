//! The `advance` lock of a case: taking it, and whether a process advances the case now and what its detached
//! advance log says. The lock is the holder-lock registry row `advance` on `<runDir>/locks/advance.lock`, a kernel
//! mutex, so a Node and a Rust holder exclude each other and a holder killed mid-advance never leaves the case stuck.
//! A status read lists the kernel's holders and takes no lock, so it never makes a concurrent advance see the lock
//! held; the probe, which does, is only for a platform that cannot list holders.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use fgos_holder_lock::{Acquire, Handle, HoldersList, Mode, Probe, Resource, Wait};
use serde_json::{json, Map, Value};

use crate::admission::consent::ConsentPort;
use crate::ledger::{self, LedgerError};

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

/// The proof that this process holds a case's `advance` lock: every ledger append and every runtime write that
/// folds into the ledger asks for it. Dropping it releases the lock.
#[derive(Debug)]
pub struct AdvanceHold {
    case_id: String,
    handle: Option<Handle>,
}

impl AdvanceHold {
    /// The case this hold is of.
    pub fn case_id(&self) -> &str {
        &self.case_id
    }

    /// Let go of the lock now.
    pub fn release(mut self) {
        self.let_go();
    }

    fn let_go(&mut self) {
        if let Some(handle) = self.handle.take() {
            fgos_holder_lock::release(handle);
        }
    }
}

impl Drop for AdvanceHold {
    fn drop(&mut self) {
        self.let_go();
    }
}

/// Take the case's `advance` once: the hold, or `None` when another process holds it. A ledger that ends in an
/// unfinished line is repaired here, by the one process allowed to; then, with `drain`, whatever was left beside the
/// ledger while nobody held `advance` (binding records, settles, gate answers) is folded in, before anything reads or
/// appends. A caller bringing a settle of its own passes no `drain` and appends it first.
pub fn try_acquire_advance(
    main_root: &Path,
    case_id: &str,
    drain: Option<&dyn ConsentPort>,
) -> Result<Option<AdvanceHold>, LedgerError> {
    let run_dir = ledger::run_dir(main_root, case_id)?;
    // Taking the lock creates its directory; never bring back a case that was deleted.
    if !run_dir.is_dir() {
        return Err(crate::status::case_not_found(case_id));
    }
    let resource = advance_resource(&run_dir);
    if let Some(parent) = resource.path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| LedgerError {
            code: "ledger-io",
            message: format!("the advance lock of \"{case_id}\" cannot be made: {e}"),
        })?;
    }
    let handle = match fgos_holder_lock::acquire(
        &resource,
        Mode::Ex,
        Wait::Try,
        fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
    ) {
        Acquire::Acquired(handle) => handle,
        Acquire::Held { .. } | Acquire::Timeout { .. } => return Ok(None),
        Acquire::Unavailable { reason, detail } => {
            return Err(LedgerError {
                code: "lock-unavailable",
                message: format!(
                    "the advance lock of \"{case_id}\" cannot be taken ({}): {detail}",
                    reason.as_str()
                ),
            })
        }
    };
    let hold = AdvanceHold {
        case_id: case_id.to_string(),
        handle: Some(handle),
    };
    ledger::write::recover_tail(main_root, &hold)?;
    if let Some(consent) = drain {
        crate::runtime::drain_case_inbox(main_root, &hold, consent)?;
    }
    Ok(Some(hold))
}

/// Hold the case for this process, refusing `case-advance-busy`, naming the holder, while another process holds it.
pub fn acquire_advance(
    main_root: &Path,
    case_id: &str,
    drain: Option<&dyn ConsentPort>,
) -> Result<AdvanceHold, LedgerError> {
    if let Some(hold) = try_acquire_advance(main_root, case_id, drain)? {
        return Ok(hold);
    }
    let holder = ledger::run_dir(main_root, case_id)
        .ok()
        .and_then(|dir| live_advance_holder(&dir))
        .flatten()
        .map_or_else(
            || "another process".to_string(),
            |pid| format!("process {pid}"),
        );
    Err(LedgerError {
        code: "case-advance-busy",
        message: format!("Workflow run \"{case_id}\" is already being advanced by {holder}; read progress with \"fgos workflow status {case_id}\" and retry once it parks or finishes"),
    })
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

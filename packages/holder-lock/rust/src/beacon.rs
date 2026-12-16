//! The commit-activity beacon: the "someone just committed here" hint the pre-commit hook leaves on the main
//! checkout (`<fgosDir>/` + [`BEACON_RELATIVE_PATH`], contract `main-checkout-activity.v1.json`).
//!
//! A beacon is a hint, not a lock. It lives in its own file, apart from the main-checkout mutex, so a commit never
//! blocks the next claim, land or `fgctl init`. The hook reads it (to refuse a second session's commit inside the
//! window) and writes it; `fgos lock-status` shows it; a session's own verbs may clear it when that session is done
//! with the checkout.
//!
//! Record: `{v:1, kind:'beacon', writer:{id, source}, writtenAt, windowMs, auditPid}`. `windowMs` is the one
//! duration field and the writer sets it; `auditPid` is for debugging only and liveness is never probed. A corrupt,
//! foreign-schema or unreadable beacon fails open: the hook warns and overwrites it.

use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The beacon's path under the state directory.
pub const BEACON_RELATIVE_PATH: [&str; 2] = ["runtime", "main-checkout-activity.json"];

/// The beacon file of a project's `.fgos` directory.
pub fn beacon_path(fgos_dir: &Path) -> PathBuf {
    BEACON_RELATIVE_PATH
        .iter()
        .fold(fgos_dir.to_path_buf(), |dir, part| dir.join(part))
}

/// A JS safe integer: a whole number within 2^53 - 1.
pub(crate) fn safe_integer(value: &Value) -> Option<i64> {
    const LIMIT: f64 = 9_007_199_254_740_991.0;
    let float = value.as_f64()?;
    (float.fract() == 0.0 && float.abs() <= LIMIT).then_some(float as i64)
}

/// The beacon's record when `raw` is a beacon this release knows: version 1, kind `beacon`, a writer with a
/// non-empty text id or a positive integer id, and a positive safe-integer `writtenAt` and `windowMs`.
pub fn parse_beacon(raw: &str) -> Option<Value> {
    let parsed: Value = serde_json::from_str(raw).ok()?;
    let object = parsed.as_object()?;
    if object.get("v").and_then(Value::as_f64) != Some(1.0) || object.get("kind")? != "beacon" {
        return None;
    }
    let writer = object.get("writer")?;
    if !writer.is_object() || writer_key(writer.get("id")?).is_none() {
        return None;
    }
    for key in ["writtenAt", "windowMs"] {
        if !safe_integer(object.get(key)?).is_some_and(|n| n > 0) {
            return None;
        }
    }
    Some(parsed)
}

/// A writer id as text: a non-empty string, or a positive safe integer; `None` for anything else.
fn writer_key(id: &Value) -> Option<String> {
    match id {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        number @ Value::Number(_) => safe_integer(number)
            .filter(|n| *n > 0)
            .map(|n| n.to_string()),
        _ => None,
    }
}

/// The writer id a caller names on a command line: all digits is the positive integer Identity prints for a
/// numeric id, anything else non-empty is a text id.
pub fn writer_id_from_text(text: &str) -> Option<Value> {
    if text.is_empty() {
        return None;
    }
    if text.bytes().all(|b| b.is_ascii_digit()) {
        let number = json!(text.parse::<u64>().ok()?);
        return safe_integer(&number).filter(|n| *n > 0).map(|_| number);
    }
    Some(json!(text))
}

/// What the beacon file holds.
#[derive(Debug, Clone, PartialEq)]
pub enum BeaconRead {
    None,
    /// Unparseable, or a schema this release does not know.
    Corrupt,
    Present {
        record: Value,
        raw: String,
    },
}

/// Reads the beacon; an error other than a missing file is the caller's to judge.
pub fn read_beacon(fgos_dir: &Path) -> io::Result<BeaconRead> {
    let raw = match fs::read(beacon_path(fgos_dir)) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(BeaconRead::None),
        Err(err) => return Err(err),
    };
    Ok(match parse_beacon(&raw) {
        Some(record) => BeaconRead::Present { record, raw },
        None => BeaconRead::Corrupt,
    })
}

/// Whether a commit may go ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Refuse,
}

/// The verdict on one commit: `reason` is `none`, `corrupt`, `same-writer`, `expired` or `other-writer-active`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judgement {
    pub decision: Decision,
    pub reason: &'static str,
    pub age_ms: Option<i64>,
    pub remaining_ms: Option<i64>,
}

impl Judgement {
    fn allow(reason: &'static str, age_ms: Option<i64>) -> Self {
        Self {
            decision: Decision::Allow,
            reason,
            age_ms,
            remaining_ms: None,
        }
    }
}

/// Decides whether `writer_id` may commit given what [`read_beacon`] returned: none, corrupt (fail-open), the same
/// writer or an elapsed window allow; a different writer inside its own `windowMs` refuses. A beacon dated further
/// in the future than its own window is treated as corrupt, so a clock step never blocks the checkout for long.
pub fn judge_beacon(read: &BeaconRead, writer_id: &Value, now_ms: i64) -> Judgement {
    let record = match read {
        BeaconRead::None => return Judgement::allow("none", None),
        BeaconRead::Corrupt => return Judgement::allow("corrupt", None),
        BeaconRead::Present { record, .. } => record,
    };
    if writer_key(&record["writer"]["id"]).is_some()
        && writer_key(&record["writer"]["id"]) == writer_key(writer_id)
    {
        return Judgement::allow("same-writer", None);
    }
    let written_at = safe_integer(&record["writtenAt"]).unwrap_or(0);
    let window_ms = safe_integer(&record["windowMs"]).unwrap_or(0);
    let age_ms = now_ms - written_at;
    if age_ms < -window_ms {
        return Judgement::allow("corrupt", None);
    }
    if age_ms <= window_ms {
        let age = age_ms.max(0);
        return Judgement {
            decision: Decision::Refuse,
            reason: "other-writer-active",
            age_ms: Some(age),
            remaining_ms: Some(window_ms - age),
        };
    }
    Judgement::allow("expired", Some(age_ms))
}

/// Publishes the beacon atomically through the durable-file door, replacing any previous one.
pub fn write_beacon(
    fgos_dir: &Path,
    writer_id: &Value,
    source: Option<&str>,
    window_ms: i64,
    now_ms: i64,
    audit_pid: u32,
) -> io::Result<Value> {
    let target = beacon_path(fgos_dir);
    let (Some(dir), Some(name)) = (target.parent(), target.file_name()) else {
        return Err(io::Error::other("the beacon path has no parent"));
    };
    fs::create_dir_all(dir)?;
    let record = json!({
        "v": 1,
        "kind": "beacon",
        "writer": { "id": writer_id, "source": source },
        "writtenAt": now_ms,
        "windowMs": window_ms,
        "auditPid": audit_pid,
    });
    fgos_durable_file::replace_durably(dir, &name.to_string_lossy(), record.to_string().as_bytes())
        .map_err(|err| io::Error::new(err.source.kind(), err.to_string()))?;
    Ok(record)
}

/// What clearing a beacon did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cleared {
    Cleared,
    NoBeacon,
    NotOwner,
    /// Left in place; the next hook run overwrites it.
    Corrupt,
}

impl Cleared {
    pub fn as_str(self) -> &'static str {
        match self {
            Cleared::Cleared => "cleared",
            Cleared::NoBeacon => "no-beacon",
            Cleared::NotOwner => "not-owner",
            Cleared::Corrupt => "corrupt",
        }
    }
}

/// Removes the beacon only when `writer_id` wrote it, re-reading it right before the unlink so a different
/// writer's fresh beacon is never removed.
pub fn clear_beacon_if_own(fgos_dir: &Path, writer_id: &Value) -> io::Result<Cleared> {
    let first = match read_beacon(fgos_dir)? {
        BeaconRead::None => return Ok(Cleared::NoBeacon),
        BeaconRead::Corrupt => return Ok(Cleared::Corrupt),
        BeaconRead::Present { record, raw } => (record, raw),
    };
    if writer_key(&first.0["writer"]["id"]) != writer_key(writer_id) {
        return Ok(Cleared::NotOwner);
    }
    match read_beacon(fgos_dir)? {
        BeaconRead::None => return Ok(Cleared::NoBeacon),
        BeaconRead::Present { raw, .. } if raw == first.1 => {}
        _ => return Ok(Cleared::NotOwner),
    }
    match fs::remove_file(beacon_path(fgos_dir)) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(Cleared::Cleared),
    }
}

/// The pre-commit hook's beacon step: the verdict, and the warnings a commit that goes ahead prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitGate {
    pub judgement: Judgement,
    pub warnings: Vec<String>,
}

/// Judges `writer_id`'s commit and, when it may go ahead, writes its beacon. A corrupt or unreadable beacon fails
/// open with a warning and is overwritten; a failed write warns and still passes, because the beacon is only a
/// hint. Written last, so a refused commit never leaves a beacon behind.
pub fn judge_and_write(
    fgos_dir: &Path,
    writer_id: &Value,
    source: Option<&str>,
    window_ms: i64,
    now_ms: i64,
    audit_pid: u32,
) -> CommitGate {
    let mut warnings = Vec::new();
    let read = match read_beacon(fgos_dir) {
        Ok(read) => read,
        Err(err) => {
            warnings.push(format!(
                "the main-checkout activity beacon could not be read ({err}); overwriting it."
            ));
            BeaconRead::Corrupt
        }
    };
    let judgement = judge_beacon(&read, writer_id, now_ms);
    if judgement.decision == Decision::Refuse {
        return CommitGate {
            judgement,
            warnings,
        };
    }
    if judgement.reason == "corrupt" && warnings.is_empty() {
        warnings.push(
            "the main-checkout activity beacon could not be read; overwriting it.".to_owned(),
        );
    }
    if let Err(err) = write_beacon(fgos_dir, writer_id, source, window_ms, now_ms, audit_pid) {
        warnings.push(format!(
            "could not write the main-checkout activity beacon ({err})."
        ));
    }
    CommitGate {
        judgement,
        warnings,
    }
}

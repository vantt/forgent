//! What a rotation request may carry, and the lineage files every rotation step appends to (was the rule half of
//! `src/session-rotation/rotate.mjs`). A request names a head lineage, a reason and, from a Stop hook, the stop facts
//! and the measure it decided on; anything else is refused by code (`bad-reason`, `bad-stop-facts`, `bad-measure`).
//! The files are those of `packages/session-host/contracts/rotation-files.v1.json`: `incidents.jsonl`,
//! `stop-trace.jsonl` (cut to its newest lines once it passes its bound) and `rotation.log`, all best effort, and the
//! one-line JSON records (`rotation.json`, `answered.json`, `request-<id>.json`) replaced atomically.

use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use serde_json::{json, Map, Value};

use super::handoff_writer::HANDOFF_REASONS;

/// The reasons a rotation may be asked for: every handoff reason but `sleep`, which stops a head and never launches
/// a successor.
pub fn rotation_reasons() -> Vec<&'static str> {
    HANDOFF_REASONS
        .iter()
        .copied()
        .filter(|r| *r != "sleep")
        .collect()
}
/// The reason of a stop that measured below soft: nothing is rotated, the stop is only recorded.
pub const NO_ROTATION_REASON: &str = "none";
/// Longest text a stop fact or an answer may carry.
pub const MAX_TEXT: usize = 8000;
/// Most portfolio paths a stop may name.
pub const MAX_LIST: usize = 50;
pub const STOP_TRACE_FILE: &str = "stop-trace.jsonl";
const TRACE_MAX_BYTES: u64 = 256 * 1024;
const TRACE_KEEP_LINES: usize = 500;
const FILE_MODE: u32 = 0o600;
const DIR_MODE: u32 = 0o700;
const STOP_FACT_KEYS: &[&str] = &[
    "sessionId",
    "portfolio",
    "delta",
    "lastAssistantMessage",
    "pendingQuestion",
    "sessionCrons",
    "backgroundTasks",
    "quota",
];
const CRON_FACT_KEYS: &[&str] = &["schedule", "prompt", "recurring"];
const TASK_FACT_KEYS: &[&str] = &["id", "command", "description"];
const MEASURE_SOURCES: &[&str] = &["sidecar", "transcript"];

/// A request refused by code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
    pub message: String,
}

fn refused(code: &'static str, message: impl Into<String>) -> Refused {
    Refused {
        code,
        message: message.into(),
    }
}

/// Text in JavaScript's UTF-16 units, as the Node checks counted it.
fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

fn bounded_text(value: &Value) -> bool {
    value.as_str().is_some_and(|t| units(t) <= MAX_TEXT)
}

/// The stop facts `{ sessionId?, portfolio?, delta?, lastAssistantMessage?, pendingQuestion?, sessionCrons?,
/// backgroundTasks?, quota? }` checked and bounded; absent or null is none, anything else is `bad-stop-facts`.
pub fn check_stop_facts(facts: Option<&Value>) -> Result<Map<String, Value>, Refused> {
    let bad = |m: String| refused("bad-stop-facts", m);
    let facts = match facts {
        None | Some(Value::Null) => return Ok(Map::new()),
        Some(Value::Object(o)) => o,
        Some(_) => return Err(bad("stopFacts must be an object".into())),
    };
    for (key, value) in facts {
        if !STOP_FACT_KEYS.contains(&key.as_str()) {
            return Err(bad(format!(
                "unknown stop fact {}",
                Value::from(key.as_str())
            )));
        }
        match key.as_str() {
            "portfolio" => {
                let ok = value.as_array().is_some_and(|list| {
                    list.len() <= MAX_LIST
                        && list
                            .iter()
                            .all(|p| p.as_str().is_some_and(|p| !p.is_empty() && units(p) <= 300))
                });
                if !ok {
                    return Err(bad(format!("portfolio must be at most {MAX_LIST} paths")));
                }
            }
            "sessionCrons" | "backgroundTasks" => {
                let Some(list) = value.as_array().filter(|l| l.len() <= 20) else {
                    return Err(bad(format!("{key} must be an array of at most 20 entries")));
                };
                let allowed = if key == "sessionCrons" {
                    CRON_FACT_KEYS
                } else {
                    TASK_FACT_KEYS
                };
                for item in list {
                    let Some(item) = item.as_object() else {
                        return Err(bad(format!("{key} entries must be objects")));
                    };
                    for (field, val) in item {
                        if !allowed.contains(&field.as_str()) {
                            return Err(bad(format!(
                                "unknown {key} entry field {}",
                                Value::from(field.as_str())
                            )));
                        }
                        if field == "recurring" {
                            if !val.is_boolean() {
                                return Err(bad(format!(
                                    "{key} entry field recurring must be a boolean"
                                )));
                            }
                        } else if !bounded_text(val) {
                            return Err(bad(format!(
                                "{key} entry field {field} must be a string of at most {MAX_TEXT} characters"
                            )));
                        }
                    }
                }
            }
            "quota" => {
                let Some(quota) = value.as_object() else {
                    return Err(bad("quota must be an object".into()));
                };
                for (field, val) in quota {
                    match field.as_str() {
                        "weeklyUsed" => {}
                        "resetsAt" if val.is_null() || bounded_text(val) => {}
                        "resetsAt" => {
                            return Err(bad("quota field resetsAt must be a string".into()))
                        }
                        _ => {
                            return Err(bad(format!(
                                "unknown quota field {}",
                                Value::from(field.as_str())
                            )))
                        }
                    }
                }
                if !quota.get("weeklyUsed").is_some_and(Value::is_number) {
                    return Err(bad("quota field weeklyUsed must be a number".into()));
                }
            }
            _ if value.is_null() || bounded_text(value) => {}
            _ => {
                return Err(bad(format!(
                    "{key} must be a string of at most {MAX_TEXT} characters"
                )))
            }
        }
    }
    Ok(facts.clone())
}

/// What a stop measured and decided, `{ fraction, source, stale, decision }` exactly; absent is none, anything else
/// is `bad-measure`.
pub fn check_measure(measure: Option<&Value>) -> Result<Option<Value>, Refused> {
    let bad = |m: String| refused("bad-measure", m);
    let Some(measure) = measure else {
        return Ok(None);
    };
    let Some(m) = measure.as_object() else {
        return Err(bad("measure must be an object".into()));
    };
    if let Some(extra) = m
        .keys()
        .find(|k| !["fraction", "source", "stale", "decision"].contains(&k.as_str()))
    {
        return Err(bad(format!(
            "unknown measure field {}",
            Value::from(extra.as_str())
        )));
    }
    let fraction = m.get("fraction").unwrap_or(&Value::Null);
    if !fraction.is_null() && !fraction.as_f64().is_some_and(|f| f.is_finite() && f >= 0.0) {
        return Err(bad(
            "fraction must be a number of at least 0, or null".into()
        ));
    }
    let source = m.get("source").unwrap_or(&Value::Null);
    if !source.is_null()
        && !source
            .as_str()
            .is_some_and(|s| MEASURE_SOURCES.contains(&s))
    {
        return Err(bad(format!(
            "source must be {}, or null",
            MEASURE_SOURCES.join(" or ")
        )));
    }
    if !m.get("stale").is_some_and(Value::is_boolean) {
        return Err(bad("stale must be a boolean".into()));
    }
    let decision = m
        .get("decision")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if decision.is_empty() || units(decision) > 60 {
        return Err(bad("decision must be a string of 1 to 60 characters".into()));
    }
    Ok(Some(
        json!({ "fraction": fraction, "source": source, "stale": m["stale"], "decision": decision }),
    ))
}

/// The reason of a request: a rotation reason, or [`NO_ROTATION_REASON`] when the request carries a measure (a stop
/// that is only recorded).
pub fn check_reason(reason: Option<&Value>, measured: bool) -> Result<String, Refused> {
    let text = reason.and_then(Value::as_str);
    match text {
        Some(NO_ROTATION_REASON) if measured => Ok(NO_ROTATION_REASON.to_owned()),
        Some(r) if rotation_reasons().contains(&r) => Ok(r.to_owned()),
        _ => Err(refused(
            "bad-reason",
            format!(
                "reason must be one of {}, got {}",
                rotation_reasons().join(", "),
                reason.map_or("undefined".to_owned(), Value::to_string)
            ),
        )),
    }
}

/// `true` for the 16 lowercase hex characters of a rotation id.
pub fn is_rotation_id(id: &str) -> bool {
    id.len() == 16
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The line of a handoff that carries the rotation id the successor echoes.
pub fn rotation_id_line(id: &str) -> String {
    format!("Rotation id: {id}")
}

// ---- lineage files ----------------------------------------------------------------------------------

fn make_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(DIR_MODE)
        .create(dir)
}

fn append(file: &Path, line: &str) -> std::io::Result<()> {
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .mode(FILE_MODE)
        .open(file)?
        .write_all(line.as_bytes())
}

/// One JSON record of `dir`, or `None` when it is missing or not JSON.
pub fn read_json(file: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// Replaces `dir/name` atomically with `value` as one JSON line (mode 0600, folder 0700).
pub fn write_json(dir: &Path, name: &str, value: &Value) -> std::io::Result<()> {
    make_dir(dir)?;
    let mut bytes = value.to_string().into_bytes();
    bytes.push(b'\n');
    fgos_durable_file::replace_durably_with_mode(dir, name, &bytes, FILE_MODE)
        .map(drop)
        .map_err(|e| std::io::Error::other(e.to_string()))
}

fn stamped(at: &str, line: &Value) -> String {
    let mut record = Map::new();
    record.insert("at".into(), json!(at));
    if let Value::Object(fields) = line {
        record.extend(fields.clone());
    }
    format!("{}\n", Value::Object(record))
}

/// Appends one line to the lineage's `incidents.jsonl`; best effort, the returned reason is the record that matters.
pub fn incident(dir: &Path, at: &str, line: &Value) {
    let _ = make_dir(dir).and_then(|()| append(&dir.join("incidents.jsonl"), &stamped(at, line)));
}

/// Appends one line for a stop to `stop-trace.jsonl`, cut to its newest lines once it passes its byte bound; best
/// effort, the rotation never depends on it.
pub fn record_stop_trace(dir: &Path, at: &str, line: &Value) {
    let file = dir.join(STOP_TRACE_FILE);
    let _ = make_dir(dir)
        .and_then(|()| append(&file, &stamped(at, line)))
        .and_then(|()| {
            if std::fs::metadata(&file)?.len() <= TRACE_MAX_BYTES {
                return Ok(());
            }
            let text = std::fs::read_to_string(&file)?;
            let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
            let kept = lines[lines.len().saturating_sub(TRACE_KEEP_LINES)..].join("\n");
            fgos_durable_file::replace_durably_with_mode(
                dir,
                STOP_TRACE_FILE,
                format!("{kept}\n").as_bytes(),
                FILE_MODE,
            )
            .map(drop)
            .map_err(|e| std::io::Error::other(e.to_string()))
        });
}

/// Appends `[<at>] <message>` to the lineage's `rotation.log`; best effort.
pub fn log_rotation(dir: &Path, at: &str, message: &str) {
    let _ = make_dir(dir)
        .and_then(|()| append(&dir.join("rotation.log"), &format!("[{at}] {message}\n")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_facts_are_bounded_and_named_and_a_quota_needs_a_weekly_number() {
        let ok = json!({ "sessionId": "s", "portfolio": ["a.md"], "sessionCrons": [{ "schedule": "* * * * *", "prompt": "p", "recurring": false }],
            "backgroundTasks": [{ "id": "1", "command": "c" }], "quota": { "weeklyUsed": 0.9, "resetsAt": null }, "delta": null });
        assert_eq!(check_stop_facts(Some(&ok)).unwrap().len(), 6);
        assert!(check_stop_facts(None).unwrap().is_empty());
        for bad in [
            json!([]),
            json!({ "nope": 1 }),
            json!({ "portfolio": [""] }),
            json!({ "portfolio": vec!["a"; 51] }),
            json!({ "sessionCrons": [{ "when": "x" }] }),
            json!({ "sessionCrons": [{ "recurring": "yes" }] }),
            json!({ "backgroundTasks": [1] }),
            json!({ "quota": { "resetsAt": "x" } }),
            json!({ "quota": { "weeklyUsed": 1, "extra": 1 } }),
            json!({ "delta": "x".repeat(MAX_TEXT + 1) }),
        ] {
            assert_eq!(
                check_stop_facts(Some(&bad)).unwrap_err().code,
                "bad-stop-facts",
                "{bad}"
            );
        }
    }

    #[test]
    fn a_measure_names_exactly_its_four_fields_and_none_is_a_reason_only_beside_a_measure() {
        let m = json!({ "fraction": 0.4, "source": "sidecar", "stale": false, "decision": "below-soft" });
        assert_eq!(check_measure(Some(&m)).unwrap(), Some(m.clone()));
        for bad in [
            json!({ "fraction": -1, "source": null, "stale": false, "decision": "d" }),
            json!({ "fraction": null, "source": "x", "stale": false, "decision": "d" }),
            json!({ "fraction": null, "source": null, "stale": 1, "decision": "d" }),
            json!({ "fraction": null, "source": null, "stale": true, "decision": "" }),
            json!({ "extra": 1 }),
            json!(1),
        ] {
            assert_eq!(
                check_measure(Some(&bad)).unwrap_err().code,
                "bad-measure",
                "{bad}"
            );
        }
        assert_eq!(check_reason(Some(&json!("none")), true).unwrap(), "none");
        assert_eq!(
            check_reason(Some(&json!("none")), false).unwrap_err().code,
            "bad-reason"
        );
        assert_eq!(
            check_reason(Some(&json!("sleep")), false).unwrap_err().code,
            "bad-reason"
        );
        assert_eq!(check_reason(None, false).unwrap_err().code, "bad-reason");
        assert_eq!(
            check_reason(Some(&json!("release")), false).unwrap(),
            "release"
        );
    }

    #[test]
    fn the_stop_trace_keeps_its_newest_lines_once_it_passes_its_size_bound() {
        let dir = super::super::TestDir::new("rot-request", "trace");
        let big = "x".repeat(480);
        for i in 0..600 {
            record_stop_trace(&dir, "t", &json!({ "i": i, "pad": big }));
        }
        let text = std::fs::read_to_string(dir.join(STOP_TRACE_FILE)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert!(
            lines.len() < 600 && lines.last().unwrap().contains("\"i\":599"),
            "{}",
            lines.len()
        );
        assert!(lines[0].starts_with("{\"at\":\"t\""));
    }
}

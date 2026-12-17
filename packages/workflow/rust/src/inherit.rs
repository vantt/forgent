//! What a new case may take over from a closed case of the same plan.
//!
//! A successor case starts from the same request on the same commit; making it reach `decisions-locked` and
//! `plan-validated` again spends dispatches on answers already given. A milestone is taken over only when nothing it
//! was reached on has moved: the source case is closed, ran the same guide on the same request and the same base
//! commit, reached the milestone for real, and the milestone is a non-delivery one that no `must` row binds to a
//! tree or a person. `workflow propose` reads this side; the case start records what it takes over.

use std::path::Path;
use std::time::SystemTime;

use sha2::Digest;

use fgos_execution::case_paths::runs_root;
use serde_json::{json, Value};

use crate::ledger::{self, event_type, fgos_dir, payload};
use crate::projection::{is_delivery_milestone, read_case_projection};
use crate::propose::Refused;

/// Milestones a case may take over: produced by an activity that writes nothing, and named by no `must` row.
fn inheritable_milestones(guide: &Value) -> Vec<String> {
    let list = |key: &str| {
        guide
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let bound: Vec<String> = list("must")
        .iter()
        .filter_map(|row| row.get("subject").and_then(Value::as_str))
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    let mut produced: Vec<String> = Vec::new();
    for activity in list("activities") {
        if activity.get("effects").and_then(Value::as_str) != Some("none") {
            continue;
        }
        for id in activity
            .get("produces")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !produced.iter().any(|known| known == id) {
                produced.push(id.to_string());
            }
        }
    }
    produced
        .into_iter()
        .filter(|id| {
            id != "request-received" && !bound.contains(id) && !is_delivery_milestone(guide, id)
        })
        .collect()
}

/// A ledger is only worth parsing when its raw bytes carry both marks of a closed case; a playbook run carries
/// neither, and the cases it cannot be are never parsed.
const CLOSED_CASE_MARKS: [&str; 2] = ["\"type\":\"case.opened\"", "\"type\":\"case.closed\""];

/// The cases [`inherit_from`] may be asked about, newest first: those whose ledger carries `case.opened` and
/// `case.closed`.
pub fn inherit_candidates(main_root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(runs_root(&fgos_dir(main_root))) else {
        return Vec::new();
    };
    let closed_looking = |id: &str| {
        ledger::events_file(main_root, id)
            .ok()
            .and_then(|file| std::fs::read(file).ok())
            .is_some_and(|bytes| {
                let text = String::from_utf8_lossy(&bytes);
                CLOSED_CASE_MARKS.iter().all(|mark| text.contains(mark))
            })
    };
    let mut found: Vec<(String, SystemTime)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|entry| {
            let id = entry.file_name().to_string_lossy().into_owned();
            if !closed_looking(&id) {
                return None;
            }
            let at = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            Some((id, at))
        })
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.1));
    found.into_iter().map(|(id, _)| id).collect()
}

fn refuse(code: &str, detail: String) -> Refused {
    Refused::new(code, format!("--inherit {detail}"))
}

/// What a new case running `guide` (digest `guide_sha256`) on the request digested `request_digest` from
/// `base_commit` may take over from the closed case `from_case_id`: `{ fromCase, baseCommit, requestDigest,
/// milestones: [{ milestone, subjectDigest, receipts, outcome }] }`.
///
/// Refused `inherit-source-unknown`, `inherit-source-open`, `inherit-guide-differs`, `inherit-request-differs`,
/// `inherit-base-differs` or `inherit-nothing`.
pub fn inherit_from(
    main_root: &Path,
    from_case_id: &str,
    guide: &Value,
    guide_sha256: &str,
    request_digest: &str,
    base_commit: Option<&str>,
) -> Result<Value, Refused> {
    let unknown = || {
        refuse(
            "inherit-source-unknown",
            format!("names case \"{from_case_id}\", which does not exist"),
        )
    };
    let events = ledger::read_events(main_root, from_case_id, true).map_err(|_| unknown())?;
    let opened = events
        .iter()
        .find(|e| event_type(e) == "case.opened")
        .map(payload)
        .ok_or_else(unknown)?;
    if !events.iter().any(|e| event_type(e) == "case.closed") {
        return Err(refuse(
            "inherit-source-open",
            format!("case \"{from_case_id}\" is still open; close it first, so what it reached is final"),
        ));
    }
    if opened
        .get("guide")
        .and_then(|g| g.get("sha256"))
        .and_then(Value::as_str)
        != Some(guide_sha256)
    {
        return Err(refuse(
            "inherit-guide-differs",
            format!("case \"{from_case_id}\" ran another guide or another version of it"),
        ));
    }
    if opened.get("requestDigest").and_then(Value::as_str) != Some(request_digest) {
        return Err(refuse(
            "inherit-request-differs",
            format!("case \"{from_case_id}\" served another request"),
        ));
    }
    let recorded = opened.get("baseCommit").and_then(Value::as_str);
    let Some(base) = base_commit.filter(|b| !b.is_empty() && recorded == Some(*b)) else {
        return Err(refuse(
            "inherit-base-differs",
            format!(
                "case \"{from_case_id}\" started on {}, this one starts on {}",
                recorded.unwrap_or("an unrecorded commit"),
                base_commit.filter(|b| !b.is_empty()).unwrap_or("no commit")
            ),
        ));
    };
    let read = read_case_projection(main_root, from_case_id, true).map_err(|_| unknown())?;
    let milestones: Vec<Value> = inheritable_milestones(guide)
        .into_iter()
        .filter_map(|id| {
            let entry = read.projection.get("milestones")?.get(&id)?;
            let digest = entry
                .get("digest")
                .filter(|d| d.as_str().is_some_and(|s| !s.is_empty()))?;
            (entry.get("state").and_then(Value::as_str) == Some("achieved")).then(|| {
                let mut item = json!({
                    "milestone": id,
                    "subjectDigest": digest,
                    "receipts": entry.get("receipts").cloned().unwrap_or_else(|| json!([])),
                    "outcome": entry.get("outcome").cloned().unwrap_or(Value::Null),
                });
                // A pinned subject goes with the milestone, so the new case sees the same file go stale (RUL-WF-44).
                for key in ["subjectFiles", "subjectRoot"] {
                    if let Some(value) = entry.get(key).filter(|v| !v.is_null()) {
                        item[key] = value.clone();
                    }
                }
                item
            })
        })
        .collect();
    if milestones.is_empty() {
        return Err(refuse(
            "inherit-nothing",
            format!("case \"{from_case_id}\" reached no milestone that may be taken over"),
        ));
    }
    Ok(
        json!({ "fromCase": from_case_id, "baseCommit": base, "requestDigest": request_digest, "milestones": milestones }),
    )
}

/// The closed case a new case running `guide` on `request` from `base_commit` continues, if one fits: the newest
/// candidate whose own guards pass ([`inherit_from`] is the one door for what may be taken over).
pub fn find_inherit(
    main_root: &Path,
    guide: &Value,
    request: &str,
    base_commit: Option<&str>,
) -> Option<Value> {
    let guide_sha256 = crate::definition::json_sha256(guide);
    let hex: String = sha2::Sha256::digest(request.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let request_digest = format!("sha256:{hex}");
    inherit_candidates(main_root).into_iter().find_map(|id| {
        inherit_from(
            main_root,
            &id,
            guide,
            &guide_sha256,
            &request_digest,
            base_commit,
        )
        .ok()
    })
}

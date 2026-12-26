//! The digest a milestone's subject has now: a declared set of artifacts, never a branch. A subject digest is
//! `sha256:` + the hex digest of `JSON.stringify` of its entries. A playbook step's subject is the reports its Unit
//! runs left; a delivery milestone's subject is the tree under the paths its reservation could write. A subject that
//! cannot be known has no digest (`None`), so only that milestone fails closed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use fgos_execution::handoff::sha256_hex;
use fgos_execution::handoff_reports::report_digest_of_seat;
use fgos_execution::js::{self, truthy};
use fgos_execution::seat_resolver::seat_key_of;
use serde_json::{json, Value};

use crate::ledger::state::key_of;
use crate::ledger::{event_type, payload};
use crate::projection::{is_delivery_milestone, items, CurrentDigests};

fn prefixed(text: &str) -> String {
    format!("sha256:{}", sha256_hex(text.as_bytes()))
}

/// What a milestone's subject is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    /// Every named file must exist; the digest covers each path and its bytes.
    Files(Vec<String>),
    /// The files under each path (a path with nothing under it counts as empty, so a file that appears later changes
    /// the digest); `.fgos` is never part of a subject.
    Tree(Vec<String>),
}

fn walk_files(abs: &Path, rel: &str, out: &mut Vec<String>) -> std::io::Result<()> {
    let meta = match std::fs::symlink_metadata(abs) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if meta.is_dir() {
        if rel == ".fgos" || rel.ends_with("/.fgos") {
            return Ok(());
        }
        let mut names: Vec<String> = std::fs::read_dir(abs)?
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<Result<_, _>>()?;
        names.sort();
        for name in names {
            let child = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            walk_files(&abs.join(&name), &child, out)?;
        }
    } else if meta.is_file() {
        out.push(rel.to_string());
    }
    Ok(())
}

fn file_hex(path: &Path) -> std::io::Result<String> {
    Ok(sha256_hex(&std::fs::read(path)?))
}

/// The digest of one subject read against `root`, `None` when it cannot be known.
pub fn digest_subject(subject: &Subject, root: &Path) -> Option<String> {
    let mut entries = Vec::new();
    match subject {
        Subject::Files(files) => {
            let mut files = files.clone();
            files.sort();
            for file in files {
                let abs = root.join(&file);
                if !std::fs::metadata(&abs).ok()?.is_file() {
                    return None;
                }
                entries.push(json!([file, file_hex(&abs).ok()?]));
            }
        }
        Subject::Tree(paths) => {
            let mut paths = paths.clone();
            paths.sort();
            for entry in paths {
                let mut found = Vec::new();
                walk_files(&root.join(&entry), entry.trim_end_matches('/'), &mut found).ok()?;
                for rel in &found {
                    entries.push(json!([rel, file_hex(&root.join(rel)).ok()?]));
                }
                if found.is_empty() {
                    entries.push(json!([entry, null]));
                }
            }
        }
    }
    Some(prefixed(&js::json(&Value::Array(entries))))
}

/// The digest of what Unit runs reported: the bytes of the report file of every named seat as they lie now. A report
/// that cannot be read makes the digest unknown. A report two seats share counts once.
pub fn digest_unit_run_reports(
    units: &[(String, Vec<String>)],
    main_root: &Path,
) -> Option<String> {
    let mut units = units.to_vec();
    units.sort_by(|a, b| js::locale_compare(&a.0, &b.0));
    let mut by_path: Vec<(String, Value)> = Vec::new();
    for (unit_run_id, mut seats) in units {
        seats.sort();
        for seat in seats {
            let report = report_digest_of_seat(&unit_run_id, &seat, main_root).ok()?;
            let path = key_of(report.get("path"));
            let sha = report.get("sha256").cloned().unwrap_or(Value::Null);
            match by_path.iter_mut().find(|(p, _)| *p == path) {
                Some(slot) => slot.1 = sha,
                None => by_path.push((path, sha)),
            }
        }
    }
    let values: Vec<Value> = by_path.into_iter().map(|(_, sha)| sha).collect();
    Some(prefixed(&js::json(&Value::Array(values))))
}

/// The completed Unit runs of `step_ids`, each with the seats whose results carry a run result.
pub(crate) fn unit_runs_of(
    state: &Value,
    step_ids: &[String],
) -> Option<Vec<(String, Vec<String>)>> {
    let mut runs = Vec::new();
    for step_id in step_ids {
        let units = state
            .get("steps")
            .and_then(|s| s.get(step_id))
            .and_then(|s| s.get("units"));
        for unit in units
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|u| u.values())
        {
            if !truthy(unit.get("unitRunId")) || unit.get("status") != Some(&json!("completed")) {
                continue;
            }
            let mut seats: Vec<String> = Vec::new();
            for result in items(unit.get("results")) {
                if !truthy(result.get("runResult")) {
                    continue;
                }
                // A seat with no name has no report to digest.
                let seat = seat_key_of(result).and_then(Value::as_str)?.to_string();
                if !seats.contains(&seat) {
                    seats.push(seat);
                }
            }
            runs.push((key_of(unit.get("unitRunId")), seats));
        }
    }
    Some(runs)
}

/// The digest of the subject a step's milestones stand for, read from the reports its Units left: the step's own
/// Units, or, for a step that is a gate or has no Units, the Units of the steps it builds on (what the gate question
/// shows is what an answer approves).
pub fn step_subject_digest(state: &Value, step_id: &str, main_root: &Path) -> Option<String> {
    let step = items(state.get("workflow").and_then(|w| w.get("steps")))
        .iter()
        .find(|s| s.get("id").and_then(Value::as_str) == Some(step_id));
    let own = step.is_some_and(|s| !truthy(s.get("gate")) && !items(s.get("units")).is_empty());
    let from: Vec<String> = if own {
        vec![step_id.to_string()]
    } else {
        items(step.and_then(|s| s.get("dependsOn")))
            .iter()
            .map(|d| key_of(Some(d)))
            .collect()
    };
    digest_unit_run_reports(&unit_runs_of(state, &from)?, main_root)
}

/// The digest every milestone of a completed step has now, by milestone id.
pub fn playbook_subject_digests(state: &Value, guide: &Value, main_root: &Path) -> CurrentDigests {
    let mut digests = CurrentDigests::new();
    for activity in items(guide.get("activities")) {
        let id = key_of(activity.get("id"));
        let status = state
            .get("steps")
            .and_then(|s| s.get(&id))
            .and_then(|s| s.get("status"));
        if status != Some(&json!("completed")) {
            continue;
        }
        let digest = step_subject_digest(state, &id, main_root);
        for milestone in items(activity.get("produces")) {
            digests.insert(key_of(Some(milestone)), digest.clone());
        }
    }
    digests
}

/// The digest each delivery milestone's subject has now: the tree under the paths its achieving settle's reservation
/// could write, in the worktree it wrote in. A milestone whose subject cannot be named (a pattern in the middle of a
/// path) or whose worktree is gone has no current digest, so it is never called stale from a guess.
pub fn delivery_subject_digests(
    events: &[Value],
    milestones: &Value,
    guide: &Value,
    main_root: &Path,
) -> CurrentDigests {
    let mut reservations: BTreeMap<String, &Value> = BTreeMap::new();
    for event in events.iter().filter(|e| event_type(e) == "reservation") {
        reservations.insert(key_of(payload(event).get("reservationId")), payload(event));
    }
    let mut current = CurrentDigests::new();
    for (milestone, entry) in milestones.as_object().into_iter().flatten() {
        // The subject comes from the settle the fold accepted for the milestone; a refused settle names none.
        if !is_delivery_milestone(guide, milestone) || !truthy(entry.get("reservationId")) {
            continue;
        }
        let reservation = reservations
            .get(&key_of(entry.get("reservationId")))
            .copied();
        let paths: Vec<String> = items(reservation.and_then(|r| r.get("writes")))
            .iter()
            .map(|w| {
                let w = key_of(Some(w));
                w.strip_suffix("/**")
                    .or_else(|| w.strip_suffix("/*"))
                    .map(str::to_string)
                    .unwrap_or(w)
            })
            .collect();
        let root: PathBuf = match reservation
            .and_then(|r| r.get("worktree"))
            .filter(|v| !v.is_null())
        {
            Some(w) => PathBuf::from(key_of(Some(w))),
            None => main_root.to_path_buf(),
        };
        let named = !paths.is_empty()
            && !paths
                .iter()
                .any(|w| w.contains(['*', '?', '[', ']', '{', '}']));
        if named && root.exists() {
            current.insert(
                milestone.clone(),
                digest_subject(&Subject::Tree(paths), &root),
            );
        }
    }
    current
}

/// What a plan file's author wrote. The fields a record writes into a plan belong to the layer above, which installs
/// the reading here; with none installed every byte counts, so a check is asked for again rather than carried over.
static AUTHORED: OnceLock<fn(&str) -> String> = OnceLock::new();

pub fn install_authored_content(reading: fn(&str) -> String) {
    let _ = AUTHORED.set(reading);
}

/// The files of the plan `plans/<dir>` under `root`, `plan.md` and its phase files, with their text. `None` when
/// `plan.md` or one of them cannot be read.
pub fn plan_texts(root: &Path, dir: &str) -> Option<Vec<(String, String)>> {
    if dir.is_empty() || dir == ".." || dir.contains(['/', '\\']) {
        return None;
    }
    let base = root.join("plans").join(dir);
    let mut names: Vec<String> = std::fs::read_dir(&base)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n == "plan.md" || (n.starts_with("phase") && n.ends_with(".md")))
        .collect();
    names.sort();
    if !names.iter().any(|n| n == "plan.md") {
        return None;
    }
    names
        .into_iter()
        .map(|n| std::fs::read_to_string(base.join(&n)).ok().map(|t| (n, t)))
        .collect()
}

/// The digest of what a plan's author wrote ([`install_authored_content`]).
pub fn plan_content_digest(root: &Path, dir: &str) -> Option<String> {
    let entries: Vec<Value> = plan_texts(root, dir)?
        .into_iter()
        .map(|(name, text)| {
            let text = AUTHORED.get().map_or(text.clone(), |read| read(&text));
            json!([name, sha256_hex(text.as_bytes())])
        })
        .collect();
    Some(prefixed(&js::json(&Value::Array(entries))))
}

/// The current digest of each milestone whose settle pinned named files as its subject (`subjectFiles`, RUL-WF-44: a
/// validation's `plan.md`), read in the tree the settle read them in (`subjectRoot`) while it exists, else the main
/// checkout. A file that is gone has no digest, so its milestone reads stale.
pub fn pinned_file_digests(milestones: &Value, main_root: &Path) -> CurrentDigests {
    let mut current = CurrentDigests::new();
    for (milestone, entry) in milestones.as_object().into_iter().flatten() {
        let root = entry
            .get("subjectRoot")
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .filter(|r| r.is_dir())
            .unwrap_or_else(|| main_root.to_path_buf());
        // A plan-scoped check is pinned to the plan's authored content, not to the bytes of one file.
        if let Some(dir) = entry.get("subjectPlan").and_then(Value::as_str) {
            current.insert(milestone.clone(), plan_content_digest(&root, dir));
            continue;
        }
        let files: Vec<String> = items(entry.get("subjectFiles"))
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        if files.is_empty()
            || files
                .iter()
                .any(|f| Path::new(f).is_absolute() || f.split('/').any(|p| p == ".."))
        {
            continue;
        }
        current.insert(
            milestone.clone(),
            digest_subject(&Subject::Files(files), &root),
        );
    }
    current
}

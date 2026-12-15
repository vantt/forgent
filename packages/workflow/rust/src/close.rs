//! Closing a case and retiring finished ones. [`close_case_under_hold`] is the one place a case is closed, so `fgos
//! workflow close` and a Playbook proposer that finished its case close it by the same rules: refused while a closure
//! milestone is stale or a consent gate is parked; every binding whose attempt is quiet is released, the others are
//! kept and named.
//!
//! [`prune_finished_cases`] removes a case that ended long ago, its ledger, and the Unit runs it names together: Unit
//! runs first, the ledger last, so a failure half-way leaves the ledger to name what is still there. What is kept, and
//! why, is the result: an open or failed case, one an open case inherits from or reads a report of, one a worktree
//! binding names, and any Unit run Execution keeps. Workflow decides only that a case goes whole and which runs a case
//! names; Unit runs no case names (plain `fgos run`) are never touched.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fgos_execution::case_paths::{is_case_id, runs_root};
use fgos_execution::js;
use fgos_execution::run_facts::Verdict;
use serde_json::{json, Value};

use crate::admission::consent::ConsentPort;
use crate::bindings::{list_binding_records, unbind_worktree};
use crate::ledger::state::key_of;
use crate::ledger::write::{append_event, now_iso};
use crate::ledger::{
    event_type, events_file, fgos_dir, payload, read_events, run_dir, LedgerError,
};
use crate::lock::{try_acquire_advance, AdvanceHold};
use crate::projection::{items, read_case_projection};

/// What closing a case did.
#[derive(Debug, Clone, PartialEq)]
pub enum Closed {
    /// `case.closed` is on the ledger; the bindings released, and the ones kept with why.
    Done {
        unbound: Vec<String>,
        kept: Vec<Value>,
    },
    /// The case was closed already (`case-closed`).
    AlreadyClosed,
    /// The case cannot close (`close-refused`), for these reasons.
    Refused(Vec<String>),
}

/// Close the case `hold` holds, recording `reason` on the ledger.
pub fn close_case_under_hold(
    main_root: &Path,
    hold: &AdvanceHold,
    reason: Option<&str>,
) -> Result<Closed, LedgerError> {
    let read = read_case_projection(main_root, hold.case_id(), false)?;
    let projection = &read.projection;
    if projection.get("open") != Some(&Value::Bool(true)) {
        return Ok(Closed::AlreadyClosed);
    }
    let closable = &projection["closable"];
    if closable.get("ok") != Some(&Value::Bool(true)) {
        let reasons = items(closable.get("reasons"))
            .iter()
            .map(|r| key_of(Some(r)))
            .collect();
        return Ok(Closed::Refused(reasons));
    }
    let mut closed = json!({ "closedAt": now_iso() });
    if let Some(reason) = reason.filter(|r| !r.is_empty()) {
        closed["reason"] = json!(reason);
    }
    append_event(main_root, hold, "case.closed", closed)?;
    let (mut unbound, mut kept) = (Vec::new(), Vec::new());
    for binding in items(projection.get("bindings")) {
        let key = key_of(binding.get("key"));
        let generation = binding.get("generation").cloned().unwrap_or(Value::Null);
        let worktree = binding.get("worktreeRoot").and_then(Value::as_str);
        match unbind_worktree(main_root, hold, &generation, &key, worktree)? {
            None => unbound.push(key),
            Some(why) => kept.push(json!({ "key": key, "reason": why })),
        }
    }
    Ok(Closed::Done { unbound, kept })
}

// ---- retiring finished cases --------------------------------------------------------------------------------------

/// How old a finished case is, in days, before a close retires it.
pub const DEFAULT_PRUNE_DAYS: u64 = 14;
/// One day in milliseconds.
pub const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// Every Unit run id and case id a ledger names, in the order first named, read from the events themselves (never from
/// a path it holds).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Refs {
    unit_runs: Vec<String>,
    cases: Vec<String>,
}

fn add(list: &mut Vec<String>, id: &str) {
    if !list.iter().any(|known| known == id) {
        list.push(id.to_string());
    }
}

/// The ids `text` names after `prefix`: a run of characters up to `/`, a space, a quote or a backslash; with
/// `slash_after`, only one a `/` ends.
fn named_after(text: &str, prefix: &str, slash_after: bool) -> Vec<String> {
    let stops = |c: char| c == '/' || c == '"' || c == '\'' || c == '\\' || js::is_space(c);
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(prefix) {
        let tail = &rest[at + prefix.len()..];
        let end = tail.find(stops).unwrap_or(tail.len());
        let id = &tail[..end];
        let ok = !id.is_empty() && (!slash_after || tail[end..].starts_with('/'));
        if ok {
            found.push(id.to_string());
            rest = &tail[end..];
        } else {
            rest = &rest[at + prefix.chars().next().map_or(1, char::len_utf8)..];
        }
    }
    found
}

fn refs_of_events(events: &[Value]) -> Refs {
    fn walk(value: &Value, key: Option<&str>, refs: &mut Refs) {
        match value {
            Value::String(text) => {
                for id in named_after(text, "unit-run:", false) {
                    add(&mut refs.unit_runs, &id);
                }
                for id in named_after(text, "assignments/", false) {
                    add(&mut refs.unit_runs, &id);
                }
                for id in named_after(text, "gate-answer:", true) {
                    add(&mut refs.cases, &id);
                }
                match key {
                    Some("unitRunId") => add(&mut refs.unit_runs, text),
                    Some("fromCase" | "caseId" | "parentCaseId") => add(&mut refs.cases, text),
                    _ => {}
                }
            }
            Value::Array(list) => list.iter().for_each(|item| walk(item, key, refs)),
            Value::Object(map) => map.iter().for_each(|(k, v)| walk(v, Some(k), refs)),
            _ => {}
        }
    }
    let mut refs = Refs::default();
    for event in events {
        if let Some(p) = event.get("payload") {
            walk(p, None, &mut refs);
        }
    }
    refs
}

fn millis(text: Option<&Value>) -> Option<i64> {
    text.and_then(Value::as_str)
        .and_then(fgos_host_runtime::civil_time::parse_rfc3339_millis)
}

/// The moment a finished case ended (ms), or `None` when it did not finish.
fn end_of_case(events: &[Value]) -> Option<i64> {
    if let Some(closed) = events.iter().find(|e| event_type(e) == "case.closed") {
        let at = payload(closed).get("closedAt").filter(|v| !v.is_null());
        return millis(at.or(closed.get("ts")));
    }
    if events.iter().any(|e| event_type(e) == "case.opened") {
        return None;
    }
    if crate::ledger::project_workflow_state(events)["status"] != "completed" {
        return None;
    }
    millis(events.last().and_then(|e| e.get("ts")))
}

/// A ledger as the prune reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ledger {
    Unreadable,
    Read { refs: Refs, end: Option<i64> },
}

type Cache = BTreeMap<String, (String, Ledger)>;

fn stamp_of(file: &Path) -> String {
    match std::fs::symlink_metadata(file) {
        Ok(meta) => {
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            format!("{modified}:{}", meta.len())
        }
        Err(_) => "none".into(),
    }
}

fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// Ledgers by case id; a stat-keyed cache spares re-reading.
fn scan_ledgers(main_root: &Path, cache: &mut Cache) -> BTreeMap<String, Ledger> {
    let root = runs_root(&fgos_dir(main_root));
    let mut ledgers = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return ledgers;
    };
    for entry in entries.filter_map(Result::ok) {
        let id = entry.file_name().to_string_lossy().into_owned();
        if !is_case_id(&id) || !std::fs::symlink_metadata(root.join(&id)).is_ok_and(|m| m.is_dir())
        {
            continue;
        }
        let Ok(file) = events_file(main_root, &id) else {
            continue;
        };
        let key = stamp_of(&file);
        if let Some((known, ledger)) = cache.get(&id) {
            if *known == key {
                ledgers.insert(id, ledger.clone());
                continue;
            }
        }
        let ledger = match read_events(main_root, &id, false) {
            Ok(events) if !events.is_empty() => Ledger::Read {
                refs: refs_of_events(&events),
                end: end_of_case(&events),
            },
            _ => Ledger::Unreadable,
        };
        // A case directory with no events file is a case another prune is removing, or the stub a prune's hold makes
        // for a case already removed: that prune's, never an unreadable ledger.
        if ledger == Ledger::Unreadable && (!exists(&root.join(&id)) || !exists(&file)) {
            continue;
        }
        cache.insert(id.clone(), (key, ledger.clone()));
        ledgers.insert(id, ledger);
    }
    ledgers
}

fn keep(kept: &mut Vec<Value>, id: &str, reason: &str) {
    kept.push(json!({ "id": id, "reason": reason }));
}

/// The cases that are old and finished, and why each other ledger is kept.
fn split_ledgers(
    ledgers: &BTreeMap<String, Ledger>,
    cutoff: i64,
    kept: &mut Vec<Value>,
) -> BTreeSet<String> {
    let mut candidates = BTreeSet::new();
    for (id, ledger) in ledgers {
        match ledger {
            Ledger::Unreadable => keep(kept, id, "unreadable"),
            Ledger::Read { end: None, .. } => keep(kept, id, "not-finished"),
            Ledger::Read { end: Some(end), .. } if *end > cutoff => keep(kept, id, "too-recent"),
            Ledger::Read { .. } => {
                candidates.insert(id.clone());
            }
        }
    }
    candidates
}

/// What the ledgers outside `candidates` and the binding records still name; candidates they name leave the set.
fn protect_candidates(
    main_root: &Path,
    ledgers: &BTreeMap<String, Ledger>,
    candidates: &mut BTreeSet<String>,
    kept: &mut Vec<Value>,
) -> Vec<String> {
    let bound: BTreeSet<String> = list_binding_records(main_root)
        .into_iter()
        .filter_map(|b| b.record?.get("caseId")?.as_str().map(str::to_string))
        .collect();
    for id in candidates.clone() {
        if bound.contains(&id) {
            candidates.remove(&id);
            keep(kept, &id, "binding-held");
        }
    }
    let mut moved = true;
    while moved {
        moved = false;
        for (id, ledger) in ledgers {
            let Ledger::Read { refs, .. } = ledger else {
                continue;
            };
            if candidates.contains(id) {
                continue;
            }
            for named in &refs.cases {
                if named != id && candidates.remove(named) {
                    keep(kept, named, "named-by-other-case");
                    moved = true;
                }
            }
        }
    }
    let mut named = Vec::new();
    for (id, ledger) in ledgers {
        if let (Ledger::Read { refs, .. }, false) = (ledger, candidates.contains(id)) {
            refs.unit_runs.iter().for_each(|run| add(&mut named, run));
        }
    }
    named
}

fn tree_bytes(dir: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(meta) = std::fs::symlink_metadata(&current) else {
            continue;
        };
        total += meta.len();
        if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&current) {
                stack.extend(entries.filter_map(Result::ok).map(|e| e.path()));
            }
        }
    }
    total
}

/// Judge every Unit run a ledger names. `blocked` when any must stay with the ledger: then no run of it goes, and each
/// that would have gone is listed as `case-kept`, so a dry run and an apply say the same.
fn judge_case(
    main_root: &Path,
    case_id: &str,
    refs: &Refs,
    named_elsewhere: &[String],
    kept: &mut Vec<Value>,
) -> (Vec<(String, PathBuf)>, bool) {
    let fgos = fgos_dir(main_root);
    let mut doomed = Vec::new();
    let mut blocked = false;
    for id in &refs.unit_runs {
        match fgos_execution::record_facts::judge_unit_run_at(&fgos, id, case_id, named_elsewhere) {
            Verdict::Dir(dir) => doomed.push((id.clone(), PathBuf::from(dir))),
            Verdict::Keep { reason, blocks } => {
                keep(kept, id, reason);
                blocked |= blocks;
            }
            Verdict::Gone => {}
        }
    }
    if blocked {
        for (id, _) in &doomed {
            keep(kept, id, "case-kept");
        }
        return (Vec::new(), true);
    }
    (doomed, false)
}

/// Whether a name is a case directory a prune took off the case path: `.<caseId>.removing-<pid>-<random>`.
fn is_removing(name: &str) -> bool {
    let Some(rest) = name.strip_prefix('.') else {
        return false;
    };
    let Some(at) = rest.rfind(".removing-") else {
        return false;
    };
    let (head, tail) = (&rest[..at], &rest[at + ".removing-".len()..]);
    let Some((pid, random)) = tail.split_once('-') else {
        return false;
    };
    !head.is_empty()
        && !pid.is_empty()
        && pid.chars().all(|c| c.is_ascii_digit())
        && random
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn remove_tree(dir: &Path) -> std::io::Result<()> {
    let mut last = Ok(());
    for _ in 0..10 {
        last = match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        };
        if last.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    last
}

// The advance lock file lives inside the case directory. Deleting the directory in place unlinks that file while this
// prune still holds it, so a concurrent prune could take a fresh lock on the half-deleted case. The directory is first
// renamed, under the hold, to a name that is no case id; where the rename is refused, it is deleted in place.
fn remove_case_dir(main_root: &Path, case_id: &str) -> std::io::Result<()> {
    let Ok(dir) = run_dir(main_root, case_id) else {
        return Ok(());
    };
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let doomed = runs_root(&fgos_dir(main_root)).join(format!(
        ".{case_id}.removing-{}-{}",
        std::process::id(),
        base36(u64::from(nanos))
    ));
    let target = match std::fs::rename(&dir, &doomed) {
        Ok(()) => doomed,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => dir,
    };
    remove_tree(&target)
}

fn base36(mut n: u64) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(DIGITS[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// Removes what a prune that stopped midway left of a case it had already taken off the case path.
fn sweep_removed_cases(main_root: &Path) {
    let root = runs_root(&fgos_dir(main_root));
    let Ok(entries) = std::fs::read_dir(&root) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        if is_removing(&entry.file_name().to_string_lossy()) {
            // The next prune tries again.
            let _ = remove_tree(&entry.path());
        }
    }
}

/// What a prune removed (or, as a dry run, would remove): the cases, the Unit runs, what stayed and why, and the bytes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pruned {
    pub cases: Vec<String>,
    pub unit_runs: Vec<String>,
    pub kept: Vec<Value>,
    pub bytes: u64,
}

impl Pruned {
    /// `{ cases, unitRuns, kept, bytes }`.
    pub fn to_json(&self) -> Value {
        json!({ "cases": self.cases, "unitRuns": self.unit_runs, "kept": self.kept, "bytes": self.bytes })
    }
}

/// One case of an applied prune, under its hold: removed whole, or kept with why.
fn prune_case(
    main_root: &Path,
    case_id: &str,
    ledger: &Ledger,
    named_elsewhere: &[String],
    apply: bool,
    result: &mut Pruned,
) {
    let Ledger::Read { refs, .. } = ledger else {
        return;
    };
    let (doomed, blocked) = judge_case(main_root, case_id, refs, named_elsewhere, &mut result.kept);
    let fgos = fgos_dir(main_root);
    let (mut bytes, mut removed, mut failed) = (0, Vec::new(), false);
    for (id, dir) in doomed {
        let size = tree_bytes(&dir);
        if apply {
            let gone = fgos_execution::record_facts::remove_unit_run_at(
                &fgos,
                &id,
                case_id,
                named_elsewhere,
            );
            let kept_because = match gone {
                Ok(fgos_execution::record_facts::Removal::Removed) => None,
                Ok(fgos_execution::record_facts::Removal::Kept(Verdict::Keep {
                    reason, ..
                })) => Some(reason),
                Ok(fgos_execution::record_facts::Removal::Kept(_)) => None,
                Err(_) => Some("delete-failed"),
            };
            if let Some(reason) = kept_because {
                keep(&mut result.kept, &id, reason);
                failed = true;
                break;
            }
        }
        bytes += size;
        removed.push(id);
    }
    result.unit_runs.extend(removed);
    result.bytes += bytes;
    // A removal that fails midway still leaves this ledger naming the runs already removed: deleting the ledger first
    // would orphan the rest. The next prune finds the removed runs gone and carries on.
    if blocked || failed {
        keep(&mut result.kept, case_id, "unit-run-kept");
        return;
    }
    let ledger_bytes = run_dir(main_root, case_id).map_or(0, |dir| tree_bytes(&dir));
    if apply && remove_case_dir(main_root, case_id).is_err() {
        keep(&mut result.kept, case_id, "delete-failed");
        return;
    }
    result.bytes += ledger_bytes;
    result.cases.push(case_id.to_string());
}

/// Remove the cases that ended more than `older_than_ms` before `now_ms`, with the Unit runs they name; with `apply`
/// false only report what would go. An applied prune takes each case's `advance` (folding in its inbox through
/// `consent`) and looks again under it.
pub fn prune_finished_cases(
    main_root: &Path,
    older_than_ms: i64,
    apply: bool,
    now_ms: i64,
    consent: &dyn ConsentPort,
) -> Result<Pruned, LedgerError> {
    if older_than_ms < 0 {
        return Err(LedgerError {
            code: "invalid-prune-age",
            message: "prune needs a non-negative age".into(),
        });
    }
    let cutoff = now_ms - older_than_ms;
    let mut cache = Cache::new();
    let mut result = Pruned::default();
    if apply {
        sweep_removed_cases(main_root);
    }
    let mut ledgers = scan_ledgers(main_root, &mut cache);
    let mut candidates = split_ledgers(&ledgers, cutoff, &mut result.kept);
    let mut named_elsewhere =
        protect_candidates(main_root, &ledgers, &mut candidates, &mut result.kept);

    for case_id in candidates {
        let ledger_gone = || events_file(main_root, &case_id).map_or(true, |f| !exists(&f));
        let mut hold = None;
        if apply {
            match try_acquire_advance(main_root, &case_id, Some(consent)) {
                Ok(Some(taken)) => hold = Some(taken),
                Ok(None) => {
                    keep(&mut result.kept, &case_id, "advance-held");
                    continue;
                }
                Err(_) => {
                    // A case whose ledger is gone went with a concurrent prune; what is left is the stub the hold made.
                    if !ledger_gone() || remove_case_dir(main_root, &case_id).is_err() {
                        keep(&mut result.kept, &case_id, "error");
                    }
                    continue;
                }
            }
            // Under the hold nothing else advances this case: look again at it and at what names it.
            ledgers = scan_ledgers(main_root, &mut cache);
            let mut fresh = split_ledgers(&ledgers, cutoff, &mut Vec::new());
            named_elsewhere = protect_candidates(main_root, &ledgers, &mut fresh, &mut Vec::new());
            if !fresh.contains(&case_id) {
                // Taking the hold of a directory a concurrent prune just removed makes an empty stub: take it away.
                if ledger_gone() {
                    let _ = remove_case_dir(main_root, &case_id);
                } else {
                    keep(&mut result.kept, &case_id, "no-longer-prunable");
                }
                continue;
            }
        }
        if let Some(ledger) = ledgers.get(&case_id) {
            prune_case(
                main_root,
                &case_id,
                ledger,
                &named_elsewhere,
                apply,
                &mut result,
            );
        }
        // The directory went with the case; releasing a lock whose file is gone is harmless.
        drop(hold);
    }
    Ok(result)
}

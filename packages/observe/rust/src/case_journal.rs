//! Case journal for Observe metrics cases.
//!
//! A case open and a case close are v2 records (`fgos.case.opened`, `fgos.case.closed`) written through the record
//! door, each under a deterministic id built from the case name. Open and close read and write under one observe
//! lock, so two processes cannot both open a case. `migrate_to_records` copies the old case shards into records;
//! readers never look at those shards.

use crate::friction::current_caller;
use crate::record::registry::EmbeddedDeclaration;
use crate::record::store::{RecordDoor, WriteOutcome, RECORDS_STORE};
use crate::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use crate::shard::{self, StoredRecord, UnsafeShard};
use crate::store_lock::{acquire_store_lock, StoreLockGuard};
use crate::time::now_iso;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// The declaration of both case kinds, for the composition root's embedded list.
pub const CASE_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-observe-case",
    json: include_str!("../case-kinds.json"),
};

pub const OPENED_KIND: &str = "fgos.case.opened";
pub const CLOSED_KIND: &str = "fgos.case.closed";
const PROJECT_ATTR: &str = "fgos.case.project";
const HARNESS_ATTR: &str = "fgos.case.harness";
const TASK_ATTR: &str = "fgos.case.task";
const HEAD_OPEN_ATTR: &str = "fgos.case.head_at_open";
const HEAD_CLOSE_ATTR: &str = "fgos.case.head_at_close";
const VERDICT_ATTR: &str = "fgos.case.verdict";
const NOTE_ATTR: &str = "fgos.case.note";
const INTERVENTIONS_MEASURE: &str = "fgos.case.interventions";
const WRITE_ORIGIN: &str = "fgos metrics case";
const LEGACY_ORIGIN: &str = "legacy-case-shard";
/// The old shard store the migration reads; nothing writes it any more.
const LEGACY_STORE: &str = "cases";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaseRecord {
    Opened(CaseOpenedRecord),
    Closed(CaseClosedRecord),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseOpenedRecord {
    pub ts: String,
    pub name: String,
    pub project: String,
    pub harness: String,
    pub task: Option<String>,
    pub head_at_open: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseClosedRecord {
    pub ts: String,
    pub name: String,
    pub interventions: u64,
    pub verdict: String,
    pub note: Option<String>,
    pub items: Vec<String>,
    pub sessions: Vec<String>,
    pub unit_runs: Vec<String>,
    pub head_at_close: Option<String>,
}

/// A unified view of a case window (for F4 and listing).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaseWindow {
    pub name: String,
    pub project: String,
    pub harness: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    pub since: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_at_open: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_at_close: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interventions: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sessions: Vec<String>,
    #[serde(default, rename = "unitRuns", skip_serializing_if = "Vec::is_empty")]
    pub unit_runs: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    #[error("project already has an open case \"{0}\"")]
    AlreadyOpen(String),
    #[error("case \"{0}\" already exists")]
    DuplicateName(String),
    #[error("case \"{0}\" is not open")]
    NotOpen(String),
    #[error("case \"{0}\" is already closed")]
    AlreadyClosed(String),
    #[error("case \"{0}\" not found")]
    NotFound(String),
    #[error("invalid verdict \"{0}\". Allowed: usable, fixed, discarded")]
    InvalidVerdict(String),
    #[error("invalid harness \"{0}\". Allowed: fgos, cook-plan, plain")]
    InvalidHarness(String),
    #[error("store lock error: {0}")]
    Lock(#[from] crate::store_lock::ObserveLockError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("case record not stored: {0}")]
    Record(String),
}

/// Helper to get current git rev-parse HEAD if in a git repo.
pub fn get_git_head(root: &Path) -> Option<String> {
    let (driver, repo) = crate::sources::repo::open_repository(root)?;
    let head = driver.resolve_commit_ref(&repo, "HEAD").ok()??;
    Some(head.as_str().to_string())
}

fn text(value: &str) -> AttrValue {
    AttrValue::Str(value.to_owned())
}

fn case_door(root: &Path) -> RecordDoor {
    RecordDoor::new(root.to_path_buf(), vec![CASE_DECLARATION], None)
}

fn opened_id(name: &str) -> String {
    format!("{OPENED_KIND}:{name}")
}

fn closed_id(name: &str) -> String {
    format!("{CLOSED_KIND}:{name}")
}

/// The project name a case or snapshot is recorded under: `FGOS_PROJECT_NAME`, else the absolute root.
pub fn project_name(root: &Path) -> String {
    if let Ok(p) = std::env::var("FGOS_PROJECT_NAME") {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let abs_root = if root.is_absolute() {
        root.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(root))
            .unwrap_or_else(|_| root.to_path_buf())
    };
    abs_root
        .canonicalize()
        .unwrap_or(abs_root)
        .to_string_lossy()
        .to_string()
}

/// The origin a record written by this component carries.
pub(crate) fn origin(source: &str) -> Origin {
    Origin {
        source: source.to_owned(),
        component: Some("observe".to_owned()),
        writer: current_caller().session_id,
        ..Origin::default()
    }
}

fn opened_record(o: &CaseOpenedRecord, id: String, source: &str) -> Record {
    let mut attrs = BTreeMap::from([
        (PROJECT_ATTR.to_owned(), text(&o.project)),
        (HARNESS_ATTR.to_owned(), text(&o.harness)),
    ]);
    for (attr, value) in [(TASK_ATTR, &o.task), (HEAD_OPEN_ATTR, &o.head_at_open)] {
        if let Some(value) = value {
            attrs.insert(attr.to_owned(), text(value));
        }
    }
    Record {
        v: RECORD_VERSION,
        id,
        kind: OPENED_KIND.to_owned(),
        ts: o.ts.clone(),
        end_ts: None,
        subject: SubjectRef {
            kind: "case".to_owned(),
            id: o.name.clone(),
        },
        refs: Vec::new(),
        attrs,
        measures: BTreeMap::new(),
        basis: Basis::Reported,
        origin: origin(source),
        detail: None,
        redaction: None,
    }
}

fn closed_record(c: &CaseClosedRecord, id: String, source: &str) -> Record {
    let mut attrs = BTreeMap::from([(VERDICT_ATTR.to_owned(), text(&c.verdict))]);
    for (attr, value) in [(NOTE_ATTR, &c.note), (HEAD_CLOSE_ATTR, &c.head_at_close)] {
        if let Some(value) = value {
            attrs.insert(attr.to_owned(), text(value));
        }
    }
    let refs = [
        ("work", &c.items),
        ("session", &c.sessions),
        ("run", &c.unit_runs),
    ]
    .into_iter()
    .flat_map(|(kind, ids)| {
        ids.iter().map(move |id| SubjectRef {
            kind: kind.to_owned(),
            id: id.clone(),
        })
    })
    .collect();
    Record {
        v: RECORD_VERSION,
        id,
        kind: CLOSED_KIND.to_owned(),
        ts: c.ts.clone(),
        end_ts: None,
        subject: SubjectRef {
            kind: "case".to_owned(),
            id: c.name.clone(),
        },
        refs,
        attrs,
        measures: BTreeMap::from([(INTERVENTIONS_MEASURE.to_owned(), c.interventions.into())]),
        basis: Basis::Reported,
        origin: origin(source),
        detail: None,
        redaction: None,
    }
}

fn str_attr(record: &Record, name: &str) -> Option<String> {
    match record.attrs.get(name) {
        Some(AttrValue::Str(v)) => Some(v.clone()),
        _ => None,
    }
}

fn refs_of(record: &Record, kind: &str) -> Vec<String> {
    record
        .refs
        .iter()
        .filter(|r| r.kind == kind)
        .map(|r| r.id.clone())
        .collect()
}

/// The case view of one stored record, or `None` when it is not a case record.
fn case_record(record: &Record) -> Option<CaseRecord> {
    let name = record.subject.id.clone();
    match record.kind.as_str() {
        OPENED_KIND => Some(CaseRecord::Opened(CaseOpenedRecord {
            ts: record.ts.clone(),
            name,
            project: str_attr(record, PROJECT_ATTR)?,
            harness: str_attr(record, HARNESS_ATTR)?,
            task: str_attr(record, TASK_ATTR),
            head_at_open: str_attr(record, HEAD_OPEN_ATTR),
        })),
        CLOSED_KIND => Some(CaseRecord::Closed(CaseClosedRecord {
            ts: record.ts.clone(),
            name,
            interventions: record.measures.get(INTERVENTIONS_MEASURE)?.as_u64()?,
            verdict: str_attr(record, VERDICT_ATTR)?,
            note: str_attr(record, NOTE_ATTR),
            items: refs_of(record, "work"),
            sessions: refs_of(record, "session"),
            unit_runs: refs_of(record, "run"),
            head_at_close: str_attr(record, HEAD_CLOSE_ATTR),
        })),
        _ => None,
    }
}

/// Reads all case records from the record store ordered by timestamp. A line that is not a record is named on
/// stderr and skipped; an unreadable store is an error.
pub fn read_all_case_records(root: &Path) -> Result<Vec<CaseRecord>, std::io::Error> {
    let store = shard::read_store(root, RECORDS_STORE, UnsafeShard::Fail)?;
    shard::warn_skipped(RECORDS_STORE, &store.invalid);
    let mut records: Vec<(String, CaseRecord)> = store
        .records
        .into_iter()
        .filter_map(|stored| serde_json::from_value::<Record>(stored.value).ok())
        .filter_map(|record| case_record(&record).map(|c| (record.ts, c)))
        .collect();
    records.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(records.into_iter().map(|(_, r)| r).collect())
}

/// Materializes state of all cases from records.
pub fn materialize_cases(records: &[CaseRecord]) -> Vec<CaseWindow> {
    let mut cases: Vec<CaseWindow> = Vec::new();

    for rec in records {
        match rec {
            CaseRecord::Opened(o) => {
                cases.push(CaseWindow {
                    name: o.name.clone(),
                    project: o.project.clone(),
                    harness: o.harness.clone(),
                    task: o.task.clone(),
                    since: o.ts.clone(),
                    until: None,
                    head_at_open: o.head_at_open.clone(),
                    head_at_close: None,
                    interventions: None,
                    verdict: None,
                    note: None,
                    items: Vec::new(),
                    sessions: Vec::new(),
                    unit_runs: Vec::new(),
                });
            }
            CaseRecord::Closed(c) => {
                if let Some(existing) = cases.iter_mut().rev().find(|w| w.name == c.name) {
                    existing.until = Some(c.ts.clone());
                    existing.head_at_close = c.head_at_close.clone();
                    existing.interventions = Some(c.interventions);
                    existing.verdict = Some(c.verdict.clone());
                    existing.note = c.note.clone();
                    existing.items = c.items.clone();
                    existing.sessions = c.sessions.clone();
                    existing.unit_runs = c.unit_runs.clone();
                }
            }
        }
    }

    cases
}

/// Returns the currently open case if one exists.
pub fn find_currently_open(cases: &[CaseWindow]) -> Option<&CaseWindow> {
    cases.iter().find(|c| c.until.is_none())
}

/// Stores one record through the door under the observe lock the caller holds.
fn store_record(root: &Path, lock: &StoreLockGuard, record: Record) -> Result<(), CaseError> {
    match case_door(root)
        .write_all_held(lock, vec![record])
        .into_iter()
        .next()
    {
        Some(WriteOutcome::Written) => Ok(()),
        // The in-lock check already proved this id is new, so a stored copy means the store and the case view
        // disagree; reporting success would lose this write.
        Some(WriteOutcome::Duplicate) => Err(CaseError::Record(
            "the store already holds this case event but the case view does not show it; run `fgos metrics case migrate`"
                .to_owned(),
        )),
        Some(WriteOutcome::Rejected(e) | WriteOutcome::Failed(e)) => Err(CaseError::Record(e)),
        None => Err(CaseError::Record("the door stored nothing".to_owned())),
    }
}

/// Open a new case.
pub fn open_case(
    root: &Path,
    name: &str,
    harness: &str,
    task: Option<String>,
) -> Result<CaseWindow, CaseError> {
    if harness != "fgos" && harness != "cook-plan" && harness != "plain" {
        return Err(CaseError::InvalidHarness(harness.to_string()));
    }

    // Critical: check & append must occur within the store lock
    let lock_guard = acquire_store_lock(root)?;

    let records = read_all_case_records(root)?;
    let cases = materialize_cases(&records);

    // 1. Check if there is an open case in the project
    if let Some(open) = find_currently_open(&cases) {
        return Err(CaseError::AlreadyOpen(open.name.clone()));
    }

    // 2. Check if name was ever used before
    if cases.iter().any(|c| c.name == name) {
        return Err(CaseError::DuplicateName(name.to_string()));
    }

    let head_at_open = get_git_head(root);
    let ts = now_iso();
    let project = project_name(root);

    let open_rec = CaseOpenedRecord {
        ts: ts.clone(),
        name: name.to_string(),
        project: project.clone(),
        harness: harness.to_string(),
        task: task.clone(),
        head_at_open: head_at_open.clone(),
    };

    store_record(
        root,
        &lock_guard,
        opened_record(&open_rec, opened_id(name), WRITE_ORIGIN),
    )?;

    Ok(CaseWindow {
        name: name.to_string(),
        project,
        harness: harness.to_string(),
        task,
        since: ts,
        until: None,
        head_at_open,
        head_at_close: None,
        interventions: None,
        verdict: None,
        note: None,
        items: Vec::new(),
        sessions: Vec::new(),
        unit_runs: Vec::new(),
    })
}

/// Close an open case.
pub fn close_case(
    root: &Path,
    name: &str,
    interventions: u64,
    verdict: &str,
    note: Option<String>,
    items: Vec<String>,
    sessions: Vec<String>,
) -> Result<CaseWindow, CaseError> {
    if verdict != "usable" && verdict != "fixed" && verdict != "discarded" {
        return Err(CaseError::InvalidVerdict(verdict.to_string()));
    }

    let lock_guard = acquire_store_lock(root)?;

    let records = read_all_case_records(root)?;
    let cases = materialize_cases(&records);

    let target = cases
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| CaseError::NotFound(name.to_string()))?;

    if target.until.is_some() {
        return Err(CaseError::AlreadyClosed(name.to_string()));
    }

    let head_at_close = get_git_head(root);
    let ts = now_iso();

    let close_rec = CaseClosedRecord {
        ts: ts.clone(),
        name: name.to_string(),
        interventions,
        verdict: verdict.to_string(),
        note: note.clone(),
        items: items.clone(),
        sessions: sessions.clone(),
        unit_runs: Vec::new(),
        head_at_close: head_at_close.clone(),
    };

    store_record(
        root,
        &lock_guard,
        closed_record(&close_rec, closed_id(name), WRITE_ORIGIN),
    )?;

    let mut closed_window = target.clone();
    closed_window.until = Some(ts);
    closed_window.head_at_close = head_at_close;
    closed_window.interventions = Some(interventions);
    closed_window.verdict = Some(verdict.to_string());
    closed_window.note = note;
    closed_window.items = items;
    closed_window.sessions = sessions;
    closed_window.unit_runs = Vec::new();

    Ok(closed_window)
}

/// Find a case window by name (for F4 and consumers).
pub fn find(root: &Path, name: &str) -> Option<CaseWindow> {
    let records = read_all_case_records(root).ok()?;
    let cases = materialize_cases(&records);
    cases.into_iter().find(|c| c.name == name)
}

/// List all cases or only open cases.
pub fn list_cases(root: &Path, only_open: bool) -> Result<Vec<CaseWindow>, CaseError> {
    let records = read_all_case_records(root)?;
    let cases = materialize_cases(&records);
    if only_open {
        Ok(cases.into_iter().filter(|c| c.until.is_none()).collect())
    } else {
        Ok(cases)
    }
}

/// One line of an old case shard.
#[derive(Deserialize)]
#[serde(tag = "type")]
enum LegacyCase {
    #[serde(rename = "case-opened")]
    Opened {
        ts: String,
        name: String,
        project: String,
        harness: String,
        task: Option<String>,
        #[serde(rename = "headAtOpen")]
        head_at_open: Option<String>,
    },
    #[serde(rename = "case-closed")]
    Closed {
        ts: String,
        name: String,
        interventions: u64,
        verdict: String,
        note: Option<String>,
        #[serde(default)]
        items: Vec<String>,
        #[serde(default)]
        sessions: Vec<String>,
        #[serde(default, rename = "unitRuns")]
        unit_runs: Vec<String>,
        #[serde(rename = "headAtClose")]
        head_at_close: Option<String>,
    },
}

fn migrated_record(legacy: LegacyCase) -> Record {
    match legacy {
        LegacyCase::Opened {
            ts,
            name,
            project,
            harness,
            task,
            head_at_open,
        } => {
            let id = opened_id(&name);
            let opened = CaseOpenedRecord {
                ts,
                name,
                project,
                harness,
                task,
                head_at_open,
            };
            opened_record(&opened, id, LEGACY_ORIGIN)
        }
        LegacyCase::Closed {
            ts,
            name,
            interventions,
            verdict,
            note,
            items,
            sessions,
            unit_runs,
            head_at_close,
        } => {
            let id = closed_id(&name);
            let closed = CaseClosedRecord {
                ts,
                name,
                interventions,
                verdict,
                note,
                items,
                sessions,
                unit_runs,
                head_at_close,
            };
            closed_record(&closed, id, LEGACY_ORIGIN)
        }
    }
}

/// Copies every old case shard line into the record store through the record door, each under the same id a new
/// write of that case event gets, so a second run, or a run from another writer, stores nothing already there. The
/// whole run holds the observe lock. The old shards are not touched. A line that cannot become a valid record is
/// counted and named. A line that is not JSON at all is dropped as in friction's migrate; the report counts those
/// as `invalidLines`.
pub fn migrate_to_records(root: &Path) -> Result<Value, String> {
    let lock = acquire_store_lock(root).map_err(|e| e.to_string())?;
    let door = case_door(root);
    let stored =
        shard::read_store(root, RECORDS_STORE, UnsafeShard::Fail).map_err(|e| e.to_string())?;
    let mut existing: HashSet<String> = stored
        .records
        .iter()
        .filter_map(|s| s.value.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let old =
        shard::read_store(root, LEGACY_STORE, UnsafeShard::Fail).map_err(|e| e.to_string())?;

    let (mut already, mut unusable) = (0usize, Vec::new());
    let mut records = Vec::new();
    let mut places = Vec::new();
    let mut lines_in = 0usize;
    for StoredRecord { value, shard, line } in old.records {
        lines_in += 1;
        let place = format!("{shard}:{line}");
        let record = match serde_json::from_value::<LegacyCase>(value) {
            Ok(legacy) => migrated_record(legacy),
            Err(e) => {
                unusable.push(format!("{place}: {e}"));
                continue;
            }
        };
        if !existing.insert(record.id.clone()) {
            already += 1;
            continue;
        }
        records.push(record);
        places.push(place);
    }

    let mut written = 0usize;
    for (outcome, place) in door.write_all_held(&lock, records).into_iter().zip(&places) {
        match outcome {
            WriteOutcome::Written => written += 1,
            WriteOutcome::Duplicate => already += 1,
            WriteOutcome::Rejected(e) => unusable.push(format!("{place}: {e}")),
            WriteOutcome::Failed(e) => return Err(format!("{place}: {e}")),
        }
    }
    Ok(json!({
        "ok": unusable.is_empty(),
        "in": lines_in,
        "written": written,
        "alreadyMigrated": already,
        "unusable": unusable,
        "invalidLines": old.invalid.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    fn create_test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fgos-test-case-journal-{}-{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_lifecycle_open_duplicate_close_list() {
        let root = create_test_dir("lifecycle");

        // 1. Open first case
        let open_res = open_case(&root, "case-1", "plain", Some("task 1".into()));
        assert!(open_res.is_ok());
        let window = open_res.unwrap();
        assert_eq!(window.name, "case-1");
        assert_eq!(window.harness, "plain");
        assert!(window.until.is_none());

        // 2. Duplicate open while one is already open -> error AlreadyOpen
        let open_second = open_case(&root, "case-2", "fgos", None);
        match open_second {
            Err(CaseError::AlreadyOpen(open_name)) => {
                assert_eq!(open_name, "case-1");
            }
            other => panic!("expected AlreadyOpen, got: {:?}", other),
        }

        // 3. List should show 1 open case
        let open_list = list_cases(&root, true).unwrap();
        assert_eq!(open_list.len(), 1);
        assert_eq!(open_list[0].name, "case-1");

        // 4. Close case-1
        let close_res = close_case(
            &root,
            "case-1",
            2,
            "fixed",
            Some("resolved".into()),
            vec!["tsk-1".into()],
            vec!["sess-1".into()],
        );
        assert!(close_res.is_ok());
        let closed = close_res.unwrap();
        assert_eq!(closed.name, "case-1");
        assert!(closed.until.is_some());
        assert_eq!(closed.interventions, Some(2));
        assert_eq!(closed.verdict.as_deref(), Some("fixed"));

        // 5. Close again -> error AlreadyClosed
        let close_again = close_case(&root, "case-1", 0, "usable", None, vec![], vec![]);
        match close_again {
            Err(CaseError::AlreadyClosed(name)) => assert_eq!(name, "case-1"),
            other => panic!("expected AlreadyClosed, got: {:?}", other),
        }

        // 6. Name reuse -> error DuplicateName
        let reuse_name = open_case(&root, "case-1", "plain", None);
        match reuse_name {
            Err(CaseError::DuplicateName(name)) => assert_eq!(name, "case-1"),
            other => panic!("expected DuplicateName, got: {:?}", other),
        }

        // 7. Now opening case-2 works since no case is open
        let open_second_now = open_case(&root, "case-2", "cook-plan", None);
        assert!(open_second_now.is_ok());

        // 8. list all -> 2 cases, list open -> 1 case
        let all = list_cases(&root, false).unwrap();
        assert_eq!(all.len(), 2);
        let open_only = list_cases(&root, true).unwrap();
        assert_eq!(open_only.len(), 1);
        assert_eq!(open_only[0].name, "case-2");

        // 9. find, with the items and sessions the close recorded
        let found = find(&root, "case-1").expect("case-1 is stored");
        assert_eq!(found.items, vec!["tsk-1"]);
        assert_eq!(found.sessions, vec!["sess-1"]);
        assert_eq!(found.note.as_deref(), Some("resolved"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_corrupt_line_handling() {
        let root = create_test_dir("corrupt");
        let _ = open_case(&root, "c-1", "plain", None).unwrap();

        // Inject incomplete/corrupted JSON line into the record shard
        let shard_path = shard::shard_path(&root, RECORDS_STORE).unwrap();
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&shard_path)
            .unwrap();
        f.write_all(b"{\"v\":2,\"kind\":\"fgos.case.open\n")
            .unwrap(); // malformed
        f.flush().unwrap();

        // Reading should still recover c-1
        let records = read_all_case_records(&root).unwrap();
        assert_eq!(records.len(), 1);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn closing_a_case_whose_close_id_is_stored_but_not_in_the_view_is_an_error() {
        let root = create_test_dir("view-disagrees");
        // A close event for "z" sits in the store with no matching open, so the case view ignores it.
        let stray = CaseClosedRecord {
            ts: "2026-01-01T00:00:00.000Z".to_owned(),
            name: "z".to_owned(),
            interventions: 0,
            verdict: "usable".to_owned(),
            note: None,
            items: Vec::new(),
            sessions: Vec::new(),
            unit_runs: Vec::new(),
            head_at_close: None,
        };
        let lock = acquire_store_lock(&root).unwrap();
        store_record(
            &root,
            &lock,
            closed_record(&stray, closed_id("z"), LEGACY_ORIGIN),
        )
        .unwrap();
        drop(lock);

        open_case(&root, "z", "plain", None).unwrap();
        match close_case(&root, "z", 0, "usable", None, vec![], vec![]) {
            Err(CaseError::Record(_)) => {}
            other => panic!("expected a Record error, got: {:?}", other),
        }
        assert!(find(&root, "z").unwrap().until.is_none());

        let _ = fs::remove_dir_all(&root);
    }

    fn write_legacy(root: &Path, lines: &[&str]) {
        let dir = root.join(".fgos/observe").join(LEGACY_STORE);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("old-writer.jsonl"), lines.join("\n") + "\n").unwrap();
    }

    #[test]
    fn migrating_old_case_shards_twice_stores_every_case_event_once() {
        let root = create_test_dir("migrate");
        write_legacy(
            &root,
            &[
                r#"{"v":1,"type":"case-opened","ts":"2026-11-01T10:00:00.000Z","name":"old-1","project":"p","harness":"fgos","task":"t","headAtOpen":"abc"}"#,
                r#"{"v":1,"type":"case-closed","ts":"2026-11-01T11:00:00.000Z","name":"old-1","interventions":3,"verdict":"usable","note":"n","items":["tsk-9"],"sessions":["s-1"],"headAtClose":"def"}"#,
                r#"{"v":1,"type":"not-a-case"}"#,
            ],
        );

        let first = migrate_to_records(&root).unwrap();
        assert_eq!(first["written"], 2, "{first}");
        assert_eq!(first["unusable"].as_array().unwrap().len(), 1, "{first}");
        let second = migrate_to_records(&root).unwrap();
        assert_eq!(second["written"], 0, "{second}");
        assert_eq!(second["alreadyMigrated"], 2, "{second}");

        let migrated = find(&root, "old-1").expect("the migrated case is readable");
        assert_eq!(migrated.since, "2026-11-01T10:00:00.000Z");
        assert_eq!(migrated.head_at_open.as_deref(), Some("abc"));
        assert_eq!(migrated.interventions, Some(3));
        assert_eq!(migrated.items, vec!["tsk-9"]);
        assert_eq!(migrated.sessions, vec!["s-1"]);
        assert_eq!(migrated.head_at_close.as_deref(), Some("def"));
        assert!(root.join(".fgos/observe/cases/old-writer.jsonl").exists());

        let _ = fs::remove_dir_all(&root);
    }
}

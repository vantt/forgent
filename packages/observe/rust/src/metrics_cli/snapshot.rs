//! CLI handler for `fgos metrics snapshot [--dir <root>]`.
//!
//! Writes one `fgos.snapshot.recorded` record through the record door. The subject is the open case when there is
//! one, else the project. `read_last_snapshot` and `migrate_to_records` are the read side and the copy of the old
//! snapshot shards.

use crate::case_journal::{self, origin};
use crate::contract::{ObserveRequest, WorkObservationSource};
use crate::metrics_cli::entropy::calculate_entropy_score_and_parts;
use crate::metrics_cli::parse_flags;
use crate::record::registry::EmbeddedDeclaration;
use crate::record::store::{RecordDoor, WriteOutcome, RECORDS_STORE};
use crate::record::types::{AttrValue, Basis, Record, SubjectRef, RECORD_VERSION};
use crate::shard::{self, StoredRecord, UnsafeShard};
use crate::store_lock::acquire_store_lock;
use crate::time::now_iso;
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// The declaration of the snapshot kind, for the composition root's embedded list.
pub const SNAPSHOT_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-observe-snapshot",
    json: include_str!("../../snapshot-kinds.json"),
};

pub const SNAPSHOT_KIND: &str = "fgos.snapshot.recorded";
const COMPONENTS_ATTR: &str = "fgos.snapshot.components";
const SCORE_MEASURE: &str = "fgos.snapshot.entropy_score";
const WRITE_ORIGIN: &str = "fgos metrics snapshot";
const LEGACY_ORIGIN: &str = "legacy-snapshot-shard";
/// The old shard store the migration reads; nothing writes it any more.
const LEGACY_STORE: &str = "snapshots";

fn snapshot_door(root: &Path) -> RecordDoor {
    RecordDoor::new(root.to_path_buf(), vec![SNAPSHOT_DECLARATION], None)
}

/// The snapshot as a record: the case (when given) or the project is its subject; the entropy score is the
/// measure and the components, a map of label to points, are one JSON text attr.
fn snapshot_record(
    id: String,
    ts: String,
    subject: SubjectRef,
    score: serde_json::Number,
    components: &Map<String, Value>,
    source: &str,
) -> Record {
    Record {
        v: RECORD_VERSION,
        id,
        kind: SNAPSHOT_KIND.to_owned(),
        ts,
        end_ts: None,
        subject,
        refs: Vec::new(),
        attrs: BTreeMap::from([(
            COMPONENTS_ATTR.to_owned(),
            AttrValue::Str(Value::Object(components.clone()).to_string()),
        )]),
        measures: BTreeMap::from([(SCORE_MEASURE.to_owned(), score)]),
        basis: Basis::Derived,
        origin: origin(source),
        detail: None,
        redaction: None,
    }
}

pub fn dispatch_snapshot(
    req: &ObserveRequest,
    work_source: &dyn WorkObservationSource,
) -> Result<serde_json::Value, String> {
    parse_flags("snapshot", &req.args, &[], &[], false)?;
    let entropy_calc = calculate_entropy_score_and_parts(&req.root, work_source)?;
    let now = now_iso();

    // Check currently open case if any
    let active_case = case_journal::list_cases(&req.root, true)
        .ok()
        .and_then(|cases| cases.into_iter().next())
        .map(|c| c.name);

    let mut components = Map::new();
    for part in &entropy_calc.parts {
        components.insert(part.label.clone(), json!(part.points));
    }

    let subject = match &active_case {
        Some(name) => SubjectRef {
            kind: "case".to_owned(),
            id: name.clone(),
        },
        None => SubjectRef {
            kind: "project".to_owned(),
            id: case_journal::project_name(&req.root),
        },
    };
    let record = snapshot_record(
        String::new(),
        now,
        subject,
        entropy_calc.score.into(),
        &components,
        WRITE_ORIGIN,
    );
    let shown = old_form(&record);

    // Two processes sharing a writer id share a shard; the append is one
    // observe-lock critical section so their lines cannot interleave.
    let lock = acquire_store_lock(&req.root).map_err(|e| e.to_string())?;
    let outcome = snapshot_door(&req.root)
        .write_all_held(&lock, vec![record])
        .into_iter()
        .next();
    match outcome {
        Some(WriteOutcome::Written | WriteOutcome::Duplicate) => {}
        Some(WriteOutcome::Rejected(e) | WriteOutcome::Failed(e)) => {
            return Err(format!("cannot write snapshot: {e}"));
        }
        None => return Err("cannot write snapshot: the door stored nothing".to_owned()),
    }
    let shard_file = shard::shard_path(&req.root, RECORDS_STORE)
        .map_err(|e| format!("cannot write snapshot: {e}"))?;

    Ok(json!({
        "ok": true,
        "action": "snapshot",
        "record": shown,
        "path": shard_file.to_string_lossy(),
    }))
}

/// The snapshot shape the `snapshot` verb has always shown and `entropy` reads its trend from.
fn old_form(record: &Record) -> Value {
    let components = match record.attrs.get(COMPONENTS_ATTR) {
        Some(AttrValue::Str(text)) => serde_json::from_str(text).unwrap_or_else(|_| json!({})),
        _ => json!({}),
    };
    let score = record
        .measures
        .get(SCORE_MEASURE)
        .cloned()
        .unwrap_or_else(|| 0.into());
    let mut shown = Map::new();
    shown.insert("v".to_owned(), json!(1));
    shown.insert("type".to_owned(), json!("snapshot"));
    shown.insert("ts".to_owned(), json!(record.ts));
    if record.subject.kind == "case" {
        shown.insert("case".to_owned(), json!(record.subject.id));
    }
    shown.insert(
        "entropy".to_owned(),
        json!({ "score": score, "components": components }),
    );
    Value::Object(shown)
}

/// The most recent snapshot by instant, in the shape `dispatch_snapshot` shows; an unreadable store is an error, a
/// bad line is named and skipped.
pub fn read_last_snapshot(root: &Path) -> Result<Option<Value>, String> {
    let store =
        shard::read_store(root, RECORDS_STORE, UnsafeShard::Fail).map_err(|e| e.to_string())?;
    shard::warn_skipped(RECORDS_STORE, &store.invalid);
    Ok(store
        .records
        .into_iter()
        .filter_map(|stored| serde_json::from_value::<Record>(stored.value).ok())
        .filter(|record| record.kind == SNAPSHOT_KIND)
        .filter_map(|record| Some((parse_rfc3339_millis(&record.ts)?, record)))
        .max_by_key(|(millis, _)| *millis)
        .map(|(_, record)| old_form(&record)))
}

fn legacy_id(shard: &str, line: usize) -> String {
    format!("legacy:{LEGACY_STORE}:{shard}:{line}")
}

/// The record of one old snapshot shard line, or why the line cannot become one.
fn migrated_record(value: &Value, shard: &str, line: usize) -> Result<Record, String> {
    if value.get("type").and_then(Value::as_str) != Some("snapshot") {
        return Err("not a snapshot line".to_owned());
    }
    let ts = value
        .get("ts")
        .and_then(Value::as_str)
        .ok_or("no ts")?
        .to_owned();
    let entropy = value.get("entropy").ok_or("no entropy")?;
    let score = entropy
        .get("score")
        .and_then(Value::as_number)
        .cloned()
        .ok_or("no entropy score")?;
    let components = entropy
        .get("components")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let subject = match value.get("case").and_then(Value::as_str) {
        Some(name) => SubjectRef {
            kind: "case".to_owned(),
            id: name.to_owned(),
        },
        None => SubjectRef {
            kind: "project".to_owned(),
            id: "legacy".to_owned(),
        },
    };
    Ok(snapshot_record(
        legacy_id(shard, line),
        ts,
        subject,
        score,
        &components,
        LEGACY_ORIGIN,
    ))
}

/// Copies every old snapshot shard line into the record store through the record door, each under the fixed id
/// `legacy:snapshots:<shard>:<line>`, so a second run writes nothing already there. The whole run holds the observe
/// lock; the old shards are not touched. A line that cannot become a valid record is counted and named.
pub fn migrate_to_records(root: &Path) -> Result<Value, String> {
    let lock = acquire_store_lock(root).map_err(|e| e.to_string())?;
    let stored =
        shard::read_store(root, RECORDS_STORE, UnsafeShard::Fail).map_err(|e| e.to_string())?;
    let mut existing: HashSet<String> = stored
        .records
        .iter()
        .filter_map(|s| s.value.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let old =
        shard::read_store(root, LEGACY_STORE, UnsafeShard::Fail).map_err(|e| e.to_string())?;

    let (mut already, mut unusable, mut lines_in) = (0usize, Vec::new(), 0usize);
    let (mut records, mut places) = (Vec::new(), Vec::new());
    for StoredRecord { value, shard, line } in &old.records {
        lines_in += 1;
        let place = format!("{shard}:{line}");
        match migrated_record(value, shard, *line) {
            Ok(record) if existing.insert(record.id.clone()) => {
                records.push(record);
                places.push(place);
            }
            Ok(_) => already += 1,
            Err(reason) => unusable.push(format!("{place}: {reason}")),
        }
    }

    let mut written = 0usize;
    for (outcome, place) in snapshot_door(root)
        .write_all_held(&lock, records)
        .into_iter()
        .zip(&places)
    {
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
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn migrating_old_snapshot_shards_twice_stores_every_line_once() {
        let root =
            std::env::temp_dir().join(format!("fgos-snapshot-migrate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join(".fgos/observe").join(LEGACY_STORE);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("old.jsonl"),
            concat!(
                r#"{"v":1,"type":"snapshot","ts":"2026-11-01T10:00:00.000Z","case":"c-1","entropy":{"score":7,"components":{"stale-doing":4,"missing-actual":3}}}"#,
                "\n",
                r#"{"v":1,"type":"snapshot","ts":"2026-11-02T10:00:00.000Z","entropy":{"score":2,"components":{}}}"#,
                "\n"
            ),
        )
        .unwrap();

        let first = migrate_to_records(&root).unwrap();
        assert_eq!(first["written"], 2, "{first}");
        let second = migrate_to_records(&root).unwrap();
        assert_eq!(second["written"], 0, "{second}");
        assert_eq!(second["alreadyMigrated"], 2, "{second}");

        let last = read_last_snapshot(&root).unwrap().expect("a snapshot");
        assert_eq!(last["entropy"]["score"], 2);
        assert!(last.get("case").is_none());
        let _ = fs::remove_dir_all(&root);
    }
}

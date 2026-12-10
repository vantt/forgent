//! Rubric evaluations as `fgos.eval.recorded` records through the record door. The subject is the eval
//! (`eval:<evalId>`), each run it judged is a `run` ref, so scores join to runs with `fgos metrics query`. The record
//! id is `fgos.eval.recorded:<evalId>`, which keeps `evalId` unique. `migrate_to_records` copies the old shards of
//! `.fgos/observe/evals/` once; nothing writes them any more.

use crate::case_journal::origin;
use crate::record::registry::EmbeddedDeclaration;
use crate::record::store::{RecordDoor, WriteOutcome, RECORDS_STORE};
use crate::record::types::{AttrValue, Basis, Record, SubjectRef, RECORD_VERSION};
use crate::shard::{self, StoredRecord, UnsafeShard};
use crate::store_lock::acquire_store_lock;
use crate::time::now_iso;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// The declaration of the eval kind, for the composition root's embedded list.
pub const EVAL_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-observe-eval",
    json: include_str!("../eval-kinds.json"),
};

pub const EVAL_KIND: &str = "fgos.eval.recorded";
const HARNESS_ATTR: &str = "fgos.eval.harness";
const QUESTION_ATTR: &str = "fgos.eval.question";
const SETUP_ATTR: &str = "fgos.eval.setup";
const RUBRIC_ATTR: &str = "fgos.eval.rubric";
const JUDGE_ATTR: &str = "fgos.eval.judge";
const SCORES_ATTR: &str = "fgos.eval.scores";
const TOTAL_MEASURE: &str = "fgos.eval.score_total";
const WRITE_ORIGIN: &str = "fgos metrics eval";
const LEGACY_ORIGIN: &str = "legacy-eval-shard";
/// The old shard store the migration reads.
const LEGACY_STORE: &str = "evals";
const DISCUSSION_QUALITY_CRITERIA: [&str; 5] = [
    "perspective-spread",
    "decision-clarity",
    "counterfactual-depth",
    "evidence-discipline",
    "execution-quality",
];

/// Callers supply identities and judgments, not the journal envelope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalInput {
    pub eval_id: String,
    pub harness: String,
    pub question: String,
    pub setup: String,
    pub scores: BTreeMap<String, i64>,
    pub rubric: String,
    pub judge: String,
    pub run_refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvalRecord {
    pub v: u32,
    #[serde(rename = "type")]
    pub kind: String,
    pub ts: String,
    #[serde(rename = "evalId")]
    pub eval_id: String,
    pub harness: String,
    pub question: String,
    pub setup: String,
    pub scores: BTreeMap<String, i64>,
    pub rubric: String,
    pub judge: String,
    #[serde(rename = "runRefs")]
    pub run_refs: Vec<String>,
}

fn validate_fields(
    labels: &[(&str, &str)],
    scores: &BTreeMap<String, i64>,
    run_refs: &[String],
    rubric: &str,
) -> Result<(), String> {
    for (name, value) in labels {
        if value.trim().is_empty() {
            return Err(format!("{} must not be empty", name));
        }
    }
    if scores.is_empty() {
        return Err("scores must contain at least one criterion".into());
    }
    for (criterion, score) in scores {
        if criterion.trim().is_empty() {
            return Err("score criterion must not be empty".into());
        }
        if !(0..=2).contains(score) {
            return Err(format!(
                "score for \"{}\" must be an integer in 0..2 (got {})",
                criterion, score
            ));
        }
    }
    if rubric == "discussion-quality.v1"
        && (scores.len() != DISCUSSION_QUALITY_CRITERIA.len()
            || DISCUSSION_QUALITY_CRITERIA
                .iter()
                .any(|key| !scores.contains_key(*key)))
    {
        return Err("discussion-quality.v1 scores must contain exactly its five criteria".into());
    }
    if run_refs.iter().any(|id| id.trim().is_empty()) {
        return Err("runRefs must contain only nonempty run identifiers".into());
    }
    Ok(())
}

pub fn validate_input(input: &EvalInput) -> Result<(), String> {
    validate_fields(
        &[
            ("evalId", &input.eval_id),
            ("harness", &input.harness),
            ("question", &input.question),
            ("setup", &input.setup),
            ("rubric", &input.rubric),
            ("judge", &input.judge),
        ],
        &input.scores,
        &input.run_refs,
        &input.rubric,
    )
}

fn validate_record(record: &EvalRecord) -> Result<(), String> {
    if record.v != 1 || record.kind != "eval" {
        return Err("expected eval envelope v=1, type=eval".into());
    }
    validate_fields(
        &[
            ("ts", &record.ts),
            ("evalId", &record.eval_id),
            ("harness", &record.harness),
            ("question", &record.question),
            ("setup", &record.setup),
            ("rubric", &record.rubric),
            ("judge", &record.judge),
        ],
        &record.scores,
        &record.run_refs,
        &record.rubric,
    )
}

fn record_id(eval_id: &str) -> String {
    format!("{EVAL_KIND}:{eval_id}")
}

fn eval_door(root: &Path) -> RecordDoor {
    RecordDoor::new(root.to_path_buf(), vec![EVAL_DECLARATION], None)
}

fn text(value: &str) -> AttrValue {
    AttrValue::Str(value.to_owned())
}

/// The eval as a record: the scores are one JSON text attr and their sum is the measure.
fn eval_record(eval: &EvalRecord, source: &str) -> Record {
    let total: i64 = eval.scores.values().sum();
    Record {
        v: RECORD_VERSION,
        id: record_id(&eval.eval_id),
        kind: EVAL_KIND.to_owned(),
        ts: eval.ts.clone(),
        end_ts: None,
        subject: SubjectRef {
            kind: "eval".to_owned(),
            id: eval.eval_id.clone(),
        },
        refs: eval
            .run_refs
            .iter()
            .map(|id| SubjectRef {
                kind: "run".to_owned(),
                id: id.clone(),
            })
            .collect(),
        attrs: BTreeMap::from([
            (HARNESS_ATTR.to_owned(), text(&eval.harness)),
            (QUESTION_ATTR.to_owned(), text(&eval.question)),
            (SETUP_ATTR.to_owned(), text(&eval.setup)),
            (RUBRIC_ATTR.to_owned(), text(&eval.rubric)),
            (JUDGE_ATTR.to_owned(), text(&eval.judge)),
            (
                SCORES_ATTR.to_owned(),
                AttrValue::Str(json!(eval.scores).to_string()),
            ),
        ]),
        measures: BTreeMap::from([(TOTAL_MEASURE.to_owned(), total.into())]),
        basis: Basis::Reported,
        origin: origin(source),
        detail: None,
        redaction: None,
    }
}

/// The eval a record holds, in the shape the verb has always shown; `None` for a record of another kind or one that
/// does not carry the eval's attrs.
fn eval_of(record: &Record) -> Option<EvalRecord> {
    if record.kind != EVAL_KIND {
        return None;
    }
    let attr = |name: &str| match record.attrs.get(name) {
        Some(AttrValue::Str(value)) => Some(value.clone()),
        _ => None,
    };
    Some(EvalRecord {
        v: 1,
        kind: "eval".into(),
        ts: record.ts.clone(),
        eval_id: record.subject.id.clone(),
        harness: attr(HARNESS_ATTR)?,
        question: attr(QUESTION_ATTR)?,
        setup: attr(SETUP_ATTR)?,
        scores: serde_json::from_str(&attr(SCORES_ATTR)?).ok()?,
        rubric: attr(RUBRIC_ATTR)?,
        judge: attr(JUDGE_ATTR)?,
        run_refs: record
            .refs
            .iter()
            .filter(|r| r.kind == "run")
            .map(|r| r.id.clone())
            .collect(),
    })
}

/// Records one eval. An `evalId` that is already stored is refused, whether it came from this verb or from the
/// migration of the old shards.
pub fn record(root: &Path, input: EvalInput) -> Result<EvalRecord, String> {
    validate_input(&input)?;
    let eval = EvalRecord {
        v: 1,
        kind: "eval".into(),
        ts: now_iso(),
        eval_id: input.eval_id,
        harness: input.harness,
        question: input.question,
        setup: input.setup,
        scores: input.scores,
        rubric: input.rubric,
        judge: input.judge,
        run_refs: input.run_refs,
    };
    validate_record(&eval)?;
    let lock = acquire_store_lock(root).map_err(|e| e.to_string())?;
    match eval_door(root)
        .write_all_held(&lock, vec![eval_record(&eval, WRITE_ORIGIN)])
        .into_iter()
        .next()
    {
        Some(WriteOutcome::Written) => Ok(eval),
        Some(WriteOutcome::Duplicate) => Err(format!("duplicate evalId: {}", eval.eval_id)),
        Some(WriteOutcome::Rejected(e) | WriteOutcome::Failed(e)) => {
            Err(format!("cannot write eval: {e}"))
        }
        None => Err("cannot write eval: the door stored nothing".to_owned()),
    }
}

/// Every stored eval, oldest first (instant, then id), filtered by exact harness and question. An unreadable store
/// is an error; a bad line is named on stderr and skipped by the shard reader.
pub fn list(
    root: &Path,
    harness: Option<&str>,
    question: Option<&str>,
) -> Result<Vec<EvalRecord>, String> {
    let store =
        shard::read_store(root, RECORDS_STORE, UnsafeShard::Fail).map_err(|e| e.to_string())?;
    shard::warn_skipped(RECORDS_STORE, &store.invalid);
    let mut evals: Vec<EvalRecord> = store
        .records
        .into_iter()
        .filter_map(|stored| serde_json::from_value::<Record>(stored.value).ok())
        .filter_map(|record| eval_of(&record))
        .filter(|eval| {
            harness.is_none_or(|h| eval.harness == h) && question.is_none_or(|q| eval.question == q)
        })
        .collect();
    evals.sort_by(|a, b| a.ts.cmp(&b.ts).then_with(|| a.eval_id.cmp(&b.eval_id)));
    Ok(evals)
}

/// The record of one old shard line, or why the line cannot become one.
fn migrated_record(value: &Value) -> Result<Record, String> {
    let eval: EvalRecord = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    validate_record(&eval)?;
    Ok(eval_record(&eval, LEGACY_ORIGIN))
}

/// Copies every old eval shard line into the record store through the record door, each under the id
/// `fgos.eval.recorded:<evalId>`, so a second run writes nothing already there and a later `record` of the same
/// `evalId` is refused. The whole run holds the observe lock; the old shards are not touched. A line that cannot
/// become a valid record, or repeats an `evalId` an earlier line already holds, is counted and named.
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
        match migrated_record(value) {
            Ok(record) if existing.insert(record.id.clone()) => {
                records.push(record);
                places.push(place);
            }
            Ok(_) => already += 1,
            Err(reason) => unusable.push(format!("{place}: {reason}")),
        }
    }

    let mut written = 0usize;
    for (outcome, place) in eval_door(root)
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

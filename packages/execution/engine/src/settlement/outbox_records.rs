//! The records a caged agent left in its attempt's outbox. A call of the agent that cannot write the project's
//! stores (a worker or a head in its cage) appends the record to `records.jsonl` in the outbox, whose path the launch
//! passes in [`ATTEMPT_OUTBOX_ENV`]. When the attempt ends the host hands each line to the record door, as a worker's
//! frictions are handed to the friction door: only the locate record, with the run as its subject and ref. Nothing
//! here changes the result of a run: a bad line is warned and skipped.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use fgos_observe::record::types::{AttrValue, Origin, Record, SubjectRef};

/// The environment variable that tells the agent where its attempt's outbox is. The launch sets it in the agent's
/// own environment; a call of the agent that cannot write the project's stores leaves its records there.
pub const ATTEMPT_OUTBOX_ENV: &str = "FGOS_ATTEMPT_OUTBOX";

/// The file in the outbox the agent appends its records to, one JSON record per line.
pub const OUTBOX_RECORDS_FILE: &str = "records.jsonl";

/// The most the host reads of that file; what lies beyond is counted, not read.
pub const OUTBOX_RECORDS_MAX_BYTES: u64 = 1024 * 1024;

/// The one kind an outbox carries (a refresh call is the same kind with an attr): the agent writes the file, so it is
/// not a door to any other kind, `fgos.doc.write-check` included, which only the host's own check writes.
const OUTBOX_KIND: &str = "fgos.doc.locate";

/// The kind and measure of the one record that stands for the lines past the cap.
const DROPPED_KIND: &str = OUTBOX_KIND;
const DROPPED_MEASURE: &str = "fgos.doc.locate.dropped";
const STATE_ATTR: &str = "fgos.doc.locate.state";

/// Where a collected record is written: the record door of the host.
pub trait RecordSink {
    fn write(&self, root: &Path, record: Record) -> Result<(), String>;
}

/// The record door of `fgos-observe`, over a host's way to open it.
pub struct ObserveRecordSink<F: Fn(&Path) -> fgos_observe::record::store::RecordDoor>(pub F);

impl<F: Fn(&Path) -> fgos_observe::record::store::RecordDoor> RecordSink for ObserveRecordSink<F> {
    fn write(&self, root: &Path, record: Record) -> Result<(), String> {
        use fgos_observe::record::store::WriteOutcome;
        match (self.0)(root).write(record) {
            WriteOutcome::Written | WriteOutcome::Duplicate => Ok(()),
            WriteOutcome::Rejected(why) | WriteOutcome::Failed(why) => Err(why),
        }
    }
}

/// Hands every record of `<outbox>/records.jsonl` to `sink`, with `refs` added. Returns how many were written. The
/// subject and the origin are the host's, never the worker's line: the subject is the first of `refs` (the run), and
/// with none there is nothing to attribute a record to, so nothing is collected.
///
/// Reads at most [`OUTBOX_RECORDS_MAX_BYTES`]; the lines beyond are counted into one last record (the `dropped`
/// measure), so the number of calls stays right. The agent that wrote the ids minted them, so a second sweep of the
/// same file writes nothing new. A line that is not a record of the family is warned and skipped.
pub fn collect_outbox_records(
    sink: &dyn RecordSink,
    root: &Path,
    outbox: &Path,
    refs: &[SubjectRef],
) -> usize {
    let file = outbox.join(OUTBOX_RECORDS_FILE);
    let warn = |message: String| eprintln!("fgos: warning: outbox record {message}");
    let Some(subject) = refs.first() else {
        return 0;
    };
    // Never through a link: the agent can write the outbox.
    let Ok(meta) = fs::symlink_metadata(&file) else {
        return 0;
    };
    if !meta.is_file() {
        return 0;
    }
    let mut kept = Vec::new();
    let Ok(mut opened) = File::open(&file) else {
        return 0;
    };
    if let Err(e) = (&mut opened)
        .take(OUTBOX_RECORDS_MAX_BYTES)
        .read_to_end(&mut kept)
    {
        warn(format!("file cannot be read: {e}"));
        return 0;
    }
    // A line the cap fell inside belongs to the part past the cap, with every line after it.
    let beyond = if meta.len() > OUTBOX_RECORDS_MAX_BYTES {
        let whole = kept
            .iter()
            .rposition(|b| *b == b'\n')
            .map_or(0, |at| at + 1);
        let partial = kept.split_off(whole);
        Some(partial)
    } else {
        None
    };
    let mut written = 0;
    let mut last: Option<Record> = None;
    for line in kept.split(|b| *b == b'\n') {
        let text = String::from_utf8_lossy(line);
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let mut record = match serde_json::from_str::<Record>(text) {
            Ok(record) if record.kind == OUTBOX_KIND => record,
            Ok(record) => {
                warn(format!(
                    "of kind {} skipped: only {OUTBOX_KIND} is taken",
                    record.kind
                ));
                continue;
            }
            Err(e) => {
                warn(format!("line skipped: {e}"));
                continue;
            }
        };
        record.subject = subject.clone();
        record.origin = host_origin();
        for reference in refs {
            if !record.refs.contains(reference) {
                record.refs.push(reference.clone());
            }
        }
        last = Some(record.clone());
        match sink.write(root, record) {
            Ok(()) => written += 1,
            Err(why) => warn(format!("refused by the record door: {why}")),
        }
    }
    let Some(partial) = beyond else {
        return written;
    };
    let dropped = lines_in(partial, &mut opened);
    if dropped > 0 {
        match last {
            Some(base) => match sink.write(root, dropped_record(&base, refs, dropped)) {
                Ok(()) => written += 1,
                Err(why) => warn(format!("the count of lines past the cap refused: {why}")),
            },
            None => warn(format!(
                "{dropped} lines past the cap, none before it to name the session"
            )),
        }
    }
    written
}

/// The origin of a collected record: the documentation component of the host, whatever the line said.
fn host_origin() -> Origin {
    Origin {
        source: "documentation".to_owned(),
        component: Some("host".to_owned()),
        host: Some(fgos_process::facts::host()),
        ..Origin::default()
    }
}

/// The lines of `head` followed by the rest of `rest`, where a last line with no newline counts as one.
fn lines_in(head: Vec<u8>, rest: &mut File) -> u64 {
    let mut lines = head.iter().filter(|b| **b == b'\n').count() as u64;
    let mut open = head.last().is_some_and(|b| *b != b'\n');
    let mut chunk = vec![0u8; 64 * 1024];
    while let Ok(n) = rest.read(&mut chunk) {
        if n == 0 {
            break;
        }
        lines += chunk[..n].iter().filter(|b| **b == b'\n').count() as u64;
        open = chunk[n - 1] != b'\n';
    }
    lines + u64::from(open)
}

/// Collects the outbox of the attempt `envelope` describes: its `launch.outboxDir`, with the run named by
/// `<run_dir>/run.json` as a ref, written through `sink` for the project at the envelope's `cwd`. An envelope with no
/// outbox or no `cwd` collects nothing.
pub fn collect_attempt_records(
    sink: &dyn RecordSink,
    envelope: &serde_json::Value,
    run_dir: &Path,
) -> usize {
    let text = |value: Option<&serde_json::Value>| {
        value
            .and_then(serde_json::Value::as_str)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let (Some(outbox), Some(cwd)) = (
        text(envelope.get("launch").and_then(|l| l.get("outboxDir"))),
        text(envelope.get("cwd")),
    ) else {
        return 0;
    };
    let run = fs::read(run_dir.join("run.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|run| text(run.get("runId")));
    let refs: Vec<SubjectRef> = run
        .into_iter()
        .map(|id| SubjectRef {
            kind: "run".to_owned(),
            id,
        })
        .collect();
    collect_outbox_records(sink, Path::new(&cwd), Path::new(&outbox), &refs)
}

/// The one record that stands for `dropped` calls past the cap: the same session, a failed locate with the count.
/// Its id follows from the last record read, so collecting the same file again writes it once.
fn dropped_record(base: &Record, refs: &[SubjectRef], dropped: u64) -> Record {
    let mut stand_in = Record {
        id: format!("{}:dropped", base.id),
        kind: DROPPED_KIND.to_owned(),
        refs: base.refs.clone(),
        attrs: [(STATE_ATTR.to_owned(), AttrValue::Str("failed".to_owned()))].into(),
        measures: [(DROPPED_MEASURE.to_owned(), dropped.into())].into(),
        redaction: None,
        detail: None,
        end_ts: None,
        ..base.clone()
    };
    for reference in refs {
        if !stand_in.refs.contains(reference) {
            stand_in.refs.push(reference.clone());
        }
    }
    stand_in
}

//! The stand-in schema, the conversion of the real history into it, and the export back.

use crate::{
    load, ms,
    scratch::{git, Repo, Scratch},
    Res,
};
use fgos_work_item::model::{event::Event, view::View};
use rusqlite::{params, Connection};
use serde::Deserialize;
use serde_json::{value::RawValue, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const WORK: &str = "project:work-item";
pub const PROJECT: &str = "project";

pub fn open(path: &Path) -> Res<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(30))?;
    let mode: String = db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
    if mode != "wal" {
        return Err(format!("journal mode is {mode}").into());
    }
    db.execute_batch("PRAGMA synchronous=FULL")?;
    Ok(db)
}

const SCHEMA: &str = "
CREATE TABLE events (ledger TEXT NOT NULL, origin TEXT NOT NULL, seq INTEGER NOT NULL, ord INTEGER NOT NULL,
  type TEXT NOT NULL, scope TEXT NOT NULL, v INTEGER NOT NULL, schema_version INTEGER NOT NULL, ts TEXT NOT NULL,
  src TEXT NOT NULL, seen TEXT NOT NULL, h TEXT NOT NULL, payload BLOB NOT NULL, PRIMARY KEY (ledger, origin, seq));
CREATE INDEX events_order ON events (ledger, ord);
CREATE TABLE legacy (pos INTEGER PRIMARY KEY, file TEXT NOT NULL, line INTEGER NOT NULL, raw BLOB NOT NULL,
  newline INTEGER NOT NULL);
CREATE TABLE state (ledger TEXT NOT NULL, id TEXT NOT NULL, status TEXT NOT NULL, area TEXT NOT NULL,
  open INTEGER NOT NULL, body BLOB NOT NULL, PRIMARY KEY (ledger, id));
CREATE INDEX state_open ON state (ledger, open, area, status);
";

/// The envelope fields, with `payload` and `seen` kept as the bytes they were written with.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line<'a> {
    h: String,
    origin: String,
    #[serde(borrow)]
    payload: &'a RawValue,
    schema_version: u64,
    scope: String,
    #[serde(borrow)]
    seen: &'a RawValue,
    seq: u64,
    src: String,
    stream: String,
    ts: String,
    #[serde(rename = "type")]
    event_type: String,
    v: u8,
}

type Key = (String, String, u64);

/// Git objects named `<commit>:<path>`, through one `cat-file` process; `None` where the commit has no such path.
fn cat_file(repo: &Path, names: &[String]) -> Res<Vec<Option<Vec<u8>>>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().ok_or("no stdin")?;
    let asked = names.iter().map(|n| format!("{n}\n")).collect::<String>();
    let writer = std::thread::spawn(move || input.write_all(asked.as_bytes()));
    let out = child.wait_with_output()?;
    writer.join().map_err(|_| "writer panicked")??;
    let mut rest = out.stdout.as_slice();
    let mut found = Vec::with_capacity(names.len());
    for _ in names {
        let end = rest
            .iter()
            .position(|b| *b == b'\n')
            .ok_or("short output")?;
        let header = std::str::from_utf8(&rest[..end])?.to_owned();
        rest = &rest[end + 1..];
        if header.ends_with(" missing") {
            found.push(None);
            continue;
        }
        let size: usize = header.rsplit(' ').next().ok_or("no size")?.parse()?;
        found.push(Some(rest[..size].to_vec()));
        rest = &rest[size + 1..];
    }
    Ok(found)
}

/// Every event line of every event ref and mirror, once per stream position, as its source bytes.
fn source_lines(repo: &Path) -> Res<BTreeMap<Key, Vec<u8>>> {
    let commits = String::from_utf8(git(
        repo,
        &[
            "rev-list",
            "--glob=refs/fgos/events/*",
            "--glob=refs/fgos/remotes/origin/events/*",
        ],
    )?)?;
    let names: Vec<String> = commits
        .lines()
        .map(|c| format!("{c}:events.jsonl"))
        .collect();
    let mut lines = BTreeMap::new();
    for blob in cat_file(repo, &names)?.into_iter().flatten() {
        for raw in blob.split_inclusive(|b| *b == b'\n') {
            let Ok(line) = serde_json::from_slice::<Line>(raw) else {
                // A batch marker carries `kind` and no envelope.
                let value: Value = serde_json::from_slice(raw)?;
                if value.get("kind").is_some() {
                    continue;
                }
                return Err("a source line is neither an event nor a marker".into());
            };
            let key = (line.stream, line.origin, line.seq);
            if let Some(old) = lines.insert(key, raw.to_vec()) {
                if old != raw {
                    return Err("two different lines at one stream position".into());
                }
            }
        }
    }
    Ok(lines)
}

/// The legacy event files of the legacy commit, whole.
fn legacy_files(repo: &Path) -> Res<Vec<(String, Vec<u8>)>> {
    let listed = String::from_utf8(git(
        repo,
        &["ls-tree", "-r", "--name-only", "refs/fgos/legacy"],
    )?)?;
    let files: Vec<String> = listed
        .lines()
        .filter(|f| {
            *f == "events.jsonl"
                || f.strip_prefix("events/")
                    .is_some_and(|p| !p.contains('/') && p.ends_with(".jsonl"))
        })
        .map(str::to_owned)
        .collect();
    let names: Vec<String> = files
        .iter()
        .map(|f| format!("refs/fgos/legacy:{f}"))
        .collect();
    files
        .into_iter()
        .zip(cat_file(repo, &names)?)
        .map(|(file, blob)| Ok((file, blob.ok_or("legacy file missing")?)))
        .collect()
}

fn text_of(value: &str) -> Res<String> {
    Ok(serde_json::to_string(value)?)
}

/// The canonical line of one stored event, assembled from the columns and the payload bytes.
fn export_line(r: &rusqlite::Row) -> Res<(Key, Vec<u8>)> {
    let ledger: String = r.get("ledger")?;
    let origin: String = r.get("origin")?;
    let seq: u64 = r.get::<_, i64>("seq")? as u64;
    let payload: Vec<u8> = r.get("payload")?;
    let mut line = format!(
        "{{\"h\":{},\"origin\":{},\"payload\":",
        text_of(&r.get::<_, String>("h")?)?,
        text_of(&origin)?
    )
    .into_bytes();
    line.extend_from_slice(&payload);
    line.extend_from_slice(
        format!(
            ",\"schemaVersion\":{},\"scope\":{},\"seen\":{},\"seq\":{seq},\"src\":{},\"stream\":{},\"ts\":{},\"type\":{},\"v\":{}}}\n",
            r.get::<_, i64>("schema_version")?,
            text_of(&r.get::<_, String>("scope")?)?,
            r.get::<_, String>("seen")?,
            text_of(&r.get::<_, String>("src")?)?,
            text_of(&ledger)?,
            text_of(&r.get::<_, String>("ts")?)?,
            text_of(&r.get::<_, String>("type")?)?,
            r.get::<_, i64>("v")?,
        )
        .as_bytes(),
    );
    Ok(((ledger, origin, seq), line))
}

pub fn digest<'a>(parts: impl Iterator<Item = &'a [u8]>) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part);
    }
    format!("{:x}", hash.finalize())
}

fn work_state(db: &Connection, events: &[(String, Vec<u8>)]) -> Res<usize> {
    let mut view = View::default();
    for (at, (kind, payload)) in events.iter().enumerate() {
        view.apply_converging(at as u64 + 1, &work_event(kind, payload)?);
    }
    let mut insert = db.prepare("INSERT INTO state VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
    for item in view.items.values() {
        let open = !fgos_work_item::query::is_resolved(&item.status);
        insert.execute(params![
            WORK,
            item.id,
            item.status,
            item.area,
            open,
            serde_json::to_vec(item)?
        ])?;
    }
    Ok(view.items.len())
}

pub fn work_event(kind: &str, payload: &[u8]) -> Res<Event> {
    let mut value: Value = serde_json::from_slice(payload)?;
    value
        .as_object_mut()
        .ok_or("payload is not an object")?
        .insert("kind".into(), Value::String(kind.into()));
    Ok(serde_json::from_value(value)?)
}

/// Raised supervision entries with their state: a stand-in for the queue's private fold.
pub fn queue_fold(events: &[(String, Vec<u8>)]) -> Res<BTreeMap<String, (bool, String, Vec<u8>)>> {
    let mut raised = BTreeMap::new();
    let mut handled = BTreeSet::new();
    for (kind, payload) in events {
        let value: Value = serde_json::from_slice(payload)?;
        let Some(id) = value["id"].as_str() else {
            continue;
        };
        match kind.as_str() {
            "supervision.event-raised" => {
                let area = value["kind"].as_str().unwrap_or_default().to_owned();
                raised
                    .entry(id.to_owned())
                    .or_insert((true, area, payload.clone()));
            }
            "supervision.event-handled" => {
                handled.insert(id.to_owned());
            }
            _ => {}
        }
    }
    for id in handled {
        if let Some(entry) = raised.get_mut(&id) {
            entry.0 = false;
        }
    }
    Ok(raised)
}

/// `(type, payload bytes)` of one ledger in the order the store folds it.
pub fn ledger_events(db: &Connection, ledger: &str) -> Res<Vec<(String, Vec<u8>)>> {
    let mut statement =
        db.prepare("SELECT type, payload FROM events WHERE ledger = ?1 ORDER BY ord")?;
    let rows = statement.query_map([ledger], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub struct Conversion {
    pub path: PathBuf,
    pub legacy: usize,
    events: usize,
    exported_equal: usize,
    legacy_equal: bool,
    hashes_equal: bool,
    deferred: usize,
    ledgers: BTreeMap<String, usize>,
    states: (usize, usize),
    total_ms: f64,
    read_ms: f64,
    copy_ms: f64,
    export_ms: f64,
    load: String,
    with_legacy: bool,
}

impl Conversion {
    pub fn ok(&self) -> bool {
        self.exported_equal == self.events && self.legacy_equal && self.hashes_equal
    }

    pub fn print(&self) {
        let label = if self.with_legacy { "with" } else { "without" };
        println!(
            "\n{label} the legacy ref: {} events, {} legacy events read, {} deferred; load {}",
            self.events, self.legacy, self.deferred, self.load
        );
        println!(
            "  whole conversion {:.0} ms: read and verify {:.0}, copy {:.0}, export and compare counts, hashes and bytes {:.0}",
            self.total_ms, self.read_ms, self.copy_ms, self.export_ms
        );
        println!(
            "  byte-equal events {}/{}; legacy files byte-equal: {}; per-ledger counts and hashes equal: {}",
            self.exported_equal, self.events, self.legacy_equal, self.hashes_equal
        );
        println!(
            "  state rows: {} work items, {} raised supervision entries",
            self.states.0, self.states.1
        );
        println!("  events per ledger: {:?}", self.ledgers);
    }
}

/// Read every ledger through the crate, copy its source bytes into SQLite, compare, then export and compare.
pub fn convert(scratch: &Scratch, with_legacy: bool) -> Res<Conversion> {
    scratch.head(with_legacy)?;
    let repo_dir = scratch.repo_dir();
    let name = if with_legacy { "with" } else { "without" };
    let path = scratch.dir("db")?.join(format!("{name}.sqlite"));
    let started = Instant::now();

    let source = source_lines(&repo_dir)?;
    let mut ledgers = BTreeMap::new();
    for (ledger, _, _) in source.keys() {
        *ledgers.entry(ledger.clone()).or_insert(0usize) += 1;
    }
    let repo = Repo::open(&scratch.root)?;
    let mut order: BTreeMap<Key, usize> = BTreeMap::new();
    let (mut legacy, mut deferred) = (0, 0);
    for ledger in ledgers.keys() {
        let result = repo.read(&scratch.machine, ledger)?;
        legacy += result.legacy.len();
        deferred += result.deferred.len();
        // Deferred events are still stored: after the ordered ones.
        for event in result.sequence.iter().chain(&result.deferred) {
            if &event.stream == ledger {
                let at = order.len();
                order.insert((event.stream.clone(), event.origin.clone(), event.seq), at);
            }
        }
    }
    let read_ms = ms(started);
    if with_legacy && legacy == 0 {
        return Err("the run with the legacy ref read no legacy event".into());
    }
    if order.len() != source.len() {
        return Err(format!(
            "the crate read {} events, the refs hold {}",
            order.len(),
            source.len()
        )
        .into());
    }

    let copying = Instant::now();
    let files = if with_legacy {
        legacy_files(&repo_dir)?
    } else {
        Vec::new()
    };
    let mut db = open(&path)?;
    db.execute_batch(SCHEMA)?;
    let states;
    {
        let tx = db.transaction()?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO events VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            )?;
            for (key, raw) in &source {
                let line: Line = serde_json::from_slice(raw)?;
                let ord = *order.get(key).ok_or("an event the crate did not read")?;
                insert.execute(params![
                    line.stream,
                    line.origin,
                    line.seq as i64,
                    ord as i64,
                    line.event_type,
                    line.scope,
                    line.v,
                    line.schema_version as i64,
                    line.ts,
                    line.src,
                    line.seen.get(),
                    line.h,
                    line.payload.get().as_bytes(),
                ])?;
            }
            let mut insert =
                tx.prepare("INSERT INTO legacy (file, line, raw, newline) VALUES (?1,?2,?3,?4)")?;
            for (file, bytes) in &files {
                for (at, part) in bytes.split_inclusive(|b| *b == b'\n').enumerate() {
                    let newline = part.ends_with(b"\n");
                    let raw = &part[..part.len() - usize::from(newline)];
                    insert.execute(params![file, at as i64 + 1, raw, newline])?;
                }
            }
        }
        let work = work_state(&tx, &ledger_events(&tx, WORK)?)?;
        let queue = queue_fold(&ledger_events(&tx, PROJECT)?)?;
        {
            let mut insert = tx.prepare("INSERT INTO state VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
            for (id, (open, area, body)) in &queue {
                let status = if *open { "open" } else { "handled" };
                insert.execute(params![PROJECT, id, status, area, open, body])?;
            }
        }
        states = (work, queue.len());
        tx.commit()?;
    }

    // Counts and hashes of what SQLite holds, against the source.
    let copy_ms = ms(copying);
    let exporting = Instant::now();
    let mut exported = BTreeMap::new();
    {
        let mut statement = db.prepare("SELECT * FROM events")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let (key, line) = export_line(row)?;
            exported.insert(key, line);
        }
    }
    let exported_equal = source
        .iter()
        .filter(|(key, raw)| exported.get(*key) == Some(*raw))
        .count();
    let hashes_equal = ledgers.iter().all(|(ledger, count)| {
        let of = |map: &BTreeMap<Key, Vec<u8>>| {
            let lines: Vec<&[u8]> = map
                .iter()
                .filter(|(key, _)| &key.0 == ledger)
                .map(|(_, line)| line.as_slice())
                .collect();
            (lines.len(), digest(lines.into_iter()))
        };
        let exported = of(&exported);
        exported.0 == *count && exported == of(&source)
    });
    let mut back: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    {
        let mut statement = db.prepare("SELECT file, raw, newline FROM legacy ORDER BY pos")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let file = back.entry(row.get(0)?).or_default();
            file.extend(row.get::<_, Vec<u8>>(1)?);
            if row.get::<_, bool>(2)? {
                file.push(b'\n');
            }
        }
    }
    let legacy_equal = files
        .iter()
        .all(|(file, bytes)| back.get(file).map_or(bytes.is_empty(), |b| b == bytes));
    let export_ms = ms(exporting);
    let total_ms = ms(started);
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")?;

    Ok(Conversion {
        path,
        legacy,
        events: source.len(),
        exported_equal,
        legacy_equal,
        hashes_equal,
        deferred,
        ledgers,
        states,
        total_ms,
        read_ms,
        copy_ms,
        export_ms,
        load: load(),
        with_legacy,
    })
}

/// A checkpointed, self-contained copy of a closed database.
pub fn copy(from: &Path, to: &Path) -> Res<Connection> {
    std::fs::copy(from, to)?;
    open(to)
}

//! The result store, `.fgos/runtime/coding/test-results.db` of the main checkout: a cache of what runs said of each
//! unit and test, with the input list each was recorded with. One run is one transaction; rows are only added, equal
//! lists are stored once, and rows older than `verify.machine.resultDays` are removed. No list ever replaces another,
//! whichever branch recorded it.
//!
//! It is a cache and nothing else: without it, or with one that cannot be read, more tests run and no answer of a run
//! changes. A damaged file is set aside by whoever finds it, and a new one begun by the next write. What the store
//! cannot do is said in one line a run ([`say`]).

use super::outcome::{Status, TestResult};
use fgos_host_runtime::verify_contract::TestIdentity;
use rusqlite::{params, Connection, ErrorCode, OpenFlags, OptionalExtension, TransactionBehavior};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const STORE_PATH: &str = ".fgos/runtime/coding/test-results.db";
const VERSION: i64 = 1;
/// How long a reader or writer waits for another writer.
const BUSY: Duration = Duration::from_secs(30);
const DAY: u64 = 24 * 60 * 60;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS lists(id INTEGER PRIMARY KEY, entries TEXT NOT NULL UNIQUE);
CREATE TABLE IF NOT EXISTS runs(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, commit_id TEXT, clean INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS units(
    run INTEGER NOT NULL, adapter TEXT NOT NULL, unit TEXT NOT NULL, status TEXT, millis INTEGER,
    list INTEGER, inputs INTEGER, inputs_digest TEXT, context TEXT, state TEXT, fingerprint TEXT,
    complete INTEGER NOT NULL, compile INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS units_by_name ON units(adapter, unit, context, state);
CREATE INDEX IF NOT EXISTS units_by_fingerprint ON units(fingerprint);
CREATE TABLE IF NOT EXISTS tests(
    run INTEGER NOT NULL, adapter TEXT NOT NULL, suite TEXT NOT NULL, classname TEXT NOT NULL, name TEXT NOT NULL,
    status TEXT NOT NULL, millis INTEGER);
CREATE INDEX IF NOT EXISTS tests_by_name ON tests(adapter, suite, name);
CREATE TABLE IF NOT EXISTS reds(fingerprint TEXT NOT NULL, at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS reds_by_fingerprint ON reds(fingerprint);
CREATE TABLE IF NOT EXISTS untraced(binary_sha TEXT NOT NULL, unit TEXT NOT NULL, at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS surroundings(run INTEGER NOT NULL, adapter TEXT NOT NULL, digest TEXT NOT NULL);
";

/// What a unit's run came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitStatus {
    Passed,
    Failed,
    Flaky,
    Skipped,
    Missing,
}

impl UnitStatus {
    fn word(self) -> &'static str {
        match self {
            UnitStatus::Passed => "passed",
            UnitStatus::Failed => "failed",
            UnitStatus::Flaky => "flaky",
            UnitStatus::Skipped => "skipped",
            UnitStatus::Missing => "missing",
        }
    }

    fn of(word: &str) -> Option<UnitStatus> {
        [
            UnitStatus::Passed,
            UnitStatus::Failed,
            UnitStatus::Flaky,
            UnitStatus::Skipped,
            UnitStatus::Missing,
        ]
        .into_iter()
        .find(|status| status.word() == word)
    }
}

fn status_word(status: Status) -> &'static str {
    match status {
        Status::Passed => "passed",
        Status::Failed => "failed",
        Status::Flaky => "flaky",
        Status::Skipped => "skipped",
    }
}

/// One unit of one run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnitRow {
    pub adapter: String,
    pub unit: String,
    /// `None` for a list of what is compiled: no test stands behind it.
    pub status: Option<UnitStatus>,
    pub millis: Option<u64>,
    /// The list the unit recorded.
    pub list: Option<Vec<String>>,
    /// The entries `inputs_digest` was taken over: the list with its groups spelled out.
    pub inputs: Option<Vec<String>>,
    pub inputs_digest: Option<String>,
    pub context: Option<String>,
    /// The digest of where the checkout stood.
    pub state: Option<String>,
    pub fingerprint: Option<String>,
    pub complete: bool,
    pub compile: bool,
}

/// What one run adds.
#[derive(Debug, Default)]
pub struct RunRow {
    pub commit: Option<String>,
    /// The working tree was exactly its commit.
    pub clean: bool,
    pub units: Vec<UnitRow>,
    pub tests: Vec<TestResult>,
    /// Further fingerprints that were seen red: those of earlier lists under the state of a red unit.
    pub reds: Vec<String>,
    /// Built test programs, as `(unit, sha256)`, to run unwatched.
    pub untraced: Vec<(String, String)>,
    /// What each adapter's runs depended on beside their lists, as `(adapter, digest)`.
    pub surroundings: Vec<(String, String)>,
}

/// One kept list of a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub unit: String,
    pub status: Option<UnitStatus>,
    pub list: Vec<String>,
    pub inputs: Option<Vec<String>>,
    pub inputs_digest: Option<String>,
    pub context: Option<String>,
    pub fingerprint: Option<String>,
    pub complete: bool,
    pub compile: bool,
    pub millis: Option<u64>,
    pub commit: Option<String>,
    pub clean: bool,
}

pub fn path(main: &Path) -> PathBuf {
    main.join(STORE_PATH)
}

fn said(error: rusqlite::Error) -> String {
    error.to_string()
}

fn damaged(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
    )
}

fn version(db: &Connection) -> rusqlite::Result<i64> {
    db.query_row("PRAGMA user_version", [], |row| row.get(0))
}

fn newer(version: i64) -> String {
    format!("it was written by a newer fgOS (version {version})")
}

static SAID: AtomicBool = AtomicBool::new(false);
/// The store stayed locked for as long as a call waits: the run asks it nothing more.
static LOCKED: AtomicBool = AtomicBool::new(false);
const STAYS_LOCKED: &str = "it stays locked";

fn noted(failed: Failed) -> String {
    if let Failed::Sql(error) = &failed {
        if matches!(
            error.sqlite_error_code(),
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
        ) {
            LOCKED.store(true, Ordering::Relaxed);
        }
    }
    failed.said()
}

/// Prints the first thing the store could not do in this process; a process is one run.
pub(crate) fn say(line: &str) {
    if !SAID.swap(true, Ordering::Relaxed) {
        eprintln!("coding test: {line}");
    }
}

/// What a read answered, or nothing and one line.
pub(crate) fn or_said<T: Default>(main: &Path, read: Result<T, String>) -> T {
    read.unwrap_or_else(|why| {
        say(&format!(
            "the result store was not read: {}: {why}",
            path(main).display()
        ));
        T::default()
    })
}

enum Failed {
    Sql(rusqlite::Error),
    Other(String),
}

impl From<rusqlite::Error> for Failed {
    fn from(error: rusqlite::Error) -> Self {
        Failed::Sql(error)
    }
}

impl Failed {
    fn said(self) -> String {
        match self {
            Failed::Sql(error) => said(error),
            Failed::Other(why) => why,
        }
    }
}

/// Sets the damaged file at `path` aside, unless `again` now succeeds: another may already have begun a new one.
/// Answers whether it did.
fn set_aside(
    path: &Path,
    error: &rusqlite::Error,
    again: impl FnOnce() -> Result<(), Failed>,
) -> Result<bool, String> {
    // One finder at a time.
    let lock = std::fs::File::create(path.with_extension("db.lock")).map_err(|e| e.to_string())?;
    lock.lock().map_err(|e| e.to_string())?;
    match again() {
        Ok(()) => return Ok(false),
        Err(Failed::Sql(error)) if damaged(&error) => {}
        Err(failed) => return Err(failed.said()),
    }
    // What belonged to the damaged file goes first: stopped half way, no new file can meet its log.
    for suffix in ["-wal", "-shm"] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        let _ = std::fs::remove_file(name);
    }
    let aside = path.with_extension("db.damaged");
    std::fs::rename(path, &aside).map_err(|e| format!("{error}; not set aside: {e}"))?;
    say(&format!(
        "the result store was damaged ({error}) -- set aside as {}, a new one begun.",
        aside.display()
    ));
    Ok(true)
}

/// What `query` answers over the store, the default when there is none. A damaged file is set aside.
fn read<T: Default>(
    main: &Path,
    query: impl Fn(&Connection) -> rusqlite::Result<T>,
) -> Result<T, String> {
    let path = path(main);
    if LOCKED.load(Ordering::Relaxed) {
        return Err(STAYS_LOCKED.to_owned());
    }
    let attempt = || -> Result<T, Failed> {
        if !path
            .try_exists()
            .map_err(|e| Failed::Other(e.to_string()))?
        {
            return Ok(T::default());
        }
        let db = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        db.busy_timeout(BUSY)?;
        match version(&db)? {
            0 => Ok(T::default()),
            VERSION => Ok(query(&db)?),
            other => Err(Failed::Other(newer(other))),
        }
    };
    match attempt() {
        Err(Failed::Sql(error)) if damaged(&error) => {
            match set_aside(&path, &error, || attempt().map(drop))? {
                true => Ok(T::default()),
                false => attempt().map_err(noted),
            }
        }
        answer => answer.map_err(noted),
    }
}

/// Every kept list of the units of `adapter`, of every run and branch, oldest first.
pub fn kept(main: &Path, adapter: Option<&str>) -> Result<Vec<Kept>, String> {
    read(main, |db| {
        let mut query = db
        .prepare(
            "SELECT u.unit, u.status, l.entries, i.entries, u.inputs_digest, u.context, u.fingerprint,
                    u.complete, u.compile, u.millis, r.commit_id, r.clean
             FROM units u JOIN runs r ON r.id = u.run JOIN lists l ON l.id = u.list
             LEFT JOIN lists i ON i.id = u.inputs
             WHERE ?1 IS NULL OR u.adapter = ?1 ORDER BY r.id",
        )
        ?;
        let entries = |text: String| serde_json::from_str::<Vec<String>>(&text).unwrap_or_default();
        let rows = query.query_map(params![adapter], |row| {
            Ok(Kept {
                unit: row.get(0)?,
                status: row
                    .get::<_, Option<String>>(1)?
                    .and_then(|word| UnitStatus::of(&word)),
                list: entries(row.get(2)?),
                inputs: row.get::<_, Option<String>>(3)?.map(entries),
                inputs_digest: row.get(4)?,
                context: row.get(5)?,
                fingerprint: row.get(6)?,
                complete: row.get(7)?,
                compile: row.get(8)?,
                millis: row.get(9)?,
                commit: row.get(10)?,
                clean: row.get(11)?,
            })
        })?;
        rows.collect()
    })
}

/// One list kept of a unit, however many runs recorded it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptList {
    pub unit: String,
    /// The list as the unit recorded it, groups by name.
    pub entries: Vec<String>,
    /// The entries `digest` was taken over.
    pub inputs: Option<Vec<String>>,
    pub digest: Option<String>,
    pub complete: bool,
    /// What the run that kept it depended on beside its list.
    pub surroundings: Option<String>,
    /// The newest run that kept it.
    pub run: i64,
    /// The commit that run ran on, `None` when its working tree was not exactly one.
    pub commit: Option<String>,
}

/// Every list kept of the test units of `adapter`, of every run and branch.
pub fn lists(main: &Path, adapter: &str) -> Result<Vec<KeptList>, String> {
    read(main, |db| {
        let mut query = db.prepare(
            "SELECT u.unit, l.entries, i.entries, u.inputs_digest, u.complete, s.digest, MAX(u.run),
                    CASE WHEN r.clean THEN r.commit_id END
             FROM units u JOIN runs r ON r.id = u.run JOIN lists l ON l.id = u.list LEFT JOIN lists i ON i.id = u.inputs
             LEFT JOIN surroundings s ON s.run = u.run AND s.adapter = u.adapter
             WHERE u.adapter = ?1 AND NOT u.compile
             GROUP BY u.unit, u.list, u.inputs, u.inputs_digest, u.complete, s.digest",
        )?;
        let entries = |text: String| serde_json::from_str::<Vec<String>>(&text).unwrap_or_default();
        let rows = query.query_map(params![adapter], |row| {
            Ok(KeptList {
                unit: row.get(0)?,
                entries: entries(row.get(1)?),
                inputs: row.get::<_, Option<String>>(2)?.map(entries),
                digest: row.get(3)?,
                complete: row.get(4)?,
                surroundings: row.get(5)?,
                run: row.get(6)?,
                commit: row.get(7)?,
            })
        })?;
        rows.collect()
    })
}

/// The newest run, of any branch, in which each unit of `adapter` was red.
pub fn reds(main: &Path, adapter: &str) -> Result<BTreeMap<String, i64>, String> {
    read(main, |db| {
        let mut query = db.prepare(
            "SELECT unit, MAX(run) FROM units
             WHERE adapter = ?1 AND status IN ('failed', 'flaky', 'missing') GROUP BY unit",
        )?;
        let rows = query.query_map(params![adapter], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    })
}

/// The `(adapter, suite)` that each test once red or flaky is of, by test name.
pub fn red_owners(main: &Path) -> Result<BTreeMap<String, BTreeSet<(String, String)>>, String> {
    read(main, |db| {
        let mut query = db.prepare(
            "SELECT DISTINCT name, adapter, suite FROM tests WHERE status IN ('failed', 'flaky')",
        )?;
        let mut rows = query.query([])?;
        let mut out: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
        while let Some(row) = rows.next()? {
            out.entry(row.get(0)?)
                .or_default()
                .insert((row.get(1)?, row.get(2)?));
        }
        Ok(out)
    })
}

/// What the runs of exactly the commit `commit` on a clean tree said of each of `tests`: `Some(true)` every one
/// failed it, `Some(false)` one passed it, at once or on a second run, `None` none of them ran it.
pub fn red_at(
    main: &Path,
    commit: &str,
    tests: &[TestIdentity],
) -> Result<Vec<Option<bool>>, String> {
    let mut red = read(main, |db| {
        let mut statuses = db.prepare(
            "SELECT DISTINCT t.status FROM tests t JOIN runs r ON r.id = t.run
             WHERE r.commit_id = ?1 AND r.clean = 1
               AND t.adapter = ?2 AND t.suite = ?3 AND t.classname = ?4 AND t.name = ?5",
        )?;
        tests
            .iter()
            .map(|t| {
                let said = statuses
                    .query_map(
                        params![commit, t.adapter, t.suite, t.classname, t.name],
                        |row| row.get::<_, String>(0),
                    )?
                    .collect::<rusqlite::Result<Vec<String>>>()?;
                let mut ran = said.iter().filter(|s| *s != status_word(Status::Skipped));
                Ok(ran.next().map(|first| {
                    first == status_word(Status::Failed)
                        && ran.all(|s| s == status_word(Status::Failed))
                }))
            })
            .collect::<rusqlite::Result<Vec<Option<bool>>>>()
    })?;
    // No store yet answers nothing of any of them.
    red.resize(tests.len(), None);
    Ok(red)
}

/// Whether a result of this fingerprint was ever kept, and whether one of them had a complete list, so was green.
pub fn seen(main: &Path, fingerprint: &str) -> Result<(bool, bool), String> {
    read(main, |db| {
        db.query_row(
            "SELECT COUNT(*) > 0, COALESCE(MAX(complete), 0) FROM units WHERE fingerprint = ?1",
            params![fingerprint],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    })
}

/// The time of every kept unit run that was timed, shortest first.
pub fn unit_millis(main: &Path) -> Result<Vec<u64>, String> {
    read(main, |db| {
        let mut query = db.prepare(
            "SELECT millis FROM units WHERE millis IS NOT NULL AND NOT compile ORDER BY millis",
        )?;
        let rows = query.query_map([], |row| row.get(0))?;
        rows.collect()
    })
}

/// What each unit of `adapter` took the last time it was timed; the time of a unit `<group>::<part>` also counts for
/// its group.
pub fn unit_times(main: &Path, adapter: &str) -> Result<BTreeMap<String, u64>, String> {
    read(main, |db| {
        let mut query = db.prepare(
            "SELECT unit, millis FROM units WHERE adapter = ?1 AND millis IS NOT NULL AND NOT compile ORDER BY run",
        )?;
        let rows = query.query_map(params![adapter], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, u64>(1)?))
        })?;
        let mut latest = BTreeMap::new();
        for row in rows {
            let (unit, millis) = row?;
            latest.insert(unit, millis);
        }
        let mut out = latest.clone();
        for (unit, millis) in &latest {
            if let Some((group, _)) = unit.split_once("::") {
                *out.entry(group.to_owned()).or_default() += millis;
            }
        }
        Ok(out)
    })
}

/// The distinct `(unit, entries)` a query of two text columns answers.
fn lists_of(
    main: &Path,
    sql: &str,
    with: impl rusqlite::Params + Copy,
) -> Result<Vec<(String, Vec<String>)>, String> {
    read(main, |db| {
        let mut query = db.prepare(sql)?;
        let rows = query.query_map(with, |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.map(|row| {
            let (unit, text) = row?;
            Ok((unit, serde_json::from_str(&text).unwrap_or_default()))
        })
        .collect()
    })
}

/// What each compile group was built from, by unit: every complete list kept of it, joined.
pub fn compiled(main: &Path) -> Result<BTreeMap<String, Vec<String>>, String> {
    let lists = lists_of(
        main,
        "SELECT DISTINCT u.unit, l.entries FROM units u JOIN lists l ON l.id = u.list
         WHERE u.compile AND u.complete",
        [],
    )?;
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (unit, list) in lists {
        out.entry(unit).or_default().extend(list);
    }
    Ok(out
        .into_iter()
        .map(|(unit, list)| (unit, list.into_iter().collect()))
        .collect())
}

/// A complete list once kept of a unit, and the context it was proven in.
#[derive(Debug)]
pub struct Proof {
    pub unit: String,
    pub context: String,
    pub inputs: Vec<String>,
}

/// Every proof kept of the units of `adapter`, of every run and branch.
pub fn proofs(main: &Path, adapter: &str) -> Result<Vec<Proof>, String> {
    read(main, |db| {
        let mut query = db.prepare(
            "SELECT DISTINCT u.unit, u.context, i.entries FROM units u JOIN lists i ON i.id = u.inputs
             WHERE u.adapter = ?1 AND u.complete AND u.context IS NOT NULL",
        )?;
        let rows = query.query_map(params![adapter], |row| {
            let inputs: String = row.get(2)?;
            Ok(Proof {
                unit: row.get(0)?,
                context: row.get(1)?,
                inputs: serde_json::from_str(&inputs).unwrap_or_default(),
            })
        })?;
        rows.collect()
    })
}

/// Whether a result of this fingerprint was ever red or flaky.
pub fn was_red(main: &Path, fingerprint: &str) -> Result<bool, String> {
    read(main, |db| {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM reds WHERE fingerprint = ?1)",
            params![fingerprint],
            |row| row.get(0),
        )
    })
}

/// The built test programs to run unwatched, by sha256.
pub fn untraced(main: &Path) -> Result<BTreeSet<String>, String> {
    read(main, |db| {
        let mut query = db.prepare("SELECT binary_sha FROM untraced")?;
        let rows = query.query_map([], |row| row.get(0))?;
        rows.collect()
    })
}

/// Sets write-ahead mode, which answers busy without waiting while another connection opens the file.
fn write_ahead(db: &Connection) -> rusqlite::Result<()> {
    let from = Instant::now();
    loop {
        match db.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())) {
            Err(error)
                if error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && from.elapsed() < BUSY =>
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            other => return other,
        }
    }
}

fn list_id(db: &Connection, list: &Option<Vec<String>>) -> Result<Option<i64>, rusqlite::Error> {
    let Some(list) = list else { return Ok(None) };
    let text = serde_json::Value::from(list.clone()).to_string();
    db.execute(
        "INSERT OR IGNORE INTO lists(entries) VALUES (?1)",
        params![text],
    )?;
    db.query_row(
        "SELECT id FROM lists WHERE entries = ?1",
        params![text],
        |row| row.get(0),
    )
    .map(Some)
}

fn write(path: &Path, run: &RunRow, keep_days: u64, now: u64) -> Result<(), Failed> {
    let mut db = Connection::open(path)?;
    db.busy_timeout(BUSY)?;
    write_ahead(&db)?;
    let found = version(&db)?;
    if found != 0 && found != VERSION {
        return Err(Failed::Other(newer(found)));
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(SCHEMA)?;
    tx.pragma_update(None, "user_version", VERSION)?;

    let cutoff = now.saturating_sub(keep_days.saturating_mul(DAY));
    let mut removed = 0;
    for table in ["units", "tests", "surroundings"] {
        removed += tx.execute(
            &format!("DELETE FROM {table} WHERE run IN (SELECT id FROM runs WHERE at < ?1)"),
            params![cutoff],
        )?;
    }
    for table in ["runs", "reds", "untraced"] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE at < ?1"),
            params![cutoff],
        )?;
    }

    tx.execute(
        "INSERT INTO runs(at, commit_id, clean) VALUES (?1, ?2, ?3)",
        params![now, run.commit, run.clean],
    )?;
    let id = tx.last_insert_rowid();
    let red = |fingerprint: &str| {
        tx.execute(
            "INSERT INTO reds(fingerprint, at) VALUES (?1, ?2)",
            params![fingerprint, now],
        )
    };
    for unit in &run.units {
        let list = list_id(&tx, &unit.list)?;
        let inputs = list_id(&tx, &unit.inputs)?;
        tx.execute(
            "INSERT INTO units VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                id,
                unit.adapter,
                unit.unit,
                unit.status.map(UnitStatus::word),
                unit.millis,
                list,
                inputs,
                unit.inputs_digest,
                unit.context,
                unit.state,
                unit.fingerprint,
                unit.complete,
                unit.compile,
            ],
        )?;
        let Some(fingerprint) = &unit.fingerprint else {
            continue;
        };
        // Red here, or red before with the same checkout and the same tools: a later green does not clear it.
        let seen_red = matches!(unit.status, Some(UnitStatus::Failed | UnitStatus::Flaky))
            || tx
                .query_row(
                    "SELECT 1 FROM units WHERE adapter = ?1 AND unit = ?2 AND context = ?3 AND state = ?4
                     AND status IN ('failed', 'flaky') LIMIT 1",
                    params![unit.adapter, unit.unit, unit.context, unit.state],
                    |_| Ok(()),
                )
                .optional()?
                .is_some();
        if seen_red {
            red(fingerprint)?;
        }
    }
    for fingerprint in &run.reds {
        red(fingerprint)?;
    }
    for result in &run.tests {
        let test = &result.test;
        tx.execute(
            "INSERT INTO tests VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                test.adapter,
                test.suite,
                test.classname,
                test.name,
                status_word(result.status),
                result.millis
            ],
        )?;
    }
    for (adapter, digest) in &run.surroundings {
        tx.execute(
            "INSERT INTO surroundings(run, adapter, digest) VALUES (?1, ?2, ?3)",
            params![id, adapter, digest],
        )?;
    }
    for (unit, binary) in &run.untraced {
        tx.execute(
            "INSERT INTO untraced(binary_sha, unit, at) VALUES (?1, ?2, ?3)",
            params![binary, unit, now],
        )?;
    }
    // Only removed rows can have left a list behind.
    if removed > 0 {
        tx.execute(
            "DELETE FROM lists WHERE id NOT IN
             (SELECT list FROM units WHERE list IS NOT NULL
              UNION SELECT inputs FROM units WHERE inputs IS NOT NULL)",
            [],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Adds `run` in one transaction. A damaged file is set aside first, and said so.
pub fn record(main: &Path, run: &RunRow, keep_days: u64, now: u64) -> Result<(), String> {
    let path = path(main);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if LOCKED.load(Ordering::Relaxed) {
        return Err(STAYS_LOCKED.to_owned());
    }
    let write = || write(&path, run, keep_days, now);
    match write() {
        Err(Failed::Sql(error)) if damaged(&error) => match set_aside(&path, &error, write)? {
            true => write().map_err(noted),
            false => Ok(()),
        },
        answer => answer.map_err(noted),
    }
}

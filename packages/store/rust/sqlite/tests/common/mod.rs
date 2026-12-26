//! A whole store over this adapter: the lock, a ledger with one kept state, and the child processes of the tests.
//! A test file that spawns children declares `#[test] fn child_entry`, which does nothing in an ordinary run.
#![allow(dead_code)]

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use fgos_holder_lock::fair::{FairError, FairPlace, FairQueue};
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::LedgerId,
    memory::{ManualClock, SeededRandom},
    ports::{
        ledger::EventInput,
        lock::{Lock, LockGuard},
    },
    state::{FieldValue, FoldRule, Row, Rows},
    store::{Ports, Store},
};
use fgos_store_sqlite::SqliteStorage;

pub const LEDGER: &str = "project:sample";
pub const FOLD: &str = "items";
pub const REFILL: [&str; 2] = ["origin refs/fgos/events", "machine laptop"];

const ROLE: &str = "STORE_SQLITE_ROLE";

/// The store's short lock: the fair queue beside the database.
pub struct QueueLock {
    queue: FairQueue,
    wait: Duration,
}

struct Turn(FairPlace);
impl LockGuard for Turn {}

impl QueueLock {
    pub fn new(dir: &Path) -> Self {
        Self::waiting(dir, Duration::from_secs(30))
    }

    pub fn waiting(dir: &Path, wait: Duration) -> Self {
        Self {
            queue: FairQueue::new(dir.join("queue")),
            wait,
        }
    }
}

impl Lock for QueueLock {
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error> {
        match self.queue.acquire(self.wait) {
            Ok(place) => Ok(Box::new(Turn(place))),
            Err(error @ FairError::Timeout { .. }) => {
                Err(Error::new(ErrorCode::StoreLockTimeout, error.to_string()))
            }
            Err(error) => Err(Error::new(ErrorCode::StoreIo, error.to_string())),
        }
    }
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn database(dir: &Path) -> PathBuf {
    dir.join("store.sqlite")
}

pub fn refill() -> Vec<String> {
    REFILL.map(str::to_owned).to_vec()
}

pub fn storage(dir: &Path) -> Result<SqliteStorage, Error> {
    SqliteStorage::open(&database(dir), &QueueLock::new(dir), refill())
}

pub fn ledger() -> LedgerId {
    LedgerId::parse(LEDGER).unwrap()
}

struct Items(LedgerId);

impl FoldRule for Items {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        FOLD
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let key = event.payload["key"].as_str().unwrap_or_default().to_owned();
        rows.put(Row {
            key,
            value: event.payload.clone(),
            fields: [("open".to_owned(), FieldValue::Boolean(event.seq & 1 == 0))].into(),
        });
        Ok(())
    }
}

pub fn declarations() -> Declarations {
    let mut declarations = Declarations::new();
    declarations
        .add_document(
            r#"{"v":1,
                "types":[{"type":"sample.noted","domain":"sample","schemaVersion":1,"sealOnWrite":false}],
                "ledgers":[{"ledger":"project:sample","folds":[
                    {"name":"items","ruleVersion":1,"fields":[{"name":"open","type":"boolean"}]}]}]}"#,
        )
        .unwrap();
    declarations
}

pub fn store_with(dir: &Path, lock: Box<dyn Lock>) -> Store {
    let ports = Ports {
        local: Box::new(storage(dir).unwrap()),
        lock,
        clock: Box::new(ManualClock::default()),
        random: Box::new(SeededRandom::new(u64::from(std::process::id()))),
    };
    Store::open_for_writing(
        ports,
        declarations(),
        vec![Box::new(Items(ledger()))],
        "test",
        Box::new(|text: &str| text.to_owned()),
    )
    .unwrap()
}

pub fn store(dir: &Path) -> Store {
    store_with(dir, Box::new(QueueLock::new(dir)))
}

pub fn input(key: &str) -> EventInput {
    EventInput {
        event_type: "sample.noted".into(),
        schema_version: 1,
        payload: serde_json::json!({ "key": key, "text": "x".repeat(600) }),
        ts: "2026-01-01T00:00:00.000Z".into(),
    }
}

/// The role and directory of a child process, when this is one.
pub fn role() -> Option<(String, PathBuf)> {
    let spec = std::env::var(ROLE).ok()?;
    let (role, dir) = spec.split_once('=').expect("role=dir");
    Some((role.to_owned(), dir.into()))
}

/// What a child says to its parent, on a line of its own.
pub fn say(line: &str) {
    println!("\nchild {line}");
    std::io::stdout().flush().unwrap();
}

pub fn spawn(role: &str, dir: &Path) -> Child {
    let mut command = Command::new(std::env::current_exe().expect("test binary"));
    command
        .args(["--exact", "child_entry", "--nocapture"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    command.env(ROLE, format!("{role}={}", dir.display()));
    command.spawn().expect("spawn child")
}

pub fn wait_for(file: &Path) {
    let end = Instant::now() + Duration::from_secs(60);
    while !file.exists() {
        assert!(Instant::now() < end, "{} never appeared", file.display());
        std::thread::sleep(Duration::from_millis(1));
    }
}

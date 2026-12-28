//! Scratch repositories only: a bare origin and clones of it, with their own machine state.
#![allow(dead_code)]

pub mod host;
pub mod older;

use fgos_git::{GitDriver, RepositoryConfig, ResolveRepo};
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::Error,
    floor::MergeRule,
    ledger::LedgerId,
    ports::{durable::DurablePlace, ledger::EventInput, ledger::Ledger},
    state::{FieldValue, FoldRule, Row, Rows},
};
use fgos_store_open::{open_for_reading, open_for_writing, OpenStore, Setup, Writer};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

pub const LEDGER: &str = "project:sample";
/// One row per key, with the declared field `open`.
pub const ITEMS: &str = "items";
/// One row: the keys in the order of the events, which only a fold in that order gives.
pub const LOG: &str = "log";

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}

fn private_dir(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

/// Names the program that keeps the job of a borrowed Git child on Windows.
pub const BORROW_HELPER: &str = "FGOS_TEST_BORROW_HELPER";

/// That program: the example of this crate, beside the test binaries. A copy of a test binary run as an activated
/// host is elsewhere and is told by its parent.
pub fn borrow_helper() -> PathBuf {
    std::env::var_os(BORROW_HELPER).map_or_else(
        || {
            std::env::current_exe()
                .unwrap()
                .parent()
                .unwrap()
                .with_file_name("examples")
                .join(format!(
                    "store-open-borrow-helper{}",
                    std::env::consts::EXE_SUFFIX
                ))
        },
        PathBuf::from,
    )
}

/// Where the machine state of the world that holds `clone` is. Every store and Git driver of a test asks for it first.
pub fn state_of(clone: &Path) -> PathBuf {
    fgos_holder_lock::HelperExe::set_process_default(borrow_helper());
    clone.parent().unwrap().join("state")
}

pub struct World {
    pub root: PathBuf,
    pub remote: PathBuf,
}

impl World {
    pub fn new() -> Self {
        let root = fgos_process::test_support::temp_dir().join(format!(
            "so-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        private_dir(&root);
        let remote = root.join("remote.git");
        git(&root, &["init", "--bare", "-q", remote.to_str().unwrap()]);
        Self { root, remote }
    }

    /// A clone of the origin that can fetch and push events, on the machine `machine`.
    pub fn clone(&self, name: &str, machine: &str) -> PathBuf {
        let dir = self.root.join(name);
        git(
            &self.root,
            &[
                "clone",
                "-q",
                self.remote.to_str().unwrap(),
                dir.to_str().unwrap(),
            ],
        );
        private_dir(&dir);
        git(&dir, &["config", "fgos.machineid", machine]);
        // Git's writers refuse a workspace without the controller's activation fence.
        let fence = dir.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let driver = GitDriver::new(&state_of(&dir)).unwrap();
        let ResolveRepo::Repository(repo) = driver.resolve_repo(&dir, &dir).unwrap() else {
            panic!("a clone is a repository")
        };
        RepositoryConfig::ensure_fetch_mapping(
            &driver,
            &repo,
            "origin",
            &fgos_git::publication_fetch_mappings("origin").unwrap(),
            &format!("setup-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
        )
        .unwrap();
        dir
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct Items(LedgerId);
impl FoldRule for Items {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        ITEMS
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let key = event.payload["key"].as_str().unwrap_or_default().to_owned();
        let open = event.payload["open"].as_bool().unwrap_or(true);
        rows.put(Row {
            value: serde_json::json!({ "kept": key }),
            fields: [("open".to_owned(), FieldValue::Boolean(open))].into(),
            key,
        });
        Ok(())
    }
}

struct Log(LedgerId);
impl FoldRule for Log {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        LOG
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let mut keys = rows
            .get("all")?
            .map_or_else(Vec::new, |row| row.value.as_array().cloned().unwrap());
        keys.push(event.payload["key"].clone());
        rows.put(Row {
            key: "all".into(),
            value: keys.into(),
            fields: BTreeMap::new(),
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
                    {"name":"items","ruleVersion":1,"fields":[{"name":"open","type":"boolean"}]},
                    {"name":"log","ruleVersion":1}]}]}"#,
        )
        .unwrap();
    declarations
}

pub fn rules() -> Vec<Box<dyn FoldRule>> {
    let ledger = LedgerId::parse(LEDGER).unwrap();
    vec![Box::new(Items(ledger.clone())), Box::new(Log(ledger))]
}

pub fn setup(dir: &Path) -> Setup {
    Setup {
        declarations: declarations(),
        rules: rules(),
        state_root: Some(state_of(dir)),
        link: None,
    }
}

/// A ledger pruned after three days: nothing keeps it outside the machines, and its one fold merges.
pub const KEPT: &str = "project:kept";
pub const TAGS: &str = "tags";

struct Tags(LedgerId);
impl FoldRule for Tags {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        TAGS
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        rows.put(Row {
            key: event.payload["key"].as_str().unwrap_or_default().to_owned(),
            value: true.into(),
            fields: BTreeMap::new(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}
impl MergeRule for Tags {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
}

/// [`setup`] with [`KEPT`] declared.
pub fn kept_setup(dir: &Path) -> Setup {
    let mut given = setup(dir);
    given
        .declarations
        .add_document(
            r#"{"v":1,"types":[],"ledgers":[{"ledger":"project:kept","durable":"none","state":"mergeable","keep":3,"folds":[{"name":"tags","ruleVersion":1}]}]}"#,
        )
        .unwrap();
    given
        .rules
        .push(Box::new(Tags(LedgerId::parse(KEPT).unwrap())));
    given
}

pub fn keep(store: &mut OpenStore, key: &str, at_sec: u64) {
    let ts = fgos_identity::text::iso_utc(at_sec, 0);
    store
        .ledger(KEPT)
        .unwrap()
        .append(&[input_at(key, &ts)])
        .unwrap();
}

/// The keys the kept state of [`KEPT`] holds.
pub fn tags(store: &mut OpenStore) -> Vec<String> {
    let rows = store.ledger(KEPT).unwrap().state(TAGS).unwrap().rows;
    let mut keys: Vec<String> = rows.into_iter().map(|row| row.key).collect();
    keys.sort();
    keys
}

/// How many events of [`KEPT`] are still events here.
pub fn kept_events(store: &mut OpenStore) -> usize {
    let ledger = store.ledger(KEPT).unwrap().read(&Default::default());
    ledger.unwrap().events.len()
}

pub fn writer() -> Writer {
    Writer {
        name: "test".into(),
        masker: Box::new(|text: &str| text.to_owned()),
    }
}

pub fn write_to(dir: &Path) -> OpenStore {
    open_for_writing(dir, setup(dir), writer())
        .unwrap()
        .expect("a repository")
}

pub fn read_from(dir: &Path) -> OpenStore {
    open_for_reading(dir, setup(dir))
        .unwrap()
        .expect("a repository")
}

pub fn input_at(key: &str, ts: &str) -> EventInput {
    EventInput {
        event_type: "sample.noted".into(),
        schema_version: 1,
        payload: serde_json::json!({ "key": key }),
        ts: ts.into(),
    }
}

pub fn input(key: &str) -> EventInput {
    input_at(key, "2026-01-02T00:00:00.000Z")
}

pub fn append(store: &mut OpenStore, key: &str) {
    store.ledger(LEDGER).unwrap().append(&[input(key)]).unwrap();
}

pub fn events(store: &mut OpenStore) -> Vec<Envelope> {
    store
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events
}

/// The keys of the ledger's events, in order.
pub fn keys(store: &mut OpenStore) -> Vec<String> {
    events(store)
        .iter()
        .map(|e| e.payload["key"].as_str().unwrap().to_owned())
        .collect()
}

pub fn rows(store: &mut OpenStore, fold: &str) -> Vec<Row> {
    store.ledger(LEDGER).unwrap().state(fold).unwrap().rows
}

struct Memory(BTreeMap<String, Row>);
impl Rows for Memory {
    fn get(&mut self, key: &str) -> Result<Option<Row>, Error> {
        Ok(self.0.get(key).cloned())
    }
    fn put(&mut self, row: Row) {
        self.0.insert(row.key.clone(), row);
    }
    fn remove(&mut self, key: &str) {
        self.0.remove(key);
    }
}

/// The rows of `fold` folded from zero, apart from anything the store keeps.
pub fn from_zero(store: &mut OpenStore, fold: &str) -> Vec<Row> {
    let rule = rules().into_iter().find(|r| r.name() == fold).unwrap();
    let mut rows = Memory(BTreeMap::new());
    for event in &events(store) {
        rule.apply(&mut rows, event).unwrap();
    }
    rows.0.into_values().collect()
}

/// Sends what the clone holds to the origin.
pub fn push(store: &OpenStore) {
    let mut place = store.durable_place().unwrap();
    place.refresh().unwrap();
    let due = store
        .store()
        .due_for_durable(&place.held().unwrap())
        .unwrap();
    let taken = place.take(&due).unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
}

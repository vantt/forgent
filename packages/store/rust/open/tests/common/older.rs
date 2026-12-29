//! The store of the older releases: the files and refs they leave, written and read here for the conversion and the
//! way back. An older release's program against the same clones is `previous_release.rs`.

use super::{git, state_of, LEDGER};
use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
use fgos_store_core::{
    envelope::{Envelope, Scope},
    ledger::writer_key,
    ports::durable::{Batch, DurablePlace},
};
use fgos_store_git::{local_tip, open_log, Closing, EventRefs, GitPlace};
use fgos_store_open::{Layout, Record};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn layout(dir: &Path) -> Layout {
    Layout::new(&dir.join(".git")).unwrap()
}

fn machine(dir: &Path) -> String {
    git(dir, &["config", "fgos.machineid"])
}

/// The older release's record of the clone, made at its first write.
fn record(dir: &Path) -> Record {
    let layout = layout(dir);
    if let Some(record) = Record::read(&layout).unwrap() {
        return record;
    }
    for at in [
        layout.root.parent().unwrap().to_path_buf(),
        layout.root.clone(),
        layout.root.join("locks"),
    ] {
        fs::create_dir_all(&at).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&at, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    let machine = machine(dir);
    let record = Record {
        v: 1,
        store_id: fgos_store_core::envelope::sha256(dir.to_str().unwrap().as_bytes())[..32].into(),
        machine_id: machine,
        created_at: "2026-01-02T00:00:00.000Z".into(),
        common_dir: layout.common_dir.to_str().unwrap().into(),
        common_dir_dev_ino: fgos_store_open::common_dir_identity_of(&layout.common_dir).unwrap(),
    };
    record.replace(&layout).unwrap();
    record
}

fn driver(dir: &Path) -> (GitDriver, RepoHandle) {
    let driver = GitDriver::new(&state_of(dir)).unwrap();
    let ResolveRepo::Repository(repo) = driver.resolve_repo(dir, dir).unwrap() else {
        panic!("a clone is a repository")
    };
    (driver, repo)
}

fn seconds(ts: &str) -> Option<u64> {
    assert!(ts.starts_with("2026-01-02T00:00:00"), "{ts}");
    Some(1_767_312_000)
}

fn ledger_dir(dir: &Path, ledger: &str) -> PathBuf {
    layout(dir).root.join(ledger_dir_name(ledger))
}

/// The directory name the older release gives a ledger's files: a Windows file name cannot hold the colon.
pub fn ledger_dir_name(ledger: &str) -> String {
    if cfg!(windows) {
        ledger.replacen(':', "+", 1)
    } else {
        ledger.to_owned()
    }
}

/// The events of one ledger that are not yet in git.
fn open_events(dir: &Path, ledger: &str) -> Vec<Envelope> {
    match fs::read(ledger_dir(dir, ledger).join("active.jsonl")) {
        Ok(bytes) => open_log::whole(&bytes).unwrap(),
        Err(_) => Vec::new(),
    }
}

/// The highest number the receipt says is in git.
fn sealed(dir: &Path, ledger: &str) -> u64 {
    fs::read(ledger_dir(dir, ledger).join("sealed.json")).map_or(0, |bytes| {
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()["lastSeq"]
            .as_u64()
            .unwrap()
    })
}

fn in_refs(dir: &Path) -> EventRefs {
    let (driver, repo) = driver(dir);
    let mut refs = EventRefs::default();
    refs.advance(&driver, &repo, &machine(dir)).unwrap();
    refs
}

/// Takes the older release's write lock and writes only while the record still names the older form, as that release
/// does: what it acknowledges under the lock, a conversion holding it must find.
pub fn append_to(dir: &Path, ledger: &str, key: &str) -> Result<(), String> {
    append_seen(dir, ledger, key, Default::default())
}

/// [`append_to`] of an event written after `seen`.
pub fn append_seen(
    dir: &Path,
    ledger: &str,
    key: &str,
    seen: BTreeMap<String, u64>,
) -> Result<(), String> {
    record(dir);
    let lock = fgos_holder_lock::Resource::new(
        "event-append",
        layout(dir).root.join("locks/event-append.lock"),
    );
    let fgos_holder_lock::Acquire::Acquired(_held) = fgos_holder_lock::acquire(
        &lock,
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Ms(5000),
        2000,
    ) else {
        return Err("store-lock-timeout".into());
    };
    let record = record(dir);
    if record.v != 1 {
        return Err(format!("store.json says v {}", record.v));
    }
    let mut open = open_events(dir, ledger);
    let writer = writer_key(&record.store_id, ledger);
    let last = open
        .last()
        .map_or(0, |e| e.seq)
        .max(sealed(dir, ledger))
        .max(in_refs(dir).own_high(&writer));
    let mut event = Envelope {
        v: 4,
        event_type: "sample.noted".into(),
        scope: Scope::Project,
        origin: record.store_id,
        stream: ledger.into(),
        seq: last + 1,
        seen,
        ts: "2026-01-02T00:00:00.000Z".into(),
        src: "old".into(),
        schema_version: 1,
        payload: serde_json::json!({ "key": key }),
        h: String::new(),
    };
    event.h = event.compute_hash().unwrap();
    let at = ledger_dir(dir, ledger);
    fs::create_dir_all(&at).unwrap();
    let mut bytes = fs::read(at.join("active.jsonl")).unwrap_or_default();
    open.clear();
    open.push(event);
    bytes.extend(open_log::batch(&open).unwrap());
    fs::write(at.join("active.jsonl"), bytes).unwrap();
    fs::write(
        at.join("hwm.json"),
        format!("{{\"lastSeq\":{}}}\n", last + 1),
    )
    .unwrap();
    Ok(())
}

pub fn append(dir: &Path, key: &str) {
    append_to(dir, LEDGER, key).unwrap();
}

/// Moves what the clone's open log holds into its event ref.
pub fn seal_ledger(dir: &Path, ledger: &str) {
    let open = open_events(dir, ledger);
    let Some(last) = open.last().map(|e| e.seq) else {
        return;
    };
    let record = record(dir);
    let (driver, repo) = driver(dir);
    let machine = machine(dir);
    Closing {
        driver: &driver,
        repo: &repo,
        machine: &machine,
        clone_id: &record.store_id,
        remote: "origin",
        date: seconds,
    }
    .close(
        &[writer_key(&record.store_id, ledger)],
        &|_, from| Ok(open.iter().filter(|e| e.seq >= from).cloned().collect()),
        false,
    )
    .unwrap()
    .unwrap();
    let commit = local_tip(&driver, &repo, &machine).unwrap().unwrap();
    let receipt = serde_json::json!({ "lastSeq": last, "commit": commit.as_str() });
    let at = ledger_dir(dir, ledger);
    fs::write(at.join("sealed.json"), format!("{receipt}\n")).unwrap();
    fs::remove_file(at.join("active.jsonl")).unwrap();
}

/// Pushes and fetches, as the older release's `events sync` does.
pub fn sync_clone(dir: &Path) {
    let record = record(dir);
    let (driver, repo) = driver(dir);
    let refs = in_refs(dir);
    let mut own: BTreeMap<String, Vec<Envelope>> = BTreeMap::new();
    for event in refs.events().filter(|e| e.origin == record.store_id) {
        own.entry(writer_key(&event.origin, &event.stream))
            .or_default()
            .push(event.clone());
    }
    let batches: Vec<Batch> = own
        .into_iter()
        .map(|(writer, events)| Batch { writer, events })
        .collect();
    let mut place = GitPlace::open(
        driver,
        repo,
        &machine(dir),
        &record.store_id,
        "origin",
        seconds,
    )
    .unwrap();
    place.refresh().unwrap();
    let taken = place.take(&batches).unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
}

/// The keys the older release reads of one ledger, sorted: what its refs and its open log hold, which must be whole.
pub fn keys_of(dir: &Path, ledger: &str) -> Vec<String> {
    let mut events: BTreeMap<(String, u64), Envelope> = BTreeMap::new();
    let open = open_events(dir, ledger);
    for event in in_refs(dir).events().chain(&open) {
        if event.stream != ledger {
            continue;
        }
        let at = (event.origin.clone(), event.seq);
        if let Some(held) = events.insert(at, event.clone()) {
            assert_eq!(held.h, event.h, "two events under one number");
        }
    }
    let mut last: BTreeMap<&str, u64> = BTreeMap::new();
    for (origin, seq) in events.keys() {
        let held = last.entry(origin).or_default();
        assert_eq!(*seq, *held + 1, "{origin} lacks a number");
        *held = *seq;
    }
    if let Some(first) = open.first() {
        assert_eq!(
            first.seq,
            sealed(dir, ledger) + 1,
            "the open log starts after the receipt"
        );
    }
    let mut keys: Vec<String> = events
        .values()
        .map(|e| e.payload["key"].as_str().unwrap().to_owned())
        .collect();
    keys.sort();
    keys
}

pub fn keys(dir: &Path) -> Vec<String> {
    keys_of(dir, LEDGER)
}

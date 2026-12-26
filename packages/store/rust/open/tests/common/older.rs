//! The store of the older releases, written and read by the older crate itself.

use super::{git, state_of, LEDGER};
use fgos_git::{GitDriver, ResolveRepo};
use fgos_secrets::RedactionSet;
use fgos_store::{
    append::{append_masked, AppendRequest, EventInput, Positions},
    identity::StoreIdentity,
    layout::{Layout, StreamId},
    read::{read, ReadRequest},
    registry::{ConsumerContract, Registry},
    seal::{seal, SealRequest},
    sync::{sync, SyncRequest},
};
use std::path::Path;

fn layout(dir: &Path) -> Layout {
    Layout::from_common_dir(Some(&dir.join(".git"))).unwrap()
}

fn machine(dir: &Path) -> String {
    git(dir, &["config", "fgos.machineid"])
}

/// What the older release's setup makes: its directories, closed to other users.
fn make_lock_dirs(dir: &Path) {
    let root = layout(dir).root;
    for at in [root.parent().unwrap(), &root, &root.join("locks")] {
        std::fs::create_dir_all(at).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
}

fn registry() -> Registry {
    let mut registry = Registry::shipped().unwrap();
    let types: ConsumerContract = serde_json::from_str(
        r#"{"v":1,"types":[{"type":"sample.noted","domain":"sample","schemaVersion":1,"scope":"project","sealOnWrite":false}]}"#,
    )
    .unwrap();
    registry.register(types).unwrap();
    registry
}

fn driver(dir: &Path) -> (GitDriver, fgos_git::RepoHandle) {
    let driver = GitDriver::new(&state_of(dir)).unwrap();
    let ResolveRepo::Repository(repo) = driver.resolve_repo(dir, dir).unwrap() else {
        panic!("a clone is a repository")
    };
    (driver, repo)
}

pub fn append_to(dir: &Path, ledger: &str, key: &str) -> Result<(), fgos_store::errors::Error> {
    let stream = StreamId::parse(ledger).unwrap();
    make_lock_dirs(dir);
    append_masked(
        &layout(dir),
        &registry(),
        AppendRequest {
            stream: &stream,
            events: &[EventInput {
                event_type: "sample.noted".into(),
                schema_version: 1,
                payload: serde_json::json!({ "key": key }),
                ts: "2026-01-02T00:00:00.000Z".into(),
            }],
            cursor: &Positions::new(),
            writer: "old",
            machine: &machine(dir),
            held_ranks: &[],
        },
        &RedactionSet::new(),
    )
    .map(|_| ())
}

pub fn append(dir: &Path, key: &str) {
    append_to(dir, LEDGER, key).unwrap();
}

/// Moves what the clone's open log holds into git.
pub fn seal_ledger(dir: &Path, ledger: &str) {
    let (driver, repo) = driver(dir);
    let sealed = seal(
        &driver,
        &repo,
        SealRequest {
            layout: &layout(dir),
            machine: &machine(dir),
            stream: &StreamId::parse(ledger).unwrap(),
            held_ranks: &[],
            hot_lock_depth: 0,
            opportunistic: false,
        },
    )
    .unwrap();
    assert!(!sealed.busy);
}

/// Pushes and fetches, as the older release's `events sync` does.
pub fn sync_clone(dir: &Path) {
    let (driver, repo) = driver(dir);
    sync(
        &driver,
        &repo,
        SyncRequest {
            layout: &layout(dir),
            machine: &machine(dir),
            remote: "origin",
            no_push: false,
            opportunistic: false,
            held_ranks: &[],
            hot_lock_depth: 0,
        },
    )
    .unwrap();
}

/// Whether the older release opens the store at all.
pub fn opens(dir: &Path) -> bool {
    StoreIdentity::open(&layout(dir), &machine(dir)).is_ok()
}

/// The keys the older release reads, sorted.
pub fn keys_of(dir: &Path, ledger: &str) -> Vec<String> {
    let layout = layout(dir);
    let machine = machine(dir);
    let identity = StoreIdentity::open(&layout, &machine).unwrap();
    let (driver, repo) = driver(dir);
    let answer = read(
        &driver,
        &repo,
        ReadRequest {
            machine: &machine,
            layout: &layout,
            origin: &identity.store_id,
            streams: &[StreamId::parse(ledger).unwrap()],
            cursor: &Default::default(),
            folded: &[],
            project: true,
        },
    )
    .unwrap();
    assert!(answer.deferred.is_empty() && answer.missing.is_empty());
    let mut keys: Vec<String> = answer
        .events
        .iter()
        .map(|e| e.payload["key"].as_str().unwrap().to_owned())
        .collect();
    keys.sort();
    keys
}

pub fn keys(dir: &Path) -> Vec<String> {
    keys_of(dir, LEDGER)
}

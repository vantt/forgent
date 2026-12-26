//! What a caller of the door asks beside the ledgers: status, export, write admission and the masking of secrets.
mod common;

use common::*;
use fgos_store_core::error::ErrorCode;
use fgos_store_open::admit_write;
use std::{fs, path::Path};

#[test]
fn status_answers_every_key_the_older_status_had() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    store.seal(None, "origin", false).unwrap();
    append(&mut store, "two");
    let status = store.status("origin").unwrap();
    let mut found: Vec<&str> = status
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            "aheadBehind",
            "deferred",
            "guarantee",
            "integrityErrors",
            "lastFetch",
            "lastPush",
            "machineId",
            "machineRefShared",
            "missing",
            "orphanBranches",
            "refs",
            "skippedMirrors",
            "storeId",
            "streams",
            "sync",
            "v",
        ]
    );
    let row = status["streams"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["stream"] == LEDGER)
        .unwrap();
    assert_eq!(row["unsealedCount"], 1);
    assert_eq!(row["lastReceipt"]["lastSeq"], 1);
    assert_eq!(status["aheadBehind"]["ahead"], 1);
}

#[test]
fn an_export_writes_what_is_beyond_the_cursor_into_a_new_directory() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let out = world.root.join("first");
    let first = store.export(None, None, &out).unwrap();
    let read = |out: &Path| fs::read_to_string(out.join("events.jsonl")).unwrap();
    assert_eq!(read(&out).lines().count(), 1);
    assert!(store.export(None, None, &out).is_err(), "never overwrites");

    append(&mut store, "two");
    let next = world.root.join("next");
    store
        .export(None, Some(&first["cursor"].to_string()), &next)
        .unwrap();
    let lines = read(&next);
    assert_eq!(lines.lines().count(), 1);
    assert!(lines.contains("\"two\""));
    assert!(store
        .export(None, Some("{}"), &world.root.join("bad"))
        .is_err());
}

#[test]
fn a_clone_that_has_not_fetched_the_fenced_history_is_not_admitted_to_write() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let state = state_of(&dir);
    admit_write(&dir, Some(&state), "origin").unwrap();
    admit_write(&world.root, Some(&state), "origin").unwrap();
    fs::write(
        dir.join(".fgos/events"),
        format!(
            r#"{{"legacyRefOid":"{}","sealDigest":"{}","fromCommit":"{}"}}"#,
            "1".repeat(40),
            "2".repeat(64),
            "3".repeat(40)
        ),
    )
    .unwrap();
    git(&dir, &["add", "-f", ".fgos/events"]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-qm",
            "fence",
        ],
    );
    let refused = admit_write(&dir, Some(&state), "origin").unwrap_err();
    assert_eq!(refused.code, ErrorCode::StoreRefspecMissing);
    assert!(refused.to_string().contains("fetch the pinned legacy ref"));
}

/// Names the scratch clone to the child of the masking test.
const MASKED_CLONE: &str = "STORE_TEST_MASKED_CLONE";
const FAKE: &str = "fake-credential-for-the-door-0001";

/// The declaration sits in the global config of a private home and the value in the environment, both of which only a
/// process of its own can be given: the test runs itself again with them.
#[cfg(unix)]
#[test]
fn a_declared_secret_of_the_project_is_masked_whoever_writes() {
    if let Some(dir) = std::env::var_os(MASKED_CLONE) {
        let mut store = write_to(Path::new(&dir));
        append(&mut store, &format!("auth {FAKE} failed"));
        let stored = keys(&mut store);
        assert!(!stored[0].contains(FAKE), "{stored:?}");
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let home = world.root.join("home");
    fs::create_dir_all(home.join(".fgos")).unwrap();
    let config = home.join(".fgos/config.yaml");
    fs::write(
        &config,
        "secrets:\n  declarations:\n    DOOR_PROBE_TOKEN:\n      source: file\n      consumers: [probe]\n",
    )
    .unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o600)).unwrap();
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "a_declared_secret_of_the_project_is_masked_whoever_writes",
        ])
        .env("HOME", &home)
        .env("DOOR_PROBE_TOKEN", FAKE)
        .env(MASKED_CLONE, &dir)
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
    assert_eq!(keys(&mut read_from(&dir)).len(), 1, "the child wrote");
}

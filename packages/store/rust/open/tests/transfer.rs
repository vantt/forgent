//! Seal, sync and what an opened store answers about them.
mod common;

use common::*;
use fgos_store_core::{ledger::LedgerId, ports::ledger::Ledger};
use fgos_store_open::{
    is_shared_machine_ref, short_lock, Arrived, Layout, OpenStore, SyncRequest, Synced,
};
use std::{
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

const SYNC: SyncRequest<'static> = SyncRequest {
    remote: "origin",
    no_push: false,
    opportunistic: false,
};

fn sync(store: &mut OpenStore) -> Synced {
    store.sync(SYNC).unwrap()
}

const OWN_REF: &str = "refs/fgos/events/machine-a";

fn refs(repo: &Path, name: &str) -> String {
    git(repo, &["for-each-ref", "--format=%(objectname)", name])
}

#[test]
fn a_seal_commits_own_events_on_this_machines_ref_without_the_remote() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    append(&mut store, "two");
    // Nothing the seal does may need the origin.
    fs::rename(&world.remote, world.root.join("gone.git")).unwrap();

    let before = store.lifecycle().unwrap();
    assert_eq!(before.streams[0].unsealed_count, 2);
    assert!(before.streams[0].oldest_unsealed_age_sec > 0);
    assert_eq!(
        (before.holders[0].database, before.holders[0].local_ref),
        (2, 0)
    );

    let sealed = store.seal(None, "origin", false).unwrap();
    assert_eq!(
        (sealed.segments, sealed.last_seq, sealed.busy),
        (1, 2, false)
    );
    assert!(!refs(&dir, OWN_REF).is_empty());
    let after = store.lifecycle().unwrap();
    assert_eq!(after.streams[0].unsealed_count, 0);
    assert_eq!(
        (after.holders[0].local_ref, after.holders[0].durable_place),
        (2, 0)
    );
    assert_eq!(store.seal(None, "origin", false).unwrap().segments, 0);

    append(&mut store, "three");
    let ledger = LedgerId::parse(LEDGER).unwrap();
    let next = store.seal(Some(&ledger), "origin", false).unwrap();
    assert_eq!((next.segments, next.last_seq), (1, 3));
}

#[test]
fn a_sync_publishes_to_the_origin_and_another_clone_takes_it_in() {
    let world = World::new();
    let a = world.clone("a", "machine-a");
    let b = world.clone("b", "machine-b");
    let mut first = write_to(&a);
    append(&mut first, "one");

    let held_back = first
        .sync(SyncRequest {
            no_push: true,
            ..SYNC
        })
        .unwrap();
    assert!(!held_back.mirrors_changed);
    assert!(first.sync_record().unwrap().unpublished_since.is_some());
    assert!(refs(&world.remote, OWN_REF).is_empty());

    assert!(sync(&mut first).mirrors_changed);
    let record = first.sync_record().unwrap();
    assert_eq!((record.unpublished_since, record.error), (None, None));
    assert_eq!(record.last_push.unwrap().error, None);
    assert_eq!(record.tips.len(), 1);
    assert_eq!(first.lifecycle().unwrap().holders[0].durable_place, 1);
    // The older release reads the same file and refuses a field it does not know.
    let file = Layout::new(&a.join(".git")).unwrap().root.join("sync.json");
    let kept: serde_json::Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    let mut keys_written: Vec<&str> = kept
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys_written.sort_unstable();
    assert_eq!(
        keys_written,
        [
            "error",
            "lastFetch",
            "lastPush",
            "positions",
            "remote",
            "time",
            "tips",
            "unpublishedSince",
            "v",
            "warnings"
        ]
    );

    let mut second = write_to(&b);
    assert!(sync(&mut second).mirrors_changed);
    assert_eq!(keys(&mut second), ["one"]);
    assert!(!sync(&mut second).mirrors_changed);
}

#[test]
fn a_sync_the_origin_does_not_take_is_recorded_and_the_next_one_publishes() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    sync(&mut store);
    let published = |store: &fgos_store_open::OpenStore| {
        let record = store.sync_record().unwrap();
        (record.error, record.unpublished_since)
    };

    let away = world.root.join("away.git");
    fs::rename(&world.remote, &away).unwrap();
    append(&mut store, "two");
    assert!(store.sync(SYNC).is_err());
    let (error, since) = published(&store);
    assert!(error.is_some() && since.is_some());
    append(&mut store, "three");
    assert_eq!(keys(&mut store), ["one", "two", "three"]);
    fs::rename(&away, &world.remote).unwrap();

    // The origin answers a fetch and refuses the push.
    let before = refs(&world.remote, OWN_REF);
    git(
        &world.remote,
        &["config", "receive.hideRefs", "refs/fgos/events/"],
    );
    assert!(store.sync(SYNC).is_err());
    assert!(published(&store).0.is_some());
    git(&world.remote, &["config", "--unset", "receive.hideRefs"]);
    assert_eq!(refs(&world.remote, OWN_REF), before);

    sync(&mut store);
    assert_eq!(published(&store), (None, None));
    assert_eq!(refs(&world.remote, OWN_REF), refs(&dir, OWN_REF));
}

#[test]
fn a_sync_record_of_another_shape_is_refused() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    sync(&mut store);
    let file = Layout::new(&dir.join(".git"))
        .unwrap()
        .root
        .join("sync.json");
    let good: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for (field, value) in [("unexpected", true.into()), ("v", 2.into())] {
        let mut changed = good.clone();
        changed[field] = value;
        fs::write(&file, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(store.sync_record().is_err(), "{field}");
    }
}

#[test]
fn a_sync_names_a_machine_ref_two_clones_write() {
    let world = World::new();
    let a = world.clone("a", "machine-a");
    let b = world.clone("b", "machine-a");
    let mut first = write_to(&a);
    append(&mut first, "one");
    sync(&mut first);
    let mut second = write_to(&b);
    append(&mut second, "two");
    let synced = sync(&mut second);
    assert!(synced.warnings.iter().any(|w| is_shared_machine_ref(w)));
    assert_eq!(second.status("origin").unwrap()["machineRefShared"], true);
}

/// Releases a stalled push however the test ends.
#[cfg(unix)]
struct Release(std::path::PathBuf);
#[cfg(unix)]
impl Drop for Release {
    fn drop(&mut self) {
        let _ = fs::write(&self.0, "");
    }
}

#[cfg(unix)]
#[test]
fn no_lock_of_the_store_is_held_while_a_sync_waits_for_the_origin() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let (pushing, released) = (world.root.join("pushing"), world.root.join("released"));
    // Git's writers run no hook of the origin, but its receive side does ask this command which refs an alternate
    // has before it takes a push.
    let alternate = world.root.join("alternate.git");
    git(
        &world.root,
        &["init", "--bare", "-q", alternate.to_str().unwrap()],
    );
    fs::write(
        world.remote.join("objects/info/alternates"),
        format!("{}\n", alternate.join("objects").display()),
    )
    .unwrap();
    let stall = world.root.join("stall.sh");
    fs::write(
        &stall,
        format!(
            "#!/bin/sh\n: > '{}'\nn=0\nwhile [ ! -e '{}' ] && [ $n -lt 1200 ]; do sleep 0.05; n=$((n+1)); done\n",
            pushing.display(),
            released.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&stall, fs::Permissions::from_mode(0o700)).unwrap();
    git(
        &world.remote,
        &[
            "config",
            "core.alternateRefsCommand",
            stall.to_str().unwrap(),
        ],
    );
    append(&mut write_to(&dir), "one");

    thread::scope(|scope| {
        let syncing = scope.spawn(|| {
            sync(&mut write_to(&dir));
        });
        let release = Release(released.clone());
        let deadline = Instant::now() + Duration::from_secs(30);
        while !pushing.exists() {
            assert!(
                Instant::now() < deadline,
                "the push never reached the origin"
            );
            thread::sleep(Duration::from_millis(10));
        }

        let started = Instant::now();
        let mut store = write_to(&dir);
        append(&mut store, "two");
        assert_eq!(keys(&mut store), ["one", "two"]);
        drop(
            short_lock(&Layout::new(&dir.join(".git")).unwrap())
                .acquire()
                .unwrap(),
        );
        assert!(store.publishing().unwrap());
        store.lifecycle().unwrap();
        store.status("origin").unwrap();
        let busy = store
            .sync(SyncRequest {
                opportunistic: true,
                ..SYNC
            })
            .unwrap();
        assert!(busy.busy);
        assert!(store.seal(None, "origin", true).unwrap().busy);
        // Far under the thirty seconds a waiter for the store's lock gives up after.
        assert!(started.elapsed() < Duration::from_secs(20));
        assert!(!syncing.is_finished(), "the push was not stalled");

        drop(release);
        syncing.join().unwrap();
    });
}

/// Copies over what is there, so the directories stay the same ones, as after a disk restore.
fn copy_tree(from: &Path, to: &Path) {
    let from = from.join(".");
    fs::create_dir_all(to).unwrap();
    let copied = std::process::Command::new("cp")
        .arg("-af")
        .args([from.as_path(), to])
        .status()
        .unwrap();
    assert!(copied.success());
}

/// Without the link: the whole clone goes back, writes more than the origin holds, and syncs.
#[cfg(unix)]
#[test]
fn a_restored_clone_that_wrote_past_the_origin_publishes_under_a_new_id_and_loses_nothing() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let older = world.root.join("older");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    sync(&mut store);
    let first = store.clone_id().unwrap();
    drop(store);
    copy_tree(&dir, &older);
    let mut store = write_to(&dir);
    append(&mut store, "two");
    sync(&mut store);
    drop(store);
    copy_tree(&older, &dir);
    let mut store = write_to(&dir);
    append(&mut store, "three");
    append(&mut store, "four");
    sync(&mut store);
    sync(&mut store);
    assert_ne!(store.clone_id().unwrap(), first);

    let other = world.clone("b", "machine-b");
    let mut there = write_to(&other);
    there.pull().unwrap();
    let mut found = keys(&mut there);
    found.sort();
    assert_eq!(found, ["four", "one", "three", "two"]);
}

fn count(store: &mut OpenStore, key: &str) -> usize {
    keys(store).iter().filter(|held| *held == key).count()
}

/// A release older than closings would read a rewritten event and the one it replaces as two events.
#[cfg(unix)]
#[test]
fn a_rewritten_event_waits_off_git_while_some_active_machine_is_not_known_to_read_closings() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let older = world.root.join("older");
    let mut other = write_to(&world.clone("b", "machine-b"));
    // Active: its newest event is of today.
    let mut of_b = input("of-b");
    of_b.ts = fgos_identity::text::iso_utc_now();
    other.ledger(LEDGER).unwrap().append(&[of_b]).unwrap();
    sync(&mut other);
    let mut store = write_to(&dir);
    append(&mut store, "one");
    sync(&mut store);
    drop(store);
    copy_tree(&dir.join(git_dir()), &older);
    let mut store = write_to(&dir);
    append(&mut store, "original");
    let held_elsewhere = store
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events;
    drop(store);
    copy_tree(&older, &dir.join(git_dir()));
    let mut store = write_to(&dir);
    append(&mut store, "restored");
    sync(&mut store);
    // The other version comes back over the link; this clone closes its id and writes its own version again.
    store.receive(&held_elsewhere).unwrap();
    append(&mut store, "after");
    sync(&mut store);
    let warnings = store.sync_record().unwrap().warnings.join("\n");
    assert!(warnings.contains("wait to be published"), "{warnings}");
    assert!(warnings.contains("machine-b"), "{warnings}");
    let look = |name: &str| {
        let mut there = write_to(&world.clone(name, name));
        there.pull().unwrap();
        (count(&mut there, "restored"), count(&mut there, "after"))
    };
    assert_eq!(look("machine-c"), (1, 0));

    let numbers = Arrived {
        from: "machine-b".to_owned(),
        clone: other.clone_id().unwrap(),
        body: serde_json::json!({"kind": "numbers", "ledgers": {}}),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    store.deliver(&[numbers], now).unwrap();
    sync(&mut store);
    // Published now; a release that reads closings counts each once.
    assert_eq!(look("machine-d"), (1, 1));
}

/// The directory of a clone's repository.
fn git_dir() -> String {
    format!(".{}", "git")
}

/// A closed clone id keeps the events below the fork; they are still this clone's to publish.
#[cfg(unix)]
#[test]
fn what_was_written_under_a_closed_id_and_never_pushed_still_reaches_git() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let older = world.root.join("older");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let first = store.clone_id().unwrap().unwrap();
    drop(store);
    copy_tree(&dir.join(git_dir()), &older);
    let mut store = write_to(&dir);
    append(&mut store, "two");
    let elsewhere = events(&mut store);
    drop(store);
    copy_tree(&older, &dir.join(git_dir()));
    let mut store = write_to(&dir);
    append(&mut store, "three");
    store.receive(&elsewhere).unwrap();
    assert_ne!(store.clone_id().unwrap().unwrap(), first);

    let counted = store.lifecycle().unwrap();
    assert!(
        counted.holders.iter().any(|h| h.writer.starts_with(&first)),
        "{:?}",
        counted.holders
    );
    sync(&mut store);
    // The ref now holds events of the closed id too: they are this clone's, not another's on the same machine.
    let again = sync(&mut store);
    assert!(
        !again.warnings.iter().any(|w| is_shared_machine_ref(w)),
        "{:?}",
        again.warnings
    );
    assert_eq!(store.status("origin").unwrap()["machineRefShared"], false);
    let mut there = write_to(&world.clone("b", "machine-b"));
    there.pull().unwrap();
    let mut found = keys(&mut there);
    found.sort();
    assert_eq!(found, ["one", "three", "two"]);
}

#[test]
fn a_sync_of_a_clone_the_way_back_holds_says_that_nothing_comes_in() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let root = Layout::new(&dir.join(git_dir())).unwrap().root;
    fs::write(root.join("hold.json"), "{}\n").unwrap();
    let warnings = sync(&mut store).warnings.join("\n");
    assert!(warnings.contains("--release-hold"), "{warnings}");
    assert_eq!(store.status("origin").unwrap()["held"], true);
}

#[test]
fn status_reads_what_the_last_sync_saw_while_the_mirrors_are_unchanged() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    sync(&mut store);
    let summary = dir.join(git_dir()).join("fgos/events/place-summary.json");
    let kept = std::fs::read_to_string(&summary).unwrap();
    assert_eq!(store.status("origin").unwrap()["machineRefShared"], false);
    // The same tips with another answer in the file: the answer is the file's, so no mirror was walked.
    let mut other: serde_json::Value = serde_json::from_str(&kept).unwrap();
    other["ownClones"] = serde_json::json!(["ffffffffffffffffffffffffffffffff"]);
    std::fs::write(&summary, other.to_string()).unwrap();
    assert_eq!(store.status("origin").unwrap()["machineRefShared"], true);
    // Other tips: the file is left alone and the mirrors are read.
    other["tips"] = serde_json::json!({});
    std::fs::write(&summary, other.to_string()).unwrap();
    assert_eq!(store.status("origin").unwrap()["machineRefShared"], false);
}

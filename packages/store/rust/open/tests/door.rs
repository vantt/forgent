//! Opening: what a clone that never wrote gets, which stores are refused, what stops a program that opened
//! earlier, and how a lost database is rebuilt without giving a number twice.
mod common;

use common::*;
use fgos_store_core::{error::ErrorCode, ports::ledger::Ledger};
use fgos_store_open::{
    open_for_reading, open_for_writing, rebuild, Layout, OpenError, Record, DATABASE_FORM,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn layout(dir: &Path) -> Layout {
    Layout::new(&dir.join(".git")).unwrap()
}

fn record(dir: &Path) -> Record {
    Record::read(&layout(dir)).unwrap().unwrap()
}

fn refused_open(dir: &Path) -> OpenError {
    match open_for_writing(dir, setup(dir), writer()) {
        Err(error) => error,
        Ok(_) => panic!("opened"),
    }
}

#[test]
fn a_clone_that_never_wrote_reads_as_empty_and_gets_no_file() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    for mut store in [read_from(&dir), write_to(&dir)] {
        assert!(keys(&mut store).is_empty());
        assert!(rows(&mut store, ITEMS).is_empty());
        assert_eq!(store.clone_id().unwrap(), None);
    }
    assert!(!layout(&dir).database().exists());
    assert!(!layout(&dir).record().exists());
    assert!(open_for_reading(&world.root, setup(&dir))
        .unwrap()
        .is_none());
}

#[test]
fn the_first_write_makes_the_store_and_a_reader_opened_earlier_sees_it() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut earlier = read_from(&dir);
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let made = record(&dir);
    assert_eq!(made.v, DATABASE_FORM);
    assert_eq!(store.clone_id().unwrap(), Some(made.store_id));
    assert_eq!(keys(&mut earlier), ["one"]);
}

#[test]
fn a_store_of_the_older_form_is_not_opened() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    append(&mut write_to(&dir), "one");
    Record {
        v: 1,
        ..record(&dir)
    }
    .replace(&layout(&dir))
    .unwrap();
    assert!(matches!(refused_open(&dir), OpenError::NotConverted(_)));
    assert!(matches!(
        open_for_reading(&dir, setup(&dir)),
        Err(OpenError::NotConverted(_))
    ));
}

#[test]
fn a_write_is_refused_once_the_record_changed_under_the_program() {
    let older: fn(Record) -> Record = |r| Record { v: 1, ..r };
    let other: fn(Record) -> Record = |r| Record {
        store_id: "f".repeat(32),
        ..r
    };
    for change in [older, other] {
        let world = World::new();
        let dir = world.clone("a", "machine-a");
        let mut store = write_to(&dir);
        append(&mut store, "one");
        change(record(&dir)).replace(&layout(&dir)).unwrap();
        let refused = store
            .ledger(LEDGER)
            .unwrap()
            .append(&[input("two")])
            .unwrap_err();
        assert_eq!(refused.code, ErrorCode::StoreMoved, "{refused}");
        assert_eq!(keys(&mut store), ["one"], "nothing was written");
    }
}

#[test]
fn a_copied_clone_cannot_use_the_store_it_was_copied_with() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    append(&mut write_to(&dir), "one");
    let copy = world.root.join("copy");
    let status = std::process::Command::new("cp")
        .arg("-a")
        .args([&dir, &copy])
        .status()
        .unwrap();
    assert!(status.success());
    let OpenError::Failed(error) = refused_open(&copy) else {
        panic!("a copy is refused")
    };
    assert_eq!(error.code, ErrorCode::StoreMoved, "{error}");
}

/// A clone with two events pushed to the origin and a third that only its database has.
fn pushed_then_one_more(world: &World) -> PathBuf {
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    append(&mut store, "two");
    push(&store);
    append(&mut store, "unpushed");
    dir
}

fn remove_database(dir: &Path, log: &[u8]) {
    let database = layout(dir).database();
    for suffix in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(format!("{}{suffix}", database.display()));
    }
    if !log.is_empty() {
        fs::write(format!("{}-wal", database.display()), log).unwrap();
    }
}

#[test]
fn a_lost_database_is_never_empty_and_its_rebuild_gives_no_number_twice() {
    for log in [&[][..], &[7; 4096][..]] {
        let world = World::new();
        let dir = pushed_then_one_more(&world);
        let old = record(&dir).store_id;
        // Windows removes no database a program holds open, so there no program can have opened the lost one.
        let mut opened_before = (!cfg!(windows)).then(|| write_to(&dir));
        remove_database(&dir, log);

        assert!(matches!(refused_open(&dir), OpenError::NeedsRebuild(_)));
        assert!(matches!(
            open_for_reading(&dir, setup(&dir)),
            Err(OpenError::NeedsRebuild(_))
        ));
        let mut refused_write = || {
            let Some(opened_before) = opened_before.as_mut() else {
                return;
            };
            let refused = opened_before
                .ledger(LEDGER)
                .unwrap()
                .append(&[input("lost")])
                .unwrap_err();
            assert_eq!(refused.code, ErrorCode::StoreMoved, "{refused}");
        };
        refused_write();

        let rebuilt = rebuild(&dir, setup(&dir), writer()).unwrap().unwrap();
        assert_ne!(rebuilt.clone_id, old);
        // The id left behind is one this clone wrote under, not another clone.
        assert_eq!(write_to(&dir).clones().unwrap(), []);
        assert_eq!(rebuilt.pulled.stored, 2);
        assert_eq!(record(&dir).store_id, rebuilt.clone_id);
        assert_eq!(
            rebuilt.aside.len(),
            usize::from(!log.is_empty()),
            "a left log is kept aside: {:?}",
            rebuilt.aside
        );
        // The program that opened the lost database still cannot write.
        refused_write();

        let mut store = write_to(&dir);
        assert_eq!(keys(&mut store), ["one", "two"]);
        assert_eq!(rows(&mut store, ITEMS).len(), 2);
        let ack = store
            .ledger(LEDGER)
            .unwrap()
            .append(&[input("after")])
            .unwrap();
        assert_eq!(
            (ack.origin.as_str(), ack.first_seq),
            (&*rebuilt.clone_id, 1)
        );
        push(&store);
    }
}

#[test]
fn a_damaged_database_is_moved_aside_whole_by_the_rebuild() {
    let world = World::new();
    let dir = pushed_then_one_more(&world);
    fs::write(layout(&dir).database(), [0x5A; 8192]).unwrap();
    let OpenError::Failed(error) = refused_open(&dir) else {
        panic!("damage is refused")
    };
    assert_eq!(error.code, ErrorCode::StoreIntegrity, "{error}");
    let rebuilt = rebuild(&dir, setup(&dir), writer()).unwrap().unwrap();
    assert_eq!(fs::read(&rebuilt.aside[0]).unwrap(), [0x5A; 8192]);
    assert_eq!(keys(&mut write_to(&dir)), ["one", "two"]);
}

#[test]
fn a_rebuild_changes_nothing_of_a_whole_store_or_without_its_durable_place() {
    let world = World::new();
    let dir = pushed_then_one_more(&world);
    assert!(rebuild(&dir, setup(&dir), writer()).is_err());
    assert_eq!(keys(&mut write_to(&dir)), ["one", "two", "unpushed"]);

    let old = record(&dir);
    remove_database(&dir, &[]);
    fs::rename(&world.remote, world.root.join("away.git")).unwrap();
    assert!(rebuild(&dir, setup(&dir), writer()).is_err());
    assert_eq!(record(&dir), old);
    assert!(!layout(&dir).database().exists());
    let left: Vec<String> = fs::read_dir(&layout(&dir).root)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("rebuild-"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_missing_or_rewound_copy_of_another_machine_is_named_and_stops_no_read() {
    let world = World::new();
    let (a, b) = (world.clone("a", "machine-a"), world.clone("b", "machine-b"));
    let reference = "refs/fgos/events/machine-b";
    let mut there = write_to(&b);
    append(&mut there, "one");
    push(&there);
    let first = git(&world.remote, &["rev-parse", reference]);
    append(&mut there, "two");
    push(&there);
    let writer_b = format!("{}:{LEDGER}", there.clone_id().unwrap().unwrap());

    let mut here = write_to(&a);
    append(&mut here, "mine");
    let pulled = here.pull().unwrap();
    assert_eq!(pulled.stored, 2);
    assert!(pulled.skipped.is_empty(), "{:?}", pulled.skipped);

    for change in [
        vec!["update-ref", reference, &first],
        vec!["update-ref", "-d", reference],
    ] {
        git(&world.remote, &change);
        // A fetch never removes a mirror by itself.
        git(
            &a,
            &[
                "update-ref",
                "-d",
                "refs/fgos/remotes/origin/events/machine-b",
            ],
        );
        let skipped = write_to(&a).pull().unwrap().skipped;
        assert!(skipped.iter().any(|s| s.writer == writer_b), "{skipped:?}");
        let mut reader = read_from(&a);
        assert_eq!(reader.skipped().unwrap(), skipped);
        assert_eq!(keys(&mut reader).len(), 3, "what is held is read");
        assert_eq!(rows(&mut reader, ITEMS).len(), 3);
    }
}

#[cfg(unix)]
#[test]
fn a_lock_directory_others_can_write_stops_writes_until_it_is_private() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let locks = layout(&dir).root.join("locks");
    assert_eq!(
        fs::metadata(&locks).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let refused = |store: &mut fgos_store_open::OpenStore| {
        let error = store
            .ledger(LEDGER)
            .unwrap()
            .append(&[input("two")])
            .err()
            .unwrap();
        assert_eq!(
            error.code,
            ErrorCode::StoreLockDirInvalid,
            "{}",
            error.detail
        );
    };

    fs::set_permissions(&locks, fs::Permissions::from_mode(0o770)).unwrap();
    refused(&mut store);
    let kept = world.root.join("kept-locks");
    fs::rename(&locks, &kept).unwrap();
    symlink(&kept, &locks).unwrap();
    refused(&mut store);

    fs::remove_file(&locks).unwrap();
    fs::rename(&kept, &locks).unwrap();
    fs::set_permissions(&locks, fs::Permissions::from_mode(0o700)).unwrap();
    append(&mut store, "two");
    assert_eq!(keys(&mut store), ["one", "two"]);
}

#[test]
fn a_write_that_waited_too_long_names_who_holds_the_store() {
    use fgos_holder_lock::fair::FairQueue;
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let _held = FairQueue::new(layout(&dir).queue())
        .acquire(std::time::Duration::ZERO)
        .unwrap();
    let error = store
        .ledger(LEDGER)
        .unwrap()
        .append(&[input("two")])
        .err()
        .unwrap();
    assert_eq!(error.code, ErrorCode::StoreLockTimeout, "{}", error.detail);
    // Windows has no call that lists who holds a byte-range lock, and the refusal says so.
    let named = if cfg!(windows) {
        "the holder cannot be listed".to_owned()
    } else {
        format!("held by pid {}", std::process::id())
    };
    assert!(error.detail.contains(&named), "{}", error.detail);
}

/// Events sealed into this machine's event ref and never pushed are on this disk only there.
#[test]
fn a_rebuild_takes_in_what_was_sealed_and_never_pushed() {
    let world = World::new();
    let dir = pushed_then_one_more(&world);
    write_to(&dir).seal(None, "origin", false).unwrap();
    remove_database(&dir, &[]);
    rebuild(&dir, setup(&dir), writer()).unwrap().unwrap();
    assert_eq!(keys(&mut write_to(&dir)), ["one", "two", "unpushed"]);
}

#[test]
fn a_database_of_a_newer_schema_is_not_taken_for_a_damaged_one() {
    let world = World::new();
    let dir = pushed_then_one_more(&world);
    fgos_store_sqlite::rusqlite::Connection::open(layout(&dir).database())
        .unwrap()
        .execute_batch("UPDATE meta SET value = '999' WHERE name = 'schema'")
        .unwrap();
    assert!(rebuild(&dir, setup(&dir), writer()).is_err());
    assert!(layout(&dir).database().exists());
}

/// A kill between the database commit that closes an id and the write of `store.json` leaves the old id there.
#[test]
fn a_record_left_naming_a_closed_id_follows_the_database_at_the_next_open() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    append(&mut store, "one");
    let current = record(&dir).store_id;
    drop(store);
    Record {
        store_id: "f".repeat(32),
        ..record(&dir)
    }
    .replace(&layout(&dir))
    .unwrap();
    let mut store = write_to(&dir);
    assert_eq!(record(&dir).store_id, current);
    append(&mut store, "two");
}

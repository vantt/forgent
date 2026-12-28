//! Converting a clone's store and the way back: what a killed run leaves, what a writer that never pauses keeps,
//! who may run them, and when the old files go.
mod common;

use common::{host::*, older, *};
use fgos_store_core::{
    envelope::Envelope,
    error::ErrorCode,
    ports::{durable::DurablePlace, ledger::Ledger},
};
use fgos_store_open::{
    convert, delete_old_files, open_for_writing, rebuild, release_hold, revert_conversion,
    store_status, Layout, OldFiles, OpenError, Record, StoreForm, DATABASE_FORM, OLD_FILES_KEPT,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};

const CONVERT_STEPS: [&str; 6] = ["Read", "Copied", "Locked", "Tail", "Installed", "Recorded"];
const REVERT_STEPS: [&str; 7] = [
    "Checked", "Held", "Pushed", "Locked", "Placed", "Recorded", "Drained",
];

#[test]
fn host_process() {
    serve();
}

fn layout(dir: &Path) -> Layout {
    Layout::new(&dir.join(".git")).unwrap()
}

fn form(dir: &Path) -> u32 {
    Record::read(&layout(dir)).unwrap().unwrap().v
}

fn held(dir: &Path) -> bool {
    store_status(dir, Some(&state_of(dir)))
        .unwrap()
        .unwrap()
        .held
}

fn names(list: &[&str]) -> Vec<String> {
    let mut list: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    list.sort();
    list
}

fn new_keys(dir: &Path) -> Vec<String> {
    let mut found = keys(&mut read_from(dir));
    found.sort();
    found
}

/// Every file under the store and its bytes, the locks apart.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(at: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = fs::read_dir(at) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "locks") {
                    walk(&path, found);
                }
            } else if path.extension().is_none_or(|e| e != "db-shm") {
                // A database's shared-memory index changes with every reader and holds nothing.
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(&dir.join(".git/fgos/events"), &mut found);
    found
}

/// A clone of the older form holding its own events in git and in the open log, another ledger, and another clone's
/// event fetched from origin.
fn old_world() -> (World, PathBuf, PathBuf) {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let other = world.clone("b", "machine-b");
    older::append(&other, "theirs");
    older::seal_ledger(&other, LEDGER);
    older::sync_clone(&other);
    older::append(&dir, "sealed-1");
    older::append(&dir, "sealed-2");
    older::seal_ledger(&dir, LEDGER);
    older::sync_clone(&dir);
    older::append_to(&dir, "project", "base").unwrap();
    older::append(&dir, "open-1");
    older::append(&dir, "open-2");
    (world, dir, other)
}

const OLD: [&str; 5] = ["theirs", "sealed-1", "sealed-2", "open-1", "open-2"];

#[test]
fn a_converted_clone_reads_what_it_held_and_goes_on_numbering() {
    let (_world, dir, _) = old_world();
    let old_id = Record::read(&layout(&dir)).unwrap().unwrap().store_id;
    assert_eq!(older::keys(&dir), names(&OLD));
    let answered = convert_clone(&dir);
    assert!(answered.contains("events: 6"), "{answered}");

    assert_eq!(form(&dir), DATABASE_FORM);
    assert_eq!(new_keys(&dir), names(&OLD));
    let mut store = write_to(&dir);
    assert_eq!(store.clone_id().unwrap(), Some(old_id.clone()));
    append(&mut store, "new");
    let last = store
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events
        .into_iter()
        .find(|e| e.payload["key"] == "new")
        .unwrap();
    assert_eq!((last.origin, last.seq), (old_id, 5));
    assert!(convert_clone(&dir).contains("AlreadyConverted"));
}

#[test]
fn a_clone_that_never_wrote_has_nothing_to_convert_and_opening_converts_nothing() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    assert!(convert_clone(&dir).contains("NothingToConvert"));
    assert!(!layout(&dir).record().exists());

    older::append(&dir, "one");
    let before = files(&dir);
    assert!(matches!(
        open_for_writing(&dir, setup(&dir), writer()),
        Err(OpenError::NotConverted(_))
    ));
    assert_eq!(files(&dir), before);
}

#[test]
fn only_the_activated_releases_host_converts_takes_back_or_makes_the_store() {
    let (world, dir, _) = old_world();
    activate(&dir);
    let linked = world.root.join("linked");
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
    git(&dir, &["worktree", "add", "-q", linked.to_str().unwrap()]);
    let before = files(&dir);
    for at in [&dir, &linked] {
        assert!(matches!(
            convert(at, Some(&state_of(&dir)), &mut |_| {}),
            Err(OpenError::NotConverted(_))
        ));
    }
    assert_eq!(files(&dir), before);

    convert_clone(&dir);
    let before = files(&dir);
    let refused = revert_conversion(&linked, setup(&dir), &[], &mut |_| {}).unwrap_err();
    assert!(
        format!("{refused:?}").contains("activated release"),
        "{refused:?}"
    );
    assert_eq!(files(&dir), before);

    let fresh = world.clone("fresh", "machine-f");
    activate(&fresh);
    let mut store = write_to(&fresh);
    let refused = store
        .ledger(LEDGER)
        .unwrap()
        .append(&[input("x")])
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::StoreNotConverted);
    assert!(!layout(&fresh).record().exists());
    assert!(!layout(&fresh).database().exists());
}

#[test]
fn a_conversion_killed_at_any_step_leaves_one_whole_store_and_the_next_run_finishes() {
    // Each step has its own world and its own killed process, so the steps run at the same time.
    thread::scope(|scope| {
        for step in CONVERT_STEPS {
            scope.spawn(move || {
                let (_world, dir, _) = old_world();
                kill_at(&dir, "convert", step);
                let mut expected = OLD.to_vec();
                if step == "Recorded" {
                    assert_eq!(form(&dir), DATABASE_FORM, "{step}");
                    assert_eq!(new_keys(&dir), names(&expected), "{step}");
                } else {
                    assert_eq!(form(&dir), 1, "{step}");
                    assert_eq!(older::keys(&dir), names(&expected), "{step}");
                    // The older release goes on writing between the two runs.
                    older::append(&dir, "between");
                    expected.push("between");
                }
                convert_clone(&dir);
                assert_eq!(form(&dir), DATABASE_FORM, "{step}");
                assert_eq!(new_keys(&dir), names(&expected), "{step}");
                let leftovers = fs::read_dir(layout(&dir).root)
                    .unwrap()
                    .map(|e| e.unwrap().file_name().into_string().unwrap())
                    .filter(|n| n.starts_with("convert-"))
                    .count();
                assert_eq!(leftovers, 0, "{step}");
            });
        }
    });
}

#[test]
fn a_database_left_beside_an_old_record_is_replaced() {
    let (_world, dir, _) = old_world();
    let database = layout(&dir).database();
    fs::write(&database, b"left by a race").unwrap();
    fs::write(database.with_file_name("store.db-wal"), b"and its log").unwrap();
    convert_clone(&dir);
    assert_eq!(new_keys(&dir), names(&OLD));
}

#[test]
fn a_writer_that_never_pauses_loses_nothing_to_a_conversion() {
    let (_world, dir, _) = old_world();
    activate(&dir);
    let writing = {
        let dir = dir.clone();
        thread::spawn(move || {
            let (mut acknowledged, mut slowest) = (Vec::new(), Duration::ZERO);
            loop {
                let key = format!("w-{}", acknowledged.len());
                let started = Instant::now();
                let answer = older::append_to(&dir, LEDGER, &key);
                slowest = slowest.max(started.elapsed());
                match answer {
                    Ok(()) => acknowledged.push(key),
                    Err(error) => return (acknowledged, slowest, error),
                }
            }
        })
    };
    thread::sleep(Duration::from_millis(300));
    convert_clone(&dir);
    let (acknowledged, slowest, refusal) = writing.join().unwrap();
    assert!(!acknowledged.is_empty());
    assert!(
        !refusal.to_lowercase().contains("lock-timeout"),
        "{refusal}"
    );
    assert!(slowest < Duration::from_secs(5), "{slowest:?}");
    let held = new_keys(&dir);
    for key in &acknowledged {
        assert!(held.contains(key), "{key} was acknowledged and is gone");
    }
    assert_eq!(held.len(), OLD.len() + acknowledged.len(), "{refusal}");
}

/// A converted clone that wrote one event after origin last heard from it.
fn converted_world() -> (World, PathBuf, PathBuf) {
    let (world, dir, other) = old_world();
    convert_clone(&dir);
    append(&mut write_to(&dir), "new-1");
    (world, dir, other)
}

const BOTH: [&str; 6] = [
    "theirs", "sealed-1", "sealed-2", "open-1", "open-2", "new-1",
];

#[test]
fn the_way_back_carries_what_depends_on_a_lost_writer_and_names_what_the_older_release_cannot_read()
{
    let (world, dir, _) = converted_world();
    let peer = world.clone("p", "machine-p");
    let mut there = write_to(&peer);
    append(&mut there, "never-arrives");
    append(&mut there, "half");
    let theirs = events(&mut there);
    drop(there);
    let mut store = write_to(&dir);
    store.receive(&theirs[1..]).unwrap();
    store
        .declare_lost(&theirs[0].origin, 1, "disk lost")
        .unwrap();
    append(&mut store, "after-loss");
    drop(store);

    let answered = revert_clone(&dir);
    assert!(
        answered.contains("unreadable: [") && answered.contains(LEDGER),
        "{answered}"
    );
    let mut reader = write_to(&world.clone("c", "machine-c"));
    reader.pull().unwrap();
    let mut got = keys(&mut reader);
    got.sort();
    for key in ["half", "after-loss"] {
        assert!(got.iter().any(|k| k == key), "{key} in {got:?}");
    }
}

#[test]
fn the_way_back_hands_the_older_release_everything_and_it_goes_on() {
    let (_world, dir, other) = converted_world();
    revert_clone(&dir);
    assert_eq!(form(&dir), 1);
    assert!(held(&dir));
    assert_eq!(older::keys(&dir), names(&BOTH));
    assert_eq!(older::keys_of(&dir, "project"), names(&["base"]));
    older::append(&dir, "after");
    older::seal_ledger(&dir, LEDGER);
    older::sync_clone(&dir);
    older::append(&dir, "after-2");
    let mut all = BOTH.to_vec();
    all.extend(["after", "after-2"]);
    assert_eq!(older::keys(&dir), names(&all));
    older::sync_clone(&other);
    all.pop();
    assert_eq!(older::keys(&other), names(&all));
    all.push("after-2");

    // Run again, it only finishes what is left to finish; the hold keeps the clone from being converted.
    revert_clone(&dir);
    let refused = answer(&run(&dir, "convert", None));
    assert!(refused.contains("StoreNotConverted"), "{refused}");
    assert_eq!(form(&dir), 1);

    assert!(release_hold(&dir, Some(&state_of(&dir))).is_err());
    deactivate(&dir);
    assert!(release_hold(&dir, Some(&state_of(&dir))).unwrap());
    assert!(!release_hold(&dir, Some(&state_of(&dir))).unwrap());
    convert_clone(&dir);
    assert_eq!(new_keys(&dir), names(&all));
    revert_clone(&dir);
    assert_eq!(older::keys(&dir), names(&all));
    older::append(&dir, "last");
    all.push("last");
    assert_eq!(older::keys(&dir), names(&all));
}

#[test]
fn what_a_sync_publishes_during_the_way_back_is_not_held_twice() {
    let (_world, dir, other) = converted_world();
    let answered = answer(&run(&dir, "revert-beside-a-sync", None));
    assert!(answered.starts_with("Ok("), "{answered}");
    let mut all = BOTH.to_vec();
    all.extend(["published-meanwhile", "written-after"]);
    assert_eq!(older::keys(&dir), names(&all));
    older::seal_ledger(&dir, LEDGER);
    older::sync_clone(&dir);
    older::sync_clone(&other);
    assert_eq!(older::keys(&other), names(&all));
}

#[test]
fn an_event_of_another_clone_that_origin_lacks_reaches_git_on_the_way_back() {
    let (world, dir, other) = converted_world();
    let far = world.clone("d", "machine-d");
    let mut theirs = write_to(&far);
    append(&mut theirs, "only-here");
    let events = theirs
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events;
    write_to(&dir).receive(&events).unwrap();
    revert_clone(&dir);
    let mut all = BOTH.to_vec();
    all.push("only-here");
    assert_eq!(older::keys(&dir), names(&all));
    older::sync_clone(&other);
    assert_eq!(older::keys(&other), names(&all));
}

#[test]
fn a_way_back_killed_at_any_step_leaves_one_whole_store_and_the_next_run_finishes() {
    // Each step has its own world and its own killed process, so the steps run at the same time.
    thread::scope(|scope| {
        for step in REVERT_STEPS {
            scope.spawn(move || {
                let (_world, dir, _) = converted_world();
                kill_at(&dir, "revert", step);
                let mut expected = BOTH.to_vec();
                if matches!(step, "Recorded" | "Drained") {
                    assert_eq!(form(&dir), 1, "{step}");
                    assert_eq!(older::keys(&dir), names(&expected), "{step}");
                } else {
                    assert_eq!(form(&dir), DATABASE_FORM, "{step}");
                    assert_eq!(held(&dir), step != "Checked", "{step}");
                    // Own writes go on between the two runs.
                    append(&mut write_to(&dir), "between");
                    expected.push("between");
                    assert_eq!(new_keys(&dir), names(&expected), "{step}");
                }
                revert_clone(&dir);
                assert_eq!(form(&dir), 1, "{step}");
                assert!(held(&dir), "{step}");
                assert_eq!(older::keys(&dir), names(&expected), "{step}");
                older::append(&dir, "after");
                older::seal_ledger(&dir, LEDGER);
                expected.push("after");
                assert_eq!(older::keys(&dir), names(&expected), "{step}");
            });
        }
    });
}

#[test]
fn a_writer_that_never_pauses_loses_nothing_to_the_way_back() {
    let (_world, dir, _) = converted_world();
    activate(&dir);
    let writing = {
        let dir = dir.clone();
        thread::spawn(move || {
            let mut store = write_to(&dir);
            let mut acknowledged = Vec::new();
            loop {
                let key = format!("w-{}", acknowledged.len());
                match store.ledger(LEDGER).unwrap().append(&[input(&key)]) {
                    Ok(_) => acknowledged.push(key),
                    Err(error) => return (acknowledged, error),
                }
            }
        })
    };
    thread::sleep(Duration::from_millis(300));
    revert_clone(&dir);
    let (acknowledged, refusal) = writing.join().unwrap();
    assert!(!acknowledged.is_empty(), "{refusal:?}");
    assert_ne!(refusal.code, ErrorCode::StoreLockTimeout, "{refusal:?}");
    let held = older::keys(&dir);
    for key in &acknowledged {
        assert!(held.contains(key), "{key} was acknowledged and is gone");
    }
    assert_eq!(held.len(), BOTH.len() + acknowledged.len(), "{refusal:?}");
}

#[test]
fn the_way_back_ends_while_another_clone_keeps_pushing() {
    let (world, dir, _) = converted_world();
    let pusher = world.clone("c", "machine-c");
    let stop = Arc::new(AtomicBool::new(false));
    let pushing = {
        let (stop, pusher) = (stop.clone(), pusher.clone());
        thread::spawn(move || {
            let mut pushed = 0;
            while !stop.load(Ordering::Relaxed) {
                older::append(&pusher, &format!("c-{pushed}"));
                older::seal_ledger(&pusher, LEDGER);
                older::sync_clone(&pusher);
                pushed += 1;
            }
            pushed
        })
    };
    thread::sleep(Duration::from_millis(500));
    revert_clone(&dir);
    stop.store(true, Ordering::Relaxed);
    assert!(pushing.join().unwrap() > 0);
    assert_eq!(form(&dir), 1);
    let held = older::keys(&dir);
    for key in BOTH {
        assert!(held.contains(&key.to_string()), "{key}");
    }
}

#[test]
fn without_an_answer_from_origin_the_way_back_refuses_and_changes_nothing() {
    let (world, dir, _) = converted_world();
    let away = world.root.join("away.git");
    fs::rename(&world.remote, &away).unwrap();
    let before = files(&dir);
    let refused = answer(&run(&dir, "revert", None));
    assert!(refused.contains("origin does not answer"), "{refused}");
    assert_eq!(files(&dir), before);

    // The marker a killed run left goes with the refusal.
    fs::rename(&away, &world.remote).unwrap();
    kill_at(&dir, "revert", "Held");
    assert!(held(&dir));
    fs::rename(&world.remote, &away).unwrap();
    let refused = answer(&run(&dir, "revert", None));
    assert!(refused.contains("origin does not answer"), "{refused}");
    assert!(!held(&dir));
    assert_eq!(form(&dir), DATABASE_FORM);
}

#[test]
fn a_ledger_that_is_not_kept_in_git_stops_the_way_back_with_nothing_changed() {
    let (_world, dir, _) = converted_world();
    let before = files(&dir);
    let refused = answer(&run(&dir, "revert-off-git", None));
    assert!(
        refused.contains("project:sample is not kept in git"),
        "{refused}"
    );
    assert_eq!(files(&dir), before);
    assert!(!held(&dir));
}

#[test]
fn a_store_the_database_form_made_can_be_taken_back_too() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    append(&mut write_to(&dir), "one");
    revert_clone(&dir);
    assert_eq!(older::keys(&dir), names(&["one"]));
    older::append(&dir, "two");
    older::seal_ledger(&dir, LEDGER);
    older::sync_clone(&dir);
    assert_eq!(older::keys(&dir), names(&["one", "two"]));
}

/// What origin and this clone's event refs hold, as events.
fn in_git(dir: &Path) -> Vec<Envelope> {
    let store = read_from(dir);
    let mut place = store.durable_place().unwrap();
    let held = place.refresh().unwrap().held;
    held.keys()
        .flat_map(|writer| place.give(writer, 1, usize::MAX).unwrap())
        .collect()
}

#[test]
fn while_the_way_back_holds_a_clone_nothing_of_another_clone_comes_in() {
    let (_world, dir, other) = converted_world();
    older::append(&other, "theirs-2");
    older::seal_ledger(&other, LEDGER);
    older::sync_clone(&other);
    kill_at(&dir, "revert", "Held");

    let mut store = write_to(&dir);
    assert!(!store.receiving().unwrap());
    append(&mut store, "own");
    assert!(rebuild(&dir, setup(&dir), writer()).is_err());
    let theirs = in_git(&dir);
    assert!(theirs.iter().any(|e| e.payload["key"] == "theirs-2"));
    store.receive(&theirs).unwrap();
    let mut expected = BOTH.to_vec();
    expected.push("own");
    assert_eq!(new_keys(&dir), names(&expected));

    deactivate(&dir);
    release_hold(&dir, Some(&state_of(&dir))).unwrap();
    assert!(store.receiving().unwrap());
    store.receive(&theirs).unwrap();
    expected.push("theirs-2");
    assert_eq!(new_keys(&dir), names(&expected));
}

#[test]
fn the_old_files_go_thirty_days_after_the_conversion_only_while_they_match() {
    let (_world, dir, _) = converted_world();
    let state = state_of(&dir);
    let active = layout(&dir)
        .root
        .join(older::ledger_dir_name(LEDGER))
        .join("active.jsonl");
    let original = fs::read(&active).unwrap();
    // Under an activation, only its host deletes.
    assert!(delete_old_files(&dir, Some(&state), SystemTime::now()).is_err());
    deactivate(&dir);
    let delete = |at: SystemTime| delete_old_files(&dir, Some(&state), at).unwrap();
    let day = Duration::from_secs(24 * 60 * 60);

    assert_eq!(delete(SystemTime::now() + 29 * day), OldFiles::NotDue);
    assert_eq!(fs::read(&active).unwrap(), original);

    // An event the database does not hold, as if the older release had written on beside the database.
    let record = Record::read(&layout(&dir)).unwrap().unwrap();
    Record {
        v: 1,
        ..record.clone()
    }
    .replace(&layout(&dir))
    .unwrap();
    older::append(&dir, "only-in-the-files");
    record.replace(&layout(&dir)).unwrap();
    let with_more = fs::read(&active).unwrap();
    let kept = delete(SystemTime::now() + OLD_FILES_KEPT + day);
    assert!(matches!(kept, OldFiles::Kept(_)), "{kept:?}");
    assert_eq!(fs::read(&active).unwrap(), with_more);

    fs::write(&active, &original).unwrap();
    // What was moved aside goes too, each entry only when the database holds every event of it.
    let replaced = layout(&dir).root.join("replaced");
    let aside = |id: &str, bytes: &[u8]| {
        let ledger = replaced.join(id).join(older::ledger_dir_name(LEDGER));
        fs::create_dir_all(&ledger).unwrap();
        fs::write(ledger.join("active.jsonl"), bytes).unwrap();
        ledger.join("active.jsonl")
    };
    let (held, more) = (aside("held", &original), aside("more", &with_more));
    let old_database = replaced.join("store-old.db");
    for suffix in ["", "-wal"] {
        let from = PathBuf::from(format!("{}{suffix}", layout(&dir).database().display()));
        if from.exists() {
            fs::copy(from, format!("{}{suffix}", old_database.display())).unwrap();
        }
    }
    let gone = delete(SystemTime::now() + OLD_FILES_KEPT);
    assert!(!held.exists() && !old_database.exists());
    assert_eq!(fs::read(&more).unwrap(), with_more);
    assert!(matches!(gone, OldFiles::Deleted { .. }), "{gone:?}");
    assert!(!active.exists());
    assert!(!layout(&dir)
        .root
        .join(older::ledger_dir_name(LEDGER))
        .exists());
    assert_eq!(delete(SystemTime::now() + 31 * day), OldFiles::Nothing);
    let mut expected = BOTH.to_vec();
    assert_eq!(new_keys(&dir), names(&expected));
    // The way back needs nothing that was deleted.
    revert_clone(&dir);
    assert_eq!(older::keys(&dir), names(&expected));
    older::append(&dir, "after");
    expected.push("after");
    assert_eq!(older::keys(&dir), names(&expected));
    assert_eq!(
        store_status(&dir, Some(&state)).unwrap().unwrap().form,
        StoreForm::Files
    );
}

#[test]
fn an_ordinary_run_of_retention_deletes_the_old_files_after_thirty_days_and_only_then_prunes() {
    let (_world, dir, _) = converted_world();
    deactivate(&dir);
    let active = layout(&dir)
        .root
        .join(older::ledger_dir_name(LEDGER))
        .join("active.jsonl");
    let mut store = open_for_writing(&dir, kept_setup(&dir), writer())
        .unwrap()
        .unwrap();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let day = 24 * 60 * 60;
    keep(&mut store, "old", now - 10 * day);

    store.retain_at(now + 29 * day).unwrap();
    assert!(active.exists());
    assert_eq!(
        kept_events(&mut store),
        1,
        "not inside the first thirty days"
    );

    store.retain_at(now + 31 * day).unwrap();
    assert!(!active.exists());
    assert_eq!(kept_events(&mut store), 0);
    assert_eq!(tags(&mut store), ["old"]);
}

#[cfg(unix)]
#[test]
fn the_way_back_ends_while_a_peer_keeps_sending_and_git_holds_what_came_only_over_the_link() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let peer = world.clone("b", "machine-b");
    append(&mut write_to(&dir), "own");
    convert_clone(&dir);
    deactivate(&dir);
    // Only over the link: the peer never syncs, so git has nothing of it.
    let mut there = write_to(&peer);
    append(&mut there, "only-on-the-link");
    let event = events(&mut there).pop().unwrap();
    drop(there);
    write_to(&dir).receive(&[event]).unwrap();

    let before_the_marker = revert_while_sent_to(&dir, &peer);
    deactivate(&dir);
    assert_eq!(form(&dir), 1);

    let mut reader = write_to(&world.clone("c", "machine-c"));
    reader.pull().unwrap();
    let found = keys(&mut reader);
    for key in ["own", "only-on-the-link"]
        .map(str::to_owned)
        .into_iter()
        .chain((0..before_the_marker).map(|n| format!("sent-{n}")))
    {
        assert!(
            found.contains(&key),
            "{key} is not on the origin: {found:?}"
        );
    }
}

/// The new store would hold such an event back for ever, and nothing could be written after it.
#[test]
fn an_event_written_after_one_that_is_nowhere_stops_the_conversion_and_names_what_was_skipped() {
    let (_world, dir, _) = old_world();
    let lost = format!("{}:{LEDGER}", "c".repeat(32));
    older::append_seen(&dir, LEDGER, "after-lost", [(lost.clone(), 3)].into()).unwrap();
    // A mirror that cannot be read: it names no commit of an event ref.
    let tree = git(&dir, &["mktree"]);
    let mirror = "refs/fgos/remotes/origin/events/machine-z";
    git(&dir, &["update-ref", mirror, &tree]);
    let before = files(&dir);
    let refused = answer(&run(&dir, "convert", None));
    assert!(refused.contains("StoreGap"), "{refused}");
    assert!(refused.contains(&lost), "{refused}");
    assert!(refused.contains(mirror), "{refused}");
    assert_eq!(files(&dir), before);
}

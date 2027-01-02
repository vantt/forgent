//! A process reads only what is new and answers as one that reads everything: long histories, two clones writing in
//! turn, and a checkpoint that is missing, damaged, stale or of another history.
mod support;

use fgos_store_core::{
    conformance::{event, writer},
    envelope::Envelope,
    error::ErrorCode,
    ledger::stream_key,
    order::Positions,
    ports::durable::{Batch, DurablePlace},
};
use fgos_store_git::{local_high, Closing, GitPlace};
use std::{collections::BTreeMap, fs, path::PathBuf};
use support::{git, Clone, World};

const REF: &str = "refs/fgos/events/machine-aa";
const LEDGER: &str = "project:alpha";

fn batch(writer: String, events: Vec<Envelope>) -> Batch {
    Batch { writer, events }
}

fn put(place: &mut GitPlace, id: char, seq: u64, note: &str) {
    let taken = place
        .take(&[batch(
            writer(id, LEDGER),
            vec![event(id, LEDGER, seq, &[], note)],
        )])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
}

/// Every file a checkpoint of `clone` is kept in.
fn checkpoints(clone: &Clone) -> Vec<PathBuf> {
    fs::read_dir(clone.root.join(".git/fgos/events"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "checkpoint"))
        .collect()
}

fn saved(clone: &Clone) -> BTreeMap<PathBuf, Vec<u8>> {
    checkpoints(clone)
        .into_iter()
        .map(|path| (path.clone(), fs::read(path).unwrap()))
        .collect()
}

fn forget(clone: &Clone) {
    for path in checkpoints(clone) {
        fs::remove_file(path).unwrap();
    }
}

/// What a place answers: the numbers held and every event behind them.
fn answer(place: &GitPlace) -> (Positions, Vec<Envelope>) {
    let held = place.held().unwrap();
    let events = held
        .keys()
        .flat_map(|writer| place.give(writer, 1, usize::MAX).unwrap())
        .collect();
    (held, events)
}

/// A new process's answer after a look, the same with its checkpoint as without any.
fn same_as_a_full_read(reader: &Clone) -> (Positions, Vec<(String, ErrorCode)>) {
    // Both looks start from the same refs: a look fetches, which the second would else start ahead.
    git(&reader.root, &["fetch", "-q", "origin"]);
    let look = || {
        let mut place = reader.place();
        let taken = place.refresh().unwrap();
        let refused: Vec<(String, ErrorCode)> = taken
            .refused
            .into_iter()
            .map(|r| (r.writer, r.code))
            .collect();
        (answer(&place), refused)
    };
    let kept = look();
    forget(reader);
    let full = look();
    assert_eq!(kept, full);
    (kept.0 .0, kept.1)
}

#[test]
fn a_new_process_over_two_clones_writing_in_turn_answers_as_a_full_read() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let reader = world.clone("r", "machine-cc", 'c');
    // Carried events too: every third round the other clone writes this one's next event on its ref.
    let mut own = 0;
    for round in 1..=24 {
        own += 1;
        if round % 3 == 0 {
            put(&mut two.place(), 'a', own, "carried");
        } else {
            put(&mut one.place(), 'a', own, "own");
        }
        put(&mut two.place(), 'b', round, "other");
        if round % 8 == 0 {
            // The checkpoint of the last round is what this look starts from.
            let mut place = reader.place();
            place.refresh().unwrap();
            assert_eq!(
                place.held().unwrap(),
                Positions::from([(writer('a', LEDGER), own), (writer('b', LEDGER), round)])
            );
            assert_eq!(answer(&reader.place()), answer(&place));
        }
    }
    let (held, refused) = same_as_a_full_read(&reader);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(held[&writer('a', LEDGER)], 24);
    assert_eq!(held[&writer('b', LEDGER)], 24);
}

#[test]
fn a_new_process_starts_no_more_git_for_a_longer_history() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let reader = world.clone("r", "machine-cc", 'c');
    let log = world.root.join("git.log");
    let wrapper = world.root.join("git-logged");
    fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\nexec git \"$@\"\n",
            log.display()
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    }
    // What one new process asks of git to learn one new commit, the fetch being already made.
    let one_more = |seq: u64| {
        put(&mut owner.place(), 'a', seq, "x");
        git(&reader.root, &["fetch", "-q", "origin"]);
        let _ = fs::remove_file(&log);
        let (driver, repo) = reader.open_repo();
        let driver = driver.with_git_program(&wrapper).unwrap();
        let place = GitPlace::open(
            driver,
            repo,
            &reader.machine,
            &reader.id,
            "origin",
            support::seconds,
        )
        .unwrap();
        assert_eq!(place.held().unwrap()[&writer('a', LEDGER)], seq);
        // Those on this repository: the driver's first probe of the program is not a cost of the history.
        fs::read_to_string(&log)
            .unwrap()
            .lines()
            .filter(|line| line.contains("--git-dir="))
            .count()
    };
    let keep = || {
        reader.place().refresh().unwrap();
    };
    for seq in 1..=4 {
        put(&mut owner.place(), 'a', seq, "x");
    }
    keep();
    let short = one_more(5);
    for seq in 6..=60 {
        put(&mut owner.place(), 'a', seq, "x");
    }
    keep();
    let long = one_more(61);
    assert_eq!(short, long);
}

#[test]
fn a_damaged_cut_or_stale_checkpoint_changes_no_answer() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let reader = world.clone("r", "machine-cc", 'c');
    for seq in 1..=3 {
        put(&mut owner.place(), 'a', seq, "x");
    }
    reader.place().refresh().unwrap();
    let stale = saved(&reader);
    for seq in 4..=6 {
        put(&mut owner.place(), 'a', seq, "x");
    }
    reader.place().refresh().unwrap();
    let whole = saved(&reader);
    assert_eq!(whole.len(), 1);
    let (path, bytes) = whole.iter().next().unwrap();
    // A file that says less than it did but still reads: its digest no longer fits.
    let lie = String::from_utf8(bytes.clone())
        .unwrap()
        .replacen("machine-aa", "machine-zz", 1)
        .into_bytes();
    for damaged in [
        b"no checkpoint at all".to_vec(),
        bytes[..bytes.len() / 2].to_vec(),
        lie,
        stale[path].clone(),
    ] {
        fs::write(path, damaged).unwrap();
        let (held, refused) = same_as_a_full_read(&reader);
        assert!(refused.is_empty(), "{refused:?}");
        assert_eq!(held[&writer('a', LEDGER)], 6);
    }
}

#[test]
fn a_ref_rewound_or_rewritten_between_processes_is_read_as_it_is_now() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let reader = world.clone("r", "machine-cc", 'c');
    for seq in 1..=4 {
        put(&mut owner.place(), 'a', seq, "x");
    }
    reader.place().refresh().unwrap();
    let back = git(&world.remote, &["rev-parse", &format!("{REF}~2")]);
    git(&world.remote, &["update-ref", REF, &back]);
    let (held, _) = same_as_a_full_read(&reader);
    assert_eq!(held[&writer('a', LEDGER)], 2);

    // Another line over the same numbers: the old one is nowhere in the answer.
    reader.place().refresh().unwrap();
    git(&owner.root, &["update-ref", "-d", REF]);
    git(&owner.root, &["fetch", "-q", "origin"]);
    put(&mut owner.place(), 'a', 3, "rewritten");
    let (held, refused) = same_as_a_full_read(&reader);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(held[&writer('a', LEDGER)], 3);
    let third = reader.place().give(&writer('a', LEDGER), 3, 1).unwrap();
    assert_eq!(third, [event('a', LEDGER, 3, &[], "rewritten")]);
}

/// Commits `events` on the own ref of `clone` and pushes it, past every check a publish makes.
fn force_out(clone: &Clone, events: &[Envelope]) {
    let (driver, repo) = clone.open_repo();
    let writers: Vec<String> = events.iter().map(stream_key).collect();
    Closing {
        driver: &driver,
        repo: &repo,
        machine: &clone.machine,
        clone_id: &clone.id,
        remote: "origin",
        date: support::seconds,
    }
    .close(
        &writers,
        &|writer, from| {
            Ok(events
                .iter()
                .filter(|e| stream_key(e) == writer && e.seq >= from)
                .cloned()
                .collect())
        },
        false,
    )
    .unwrap();
    let reference = format!("refs/fgos/events/{}", clone.machine);
    git(&clone.root, &["push", "-q", "origin", &reference]);
}

#[test]
fn new_commits_are_still_refused_over_what_the_checkpoint_holds() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let reader = world.clone("r", "machine-cc", 'c');
    put(&mut one.place(), 'a', 1, "x");
    put(&mut one.place(), 'a', 2, "x");
    reader.place().refresh().unwrap();
    // Another machine holds another event at a number the checkpoint holds.
    force_out(
        &two,
        &[
            event('a', LEDGER, 1, &[], "x"),
            event('a', LEDGER, 2, &[], "other"),
        ],
    );
    let (held, refused) = same_as_a_full_read(&reader);
    assert_eq!(held[&writer('a', LEDGER)], 2);
    assert_eq!(
        refused,
        [("machine-bb".into(), ErrorCode::StoreSeqConflict)]
    );

    // A commit of another machine on top of a ref the checkpoint holds.
    reader.place().refresh().unwrap();
    let tip = git(&world.remote, &["rev-parse", "refs/fgos/events/machine-bb"]);
    git(&world.remote, &["update-ref", REF, &tip]);
    let (_, refused) = same_as_a_full_read(&reader);
    assert!(
        refused
            .iter()
            .any(|(_, code)| *code == ErrorCode::StoreRefTampered),
        "{refused:?}"
    );
}

/// The ref listed first disagrees with one the checkpoint holds: the later one is refused, as when all is read.
#[test]
fn a_conflict_with_what_the_checkpoint_holds_refuses_the_ref_a_full_read_refuses() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let reader = world.clone("r", "machine-cc", 'c');
    put(&mut two.place(), 'a', 1, "x");
    put(&mut two.place(), 'a', 2, "x");
    reader.place().refresh().unwrap();
    force_out(
        &one,
        &[
            event('a', LEDGER, 1, &[], "x"),
            event('a', LEDGER, 2, &[], "other"),
        ],
    );
    let (held, refused) = same_as_a_full_read(&reader);
    assert_eq!(held[&writer('a', LEDGER)], 2);
    assert_eq!(
        refused,
        [("machine-bb".into(), ErrorCode::StoreSeqConflict)]
    );
}

#[test]
fn a_merge_above_the_checkpoint_is_read_down_to_what_was_verified() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let carrier = world.clone("b", "machine-bb", 'b');
    let reader = world.clone("r", "machine-cc", 'c');
    for seq in 1..=30 {
        put(&mut owner.place(), 'a', seq, "x");
    }
    let release = world.refuse_updates(REF);
    let own = |seq| event('a', LEDGER, seq, &[], "x");
    let refused = owner
        .place()
        .take(&[batch(writer('a', LEDGER), vec![own(31)])])
        .unwrap();
    assert_eq!(refused.refused.len(), 1);
    release();
    // Carried as one run, so the commits are not the ones that never left.
    let carried = carrier
        .place()
        .take(&[batch(writer('a', LEDGER), vec![own(31), own(32)])])
        .unwrap();
    assert!(carried.refused.is_empty(), "{:?}", carried.refused);
    reader.place().refresh().unwrap();
    let taken = owner
        .place()
        .take(&[batch(writer('a', LEDGER), vec![own(31), own(32), own(33)])])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    let merges = git(&world.remote, &["rev-list", "--merges", "--count", REF]);
    assert_eq!(merges, "1");
    let (held, refused) = same_as_a_full_read(&reader);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(held[&writer('a', LEDGER)], 33);
}

#[test]
fn closing_over_a_long_own_ref_finds_every_writer_with_or_without_what_it_kept() {
    let world = World::new();
    let clone = world.clone("a", "machine-aa", 'a');
    let (driver, repo) = clone.open_repo();
    let writers: Vec<String> = ['a', 'b', 'd'].map(|id| writer(id, LEDGER)).to_vec();
    let close = |id: char, seq: u64| {
        let events = [event(id, LEDGER, seq, &[], "x")];
        let made = Closing {
            driver: &driver,
            repo: &repo,
            machine: &clone.machine,
            clone_id: &clone.id,
            remote: "origin",
            date: support::seconds,
        }
        .close(
            &[writer(id, LEDGER)],
            &|_, from| Ok(events.iter().filter(|e| e.seq >= from).cloned().collect()),
            false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(made.high[&writer(id, LEDGER)], seq);
    };
    // A writer that falls quiet early, then two writing in turn.
    close('d', 1);
    for seq in 1..=40 {
        close('a', seq);
        close('b', seq);
    }
    let high = || local_high(&driver, &repo, "machine-aa", "origin", &writers).unwrap();
    let kept = high();
    assert_eq!(
        kept,
        Positions::from([
            (writers[0].clone(), 40),
            (writers[1].clone(), 40),
            (writers[2].clone(), 1),
        ])
    );
    forget(&clone);
    assert_eq!(high(), kept);
    // Kept from an earlier tip, only what is above it is read.
    close('a', 41);
    close('d', 2);
    assert_eq!(high()[&writers[0]], 41);
    assert_eq!(high()[&writers[2]], 2);
}

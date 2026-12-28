mod support;

use fgos_store_core::{
    conformance::{self, event, writer},
    error::ErrorCode,
    ports::durable::{Batch, DurablePlace},
};
use fgos_store_git::{Closing, EventRefs};
use support::{git, World};

fn batch(writer: String, events: Vec<fgos_store_core::envelope::Envelope>) -> Batch {
    Batch { writer, events }
}

#[test]
fn the_git_place_passes_the_durable_place_suite() {
    let world = World::new();
    let mut next = 0;
    let mut open = || {
        let (name, machine, id) = [("here", "machine-aa", 'a'), ("there", "machine-ee", 'e')][next];
        next += 1;
        Box::new(world.clone(name, machine, id).place()) as Box<dyn DurablePlace>
    };
    let away = world.root.join("away.git");
    conformance::durable_place(&mut open, &|down| {
        let (from, to) = if down {
            (&world.remote, &away)
        } else {
            (&away, &world.remote)
        };
        std::fs::rename(from, to).unwrap();
    });
}

#[test]
fn one_take_of_two_ledgers_is_one_commit_each_and_one_push() {
    let world = World::new();
    let clone = world.clone("a", "machine-aa", 'a');
    let mut place = clone.place();
    let one = writer('a', "project:alpha");
    let two = writer('a', "project:beta");
    let taken = place
        .take(&[
            batch(one.clone(), vec![event('a', "project:alpha", 1, &[], "1")]),
            batch(two, vec![event('a', "project:beta", 1, &[(&one, 1)], "2")]),
        ])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    assert_eq!(world.pushes("refs/fgos/events/machine-aa"), 1);
    assert_eq!(world.far_refs(), ["refs/fgos/events/machine-aa"]);
    let log = git(
        &world.remote,
        &["log", "--format=%s", "refs/fgos/events/machine-aa"],
    );
    assert_eq!(log.lines().count(), 2, "{log}");
}

#[test]
fn a_clone_without_its_local_storage_reads_every_ledger_of_three_clones() {
    let world = World::new();
    let clones = [
        world.clone("a", "machine-aa", 'a'),
        world.clone("b", "machine-bb", 'b'),
        world.clone("c", "machine-cc", 'c'),
    ];
    for (clone, id) in clones.iter().zip(['a', 'b', 'c']) {
        let events = |ledger: &str| {
            (1..=3)
                .map(|n| event(id, ledger, n, &[], "x"))
                .collect::<Vec<_>>()
        };
        let taken = clone
            .place()
            .take(&[
                batch(writer(id, "project:alpha"), events("project:alpha")),
                batch(writer(id, "project:beta"), events("project:beta")),
            ])
            .unwrap();
        assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    }
    let joined = world.clone("d", "machine-dd", 'd');
    let mut place = joined.place();
    assert!(place.held().unwrap().is_empty());
    let learnt = place.refresh().unwrap();
    assert!(learnt.refused.is_empty(), "{:?}", learnt.refused);
    assert_eq!(learnt.held.len(), 6);
    assert!(learnt.held.values().all(|n| *n == 3));
    assert_eq!(
        place
            .give(&writer('b', "project:beta"), 1, 10)
            .unwrap()
            .len(),
        3
    );
    // What a fetch left is known again without asking anybody.
    assert_eq!(joined.place().held().unwrap(), learnt.held);
}

#[test]
fn a_carried_event_returns_to_its_owner_once() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let carrier = world.clone("b", "machine-bb", 'b');
    let a = writer('a', "project:alpha");
    let own = |n| event('a', "project:alpha", n, &[], "a");
    let mut place = owner.place();
    place
        .take(&[batch(a.clone(), vec![own(1), own(2)])])
        .unwrap();

    // The owner writes on and leaves; another clone holds its next event and carries it.
    let carried = carrier
        .place()
        .take(&[batch(a.clone(), vec![own(3)])])
        .unwrap();
    assert!(carried.refused.is_empty(), "{:?}", carried.refused);
    assert_eq!(world.far_refs(), ["refs/fgos/events/machine-aa"]);

    // Back again, the owner sends what it had, the carried event among it, then goes on.
    let other = place
        .take(&[batch(
            a.clone(),
            vec![event('a', "project:alpha", 3, &[], "other")],
        )])
        .unwrap();
    assert_eq!(other.refused[0].code, ErrorCode::StoreSeqConflict);
    let taken = place
        .take(&[batch(a.clone(), vec![own(3), own(4)])])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    assert_eq!(
        place.give(&a, 1, 10).unwrap(),
        [own(1), own(2), own(3), own(4)]
    );
    let log = git(
        &world.remote,
        &["log", "--format=%s", "refs/fgos/events/machine-aa"],
    );
    assert_eq!(log.matches(" 3..3").count(), 1, "{log}");
}

#[test]
fn commits_that_never_left_join_what_was_carried_meanwhile() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let carrier = world.clone("b", "machine-bb", 'b');
    let a = writer('a', "project:alpha");
    let own = |n| event('a', "project:alpha", n, &[], "a");
    let mut place = owner.place();
    place.take(&[batch(a.clone(), vec![own(1)])]).unwrap();

    let release = world.refuse_updates("refs/fgos/events/machine-aa");
    let refused = place.take(&[batch(a.clone(), vec![own(2)])]).unwrap();
    assert_eq!(refused.refused.len(), 1);
    assert_eq!(refused.held.get(&a), Some(&1));
    release();

    let carried = carrier
        .place()
        .take(&[batch(a.clone(), vec![own(2), own(3)])])
        .unwrap();
    assert!(carried.refused.is_empty(), "{:?}", carried.refused);

    let taken = place
        .take(&[batch(a.clone(), vec![own(2), own(3), own(4)])])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    let mut fresh = world.clone("c", "machine-cc", 'c').place();
    let learnt = fresh.refresh().unwrap();
    assert!(learnt.refused.is_empty(), "{:?}", learnt.refused);
    assert_eq!(learnt.held.get(&a), Some(&4));
    let merges = git(
        &world.remote,
        &[
            "log",
            "--merges",
            "--format=%s",
            "refs/fgos/events/machine-aa",
        ],
    );
    assert_eq!(merges, "fgos-events merge");
}

#[test]
fn a_ref_that_moved_back_is_named_and_holds_only_what_it_has() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let a = writer('a', "project:alpha");
    let own = |n| event('a', "project:alpha", n, &[], "a");
    let mut place = owner.place();
    place.take(&[batch(a.clone(), vec![own(1)])]).unwrap();
    place.take(&[batch(a.clone(), vec![own(2)])]).unwrap();
    let mut reader = world.clone("b", "machine-bb", 'b').place();
    reader.refresh().unwrap();

    let reference = "refs/fgos/events/machine-aa";
    let first = git(&world.remote, &["rev-parse", &format!("{reference}~1")]);
    git(&world.remote, &["update-ref", reference, &first]);
    let learnt = reader.refresh().unwrap();
    assert_eq!(learnt.refused[0].code, ErrorCode::StoreMirrorRewound);
    assert_eq!(learnt.held.get(&a), Some(&1));
}

#[test]
fn a_copy_that_cannot_be_verified_is_skipped_by_name_unless_it_is_this_machines() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let one = writer('a', "project");
    owner
        .place()
        .take(&[batch(one, vec![event('a', "project", 1, &[], "1")])])
        .unwrap();
    let reader = world.clone("reader", "machine-cc", 'c');
    reader.place().refresh().unwrap();
    // The commit's own header names machine-aa, so under another machine's name it proves nothing.
    let tip = git(
        &reader.root,
        &["rev-parse", "refs/fgos/remotes/origin/events/machine-aa"],
    );
    let wrong = "refs/fgos/remotes/origin/events/machine-zz";
    git(&reader.root, &["update-ref", wrong, &tip]);
    let (driver, repo) = reader.open_repo();

    let advance = EventRefs::default()
        .advance(&driver, &repo, "machine-cc")
        .unwrap();
    assert_eq!(advance.added.len(), 1);
    let skipped: Vec<_> = advance.skipped.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(skipped, [wrong]);

    let own = EventRefs::default().advance(&driver, &repo, "machine-zz");
    assert_eq!(own.err().unwrap().code, ErrorCode::StoreRefTampered);
}

/// A ref is read whole or not at all: an event kept from a ref that is then refused would never be answered again.
#[test]
fn a_mirror_refused_midway_leaves_nothing_behind_that_is_never_reported() {
    let world = World::new();
    let one = world.clone("a", "machine-aa", 'a');
    let two = world.clone("b", "machine-bb", 'b');
    let w = writer('b', "project:alpha");
    let first = event('b', "project:alpha", 1, &[], "first");
    let sent = one.place().take(&[batch(w.clone(), vec![first.clone()])]);
    assert!(sent.unwrap().refused.is_empty());
    // The other machine holds another event at that number, behind one of a writer that sorts before it.
    let early = event('a', "project:alpha", 1, &[], "early");
    let conflicting = event('b', "project:alpha", 1, &[], "second");
    let (driver, repo) = two.open_repo();
    let held = [early, conflicting];
    let writers: Vec<String> = held
        .iter()
        .map(fgos_store_core::ledger::stream_key)
        .collect();
    Closing {
        driver: &driver,
        repo: &repo,
        machine: &two.machine,
        clone_id: &two.id,
        remote: "origin",
        date: support::seconds,
    }
    .close(
        &writers,
        &|writer, _| {
            Ok(held
                .iter()
                .filter(|e| writer.starts_with(&e.origin))
                .cloned()
                .collect())
        },
        false,
    )
    .unwrap();
    git(
        &two.root,
        &["push", "-q", "origin", "refs/fgos/events/machine-bb"],
    );
    git(
        &one.root,
        &[
            "fetch",
            "-q",
            "origin",
            "+refs/fgos/events/*:refs/fgos/remotes/origin/events/*",
        ],
    );
    let (driver, repo) = one.open_repo();
    let mut refs = EventRefs::default();
    let advance = refs.advance(&driver, &repo, &one.machine).unwrap();
    let reported: Vec<_> = advance.added.iter().map(|e| e.h.clone()).collect();
    let held: Vec<_> = refs.events().map(|e| e.h.clone()).collect();
    assert_eq!(advance.skipped.len(), 1, "{:?}", advance.skipped);
    assert_eq!(reported, held);
}

/// An older release published under the writer name `event-store-sync`, and git's recovery journal keeps the chain it
/// finished. A later sync binds the same ref under this clone's id and must not be refused for it.
#[test]
fn a_finished_publication_of_an_older_release_stops_no_later_one() {
    use fgos_git::{HolderAuthority, Publication, PublicationPort, RefName, RemoteGrant};
    use fgos_holder_lock::{acquire, Acquire, Mode, Wait};
    use fgos_store_git::{publication_lock, refspec, FAMILIES};

    let world = World::new();
    let clone = world.clone("a", "machine-aa", 'a');
    let a = writer('a', "project:alpha");
    let own = |n| event('a', "project:alpha", n, &[], "a");
    let mut place = clone.place();
    place.take(&[batch(a.clone(), vec![own(1)])]).unwrap();

    let (driver, repo) = clone.open_repo();
    let name = RefName::parse("refs/fgos/events/machine-aa").unwrap();
    let lock = publication_lock(repo.common_dir());
    let Acquire::Acquired(mut handle) = acquire(&lock, Mode::Ex, Wait::Try, 0) else {
        panic!("the lock is free")
    };
    let authority = HolderAuthority::new(
        &repo,
        &mut handle,
        &lock.path,
        FAMILIES,
        name.clone(),
        "event-store-sync",
    )
    .unwrap();
    let port = PublicationPort::new(&driver, authority).with_remote(RemoteGrant {
        name: "origin".into(),
        pinned_url: refspec::pinned_url(&driver, &repo, "origin").unwrap(),
    });
    port.push_refs(&repo, "origin", &[(name.clone(), name)])
        .unwrap();
    drop(port);
    drop(handle);

    let taken = place.take(&[batch(a.clone(), vec![own(2)])]).unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    assert_eq!(world.pushes("refs/fgos/events/machine-aa"), 2);
}

/// Two atomic pushes of one ref at once: the loser is refused because the remote could not take the ref, not as a
/// non-fast-forward. It reads as a lost race, which is tried again a bounded number of times.
#[test]
fn a_push_refused_while_another_writer_holds_the_far_ref_reads_as_a_lost_race() {
    let world = World::new();
    let clone = world.clone("a", "machine-aa", 'a');
    let a = writer('a', "project:alpha");
    let own = |n| event('a', "project:alpha", n, &[], "a");
    let mut place = clone.place();
    place.take(&[batch(a.clone(), vec![own(1)])]).unwrap();

    let lock = world.remote.join("refs/fgos/events/machine-aa.lock");
    std::fs::write(&lock, "").unwrap();
    let taken = place.take(&[batch(a.clone(), vec![own(2)])]).unwrap();
    assert_eq!(
        taken.refused[0].code,
        ErrorCode::StorePushRejectedNonFastForward,
        "{:?}",
        taken.refused
    );
    std::fs::remove_file(&lock).unwrap();
    let taken = place.take(&[batch(a, vec![own(2)])]).unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
}

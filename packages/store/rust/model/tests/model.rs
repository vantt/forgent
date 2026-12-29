//! The bounded searches. Each visits every order of the actions its bounds allow and checks every promise in every
//! state. `cargo test --release -p fgos-store-model` runs the bounds below in about a minute; a debug build, which is
//! many times slower, stops each search after a part of it. `-- --ignored` runs the larger bounds.
use fgos_store_model::{
    check::{search, Bounds, Exchange},
    fault::Fault,
    world::{World, Write, A, B, C},
};

const THREADS: usize = 4;
const WORK: &[Write] = &[Write::Raise(1), Write::Finish(1)];
const OTHER: &[Write] = &[Write::Raise(2)];
const KEEPER: &[Write] = &[Write::Start, Write::GiveBack, Write::Set(1)];
const SETS: &[Write] = &[Write::Set(2), Write::Start];

const NONE: Bounds = Bounds {
    name: "",
    alphabet: [WORK, OTHER, &[]],
    writes: 2,
    announces: 2,
    in_flight: 2,
    repeats: 0,
    losses: 0,
    cuts: 0,
    stops: 0,
    restores: 0,
    floors: 0,
};

fn run(bounds: Bounds, links: &[(usize, usize)]) {
    let name = bounds.name;
    let restores = bounds.restores > 0;
    let limit = if cfg!(debug_assertions) {
        30_000
    } else {
        4_000_000
    };
    let model = Exchange::new(bounds, World::linked(None, links));
    let started = std::time::Instant::now();
    let found = search(model, THREADS, limit);
    println!(
        "{name}: {} unique states, depth {}, complete {}, closing reached {}, {:?}",
        found.unique_states,
        found.depth,
        found.complete,
        found.closed,
        started.elapsed()
    );
    assert!(found.broken.is_none(), "{name}: {:#?}", found.broken);
    assert!(
        cfg!(debug_assertions) || found.complete,
        "{name}: the bounds were not exhausted"
    );
    assert!(
        cfg!(debug_assertions) || found.closed == restores,
        "{name}: a search with a restored disk must reach a closing"
    );
}

const ALL: &[(usize, usize)] = &[(A, B), (B, C), (A, C)];
const LINE: &[(usize, usize)] = &[(A, B), (B, C)];

#[test]
fn lost_repeated_and_reordered_messages_and_a_cut_link() {
    let bounds = Bounds {
        name: "network",
        alphabet: [WORK, OTHER, &[Write::Raise(3)]],
        announces: 2,
        repeats: 1,
        losses: 1,
        cuts: 1,
        ..NONE
    };
    run(bounds, ALL);
}

#[test]
fn a_disk_restored_from_an_older_copy() {
    let bounds = Bounds {
        name: "restore",
        writes: 3,
        announces: 3,
        restores: 1,
        ..NONE
    };
    run(bounds, ALL);
}

#[test]
fn floors_at_different_points() {
    let bounds = Bounds {
        name: "floors",
        writes: 3,
        floors: 2,
        ..NONE
    };
    run(bounds, ALL);
}

#[test]
fn a_restored_disk_and_a_floor() {
    let bounds = Bounds {
        name: "restore and floor",
        writes: 3,
        restores: 1,
        floors: 1,
        ..NONE
    };
    run(bounds, ALL);
}

#[test]
fn a_disk_restored_twice_behind_a_relay() {
    let bounds = Bounds {
        name: "twice, A and C not linked",
        alphabet: [WORK, &[], &[]],
        writes: 3,
        announces: 3,
        restores: 2,
        losses: 1,
        ..NONE
    };
    run(bounds, LINE);
}

#[test]
fn a_keeper_and_a_latest_value_with_a_stopped_clone() {
    let bounds = Bounds {
        name: "keeper",
        alphabet: [KEEPER, SETS, &[]],
        announces: 1,
        stops: 1,
        floors: 1,
        ..NONE
    };
    run(bounds, ALL);
}

#[test]
fn the_search_finds_a_broken_rule_by_itself() {
    for fault in [Fault::FloorDropsStates, Fault::NoWaivers] {
        let bounds = Bounds {
            name: "broken",
            alphabet: [WORK, &[], &[]],
            writes: 3,
            restores: 1,
            floors: 1,
            ..NONE
        };
        let model = Exchange::new(bounds, World::new(Some(fault)));
        let found = search(model, THREADS, 4_000_000);
        let broken = found.broken.map(|(actions, why)| (actions.len(), why));
        println!(
            "{fault:?}: {} unique states, {broken:?}",
            found.unique_states
        );
        assert!(broken.is_some(), "{fault:?} went unnoticed");
    }
}

/// The larger bounds, run once for the report.
#[test]
#[ignore = "minutes and much more memory than the everyday bounds"]
fn larger() {
    for bounds in [
        Bounds {
            name: "larger network",
            alphabet: [WORK, OTHER, &[Write::Raise(3)]],
            writes: 3,
            announces: 3,
            in_flight: 2,
            repeats: 1,
            losses: 1,
            cuts: 1,
            ..NONE
        },
        Bounds {
            name: "larger restore and floors",
            alphabet: [WORK, OTHER, &[Write::Raise(3)]],
            writes: 3,
            announces: 4,
            restores: 1,
            floors: 2,
            ..NONE
        },
    ] {
        let model = Exchange::new(bounds.clone(), World::new(None));
        let started = std::time::Instant::now();
        let found = search(model, THREADS, 30_000_000);
        println!(
            "{}: {} unique states, depth {}, complete {}, {:?}",
            bounds.name,
            found.unique_states,
            found.depth,
            found.complete,
            started.elapsed()
        );
        assert!(found.broken.is_none(), "{:#?}", found.broken);
    }
}

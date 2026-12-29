//! One named script per hole the review of the design found. Each holds with the rules of the core and goes red with
//! the one rule that closes the hole broken.
use fgos_store_core::{ports::peers::Message, sync::reading::Folded};
use fgos_store_model::{
    component::FOLD,
    fault::Fault,
    world::{World, Write, A, B, C},
};

/// What a script found wrong: a broken promise, or an outcome that is not the expected one.
type Verdict = Result<(), String>;

fn both(world: &mut World, a: usize, b: usize) {
    world.exchange(a, b);
    world.exchange(b, a);
}

fn write(world: &mut World, node: usize, what: Write) -> String {
    let hash = world.write(node, what).expect("the clone can write");
    check(world).expect("no promise is broken on the way");
    hash
}

fn check(world: &World) -> Verdict {
    // With a rule broken the script goes on to its end; the verdict is taken there.
    if world.fault.is_some() {
        return Ok(());
    }
    world.violation().map_or(Ok(()), Err)
}

/// The end of a script: no promise broken, and what the linked clones come to passes `expect`.
fn end(world: &World, expect: impl Fn(&Folded) -> Verdict) -> Verdict {
    if let Some(broken) = world.violation() {
        return Err(broken);
    }
    let settled = world.settled().ok_or("linked clones keep changing")?;
    for node in [A, B, C] {
        expect(&settled.state(node)).map_err(|e| format!("clone {node}: {e}"))?;
    }
    Ok(())
}

fn keys(state: &Folded, prefix: &str) -> Vec<String> {
    state
        .0
        .get(FOLD)
        .into_iter()
        .flatten()
        .filter(|(k, _)| k.starts_with(prefix))
        .map(|(k, _)| k.clone())
        .collect()
}

fn entries(state: &Folded, expected: &[u8]) -> Verdict {
    let held = keys(state, "entry/");
    let expected: Vec<String> = expected.iter().map(|e| format!("entry/{e}")).collect();
    (held == expected)
        .then_some(())
        .ok_or(format!("entries {held:?}, expected {expected:?}"))
}

/// Starts not given back.
fn rounds(state: &Folded) -> i64 {
    if let Some(count) = state.0.get(FOLD).and_then(|rows| rows.get("rounds")) {
        return count.value.as_i64().unwrap_or(0);
    }
    let back = keys(state, "back/");
    keys(state, "start/")
        .iter()
        .filter(|k| !back.contains(&k.replacen("start", "back", 1)))
        .count() as i64
}

fn expect_rounds(state: &Folded, expected: i64) -> Verdict {
    let held = rounds(state);
    (held == expected)
        .then_some(())
        .ok_or(format!("{held} rounds, expected {expected}"))
}

fn latest(state: &Folded, expected: u8) -> Verdict {
    let held = World::latest(state);
    (held == Some(expected.into()))
        .then_some(())
        .ok_or(format!("latest is {held:?}, expected {expected}"))
}

/// B built on a part that A's closing withdraws and nobody has any other version of.
fn n1(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Raise(1));
    w.save(A);
    write(&mut w, A, Write::Raise(2));
    both(&mut w, A, C);
    w.restore(A);
    write(&mut w, A, Write::Raise(3));
    write(&mut w, A, Write::Raise(4));
    both(&mut w, A, B);
    write(&mut w, B, Write::Raise(5));
    end(&w, |s| entries(s, &[1, 2, 3, 4, 5]))
}

/// Two clones place their floors at different points.
fn n2(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Raise(1));
    both(&mut w, A, B);
    both(&mut w, A, C);
    write(&mut w, A, Write::Finish(1));
    both(&mut w, A, B);
    w.place_floor(B, false);
    write(&mut w, C, Write::Raise(2));
    w.place_floor(C, false);
    both(&mut w, B, C);
    end(&w, |s| {
        entries(s, &[1, 2])?;
        (s.0[FOLD]["entry/1"].value["done"] == true)
            .then_some(())
            .ok_or("entry 1 is open again".into())
    })
}

/// An event written before a floor arrives after it.
fn n3(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, C, Write::Raise(1));
    write(&mut w, A, Write::Raise(2));
    both(&mut w, A, B);
    w.place_floor(B, false);
    both(&mut w, B, C);
    end(&w, |s| entries(s, &[1, 2]))
}

/// A and C are not linked: B hands C what A wrote, and hands A's own back to A without that closing anything.
fn n4(fault: Option<Fault>) -> Verdict {
    let mut w = World::linked(fault, &[(A, B), (B, C)]);
    write(&mut w, A, Write::Raise(1));
    both(&mut w, A, B);
    both(&mut w, B, C);
    let relayed = Message::Events {
        events: w.nodes[B].disk.copy.events.values().cloned().collect(),
    };
    w.receive(B, A, &relayed);
    if fault.is_none() && !w.nodes[A].disk.ids.former.is_empty() {
        return Err("A closed its id over its own events".into());
    }
    end(&w, |s| entries(s, &[1]))
}

/// A pruned ledger is put on a durable place again.
fn n5(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, B, Write::Raise(1));
    w.place_floor(B, false);
    write(&mut w, B, Write::Raise(2));
    let opening = w.handover(B);
    end(&w, |_| entries(&opening, &[1, 2]))
}

/// A closing is written while a stopped clone holds more of the old line than anyone else knows.
fn f1(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Raise(1));
    w.save(A);
    write(&mut w, A, Write::Raise(2));
    both(&mut w, A, B);
    both(&mut w, A, C);
    write(&mut w, A, Write::Raise(3));
    both(&mut w, A, C);
    w.nodes[C].stopped = true;
    w.restore(A);
    both(&mut w, A, B);
    w.nodes[C].stopped = false;
    both(&mut w, B, C);
    both(&mut w, A, C);
    end(&w, |s| entries(s, &[1, 2, 3]))
}

/// The keeper remembers how many rounds it ran after pruning.
fn f2(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Start);
    write(&mut w, A, Write::Start);
    write(&mut w, A, Write::GiveBack);
    both(&mut w, A, B);
    w.place_floor(B, false);
    both(&mut w, B, C);
    end(&w, |s| expect_rounds(s, 1))
}

/// A machine whose clock runs far ahead does not win "latest" for good.
fn f3(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    w.nodes[A].skew = 10_000_000;
    write(&mut w, A, Write::Set(1));
    both(&mut w, A, B);
    write(&mut w, B, Write::Set(2));
    end(&w, |s| latest(s, 2))
}

/// A clone that was away returns with another event at a number that is under a floor.
fn g1(fault: Option<Fault>) -> Verdict {
    let mut w = World::linked(fault, &[(A, B), (B, C)]);
    write(&mut w, A, Write::Raise(1));
    w.save(A);
    write(&mut w, A, Write::Raise(2));
    // C alone got the first second event, and is away from here on.
    let events = w.nodes[A].disk.copy.events.values().cloned().collect();
    w.receive(A, C, &Message::Events { events });
    w.nodes[C].stopped = true;
    w.restore(A);
    write(&mut w, A, Write::Raise(3));
    both(&mut w, A, B);
    w.place_floor(B, false);
    w.nodes[C].stopped = false;
    both(&mut w, B, C);
    end(&w, |s| entries(s, &[1, 2, 3]))
}

/// A disk restored twice: the second copy of one number turns up after the id was already closed.
fn g2(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Start);
    w.save(A);
    write(&mut w, A, Write::Start);
    both(&mut w, A, B);
    w.restore(A);
    write(&mut w, A, Write::Start);
    w.exchange(A, C);
    w.restore(A);
    both(&mut w, A, B);
    both(&mut w, A, C);
    end(&w, |s| expect_rounds(s, 3))
}

/// The keeper's clone id changes: no round is lost or counted twice.
fn g3(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Start);
    w.save(A);
    write(&mut w, A, Write::Start);
    both(&mut w, A, C);
    w.restore(A);
    write(&mut w, A, Write::Start);
    both(&mut w, A, B);
    w.place_floor(B, false);
    both(&mut w, A, C);
    end(&w, |s| expect_rounds(s, 3))
}

/// A floor is placed between a start and its give-back.
fn g4(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Start);
    both(&mut w, A, B);
    write(&mut w, B, Write::Raise(9));
    w.place_floor(B, false);
    write(&mut w, A, Write::GiveBack);
    both(&mut w, A, C);
    w.place_floor(C, false);
    both(&mut w, B, C);
    end(&w, |s| expect_rounds(s, 0))
}

/// Two clones write one step.
fn g5(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    // A's clock is one write ahead, so its first write and B's next fall on one time.
    w.nodes[A].skew = 1000;
    write(&mut w, A, Write::Set(1));
    write(&mut w, B, Write::Set(2));
    both(&mut w, A, C);
    w.place_floor(C, false);
    w.place_floor(B, false);
    both(&mut w, B, C);
    end(&w, |s| latest(s, 2))
}

/// A clock that runs ahead must not make every later start look just made.
fn g6(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    w.nodes[A].skew = 10_000_000;
    write(&mut w, A, Write::Set(1));
    both(&mut w, A, B);
    write(&mut w, B, Write::Start);
    end(&w, |s| expect_rounds(s, 1))
}

/// Two copies of a line part and are then given one same later event.
fn parted_below_the_last(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Raise(1));
    w.save(A);
    write(&mut w, A, Write::Raise(2));
    both(&mut w, A, B);
    w.restore(A);
    write(&mut w, A, Write::Raise(3));
    write(&mut w, A, Write::Raise(4));
    // Only the last event reaches B.
    let last = w.nodes[A].disk.copy.events.values().max_by_key(|e| e.seq);
    let last = Message::Events {
        events: vec![last.expect("A holds events").clone()],
    };
    w.receive(A, B, &last);
    end(&w, |s| entries(s, &[1, 2, 3, 4]))
}

/// A clone holds its peer's third event, not the second; the peer's disk then goes back to the first.
fn above_a_gap(fault: Option<Fault>) -> Verdict {
    let mut w = World::new(fault);
    write(&mut w, A, Write::Raise(1));
    w.save(A);
    write(&mut w, A, Write::Raise(2));
    write(&mut w, A, Write::Raise(3));
    let third = w.nodes[A].disk.copy.events.values().max_by_key(|e| e.seq);
    let third = Message::Events {
        events: vec![third.expect("A holds events").clone()],
    };
    w.receive(A, B, &third);
    w.restore(A);
    // The second event is on no disk any more; the third is.
    end(&w, |s| entries(s, &[1, 3]))
}

/// A disk that goes back past the first write under its id forgets the id, so nobody ever closes it. What B holds
/// above the gap waits, says what it waits for, and is applied once the writer is declared lost.
#[test]
fn a_writer_nobody_remembers_is_waited_for_until_declared_lost() {
    let mut w = World::new(None);
    w.save(A);
    write(&mut w, A, Write::Raise(1));
    write(&mut w, A, Write::Raise(2));
    let second = w.nodes[A].disk.copy.events.values().max_by_key(|e| e.seq);
    let second = Message::Events {
        events: vec![second.expect("A holds events").clone()],
    };
    w.receive(A, B, &second);
    w.restore(A);
    let mut settled = w.settled().expect("the clones come to rest");
    entries(&settled.state(B), &[]).expect("nothing applies yet");
    let orphans = settled.orphans();
    assert_eq!(orphans.len(), 1);
    let (writer, from, highest) = orphans[0].clone();
    assert_eq!((from, highest), (1, 2));
    settled.declare_lost(C, &writer, from, highest);
    assert_eq!(end(&settled, |s| entries(s, &[2])), Ok(()));
}

macro_rules! scenario {
    ($name:ident, $script:ident, $fault:ident) => {
        #[test]
        fn $name() {
            assert_eq!($script(None), Ok(()), "with the rules of the core");
            let broken = $script(Some(Fault::$fault));
            println!(
                "{} with {:?}: {broken:?}",
                stringify!($script),
                Fault::$fault
            );
            assert!(broken.is_err(), "breaking the rule must go red");
        }
    };
}

scenario!(n1_work_built_on_a_withdrawn_part_is_let_go, n1, NoWaivers);
scenario!(n2_floors_at_different_points_merge, n2, TakeTheirFloor);
scenario!(n3_a_floor_is_no_point_in_the_order, n3, FloorIsBarrier);
scenario!(n4_a_third_clone_hands_events_on, n4, RefuseRelayed);
scenario!(
    n5_a_ledger_turned_durable_starts_from_all_of_its_state,
    n5,
    HandoverFromFloorOnly
);
scenario!(
    f1_a_closing_drops_only_the_hashes_it_names,
    f1,
    WithdrawByNumber
);
scenario!(f2_pruning_keeps_the_keeper_rounds, f2, FloorDropsStates);
scenario!(f3_a_fast_clock_does_not_win_for_good, f3, LatestByClock);
scenario!(
    g1_another_event_under_a_floor_is_not_dropped,
    g1,
    FloorWithoutHashes
);
scenario!(g2_a_closed_id_takes_a_further_closing, g2, OneClosing);
scenario!(
    g3_a_new_clone_id_neither_loses_nor_doubles_a_round,
    g3,
    CountStarts
);
scenario!(
    g4_a_floor_between_start_and_give_back_keeps_both,
    g4,
    ForgetGiveBacks
);
scenario!(
    g5_two_writes_on_one_step_are_ordered_the_same_everywhere,
    g5,
    NoTieRule
);
scenario!(g6_the_step_counter_is_not_the_time, g6, StepAsTime);
scenario!(
    an_event_above_a_gap_reaches_its_restored_writer,
    above_a_gap,
    GapsStayHome
);
scenario!(
    copies_that_parted_below_the_last_event_are_found,
    parted_below_the_last,
    LastHashOnly
);

/// The statement of a closing can arrive before the events written again, on a link that carries them in batches.
#[test]
fn a_finished_entry_stays_finished_while_its_copy_is_on_the_way() {
    let mut w = World::new(None);
    write(&mut w, A, Write::Raise(1));
    w.save(A);
    write(&mut w, A, Write::Raise(2));
    both(&mut w, A, C);
    w.restore(A);
    write(&mut w, A, Write::Finish(1));
    both(&mut w, A, B);
    w.exchange(C, A);
    assert!(!w.nodes[A].disk.ids.former.is_empty(), "A closed its id");
    let statement = w.nodes[A]
        .disk
        .copy
        .events
        .values()
        .find(|e| e.event_type == "store.writer-closed")
        .expect("a closing")
        .clone();
    w.receive(
        A,
        B,
        &Message::Events {
            events: vec![statement],
        },
    );
    assert_eq!(w.state(B).0[FOLD]["entry/1"].value["done"], true);
    assert_eq!(end(&w, |s| entries(s, &[1, 2])), Ok(()));
}

/// Every message has to come back from its JSON as it was sent; a floor is the one with numbers for keys.
#[test]
fn a_floor_message_comes_back_from_json() {
    let mut w = World::new(None);
    write(&mut w, A, Write::Raise(1));
    w.place_floor(A, false);
    let message = Message::Floor {
        floor: Box::new(w.floor_of(A, false)),
    };
    let text = serde_json::to_string(&message).expect("serializes");
    assert_eq!(serde_json::from_str::<Message>(&text).ok(), Some(message));
}

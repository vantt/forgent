//! What a hold stops.

use fgos_supervision::allocator::snapshot::{RoomKind, WithPerson};
use fgos_supervision::ledger::{Body, Hold, HoldLevel, HoldScope, Status};

use crate::allocator::*;

pub fn item_hold(id: &str) -> Hold {
    hold(HoldScope::Item(id.into()), HoldLevel::NoNew, None)
}

fn hold(scope: HoldScope, level: HoldLevel, until: Option<&str>) -> Hold {
    Hold {
        hold: "h-1".into(),
        scope,
        level,
        reason: "the owner said so".into(),
        until: until.map(Into::into),
    }
}

/// Items `a` and `b`, of which the scope under test covers only `a`.
fn two() -> fgos_supervision::allocator::snapshot::Snapshot {
    let mut a = item("a");
    a.domain = "alpha".into();
    a.goal = Some("g".into());
    let mut first = phase("a", "case/one");
    first.may_reach_person = true;
    snapshot(
        vec![a, item("b")],
        vec![first, phase("b", "case/two")],
        vec![machine("m-a", 4)],
    )
}

#[test]
fn every_scope_stops_new_work_in_it_at_either_level() {
    let scopes = [
        HoldScope::NeedsPerson,
        HoldScope::Domain("alpha".into()),
        HoldScope::Workflow("case/one".into()),
        HoldScope::Goal("g".into()),
        HoldScope::Item("a".into()),
    ];
    for level in [HoldLevel::NoNew, HoldLevel::Pause] {
        for scope in scopes.clone() {
            let mut s = two();
            s.ledger.holds = vec![hold(scope.clone(), level, None)];
            let d = run(&s);
            assert_eq!(assigned(&d), pairs(&[("b", "m-a")]), "{scope:?} {level:?}");
            assert_eq!(reason(&d, "a").unwrap().code(), "held", "{scope:?}");
        }
    }
    let mut s = two();
    s.ledger.holds = vec![hold(HoldScope::All, HoldLevel::NoNew, None)];
    assert!(run(&s).bodies.is_empty());
}

#[test]
fn a_held_machine_is_given_nothing_and_a_pin_to_it_waits() {
    let mut s = two();
    s.machines.push(machine("m-b", 1));
    s.items[1].pin = Some("m-a".into());
    s.ledger.holds = vec![hold(
        HoldScope::Machine("m-a".into()),
        HoldLevel::NoNew,
        None,
    )];
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("a", "m-b")]));
    assert_eq!(reason(&d, "b").unwrap().code(), "held");
}

#[test]
fn a_hold_ends_at_its_end_time() {
    let mut s = two();
    s.ledger.holds = vec![hold(
        HoldScope::All,
        HoldLevel::NoNew,
        Some("2099-01-01T00:00:00Z"),
    )];
    assert!(run(&s).bodies.is_empty());
    s.ledger.holds[0].until = Some("2020-01-01T00:00:00Z".into());
    assert_eq!(assigned(&run(&s)).len(), 2);
}

#[test]
fn a_hold_cancels_what_was_only_listed_and_leaves_running_work_alone() {
    let mut s = two();
    s.phases[1].room = RoomKind::Worker;
    s.phases[1].person = Some(WithPerson::During);
    s.ledger.entries.push(entry(
        "run",
        s.phases[0].key.clone(),
        "m-a",
        Status::Running,
    ));
    s.ledger
        .entries
        .push(entry("next", s.phases[1].key.clone(), "m-a", Status::Next));
    s.ledger.holds = vec![hold(HoldScope::All, HoldLevel::Pause, None)];
    let d = run(&s);
    let [Body::Report(cancelled)] = d.bodies.as_slice() else {
        panic!("one cancel: {:?}", d.bodies)
    };
    assert_eq!(cancelled.entry, "next");
}

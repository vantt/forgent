//! What a hold stops.

use fgos_supervision::allocator::holds::recall_instant;
use fgos_supervision::allocator::snapshot::{RoomKind, WithPerson};
use fgos_supervision::allocator::Decisions;
use fgos_supervision::ledger::{Action, Body, Directive, Hold, HoldLevel, HoldScope, Status};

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
        by: None,
        since: None,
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
fn a_hold_cancels_what_was_only_listed_and_only_a_pause_stops_running_work() {
    let mut s = two();
    s.phases[0].room = RoomKind::Lead;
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
    for (level, told) in [(HoldLevel::NoNew, 0), (HoldLevel::Pause, 1)] {
        s.ledger.holds = vec![hold(HoldScope::All, level, None)];
        let d = run(&s);
        let cancelled: Vec<&str> = d
            .bodies
            .iter()
            .filter_map(|b| match b {
                Body::Report(report) => Some(report.entry.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(cancelled, ["next"], "{level:?}");
        assert_eq!(pauses(&d), ["run"; 1][..told], "{level:?}");
    }
}

fn pauses(d: &Decisions) -> Vec<&str> {
    directed(d)
        .into_iter()
        .filter(|(_, action)| *action == Action::Pause)
        .map(|(entry, _)| entry)
        .collect()
}

#[test]
fn a_pause_hold_stops_a_running_head_until_it_is_released_and_leaves_a_discovery_to_finish() {
    let mut s = two();
    s.phases[0].room = RoomKind::Lead;
    s.phases[1].room = RoomKind::Worker;
    for (id, phase) in [("run", 0), ("look", 1)] {
        let key = s.phases[phase].key.clone();
        s.ledger
            .entries
            .push(entry(id, key, "m-a", Status::Running));
    }
    let item = |scope| hold(scope, HoldLevel::Pause, None);
    s.ledger.holds = vec![item(HoldScope::Machine("m-a".into()))];
    assert_eq!(pauses(&run(&s)), ["run"]);

    // Told once: the direction that stands is not written again, and nothing resumes it while the hold stands.
    s.ledger.entries[0].status = Status::Paused;
    s.ledger.entries[0].directed = Some(Directive {
        action: Action::Pause,
        step: 1,
    });
    assert!(directed(&run(&s)).is_empty());
    s.ledger.holds.clear();
    assert_eq!(directed(&run(&s)), [("run", Action::Resume)]);
}

fn directed(d: &Decisions) -> Vec<(&str, Action)> {
    d.bodies
        .iter()
        .filter_map(|b| match b {
            Body::Directed(x) => Some((x.entry.as_str(), x.action)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_hold_with_no_end_is_recalled_once_a_day_and_one_with_an_end_never() {
    let mut open = hold(HoldScope::All, HoldLevel::NoNew, None);
    open.since = Some("2030-01-01T00:00:00Z".into());
    let placed = 1_893_456_000;
    let day = 86_400;
    // Two days of a clock driven by the quarter hour: each instant due by then is acted on once.
    let acted: std::collections::BTreeSet<u64> = (0..=2 * day / 900)
        .map(|tick| placed + tick * 900)
        .filter_map(|now| recall_instant(&open, now).filter(|due| *due <= now))
        .collect();
    assert_eq!(
        acted.into_iter().collect::<Vec<_>>(),
        [placed + day, placed + 2 * day]
    );
    assert_eq!(recall_instant(&open, placed), Some(placed + day));
    open.until = Some("2030-02-01T00:00:00Z".into());
    assert_eq!(recall_instant(&open, placed + 5 * day), None);
}

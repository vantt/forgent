//! A policy ranks; it cannot break a rule, and one that fails leaves the default in charge.

use fgos_supervision::allocator::board::would_place;
use fgos_supervision::allocator::policy::{
    Candidate, ItemPolicy, MachinePolicy, Offer, Policies, Registry, MOST_ROOM, VALUE_ORDER,
};
use fgos_supervision::allocator::snapshot::Snapshot;
use fgos_supervision::allocator::trial::{differences, Answer};
use fgos_supervision::allocator::{decide, digest, Decisions};
use fgos_supervision::ledger::{Action, Body, Hold, HoldLevel, HoldScope, PhaseKey, Status};

use crate::allocator::*;

#[derive(Clone, Copy)]
enum Fault {
    /// Well formed and as bad as it can be: everything backwards.
    Backwards,
    Invents,
    Drops,
    Errs,
    Panics,
}

struct Hostile(Fault);

impl ItemPolicy for Hostile {
    fn name(&self) -> &str {
        "hostile"
    }
    fn version(&self) -> u32 {
        9
    }
    fn order(&self, candidates: &[Candidate<'_>]) -> Result<Vec<PhaseKey>, String> {
        let mut keys: Vec<PhaseKey> = candidates
            .iter()
            .rev()
            .map(|c| c.phase.key.clone())
            .collect();
        match self.0 {
            Fault::Backwards => {}
            Fault::Invents => keys.push(PhaseKey {
                item: "invented".into(),
                workflow: "case/one".into(),
                artifact: "invented".into(),
            }),
            Fault::Drops => {
                keys.pop();
            }
            Fault::Errs => return Err("no".into()),
            Fault::Panics => panic!("a policy under test panics"),
        }
        Ok(keys)
    }
}

impl MachinePolicy for Hostile {
    fn name(&self) -> &str {
        "hostile"
    }
    fn version(&self) -> u32 {
        9
    }
    fn choose(&self, _: &Candidate<'_>, offers: &[Offer<'_>]) -> Result<String, String> {
        match self.0 {
            Fault::Backwards => Ok(offers[offers.len() - 1].machine.id.clone()),
            Fault::Invents | Fault::Drops => Ok("not-a-machine".into()),
            Fault::Errs => Err("no".into()),
            Fault::Panics => panic!("a policy under test panics"),
        }
    }
}

fn hostile(fault: Fault) -> Policies {
    Policies {
        item: Box::new(Hostile(fault)),
        machine: Box::new(Hostile(fault)),
    }
}

#[test]
fn no_policy_passes_a_claim_pin_hold_approval_or_limit() {
    let faults = [
        Fault::Backwards,
        Fault::Invents,
        Fault::Drops,
        Fault::Errs,
        Fault::Panics,
    ];
    for seed in 0..300 {
        let s = generated(seed);
        for fault in faults {
            let d = decide(&s, HERE, &hostile(fault));
            assert_within_the_rules(&s, &d, seed);
        }
    }
}

fn placed_by(d: &Decisions) -> Vec<(String, String, String)> {
    d.bodies
        .iter()
        .filter_map(|b| match b {
            Body::Assigned(a) => {
                let policy = a.decision.policy.as_ref().unwrap();
                assert_eq!(a.decision.snapshot.as_deref(), Some(d.snapshot.as_str()));
                Some((
                    a.phase.item.clone(),
                    a.decision.rule.clone(),
                    format!("{} {}", policy.name, policy.version),
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_failed_policy_leaves_the_default_in_charge_with_one_notice() {
    let ids = ["a", "b", "c"];
    let s = snapshot(
        ids.map(item).to_vec(),
        ids.map(|id| phase(id, PLAN)).to_vec(),
        vec![machine("m-a", 9), machine("m-b", 9)],
    );
    let default = run(&s);
    for fault in [Fault::Invents, Fault::Drops, Fault::Errs, Fault::Panics] {
        let d = decide(&s, HERE, &hostile(fault));
        assert_eq!(d.bodies, default.bodies);
        let keys: Vec<&str> = d.notices.iter().map(|n| n.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "policy-failed:item:hostile:9",
                "policy-failed:machine:hostile:9"
            ]
        );
    }
}

#[test]
fn each_placement_names_the_rule_the_policy_and_the_snapshot() {
    let ids = ["a", "b"];
    let mut s = snapshot(
        ids.map(item).to_vec(),
        ids.map(|id| phase(id, PLAN)).to_vec(),
        vec![machine("m-a", 9), machine("m-b", 9)],
    );
    s.items[0].pin = Some("m-b".into());
    let d = run(&s);
    assert_eq!(
        placed_by(&d),
        [
            ("a".into(), "pin".into(), "value-order 1".into()),
            ("b".into(), MOST_ROOM.into(), "most-room 1".into()),
        ]
    );
    let d = decide(&s, HERE, &hostile(Fault::Backwards));
    assert_eq!(
        placed_by(&d)[0],
        ("a".into(), "pin".into(), "hostile 9".into())
    );
}

#[test]
fn an_unknown_policy_name_keeps_the_default_and_says_the_known_ones() {
    let (_, notices) = Policies::named(VALUE_ORDER, MOST_ROOM);
    assert!(notices.is_empty());
    let (policies, notices) = Policies::named("fastest", MOST_ROOM);
    assert_eq!(policies.item.name(), VALUE_ORDER);
    assert_eq!(notices.len(), 1);
    assert!(notices[0].text.contains(VALUE_ORDER));
}

/// A pause hold over running work, with who placed it, and an item whose pin sits on a plan.
fn held_and_pinned() -> Snapshot {
    let ids = ["a", "b"];
    let mut s = snapshot(
        ids.map(item).to_vec(),
        ids.map(|id| phase(id, PLAN)).to_vec(),
        vec![machine("m-a", 9), machine("m-b", 9)],
    );
    s.items[1].pin = Some("m-b".into());
    s.items[1].pin_on = Some("plan:x".into());
    s.phases[0].room = fgos_supervision::allocator::snapshot::RoomKind::Session;
    s.ledger.entries.push(entry(
        "e-a",
        s.phases[0].key.clone(),
        "m-a",
        Status::Running,
    ));
    s.ledger.holds.push(Hold {
        hold: "h".into(),
        scope: HoldScope::Item("a".into()),
        level: HoldLevel::Pause,
        reason: "why".into(),
        until: None,
        by: Some("secretary s".into()),
        since: Some("2026-12-26T10:00:00Z".into()),
    });
    s
}

/// The decision as it is kept and read back, and the same snapshot read back and decided again.
fn replayed(s: &Snapshot) -> (Vec<u8>, Vec<u8>) {
    let policies = Policies::default();
    let decided = decide(s, HERE, &policies);
    let kept = serde_json::to_vec(&Answer::new(HERE, &policies, &decided)).unwrap();
    let answer: Answer = serde_json::from_slice(&kept).unwrap();
    let again: Snapshot = serde_json::from_slice(&serde_json::to_vec(s).unwrap()).unwrap();
    assert_eq!(digest(&again), decided.snapshot);
    let redone = decide(&again, &answer.project, &policies);
    let redone = serde_json::to_vec(&Answer::new(HERE, &policies, &redone)).unwrap();
    (kept, redone)
}

#[test]
fn a_recorded_decision_decided_again_gives_the_same_bytes() {
    for seed in 0..300 {
        let (kept, redone) = replayed(&generated(seed));
        assert_eq!(kept, redone, "seed {seed}");
    }
    let s = held_and_pinned();
    let (kept, redone) = replayed(&s);
    assert_eq!(kept, redone);
    let paused = run(&s).bodies.into_iter().find_map(|b| match b {
        Body::Directed(d) if d.action == Action::Pause => Some(d),
        _ => None,
    });
    let paused = paused.expect("the hold pauses the running entry");
    assert_eq!(paused.decision.rule, "held");
    assert_eq!(paused.decision.snapshot, Some(run(&s).snapshot));
    assert_eq!(
        paused.decision.policy.map(|p| p.name),
        Some(VALUE_ORDER.into())
    );
}

#[test]
fn two_answers_differ_by_subject_machine_rule_and_place_in_the_list() {
    let ids = ["a", "b"];
    let s = snapshot(
        ids.map(item).to_vec(),
        ids.map(|id| phase(id, PLAN)).to_vec(),
        vec![machine("m-a", 9), machine("m-b", 9)],
    );
    let default = run(&s).bodies;
    assert!(differences(&default, &default).is_empty());
    let other = decide(&s, HERE, &hostile(Fault::Backwards)).bodies;
    let said = differences(&default, &other);
    assert_eq!(said.len(), 2);
    assert_eq!(said[0].subject, "a/case/plan/a");
    let (recorded, redone) = (said[0].recorded.as_ref(), said[0].replayed.as_ref());
    assert_ne!(
        recorded.unwrap().machine.as_deref(),
        redone.unwrap().machine.as_deref()
    );
    let alone = differences(&default, &[]);
    assert!(alone.iter().all(|d| d.replayed.is_none()));
}

#[test]
fn a_policy_registered_by_a_caller_is_known_by_name_and_others_are_refused_with_the_known_ones() {
    let mut registry = Registry::default();
    registry.add_item("hostile", || Box::new(Hostile(Fault::Backwards)));
    let (policies, notices) = registry.named("hostile", MOST_ROOM);
    assert!(notices.is_empty());
    assert_eq!(policies.item.name(), "hostile");
    assert!(registry.unknown_shadows("", "").is_empty());
    assert!(registry.unknown_shadows("hostile", MOST_ROOM).is_empty());
    let unknown = registry.unknown_shadows("fastest", "closest");
    assert_eq!(unknown.len(), 2);
    assert!(unknown[0].text.contains("value-order, hostile"));
    assert!(unknown[1].text.contains(MOST_ROOM));
    // What this build ships knows no test policy.
    assert_eq!(Policies::named("hostile", MOST_ROOM).1.len(), 1);
}

#[test]
fn a_machine_without_the_seat_reads_what_it_would_write_and_writes_nothing() {
    let mut s = snapshot(
        vec![item("a")],
        vec![phase("a", PLAN)],
        vec![machine("m-a", 9), machine("m-b", 9)],
    );
    assert!(would_place(&s, HERE, &Policies::default()).is_empty());
    let seated = run(&s);
    s.seat.holder = Some("m-b".into());
    assert!(run(&s).bodies.is_empty());
    let would = would_place(&s, HERE, &Policies::default());
    assert_eq!(assigned(&seated), pairs(&[("a", "m-a")]));
    assert_eq!(would[&s.phases[0].key].machine, "m-a");
    assert_eq!(would[&s.phases[0].key].rule, MOST_ROOM);
}

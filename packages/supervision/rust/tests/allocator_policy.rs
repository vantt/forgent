//! A policy ranks; it cannot break a rule, and one that fails leaves the default in charge.

use fgos_supervision::allocator::policy::{
    Candidate, ItemPolicy, MachinePolicy, Offer, Policies, MOST_ROOM, VALUE_ORDER,
};
use fgos_supervision::allocator::{decide, Decisions};
use fgos_supervision::ledger::{Body, PhaseKey};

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

//! The projection folded input by input equals the projection folded from zero over the same inputs, for generated
//! sequences of work-item events, owner questions and friction (VO-D7, VO-D15). The generator is a small seeded
//! loop: the workspace has no `proptest` and this adds no dependency.

use fgos_work_item::model::event::{
    Created, Envelope, Event, FactsSet, GoalListSet, LinkChange, StatusSet, Writer,
};
use fgos_work_item::model::value::{Fact, ValueFacts};
use fgos_work_item::query::{Signal, SignalKind, ValueInput, ValueProjection};

struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % bound
    }
}

/// An envelope on the version `p` holds for `target`: the converging fold drops an event written on another one.
fn on(p: &ValueProjection, target: &str, key: u64) -> Envelope {
    Envelope {
        base_version: p.view().version(target).to_owned(),
        ..envelope(key)
    }
}

fn envelope(key: u64) -> Envelope {
    Envelope {
        writer: Writer {
            kind: None,
            session_id: None,
            handle: "t".into(),
            roles: vec![],
            persona: None,
            pane: None,
            machine: "m".into(),
            author: None,
            commit: None,
        },
        base_version: String::new(),
        idempotency_key: format!("k{key}"),
        at: "2026-12-10T00:00:00Z".into(),
        claim_epoch: None,
    }
}

fn created(id: &str, work_type: &str, key: u64, envelope: Envelope) -> Event {
    Event::Created(Box::new(Created {
        id: id.into(),
        title: id.into(),
        domain: "coding".into(),
        work_type: work_type.into(),
        priority: if key.is_multiple_of(7) { "P0" } else { "" }.into(),
        area: "work".into(),
        status: "todo".into(),
        status_b: None,
        status_c: None,
        status_category: "todo".into(),
        stage: None,
        step: None,
        workflow: None,
        workflow_digest: None,
        goal: None,
        goal_rank: None,
        reviewed: None,
        active: None,
        ceiling: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        links: None,
        origin: None,
        created: format!("2026-12-{:02}", 1 + key % 9),
        created_by: None,
        envelope,
    }))
}

fn facts_event(
    id: &str,
    value: Option<ValueFacts>,
    work_type: Option<&str>,
    envelope: Envelope,
) -> Event {
    Event::FactsSet(FactsSet {
        host: None,
        prefer_host: None,
        id: id.into(),
        title: None,
        domain: None,
        work_type: work_type.map(str::to_owned),
        priority: None,
        area: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        value: value.map(Box::new),
        envelope,
    })
}

/// One generated input over a pool of items `i0..i7` and goals `g0`, `g1`.
fn generate(rng: &mut Lcg, key: u64, p: &ValueProjection) -> ValueInput {
    let item = |rng: &mut Lcg| format!("i{}", rng.next(8));
    let sequence = key;
    let event = |e: Event| ValueInput::Event(sequence, Box::new(e));
    match rng.next(9) {
        0 => {
            let id = item(rng);
            event(created(&id, "feature", key, on(p, &id, key)))
        }
        1 => {
            let id = format!("g{}", rng.next(2));
            event(created(&id, "goal", key, on(p, &id, key)))
        }
        2 => {
            let id = item(rng);
            let status = ["todo", "done", "blocked", "wontfix", "delivered"][rng.next(5)];
            event(Event::StatusSet(StatusSet {
                envelope: on(p, &id, key),
                id,
                status: status.into(),
                status_b: None,
                status_c: None,
                status_category: "todo".into(),
                reason: None,
                park_reason: None,
                not_before: None,
                waiting_on: None,
            }))
        }
        3 | 4 => {
            let (from, to) = (item(rng), item(rng));
            let relation = ["dependsOn", "waitsFor"][rng.next(2)];
            let change = LinkChange::held(&from, relation, &to, on(p, &from, key));
            event(if rng.next(3) == 0 {
                Event::LinkRemoved(change)
            } else {
                Event::LinkAdded(change)
            })
        }
        5 => {
            let id = item(rng);
            let goal = match rng.next(3) {
                0 => None,
                n => Some(format!("g{}", n - 1)),
            };
            event(Event::GoalListSet(GoalListSet {
                envelope: on(p, &id, key),
                id,
                goal: Some(goal),
                goal_rank: None,
                reviewed: None,
                active: Some(true),
                strategic_theme: None,
            }))
        }
        6 => {
            let fact = |v: &str| {
                Some(Fact {
                    value: v.into(),
                    evidence: "e".into(),
                    source: "set".into(),
                })
            };
            let facts = ValueFacts {
                tier: fact(["dod", "polish"][rng.next(2)]),
                done_when_facet: Some(Some(format!("f{}", rng.next(2)))),
                ..ValueFacts::default()
            };
            let id = item(rng);
            event(facts_event(&id, Some(facts), None, on(p, &id, key)))
        }
        7 => {
            let id = item(rng);
            let work_type = ["feature", "goal"][rng.next(2)];
            event(facts_event(&id, None, Some(work_type), on(p, &id, key)))
        }
        _ => ValueInput::Signal(Signal {
            id: format!("s{}", rng.next(5)),
            kind: if rng.next(2) == 0 {
                SignalKind::Question
            } else {
                SignalKind::Friction
            },
            open: rng.next(3) != 0,
            items: (0..rng.next(3)).map(|_| item(rng)).collect(),
        }),
    }
}

#[test]
fn the_projection_folded_input_by_input_equals_the_one_folded_from_zero_after_every_input() {
    let mut with_unblocks = 0;
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed);
        let mut incremental = ValueProjection::default();
        let mut seen: Vec<ValueInput> = Vec::new();
        for key in 1..=60u64 {
            let input = generate(&mut rng, key, &incremental);
            seen.push(input.clone());
            incremental.apply(input);
            assert_eq!(
                incremental,
                ValueProjection::fold(seen.clone()),
                "seed {seed}, after input {key}"
            );
        }
        with_unblocks += incremental.vectors().filter(|v| v.unblocks > 0).count();
    }
    assert!(with_unblocks > 0, "the generator must reach dependents");
}

#[test]
fn unblocks_count_open_transitive_dependents_through_the_reverse_index() {
    let mut p = ValueProjection::default();
    let mut key = 0u64;
    let mut push =
        |p: &mut ValueProjection, target: &str, make: &dyn Fn(Envelope, u64) -> Event| {
            key += 1;
            let event = make(on(p, target, key), key);
            p.apply(ValueInput::Event(key, Box::new(event)));
        };
    for id in ["a", "b", "c", "d"] {
        push(&mut p, id, &|e, k| created(id, "feature", k, e));
    }
    // c waits on b, b waits on a; d waits on both a and b (a diamond counts d once).
    for (from, to) in [("c", "b"), ("b", "a"), ("d", "a"), ("d", "b")] {
        push(&mut p, from, &|e, _| {
            Event::LinkAdded(LinkChange::held(from, "dependsOn", to, e))
        });
    }
    assert_eq!(p.vector("a").unwrap().unblocks, 3);
    assert_eq!(p.vector("b").unwrap().unblocks, 2);
    push(&mut p, "c", &|e, _| {
        Event::StatusSet(StatusSet {
            id: "c".into(),
            status: "done".into(),
            status_b: None,
            status_c: None,
            status_category: "completed".into(),
            reason: None,
            park_reason: None,
            not_before: None,
            waiting_on: None,
            envelope: e,
        })
    });
    assert_eq!(p.vector("a").unwrap().unblocks, 2);
    assert!(p.vector("c").is_none());
}

#[test]
fn a_projection_over_an_already_folded_view_equals_the_fold_of_the_events_behind_it() {
    for seed in 1..=20u64 {
        let mut rng = Lcg(seed);
        let mut incremental = ValueProjection::default();
        let mut signals = std::collections::BTreeMap::new();
        for key in 1..=60u64 {
            let input = generate(&mut rng, key, &incremental);
            if let ValueInput::Signal(s) = &input {
                signals.insert(s.id.clone(), s.clone());
            }
            incremental.apply(input);
        }
        let from_view =
            ValueProjection::from_view(incremental.view().clone(), signals.into_values());
        assert_eq!(from_view, incremental, "seed {seed}");
    }
}

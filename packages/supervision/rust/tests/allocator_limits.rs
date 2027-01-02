//! The limits of the person and of the machines.

use fgos_supervision::allocator::board::working_with_person;
use fgos_supervision::allocator::snapshot::{PersonLoad, Phase, Project, RoomKind, WithPerson};
use fgos_supervision::allocator::Reason;
use fgos_supervision::ledger::{Action, Body, Directive, HoldLevel, PlaceRequest, Status, Wait};
use fgos_supervision::portfolio::read_plan;
use fgos_supervision::supervisor::planner_cap_lead_load;
use fgos_supervision::wake::Holder;

use crate::allocator::*;

const TALK: &str = "case/talk";
const LOOK: &str = "case/look";
const RUN: &str = "case/run";

fn roomy(id: &str) -> fgos_supervision::allocator::snapshot::Machine {
    let mut m = machine(id, 0);
    m.rooms = rooms(&[
        (RoomKind::Worker, 9),
        (RoomKind::Session, 9),
        (RoomKind::Planner, 9),
        (RoomKind::Lead, 9),
        (RoomKind::FastLead, 1),
    ]);
    m
}

fn talk(id: &str) -> Phase {
    Phase {
        room: RoomKind::Session,
        person: Some(WithPerson::During),
        next: vec![PLAN.into()],
        ..phase(id, TALK)
    }
}

fn plan(id: &str) -> Phase {
    Phase {
        room: RoomKind::Planner,
        person: Some(WithPerson::After),
        may_reach_person: true,
        next: vec![RUN.into()],
        ..phase(id, PLAN)
    }
}

fn look(id: &str) -> Phase {
    Phase {
        may_reach_person: true,
        next: vec![TALK.into()],
        ..phase(id, LOOK)
    }
}

/// The house of 2026-12-26: 10 approvals wait for the owner and 159 settled discussions wait for a planner, with
/// open discussions and new items behind them.
#[test]
fn a_full_house_gives_new_preparation_to_exactly_one_item() {
    let phases: Vec<Phase> = (0..159)
        .map(|n| plan(&format!("s-{n:03}")))
        .chain((0..40).map(|n| talk(&format!("t-{n:02}"))))
        .chain((0..20).map(|n| look(&format!("x-{n:02}"))))
        .collect();
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a"), roomy("m-b")]);
    s.projects[0].load = Some(PersonLoad {
        working: 0,
        waiting: 10,
    });

    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("s-000", "m-a")]));
    assert_eq!(reason(&d, "s-001"), Some(Reason::PersonWaiting));
    assert_eq!(reason(&d, "x-00"), Some(Reason::PersonWaiting));
    assert_eq!(reason(&d, "t-00"), Some(Reason::MachineQueue));
    assert!(run(&applied(&s, &d)).bodies.is_empty());

    // The items above the first one that can start now are passed over, whatever stops them.
    for phase in s.phases.iter_mut().filter(|p| p.key.item == "s-000") {
        phase.rounds_left = false;
    }
    s.items[1].pin = Some("silent".into());
    s.items[2].approved = false;
    s.ledger
        .holds
        .push(crate::allocator_holds::item_hold("s-003"));
    s.ledger
        .entries
        .push(entry("e", s.phases[4].key.clone(), "m-a", Status::Running));
    assert_eq!(assigned(&run(&s)), pairs(&[("s-005", "m-a")]));
}

#[test]
fn a_phase_whose_result_goes_to_the_person_is_held_while_that_queue_is_full() {
    let phases = vec![plan("a"), plan("b"), look("c")];
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    s.projects[0].load = Some(PersonLoad {
        working: 0,
        waiting: 3,
    });
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("a", "m-a")]));
    assert_eq!(reason(&d, "b"), Some(Reason::PersonWaiting));
    assert_eq!(reason(&d, "c"), Some(Reason::PersonWaiting));

    s.projects[0].load = Some(PersonLoad {
        working: 0,
        waiting: 2,
    });
    assert_eq!(assigned(&run(&s)).len(), 3);
}

#[test]
fn a_full_queue_in_front_of_a_machine_phase_stops_the_phase_before_it() {
    let mut phases: Vec<Phase> = (0..5).map(|n| phase(&format!("q-{n}"), RUN)).collect();
    phases.extend(["a", "b"].map(|id| Phase {
        next: vec![RUN.into()],
        ..phase(id, PLAN)
    }));
    let mut items: Vec<_> = phases.iter().map(|p| item(&p.key.item)).collect();
    items.rotate_right(2);
    let s = snapshot(items, phases, vec![machine("m-a", 20)]);
    let d = run(&s);
    assert_eq!(reason(&d, "a"), None, "the first of the order passes");
    assert_eq!(reason(&d, "b"), Some(Reason::MachineQueue));
}

#[test]
fn an_item_a_running_one_waits_for_passes_the_queues_but_not_the_running_limits() {
    let phases = vec![plan("a"), plan("b"), plan("waiter"), talk("t")];
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    s.projects[0].load = Some(PersonLoad {
        working: 3,
        waiting: 9,
    });
    s.ledger
        .entries
        .push(entry("w", s.phases[2].key.clone(), "m-a", Status::Running));
    for (wait, on) in [("w1", "b"), ("w2", "t")] {
        s.ledger.waits.push(Wait {
            wait: wait.into(),
            item: "waiter".into(),
            on: on.into(),
            condition: fgos_supervision::ledger::Condition::OnMain,
        });
    }
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("b", "m-a"), ("a", "m-a")]));
    assert_eq!(reason(&d, "t"), Some(Reason::PersonRunning));

    s.conditions.met_waits.insert("w1".into());
    assert_eq!(assigned(&run(&s)), pairs(&[("a", "m-a")]));
}

#[test]
fn the_person_works_with_three_entries_at_most_over_all_projects() {
    let phases: Vec<Phase> = ["a", "b", "c", "d"].map(talk).to_vec();
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    s.projects.push(Project {
        id: "other".into(),
        load: Some(PersonLoad {
            working: 1,
            waiting: 0,
        }),
        place_request: None,
    });
    s.projects.push(Project {
        id: "quiet".into(),
        load: None,
        place_request: None,
    });
    s.ledger
        .entries
        .push(entry("e", s.phases[0].key.clone(), "m-a", Status::Running));
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("b", "m-a")]));
    assert_eq!(reason(&d, "c"), Some(Reason::PersonRunning));
    assert_eq!(d.unreadable, ["quiet"]);
}

// Why the test above does not prove it: each of its entries is a session of its own.
#[test]
fn a_head_holding_a_row_and_its_discussion_takes_one_of_the_persons_places() {
    let phases: Vec<Phase> = ["a", "b", "c", "d"].map(talk).to_vec();
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    s.limits.person_running = 2;
    for (at, id) in [(0, "row"), (1, "topic")] {
        let mut held = claim(&s.phases[at].key.artifact, "m-a");
        held.claim.id = id.into();
        held.holder = Some("head:shaper-t-x".into());
        let mut running = entry(id, s.phases[at].key.clone(), "m-a", Status::Running);
        running.claim = Some(held.claim.clone());
        s.items[at].claims.push(held);
        s.ledger.entries.push(running);
    }
    assert_eq!(working_with_person(&s), 1);
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("c", "m-a")]));
    assert_eq!(reason(&d, "d"), Some(Reason::PersonRunning));

    // Its two entries resumed take one room of the machine: the one ahead is still open to another start.
    let mut resumed = s.clone();
    for entry in &mut resumed.ledger.entries {
        entry.status = Status::Paused;
    }
    resumed.machines[0].rooms = rooms(&[(RoomKind::Session, 1)]);
    assert_eq!(assigned(&run(&resumed)), pairs(&[("c", "m-a")]));

    // Its two entries told to pause free one room: that one and the one ahead make two starts.
    let mut pausing = s;
    pausing.phases.push(talk("e"));
    pausing.items.push(item("e"));
    for phase in &mut pausing.phases[2..] {
        phase.person = None;
    }
    for entry in &mut pausing.ledger.entries {
        entry.directed = Some(Directive {
            action: Action::Pause,
            step: 1,
        });
    }
    for id in ["a", "b"] {
        let mut hold = crate::allocator_holds::item_hold(id);
        hold.level = HoldLevel::Pause;
        pausing.ledger.holds.push(hold);
    }
    pausing.machines[0].rooms = rooms(&[(RoomKind::Session, 0)]);
    let d = run(&pausing);
    assert_eq!(assigned(&d), pairs(&[("c", "m-a"), ("d", "m-a")]));
    assert_eq!(reason(&d, "e"), Some(Reason::NoRoom));
}

#[test]
fn a_free_place_goes_to_the_waiting_project_with_the_fewest_then_the_longest_wait() {
    let phases: Vec<Phase> = ["a", "b", "c"].map(talk).to_vec();
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    let request = |since: &str| PlaceRequest {
        since: since.into(),
        until: "2099-01-01T00:00:00.000Z".into(),
    };
    s.limits.person_running = 1;
    let mut other = Project {
        id: "other".into(),
        load: Some(PersonLoad {
            working: 0,
            waiting: 0,
        }),
        place_request: Some(request("2020-01-01T00:00:00.000Z")),
    };
    s.projects.push(other.clone());
    // As few as here and waiting longer: the place is theirs, and this project asks for one.
    let d = run(&s);
    assert!(assigned(&d).is_empty());
    assert_eq!(reason(&d, "a"), Some(Reason::PersonYielded));
    let [Body::PlaceRequested(asked)] = d.bodies.as_slice() else {
        panic!("a request: {:?}", d.bodies)
    };
    assert!(run(&applied(&s, &d)).bodies.is_empty(), "not renewed yet");

    // A request that lapsed yields nothing to its project.
    let lapsed = PlaceRequest {
        until: "2020-01-02T00:00:00.000Z".into(),
        ..request("2020-01-01T00:00:00.000Z")
    };
    s.projects[1].place_request = Some(lapsed);
    assert_eq!(assigned(&run(&s)), pairs(&[("a", "m-a")]));

    // With fewer here, the place is ours whoever waited longer.
    other.load = Some(PersonLoad {
        working: 1,
        waiting: 0,
    });
    s.projects[1] = other;
    s.limits.person_running = 2;
    assert_eq!(assigned(&run(&s)), pairs(&[("a", "m-a")]));

    // A renewal keeps the start of the wait.
    s.ledger.place_request = Some(PlaceRequest {
        since: asked.request.since.clone(),
        until: "2020-01-01T00:00:00.000Z".into(),
    });
    let renewed = run(&s);
    assert!(renewed.bodies.iter().any(|b| matches!(
        b,
        Body::PlaceRequested(p) if p.request.since == asked.request.since
    )));
}

#[test]
fn two_planners_and_leads_together_bound_the_planners_of_a_machine() {
    let phases: Vec<Phase> = ["a", "b", "c"]
        .map(|id| Phase {
            room: RoomKind::Planner,
            ..phase(id, PLAN)
        })
        .to_vec();
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    s.machines[0].planners_and_leads = 1;
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("a", "m-a")]));
    assert_eq!(reason(&d, "b"), Some(Reason::PlannerCap));
    // Two running plans whose leads only wait: counted for the planner cap, they leave a planner free to start.
    let text = "---\ntitle: p\nstatus: running\npriority: P2\ncreated: 2026-11-01\nfootprint:\n  - p/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | t | - | `p/` | 1 | parked |\n";
    let parked = ["p", "q"].map(|dir| read_plan(dir, text).unwrap());
    let not_live = |_: &str| Holder::NotLive;
    let counted = planner_cap_lead_load(&parked, &[], "box", "p1", &not_live, "m-a", 1);
    s.machines[0].planners_and_leads = u32::try_from(counted).unwrap();
    assert_eq!(assigned(&run(&s)), pairs(&[("a", "m-a"), ("b", "m-a")]));
}

#[test]
fn a_fast_lead_goes_first_and_uses_its_reserve_before_a_lead_room() {
    let phases: Vec<Phase> = ["slow-1", "slow-2", "fast-1", "fast-2", "fast-3"]
        .map(|id| Phase {
            room: if id.starts_with("fast") {
                RoomKind::FastLead
            } else {
                RoomKind::Lead
            },
            ..phase(id, RUN)
        })
        .to_vec();
    let items = phases.iter().map(|p| item(&p.key.item)).collect();
    let mut s = snapshot(items, phases, vec![roomy("m-a")]);
    s.machines[0].rooms = rooms(&[(RoomKind::Lead, 0), (RoomKind::FastLead, 1)]);
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("fast-1", "m-a"), ("fast-2", "m-a")]));
    assert_eq!(reason(&d, "slow-1"), Some(Reason::NoRoom));
}

//! The allocator's core on snapshots alone, and the builders its other test modules share.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fgos_supervision::allocator::policy::Policies;
use fgos_supervision::allocator::snapshot::{
    Claim, Item, Judged, Limits, Machine, PersonLoad, Phase, Project, RoomKind, SeatState,
    Snapshot, WithPerson,
};
use fgos_supervision::allocator::{decide, Decisions, Reason};
use fgos_supervision::ledger::{self, Action, Body, ClaimRef, PhaseKey, Status};

pub const NOW: u64 = 1_798_279_200;
pub const HERE: &str = "here";
pub const PLAN: &str = "case/plan";

pub fn item(id: &str) -> Item {
    Item {
        id: id.into(),
        domain: "case".into(),
        goal: None,
        value_class: 0,
        triaged: true,
        approved: true,
        blocked_by: Vec::new(),
        pin: None,
        pin_on: None,
        hint: None,
        claims: Vec::new(),
    }
}

pub fn phase(item: &str, workflow: &str) -> Phase {
    Phase {
        key: PhaseKey {
            item: item.into(),
            workflow: workflow.into(),
            artifact: item.into(),
        },
        room: RoomKind::Worker,
        person: None,
        may_reach_person: false,
        hops_left: 2,
        next: Vec::new(),
        rounds_left: true,
    }
}

pub fn rooms(kinds: &[(RoomKind, u32)]) -> Option<BTreeMap<RoomKind, u32>> {
    Some(kinds.iter().copied().collect())
}

pub fn machine(id: &str, workers: u32) -> Machine {
    Machine {
        id: id.into(),
        name: Some(format!("name-{id}")),
        fresh: true,
        age_secs: 10,
        rooms: rooms(&[(RoomKind::Worker, workers)]),
        planners_and_leads: 0,
    }
}

/// One project on one machine that holds the seat.
pub fn snapshot(items: Vec<Item>, phases: Vec<Phase>, machines: Vec<Machine>) -> Snapshot {
    Snapshot {
        v: 1,
        taken_at: NOW,
        machine: "m-a".into(),
        seat: SeatState {
            holder: Some("m-a".into()),
            epoch: 3,
            succeeded_at: None,
        },
        limits: Limits {
            person_running: 3,
            person_waiting: 3,
            machine_waiting: 5,
            fast_lane_leads: 1,
        },
        items,
        phases,
        machines,
        projects: vec![Project {
            id: HERE.into(),
            load: Some(PersonLoad {
                working: 0,
                waiting: 0,
            }),
            place_request: None,
        }],
        conditions: Judged::default(),
        ledger: ledger::View::default(),
        next_step: 7,
    }
}

pub fn run(s: &Snapshot) -> Decisions {
    decide(s, HERE, &Policies::default())
}

/// The new assignments as (item, machine), in the order they are listed.
pub fn assigned(d: &Decisions) -> Vec<(String, String)> {
    d.bodies
        .iter()
        .filter_map(|b| match b {
            Body::Assigned(a) => Some((a.phase.item.clone(), a.machine.clone())),
            _ => None,
        })
        .collect()
}

pub fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

pub fn reason(d: &Decisions, item: &str) -> Option<Reason> {
    d.held
        .iter()
        .find(|h| h.item == item)
        .map(|h| h.reason.clone())
}

/// Fold what a run decided into the ledger of the next one, as the store would.
pub fn applied(s: &Snapshot, d: &Decisions) -> Snapshot {
    let mut next = s.clone();
    for body in &d.bodies {
        body.validate().expect("a decision follows the contract");
        match body {
            Body::Assigned(a) => {
                next.ledger
                    .entries
                    .push(entry(&a.entry, a.phase.clone(), &a.machine, Status::Next))
            }
            Body::Directed(x) => {
                assert_eq!(x.action, Action::Move);
                for e in next
                    .ledger
                    .entries
                    .iter_mut()
                    .filter(|e| e.entry == x.entry)
                {
                    e.machine = x.machine.clone().unwrap();
                }
            }
            Body::Report(r) => next.ledger.entries.retain(|e| e.entry != r.entry),
            Body::PlaceRequested(p) => next.ledger.place_request = Some(p.request.clone()),
            other => panic!("not decided by this core: {other:?}"),
        }
    }
    next.next_step += 1;
    next
}

pub fn entry(id: &str, phase: PhaseKey, machine: &str, status: Status) -> ledger::Entry {
    ledger::Entry {
        entry: id.into(),
        phase,
        machine: machine.into(),
        status,
        reason: None,
        waiting: None,
        run: None,
        claim: None,
        decision: None,
        directed: None,
        adopted: false,
        at: NOW,
    }
}

pub fn claim(artifact: &str, machine: &str) -> Claim {
    Claim {
        artifact: artifact.into(),
        machine: machine.into(),
        claim: ClaimRef {
            id: "c".into(),
            epoch: 1,
        },
        holder: None,
    }
}

fn simple(ids: &[&str], machines: Vec<Machine>) -> Snapshot {
    snapshot(
        ids.iter().map(|id| item(id)).collect(),
        ids.iter().map(|id| phase(id, PLAN)).collect(),
        machines,
    )
}

#[test]
fn a_pin_binds_and_a_hint_binds_only_while_its_machine_has_room() {
    let mut s = simple(&["a", "b", "c"], vec![machine("m-a", 5), machine("m-b", 1)]);
    s.items[0].pin = Some("m-b".into());
    s.items[1].hint = Some("m-b".into());
    s.items[2].hint = Some("m-b".into());
    // m-b has one room: the pin takes it, so both hints go to the machine with room.
    assert_eq!(
        assigned(&run(&s)),
        pairs(&[("a", "m-b"), ("b", "m-a"), ("c", "m-a")])
    );

    s.items[0].pin = None;
    assert_eq!(
        assigned(&run(&s)),
        pairs(&[("a", "m-a"), ("b", "m-b"), ("c", "m-a")])
    );
}

#[test]
fn an_item_a_machine_cannot_take_uses_no_place_and_the_next_is_tried() {
    let mut s = simple(&["a", "b", "c"], vec![machine("m-a", 0)]);
    s.items[0].pin = Some("m-b".into());
    s.machines.push(machine("m-b", 0));
    s.machines[1].fresh = false;
    let d = run(&s);
    assert_eq!(assigned(&d), pairs(&[("b", "m-a")]));
    assert_eq!(reason(&d, "a"), Some(Reason::PinnedSilent));
    assert_eq!(reason(&d, "c"), Some(Reason::NoRoom));
}

#[test]
fn a_list_holds_the_free_rooms_and_one_more_for_each_machine_and_kind() {
    let ids = ["a", "b", "c", "d", "e"];
    let s = simple(&ids, vec![machine("m-a", 1), machine("m-b", 0)]);
    let d = run(&s);
    assert_eq!(
        assigned(&d),
        pairs(&[("a", "m-a"), ("b", "m-a"), ("c", "m-b")])
    );
    // Said again with the same facts, nothing changes.
    assert!(run(&applied(&s, &d)).bodies.is_empty());
}

#[test]
fn a_silent_pin_raises_one_notice_with_the_unpin_command_and_a_full_one_none() {
    let mut s = simple(&["a", "b"], vec![machine("m-a", 0)]);
    s.items[0].pin = Some("m-b".into());
    s.items[0].claims = vec![claim("a", "m-b")];
    s.items[1].pin = Some("m-a".into());
    s.phases.push(Phase {
        key: PhaseKey {
            artifact: "other".into(),
            ..s.phases[0].key.clone()
        },
        ..s.phases[0].clone()
    });
    let d = run(&s);
    assert_eq!(d.notices.len(), 1);
    assert!(d.notices[0].text.contains("fgos backlog set a --no-host"));
    assert_eq!(assigned(&d), pairs(&[("b", "m-a")]));

    // Claimed there with nothing left to start: it waits all the same, and the pin may sit on a plan.
    let mut claimed = s.clone();
    claimed.phases.retain(|p| p.key.item == "b");
    claimed.items[0].pin_on = Some("plan:x".into());
    let d = run(&claimed);
    assert_eq!(d.notices.len(), 1);
    assert!(d.notices[0]
        .text
        .contains("fgos backlog set plan:x --no-host"));

    s.phases.retain(|p| p.key.item == "b");
    s.items[0] = item("z");
    s.ledger
        .entries
        .push(entry("e", s.phases[0].key.clone(), "m-a", Status::Next));
    s.items.push(Item {
        pin: Some("m-a".into()),
        ..item("c")
    });
    s.phases.push(phase("c", PLAN));
    let d = run(&s);
    assert!(d.notices.is_empty());
    assert_eq!(reason(&d, "c"), Some(Reason::PinnedFull));
}

#[test]
fn a_next_entry_may_move_and_a_running_or_paused_one_never_does() {
    let mut s = simple(&["a", "b", "c"], vec![machine("m-a", 0), machine("m-b", 4)]);
    s.items[0].pin = Some("m-b".into());
    s.items[1].pin = Some("m-b".into());
    s.items[2].hint = Some("m-b".into());
    for (i, status) in [(0, Status::Running), (1, Status::Paused), (2, Status::Next)] {
        s.ledger.entries.push(entry(
            &format!("e{i}"),
            s.phases[i].key.clone(),
            "m-a",
            status,
        ));
    }
    // The paused one still waits, so it is not told to resume.
    s.ledger.waits.push(ledger::Wait {
        wait: "w".into(),
        item: "b".into(),
        on: "elsewhere".into(),
        condition: ledger::Condition::Released,
    });
    let d = run(&s);
    let [Body::Directed(moved)] = d.bodies.as_slice() else {
        panic!("one move: {:?}", d.bodies)
    };
    assert_eq!(
        (moved.entry.as_str(), moved.machine.as_deref()),
        ("e2", Some("m-b"))
    );
}

#[test]
fn a_next_entry_that_may_no_longer_start_is_cancelled_unless_its_machine_holds_the_claim() {
    let mut s = simple(&["a", "b"], vec![machine("m-a", 2)]);
    let first = run(&s);
    s = applied(&s, &first);
    s.items[0].approved = false;
    s.items[1].approved = false;
    s.items[1].claims = vec![claim("b", "m-a")];
    let d = run(&s);
    let [Body::Report(cancelled)] = d.bodies.as_slice() else {
        panic!("one cancel: {:?}", d.bodies)
    };
    assert_eq!(cancelled.phase.item, "a");
    assert_eq!(cancelled.status, ledger::Reported::Failed);
    assert_eq!(cancelled.reason, Some(ledger::FailReason::Cancelled));
}

#[test]
fn each_fixed_rule_refuses_with_its_own_reason() {
    let ids = [
        "rounds", "claimed", "triage", "approve", "depends", "silent",
    ];
    let mut s = simple(&ids, vec![machine("m-a", 9)]);
    s.phases[0].rounds_left = false;
    s.items[1].claims = vec![claim("claimed", "m-b")];
    s.items[2].triaged = false;
    s.items[3].approved = false;
    s.items[4].blocked_by = vec!["x".into()];
    s.items[5].pin = Some("unknown".into());
    s.items.push(item("nowhere"));
    let d = run(&s);
    assert!(d.bodies.is_empty());
    let codes: Vec<&str> = ids
        .iter()
        .chain(&["nowhere"])
        .map(|id| reason(&d, id).unwrap().code())
        .collect();
    assert_eq!(
        codes,
        [
            "rounds-used-up",
            "claimed-elsewhere",
            "not-triaged",
            "not-approved",
            "depends-on-open",
            "pinned-silent",
            "no-phase",
        ]
    );
}

#[test]
fn only_the_seat_holder_writes() {
    let mut s = simple(&["a"], vec![machine("m-a", 1)]);
    s.seat.holder = Some("m-b".into());
    assert!(run(&s).bodies.is_empty());
    s.seat.holder = None;
    assert!(run(&s).bodies.is_empty());
}

#[test]
fn equal_value_goes_to_the_item_nearer_its_end_and_unknown_distance_is_not_near() {
    let mut s = simple(
        &["far", "unknown", "near", "worth"],
        vec![machine("m-a", 9)],
    );
    s.phases[0].hops_left = 4;
    s.phases[1].hops_left = 0;
    s.phases[2].hops_left = 1;
    s.items[3].value_class = 1;
    s.phases[3].hops_left = 1;
    let order: Vec<String> = assigned(&run(&s)).into_iter().map(|a| a.0).collect();
    assert_eq!(order, ["near", "far", "unknown", "worth"]);
}

#[test]
fn input_order_outside_the_value_order_changes_nothing() {
    let mut s = simple(&["a", "b", "c"], vec![machine("m-a", 1), machine("m-b", 1)]);
    s.ledger
        .entries
        .push(entry("e", s.phases[2].key.clone(), "m-b", Status::Next));
    let d = run(&s);
    s.phases.reverse();
    s.machines.reverse();
    assert_eq!(run(&s), d);
}

fn source(dir: &str) -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut files: Vec<PathBuf> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| (p.clone(), fs::read_to_string(p).unwrap()))
        .collect()
}

/// The core's own modules: the allocator and the ledger fold.
fn core_modules() -> Vec<(PathBuf, String)> {
    let mut modules = source("src/allocator");
    let ledger = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ledger.rs");
    modules.push((ledger.clone(), fs::read_to_string(ledger).unwrap()));
    modules
}

#[test]
fn the_core_reaches_no_file_process_clock_git_or_store() {
    let forbidden = [
        "std::fs",
        "std::process",
        "std::time",
        "std::{",
        "fgos_git",
        "fgos_store",
    ];
    for (path, text) in core_modules() {
        for name in forbidden {
            assert!(!text.contains(name), "{} names {name}", path.display());
        }
    }
}

/// The ids declared by the workflow files under `dir`.
fn workflow_ids(dir: &str) -> Vec<String> {
    source(dir)
        .into_iter()
        .filter_map(|(_, text)| {
            text.lines()
                .find_map(|l| l.strip_prefix("id: "))
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn the_core_names_no_coding_workflow() {
    let ids = workflow_ids("../../../domains/coding/workflows");
    assert!(ids.len() > 3);
    for (path, text) in core_modules() {
        for id in &ids {
            assert!(!text.contains(id), "{} names {id}", path.display());
        }
    }
}

#[test]
fn a_domain_with_its_own_chain_is_placed_with_no_code_of_its_own() {
    let ids = workflow_ids("../../workflow/rust/tests/fixtures/domains/sample/workflows");
    assert!(ids.len() > 3);
    let names: Vec<String> = (0..ids.len()).map(|i| format!("item-{i:02}")).collect();
    let s = snapshot(
        names.iter().map(|id| item(id)).collect(),
        names.iter().zip(&ids).map(|(i, w)| phase(i, w)).collect(),
        vec![machine("m-a", 99)],
    );
    assert_eq!(assigned(&run(&s)).len(), ids.len());
}

/// A small fixed generator, so a failing snapshot can be made again from its seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
    fn one_in(&mut self, sides: u64) -> bool {
        self.roll(sides) == 0
    }
}

pub fn generated(seed: u64) -> Snapshot {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let machines: Vec<Machine> = ["m-a", "m-b", "m-c"]
        .iter()
        .map(|id| Machine {
            fresh: !dice.one_in(5),
            rooms: rooms(&[
                (RoomKind::Worker, dice.roll(3) as u32),
                (RoomKind::Planner, dice.roll(3) as u32),
                (RoomKind::Session, dice.roll(3) as u32),
                (RoomKind::Lead, dice.roll(2) as u32),
                (RoomKind::FastLead, dice.roll(2) as u32),
            ]),
            planners_and_leads: dice.roll(3) as u32,
            ..machine(id, 0)
        })
        .collect();
    let mut s = snapshot(Vec::new(), Vec::new(), machines);
    let kinds = [
        RoomKind::Worker,
        RoomKind::Planner,
        RoomKind::Session,
        RoomKind::Lead,
        RoomKind::FastLead,
    ];
    for n in 0..4 + dice.roll(20) {
        let id = format!("p-{n:02}");
        let mut it = item(&id);
        it.value_class = (n / 3) as u32;
        it.triaged = !dice.one_in(6);
        it.approved = !dice.one_in(6);
        if dice.one_in(6) {
            it.blocked_by = vec!["x".into()];
        }
        if dice.one_in(4) {
            it.pin = Some(["m-a", "m-b", "gone"][dice.roll(3) as usize].into());
        }
        if dice.one_in(4) {
            it.hint = Some(["m-a", "m-b", "m-c"][dice.roll(3) as usize].into());
        }
        if dice.one_in(8) {
            it.claims = vec![claim(&id, "m-c")];
        }
        let workflow = ["case/one", "case/two", "case/three"][dice.roll(3) as usize];
        let mut ph = phase(&id, workflow);
        ph.room = kinds[dice.roll(5) as usize];
        ph.person = [
            None,
            None,
            Some(WithPerson::During),
            Some(WithPerson::After),
        ][dice.roll(4) as usize];
        ph.may_reach_person = ph.person == Some(WithPerson::After) || dice.one_in(4);
        ph.hops_left = dice.roll(4) as u32;
        ph.rounds_left = !dice.one_in(6);
        if dice.one_in(3) {
            ph.next = vec!["case/two".into()];
        }
        s.items.push(it);
        s.phases.push(ph);
    }
    if dice.one_in(3) {
        s.ledger.holds.push(ledger::Hold {
            hold: "h".into(),
            scope: match dice.roll(4) {
                0 => ledger::HoldScope::NeedsPerson,
                1 => ledger::HoldScope::Machine("m-a".into()),
                2 => ledger::HoldScope::Workflow("case/one".into()),
                _ => ledger::HoldScope::Item("p-01".into()),
            },
            level: ledger::HoldLevel::NoNew,
            reason: "why".into(),
            until: None,
            by: None,
            since: None,
        });
    }
    s
}

/// No decision may break a pin, a hold, an approval, a claim, a dependency, the rounds or a limit of what runs.
pub fn assert_within_the_rules(s: &Snapshot, d: &Decisions, seed: u64) {
    let mut per_room: BTreeMap<(&str, RoomKind), u32> = BTreeMap::new();
    let mut with_person = 0;
    let mut seen = BTreeSet::new();
    for body in &d.bodies {
        let Body::Assigned(a) = body else { continue };
        let it = s.items.iter().find(|i| i.id == a.phase.item).unwrap();
        let ph = s.phases.iter().find(|p| p.key == a.phase).unwrap();
        let m = s.machines.iter().find(|m| m.id == a.machine).unwrap();
        assert!(seen.insert(a.phase.clone()), "seed {seed}: twice");
        assert!(it.triaged && it.approved, "seed {seed}: not let through");
        assert!(it.blocked_by.is_empty(), "seed {seed}: blocked");
        assert!(it.claims.is_empty(), "seed {seed}: claimed");
        assert!(ph.rounds_left, "seed {seed}: no rounds");
        assert!(m.fresh, "seed {seed}: silent machine");
        assert!(
            it.pin.as_ref().is_none_or(|p| *p == a.machine),
            "seed {seed}: pin broken"
        );
        for hold in &s.ledger.holds {
            let covers = match &hold.scope {
                ledger::HoldScope::NeedsPerson => ph.person.is_some() || ph.may_reach_person,
                ledger::HoldScope::Machine(id) => *id == a.machine,
                ledger::HoldScope::Workflow(w) => *w == ph.key.workflow,
                ledger::HoldScope::Item(id) => *id == it.id,
                _ => true,
            };
            assert!(!covers, "seed {seed}: held");
        }
        *per_room.entry((m.id.as_str(), ph.room)).or_default() += 1;
        with_person += u32::from(ph.person == Some(WithPerson::During));
    }
    assert!(
        with_person <= s.limits.person_running,
        "seed {seed}: person"
    );
    for m in &s.machines {
        let listed = |kind| per_room.get(&(m.id.as_str(), kind)).copied().unwrap_or(0);
        let room = |kind| m.rooms.as_ref().unwrap()[&kind];
        for kind in [RoomKind::Worker, RoomKind::Planner, RoomKind::Session] {
            assert!(listed(kind) <= room(kind) + 1, "seed {seed}: {kind:?} list");
        }
        let reserve = room(RoomKind::FastLead).min(s.limits.fast_lane_leads);
        let leads = listed(RoomKind::Lead) + listed(RoomKind::FastLead).saturating_sub(reserve);
        assert!(leads <= room(RoomKind::Lead) + 1, "seed {seed}: lead list");
        if listed(RoomKind::Planner) > 0 {
            assert!(
                m.planners_and_leads + listed(RoomKind::Planner) <= 2,
                "seed {seed}: planner cap"
            );
        }
    }
}

#[test]
fn no_generated_snapshot_breaks_a_rule_and_each_settles_in_one_run() {
    let mut decided = 0;
    for seed in 0..2000 {
        let s = generated(seed);
        let d = run(&s);
        assert_within_the_rules(&s, &d, seed);
        decided += assigned(&d).len();
        let after = run(&applied(&s, &d));
        assert!(
            after.bodies.is_empty(),
            "seed {seed}: a second run on the same facts changed {:?}",
            after.bodies
        );
        let mut shuffled = s.clone();
        shuffled.phases.reverse();
        shuffled.machines.rotate_left(1);
        assert_eq!(run(&shuffled), d, "seed {seed}: input order");
    }
    assert!(decided > 2000, "the generator places work: {decided}");
}

#[test]
fn no_discovery_or_shaping_is_listed_beside_a_machine_that_states_no_rooms() {
    let open = |workflow: &str| Phase {
        key: PhaseKey {
            item: "a".into(),
            workflow: workflow.into(),
            artifact: "discussion:ds-a".into(),
        },
        room: RoomKind::Session,
        ..phase("a", workflow)
    };
    let listing = |other: Option<Machine>| {
        let mut this = machine("m-a", 2);
        this.rooms = rooms(&[(RoomKind::Session, 2)]);
        let mut machines = vec![this];
        machines.extend(other);
        run(&snapshot(vec![item("a")], vec![open(PLAN)], machines))
    };
    assert_eq!(assigned(&listing(None)), pairs(&[("a", "m-a")]));
    let mut older = machine("m-b", 0);
    older.rooms = None;
    let beside = listing(Some(older));
    assert!(assigned(&beside).is_empty());
    assert_eq!(reason(&beside, "a"), Some(Reason::OlderMachine));
}

#[test]
fn either_machine_in_the_seat_given_the_same_facts_lists_the_same() {
    let ids = ["a", "b", "c", "d", "e"];
    let mut mine = snapshot(
        ids.iter().map(|id| item(id)).collect(),
        ids.iter().map(|id| phase(id, PLAN)).collect(),
        vec![machine("m-a", 1), machine("m-b", 2)],
    );
    mine.items[3].pin = Some("m-a".into());
    mine.items[4].hint = Some("m-b".into());
    // The other machine's own look at them: it decides, and reads what has no order of its own the other way round.
    let mut theirs = mine.clone();
    theirs.machine = "m-b".into();
    theirs.seat.holder = Some("m-b".into());
    theirs.phases.reverse();
    theirs.machines.reverse();
    let listed = |s| {
        run(&s)
            .bodies
            .iter()
            .filter_map(|b| match b {
                Body::Assigned(a) => Some((a.entry.clone(), a.machine.clone())),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let list = listed(mine);
    assert_eq!(list.len(), ids.len(), "{list:?}");
    assert_eq!(listed(theirs), list);
}

//! Waits, giving up room and circles, on snapshots alone; the last test drives them over a simulated clock.

use std::collections::{BTreeMap, BTreeSet};

use fgos_supervision::allocator::pause::{next, Head, Step};
use fgos_supervision::allocator::snapshot::{
    HeavyQueue, Machine, PersonLoad, Phase, RoomKind, Snapshot, WithPerson,
};
use fgos_supervision::allocator::waits::{edges, never_ending, waiting_on_purpose, Why};
use fgos_supervision::allocator::Decisions;
use fgos_supervision::ledger::{
    Action, Body, Condition, Directive, FailReason, Hold, HoldLevel, HoldScope, Status, Wait,
};

use crate::allocator::{
    applied, assigned, claim, entry, item, machine, pairs, phase, rooms, run, snapshot, PLAN,
};

fn lead(id: &str) -> Phase {
    Phase {
        room: RoomKind::Lead,
        ..phase(id, PLAN)
    }
}

fn leads(id: &str, free: u32) -> Machine {
    Machine {
        rooms: rooms(&[(RoomKind::Lead, free)]),
        ..machine(id, 0)
    }
}

fn case(ids: &[&str], machines: Vec<Machine>) -> Snapshot {
    snapshot(
        ids.iter().map(|id| item(id)).collect(),
        ids.iter().map(|id| lead(id)).collect(),
        machines,
    )
}

fn enter(s: &mut Snapshot, id: &str, machine: &str, status: Status) {
    let key = s
        .phases
        .iter()
        .find(|p| p.key.item == id)
        .unwrap()
        .key
        .clone();
    s.ledger
        .entries
        .push(entry(&format!("e-{id}"), key, machine, status));
}

fn wait(s: &mut Snapshot, item: &str, on: &str) {
    s.ledger.waits.push(Wait {
        wait: format!("{item}>{on}"),
        item: item.into(),
        on: on.into(),
        condition: Condition::OnMain,
    });
}

fn direct(s: &mut Snapshot, id: &str, action: Action) {
    for e in s.ledger.entries.iter_mut().filter(|e| e.phase.item == id) {
        e.directed = Some(Directive { action, step: 1 });
    }
}

/// The pauses and resumes of a run, as (entry, action).
fn directions(d: &Decisions) -> Vec<(String, Action)> {
    d.bodies
        .iter()
        .filter_map(|b| match b {
            Body::Directed(x) if x.action != Action::Move => Some((x.entry.clone(), x.action)),
            _ => None,
        })
        .collect()
}

fn told(list: &[(&str, Action)]) -> Vec<(String, Action)> {
    list.iter().map(|(e, a)| (e.to_string(), *a)).collect()
}

fn notice_keys(d: &Decisions) -> Vec<&str> {
    d.notices.iter().map(|n| n.key.as_str()).collect()
}

#[test]
fn a_waited_for_item_is_listed_ahead_of_every_other_unstarted_one() {
    let mut s = case(&["a", "fast", "needed", "waiter"], vec![leads("m-a", 9)]);
    s.phases[1].room = RoomKind::FastLead;
    enter(&mut s, "waiter", "m-a", Status::Running);
    wait(&mut s, "waiter", "needed");
    assert_eq!(assigned(&run(&s))[0].0, "needed");
}

#[test]
fn a_waited_for_item_that_cannot_start_says_what_it_lacks_once_for_each_lack() {
    let mut s = case(&["needed", "waiter"], vec![leads("m-a", 9)]);
    enter(&mut s, "waiter", "m-a", Status::Running);
    wait(&mut s, "waiter", "needed");
    s.items[0].approved = false;
    let d = run(&s);
    assert!(assigned(&d).is_empty());
    assert_eq!(notice_keys(&d), ["awaited-lacks:needed:not-approved"]);
    assert!(d.notices[0].text.contains("waiter"));
    assert_eq!(notice_keys(&run(&applied(&s, &d))), notice_keys(&d));

    s.items[0].approved = true;
    s.phases.retain(|p| p.key.item == "waiter");
    assert_eq!(notice_keys(&run(&s)), ["awaited-lacks:needed:no-phase"]);

    s.items.retain(|i| i.id == "waiter");
    assert_eq!(notice_keys(&run(&s)), ["awaited-lacks:needed:not-open"]);
}

#[test]
fn out_of_room_a_waiting_entry_gives_its_room_to_the_item_it_waits_for_and_only_once() {
    let mut s = case(
        &["needed", "other", "waiter", "second"],
        vec![leads("m-a", 0)],
    );
    enter(&mut s, "other", "m-a", Status::Running);
    enter(&mut s, "waiter", "m-a", Status::Running);
    wait(&mut s, "waiter", "needed");
    s.phases.retain(|p| p.key.item != "second");
    let second = lead("second");
    let d = run(&s);
    assert_eq!(directions(&d), told(&[("e-waiter", Action::Pause)]));
    assert_eq!(assigned(&d), pairs(&[("needed", "m-a")]));

    // Told and not yet paused, then paused with its room not yet published: nothing more is taken.
    direct(&mut s, "waiter", Action::Pause);
    for body in &d.bodies {
        if let Body::Assigned(a) = body {
            s.ledger
                .entries
                .push(entry(&a.entry, a.phase.clone(), &a.machine, Status::Next));
        }
    }
    assert!(run(&s).bodies.is_empty());
    s.ledger.entries[1].status = Status::Paused;
    s.ledger.entries[1].at += 60;
    assert!(run(&s).bodies.is_empty());

    // Something else started in the room that was given: the need is back, and another waiter gives.
    s.phases.push(second);
    enter(&mut s, "second", "m-a", Status::Running);
    assert!(run(&s).bodies.is_empty(), "nothing waits on `second` yet");
    wait(&mut s, "second", "needed");
    assert!(run(&s).bodies.is_empty(), "started before the pause");
    s.ledger.entries.last_mut().unwrap().at += 60;
    assert_eq!(directions(&run(&s)), told(&[("e-second", Action::Pause)]));
}

// Why the test above does not prove it: each of its entries is a session of its own.
#[test]
fn the_entries_of_one_head_give_its_one_room_once() {
    let mut s = case(
        &["n1", "n2", "n3", "waiter", "second", "third"],
        vec![leads("m-a", 0)],
    );
    for (id, on) in [("waiter", "n1"), ("second", "n2"), ("third", "n3")] {
        enter(&mut s, id, "m-a", Status::Running);
        wait(&mut s, id, on);
        let at = s.items.iter().position(|i| i.id == id).unwrap();
        let mut held = claim(&s.phases[at].key.artifact, "m-a");
        held.claim.id = id.into();
        held.holder = Some("head:shaper-t-x".into());
        s.ledger.entries.last_mut().unwrap().claim = Some(held.claim.clone());
        s.items[at].claims.push(held);
    }
    // One start in the room the head gives and one listed ahead.
    let d = run(&s);
    assert_eq!(directions(&d), told(&[("e-waiter", Action::Pause)]));
    assert_eq!(assigned(&d), pairs(&[("n1", "m-a"), ("n2", "m-a")]));

    // A later run, with one entry of the head told to pause, then paused: its siblings give nothing.
    direct(&mut s, "waiter", Action::Pause);
    assert_eq!(directions(&run(&s)), told(&[]));
    s.ledger.entries[0].status = Status::Paused;
    assert_eq!(directions(&run(&s)), told(&[]));
}

#[test]
fn nothing_is_paused_with_room_left_or_when_the_room_would_help_nobody() {
    let mut s = case(&["needed", "idle", "waiter"], vec![leads("m-a", 1)]);
    enter(&mut s, "idle", "m-a", Status::Running);
    enter(&mut s, "waiter", "m-a", Status::Running);
    wait(&mut s, "waiter", "needed");
    assert!(directions(&run(&s)).is_empty(), "there is room");

    s.machines = vec![leads("m-a", 0)];
    let paused = |s: &Snapshot| !directions(&run(s)).is_empty();
    assert!(paused(&s));

    let mut unable = s.clone();
    unable.items[0].approved = false;
    assert!(!paused(&unable), "the awaited one cannot start anyway");

    let mut pinned = s.clone();
    pinned.machines.push(leads("m-b", 0));
    pinned.items[0].pin = Some("m-b".into());
    assert!(!paused(&pinned), "its room would be on another machine");

    let mut kind = s.clone();
    kind.phases[0].room = RoomKind::Worker;
    assert!(!paused(&kind), "it needs another kind of room");

    let mut person = s.clone();
    person.phases[0].person = Some(WithPerson::During);
    person.projects[0].load = Some(PersonLoad {
        working: 3,
        waiting: 0,
    });
    assert!(!paused(&person), "the person is full");

    let mut unwaited = s.clone();
    unwaited.ledger.waits.clear();
    assert!(!paused(&unwaited), "nothing waits");

    let mut met = s.clone();
    met.conditions.met_waits.insert("waiter>needed".into());
    assert!(!paused(&met), "the wait is over");
}

#[test]
fn a_started_heavy_step_is_not_cut_and_the_one_behind_it_keeps_its_session() {
    let mut s = case(&["first", "needed", "second"], vec![leads("m-a", 0)]);
    enter(&mut s, "first", "m-a", Status::Running);
    enter(&mut s, "second", "m-a", Status::Running);
    wait(&mut s, "first", "needed");
    wait(&mut s, "second", "needed");
    s.conditions.heavy_queues = vec![HeavyQueue {
        machine: "m-a".into(),
        step: "land".into(),
        items: vec!["first".into(), "second".into()],
    }];
    assert!(directions(&run(&s)).is_empty());
    let queued: Vec<_> = edges(&s)
        .into_iter()
        .filter(|e| matches!(e.why, Why::HeavyStep { .. }))
        .map(|e| (e.item, e.on))
        .collect();
    assert_eq!(queued, [("second".to_owned(), "first".to_owned())]);
}

#[test]
fn when_the_wait_ends_the_entry_heads_the_list_of_its_machine() {
    let mut s = case(&["other", "waiter"], vec![leads("m-a", 0)]);
    enter(&mut s, "waiter", "m-a", Status::Paused);
    wait(&mut s, "waiter", "done");
    assert!(directions(&run(&s)).is_empty());

    s.conditions.met_waits.insert("waiter>done".into());
    let d = run(&s);
    assert_eq!(directions(&d), told(&[("e-waiter", Action::Resume)]));
    // It takes the one place of the list, so nothing unstarted is listed there.
    assert!(assigned(&d).is_empty());

    // The ended wait is closed and the direction stands: nothing is said twice, and the place stays taken.
    s.ledger.waits.clear();
    direct(&mut s, "waiter", Action::Resume);
    assert!(run(&s).bodies.is_empty());
}

#[test]
fn a_pause_not_yet_taken_is_withdrawn_when_its_wait_ends() {
    let mut s = case(&["waiter"], vec![leads("m-a", 0)]);
    enter(&mut s, "waiter", "m-a", Status::Running);
    direct(&mut s, "waiter", Action::Pause);
    assert_eq!(directions(&run(&s)), told(&[("e-waiter", Action::Resume)]));
}

#[test]
fn a_standing_pause_hold_keeps_an_entry_paused_and_a_no_new_hold_does_not() {
    let mut s = case(&["a"], vec![leads("m-a", 1)]);
    enter(&mut s, "a", "m-a", Status::Paused);
    for scope in [HoldScope::All, HoldScope::Machine("m-a".into())] {
        s.ledger.holds = vec![Hold {
            hold: "h".into(),
            scope,
            level: HoldLevel::Pause,
            reason: "why".into(),
            until: None,
            by: None,
            since: None,
        }];
        assert!(run(&s).bodies.is_empty());
        s.ledger.holds[0].level = HoldLevel::NoNew;
        assert_eq!(directions(&run(&s)), told(&[("e-a", Action::Resume)]));
    }
}

#[test]
fn a_resumed_entry_is_not_paused_in_the_same_run() {
    // `needed` is waited for and there is no room, yet the pause that is withdrawn is not said again.
    let mut s = case(&["back", "needed", "full"], vec![leads("m-a", 0)]);
    enter(&mut s, "back", "m-a", Status::Running);
    direct(&mut s, "back", Action::Pause);
    enter(&mut s, "full", "m-a", Status::Paused);
    wait(&mut s, "full", "needed");
    let d = run(&s);
    assert_eq!(directions(&d), told(&[("e-back", Action::Resume)]));
}

#[test]
fn a_resume_with_no_room_takes_it_from_what_waits_for_the_resumed_item() {
    let mut s = case(&["back", "waiter"], vec![leads("m-a", 0)]);
    enter(&mut s, "back", "m-a", Status::Paused);
    enter(&mut s, "waiter", "m-a", Status::Running);
    wait(&mut s, "waiter", "back");
    let d = run(&s);
    assert_eq!(
        directions(&d),
        told(&[("e-back", Action::Resume), ("e-waiter", Action::Pause)])
    );
}

#[test]
fn a_circle_is_raised_once_with_its_items_and_takes_no_room() {
    let mut s = case(&["a", "b", "c"], vec![leads("m-a", 0)]);
    enter(&mut s, "a", "m-a", Status::Running);
    enter(&mut s, "c", "m-a", Status::Running);
    wait(&mut s, "a", "b");
    wait(&mut s, "c", "a");
    let cycles = |d: &Decisions| -> Vec<String> {
        let keys = notice_keys(d).into_iter();
        keys.filter(|k| k.starts_with("cycle:"))
            .map(str::to_owned)
            .collect()
    };
    let mut by_wait = s.clone();
    wait(&mut by_wait, "b", "a");
    let d = run(&by_wait);
    assert_eq!(cycles(&d), ["cycle:a,b"]);
    assert!(directions(&d).is_empty());
    // Only a wait inside the circle never ends by itself: `c` waits behind it.
    assert_eq!(endless(&by_wait, &[]), ["a", "b"]);

    // `dependsOn` closes a circle too, and is never a wait of the graph.
    s.items[1].blocked_by = vec!["a".into()];
    assert_eq!(cycles(&run(&s)), ["cycle:a,b"]);
    assert!(edges(&s).iter().all(|e| e.item != "b"));
    assert_eq!(endless(&s, &[("b", "a")]), ["a"]);
}

// The circle test above judges every wait; this one owns who is left alone when the waits cannot be judged.
#[test]
fn a_holder_on_an_endless_wait_is_tended_and_every_waiting_one_is_left_alone_when_nothing_judges_the_waits(
) {
    let mut s = case(&["a", "b", "c"], vec![leads("m-a", 3)]);
    wait(&mut s, "a", "b");
    wait(&mut s, "b", "a");
    wait(&mut s, "c", "a");
    let waiting = [("a", "lead:a"), ("b", "lead:b"), ("c", "lead:c")];
    let on_purpose = |judged| {
        waiting_on_purpose(
            &waiting,
            &s.ledger.entries,
            &s.ledger.waits,
            judged,
            &BTreeMap::new(),
        )
    };
    assert_eq!(on_purpose(Some(&s.conditions)), ["lead:c"]);
    assert_eq!(on_purpose(None), ["lead:a", "lead:b", "lead:c"]);
}

fn endless(s: &Snapshot, depends_on: &[(&str, &str)]) -> Vec<String> {
    let depends_on: BTreeMap<String, Vec<String>> = depends_on
        .iter()
        .map(|(item, on)| (item.to_string(), vec![on.to_string()]))
        .collect();
    never_ending(
        &s.ledger.entries,
        &s.ledger.waits,
        &s.conditions,
        &depends_on,
    )
    .into_iter()
    .collect()
}

#[test]
fn a_wait_on_a_failed_item_stays_and_is_raised() {
    let mut s = case(&["needed", "waiter"], vec![leads("m-a", 9)]);
    enter(&mut s, "waiter", "m-a", Status::Running);
    enter(&mut s, "needed", "m-a", Status::Failed);
    s.ledger.entries[1].reason = Some(FailReason::Error);
    wait(&mut s, "waiter", "needed");
    s.phases[0].rounds_left = false;
    let d = run(&s);
    assert!(notice_keys(&d).contains(&"wait-failed:waiter>needed"));
    assert!(!d.bodies.iter().any(|b| matches!(b, Body::WaitEnded(_))));
    assert_eq!(endless(&s, &[]), ["waiter"]);
    s.ledger.entries[1].status = Status::Running;
    assert!(endless(&s, &[]).is_empty());
}

/// A project whose machines do what the decisions say, one tick at a time.
struct World {
    s: Snapshot,
    lead_rooms: BTreeMap<String, u32>,
    /// Ticks of work each item still needs.
    work: BTreeMap<String, u32>,
    /// What each item waits for once it has done its first tick.
    needs: BTreeMap<String, Vec<String>>,
    done: BTreeSet<String>,
    pauses: usize,
}

impl World {
    fn held(&self, machine: &str) -> u32 {
        self.s
            .ledger
            .entries
            .iter()
            .filter(|e| e.machine == machine && e.status == Status::Running)
            .count() as u32
    }

    fn free(&self, machine: &str) -> u32 {
        self.lead_rooms[machine].saturating_sub(self.held(machine))
    }

    fn decide(&mut self) {
        let free: Vec<u32> = self.s.machines.iter().map(|m| self.free(&m.id)).collect();
        for (m, free) in self.s.machines.iter_mut().zip(free) {
            m.rooms = rooms(&[(RoomKind::Lead, free)]);
        }
        let d = run(&self.s);
        for body in &d.bodies {
            match body {
                Body::Assigned(a) => self.s.ledger.entries.push(entry(
                    &a.entry,
                    a.phase.clone(),
                    &a.machine,
                    Status::Next,
                )),
                Body::Directed(x) => {
                    let e = self
                        .s
                        .ledger
                        .entries
                        .iter_mut()
                        .find(|e| e.entry == x.entry)
                        .unwrap();
                    match x.action {
                        Action::Move => e.machine = x.machine.clone().unwrap(),
                        action => {
                            let (machine, entry) = (e.machine.clone(), e.entry.clone());
                            if action == Action::Pause {
                                self.pauses += 1;
                                assert_eq!(self.free(&machine), 0, "a pause with room free");
                            }
                            let e = self.s.ledger.entries.iter_mut().find(|e| e.entry == entry);
                            e.unwrap().directed = Some(Directive {
                                action,
                                step: x.step,
                            });
                        }
                    }
                }
                Body::Report(r) => self.s.ledger.entries.retain(|e| e.entry != r.entry),
                Body::PlaceRequested(_) => {}
                other => panic!("not decided by the allocator: {other:?}"),
            }
        }
        self.s.next_step += 1;
    }

    fn set(&mut self, at: usize, status: Status) {
        self.s.ledger.entries[at].status = status;
        self.s.ledger.entries[at].at = self.s.taken_at;
    }

    fn act(&mut self) {
        // Told to pause or resume, then finish what runs, then start what is listed.
        for i in 0..self.s.ledger.entries.len() {
            let e = &self.s.ledger.entries[i];
            let (status, machine) = (e.status, e.machine.clone());
            let action = e.directed.as_ref().map(|d| d.action);
            if status == Status::Running && action == Some(Action::Pause) {
                self.set(i, Status::Paused);
            } else if status == Status::Paused
                && action == Some(Action::Resume)
                && self.free(&machine) > 0
            {
                self.set(i, Status::Running);
            }
        }
        let mut finished = Vec::new();
        for e in self.s.ledger.entries.clone() {
            if e.status != Status::Running {
                continue;
            }
            let id = &e.phase.item;
            let blocked = self.s.ledger.waits.iter().any(|w| w.item == *id);
            if !blocked {
                let left = self.work.get_mut(id).unwrap();
                *left -= 1;
                if *left == 0 {
                    finished.push(id.clone());
                } else if let Some(needs) = self.needs.remove(id) {
                    for on in needs {
                        if !self.done.contains(&on) {
                            wait(&mut self.s, id, &on);
                        }
                    }
                }
            }
        }
        for id in finished {
            self.s.ledger.entries.retain(|e| e.phase.item != id);
            self.s.items.retain(|i| i.id != id);
            self.s.phases.retain(|p| p.key.item != id);
            self.s.ledger.waits.retain(|w| w.on != id && w.item != id);
            self.done.insert(id);
        }
        for i in 0..self.s.ledger.entries.len() {
            let e = &self.s.ledger.entries[i];
            if e.status == Status::Next && self.free(&e.machine) > 0 {
                self.set(i, Status::Running);
            }
        }
    }
}

#[test]
fn over_a_simulated_clock_every_waiting_item_runs_again_and_finishes() {
    let mut pauses = 0;
    for seed in 0u64..300 {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut roll = move |sides: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % sides
        };
        let count = 3 + roll(6) as usize;
        let ids: Vec<String> = (0..count).map(|i| format!("p-{i}")).collect();
        let names: Vec<&str> = ids.iter().map(String::as_str).collect();
        let machines = vec![
            leads("m-a", 1 + roll(2) as u32),
            leads("m-b", roll(2) as u32),
        ];
        let lead_rooms = machines
            .iter()
            .map(|m| (m.id.clone(), m.rooms.as_ref().unwrap()[&RoomKind::Lead]))
            .collect();
        // A wait only ever points at a later item, so there is no circle.
        let mut needs: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for i in 0..count - 1 {
            if roll(2) == 0 {
                let on = i + 1 + roll((count - i - 1) as u64) as usize;
                needs
                    .entry(ids[i].clone())
                    .or_default()
                    .push(ids[on].clone());
            }
        }
        let mut world = World {
            s: case(&names, machines),
            lead_rooms,
            work: ids
                .iter()
                .map(|id| (id.clone(), 2 + roll(3) as u32))
                .collect(),
            needs,
            done: BTreeSet::new(),
            pauses: 0,
        };
        for _ in 0..200 {
            world.decide();
            world.act();
            world.s.taken_at += 60;
            if world.done.len() == count {
                break;
            }
        }
        assert_eq!(
            world.done.len(),
            count,
            "seed {seed}: stuck with {:?} and {:?}",
            world.s.ledger.entries,
            world.s.ledger.waits
        );
        pauses += world.pauses;
    }
    assert!(pauses > 50, "the runs do give up room: {pauses}");
}

#[test]
fn a_discovery_finishes_and_is_never_told_to_pause() {
    let mut s = case(&["needed", "waiter"], vec![leads("m-a", 0)]);
    enter(&mut s, "waiter", "m-a", Status::Running);
    wait(&mut s, "waiter", "needed");
    s.phases[1].room = RoomKind::Worker;
    assert!(directions(&run(&s)).is_empty());
}

#[test]
fn a_head_is_asked_once_slept_only_when_idle_and_woken_when_told_to_go_on() {
    use Action::{Pause, Resume};
    use Head::{Busy, Gone, Idle};
    use Status::{Paused, Running};
    use Step::{AskToStop, GoOn, SayPaused, SayRunning, Sleep, Wake};
    let table: &[(Status, Action, Head, bool, &[Step])] = &[
        (Running, Pause, Idle, false, &[AskToStop]),
        (Running, Pause, Busy, false, &[AskToStop]),
        // A head that does not stop stays running.
        (Running, Pause, Busy, true, &[]),
        (Running, Pause, Idle, true, &[Sleep, SayPaused]),
        // A machine that restarted between the direction and the sleep has no head to ask.
        (Running, Pause, Gone, false, &[SayPaused]),
        // The wait ended before the head slept: go on, or start again if it left.
        (Running, Resume, Busy, true, &[GoOn]),
        (Running, Resume, Gone, true, &[Wake]),
        (Running, Resume, Idle, false, &[]),
        (Paused, Resume, Gone, false, &[Wake, SayRunning]),
        (Paused, Resume, Idle, false, &[SayRunning]),
        (Paused, Pause, Gone, false, &[]),
    ];
    for (status, action, head, asked, steps) in table {
        assert_eq!(
            next(*status, *action, *head, *asked),
            *steps,
            "{status:?} {action:?} {head:?} {asked}"
        );
    }
}

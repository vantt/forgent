//! Behaviour of a window ledger over the in-memory window place: what may be deleted, and what every clone ends with.
use crate::common::note;
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    memory::{ManualClock, MemoryLock, MemoryStorage, MemoryWindow, SeededRandom},
    order::Positions,
    ports::{ledger::Ledger, local::LocalStorage, window::WindowPlace},
    state::{FoldRule, Row, Rows},
    store::{Ports, Store},
    window::WindowPassed,
};
use std::collections::BTreeSet;

const DAY: u64 = 86_400_000;

fn w() -> LedgerId {
    LedgerId::parse("project:w").unwrap()
}

/// One row per note: a union, so the same events give the same rows in any order.
struct Set(LedgerId);
impl FoldRule for Set {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        "set"
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        rows.put(Row {
            key: event.payload["note"].as_str().unwrap_or("").to_owned(),
            value: 1.into(),
            fields: Default::default(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn fgos_store_core::floor::MergeRule> {
        Some(self)
    }
}
impl fgos_store_core::floor::MergeRule for Set {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
}

struct Clone {
    store: Store,
    place: MemoryWindow,
    storage: MemoryStorage,
    clock: ManualClock,
}

/// A clone on `machine` whose clock is the given one, over the far side of `far`.
fn clone(
    far: &MemoryWindow,
    machine: &str,
    seed: u64,
    (days, period): (u32, u32),
    ruled: bool,
) -> Clone {
    let mut declarations = Declarations::new();
    declarations
        .add_document(&format!(
            r#"{{"v":1,"types":[{{"type":"sample.noted","domain":"sample","schemaVersion":1,"sealOnWrite":false}}],
            "ledgers":[{{"ledger":"project:w","durable":"git-window","keep":{days},"period":{period},
            "state":"mergeable","folds":[{{"name":"set","ruleVersion":1}}]}},
            {{"ledger":"project:other","durable":"none"}}]}}"#
        ))
        .unwrap();
    let (storage, clock) = (MemoryStorage::new(), ManualClock::default());
    let ports = Ports {
        local: Box::new(storage.clone()),
        lock: Box::new(MemoryLock::default()),
        clock: Box::new(clock.clone()),
        random: Box::new(SeededRandom::new(seed)),
    };
    let rules: Vec<Box<dyn FoldRule>> = if ruled {
        vec![Box::new(Set(w()))]
    } else {
        Vec::new()
    };
    Clone {
        store: Store::open_for_writing(
            ports,
            declarations,
            rules,
            "w",
            Box::new(|t: &str| t.to_owned()),
        )
        .unwrap(),
        place: far.client(machine),
        storage,
        clock,
    }
}

impl Clone {
    fn write(&mut self, text: &str) {
        self.store
            .ledger(&w())
            .unwrap()
            .append(&[note(text)])
            .unwrap();
    }
    fn day(&mut self, day: u64) {
        let now = self.clock_day();
        self.clock.advance((day - now) * DAY);
    }
    fn clock_day(&self) -> u64 {
        use fgos_store_core::ports::clock::Clock;
        self.clock.millis() / DAY
    }
    fn pass(&mut self) -> WindowPassed {
        self.store.window_pass(&w(), &mut self.place, true).unwrap()
    }
    fn state(&mut self) -> BTreeSet<String> {
        let mut ledger = self.store.ledger(&w()).unwrap();
        let state = ledger.state("set").unwrap();
        state.rows.into_iter().map(|row| row.key).collect()
    }
    fn all(&self) -> Vec<Envelope> {
        self.store.outgoing(&Positions::new()).unwrap()
    }
    fn prune_all(&mut self) -> usize {
        self.store.prune(&w(), "2100-01-01T00:00:00.000Z").unwrap()
    }
}

fn set(notes: &[&str]) -> BTreeSet<String> {
    notes.iter().map(|n| (*n).to_owned()).collect()
}

const WEEK: (u32, u32) = (7, 7);

#[test]
fn an_old_ref_goes_only_after_a_snapshot_pushed_by_the_deleter_covers_it() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    let mut b = clone(&far, "b", 2, WEEK, true);
    a.write("one");
    a.write("two");
    assert_eq!(a.pass().published, 2);
    let old = far.far()[0].0.clone();

    // The ref is past the window: b takes it in, pushes a snapshot of its own, then deletes.
    b.day(30);
    let passed = b.pass();
    assert_eq!(passed.deleted, [old]);
    let left = far.far();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].0.machine, "b");
    assert!(left[0].1.events.is_empty() && !left[0].1.snapshots.is_empty());
    let mut late = clone(&far, "c", 3, WEEK, true);
    late.day(30);
    late.pass();
    assert_eq!(late.state(), set(&["one", "two"]));
}

#[test]
fn a_ref_with_a_hole_or_a_deferred_event_stays() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    let mut b = clone(&far, "b", 2, WEEK, true);
    a.write("one");
    a.write("two");
    a.write("three");
    let events = a.all();
    // A ref that lacks the second number: the third waits for it.
    let mut donor = clone(&far, "x", 9, WEEK, true);
    donor.write("seed");
    donor.pass();
    let snapshot = far.far()[0].1.snapshots[0].clone();
    let holed = [events[0].clone(), events[2].clone()];
    donor
        .place
        .append(&w(), 7, Some(&snapshot), &holed)
        .unwrap();
    b.day(30);
    let passed = b.pass();
    assert!(far.far().iter().any(|(_, c)| c.events == holed));
    assert!(passed.warnings.iter().any(|w| w.contains("is kept")));
}

#[test]
fn what_could_not_be_published_waits_for_a_later_pass() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    a.write("one");
    a.pass();
    far.set_down(true);
    a.day(30);
    a.write("two");
    assert!(a.store.window_pass(&w(), &mut a.place, true).is_err());
    assert_eq!(a.store.window_unpublished(&w()).unwrap().len(), 1);
    far.set_down(false);
    a.pass();
    assert!(a.store.window_unpublished(&w()).unwrap().is_empty());
}

#[test]
fn a_clone_offline_for_periods_publishes_what_it_held_and_all_converge() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    let mut b = clone(&far, "b", 2, WEEK, true);
    a.write("shared");
    a.pass();
    b.pass();
    b.write("offline");
    for day in [8, 16, 24, 32, 40] {
        a.day(day);
        a.write(&format!("a{day}"));
        a.pass();
    }
    assert!(!a.state().contains("offline"));
    b.day(41);
    b.prune_all();
    assert_eq!(
        b.store.window_unpublished(&w()).unwrap().len(),
        1,
        "what was never published is not pruned"
    );
    assert_eq!(b.pass().published, 1);
    a.day(41);
    a.pass();
    let mut late = clone(&far, "c", 3, WEEK, true);
    late.day(41);
    late.pass();
    assert_eq!(a.state(), b.state());
    assert_eq!(a.state(), late.state());
    assert_eq!(a.state().len(), 7);
}

#[test]
fn a_duplicate_at_or_below_what_was_dropped_changes_nothing() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    a.write("one");
    a.write("two");
    let originals = a.all();
    assert_eq!(a.prune_all(), 0, "nothing is published yet");
    a.pass();
    assert_eq!(a.prune_all(), 2);
    let mut forked = originals[0].clone();
    forked.payload = serde_json::json!({ "note": "forked" });
    forked.h = forked.compute_hash().unwrap();
    let id = a.store.clone_id().unwrap();
    let accepted = a.store.receive(&[originals[1].clone(), forked]).unwrap();
    assert_eq!(accepted.stored, 0);
    assert!(accepted.set_aside.is_empty());
    assert_eq!(a.store.clone_id().unwrap(), id);
    assert_eq!(a.state(), set(&["one", "two"]));
}

#[test]
fn a_clock_that_runs_early_or_late_loses_nothing() {
    let far = MemoryWindow::new("far");
    let mut early = clone(&far, "a", 1, WEEK, true);
    let mut late = clone(&far, "b", 2, WEEK, true);
    let mut third = clone(&far, "c", 3, WEEK, true);
    early.write("early");
    early.pass();
    late.day(300);
    late.write("late");
    late.pass();
    early.write("early-again");
    early.pass();
    for clone in [&mut late, &mut early, &mut third] {
        clone.pass();
    }
    let all = set(&["early", "early-again", "late"]);
    assert_eq!(
        [early.state(), late.state(), third.state()],
        [all.clone(), all.clone(), all]
    );
}

#[test]
fn a_short_period_keeps_an_event_at_least_the_days_and_under_days_and_period() {
    for period in [7, 3, 1] {
        let far = MemoryWindow::new("far");
        let mut a = clone(&far, "a", 1, (7, period), true);
        a.day(10);
        a.write("kept");
        a.pass();
        let gone = (11..40)
            .find(|day| {
                a.day(*day);
                a.pass();
                !far.far()
                    .iter()
                    .any(|(_, content)| !content.events.is_empty())
            })
            .unwrap();
        assert!(
            (17..=17 + u64::from(period)).contains(&gone),
            "period {period}: deleted on day {gone}"
        );
    }
}

#[test]
fn no_ledger_names_a_position_in_a_window_ledger_and_a_window_ledger_names_no_other() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    let other = LedgerId::parse("project:other").unwrap();
    a.write("one");
    a.store
        .ledger(&other)
        .unwrap()
        .append(&[note("two")])
        .unwrap();
    for (from, into) in [(w(), other.clone()), (other, w())] {
        let read_to = a
            .store
            .ledger(&from)
            .unwrap()
            .read(&Positions::new())
            .unwrap()
            .positions;
        a.store
            .ledger(&into)
            .unwrap()
            .append_after(&read_to, &mut |_| {
                Ok(fgos_store_core::ports::ledger::Decision::Write(vec![note(
                    "after",
                )]))
            })
            .unwrap();
    }
    assert!(a.all().iter().all(|event| event.seen.is_empty()));
}

#[test]
fn without_a_merge_rule_nothing_is_snapshot_deleted_or_pruned() {
    let far = MemoryWindow::new("far");
    let mut a = clone(&far, "a", 1, WEEK, true);
    a.write("one");
    a.pass();
    let before = far.far();
    let mut bare = clone(&far, "b", 2, WEEK, false);
    bare.day(30);
    bare.write("two");
    let passed = bare.pass();
    assert_eq!((passed.published, passed.deleted.len()), (0, 0));
    assert_eq!(far.far(), before);
    assert_eq!(bare.prune_all(), 0);
    assert_eq!(bare.storage.floor(&w()).unwrap(), None);
}

/// Three clones write, pass, prune and exchange in a random order, with clocks far enough apart that refs are
/// deleted all along and some appends and deletes meet a place that does not answer.
#[test]
fn clones_that_write_pass_and_delete_in_any_order_converge_with_every_effect() {
    let mut deleted = 0;
    for seed in 1..=40u64 {
        let mut state = seed;
        let mut roll = move |n: u64| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) % n
        };
        let far = MemoryWindow::new("far");
        let shape = [(7, 7), (7, 3), (2, 1)][(seed % 3) as usize];
        let mut clones: Vec<Clone> = ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, m)| clone(&far, m, seed * 10 + i as u64, shape, true))
            .collect();
        let mut written = BTreeSet::new();
        for step in 0..120 {
            let who = roll(3) as usize;
            match roll(6) {
                0 | 1 => {
                    let text = format!("{who}-{step}");
                    clones[who].write(&text);
                    written.insert(text);
                }
                2 => {
                    far.set_down(roll(5) == 0);
                    let c = &mut clones[who];
                    if let Ok(passed) = c.store.window_pass(&w(), &mut c.place, true) {
                        deleted += passed.deleted.len();
                    }
                    far.set_down(false);
                }
                3 => {
                    clones[who].prune_all();
                }
                4 => {
                    let events = clones[who].all();
                    let to = (who + 1) % 3;
                    clones[to].store.receive(&events).unwrap();
                }
                _ => {
                    let day = clones[who].clock_day() + roll(5);
                    clones[who].day(day);
                }
            }
        }
        for _ in 0..3 {
            for c in &mut clones {
                c.pass();
            }
        }
        let mut late = clone(&far, "d", seed * 10 + 9, shape, true);
        late.pass();
        clones.push(late);
        for (i, c) in clones.iter_mut().enumerate() {
            assert_eq!(c.state(), written, "seed {seed}, clone {i}");
        }
    }
    assert!(deleted > 100, "only {deleted} refs were deleted");
}

#[test]
fn the_memory_window_place_keeps_the_promises_of_the_port() {
    let far = MemoryWindow::new("far");
    fgos_store_core::conformance::window_place(
        &mut |machine| Box::new(far.client(machine)),
        &|down| far.set_down(down),
    );
}

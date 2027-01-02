//! The allocation ledger's fold, its read-time filters and the three contracts beside it.

use std::collections::{BTreeMap, BTreeSet};

use fgos_store_core::envelope::{Envelope, Scope};
use fgos_store_core::state::{FoldRule, Row};
use fgos_supervision::allocator::snapshot::Snapshot;
use fgos_supervision::ledger::*;
use serde_json::{json, Value};

const NOW: u64 = 1_798_000_000;
const DAY: u64 = 86_400;

fn phase(item: &str) -> PhaseKey {
    PhaseKey {
        item: item.into(),
        workflow: "case/first".into(),
        artifact: item.into(),
    }
}

fn claim(id: &str) -> ClaimRef {
    ClaimRef {
        id: id.into(),
        epoch: 1,
    }
}

fn event(origin: &str, seq: u64, at: u64, body: Body) -> Event {
    body.validate().unwrap();
    Event {
        origin: origin.into(),
        seq,
        at,
        name: Name {
            line: origin.into(),
            n: seq,
        },
        body,
    }
}

fn assigned(step: u64, entry: &str, item: &str, machine: &str, seat_epoch: u64) -> Body {
    Body::Assigned(Assigned {
        step,
        entry: entry.into(),
        phase: phase(item),
        machine: machine.into(),
        seat_epoch,
        decision: Decision {
            rule: "most-room".into(),
            ..Decision::default()
        },
        waiting: None,
    })
}

fn directed(step: u64, entry: &str, action: Action, machine: Option<&str>) -> Body {
    Body::Directed(Directed {
        step,
        entry: entry.into(),
        seat_epoch: 2,
        action,
        machine: machine.map(str::to_owned),
        decision: Decision::default(),
    })
}

fn report(step: u64, entry: &str, item: &str, status: Reported, claim_id: &str) -> Body {
    Body::Report(Report {
        step,
        entry: entry.into(),
        phase: phase(item),
        machine: "m-a".into(),
        status,
        reason: (status == Reported::Failed).then_some(FailReason::Error),
        waiting: None,
        run: None,
        claim: Some(claim(claim_id)),
        adopted: false,
    })
}

fn wait(step: u64, id: &str, item: &str, on: &str) -> Body {
    Body::Wait(WaitOpened {
        step,
        wait: Wait {
            wait: id.into(),
            item: item.into(),
            on: on.into(),
            condition: Condition::OnMain,
        },
    })
}

fn hold(step: u64, id: &str, until: Option<&str>) -> Body {
    Body::Hold(HoldOpened {
        step,
        hold: Hold {
            hold: id.into(),
            scope: HoldScope::All,
            level: HoldLevel::NoNew,
            reason: "quiet".into(),
            until: until.map(str::to_owned),
            by: None,
            since: None,
        },
    })
}

/// A history that touches every rule: two writers, a move, a lost claim, ended entries old and new, a wait that
/// keeps one, ended waits and holds.
fn history() -> Vec<Event> {
    let old = NOW - 3 * DAY;
    let bodies = [
        ("a", old, assigned(1, "e-old", "p-old", "m-a", 2)),
        (
            "b",
            old,
            report(2, "e-old", "p-old", Reported::Running, "c-old"),
        ),
        (
            "b",
            old,
            report(3, "e-old", "p-old", Reported::Done, "c-old"),
        ),
        ("a", old, assigned(4, "e-kept", "p-kept", "m-a", 2)),
        (
            "b",
            old,
            report(5, "e-kept", "p-kept", Reported::Failed, "c-kept"),
        ),
        ("a", old, wait(6, "w-gone", "p-run", "p-old")),
        (
            "a",
            old,
            Body::WaitEnded(WaitClosed {
                step: 7,
                wait: "w-gone".into(),
            }),
        ),
        ("a", old, hold(8, "h-gone", None)),
        (
            "a",
            old,
            Body::HoldEnded(HoldClosed {
                step: 9,
                hold: "h-gone".into(),
            }),
        ),
        ("a", old, hold(10, "h-open", None)),
        ("a", old, assigned(11, "e-run", "p-run", "m-b", 2)),
        (
            "b",
            old,
            report(12, "e-run", "p-run", Reported::Running, "c-first"),
        ),
        ("a", NOW, wait(13, "w-open", "p-run", "p-kept")),
        (
            "c",
            NOW,
            report(14, "e-run", "p-run", Reported::Paused, "c-second"),
        ),
        ("a", NOW, assigned(15, "e-next", "p-next", "m-a", 2)),
        ("a", NOW, directed(16, "e-next", Action::Move, Some("m-b"))),
        ("a", NOW, directed(17, "e-run", Action::Pause, None)),
        ("a", NOW, assigned(18, "e-stale", "p-stale", "m-a", 1)),
    ];
    let mut seqs: BTreeMap<&str, u64> = BTreeMap::new();
    bodies
        .into_iter()
        .map(|(origin, at, body)| {
            let seq = seqs.entry(origin).or_default();
            *seq += 1;
            event(origin, *seq, at, body)
        })
        .collect()
}

fn view_at(state: &State, seat_epoch: u64, claims: &[(&str, &str)]) -> View {
    let claims = claims
        .iter()
        .map(|(artifact, id)| ((*artifact).to_owned(), claim(id)))
        .collect();
    state.view(&Filters {
        seat_epoch,
        claims: &claims,
        now: NOW,
        keep_secs: DAY,
    })
}

fn view(state: &State) -> View {
    view_at(state, 2, &[("p-run", "c-second")])
}

fn statuses(view: &View) -> Vec<(&str, Status, &str)> {
    view.entries
        .iter()
        .map(|e| (e.entry.as_str(), e.status, e.machine.as_str()))
        .collect()
}

fn shuffled(events: &[Event], seed: u64) -> Vec<Event> {
    let mut out = events.to_vec();
    let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    for i in (1..out.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.swap(i, (x % (i as u64 + 1)) as usize);
    }
    out
}

#[test]
fn the_view_reads_each_entry_by_the_present_epoch_and_claims() {
    let state = State::fold(&history());
    let view = view(&state);
    assert_eq!(
        statuses(&view),
        [
            // Ended long ago and named by the open wait.
            ("e-kept", Status::Failed, "m-a"),
            ("e-next", Status::Next, "m-b"),
            ("e-run", Status::Paused, "m-a"),
        ]
    );
    assert_eq!(
        view.entries[2].directed.as_ref().unwrap().action,
        Action::Pause
    );
    assert_eq!(view.entries[0].reason, Some(FailReason::Error));
    assert_eq!(view.waits.len(), 1);
    assert_eq!(view.holds.len(), 1);
    assert_eq!(state.highest_seat_epoch(), 2);
    assert_eq!(state.next_step(), 19);
}

#[test]
fn an_older_seat_epoch_and_a_claim_that_is_gone_count_for_nothing() {
    let state = State::fold(&history());
    // A newer seat: nothing an older one assigned or directed stands; ended entries do.
    let later = view_at(&state, 3, &[("p-run", "c-second")]);
    assert_eq!(
        statuses(&later),
        [
            ("e-kept", Status::Failed, "m-a"),
            ("e-run", Status::Paused, "m-a")
        ]
    );
    assert_eq!(later.entries[1].directed, None);
    assert_eq!(later.entries[1].decision, None);
    // The same claim id at another epoch, and no claim at all, drop the running and paused reports; the reported
    // entry does not fall back to the assignment those reports spent.
    for claims in [&[][..], &[("p-run", "c-third")][..]] {
        let gone = view_at(&state, 2, claims);
        assert!(
            gone.entries.iter().all(|e| e.entry != "e-run"),
            "{claims:?}"
        );
        assert!(gone.waits.is_empty(), "its waiting item has no open entry");
    }
    let first = view_at(&state, 2, &[("p-run", "c-first")]);
    assert_eq!(statuses(&first)[2], ("e-run", Status::Running, "m-a"));
}

#[test]
fn a_phase_has_one_open_entry_and_a_later_assignment_makes_it_next_again() {
    let mut state = State::fold(&[
        event("a", 1, NOW, assigned(1, "e-1", "p", "m-a", 1)),
        event("a", 2, NOW, assigned(2, "e-2", "p", "m-b", 1)),
    ]);
    assert_eq!(
        statuses(&view_at(&state, 1, &[])),
        [("e-2", Status::Next, "m-b")]
    );
    state.apply(&event(
        "b",
        1,
        NOW,
        report(3, "e-1", "p", Reported::Running, "c"),
    ));
    let claimed = view_at(&state, 1, &[("p", "c")]);
    assert_eq!(statuses(&claimed), [("e-1", Status::Running, "m-a")]);
    state.apply(&event("a", 3, NOW, assigned(4, "e-1", "p", "m-b", 1)));
    let released = view_at(&state, 1, &[]);
    assert_eq!(statuses(&released), [("e-1", Status::Next, "m-b")]);
    state.apply(&event("a", 4, NOW, assigned(5, "e-3", "p", "m-a", 1)));
    assert_eq!(
        statuses(&view_at(&state, 1, &[])),
        [("e-3", Status::Next, "m-a")]
    );
}

#[test]
fn an_ended_entry_leaves_the_view_after_the_keep_time_and_a_late_report_reopens_nothing() {
    let ended = event("a", 1, NOW - DAY, report(1, "e", "p", Reported::Done, "c"));
    let mut state = State::fold([&ended]);
    assert!(view(&state).entries.is_empty());
    let claims = BTreeMap::new();
    let still = state.view(&Filters {
        seat_epoch: 1,
        claims: &claims,
        now: NOW - 1,
        keep_secs: DAY,
    });
    assert_eq!(statuses(&still), [("e", Status::Done, "m-a")]);
    state.apply(&event(
        "b",
        1,
        NOW,
        report(2, "e", "p", Reported::Running, "c2"),
    ));
    assert!(view_at(&state, 1, &[("p", "c2")]).entries.is_empty());
}

#[test]
fn ends_of_waits_holds_and_entries_are_never_undone() {
    let mut state = State::fold(&[
        event(
            "a",
            1,
            NOW,
            Body::WaitEnded(WaitClosed {
                step: 9,
                wait: "w".into(),
            }),
        ),
        event(
            "a",
            2,
            NOW,
            Body::HoldEnded(HoldClosed {
                step: 9,
                hold: "h".into(),
            }),
        ),
        event("a", 3, NOW, report(9, "e", "p", Reported::Done, "c")),
    ]);
    state.apply(&event("b", 1, NOW, assigned(10, "e", "p", "m-a", 1)));
    state.apply(&event("b", 2, NOW, wait(11, "w", "p", "q")));
    state.apply(&event("b", 3, NOW, hold(12, "h", None)));
    let view = view_at(&state, 1, &[("p", "c")]);
    assert_eq!(statuses(&view), [("e", Status::Done, "m-a")]);
    assert!(view.waits.is_empty() && view.holds.is_empty());
}

#[test]
fn a_hold_and_a_request_for_a_place_lapse_at_their_end() {
    let request = |until: &str| {
        Body::PlaceRequested(PlaceRequested {
            step: 3,
            request: PlaceRequest {
                since: "2026-12-01T00:00:00Z".into(),
                until: until.into(),
            },
        })
    };
    let state = State::fold(&[
        event("a", 1, NOW, hold(1, "h-past", Some("2000-01-01T00:00:00Z"))),
        event(
            "a",
            2,
            NOW,
            hold(2, "h-ahead", Some("2099-01-01T00:00:00Z")),
        ),
        event("a", 3, NOW, request("2099-01-01T00:00:00Z")),
    ]);
    let now = view_at(&state, 1, &[]);
    assert_eq!(
        now.holds
            .iter()
            .map(|h| h.hold.as_str())
            .collect::<Vec<_>>(),
        ["h-ahead"]
    );
    assert!(now.place_request.is_some());
    let lapsed = State::fold(&[event("a", 1, NOW, request("2000-01-01T00:00:00Z"))]);
    assert_eq!(view_at(&lapsed, 1, &[]).place_request, None);
}

#[test]
fn shuffled_and_repeated_events_give_the_same_state() {
    let events = history();
    let whole = State::fold(&events);
    for seed in 0..200 {
        let mut again = shuffled(&events, seed);
        again.extend(
            shuffled(&events, seed + 1)
                .into_iter()
                .take(seed as usize % 7),
        );
        assert_eq!(State::fold(&again), whole, "seed {seed}");
    }
}

#[test]
fn merging_overlapping_halves_equals_the_whole() {
    let events = history();
    let whole = State::fold(&events);
    for seed in 0..200 {
        let order = shuffled(&events, seed);
        let cut = seed as usize % order.len();
        let overlap = (cut + seed as usize % 5).min(order.len());
        let mut left = State::fold(&order[..overlap]);
        left.merge(&State::fold(&order[cut..]));
        assert_eq!(left, whole, "seed {seed}");
    }
}

/// The ledger's rule as the program that opens the store is handed it.
fn rule() -> Box<dyn FoldRule> {
    fgos_supervision::kept::rules()
        .unwrap()
        .into_iter()
        .find(|rule| rule.ledger().as_str() == STREAM)
        .unwrap()
}

type Kept = BTreeMap<String, Row>;

fn envelope(event: &Event) -> Envelope {
    Envelope {
        v: 4,
        event_type: event.body.event_type().into(),
        scope: Scope::Project,
        origin: event.origin.clone(),
        stream: STREAM.into(),
        seq: event.seq,
        seen: BTreeMap::new(),
        ts: fgos_identity::text::iso_utc(event.at, 0),
        src: "test".into(),
        schema_version: 1,
        payload: event.body.payload(&event.name),
        h: String::new(),
    }
}

/// The rows a clone keeps after folding `events` in the order given.
fn kept<'a>(rule: &dyn FoldRule, events: impl IntoIterator<Item = &'a Event>) -> Kept {
    let mut rows = Kept::new();
    for event in events {
        rule.apply(&mut rows, &envelope(event)).unwrap();
    }
    rows
}

/// Two clones' rows made one, as the store makes two floors one.
fn merged(rule: &dyn FoldRule, ours: &Kept, theirs: &Kept) -> Kept {
    let merge = rule.mergeable().unwrap();
    let mut out = ours.clone();
    for (key, row) in theirs {
        match out.get_mut(key) {
            Some(held) => merge.merge(held, row.clone()),
            None => {
                out.insert(key.clone(), row.clone());
            }
        }
    }
    merge.finish(&mut out);
    out
}

fn state_of(rows: &Kept) -> State {
    let mut state = State::default();
    for (key, row) in rows {
        state.load(key, &row.value).unwrap();
    }
    state
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Each writer's clone id and line. The fourth is a copy of the first one's disk: its clone id, a line of its own.
const WRITERS: [(&str, &str); 4] = [("a", "a"), ("b", "b"), ("c", "c"), ("a", "x")];

struct Written {
    event: Event,
    /// Everything its writer held when it wrote it.
    after: BTreeSet<usize>,
    writer: usize,
}

#[derive(Default)]
struct Things {
    entries: BTreeMap<String, bool>,
    waits: BTreeMap<String, (bool, String)>,
    holds: BTreeMap<String, bool>,
}

fn things<'a>(events: impl IntoIterator<Item = &'a Event>) -> Things {
    let mut things = Things::default();
    for event in events {
        match &event.body {
            Body::Assigned(a) => {
                things.entries.entry(a.entry.clone()).or_default();
            }
            Body::Report(r) => {
                *things.entries.entry(r.entry.clone()).or_default() |= r.status.is_ended();
            }
            Body::Wait(w) => {
                things.waits.entry(w.wait.wait.clone()).or_default().1 = w.wait.item.clone();
            }
            Body::WaitEnded(w) => things.waits.entry(w.wait.clone()).or_default().0 = true,
            Body::Hold(h) => {
                things.holds.entry(h.hold.hold.clone()).or_default();
            }
            Body::HoldEnded(h) => *things.holds.entry(h.hold.clone()).or_default() = true,
            _ => {}
        }
    }
    things
}

/// The entry `e<k>` is of the item `p<k>`, under the claim `c<k>`.
fn of_entry(step: u64, entry: &str, status: Reported) -> Body {
    let k = &entry[1..];
    report(step, entry, &format!("p{k}"), status, &format!("c{k}"))
}

fn placed(step: u64, since: &str) -> Body {
    Body::PlaceRequested(PlaceRequested {
        step,
        request: PlaceRequest {
            since: since.into(),
            until: "2099-01-01T00:00:00Z".into(),
        },
    })
}

/// The next event a writer makes of what it holds.
fn next_body(random: &mut Random, state: &State, seen: &Things, now: u64, serial: usize) -> Body {
    let step = state.next_step();
    let open_entries: Vec<&String> = seen.entries.iter().filter(|e| !e.1).map(|e| e.0).collect();
    let open_waits: Vec<&String> = seen.waits.iter().filter(|w| !w.1 .0).map(|w| w.0).collect();
    let open_holds: Vec<&String> = seen.holds.iter().filter(|h| !h.1).map(|h| h.0).collect();
    let pick = |random: &mut Random, of: &[&String]| of[random.below(of.len())].clone();
    let place = || placed(step, "2026-12-01T00:00:00Z");
    match random.below(12) {
        0 => {
            let (entry, item) = (format!("e{serial}"), format!("p{serial}"));
            assigned(step, &entry, &item, "m-a", 2)
        }
        1 => of_entry(step, &format!("e{serial}"), Reported::Running),
        2 => {
            let item = |random: &mut Random| format!("p{}", random.below(serial + 1));
            let (waiting, awaited) = (item(random), item(random));
            wait(step, &format!("w{serial}"), &waiting, &awaited)
        }
        3 => hold(step, &format!("h{}", random.below(3)), None),
        4 if !open_entries.is_empty() => {
            let entry = pick(random, &open_entries);
            match random.below(3) {
                0 => directed(step, &entry, Action::Pause, None),
                1 => of_entry(step, &entry, Reported::Paused),
                _ => of_entry(step, &entry, Reported::Running),
            }
        }
        5 | 6 if !open_entries.is_empty() => {
            of_entry(step, &pick(random, &open_entries), Reported::Done)
        }
        6 if !open_waits.is_empty() => Body::WaitEnded(WaitClosed {
            step,
            wait: pick(random, &open_waits),
        }),
        7 if !open_holds.is_empty() => Body::HoldEnded(HoldClosed {
            step,
            hold: pick(random, &open_holds),
        }),
        // A second opening of a wait, open or ended.
        8 if !seen.waits.is_empty() => {
            let ids: Vec<&String> = seen.waits.keys().collect();
            let id = pick(random, &ids);
            let item = seen.waits[&id].1.clone();
            wait(step, &id, if item.is_empty() { "p0" } else { &item }, "p0")
        }
        9..=11 => state
            .forgetting(&Forgetting {
                now,
                keep_secs: 0,
                seat_epoch: 2,
            })
            .unwrap_or_else(place),
        _ => place(),
    }
}

/// Three clones and a copy of one's disk, often apart, their clocks apart, one of them sometimes 30 days ahead.
fn random_history(seed: u64) -> Vec<Written> {
    let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut log: Vec<Written> = Vec::new();
    let mut knows: [BTreeSet<usize>; 4] = Default::default();
    let mut seqs: BTreeMap<usize, u64> = BTreeMap::new();
    let ahead = if seed.is_multiple_of(3) { 30 * DAY } else { 0 };
    let skew = [DAY, 0, DAY + ahead, DAY];
    let fork = 3 + random.below(10);
    let mut writers = 3;
    let mut time = NOW;
    for i in 0..10 + random.below(30) {
        if i == fork {
            writers = 4;
            knows[3] = knows[0].clone();
            seqs.insert(3, seqs.get(&0).copied().unwrap_or(0));
        }
        time += random.below(3 * DAY as usize) as u64;
        let w = random.below(writers);
        if random.below(2) == 0 {
            let other = knows[random.below(writers)].clone();
            knows[w].extend(other);
        }
        let now = time + skew[w] - DAY;
        let held = || knows[w].iter().map(|i| &log[*i].event);
        let state = State::fold(held());
        let body = next_body(&mut random, &state, &things(held()), now, i);
        body.validate().unwrap();
        let (origin, line) = WRITERS[w];
        let seq = seqs.entry(w).or_default();
        *seq += 1;
        let event = Event {
            origin: origin.into(),
            seq: *seq,
            at: now,
            name: state.next_name(line),
            body,
        };
        log.push(Written {
            event,
            after: knows[w].clone(),
            writer: w,
        });
        knows[w].insert(log.len() - 1);
    }
    // The store closed a line and wrote some of its events again: another clone id and number, the same payload.
    let closed = 3.min(writers - 1);
    let again: Vec<usize> = (0..log.len())
        .filter(|i| log[*i].writer == closed)
        .collect();
    for (number, at) in again.into_iter().enumerate().take(random.below(4)) {
        let mut event = log[at].event.clone();
        event.origin = "d".into();
        event.seq = number as u64 + 1;
        log.push(Written {
            event,
            after: log[at].after.clone(),
            writer: 4,
        });
    }
    log
}

/// What one clone was given, in an order the store may give: a gap-free, causally closed prefix of each writer, but
/// for events that come late or never, and one given twice.
fn delivery(random: &mut Random, log: &[Written]) -> Vec<usize> {
    let mut cut = BTreeSet::new();
    for writer in 0..5 {
        let of: Vec<usize> = (0..log.len())
            .filter(|i| log[*i].writer == writer)
            .collect();
        for at in of.iter().take(random.below(of.len() + 1)) {
            cut.extend(log[*at].after.iter().copied());
            cut.insert(*at);
        }
    }
    let mut order = Vec::new();
    let mut done = BTreeSet::new();
    while done.len() < cut.len() {
        let ready: Vec<usize> = cut
            .iter()
            .copied()
            .filter(|i| !done.contains(i) && log[*i].after.is_subset(&done))
            .collect();
        let next = ready[random.below(ready.len())];
        done.insert(next);
        order.push(next);
    }
    let lost: BTreeSet<usize> = order
        .iter()
        .copied()
        .filter(|_| random.below(12) == 0)
        .collect();
    order.retain(|i| !lost.contains(i));
    order.extend(lost.into_iter().filter(|_| random.below(2) == 0));
    if !order.is_empty() && random.below(3) == 0 {
        order.push(order[random.below(order.len())]);
    }
    order
}

/// The laws of the forgetting rule, through the rule the store is handed.
#[test]
fn clones_that_folded_and_merged_in_any_way_hold_what_the_union_of_their_events_says() {
    let rule = rule();
    let rule = rule.as_ref();
    let (mut forgot_ended, mut trimmed_open) = (0, 0);
    for seed in 0..600 {
        let log = random_history(seed);
        let mut random = Random(seed + 1);
        let given: Vec<Vec<usize>> = (0..3).map(|_| delivery(&mut random, &log)).collect();
        let events = |order: &[usize]| order.iter().map(|i| &log[*i].event).collect::<Vec<_>>();
        let [a, b, c] = [0, 1, 2].map(|clone| kept(rule, events(&given[clone])));

        assert_eq!(
            merged(rule, &a, &b),
            merged(rule, &b, &a),
            "commutes, {seed}"
        );
        let all = merged(rule, &merged(rule, &a, &b), &c);
        assert_eq!(
            all,
            merged(rule, &a, &merged(rule, &b, &c)),
            "associates, {seed}"
        );
        assert_eq!(merged(rule, &a, &a), a, "idempotent, {seed}");

        let union: BTreeSet<usize> = given.iter().flatten().copied().collect();
        let union: Vec<usize> = union.into_iter().collect();
        let fold = kept(rule, events(&union));
        assert_eq!(
            all, fold,
            "merged states equal the fold of the union, {seed}"
        );
        let shuffled: Vec<usize> = {
            let mut out = union.clone();
            for i in (1..out.len()).rev() {
                out.swap(i, random.below(i + 1));
            }
            out
        };
        assert_eq!(kept(rule, events(&shuffled)), fold, "folding order, {seed}");
        assert_eq!(
            state_of(&fold),
            State::fold(events(&union)),
            "the rows are the fold, {seed}"
        );

        let union = events(&union);
        let named: BTreeSet<&Name> = union
            .iter()
            .filter_map(|e| match &e.body {
                Body::Forgotten(f) => Some(&f.records),
                _ => None,
            })
            .flatten()
            .collect();
        let want: BTreeSet<String> = union
            .iter()
            .filter(|e| !matches!(e.body, Body::Forgotten(_) | Body::PlaceRequested(_)))
            .filter(|e| !named.contains(&e.name))
            .map(|e| format!("record/{}/{}", e.name.line, e.name.n))
            .collect();
        let have: BTreeSet<String> = fold
            .keys()
            .filter(|key| key.starts_with("record/"))
            .cloned()
            .collect();
        assert_eq!(have, want, "exactly what no forgetting names, {seed}");

        // What is open reads as if nothing had ever been forgotten. A forgetting that names an end says its thing
        // ended, also where the end itself was lost.
        let named_events = log
            .iter()
            .map(|w| &w.event)
            .filter(|e| named.contains(&e.name));
        let seen = things(union.iter().copied().chain(named_events));
        let whole = State::fold(
            union
                .iter()
                .copied()
                .filter(|e| !matches!(e.body, Body::Forgotten(_))),
        );
        let claims: Vec<(String, String)> = (0..64)
            .map(|k| (format!("p{k}"), format!("c{k}")))
            .collect();
        let claims: Vec<(&str, &str)> = claims
            .iter()
            .map(|(a, c)| (a.as_str(), c.as_str()))
            .collect();
        let open_of = |state: &State| {
            let view = view_at(state, 2, &claims);
            let entries: Vec<_> = view
                .entries
                .into_iter()
                .filter(|e| seen.entries.get(&e.entry) == Some(&false))
                .map(|e| (e.entry, e.status, e.machine, e.directed))
                .collect();
            let holds: Vec<_> = view
                .holds
                .into_iter()
                .filter(|h| seen.holds.get(&h.hold) == Some(&false))
                .collect();
            (entries, holds, view.place_request)
        };
        assert_eq!(
            open_of(&state_of(&fold)),
            open_of(&whole),
            "no open record lost, {seed}"
        );

        for name in &named {
            let Some(gone) = union.iter().find(|e| &&e.name == name) else {
                continue;
            };
            match &gone.body {
                Body::Report(r) if r.status.is_ended() => {
                    forgot_ended += 1;
                    let opening = log.iter().map(|w| &w.event).find(|e| {
                        matches!(&e.body, Body::Assigned(a) if a.entry == r.entry)
                            || matches!(&e.body, Body::Report(o) if o.entry == r.entry)
                    });
                    let opening = opening.unwrap();
                    let key = format!("record/{}/{}", opening.name.line, opening.name.n);
                    assert!(
                        opening.body == gone.body || !have.contains(&key),
                        "nothing ended opens again, {seed}"
                    );
                }
                _ if seen.entries.values().any(|ended| !ended) => trimmed_open += 1,
                _ => {}
            }
        }
    }
    assert!(
        forgot_ended > 100 && trimmed_open > 100,
        "the histories forget: {forgot_ended} {trimmed_open}"
    );
}

/// Forgets as the seat of epoch `seat_epoch` would at `now`, and writes it as the next event of line `s`.
fn seat_forgets(events: &mut Vec<Event>, now: u64, seat_epoch: u64) -> Vec<String> {
    let state = State::fold(events.iter());
    let Some(body) = state.forgetting(&Forgetting {
        now,
        keep_secs: DAY,
        seat_epoch,
    }) else {
        return Vec::new();
    };
    let Body::Forgotten(forgotten) = &body else {
        panic!("a forgetting");
    };
    let named = forgotten
        .records
        .iter()
        .map(|name| format!("{}{}", name.line, name.n))
        .collect();
    let name = state.next_name("s");
    events.push(event("s", name.n, now, body));
    named
}

/// `events` of one line, numbered from 1.
fn line(of: &str, at: u64, bodies: Vec<Body>) -> Vec<Event> {
    (1..)
        .zip(bodies)
        .map(|(n, body)| event(of, n, at, body))
        .collect()
}

const LATER: u64 = NOW + FORGET_AFTER_SECS + DAY;

fn ended_hold(step: u64, id: &str) -> Body {
    Body::HoldEnded(HoldClosed {
        step,
        hold: id.into(),
    })
}

fn ended_wait(step: u64, id: &str) -> Body {
    Body::WaitEnded(WaitClosed {
        step,
        wait: id.into(),
    })
}

#[test]
fn an_ended_hold_never_comes_back_and_a_hold_written_while_away_stands() {
    let rule = rule();
    let rule = rule.as_ref();
    let mut seat = line("a", NOW, vec![hold(1, "h", None), ended_hold(2, "h")]);
    let behind = kept(rule, &seat[..1]);
    assert_eq!(seat_forgets(&mut seat, LATER, 2), ["a1", "a2"]);
    let seat = kept(rule, &seat);
    // The clone that saw the hold open and nothing since brings nothing back.
    let both = merged(rule, &behind, &seat);
    assert!(view(&state_of(&both)).holds.is_empty());
    assert!(!both.keys().any(|key| key.starts_with("record/")));
    // A hold another machine wrote while away, under the name the person used before, stands.
    let away = kept(rule, &line("b", NOW, vec![hold(2, "h", None)]));
    let both = merged(rule, &away, &seat);
    assert_eq!(view(&state_of(&both)).holds.len(), 1);
    assert_eq!(both, merged(rule, &seat, &away));
}

#[test]
fn a_pause_longer_than_the_window_stays_also_when_its_machine_was_off() {
    let mut events = line(
        "a",
        NOW,
        vec![
            assigned(1, "e", "p", "m-a", 2),
            report(2, "e", "p", Reported::Running, "c"),
            report(3, "e", "p", Reported::Paused, "c"),
        ],
    );
    let before = view_at(&State::fold(&events), 2, &[("p", "c")]);
    // Only the report the pause covers goes.
    assert_eq!(seat_forgets(&mut events, NOW + 60 * DAY, 2), ["a2"]);
    let after = view_at(&State::fold(&events), 2, &[("p", "c")]);
    assert_eq!(after, before);
    assert_eq!(statuses(&after), [("e", Status::Paused, "m-a")]);
    assert_eq!(seat_forgets(&mut events, NOW + 90 * DAY, 2), [""; 0]);
}

#[test]
fn an_event_stamped_ahead_changes_nothing_the_seat_decides_of_other_things() {
    let mut events = line("a", NOW, vec![hold(1, "h", None), ended_hold(2, "h")]);
    events.extend(line("b", NOW + 30 * DAY, vec![hold(3, "ahead", None)]));
    // Too early for the end by the seat's clock, whatever another writer's clock says.
    assert_eq!(seat_forgets(&mut events, NOW + DAY, 2), [""; 0]);
    assert_eq!(seat_forgets(&mut events, LATER, 2), ["a1", "a2"]);
}

#[test]
fn an_open_wait_on_either_side_keeps_the_ended_entry_of_its_item() {
    for (item, on) in [("p", "q"), ("q", "p")] {
        let mut events = line(
            "a",
            NOW,
            vec![
                assigned(1, "e", "p", "m-a", 2),
                of_report_done(2, "e", "p"),
                wait(3, "w", item, on),
            ],
        );
        assert_eq!(seat_forgets(&mut events, LATER, 2), [""; 0], "{item}");
        events.push(event("a", 4, NOW, ended_wait(4, "w")));
        assert_eq!(
            seat_forgets(&mut events, LATER, 2),
            ["a1", "a2", "a3", "a4"]
        );
    }
}

fn of_report_done(step: u64, entry: &str, item: &str) -> Body {
    report(step, entry, item, Reported::Done, "c")
}

#[test]
fn an_adopted_entry_is_forgotten_and_an_entry_with_only_its_end_is_kept() {
    let mut events = line(
        "a",
        NOW,
        vec![
            report(1, "adopted", "p", Reported::Running, "c"),
            of_report_done(2, "adopted", "p"),
            of_report_done(3, "only-end", "q"),
        ],
    );
    assert_eq!(seat_forgets(&mut events, LATER, 2), ["a1", "a2"]);
    // A second end written without having seen the forgetting stays, and shows nowhere once it is old.
    events.push(event("b", 1, NOW, of_report_done(2, "adopted", "p")));
    assert_eq!(seat_forgets(&mut events, LATER, 2), [""; 0]);
    let state = State::fold(&events);
    assert!(state.started().is_empty());
    let claims = BTreeMap::new();
    let view = state.view(&Filters {
        seat_epoch: 2,
        claims: &claims,
        now: LATER,
        keep_secs: DAY,
    });
    assert!(view.entries.is_empty());
}

/// A wait opened a second time by a writer that had not seen its end stands open after the end is forgotten, and is
/// ended as any wait is.
#[test]
fn a_late_second_opening_of_an_ended_wait_stands_until_it_is_ended_again() {
    let mut events = line(
        "a",
        NOW,
        vec![
            report(1, "e", "p", Reported::Running, "c"),
            wait(2, "w", "p", "q"),
            ended_wait(3, "w"),
        ],
    );
    assert_eq!(seat_forgets(&mut events, LATER, 2), ["a2", "a3"]);
    events.push(event("b", 1, NOW, wait(2, "w", "p", "q")));
    let claimed = [("p", "c")];
    assert_eq!(view_at(&State::fold(&events), 2, &claimed).waits.len(), 1);
    events.push(event("b", 2, NOW, ended_wait(5, "w")));
    assert!(view_at(&State::fold(&events), 2, &claimed).waits.is_empty());
    assert_eq!(seat_forgets(&mut events, LATER, 2), ["b1", "b2"]);
}

#[test]
fn a_direction_of_a_gone_seat_with_no_other_record_goes() {
    let mut events = line("a", NOW, vec![directed(1, "e", Action::Pause, None)]);
    assert_eq!(seat_forgets(&mut events, LATER, 2), [""; 0], "its own seat");
    assert_eq!(seat_forgets(&mut events, LATER, 3), ["a1"]);
}

/// A copied disk writes one direction twice at one number. A seat whose clock makes only one of the two old and a
/// seat that finds both old must not between them drop both.
#[test]
fn seats_of_different_clocks_never_drop_both_of_two_records_that_say_one_thing() {
    for (first_at, second_at) in [(NOW, NOW + 30 * DAY), (NOW + 30 * DAY, NOW)] {
        let pause = |line: &str, at| {
            let mut event = event("a", 2, at, directed(2, "e", Action::Pause, None));
            event.name = Name {
                line: line.into(),
                n: 1,
            };
            event
        };
        let events = vec![
            event("a", 1, NOW, assigned(1, "e", "p", "m-a", 2)),
            pause("p", first_at),
            pause("q", second_at),
        ];
        let mut both = events.clone();
        for now in [LATER, LATER + 60 * DAY] {
            let mut seat = events.clone();
            seat_forgets(&mut seat, now, 2);
            both.extend(seat.split_off(events.len()).into_iter().map(|mut e| {
                e.name.line = format!("seat{now}");
                e.name.n = 1;
                e
            }));
        }
        let view = view_at(&State::fold(&both), 2, &[]);
        assert!(view.entries[0].directed.is_some(), "{first_at}");
    }
}

/// Two records of one name come of a database put back within one boot: every clone keeps the same one.
#[test]
fn two_different_records_of_one_name_leave_the_same_one_everywhere() {
    let rule = rule();
    let rule = rule.as_ref();
    let one = event("a", 1, NOW, hold(1, "h", None));
    let other = event("a", 1, NOW, hold(1, "g", None));
    let (left, right) = (kept(rule, [&one]), kept(rule, [&other]));
    let both = merged(rule, &left, &right);
    assert_eq!(both, merged(rule, &right, &left));
    assert_eq!(both, kept(rule, [&one, &other]));
    assert_eq!(both, kept(rule, [&other, &one]));
}

/// A repeated line can give a record's name to an event that leaves no record: the record stays, whichever is folded
/// first. The two-records case above does not reach this, since there both events leave a record.
#[test]
fn an_event_that_leaves_no_record_never_displaces_the_record_of_its_name() {
    let rule = rule();
    let rule = rule.as_ref();
    let held = event("a", 1, NOW, hold(1, "h", None));
    let nothing = Body::Forgotten(Forgotten {
        step: 2,
        records: vec![Name {
            line: "z".into(),
            n: 1,
        }],
    });
    for other in [placed(2, "2026-12-01T00:00:00Z"), nothing] {
        let other = event("a", 1, NOW, other);
        let union = kept(rule, [&held, &other]);
        assert_eq!(union, kept(rule, [&other, &held]));
        let (left, right) = (kept(rule, [&held]), kept(rule, [&other]));
        assert_eq!(merged(rule, &left, &right), union);
        assert_eq!(merged(rule, &right, &left), union);
        assert_eq!(view(&state_of(&union)).holds.len(), 1);
    }
}

#[test]
fn the_head_and_the_request_for_a_place_merge_to_the_later() {
    let rule = rule();
    let rule = rule.as_ref();
    let early = event("a", 1, NOW, placed(4, "2026-12-01T00:00:00Z"));
    let late = event("b", 1, NOW, placed(9, "2026-12-02T00:00:00Z"));
    let seated = event("b", 2, NOW, assigned(7, "e", "p", "m-a", 5));
    let (ours, theirs) = (kept(rule, [&early]), kept(rule, [&late, &seated]));
    for both in [merged(rule, &ours, &theirs), merged(rule, &theirs, &ours)] {
        let state = state_of(&both);
        assert_eq!((state.highest_seat_epoch(), state.next_step()), (5, 10));
        assert_eq!(
            view_at(&state, 5, &[]).place_request.unwrap().since,
            "2026-12-02T00:00:00Z"
        );
    }
}

/// 100 entries a day over the window and one more day, one entry open for 60 days, and the counts of the lines of
/// three machines that restart every day: what the seat leaves weighs far under half a snapshot.
#[test]
fn the_state_of_a_busy_project_stays_far_under_the_snapshot_limit() {
    let entry = |k: u64| format!("m-0123456789abcdef/c-0123456789abcdef/1/{k}");
    let item = |k: u64| format!("forgent-item-{k}");
    let mut state = State::default();
    let mut numbers: BTreeMap<String, u64> = BTreeMap::new();
    let mut step = 0;
    let mut write = |state: &mut State, at: u64, body: Body| {
        let day = (at - NOW) / DAY;
        let line = format!("{:016x}", day * 3 + step % 3);
        let n = numbers.entry(line.clone()).or_default();
        *n += 1;
        step += 1;
        let mut event = event(&line, *n, at, body);
        event.origin = "0123456789abcdef".into();
        state.apply(&event);
    };
    let long = |k: u64, status| report(k, &entry(0), &item(0), status, "c-0123456789abcdef");
    let days = FORGET_AFTER_SECS / DAY + 1;
    for day in 0..60 {
        let at = NOW + day * DAY;
        for round in 0..4 {
            write(&mut state, at, long(day * 8 + round + 1, Reported::Paused));
            write(&mut state, at, long(day * 8 + round + 2, Reported::Running));
        }
        if day >= 60 - days {
            for k in (day * 100 + 1)..=(day * 100 + 100) {
                let (id, of) = (entry(k), item(k));
                write(&mut state, at, assigned(k, &id, &of, "m-a", 2));
                for status in [Reported::Running, Reported::Paused, Reported::Running] {
                    write(&mut state, at, report(k, &id, &of, status, "c-1"));
                }
                write(&mut state, at, of_report_done(k, &id, &of));
            }
        }
        let forgetting = state.forgetting(&Forgetting {
            now: at,
            keep_secs: DAY,
            seat_epoch: 2,
        });
        if let Some(body) = forgetting {
            write(&mut state, at, body);
        }
    }
    let size = state.size();
    let records = state
        .parts()
        .iter()
        .filter(|(key, _)| key.starts_with("record/"))
        .count();
    println!("allocation state: {size} bytes, {records} records");
    assert!(records > 3_000, "{records}");
    assert!(size < STATE_WARN_BYTES / 4, "{size}");
}

fn contract(name: &str) -> Value {
    let path = format!("{}/../contracts/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn assert_examples(name: &str) -> Value {
    let contract = contract(name);
    let schema = jsonschema::validator_for(&contract).unwrap();
    for value in contract["examples"].as_array().unwrap() {
        let errors: Vec<String> = schema.iter_errors(value).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{name}: {value}: {errors:?}");
    }
    for value in contract["x-invalidExamples"].as_array().unwrap() {
        assert!(!schema.is_valid(value), "{name}: accepted {value}");
    }
    contract
}

#[test]
fn the_ledger_contract_and_the_decoder_agree_and_every_type_is_registered() {
    let ledger = assert_examples("allocation-ledger.v1.json");
    let mut seen = std::collections::BTreeSet::new();
    for example in ledger["examples"].as_array().unwrap() {
        let kind = example["type"].as_str().unwrap();
        let body = Body::decode(kind, &example["payload"]).unwrap().unwrap();
        assert_eq!(body.event_type(), kind);
        let name = Event::name_of(&example["payload"]).unwrap();
        assert_eq!(body.payload(&name), example["payload"], "{kind}");
        seen.insert(kind.to_owned());
    }
    for example in ledger["x-invalidExamples"].as_array().unwrap() {
        let kind = example["type"].as_str().unwrap();
        assert!(
            Body::decode(kind, &example["payload"]).is_err(),
            "{example}"
        );
    }
    let listed: std::collections::BTreeSet<String> = ledger["properties"]["type"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap().to_owned())
        .collect();
    let registered: std::collections::BTreeSet<String> = contract("event-streams.v1.json")["types"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["type"].as_str().unwrap().to_owned())
        .filter(|t| t.starts_with("supervision.ledger-"))
        .collect();
    assert_eq!(seen, listed);
    assert_eq!(seen, registered);
    let streams = contract("event-streams.v1.json");
    let declared = streams["ledgers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["ledger"] == STREAM)
        .unwrap();
    assert_eq!(declared["folds"][0]["ruleVersion"], rule().rule_version());
    assert_eq!(
        Body::decode("supervision.keeper-start", &json!({})),
        Ok(None)
    );
}

#[test]
fn the_recorded_snapshot_and_the_board_examples_follow_their_contracts() {
    let snapshot = assert_examples("allocation-snapshot.v1.json");
    for example in snapshot["examples"].as_array().unwrap() {
        let read: Snapshot = serde_json::from_value(example.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), *example);
    }
    // A view the fold gives is what the contract records.
    let mut recorded = snapshot["examples"][0].clone();
    recorded["ledger"] = serde_json::to_value(view(&State::fold(&history()))).unwrap();
    assert!(jsonschema::validator_for(&snapshot)
        .unwrap()
        .is_valid(&recorded));
    assert_examples("board.v1.json");
}

/// A machine whose release does not declare the ledger's types still takes in and reads a ledger that holds them.
#[test]
fn a_store_without_the_ledger_types_reads_them() {
    use fgos_store_core::{
        memory::MemoryClone,
        ports::ledger::{EventInput, Ledger},
    };

    let present = contract("event-streams.v1.json");
    let mut previous = present.clone();
    previous.as_object_mut().unwrap().remove("ledgers");
    previous["types"].as_array_mut().unwrap().retain(|r| {
        !r["type"]
            .as_str()
            .unwrap()
            .starts_with("supervision.ledger-")
    });
    let present = MemoryClone::new(&[&present.to_string()], 1).unwrap();
    let previous = MemoryClone::new(&[&previous.to_string()], 2).unwrap();

    let examples = contract("allocation-ledger.v1.json");
    let events: Vec<EventInput> = examples["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| EventInput {
            event_type: e["type"].as_str().unwrap().into(),
            schema_version: 1,
            payload: e["payload"].clone(),
            ts: "2026-12-26T10:00:00.000Z".into(),
        })
        .collect();
    assert!(
        previous.ledger(STREAM).unwrap().append(&events).is_err(),
        "the previous release does not know these types"
    );
    present.ledger(STREAM).unwrap().append(&events).unwrap();
    previous.exchange(&present).unwrap();

    let read = previous
        .ledger(STREAM)
        .unwrap()
        .read(&Default::default())
        .unwrap();
    assert_eq!(
        read.events
            .iter()
            .map(|e| e.event_type.as_str())
            .collect::<Vec<_>>(),
        events
            .iter()
            .map(|e| e.event_type.as_str())
            .collect::<Vec<_>>()
    );
}

/// The store keeps the fold as one row per record: read back and put together, it is the fold itself.
#[test]
fn the_fold_cut_into_parts_joins_back_into_itself() {
    let whole = State::fold(&history());
    let mut joined = State::default();
    for (key, value) in whole.parts() {
        joined.load(&key, &value).unwrap();
    }
    assert_eq!(joined, whole);
}

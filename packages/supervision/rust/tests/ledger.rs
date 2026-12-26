//! The allocation ledger's fold, its read-time filters and the three contracts beside it.

use std::collections::BTreeMap;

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
fn an_ended_entry_leaves_the_view_after_the_keep_time_and_stays_in_the_ledger_ids() {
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
    state.compact(NOW);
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
fn merging_overlapping_halves_equals_the_whole_also_after_old_events_were_pruned() {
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

    // What was older than the horizon is now only the kept state; newer events, and some old ones delivered again,
    // merge into it.
    let horizon = NOW - DAY;
    let (old, new): (Vec<_>, Vec<_>) = events.iter().cloned().partition(|e| e.at < horizon);
    let mut pruned_whole = whole.clone();
    pruned_whole.compact(horizon);
    assert_ne!(pruned_whole, whole);
    for seed in 0..50 {
        let mut kept = State::fold(&old);
        // The wait that names an ended entry is in the kept state when the entry's history goes.
        kept.merge(&State::fold(
            new.iter().filter(|e| matches!(e.body, Body::Wait(_))),
        ));
        kept.compact(horizon);
        let mut late = shuffled(&old, seed);
        late.truncate(seed as usize % old.len());
        late.extend(new.iter().cloned());
        kept.merge(&State::fold(&late));
        kept.compact(horizon);
        assert_eq!(kept, pruned_whole, "seed {seed}");
        assert_eq!(view(&kept), view(&whole), "seed {seed}");
    }

    let text = serde_json::to_string(&pruned_whole).unwrap();
    assert_eq!(serde_json::from_str::<State>(&text).unwrap(), pruned_whole);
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
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            example["payload"],
            "{kind}"
        );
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

#[cfg(target_os = "linux")]
mod previous_release {
    //! A release that does not register the ledger's types still reads a stream that holds them.
    use fgos_git::{GitDriver, ResolveRepo};
    use fgos_store::{
        append::{append, AppendRequest, EventInput},
        cursor::Cursor,
        layout::{Layout, StreamId},
        read::{read, ReadRequest},
        registry::{ConsumerContract, Registry},
    };
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};

    #[test]
    fn a_store_without_the_ledger_types_reads_them() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("sup-ledger-{}", std::process::id()));
        let root = dir.join("clone");
        fs::create_dir_all(&root).unwrap();
        for path in [&dir, &root] {
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert!(Command::new("git")
            .args(["init", "-q"])
            .arg(&root)
            .status()
            .unwrap()
            .success());
        let driver = GitDriver::new(&dir).unwrap();
        let ResolveRepo::Repository(repo) = driver.resolve_repo(&root, &root).unwrap() else {
            panic!("repository required")
        };
        let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
        fs::create_dir_all(layout.root.join("locks")).unwrap();
        for path in [layout.common_dir.join("fgos"), layout.root.join("locks")] {
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }

        let mut rows = super::contract("event-streams.v1.json");
        let new: ConsumerContract = serde_json::from_value(rows.clone()).unwrap();
        rows["types"].as_array_mut().unwrap().retain(|r| {
            !r["type"]
                .as_str()
                .unwrap()
                .starts_with("supervision.ledger-")
        });
        let mut present = Registry::default();
        present.register(new).unwrap();
        let mut previous = Registry::default();
        previous
            .register(serde_json::from_value(rows).unwrap())
            .unwrap();

        let stream = StreamId::parse(super::STREAM).unwrap();
        let examples = super::contract("allocation-ledger.v1.json");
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
        let nothing = Default::default();
        let request = |events| AppendRequest {
            stream: &stream,
            events,
            cursor: &nothing,
            writer: "ledger-test",
            machine: "00000000000000aa",
            held_ranks: &[],
        };
        assert!(
            append(&layout, &previous, request(&events)).is_err(),
            "the previous release does not know these types"
        );
        let written = append(&layout, &present, request(&events)).unwrap();
        let result = read(
            &driver,
            &repo,
            ReadRequest {
                machine: "00000000000000aa",
                layout: &layout,
                origin: &written.ack.origin,
                streams: std::slice::from_ref(&stream),
                cursor: &Cursor::default(),
                folded: &[],
                project: true,
            },
        )
        .unwrap();
        let types: Vec<&str> = result
            .sequence
            .iter()
            .map(|e| e.event_type.as_str())
            .collect();
        assert_eq!(
            types,
            events
                .iter()
                .map(|e| e.event_type.as_str())
                .collect::<Vec<_>>()
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}

//! The keeper's rules own these proofs; the wake boundary gets one sequencing/wiring proof.
use fgos_supervision::{
    keeper::{
        self, Action, ActorState, Caps, Decision, History, Input, Need, Players, Raise, Record,
        Snapshot,
    },
    portfolio::Plan,
    queue::{QueueError, RaisedEvent},
    wake::{
        self, Activity, Admission, Capacity, Clock, Drain, Holder, Identity, Portfolio, Project,
        ProjectInfo, Settings, StartSession, StopSession, Telemetry, Trigger, WakeLog, WakeSpan,
        WakeState,
    },
};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
};

fn input(step: &str) -> Input {
    Input {
        record: serde_json::from_value(json!({
            "item": "case:a", "step": step,
            "needs": {"kind": "capability", "ref": "edit"}
        }))
        .unwrap(),
        item_closed: false,
        actor: ActorState::NotLive,
    }
}
fn caps(starts: usize) -> Caps {
    Caps {
        starts: starts.into(),
        takes: BTreeMap::new(),
        held: BTreeMap::new(),
        due: BTreeSet::new(),
    }
}
fn decide(records: &[Input], past: &[Decision]) -> Vec<Decision> {
    keeper::decide(records, past, &caps(10))
}
/// The queue id of the `due` event the scheduler raises for a record's timed wait.
fn due_event(record: &Input) -> String {
    let (reference, at) = keeper::wait_entry(&record.record).expect("a timed wait");
    keeper::due_event_id(&keeper::due_stable_id(
        keeper::WAIT_DUE_KIND,
        &reference,
        at,
    ))
}
/// Decides with the `due` events of `released` open.
fn decide_released(records: &[Input], released: &[&Input]) -> Vec<Decision> {
    let mut caps = caps(10);
    caps.due = released.iter().map(|r| due_event(r)).collect();
    keeper::decide(records, &[], &caps)
}
fn wait(until: Option<&str>) -> Input {
    let mut value =
        json!({"item": "case:a", "step": "wait", "waitingOn": {"kind": "person", "ref": "q-a"}});
    if let Some(until) = until {
        value["waitingOn"]["until"] = json!(until);
    }
    Input {
        record: serde_json::from_value(value).unwrap(),
        ..input("wait")
    }
}

#[test]
fn two_parallel_steps_of_one_item_start_independently_and_duplicate_projections_do_not() {
    // No prior keeper exists: this is the owning proof of the per-step key, not an item-level cap.
    let records = [input("colour"), input("sound"), input("colour")];
    let decisions = decide(&records, &[]);
    assert_eq!(
        decisions
            .iter()
            .map(|d| (d.step.as_str(), &d.action))
            .collect::<Vec<_>>(),
        [("colour", &Action::Start), ("sound", &Action::Start)]
    );
    assert!(decisions.iter().all(|d| d.reason == "actionable"));
}

#[test]
fn unchanged_holds_alarms_and_live_delivery_are_recorded_once_across_ticks() {
    // History deduplicates unchanged open decisions, including effects, not only alarms.
    let mut missing = input("missing");
    missing.record.needs = None;
    let mut orphan = input("orphan");
    orphan.item_closed = true;
    let mut capped = input("capped");
    capped.record.needs.as_mut().unwrap().max_rounds = Some(0);
    let mut held = input("held");
    held.actor = ActorState::Unknown;
    let mut live = input("live");
    live.actor = ActorState::Live;
    let mut f = Fake {
        records: vec![missing, orphan, capped, held, live],
        ..Fake::default()
    };
    for tick in 100..103 {
        let decisions = wake::run_keeper(&f.ports(), tick).unwrap();
        if tick == 100 {
            assert_eq!(
                decisions
                    .iter()
                    .map(|d| d.reason.as_str())
                    .collect::<Vec<_>>(),
                [
                    "needs-missing",
                    "orphan-record",
                    "round-cap",
                    "identity-unknown",
                    "actor-live"
                ]
            );
        } else {
            assert!(decisions.is_empty());
        }
    }
    assert_eq!(f.past.borrow().len(), 5, "no repeated history appends");
    assert_eq!(f.events.borrow().len(), 3, "no repeated raises");
    assert_eq!(
        f.calls
            .borrow()
            .iter()
            .filter(|c| *c == "wake-player")
            .count(),
        1
    );
    // A different latest decision re-arms an open hold.
    let mut intervening = f.past.borrow()[3].clone();
    intervening.reason = "resource-held".into();
    f.past.borrow_mut().push(intervening);
    assert_eq!(
        wake::run_keeper(&f.ports(), 103).unwrap()[0].reason,
        "identity-unknown"
    );
    f.records[3].record.outcome = Some(keeper::Outcome::Done);
    assert!(wake::run_keeper(&f.ports(), 104).unwrap().is_empty());
}

#[test]
fn a_timed_wait_holds_its_record_until_the_scheduler_event_for_its_until_is_open() {
    // The keeper reads no clock: a wait with an `until` holds its record whatever the instant, and is released
    // only by the `due` event of its own entry (same caps, live wake, unknown hold once released). A wait with
    // no `until` (a person, an event) is never released by an event. Source-specific question answers belong to
    // sources.
    for until in [
        None,
        Some("1970-01-01T00:00:00Z"),
        Some("1970-01-01T00:01:41Z"),
        Some("2999-01-01T00:00:00Z"),
    ] {
        let mut record = wait(until);
        record.record.needs = input("a").record.needs;
        assert!(decide(std::slice::from_ref(&record), &[]).is_empty());
        let other = {
            let mut o = wait(Some("2998-01-01T00:00:00Z"));
            o.record.needs = input("a").record.needs;
            o
        };
        assert!(
            decide_released(std::slice::from_ref(&record), &[&other]).is_empty(),
            "another entry's event releases nothing"
        );
    }
    let mut due = wait(Some("1970-01-01T00:01:40Z"));
    due.record.needs = input("a").record.needs;
    let started = decide_released(std::slice::from_ref(&due), &[&due]);
    assert_eq!(started.len(), 1);
    assert_eq!(
        (&started[0].action, started[0].reason.as_str()),
        (&Action::Start, "actionable")
    );
    let mut live = due.clone();
    live.actor = ActorState::Live;
    assert_eq!(decide_released(&[live], &[&due])[0].action, Action::Wake);
    let mut unknown = due.clone();
    unknown.actor = ActorState::Unknown;
    assert_eq!(
        decide_released(&[unknown], &[&due])[0].reason,
        "identity-unknown"
    );
    let mut over = due.clone();
    over.record.needs.as_mut().unwrap().max_rounds = Some(0);
    assert_eq!(decide_released(&[over], &[&due])[0].reason, "round-cap");
    // A released wait with no need still asks for judgement, never an invented player.
    let mut bare = wait(Some("1970-01-01T00:01:40Z"));
    bare.record.needs = None;
    assert_eq!(
        decide_released(&[bare.clone()], &[&bare])[0].reason,
        "needs-missing"
    );
}

#[test]
fn an_unseen_owner_question_record_starts_the_secretary_when_she_is_not_live() {
    let mut record = input("owner-input");
    record.record.item = "secretary".into();
    record.record.needs =
        serde_json::from_value(json!({"kind": "role", "ref": "head:secretary-miu"})).unwrap();
    let decisions = decide(std::slice::from_ref(&record), &[]);
    assert_eq!(
        (&decisions[0].action, decisions[0].reason.as_str()),
        (&Action::Start, "actionable")
    );
    record.actor = ActorState::Live;
    assert_eq!(decide(&[record], &[])[0].action, Action::Wake);
}

#[test]
fn a_second_new_owner_question_wakes_the_live_secretary_again() {
    let mut first = input("owner-input:q-1");
    first.record.item = "secretary".into();
    first.record.needs =
        serde_json::from_value(json!({"kind": "role", "ref": "head:secretary-miu"})).unwrap();
    first.actor = ActorState::Live;
    let decisions = decide(std::slice::from_ref(&first), &[]);
    assert_eq!(decisions[0].action, Action::Wake);
    // The same question is the same decision; a newer one is a new decision.
    assert!(decide(std::slice::from_ref(&first), &decisions).is_empty());
    let mut second = first.clone();
    second.record.step = "owner-input:q-2".into();
    let again = decide(&[second], &decisions);
    assert_eq!((again.len(), &again[0].action), (1, &Action::Wake));
}

#[derive(Default)]
struct Heads {
    activity: BTreeMap<String, Activity>,
    idle: BTreeMap<String, i64>,
    slept: RefCell<Vec<keeper::SleepOrder>>,
    held: std::collections::BTreeSet<String>,
}
impl keeper::Sleepers for Heads {
    fn may_retire(&self, role: &str) -> bool {
        !self.held.contains(role)
    }
    fn activity(&self, role: &str) -> Activity {
        self.activity
            .get(role)
            .copied()
            .unwrap_or(Activity::Unknown)
    }
    fn idle_secs(&self, role: &str, _: i64) -> Option<i64> {
        self.idle.get(role).copied()
    }
    fn sleep(&self, order: &keeper::SleepOrder) -> Result<(), String> {
        self.slept.borrow_mut().push(order.clone());
        Ok(())
    }
}

fn waiting_head(role: &str, step: &str, wait: Value) -> Input {
    Input {
        record: serde_json::from_value(json!({
            "item": "plan-x", "step": step, "waitingOn": wait,
            "needs": {"kind": "role", "ref": role}
        }))
        .unwrap(),
        item_closed: false,
        actor: ActorState::Live,
    }
}

#[test]
fn an_idle_live_head_whose_records_all_wait_sleeps_until_the_earliest_wait_and_nobody_else_does() {
    let settings = keeper::SleepSettings {
        conversation_max_sec: 3600,
        conversation_personas: vec!["secretary".into(), "shaper".into()],
    };
    let time = |until: &str| json!({"kind": "time", "ref": "t", "until": until});
    let person = json!({"kind": "person", "ref": "q-1"});
    let lead = "head:lead-plan-x";
    let mut heads = Heads::default();
    for role in [
        lead,
        "head:lead-active",
        "head:secretary-miu",
        "head:shaper-late",
    ] {
        heads.activity.insert(role.into(), Activity::Idle);
    }
    heads
        .activity
        .insert("head:lead-busy".into(), Activity::Busy);
    heads
        .activity
        .insert("head:lead-unknown".into(), Activity::Unknown);
    heads.idle.insert("head:secretary-miu".into(), 3599);
    heads.idle.insert("head:shaper-late".into(), 3600);
    let mut active = waiting_head("head:lead-active", "a", person.clone());
    active.record.waiting_on = None;
    let mut gone = waiting_head("head:lead-gone", "lead", person.clone());
    gone.actor = ActorState::NotLive;
    let records = vec![
        waiting_head(lead, "lead", time("1970-01-01T05:00:00Z")),
        waiting_head(lead, "second", time("1970-01-01T02:00:00Z")),
        waiting_head("head:lead-busy", "lead", person.clone()),
        waiting_head("head:lead-unknown", "lead", person.clone()),
        active,
        gone,
        waiting_head("head:secretary-miu", "owner", person.clone()),
        waiting_head("head:shaper-late", "owner", person),
    ];
    let orders = keeper::sleep_orders(&records, &BTreeSet::new(), 100, &settings, &heads);
    assert_eq!(
        orders
            .iter()
            .map(|o| (o.role.as_str(), o.wake_at.as_str()))
            .collect::<Vec<_>>(),
        [
            // The earliest wait of the head's records; a head waiting only on a person gets the limit.
            ("head:lead-plan-x", "1970-01-01T02:00:00Z"),
            ("head:shaper-late", "1970-01-01T01:01:40.000Z"),
        ]
    );
    assert_eq!(orders[0].records.len(), 2);
    // A wait released by its `due` event is actionable, not a wait: the head stays for the start path.
    let due = [waiting_head(lead, "lead", time("1970-01-01T00:01:40Z"))];
    let released: BTreeSet<String> = [due_event(&due[0])].into();
    assert!(keeper::sleep_orders(&due, &released, 100, &settings, &heads).is_empty());
    assert_eq!(
        keeper::run_sleeps(&records, &BTreeSet::new(), 100, &settings, &heads).len(),
        2
    );
    assert_eq!(heads.slept.borrow().len(), 2);
}

#[derive(Default)]
struct Releases {
    active: Option<String>,
    started: BTreeMap<String, String>,
    ordered: RefCell<BTreeMap<String, String>>,
    rotated: RefCell<Vec<keeper::ReleaseOrder>>,
}
impl keeper::Releases for Releases {
    fn active(&self) -> Option<String> {
        self.active.clone()
    }
    fn started_on(&self, role: &str) -> Option<String> {
        self.started.get(role).cloned()
    }
    fn ordered(&self, role: &str) -> Option<String> {
        self.ordered.borrow().get(role).cloned()
    }
    fn rotate(&self, order: &keeper::ReleaseOrder) -> Result<(), String> {
        self.ordered
            .borrow_mut()
            .insert(order.role.clone(), order.activation.clone());
        self.rotated.borrow_mut().push(order.clone());
        Ok(())
    }
}

fn live_head(role: &str) -> Input {
    let mut head = waiting_head(role, "lead", json!({"kind": "time", "ref": "t"}));
    head.record.waiting_on = None;
    head
}

fn pairs(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

#[test]
fn a_head_on_an_old_release_is_rotated_once_when_idle_never_mid_turn_and_a_current_head_never() {
    let records = [
        live_head("head:lead-stale-idle"),
        live_head("head:lead-stale-busy"),
        live_head("head:lead-unrecorded"),
        live_head("head:lead-current"),
    ];
    let heads = Heads {
        activity: [
            ("head:lead-stale-idle", Activity::Idle),
            ("head:lead-stale-busy", Activity::Busy),
            ("head:lead-unrecorded", Activity::Idle),
            ("head:lead-current", Activity::Idle),
        ]
        .into_iter()
        .map(|(r, a)| (r.to_owned(), a))
        .collect(),
        ..Heads::default()
    };
    let started = pairs(&[
        ("head:lead-stale-idle", "act-a"),
        ("head:lead-stale-busy", "act-a"),
        ("head:lead-current", "act-b"),
    ]);
    let releases = Releases {
        active: Some("act-b".into()),
        started: started.clone(),
        ..Releases::default()
    };
    let none = Default::default();
    let running = keeper::record_heads(&records);
    keeper::run_release_rotations(&running, &none, &heads, &releases);
    let roles: Vec<String> = releases
        .rotated
        .borrow()
        .iter()
        .map(|o| o.role.clone())
        .collect();
    assert_eq!(roles, ["head:lead-stale-idle", "head:lead-unrecorded"]);
    assert!(releases
        .rotated
        .borrow()
        .iter()
        .all(|o| o.activation == "act-b"));
    // The same head and activation are never ordered twice, though the records still show the old start.
    keeper::run_release_rotations(&running, &none, &heads, &releases);
    assert_eq!(releases.rotated.borrow().len(), 2);
    // A new active activation is a new order for the same head.
    let next = Releases {
        active: Some("act-c".into()),
        started: started.clone(),
        ordered: releases.ordered.clone(),
        ..Releases::default()
    };
    keeper::run_release_rotations(&keeper::record_heads(&records), &none, &heads, &next);
    assert!(next
        .rotated
        .borrow()
        .iter()
        .any(|o| o.role == "head:lead-stale-idle" && o.activation == "act-c"));
    // A head another rule ended this tick, or a project with no active activation, gets none.
    let skip = ["head:lead-stale-idle".to_owned()].into();
    let fresh = Releases {
        active: Some("act-b".into()),
        started: started.clone(),
        ..Releases::default()
    };
    keeper::run_release_rotations(&keeper::record_heads(&records), &skip, &heads, &fresh);
    assert!(fresh
        .rotated
        .borrow()
        .iter()
        .all(|o| o.role != "head:lead-stale-idle"));
    // A head held by its talk is neither rotated nor marked ordered, so a later tick asks again.
    let holding = Heads {
        held: ["head:lead-stale-idle".to_owned()].into(),
        activity: heads.activity.clone(),
        ..Heads::default()
    };
    let again = Releases {
        active: Some("act-b".into()),
        started: started.clone(),
        ..Releases::default()
    };
    keeper::run_release_rotations(&keeper::record_heads(&records), &none, &holding, &again);
    assert!(again
        .rotated
        .borrow()
        .iter()
        .all(|o| o.role != "head:lead-stale-idle"));
    assert!(!again.ordered.borrow().contains_key("head:lead-stale-idle"));
    let unreadable = Releases {
        started,
        ..Releases::default()
    };
    assert!(
        keeper::release_orders(&keeper::record_heads(&records), &none, &heads, &unreadable)
            .is_empty()
    );
}

struct Logins {
    accounts: BTreeMap<String, String>,
    refreshed: RefCell<Vec<String>>,
}
impl keeper::Logins for Logins {
    fn account_of(&self, role: &str) -> Option<String> {
        self.accounts.get(role).cloned()
    }
    fn refresh(&self, account: &str) -> Result<(), String> {
        self.refreshed.borrow_mut().push(account.to_owned());
        if account == "claude/bad" {
            Err("failed".into())
        } else {
            Ok(())
        }
    }
}

#[test]
fn each_account_with_a_live_head_is_refreshed_once_and_a_failed_account_blocks_no_other() {
    let mut dead = live_head("head:lead-dead");
    dead.actor = ActorState::NotLive;
    let records = [
        live_head("head:lead-a1"),
        live_head("head:lead-a2"),
        live_head("head:lead-b"),
        live_head("head:lead-bad"),
        live_head("head:lead-none"),
        dead,
    ];
    let logins = Logins {
        accounts: pairs(&[
            ("head:lead-a1", "claude/a"),
            ("head:lead-a2", "claude/a"),
            ("head:lead-b", "claude/b"),
            ("head:lead-bad", "claude/bad"),
            ("head:lead-dead", "claude/gone"),
        ]),
        refreshed: RefCell::new(Vec::new()),
    };
    let results = keeper::refresh_logins(&keeper::record_heads(&records), &logins);
    assert_eq!(
        *logins.refreshed.borrow(),
        ["claude/a", "claude/b", "claude/bad"]
    );
    assert_eq!(results.iter().filter(|(_, r)| r.is_err()).count(), 1);
}

#[test]
fn a_running_head_no_keeper_record_names_is_still_rotated_and_refreshed() {
    let running: std::collections::BTreeSet<String> = ["head:secretary-miu".to_owned()].into();
    let heads = Heads {
        activity: [("head:secretary-miu".to_owned(), Activity::Idle)].into(),
        ..Heads::default()
    };
    let releases = Releases {
        active: Some("act-b".into()),
        ..Releases::default()
    };
    keeper::run_release_rotations(&running, &Default::default(), &heads, &releases);
    assert_eq!(releases.rotated.borrow().len(), 1);
    let logins = Logins {
        accounts: pairs(&[("head:secretary-miu", "claude/a")]),
        refreshed: RefCell::new(Vec::new()),
    };
    keeper::refresh_logins(&running, &logins);
    assert_eq!(*logins.refreshed.borrow(), ["claude/a"]);
}

#[test]
fn an_actionable_record_without_needs_requires_judgement() {
    // New rule: a domain must supply the need; the keeper never invents a player.
    let mut record = input("judge");
    record.record.needs = None;
    let decisions = decide(&[record], &[]);
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].reason, "needs-missing");
    assert!(
        matches!(&decisions[0].action, Action::Raise { event, .. } if event == "needs-judgement")
    );
}

// No other test proves it: a record that has no need on purpose (an all-parked plan, a case-run hop) used to raise
// the same `needs-missing` judgement as a record whose source forgot its need.
#[test]
fn a_record_with_no_need_and_a_hold_reason_is_held_without_raising() {
    let mut parked = input("parked");
    parked.record.needs = None;
    parked.record.hold = Some("all-parked".into());
    let decisions = decide(&[parked.clone()], &[]);
    assert_eq!(decisions.len(), 1);
    assert_eq!(
        (&decisions[0].action, decisions[0].reason.as_str()),
        (&Action::Hold, "all-parked")
    );
    // The unchanged hold is recorded once.
    assert!(decide(&[parked], &decisions).is_empty());
}

#[test]
fn round_caps_count_only_starts_of_the_same_item_and_step_including_failed_attempts() {
    // The domain sets the cap; the keeper owns the comparison with its durable start history.
    let mut record = input("edit");
    record.record.needs.as_mut().unwrap().max_rounds = Some(2);
    let start = decide(&[record.clone()], &[]).remove(0);
    let mut past = vec![start.clone()];
    let mut other_step = start.clone();
    other_step.step = "other".into();
    let mut other_item = start.clone();
    other_item.item = "case:b".into();
    let mut wake = start.clone();
    wake.action = Action::Wake;
    past.extend([other_step, other_item, wake]);
    assert_eq!(decide(&[record.clone()], &past)[0].action, Action::Start);
    past.push(start);
    let result = decide(&[record.clone()], &past);
    assert_eq!(result[0].reason, "round-cap");
    assert!(matches!(&result[0].action, Action::Raise { event, .. } if event == "needs-judgement"));
    record.record.needs.as_mut().unwrap().max_rounds = Some(0);
    assert_eq!(decide(&[record], &[])[0].reason, "round-cap");
}

#[test]
fn an_orphan_requires_judgement_without_closing_or_starting_it() {
    // Only the source can close the item or record; even an unexpired orphan wait is reported.
    let mut record = wait(Some("1970-01-01T00:10:00Z"));
    record.item_closed = true;
    let original = record.record.clone();
    let decisions = decide(std::slice::from_ref(&record), &[]);
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].reason, "orphan-record");
    assert!(
        matches!(&decisions[0].action, Action::Raise { event, .. } if event == "needs-judgement")
    );
    assert_eq!(record.record, original);
    assert!(record.record.outcome.is_none());
}

#[test]
fn every_closed_outcome_suppresses_even_orphan_and_due_wait_decisions() {
    // Outcomes, not a domain status vocabulary, are the keeper's closure boundary.
    for outcome in ["done", "withdrawn", "wontfix", "cancelled"] {
        let mut record = wait(Some("1970-01-01T00:00:00Z"));
        record.record.outcome = Some(serde_json::from_value(json!(outcome)).unwrap());
        record.item_closed = true;
        assert!(decide(&[record], &[]).is_empty());
    }
}

#[test]
fn live_players_wake_without_a_start_slot_and_unknown_identity_never_means_free() {
    // Starts and wake delivery have distinct cap semantics, observed at this lowest layer.
    let mut live = input("live");
    live.actor = ActorState::Live;
    let mut unknown = input("unknown");
    unknown.actor = ActorState::Unknown;
    let records = [
        live,
        unknown,
        input("free"),
        input("over-budget"),
        input("resource"),
    ];
    let mut caps = caps(1);
    caps.held
        .insert(records[4].record.key(), "resource-held".into());
    let decisions = keeper::decide(&records, &[], &caps);
    assert_eq!(
        decisions
            .iter()
            .map(|d| (&d.action, d.reason.as_str()))
            .collect::<Vec<_>>(),
        [
            (&Action::Wake, "actor-live"),
            (&Action::Hold, "identity-unknown"),
            (&Action::Start, "actionable"),
            (&Action::Hold, "start-cap"),
            (&Action::Hold, "resource-held")
        ]
    );
}

#[test]
fn record_contract_fixtures_parse_and_unknown_fields_are_refused_by_name() {
    // These shared contract fixtures exercise the Rust decoder, not a JSON Schema validator.
    let contract: Value =
        serde_json::from_str(include_str!("../../contracts/scheduling-record.v1.json")).unwrap();
    for value in contract["examples"].as_array().unwrap() {
        let record: Record = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(record).unwrap(), *value);
    }
    for value in contract["x-invalidExamples"].as_array().unwrap() {
        assert!(
            serde_json::from_value::<Record>(value.clone()).is_err(),
            "accepted {value}"
        );
    }
    for value in contract["x-invalidExamples"]
        .as_array()
        .unwrap()
        .iter()
        .take(3)
    {
        let error = serde_json::from_value::<Record>(value.clone())
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown field `surprise`"), "{error}");
    }
}

#[derive(Default)]
struct Fake {
    records: Vec<Input>,
    past: RefCell<Vec<Decision>>,
    events: RefCell<Vec<RaisedEvent>>,
    calls: RefCell<Vec<String>>,
    fail: Cell<Option<&'static str>>,
    admitted: Cell<bool>,
    /// What every start is refused with.
    refusal: Cell<Option<&'static str>>,
}
impl Fake {
    fn call(&self, name: &str) -> Result<(), String> {
        self.calls.borrow_mut().push(name.into());
        if self.fail.get() == Some(name) {
            Err(format!("{name}-failed"))
        } else {
            Ok(())
        }
    }
    fn ports(&self) -> keeper::Ports<'_> {
        keeper::Ports {
            snapshot: self,
            history: self,
            players: self,
            raise: self,
        }
    }
}
impl Snapshot for Fake {
    fn read(&self) -> Result<(Vec<Input>, Caps), String> {
        self.call("snapshot")?;
        // The scheduler has raised the `due` event of every timed wait the fixture holds.
        let mut caps = caps(10);
        caps.due = self
            .records
            .iter()
            .map(|i| &i.record)
            .filter(|r| keeper::wait_entry(r).is_some())
            .map(|r| {
                let (reference, at) = keeper::wait_entry(r).unwrap();
                keeper::due_event_id(&keeper::due_stable_id(
                    keeper::WAIT_DUE_KIND,
                    &reference,
                    at,
                ))
            })
            .collect();
        Ok((self.records.clone(), caps))
    }
}
impl History for Fake {
    fn read(&self) -> Result<Vec<Decision>, String> {
        self.call("history")?;
        Ok(self.past.borrow().clone())
    }
    fn record(&self, decision: &Decision) -> Result<(), String> {
        self.call("record")?;
        self.past.borrow_mut().push(decision.clone());
        Ok(())
    }
}
impl Players for Fake {
    fn start(&self, _: &Decision, need: &Need) -> Result<(), String> {
        assert_eq!(need.reference, "edit");
        self.call("start-player")?;
        self.refusal.get().map_or(Ok(()), |why| Err(why.into()))
    }
    fn wake(&self, _: &Decision, need: &Need) -> Result<(), String> {
        assert_eq!(need.reference, "edit");
        self.call("wake-player")
    }
}
impl Raise for Fake {
    fn raise(&self, decision: &Decision, _: i64) -> Result<(), String> {
        self.call("raise")?;
        let Action::Raise { event, id } = &decision.action else {
            panic!("not a raise")
        };
        self.events.borrow_mut().push(RaisedEvent {
            id: id.clone(),
            kind: event.clone(),
            subject: decision.item.clone(),
            ts: String::new(),
            reason: decision.reason.clone(),
            next_command: String::new(),
        });
        Ok(())
    }
}

#[test]
fn failures_refuse_before_effects_and_failed_raises_retry_but_failed_starts_consume_a_round() {
    // This owns execution failure ordering; the composed wake gets only one wiring proof.
    for failure in ["snapshot", "history", "record"] {
        let f = Fake {
            records: vec![input("a")],
            ..Fake::default()
        };
        f.fail.set(Some(failure));
        assert_eq!(
            wake::run_keeper(&f.ports(), 100),
            Err(format!("{failure}-failed"))
        );
        assert!(!f.calls.borrow().iter().any(|c| c == "start-player"));
    }
    let f = Fake {
        records: vec![wait(Some("1970-01-01T00:00:00Z"))],
        ..Fake::default()
    };
    f.fail.set(Some("raise"));
    assert_eq!(
        wake::run_keeper(&f.ports(), 100),
        Err("raise-failed".into())
    );
    assert!(f.past.borrow().is_empty());
    f.fail.set(None);
    wake::run_keeper(&f.ports(), 101).unwrap();
    assert!(wake::run_keeper(&f.ports(), 102).unwrap().is_empty());
    assert_eq!(f.events.borrow().len(), 1);
    let mut r = input("a");
    r.record.needs.as_mut().unwrap().max_rounds = Some(1);
    let f = Fake {
        records: vec![r],
        ..Fake::default()
    };
    f.fail.set(Some("start-player"));
    assert_eq!(
        wake::run_keeper(&f.ports(), 100),
        Err("start-player-failed".into())
    );
    f.fail.set(None);
    assert_eq!(
        wake::run_keeper(&f.ports(), 101).unwrap()[0].reason,
        "round-cap"
    );
}

#[test]
fn a_start_the_seat_pool_refused_is_a_hold_that_costs_no_round_and_the_pass_goes_on() {
    let mut once = input("a");
    once.record.needs.as_mut().unwrap().max_rounds = Some(1);
    let f = Fake {
        records: vec![once, input("b")],
        ..Fake::default()
    };
    f.refusal.set(Some("lane-pool-full: no seat for the head"));
    wake::run_keeper(&f.ports(), 100).unwrap();
    let recorded: Vec<(String, Action, String)> = f
        .past
        .borrow()
        .iter()
        .map(|d| (d.step.clone(), d.action.clone(), d.reason.clone()))
        .collect();
    let start = |step: &str| (step.to_owned(), Action::Start, "actionable".to_owned());
    let hold = |step: &str| (step.to_owned(), Action::Hold, "lane-pool-full".to_owned());
    assert_eq!(recorded, [start("a"), hold("a"), start("b"), hold("b")]);
    // The one function both round counters use: this one and the standing-order planner cap of the host.
    assert_eq!(keeper::rounds(&f.past.borrow(), "case:a", "a"), 0);
    f.refusal.set(None);
    let next = wake::run_keeper(&f.ports(), 101).unwrap();
    assert_eq!(next[0].action, Action::Start, "{next:?}");
    assert_eq!(keeper::rounds(&f.past.borrow(), "case:a", "a"), 1);
    f.refusal.set(Some("lease-refused"));
    assert_eq!(
        wake::run_keeper(&f.ports(), 102),
        Err("lease-refused".into())
    );
}

#[test]
fn with_a_level_a_full_pool_holds_the_starts_that_take_a_seat_and_no_other() {
    let records = [input("lead"), input("worker"), input("shaper")];
    let mut full = caps(0);
    full.takes = BTreeMap::from([
        (
            records[0].record.key(),
            keeper::Seat::Head("head:lead-a".into()),
        ),
        (records[1].record.key(), keeper::Seat::Worker),
    ]);
    let reasons = |caps: &Caps| {
        keeper::decide(&records, &[], caps)
            .into_iter()
            .map(|d| d.reason)
            .collect::<Vec<_>>()
    };
    full.starts = keeper::Starts::Seats {
        heads: 0,
        workers: 0,
    };
    assert_eq!(reasons(&full), ["start-cap", "start-cap", "actionable"]);
    // Each kind has its own number.
    full.starts = keeper::Starts::Seats {
        heads: 1,
        workers: 0,
    };
    assert_eq!(reasons(&full), ["actionable", "start-cap", "actionable"]);
    // With no level one number counts every start.
    full.starts = keeper::Starts::Shared(1);
    assert_eq!(reasons(&full), ["actionable", "start-cap", "start-cap"]);
}

impl Project for Fake {
    fn project(&self) -> Option<ProjectInfo> {
        Some(ProjectInfo {
            id: "p".into(),
            handle: "project".into(),
        })
    }
}
impl Identity for Fake {
    fn holder(&self, _: &str) -> Holder {
        Holder::NotLive
    }
    fn lead_roles(&self, _: &str) -> Result<Vec<String>, String> {
        Ok(vec![])
    }
}
impl StartSession for Fake {
    fn start(&self, persona: &str, _: &str) -> Result<(), String> {
        self.call(&format!("start-{persona}"))
    }
}
impl StopSession for Fake {
    fn activity(&self, _: &str, _: &str) -> Activity {
        Activity::Unknown
    }
    fn stop(&self, _: &str, _: &str) -> Result<(), String> {
        panic!("no finished heads")
    }
}
impl Portfolio for Fake {
    fn read(&self) -> Result<(Vec<Plan>, Vec<String>), String> {
        Ok((
            vec![Plan {
                dir: "plan-a".into(),
                title: "A".into(),
                status: "ready".into(),
                priority: "P1".into(),
                created: "2026-11-26".into(),
                blocked_by: vec![],
                footprint: vec!["src/a".into()],
                source: vec!["p-a".into()],
                lead: None,
                host: None,
                prefer_host: None,
                lane: None,
                phases: vec![],
            }],
            vec![],
        ))
    }
}
impl Admission for Fake {
    fn machine(&self) -> Result<String, String> {
        Ok("m1".to_owned())
    }
    fn goal_limits(&self) -> Result<fgos_supervision::pull_notice::GoalLimits, String> {
        Ok(fgos_supervision::pull_notice::GoalLimits {
            min_active: 0,
            review_days: 30,
        })
    }
    fn work(&self, _: &[Plan]) -> Result<fgos_supervision::pull_order::Work, String> {
        // `plan-a` names the committed item `p-a` (ceiling `execute`).
        let item = serde_json::from_value(serde_json::json!({
            "id": "p-a", "title": "a", "domain": "coding", "work_type": "feature", "priority": "P1",
            "area": "work", "status": "todo", "status_category": "todo", "created": "2026-11-26",
            "ceiling": "execute", "links": {},
        }))
        .unwrap();
        let mut work = fgos_supervision::pull_order::Work::default();
        work.view.items.insert("p-a".to_owned(), item);
        Ok(work)
    }
    fn capacity(&self) -> Result<Capacity, String> {
        Ok(Capacity {
            max_leads: 2,
            fast_lane_leads: 0,
            head_seats: 2,
            due_leads: BTreeSet::new(),
        })
    }
    fn admit(&self, _: &Plan, _: &str) -> Result<(), fgos_supervision::wake::AdmitRefusal> {
        self.admitted.set(true);
        self.call("admit").map_err(Into::into)
    }
}
impl Drain for Fake {
    fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
        Ok(self.events.borrow().clone())
    }
    fn raise(
        &self,
        events: Vec<RaisedEvent>,
    ) -> Result<Vec<fgos_supervision::queue::Raised>, QueueError> {
        Ok(events
            .iter()
            .map(|_| fgos_supervision::queue::Raised::New)
            .collect())
    }
    fn mark_handled(&self, _: &[String], _: &str) -> Result<usize, QueueError> {
        Ok(0)
    }
}
impl WakeLog for Fake {
    fn load(&self) -> WakeState {
        WakeState::default()
    }
    fn save(&self, _: WakeState) -> Result<(), String> {
        Ok(())
    }
}
impl Clock for Fake {
    fn now(&self) -> i64 {
        100
    }
}
impl Telemetry for Fake {
    fn emit(&self, _: &WakeSpan) {}
}

#[cfg(target_os = "linux")]
#[test]
fn the_queue_adapter_encodes_logical_ids_stably_without_colliding_domain_keys() {
    // Queue boundary proof: use the real raise door, including deduplication after handling.
    use fgos_event_store::layout::Layout;
    use fgos_supervision::queue::Queue;
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};
    let root =
        fgos_process::test_support::temp_dir().join(format!("keeper-queue-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let fixture = Fixture(root);
    let output = Command::new("git")
        .args(["init", "-q"])
        .arg(&fixture.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let layout = Layout::from_common_dir(Some(&fixture.0.join(".git"))).unwrap();
    let fence = fixture.0.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
    fs::create_dir_all(layout.root.join("locks")).unwrap();
    for path in [layout.common_dir.join("fgos"), layout.root.join("locks")] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let queue = Queue::open(&layout, "keeper-test", "keeper-test").unwrap();
    let mut decision = Decision {
        item: "a:b".into(),
        step: "c".into(),
        reason: "needs-missing".into(),
        action: Action::Raise {
            event: "needs-judgement".into(),
            id: "judgement:a:b:c".into(),
        },
    };
    Raise::raise(&queue, &decision, 100).unwrap();
    let events = queue.unhandled().unwrap();
    assert_eq!(events.len(), 1);
    assert!(fgos_supervision::queue::valid_id(&events[0].id));
    assert_eq!(events[0].kind, "needs-judgement");
    assert_eq!(events[0].reason, "needs-missing");
    queue.mark_handled(&[events[0].id.clone()], "test").unwrap();
    Raise::raise(&queue, &decision, 101).unwrap();
    assert!(queue.unhandled().unwrap().is_empty());
    decision.item = "a".into();
    decision.step = "b:c".into();
    Raise::raise(&queue, &decision, 102).unwrap();
    assert_eq!(queue.unhandled().unwrap().len(), 1);
    assert_ne!(queue.unhandled().unwrap()[0].id, events[0].id);
}

#[test]
fn the_wake_door_admits_then_runs_keeper_ports_and_only_then_considers_supervisor_judgement() {
    // One boundary proof: rules above own individual scheduling cases; here verify the composition.
    let start = input("start");
    let mut closed = start.clone();
    closed.record.outcome = Some(keeper::Outcome::Done);
    closed.record.needs = None;
    let mut duplicate = start.clone();
    duplicate.record.needs.as_mut().unwrap().reference = "wrong-player".into();
    let mut live = input("live");
    live.actor = ActorState::Live;
    let mut judge = input("judge");
    judge.record.needs = None;
    let f = Fake {
        records: vec![closed, start, duplicate, live, judge],
        ..Fake::default()
    };
    let admission = wake::Ports {
        project: &f,
        identity: &f,
        start: &f,
        stop: &f,
        portfolio: &f,
        admission: &f,
        queue: &f,
        log: &f,
        clock: &f,
        telemetry: &f,
    };
    let settings = Settings {
        active_interval_sec: 60,
        idle_interval_sec: 900,
        overdue_factor: 3,
        wake_failure_limit: 3,
    };
    let ports = wake::ScheduledPorts {
        admission: &admission,
        keeper: f.ports(),
        moot: &|| {},
    };
    assert_eq!(
        wake::wake(
            &ports,
            &settings,
            Trigger {
                trigger: "tick",
                subject: "row"
            }
        ),
        wake::WakeOutcome::Started
    );
    assert!(f.admitted.get());
    assert_eq!(
        *f.calls.borrow(),
        [
            "admit",
            // Admission starts no lead (DB6 cut 1): the keeper's plans source starts it after admission.
            "snapshot",
            "history",
            "record",
            "start-player",
            "record",
            "wake-player",
            "raise",
            "record",
            "start-supervisor"
        ]
    );
    let registry: Value =
        serde_json::from_str(include_str!("../../contracts/event-streams.v1.json")).unwrap();
    for d in f.past.borrow().iter() {
        assert!(registry["types"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["type"] == d.event_type()));
        assert_eq!(
            serde_json::from_value::<Decision>(serde_json::to_value(d).unwrap()).unwrap(),
            *d
        );
    }
}

struct NoHeads;
impl fgos_supervision::sources::Heads for NoHeads {
    fn state(&self, _: &str) -> ActorState {
        ActorState::NotLive
    }
    fn sleep_until(&self, _: &str) -> Option<String> {
        None
    }
}

fn dead_lead_plan(dir: &str, host: Option<&str>) -> Plan {
    let mut plan = fgos_supervision::portfolio::read_plan(
        dir,
        &format!("---\ntitle: T\npriority: P1\nstatus: running\nlead: head:lead-{dir}\n---\n| id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n| 1 | Build | - | src/x | 1 | ready |\n"),
    )
    .unwrap();
    plan.host = host.map(str::to_owned);
    plan
}

#[test]
fn the_keeper_never_starts_a_plan_running_elsewhere_and_raises_a_dead_unnamed_one_for_judgement() {
    use fgos_supervision::sources::{Plans, Source};
    let all = [
        dead_lead_plan("here", Some("m1")),
        dead_lead_plan("away", Some("m2")),
        dead_lead_plan("unnamed", None),
    ];
    let watched = fgos_supervision::portfolio::keeper_plans(&all, "m1", &|_| true);
    let records = Plans {
        plans: &watched,
        heads: &NoHeads,
    }
    .records()
    .unwrap();
    let inputs: Vec<Input> = records
        .into_iter()
        .map(|record| Input {
            record,
            item_closed: false,
            actor: ActorState::NotLive,
        })
        .collect();
    let caps = Caps {
        starts: 5.into(),
        takes: BTreeMap::new(),
        held: BTreeMap::new(),
        due: BTreeSet::new(),
    };
    let decided: Vec<(String, String)> = keeper::decide(&inputs, &[], &caps)
        .into_iter()
        .map(|d| (d.item, d.reason))
        .collect();
    assert_eq!(
        decided,
        vec![
            ("here".to_owned(), "actionable".to_owned()),
            ("unnamed".to_owned(), "needs-missing".to_owned()),
        ]
    );
}

struct Owners {
    sessions: Vec<&'static str>,
    successor: Option<&'static str>,
}
impl keeper::Recipients for Owners {
    fn is_session(&self, reference: &str) -> bool {
        self.sessions.contains(&reference)
    }
    fn successor(&self, _: &str) -> Option<String> {
        self.successor.map(str::to_owned)
    }
}
fn need(kind: &str, reference: &str) -> Need {
    serde_json::from_value(json!({"kind": kind, "ref": reference})).unwrap()
}

#[test]
fn a_wake_skips_a_run_or_capability_by_name_and_still_mails_a_full_session_id() {
    let orphan = Owners {
        sessions: vec![],
        successor: None,
    };
    // A run reference is no session, whatever its shape: skipped by name, never guessed at.
    for run in [
        "run_unit-run-1796378440872-f4c89dc1/producer/1_01",
        "unit-run-1796378440872-f4c89dc1/producer/1",
        "unit-run-1796378440872-f4c89dc1",
    ] {
        assert_eq!(
            keeper::delivery(&need("actor", run), &orphan),
            keeper::Delivery::Skip("run-has-no-session"),
            "{run}"
        );
    }
    // A full Identity id (`<machine>/<local>`) is a session: it keeps going to its mailbox.
    let full = Owners {
        sessions: vec!["machine-1/sess-7"],
        successor: None,
    };
    assert_eq!(
        keeper::delivery(&need("actor", "machine-1/sess-7"), &full),
        keeper::Delivery::Send("machine-1/sess-7".into())
    );
    // A capability name is no session: skipped, not mailed to fail.
    assert_eq!(
        keeper::delivery(&need("capability", "edit"), &orphan),
        keeper::Delivery::Skip("capability-has-no-session")
    );
    // A live session is mailed as named; a gone one goes to its successor, or is skipped.
    let live = Owners {
        sessions: vec!["sess-1"],
        successor: Some("head:lead-x-y"),
    };
    assert_eq!(
        keeper::delivery(&need("actor", "sess-1"), &live),
        keeper::Delivery::Send("sess-1".into())
    );
    assert_eq!(
        keeper::delivery(&need("actor", "sess-gone"), &live),
        keeper::Delivery::Send("head:lead-x-y".into())
    );
    assert_eq!(
        keeper::delivery(&need("actor", "sess-gone"), &orphan),
        keeper::Delivery::Skip("successor-unknown")
    );
    assert_eq!(
        keeper::delivery(&need("role", "head:lead-a-b"), &orphan),
        keeper::Delivery::Send("head:lead-a-b".into())
    );
}

#[test]
fn a_refused_door_call_keeps_its_stdout_code_when_stderr_is_blank() {
    let refusal = r#"{"ok":false,"error":{"code":"unknown-name","message":"no such session"}}"#;
    assert_eq!(
        keeper::door_failure(1, refusal, "  "),
        "keeper-door-exit-1: unknown-name: no such session"
    );
    assert_eq!(
        keeper::door_failure(1, r#"{"code":"mailbox-refused"}"#, ""),
        "keeper-door-exit-1: mailbox-refused"
    );
    assert_eq!(
        keeper::door_failure(2, refusal, "boom\n"),
        "keeper-door-exit-2: boom"
    );
    assert_eq!(
        keeper::door_failure(3, "plain text\n", ""),
        "keeper-door-exit-3: plain text"
    );
}

/// The keeper's event rules over fake ports: what each open event leads to, one behaviour per test.
mod event_rules {
    use fgos_supervision::{
        keep::{
            self, action, parse_review_findings, Action, Claims, Cleanup, Followups, Ledger,
            Notifier, NotifyOutcome, Outcome, Report, Review, ReviewFinding, ReviewSettlement,
            Settings, State, StopOutcome, Wake, WakeOutcome,
        },
        portfolio::HeldClaim,
        queue::{event_id, QueueError, Raised, RaisedEvent},
        wake::{Clock, Drain},
    };
    use std::{cell::RefCell, collections::BTreeMap};

    /// The review's in-flight bound the fake review port reports, in seconds.
    const BOUND: i64 = 600;

    #[derive(Default)]
    struct World {
        now: RefCell<i64>,
        open: RefCell<BTreeMap<String, RaisedEvent>>,
        handled: RefCell<Vec<String>>,
        wakes: RefCell<Vec<String>>,
        wake_refuses: RefCell<bool>,
        /// `None` is no live supervisor; `Some(true)` idle, `Some(false)` busy.
        supervisor_idle: RefCell<Option<bool>>,
        stops: RefCell<u32>,
        notified: RefCell<Vec<String>>,
        notifier: RefCell<Option<NotifyOutcome>>,
        starts: RefCell<Vec<i64>>,
        start_fails: RefCell<bool>,
        unbindable: RefCell<Option<String>>,
        settled: RefCell<bool>,
        ended_without_answer: RefCell<bool>,
        findings: RefCell<Vec<ReviewFinding>>,
        reviews_done: RefCell<Vec<String>>,
        done_failures: RefCell<u32>,
        raise_refused: RefCell<bool>,
        claim: RefCell<Option<HeldClaim>>,
        taken: RefCell<Vec<String>>,
        lost_race: RefCell<bool>,
        take_over_fails: RefCell<bool>,
        state: RefCell<Option<State>>,
        failures: RefCell<Vec<(String, String, String)>>,
        /// The worktrees and branches the fake removal door took, as `worktree <path>` / `branch <name>`.
        removed: RefCell<Vec<String>>,
        /// The door keeps everything (undelivered, dirty or in use) while set.
        door_keeps: RefCell<bool>,
        /// The messages the digest sent.
        sent: RefCell<Vec<String>>,
        /// The persona each backlog row waits on, and the `(persona, text)` mails the follow-up rule sent.
        owners: RefCell<BTreeMap<String, String>>,
        mailed: RefCell<Vec<(String, String)>>,
        /// The personas with no head to mail.
        headless: RefCell<Vec<String>>,
        /// This project has a head waiting marker; `admissions` counts the runs of admission without a wake.
        head_waits: RefCell<bool>,
        admissions: RefCell<u32>,
    }

    impl Followups for World {
        fn owner(&self, row: &str) -> Result<Option<String>, String> {
            Ok(self.owners.borrow().get(row).cloned())
        }
        fn deliver(&self, persona: &str, text: &str) -> NotifyOutcome {
            if self.headless.borrow().iter().any(|p| p == persona) {
                return NotifyOutcome::Unavailable;
            }
            self.mailed
                .borrow_mut()
                .push((persona.to_owned(), text.to_owned()));
            NotifyOutcome::Sent
        }
    }

    impl Cleanup for World {
        fn free_worktree(&self, path: &str) -> Result<(), String> {
            if path.ends_with("-gone") {
                return Err(keep::NOTHING_LEFT.into());
            }
            if *self.door_keeps.borrow() {
                return Err("worktree-undelivered".into());
            }
            self.removed.borrow_mut().push(format!("worktree {path}"));
            Ok(())
        }
        fn delete_branch(&self, name: &str) -> Result<(), String> {
            if *self.door_keeps.borrow() {
                return Err("branch-unmerged".into());
            }
            self.removed.borrow_mut().push(format!("branch {name}"));
            Ok(())
        }
    }

    impl Clock for World {
        fn now(&self) -> i64 {
            *self.now.borrow()
        }
    }
    impl Ledger for World {
        fn load(&self) -> Result<State, String> {
            self.state.borrow().clone().ok_or_else(|| "missing".into())
        }
        fn save(&self, state: &State) -> Result<(), String> {
            *self.state.borrow_mut() = Some(state.clone());
            Ok(())
        }
    }
    impl Drain for World {
        fn unhandled(&self) -> Result<Vec<RaisedEvent>, QueueError> {
            let handled = self.handled.borrow();
            Ok(self
                .open
                .borrow()
                .values()
                .filter(|e| !handled.contains(&e.id))
                .cloned()
                .collect())
        }
        fn mark_handled(&self, ids: &[String], _by: &str) -> Result<usize, QueueError> {
            self.handled.borrow_mut().extend(ids.iter().cloned());
            Ok(ids.len())
        }
        fn raise(&self, events: Vec<RaisedEvent>) -> Result<Vec<Raised>, QueueError> {
            if *self.raise_refused.borrow() && events.iter().any(|e| e.kind == "coordination-help")
            {
                return Err(QueueError {
                    code: "store-unavailable",
                    detail: "refused".into(),
                });
            }
            let mut all = self.open.borrow_mut();
            Ok(events
                .into_iter()
                .map(|event| {
                    if all.contains_key(&event.id) {
                        Raised::Duplicate
                    } else {
                        all.insert(event.id.clone(), event);
                        Raised::New
                    }
                })
                .collect())
        }
    }
    impl Wake for World {
        fn head_waits(&self) -> bool {
            *self.head_waits.borrow()
        }
        fn admit_waiting(&self) {
            *self.admissions.borrow_mut() += 1;
        }
        fn wake(&self, kind: &str, subject: &str) -> WakeOutcome {
            self.wakes.borrow_mut().push(format!("{kind} {subject}"));
            if *self.wake_refuses.borrow() {
                WakeOutcome::Refused
            } else {
                WakeOutcome::Woken
            }
        }
        fn stop_stuck(&self, _subject: &str) -> StopOutcome {
            let idle = *self.supervisor_idle.borrow();
            match idle {
                Some(true) => {
                    *self.stops.borrow_mut() += 1;
                    *self.supervisor_idle.borrow_mut() = None;
                    StopOutcome::Stopped
                }
                _ => StopOutcome::Kept,
            }
        }
    }
    impl Notifier for World {
        fn notify(&self, event: &RaisedEvent) -> NotifyOutcome {
            let answer = self
                .notifier
                .borrow()
                .clone()
                .unwrap_or(NotifyOutcome::Sent);
            if answer == NotifyOutcome::Sent {
                self.notified.borrow_mut().push(event.kind.clone());
            }
            answer
        }
        fn send(&self, text: &str) -> NotifyOutcome {
            let answer = self
                .notifier
                .borrow()
                .clone()
                .unwrap_or(NotifyOutcome::Sent);
            if answer == NotifyOutcome::Sent {
                self.sent.borrow_mut().push(text.to_owned());
            }
            answer
        }
    }
    impl Review for World {
        fn unbindable_cause(&self) -> Option<String> {
            self.unbindable.borrow().clone()
        }
        fn start(&self, started_at: i64) -> Result<(), String> {
            self.starts.borrow_mut().push(started_at);
            if *self.start_fails.borrow() {
                Err("failed Unit".into())
            } else {
                Ok(())
            }
        }
        fn settled(&self, _started_at: i64, expired: bool) -> Result<ReviewSettlement, String> {
            if *self.settled.borrow() {
                Ok(ReviewSettlement::Settled {
                    unit_run_id: "unit-review-1".into(),
                    findings: self.findings.borrow().clone(),
                })
            } else if std::mem::take(&mut *self.ended_without_answer.borrow_mut()) || expired {
                Ok(ReviewSettlement::Failed)
            } else {
                Ok(ReviewSettlement::Running)
            }
        }
        fn done(&self, _started_at: i64, id: &str) -> Result<(), String> {
            if *self.done_failures.borrow() > 0 {
                *self.done_failures.borrow_mut() -= 1;
                return Err("record write failed".into());
            }
            *self.settled.borrow_mut() = false;
            self.reviews_done.borrow_mut().push(id.into());
            Ok(())
        }
        fn in_flight_bound_sec(&self) -> i64 {
            BOUND
        }
    }
    impl Claims for World {
        fn held(&self, _address: &str) -> Result<Option<HeldClaim>, String> {
            Ok(self.claim.borrow().clone())
        }
        fn take_over(&self, claim: &HeldClaim, _reason: &str) -> Result<bool, String> {
            if *self.take_over_fails.borrow() {
                return Err("door refused".into());
            }
            if *self.lost_race.borrow() {
                return Ok(false);
            }
            self.taken.borrow_mut().push(claim.address.clone());
            Ok(true)
        }
    }

    fn event(kind: &str, subject: &str, ts: &str) -> RaisedEvent {
        RaisedEvent {
            id: event_id(kind, subject, ts),
            kind: kind.into(),
            subject: subject.into(),
            ts: ts.into(),
            reason: "why".into(),
            next_command: "do".into(),
        }
    }

    fn open(w: &World, kind: &str, subject: &str, ts: &str) {
        let e = event(kind, subject, ts);
        w.open.borrow_mut().insert(e.id.clone(), e);
    }

    fn at(w: &World, now: i64) {
        *w.now.borrow_mut() = now;
    }

    fn settings(default_action: Action) -> Settings {
        Settings {
            default_action,
            actions: BTreeMap::new(),
        }
    }

    fn run(w: &World, s: &Settings) -> Report {
        let failed = |rule: &str, subject: &str, code: &str| {
            w.failures
                .borrow_mut()
                .push((rule.into(), subject.into(), code.into()));
        };
        keep::run(
            &keep::Ports {
                events: w,
                wake: w,
                review: w,
                notifier: w,
                claims: w,
                cleanup: w,
                followups: w,
                ledger: w,
                clock: w,
                failed: &failed,
            },
            s,
        )
    }

    fn kinds(w: &World) -> Vec<String> {
        w.open.borrow().values().map(|e| e.kind.clone()).collect()
    }

    #[test]
    fn a_delivered_worktree_and_a_merged_branch_are_removed_without_waking_and_a_kept_one_stays_open(
    ) {
        // Why no existing test proves it: the cleanup rules are new; the removal door's own judgement is proven
        // in its crate, so this owns only the keeper's side (no gate, own route, event closed on success).
        let w = World::default();
        at(&w, 1000);
        open(&w, "worktree-delivered", "/w/lead-a", "aaa");
        open(&w, "branch-merged", "fix/x", "bbb");
        let s = settings(Action::WakeSupervisor);
        *w.door_keeps.borrow_mut() = true;
        let kept = run(&w, &s);
        assert_eq!((kept.cleaned, kept.woke, kept.errors), (0, 0, 0));
        assert!(w.wakes.borrow().is_empty() && w.removed.borrow().is_empty());
        // What the door refused is named with its code, and its event stays open for the next run.
        let named: Vec<(&str, &str)> = kept
            .kept
            .iter()
            .map(|k| (k.subject.as_str(), k.code.as_str()))
            .collect();
        assert!(
            named.contains(&("/w/lead-a", "worktree-undelivered")),
            "{named:?}"
        );
        assert!(w.handled.borrow().is_empty());
        *w.door_keeps.borrow_mut() = false;
        let done = run(&w, &s);
        assert_eq!(
            (done.cleaned, done.woke, done.outcome),
            (2, 0, Outcome::Acted)
        );
        assert_eq!(
            *w.removed.borrow(),
            vec!["worktree /w/lead-a".to_owned(), "branch fix/x".to_owned()]
        );
        assert_eq!(w.handled.borrow().len(), 2);
        // What no longer exists is closed: nothing was cleaned and nothing is kept.
        open(&w, "worktree-delivered", "/w/lead-gone", "ccc");
        let gone = run(&w, &s);
        assert_eq!((gone.cleaned, gone.errors, gone.kept.len()), (0, 0, 0));
        assert_eq!(w.handled.borrow().len(), 3);
    }

    #[test]
    fn a_release_request_is_left_to_the_release_job_while_a_failed_release_wakes_the_supervisor() {
        let w = World::default();
        at(&w, 1000);
        open(&w, "release-requested", "release", "t1");
        let s = settings(Action::WakeSupervisor);
        let quiet = run(&w, &s);
        assert_eq!((quiet.woke, quiet.notified), (0, 0));
        assert!(w.wakes.borrow().is_empty() && w.handled.borrow().is_empty());
        open(&w, "release-failed", "keeper-release-1", "t2");
        assert_eq!(run(&w, &s).woke, 1);
    }

    #[test]
    fn a_not_before_event_of_a_row_with_an_owner_is_mailed_to_that_owner_once_and_wakes_nobody() {
        // Why no existing test proves it: the follow-up rule is new (criterion 8); the scheduler's event for a
        // `notBefore` is proven in its own crate and the host, so this owns the keeper's side only.
        let w = World::default();
        at(&w, 1000);
        let mut due = event("due", "p-row1", "t1");
        due.reason = "not-before fell due at 900".into();
        w.open.borrow_mut().insert(due.id.clone(), due);
        w.owners.borrow_mut().insert("p-row1".into(), "lead".into());
        let s = settings(Action::WakeSupervisor);
        let first = run(&w, &s);
        assert_eq!((first.notified, first.woke, first.errors), (1, 0, 0));
        assert_eq!(w.mailed.borrow().len(), 1);
        assert_eq!(w.mailed.borrow()[0].0, "lead");
        assert!(w.mailed.borrow()[0].1.contains("p-row1"));
        assert_eq!(w.handled.borrow().len(), 1);
        // Closed, so a second run mails nothing.
        run(&w, &s);
        assert_eq!(w.mailed.borrow().len(), 1);
    }

    #[test]
    fn a_follow_up_whose_owner_has_no_head_goes_to_the_secretary_and_a_row_with_no_owner_stays_for_the_supervisor(
    ) {
        let w = World::default();
        at(&w, 1000);
        let mut due = event("due", "p-row2", "t1");
        due.reason = "not-before fell due at 900".into();
        w.open.borrow_mut().insert(due.id.clone(), due);
        let mut other = event("due", "p-row3", "t2");
        other.reason = "not-before fell due at 900".into();
        w.open.borrow_mut().insert(other.id.clone(), other);
        w.owners.borrow_mut().insert("p-row2".into(), "lead".into());
        w.headless.borrow_mut().push("lead".into());
        let report = run(&w, &settings(Action::WakeSupervisor));
        assert_eq!(w.mailed.borrow().len(), 1);
        assert_eq!(w.mailed.borrow()[0].0, "secretary");
        // The ownerless row is left open and the supervisor is woken for it.
        assert_eq!((report.notified, report.woke), (1, 1));
        assert_eq!(w.handled.borrow().len(), 1);
    }

    #[test]
    fn the_report_only_findings_are_never_acted_on_and_the_digest_sends_each_id_once() {
        let w = World::default();
        at(&w, 1000);
        open(&w, "worktree-abandoned", "/w/old", "aaa");
        open(&w, "branch-unmerged", "idea", "bbb");
        open(&w, "branch-remote", "origin/gone", "ccc");
        open(&w, "timer-leftover", "fgos-scheduler-x", "unit");
        let s = settings(Action::WakeSupervisor);
        let report = run(&w, &s);
        assert_eq!((report.cleaned, report.woke), (0, 0));
        assert!(w.removed.borrow().is_empty());
        // A recipient that is missing leaves them open for the next digest.
        *w.notifier.borrow_mut() = Some(NotifyOutcome::Unavailable);
        assert!(keep::digest(&w, &w).is_err());
        assert!(w.handled.borrow().is_empty());
        *w.notifier.borrow_mut() = None;
        assert_eq!(keep::digest(&w, &w), Ok(4));
        let sent = w.sent.borrow();
        assert_eq!(sent.len(), 1);
        assert!(
            sent[0].contains("worktree-abandoned /w/old") && sent[0].contains("timer-leftover")
        );
        drop(sent);
        // Every id was handled by the one send, so a second digest sends nothing.
        assert_eq!(keep::digest(&w, &w), Ok(0));
        assert_eq!(w.sent.borrow().len(), 1);
    }

    #[test]
    fn a_run_wakes_once_with_the_oldest_open_event_whose_action_is_wake() {
        let w = World::default();
        at(&w, 1000);
        open(&w, "b", "2", "t2");
        open(&w, "a", "1", "t1");
        open(&w, "quiet", "3", "t0");
        let mut s = settings(Action::WakeSupervisor);
        s.actions.insert("quiet".into(), Action::None);
        let report = run(&w, &s);
        assert_eq!(*w.wakes.borrow(), vec!["a 1".to_owned()]);
        assert_eq!((report.woke, report.outcome), (1, Outcome::Acted));
        // Nothing handled it, so the next run is the recovery wake with the same oldest event.
        at(&w, 1060);
        run(&w, &s);
        assert_eq!(w.wakes.borrow().len(), 2);
        // A handled event stops waking.
        let ids: Vec<String> = w.open.borrow().keys().cloned().collect();
        w.handled.borrow_mut().extend(ids);
        run(&w, &s);
        assert_eq!(w.wakes.borrow().len(), 2);
    }

    #[test]
    fn the_action_table_routes_by_kind_and_notifies_each_event_once() {
        let w = World::default();
        at(&w, 1000);
        open(&w, "a", "1", "t");
        open(&w, "b", "2", "t");
        open(&w, "c", "3", "t");
        let mut s = settings(Action::None);
        s.actions.insert("a".into(), Action::WakeSupervisor);
        s.actions.insert("b".into(), Action::Notify);
        let first = run(&w, &s);
        assert_eq!(*w.wakes.borrow(), vec!["a 1".to_owned()]);
        assert_eq!(*w.notified.borrow(), vec!["b".to_owned()]);
        assert_eq!((first.woke, first.notified, first.errors), (1, 1, 0));
        at(&w, 1060);
        run(&w, &s);
        assert_eq!(
            *w.notified.borrow(),
            vec!["b".to_owned()],
            "an event still open is not notified twice"
        );
    }

    #[test]
    fn a_notifier_with_no_recipient_counts_an_error_raises_nothing_and_tries_again_later() {
        let w = World::default();
        at(&w, 1000);
        open(&w, "b", "2", "t");
        *w.notifier.borrow_mut() = Some(NotifyOutcome::Unavailable);
        let mut s = settings(Action::None);
        s.actions.insert("b".into(), Action::Notify);
        let report = run(&w, &s);
        assert_eq!((report.notified, report.errors), (0, 1));
        assert!(
            w.failures.borrow().is_empty(),
            "no recipient is no incident"
        );
        *w.notifier.borrow_mut() = None;
        run(&w, &s);
        assert_eq!(*w.notified.borrow(), vec!["b".to_owned()]);
    }

    #[test]
    fn a_notifier_refusal_raises_one_event_and_the_other_events_still_run() {
        let w = World::default();
        at(&w, 1000);
        open(&w, "a", "1", "t");
        open(&w, "b", "2", "t");
        *w.notifier.borrow_mut() = Some(NotifyOutcome::Refused("no".into()));
        let report = run(&w, &settings(Action::Notify));
        assert_eq!(report.errors, 2);
        assert_eq!(w.failures.borrow().len(), 2);
        assert!(report.problems.iter().any(|p| p.contains("refused: no")));
        at(&w, 1060);
        run(&w, &settings(Action::Notify));
        assert_eq!(w.failures.borrow().len(), 2, "a refusal is one attempt");
    }

    #[test]
    fn a_refused_wake_is_an_error_and_not_acted() {
        let w = World::default();
        *w.wake_refuses.borrow_mut() = true;
        at(&w, 1000);
        open(&w, "plan-no-result", "x", "t");
        let report = run(&w, &settings(Action::WakeSupervisor));
        assert_eq!((report.woke, report.outcome), (0, Outcome::Error));
        assert!(report
            .problems
            .iter()
            .any(|p| p.starts_with("wake: x: refused")));
    }

    // The stuck event keeps a supervisor that does not drain from being asked once: it stops when idle.
    fn stuck_world() -> (World, Settings) {
        let w = World::default();
        at(&w, 1000);
        open(&w, "supervisor-stuck", "supervisor", "t1");
        let mut s = settings(Action::WakeSupervisor);
        s.actions.insert("supervisor-stuck".into(), Action::Notify);
        (w, s)
    }

    #[test]
    fn a_stuck_event_stops_an_idle_supervisor_and_leaves_the_wake_to_the_next_run() {
        let (w, s) = stuck_world();
        open(&w, "plan-ready", "p2", "t0");
        *w.supervisor_idle.borrow_mut() = Some(true);
        let first = run(&w, &s);
        assert_eq!((*w.stops.borrow(), first.woke), (1, 0));
        assert_eq!(*w.notified.borrow(), ["supervisor-stuck"]);
        at(&w, 1060);
        let next = run(&w, &s);
        assert_eq!((next.woke, w.wakes.borrow().len()), (1, 1));
    }

    #[test]
    fn a_stuck_event_leaves_a_busy_supervisor_running_and_asks_again_once_it_is_idle() {
        let (w, s) = stuck_world();
        *w.supervisor_idle.borrow_mut() = Some(false);
        run(&w, &s);
        assert_eq!(*w.stops.borrow(), 0);
        at(&w, 1060);
        *w.supervisor_idle.borrow_mut() = Some(true);
        run(&w, &s);
        assert_eq!(*w.stops.borrow(), 1);
    }

    fn review_world() -> (World, Settings) {
        let w = World::default();
        open(&w, "review-due", "periodic-review", "epoch");
        let mut s = settings(Action::WakeSupervisor);
        s.actions.insert("review-due".into(), Action::StartReview);
        (w, s)
    }

    #[test]
    fn a_run_that_woke_nobody_judges_a_waiting_head_again() {
        // A review-due event wakes no supervisor.
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        assert_eq!(*w.admissions.borrow(), 0, "no marker, no admission");
        *w.head_waits.borrow_mut() = true;
        run(&w, &s);
        assert_eq!((*w.admissions.borrow(), w.wakes.borrow().len()), (1, 0));
        // Stopping a stuck supervisor wakes nobody either.
        let (w, s) = stuck_world();
        *w.head_waits.borrow_mut() = true;
        *w.supervisor_idle.borrow_mut() = Some(true);
        run(&w, &s);
        assert_eq!(*w.admissions.borrow(), 1);
        // A wake has run admission already.
        let w = World::default();
        *w.head_waits.borrow_mut() = true;
        open(&w, "plan-ready", "p2", "t0");
        run(&w, &settings(Action::WakeSupervisor));
        assert_eq!((*w.admissions.borrow(), w.wakes.borrow().len()), (0, 1));
    }

    #[test]
    fn a_review_starts_at_once_stays_single_while_in_flight_and_settles_once_with_done_recorded() {
        let (w, s) = review_world();
        at(&w, 1000);
        let first = run(&w, &s);
        assert_eq!((first.reviews_started, first.errors, first.woke), (1, 0, 0));
        at(&w, 1060);
        run(&w, &s);
        assert_eq!(
            *w.starts.borrow(),
            [1000],
            "an in-flight review starts nothing"
        );
        *w.settled.borrow_mut() = true;
        at(&w, 1120);
        let settled = run(&w, &s);
        assert_eq!(settled.errors, 0);
        assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
        assert_eq!(
            w.handled.borrow().len(),
            1,
            "the review-due event is handled"
        );
        at(&w, 1180);
        run(&w, &s);
        assert_eq!(
            *w.starts.borrow(),
            [1000],
            "nothing starts once it is handled"
        );
    }

    #[test]
    fn a_stale_review_retries_after_the_in_flight_bound() {
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        at(&w, 1500);
        run(&w, &s);
        assert_eq!(w.starts.borrow().len(), 1);
        at(&w, 1000 + BOUND + 1);
        let retried = run(&w, &s);
        assert_eq!(retried.errors, 0);
        assert_eq!(w.starts.borrow().len(), 2);
    }

    #[test]
    fn a_failed_review_start_raises_one_event_and_retries_next_run() {
        let (w, s) = review_world();
        *w.start_fails.borrow_mut() = true;
        at(&w, 1000);
        let failed = run(&w, &s);
        assert_eq!(
            (failed.reviews_started, failed.errors, failed.woke),
            (0, 1, 0)
        );
        assert_eq!(w.failures.borrow().len(), 1);
        *w.start_fails.borrow_mut() = false;
        at(&w, 1060);
        let ok = run(&w, &s);
        assert_eq!((ok.reviews_started, ok.errors), (1, 0));
    }

    #[test]
    fn a_review_with_no_bindable_executor_starts_none_and_raises_one_event_per_cause() {
        let (w, s) = review_world();
        *w.unbindable.borrow_mut() = Some("quarantined-account".into());
        for t in [1000, 1060, 5000] {
            at(&w, t);
            run(&w, &s);
        }
        assert!(w.starts.borrow().is_empty());
        let count = |w: &World| {
            kinds(w)
                .iter()
                .filter(|k| *k == "review-unbindable")
                .count()
        };
        assert_eq!(count(&w), 1, "one event for the cause, not one per run");
        *w.unbindable.borrow_mut() = Some("invalid-model".into());
        at(&w, 5060);
        run(&w, &s);
        assert_eq!(count(&w), 2);
        *w.unbindable.borrow_mut() = None;
        at(&w, 5120);
        run(&w, &s);
        assert_eq!(w.starts.borrow().len(), 1);
    }

    #[test]
    fn a_review_that_ended_without_a_usable_answer_waits_one_bound_then_starts_afresh() {
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        *w.ended_without_answer.borrow_mut() = true;
        for t in [1060, 1120, 1659] {
            at(&w, t);
            assert_eq!(run(&w, &s).errors, 0);
            assert_eq!(*w.starts.borrow(), [1000], "run at {t}");
        }
        at(&w, 1660);
        run(&w, &s);
        assert_eq!(*w.starts.borrow(), [1000, 1660]);
        assert!(w.reviews_done.borrow().is_empty());
    }

    #[test]
    fn a_failed_done_keeps_the_review_settled_and_is_retried_on_the_next_run() {
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        *w.settled.borrow_mut() = true;
        *w.done_failures.borrow_mut() = 1;
        at(&w, 1060);
        let failed = run(&w, &s);
        assert!(failed.problems.iter().any(|p| p.starts_with("review-done")));
        assert!(w.reviews_done.borrow().is_empty());
        assert!(w.handled.borrow().is_empty(), "the event stays open");
        at(&w, 1120);
        assert_eq!(run(&w, &s).errors, 0);
        assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
        assert_eq!(
            w.starts.borrow().len(),
            1,
            "no second start while retrying done"
        );
    }

    fn finding(subject: &str, reason: &str) -> ReviewFinding {
        ReviewFinding {
            subject: subject.into(),
            reason: reason.into(),
        }
    }

    fn help_events(w: &World) -> Vec<RaisedEvent> {
        w.open
            .borrow()
            .values()
            .filter(|e| e.kind == "coordination-help")
            .cloned()
            .collect()
    }

    #[test]
    fn a_settled_review_raises_each_listed_finding_once_as_data_and_repeats_are_duplicates() {
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        let hostile = "$(rm -rf /); `fgos land`";
        *w.findings.borrow_mut() = vec![
            finding("plan-a", hostile),
            finding("plan-b", "stale hold"),
            finding("plan-a", hostile),
        ];
        *w.settled.borrow_mut() = true;
        // The first `done` fails, so the same claim is read and raised again on the next run.
        *w.done_failures.borrow_mut() = 1;
        at(&w, 1060);
        run(&w, &s);
        at(&w, 1120);
        assert_eq!(run(&w, &s).errors, 0);
        let events = help_events(&w);
        assert_eq!(events.len(), 2, "a repeat of one finding is one event");
        assert!(events
            .iter()
            .any(|e| e.subject == "plan-a" && e.reason == hostile));
    }

    #[test]
    fn a_review_listing_more_findings_than_the_cap_raises_only_the_cap_and_names_the_rest() {
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        *w.findings.borrow_mut() = (0..30)
            .map(|n| finding(&format!("subject-{n}"), "reason"))
            .collect();
        *w.settled.borrow_mut() = true;
        at(&w, 1060);
        let settled = run(&w, &s);
        assert_eq!(help_events(&w).len(), keep::MAX_REVIEW_FINDINGS);
        assert!(settled
            .problems
            .iter()
            .any(|p| p.starts_with("review-findings-capped")));
        assert_eq!(*w.reviews_done.borrow(), ["unit-review-1"]);
    }

    #[test]
    fn an_undeliverable_finding_settles_the_review_blocked_and_lets_the_next_review_start() {
        let (w, s) = review_world();
        at(&w, 1000);
        run(&w, &s);
        *w.findings.borrow_mut() = vec![finding("plan-a", "reason")];
        *w.settled.borrow_mut() = true;
        *w.raise_refused.borrow_mut() = true;
        at(&w, 1060);
        let blocked = run(&w, &s);
        assert!(blocked.errors > 0);
        assert!(
            w.reviews_done.borrow().is_empty(),
            "no done record for a blocked unit"
        );
        *w.settled.borrow_mut() = false;
        *w.raise_refused.borrow_mut() = false;
        at(&w, 1120);
        run(&w, &s);
        assert_eq!(w.starts.borrow().len(), 2, "the next review starts");
    }

    #[test]
    fn the_findings_block_of_a_claim_parses_to_findings_and_a_malformed_one_is_refused() {
        let good = "report\n```findings\n[{\"subject\":\"a\",\"reason\":\"b\"}]\n```\n";
        assert_eq!(
            parse_review_findings(good).unwrap(),
            vec![finding("a", "b")]
        );
        assert!(parse_review_findings("no block").unwrap().is_empty());
        assert!(parse_review_findings("```findings\n[{\"subject\":\"a\"}]\n```").is_err());
        assert!(parse_review_findings("```findings\nnot json\n```").is_err());
    }

    fn stale_claim_world() -> (World, Settings) {
        let w = World::default();
        at(&w, 1000);
        *w.claim.borrow_mut() = Some(HeldClaim {
            address: "plan:a".into(),
            holder: "lead".into(),
            host: "m2".into(),
            pin: None,
            prefer: None,
        });
        open(&w, "claim-holder-stale", "plan:a", "2026-12-21T01:00:00Z");
        (w, settings(Action::WakeSupervisor))
    }

    #[test]
    fn a_stale_holders_claim_is_taken_over_once_and_the_owner_is_told_once() {
        let (w, s) = stale_claim_world();
        let first = run(&w, &s);
        assert_eq!(*w.taken.borrow(), ["plan:a"]);
        assert_eq!((first.claims_taken, first.errors), (1, 0));
        assert!(kinds(&w).contains(&"claim-taken-over".to_owned()));
        assert!(w
            .wakes
            .borrow()
            .iter()
            .all(|x| !x.starts_with("claim-holder-stale")));
        at(&w, 1060);
        run(&w, &s);
        assert_eq!(
            w.taken.borrow().len(),
            1,
            "the handled event is not acted on again"
        );
        assert_eq!(
            kinds(&w)
                .iter()
                .filter(|k| *k == "claim-taken-over")
                .count(),
            1
        );
    }

    #[test]
    fn a_lost_race_and_a_claim_gone_since_the_detection_take_nothing_and_are_no_error() {
        let (race, s) = stale_claim_world();
        *race.lost_race.borrow_mut() = true;
        let report = run(&race, &s);
        assert!(race.taken.borrow().is_empty());
        assert_eq!(
            report.errors, 0,
            "losing the race to another taker is not an error"
        );
        assert!(!kinds(&race).contains(&"claim-taken-over".to_owned()));
        assert_eq!(race.handled.borrow().len(), 1);

        let (gone, s) = stale_claim_world();
        *gone.claim.borrow_mut() = None;
        assert_eq!(run(&gone, &s).errors, 0);
        assert!(gone.taken.borrow().is_empty());
        assert_eq!(gone.handled.borrow().len(), 1);
    }

    #[test]
    fn a_failed_rule_raises_one_event_and_the_next_rule_still_runs() {
        let (w, mut s) = stale_claim_world();
        *w.take_over_fails.borrow_mut() = true;
        open(&w, "b", "2", "t9");
        s.actions.insert("b".into(), Action::Notify);
        open(&w, "plan-ready", "p1", "t8");
        let report = run(&w, &s);
        assert_eq!(report.errors, 1);
        assert_eq!(
            *w.failures.borrow(),
            [(
                "claim-take-over".to_owned(),
                "plan:a".to_owned(),
                "refused".to_owned()
            )]
        );
        assert_eq!(
            *w.notified.borrow(),
            ["b"],
            "the notify rule ran after the failure"
        );
        assert_eq!(*w.wakes.borrow(), ["plan-ready p1"], "so did the wake rule");
        assert!(
            w.handled.borrow().is_empty(),
            "the failed claim stays open to retry"
        );
    }

    #[test]
    fn the_action_of_a_kind_is_its_entry_else_the_default() {
        let mut s = settings(Action::WakeSupervisor);
        s.actions.insert("x".into(), Action::None);
        assert_eq!(action(&s, "x"), Action::None);
        assert_eq!(action(&s, "y"), Action::WakeSupervisor);
    }
}

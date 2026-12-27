//! The event queue over the ledger it is handed: one ledger per clone, peers exchanging events.
use crate::memory_clone::MemoryClone;
use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::LedgerId,
    order::Positions,
    ports::ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
    state::{Query, Row},
};
use fgos_supervision::queue::event_id;
use fgos_supervision::queue::{Queue, Raised, RaisedEvent, COORDINATION_KINDS};
use fgos_supervision::release_check::CheckGreen;

struct World;
impl World {
    fn new() -> Self {
        World
    }
    fn clone(&self, name: &str, machine: &str) -> MemoryClone {
        MemoryClone::new(machine, name.bytes().map(u64::from).sum())
    }
}

fn event(id: &str, ts: &str) -> RaisedEvent {
    RaisedEvent {
        id: id.into(),
        kind: "lane-waiting".into(),
        subject: "item-1".into(),
        ts: ts.into(),
        reason: "waits for an answer".into(),
        next_command: "fgos supervisor next".into(),
    }
}
const A: &str = "00000000000000aa";
const B: &str = "00000000000000bb";
const C: &str = "00000000000000cc";

/// One event through the batch form, which is what every other caller now uses: the batch of one
/// answers exactly once, for that event.
fn raise_one(q: &Queue, event: RaisedEvent) -> Result<Raised, fgos_supervision::queue::QueueError> {
    let mut answers = q.raise(vec![event])?;
    assert_eq!(answers.len(), 1, "a batch of one answers once");
    Ok(answers.remove(0))
}

#[test]
fn the_same_id_raised_twice_is_one_unhandled_event_and_a_duplicate() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    assert_eq!(
        raise_one(&q, event(A, "2026-11-18T01:00:00.000Z")).unwrap(),
        Raised::New
    );
    assert_eq!(
        raise_one(&q, event(A, "2026-11-18T01:00:00.000Z")).unwrap(),
        Raised::Duplicate
    );
    assert_eq!(q.unhandled().unwrap().len(), 1);
    assert_eq!(q.unhandled_count().unwrap(), 1);
}

#[test]
fn unhandled_orders_by_ts_then_id() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    raise_one(&q, event(B, "2026-11-18T01:00:00.000Z")).unwrap();
    raise_one(&q, event(A, "2026-11-18T01:00:00.000Z")).unwrap();
    raise_one(&q, event("00000000000000cc", "2026-11-18T00:00:00.000Z")).unwrap();
    let ids: Vec<_> = q.unhandled().unwrap().into_iter().map(|e| e.id).collect();
    assert_eq!(ids, ["00000000000000cc", A, B]);
}

#[test]
fn mark_handled_closes_the_event_and_a_second_call_is_a_no_op() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    raise_one(&q, event(A, "2026-11-18T01:00:00.000Z")).unwrap();
    assert_eq!(q.mark_handled(&[A.into()], "supervisor").unwrap(), 1);
    assert!(q.unhandled().unwrap().is_empty());
    assert_eq!(q.mark_handled(&[A.into()], "supervisor").unwrap(), 0);
    assert_eq!(q.unhandled_count().unwrap(), 0);
}

#[test]
fn an_id_never_raised_refuses_event_unknown_and_writes_nothing() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    raise_one(&q, event(A, "2026-11-18T01:00:00.000Z")).unwrap();
    let error = q
        .mark_handled(&[A.into(), B.into()], "supervisor")
        .unwrap_err();
    assert_eq!(error.code, "event-unknown");
    assert_eq!(q.unhandled_count().unwrap(), 1);
}

#[test]
fn an_event_without_kind_ref_or_a_16_hex_id_is_refused_as_bad_event() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    let mut no_kind = event(A, "t");
    no_kind.kind.clear();
    let mut no_ref = event(A, "t");
    no_ref.subject.clear();
    for bad in [
        no_kind,
        no_ref,
        event("xyz", "t"),
        event("00000000000000AA", "t"),
    ] {
        assert_eq!(raise_one(&q, bad).unwrap_err().code, "bad-event");
    }
    assert_eq!(q.unhandled_count().unwrap(), 0);
}

/// A work-item record's claims, by address, that a test moves between machines.
#[derive(Clone, Default)]
struct Claims(std::sync::Arc<std::sync::Mutex<std::collections::BTreeMap<String, String>>>);
impl fgos_supervision::queue::Owners for Claims {
    fn claim_hosts(&self) -> std::collections::BTreeMap<String, String> {
        self.0.lock().unwrap().clone()
    }
}

fn about(id: &str, subject: &str) -> RaisedEvent {
    RaisedEvent {
        subject: subject.into(),
        ..event(id, "2026-11-18T01:00:00.000Z")
    }
}

#[test]
fn two_machines_events_share_one_stream_and_each_machine_sees_waits_for_and_closes_only_its_own() {
    let w = World::new();
    let a = w.clone("a", "machine-aa");
    let b = w.clone("b", "machine-bb");
    a.queue().raise(vec![about(A, "head:lead-x")]).unwrap();
    b.queue().raise(vec![about(B, "head:lead-y")]).unwrap();
    a.exchange(&b);
    let ids = |c: &MemoryClone| -> Vec<String> {
        c.queue()
            .unhandled()
            .unwrap()
            .into_iter()
            .map(|e| e.id)
            .collect()
    };
    assert_eq!((ids(&a), ids(&b)), (vec![A.to_owned()], vec![B.to_owned()]));
    assert_eq!(
        a.queue().unhandled_count().unwrap(),
        1,
        "`done` counts only its own"
    );
    // A machine does not close another machine's event, and nothing is written by trying.
    let refused = a
        .queue()
        .mark_handled(&[B.into()], "supervisor")
        .unwrap_err();
    assert_eq!(refused.code, "event-other-machine");
    // Closing its own is seen by the peer's queue too (the stream is shared), and leaves the peer's own alone.
    a.queue().mark_handled(&[A.into()], "supervisor").unwrap();
    a.exchange(&b);
    assert!(ids(&a).is_empty());
    assert_eq!(ids(&b), vec![B.to_owned()]);
}

#[test]
fn one_id_raised_on_two_machines_is_one_event_owned_by_one_of_them() {
    let w = World::new();
    let a = w.clone("a", "machine-aa");
    let b = w.clone("b", "machine-bb");
    a.queue().raise(vec![about(A, "head:lead-x")]).unwrap();
    b.queue().raise(vec![about(A, "head:lead-x")]).unwrap();
    a.exchange(&b);
    let (here, there) = (
        a.queue().unhandled().unwrap().len(),
        b.queue().unhandled().unwrap().len(),
    );
    assert_eq!(here + there, 1, "one event, one owner");
}

#[test]
fn a_plan_event_follows_the_claims_host_so_a_takeover_moves_it_to_the_taker() {
    let w = World::new();
    let a = w.clone("a", "machine-aa");
    let b = w.clone("b", "machine-bb");
    let claims = Claims::default();
    claims
        .0
        .lock()
        .unwrap()
        .insert("plan:x".into(), "machine-aa".into());
    let queue = |c: &MemoryClone| c.queue().with_owners(Box::new(claims.clone()));
    // Raised on b about a plan a holds: it is a's from the start.
    queue(&b).raise(vec![about(A, "plan:x#phase-01")]).unwrap();
    a.exchange(&b);
    assert_eq!(queue(&a).unhandled().unwrap().len(), 1);
    assert!(queue(&b).unhandled().unwrap().is_empty());
    // The claim moves to b: so does the event, and a no longer waits for it.
    claims
        .0
        .lock()
        .unwrap()
        .insert("plan:x".into(), "machine-bb".into());
    assert!(queue(&a).unhandled().unwrap().is_empty());
    assert_eq!(queue(&b).unhandled().unwrap().len(), 1);
    assert_eq!(
        queue(&a)
            .mark_handled(&[A.into()], "supervisor")
            .unwrap_err()
            .code,
        "event-other-machine"
    );
    assert_eq!(
        queue(&b).mark_handled(&[A.into()], "supervisor").unwrap(),
        1
    );
}

// No other test proves the owner of a claim event: `a_plan_event_follows_the_claims_host...` uses a made-up kind and
// a phase subject, and the watcher and keeper tests fake the queue. The two kinds the claim take-over path raises (the
// watcher's detection `claim-holder-stale`, the keeper's report `claim-taken-over`) both carry `ownerMachine`: the
// claim's host when a claim names the subject, else the machine that raised them, so one machine acts and no other waits.
#[test]
fn a_watcher_detection_and_a_keeper_report_about_a_claim_are_owned_by_the_claim_host_else_the_raising_machine(
) {
    use fgos_supervision::{keep::CLAIM_TAKEN_OVER_KIND, queue::CLAIM_HOLDER_STALE_KIND};
    let w = World::new();
    let a = w.clone("a", "machine-aa");
    let b = w.clone("b", "machine-bb");
    let claims = Claims::default();
    claims
        .0
        .lock()
        .unwrap()
        .insert("plan:held".into(), "machine-aa".into());
    let queue = |c: &MemoryClone| c.queue().with_owners(Box::new(claims.clone()));
    let raised = |kind: &str, id: &str, subject: &str| RaisedEvent {
        kind: kind.into(),
        ..about(id, subject)
    };
    // Both raised on b: two about a claim a holds, two about a subject no claim names.
    queue(&b)
        .raise(vec![
            raised(CLAIM_HOLDER_STALE_KIND, A, "plan:held"),
            raised(CLAIM_TAKEN_OVER_KIND, B, "plan:held"),
            raised(CLAIM_HOLDER_STALE_KIND, C, "plan:free"),
            raised(CLAIM_TAKEN_OVER_KIND, "00000000000000dd", "plan:free"),
        ])
        .unwrap();
    a.exchange(&b);
    let ids = |c: &MemoryClone| -> Vec<String> {
        queue(c)
            .unhandled()
            .unwrap()
            .into_iter()
            .map(|e| e.id)
            .collect()
    };
    assert_eq!(ids(&a), vec![A.to_owned(), B.to_owned()]);
    assert_eq!(ids(&b), vec![C.to_owned(), "00000000000000dd".to_owned()]);
}

/// A ledger that cannot be read.
struct Unreadable(LedgerId);
impl Ledger for Unreadable {
    fn id(&self) -> &LedgerId {
        &self.0
    }
    fn append(&mut self, _: &[EventInput]) -> Result<Ack, Error> {
        Err(Error::new(ErrorCode::StoreIo, "unreadable"))
    }
    fn append_after(
        &mut self,
        _: &Positions,
        _: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        Err(Error::new(ErrorCode::StoreIo, "unreadable"))
    }
    fn read(&self, _: &Positions) -> Result<Reading, Error> {
        Err(Error::new(ErrorCode::StoreIntegrity, "unreadable"))
    }
    fn get(&mut self, _: &str, _: &str) -> Result<Option<Row>, Error> {
        Err(Error::new(ErrorCode::StoreIo, "unreadable"))
    }
    fn select(&mut self, _: &str, _: &Query) -> Result<State, Error> {
        Err(Error::new(ErrorCode::StoreIo, "unreadable"))
    }
}

#[test]
fn an_unreadable_store_is_store_unavailable_not_an_empty_list() {
    let ledger = Unreadable(LedgerId::parse("project").unwrap());
    let q = Queue::new(Box::new(ledger), "machine-aa");
    assert_eq!(q.unhandled().unwrap_err().code, "store-unavailable");
    assert_eq!(q.unhandled_count().unwrap_err().code, "store-unavailable");
}

#[test]
fn another_copys_missing_event_warns_and_the_queue_still_answers_and_writes() {
    let w = World::new();
    let a = w.clone("a", "machine-aa");
    let b = w.clone("b", "machine-bb");
    b.queue()
        .raise(vec![event(B, "2026-11-18T01:00:00.000Z")])
        .unwrap();
    b.queue()
        .raise(vec![event(C, "2026-11-18T01:00:00.000Z")])
        .unwrap();
    // Only the second event of the other copy arrives.
    let events = b.events();
    a.store.receive(&events[1..]).unwrap();
    let q = a.queue();
    assert!(q.warning().unwrap().unwrap().contains("fgos events sync"));
    assert_eq!(
        raise_one(&q, event(A, "2026-11-18T02:00:00.000Z")).unwrap(),
        Raised::New
    );
    assert_eq!(q.unhandled_count().unwrap(), 1);
    a.store.receive(&events[..1]).unwrap();
    assert_eq!(q.warning().unwrap(), None);
    assert_eq!(
        q.unhandled_count().unwrap(),
        1,
        "the peer's events are its own"
    );
}

/// Another writer raises between the queue's read and its conditional write.
struct Overtaken {
    inner: Box<dyn Ledger>,
    rival: Option<(MemoryClone, RaisedEvent)>,
}
impl Ledger for Overtaken {
    fn id(&self) -> &LedgerId {
        self.inner.id()
    }
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        self.inner.append(events)
    }
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        if let Some((clone, event)) = self.rival.take() {
            raise_one(&clone.queue(), event).unwrap();
        }
        self.inner.append_after(read_to, check)
    }
    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        self.inner.read(after)
    }
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        self.inner.get(fold, key)
    }
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        self.inner.select(fold, query)
    }
}

#[test]
fn two_overlapping_raises_of_one_id_append_one_new_and_one_duplicate() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let raced = event(A, "2026-11-18T01:00:00.000Z");
    let q = Queue::new(
        Box::new(Overtaken {
            inner: Box::new(c.ledger()),
            rival: Some((c.clone(), raced.clone())),
        }),
        "machine-aa",
    );
    assert_eq!(raise_one(&q, raced).unwrap(), Raised::Duplicate);
    assert_eq!(c.events().len(), 1, "appended once");
}

#[test]
fn caller_coordination_event_id_derives_from_watcher_event_id() {
    let ts = "2026-11-20T00:00:00.000Z";
    let event = RaisedEvent::coordination_at(
        "coordination-handoff",
        "plan-alpha",
        "handing off wave 1",
        "fgos run wave-1",
        ts,
    )
    .unwrap();
    assert_eq!(event.id, event_id("coordination-handoff", "plan-alpha", ts));
    assert_eq!(event.kind, "coordination-handoff");
    assert_eq!(event.subject, "plan-alpha");
    assert_eq!(event.ts, ts);
    assert_eq!(event.reason, "handing off wave 1");
    assert_eq!(event.next_command, "fgos run wave-1");

    // Also verify the default instant constructor derives id identically
    let live = RaisedEvent::coordination("coordination-chore", "item-x", "reason", "").unwrap();
    assert_eq!(live.id, event_id(&live.kind, &live.subject, &live.ts));
    assert!(!live.ts.is_empty());
}

#[test]
fn caller_coordination_event_unknown_kind_is_refused_as_bad_event() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();

    // Unknown kinds via constructor
    for bad_kind in ["unknown-kind", "coordination-unknown", "lane-waiting", ""] {
        let err = RaisedEvent::coordination(bad_kind, "item-1", "reason", "cmd").unwrap_err();
        assert_eq!(err.code, "bad-event");
    }

    // Empty ref via constructor
    let err = RaisedEvent::coordination("coordination-chore", "", "reason", "cmd").unwrap_err();
    assert_eq!(err.code, "bad-event");

    // Direct raise with an unregistered coordination kind is refused as bad-event
    let bad_raised = RaisedEvent {
        id: "00000000000000aa".into(),
        kind: "coordination-unregistered".into(),
        subject: "item-1".into(),
        ts: "2026-11-20T00:00:00.000Z".into(),
        reason: "reason".into(),
        next_command: "cmd".into(),
    };
    let err = raise_one(&q, bad_raised).unwrap_err();
    assert_eq!(err.code, "bad-event");
}

#[test]
fn caller_coordination_event_raise_once_raise_twice_and_handled_leaves_queue() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();

    for kind in COORDINATION_KINDS {
        let event = RaisedEvent::coordination_at(
            kind,
            &format!("subject-for-{kind}"),
            "test coordination reason",
            "fgos supervisor next",
            "2026-11-20T01:00:00.000Z",
        )
        .unwrap();

        // Raise once: returns Raised::New
        assert_eq!(raise_one(&q, event.clone()).unwrap(), Raised::New);
        assert_eq!(q.unhandled_count().unwrap(), 1);

        // Raise twice: returns Raised::Duplicate
        assert_eq!(raise_one(&q, event.clone()).unwrap(), Raised::Duplicate);
        assert_eq!(q.unhandled_count().unwrap(), 1);

        let unhandled = q.unhandled().unwrap();
        assert_eq!(unhandled.len(), 1);
        assert_eq!(unhandled[0].id, event.id);
        assert_eq!(unhandled[0].kind, *kind);
        assert_eq!(unhandled[0].subject, format!("subject-for-{kind}"));

        // Handled event leaves the queue
        assert_eq!(
            q.mark_handled(std::slice::from_ref(&event.id), "supervisor")
                .unwrap(),
            1
        );
        assert_eq!(q.unhandled_count().unwrap(), 0);
        assert!(q.unhandled().unwrap().is_empty());

        // Second mark_handled is a no-op
        assert_eq!(q.mark_handled(&[event.id], "supervisor").unwrap(), 0);
    }
}

// One tick's worth of rows: the batch answers per event, in input order, and appends only what is
// new.
// "One fold per batch" is not observable here (the real store exposes no read counter); the
// watcher test `a_tick_with_many_answered_rows_raises_them_in_one_queue_call` owns that property.
#[test]
fn a_batch_answers_one_verdict_per_event_and_appends_only_the_new_ids_once_each() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    raise_one(&q, event(A, "2026-11-18T01:00:00.000Z")).unwrap();
    let answers = q
        .raise(vec![
            event(B, "2026-11-18T01:00:00.000Z"),
            event(A, "2026-11-18T01:00:00.000Z"),
            event(B, "2026-11-18T02:00:00.000Z"),
            event(C, "2026-11-18T03:00:00.000Z"),
        ])
        .unwrap();
    assert_eq!(
        answers,
        vec![
            Raised::New,
            Raised::Duplicate,
            Raised::Duplicate,
            Raised::New
        ],
        "input order, one verdict each: the id raised before and the id twice in this batch both say duplicate, and the second new id still says new"
    );
    let ids: Vec<_> = q.unhandled().unwrap().into_iter().map(|e| e.id).collect();
    assert_eq!(
        ids,
        [A, B, C],
        "the repeated id was appended once; both new payloads came through"
    );
    assert_eq!(q.unhandled_count().unwrap(), 3);
}

#[test]
fn an_empty_batch_writes_nothing() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    assert!(q.raise(Vec::new()).unwrap().is_empty());
    assert!(q.unhandled().unwrap().is_empty());
    assert!(c.events().is_empty(), "an empty batch writes nothing");
}

#[test]
fn one_bad_event_in_a_batch_refuses_bad_event_and_writes_nothing() {
    let w = World::new();
    let c = w.clone("a", "machine-aa");
    let q = c.queue();
    let mut bad = event("xyz", "t");
    bad.subject = "item-2".into();
    let refused = q
        .raise(vec![event(B, "2026-11-18T01:00:00.000Z"), bad])
        .unwrap_err();
    assert_eq!(refused.code, "bad-event");
    assert!(q.unhandled().unwrap().is_empty());
    assert!(
        c.events().is_empty(),
        "a refused batch writes none of its events"
    );
}

#[test]
fn a_reply_holds_the_oldest_events_that_fit_the_budget_and_counts_the_rest() {
    let sizes: Vec<usize> = vec![400; 10];
    let (kept, left) = fgos_supervision::queue::bounded(sizes.clone(), |s| *s, 1_000);
    assert_eq!((kept.len(), left), (2, 8));
    // The caller closes what it read and asks again: the queue drains in pages to its end.
    let mut rest = sizes;
    let mut pages = 0;
    while !rest.is_empty() {
        let (kept, _) = fgos_supervision::queue::bounded(rest.clone(), |s| *s, 1_000);
        rest.drain(..kept.len());
        pages += 1;
    }
    assert_eq!(pages, 5);
    // One event over the budget still comes alone, so a reply is never empty while events wait.
    let (kept, left) = fgos_supervision::queue::bounded(vec![5_000usize, 1], |s| *s, 1_000);
    assert_eq!((kept.len(), left), (1, 1));
}

fn green(tip: &str, env: &str) -> CheckGreen {
    CheckGreen {
        tip: tip.into(),
        checks: "[[\"cargo\",\"test\"]]".into(),
        env: env.into(),
        machine: "machine-aa".into(),
        at: String::new(),
    }
}

#[test]
fn a_green_check_recorded_on_one_machine_is_found_on_a_synced_peer_for_the_same_tip_checks_and_environment(
) {
    let w = World::new();
    let a = w.clone("a", "machine-aa");
    let b = w.clone("b", "machine-bb");
    a.checks().record(&green("tip1", "linux")).unwrap();
    a.exchange(&b);
    let found = b
        .checks()
        .find("tip1", "[[\"cargo\",\"test\"]]", "linux")
        .unwrap()
        .expect("the peer reads the recorded green run");
    assert_eq!(found.machine, "machine-aa");
    assert!(
        !found.at.is_empty(),
        "the original run's instant is the event's own"
    );
    for (tip, checks, env) in [
        ("tip2", "[[\"cargo\",\"test\"]]", "linux"),
        ("tip1", "[[\"cargo\",\"build\"]]", "linux"),
        ("tip1", "[[\"cargo\",\"test\"]]", "macos"),
    ] {
        assert_eq!(
            b.checks().find(tip, checks, env).unwrap(),
            None,
            "a changed tip, check list or environment is not a match"
        );
    }
}

#[test]
fn an_event_raised_by_a_release_from_before_the_move_is_closed_by_one_that_moved_and_stays_closed()
{
    let c = World::new().clone("a", "machine-aa");
    let old = Queue::new(Box::new(c.shared()), "machine-aa");
    raise_one(&old, event(A, "2026-11-18T01:00:00.000Z")).unwrap();

    let new = c.queue();
    assert_eq!(new.unhandled_count().unwrap(), 1);
    assert_eq!(
        raise_one(&new, event(A, "2026-11-18T02:00:00.000Z")).unwrap(),
        Raised::Duplicate
    );
    assert_eq!(new.mark_handled(&[A.into()], "supervisor").unwrap(), 1);
    assert_eq!(new.unhandled_count().unwrap(), 0);
    assert_eq!(new.mark_handled(&[A.into()], "supervisor").unwrap(), 0);
}

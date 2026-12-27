//! The rules of one opened store: writing, masking, the conditional write, kept state, events of other clones.
use crate::common::{alpha, declarations, note, Machine, Notes};
use fgos_store_core::{
    conformance,
    envelope::Envelope,
    error::{Error, ErrorCode},
    floor::MergeRule,
    ledger::LedgerId,
    memory::MemoryLock,
    ports::{
        ledger::{Decision, Ledger, Written},
        local::LocalStorage,
        lock::Lock,
    },
    state::{FieldValue, FoldRule, Query, Row, Rows},
    store::Store,
};
use serde_json::json;
use std::time::Duration;

fn value(store: &mut Store, key: &str) -> Option<u64> {
    let row = store.ledger(&alpha()).unwrap().get("notes", key).unwrap();
    row.and_then(|row| row.value.as_u64())
}

fn append(store: &mut Store, text: &str) {
    store
        .ledger(&alpha())
        .unwrap()
        .append(&[note(text)])
        .unwrap();
}

#[test]
fn a_declared_secret_is_masked_before_it_is_stored() {
    let machine = Machine::new(1);
    let mut store = machine.open("writer");
    let ack = store
        .ledger(&alpha())
        .unwrap()
        .append(&[note("password hunter2")])
        .unwrap();
    let read = store
        .ledger(&alpha())
        .unwrap()
        .read(&Default::default())
        .unwrap();
    assert_eq!(read.events[0].payload, json!({"note": "password ***"}));
    assert_eq!(ack.h, [read.events[0].h.clone()]);
    assert_eq!(
        machine.storage.events(&alpha()).unwrap()[0].payload["note"],
        "password ***"
    );
}

#[test]
fn a_store_opened_for_reading_writes_nothing() {
    let machine = Machine::new(1);
    let mut reader = Store::open_for_reading(machine.ports(), declarations(), Vec::new()).unwrap();
    let mut ledger = reader.ledger(&alpha()).unwrap();
    assert!(ledger.append(&[note("x")]).is_err());
    assert!(ledger.read(&Default::default()).unwrap().events.is_empty());
    assert!(reader.receive(&[]).is_err());
    assert_eq!(reader.clone_id().unwrap(), None);
}

#[test]
fn only_declared_types_and_project_ledgers_are_written() {
    let mut store = Machine::new(1).open("writer");
    let mut unknown = note("x");
    unknown.event_type = "sample.unknown".into();
    assert_eq!(
        store
            .ledger(&alpha())
            .unwrap()
            .append(&[unknown])
            .unwrap_err()
            .code,
        ErrorCode::StoreUnregisteredType
    );
    assert!(store.ledger(&LedgerId::parse("local").unwrap()).is_err());
    assert!(store.ledger(&alpha()).unwrap().append(&[]).is_err());
}

#[test]
fn a_conditional_write_is_handed_what_came_after_the_read() {
    let machine = Machine::new(1);
    let (mut mine, mut theirs) = (machine.open("mine"), machine.open("theirs"));
    append(&mut mine, "first");
    let read_to = mine
        .ledger(&alpha())
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .positions;
    append(&mut theirs, "taken");

    let mut ledger = mine.ledger(&alpha()).unwrap();
    let mut handed = Vec::new();
    let outcome = ledger
        .append_after(&read_to, &mut |newer| {
            handed = newer.iter().map(|e| e.payload["note"].clone()).collect();
            Ok(Decision::Changed("somebody took it".into()))
        })
        .unwrap();
    assert!(matches!(outcome, Written::Changed(why) if why == "somebody took it"));
    assert_eq!(handed, [json!("taken")]);
    let outcome = ledger
        .append_after(&read_to, &mut |_| Ok(Decision::Write(vec![note("second")])))
        .unwrap();
    assert!(matches!(outcome, Written::Appended(ack) if ack.first_seq == 3));
    assert_eq!(value(&mut mine, "count"), Some(3));
}

#[test]
fn a_held_lock_refuses_the_write_after_its_wait() {
    let mut machine = Machine::new(1);
    machine.lock = MemoryLock::waiting(Duration::from_millis(20));
    let mut store = machine.open("writer");
    let held = machine.lock.acquire().unwrap();
    assert_eq!(
        store
            .ledger(&alpha())
            .unwrap()
            .append(&[note("x")])
            .unwrap_err()
            .code,
        ErrorCode::StoreLockTimeout
    );
    drop(held);
    append(&mut store, "x");
}

#[test]
fn kept_state_is_asked_by_declared_fields_only() {
    let machine = Machine::new(1);
    let mut store = machine.open("ann");
    append(&mut store, "one");
    append(&mut machine.open("bob"), "two");
    let mut ledger = store.ledger(&alpha()).unwrap();
    let by = |field: &str| Query {
        wanted: vec![(field.into(), FieldValue::Text("bob".into()))],
        ..Query::default()
    };
    let state = ledger.select("notes", &by("author")).unwrap();
    assert_eq!(state.rows.len(), 1);
    assert_eq!(state.rows[0].key, "two");
    assert!(!state.behind);
    assert!(ledger.select("notes", &by("note")).is_err());
}

#[test]
fn a_damaged_or_missing_kept_state_is_folded_again() {
    let machine = Machine::new(1);
    let mut store = machine.open("writer");
    append(&mut store, "one");
    append(&mut store, "two");
    let rows = store.ledger(&alpha()).unwrap().state("notes").unwrap().rows;
    machine.storage.damage(&alpha(), "notes");
    assert_eq!(
        store.ledger(&alpha()).unwrap().state("notes").unwrap().rows,
        rows
    );

    // A reader folds in memory and leaves the disk as it found it.
    machine.storage.damage(&alpha(), "notes");
    let mut reader =
        Store::open_for_reading(machine.ports(), declarations(), vec![Notes::rule()]).unwrap();
    assert_eq!(
        reader
            .ledger(&alpha())
            .unwrap()
            .state("notes")
            .unwrap()
            .rows,
        rows
    );
    assert_eq!(
        machine.storage.kept(&alpha(), "notes").unwrap(),
        fgos_store_core::ports::local::Kept::Damaged
    );

    // A program without the rule says the rows may lag.
    let mut bare = Store::open_for_reading(machine.ports(), declarations(), Vec::new()).unwrap();
    assert!(
        bare.ledger(&alpha())
            .unwrap()
            .state("notes")
            .unwrap()
            .behind
    );
}

#[test]
fn an_ordered_state_is_folded_again_when_an_event_sorts_before_folded_ones() {
    let mut store = Machine::new(1).open("writer");
    let mut late = note("late");
    late.ts = "2026-01-01T00:00:09.000Z".into();
    store.ledger(&alpha()).unwrap().append(&[late]).unwrap();
    let early = conformance::event('b', "project:alpha", 1, &[], "early");
    assert_eq!(store.receive(&[early]).unwrap().stored, 1);
    assert_eq!(value(&mut store, "early"), Some(1));
    assert_eq!(value(&mut store, "late"), Some(2));
}

#[test]
fn events_above_a_gap_wait_and_the_store_says_what_is_missing() {
    let mut store = Machine::new(1).open("writer");
    let from_b = |seq| conformance::event('b', "project:alpha", seq, &[], &format!("b{seq}"));
    store.receive(&[from_b(2), from_b(3)]).unwrap();
    let read = store
        .ledger(&alpha())
        .unwrap()
        .read(&Default::default())
        .unwrap();
    assert!(read.events.is_empty());
    assert_eq!(read.deferred.len(), 2);
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [(conformance::writer('b', "project:alpha"), 1)]
    );
    assert_eq!(value(&mut store, "count"), None);
    store.receive(&[from_b(1), from_b(1)]).unwrap();
    assert_eq!(value(&mut store, "count"), Some(3));
}

#[test]
fn an_event_that_waits_for_another_ledger_is_released_by_it() {
    let mut store = Machine::new(1).open("writer");
    let beta = conformance::writer('c', "project:beta");
    let dependent = conformance::event('b', "project:alpha", 1, &[(&beta, 1)], "after");
    store.receive(&[dependent]).unwrap();
    assert_eq!(value(&mut store, "count"), None);
    let needed = conformance::event('c', "project:beta", 1, &[], "needed");
    store.receive(&[needed]).unwrap();
    assert_eq!(value(&mut store, "after"), Some(1));
}

#[test]
fn a_second_hash_at_a_held_number_is_set_aside_and_breaks_nothing() {
    let machine = Machine::new(1);
    let mut store = machine.open("writer");
    let first = conformance::event('b', "project:alpha", 1, &[], "first");
    let other = conformance::event('b', "project:alpha", 1, &[], "other");
    store.receive(std::slice::from_ref(&first)).unwrap();
    let accepted = store.receive(std::slice::from_ref(&other)).unwrap();
    assert_eq!((accepted.stored, accepted.set_aside.len()), (0, 1));
    assert_eq!(machine.storage.set_aside(&alpha()).unwrap(), [other]);
    assert_eq!(value(&mut store, "count"), Some(1));
    append(&mut store, "still writes");
}

#[test]
fn history_that_holds_a_promote_event_and_branch_positions_stays_readable() {
    let mut store = Machine::new(1).open("writer");
    let mut promote = conformance::event('b', "project", 1, &[], "");
    promote.event_type = "store.promote".into();
    promote.payload = json!({"stream":"branch:topic","throughSeq":4,"tip":"0".repeat(40)});
    promote.h = promote.compute_hash().unwrap();
    let after = conformance::event('b', "project", 2, &[], "after");
    store.receive(&[promote, after]).unwrap();
    let project = LedgerId::parse("project").unwrap();
    let read = store
        .ledger(&project)
        .unwrap()
        .read(&Default::default())
        .unwrap();
    assert_eq!(read.events.len(), 2);
    assert!(read.missing.is_empty());
}

#[test]
fn outgoing_and_due_batches_follow_the_declaration() {
    let machine = Machine::new(1);
    let mut store = machine.open("writer");
    for name in [
        "project:alpha",
        "project:beta",
        "project:gamma",
        "project:other",
    ] {
        let ledger = LedgerId::parse(name).unwrap();
        store
            .ledger(&ledger)
            .unwrap()
            .append(&[note(name)])
            .unwrap();
    }
    let streams = |events: Vec<fgos_store_core::envelope::Envelope>| {
        events.into_iter().map(|e| e.stream).collect::<Vec<_>>()
    };
    assert_eq!(
        streams(store.outgoing(&Default::default()).unwrap()),
        ["project:alpha", "project:beta", "project:other"]
    );
    let batches = store.due_for_durable(&Default::default()).unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].events[0].stream, "project:alpha");
    assert!(store.outgoing(&store.held().unwrap()).unwrap().is_empty());

    // A program that declares nothing keeps what the store recorded.
    let bare = Store::open_for_reading(
        machine.ports(),
        fgos_store_core::declaration::Declarations::new(),
        Vec::new(),
    )
    .unwrap();
    assert_eq!(bare.due_for_durable(&Default::default()).unwrap(), batches);
    assert_eq!(bare.outgoing(&Default::default()).unwrap().len(), 3);
}

/// One row per note; `old` is the version whose rows it can read.
struct Keys {
    ledger: LedgerId,
    version: u32,
    old: Option<u32>,
}

impl FoldRule for Keys {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }
    fn name(&self) -> &str {
        "keys"
    }
    fn rule_version(&self) -> u32 {
        self.version
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        rows.put(Row {
            key: event.payload["note"].as_str().unwrap_or("").to_owned(),
            value: json!(self.version),
            fields: Default::default(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}

impl MergeRule for Keys {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
    fn convert(&self, from_version: u32, rows: &[Row]) -> Option<Vec<Row>> {
        (Some(from_version) == self.old).then(|| rows.to_vec())
    }
}

fn kept_store(machine: &Machine, version: u32, old: Option<u32>) -> Store {
    let kept = LedgerId::parse("project:kept").unwrap();
    let mut declarations = declarations();
    declarations
        .add_document(&format!(
            r#"{{"v":1,"types":[],"ledgers":[{{"ledger":"project:kept","durable":"none","state":"mergeable","keep":1,"folds":[{{"name":"keys","ruleVersion":{version}}}]}}]}}"#,
        ))
        .unwrap();
    let rule = Keys {
        ledger: kept,
        version,
        old,
    };
    Store::open_for_writing(
        machine.ports(),
        declarations,
        vec![Box::new(rule)],
        "writer",
        Box::new(|text: &str| text.to_owned()),
    )
    .unwrap()
}

#[test]
fn pruning_keeps_what_a_consumer_has_not_taken_and_a_new_rule_version_needs_its_conversion() {
    let kept = LedgerId::parse("project:kept").unwrap();
    let machine = Machine::new(1);
    let mut store = kept_store(&machine, 1, None);
    for text in ["one", "two"] {
        store.ledger(&kept).unwrap().append(&[note(text)]).unwrap();
    }
    let first = store.untaken("mail", &kept).unwrap()[..1].to_vec();
    store.take("mail", &kept, &first).unwrap();

    assert_eq!(store.prune(&kept, "2027-01-01T00:00:00.000Z").unwrap(), 1);
    assert_eq!(store.untaken("mail", &kept).unwrap().len(), 1);

    let rows = |store: &mut Store| {
        let state = store.ledger(&kept).unwrap().state("keys").unwrap();
        (state.rows.len(), state.behind)
    };
    assert!(rows(&mut kept_store(&machine, 2, None)).1, "behind");
    machine.storage.damage(&kept, "keys");
    assert_eq!(rows(&mut kept_store(&machine, 2, Some(1))), (2, false));
}

#[test]
fn a_ledger_kept_on_git_takes_no_floor_and_goes_on_to_git() {
    let kept = LedgerId::parse("project:kept").unwrap();
    let pruned = Machine::new(2);
    let mut other = kept_store(&pruned, 1, None);
    for text in ["one", "two"] {
        other.ledger(&kept).unwrap().append(&[note(text)]).unwrap();
    }
    assert_eq!(other.prune(&kept, "2027-01-01T00:00:00.000Z").unwrap(), 2);
    let floor = pruned.ports().local.floor(&kept).unwrap().unwrap();

    let machine = Machine::new(1);
    // The clone that still keeps it where a ledger is kept by default: on git.
    let mut declarations = declarations();
    declarations
        .add_document(
            r#"{"v":1,"types":[],"ledgers":[{"ledger":"project:kept","state":"mergeable"}]}"#,
        )
        .unwrap();
    let mut store = Store::open_for_writing(
        machine.ports(),
        declarations,
        Vec::new(),
        "writer",
        Box::new(|text: &str| text.to_owned()),
    )
    .unwrap();
    store
        .ledger(&kept)
        .unwrap()
        .append(&[note("mine")])
        .unwrap();
    let due = store.due_for_durable(&Default::default()).unwrap();

    let accepted = store.receive_floor(&floor).unwrap();
    assert_eq!(accepted.refused.len(), 1, "{:?}", accepted.refused);
    assert_eq!(store.due_for_durable(&Default::default()).unwrap(), due);
    assert!(store.pruned_off_durable().unwrap().is_empty());
}

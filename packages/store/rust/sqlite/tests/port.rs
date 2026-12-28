//! The adapter against the suites of the ports, and what only a file on disk can show.
mod common;

use std::time::Duration;

use common::{database, scratch, storage, QueueLock};
use fgos_store_core::state::{Direction, FieldValue, Query, Row};
use fgos_store_core::{
    conformance,
    error::ErrorCode,
    ports::{
        local::{Group, LocalStorage, StateChange},
        lock::Lock,
    },
};
use fgos_store_sqlite::SqliteStorage;

#[test]
fn the_adapter_passes_the_local_storage_suite() {
    let dir = scratch("suite");
    conformance::local_storage(&mut || Box::new(storage(&dir).unwrap()));
}

#[test]
fn the_fair_queue_passes_the_lock_suite() {
    let dir = scratch("lock-suite");
    conformance::lock(&|| Box::new(QueueLock::new(&dir)));
}

#[test]
fn a_held_lock_refuses_an_opening_writer_at_its_deadline() {
    let dir = scratch("held");
    let holder = QueueLock::new(&dir);
    let _held = holder.acquire().unwrap();
    let impatient = QueueLock::waiting(&dir, Duration::from_millis(200));
    let refused = SqliteStorage::open(&database(&dir), &impatient, Vec::new())
        .err()
        .expect("the queue is held");
    assert_eq!(refused.code, ErrorCode::StoreLockTimeout);
    assert!(!database(&dir).exists(), "nothing is made without the lock");
}

#[test]
fn a_new_database_says_so_once_and_keeps_its_conversion_time() {
    let dir = scratch("metadata");
    let mut first = storage(&dir).unwrap();
    assert!(first.created());
    assert_eq!(first.converted_at().unwrap(), None);
    first
        .mark_converted(&QueueLock::new(&dir), "2026-01-02T03:04:05.000Z")
        .unwrap();
    let second = storage(&dir).unwrap();
    assert!(!second.created());
    assert_eq!(
        second.converted_at().unwrap().as_deref(),
        Some("2026-01-02T03:04:05.000Z")
    );
}

/// The stored line of an event comes back as it was written.
#[test]
fn an_event_reads_back_byte_for_byte() {
    let dir = scratch("bytes");
    let mut event = conformance::event('a', "project:sample", 1, &[], "tiếng Việt \"quoted\"\n");
    event.payload = serde_json::json!({
        "z": [1, 2.5, -3, 9007199254740991_u64, true, null, {}],
        "a": "\u{1f600}\u{7f}",
        "nested": { "b": "", "A": 1e30 },
    });
    event.seen = [(conformance::writer('b', "project:other"), 7)].into();
    event.h = event.compute_hash().unwrap();
    let written = event.canonical_line().unwrap();
    storage(&dir)
        .unwrap()
        .commit(Group {
            events: vec![event],
            ..Group::default()
        })
        .unwrap();
    let read = storage(&dir)
        .unwrap()
        .events(&common::ledger())
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(read.canonical_line().unwrap(), written);
}

/// A query on declared fields answers what the reference answer over all rows gives: several wanted values,
/// several orderings, rows that lack a field, and a limit.
#[test]
fn a_query_on_fields_answers_as_the_reference_does() {
    let dir = scratch("query");
    let mut local = storage(&dir).unwrap();
    let rows: Vec<Row> = (0..40)
        .map(|n| {
            let mut fields = std::collections::BTreeMap::new();
            fields.insert("open".into(), FieldValue::Boolean(n % 2 == 0));
            if n % 5 != 0 {
                fields.insert("rank".into(), FieldValue::Integer(n % 7 - 3));
            }
            if n % 3 != 0 {
                let area = ["b", "A", "á", "a"][n as usize % 4];
                fields.insert("area".into(), FieldValue::Text(area.into()));
            }
            Row {
                key: format!("k{n:02}"),
                value: serde_json::json!(n),
                fields,
            }
        })
        .collect();
    local
        .commit(Group {
            states: vec![StateChange {
                ledger: common::ledger(),
                fold: "items".into(),
                rule_version: 1,
                covers: Default::default(),
                reset: true,
                put: rows.clone(),
                remove: Vec::new(),
            }],
            ..Group::default()
        })
        .unwrap();

    let wants: [Vec<(String, FieldValue)>; 4] = [
        vec![],
        vec![("open".into(), FieldValue::Boolean(true))],
        vec![("rank".into(), FieldValue::Integer(-1))],
        vec![
            ("open".into(), FieldValue::Boolean(false)),
            ("area".into(), FieldValue::Text("a".into())),
        ],
    ];
    let orders: [Vec<(String, Direction)>; 4] = [
        vec![],
        vec![("rank".into(), Direction::Ascending)],
        vec![("area".into(), Direction::Descending)],
        vec![
            ("area".into(), Direction::Ascending),
            ("rank".into(), Direction::Descending),
        ],
    ];
    for wanted in &wants {
        for order in &orders {
            for limit in [None, Some(3)] {
                let query = Query {
                    wanted: wanted.clone(),
                    order: order.clone(),
                    limit,
                };
                assert_eq!(
                    local.rows(&common::ledger(), "items", &query).unwrap(),
                    query.answer(rows.clone()),
                    "{query:?}"
                );
            }
        }
    }
}

/// A database made before the indexes existed gets them at the next open for writing, with no step of its own, and
/// a taking-in then finds what it asks for through them.
#[test]
fn a_database_without_the_lookup_indexes_gets_them_when_next_opened() {
    use rusqlite::Connection;
    let dir = scratch("indexes");
    drop(storage(&dir).unwrap());
    let db = Connection::open(database(&dir)).unwrap();
    db.execute_batch("DROP INDEX events_statements; DROP INDEX events_by_time;")
        .unwrap();
    drop(storage(&dir).unwrap());
    // A connection opened before would still plan against the schema it read then.
    let db = Connection::open(database(&dir)).unwrap();
    let plan = |sql: &str| -> String {
        db.query_row(&format!("EXPLAIN QUERY PLAN {sql}"), [], |r| r.get(3))
            .unwrap()
    };
    let statements = plan(
        "SELECT * FROM events WHERE stream = 'project' \
         AND type IN ('store.writer-closed', 'store.writer-lost')",
    );
    assert!(statements.contains("events_statements"), "{statements}");
    let latest = plan(
        "SELECT ts, origin, seq FROM events WHERE stream = 'project' \
         ORDER BY ts DESC, origin DESC, seq DESC",
    );
    assert!(latest.contains("events_by_time"), "{latest}");
}

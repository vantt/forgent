//! Damage: kept state is reported so that it is folded again; damaged events are an error that says where they can
//! be refilled from, never an empty store.
mod common;

use std::{
    fs,
    io::{Seek, SeekFrom, Write},
    path::Path,
};

use common::{database, input, ledger, scratch, storage, store, FOLD, REFILL};
use fgos_store_core::{
    error::{Error, ErrorCode},
    ports::{
        ledger::Ledger,
        local::{Kept, LocalStorage},
    },
    state::{FieldValue, Query, Row},
};
use rusqlite::Connection;

const EVENTS: usize = 200;

/// A store with events and kept state, closed again.
fn filled(name: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    let mut store = store(&dir);
    let mut sample = store.ledger(&ledger()).unwrap();
    for n in 0..EVENTS {
        sample.append(&[input(&format!("k{n:03}"))]).unwrap();
    }
    dir
}

fn state(dir: &Path) -> Result<Vec<Row>, Error> {
    let mut store = store(dir);
    let rows = store.ledger(&ledger())?.state(FOLD)?.rows;
    Ok(rows)
}

fn sql(dir: &Path, statements: &str) {
    Connection::open(database(dir))
        .unwrap()
        .execute_batch(statements)
        .unwrap();
}

/// Overwrites the first page of a table or index with noise, in the database file itself.
fn smash(dir: &Path, name: &str) {
    let db = Connection::open(database(dir)).unwrap();
    db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    let size: u64 = db.query_row("PRAGMA page_size", [], |r| r.get(0)).unwrap();
    let page: u64 = db
        .query_row(
            "SELECT rootpage FROM sqlite_master WHERE name = ?1",
            [name],
            |r| r.get(0),
        )
        .unwrap();
    drop(db);
    let mut file = fs::File::options().write(true).open(database(dir)).unwrap();
    file.seek(SeekFrom::Start((page - 1) * size)).unwrap();
    file.write_all(&vec![0xAB; size as usize]).unwrap();
}

#[test]
fn a_half_written_record_of_the_kept_state_reads_as_damaged_and_is_folded_again() {
    let dir = filled("meta");
    let whole = state(&dir).unwrap();
    assert_eq!(whole.len(), EVENTS);
    sql(&dir, "UPDATE folds SET covers = '{\"half'");
    assert_eq!(
        storage(&dir).unwrap().kept(&ledger(), FOLD).unwrap(),
        Kept::Damaged
    );
    assert_eq!(state(&dir).unwrap(), whole);
}

#[test]
fn damaged_rows_refuse_one_read_and_are_folded_again_by_the_next_program() {
    let dir = filled("rows");
    let whole = state(&dir).unwrap();
    sql(
        &dir,
        "UPDATE state_rows SET value = '{\"half' WHERE key = 'k007'",
    );
    let refused = state(&dir).unwrap_err();
    assert_eq!(refused.code, ErrorCode::StoreIntegrity, "{refused}");
    assert_eq!(
        storage(&dir).unwrap().kept(&ledger(), FOLD).unwrap(),
        Kept::Damaged
    );
    assert_eq!(state(&dir).unwrap(), whole);
    assert!(matches!(
        storage(&dir).unwrap().kept(&ledger(), FOLD).unwrap(),
        Kept::Present { .. }
    ));
}

#[test]
fn missing_state_tables_are_made_again() {
    let dir = filled("no-state");
    let whole = state(&dir).unwrap();
    sql(&dir, "DROP TABLE state_rows");
    assert_eq!(
        storage(&dir).unwrap().kept(&ledger(), FOLD).unwrap(),
        Kept::Absent
    );
    assert_eq!(state(&dir).unwrap(), whole);
}

#[test]
fn state_pages_damaged_in_the_file_are_folded_again() {
    for table in ["folds", "state_rows", "state_fields"] {
        let dir = filled(&format!("pages-{table}"));
        let whole = state(&dir).unwrap();
        smash(&dir, table);
        // At most the one call that finds the damage is refused: a read here, or the write below.
        let again = state(&dir).or_else(|_| state(&dir)).expect(table);
        assert_eq!(again, whole, "{table}");
        let mut store = store(&dir);
        let mut sample = store.ledger(&ledger()).unwrap();
        if sample.append(&[input("after")]).is_err() {
            sample.append(&[input("after")]).expect(table);
        }
        assert_eq!(state(&dir).unwrap().len(), EVENTS + 1, "{table}");
        let open = Query {
            wanted: vec![("open".into(), FieldValue::Boolean(true))],
            ..Query::default()
        };
        assert!(!sample.select(FOLD, &open).expect(table).rows.is_empty());
    }
}

fn assert_refill(error: &Error) {
    assert_eq!(error.code, ErrorCode::StoreIntegrity, "{error}");
    for place in REFILL {
        assert!(error.detail.contains(place), "{error}");
    }
}

fn refused(dir: &Path) -> Error {
    storage(dir).err().expect("a damaged store does not open")
}

#[test]
fn a_damaged_event_table_is_an_error_that_names_where_to_refill_from() {
    let dir = filled("event-page");
    smash(&dir, "events");
    let error = storage(&dir)
        .and_then(|local| local.events(&ledger()))
        .unwrap_err();
    assert_refill(&error);

    let dir = filled("event-row");
    sql(&dir, "UPDATE events SET payload = x'7b' WHERE seq = 9");
    assert_refill(&storage(&dir).unwrap().events(&ledger()).unwrap_err());

    let dir = filled("event-table");
    sql(&dir, "DROP TABLE events");
    assert_refill(&refused(&dir));
    assert_refill(&refused(&dir));
}

#[test]
fn a_file_that_is_not_a_whole_store_is_never_an_empty_one() {
    for (name, bytes) in [("emptied", &b""[..]), ("noise", &[0x5A; 8192][..])] {
        let dir = filled(name);
        for suffix in ["-wal", "-shm"] {
            let _ = fs::remove_file(format!("{}{suffix}", database(&dir).display()));
        }
        fs::write(database(&dir), bytes).unwrap();
        assert_refill(&refused(&dir));
        assert_eq!(fs::read(database(&dir)).unwrap(), bytes, "left as found");
    }

    let dir = filled("cut");
    sql(&dir, "PRAGMA wal_checkpoint(TRUNCATE)");
    let half = fs::metadata(database(&dir)).unwrap().len() / 2;
    fs::File::options()
        .write(true)
        .open(database(&dir))
        .unwrap()
        .set_len(half)
        .unwrap();
    assert_refill(
        &storage(&dir)
            .and_then(|local| local.events(&ledger()))
            .unwrap_err(),
    );

    // The database is gone, but what may be in its log is not thrown away.
    let dir = filled("log-only");
    fs::remove_file(database(&dir)).unwrap();
    fs::write(format!("{}-wal", database(&dir).display()), [1; 4096]).unwrap();
    assert_refill(&refused(&dir));
}

#[test]
fn a_deleted_database_opens_as_a_new_one_that_says_so() {
    let dir = filled("deleted");
    fs::remove_file(database(&dir)).unwrap();
    let local = storage(&dir).unwrap();
    assert!(local.created(), "the opener has to rebuild it");
    assert_eq!(local.clone_id().unwrap(), None);
}

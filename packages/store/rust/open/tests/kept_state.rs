//! Kept state is what a fold from zero gives, also after foreign events that sort earlier, a damaged or missing
//! copy, and writes by a program that did not know the fold.
mod common;

use common::*;
use fgos_store_core::{
    ports::ledger::Ledger,
    state::{FieldValue, Query},
};
use fgos_store_open::{open_for_writing, Layout, Setup};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn assert_as_from_zero(dir: &Path) {
    for fold in [ITEMS, LOG] {
        let zero = from_zero(&mut read_from(dir), fold);
        assert_eq!(rows(&mut read_from(dir), fold), zero, "{fold} as read");
        assert_eq!(rows(&mut write_to(dir), fold), zero, "{fold} as kept");
    }
}

fn database(dir: &Path) -> PathBuf {
    Layout::new(&dir.join(".git")).unwrap().database()
}

#[test]
fn state_kept_with_each_write_is_the_fold_from_zero() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    for n in 0..20 {
        append(&mut store, &format!("k{n:02}"));
    }
    let open = Query {
        wanted: vec![("open".into(), FieldValue::Boolean(true))],
        ..Query::default()
    };
    let selected = store.ledger(LEDGER).unwrap().select(ITEMS, &open).unwrap();
    assert_eq!(selected.rows.len(), 20);
    drop(store);
    assert_as_from_zero(&dir);
}

#[test]
fn a_foreign_event_that_sorts_before_folded_ones_is_folded_in_its_place() {
    let world = World::new();
    let (a, b) = (world.clone("a", "machine-a"), world.clone("b", "machine-b"));
    let mut there = write_to(&b);
    there
        .ledger(LEDGER)
        .unwrap()
        .append(&[input_at("earlier", "2026-01-01T00:00:00.000Z")])
        .unwrap();
    push(&there);

    let mut here = write_to(&a);
    append(&mut here, "later");
    assert_eq!(keys(&mut here), ["later"]);
    assert_eq!(here.pull().unwrap().stored, 1);
    assert_eq!(keys(&mut here), ["earlier", "later"]);
    let log = rows(&mut here, LOG).remove(0).value;
    assert_eq!(log, serde_json::json!(["earlier", "later"]));
    drop(here);
    assert_as_from_zero(&a);
}

#[test]
fn a_damaged_kept_copy_is_folded_again_and_no_read_fails() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let mut store = write_to(&dir);
    for n in 0..20 {
        append(&mut store, &format!("k{n:02}"));
    }
    drop(store);

    // The kept value of one row, which no event payload reads like, becomes no JSON at all.
    let wanted = br#"{"kept":"k07"}"#;
    let mut bytes = fs::read(database(&dir)).unwrap();
    let found: Vec<usize> = bytes
        .windows(wanted.len())
        .enumerate()
        .filter(|(_, w)| *w == wanted)
        .map(|(at, _)| at)
        .collect();
    assert_eq!(found.len(), 1, "the kept value is stored once");
    bytes[found[0]] = b'[';
    fs::write(database(&dir), bytes).unwrap();

    let mut store = write_to(&dir);
    let kept = rows(&mut store, ITEMS);
    assert_eq!(kept.len(), 20);
    assert_eq!(kept, from_zero(&mut store, ITEMS));
    drop(store);
    assert_as_from_zero(&dir);
}

#[test]
fn events_written_without_the_rule_are_in_the_state_the_rule_reads() {
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    let without_rules = || {
        open_for_writing(
            &dir,
            Setup {
                rules: Vec::new(),
                ..setup(&dir)
            },
            writer(),
        )
        .unwrap()
        .unwrap()
    };
    // The kept copy is missing altogether, then behind.
    append(&mut without_rules(), "first");
    assert_as_from_zero(&dir);
    append(&mut without_rules(), "second");
    assert_eq!(rows(&mut read_from(&dir), ITEMS).len(), 2);
    assert_as_from_zero(&dir);
}

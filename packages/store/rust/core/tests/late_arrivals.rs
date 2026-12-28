//! Behaviour: what arrives late, deferred or written again is folded as a whole read shows it.
use crate::common::{alpha, note, Machine};
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    order::Positions,
    ports::ledger::{EventInput, Ledger},
    state::{FoldRule, Row, Rows},
    store::Store,
};

fn all(s: &Store) -> Vec<Envelope> {
    s.outgoing(&Positions::new()).unwrap()
}
fn rows(s: &mut Store) -> Vec<String> {
    let mut l = s.ledger(&alpha()).unwrap();
    let state = l.state("notes").unwrap();
    state
        .rows
        .iter()
        .map(|r| format!("{}={}", r.key, r.value))
        .collect()
}
fn write(s: &mut Store, minute: u32, text: &str) {
    let mut e: EventInput = note(text);
    e.ts = format!("2026-01-01T00:{minute:02}:00.000Z");
    s.ledger(&alpha()).unwrap().append(&[e]).unwrap();
}

/// Records the identity each event is folded under.
struct Seen(LedgerId);
impl FoldRule for Seen {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        "notes"
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, e: &Envelope) -> Result<(), Error> {
        let text = e.payload["note"].as_str().unwrap_or(&e.event_type);
        let key = format!("{text}/{}.{}", &e.origin[..4], e.seq);
        rows.put(Row {
            key,
            value: 1.into(),
            fields: Default::default(),
        });
        Ok(())
    }
}
fn seen(m: &Machine) -> Store {
    Store::open_for_writing(
        m.ports(),
        crate::common::declarations(),
        vec![Box::new(Seen(alpha()))],
        "w",
        Box::new(|t: &str| t.to_owned()),
    )
    .unwrap()
}

#[test]
fn a_late_original_of_a_lost_writer_is_folded() {
    let (ma, mb) = (Machine::new(1), Machine::new(2));
    let (mut a, mut b) = (ma.open("a"), mb.open("b"));
    for i in 1..=6 {
        write(&mut b, i, &format!("b{i}"));
    }
    let lost = b.clone_id().unwrap().unwrap();
    let theirs = all(&b);
    let have: Vec<_> = theirs
        .iter()
        .filter(|e| e.seq != 3 && e.seq != 6)
        .cloned()
        .collect();
    a.receive(&have).unwrap();
    a.declare_lost(&lost, 3, "disk died").unwrap();
    a.receive(&theirs[5..6]).unwrap();
    a.receive(&theirs[2..3]).unwrap();
    let mut fresh = Machine::new(9).open("f");
    fresh.receive(&all(&a)).unwrap();
    assert_eq!(rows(&mut a), rows(&mut fresh));
}

#[test]
fn a_statement_that_waited_is_not_folded() {
    let (mut a, mut b, mut d) = (
        seen(&Machine::new(11)),
        seen(&Machine::new(12)),
        seen(&Machine::new(13)),
    );
    write(&mut d, 1, "d1");
    write(&mut d, 2, "d2");
    let lost = d.clone_id().unwrap().unwrap();
    write(&mut b, 3, "b1");
    b.receive(&all(&d)[1..]).unwrap();
    b.declare_lost(&lost, 1, "gone").unwrap();
    let from_b: Vec<_> = all(&b).into_iter().filter(|e| e.origin != lost).collect();
    let (statement, b1): (Vec<_>, Vec<_>) = from_b
        .into_iter()
        .partition(|e| e.event_type == "store.writer-lost");
    let mut y = seen(&Machine::new(15));
    write(&mut y, 0, "y1");
    a.receive(&all(&y)).unwrap();
    a.receive(&statement).unwrap();
    a.receive(&b1).unwrap();
    let mut f = seen(&Machine::new(14));
    f.receive(&all(&a)).unwrap();
    assert_eq!(rows(&mut a), rows(&mut f));
}

#[test]
fn a_rewritten_event_that_waited_is_folded_as_it_first_was() {
    let (mut x, mut a, mut c, mut f) = (
        seen(&Machine::new(21)),
        seen(&Machine::new(22)),
        seen(&Machine::new(23)),
        seen(&Machine::new(24)),
    );
    write(&mut x, 1, "x1");
    a.receive(&all(&x)).unwrap();
    write(&mut a, 2, "a1");
    let own = a.clone_id().unwrap().unwrap();
    let mut other = all(&a).into_iter().find(|e| e.origin == own).unwrap();
    other.payload = serde_json::json!({"note":"elsewhere"});
    other.h = other.compute_hash().unwrap();
    a.receive(&[other]).unwrap();
    let xid = x.clone_id().unwrap().unwrap();
    let (x1, rest): (Vec<_>, Vec<_>) = all(&a).into_iter().partition(|e| e.origin == xid);
    c.receive(&rest).unwrap();
    c.receive(&x1).unwrap();
    f.receive(&all(&c)).unwrap();
    assert_eq!(rows(&mut c), rows(&mut f));
}

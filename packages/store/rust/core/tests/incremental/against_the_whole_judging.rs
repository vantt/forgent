//! Random histories taken in twice: by a clone as it is, and by one that judges the whole copy every time. Both have
//! the same seed, so they close ids alike; after each step they must hold and keep the same.
use super::Counting;
use crate::common::Machine;
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::Error,
    floor::MergeRule,
    ledger::LedgerId,
    order::Positions,
    ports::{
        ledger::{Decision, EventInput, Ledger},
        local::{Kept, LocalStorage},
    },
    state::{FoldRule, Query, Row, Rows},
    store::{Ports, Store},
};
use serde_json::json;
use std::{cell::Cell, rc::Rc};

/// Two ordered ledgers kept on git and a mergeable one.
const LEDGERS: [&str; 3] = ["project:alpha", "project:delta", "project:kept"];
const DECLARATION: &str = r#"{"v":1,
 "types":[{"type":"sample.noted","domain":"sample","schemaVersion":1,"sealOnWrite":false}],
 "ledgers":[
  {"ledger":"project:alpha","folds":[{"name":"rows","ruleVersion":1}]},
  {"ledger":"project:delta","folds":[{"name":"rows","ruleVersion":1}]},
  {"ledger":"project:kept","durable":"none","state":"mergeable","folds":[{"name":"rows","ruleVersion":1}]}
 ]}"#;

/// A row per event under the identity it is folded as; an ordered ledger also numbers them in fold order.
struct Identities(LedgerId, bool);

impl FoldRule for Identities {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        "rows"
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let key = format!(
            "{}/{}.{}",
            event.payload["note"].as_str().unwrap_or(&event.event_type),
            &event.origin[..4],
            event.seq
        );
        let value = if self.1 {
            1
        } else {
            let count = rows.get("")?.and_then(|r| r.value.as_u64()).unwrap_or(0) + 1;
            rows.put(Row {
                key: String::new(),
                value: count.into(),
                fields: Default::default(),
            });
            count
        };
        rows.put(Row {
            key,
            value: value.into(),
            fields: Default::default(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        self.1.then_some(self)
    }
}

impl MergeRule for Identities {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
}

struct Clone_ {
    machine: Machine,
    store: Store,
}

fn open(seed: u64, blind: bool) -> Clone_ {
    let machine = Machine::new(seed);
    let ports = machine.ports();
    let ports = Ports {
        local: Box::new(Counting {
            inner: ports.local,
            whole: Rc::new(Cell::new(0)),
            blind,
        }),
        ..ports
    };
    let mut declarations = Declarations::new();
    declarations.add_document(DECLARATION).unwrap();
    let rules: Vec<Box<dyn FoldRule>> = LEDGERS
        .iter()
        .map(|name| {
            let id = LedgerId::parse(name).unwrap();
            Box::new(Identities(id, name.ends_with("kept"))) as Box<dyn FoldRule>
        })
        .collect();
    let store = Store::open_for_writing(
        ports,
        declarations,
        rules,
        "writer",
        Box::new(|text: &str| text.to_owned()),
    )
    .unwrap();
    Clone_ { machine, store }
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    /// Some of `events`, mostly in order, some twice.
    fn some(&mut self, mut events: Vec<Envelope>) -> Vec<Envelope> {
        let keep = 1 + self.below(10);
        events.retain(|_| self.below(10) < keep);
        if !events.is_empty() {
            for _ in 0..self.below(3) {
                let at = self.below(events.len() as u64) as usize;
                events.push(events[at].clone());
            }
        }
        if self.below(3) == 0 {
            for i in (1..events.len()).rev() {
                events.swap(i, self.below(i as u64 + 1) as usize);
            }
        }
        let most = 1 + self.below(8) as usize;
        let from = self.below(events.len().saturating_sub(most) as u64 + 1) as usize;
        events.into_iter().skip(from).take(most).collect()
    }
}

fn everything(clone: &Clone_) -> Vec<Envelope> {
    clone.store.outgoing(&Positions::new()).unwrap()
}

fn write(clone: &mut Clone_, random: &mut Random, text: String) -> Option<String> {
    let ledger = LedgerId::parse(LEDGERS[random.below(3) as usize]).unwrap();
    let event = EventInput {
        event_type: "sample.noted".into(),
        schema_version: 1,
        payload: json!({ "note": text }),
        ts: format!("2026-01-01T00:{:02}:00.000Z", random.below(60)),
    };
    // A write that read the other ordered ledger names how far it read it.
    let read_to = (random.below(3) == 0).then(|| clone.store.held().unwrap());
    let mut open = clone.store.ledger(&ledger).unwrap();
    let answer = match read_to {
        Some(read_to) => open
            .append_after(&read_to, &mut |_| Ok(Decision::Write(vec![event.clone()])))
            .err(),
        None => open.append(&[event]).err(),
    };
    answer.map(|error| error.code.as_str().to_owned())
}

/// Another event at the number of one of `events`.
fn forged(random: &mut Random, events: &[Envelope], text: String) -> Option<Envelope> {
    if events.is_empty() {
        return None;
    }
    let mut event = events[random.below(events.len() as u64) as usize].clone();
    if event.event_type != "sample.noted" {
        return None;
    }
    event.payload = json!({ "note": text });
    event.h = event.compute_hash().unwrap();
    Some(event)
}

/// What a clone holds and keeps.
fn kept(clone: &Clone_) -> Vec<String> {
    let disk: &dyn LocalStorage = &clone.machine.storage;
    let mut out = vec![format!(
        "id {:?} held {:?}",
        clone.store.clone_id().unwrap(),
        clone.store.held().unwrap()
    )];
    for name in LEDGERS {
        let id = LedgerId::parse(name).unwrap();
        let rows: Vec<String> = disk
            .rows(&id, "rows", &Query::default())
            .unwrap()
            .into_iter()
            .map(|r| format!("{}={}", r.key, r.value))
            .collect();
        let covers = match disk.kept(&id, "rows").unwrap() {
            Kept::Present { covers, .. } => format!("{covers:?}"),
            other => format!("{other:?}"),
        };
        let mut aside: Vec<String> = disk
            .set_aside(&id)
            .unwrap()
            .into_iter()
            .map(|e| e.h)
            .collect();
        aside.sort();
        out.push(format!("{name} rows {rows:?}"));
        out.push(format!("{name} covers {covers} aside {aside:?}"));
        for note in ["applied", "waiting"] {
            out.push(format!(
                "{name} {note} {:?}",
                disk.note(&format!("{note}:{name}")).unwrap()
            ));
        }
    }
    out
}

fn history(seed: u64) {
    let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut sources: Vec<Clone_> = (0..3).map(|n| open(seed * 10 + n, false)).collect();
    let mut fast = open(seed * 10 + 7, false);
    let mut whole = open(seed * 10 + 7, true);
    for step in 0..90 {
        let one = random.below(3) as usize;
        let other = (one + 1 + random.below(2) as usize) % 3;
        let what = random.below(20);
        match what {
            0..=3 => {
                write(&mut sources[one], &mut random, format!("s{step}"));
            }
            4..=5 => {
                let events = random.some(everything(&sources[other]));
                let _ = sources[one].store.receive(&events);
            }
            6..=12 => {
                let events = random.some(everything(&sources[one]));
                let fast = fast.store.receive(&events).map(|a| a.stored);
                let whole = whole.store.receive(&events).map(|a| a.stored);
                assert_eq!(fast.ok(), whole.ok(), "seed {seed} step {step}");
            }
            13 => {
                let before = random.0;
                let a = write(&mut fast, &mut random, format!("t{step}"));
                random.0 = before;
                let b = write(&mut whole, &mut random, format!("t{step}"));
                assert_eq!(a, b, "seed {seed} step {step}");
            }
            14..=15 => {
                // A source is declared lost, here or by another source.
                let Some(lost) = sources[one].store.clone_id().unwrap() else {
                    continue;
                };
                let from = 1 + random.below(4);
                if random.below(2) == 0 {
                    let a = fast.store.declare_lost(&lost, from, "gone").is_ok();
                    let b = whole.store.declare_lost(&lost, from, "gone").is_ok();
                    assert_eq!(a, b, "seed {seed} step {step}");
                } else {
                    let _ = sources[other].store.declare_lost(&lost, from, "gone");
                }
            }
            16 => {
                let events = everything(if random.below(3) == 0 {
                    &fast
                } else {
                    &sources[one]
                });
                if let Some(event) = forged(&mut random, &events, format!("f{step}")) {
                    let events = [event];
                    let _ = sources[other].store.receive(&events);
                    if random.below(2) == 0 {
                        let a = fast.store.receive(&events).map(|a| a.stored).ok();
                        let b = whole.store.receive(&events).map(|a| a.stored).ok();
                        assert_eq!(a, b, "seed {seed} step {step}");
                    }
                }
            }
            _ => {
                let events = random.some(everything(&fast));
                let _ = sources[one].store.receive(&events);
            }
        }
        let differ: Vec<(String, String)> = kept(&fast)
            .into_iter()
            .zip(kept(&whole))
            .filter(|(fast, whole)| fast != whole)
            .collect();
        assert!(
            differ.is_empty(),
            "seed {seed} step {step} action {what}: {differ:#?}"
        );
    }
}

/// Behaviour: whatever arrives, in whatever order, taking in only what is new keeps what judging the whole copy
/// keeps.
#[test]
fn taking_in_what_is_new_keeps_what_judging_the_whole_copy_keeps() {
    let seeds = std::env::var("FGOS_HISTORY_SEEDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(300);
    for seed in 1..=seeds {
        history(seed);
    }
}

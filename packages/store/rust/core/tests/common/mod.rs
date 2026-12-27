//! A sample component: one declaration, one fold, and a store over the in-memory adapters.
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    memory::{ManualClock, MemoryLock, MemoryStorage, SeededRandom},
    ports::ledger::EventInput,
    state::{FieldValue, FoldRule, Row, Rows},
    store::{Ports, Store},
};
use serde_json::json;

/// One git ledger, one without a durable place, one for this machine only.
pub const DECLARATION: &str = r#"{"v":1,
 "types":[{"type":"sample.noted","domain":"sample","schemaVersion":1,"sealOnWrite":false}],
 "ledgers":[
  {"ledger":"project:alpha","folds":[{"name":"notes","ruleVersion":1,"fields":[{"name":"author","type":"text"}]}]},
  {"ledger":"project:beta","durable":"none"},
  {"ledger":"project:gamma","sync":"machine","durable":"none"}
 ]}"#;

pub fn declarations() -> Declarations {
    let mut declarations = Declarations::new();
    declarations.add_document(DECLARATION).unwrap();
    declarations
}

pub fn alpha() -> LedgerId {
    LedgerId::parse("project:alpha").unwrap()
}

/// The notes in the order the store applied them: each row remembers its place.
pub struct Notes {
    ledger: LedgerId,
    pub version: u32,
}

impl Notes {
    pub fn rule() -> Box<dyn FoldRule> {
        Box::new(Self {
            ledger: alpha(),
            version: 1,
        })
    }
}

impl FoldRule for Notes {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }
    fn name(&self) -> &str {
        "notes"
    }
    fn rule_version(&self) -> u32 {
        self.version
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let count = rows
            .get("count")?
            .and_then(|row| row.value.as_u64())
            .unwrap_or(0)
            + 1;
        rows.put(Row {
            key: "count".into(),
            value: json!(count),
            fields: Default::default(),
        });
        let note = event.payload["note"].as_str().unwrap_or("").to_owned();
        rows.put(Row {
            key: note,
            value: json!(count),
            fields: [("author".into(), FieldValue::Text(event.src.clone()))].into(),
        });
        Ok(())
    }
}

#[derive(Clone)]
pub struct Machine {
    pub storage: MemoryStorage,
    pub lock: MemoryLock,
    pub clock: ManualClock,
    pub random: SeededRandom,
}

impl Machine {
    pub fn new(seed: u64) -> Self {
        Self {
            storage: MemoryStorage::new(),
            lock: MemoryLock::default(),
            clock: ManualClock::default(),
            random: SeededRandom::new(seed),
        }
    }
    pub fn ports(&self) -> Ports {
        Ports {
            local: Box::new(self.storage.clone()),
            lock: Box::new(self.lock.clone()),
            clock: Box::new(self.clock.clone()),
            random: Box::new(self.random.clone()),
        }
    }
    /// A store that masks the declared secret `hunter2`.
    pub fn open(&self, writer: &str) -> Store {
        Store::open_for_writing(
            self.ports(),
            declarations(),
            vec![Notes::rule()],
            writer,
            Box::new(|text: &str| text.replace("hunter2", "***")),
        )
        .unwrap()
    }
}

pub fn note(text: &str) -> EventInput {
    EventInput {
        event_type: "sample.noted".into(),
        schema_version: 1,
        payload: json!({ "note": text }),
        ts: "2026-01-01T00:00:00.000Z".into(),
    }
}

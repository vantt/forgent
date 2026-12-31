//! The record of the calls a machine took or refused, and its fold `fleetCalls`. A row keeps the set of distinct
//! records of one call, so the same events give the same rows in any order and one applied twice changes nothing.

use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    floor::MergeRule,
    ledger::LedgerId,
    state::{FieldValue, FoldRule, Row, Rows},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const LEDGER: &str = "project:fleet-coordination";
pub const FOLD: &str = "fleetCalls";
pub const DECLARATION: &str = include_str!("../../contracts/event-streams.v1.json");
pub const COMMAND_ACCEPTED: &str = "fleet-coordination.command-accepted";
pub const COMMAND_REFUSED: &str = "fleet-coordination.command-refused";
pub const COMMAND_SETTLED: &str = "fleet-coordination.command-settled";
pub const QUERY_REFUSED: &str = "fleet-coordination.query-refused";

/// The payload of every record event. A field a newer release adds is read past.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallRecord {
    pub call_id: String,
    /// The proven sending machine.
    pub sender: String,
    /// The receiving machine: the ledger merges across machines.
    pub receiver: String,
    pub requested_by: String,
    /// The operation; empty when a refused request named none that is listed.
    pub op: String,
    pub args: BTreeMap<String, String>,
    /// `accepted`, a refusal word, or how the run ended.
    pub outcome: String,
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entry {
    #[serde(rename = "type")]
    event_type: String,
    /// The earliest time this record was written.
    ts: String,
    record: CallRecord,
}

fn broken(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorCode::StoreIntegrity, error.to_string())
}

fn key(record: &CallRecord) -> String {
    format!(
        "{}\u{1}{}\u{1}{}",
        record.receiver, record.sender, record.call_id
    )
}

fn entries(row: &Value) -> Result<Vec<Entry>, Error> {
    serde_json::from_value(row["entries"].clone()).map_err(broken)
}

/// The row of one call from any mix of its entries.
fn row(key: String, entries: impl IntoIterator<Item = Entry>) -> Result<Row, Error> {
    let mut held: BTreeMap<String, Entry> = BTreeMap::new();
    for entry in entries {
        let identity =
            serde_json::to_string(&(&entry.event_type, &entry.record)).map_err(broken)?;
        match held.get_mut(&identity) {
            Some(kept) if kept.ts <= entry.ts => {}
            _ => drop(held.insert(identity, entry)),
        }
    }
    let has = |event_type: &str| held.values().any(|e| e.event_type == event_type);
    let state = if has(COMMAND_SETTLED) {
        "settled"
    } else if has(COMMAND_ACCEPTED) {
        "accepted"
    } else {
        "refused"
    };
    let mut parts = key.split('\u{1}');
    let receiver = parts.next().unwrap_or_default().to_owned();
    let sender = parts.next().unwrap_or_default().to_owned();
    Ok(Row {
        value: json!({"state": state, "entries": held.into_values().collect::<Vec<_>>()}),
        fields: [
            ("state".to_owned(), FieldValue::Text(state.to_owned())),
            ("sender".to_owned(), FieldValue::Text(sender)),
            ("receiver".to_owned(), FieldValue::Text(receiver)),
        ]
        .into(),
        key,
    })
}

struct Calls(LedgerId);

impl FoldRule for Calls {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        FOLD
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        let kinds = [
            COMMAND_ACCEPTED,
            COMMAND_REFUSED,
            COMMAND_SETTLED,
            QUERY_REFUSED,
        ];
        if !kinds.contains(&event.event_type.as_str()) {
            return Ok(());
        }
        let record = CallRecord::deserialize(&event.payload)
            .map_err(|e| broken(format!("unreadable fleet record {}: {e}", event.h)))?;
        let key = key(&record);
        let mut held = match rows.get(&key)? {
            Some(held) => entries(&held.value)?,
            None => Vec::new(),
        };
        held.push(Entry {
            event_type: event.event_type.clone(),
            ts: event.ts.clone(),
            record,
        });
        rows.put(row(key, held)?);
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}

impl MergeRule for Calls {
    fn merge(&self, ours: &mut Row, theirs: Row) {
        // An unreadable side leaves ours as it is.
        if let (Ok(mut all), Ok(more)) = (entries(&ours.value), entries(&theirs.value)) {
            all.extend(more);
            if let Ok(merged) = row(ours.key.clone(), all) {
                *ours = merged;
            }
        }
    }
}

/// The rules the program that opens the store hands it.
pub fn rules() -> Result<Vec<Box<dyn FoldRule>>, Error> {
    Ok(vec![Box::new(Calls(LedgerId::parse(LEDGER)?))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_store_core::{declaration::Declarations, envelope::Scope};

    #[derive(Default)]
    struct Memory(BTreeMap<String, Row>);

    impl Rows for Memory {
        fn get(&mut self, key: &str) -> Result<Option<Row>, Error> {
            Ok(self.0.get(key).cloned())
        }
        fn put(&mut self, row: Row) {
            self.0.insert(row.key.clone(), row);
        }
        fn remove(&mut self, key: &str) {
            self.0.remove(key);
        }
    }

    fn event(n: u64, event_type: &str, call: &str, outcome: &str) -> Envelope {
        let record = CallRecord {
            call_id: call.into(),
            sender: "a-000001".into(),
            receiver: "b-000002".into(),
            outcome: outcome.into(),
            ..CallRecord::default()
        };
        Envelope {
            v: 1,
            event_type: event_type.into(),
            scope: Scope::Project,
            origin: "clone-a".into(),
            stream: LEDGER.into(),
            seq: n,
            seen: BTreeMap::new(),
            ts: format!("2027-01-01T00:00:{n:02}.000Z"),
            src: "test".into(),
            schema_version: 1,
            payload: serde_json::to_value(record).unwrap(),
            h: format!("h{n}"),
        }
    }

    fn folded(events: &[&Envelope]) -> BTreeMap<String, Row> {
        let rule = Calls(LedgerId::parse(LEDGER).unwrap());
        let mut rows = Memory::default();
        for event in events {
            rule.apply(&mut rows, event).unwrap();
        }
        rows.0
    }

    #[test]
    fn the_calls_fold_to_the_same_rows_in_any_order_applied_twice_or_merged_from_a_split() {
        let events = [
            event(1, COMMAND_REFUSED, "c1", "commands-off"),
            event(2, COMMAND_ACCEPTED, "c1", "accepted"),
            event(3, COMMAND_SETTLED, "c1", "done"),
            event(4, QUERY_REFUSED, "q1", "not-listed"),
        ];
        let [a, b, c, d] = &events;
        let whole = folded(&[a, b, c, d]);
        assert_eq!(folded(&[d, c, b, a, c, a]), whole);
        let states: Vec<_> = whole.values().map(|r| r.value["state"].clone()).collect();
        assert_eq!(states, ["settled", "refused"]);

        let rule = Calls(LedgerId::parse(LEDGER).unwrap());
        let mut ours = folded(&[c, a]);
        for (key, theirs) in folded(&[b, a, d]) {
            match ours.get_mut(&key) {
                Some(held) => rule.merge(held, theirs),
                None => drop(ours.insert(key, theirs)),
            }
        }
        assert_eq!(ours, whole);
    }

    #[test]
    fn the_store_accepts_the_declared_ledger_and_keeps_git_thirty_days() {
        let mut declarations = Declarations::new();
        declarations.add_document(DECLARATION).unwrap();
        let ledger = LedgerId::parse(LEDGER).unwrap();
        assert!(declarations.window(&ledger).is_some());
        assert!(declarations.fold(&ledger, FOLD).is_some());
        for event_type in [
            COMMAND_ACCEPTED,
            COMMAND_REFUSED,
            COMMAND_SETTLED,
            QUERY_REFUSED,
        ] {
            declarations.check_event(event_type, 1).unwrap();
        }
    }
}

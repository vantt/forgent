//! A stand-in for a component's mergeable state, shaped like the ones the store will keep for supervision: entries
//! that are raised and finished, a keeper's starts and give-backs, and one "latest" value. Some [`Fault`]s break it.
use crate::fault::Fault;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::{stamp, MergeRule, Stamp},
    ledger::LedgerId,
    state::{FoldRule, Row, Rows},
};
use serde_json::{json, Value};

pub const RAISE: &str = "model.raise";
pub const DONE: &str = "model.done";
pub const START: &str = "model.start";
pub const BACK: &str = "model.back";
pub const SET: &str = "model.set";
pub const FOLD: &str = "entries";

pub struct Component {
    ledger: LedgerId,
    fault: Option<Fault>,
}

impl Component {
    pub fn new(ledger: LedgerId, fault: Option<Fault>) -> Self {
        Self { ledger, fault }
    }

    /// Whether `theirs` replaces `ours` as the latest value.
    fn newer(&self, ours: &Value, theirs: &Value) -> bool {
        let read = |v: &Value| serde_json::from_value::<Stamp>(v["stamp"].clone()).ok();
        match self.fault {
            Some(Fault::LatestByClock) => theirs["ts"].as_str() > ours["ts"].as_str(),
            Some(Fault::NoTieRule) => read(theirs).map(|s| s.step) >= read(ours).map(|s| s.step),
            _ => read(theirs) > read(ours),
        }
    }
}

fn row(key: String, value: Value) -> Row {
    Row {
        key,
        value,
        fields: Default::default(),
    }
}

impl FoldRule for Component {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }
    fn name(&self) -> &str {
        FOLD
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        match event.event_type.as_str() {
            RAISE | DONE => {
                let key = format!("entry/{}", event.payload["entry"].as_str().unwrap_or(""));
                let done = event.event_type == DONE;
                let owner = (!done).then(|| stamp(event));
                let next = row(key.clone(), json!({"owner": owner, "done": done}));
                match rows.get(&key)? {
                    Some(mut held) => {
                        self.merge(&mut held, next);
                        rows.put(held);
                    }
                    None => rows.put(next),
                }
            }
            START if self.fault == Some(Fault::CountStarts) => {
                let held = rows.get("rounds")?.and_then(|r| r.value.as_i64());
                rows.put(row("rounds".into(), json!(held.unwrap_or(0) + 1)));
            }
            BACK if self.fault == Some(Fault::CountStarts) => {
                let held = rows.get("rounds")?.and_then(|r| r.value.as_i64());
                rows.put(row("rounds".into(), json!(held.unwrap_or(0) - 1)));
            }
            START => rows.put(row(format!("start/{}", event.h), json!({"ts": event.ts}))),
            BACK => {
                let start = event.payload["start"].as_str().unwrap_or("");
                if self.fault == Some(Fault::ForgetGiveBacks) {
                    rows.remove(&format!("start/{start}"));
                } else {
                    rows.put(row(format!("back/{start}"), Value::Null));
                }
            }
            SET => {
                let next = json!({
                    "stamp": stamp(event),
                    "ts": event.ts,
                    "value": event.payload["value"],
                });
                match rows.get("value")? {
                    Some(held) if !self.newer(&held.value, &next) => (),
                    _ => rows.put(row("value".into(), next)),
                }
            }
            _ => (),
        }
        Ok(())
    }
}

impl MergeRule for Component {
    fn merge(&self, ours: &mut Row, theirs: Row) {
        if ours.key.starts_with("entry/") {
            let done = ours.value["done"] == true || theirs.value["done"] == true;
            let owner = [&ours.value["owner"], &theirs.value["owner"]]
                .into_iter()
                .filter_map(|v| serde_json::from_value::<Stamp>(v.clone()).ok())
                .min();
            ours.value = json!({"owner": owner, "done": done});
        } else if ours.key == "rounds" {
            let sum = ours.value.as_i64().unwrap_or(0) + theirs.value.as_i64().unwrap_or(0);
            ours.value = json!(sum);
        } else if ours.key == "value" && self.newer(&ours.value, &theirs.value) {
            *ours = theirs;
        }
    }
}

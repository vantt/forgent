//! Supervision's kept state: the fold rules it hands the store, and the rows they keep.
//!
//! The queue and the keeper's history are read from two ledgers as one: `project`, where releases from before the
//! move write, and `project:supervision`. Release checks are read from `project` and `project:release-check`. Every
//! rule keeps sets that only grow, so two clones hold the same rows whatever order the events arrived in. The
//! allocation ledger (`project:allocation`) is read alone, and its fold and merge are a rule of their own
//! ([`crate::ledger_rule`]).

use crate::keeper::{base_reason, Action, Decision, Key, POOL_FULL};
use crate::ledger::STREAM as ALLOCATION_LEDGER;
use crate::ledger_rule::AllocationRule;
pub use crate::queue::QUEUE_FOLD;
use crate::queue::{is_open, open_row, queue, raised_key, row, Apply};
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::MergeRule,
    ledger::LedgerId,
    state::{FoldRule, Row, Rows},
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const SHARED: &str = "project";
pub const LEDGER: &str = "project:supervision";
pub const CHECKS_LEDGER: &str = "project:release-check";
pub const KEEPER_FOLD: &str = "keeper";
pub const CHECKS_FOLD: &str = "release-checks";
pub const CHECK_GREEN: &str = "supervision.release-check-green";

/// The payload fields only a record in [`LEDGER`] carries: the step that says which record is the latest, and the
/// start a `lane-pool-full` hold gives back. Releases that write [`SHARED`] refuse a field they do not know.
pub(crate) const STEP: &str = "stepNo";
pub(crate) const RETURNS: &str = "returns";

fn key_text(key: &Key) -> String {
    format!("{}\u{1}{}", key.0, key.1)
}

/// The decision a keeper event records, without the fields only the newer ledger's records carry.
pub(crate) fn decision_of(event: &Envelope) -> Result<Option<Decision>, Error> {
    if !event.event_type.starts_with("supervision.keeper-") {
        return Ok(None);
    }
    let mut payload = event.payload.clone();
    if let Some(map) = payload.as_object_mut() {
        map.remove(STEP);
        map.remove(RETURNS);
    }
    serde_json::from_value(payload).map(Some).map_err(|e| {
        fgos_store_core::error::invalid(format!("unreadable keeper record {}: {e}", event.h))
    })
}

const COUNTS: &str = "n";

/// Starts and starts given back are two sets named by the start's hash; the rounds of a step are computed from
/// them and never kept. `latest` is decided by the step number, then by writer and number.
pub(crate) fn keeper(rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
    let mut counts = rows.get(COUNTS)?.map_or_else(
        || json!({"ts": "", "step": 0, "records": 0}),
        |held| held.value,
    );
    let later = |a: &str, b: &str| {
        fgos_identity::text::iso_utc_secs(a) > fgos_identity::text::iso_utc_secs(b)
    };
    if later(&event.ts, counts["ts"].as_str().unwrap_or_default()) {
        counts["ts"] = json!(event.ts);
    }
    if let Some(decision) = decision_of(event)? {
        let step = event.payload[STEP].as_u64().unwrap_or(0);
        counts["step"] = json!(step.max(counts["step"].as_u64().unwrap_or(0)));
        let records = counts["records"].as_u64().unwrap_or(0) + 1;
        counts["records"] = json!(records);
        let key = key_text(&(decision.item.clone(), decision.step.clone()));
        let open = format!("o:{key}");
        if decision.action == Action::Start {
            rows.put(row(
                format!("s:{key}\u{1}{}", event.h),
                json!({"item": decision.item, "step": decision.step, "start": event.h, "ts": event.ts}),
            ));
            rows.put(row(open.clone(), json!(event.h)));
        } else if decision.action == Action::Hold && base_reason(&decision.reason) == POOL_FULL {
            // A record that names no start gives back the last one before it.
            let given = match event.payload[RETURNS].as_str() {
                Some(start) => Some(start.to_owned()),
                None => rows
                    .get(&open)?
                    .and_then(|held| held.value.as_str().map(str::to_owned)),
            };
            if let Some(start) = given {
                rows.put(row(format!("g:{key}\u{1}{start}"), json!(start)));
                rows.remove(&open);
            }
        }
        // Records without a step number are in one ledger, in its order.
        let order = if step == 0 {
            format!("{:020}|{records:020}", 0)
        } else {
            format!("{step:020}|{}|{:020}", event.origin, event.seq)
        };
        let latest = format!("l:{key}");
        let newer = rows
            .get(&latest)?
            .is_none_or(|held| held.value["order"].as_str() < Some(order.as_str()));
        if newer {
            rows.put(row(
                latest,
                json!({"order": order, "decision": decision, "ts": event.ts}),
            ));
        }
    }
    rows.put(row(COUNTS.to_owned(), counts));
    Ok(())
}

pub(crate) fn check_key(tip: &str, checks: &str, env: &str) -> String {
    format!("c:{}", json!([tip, checks, env]))
}

pub(crate) fn checks(rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
    if event.event_type != CHECK_GREEN {
        return Ok(());
    }
    let text = |key: &str| event.payload.get(key).and_then(Value::as_str);
    let (Some(tip), Some(checks), Some(env)) = (text("tip"), text("checks"), text("env")) else {
        return Ok(());
    };
    let key = check_key(tip, checks, env);
    let newer = rows
        .get(&key)?
        .is_none_or(|held| held.value["ts"].as_str() < Some(event.ts.as_str()));
    if newer {
        rows.put(row(key, json!({"ts": event.ts, "payload": event.payload})));
    }
    Ok(())
}

/// How the rows of two clones make one, in either order.
impl MergeRule for Rule {
    fn merge(&self, ours: &mut Row, theirs: Row) {
        let order = |v: &Value| v["order"].as_str().unwrap_or_default().to_owned();
        let text = |v: &Value| v.to_string();
        match ours.key.split_once(':').map(|(kind, _)| kind) {
            // Two raises of one entry: the smaller key; handled on either side, handled.
            Some("r") => {
                let open = is_open(ours) && is_open(&theirs);
                if theirs.value["key"].as_str() < ours.value["key"].as_str() {
                    ours.value = theirs.value;
                }
                *ours = open_row(ours.key.clone(), ours.value.take(), open);
            }
            Some("l") if order(&theirs.value) > order(&ours.value) => *ours = theirs,
            Some("c") => {
                let later = |v: &Value| (v["ts"].as_str().map(str::to_owned), text(v));
                if later(&theirs.value) > later(&ours.value) {
                    *ours = theirs;
                }
            }
            Some("o") if text(&theirs.value) > text(&ours.value) => *ours = theirs,
            None if ours.key == COUNTS => {
                for field in ["step", "records"] {
                    let most = theirs.value[field].as_u64().max(ours.value[field].as_u64());
                    ours.value[field] = json!(most.unwrap_or(0));
                }
                let secs =
                    |v: &Value| fgos_identity::text::iso_utc_secs(v["ts"].as_str().unwrap_or(""));
                if secs(&theirs.value) > secs(&ours.value) {
                    ours.value["ts"] = theirs.value["ts"].clone();
                }
            }
            _ => (),
        }
    }

    fn finish(&self, rows: &mut BTreeMap<String, Row>) {
        let handled: Vec<String> = rows
            .keys()
            .filter_map(|key| key.strip_prefix("h:").map(raised_key))
            .collect();
        for key in handled {
            if let Some(row) = rows.get_mut(&key) {
                *row = open_row(key, row.value.take(), false);
            }
        }
        // A start given back on one side is not open on the other.
        let given: BTreeSet<String> = rows
            .iter()
            .filter(|(key, _)| key.starts_with("g:"))
            .filter_map(|(_, row)| row.value.as_str().map(str::to_owned))
            .collect();
        rows.retain(|key, row| {
            !key.starts_with("o:") || row.value.as_str().is_none_or(|s| !given.contains(s))
        });
    }
}

struct Rule {
    ledger: LedgerId,
    name: &'static str,
    apply: fn(&mut dyn Rows, &Envelope) -> Result<(), Error>,
}

impl FoldRule for Rule {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }
    fn name(&self) -> &str {
        self.name
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        (self.apply)(rows, event)
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}

/// The rules the program that opens the store hands it.
pub fn rules() -> Result<Vec<Box<dyn FoldRule>>, Error> {
    let folds: [(&str, &'static str, Apply); 6] = [
        (SHARED, QUEUE_FOLD, queue),
        (LEDGER, QUEUE_FOLD, queue),
        (SHARED, KEEPER_FOLD, keeper),
        (LEDGER, KEEPER_FOLD, keeper),
        (SHARED, CHECKS_FOLD, checks),
        (CHECKS_LEDGER, CHECKS_FOLD, checks),
    ];
    let mut rules = folds
        .into_iter()
        .map(|(ledger, name, apply)| {
            Ok(Box::new(Rule {
                ledger: LedgerId::parse(ledger)?,
                name,
                apply,
            }) as Box<dyn FoldRule>)
        })
        .collect::<Result<Vec<_>, Error>>()?;
    rules.push(Box::new(AllocationRule {
        ledger: LedgerId::parse(ALLOCATION_LEDGER)?,
    }));
    Ok(rules)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::{Memory, HANDLED, RAISED};
    use fgos_store_core::envelope::Scope;

    fn event(n: u64, event_type: &str, payload: Value) -> Envelope {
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
            payload,
            h: format!("h{n}"),
        }
    }

    fn keeper_event(n: u64, action: &str, reason: &str, returns: Option<&str>) -> Envelope {
        let mut payload = json!({
            "item": "i", "step": "s", "action": {"kind": action}, "reason": reason, "stepNo": n,
        });
        if let Some(start) = returns {
            payload[RETURNS] = json!(start);
        }
        event(n, &format!("supervision.keeper-{action}"), payload)
    }

    fn folded(apply: Apply, events: &[&Envelope]) -> BTreeMap<String, Row> {
        let mut rows = Memory::default();
        for event in events {
            apply(&mut rows, event).unwrap();
        }
        rows.0
    }

    /// The count of records orders only those without a step number, which are in the one ledger that is never
    /// pruned, so a merge need not add it up.
    fn read(mut rows: BTreeMap<String, Row>) -> BTreeMap<String, Row> {
        if let Some(counts) = rows.get_mut(COUNTS) {
            counts.value["records"] = Value::Null;
        }
        rows
    }

    /// The allocation ledger's rows are records, not latest values: the rule the store is handed for it keeps the
    /// other clone's rows, and drops what one side forgot.
    #[test]
    fn merged_allocation_rows_keep_what_only_one_clone_saw_and_drop_what_one_forgot() {
        let rule = rules()
            .unwrap()
            .into_iter()
            .find(|rule| rule.ledger().as_str() == ALLOCATION_LEDGER)
            .unwrap();
        let ledger_event = |line: &str, n: u64, event_type: &str, mut payload: Value| {
            payload["line"] = json!(line);
            payload["n"] = json!(n);
            payload["step"] = json!(n);
            event(n, event_type, payload)
        };
        let hold = |line: &str, id: &str| {
            let payload =
                json!({"hold": id, "scope": {"kind": "all"}, "level": "no-new", "reason": "r"});
            ledger_event(line, 1, "supervision.ledger-hold", payload)
        };
        let forgotten = ledger_event(
            "a",
            2,
            "supervision.ledger-forgotten",
            json!({"records": [{"line": "a", "n": 1}]}),
        );
        let folded = |events: &[&Envelope]| {
            let mut rows = BTreeMap::new();
            for event in events {
                rule.apply(&mut rows, event).unwrap();
            }
            rows
        };
        let (gone, seen) = (hold("a", "gone"), hold("b", "seen"));
        let mut ours = folded(&[&gone, &forgotten]);
        let merge = rule.mergeable().unwrap();
        for (key, row) in folded(&[&gone, &seen]) {
            match ours.get_mut(&key) {
                Some(held) => merge.merge(held, row),
                None => {
                    ours.insert(key, row);
                }
            }
        }
        merge.finish(&mut ours);
        assert_eq!(ours, folded(&[&gone, &seen, &forgotten]));
        assert!(ours.contains_key("record/b/1") && !ours.contains_key("record/a/1"));
    }

    /// Two clones that pruned apart hold, merged, what one clone that saw everything holds.
    #[test]
    fn rows_merged_from_any_split_of_the_events_equal_the_rows_of_all_of_them() {
        let rule = Rule {
            ledger: LedgerId::parse(LEDGER).unwrap(),
            name: KEEPER_FOLD,
            apply: keeper,
        };
        // A start, its give-back, a second start, a raise and its handling: every kind of row.
        let keeper_events = [
            keeper_event(1, "start", "go", None),
            keeper_event(2, "hold", POOL_FULL, Some("h1")),
            keeper_event(3, "start", "again", None),
        ];
        let raised = json!({
            "id": "0123456789abcdef", "kind": "k", "ref": "s", "ts": "2027-01-01T00:00:00.000Z",
            "reason": "r", "nextCommand": "c",
        });
        let queue_events = [
            event(1, RAISED, raised.clone()),
            event(2, HANDLED, json!({"id": "0123456789abcdef"})),
            event(3, RAISED, raised),
        ];
        for (apply, events) in [
            (keeper as Apply, keeper_events),
            (queue as Apply, queue_events),
        ] {
            let all = folded(apply, &events.iter().collect::<Vec<_>>());
            for split in 0..1 << events.len() {
                let side = |mine: bool| {
                    events
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| (split >> i & 1 == 1) == mine)
                        .map(|(_, e)| e)
                        .collect::<Vec<_>>()
                };
                let mut ours = folded(apply, &side(true));
                for (key, row) in folded(apply, &side(false)) {
                    match ours.get_mut(&key) {
                        Some(held) => rule.merge(held, row),
                        None => {
                            ours.insert(key, row);
                        }
                    }
                }
                rule.finish(&mut ours);
                assert_eq!(read(ours), read(all.clone()), "split {split:b}");
            }
        }
    }
}

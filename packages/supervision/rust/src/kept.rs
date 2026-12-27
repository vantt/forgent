//! Supervision's kept state: the fold rules it hands the store, and the rows they keep.
//!
//! The queue and the keeper's history are read from two ledgers as one: `project`, where releases from before the
//! move write, and `project:supervision`. Release checks are read from `project` and `project:release-check`. Every
//! rule keeps sets that only grow, so two clones hold the same rows whatever order the events arrived in. The
//! allocation ledger (`project:allocation`) is read alone; its fold is a join of the same kind ([`crate::ledger`]).

use crate::keeper::{base_reason, Action, Decision, Key, POOL_FULL};
use crate::ledger::STREAM as ALLOCATION_LEDGER;
use crate::ledger_rule::{allocation, FOLD as ALLOCATION_FOLD};
pub use crate::queue::QUEUE_FOLD;
use crate::queue::{queue, row, Apply};
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    state::{FoldRule, Rows},
};
use serde_json::{json, Value};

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
}

/// The rules the program that opens the store hands it.
pub fn rules() -> Result<Vec<Box<dyn FoldRule>>, Error> {
    let folds: [(&str, &'static str, Apply); 7] = [
        (SHARED, QUEUE_FOLD, queue),
        (LEDGER, QUEUE_FOLD, queue),
        (SHARED, KEEPER_FOLD, keeper),
        (LEDGER, KEEPER_FOLD, keeper),
        (SHARED, CHECKS_FOLD, checks),
        (CHECKS_LEDGER, CHECKS_FOLD, checks),
        (ALLOCATION_LEDGER, ALLOCATION_FOLD, allocation),
    ];
    folds
        .into_iter()
        .map(|(ledger, name, apply)| {
            Ok(Box::new(Rule {
                ledger: LedgerId::parse(ledger)?,
                name,
                apply,
            }) as Box<dyn FoldRule>)
        })
        .collect()
}

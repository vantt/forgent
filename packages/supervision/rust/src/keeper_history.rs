//! The keeper's history over the ledger the host hands it, read from the kept rows.

use crate::keeper::{base_reason, Action, Decision, History, Key, POOL_FULL};
use crate::kept::{keeper, KEEPER_FOLD, RETURNS, SHARED, STEP};
use crate::queue::find;
use fgos_store_core::{
    ports::ledger::{EventInput, Ledger},
    state::Query,
};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// What one read of the history gives.
pub struct Snapshot {
    /// The latest decision of every step, after as many starts as its rounds count: what [`History::read`] gives.
    pub decisions: Vec<Decision>,
    /// The latest decision on each item and step, with the instant its event was recorded.
    pub latest: BTreeMap<Key, (Decision, String)>,
    /// The second of the last start of each step.
    pub starts: BTreeMap<Key, u64>,
    /// The time of the newest event of the ledgers, of whatever type.
    pub latest_event: Option<String>,
    pub incomplete: bool,
}

#[derive(Default)]
struct Step {
    starts: BTreeMap<String, u64>,
    given: BTreeSet<String>,
    latest: Option<(String, Decision, String)>,
}

/// What the rows of both ledgers say, per item and step.
struct Read {
    steps: BTreeMap<Key, Step>,
    latest_event: Option<(u64, String)>,
    highest_step: u64,
    incomplete: bool,
}

fn read(ledger: &mut dyn Ledger) -> Result<Read, String> {
    let found = find(ledger, KEEPER_FOLD, keeper, &Query::default()).map_err(|e| e.to_string())?;
    let mut out = Read {
        steps: BTreeMap::new(),
        latest_event: None,
        highest_step: 0,
        incomplete: found.incomplete,
    };
    for row in found.rows {
        let value = &row.value;
        let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
        let key_of = |rest: &str| {
            let mut parts = rest.split('\u{1}');
            (
                parts.next().unwrap_or_default().to_owned(),
                parts.next().unwrap_or_default().to_owned(),
            )
        };
        if let Some(rest) = row.key.strip_prefix("s:") {
            let at = fgos_identity::text::iso_utc_secs(&text("ts"))
                .ok_or("keeper-start-time-invalid")?;
            let step = out.steps.entry(key_of(rest)).or_default();
            step.starts.insert(text("start"), at);
        } else if let Some(rest) = row.key.strip_prefix("g:") {
            let step = out.steps.entry(key_of(rest)).or_default();
            step.given
                .insert(value.as_str().unwrap_or_default().to_owned());
        } else if let Some(rest) = row.key.strip_prefix("l:") {
            let decision: Decision =
                serde_json::from_value(value["decision"].clone()).map_err(|e| e.to_string())?;
            let step = out.steps.entry(key_of(rest)).or_default();
            let order = text("order");
            if step.latest.as_ref().is_none_or(|held| held.0 < order) {
                step.latest = Some((order, decision, text("ts")));
            }
        } else if row.key == "n" {
            out.highest_step = out.highest_step.max(value["step"].as_u64().unwrap_or(0));
            let ts = text("ts");
            let at = fgos_identity::text::iso_utc_secs(&ts);
            if let Some(at) = at {
                if out.latest_event.as_ref().is_none_or(|held| held.0 < at) {
                    out.latest_event = Some((at, ts));
                }
            }
        }
    }
    Ok(out)
}

pub fn snapshot(ledger: &mut dyn Ledger) -> Result<Snapshot, String> {
    let read = read(ledger)?;
    let mut ordered: Vec<(Key, Step)> = read.steps.into_iter().collect();
    ordered.sort_by(|a, b| {
        a.1.latest
            .as_ref()
            .map(|l| &l.0)
            .cmp(&b.1.latest.as_ref().map(|l| &l.0))
    });
    let mut out = Snapshot {
        decisions: Vec::new(),
        latest: BTreeMap::new(),
        starts: BTreeMap::new(),
        latest_event: read.latest_event.map(|(_, ts)| ts),
        incomplete: read.incomplete,
    };
    for (key, step) in ordered {
        if let Some(last) = step.starts.values().max() {
            out.starts.insert(key.clone(), *last);
        }
        let Some((_, latest, ts)) = step.latest else {
            continue;
        };
        let latest = Decision {
            reason: base_reason(&latest.reason).to_owned(),
            ..latest
        };
        let rounds = step
            .starts
            .keys()
            .filter(|start| !step.given.contains(*start))
            .count();
        // `keeper::rounds` counts the starts of this list and takes one back at a `lane-pool-full` hold.
        let before = match latest.action {
            Action::Start => rounds.saturating_sub(1),
            Action::Hold if latest.reason == POOL_FULL => rounds + 1,
            _ => rounds,
        };
        out.decisions.extend((0..before).map(|_| Decision {
            item: key.0.clone(),
            step: key.1.clone(),
            action: Action::Start,
            reason: String::new(),
        }));
        out.decisions.push(latest.clone());
        out.latest.insert(key, (latest, ts));
    }
    Ok(out)
}

/// Appends the record of `decision`, made at `ts`.
pub fn record(ledger: &mut dyn Ledger, decision: &Decision, ts: &str) -> Result<(), String> {
    let mut payload = serde_json::to_value(decision).map_err(|e| e.to_string())?;
    if ledger.id().as_str() != SHARED {
        let read = read(ledger)?;
        // Above everything seen, so a clock that runs ahead does not stay the latest for good.
        let clock = fgos_identity::text::iso_utc_secs(ts).unwrap_or(0) * 1000;
        payload[STEP] = json!(clock.max(read.highest_step + 1));
        if decision.action == Action::Hold && base_reason(&decision.reason) == POOL_FULL {
            let key = (decision.item.clone(), decision.step.clone());
            let open = read.steps.get(&key).and_then(|step| {
                step.starts
                    .iter()
                    .filter(|(start, _)| !step.given.contains(*start))
                    .max_by_key(|(start, at)| (**at, (*start).clone()))
            });
            if let Some((start, _)) = open {
                payload[RETURNS] = Value::String(start.clone());
            }
        }
    }
    ledger
        .append(&[EventInput {
            event_type: decision.event_type().into(),
            schema_version: 1,
            payload,
            ts: ts.to_owned(),
        }])
        .map(drop)
        .map_err(|e| e.to_string())
}

/// The history over one ledger.
pub struct LedgerHistory<'a>(pub RefCell<&'a mut dyn Ledger>);

impl History for LedgerHistory<'_> {
    fn read(&self) -> Result<Vec<Decision>, String> {
        let snapshot = snapshot(&mut **self.0.borrow_mut())?;
        if snapshot.incomplete {
            return Err("keeper-history-incomplete".into());
        }
        Ok(snapshot.decisions)
    }
    fn record(&self, decision: &Decision) -> Result<(), String> {
        let ts = fgos_identity::text::iso_utc_now();
        record(&mut **self.0.borrow_mut(), decision, &ts)
    }
}

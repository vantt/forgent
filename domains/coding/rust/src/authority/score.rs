//! `fgos coding authority check --all --record`: the score of a whole-tree run appended to the project's store
//! (ledger `project:authority`, read as one with `project`; type `authority.score-measured`), compared with the previous score. The measure and the
//! comparison are `super::check::Measure`; this module is the store side.
//!
//! Recording never fails on counts: it fails only when the event cannot be read or written.

use super::check::{Measure, Report};
use super::model::Model;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, Written},
    state::{FoldRule, Query, Row, Rows},
};
use serde_json::json;

/// The event type of one recorded score.
pub const SCORE_EVENT: &str = "authority.score-measured";
const TOP_COMPONENTS: usize = 5;
/// The kept state: the last recorded score of a ledger.
pub const FOLD: &str = "score";
/// The ledgers the fold is kept on.
pub const LEDGERS: [&str; 2] = ["project", "project:authority"];
const LATEST: &str = "latest";

struct Latest(LedgerId);

impl FoldRule for Latest {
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
        if event.event_type == SCORE_EVENT {
            rows.put(Row {
                key: LATEST.into(),
                value: json!({"ts": event.ts, "measure": event.payload}),
                fields: Default::default(),
            });
        }
        Ok(())
    }
}

/// The rules the program that opens the store hands it.
pub fn rules() -> Result<Vec<Box<dyn FoldRule>>, Error> {
    LEDGERS
        .iter()
        .map(|name| Ok(Box::new(Latest(LedgerId::parse(name)?)) as Box<dyn FoldRule>))
        .collect()
}

/// What recording answered: the lines a gate log shows and the same facts as data.
pub struct Recorded {
    pub text: String,
    pub data: serde_json::Value,
}

/// Appends the measure of `report` to `ledger` and describes it against the previous one.
pub fn record(ledger: &mut dyn Ledger, model: &Model, report: &Report) -> Result<Recorded, String> {
    let measure = Measure::of(model, report);
    let payload = serde_json::to_value(&measure).map_err(|e| e.to_string())?;
    let (mut latest, read_to) = previous_measure(ledger)?;
    let event = EventInput {
        event_type: SCORE_EVENT.into(),
        schema_version: 1,
        payload,
        ts: fgos_identity::text::iso_utc_now(),
    };
    // Conditional write: a score appended meanwhile becomes the previous one, and nothing is tried again.
    let written = ledger
        .append_after(&read_to, &mut |newer| {
            match latest_measure(newer) {
                Ok(Some(measure)) => latest = Some(measure),
                Ok(None) => {}
                Err(why) => return Ok(Decision::Changed(why)),
            }
            Ok::<_, Error>(Decision::Write(vec![event.clone()]))
        })
        .map_err(|e| format!("the score could not be written: {e}"))?;
    if let Written::Changed(why) = written {
        return Err(format!("the score could not be written: {why}"));
    }
    let previous = latest;
    let rises = previous
        .as_ref()
        .map(|before| measure.rises_over(before))
        .unwrap_or_default();
    let mut lines = Vec::new();
    match &previous {
        None => lines.push("authority score: first measure".to_owned()),
        Some(_) if rises.is_empty() => lines.push("authority score: no count rose".to_owned()),
        Some(_) => {
            lines.push("authority score: counts that rose".to_owned());
            lines.extend(rises.iter().map(|rise| format!("  {rise}")));
        }
    }
    lines.push(format!(
        "authority score: top {TOP_COMPONENTS} components by violations"
    ));
    let mut top = Vec::new();
    for (component, violations) in measure.top_components(TOP_COMPONENTS) {
        lines.push(format!("  {component}: {violations} violation(s)"));
        top.push(json!({ "component": component, "violations": violations }));
    }
    if top.is_empty() {
        lines.push("  none".to_owned());
    }
    Ok(Recorded {
        text: format!("{}\n", lines.join("\n")),
        data: json!({
            "recorded": SCORE_EVENT,
            "firstMeasure": previous.is_none(),
            "rises": rises,
            "top": top,
        }),
    })
}

/// The last recorded score and how far the read went, from the kept rows; the events are read only when there are
/// none.
fn previous_measure(ledger: &mut dyn Ledger) -> Result<(Option<Measure>, Positions), String> {
    let unread = |e: Error| format!("the previous score could not be read: {e}");
    let kept = ledger.select(FOLD, &Query::default()).map_err(unread)?;
    if kept.behind {
        let reading = ledger.read(&Positions::new()).map_err(unread)?;
        return Ok((latest_measure(&reading.events)?, reading.positions));
    }
    let latest = kept
        .rows
        .iter()
        .max_by_key(|row| row.value["ts"].as_str().unwrap_or_default().to_owned())
        .map(|row| serde_json::from_value::<Measure>(row.value["measure"].clone()))
        .transpose()
        .map_err(|e| format!("the previous score is not a measure: {e}"))?;
    Ok((latest, kept.covers))
}

/// The newest recorded measure among `events`.
fn latest_measure(events: &[Envelope]) -> Result<Option<Measure>, String> {
    events
        .iter()
        .rev()
        .find(|event| event.event_type == SCORE_EVENT)
        .map(|event| serde_json::from_value::<Measure>(event.payload.clone()))
        .transpose()
        .map_err(|e| format!("the previous score is not a measure: {e}"))
}

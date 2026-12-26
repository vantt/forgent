//! `fgos coding authority check --all --record`: the score of a whole-tree run appended to the project's store
//! (stream `project`, type `authority.score-measured`), compared with the previous score. The measure and the
//! comparison are `super::check::Measure`; this module is the store side.
//!
//! Recording never fails on counts: it fails only when the event cannot be read or written.

use super::check::{Measure, Report};
use super::model::Model;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    order::Positions,
    ports::ledger::{Decision, EventInput, Ledger, Written},
};
use serde_json::json;

/// The event type of one recorded score.
pub const SCORE_EVENT: &str = "authority.score-measured";
const TOP_COMPONENTS: usize = 5;

/// What recording answered: the lines a gate log shows and the same facts as data.
pub struct Recorded {
    pub text: String,
    pub data: serde_json::Value,
}

/// Appends the measure of `report` to `ledger` (the `project` ledger) and describes it against the previous one.
pub fn record(ledger: &mut dyn Ledger, model: &Model, report: &Report) -> Result<Recorded, String> {
    let measure = Measure::of(model, report);
    let payload = serde_json::to_value(&measure).map_err(|e| e.to_string())?;
    let reading = ledger
        .read(&Positions::new())
        .map_err(|e| format!("the previous score could not be read: {e}"))?;
    let mut latest = latest_measure(&reading.events)?;
    let event = EventInput {
        event_type: SCORE_EVENT.into(),
        schema_version: 1,
        payload,
        ts: fgos_identity::text::iso_utc_now(),
    };
    // Conditional write: a score appended meanwhile becomes the previous one, and nothing is tried again.
    let written = ledger
        .append_after(&reading.positions, &mut |newer| {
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

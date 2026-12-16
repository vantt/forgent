//! `fgos authority check --all --record`: the score of a whole-tree run appended to the project's event store
//! (stream `project`, type `authority.score-measured`), compared with the previous score. The measure and the
//! comparison are `fgos_component_authority::check::Measure`; this module is the event-store and backlog side.
//!
//! Recording never fails on counts: it fails only when the event cannot be read or written.

use fgos_component_authority::check::{Measure, Report};
use fgos_component_authority::Model;
use fgos_event_store::clone::{self as event_store_clone, AppendFault};
use fgos_event_store::{append::EventInput, layout::StreamId};
use serde_json::json;
use std::path::Path;

/// The event type of one recorded score.
pub const SCORE_EVENT: &str = "authority.score-measured";
const STREAM: &str = "project";
const TOP_COMPONENTS: usize = 5;
const APPEND_ATTEMPTS: usize = 8;

/// What recording answered: the lines a gate log shows and the same facts as data.
pub struct Recorded {
    pub text: String,
    pub data: serde_json::Value,
}

/// Appends the measure of `report` and describes it against the previous one.
pub fn record(
    root: &Path,
    model: &Model,
    report: &Report,
    writer: &str,
) -> Result<Recorded, String> {
    let measure = Measure::of(model, report);
    let clone = event_store_clone::open(root)
        .map_err(|fault| fault.detail)?
        .ok_or_else(|| format!("{} is not in a repository: no event store", root.display()))?;
    let stream = StreamId::parse(STREAM).map_err(|e| e.to_string())?;
    let payload = serde_json::to_value(&measure).map_err(|e| e.to_string())?;
    let previous = clone
        .append_after_read(&stream, writer, APPEND_ATTEMPTS, || {
            let (before, cover) = latest_measure(&clone, &stream)?;
            let event = EventInput {
                event_type: SCORE_EVENT.into(),
                schema_version: 1,
                payload: payload.clone(),
                ts: fgos_identity::text::iso_utc_now(),
            };
            Ok((cover, event, before))
        })
        .map_err(|fault| match fault {
            AppendFault::Stale => {
                "the score could not be written: the event store kept moving".to_owned()
            }
            AppendFault::Refused(why) => format!("the score could not be written: {why}"),
        })?;
    let rises = previous
        .as_ref()
        .map(|before| measure.rises_over(before))
        .unwrap_or_default();
    let rows = open_rows_by_component(root, model, &measure);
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
        let open = rows.get(component).cloned().unwrap_or_default();
        let shown = if open.is_empty() {
            "no open backlog row".to_owned()
        } else {
            format!("open rows: {}", open.join(", "))
        };
        lines.push(format!("  {component}: {violations} violation(s); {shown}"));
        top.push(json!({ "component": component, "violations": violations, "openRows": open }));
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

/// The newest recorded measure and the cursor to append after.
fn latest_measure(
    clone: &event_store_clone::EventStoreClone,
    stream: &StreamId,
) -> Result<(Option<Measure>, std::collections::BTreeMap<String, u64>), String> {
    let result = clone
        .read_stream(stream)
        .map_err(|e| format!("the previous score could not be read: {e}"))?;
    let latest = result
        .sequence
        .iter()
        .rev()
        .find(|event| event.event_type == SCORE_EVENT)
        .map(|event| serde_json::from_value::<Measure>(event.payload.clone()))
        .transpose()
        .map_err(|e| format!("the previous score is not a measure: {e}"))?;
    Ok((latest, result.cursor.cover.into_iter().collect()))
}

/// The open backlog rows whose `area` names each component the top list shows (id, canonical name or alias).
fn open_rows_by_component(
    root: &Path,
    model: &Model,
    measure: &Measure,
) -> std::collections::BTreeMap<String, Vec<String>> {
    let Ok(rows) = super::portfolio::open_row_areas(root) else {
        return Default::default();
    };
    measure
        .top_components(TOP_COMPONENTS)
        .into_iter()
        .filter_map(|(id, _)| {
            let component = model.components.iter().find(|c| c.id == id)?;
            let ids = rows
                .iter()
                .filter(|(_, area)| {
                    *area == component.id
                        || *area == component.canonical
                        || component.aliases.contains(area)
                })
                .map(|(row, _)| row.clone())
                .collect();
            Some((id.to_owned(), ids))
        })
        .collect()
}

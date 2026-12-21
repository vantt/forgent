//! The classification pass (VO-D9, VO-D12): for each open row that lacks a value fact, ask the decide component
//! (`fgos-choice`, kinds `row-mission`, `row-tier`, `row-effort`, `row-risk`) and hand each sure answer to a fact sink with
//! its evidence and `source: decide`. The sink is the phase 01 `backlog set` path; this file only judges. An answer
//! the component marks unsure or no-decision writes nothing, so that fact stays absent and the order treats it as
//! unknown. The row's title and text travel as `state` data to the model, never into a command.
//!
//! No executor is pinned here: the caller passes the model the bind door selected for capability `choice-model`.
use fgos_choice::kinds::Kinds;
use fgos_choice::{ChoiceModel, ChooseRequest, DecisionLog, Outcome};
use fgos_work_item::model::item::Item;
use fgos_work_item::model::value::{Fact, ValueFacts, EFFORTS, MISSIONS, RISKS, TIERS};
use serde_json::json;
use std::collections::BTreeMap;

pub const JOB: &str = "value-classify";
pub const KIND_MISSION: &str = "row-mission";
pub const KIND_TIER: &str = "row-tier";
pub const KIND_EFFORT: &str = "row-effort";
pub const KIND_RISK: &str = "row-risk";
/// The source stamped on every fact this pass writes (`SOURCES` of `model/value.rs`).
pub const SOURCE: &str = "decide";

/// One row as the model sees it: the id for the sink, the title and text as data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// Where a judged fact goes: the `backlog set` door in the host; a collector in a test.
pub trait FactSink {
    fn set(&self, id: &str, facts: ValueFacts) -> Result<(), String>;
}

/// What one pass did, per fact: written, left absent (unsure or failed), and the rows whose write was refused.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub rows: usize,
    pub written: BTreeMap<&'static str, usize>,
    pub unsure: BTreeMap<&'static str, usize>,
    pub refused: Vec<(String, String)>,
}

fn meanings(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn mission_options() -> BTreeMap<String, String> {
    debug_assert_eq!(MISSIONS, ["project", "workflow", "self"]);
    meanings(&[
        (
            "project",
            "Builds a capability that another project uses through fgOS (mission 1).",
        ),
        (
            "workflow",
            "Serves a business workflow that fgOS runs for someone (mission 2).",
        ),
        (
            "self",
            "Only helps the fgOS team develop fgOS itself (mission 3).",
        ),
    ])
}

fn tier_options() -> BTreeMap<String, String> {
    debug_assert_eq!(TIERS, ["ship-faster", "release-humans", "dod", "polish"]);
    meanings(&[
        (
            "ship-faster",
            "Lets a project that uses fgOS ship faster: less guessing, friction or waiting.",
        ),
        (
            "release-humans",
            "Frees a person from watching or answering: the system judges and runs itself.",
        ),
        (
            "dod",
            "Makes a result reproducibly verifiable or documents it with evidence.",
        ),
        (
            "polish",
            "Improves something already past its bar without opening new scope.",
        ),
    ])
}

fn size(effort: &str) -> &'static str {
    match effort {
        "S" => "small, hours",
        "M" => "medium, a day or two",
        _ => "large, several days",
    }
}

fn danger(risk: &str) -> &'static str {
    match risk {
        "low" => "low risk, easy to reverse",
        "medium" => "medium risk, touches shared code",
        _ => "high risk, touches a locked law, state or many readers",
    }
}

/// One option per effort size, id the fact value (`S`, `M`, `L`): three options keep the model's probability
/// concentrated; the nine-option pair of the first version never reached the threshold (p-zsfhrpi7y4).
fn effort_options() -> BTreeMap<String, String> {
    EFFORTS
        .iter()
        .map(|e| ((*e).to_owned(), format!("{}.", size(e))))
        .collect()
}

/// One option per risk level, id the fact value (`low`, `medium`, `high`).
fn risk_options() -> BTreeMap<String, String> {
    RISKS
        .iter()
        .map(|r| ((*r).to_owned(), format!("{}.", danger(r))))
        .collect()
}

fn name_of(kind: &str) -> &'static str {
    match kind {
        KIND_MISSION => "mission",
        KIND_TIER => "tier",
        KIND_EFFORT => "effort",
        _ => "risk",
    }
}

fn question(kind: &str, options: BTreeMap<String, String>) -> serde_json::Value {
    json!({"kind": kind, "options": options})
}

/// The rows a pass judges: open, not a goal, and (unless `backfill`) lacking at least one fact.
pub fn pending<'a>(items: impl Iterator<Item = &'a Item>, backfill: bool) -> Vec<&'a Item> {
    items
        .filter(|i| {
            i.work_type != "goal" && !matches!(i.status.as_str(), "done" | "delivered" | "wontfix")
        })
        .filter(|i| {
            let v = &i.value;
            backfill
                || v.mission.is_none()
                || v.tier.is_none()
                || v.effort.is_none()
                || v.risk.is_none()
        })
        .collect()
}

/// The share of `items` carrying each fact, for the 80% threshold of criteria 2, 3, 6.
pub fn coverage<'a>(
    items: impl Iterator<Item = &'a Item>,
) -> BTreeMap<&'static str, (usize, usize)> {
    let mut out: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    for item in items.filter(|i| i.work_type != "goal") {
        let v = &item.value;
        for (name, held) in [
            ("mission", v.mission.is_some()),
            ("tier", v.tier.is_some()),
            ("effort", v.effort.is_some()),
            ("risk", v.risk.is_some()),
        ] {
            let slot = out.entry(name).or_default();
            slot.1 += 1;
            slot.0 += usize::from(held);
        }
    }
    out
}

/// The rows a pass asks about, read from the view: `pending` rows (at most `limit`), each with the title and the
/// text (the row file's body) as plain data, and the facts it already holds. Nothing here reaches a command.
pub fn rows<'a>(
    items: impl Iterator<Item = &'a Item>,
    texts: &BTreeMap<String, String>,
    backfill: bool,
    limit: Option<usize>,
) -> Vec<(Row, ValueFacts)> {
    pending(items, backfill)
        .into_iter()
        .take(limit.unwrap_or(usize::MAX))
        .map(|item| {
            let v = &item.value;
            let row = Row {
                id: item.id.clone(),
                title: item.title.clone(),
                text: texts.get(&item.id).cloned().unwrap_or_default(),
            };
            let have = ValueFacts {
                mission: v.mission.clone(),
                tier: v.tier.clone(),
                effort: v.effort.clone(),
                risk: v.risk.clone(),
                done_when_facet: None,
            };
            (row, have)
        })
        .collect()
}

fn evidence(
    kind: &str,
    choice: &str,
    p_top: f64,
    margin: f64,
    source: &str,
    decision: &str,
) -> String {
    format!(
        "decide {kind}={choice} (p {p_top:.2}, margin {margin:.2}, via {source}, decision {decision})"
    )
}

/// Judges every row in `rows` with one `choose` call each and writes each sure fact through `sink`. A fact `have`
/// already holds is not asked unless `backfill`. A failed log write stops the pass (no answer without its record).
pub fn classify(
    rows: &[(Row, ValueFacts)],
    backfill: bool,
    model: Option<&dyn ChoiceModel>,
    kinds: &Kinds,
    log: &dyn DecisionLog,
    sink: &dyn FactSink,
) -> Result<Report, String> {
    let mut report = Report::default();
    for (row, have) in rows {
        let want = |held: &Option<Fact>| backfill || held.is_none();
        let mut questions = BTreeMap::new();
        if want(&have.mission) {
            questions.insert(
                KIND_MISSION.to_owned(),
                question(KIND_MISSION, mission_options()),
            );
        }
        if want(&have.tier) {
            questions.insert(KIND_TIER.to_owned(), question(KIND_TIER, tier_options()));
        }
        if want(&have.effort) {
            questions.insert(
                KIND_EFFORT.to_owned(),
                question(KIND_EFFORT, effort_options()),
            );
        }
        if want(&have.risk) {
            questions.insert(KIND_RISK.to_owned(), question(KIND_RISK, risk_options()));
        }
        if questions.is_empty() {
            continue;
        }
        report.rows += 1;
        let request: ChooseRequest = serde_json::from_value(json!({
            "job": JOB,
            "state": {"title": row.title, "text": row.text},
            "questions": questions,
        }))
        .map_err(|e| e.to_string())?;
        let answered =
            fgos_choice::choose(&request, kinds, model, log).map_err(|e| e.to_string())?;
        let mut facts = ValueFacts::default();
        for (kind, outcome) in &answered.answers {
            let Outcome::Chose {
                choice,
                p_top,
                margin,
                source,
                ..
            } = outcome
            else {
                *report.unsure.entry(name_of(kind)).or_default() += 1;
                continue;
            };
            let why = evidence(kind, choice, *p_top, *margin, source, &answered.decision_id);
            let fact = |value: &str| Fact {
                value: value.to_owned(),
                evidence: why.clone(),
                source: SOURCE.to_owned(),
            };
            let mut wrote = |slot: &mut Option<Fact>, field: &'static str, value: &str| {
                *slot = Some(fact(value));
                *report.written.entry(field).or_default() += 1;
            };
            match kind.as_str() {
                KIND_MISSION => wrote(&mut facts.mission, "mission", choice),
                KIND_TIER => wrote(&mut facts.tier, "tier", choice),
                KIND_EFFORT => wrote(&mut facts.effort, "effort", choice),
                _ => wrote(&mut facts.risk, "risk", choice),
            }
        }
        if !facts.is_empty() {
            if let Err(why) = sink.set(&row.id, facts) {
                report.refused.push((row.id.clone(), why));
            }
        }
    }
    Ok(report)
}

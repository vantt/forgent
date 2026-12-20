//! The waiting signals of the value order (ds-sknrxghtdg VO-D14, VO-D15): the open owner questions and the
//! unsettled friction, each resolved to the rows it touches. `fgos_work_item` knows neither Questions nor Observe,
//! so this adapter reads both and hands the order plain [`Signal`]s. Both readers are fail-open: a store that cannot
//! be read waits on nothing, since a signal only moves a row up.

use std::collections::BTreeSet;
use std::path::Path;

use fgos_observe::friction::UnsettledSource;
use fgos_observe::{RecordSource, Window};
use fgos_work_item::model::view::View;
use fgos_work_item::query::{Signal, SignalKind};
use fgos_work_item::render::{CitingDiscussion, CitingPlan};

/// The rows of `view` a ref names. `work:<id>` and a bare id name that row; `plan:<dir>` names the rows the plan's
/// `source` cites (a row id, or the rows of a discussion it cites) and the rows whose own `source` cites the plan;
/// `discussion:<topic>` names the rows the discussion cites and the rows whose own `source` cites it. A fragment
/// (`#phase-3`, `#Q1`, a gate) is dropped first.
pub fn resolve(
    view: &View,
    plans: &[CitingPlan],
    discussions: &[CitingDiscussion],
    reference: &str,
) -> Vec<String> {
    let reference = reference.split('#').next().unwrap_or_default();
    let mut found: BTreeSet<String> = BTreeSet::new();
    let mut take = |id: &str| {
        if view.items.contains_key(id) {
            found.insert(id.to_owned());
        }
    };
    let by_discussion = |found: &mut BTreeSet<String>, d: &CitingDiscussion| {
        let names = [
            format!("discussion:{}", d.id),
            format!("plans/discussions/{}", d.dir),
            format!("plans/discussions/{}/DISCUSSION.md", d.dir),
        ];
        found.extend(
            d.source
                .iter()
                .filter(|s| view.items.contains_key(*s))
                .cloned(),
        );
        found.extend(
            view.items
                .values()
                .filter(|i| i.links.source.iter().any(|s| names.contains(s)))
                .map(|i| i.id.clone()),
        );
    };
    if let Some(dir) = reference.strip_prefix("plan:") {
        let names = [
            dir.to_owned(),
            format!("plan:{dir}"),
            format!("plans/{dir}"),
            format!("plans/{dir}/plan.md"),
        ];
        if let Some(plan) = plans.iter().find(|p| p.dir == dir) {
            for entry in &plan.source {
                if view.items.contains_key(entry) {
                    found.insert(entry.clone());
                } else if let Some(d) = discussions.iter().find(|d| {
                    fgos_supervision::discussion_source::discussion_dir(entry)
                        == Some(d.dir.as_str())
                }) {
                    by_discussion(&mut found, d);
                }
            }
        }
        found.extend(
            view.items
                .values()
                .filter(|i| i.links.source.iter().any(|s| names.contains(s)))
                .map(|i| i.id.clone()),
        );
    } else if let Some(topic) = reference.strip_prefix("discussion:") {
        for d in discussions
            .iter()
            .filter(|d| d.dir == topic || d.id == topic)
        {
            by_discussion(&mut found, d);
        }
    } else {
        take(reference.strip_prefix("work:").unwrap_or(reference));
    }
    found.into_iter().collect()
}

/// The open questions and unsettled friction of the project at `root`, as signals over the rows of `view`.
pub fn read(
    root: &Path,
    view: &View,
    plans: &[CitingPlan],
    discussions: &[CitingDiscussion],
) -> Vec<Signal> {
    let mut signals = Vec::new();
    for (id, reference) in open_questions(root) {
        signals.push(Signal {
            id: format!("question:{id}"),
            kind: SignalKind::Question,
            open: true,
            items: resolve(view, plans, discussions, &reference),
        });
    }
    let friction = UnsettledSource::new()
        .records(root, &Window::default())
        .unwrap_or_default();
    for record in friction {
        let items: BTreeSet<String> = record
            .refs
            .iter()
            .flat_map(|r| resolve(view, plans, discussions, &format!("{}:{}", r.kind, r.id)))
            .collect();
        signals.push(Signal {
            id: format!("friction:{}", record.id),
            kind: SignalKind::Friction,
            open: true,
            items: items.into_iter().collect(),
        });
    }
    signals.retain(|s| !s.items.is_empty());
    signals
}

/// `(id, ref)` of each question still open, folded from the questions stream as the receipt hook folds it.
#[cfg(unix)]
fn open_questions(root: &Path) -> Vec<(String, String)> {
    use fgos_questions::record::STREAM;
    use fgos_questions::store::{fold, LoggedEvent, State};
    let Ok(Some(log)) =
        super::identity_log::StoreLogDoor.open_store(root, "questions-reader", STREAM)
    else {
        return Vec::new();
    };
    let Ok((envelopes, _)) = log.envelopes() else {
        return Vec::new();
    };
    let events: Vec<LoggedEvent> = envelopes
        .into_iter()
        .map(|event| LoggedEvent {
            event_type: event.event_type,
            payload: event.payload,
        })
        .collect();
    fold(&events)
        .questions()
        .filter(|q| q.state == State::Open)
        .map(|q| (q.asked.id.clone(), q.asked.origin.value.clone()))
        .collect()
}

#[cfg(not(unix))]
fn open_questions(_: &Path) -> Vec<(String, String)> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_work_item::model::item::Item;

    fn row(id: &str, source: &[&str]) -> Item {
        let mut item: Item = serde_json::from_value(serde_json::json!({
            "id": id, "title": "t", "domain": "coding", "work_type": "feature", "priority": "",
            "area": "work", "status": "todo", "status_b": null, "status_c": null,
            "status_category": "todo", "reason": null, "stage": null, "step": null, "workflow": null,
            "workflow_digest": null, "goal": null, "goal_rank": null, "strategic_theme": null,
            "reviewed": null, "active": null, "ceiling": null, "park_reason": null, "not_before": null,
            "waiting_on": null, "links": {}, "origin": null, "created": "2026-12-01",
            "created_by": null, "imported_blob": null
        }))
        .unwrap();
        item.links.source = source.iter().map(|s| s.to_string()).collect();
        item
    }

    #[test]
    fn a_ref_names_its_rows_directly_through_a_plan_source_and_through_a_discussion() {
        let mut view = View::default();
        for item in [
            row("p-direct", &[]),
            row("p-by-plan", &[]),
            row("p-cites-plan", &["plan:261220-1000-x"]),
            row("p-by-discussion", &[]),
        ] {
            view.items.insert(item.id.clone(), item);
        }
        let plans = vec![CitingPlan {
            dir: "261220-1000-x".into(),
            status: "ready".into(),
            source: vec![
                "p-by-plan".into(),
                "plans/discussions/ds-abc-topic/DISCUSSION.md".into(),
            ],
            keep_open: vec![],
        }];
        let discussions = vec![CitingDiscussion {
            id: "ds-abc".into(),
            dir: "ds-abc-topic".into(),
            status: "settled".into(),
            source: vec!["p-by-discussion".into()],
        }];
        let of = |r: &str| resolve(&view, &plans, &discussions, r);
        assert_eq!(of("work:p-direct#gate"), vec!["p-direct"]);
        assert_eq!(of("p-direct"), vec!["p-direct"]);
        assert_eq!(
            of("plan:261220-1000-x#phase-2"),
            vec!["p-by-discussion", "p-by-plan", "p-cites-plan"]
        );
        assert_eq!(of("discussion:ds-abc-topic#Q1"), vec!["p-by-discussion"]);
        assert!(of("case:run-1#step").is_empty());
        assert!(of("work:p-gone").is_empty());
    }
}

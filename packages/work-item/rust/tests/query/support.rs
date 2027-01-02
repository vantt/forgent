//! Views built item by item for the query tests and the bench.
#![allow(dead_code)]

use fgos_work_item::model::item::Item;
use fgos_work_item::model::view::View;

pub fn item(id: &str, status: &str) -> Item {
    Item {
        id: id.into(),
        title: format!("title {id}"),
        domain: "coding".into(),
        work_type: "feature".into(),
        priority: "P2".into(),
        area: "work".into(),
        status: status.into(),
        status_b: None,
        status_c: None,
        status_category: "todo".into(),
        reason: None,
        stage: None,
        step: None,
        workflow: None,
        workflow_digest: None,
        goal: None,
        goal_rank: None,
        strategic_theme: None,
        reviewed: None,
        active: None,
        ceiling: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        links: Default::default(),
        origin: None,
        created: "2026-12-01".into(),
        created_by: None,
        imported_blob: None,
        value: Default::default(),
        host: None,
        prefer_host: None,
        intent: None,
    }
}

pub fn view(items: Vec<Item>) -> View {
    let mut v = View::default();
    for i in items {
        v.items.insert(i.id.clone(), i);
    }
    v
}

pub fn depends(mut i: Item, on: &[&str]) -> Item {
    i.links.depends_on = on.iter().map(|s| s.to_string()).collect();
    i
}

/// A projection folded from `items`: one `created` event each (with its links, goal and priority), then one facts
/// event for an item that carries value facts. The view is only ever built through `ValueProjection::fold`.
pub fn projection(items: Vec<Item>) -> fgos_work_item::query::ValueProjection {
    use fgos_work_item::model::event::{Created, Envelope, Event, FactsSet, Writer};
    use fgos_work_item::query::{ValueInput, ValueProjection};
    let envelope = |key: String| Envelope {
        writer: Writer {
            kind: None,
            session_id: None,
            handle: "t".into(),
            roles: vec![],
            persona: None,
            pane: None,
            machine: "m".into(),
            author: None,
            commit: None,
        },
        base_version: String::new(),
        idempotency_key: key,
        at: "2026-12-10T00:00:00Z".into(),
        claim_epoch: None,
    };
    let mut inputs = Vec::new();
    for item in items {
        inputs.push(Event::Created(Box::new(Created {
            id: item.id.clone(),
            title: item.title.clone(),
            domain: item.domain.clone(),
            work_type: item.work_type.clone(),
            priority: item.priority.clone(),
            area: item.area.clone(),
            status: item.status.clone(),
            status_b: None,
            status_c: None,
            status_category: item.status_category.clone(),
            stage: item.stage.clone(),
            step: None,
            workflow: None,
            workflow_digest: None,
            goal: item.goal.clone(),
            goal_rank: item.goal_rank,
            reviewed: None,
            active: item.active,
            ceiling: item.ceiling.clone(),
            park_reason: None,
            not_before: item.not_before.clone(),
            waiting_on: None,
            links: Some(item.links.clone()),
            origin: None,
            created: item.created.clone(),
            created_by: None,
            text: None,
            envelope: envelope(format!("c-{}", item.id)),
        })));
        if item.value != Default::default() {
            let v = &item.value;
            inputs.push(Event::FactsSet(FactsSet {
                host: None,
                prefer_host: None,
                intent: None,
                text: None,
                note_append: None,
                copied: false,
                id: item.id.clone(),
                title: None,
                domain: None,
                work_type: None,
                priority: None,
                area: None,
                park_reason: None,
                not_before: None,
                waiting_on: None,
                value: Some(Box::new(fgos_work_item::model::value::ValueFacts {
                    mission: v.mission.clone(),
                    tier: v.tier.clone(),
                    effort: v.effort.clone(),
                    risk: v.risk.clone(),
                    done_when_facet: v.done_when_facet.clone().map(Some),
                })),
                envelope: Envelope {
                    base_version: format!("c-{}", item.id),
                    ..envelope(format!("v-{}", item.id))
                },
            }));
        }
    }
    ValueProjection::fold(
        inputs
            .into_iter()
            .enumerate()
            .map(|(n, e)| ValueInput::Event(n as u64 + 1, Box::new(e))),
    )
}

/// A value fact as `set` writes it.
pub fn fact(value: &str) -> Option<fgos_work_item::model::value::Fact> {
    Some(fgos_work_item::model::value::Fact {
        value: value.into(),
        evidence: "test".into(),
        source: "set".into(),
    })
}

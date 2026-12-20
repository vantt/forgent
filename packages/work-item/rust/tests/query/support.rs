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

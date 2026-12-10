//! `plans/backlog.md` and the archive moves.

use std::collections::BTreeMap;

use fgos_work_item::render::{archive_moves, render_index, CitingDiscussion, CitingPlan};

use crate::support::*;

#[test]
fn the_index_keeps_todays_columns_and_orders_rows_by_priority_created_id() {
    let mut a = created("p-a", "Pipe | title", "proposed");
    a.priority = "P1".into();
    let mut b = created("p-b", "Urgent", "done");
    b.priority = "P0".into();
    let mut c = created("p-c", "Older", "proposed");
    c.priority = "P1".into();
    c.created = "2026-12-01".into();
    let view = view_of(vec![
        fgos_work_item::Event::Created(Box::new(a)),
        fgos_work_item::Event::Created(Box::new(b)),
        fgos_work_item::Event::Created(Box::new(c)),
        artifact_status("plan:alpha", "running", "k1"),
    ]);
    let mut paths = BTreeMap::new();
    paths.insert(
        "p-b".to_string(),
        "backlog-archive/p-b-urgent.md".to_string(),
    );
    let discussions = [CitingDiscussion {
        id: "ds-1".into(),
        dir: "ds-1-x".into(),
        status: "open".into(),
        source: vec!["p-a".into()],
    }];
    let plans = [CitingPlan {
        dir: "alpha".into(),
        status: "ready".into(),
        source: vec!["p-a".into()],
    }];
    let text = render_index(&view, &paths, &discussions, &plans);
    assert_eq!(
        text,
        "# Product Backlog\n\n\
| ID | Title | Status | Priority | Area | Citing |\n\
|---|---|---|---|---|---|\n\
| [p-b](backlog-archive/p-b-urgent.md) | Urgent | done | P0 | work | - |\n\
| [p-c](backlog/p-c.md) | Older | proposed | P1 | work | - |\n\
| [p-a](backlog/p-a.md) | Pipe \\| title | proposed | P1 | work | [ds-1](discussions/ds-1-x/DISCUSSION.md) (open), [alpha](alpha/plan.md) (running) |\n"
    );
}

#[test]
fn only_closed_items_filed_in_the_open_directory_move_to_the_archive() {
    let view = view_of(vec![
        fgos_work_item::Event::Created(Box::new(created("p-a", "a", "done"))),
        fgos_work_item::Event::Created(Box::new(created("p-b", "b", "wontfix"))),
        fgos_work_item::Event::Created(Box::new(created("p-c", "c", "todo"))),
        fgos_work_item::Event::Created(Box::new(created("p-d", "d", "done"))),
        fgos_work_item::Event::Created(Box::new(created("p-e", "e", "delivered"))),
    ]);
    let files: BTreeMap<String, String> = [
        ("p-a", "plans/backlog/p-a-x.md"),
        ("p-b", "plans/backlog/p-b-y.md"),
        ("p-c", "plans/backlog/p-c-z.md"),
        ("p-d", "plans/backlog-archive/p-d-w.md"),
        ("p-e", "plans/backlog/p-e-v.md"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    let moves = archive_moves(&view, &files);
    let pairs: Vec<(&str, &str)> = moves
        .iter()
        .map(|m| (m.from.as_str(), m.to.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("plans/backlog/p-a-x.md", "plans/backlog-archive/p-a-x.md"),
            ("plans/backlog/p-b-y.md", "plans/backlog-archive/p-b-y.md"),
        ]
    );
}

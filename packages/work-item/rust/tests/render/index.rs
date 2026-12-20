//! `plans/backlog.md` and the archive moves.

use std::collections::BTreeMap;

use fgos_work_item::render::index::closing_plan;
use fgos_work_item::render::{archive_moves, render_index, CitingDiscussion, CitingPlan};

use crate::render::support::*;

#[test]
fn the_index_keeps_todays_columns_follows_the_given_order_and_shows_p0_or_the_tier() {
    let mut a = created("p-a", "Pipe | title", "proposed");
    a.priority = "P1".into();
    let mut b = created("p-b", "Urgent", "done");
    b.priority = "P0".into();
    let mut c = created("p-c", "Older", "proposed");
    c.created = "2026-12-01".into();
    let mut view = view_of(vec![
        fgos_work_item::Event::Created(Box::new(a)),
        fgos_work_item::Event::Created(Box::new(b)),
        fgos_work_item::Event::Created(Box::new(c)),
        artifact_status("plan:alpha", "running", "k1"),
    ]);
    // The tier of p-c shows where the row holds no priority; p-a's retired P1 folded to none and shows nothing.
    view.items.get_mut("p-c").unwrap().value.tier = Some(fgos_work_item::model::value::Fact {
        value: "dod".into(),
        evidence: "test".into(),
        source: "set".into(),
    });
    let mut paths = BTreeMap::new();
    paths.insert(
        "p-b".to_string(),
        "backlog-archive/p-b-urgent.md".to_string(),
    );
    paths.insert("p-a".to_string(), "backlog/p-a.md".to_string());
    paths.insert("p-c".to_string(), "backlog/p-c.md".to_string());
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
        keep_open: Vec::new(),
    }];
    // p-a is named last in the order and the rest follow by created then id.
    let order = vec!["p-b".to_string(), "p-c".to_string()];
    let text = render_index(&view, &paths, &discussions, &plans, &order).unwrap();
    assert_eq!(
        text,
        "# Product Backlog\n\n\
| ID | Title | Status | Priority | Area | Citing |\n\
|---|---|---|---|---|---|\n\
| [p-b](backlog-archive/p-b-urgent.md) | Urgent | done | P0 | work | - |\n\
| [p-c](backlog/p-c.md) | Older | proposed | dod | work | - |\n\
| [p-a](backlog/p-a.md) | Pipe \\| title | proposed |  | work | [ds-1](discussions/ds-1-x/DISCUSSION.md) (open), [alpha](alpha/plan.md) (running) |\n"
    );
    // The files carry neither the order nor the tier: a reader that has only them compares what they hold.
    let mut files_only = view.clone();
    files_only.items.get_mut("p-c").unwrap().value.tier = None;
    let by_created = render_index(&files_only, &paths, &discussions, &plans, &[]).unwrap();
    assert_ne!(text, by_created);
    assert!(fgos_work_item::render::same_index(&text, &by_created));
    assert!(!fgos_work_item::render::same_index(
        &text,
        &by_created.replace("| Older |", "| Newer |")
    ));
}

#[test]
fn an_item_with_no_file_path_is_an_error_not_a_guessed_link() {
    let view = item_view(created("p-a", "a", "todo"));
    let err = render_index(&view, &BTreeMap::new(), &[], &[], &[]).unwrap_err();
    assert_eq!(err.code, fgos_work_item::model::refusal::code::UNKNOWN_ITEM);
    assert_eq!(err.carries["id"], "p-a");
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

#[test]
fn a_done_plan_closes_the_rows_it_cites_unless_it_keeps_them_open() {
    let plan = |dir: &str, status: &str, source: &[&str], keep: &[&str]| CitingPlan {
        dir: dir.into(),
        status: status.into(),
        source: source.iter().map(|s| (*s).to_owned()).collect(),
        keep_open: keep.iter().map(|s| (*s).to_owned()).collect(),
    };
    let plans = [
        plan("b-done", "done", &["p-a", "p-kept"], &["p-kept"]),
        plan("a-done", "done", &["p-a"], &[]),
        plan("c-running", "running", &["p-run"], &[]),
    ];
    assert_eq!(closing_plan(&plans, "p-a"), Some("a-done"), "first by name");
    assert_eq!(closing_plan(&plans, "p-kept"), None, "kept open");
    assert_eq!(closing_plan(&plans, "p-run"), None, "plan still running");
    assert_eq!(closing_plan(&plans, "p-none"), None, "cited by no plan");
}

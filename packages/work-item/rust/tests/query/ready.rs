use fgos_work_item::query::{ready, what_if};

use crate::support::{depends, item, view};

const NOW: &str = "2026-12-10T00:00:00Z";

#[test]
fn ready_keeps_only_todo_items_whose_dependencies_are_done_or_delivered() {
    let v = view(vec![
        item("a", "done"),
        item("b", "delivered"),
        item("w", "wontfix"),
        depends(item("c", "todo"), &["a", "b"]),
        depends(item("d", "todo"), &["a", "x"]),
        depends(item("e", "todo"), &["w"]),
        depends(item("f", "todo"), &["c"]),
        item("g", "blocked"),
    ]);
    assert_eq!(ready(&v, NOW), vec!["c"]);
}

#[test]
fn ready_orders_by_created_then_id() {
    let mut late = item("a", "todo");
    late.created = "2026-12-05".into();
    let v = view(vec![late, item("c", "todo"), item("b", "todo")]);
    assert_eq!(ready(&v, NOW), vec!["b", "c", "a"]);
}

#[test]
fn ready_waits_for_not_before_and_stops_at_the_ceiling() {
    let mut later = item("later", "todo");
    later.not_before = Some("2026-12-11".into());
    let mut today = item("today", "todo");
    today.not_before = Some("2026-12-10".into());
    let mut over = item("over", "todo");
    over.stage = Some("execute".into());
    over.ceiling = Some("plan".into());
    let mut at = item("at", "todo");
    at.stage = Some("plan".into());
    at.ceiling = Some("plan".into());
    let v = view(vec![later, today, over, at]);
    assert_eq!(ready(&v, NOW), vec!["at", "today"]);
}

#[test]
fn what_if_lists_only_items_that_the_done_item_newly_frees() {
    let v = view(vec![
        item("a", "todo"),
        item("b", "todo"),
        depends(item("c", "todo"), &["a"]),
        depends(item("d", "todo"), &["a", "b"]),
        depends(item("e", "backlog"), &["a"]),
        item("free", "todo"),
    ]);
    assert_eq!(what_if(&v, NOW, "a"), vec!["c"]);
    assert!(what_if(&v, NOW, "missing").is_empty());
}

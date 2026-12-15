use fgos_work_item::query::stale_blocked;

use crate::query::support::{item, view};

#[test]
fn stale_blocked_lists_old_blocked_and_awaiting_human_items_only() {
    let mut old_blocked = item("b", "blocked");
    old_blocked.created = "2026-11-01".into();
    let mut older_human = item("a", "awaiting-human");
    older_human.created = "2026-10-01".into();
    let mut new_blocked = item("n", "blocked");
    new_blocked.created = "2026-12-09".into();
    let mut old_todo = item("t", "todo");
    old_todo.created = "2026-10-01".into();
    let v = view(vec![old_blocked, older_human, new_blocked, old_todo]);
    let rows = stale_blocked(&v, "2026-12-01");
    let ids: Vec<_> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b"]);
    assert_eq!(rows[0].status, "awaiting-human");
}

#[test]
fn stale_blocked_excludes_an_item_created_exactly_at_the_cutoff() {
    let mut at = item("at", "blocked");
    at.created = "2026-12-05T00:00:00Z".into();
    let mut before = item("before", "blocked");
    before.created = "2026-12-04T23:59:59Z".into();
    let v = view(vec![at, before]);
    let rows = stale_blocked(&v, "2026-12-05T00:00:00Z");
    let ids: Vec<_> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["before"]);
}

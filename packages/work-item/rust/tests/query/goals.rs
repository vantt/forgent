use fgos_work_item::query::goals;

use crate::query::support::{item, view};

#[test]
fn goals_list_goal_items_in_owner_order_with_reviewed_and_active() {
    let mut g2 = item("g2", "todo");
    g2.work_type = "goal".into();
    g2.goal_rank = Some(2);
    g2.active = Some(true);
    g2.reviewed = Some("2026-12-01".into());
    let mut g1 = item("g1", "todo");
    g1.work_type = "goal".into();
    g1.goal_rank = Some(1);
    let mut unranked = item("g0", "todo");
    unranked.work_type = "goal".into();
    let v = view(vec![g2, unranked, g1, item("plain", "todo")]);
    let rows = goals(&v);
    let ids: Vec<_> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["g1", "g2", "g0"]);
    assert!(!rows[0].active);
    assert!(rows[1].active);
    assert_eq!(rows[1].reviewed.as_deref(), Some("2026-12-01"));
}

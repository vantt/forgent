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

#[test]
fn theme_gaps_name_goals_without_a_theme_and_active_themes_no_active_goal_serves() {
    let mut a = item("ga", "todo");
    a.work_type = "goal".into();
    a.active = Some(true);
    a.strategic_theme = Some("GB".into());
    let mut b = item("gb", "todo");
    b.work_type = "goal".into();
    b.active = Some(true);
    let mut c = item("gc", "todo");
    c.work_type = "goal".into();
    c.strategic_theme = Some("GA".into());
    let rows = goals(&view(vec![a, b, c]));
    let themes = vec!["GA".to_string(), "GB".to_string()];
    let (without, unserved) = fgos_work_item::query::theme_gaps(&rows, &themes);
    assert_eq!(without, vec!["gb".to_string()]);
    // GA is named only by an inactive goal, so no active goal serves it.
    assert_eq!(unserved, vec!["GA".to_string()]);
}

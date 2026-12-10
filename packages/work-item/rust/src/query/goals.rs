//! The owner-ordered goal list.

use crate::model::view::View;

/// The fields the goal list names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalRow {
    pub id: String,
    pub title: String,
    pub goal_rank: Option<u64>,
    pub reviewed: Option<String>,
    pub active: bool,
}

/// Items of `workType: goal` by `goalRank` (unranked last), then id.
pub fn goals(view: &View) -> Vec<GoalRow> {
    let mut rows: Vec<GoalRow> = view
        .items
        .values()
        .filter(|i| i.work_type == "goal")
        .map(|i| GoalRow {
            id: i.id.clone(),
            title: i.title.clone(),
            goal_rank: i.goal_rank,
            reviewed: i.reviewed.clone(),
            active: i.active.unwrap_or(false),
        })
        .collect();
    rows.sort_by(|a, b| {
        (a.goal_rank.is_none(), a.goal_rank, &a.id).cmp(&(
            b.goal_rank.is_none(),
            b.goal_rank,
            &b.id,
        ))
    });
    rows
}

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
    pub strategic_theme: Option<String>,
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
            strategic_theme: i.strategic_theme.clone(),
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

/// The two gaps in the goal list against the project's active strategic themes: ids of goals that name no
/// strategic theme, and active theme ids that no active goal names. The caller reads the theme list; this reads no file.
pub fn theme_gaps(rows: &[GoalRow], active_theme_ids: &[String]) -> (Vec<String>, Vec<String>) {
    let without = rows
        .iter()
        .filter(|g| g.strategic_theme.is_none())
        .map(|g| g.id.clone())
        .collect();
    let unserved = active_theme_ids
        .iter()
        .filter(|t| {
            !rows
                .iter()
                .any(|g| g.active && g.strategic_theme.as_deref() == Some(t.as_str()))
        })
        .cloned()
        .collect();
    (without, unserved)
}

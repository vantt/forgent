//! Items that have waited too long on a person or a blocker.

use crate::model::view::View;

/// The fields `stale-blocked` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleRow {
    pub id: String,
    pub status: String,
    pub created: String,
}

/// `blocked` and `awaiting-human` items created before `created_before` (a date or instant; the caller
/// computes it from its own threshold, so no config key lives here), oldest first, then by id.
pub fn stale_blocked(view: &View, created_before: &str) -> Vec<StaleRow> {
    let mut rows: Vec<StaleRow> = view
        .items
        .values()
        .filter(|i| matches!(i.status.as_str(), "blocked" | "awaiting-human"))
        .filter(|i| i.created.as_str() < created_before)
        .map(|i| StaleRow {
            id: i.id.clone(),
            status: i.status.clone(),
            created: i.created.clone(),
        })
        .collect();
    rows.sort_by(|a, b| (&a.created, &a.id).cmp(&(&b.created, &b.id)));
    rows
}

//! `plans/backlog.md` from the view, and the closed items whose file belongs in the archive.

use std::collections::BTreeMap;

use crate::model::view::View;

/// A discussion that may cite items, as its file says; its status is the view's when the view holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitingDiscussion {
    pub id: String,
    pub dir: String,
    pub status: String,
    pub source: Vec<String>,
}

/// A plan that may cite items, as its file says; its status is the view's when the view holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitingPlan {
    pub dir: String,
    pub status: String,
    pub source: Vec<String>,
}

const PRIORITIES: [&str; 4] = ["P0", "P1", "P2", "P3"];

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// The index. Columns are ID, Title, Status, Priority, Area and Citing; rows sort by priority, created, id.
/// `paths` maps an item id to its file path relative to `plans/` (`backlog/<file>` or `backlog-archive/<file>`);
/// an item with no entry links `backlog/<id>.md`. The status column is the item's rendered status.
pub fn render_index(
    view: &View,
    paths: &BTreeMap<String, String>,
    discussions: &[CitingDiscussion],
    plans: &[CitingPlan],
) -> String {
    let rank = |p: &str| {
        PRIORITIES
            .iter()
            .position(|x| *x == p)
            .unwrap_or(usize::MAX)
    };
    let mut items: Vec<_> = view.items.values().collect();
    items.sort_by(|a, b| {
        rank(&a.priority)
            .cmp(&rank(&b.priority))
            .then_with(|| a.created.cmp(&b.created))
            .then_with(|| a.id.cmp(&b.id))
    });
    let store_status = |address: String, filed: &str| {
        view.artifacts
            .get(&address)
            .and_then(|a| a.status.clone())
            .unwrap_or_else(|| filed.to_string())
    };

    let mut out = String::from("# Product Backlog\n\n");
    out.push_str("| ID | Title | Status | Priority | Area | Citing |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for item in items {
        let mut citing: Vec<String> = discussions
            .iter()
            .filter(|d| d.source.contains(&item.id))
            .map(|d| {
                format!(
                    "[{}](discussions/{}/DISCUSSION.md) ({})",
                    d.id,
                    d.dir,
                    store_status(format!("discussion:{}", d.id), &d.status)
                )
            })
            .collect();
        citing.sort();
        let mut cited_by_plans: Vec<String> = plans
            .iter()
            .filter(|p| p.source.contains(&item.id))
            .map(|p| {
                format!(
                    "[{dir}]({dir}/plan.md) ({})",
                    store_status(format!("plan:{}", p.dir), &p.status),
                    dir = p.dir
                )
            })
            .collect();
        cited_by_plans.sort();
        citing.extend(cited_by_plans);
        let citing = if citing.is_empty() {
            "-".to_string()
        } else {
            citing.join(", ")
        };
        let path = paths
            .get(&item.id)
            .cloned()
            .unwrap_or_else(|| format!("backlog/{}.md", item.id));
        out.push_str(&format!(
            "| [{}]({path}) | {} | {} | {} | {} | {citing} |\n",
            item.id,
            cell(&item.title).trim(),
            item.status_b.as_deref().unwrap_or(&item.status),
            item.priority,
            cell(&item.area).trim(),
        ));
    }
    out
}

/// A closed item's file that still sits in the open directory, and where it belongs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveMove {
    pub id: String,
    pub from: String,
    pub to: String,
}

const OPEN_DIR: &str = "plans/backlog/";
const ARCHIVE_DIR: &str = "plans/backlog-archive/";

/// Items closed (`done`, `wontfix`) whose file is still under `plans/backlog/`. `files` maps an item id to the
/// repository path of its file; the move keeps the file name. Ordered by id.
pub fn archive_moves(view: &View, files: &BTreeMap<String, String>) -> Vec<ArchiveMove> {
    view.items
        .values()
        .filter(|item| matches!(item.status.as_str(), "done" | "wontfix"))
        .filter_map(|item| {
            let from = files.get(&item.id)?;
            let name = from.strip_prefix(OPEN_DIR)?;
            Some(ArchiveMove {
                id: item.id.clone(),
                from: from.clone(),
                to: format!("{ARCHIVE_DIR}{name}"),
            })
        })
        .collect()
}

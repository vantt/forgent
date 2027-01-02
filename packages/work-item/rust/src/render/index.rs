//! `plans/backlog.md` from the view, and the closed items whose file belongs in the archive.

use std::collections::BTreeMap;

use crate::model::refusal::{code, Refusal};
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
    /// Source rows the plan says are not done when it closes.
    pub keep_open: Vec<String>,
}

/// The directory of the plan that closes `id`: a plan whose status is `done` cites it under `source` and does not
/// list it under `keep_open`. The first such directory in name order, so the answer never depends on listing order.
pub fn closing_plan<'a>(plans: &'a [CitingPlan], id: &str) -> Option<&'a str> {
    plans
        .iter()
        .filter(|p| {
            p.status == "done"
                && p.source.iter().any(|s| s == id)
                && !p.keep_open.iter().any(|k| k == id)
        })
        .map(|p| p.dir.as_str())
        .min()
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// The index. Columns are ID, Title, Status, Priority, Area and Citing. The rows follow `order`, the item ids in the
/// value order the caller computed (the owner lens, the order every reader of next work shares); an item `order` does
/// not name follows, by created then id. The Priority column shows `P0`, else the item's tier, else nothing.
/// `paths` maps an item id to its file path relative to `plans/` (`backlog/<file>` or `backlog-archive/<file>`);
/// an item with no entry has no file to link and is an `unknown-item` error, never a guessed path. The status
/// column is the item's rendered status.
pub fn render_index(
    view: &View,
    paths: &BTreeMap<String, String>,
    discussions: &[CitingDiscussion],
    plans: &[CitingPlan],
    order: &[String],
) -> Result<String, Refusal> {
    let rank: BTreeMap<&str, usize> = order
        .iter()
        .enumerate()
        .rev()
        .map(|(n, id)| (id.as_str(), n))
        .collect();
    let mut items: Vec<_> = view.items.values().collect();
    items.sort_by(|a, b| {
        let at =
            |i: &crate::model::item::Item| rank.get(i.id.as_str()).copied().unwrap_or(usize::MAX);
        at(a)
            .cmp(&at(b))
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
            .ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", item.id.as_str()))?;
        out.push_str(&format!(
            "| [{}]({path}) | {} | {} | {} | {} | {citing} |\n",
            item.id,
            cell(&item.title).trim(),
            item.status_b.as_deref().unwrap_or(&item.status),
            if item.priority.is_empty() {
                item.value.tier.as_ref().map_or("", |t| t.value.as_str())
            } else {
                item.priority.as_str()
            },
            cell(&item.area).trim(),
        ));
    }
    Ok(out)
}

/// Whether two index texts show the same rows: the header, and every row's cells but the Priority column, in any
/// order. The order and the tier come from the record (the owner lens), so a reader that only has the files compares
/// what the files hold. What only a print adds (its marker line and the sections after the table) is not compared.
pub fn same_index(a: &str, b: &str) -> bool {
    let rows = |text: &str| {
        let (mut head, mut rows) = (Vec::new(), Vec::new());
        let table = text
            .lines()
            .take_while(|line| !line.starts_with("## "))
            .filter(|line| !line.starts_with("<!-- fgos-print: "))
            .collect::<Vec<_>>()
            .join("\n");
        for line in table.trim().lines() {
            if line.starts_with("| [") {
                let mut cells: Vec<&str> = line.split(" | ").collect();
                if cells.len() > 3 {
                    cells.remove(3);
                }
                rows.push(cells.join(" | "));
            } else {
                head.push(line.to_owned());
            }
        }
        rows.sort();
        (head, rows)
    };
    rows(a) == rows(b)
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

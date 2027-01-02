//! The backlog rows an `exceptions` line of the model may cite, for `fgos coding authority check --diff`: the ids of
//! the tracked `plans/backlog/*.md` files of the checked tree (a row new on the branch counts), each read from its
//! frontmatter `id` once, the first time a line asks; and, for an id no file names, the rows the work-item record
//! holds, asked through the host.

use super::check::BacklogRows;
use super::git::Checkout;
use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::Path;

/// The directory whose markdown files are the backlog rows.
const BACKLOG_DIR: &str = "plans/backlog/";

/// Whether the record holds a row.
pub type RowOnRecord<'a> = dyn Fn(&str) -> Result<bool, String> + 'a;

/// The backlog rows of one checked tree and of the record.
pub struct TrackedRows<'a> {
    root: &'a Path,
    record: &'a RowOnRecord<'a>,
    ids: OnceCell<Result<BTreeSet<String>, String>>,
    unanswered: OnceCell<String>,
}

impl<'a> TrackedRows<'a> {
    pub fn new(root: &'a Path, record: &'a RowOnRecord<'a>) -> Self {
        Self {
            root,
            record,
            ids: OnceCell::new(),
            unanswered: OnceCell::new(),
        }
    }

    /// The cause when the rows could not be read: a row that could not be looked up is not an unknown row.
    pub fn unreadable(&self) -> Option<&str> {
        self.ids
            .get()
            .and_then(|ids| ids.as_ref().err())
            .or_else(|| self.unanswered.get())
            .map(String::as_str)
    }
}

impl BacklogRows for TrackedRows<'_> {
    fn exists(&self, row_id: &str) -> bool {
        match self.ids.get_or_init(|| row_ids(self.root)) {
            Ok(ids) if ids.contains(row_id) => true,
            Ok(_) => (self.record)(row_id).unwrap_or_else(|why| {
                let _ = self.unanswered.set(why);
                false
            }),
            Err(_) => false,
        }
    }
}

/// The ids of every tracked backlog row of the tree at `root`, whatever its status. A file without a readable
/// frontmatter `id` names no row.
fn row_ids(root: &Path) -> Result<BTreeSet<String>, String> {
    let checkout =
        Checkout::open(root)?.ok_or_else(|| format!("{} is not a repository", root.display()))?;
    Ok(checkout
        .tracked()?
        .into_iter()
        .filter(|path| is_row_file(path))
        .filter_map(|path| {
            std::fs::read_to_string(root.join(&path))
                .ok()
                .map(|text| (path, text))
        })
        .filter_map(|(path, text)| frontmatter_id(&path, &text))
        .collect())
}

/// A markdown file directly under `plans/backlog/`, not a hidden one.
fn is_row_file(path: &str) -> bool {
    path.strip_prefix(BACKLOG_DIR)
        .is_some_and(|name| !name.contains('/') && !name.starts_with('.') && name.ends_with(".md"))
}

/// The `id` of the leading `---` frontmatter block of `text`.
fn frontmatter_id(path: &str, text: &str) -> Option<String> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let front = &rest[..=end];
    let value = fgos_yaml_doc::parse(front.as_bytes(), fgos_yaml_doc::Profile::Tool, path)
        .ok()?
        .to_json()
        .ok()?;
    match &value["id"] {
        serde_json::Value::String(id) if !id.is_empty() => Some(id.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_file_is_a_visible_markdown_file_directly_under_the_backlog_and_its_id_is_its_frontmatter_id(
    ) {
        assert!(is_row_file("plans/backlog/p-aaaaaaaaaa-row.md"));
        assert!(!is_row_file("plans/backlog/.p-aaaaaaaaaa-row.md"));
        assert!(!is_row_file("plans/backlog/sub/p-aaaaaaaaaa-row.md"));
        assert!(!is_row_file("plans/backlog-archive/p-aaaaaaaaaa-row.md"));
        assert!(!is_row_file("plans/backlog/notes.txt"));
        assert_eq!(
            frontmatter_id("x.md", "---\nid: p-aaaaaaaaaa\ntitle: T\n---\nbody\n").as_deref(),
            Some("p-aaaaaaaaaa")
        );
        assert_eq!(frontmatter_id("x.md", "no frontmatter\n"), None);
        assert_eq!(frontmatter_id("x.md", "---\ntitle: T\n---\n"), None);
    }
}

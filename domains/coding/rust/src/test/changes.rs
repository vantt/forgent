//! What changed: every path a branch changed since its merge base with a base ref (committed, staged, unstaged and
//! untracked, each tagged with its source), the paths between two commits, a file's text at a revision, a commit's
//! tree and the checkout's dirty paths. All through the pack's git adapter, never a `git` subprocess of its own.

use crate::authority::git::Checkout;
use fgos_git::{DiffEntry, DiffSides, Oid};
use std::path::Path;

/// A worktree that symlinks in `node_modules` or `target` for dependency reuse reports them as bare untracked
/// paths: never a change.
const SYMLINKED_BUILD_ARTIFACT_PATHS: [&str; 2] = ["node_modules", "target"];

/// One changed path. A rename gives two: the old path (`status` `D`, `renamed_to`) and the new one
/// (`renamed_from`). `source`: `committed`, `staged`, `unstaged`, `untracked`, `range`, `named` or `importer`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub status: String,
    pub source: String,
    pub renamed_from: Option<String>,
    pub renamed_to: Option<String>,
}

impl Change {
    pub fn new(path: &str, status: &str, source: &str) -> Self {
        Change {
            path: path.to_owned(),
            status: status.to_owned(),
            source: source.to_owned(),
            renamed_from: None,
            renamed_to: None,
        }
    }
}

/// The changes since the merge base of HEAD and the base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collected {
    pub merge_base: String,
    pub changes: Vec<Change>,
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn open(root: &Path) -> Result<Checkout, String> {
    Checkout::open(root)?
        .ok_or_else(|| format!("{} is not inside a git repository", root.display()))
}

/// Rows of diff entries, both halves of a rename kept.
fn rows(entries: Vec<DiffEntry>, source: &str, out: &mut Vec<Change>) {
    for entry in entries {
        let path = text(&entry.path);
        let status = (entry.change as char).to_string();
        let from = entry.from.as_deref().map(text);
        if let Some(old) = &from {
            let mut gone = Change::new(old, "D", source);
            gone.renamed_to = Some(path.clone());
            out.push(gone);
        }
        let mut row = Change::new(&path, &status, source);
        row.renamed_from = from;
        out.push(row);
    }
}

/// Every changed path since `base`, from four sources (committed merge-base..HEAD, staged, unstaged, untracked),
/// deduplicated by path and source in that order. An unresolvable base is an error, never an empty change.
pub fn collect_changed(root: &Path, base: &str) -> Result<Collected, String> {
    let unresolvable = || format!("invalid or unresolvable base \"{base}\"");
    let checkout = open(root).map_err(|_| unresolvable())?;
    let head = checkout.resolve("HEAD").map_err(|_| unresolvable())?;
    let base_commit = checkout.resolve(base).map_err(|_| unresolvable())?;
    let merge_base = checkout
        .merge_base(&base_commit, &head)
        .map_err(|_| unresolvable())?;
    let read = || -> Result<Vec<Change>, String> {
        let mut all = Vec::new();
        rows(
            checkout.diff_entries(DiffSides::Objects(&merge_base, &head))?,
            "committed",
            &mut all,
        );
        rows(
            checkout.diff_entries(DiffSides::IndexAgainst(&head))?,
            "staged",
            &mut all,
        );
        rows(
            checkout.diff_entries(DiffSides::WorktreeAgainstIndex)?,
            "unstaged",
            &mut all,
        );
        for (path, untracked) in checkout.status()? {
            if untracked && !SYMLINKED_BUILD_ARTIFACT_PATHS.contains(&path.as_str()) {
                all.push(Change::new(&path, "A", "untracked"));
            }
        }
        Ok(all)
    };
    let all = read().map_err(|e| format!("git read failed: {e}"))?;
    let mut seen = std::collections::HashSet::new();
    let changes: Vec<Change> = all
        .into_iter()
        .filter(|c| seen.insert((c.path.clone(), c.source.clone())))
        .collect();
    Ok(Collected {
        merge_base: merge_base.as_str().to_owned(),
        changes,
    })
}

/// Every path that differs between the commits `from` and `to` (both halves of a rename), `source` `range`.
pub fn collect_range(root: &Path, from: &str, to: &str) -> Result<Vec<Change>, String> {
    let read = || -> Result<Vec<Change>, String> {
        let checkout = open(root)?;
        let before = checkout.resolve(from)?;
        let after = checkout.resolve(to)?;
        let mut out = Vec::new();
        for entry in checkout.diff_entries(DiffSides::Objects(&before, &after))? {
            out.push(Change::new(
                &text(&entry.path),
                &(entry.change as char).to_string(),
                "range",
            ));
            if let Some(old) = &entry.from {
                out.push(Change::new(&text(old), "D", "range"));
            }
        }
        Ok(out)
    };
    read().map_err(|e| {
        format!(
            "cannot read the changes from {from} to {to}: {}",
            e.lines().next().unwrap_or_default()
        )
    })
}

/// A reader of file texts at a revision: `None` when absent there, an error when unreadable.
pub type ReadAt = Box<dyn Fn(&str) -> Result<Option<String>, String>>;

/// A reader of file texts at `revision`.
pub fn text_at_revision(root: &Path, revision: &str) -> ReadAt {
    let root = root.to_path_buf();
    let revision = revision.to_owned();
    let opened: std::cell::OnceCell<Result<(Checkout, Oid), String>> = std::cell::OnceCell::new();
    Box::new(move |file| {
        let (checkout, commit) = opened
            .get_or_init(|| {
                let checkout = open(&root)?;
                let commit = checkout.resolve(&revision)?;
                Ok((checkout, commit))
            })
            .as_ref()
            .map_err(Clone::clone)?;
        checkout.text_at(commit, file)
    })
}

/// The commit `revision` names and the tree it records.
pub fn commit_and_tree(root: &Path, revision: &str) -> Result<(String, String), String> {
    let checkout = open(root)?;
    let commit = checkout.resolve(revision)?;
    let tree = checkout.tree_of(&commit)?;
    Ok((commit.as_str().to_owned(), tree))
}

/// The merge base of HEAD and `base`, as `(head, merge base)`.
pub fn head_and_merge_base(root: &Path, base: &str) -> Result<(String, String), String> {
    let checkout = open(root)?;
    let head = checkout.resolve("HEAD")?;
    let base = checkout.resolve(base)?;
    let merge_base = checkout.merge_base(&base, &head)?;
    Ok((head.as_str().to_owned(), merge_base.as_str().to_owned()))
}

/// Whether the commit `ancestor` names is in the history of the one `of` names (or is it); false when unreadable.
pub fn is_ancestor(root: &Path, ancestor: &str, of: &str) -> bool {
    let read = || -> Result<bool, String> {
        let checkout = open(root)?;
        let ancestor = checkout.resolve(ancestor)?;
        let of = checkout.resolve(of)?;
        Ok(checkout.merge_base(&ancestor, &of)? == ancestor)
    };
    read().unwrap_or(false)
}

/// The checkout's dirty paths: changed tracked paths and untracked files that are not ignored (the symlinked
/// dependency entries left out). Empty: the working tree is exactly its HEAD.
pub fn status_clean(root: &Path) -> Result<Vec<String>, String> {
    Ok(open(root)?
        .status()?
        .into_iter()
        .map(|(path, _)| path)
        .filter(|path| !SYMLINKED_BUILD_ARTIFACT_PATHS.contains(&path.as_str()))
        .collect())
}

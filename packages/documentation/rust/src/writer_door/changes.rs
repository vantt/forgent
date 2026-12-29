//! What a change is, as the checks of the `commit` moment see it (doc-writer-door spec 6.6): a new file, a new
//! section (a heading added, not merely reworded) or a grown place (one hunk whose added words exceed its removed
//! words by `newTextWords`). The text of a document before and after is all it reads; only documents of the locate
//! corpus count, and the caller leaves out the generated ones.

use serde::Serialize;

use crate::doc_checks::markdown::{list_headings, Heading};
use crate::profile::is_excluded_folder;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeKind {
    NewFile,
    NewSection,
    Grown,
}

/// One change of one document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    pub kind: ChangeKind,
    pub path: String,
    /// The heading path of the place, outermost first; empty for a new file, or for a hunk before any heading.
    pub section: Vec<String>,
    /// The anchors of that heading path, for comparing with a ticket.
    #[serde(skip)]
    pub anchors: Vec<String>,
    /// The words the change adds.
    pub added_words: usize,
    /// The text the change adds: the whole file, the whole section, or the lines of the hunk. It is what the checks
    /// that search read; it is never recorded and never leaves the host except as data in a project check's file.
    #[serde(skip)]
    pub added_text: String,
}

/// Whether the path is a document of the locate corpus: Markdown under `docs/`, outside the folders the search
/// profile leaves out.
pub fn in_locate_corpus(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("docs/") else {
        return false;
    };
    if !rest.ends_with(".md") {
        return false;
    }
    let mut parts: Vec<&str> = rest.split('/').collect();
    parts.pop();
    !parts
        .iter()
        .enumerate()
        .any(|(depth, name)| is_excluded_folder(name, depth))
}

/// The heading path (titles and anchors) of every heading, by the levels that nest them.
fn heading_paths(headings: &[Heading]) -> Vec<(Vec<String>, Vec<String>)> {
    let mut stack: Vec<(usize, String, String)> = Vec::new();
    headings
        .iter()
        .map(|h| {
            while stack.last().is_some_and(|(level, _, _)| *level >= h.level) {
                stack.pop();
            }
            stack.push((h.level, h.title.clone(), h.anchor.clone()));
            (
                stack.iter().map(|(_, t, _)| t.clone()).collect(),
                stack.iter().map(|(_, _, a)| a.clone()).collect(),
            )
        })
        .collect()
}

/// The indexes of `after` headings that are new: not in `before` by anchor, and not the rewording of a heading
/// `before` had at the same place (the same gap between two headings both versions share, and the same level).
fn new_headings(before: &[Heading], after: &[Heading]) -> Vec<usize> {
    let (n, m) = (before.len(), after.len());
    let mut lcs = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if before[i].anchor == after[j].anchor {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let mut matched: Vec<(usize, usize)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if before[i].anchor == after[j].anchor {
            matched.push((i, j));
            i += 1;
            j += 1;
        } else if lcs[i + 1][j] >= lcs[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    matched.push((n, m));
    let mut fresh = Vec::new();
    let (mut from_before, mut from_after) = (0, 0);
    for (end_before, end_after) in matched {
        let mut removed: Vec<usize> = (from_before..end_before).collect();
        let run = after.iter().enumerate().take(end_after).skip(from_after);
        for (added, heading) in run {
            match removed
                .iter()
                .position(|r| before[*r].level == heading.level)
            {
                Some(at) => {
                    removed.remove(at);
                }
                None => fresh.push(added),
            }
        }
        from_before = end_before + 1;
        from_after = end_after + 1;
    }
    fresh
}

/// One run of changed lines: the lines `before[removed]` became `after[added]` (1-based line numbers of `after` are
/// `added.start + 1 ..= added.end`).
struct Hunk {
    removed: std::ops::Range<usize>,
    added: std::ops::Range<usize>,
}

/// The largest middle (lines changed between a shared start and a shared end) compared line by line; a larger one
/// is one hunk, which is what it is for the threshold.
const LCS_CELLS: usize = 4_000_000;

fn hunks(before: &[&str], after: &[&str]) -> Vec<Hunk> {
    let start = before.iter().zip(after).take_while(|(b, a)| b == a).count();
    let tail = before[start..]
        .iter()
        .rev()
        .zip(after[start..].iter().rev())
        .take_while(|(b, a)| b == a)
        .count();
    let (b, a) = (
        &before[start..before.len() - tail],
        &after[start..after.len() - tail],
    );
    if b.is_empty() && a.is_empty() {
        return Vec::new();
    }
    let whole = || {
        vec![Hunk {
            removed: start..start + b.len(),
            added: start..start + a.len(),
        }]
    };
    if b.is_empty() || a.is_empty() || (b.len() + 1).saturating_mul(a.len() + 1) > LCS_CELLS {
        return whole();
    }
    let (n, m) = (b.len(), a.len());
    let mut lcs = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if b[i] == a[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let mut out: Vec<Hunk> = Vec::new();
    let (mut i, mut j) = (0, 0);
    let mut open: Option<(usize, usize)> = None;
    let close = |open: &mut Option<(usize, usize)>, i: usize, j: usize, out: &mut Vec<Hunk>| {
        if let Some((bi, aj)) = open.take() {
            out.push(Hunk {
                removed: start + bi..start + i,
                added: start + aj..start + j,
            });
        }
    };
    while i < n || j < m {
        if i < n && j < m && b[i] == a[j] {
            close(&mut open, i, j, &mut out);
            i += 1;
            j += 1;
            continue;
        }
        open.get_or_insert((i, j));
        if j >= m || (i < n && lcs[i + 1][j] >= lcs[i][j + 1]) {
            i += 1;
        } else {
            j += 1;
        }
    }
    close(&mut open, i, j, &mut out);
    out
}

fn words(lines: &[&str]) -> usize {
    lines.iter().map(|l| l.split_whitespace().count()).sum()
}

fn lines(text: &str) -> Vec<&str> {
    text.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect()
}

/// The changes one document went through, from `before` (`None` when the file is new) to `after`. A new file is one
/// change and its sections are not listed. A hunk that adds a new heading is the new section, not also a grown place.
pub fn changes_of(
    path: &str,
    before: Option<&str>,
    after: &str,
    new_text_words: usize,
) -> Vec<Change> {
    let Some(before) = before else {
        return vec![Change {
            kind: ChangeKind::NewFile,
            path: path.to_owned(),
            section: Vec::new(),
            anchors: Vec::new(),
            added_words: after.split_whitespace().count(),
            added_text: after.to_owned(),
        }];
    };
    let (old_headings, new_headings_all) = (list_headings(before), list_headings(after));
    let fresh = new_headings(&old_headings, &new_headings_all);
    let paths = heading_paths(&new_headings_all);
    let after_lines = lines(after);
    let mut out: Vec<Change> = Vec::new();
    for index in &fresh {
        let heading = &new_headings_all[*index];
        let end = new_headings_all[index + 1..]
            .iter()
            .find(|next| next.level <= heading.level)
            .map_or(after_lines.len(), |next| next.line - 1);
        let body = &after_lines[heading.line - 1..end.min(after_lines.len())];
        out.push(Change {
            kind: ChangeKind::NewSection,
            path: path.to_owned(),
            section: paths[*index].0.clone(),
            anchors: paths[*index].1.clone(),
            added_words: words(body),
            added_text: body.join("\n"),
        });
    }
    let fresh_lines: Vec<usize> = fresh.iter().map(|i| new_headings_all[*i].line).collect();
    let before_lines = lines(before);
    for hunk in hunks(&before_lines, &after_lines) {
        if fresh_lines
            .iter()
            .any(|line| hunk.added.start < *line && *line <= hunk.added.end)
        {
            continue;
        }
        let added = words(&after_lines[hunk.added.clone()]);
        let removed = words(&before_lines[hunk.removed.clone()]);
        if added < removed + new_text_words {
            continue;
        }
        let place = new_headings_all
            .iter()
            .rposition(|h| h.line <= hunk.added.start + 1)
            .map(|index| &paths[index]);
        out.push(Change {
            kind: ChangeKind::Grown,
            path: path.to_owned(),
            section: place.map(|p| p.0.clone()).unwrap_or_default(),
            anchors: place.map(|p| p.1.clone()).unwrap_or_default(),
            added_words: added - removed,
            added_text: after_lines[hunk.added.clone()].join("\n"),
        });
    }
    out
}

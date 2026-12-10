//! A plan's and a discussion's rendered fields: frontmatter lines and the status column of the phase table,
//! patched in place from the view with every other byte untouched.

use std::collections::BTreeSet;
use std::ops::Range;

use super::frontmatter::{emit_entry, entries, split, Entry, Field, ParseError};
use super::item::Fields;
use crate::model::artifact::{kind_of, ArtifactKind};
use crate::model::refusal::{code, Refusal};
use crate::model::view::View;

/// What a rendered artifact is: the scope of its fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Item,
    Plan,
    Discussion,
}

/// Frontmatter keys of a plan: its status and the claim facts.
pub const PLAN_KEYS: [&str; 4] = ["status", "lead", "host", "base"];
/// Frontmatter keys of a discussion.
pub const DISCUSSION_KEYS: [&str; 3] = ["status", "planner", "host"];
/// A phase row's field name in a diff: `phase:<id>`.
pub const PHASE_PREFIX: &str = "phase:";

fn keys_of(scope: Scope) -> &'static [&'static str] {
    match scope {
        Scope::Plan => &PLAN_KEYS,
        Scope::Discussion => &DISCUSSION_KEYS,
        Scope::Item => &[],
    }
}

/// The artifact field a claim's holder is rendered under.
fn holder_key(scope: Scope) -> &'static str {
    if scope == Scope::Plan {
        "lead"
    } else {
        "planner"
    }
}

/// A row of the phase table: its id, the status cell's text and the byte range of that cell in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseRow {
    pub id: String,
    pub status: String,
    pub cell: Range<usize>,
}

fn cells(line: &str) -> Vec<Range<usize>> {
    let bytes = line.as_bytes();
    let lead = line.len() - line.trim_start().len();
    if bytes.get(lead) != Some(&b'|') {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = lead + 1;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'|' => {
                out.push(start..i);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let tail = line[start..].trim();
    if !tail.is_empty() {
        out.push(start..line.trim_end().len());
    }
    out
}

fn is_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.contains('-') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// The rows of the plan's phase table (the first table whose header starts with `id` or `#` and has a
/// `status` column), the first row of each id. Ranges are offsets into `text`.
pub fn phase_rows(text: &str) -> Vec<PhaseRow> {
    let from = split(text).map_or(0, |s| text.len() - s.body.len());
    let mut lines = text[from..].split_inclusive('\n');
    let mut at = from;
    let mut status_col = None;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    while let Some(line) = lines.next() {
        let line_at = at;
        at += line.len();
        if let Some(col) = status_col {
            if !line.trim_start().starts_with('|') {
                break;
            }
            let c = cells(line);
            if c.len() <= col {
                continue;
            }
            let id = line[c[0].clone()].trim().trim_matches('`').to_string();
            if id.is_empty() || !seen.insert(id.clone()) {
                continue;
            }
            let cell = c[col].clone();
            rows.push(PhaseRow {
                id,
                status: line[cell.clone()].trim().to_string(),
                cell: line_at + cell.start..line_at + cell.end,
            });
            continue;
        }
        let c = cells(line);
        let name = |i: usize| line[c[i].clone()].trim().to_lowercase();
        let Some(col) = (0..c.len()).find(|&i| name(i) == "status") else {
            continue;
        };
        if !matches!(name(0).as_str(), "id" | "#") {
            continue;
        }
        let Some(next) = lines.next() else { break };
        at += next.len();
        if is_separator(next) {
            status_col = Some(col);
        }
    }
    rows
}

/// The fields of a plan or discussion file: its rendered frontmatter keys and, for a plan, `phase:<id>` for
/// each phase row.
pub fn artifact_fields_of_text(scope: Scope, text: &str) -> Result<Fields, ParseError> {
    let parts = split(text).ok_or_else(|| ParseError("no frontmatter".into()))?;
    let keys = keys_of(scope);
    let mut fields = Fields::new();
    for entry in entries(parts.front) {
        if keys.contains(&entry.key.as_str()) {
            fields.entry(entry.key).or_insert(entry.field);
        }
    }
    if scope == Scope::Plan {
        for row in phase_rows(text) {
            fields.insert(format!("{PHASE_PREFIX}{}", row.id), Field::Str(row.status));
        }
    }
    Ok(fields)
}

fn scope_of(address: &str) -> Option<Scope> {
    match kind_of(address)? {
        ArtifactKind::Plan => Some(Scope::Plan),
        ArtifactKind::Discussion => Some(Scope::Discussion),
        ArtifactKind::Phase => None,
    }
}

/// The scope of a store target: an item id, a plan or a discussion address.
pub fn scope_of_target(view: &View, target: &str) -> Option<Scope> {
    if view.items.contains_key(target) {
        Some(Scope::Item)
    } else {
        scope_of(target)
    }
}

/// The rendered artifact fields the view holds for `address`: status, claim facts when non-empty, and for a
/// plan each phase row's status.
pub fn artifact_fields(view: &View, address: &str) -> Fields {
    let mut fields = Fields::new();
    let Some(scope) = scope_of(address) else {
        return fields;
    };
    if let Some(a) = view.artifacts.get(address) {
        let mut put = |key: &str, value: Option<&str>| {
            if let Some(v) = value.filter(|v| !v.is_empty()) {
                fields.insert(key.to_string(), Field::Str(v.to_string()));
            }
        };
        put("status", a.status.as_deref());
        if let Some(claim) = &a.claim {
            put(holder_key(scope), Some(&claim.holder));
            put("host", Some(&claim.host));
            if scope == Scope::Plan {
                put("base", claim.base.as_deref());
            }
        }
    }
    if scope == Scope::Plan {
        let prefix = format!("{address}#phase-");
        for (key, a) in view.artifacts.range(prefix.clone()..) {
            let Some(id) = key.strip_prefix(&prefix) else {
                break;
            };
            if let Some(status) = &a.status {
                fields.insert(format!("{PHASE_PREFIX}{id}"), Field::Str(status.clone()));
            }
        }
    }
    fields
}

/// A plan's or discussion's file from the view: the frontmatter lines `status`, `lead`/`planner`, `host`,
/// `base` and the status column of the plan's phase table are set to the view's values; every other byte
/// stays. A value the file already carries is left as written; a fact the view does not hold leaves its line
/// alone. `unknown-item` for an address that is neither a plan nor a discussion.
pub fn render_artifact(view: &View, address: &str, text: &str) -> Result<String, Refusal> {
    let scope =
        scope_of(address).ok_or_else(|| Refusal::new(code::UNKNOWN_ITEM).with("id", address))?;
    let wanted = artifact_fields(view, address);
    let patched = patch_frontmatter(scope, &wanted, text);
    Ok(if scope == Scope::Plan {
        patch_phase_table(&wanted, &patched)
    } else {
        patched
    })
}

fn patch_frontmatter(scope: Scope, wanted: &Fields, text: &str) -> String {
    let Some(parts) = split(text) else {
        return text.to_string();
    };
    let present: Vec<Entry> = entries(parts.front);
    let mut front = parts.front.to_string();
    let mut inserts = String::new();
    // Back to front so earlier byte ranges stay valid.
    for key in keys_of(scope).iter().rev() {
        let Some(want @ Field::Str(_)) = wanted.get(*key) else {
            continue;
        };
        match present.iter().find(|e| e.key == *key) {
            Some(e) if &e.field == want => {}
            Some(e) => front.replace_range(e.start..e.end, &emit_entry(key, want)),
            None => inserts = emit_entry(key, want) + &inserts,
        }
    }
    front.push_str(&inserts);
    format!("{}{front}{}{}", parts.head, parts.close, parts.body)
}

fn patch_phase_table(wanted: &Fields, text: &str) -> String {
    let mut out = text.to_string();
    for row in phase_rows(text).into_iter().rev() {
        let Some(Field::Str(status)) = wanted.get(&format!("{PHASE_PREFIX}{}", row.id)) else {
            continue;
        };
        if *status == row.status {
            continue;
        }
        let cell = &text[row.cell.clone()];
        let lead = cell.len() - cell.trim_start().len();
        let trail = cell.len() - cell.trim_end().len();
        let replacement = if cell.trim().is_empty() {
            format!(" {status} ")
        } else {
            format!("{}{status}{}", &cell[..lead], &cell[cell.len() - trail..])
        };
        out.replace_range(row.cell, &replacement);
    }
    out
}

//! The lints of the knowledge registry: what `knowledge status` reports next to its counts. They read the folded
//! view and facts about the docs tree the caller gathered (what is committed, what is on disk, what each doc's
//! frontmatter claims), so they are pure. A finding names its lint by the id the doctor row once had.

use indexmap::IndexMap;
use serde::Serialize;
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

use super::resolve::{resolve_doc_path, Resolved};
use super::view::{Doc, Lifecycle, View};

/// A provisional doc untouched this long is reported, never refused.
const PROVISIONAL_MAX_AGE_MS: i64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Fail,
    Warn,
}

/// One lint that has something to say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub lint: &'static str,
    pub level: Level,
    pub items: Vec<String>,
}

/// A doc whose frontmatter declares it authoritative for a subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub path: String,
    pub authoritative_for: String,
}

/// What the lints need beyond the view.
pub struct Facts<'a> {
    /// Now, in milliseconds since the epoch.
    pub now_ms: i64,
    /// The most docs one topic holds (`docRegistry.topicMaxDocs`).
    pub topic_max_docs: usize,
    /// An event time as milliseconds since the epoch, or `None` when the text is no time.
    pub parse_time: &'a dyn Fn(&str) -> Option<i64>,
    /// Whether a path is committed at `HEAD`; `None` outside a repository, where the lint has nothing to judge.
    pub committed: Option<&'a dyn Fn(&str) -> bool>,
    /// Whether a project-relative path exists on disk.
    pub on_disk: &'a dyn Fn(&str) -> bool,
    /// The `authoritative_for` claims of the docs tree, in path order.
    pub claims: &'a [Claim],
    /// The docs whose frontmatter could not be read, each as `<path>: <reason>`.
    pub refused: &'a [String],
    /// The doc path of each capture that recorded one.
    pub capture_paths: &'a [String],
    /// The old path of each row of the migration inventory; empty when the project keeps none.
    pub inventory: &'a [String],
}

fn text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// An alias is a doc's old path, kept as a lookup key, so a file missing there is expected. Broken means
/// ambiguous: two docs that are not retired claim the same alias, or an alias is another doc's current path.
fn alias_broken(view: &View) -> Vec<String> {
    let docs: Vec<&Doc> = view
        .docs
        .values()
        .filter(|d| d.doc_lifecycle != Lifecycle::Retired)
        .collect();
    let mut owners: IndexMap<String, Vec<&str>> = IndexMap::new();
    for doc in &docs {
        for alias in &doc.aliases {
            owners.entry(text(alias)).or_default().push(&doc.doc_id);
        }
    }
    let mut current: IndexMap<&str, &str> = IndexMap::new();
    for doc in &docs {
        current.insert(&doc.current_path, &doc.doc_id);
    }
    owners
        .iter()
        .filter_map(|(alias, owners)| {
            if owners.len() > 1 {
                return Some(format!(
                    "{alias}: claimed by {} docs ({})",
                    owners.len(),
                    owners.join(", ")
                ));
            }
            let other = current.get(alias.as_str())?;
            (*other != owners[0]).then(|| {
                format!(
                    "{alias}: alias of {} but also the currentPath of {other}",
                    owners[0]
                )
            })
        })
        .collect()
}

/// The keys counted, in first-seen order, with how often each was seen.
fn counted<'a>(keys: impl Iterator<Item = String> + 'a) -> IndexMap<String, usize> {
    let mut counts = IndexMap::new();
    for key in keys {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

fn active_duplicates(view: &View) -> Vec<String> {
    counted(
        view.docs
            .values()
            .filter(|d| d.doc_lifecycle == Lifecycle::Active)
            .map(|d| format!("{}:{}", d.topic_id, d.role)),
    )
    .into_iter()
    .filter(|(_, count)| *count > 1)
    .map(|(slot, _)| slot)
    .collect()
}

/// A doc's current path is what every other reader trusts, so a live doc must be committed there.
fn current_path_missing(view: &View, facts: &Facts) -> Vec<String> {
    let Some(committed) = facts.committed else {
        return Vec::new();
    };
    view.docs
        .values()
        .filter(|d| d.doc_lifecycle.is_live() && !committed(&d.current_path))
        .map(|d| format!("{} ({})", d.doc_id, d.current_path))
        .collect()
}

/// A source that is itself a doc path (the old path a migration recorded); a capture id names no path.
fn looks_like_doc_path(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| s.starts_with("docs/") && s.ends_with(".md"))
}

fn source_unreachable(view: &View) -> Vec<String> {
    let mut unreachable = Vec::new();
    for doc in view.docs.values().filter(|d| d.doc_lifecycle.is_live()) {
        for source in doc
            .source_capture_ids
            .iter()
            .filter_map(looks_like_doc_path)
        {
            let own = source == doc.current_path
                || doc.aliases.iter().any(|a| a.as_str() == Some(source));
            let same_doc = matches!(
                resolve_doc_path(view, source),
                Some(Resolved::One(found)) if found.doc_id == doc.doc_id
            );
            if !own && !same_doc {
                unreachable.push(format!(
                    "{}: source '{source}' not reachable through its own current or alias paths",
                    doc.doc_id
                ));
            }
        }
    }
    unreachable
}

/// The subject of a claim with case, diacritics and punctuation folded away: an exact fold, not a search.
pub fn skeleton(subject: &str) -> String {
    let folded: String = subject
        .to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| if c == 'đ' { 'd' } else { c })
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                ' '
            }
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The docs that claim the same subject, each group as its paths joined by ` ~ `.
fn near_duplicates(claims: &[Claim]) -> Vec<String> {
    let mut groups: IndexMap<String, Vec<&str>> = IndexMap::new();
    for claim in claims
        .iter()
        .filter(|c| !c.authoritative_for.trim().is_empty())
    {
        groups
            .entry(skeleton(&claim.authoritative_for))
            .or_default()
            .push(&claim.path);
    }
    groups
        .into_values()
        .filter(|paths| paths.len() > 1)
        .map(|paths| paths.join(" ~ "))
        .collect()
}

fn provisional_aged(view: &View, facts: &Facts) -> Vec<String> {
    view.docs
        .values()
        .filter(|d| d.doc_lifecycle == Lifecycle::Provisional && !d.updated_at.is_empty())
        .filter_map(|d| match (facts.parse_time)(&d.updated_at) {
            None => Some(format!(
                "{} (updatedAt {} is not a time)",
                d.doc_id,
                Value::String(d.updated_at.clone())
            )),
            Some(updated) if facts.now_ms - updated > PROVISIONAL_MAX_AGE_MS => {
                Some(d.doc_id.clone())
            }
            Some(_) => None,
        })
        .collect()
}

fn topics_oversized(view: &View, max: usize) -> Vec<String> {
    view.topics
        .values()
        .filter_map(|topic| {
            let count = view
                .docs
                .values()
                .filter(|d| d.topic_id == topic.topic_id)
                .count();
            (count > max).then(|| format!("{} ({count} docs)", topic.topic_id))
        })
        .collect()
}

fn roles_underused(view: &View) -> Vec<String> {
    counted(view.docs.values().map(|d| d.role.clone()))
        .into_iter()
        .filter(|(_, count)| *count == 1)
        .map(|(role, _)| role)
        .collect()
}

/// Nothing a doc came from is lost: every capture's doc path resolves, every live doc names a source, and every
/// row of the migration inventory appears once and is still on disk or reachable through the registry.
fn source_conservation(view: &View, facts: &Facts) -> Vec<String> {
    let mut problems = Vec::new();
    let unresolvable = facts
        .capture_paths
        .iter()
        .filter(|path| resolve_doc_path(view, path).is_none())
        .count();
    if unresolvable > 0 {
        problems.push(format!(
            "{unresolvable} outcome source capture(s) unresolvable"
        ));
    }
    for doc in view.docs.values() {
        if doc.doc_lifecycle.is_live() && doc.source_capture_ids.is_empty() {
            problems.push(format!(
                "{}: target document has no source (empty sourceCaptureIds)",
                doc.doc_id
            ));
        }
    }
    let sources = counted(facts.inventory.iter().cloned());
    for (old_path, count) in &sources {
        if *count > 1 {
            problems.push(format!(
                "inventory source '{old_path}' appears {count} times, not exactly once"
            ));
        }
    }
    let lost: Vec<&str> = sources
        .keys()
        .filter(|old| !(facts.on_disk)(old) && resolve_doc_path(view, old).is_none())
        .map(String::as_str)
        .collect();
    if !lost.is_empty() {
        problems.push(format!(
            "{} inventory source(s) lost (neither on disk nor reachable through the registry): {}",
            lost.len(),
            lost.join(", ")
        ));
    }
    problems
}

/// Every lint that has something to say about `view`, in a fixed order. `doc-role-underused` and
/// `doc-provisional-aged` only inform; the others fail.
pub fn findings(view: &View, facts: &Facts) -> Vec<Finding> {
    use Level::{Fail, Warn};
    [
        ("doc-alias-broken", Fail, alias_broken(view)),
        ("doc-active-duplicate", Fail, active_duplicates(view)),
        (
            "doc-current-path-missing",
            Fail,
            current_path_missing(view, facts),
        ),
        ("doc-source-unreachable", Fail, source_unreachable(view)),
        ("doc-near-duplicate", Fail, near_duplicates(facts.claims)),
        ("doc-frontmatter-refused", Fail, facts.refused.to_vec()),
        ("doc-provisional-aged", Warn, provisional_aged(view, facts)),
        (
            "doc-topic-oversized",
            Fail,
            topics_oversized(view, facts.topic_max_docs),
        ),
        ("doc-role-underused", Warn, roles_underused(view)),
        (
            "doc-source-conservation",
            Fail,
            source_conservation(view, facts),
        ),
    ]
    .into_iter()
    .filter(|(_, _, items)| !items.is_empty())
    .map(|(lint, level, items)| Finding { lint, level, items })
    .collect()
}

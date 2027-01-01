//! Which registered doc a path names now: the reader every knowledge verb shares (`doc promote --doc-path`,
//! `knowledge attest`). A path resolves through a live doc's current path, then its aliases, then through the
//! history of a dead doc: its exact `supersededBy` chain, else the live docs of the active topics its own topic
//! was split or merged into (same role first). Pure: it reads the view and nothing else.

use std::collections::HashSet;

use super::view::{Doc, TopicStatus, View};

/// What a path resolves to: one doc, or every doc it could mean.
#[derive(Debug, Clone, PartialEq)]
pub enum Resolved<'a> {
    One(&'a Doc),
    Many(Vec<&'a Doc>),
}

impl<'a> Resolved<'a> {
    fn of(mut docs: Vec<&'a Doc>) -> Option<Self> {
        match docs.len() {
            0 => None,
            1 => Some(Resolved::One(docs.remove(0))),
            _ => Some(Resolved::Many(docs)),
        }
    }

    /// The doc ids, in the order the resolver found them.
    pub fn ids(&self) -> Vec<&'a str> {
        match self {
            Resolved::One(doc) => vec![doc.doc_id.as_str()],
            Resolved::Many(docs) => docs.iter().map(|d| d.doc_id.as_str()).collect(),
        }
    }
}

fn has_alias(doc: &Doc, path: &str) -> bool {
    doc.aliases.iter().any(|a| a.as_str() == Some(path))
}

/// A doc that is the authoritative occupant of its slot: neither retired nor superseded, under an active topic.
fn is_live(view: &View, doc: &Doc) -> bool {
    doc.doc_lifecycle.is_live()
        && view
            .topics
            .get(&doc.topic_id)
            .is_some_and(|t| t.status == TopicStatus::Active)
}

/// Whether topic `id` descends from `ancestor` through split or merge lineage. `visited` breaks a cycle.
fn leads_from(view: &View, id: &str, ancestor: &str, visited: &mut HashSet<String>) -> bool {
    if id == ancestor {
        return true;
    }
    if !visited.insert(id.to_owned()) {
        return false;
    }
    let Some(lineage) = view.topics.get(id).and_then(|t| t.lineage.as_ref()) else {
        return false;
    };
    if let Some(parent) = &lineage.split_from {
        if leads_from(view, parent, ancestor, visited) {
            return true;
        }
    }
    lineage
        .merged_from
        .iter()
        .flatten()
        .any(|m| leads_from(view, m, ancestor, visited))
}

/// The live end of a `supersededBy` chain starting at `id`, or `None` when the chain breaks or cycles.
fn superseded_by_chain<'a>(view: &'a View, id: &str) -> Option<&'a Doc> {
    let mut visited = HashSet::new();
    let mut next = id;
    loop {
        if !visited.insert(next.to_owned()) {
            return None;
        }
        let doc = view.docs.get(next)?;
        if is_live(view, doc) {
            return Some(doc);
        }
        next = doc.superseded_by.as_deref()?;
    }
}

/// The registered unit at `path`: the one doc the path resolves to, when `path` is its current path. This is what
/// `knowledge attest` accepts; an alias, an ambiguous path and an unknown one are not.
pub fn registered_unit<'a>(view: &'a View, path: &str) -> Option<&'a Doc> {
    match resolve_doc_path(view, path) {
        Some(Resolved::One(doc)) if doc.current_path == path => Some(doc),
        _ => None,
    }
}

/// The doc (or docs) `path` names in `view`; `None` when it names none.
pub fn resolve_doc_path<'a>(view: &'a View, path: &str) -> Option<Resolved<'a>> {
    if path.is_empty() {
        return None;
    }
    let docs = || view.docs.values();
    let current: Vec<&Doc> = docs()
        .filter(|d| d.current_path == path && is_live(view, d))
        .collect();
    if !current.is_empty() {
        return Resolved::of(current);
    }
    let aliased: Vec<&Doc> = docs()
        .filter(|d| has_alias(d, path) && is_live(view, d))
        .collect();
    if !aliased.is_empty() {
        return Resolved::of(aliased);
    }
    let mut found: Vec<&Doc> = Vec::new();
    let mut add = |doc: &'a Doc| {
        if !found.iter().any(|d| std::ptr::eq(*d, doc)) {
            found.push(doc);
        }
    };
    let active_topics: Vec<&str> = view
        .topics
        .values()
        .filter(|t| t.status == TopicStatus::Active)
        .map(|t| t.topic_id.as_str())
        .collect();
    for dead in docs().filter(|d| d.current_path == path || has_alias(d, path)) {
        if let Some(successor) = dead
            .superseded_by
            .as_deref()
            .and_then(|id| superseded_by_chain(view, id))
        {
            add(successor);
            continue;
        }
        for topic in &active_topics {
            if !leads_from(view, topic, &dead.topic_id, &mut HashSet::new()) {
                continue;
            }
            let in_topic =
                || docs().filter(move |d| d.topic_id == *topic && d.doc_lifecycle.is_live());
            let same_role: Vec<&Doc> = in_topic().filter(|d| d.role == dead.role).collect();
            if same_role.is_empty() {
                in_topic().for_each(&mut add);
            } else {
                same_role.into_iter().for_each(&mut add);
            }
        }
    }
    Resolved::of(found)
}

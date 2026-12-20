//! Candidate edges found by reading, never by judging: an id a row's text names, a directed phrase before an id
//! ("waits for p-x", "replaces p-x", "chờ p-x"), and, when one row is asked about, siblings of one parent with no
//! order between them. The query reads the view and the texts the host passes; it writes nothing and reads no file.

use std::collections::BTreeMap;

use super::is_resolved;
use crate::model::item::Item;
use crate::model::view::View;

/// One candidate edge, or (`relation` is `None`) a hint that two rows have no order between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub from: String,
    pub to: String,
    pub relation: Option<&'static str>,
    /// Whether the relation orders (a person or agent confirms such an edge; the machine only proposes it).
    pub blocking: bool,
    pub signal: &'static str,
    pub evidence: String,
}

/// Phrases that make the id after them a direction: the words before the id (filler dropped) and the relation.
const PHRASES: [(&[&str], &str); 11] = [
    (&["waits", "for"], "dependsOn"),
    (&["waiting", "for"], "dependsOn"),
    (&["blocked", "by"], "dependsOn"),
    (&["depends", "on"], "dependsOn"),
    (&["after"], "dependsOn"),
    (&["replaces"], "supersedes"),
    (&["supersedes"], "supersedes"),
    (&["chờ"], "dependsOn"),
    (&["sau"], "dependsOn"),
    (&["thay", "thế"], "supersedes"),
    (&["thay"], "supersedes"),
];
const FILLER: [&str; 5] = ["the", "row", "item", "backlog", "plan"];

/// Candidate edges from the open rows' texts. `only` limits the answer to the edges that start or end at that row
/// and adds its sibling hints. Edges the pair already holds (either direction, any relation, held or proposed) and
/// targets that are resolved are left out.
pub fn suggest(
    view: &View,
    texts: &BTreeMap<String, String>,
    only: Option<&str>,
) -> Vec<Suggestion> {
    let mut out: BTreeMap<(String, String), Suggestion> = BTreeMap::new();
    for (from, text) in texts {
        let Some(item) = view.items.get(from).filter(|i| !is_resolved(&i.status)) else {
            continue;
        };
        let open = |id: &str| view.items.get(id).is_some_and(|i| !is_resolved(&i.status));
        for Mention {
            to,
            relation,
            signal,
            evidence,
        } in mentions(text, from, &open)
        {
            if only.is_some_and(|o| o != from && o != to) || linked(view, item, &to) {
                continue;
            }
            let blocking = relation == Some("dependsOn");
            let entry = Suggestion {
                from: from.clone(),
                to: to.clone(),
                relation: Some(relation.unwrap_or("related")),
                blocking,
                signal,
                evidence,
            };
            // A directed phrase is the stronger reading of a pair a bare mention also names.
            let slot = out
                .entry((from.clone(), to))
                .or_insert_with(|| entry.clone());
            if blocking || entry.relation == Some("supersedes") {
                *slot = entry;
            }
        }
    }
    let mut rows: Vec<Suggestion> = out.into_values().collect();
    if let Some(id) = only {
        rows.extend(sibling_hints(view, id));
    }
    rows
}

/// A row id a text names, with the relation a directed phrase before it gives (`None` for a bare mention).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub to: String,
    pub relation: Option<&'static str>,
    pub signal: &'static str,
    pub evidence: String,
}

/// The ids `text` (the text of row `from`) names that `known` accepts, in reading order. The one reader of ids and
/// directed phrases: `suggest` calls it over the record, `backlog add` over the new row's text.
pub fn mentions(text: &str, from: &str, known: &dyn Fn(&str) -> bool) -> Vec<Mention> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .filter(|w| !w.is_empty() && !FILLER.contains(w))
        .collect();
    let mut found = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let id = word.trim_matches('-');
        if id == from || !known(id) {
            continue;
        }
        let directed = PHRASES
            .iter()
            .find(|(lead, _)| at >= lead.len() && words[at - lead.len()..at] == **lead);
        found.push(match directed {
            Some((lead, relation)) => Mention {
                to: id.to_string(),
                relation: Some(*relation),
                signal: "directed-phrase",
                evidence: format!("\"{} {id}\"", lead.join(" ")),
            },
            None => Mention {
                to: id.to_string(),
                relation: None,
                signal: "named-id",
                evidence: format!("names {id}"),
            },
        });
    }
    found
}

/// Whether the pair already has an edge in either direction, held or proposed.
fn linked(view: &View, from: &Item, to: &str) -> bool {
    let reaches = |a: &Item, b: &str| {
        let l = &a.links;
        l.depends_on
            .iter()
            .chain(&l.waits_for)
            .chain(&l.related)
            .any(|t| t == b)
            || [&l.parent, &l.merged_into, &l.supersedes, &l.discovered_from]
                .iter()
                .any(|t| t.as_deref() == Some(b))
            || l.proposed.iter().any(|p| p.to == b)
    };
    reaches(from, to) || view.items.get(to).is_some_and(|t| reaches(t, &from.id))
}

/// Open siblings of `id`'s parent with no edge between them: a hint, never an edge.
fn sibling_hints(view: &View, id: &str) -> Vec<Suggestion> {
    let Some(item) = view.items.get(id) else {
        return Vec::new();
    };
    let Some(parent) = item.links.parent.as_deref() else {
        return Vec::new();
    };
    view.items
        .values()
        .filter(|s| s.id != id && s.links.parent.as_deref() == Some(parent))
        .filter(|s| !is_resolved(&s.status) && !linked(view, item, &s.id))
        .map(|s| Suggestion {
            from: id.to_string(),
            to: s.id.clone(),
            relation: None,
            blocking: false,
            signal: "siblings-unordered",
            evidence: format!("both children of {parent}, no order between them"),
        })
        .collect()
}

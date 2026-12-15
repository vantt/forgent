//! The read-by-tag index of the end-user docs (`docs/enduser-docs-index.json`): one entry per doc under a Diataxis
//! quadrant directory, its alias directory, or `docs/knowledge/<topic>/` with a quadrant as its frontmatter `mode`.
//! An entry names the capture that produced the doc and the doc's old paths, both read from the project stream:
//! the registry's view, and the `work.outcome` events that recorded a capture's doc path.

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::Path;

use indexmap::IndexMap;
use serde::Serialize;
use serde_json::Value;

use super::resolve::resolve_doc_path;
use super::view::View;
use super::KnowledgeEvent;

/// The quadrants, by the directory name each has under `docs/`.
pub const QUADRANTS: [&str; 4] = ["tutorials", "how-to", "reference", "explanation"];

/// The one extra directory a quadrant is also read from; entries found there carry the quadrant's name.
pub const QUADRANT_DIR_ALIASES: &[(&str, &[&str])] = &[("explanation", &["decisions"])];

/// What a quadrant is for and who it is for: `(quadrant, purpose, audience)`.
pub const QUADRANT_META: [(&str, &str, &str); 4] = [
    (
        "tutorials",
        "Teach a newcomer to complete a first real task, learning by doing.",
        "A first-time user with no prior context on this system.",
    ),
    (
        "how-to",
        "Show the steps to accomplish one specific, already-understood goal.",
        "A user who already knows the system and wants a concrete recipe.",
    ),
    (
        "reference",
        "Describe the machinery accurately and completely for lookup.",
        "A user who needs precise facts about a specific field/command/API.",
    ),
    (
        "explanation",
        "Clarify why the system is shaped the way it is, and the tradeoffs behind it.",
        "A user seeking understanding of the design, not a task to complete.",
    ),
];

/// One doc found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocEntry {
    pub quadrant: String,
    pub doc_path: String,
    pub title: Option<String>,
}

/// One entry of the index, in the key order the file has always had.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub quadrant: String,
    pub purpose: Option<&'static str>,
    pub audience: Option<&'static str>,
    pub doc_path: String,
    pub title: Option<String>,
    pub source_capture_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<Value>,
}

/// Why the docs tree could not be enumerated.
#[derive(Debug)]
pub enum EnumerateError {
    Io(String),
    /// The docs whose frontmatter could not be read, each as `<path>: <reason>`: a doc is never dropped silently.
    Refused(Vec<String>),
}

impl std::fmt::Display for EnumerateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnumerateError::Io(detail) => f.write_str(detail),
            EnumerateError::Refused(lines) => {
                f.write_str("end-user doc frontmatter refused by the YAML door:")?;
                lines.iter().try_for_each(|line| write!(f, "\n  {line}"))
            }
        }
    }
}

/// The order JavaScript gives two strings, which the committed index is sorted in.
fn utf16_order(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// White space as the index has always read it: Unicode white space and the byte-order mark, not NEL.
fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The text of a doc's first level-one heading: a `#` at a line start, white space (which may run over line ends),
/// then the rest of that line, trimmed.
fn first_h1(content: &str) -> Option<String> {
    let mut line_start = true;
    for (at, c) in content.char_indices() {
        if line_start && c == '#' {
            let after = &content[at + 1..];
            let text = after.trim_start_matches(is_space);
            let spaces = &after[..after.len() - text.len()];
            if !spaces.is_empty() {
                if !text.is_empty() {
                    let line = text.split(is_line_end).next().unwrap_or("");
                    return Some(line.trim_matches(is_space).to_owned());
                }
                // Only white space is left: a title of spaces is one, a bare line end is none.
                if spaces.chars().skip(1).any(|c| !is_line_end(c)) {
                    return Some(String::new());
                }
            }
        }
        line_start = is_line_end(c);
    }
    None
}

fn markdown_files(dir: &Path) -> io::Result<Vec<(String, String)>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_file() && name.ends_with(".md") {
            let content = String::from_utf8_lossy(&fs::read(entry.path())?).into_owned();
            files.push((name, content));
        }
    }
    Ok(files)
}

/// Reads the frontmatter `mode` of a doc from its content and its path: the mode when the block names one, or the
/// reason the block cannot be read.
pub type ModeOf<'a> = dyn Fn(&str, &str) -> Result<Option<String>, String> + 'a;

/// Every end-user doc under `root`, sorted by quadrant then path. `mode_of` reads the `mode` of each
/// `docs/knowledge` doc. A missing directory holds no docs.
pub fn enumerate(root: &Path, mode_of: &ModeOf) -> Result<Vec<DocEntry>, EnumerateError> {
    let io = |dir: &Path| {
        let dir = dir.display().to_string();
        move |e: io::Error| EnumerateError::Io(format!("cannot read {dir}: {e}"))
    };
    let docs = root.join("docs");
    let mut entries = Vec::new();
    for quadrant in QUADRANTS {
        let aliases = QUADRANT_DIR_ALIASES
            .iter()
            .find(|(q, _)| *q == quadrant)
            .map_or(&[][..], |(_, dirs)| dirs);
        for dir in std::iter::once(&quadrant).chain(aliases) {
            for (name, content) in markdown_files(&docs.join(dir)).map_err(io(&docs.join(dir)))? {
                entries.push(DocEntry {
                    quadrant: quadrant.to_owned(),
                    doc_path: format!("docs/{dir}/{name}"),
                    title: first_h1(&content),
                });
            }
        }
    }
    let knowledge = docs.join("knowledge");
    let mut refused = Vec::new();
    let topics = match fs::read_dir(&knowledge) {
        Ok(topics) => topics.collect::<io::Result<Vec<_>>>(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
    .map_err(io(&knowledge))?;
    for topic in topics {
        if !topic.file_type().map_err(io(&topic.path()))?.is_dir() {
            continue;
        }
        let topic_name = topic.file_name().to_string_lossy().into_owned();
        for (name, content) in markdown_files(&topic.path()).map_err(io(&topic.path()))? {
            let doc_path = format!("docs/knowledge/{topic_name}/{name}");
            let mode = match mode_of(&content, &doc_path) {
                Ok(mode) => mode,
                Err(reason) => {
                    refused.push(format!("{doc_path}: {reason}"));
                    continue;
                }
            };
            let quadrant = match mode.as_deref() {
                Some("tutorial") => "tutorials",
                Some(mode) if QUADRANTS.contains(&mode) => mode,
                _ => continue,
            };
            entries.push(DocEntry {
                quadrant: quadrant.to_owned(),
                doc_path,
                title: first_h1(&content),
            });
        }
    }
    if !refused.is_empty() {
        refused.sort();
        return Err(EnumerateError::Refused(refused));
    }
    entries.sort_by(|a, b| {
        utf16_order(&a.quadrant, &b.quadrant).then_with(|| utf16_order(&a.doc_path, &b.doc_path))
    });
    Ok(entries)
}

/// The captures of the stream that recorded a doc path, as `(capture id, doc path)` in the order each capture was
/// first seen. A capture's later event restates its fields, so its last recorded path is the one kept.
pub fn captures(events: &[KnowledgeEvent]) -> Vec<(String, String)> {
    let mut paths: IndexMap<String, Value> = IndexMap::new();
    for event in events.iter().filter(|e| e.event_type == "work.outcome") {
        let Some(id) = event.payload["id"].as_str() else {
            continue;
        };
        let recorded = paths.entry(id.to_owned()).or_insert(Value::Null);
        if let Some(path) = event.payload.get("docPath") {
            *recorded = path.clone();
        }
    }
    paths
        .into_iter()
        .filter_map(|(id, path)| match path {
            Value::String(path) if !path.is_empty() => Some((id, path)),
            _ => None,
        })
        .collect()
}

/// The ids of the docs `path` names in the registry.
fn doc_ids<'a>(view: &'a View, path: &str) -> Vec<&'a str> {
    resolve_doc_path(view, path).map_or_else(Vec::new, |found| found.ids())
}

/// The index: one entry per doc path, with the first capture whose doc path is the doc's own or resolves to the
/// same registered doc, and the old paths of the one doc the path names.
pub fn build(docs: &[DocEntry], captures: &[(String, String)], view: &View) -> Vec<Entry> {
    let capture_docs: Vec<Vec<&str>> = captures
        .iter()
        .map(|(_, path)| doc_ids(view, path))
        .collect();
    let mut seen = std::collections::HashSet::new();
    let mut entries = Vec::new();
    for doc in docs {
        if !seen.insert(doc.doc_path.as_str()) {
            continue;
        }
        let meta = QUADRANT_META.iter().find(|(q, _, _)| *q == doc.quadrant);
        let named = resolve_doc_path(view, &doc.doc_path);
        let targets = named.as_ref().map_or_else(Vec::new, |found| found.ids());
        let source = captures
            .iter()
            .zip(&capture_docs)
            .find(|((_, path), ids)| {
                *path == doc.doc_path || ids.iter().any(|id| targets.contains(id))
            })
            .map(|((id, _), _)| id.clone());
        let aliases = match named {
            Some(super::resolve::Resolved::One(found)) => found.aliases.clone(),
            _ => Vec::new(),
        };
        entries.push(Entry {
            quadrant: doc.quadrant.clone(),
            purpose: meta.map(|(_, purpose, _)| *purpose),
            audience: meta.map(|(_, _, audience)| *audience),
            doc_path: doc.doc_path.clone(),
            title: doc.title.clone(),
            source_capture_id: source,
            aliases,
        });
    }
    entries
}

/// The index file's text: the entries as indented JSON and a final line break.
pub fn render(entries: &[Entry]) -> String {
    let mut text = serde_json::to_string_pretty(entries).unwrap_or_else(|_| "[]".to_owned());
    text.push('\n');
    text
}

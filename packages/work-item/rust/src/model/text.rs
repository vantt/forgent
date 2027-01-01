//! The text of a row as facts: its three sections, how an old file body splits into them, and the text fold.
//!
//! The text fold is separate from the view fold, which holds no text. It keeps one [`TextRow`] per item with a
//! version chain of its own that moves exactly as the view's does, so a section change wins or loses in both alike.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::artifact::kind_of;
use super::event::{Event, FactsSet};

/// One section of a row's text, in the order a body carries them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    Why,
    DoneWhen,
    Notes,
}

impl Section {
    pub const ALL: [Section; 3] = [Section::Why, Section::DoneWhen, Section::Notes];

    /// The heading of the section in a body.
    pub fn title(self) -> &'static str {
        match self {
            Section::Why => "Why",
            Section::DoneWhen => "Done when",
            Section::Notes => "Notes",
        }
    }
}

/// The text a new row is created with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedText {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, rename = "doneWhen", skip_serializing_if = "Option::is_none")]
    pub done_when: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// A whole section written anew, with the text the writer replaced (empty when the section held none).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionChange {
    pub now: String,
    pub was: String,
    /// On a notes change only: the keys of the appended notes the writer saw ([`TextRow::note_keys`]), which `now`
    /// stands for. A note not named here stays after `now`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen: Vec<String>,
}

/// Lines of `text` with whether each is inside a fenced block (the fence lines count as inside).
fn lines_with_fence(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut open: Option<(char, usize)> = None;
    text.lines().map(move |line| {
        let bare = line.trim_start_matches(' ');
        let mark = bare.chars().next().filter(|c| matches!(c, '`' | '~'));
        let run = mark.map_or(0, |m| bare.chars().take_while(|c| *c == m).count());
        let fence = (line.len() - bare.len() <= 3 && run >= 3)
            .then_some(mark)
            .flatten();
        match (open, fence) {
            (None, Some(mark)) => {
                // A backtick fence has no backtick after its run: that line is inline code.
                if mark == '`' && bare[run..].contains('`') {
                    return (line, false);
                }
                open = Some((mark, run));
                (line, true)
            }
            (Some((mark, length)), Some(closing))
                if closing == mark && run >= length && bare[run..].trim().is_empty() =>
            {
                open = None;
                (line, true)
            }
            (state, _) => (line, state.is_some()),
        }
    })
}

/// `text` with every `# ` at a line start outside a fenced block lowered to `## `, and how many lines were lowered.
/// A section's text holds no line that would read as a section heading.
pub fn lower_headings(text: &str) -> (String, usize) {
    let mut lowered = 0;
    let mut out = String::with_capacity(text.len());
    for (at, (line, fenced)) in lines_with_fence(text).enumerate() {
        if at > 0 {
            out.push('\n');
        }
        if !fenced && line.starts_with("# ") {
            lowered += 1;
            out.push('#');
        }
        out.push_str(line);
    }
    if text.ends_with('\n') {
        out.push('\n');
    }
    (out, lowered)
}

/// `text` without the blank lines before and after it.
fn trim_blank(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let first = lines.iter().position(|l| !l.trim().is_empty());
    let last = lines.iter().rposition(|l| !l.trim().is_empty());
    match (first, last) {
        (Some(first), Some(last)) => lines[first..=last].join("\n"),
        _ => String::new(),
    }
}

/// What a section holds for `text` as a writer gave it: no `# ` heading outside a fence and no blank line around.
pub fn section_text(text: &str) -> String {
    trim_blank(&lower_headings(text).0)
}

/// Whether `text` opens a fenced block it never closes, which would take the headings after it into the block.
pub fn unclosed_fence(text: &str) -> bool {
    lines_with_fence(&format!("{text}\n."))
        .last()
        .is_some_and(|(_, fenced)| fenced)
}

/// The lines of a body as two bodies are compared: every `# ` outside a fence that is not one of the three
/// headings in their order reads as `## `, and blank lines beside a section heading or at either end are dropped.
fn compared_lines(body: &str) -> Vec<String> {
    let mut lines: Vec<(String, bool)> = Vec::new();
    let mut current: Option<usize> = None;
    for (line, fenced) in lines_with_fence(body) {
        let heading = (!fenced)
            .then(|| line.strip_prefix("# "))
            .flatten()
            .and_then(|title| {
                Section::ALL
                    .iter()
                    .position(|s| s.title() == title.trim_end())
            })
            .filter(|at| current.is_none_or(|current| *at > current));
        lines.push(match heading {
            Some(at) => {
                current = Some(at);
                (line.trim_end().to_owned(), true)
            }
            None if !fenced && line.starts_with("# ") => (format!("#{line}"), false),
            None => (line.to_owned(), false),
        });
    }
    let blank = |line: &(String, bool)| line.0.trim().is_empty();
    let mut kept = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        if !blank(&lines[at]) {
            kept.push(lines[at].0.clone());
            at += 1;
            continue;
        }
        let end = at + lines[at..].iter().take_while(|l| blank(l)).count();
        let at_edge = at == 0 || end == lines.len() || lines[at - 1].1 || lines[end].1;
        if !at_edge {
            kept.extend(lines[at..end].iter().map(|l| l.0.clone()));
        }
        at = end;
    }
    kept
}

/// The first line of the file body `body` that the record's `text` does not give back; `None` when the two read the
/// same, `# ` lowered to `## ` being the one accepted difference.
pub fn first_difference(body: &str, text: &CreatedText) -> Option<String> {
    let (file, record) = (compared_lines(body), compared_lines(&join_body(text)));
    let at = (0..file.len().max(record.len())).find(|at| file.get(*at) != record.get(*at))?;
    Some(
        file.get(at)
            .or_else(|| record.get(at))
            .cloned()
            .unwrap_or_default(),
    )
}

/// The sections an old file body holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Split {
    pub text: CreatedText,
    /// Headings that are none of the three and were lowered to `## `.
    pub lowered: usize,
}

/// Splits a file body at its `# Why`, `# Done when` and `# Notes` headings. Any other `# ` heading, and a repeated or
/// out-of-order one of the three, stays where it is as `## ` in the section before it, so the order of the text never
/// changes. Text before the first heading opens the why.
pub fn split_body(body: &str) -> Split {
    let mut parts: [Option<Vec<&str>>; 3] = Default::default();
    let mut before = Vec::new();
    let mut current: Option<usize> = None;
    for (line, fenced) in lines_with_fence(body) {
        let heading = (!fenced)
            .then(|| line.strip_prefix("# "))
            .flatten()
            .and_then(|title| {
                Section::ALL
                    .iter()
                    .position(|s| s.title() == title.trim_end())
            })
            .filter(|at| current.is_none_or(|current| *at > current));
        match (heading, current) {
            (Some(at), _) => {
                current = Some(at);
                parts[at] = Some(Vec::new());
            }
            (None, Some(at)) => parts[at].get_or_insert_default().push(line),
            (None, None) => before.push(line),
        }
    }
    if before.iter().any(|l| !l.trim().is_empty()) {
        let why = parts[0].get_or_insert_default();
        before.append(why);
        *why = before;
    }
    let mut lowered = 0;
    let [why, done_when, notes] = parts.map(|part| {
        part.map(|lines| {
            let (text, count) = lower_headings(&lines.join("\n"));
            lowered += count;
            trim_blank(&text)
        })
    });
    Split {
        text: CreatedText {
            why,
            done_when,
            notes,
        },
        lowered,
    }
}

/// The body the sections stand for; a section that is not set has no heading.
pub fn join_body(text: &CreatedText) -> String {
    [&text.why, &text.done_when, &text.notes]
        .into_iter()
        .zip(Section::ALL)
        .filter_map(|(part, section)| {
            let part = part.as_deref()?;
            let title = section.title();
            Some(if part.is_empty() {
                format!("\n# {title}\n")
            } else {
                format!("\n# {title}\n\n{part}\n")
            })
        })
        .collect()
}

/// One appended note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub text: String,
    pub writer: String,
    pub at: String,
    /// The idempotency key of its append: what tells it from a note with the same text.
    pub key: String,
}

/// A section change that lost to another write of the row: kept so it can be read and written again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotApplied {
    pub section: Section,
    pub now: String,
    pub writer: String,
    pub machine: String,
    pub at: String,
    pub key: String,
}

/// The text of one item and the version chain it is judged on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextRow {
    /// Whether the item exists, so an edit of it moves the version.
    pub held: bool,
    pub version: String,
    /// Keys of the events in the version chain.
    pub keys: BTreeSet<String>,
    /// Keys of the appends and copies, which are outside the chain.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub appended_keys: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_when: Option<String>,
    /// The notes as last written whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The notes appended since, in the store's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub appended: Vec<Note>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_applied: Vec<NotApplied>,
}

impl TextRow {
    /// The notes as they read: the whole text, then every note appended since.
    pub fn all_notes(&self) -> Option<String> {
        if self.appended.is_empty() {
            return self.notes.clone();
        }
        let parts: Vec<&str> = self
            .notes
            .as_deref()
            .into_iter()
            .chain(self.appended.iter().map(|n| n.text.as_str()))
            .filter(|part| !part.is_empty())
            .collect();
        Some(parts.join("\n\n"))
    }

    pub fn section(&self, section: Section) -> Option<String> {
        match section {
            Section::Why => self.why.clone(),
            Section::DoneWhen => self.done_when.clone(),
            Section::Notes => self.all_notes(),
        }
    }

    /// The three sections as they read.
    pub fn text(&self) -> CreatedText {
        CreatedText {
            why: self.why.clone(),
            done_when: self.done_when.clone(),
            notes: self.all_notes(),
        }
    }

    /// The keys a rewrite of the notes must name in [`SectionChange::seen`]: those of the appended notes its writer
    /// reads in this row, and so writes into the new text.
    pub fn note_keys(&self) -> Vec<String> {
        self.appended.iter().map(|n| n.key.clone()).collect()
    }

    /// Whether the record holds any section of the row's text: a row with none has not been copied.
    pub fn has_text(&self) -> bool {
        self.why.is_some() || self.done_when.is_some() || self.notes.is_some()
    }

    fn append(&mut self, e: &FactsSet) {
        if let Some(note) = &e.note_append {
            self.appended.push(Note {
                text: trim_blank(note),
                writer: e.envelope.writer.handle.clone(),
                at: e.envelope.at.clone(),
                key: e.envelope.idempotency_key.clone(),
            });
        }
    }

    /// Writes notes whole. Only the appended notes the writer names as seen give way to the new text; any other stays
    /// after it, so a writer that names none repeats a note and never loses one.
    fn write_notes(&mut self, change: &SectionChange) {
        self.appended
            .retain(|note| !change.seen.contains(&note.key));
        self.notes = Some(change.now.clone());
    }

    fn write(&mut self, section: Section, change: &SectionChange) {
        match section {
            Section::Why => self.why = Some(change.now.clone()),
            Section::DoneWhen => self.done_when = Some(change.now.clone()),
            Section::Notes => self.write_notes(change),
        }
    }

    fn keep_lost(&mut self, event: &Event) {
        let Event::FactsSet(e) = event else {
            return;
        };
        for (section, change) in e.text.iter().flatten() {
            let key = &e.envelope.idempotency_key;
            if !self
                .not_applied
                .iter()
                .any(|lost| lost.key == *key && lost.section == *section)
            {
                self.not_applied.push(NotApplied {
                    section: *section,
                    now: change.now.clone(),
                    writer: e.envelope.writer.handle.clone(),
                    machine: e.envelope.writer.machine.clone(),
                    at: e.envelope.at.clone(),
                    key: key.clone(),
                });
            }
        }
    }

    /// Applies one event of this row's item, in the store's order. Answers whether it was taken into the chain or
    /// appended; a section change that was not is kept as not applied.
    pub fn apply(&mut self, event: &Event) -> bool {
        let envelope = event.envelope();
        let key = &envelope.idempotency_key;
        if event.is_append() {
            if self.keys.contains(key) || !self.appended_keys.insert(key.clone()) {
                return false;
            }
            if let Event::FactsSet(e) = event {
                if let Some(text) = e.text.as_ref().filter(|_| e.copied && !self.has_text()) {
                    for (section, change) in text {
                        self.write(*section, change);
                    }
                }
                self.append(e);
            }
            return true;
        }
        if self.keys.contains(key) {
            return false;
        }
        let touched = envelope.base_version == self.version
            && match event {
                Event::Created(_) => !self.held,
                Event::Imported(_) => true,
                _ => self.held,
            };
        if !touched {
            self.keep_lost(event);
            return false;
        }
        self.held = true;
        self.version.clone_from(key);
        self.keys.insert(key.clone());
        match event {
            Event::Created(e) => {
                if let Some(text) = &e.text {
                    self.why.clone_from(&text.why);
                    self.done_when.clone_from(&text.done_when);
                    self.notes.clone_from(&text.notes);
                }
            }
            Event::FactsSet(e) => {
                for (section, change) in e.text.iter().flatten() {
                    self.write(*section, change);
                }
                self.append(e);
            }
            _ => {}
        }
        true
    }
}

/// The item whose text row `event` belongs to; `None` for an event of a plan or a discussion.
pub fn item_of(event: &Event) -> Option<&str> {
    match event {
        Event::ArtifactStatusSet(_)
        | Event::ArtifactClaimSet(_)
        | Event::ArtifactClaimReleased(_)
        | Event::ArtifactHostSet(_) => None,
        Event::Imported(e) => kind_of(&e.target).is_none().then_some(e.target.as_str()),
        other => Some(other.target()),
    }
}

/// Every item's text row, folded from zero.
pub fn fold_text<'a>(events: impl IntoIterator<Item = &'a Event>) -> BTreeMap<String, TextRow> {
    let mut rows: BTreeMap<String, TextRow> = BTreeMap::new();
    for event in events {
        if let Some(id) = item_of(event) {
            rows.entry(id.to_owned()).or_default().apply(event);
        }
    }
    rows
}

/// A text a section held before a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PastText {
    pub was: String,
    pub writer: String,
    pub at: String,
}

/// The previous texts of one section of an item, oldest first: what each applied change replaced, who and when.
pub fn history<'a>(
    events: impl IntoIterator<Item = &'a Event>,
    id: &str,
    section: Section,
) -> Vec<PastText> {
    let mut row = TextRow::default();
    let mut past = Vec::new();
    for event in events {
        if item_of(event) != Some(id) || !row.apply(event) || event.is_append() {
            continue;
        }
        if let Event::FactsSet(e) = event {
            if let Some(change) = e.text.as_ref().and_then(|t| t.get(&section)) {
                past.push(PastText {
                    was: change.was.clone(),
                    writer: e.envelope.writer.handle.clone(),
                    at: e.envelope.at.clone(),
                });
            }
        }
    }
    past
}

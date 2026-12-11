//! The outside-text scan: instruction text that another tool wrote into a file an agent CLI reads whole, found,
//! cut at the tool's own boundaries and described, without writing anything.
//!
//! Rules and data: `docs/platform/packaging-distribution/spec.md` section 9.1, with
//! `contracts/instruction-readers.v1.json` (which files each CLI reads) and `contracts/outside-tools.v1.json`
//! (thin per-tool rows). This module is pure: file contents come through the [`Port`], nothing is written and no
//! process is spawned. `capture` (a later phase) is the only writer and uses [`strip`] to cut spans.

use crate::skill_stamp::cut_frontmatter;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

const READERS_JSON: &str = include_str!("../../contracts/instruction-readers.v1.json");
const TOOLS_JSON: &str = include_str!("../../contracts/outside-tools.v1.json");
const SKILL_STAMP_JSON: &str = include_str!("../../contracts/skill-stamp.v1.json");

// ---------------------------------------------------------------------------------------------------------
// Data rows
// ---------------------------------------------------------------------------------------------------------

/// One row of `instruction-readers.v1.json`: a file or folder an agent CLI reads whole.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderEntry {
    pub path: String,
    pub kind: String,
    pub scope: String,
    pub walk: String,
    #[serde(default)]
    pub stop_at: Option<String>,
    #[serde(default)]
    pub one_of_group: Option<String>,
    #[serde(default)]
    pub default: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct CliReaders {
    files: Vec<ReaderEntry>,
}

/// Which files each agent CLI reads whole.
#[derive(Debug, Clone, Deserialize)]
pub struct Readers {
    cli: BTreeMap<String, CliReaders>,
}

impl Readers {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// The rows this build ships.
    pub fn builtin() -> Self {
        Self::parse(READERS_JSON).expect("instruction-readers.v1.json parses")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ToolFiles {
    pub folder: String,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubBoundaries {
    pub heading_level: usize,
    #[serde(default)]
    pub outside_code_fences: bool,
    pub heading_units: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VolatileLine {
    pub pattern: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rewrite {
    pub from: String,
    pub to: String,
}

/// One row of `outside-tools.v1.json` (the fields the scan reads).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub id: String,
    pub marker_names: Vec<String>,
    #[serde(default)]
    pub files: Option<ToolFiles>,
    #[serde(default)]
    pub sub_boundaries: Option<SubBoundaries>,
    #[serde(default)]
    pub volatile_lines: Vec<VolatileLine>,
    #[serde(default)]
    pub equivalent_rewrites: Vec<Rewrite>,
}

/// The known-tool rows.
#[derive(Debug, Clone, Deserialize)]
pub struct Tools {
    tools: Vec<Tool>,
}

impl Tools {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// The rows this build ships.
    pub fn builtin() -> Self {
        Self::parse(TOOLS_JSON).expect("outside-tools.v1.json parses")
    }

    fn by_marker(&self, name: &str) -> Option<&Tool> {
        self.tools
            .iter()
            .find(|t| t.marker_names.iter().any(|m| m.eq_ignore_ascii_case(name)))
    }

    fn by_file(&self, folder: &str, stem: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| {
            t.files
                .as_ref()
                .is_some_and(|f| f.folder == folder && f.names.iter().any(|n| n == stem))
        })
    }
}

// ---------------------------------------------------------------------------------------------------------
// Read port
// ---------------------------------------------------------------------------------------------------------

/// What `lstat` says about one path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Dir,
    Symlink,
    Other,
}

/// The only way the scan touches files: `kind` is an `lstat` (never follows a link; `None` when absent).
pub trait Port {
    fn kind(&self, path: &Path) -> io::Result<Option<Kind>>;
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// File names (not paths) directly inside a directory.
    fn list(&self, path: &Path) -> io::Result<Vec<String>>;
}

/// The real file system.
pub struct FsPort;

impl Port for FsPort {
    fn kind(&self, path: &Path) -> io::Result<Option<Kind>> {
        match std::fs::symlink_metadata(path) {
            Ok(m) => {
                let t = m.file_type();
                Ok(Some(if t.is_symlink() {
                    Kind::Symlink
                } else if t.is_dir() {
                    Kind::Dir
                } else if t.is_file() {
                    Kind::File
                } else {
                    Kind::Other
                }))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn list(&self, path: &Path) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(path)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        Ok(names)
    }
}

// ---------------------------------------------------------------------------------------------------------
// Result types
// ---------------------------------------------------------------------------------------------------------

/// A byte range of one file's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

/// Where one unit's bytes were read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Project-relative with `/`, or absolute for ancestor and global files.
    pub path: String,
    /// The unit's own bytes in the file.
    pub span: Span,
    /// What a cut removes: the whole marker block (all units of one block share it); the whole file for a file unit.
    pub block: Span,
    /// Start-marker lines byte-identical to this block's start, left unpaired by a double write; removed with it.
    pub duplicate_starts: Vec<Span>,
    /// sha256 hex of the whole file as scanned (the guard `strip` compares).
    pub file_digest: String,
}

impl Source {
    /// Every span a capture hands to [`strip`] for this source.
    pub fn cut_spans(&self) -> Vec<Span> {
        let mut spans = vec![self.block];
        spans.extend(self.duplicate_starts.iter().copied());
        spans
    }
}

/// One unit of outside text. The same digest read from two files is one unit with two sources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub tool: String,
    pub name: String,
    /// sha256 hex of the comparison form (canonical, volatile lines removed, equivalent rewrites applied).
    pub digest: String,
    /// Canonical form of the first source read; held whole, volatile lines included.
    pub bytes: String,
    /// Lines the digest ignored, from the first source.
    pub digest_skipped: Vec<String>,
    pub sources: Vec<Source>,
}

/// A unit found in an ancestor or global file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRef {
    pub tool: String,
    pub name: String,
    pub digest: String,
}

/// Outside bytes in a file above the project or in the account folder: read by a CLI, never selectable or movable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unselectable {
    pub path: String,
    pub clis: Vec<String>,
    pub scope: String,
    pub bytes: u64,
    pub units: Vec<UnitRef>,
}

/// Unmarked text of a project file: the project's own, never moved, only compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectText {
    pub path: String,
    pub digest: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    Unreadable,
    UnpairedStart,
    UnpairedEnd,
    Symlink,
    OutsideRoot,
    SluggedName,
    BadPattern,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub path: String,
    pub kind: ProblemKind,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    pub units: Vec<Unit>,
    pub unselectable: Vec<Unselectable>,
    pub project_text: Vec<ProjectText>,
    pub problems: Vec<Problem>,
}

/// Folders above the project and the account folder, as the caller found them.
#[derive(Debug, Clone, Default)]
pub struct Ancestors {
    /// Folders above the project root, nearest first.
    pub folders: Vec<PathBuf>,
    /// The repository root, when known: a row that stops there reads no folder above it.
    pub repository_root: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub codex_home: Option<PathBuf>,
}

/// `strip` refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StripError {
    /// The text is not the file the scan read; its spans are stale and nothing was cut.
    FileChanged { scanned: String, now: String },
    /// A span lies outside the text or inside a character.
    BadSpan(Span),
}

// ---------------------------------------------------------------------------------------------------------
// Small leaves
// ---------------------------------------------------------------------------------------------------------

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// sha256 hex of a file's whole text: the digest `strip` is guarded by.
pub fn file_digest(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

/// A tool or unit name as a path-safe slug (`^[a-z0-9][a-z0-9._-]{0,63}$`); anything else becomes a
/// digest-derived slug. The flag is true when the name needed one.
fn slug(raw: &str) -> (String, bool) {
    let lower = raw.to_lowercase();
    let mut chars = lower.chars();
    let ok = lower.len() <= 64
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'));
    if ok {
        (lower, false)
    } else {
        (
            format!("x-{}", &hex(&Sha256::digest(raw.as_bytes()))[..12]),
            true,
        )
    }
}

/// Trailing blank lines trimmed, one final newline (empty text stays empty).
fn canonical(text: &str) -> String {
    let trimmed = text.trim_end();
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}

/// The comparison form of a unit's text and the lines its digest skipped.
fn comparison(
    text: &str,
    tool: Option<&Tool>,
    problems: &mut Vec<Problem>,
    shown: &str,
) -> (String, Vec<String>) {
    let mut skipped = Vec::new();
    let mut kept = String::new();
    let patterns: Vec<&str> = tool
        .map(|t| {
            t.volatile_lines
                .iter()
                .map(|v| v.pattern.as_str())
                .collect()
        })
        .unwrap_or_default();
    let mut bad: BTreeSet<&str> = BTreeSet::new();
    for line in canonical(text).split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        let mut volatile = false;
        for pattern in &patterns {
            match line_matches(pattern, bare) {
                Some(true) => volatile = true,
                Some(false) => {}
                None => {
                    bad.insert(pattern);
                }
            }
        }
        if volatile {
            skipped.push(bare.to_string());
        } else {
            kept.push_str(line);
        }
    }
    for pattern in bad {
        problems.push(Problem {
            path: shown.to_string(),
            kind: ProblemKind::BadPattern,
            detail: pattern.to_string(),
        });
    }
    if let Some(tool) = tool {
        for rewrite in &tool.equivalent_rewrites {
            kept = kept.replace(&rewrite.from, &rewrite.to);
        }
    }
    (hex(&Sha256::digest(canonical(&kept).as_bytes())), skipped)
}

// ---------------------------------------------------------------------------------------------------------
// Volatile-line patterns
// ---------------------------------------------------------------------------------------------------------
//
// The contract writes volatile lines as regular expressions. This crate has no regex dependency, so the
// subset the rows use is matched here: `^ $ .`, literals, escapes (`\d \s \w` and escaped punctuation),
// `[...]` classes with ranges, and `+ * ?` after one atom. Anything else (groups, alternation, counted
// repeats) makes the pattern unsupported: it is reported as a `BadPattern` problem and removes nothing.

#[derive(Debug, Clone)]
enum Atom {
    Any,
    Lit(char),
    Class(Vec<(char, char)>, bool),
}

impl Atom {
    fn is(&self, c: char) -> bool {
        match self {
            Atom::Any => true,
            Atom::Lit(l) => *l == c,
            Atom::Class(ranges, negate) => {
                ranges.iter().any(|(a, b)| *a <= c && c <= *b) != *negate
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Rep {
    One,
    Plus,
    Star,
    Opt,
}

fn class_escape(c: char) -> Option<Atom> {
    match c {
        'd' => Some(Atom::Class(vec![('0', '9')], false)),
        's' => Some(Atom::Class(vec![(' ', ' '), ('\t', '\t')], false)),
        'w' => Some(Atom::Class(
            vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')],
            false,
        )),
        _ => None,
    }
}

struct Compiled {
    head: bool,
    tail: bool,
    nodes: Vec<(Atom, Rep)>,
}

fn compile(pattern: &str) -> Option<Compiled> {
    let mut chars: Vec<char> = pattern.chars().collect();
    let head = chars.first() == Some(&'^');
    if head {
        chars.remove(0);
    }
    let tail = chars.last() == Some(&'$') && chars.len() >= 2 && chars[chars.len() - 2] != '\\'
        || chars == ['$'];
    if tail {
        chars.pop();
    }
    let mut nodes: Vec<(Atom, Rep)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let atom = match chars[i] {
            '\\' => {
                i += 1;
                let c = *chars.get(i)?;
                class_escape(c).unwrap_or(Atom::Lit(c))
            }
            '.' => Atom::Any,
            '[' => {
                let mut j = i + 1;
                let negate = chars.get(j) == Some(&'^');
                if negate {
                    j += 1;
                }
                let mut ranges = Vec::new();
                while *chars.get(j)? != ']' {
                    let a = chars[j];
                    if chars.get(j + 1) == Some(&'-') && chars.get(j + 2).is_some_and(|c| *c != ']')
                    {
                        ranges.push((a, chars[j + 2]));
                        j += 3;
                    } else {
                        ranges.push((a, a));
                        j += 1;
                    }
                }
                i = j;
                Atom::Class(ranges, negate)
            }
            '(' | ')' | '|' | '{' | '}' | '^' | '$' | '+' | '*' | '?' => return None,
            c => Atom::Lit(c),
        };
        i += 1;
        let rep = match chars.get(i) {
            Some('+') => Rep::Plus,
            Some('*') => Rep::Star,
            Some('?') => Rep::Opt,
            _ => Rep::One,
        };
        if rep != Rep::One {
            i += 1;
        }
        nodes.push((atom, rep));
    }
    Some(Compiled { head, tail, nodes })
}

fn match_here(nodes: &[(Atom, Rep)], text: &[char], tail: bool) -> bool {
    let Some(((atom, rep), rest)) = nodes.split_first() else {
        return !tail || text.is_empty();
    };
    let max = match rep {
        Rep::One | Rep::Opt => 1,
        Rep::Plus | Rep::Star => usize::MAX,
    };
    let min = usize::from(matches!(rep, Rep::One | Rep::Plus));
    let run = text.iter().take(max).take_while(|c| atom.is(**c)).count();
    (min..=run)
        .rev()
        .any(|n| match_here(rest, &text[n..], tail))
}

/// `Some(matched)` for a supported pattern, `None` for one this matcher cannot read.
fn line_matches(pattern: &str, line: &str) -> Option<bool> {
    let compiled = compile(pattern)?;
    let text: Vec<char> = line.chars().collect();
    let starts = if compiled.head { 1 } else { text.len() + 1 };
    Some((0..starts).any(|at| match_here(&compiled.nodes, &text[at..], compiled.tail)))
}

// ---------------------------------------------------------------------------------------------------------
// Marker detection
// ---------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkerKind {
    Start,
    End,
}

#[derive(Debug, Clone)]
struct Marker {
    kind: MarkerKind,
    /// Lower-cased marker NAME.
    name: String,
    /// The NAME as written.
    raw_name: String,
    label: Option<String>,
    /// The whole line including its newline.
    line: Span,
    /// The line without its line end, for byte-identical comparison.
    text: String,
}

fn parse_marker(line: &str, at: usize) -> Option<Marker> {
    let bare = line.trim_end_matches(['\n', '\r']);
    let inner = bare
        .trim()
        .strip_prefix("<!--")?
        .strip_suffix("-->")?
        .trim();
    let lower = inner.to_lowercase();
    let no_space = |s: &str| !s.is_empty() && !s.chars().any(char::is_whitespace);
    let span = Span {
        start: at,
        end: at + line.len(),
    };
    let kind_of = |f: &str| match f.trim().to_lowercase().as_str() {
        "start" => Some(MarkerKind::Start),
        "end" => Some(MarkerKind::End),
        _ => None,
    };
    // `NAME:start[:label]`: NAME ends at the first colon field equal to start or end.
    let fields: Vec<&str> = inner.split(':').collect();
    if let Some((i, kind)) = fields
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(i, f)| kind_of(f).map(|k| (i, k)))
    {
        let name = fields[..i].join(":");
        if no_space(&name) {
            let label = fields[i + 1..].join(":");
            return Some(Marker {
                kind,
                name: name.to_lowercase(),
                raw_name: name,
                label: (!label.trim().is_empty()).then(|| label.trim().to_string()),
                line: span,
                text: bare.to_string(),
            });
        }
    }
    // `BEGIN NAME[:label]` / `END NAME[:label]`.
    let (kind, rest) = if lower.starts_with("begin ") {
        (MarkerKind::Start, inner[6..].trim())
    } else if lower.starts_with("end ") {
        (MarkerKind::End, inner[4..].trim())
    } else {
        return None;
    };
    let mut parts = rest.splitn(2, ':');
    let name = parts.next().unwrap_or("").trim();
    if !no_space(name) {
        return None;
    }
    let label = parts
        .next()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string);
    Some(Marker {
        kind,
        name: name.to_lowercase(),
        raw_name: name.to_string(),
        label,
        line: span,
        text: bare.to_string(),
    })
}

fn is_own(name: &str) -> bool {
    name.starts_with("fgos:")
}

/// One paired marker block of a file.
struct Block {
    name: String,
    raw_name: String,
    label: Option<String>,
    /// Marker line to marker line, both included.
    whole: Span,
    /// Between the two marker lines.
    inner: Span,
    start_text: String,
    duplicates: Vec<Span>,
}

struct Found {
    blocks: Vec<Block>,
    own: Vec<Span>,
    problems: Vec<(ProblemKind, String)>,
}

fn find_blocks(text: &str) -> Found {
    let mut markers: Vec<Marker> = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if let Some(m) = parse_marker(line, at) {
            markers.push(m);
        }
        at += line.len();
    }
    let mut open: Vec<usize> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    let mut loose_ends: Vec<usize> = Vec::new();
    for (i, m) in markers.iter().enumerate() {
        match m.kind {
            MarkerKind::Start => open.push(i),
            MarkerKind::End => match open.iter().rposition(|&s| markers[s].name == m.name) {
                Some(p) => pairs.push((open.remove(p), i)),
                None => loose_ends.push(i),
            },
        }
    }
    // Outermost pairs only: a block nested in another is that block's text.
    pairs.sort();
    let mut kept: Vec<(usize, usize)> = Vec::new();
    for pair in pairs {
        let inside = kept.last().is_some_and(|&(_, e)| pair.1 < e);
        if !inside {
            kept.push(pair);
        }
    }
    let covered = |line: Span| {
        kept.iter()
            .any(|&(s, e)| markers[s].line.start <= line.start && line.end <= markers[e].line.end)
    };

    let mut blocks = Vec::new();
    let mut own = Vec::new();
    for &(s, e) in &kept {
        let whole = Span {
            start: markers[s].line.start,
            end: markers[e].line.end,
        };
        if is_own(&markers[s].name) {
            own.push(whole);
        } else {
            blocks.push(Block {
                name: markers[s].name.clone(),
                raw_name: markers[s].raw_name.clone(),
                label: markers[s].label.clone(),
                whole,
                inner: Span {
                    start: markers[s].line.end,
                    end: markers[e].line.start,
                },
                start_text: markers[s].text.clone(),
                duplicates: Vec::new(),
            });
        }
    }
    let mut problems = Vec::new();
    for &i in &open {
        let m = &markers[i];
        if covered(m.line) || is_own(&m.name) {
            continue;
        }
        match blocks
            .iter_mut()
            .find(|b| b.name == m.name && b.start_text == m.text)
        {
            Some(b) => b.duplicates.push(m.line),
            None => problems.push((
                ProblemKind::UnpairedStart,
                format!("{} at byte {}", m.text.trim(), m.line.start),
            )),
        }
    }
    for &i in &loose_ends {
        let m = &markers[i];
        if !covered(m.line) && !is_own(&m.name) {
            problems.push((
                ProblemKind::UnpairedEnd,
                format!("{} at byte {}", m.text.trim(), m.line.start),
            ));
        }
    }
    Found {
        blocks,
        own,
        problems,
    }
}

/// Cut a block's inner text at the tool's own headings; `None` when the tool has no rule or no heading is there.
fn cut_at_headings(text: &str, inner: Span, rules: &SubBoundaries) -> Option<Vec<(String, Span)>> {
    let prefix = "#".repeat(rules.heading_level);
    let mut heads: Vec<(usize, String)> = Vec::new();
    let mut fenced = false;
    let mut at = inner.start;
    for line in text[inner.start..inner.end].split_inclusive('\n') {
        let t = line.trim_start();
        if rules.outside_code_fences && (t.starts_with("```") || t.starts_with("~~~")) {
            fenced = !fenced;
        } else if !fenced {
            if let Some(rest) = line
                .strip_prefix(prefix.as_str())
                .and_then(|r| r.strip_prefix(' '))
            {
                heads.push((at, rest.trim().to_string()));
            }
        }
        at += line.len();
    }
    if heads.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for (i, (start, title)) in heads.iter().enumerate() {
        let begin = if i == 0 { inner.start } else { *start };
        let end = heads.get(i + 1).map_or(inner.end, |h| h.0);
        out.push((title.clone(), Span { start: begin, end }));
    }
    Some(out)
}

// ---------------------------------------------------------------------------------------------------------
// Scan
// ---------------------------------------------------------------------------------------------------------

/// A file's text is fgOS's own render (a skill wrapper stamp or assembly header), never outside text.
fn carries_fgos_header(text: &str) -> bool {
    let contract: Value = serde_json::from_str(SKILL_STAMP_JSON).unwrap_or(Value::Null);
    let prefix = contract
        .pointer("/stamps/assembledHeaderPrefix")
        .and_then(Value::as_str)
        .unwrap_or("");
    let wrappers: Vec<&str> = contract
        .pointer("/stamps/wrapper")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let body = cut_frontmatter(text).map_or(text, |(_, b)| b).trim_start();
    let first = body.lines().next().unwrap_or("");
    (!prefix.is_empty() && first.starts_with(prefix)) || wrappers.contains(&first)
}

struct Draft {
    tool: String,
    name: String,
    span: Span,
    block: Span,
    duplicates: Vec<Span>,
}

struct Detected {
    drafts: Vec<Draft>,
    /// Every span that is not the project's own text.
    not_project: Vec<Span>,
}

/// How a file is read.
enum Form {
    /// `AGENTS.md`, `CLAUDE.md`, ...: marker blocks are outside text, the rest is the project's.
    Markers,
    /// A file in a read-whole folder: all of it is outside text unless fgOS rendered it.
    Whole { folder: String, stem: String },
}

struct Scanner<'a> {
    port: &'a dyn Port,
    tools: &'a Tools,
    problems: Vec<Problem>,
}

impl Scanner<'_> {
    fn problem(&mut self, path: &str, kind: ProblemKind, detail: impl Into<String>) {
        self.problems.push(Problem {
            path: path.to_string(),
            kind,
            detail: detail.into(),
        });
    }

    fn named(&mut self, path: &str, raw: &str) -> String {
        let (s, slugged) = slug(raw);
        if slugged {
            self.problem(path, ProblemKind::SluggedName, raw);
        }
        s
    }

    fn detect(&mut self, shown: &str, text: &str, form: &Form) -> Detected {
        let len = text.len();
        match form {
            Form::Whole { folder, stem } => {
                if carries_fgos_header(text) {
                    return Detected {
                        drafts: Vec::new(),
                        not_project: Vec::new(),
                    };
                }
                let (tool, name) = match self.tools.by_file(folder, stem) {
                    Some(t) => (t.id.clone(), stem.clone()),
                    None => {
                        let n = self.named(shown, stem);
                        (format!("unknown:{n}"), n)
                    }
                };
                let all = Span { start: 0, end: len };
                Detected {
                    drafts: vec![Draft {
                        tool,
                        name,
                        span: all,
                        block: all,
                        duplicates: Vec::new(),
                    }],
                    not_project: vec![all],
                }
            }
            Form::Markers => {
                let found = find_blocks(text);
                for (kind, detail) in &found.problems {
                    self.problem(shown, *kind, detail.clone());
                }
                let mut drafts = Vec::new();
                let mut not_project = found.own.clone();
                for block in &found.blocks {
                    not_project.push(block.whole);
                    not_project.extend(block.duplicates.iter().copied());
                    let known = self.tools.by_marker(&block.name);
                    let tool = match known {
                        Some(t) => t.id.clone(),
                        None => format!("unknown:{}", self.named(shown, &block.raw_name)),
                    };
                    let cuts = known
                        .and_then(|t| t.sub_boundaries.as_ref())
                        .and_then(|rules| {
                            cut_at_headings(text, block.inner, rules).map(|c| (rules, c))
                        });
                    if let Some((rules, sections)) = cuts {
                        for (title, span) in sections {
                            let name = match rules.heading_units.get(&title) {
                                Some(n) => n.clone(),
                                None => title.clone(),
                            };
                            let name = self.named(shown, &name);
                            drafts.push(Draft {
                                tool: tool.clone(),
                                name,
                                span,
                                block: block.whole,
                                duplicates: block.duplicates.clone(),
                            });
                        }
                    } else {
                        let raw = block
                            .label
                            .clone()
                            .unwrap_or_else(|| block.raw_name.clone());
                        let name = self.named(shown, &raw);
                        drafts.push(Draft {
                            tool,
                            name,
                            span: block.inner,
                            block: block.whole,
                            duplicates: block.duplicates.clone(),
                        });
                    }
                }
                Detected {
                    drafts,
                    not_project,
                }
            }
        }
    }

    /// The text of a regular file, or a problem and `None`.
    fn read_text(&mut self, shown: &str, path: &Path) -> Option<String> {
        match self.port.read(path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(t) => Some(t),
                Err(_) => {
                    self.problem(shown, ProblemKind::Unreadable, "not UTF-8");
                    None
                }
            },
            Err(e) => {
                self.problem(shown, ProblemKind::Unreadable, e.to_string());
                None
            }
        }
    }

    /// `lstat` the entry at `base/rel`; with `guard_parents`, every folder on the way down from `base` too.
    /// A link anywhere is a problem and the entry is never read; an absent entry is `None` without a problem.
    fn resolve(
        &mut self,
        base: &Path,
        rel: &str,
        shown: &str,
        guard_parents: bool,
    ) -> Option<(PathBuf, Kind)> {
        let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
        if parts.is_empty()
            || parts.iter().any(|p| *p == ".." || *p == ".")
            || Path::new(rel).is_absolute()
        {
            self.problem(shown, ProblemKind::OutsideRoot, rel);
            return None;
        }
        let mut cur = base.to_path_buf();
        for (i, part) in parts.iter().enumerate() {
            cur.push(part);
            let last = i + 1 == parts.len();
            if !last && !guard_parents {
                continue;
            }
            match self.port.kind(&cur) {
                Ok(Some(Kind::Symlink)) => {
                    self.problem(shown, ProblemKind::Symlink, parts[..=i].join("/"));
                    return None;
                }
                Ok(None) => return None,
                Ok(Some(k)) if last => return Some((cur, k)),
                Ok(Some(_)) => {}
                Err(e) => {
                    self.problem(shown, ProblemKind::Unreadable, e.to_string());
                    return None;
                }
            }
        }
        None
    }
}

/// The reader rows that apply to one place, grouped by path so a path read by several CLIs is scanned once.
/// Entries in one `oneOfGroup` of one CLI are alternatives: the first that exists in `base` wins.
fn rows_for<'a>(
    readers: &'a Readers,
    port: &dyn Port,
    base: &Path,
    pick: impl Fn(&ReaderEntry) -> bool,
) -> Vec<(&'a ReaderEntry, Vec<String>)> {
    let mut out: Vec<(&ReaderEntry, Vec<String>)> = Vec::new();
    for (cli, row) in &readers.cli {
        let mut won: BTreeSet<&str> = BTreeSet::new();
        for entry in row.files.iter().filter(|e| pick(e)) {
            if let Some(group) = entry.one_of_group.as_deref() {
                if won.contains(group) {
                    continue;
                }
                if matches!(port.kind(&base.join(&entry.path)), Ok(Some(_))) {
                    won.insert(group);
                } else {
                    continue;
                }
            }
            match out
                .iter_mut()
                .find(|(e, _)| e.path == entry.path && e.kind == entry.kind)
            {
                Some((_, clis)) => {
                    if !clis.contains(cli) {
                        clis.push(cli.clone());
                    }
                }
                None => out.push((entry, vec![cli.clone()])),
            }
        }
    }
    out
}

fn is_markdown(name: &str) -> bool {
    name.to_lowercase().ends_with(".md")
}

/// Scan `root` (the project), the folders above it and the account folder for outside text. Reads only.
pub fn scan(
    root: &Path,
    readers: &Readers,
    tools: &Tools,
    ancestors: &Ancestors,
    port: &dyn Port,
) -> Scan {
    let mut s = Scanner {
        port,
        tools,
        problems: Vec::new(),
    };
    let mut units: BTreeMap<(String, String, String), Unit> = BTreeMap::new();
    let mut project_text: Vec<ProjectText> = Vec::new();

    // Project files.
    let project_rows = rows_for(readers, port, root, |e| {
        e.scope == "project" && !e.path.starts_with(['~', '$'])
    });
    for (entry, _) in &project_rows {
        let Some((abs, kind)) = s.resolve(root, &entry.path, &entry.path, true) else {
            continue;
        };
        let files: Vec<(String, PathBuf, Form)> = match (entry.kind.as_str(), kind) {
            ("file", Kind::File) if is_markdown(&entry.path) => {
                vec![(entry.path.clone(), abs, Form::Markers)]
            }
            ("folder", Kind::Dir) => folder_files(&mut s, &entry.path, &abs, &entry.path),
            _ => Vec::new(),
        };
        for (shown, path, form) in files {
            let Some(text) = s.read_text(&shown, &path) else {
                continue;
            };
            let detected = s.detect(&shown, &text, &form);
            let digest = file_digest(&text);
            if matches!(form, Form::Markers) {
                project_text.push(ProjectText {
                    path: shown.clone(),
                    digest: remainder_digest(&text, &detected.not_project),
                });
            }
            for draft in detected.drafts {
                add_unit(&mut s, &mut units, &shown, &text, &digest, draft);
            }
        }
    }

    // Files above the project and in the account folder: read by a CLI, outside text there is unselectable.
    let mut found: BTreeMap<String, Unselectable> = BTreeMap::new();
    for base in &ancestors.folders {
        let rows = rows_for(readers, port, base, |e| {
            e.walk == "cwd-up"
                && e.scope != "global"
                && (e.stop_at.as_deref() != Some("repository-root")
                    || ancestors
                        .repository_root
                        .as_ref()
                        .is_some_and(|r| base.starts_with(r)))
        });
        for (entry, clis) in rows {
            above(
                &mut s,
                &mut found,
                base,
                &entry.path,
                entry,
                &clis,
                "ancestor",
                &base.join(&entry.path).display().to_string(),
            );
        }
    }
    if let Some(home) = &ancestors.home {
        let global = rows_for(readers, port, home, |e| e.scope == "global");
        for (entry, clis) in global {
            let rel = if let Some(r) = entry.path.strip_prefix("~/") {
                Some((home.clone(), r.to_string()))
            } else if entry.path.starts_with('$') {
                let default = entry.default.as_deref().unwrap_or("");
                let leaf = entry.path.rsplit('/').next().unwrap_or("");
                match &ancestors.codex_home {
                    Some(dir) => Some((dir.clone(), leaf.to_string())),
                    None => default
                        .strip_prefix("~/")
                        .map(|r| (home.clone(), r.to_string())),
                }
            } else {
                None
            };
            if let Some((base, rel)) = rel {
                let shown = base.join(&rel).display().to_string();
                above(
                    &mut s, &mut found, &base, &rel, entry, &clis, "global", &shown,
                );
            }
        }
    }
    let mut unselectable: Vec<Unselectable> = found.into_values().collect();

    let mut units: Vec<Unit> = units.into_values().collect();
    for unit in &mut units {
        unit.sources
            .sort_by(|a, b| (&a.path, a.span).cmp(&(&b.path, b.span)));
    }
    unselectable.sort_by(|a, b| a.path.cmp(&b.path));
    project_text.sort_by(|a, b| a.path.cmp(&b.path));
    Scan {
        units,
        unselectable,
        project_text,
        problems: s.problems,
    }
}

/// The `*.md` files of a folder, each `lstat`-checked.
fn folder_files(
    s: &mut Scanner,
    shown: &str,
    abs: &Path,
    folder_rel: &str,
) -> Vec<(String, PathBuf, Form)> {
    let mut names = match s.port.list(abs) {
        Ok(n) => n,
        Err(e) => {
            s.problem(shown, ProblemKind::Unreadable, e.to_string());
            return Vec::new();
        }
    };
    names.sort();
    let mut out = Vec::new();
    for name in names.into_iter().filter(|n| is_markdown(n)) {
        let shown_file = format!("{shown}/{name}");
        if name.contains(['/', '\\']) || name == ".." {
            s.problem(&shown_file, ProblemKind::OutsideRoot, &name);
            continue;
        }
        let path = abs.join(&name);
        match s.port.kind(&path) {
            Ok(Some(Kind::File)) => {
                let stem = name[..name.len() - 3].to_string();
                out.push((
                    shown_file,
                    path,
                    Form::Whole {
                        folder: folder_rel.to_string(),
                        stem,
                    },
                ));
            }
            Ok(Some(Kind::Symlink)) => s.problem(&shown_file, ProblemKind::Symlink, &name),
            Ok(_) => {}
            Err(e) => s.problem(&shown_file, ProblemKind::Unreadable, e.to_string()),
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn above(
    s: &mut Scanner,
    found: &mut BTreeMap<String, Unselectable>,
    base: &Path,
    rel: &str,
    entry: &ReaderEntry,
    clis: &[String],
    scope: &str,
    shown: &str,
) {
    let Some((abs, kind)) = s.resolve(base, rel, shown, false) else {
        return;
    };
    let folder_rel = entry.path.trim_start_matches("~/");
    let files: Vec<(String, PathBuf, Form)> = match (entry.kind.as_str(), kind) {
        ("file", Kind::File) if is_markdown(rel) => vec![(shown.to_string(), abs, Form::Markers)],
        ("folder", Kind::Dir) => folder_files(s, shown, &abs, folder_rel),
        _ => Vec::new(),
    };
    for (file_shown, path, form) in files {
        let Some(text) = s.read_text(&file_shown, &path) else {
            continue;
        };
        let detected = s.detect(&file_shown, &text, &form);
        if detected.drafts.is_empty() {
            continue;
        }
        let mut refs = Vec::new();
        for draft in &detected.drafts {
            let tool = s.tools.tools.iter().find(|t| t.id == draft.tool);
            let mut sink = Vec::new();
            let (digest, _) = comparison(
                &text[draft.span.start..draft.span.end],
                tool,
                &mut sink,
                &file_shown,
            );
            refs.push(UnitRef {
                tool: draft.tool.clone(),
                name: draft.name.clone(),
                digest,
            });
        }
        found
            .entry(file_shown.clone())
            .and_modify(|u| {
                for c in clis {
                    if !u.clis.contains(c) {
                        u.clis.push(c.clone());
                    }
                }
            })
            .or_insert(Unselectable {
                path: file_shown,
                clis: clis.to_vec(),
                scope: scope.to_string(),
                bytes: text.len() as u64,
                units: refs,
            });
    }
}

fn remainder_digest(text: &str, cut: &[Span]) -> String {
    let mut spans = cut.to_vec();
    spans.sort();
    let mut rest = String::new();
    let mut at = 0;
    for span in spans {
        if span.start >= at {
            rest.push_str(&text[at..span.start]);
            at = span.end;
        } else if span.end > at {
            at = span.end;
        }
    }
    rest.push_str(&text[at..]);
    hex(&Sha256::digest(canonical(&rest).as_bytes()))
}

fn add_unit(
    s: &mut Scanner,
    units: &mut BTreeMap<(String, String, String), Unit>,
    shown: &str,
    text: &str,
    scanned_digest: &str,
    draft: Draft,
) {
    let tool = s.tools.tools.iter().find(|t| t.id == draft.tool);
    let slice = &text[draft.span.start..draft.span.end];
    let (digest, skipped) = comparison(slice, tool, &mut s.problems, shown);
    let source = Source {
        path: shown.to_string(),
        span: draft.span,
        block: draft.block,
        duplicate_starts: draft.duplicates,
        file_digest: scanned_digest.to_string(),
    };
    units
        .entry((draft.tool.clone(), draft.name.clone(), digest.clone()))
        .and_modify(|u| u.sources.push(source.clone()))
        .or_insert(Unit {
            tool: draft.tool,
            name: draft.name,
            digest,
            bytes: canonical(slice),
            digest_skipped: skipped,
            sources: vec![source],
        });
}

// ---------------------------------------------------------------------------------------------------------
// Strip
// ---------------------------------------------------------------------------------------------------------

/// `text` without `spans`, one blank line where each (merged) span was and no other byte changed. Refuses when
/// `text` is not the file the scan read (its digest differs from `scanned_file_digest`), so stale spans never cut
/// the wrong bytes. A cut that takes the whole file leaves an empty text.
pub fn strip(text: &str, scanned_file_digest: &str, spans: &[Span]) -> Result<String, StripError> {
    let now = file_digest(text);
    if now != scanned_file_digest {
        return Err(StripError::FileChanged {
            scanned: scanned_file_digest.to_string(),
            now,
        });
    }
    let mut sorted = spans.to_vec();
    sorted.sort();
    let mut merged: Vec<Span> = Vec::new();
    for span in sorted {
        if span.start > span.end
            || span.end > text.len()
            || !text.is_char_boundary(span.start)
            || !text.is_char_boundary(span.end)
        {
            return Err(StripError::BadSpan(span));
        }
        match merged.last_mut() {
            Some(last) if span.start <= last.end => last.end = last.end.max(span.end),
            _ => merged.push(span),
        }
    }
    if merged
        .first()
        .is_some_and(|f| f.start == 0 && f.end == text.len())
    {
        return Ok(String::new());
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for span in merged {
        out.push_str(&text[at..span.start]);
        out.push('\n');
        at = span.end;
    }
    out.push_str(&text[at..]);
    Ok(out)
}

//! Which transcripts cite a rule or a memory: the cheap evidence the coach's count-based curation reads.
//!
//! The needles are the rule ids of `.fgos/instructions/effective/rules.json` and the `name:` slugs of the project's
//! auto-memory files, under every Claude config directory handed in. The haystack is the transcript directories
//! `claude_transcripts` finds under each of them, newest file first across all, under one byte cap. A record names
//! the needle, the transcript and the first matching line; it never carries transcript text, which is untrusted data
//! and only ever searched for the needles.

use super::claude_transcripts::{encode_project_dir, project_transcript_dirs};
use crate::contract::{RecordSource, SourceError, Window};
use crate::record::registry::EmbeddedDeclaration;
use crate::record::store::HEALTH_KIND;
use crate::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use crate::time::{now_iso, ParsedWindow};
use fgos_host_runtime::civil_time::{format_unix_millis_rfc3339, parse_rfc3339_millis};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const CITATION_KIND: &str = "fgos.transcript.citation";
/// The declaration of [`CITATION_KIND`], for the composition root's embedded list.
pub const CITATION_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-observe-transcript-citations",
    json: include_str!("../../transcript-citation-kinds.json"),
};
/// The config key whose value the host resolves into the scan's byte cap.
pub const MAX_BYTES_KEY: &str = "coach.transcriptScanMaxBytes";
const SOURCE_ID: &str = "transcript-citations";
const RULES_FILE: &str = ".fgos/instructions/effective/rules.json";
const SIDECAR_SUFFIX: &str = ".context-sidecar.jsonl";
/// A memory `name:` longer than this is not a slug and is not used as a needle.
const NEEDLE_MAX_LEN: usize = 200;

/// The byte cap for the project at a root, resolved by the host from [`MAX_BYTES_KEY`]; Observe reads no config.
pub type MaxBytes = Box<dyn Fn(&Path) -> Result<u64, String> + Send + Sync>;

pub struct TranscriptCitationSource {
    claude_dirs: Vec<PathBuf>,
    max_bytes: MaxBytes,
}

impl TranscriptCitationSource {
    /// `claude_dirs` are the Claude config directories (transcripts and memory live under each one's `projects/`);
    /// a directory named twice is read once, and none leaves only the rule needles, each answering its zero record.
    pub fn new(mut claude_dirs: Vec<PathBuf>, max_bytes: MaxBytes) -> Self {
        claude_dirs.sort();
        claude_dirs.dedup();
        Self {
            claude_dirs,
            max_bytes,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NeedleKind {
    Rule,
    Memory,
}

impl NeedleKind {
    fn as_str(self) -> &'static str {
        match self {
            NeedleKind::Rule => "rule",
            NeedleKind::Memory => "memory",
        }
    }
}

#[derive(Deserialize)]
struct RulesFile {
    #[serde(default)]
    rules: Vec<RuleEntry>,
}

#[derive(Deserialize)]
struct RuleEntry {
    id: Option<String>,
}

#[derive(Deserialize)]
struct StampedLine<'a> {
    #[serde(borrow)]
    timestamp: Option<&'a str>,
}

/// The rule ids of the effective rules file; none when it is missing or unreadable.
fn rule_needles(root: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join(RULES_FILE)) else {
        return Vec::new();
    };
    let Ok(file) = serde_json::from_str::<RulesFile>(&text) else {
        return Vec::new();
    };
    file.rules.into_iter().filter_map(|r| r.id).collect()
}

/// The `name:` of each memory file's frontmatter under `<claude dir>/projects/<encoded root>/memory/`.
fn memory_needles(claude_dir: &Path, root: &Path) -> Vec<String> {
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let dir = claude_dir
        .join("projects")
        .join(encode_project_dir(&root_canon))
        .join("memory");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|x| x != "md")
            || !entry.file_type().is_ok_and(|t| t.is_file())
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(name) = frontmatter_name(&text) {
            names.push(name);
        }
    }
    names
}

fn frontmatter_name(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        let line = line.trim_end();
        if line == "---" {
            return None;
        }
        if let Some(value) = line.strip_prefix("name:") {
            let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
            return (!value.is_empty() && value.len() <= NEEDLE_MAX_LEN).then(|| value.to_owned());
        }
    }
    None
}

struct Needle {
    text: String,
    kind: NeedleKind,
}

/// The needles, deduplicated per kind and ordered by kind then text.
fn needles(root: &Path, claude_dirs: &[PathBuf]) -> Vec<Needle> {
    let mut found: Vec<(NeedleKind, String)> = rule_needles(root)
        .into_iter()
        .map(|t| (NeedleKind::Rule, t))
        .collect();
    for dir in claude_dirs {
        found.extend(
            memory_needles(dir, root)
                .into_iter()
                .map(|t| (NeedleKind::Memory, t)),
        );
    }
    found.retain(|(_, t)| !t.trim().is_empty());
    found.sort();
    found.dedup();
    found
        .into_iter()
        .map(|(kind, text)| Needle { text, kind })
        .collect()
}

/// Every transcript file whose last change is inside the window, newest first.
fn transcripts(dirs: &[PathBuf], window: &ParsedWindow) -> Vec<(PathBuf, i64, u64)> {
    let mut files = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.ends_with(".jsonl") || name.ends_with(SIDECAR_SUFFIX) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            let Some(mtime) = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
            else {
                continue;
            };
            let (since, _) = window.bounds();
            if since.is_none_or(|s| mtime >= s) {
                files.push((path, mtime, meta.len()));
            }
        }
    }
    files.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    files
}

/// One needle's hits in one transcript: the first matching line, how many lines matched, the newest instant.
struct Hit {
    line: i64,
    count: u64,
    last_ms: i64,
}

/// What a scan found, and how much of the window it could not read.
struct Scan {
    hits: BTreeMap<(usize, PathBuf), Hit>,
    read_bytes: u64,
    unread_bytes: u64,
    unread_files: usize,
}

fn scan(
    files: &[(PathBuf, i64, u64)],
    needles: &[Needle],
    window: &ParsedWindow,
    cap: u64,
) -> Scan {
    let mut out = Scan {
        hits: BTreeMap::new(),
        read_bytes: 0,
        unread_bytes: 0,
        unread_files: 0,
    };
    for (at, (path, mtime, size)) in files.iter().enumerate() {
        if out.read_bytes >= cap {
            out.unread_files += files.len() - at;
            out.unread_bytes += files[at..].iter().map(|f| f.2).sum::<u64>();
            break;
        }
        let Ok(file) = File::open(path) else { continue };
        let mut reader = BufReader::with_capacity(128 * 1024, file);
        let mut buf = String::new();
        let mut number = 0i64;
        let mut file_read = 0u64;
        loop {
            buf.clear();
            let Ok(n) = reader.read_line(&mut buf) else {
                break;
            };
            if n == 0 {
                break;
            }
            number += 1;
            file_read += n as u64;
            out.read_bytes += n as u64;
            let matched: Vec<usize> = needles
                .iter()
                .enumerate()
                .filter(|(_, needle)| buf.contains(needle.text.as_str()))
                .map(|(i, _)| i)
                .collect();
            if !matched.is_empty() {
                let ms = serde_json::from_str::<StampedLine>(buf.trim_end())
                    .ok()
                    .and_then(|l| l.timestamp.and_then(parse_rfc3339_millis))
                    .unwrap_or(*mtime);
                if window.contains(ms) {
                    for i in matched {
                        let hit = out.hits.entry((i, path.clone())).or_insert(Hit {
                            line: number,
                            count: 0,
                            last_ms: ms,
                        });
                        hit.count += 1;
                        hit.last_ms = hit.last_ms.max(ms);
                    }
                }
            }
            if out.read_bytes >= cap {
                out.unread_bytes += size.saturating_sub(file_read);
                out.unread_files += usize::from(file_read < *size);
                break;
            }
        }
    }
    out
}

/// The instant a record with no citation behind it carries: inside the window the engine reads it with (whose
/// `since` is a whole second at or before the asked one, and whose `until` is the whole second after the asked one),
/// or now when the window is open.
fn window_instant(window: &ParsedWindow) -> String {
    let ms = match window.bounds() {
        (Some(since), until) => {
            let after = since.saturating_add(1_000);
            until.map_or(after, |u| after.min(u.saturating_sub(1_000)).max(since))
        }
        (None, Some(until)) => until.saturating_sub(1_000),
        (None, None) => return now_iso(),
    };
    format_unix_millis_rfc3339(ms, 0).unwrap_or_else(now_iso)
}

fn origin() -> Origin {
    Origin {
        source: SOURCE_ID.to_owned(),
        component: Some("observe".to_owned()),
        ..Origin::default()
    }
}

fn citation(
    needle: &Needle,
    id: String,
    ts: String,
    attrs: Vec<(&str, AttrValue)>,
    count: u64,
) -> Record {
    let mut all = BTreeMap::from([
        (
            "fgos.citation.needle".to_owned(),
            AttrValue::Str(needle.text.clone()),
        ),
        (
            "fgos.citation.needle_kind".to_owned(),
            AttrValue::Str(needle.kind.as_str().to_owned()),
        ),
    ]);
    all.extend(attrs.into_iter().map(|(k, v)| (k.to_owned(), v)));
    Record {
        v: RECORD_VERSION,
        id,
        kind: CITATION_KIND.to_owned(),
        ts,
        end_ts: None,
        subject: SubjectRef {
            kind: needle.kind.as_str().to_owned(),
            id: needle.text.clone(),
        },
        refs: Vec::new(),
        attrs: all,
        measures: BTreeMap::from([("fgos.citation.count".to_owned(), count.into())]),
        basis: Basis::Transcript,
        origin: origin(),
        detail: None,
        redaction: None,
    }
}

/// Why the zero counts of a scan are not evidence, when they are not: the cap cut it, or it found no transcript.
fn scan_note(scan: &Scan, files: usize, cap: u64) -> Option<String> {
    if scan.unread_bytes > 0 {
        Some(format!(
            "transcript-scan-cut: read {} bytes, cap {cap} ({MAX_BYTES_KEY}); {} bytes in {} transcripts not read, \
             so a zero citation count may be a miss",
            scan.read_bytes, scan.unread_bytes, scan.unread_files
        ))
    } else if files == 0 {
        Some(
            "transcript-scan-empty: no transcript of this project in the window is readable here, \
             so every citation count is zero for want of input"
                .to_owned(),
        )
    } else {
        None
    }
}

/// The one `fgos.observe.health` note a scan leaves when its zero counts are not evidence.
fn note(message: String, ts: String) -> Record {
    Record {
        v: RECORD_VERSION,
        id: format!("health:{SOURCE_ID}:{ts}"),
        kind: HEALTH_KIND.to_owned(),
        ts,
        end_ts: None,
        subject: SubjectRef {
            kind: "session".to_owned(),
            id: SOURCE_ID.to_owned(),
        },
        refs: Vec::new(),
        attrs: BTreeMap::from([(
            "fgos.observe.health.last_error".to_owned(),
            AttrValue::Str(message),
        )]),
        measures: BTreeMap::new(),
        basis: Basis::Observed,
        origin: origin(),
        detail: None,
        redaction: None,
    }
}

impl RecordSource for TranscriptCitationSource {
    fn source_id(&self) -> &'static str {
        SOURCE_ID
    }

    fn kinds(&self) -> &[&str] {
        &[CITATION_KIND, HEALTH_KIND]
    }

    fn records(&self, root: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
        let failed = |message: String| SourceError::ReadFailed {
            source_id: SOURCE_ID,
            message,
        };
        let window = ParsedWindow::parse(w).map_err(failed)?;
        let cap =
            (self.max_bytes)(root).map_err(|why| failed(format!("{MAX_BYTES_KEY}: {why}")))?;
        let needles = needles(root, &self.claude_dirs);
        let mut dirs = Vec::new();
        for claude_dir in &self.claude_dirs {
            dirs.extend(
                project_transcript_dirs(claude_dir, root)
                    .map_err(|e| SourceError::Io(SOURCE_ID, e))?,
            );
        }
        let files = if needles.is_empty() {
            Vec::new()
        } else {
            transcripts(&dirs, &window)
        };
        let found = scan(&files, &needles, &window, cap);
        let edge = window_instant(&window);
        let mut records = Vec::new();
        for (at, needle) in needles.iter().enumerate() {
            let mut cited = false;
            for ((_, path), hit) in found
                .hits
                .range((at, PathBuf::new())..)
                .take_while(|((i, _), _)| *i == at)
            {
                cited = true;
                let transcript = path.to_string_lossy().into_owned();
                let ts = format_unix_millis_rfc3339(hit.last_ms, 0).unwrap_or_else(|| edge.clone());
                records.push(citation(
                    needle,
                    format!(
                        "citation:{}:{}:{transcript}",
                        needle.kind.as_str(),
                        needle.text
                    ),
                    ts,
                    vec![
                        ("fgos.citation.transcript", AttrValue::Str(transcript)),
                        ("fgos.citation.line", AttrValue::Int(hit.line)),
                    ],
                    hit.count,
                ));
            }
            if !cited {
                records.push(citation(
                    needle,
                    format!(
                        "citation:{}:{}:none:{edge}",
                        needle.kind.as_str(),
                        needle.text
                    ),
                    edge.clone(),
                    Vec::new(),
                    0,
                ));
            }
        }
        let unproven = if needles.is_empty() {
            None
        } else {
            scan_note(&found, files.len(), cap)
        };
        if let Some(message) = unproven {
            records.push(note(message, edge));
        }
        Ok(records)
    }
}

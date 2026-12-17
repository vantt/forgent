//! The worker's discovered-work channel (RUL45, ADR0013): a worker may print fenced `fgos-discovered` blocks, each a
//! JSON object with a `title`, to name new work it found outside its task. It is data only: the worker never writes
//! the work-item record. Settlement reads the blocks once per run, after the outcome is written, and hands each kept
//! block to the host, which records it through the work-item door.
//!
//! Everything here is fail-safe: a malformed body, a block with no title, or text with no fence yields fewer blocks
//! and never an error, so a garbled report never touches the run. The text of a block is untrusted input: it is never
//! interpreted, and a title is collapsed and clamped by [`log_title`] before it reaches a log line.

use serde_json::Value;

/// The fence that opens a block: three backticks and this word, then the JSON body up to the closing fence.
pub const DISCOVERED_FENCE: &str = "```fgos-discovered";
/// The most blocks one run's output is acted on; the rest are counted and dropped.
pub const DISCOVERY_CAP: usize = 20;
/// The longest title a log line carries, in characters.
const LOG_TITLE_MAX_CHARS: usize = 120;

/// The line the worker reads about the channel, rendered with its claim instructions.
pub const DISCOVERED_REPORT_INSTRUCTION: &str = "- Work you found that is outside this task may be named, one item per fenced block in your report or output: a line \"```fgos-discovered\", then a JSON object {\"title\": <one line>, \"description\": <optional text>, \"priority\": <optional P1|P2|P3>}, then a line \"```\"; the runner records each as a backlog row discovered from this work, at most 20 per run; never write the backlog yourself";

/// One block a worker reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredBlock {
    /// The trimmed title, as the worker wrote it.
    pub title: String,
    pub description: Option<String>,
    pub priority: Option<String>,
}

/// Every well-formed block in `text`, in order. A block counts when its body is a JSON object whose `title` is a
/// non-empty string; any other block is skipped.
pub fn parse_discovered_blocks(text: &str) -> Vec<DiscoveredBlock> {
    let mut blocks = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(DISCOVERED_FENCE) {
        let after = &rest[at + DISCOVERED_FENCE.len()..];
        // The rest of the fence line is ignored; the body starts on the next line.
        let Some(newline) = after.find('\n') else {
            break;
        };
        let body_and_more = &after[newline + 1..];
        let Some(end) = body_and_more.find("```") else {
            break;
        };
        if let Some(block) = block_of(&body_and_more[..end]) {
            blocks.push(block);
        }
        rest = &body_and_more[end + 3..];
    }
    blocks
}

fn block_of(body: &str) -> Option<DiscoveredBlock> {
    let value: Value = serde_json::from_str(body).ok()?;
    let object = value.as_object()?;
    let title = object.get("title")?.as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let text = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Some(DiscoveredBlock {
        title: title.to_string(),
        description: text("description"),
        priority: text("priority"),
    })
}

/// The blocks of one run's texts that are acted on: parsed from each text in order, one per lowercased,
/// whitespace-collapsed title, and at most [`DISCOVERY_CAP`] of them. Answers the kept blocks and how many were
/// dropped past the cap.
pub fn blocks_to_capture<'a>(
    texts: impl IntoIterator<Item = &'a str>,
) -> (Vec<DiscoveredBlock>, usize) {
    let mut kept: Vec<DiscoveredBlock> = Vec::new();
    let mut dropped = 0;
    for text in texts {
        for block in parse_discovered_blocks(text) {
            let key = title_key(&block.title);
            if kept.iter().any(|k| title_key(&k.title) == key) {
                continue;
            }
            if kept.len() == DISCOVERY_CAP {
                dropped += 1;
            } else {
                kept.push(block);
            }
        }
    }
    (kept, dropped)
}

/// The key two titles are the same work by: whitespace collapsed, lowercased.
pub fn title_key(title: &str) -> String {
    collapse(title).to_lowercase()
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A title fit for one log line: whitespace (newlines included) collapsed to single spaces and clamped, so an
/// untrusted title cannot forge a second line. Only log copies are made this way.
pub fn log_title(title: &str) -> String {
    let collapsed = collapse(title);
    if collapsed.chars().count() <= LOG_TITLE_MAX_CHARS {
        return collapsed;
    }
    let clamped: String = collapsed.chars().take(LOG_TITLE_MAX_CHARS).collect();
    format!("{clamped}…")
}

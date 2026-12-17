//! `fgos hook owner-reaction --event user-prompt-submit` (Claude Code): one friction producer among many. It reads
//! the owner's prompt from the hook payload, matches the text-detectable reaction signals of
//! `packages/observe/contracts/owner-signals.v1.json`, and records one friction per matched signature (kind
//! `awkward`, layer `owner-communication`, class the signature, subject the payload's session).
//!
//! The owner's words and the agent message they answer (the last turn of the payload's transcript) are private text:
//! they go only to the private detail store, through `fgos friction record --private-detail --detail-stdin` run as a
//! child of this binary, so a confined head records through its request socket as every other caller of that verb.
//!
//! Never prints and never blocks: every path, a failed record and a panic included, exits 0 with empty streams.
use fgos_observe::record::types::DETAIL_MAX_BYTES;
use fgos_questions::free_text::text_of_this_turn;
use serde::Deserialize;
use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const SIGNALS: &str = include_str!("../../../../packages/observe/contracts/owner-signals.v1.json");
const STDIN_CAP: u64 = 4 * 1024 * 1024;
/// How much of a transcript's end is read: the agent message the prompt answers is at its end.
const TRANSCRIPT_TAIL_BYTES: u64 = 256 * 1024;
/// The share of the detail the owner's words may take; the agent message gets the rest.
const OWNER_WORDS_BYTES: usize = DETAIL_MAX_BYTES / 2;
const PRODUCER: &str = "owner-reaction-hook";

#[derive(Deserialize)]
struct Contract {
    signals: Vec<Signal>,
}

#[derive(Deserialize)]
struct Signal {
    signature: String,
    phrases: Vec<String>,
}

fn signals() -> &'static [Signal] {
    static PARSED: OnceLock<Vec<Signal>> = OnceLock::new();
    PARSED.get_or_init(|| {
        serde_json::from_str::<Contract>(SIGNALS)
            .map(|c| c.signals)
            .unwrap_or_default()
    })
}

/// Whether `phrase` occurs in `text` where an edge that is a letter or digit does not run on into one.
fn has_phrase(text: &str, phrase: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let starts_word = word(phrase.chars().next());
    let ends_word = word(phrase.chars().last());
    text.match_indices(phrase).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + phrase.len()..].chars().next();
        !(starts_word && word(before)) && !(ends_word && word(after))
    })
}

/// The signatures whose phrases occur in the prompt, each once, in the contract's order.
fn matched(prompt: &str) -> Vec<&'static str> {
    let text = prompt.to_lowercase();
    signals()
        .iter()
        .filter(|s| {
            s.phrases
                .iter()
                .any(|p| has_phrase(&text, &p.to_lowercase()))
        })
        .map(|s| s.signature.as_str())
        .collect()
}

/// The first `max` bytes of `text`, cut on a character boundary.
fn head(text: &str, max: usize) -> &str {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The last `max` bytes of `text`, cut on a character boundary.
fn tail(text: &str, max: usize) -> &str {
    let mut start = text.len().saturating_sub(max);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    &text[start..]
}

/// The detail within the record's cap: the owner's words first, then the end of the agent message they answer.
fn detail(prompt: &str, previous: &str) -> String {
    let owner = format!("owner: {}", head(prompt.trim(), OWNER_WORDS_BYTES));
    let label = "\n\nprevious agent message: ";
    let room = DETAIL_MAX_BYTES.saturating_sub(owner.len() + label.len());
    match previous.trim() {
        "" => owner,
        previous => format!("{owner}{label}{}", tail(previous, room)),
    }
}

/// The text of a transcript's last 256 KiB, or `None` when it cannot be read.
fn transcript_tail(path: &str) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let length = size.min(TRANSCRIPT_TAIL_BYTES);
    file.seek(SeekFrom::Start(size - length)).ok()?;
    let mut bytes = Vec::new();
    file.take(length).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Claude Code's project directory when it names a directory, else the cwd.
fn project_root() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_PROJECT_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .filter(|d| d.is_dir())
        .or_else(|| std::env::current_dir().ok())
}

/// One `fgos friction record` of this binary, through the verb's own door; its answer is not read.
fn record(root: &Path, session: &str, signature: &str, detail: &str) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let subject = format!("session:{session}");
    let child = Command::new(exe)
        .args(["friction", "record", "--subject", &subject])
        .args(["--kind", "awkward", "--layer", "owner-communication"])
        .args(["--error-class", signature, "--disposition", "advisory"])
        .args(["--producer", PRODUCER, "--private-detail", "--detail-stdin"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut child) = child {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(detail.as_bytes());
        }
        let _ = child.wait();
    }
}

fn run(args: &[OsString]) {
    if args != ["--event", "user-prompt-submit"] {
        return;
    }
    let mut raw = Vec::new();
    let _ = std::io::stdin().take(STDIN_CAP).read_to_end(&mut raw);
    let Ok(payload) = serde_json::from_slice::<serde_json::Value>(&raw) else {
        return;
    };
    let text = |key: &str| payload[key].as_str().filter(|s| !s.trim().is_empty());
    let (Some(prompt), Some(session)) = (text("prompt"), text("session_id")) else {
        return;
    };
    let signatures = matched(prompt);
    if signatures.is_empty() {
        return;
    }
    let previous = text("transcript_path")
        .and_then(transcript_tail)
        .and_then(|tail| text_of_this_turn(&tail))
        .unwrap_or_default();
    let detail = detail(prompt, &previous);
    let Some(root) = project_root() else {
        return;
    };
    for signature in signatures {
        record(&root, session, signature, &detail);
    }
}

/// Runs one hook call and ends the process with status 0.
pub fn main(args: &[OsString]) -> ! {
    let _ = std::panic::catch_unwind(|| run(args));
    std::process::exit(0)
}

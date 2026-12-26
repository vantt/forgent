//! A head that talks with a person: where the talk stood, read from the session transcript, and whether a rotation may
//! retire the head now. A talk is **unrecorded** when the session ran no successful record command after the person's
//! last message. It is **open** while the head has an unanswered owner question, or the talk is unrecorded and the
//! person wrote within the quiet window.
//!
//! A person's message is a Claude Code transcript prompt marked `typed`, `queued` or `suggestion_accepted`, except the
//! session's first one (the opening the launch gave it) and the lines fgOS types (`[fgOS]`, the wake line). Text
//! another agent types into the pane carries the same marks and is counted as a person's: it cannot be told apart.
//! A Codex transcript is not read.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::handoff_writer::{fenced, redact_text};
use super::last_message::last_message_of;
use super::measure::{parse_iso_millis, scan_back, TAIL_CAP};

/// The kept talk of a lineage, carried to successors that hear nothing new from the person.
pub const TALK_FILE: &str = "talk.json";
pub const SECTION_HEADING: &str = "## Where the talk stood";
/// How long the head has to record after it was asked, before the rotation goes on anyway.
pub const RECORD_GRACE_MS: i64 = 600_000;
/// The line typed into a head whose talk must be recorded before it rotates.
pub const RECORD_LINE: &str = "[fgOS] This session is about to be replaced. Record now what is being discussed and what is still open (a shaper: in DISCUSSION.md, then `fgos session save`), then stop. If nothing needs recording, just stop.";
/// The same request as the answer of a Stop hook.
pub const RECORD_REASON: &str = "This session is about to be rotated and the talk with the owner is not recorded. Record now what is being discussed and what is still open (a shaper: in DISCUSSION.md, then `fgos session save`), then stop.";

const TEXT_CHARS: usize = 4000;
/// A Bash command naming `fgos` and one of these wrote durable state.
const RECORD_COMMANDS: &[&str] = &[
    "session save",
    " land ",
    "backlog add",
    "backlog set",
    "backlog link",
    "questions ask",
    "questions answer",
    "supervisor raise",
];
/// Opening words of the lines fgOS itself types into a pane.
const MACHINE_PREFIXES: &[&str] = &["[fgOS", "You were asleep and are woken now"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Talk {
    pub owner: String,
    pub reply: Option<String>,
    /// When the person wrote, epoch milliseconds (0 when the transcript says nothing).
    pub at_ms: i64,
    pub unrecorded: bool,
}

fn text_of(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn person_prompt(entry: &Value) -> Option<String> {
    if entry["type"] != "user" || entry["isSidechain"] == true || entry["isMeta"] == true {
        return None;
    }
    if !matches!(
        entry["promptSource"].as_str(),
        Some("typed" | "queued" | "suggestion_accepted")
    ) {
        return None;
    }
    let text = text_of(&entry["message"]["content"]);
    let text = text.trim();
    (!text.is_empty() && !MACHINE_PREFIXES.iter().any(|p| text.starts_with(p)))
        .then(|| text.to_owned())
}

fn records(command: &str) -> bool {
    command.contains("fgos") && RECORD_COMMANDS.iter().any(|c| command.contains(c))
}

fn head_chars(text: &str) -> String {
    text.chars().take(TEXT_CHARS).collect()
}

fn tail_chars(text: &str) -> String {
    let skip = text.chars().count().saturating_sub(TEXT_CHARS);
    text.chars().skip(skip).collect()
}

/// The person's last message in `transcript` and what followed it; `None` when no person wrote in this session.
pub fn talk_of(transcript: &Path) -> Option<Talk> {
    let mut failed: BTreeSet<String> = BTreeSet::new();
    let mut recorded = false;
    let mut found: Option<(String, i64)> = None;
    let mut earlier = false;
    scan_back(transcript, TAIL_CAP, |entry| {
        if found.is_some() {
            earlier = person_prompt(entry).is_some();
            return earlier;
        }
        if let Some(text) = person_prompt(entry) {
            let at = entry["timestamp"]
                .as_str()
                .and_then(parse_iso_millis)
                .unwrap_or(0.0);
            found = Some((text, at as i64));
            return false;
        }
        if entry["isSidechain"] == true {
            return false;
        }
        for block in entry["message"]["content"].as_array().into_iter().flatten() {
            if block["type"] == "tool_result" && block["is_error"] == true {
                failed.extend(block["tool_use_id"].as_str().map(str::to_owned));
            }
            if block["type"] == "tool_use"
                && block["input"]["command"].as_str().is_some_and(records)
                && !block["id"].as_str().is_some_and(|id| failed.contains(id))
            {
                recorded = true;
            }
        }
        false
    });
    let (owner, at_ms) = found?;
    // The only prompt of a transcript read whole is the opening the launch gave.
    let whole = std::fs::metadata(transcript).is_ok_and(|m| m.len() <= TAIL_CAP);
    if whole && !earlier {
        return None;
    }
    Some(Talk {
        owner: head_chars(&owner),
        reply: last_message_of(transcript).text.map(|t| tail_chars(&t)),
        at_ms,
        unrecorded: !recorded,
    })
}

/// Keeps `talk`, redacted, for the lineage.
pub fn keep(lineage: &Path, talk: &Talk) -> std::io::Result<()> {
    super::request::write_json(
        lineage,
        TALK_FILE,
        &json!({
            "owner": redact_text(&talk.owner),
            "reply": talk.reply.as_deref().map(redact_text),
            "atMs": talk.at_ms,
            "unrecorded": talk.unrecorded,
        }),
    )
}

/// The talk kept for the lineage.
pub fn kept(lineage: &Path) -> Option<Talk> {
    let value = super::request::read_json(&lineage.join(TALK_FILE))?;
    Some(Talk {
        owner: value["owner"].as_str()?.to_owned(),
        reply: value["reply"].as_str().map(str::to_owned),
        at_ms: value["atMs"].as_i64().unwrap_or(0),
        unrecorded: value["unrecorded"] == true,
    })
}

/// The section a successor reads.
pub fn render(talk: &Talk) -> String {
    let at = fgos_host_runtime::civil_time::format_unix_millis_rfc3339(talk.at_ms, 0)
        .unwrap_or_default();
    let recorded = if talk.unrecorded {
        "no (record it first)"
    } else {
        "yes"
    };
    format!(
        "{SECTION_HEADING}\n\nYour first reply to the owner says in a few lines where this talk stood and what is still open.\n\n- owner's last message at: {at}\n- recorded after it: {recorded}\n\nOwner's last message:\n\n{}\n\nLast reply of the previous session:\n\n{}\n",
        fenced(&talk.owner),
        talk.reply.as_deref().map_or("(none)".into(), fenced),
    )
}

/// What a rotation or sleep knows of a conversation head.
#[derive(Debug, Clone, Copy, Default)]
pub struct HoldFacts {
    pub pending_question: bool,
    pub unrecorded: bool,
    /// When the person last wrote.
    pub owner_at_ms: Option<i64>,
}

impl HoldFacts {
    pub fn open(&self, now_ms: i64, quiet_ms: i64) -> bool {
        self.pending_question
            || (self.unrecorded && self.owner_at_ms.is_some_and(|at| now_ms - at < quiet_ms))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    Go,
    Defer,
    /// Ask the head to record the talk, then look again.
    AskToRecord,
}

/// Whether a rotation that can wait goes now. An open talk defers it for at most `max_ms` from `since_ms` (the first
/// deferral); an unrecorded one is asked to record once (`asked_ms`) and given [`RECORD_GRACE_MS`]. A head that could
/// not be asked is retired after twice the bound.
pub fn hold(
    facts: HoldFacts,
    since_ms: i64,
    asked_ms: Option<i64>,
    now_ms: i64,
    quiet_ms: i64,
    max_ms: i64,
) -> Hold {
    let held = now_ms - since_ms;
    if facts.open(now_ms, quiet_ms) && held < max_ms {
        return Hold::Defer;
    }
    if !facts.unrecorded {
        return Hold::Go;
    }
    match asked_ms {
        Some(at) if now_ms - at < RECORD_GRACE_MS => Hold::Defer,
        Some(_) => Hold::Go,
        None if held < max_ms.saturating_mul(2) => Hold::AskToRecord,
        None => Hold::Go,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prompt(source: &str, text: &str) -> Value {
        json!({ "type": "user", "promptSource": source, "timestamp": "2026-12-26T01:00:00Z", "message": { "content": text } })
    }
    fn says(text: &str) -> Value {
        json!({ "type": "assistant", "message": { "id": text, "content": [{ "type": "text", "text": text }], "stop_reason": "end_turn" } })
    }
    fn runs(id: &str, command: &str) -> Value {
        json!({ "type": "assistant", "message": { "content": [{ "type": "tool_use", "id": id, "input": { "command": command } }] } })
    }
    fn talk(tag: &str, lines: &[Value]) -> Option<Talk> {
        let d = super::super::TestDir::new("rot-talk", tag);
        let t = d.join("t.jsonl");
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&t, text).unwrap();
        talk_of(&t)
    }

    #[test]
    fn the_persons_last_message_is_found_past_the_opening_and_the_lines_machines_put_in_the_prompt()
    {
        let opening = prompt("typed", "the launch brief");
        assert_eq!(talk("open", &[opening.clone(), says("ready")]), None);
        let got = talk(
            "person",
            &[
                opening,
                prompt("typed", "what about caching"),
                says("it stands open"),
                prompt("typed", "[fgOS] You have mail"),
                prompt("system", "a task ended"),
                says("read the mail"),
            ],
        )
        .unwrap();
        assert_eq!(
            (got.owner.as_str(), got.reply.as_deref(), got.unrecorded),
            ("what about caching", Some("read the mail"), true)
        );
    }

    #[test]
    fn a_talk_is_recorded_only_by_a_record_command_that_succeeded_after_the_persons_message() {
        let base = |after: Vec<Value>| {
            let mut lines = vec![
                prompt("typed", "brief"),
                runs("a", "fgos session save before"),
                prompt("typed", "decide x"),
            ];
            lines.extend(after);
            talk("rec", &lines).unwrap().unrecorded
        };
        assert!(base(vec![]));
        assert!(base(vec![runs("b", "fgos backlog show p-1")]));
        assert!(base(vec![
            runs("b", "fgos session save d --message m"),
            json!({ "type": "user", "message": { "content": [{ "type": "tool_result", "tool_use_id": "b", "is_error": true }] } }),
        ]));
        assert!(!base(vec![runs("b", "fgos session save d --message m")]));
    }

    #[test]
    fn an_open_talk_defers_until_the_bound_then_is_asked_to_record_once_and_then_goes() {
        const Q: i64 = 3_600_000;
        const M: i64 = 4 * Q;
        let chatting = HoldFacts {
            pending_question: false,
            unrecorded: true,
            owner_at_ms: Some(M),
        };
        let quiet = HoldFacts {
            owner_at_ms: Some(0),
            ..chatting
        };
        let at = |f, since, asked, now| hold(f, since, asked, now, Q, M);
        assert_eq!(at(chatting, M, None, M + 1), Hold::Defer);
        assert_eq!(at(chatting, 0, None, M + 1), Hold::AskToRecord);
        assert_eq!(at(quiet, M, None, M), Hold::AskToRecord);
        assert_eq!(at(quiet, M, Some(M), M + 1), Hold::Defer);
        assert_eq!(at(quiet, M, Some(M), M + RECORD_GRACE_MS), Hold::Go);
        assert_eq!(at(quiet, 0, None, 2 * M), Hold::Go);
        let asked = HoldFacts {
            pending_question: true,
            ..HoldFacts::default()
        };
        assert_eq!(at(asked, 0, None, M - 1), Hold::Defer);
        assert_eq!(at(asked, 0, None, M), Hold::Go);
        assert_eq!(at(HoldFacts::default(), 0, None, 0), Hold::Go);
    }

    #[test]
    fn a_kept_talk_is_redacted_and_renders_for_the_successor() {
        let d = super::super::TestDir::new("rot-talk", "keep");
        keep(
            &d,
            &Talk {
                owner: "use token=abc123 here".into(),
                reply: None,
                at_ms: 0,
                unrecorded: true,
            },
        )
        .unwrap();
        let shown = render(&kept(&d).unwrap());
        assert!(shown.starts_with(SECTION_HEADING));
        assert!(shown.contains("token=[redacted]") && shown.contains("record it first"));
    }
}

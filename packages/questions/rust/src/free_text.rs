//! The decision-question template check: the one rule for every door that asks the owner to decide. A question
//! carries five parts (what is happening, cause, options, recommendation, scope of the answer); the full template is
//! `core/skills/_shared/owner-communication.md#decision-question`.
//!
//! A part is found by a label line: a Markdown heading (`## Nguyên nhân`), or a line whose label is followed by `:`
//! or a dash (`2. **Cause:** ...`), so a sentence that merely starts with the word (`Lựa chọn (a) rẻ hơn`) does not
//! open a part. Its content runs until the next label line; echoing a part's hint does not count as content. Labels
//! are compared after NFC normalisation and lower-casing, with a letter-boundary check that understands every
//! script, so `nghị` is one word.
//!
//! The AskUserQuestion verdict ([`ask_verdict`]) judges the question the owner sees, with its options (part 3) and
//! the analysis written in this turn before it ([`text_of_this_turn`] over the transcript's tail). Reading the
//! transcript file is the caller's: this module reads no file.

use serde_json::Value;
use unicode_general_category::{get_general_category, GeneralCategory};
use unicode_normalization::UnicodeNormalization;

/// One part of the template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    pub key: &'static str,
    pub title: &'static str,
    pub hint: &'static str,
    /// Longest first where one label starts another, so the longer label wins.
    pub labels: &'static [&'static str],
}

pub const PARTS: [Part; 5] = [
    Part {
        key: "happening",
        title: "Chuyện gì đang xảy ra",
        hint: "1-2 câu, ngôn ngữ thường",
        labels: &["chuyện gì đang xảy ra", "chuyện gì", "what is happening"],
    },
    Part {
        key: "cause",
        title: "Nguyên nhân",
        hint: "đã kiểm bằng gì; chưa biết nguyên nhân thì chỉ xin phép điều tra",
        labels: &["nguyên nhân", "cause"],
    },
    Part {
        key: "options",
        title: "Các lựa chọn",
        hint: "2-4 lựa chọn, mỗi cái: làm gì, lợi, hại, giá (dòng code, thời gian, tầng bị đụng)",
        labels: &["các lựa chọn", "lựa chọn", "options"],
    },
    Part {
        key: "recommendation",
        title: "Khuyến nghị",
        hint: "chọn cái nào, vì sao",
        labels: &["khuyến nghị", "recommendation"],
    },
    Part {
        key: "scope",
        title: "Phạm vi của câu trả lời",
        hint: "đồng ý thì được làm gì, và không được làm gì",
        labels: &[
            "phạm vi của câu trả lời",
            "phạm vi",
            "scope of the answer",
            "scope",
        ],
    },
];

/// Every part's key: what a question outside a discovery-shaped stage must carry.
pub const ALL_KEYS: [&str; 5] = ["happening", "cause", "options", "recommendation", "scope"];
/// Discovery-shaped stages ask open questions whose options are not known yet, so only the parts every question
/// shares are required there.
const DISCOVERY_STAGES: [&str; 3] = ["discovery", "shape", "exploring"];
const DISCOVERY_KEYS: [&str; 3] = ["happening", "cause", "scope"];
/// A part shorter than this, in UTF-16 code units after trimming, is missing.
const MIN_PART_CONTENT: usize = 20;

/// The parts a question asked at `stage` must carry.
pub fn required_parts_for_stage(stage: &str) -> &'static [&'static str] {
    if DISCOVERY_STAGES.contains(&stage) {
        &DISCOVERY_KEYS
    } else {
        &ALL_KEYS
    }
}

fn normalize(text: &str) -> String {
    text.nfc().collect::<String>().to_lowercase()
}

/// Whitespace as the template's readers count it: Unicode white space and the byte-order mark.
fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

fn is_letter(c: char) -> bool {
    matches!(
        get_general_category(c),
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
    )
}

/// The line without its leading list, quote, heading and emphasis markers: `[ws>#*_-+]* (digits[.)] ws*)? [ws*_]*`.
fn strip_markers(line: &str) -> &str {
    let rest = line.trim_start_matches(|c: char| is_space(c) || ">#*_-+".contains(c));
    let digits = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    let rest = match digits.strip_prefix(['.', ')']) {
        Some(after) if digits.len() < rest.len() => after.trim_start_matches(is_space),
        _ => rest,
    };
    rest.trim_start_matches(|c: char| is_space(c) || c == '*' || c == '_')
}

/// The part a line opens and the content after its label, or `None` when the line is not a label line.
fn match_label(line: &str) -> Option<(&'static str, String)> {
    let is_heading = line.trim_start_matches(is_space).starts_with('#');
    let bare = normalize(strip_markers(line));
    for part in &PARTS {
        for label in part.labels {
            let Some(after) = bare.strip_prefix(label) else {
                continue;
            };
            let after = after.trim_start_matches(['*', '_']);
            // A letter right after the label makes it part of a longer word. An astral character is never read
            // as a letter here, as the check compares one UTF-16 unit.
            if after
                .chars()
                .next()
                .is_some_and(|c| (c as u32) <= 0xFFFF && is_letter(c))
            {
                continue;
            }
            let separated = after
                .trim_start_matches(is_space)
                .starts_with([':', '—', '–', '-']);
            if is_heading || trim(after).is_empty() || separated {
                let rest = after.trim_start_matches(|c: char| {
                    is_space(c) || matches!(c, '*' | '_' | ':' | '-' | '—' | '–')
                });
                return Some((part.key, rest.to_owned()));
            }
        }
    }
    None
}

/// The parts among `required` that `text` lacks or carries in under 20 characters, in template order.
pub fn missing_parts(text: &str, required: &[&str]) -> Vec<&'static Part> {
    let mut content: Vec<(&str, String)> = Vec::new();
    let mut current: Option<&str> = None;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some((key, rest)) = match_label(line) {
            current = Some(key);
            match content.iter_mut().find(|(k, _)| *k == key) {
                Some((_, held)) => held.push_str(&rest),
                None => content.push((key, rest)),
            }
        } else if let Some(key) = current {
            let held = &mut content.iter_mut().find(|(k, _)| *k == key).unwrap().1;
            held.push('\n');
            held.push_str(line);
        }
    }
    PARTS
        .iter()
        .filter(|part| required.contains(&part.key))
        .filter(|part| {
            let held = content
                .iter()
                .find(|(k, _)| *k == part.key)
                .map(|(_, v)| v.as_str())
                .unwrap_or("");
            let without_hint = held.replacen(&normalize(part.hint), "", 1);
            trim(&without_hint).encode_utf16().count() < MIN_PART_CONTENT
        })
        .collect()
}

/// The template for `required`, as a refusal teaches it.
pub fn describe(required: &[&str]) -> String {
    PARTS
        .iter()
        .filter(|part| required.contains(&part.key))
        .map(|part| format!("## {} — {}", part.title, part.hint))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The tool names that ask the owner a question.
const QUESTION_TOOLS: [&str; 3] = ["AskUserQuestion", "ask", "ask_question"];

/// A JSON value as text joins it: a string as itself, `null` as nothing.
fn js_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => items.iter().map(js_text).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

/// A JSON value as JavaScript's truth reads it.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// The assistant text written since the owner's last real message, from the tail of a JSONL transcript. Tool
/// results, meta entries (skill bodies, command caveats) and background-task notifications also arrive as user
/// entries; they do not end the turn. `None` when the tail holds an entry no turn can be read past (a JSON `null`).
pub fn text_of_this_turn(tail: &str) -> Option<String> {
    let mut texts: Vec<String> = Vec::new();
    for line in tail.split('\n').rev() {
        let Ok(entry) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if entry.is_null() {
            return None;
        }
        let content = &entry["message"]["content"];
        match entry["type"].as_str() {
            Some("user") => {
                let tool_result = content.as_array().is_some_and(|blocks| {
                    blocks
                        .iter()
                        .all(|b| b["type"].as_str() == Some("tool_result"))
                });
                let notification = content.as_str().is_some_and(|s| {
                    s.trim_start_matches(is_space)
                        .starts_with("<task-notification>")
                });
                if !tool_result && !truthy(&entry["isMeta"]) && !notification {
                    break;
                }
            }
            Some("assistant") => {
                if let Some(blocks) = content.as_array() {
                    for block in blocks.iter().rev() {
                        if block["type"].as_str() == Some("text") && truthy(&block["text"]) {
                            texts.push(js_text(&block["text"]));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    texts.reverse();
    Some(texts.join("\n"))
}

/// Whether a tool call asks the owner a question: only these calls are judged.
pub fn is_question_tool(tool_name: Option<&str>) -> bool {
    tool_name.is_some_and(|name| QUESTION_TOOLS.contains(&name))
}

/// The verdict on one question tool call: `None` lets it through, `Some(reason)` refuses it. `turn_text` is what
/// [`text_of_this_turn`] read, or empty when there is no readable transcript.
pub fn ask_verdict(tool_name: Option<&str>, tool_input: &Value, turn_text: &str) -> Option<String> {
    if !is_question_tool(tool_name) {
        return None;
    }
    let mut parts: Vec<String> = vec![turn_text.to_owned()];
    for question in tool_input["questions"].as_array().into_iter().flatten() {
        if truthy(&question["question"]) {
            parts.push(js_text(&question["question"]));
        }
        let options = question["options"].as_array().filter(|o| !o.is_empty());
        parts.push(match options {
            Some(options) => format!(
                "Options:\n{}",
                options
                    .iter()
                    .map(|o| format!("- {}: {}", js_text(&o["label"]), js_text(&o["description"])))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
            None => String::new(),
        });
    }
    parts.retain(|p| !p.is_empty());
    let missing = missing_parts(&parts.join("\n"), &ALL_KEYS);
    if missing.is_empty() {
        return None;
    }
    let titles = missing
        .iter()
        .map(|part| part.title)
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "write the analysis before asking. Missing parts of the decision-question template: {titles}. Write each as a \
         labeled part in your message (or in the question), then ask again:\n{}",
        describe(&ALL_KEYS)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_before_a_label_are_stripped_but_a_lone_number_stays() {
        assert_eq!(strip_markers("  > ## 2. **Cause:** x"), "Cause:** x");
        assert_eq!(strip_markers("1) What"), "What");
        assert_eq!(strip_markers("2026 was"), "2026 was");
    }
}

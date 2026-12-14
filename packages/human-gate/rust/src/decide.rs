//! `decide_v0`: whether a guarded step may run without asking a human.
//!
//! A port of the Node deciders `canAutoApprove` and `canAutoApproveMergedGate` (both gates, one function). Every
//! check can only push toward asking: a risk keyword in the item's own words, a size the level does not cover, an
//! open item in the gated artifact, and (plan gate) any cost verdict other than `REVERSIBLE`.

use crate::subject::{Subject, SubjectKind, WorkFacts};
use serde::Serialize;

/// The gate-bypass levels, lowest first. The host reads a project's level from its config (`gateBypass.level`,
/// whose schema admits only these names) and passes it in; the door never reads config itself.
pub const LEVELS: &[&str] = &["off", "light", "standard", "heavy"];
/// The level when none can be read: the door fails closed toward asking.
pub const DEFAULT_LEVEL: &str = "off";

/// Item sizes, lightest first; a level covers its own size and every lighter one.
pub const SIZES: &[&str] = &["light", "standard", "heavy"];

/// The only cost verdict that lets the plan gate pass.
pub const COST_REVERSIBLE: &str = "REVERSIBLE";

/// The heavy-risk words (English and Vietnamese) whose presence in an item's own words always asks.
pub const HEAVY_KEYWORDS: &[&str] = &[
    "security",
    "bảo mật",
    "auth",
    "authentication",
    "payment",
    "thanh toán",
    "migration",
    "schema",
    "data loss",
    "mất dữ liệu",
    "breaking change",
    "production incident",
    "sự cố",
    "irreversible",
    "không thể hoàn tác",
    "credentials",
    "secret",
    "encryption",
    "mã hóa",
    "delete",
    "xóa dữ liệu",
    "external system",
    "external api",
    "third-party",
    "webhook",
    "hệ thống ngoài",
    "bên thứ ba",
    "remove validation",
    "skip validation",
    "bypass validation",
    "bỏ kiểm tra",
    "bỏ qua kiểm tra",
    "audit",
    "kiểm toán",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Auto,
    Ask,
}

/// The verdict and every reason that asks (empty when the step may run alone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub decision: Verdict,
    pub reasons: Vec<String>,
}

/// Decides one gate at `level`. A merge or Workflow step always asks (`kind-always-asks`). Reasons, in check order:
/// `work-facts-missing`, `risk-keyword:<word>`,
/// `size-not-covered`, `open-items`, `cost-not-reversible`.
pub fn decide_v0(subject: &Subject, level: &str) -> Decision {
    let mut reasons = Vec::new();
    let empty = WorkFacts::default();
    if !matches!(subject.kind, SubjectKind::Context | SubjectKind::Plan) {
        return Decision {
            decision: Verdict::Ask,
            reasons: vec!["kind-always-asks".to_owned()],
        };
    }
    let hint = &subject.hint;
    let work = hint.work.as_ref().unwrap_or_else(|| {
        reasons.push("work-facts-missing".to_owned());
        &empty
    });
    let haystack = haystack(subject, work);
    if let Some(keyword) = HEAVY_KEYWORDS
        .iter()
        .find(|keyword| matches_keyword(&haystack, keyword))
    {
        reasons.push(format!("risk-keyword:{keyword}"));
    }
    if !size_covered(work.size.as_deref(), level) {
        reasons.push("size-not-covered".to_owned());
    }
    let gated = match subject.kind {
        SubjectKind::Plan => hint.plan_text.as_deref(),
        _ => hint.artifact_text.as_deref(),
    };
    if has_open_items(gated) {
        reasons.push("open-items".to_owned());
    }
    if subject.kind == SubjectKind::Plan && hint.cost.as_deref() != Some(COST_REVERSIBLE) {
        reasons.push("cost-not-reversible".to_owned());
    }
    Decision {
        decision: if reasons.is_empty() {
            Verdict::Auto
        } else {
            Verdict::Ask
        },
        reasons,
    }
}

/// The words the keyword floor reads. Context: the item's title and description. Plan: those, plus the item's
/// footprint and each child's title, verify, action and footprint; never the plan's narrative prose. Citations
/// are stripped from the title and description only.
fn haystack(subject: &Subject, work: &WorkFacts) -> String {
    match subject.kind {
        SubjectKind::Plan => {
            let mut parts = vec![
                strip_citations(&work.title),
                strip_citations(&work.description),
            ];
            parts.extend(work.footprint.iter().cloned());
            for child in &subject.hint.child_specs {
                parts.extend(
                    [&child.title, &child.verify, &child.action]
                        .into_iter()
                        .flatten()
                        .cloned(),
                );
                parts.extend(child.footprint.iter().cloned());
            }
            parts.join("\n")
        }
        _ => strip_citations(&format!("{}\n{}", work.title, work.description)),
    }
}

/// Whether `level` covers `size`: `off` covers nothing, any other level covers its own size and every lighter
/// one; an unknown size or level is never covered.
fn size_covered(size: Option<&str>, level: &str) -> bool {
    let size_rank = size.and_then(|s| SIZES.iter().position(|x| *x == s));
    let level_rank = LEVELS.iter().position(|x| *x == level);
    match (size_rank, level_rank) {
        (Some(size), Some(level)) => level > 0 && size < level,
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------
// Text rules, ported character for character from the JavaScript regular expressions.

/// JavaScript's `\s`.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// A JavaScript line terminator (what `^` and `$` stop at in multiline mode).
fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// JavaScript's ASCII `\w`.
fn is_ascii_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether the ASCII-case-insensitive `literal` starts at `at`.
fn starts_with_ascii_ci(chars: &[char], at: usize, literal: &str) -> bool {
    let mut i = at;
    for l in literal.chars() {
        match chars.get(i) {
            Some(c) if c.eq_ignore_ascii_case(&l) => i += 1,
            _ => return false,
        }
    }
    true
}

/// Removes citations so a cited file name is no risk word: backtick spans, then bare file names with a known
/// extension (`AUDIT.md`), each replaced by a space.
fn strip_citations(text: &str) -> String {
    let mut spans = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let Some(close) = rest[open + 1..].find('`') else {
            break;
        };
        spans.push_str(&rest[..open]);
        spans.push(' ');
        rest = &rest[open + 1 + close + 1..];
    }
    spans.push_str(rest);
    strip_file_names(&spans)
}

const CITED_EXTENSIONS: &[&str] = &["md", "mjs", "js", "cjs", "ts", "json", "yml", "yaml", "txt"];

/// `\b[\w-]+\.(md|mjs|js|cjs|ts|json|yml|yaml|txt)\b`, case-insensitive, every match replaced by a space.
fn strip_file_names(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let word_at = |i: usize| chars.get(i).is_some_and(|c| is_ascii_word(*c));
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let boundary = (i > 0 && word_at(i - 1)) != word_at(i);
        let mut end = i;
        while chars
            .get(end)
            .is_some_and(|c| is_ascii_word(*c) || *c == '-')
        {
            end += 1;
        }
        let matched = (boundary && end > i && chars.get(end) == Some(&'.'))
            .then(|| {
                CITED_EXTENSIONS.iter().find_map(|ext| {
                    let after = end + 1 + ext.len();
                    (starts_with_ascii_ci(&chars, end + 1, ext) && !word_at(after)).then_some(after)
                })
            })
            .flatten();
        match matched {
            Some(after) => {
                out.push(' ');
                i = after;
            }
            None => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

/// Whether `keyword` stands as a whole word or phrase in `text`, case-insensitively: the characters around it are
/// not letters, digits or `_` (Unicode-aware, so Vietnamese diacritics bound words correctly).
fn matches_keyword(text: &str, keyword: &str) -> bool {
    let lower = |s: &str| -> Vec<char> { s.chars().flat_map(char::to_lowercase).collect() };
    let (text, keyword) = (lower(text), lower(keyword));
    if keyword.is_empty() || keyword.len() > text.len() {
        return false;
    }
    let inside_word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric() || *c == '_');
    (0..=text.len() - keyword.len()).any(|at| {
        text[at..at + keyword.len()] == keyword[..]
            && !(at > 0 && inside_word(text.get(at - 1)))
            && !inside_word(text.get(at + keyword.len()))
    })
}

/// The mechanical completeness check of a gated artifact: true (asks) on a real `TODO:`/`FIXME(...)` marker, on a
/// missing `## Outstanding questions` section, or on one whose body does not start with `None`. No text asks.
fn has_open_items(text: Option<&str>) -> bool {
    let Some(text) = text else {
        return true;
    };
    let chars: Vec<char> = text.chars().collect();
    if has_marker(&chars) {
        return true;
    }
    match outstanding_body(&chars) {
        None => true,
        Some(body) => {
            let body: String = body.iter().collect();
            let body: Vec<char> = body.trim_matches(is_js_space).chars().collect();
            !(starts_with_ascii_ci(&body, 0, "none")
                && !body.get(4).is_some_and(|c| is_ascii_word(*c)))
        }
    }
}

/// `/\b(TODO|FIXME)\s*[:(]/i`.
fn has_marker(chars: &[char]) -> bool {
    (0..chars.len()).any(|at| {
        if at > 0 && is_ascii_word(chars[at - 1]) {
            return false;
        }
        ["todo", "fixme"].iter().any(|word| {
            if !starts_with_ascii_ci(chars, at, word) {
                return false;
            }
            let mut i = at + word.len();
            while chars.get(i).is_some_and(|c| is_js_space(*c)) {
                i += 1;
            }
            matches!(chars.get(i), Some(':' | '('))
        })
    })
}

/// The body of the first `## Outstanding questions` section:
/// `/^##\s*Outstanding questions\s*$([\s\S]*?)(?=^##\s|$(?![\s\S]))/im`.
fn outstanding_body(chars: &[char]) -> Option<&[char]> {
    let line_start = |i: usize| i == 0 || is_line_terminator(chars[i - 1]);
    let heading = |at: usize| -> Option<usize> {
        if !(line_start(at) && chars.get(at) == Some(&'#') && chars.get(at + 1) == Some(&'#')) {
            return None;
        }
        let mut i = at + 2;
        while chars.get(i).is_some_and(|c| is_js_space(*c)) {
            i += 1;
        }
        if !starts_with_ascii_ci(chars, i, "outstanding questions") {
            return None;
        }
        let from = i + "outstanding questions".len();
        let mut run_end = from;
        while chars.get(run_end).is_some_and(|c| is_js_space(*c)) {
            run_end += 1;
        }
        // `\s*$`: the longest whitespace run that ends at a line end.
        if run_end == chars.len() {
            return Some(run_end);
        }
        (from..run_end)
            .rev()
            .find(|t| is_line_terminator(chars[*t]))
    };
    let next_section = |i: usize| {
        line_start(i)
            && chars.get(i) == Some(&'#')
            && chars.get(i + 1) == Some(&'#')
            && chars.get(i + 2).is_some_and(|c| is_js_space(*c))
    };
    let start = (0..chars.len()).find_map(heading)?;
    let end = (start..chars.len())
        .find(|i| next_section(*i))
        .unwrap_or(chars.len());
    Some(&chars[start..end])
}

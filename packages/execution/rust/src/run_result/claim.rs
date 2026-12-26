//! The worker's agent-result claim: its v2 shape, the instructions derived from that same shape, and who must
//! assess. A claim is untrusted input; this module creates no proof, evidence or Run Result.

use super::js::{js_json, non_empty_string, plain_object, str_of};
use super::vocabulary::ASSESSMENT_VERDICTS;
use serde_json::Value;

pub const AGENT_RESULT_CLAIM_CONTRACT_ID: &str = "agent-result-claim";
pub const AGENT_RESULT_CLAIM_CONTRACT_VERSION: u64 = 2;
pub const ALLOWED_AGENT_CLAIM_STATUSES: [&str; 4] = ["done", "blocked", "failed", "no-evidence"];
/// Bounds on the worker's friction list: the entries recorded per claim, and the length of kind, layer and errorClass.
pub const CLAIM_FRICTIONS_MAX: usize = 5;
pub const CLAIM_FRICTION_FIELD_MAX: usize = 80;
/// The claim field by which a worker says the brief or a premise of it is wrong.
pub const WRONG_BRIEF_FIELD: &str = "wrongBrief";
/// The field `assessment.verdict` of a claim, named in its instructions and its refusals.
pub const ASSESSMENT_VERDICT_PATH: &str = "assessment.verdict";

/// One field of the claim, with the words the worker is told.
pub struct ClaimFieldRule {
    pub path: &'static str,
    pub description: String,
}

/// The rules of every claim field, in the order the worker reads them.
pub fn claim_field_rules() -> Vec<ClaimFieldRule> {
    let rule = |path: &'static str, description: String| ClaimFieldRule { path, description };
    vec![
        rule("status", format!("exactly one of: {}", ALLOWED_AGENT_CLAIM_STATUSES.join(" | "))),
        rule("summary", "a required non-empty string".to_string()),
        rule("blocker", "a non-empty string when status is \"blocked\"".to_string()),
        rule("error", "a non-empty string or object when status is \"failed\"".to_string()),
        rule("evidenceRefs", "an array of non-empty strings if provided".to_string()),
        rule(WRONG_BRIEF_FIELD, "{\"problem\": a non-empty string, \"evidence\": a non-empty array of non-empty strings} if provided, and only with status \"blocked\"".to_string()),
        // A request, not a write: files outside the declared write scope the worker needed and left alone.
        // Never checked, so a claim that carries it is exactly as valid as one that does not.
        rule("needsWrites", "an array of repo-relative paths if provided: files outside your write scope you needed to write and did not".to_string()),
        // A side channel recorded after the outcome is settled; a malformed entry, or one past the limit, is
        // skipped there and never makes the claim invalid.
        rule(
            "frictions",
            format!(
                "an array of at most {CLAIM_FRICTIONS_MAX} entries if provided: each obstacle you met (a workaround, conflicting rules, a missing tool, a wrong or stale doc, a wait or retry) as {{\"kind\": bug|instability|missing|awkward|doc, \"layer\": <the layer it sits in>, \"errorClass\": <a short lowercase-hyphenated signature naming the kind of obstacle, the same one each time the same obstacle recurs>, \"detail\": <one or two sentences>}}; kind, layer and errorClass are single lines of at most {CLAIM_FRICTION_FIELD_MAX} characters that do not start with \"-\"; entries past the limit are dropped and recording never changes your result"
            ),
        ),
    ]
}

/// One control character found raw inside a JSON string of a claim and escaped for parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimRepair {
    /// 1-based line and column (in bytes) of the character in the stored claim.
    pub line: usize,
    pub column: usize,
    /// The character's code point.
    pub code: u8,
}

/// The one repair a claim parse allows: control characters (below U+0020) written raw inside JSON strings are
/// escaped. Returns the escaped copy and where each repair was made, or `None` when nothing needed repair. The
/// stored bytes are never rewritten; the caller parses the copy. Any other fault stays a fault.
pub fn repair_claim_control_chars(bytes: &[u8]) -> Option<(Vec<u8>, Vec<ClaimRepair>)> {
    let mut out = Vec::with_capacity(bytes.len() + 8);
    let mut repairs = Vec::new();
    let (mut in_string, mut escaped) = (false, false);
    let (mut line, mut column) = (1usize, 0usize);
    for &b in bytes {
        column += 1;
        if in_string && !escaped && b < 0x20 {
            repairs.push(ClaimRepair {
                line,
                column,
                code: b,
            });
            match b {
                b'\n' => out.extend_from_slice(b"\\n"),
                b'\r' => out.extend_from_slice(b"\\r"),
                b'\t' => out.extend_from_slice(b"\\t"),
                _ => out.extend_from_slice(format!("\\u{b:04x}").as_bytes()),
            }
        } else {
            out.push(b);
        }
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
        } else if b == b'"' {
            in_string = true;
        }
        if b == b'\n' {
            line += 1;
            column = 0;
        }
    }
    (!repairs.is_empty()).then_some((out, repairs))
}

/// The report that goes with a claim: `result-<N>.json` pairs with `report-<N>.md` beside it (the agent protocol's names).
pub fn claim_report_path(claim_path: &str) -> String {
    let (dir, base) = match claim_path.rfind('/') {
        Some(at) => (&claim_path[..at], &claim_path[at + 1..]),
        None => ("", claim_path),
    };
    let round = base
        .strip_prefix("result-")
        .and_then(|rest| rest.strip_suffix(".json"))
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or("1");
    // `path.join(dirname, name)`: a bare name has dirname ".", which joins away.
    match (claim_path.rfind('/'), dir) {
        (None, _) => format!("report-{round}.md"),
        (Some(_), "") => format!("/report-{round}.md"),
        (Some(_), dir) => format!("{dir}/report-{round}.md"),
    }
}

/// What the claim's assignment says about who judges: the declared role, the operation and, for a seat of a unit
/// run, whether its posture is a verdict.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClaimContext {
    pub role: Option<String>,
    pub operation: Option<String>,
    /// `Some` when the assignment names a posture; true when that posture is a verdict.
    pub posture_verdict: Option<bool>,
}

/// Whether the assignment's result is a checker's verdict. A seat of a unit run says so through its posture
/// (`tester` is a checker seat whose posture is not a verdict); an assignment that names no posture, such as a
/// domain operation's, is a verdict when its declared role is a checker role.
pub fn is_verdict_seat(context: &ClaimContext) -> bool {
    match context.posture_verdict {
        Some(verdict) => verdict,
        None => matches!(context.role.as_deref(), Some("reviewer" | "red-team")),
    }
}

pub fn is_assessment_required(context: &ClaimContext) -> bool {
    is_verdict_seat(context)
        || context
            .operation
            .as_deref()
            .is_some_and(|op| op.contains("recheck"))
}

/// Render only claim instructions. Callers own artifact paths and surrounding prose.
pub fn render_agent_result_claim_instructions(context: &ClaimContext) -> String {
    let mut lines = vec![format!(
        "- \"contract\" may be omitted only for legacy claim input; for v2 use {{\"id\":\"{AGENT_RESULT_CLAIM_CONTRACT_ID}\",\"version\":{AGENT_RESULT_CLAIM_CONTRACT_VERSION}}}"
    )];
    lines.extend(
        claim_field_rules()
            .iter()
            .map(|field| format!("- \"{}\" must be {}", field.path, field.description)),
    );
    lines.push("- Nothing in this claim is proof; evidenceRefs remain untrusted until independently validated".to_string());
    if is_assessment_required(context) {
        lines.push(format!(
            "- \"{ASSESSMENT_VERDICT_PATH}\" is required for this assessment role and must be one of: {}",
            ASSESSMENT_VERDICTS.join(" | ")
        ));
    }
    lines.join("\n")
}

/// The answer of [`validate_agent_result_claim_contract`]: `reason` names the first rule a refused claim broke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimValidation {
    pub valid: bool,
    pub reason: Option<String>,
}

fn refuse(reason: String) -> ClaimValidation {
    ClaimValidation {
        valid: false,
        reason: Some(reason),
    }
}

/// Validate an untrusted claim. A missing `contract` is read as a legacy claim and checked only against the legacy
/// fields; it is never upgraded to a v2 claim or proof. A present contract must be exactly this v2 contract.
/// Unknown fields, including the optional passive `stance`, never change validity.
pub fn validate_agent_result_claim_contract(
    value: &Value,
    context: &ClaimContext,
) -> ClaimValidation {
    let Some(claim) = value.as_object() else {
        return refuse("agent-result.json must be a JSON object".to_string());
    };
    let legacy = !claim.contains_key("contract");
    if !legacy {
        let contract = claim.get("contract");
        let exact = plain_object(contract)
            && contract.and_then(|c| c.get("id")).and_then(Value::as_str)
                == Some(AGENT_RESULT_CLAIM_CONTRACT_ID)
            && contract
                .and_then(|c| c.get("version"))
                .and_then(Value::as_u64)
                == Some(AGENT_RESULT_CLAIM_CONTRACT_VERSION);
        if !exact {
            return refuse(format!(
                "agent-result.json contract must be {{id:\"{AGENT_RESULT_CLAIM_CONTRACT_ID}\",version:{AGENT_RESULT_CLAIM_CONTRACT_VERSION}}}"
            ));
        }
    }
    let rules = claim_field_rules();
    let description = |path: &str| {
        rules
            .iter()
            .find(|r| r.path == path)
            .map(|r| r.description.clone())
            .unwrap_or_default()
    };
    let status = str_of(claim.get("status"));
    if !status.is_some_and(|s| ALLOWED_AGENT_CLAIM_STATUSES.contains(&s)) {
        return refuse(format!(
            "agent-result.json status must be one of [{}]; got: {}",
            ALLOWED_AGENT_CLAIM_STATUSES.join(", "),
            js_json(claim.get("status"))
        ));
    }
    if !non_empty_string(claim.get("summary")) {
        return refuse(format!(
            "agent-result.json requires non-empty summary ({})",
            description("summary")
        ));
    }
    if status == Some("blocked") && !non_empty_string(claim.get("blocker")) {
        return refuse(format!(
            "agent-result.json with status \"blocked\" requires blocker: {}",
            description("blocker")
        ));
    }
    let error = claim.get("error");
    let valid_error = if legacy {
        non_empty_string(error)
    } else {
        non_empty_string(error) || plain_object(error)
    };
    if status == Some("failed") && !valid_error {
        return refuse(format!(
            "agent-result.json with status \"failed\" requires error: {}",
            description("error")
        ));
    }
    if let Some(refs) = claim.get("evidenceRefs") {
        let all_text = refs
            .as_array()
            .is_some_and(|items| items.iter().all(|r| non_empty_string(Some(r))));
        if !all_text {
            return refuse(format!(
                "agent-result.json evidenceRefs must be {}",
                description("evidenceRefs")
            ));
        }
    }
    if let Some(wrong) = claim.get(WRONG_BRIEF_FIELD).filter(|w| !w.is_null()) {
        let shaped = non_empty_string(wrong.get("problem"))
            && wrong
                .get("evidence")
                .and_then(Value::as_array)
                .is_some_and(|e| !e.is_empty() && e.iter().all(|r| non_empty_string(Some(r))));
        if status != Some("blocked") || !shaped {
            return refuse(format!(
                "agent-result.json {WRONG_BRIEF_FIELD} must be {}",
                description(WRONG_BRIEF_FIELD)
            ));
        }
    }
    if !legacy && is_assessment_required(context) {
        let verdict = claim
            .get("assessment")
            .filter(|a| plain_object(Some(a)))
            .and_then(|a| a.get("verdict"))
            .and_then(Value::as_str);
        if !verdict.is_some_and(|v| ASSESSMENT_VERDICTS.contains(&v)) {
            return refuse(format!(
                "agent-result.json for this assessment role requires {ASSESSMENT_VERDICT_PATH} one of [{}]",
                ASSESSMENT_VERDICTS.join(", ")
            ));
        }
    }
    ClaimValidation {
        valid: true,
        reason: None,
    }
}

/// Whether a text string constitutes substantive agent report content. Placeholders (TODO, TBD, N/A, ...) and
/// headings alone are not; a one-word answer (OK, YES, NO) is, since it states what was answered.
pub fn is_substantive_report_text(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_lowercase();
    // `^(todo|n/?a|none|tbd|placeholder|null|undefined)[\s.!\-:#]*$`
    let bare = [
        "todo",
        "n/a",
        "na",
        "none",
        "tbd",
        "placeholder",
        "null",
        "undefined",
    ];
    for word in bare {
        if let Some(rest) = lower.strip_prefix(word) {
            if rest
                .chars()
                .all(|c| c.is_whitespace() || matches!(c, '.' | '!' | '-' | ':' | '#'))
            {
                return false;
            }
        }
    }
    let words = upper_words(trimmed);
    if words.is_empty() {
        return false;
    }
    const GENERIC: [&str; 29] = [
        "TODO",
        "N",
        "A",
        "NA",
        "NONE",
        "TBD",
        "PLACEHOLDER",
        "NULL",
        "UNDEFINED",
        "DONE",
        "PASSED",
        "PASS",
        "FAIL",
        "FAILED",
        "REJECTED",
        "READY",
        "SUMMARY",
        "VERDICT",
        "REPORT",
        "STATUS",
        "RESULT",
        "RESULTS",
        "CHECK",
        "TITLE",
        "HEADER",
        "NOTES",
        "NOTE",
        "DETAILS",
        "FINDINGS",
    ];
    let non_generic = words
        .iter()
        .filter(|w| !GENERIC.contains(&w.as_str()))
        .count();
    if non_generic == 0 {
        return false;
    }
    let explicit_placeholder = has_placeholder_word(&lower);
    !(explicit_placeholder && non_generic < 3)
}

/// `trimmed.toUpperCase().match(/\b[A-Z0-9_-]+\b/g)`: runs of `[A-Z0-9_-]` that start and end on a word boundary.
fn upper_words(text: &str) -> Vec<String> {
    let upper = text.to_uppercase();
    let chars: Vec<char> = upper.chars().collect();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let in_class = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-';
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !in_class(chars[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < chars.len() && in_class(chars[j]) {
            j += 1;
        }
        // Trim to boundaries: `\b` sits between a word character and a non-word one (or an edge).
        let mut s = i;
        let mut e = j;
        while s < e && !is_word(chars[s]) {
            s += 1;
        }
        while e > s && !is_word(chars[e - 1]) {
            e -= 1;
        }
        if s < e {
            out.push(chars[s..e].iter().collect());
        }
        i = j;
    }
    out
}

/// `/\b(todo|n\/?a|none|tbd|placeholder)\b/i`
fn has_placeholder_word(lower: &str) -> bool {
    let chars: Vec<char> = lower.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    for word in ["todo", "n/a", "na", "none", "tbd", "placeholder"] {
        let w: Vec<char> = word.chars().collect();
        let mut i = 0;
        while i + w.len() <= chars.len() {
            if chars[i..i + w.len()] == w[..] {
                let before = i == 0 || !is_word(chars[i - 1]);
                let after = i + w.len() == chars.len() || !is_word(chars[i + w.len()]);
                let first_word = is_word(w[0]);
                let last_word = is_word(w[w.len() - 1]);
                if (!first_word || before) && (!last_word || after) {
                    return true;
                }
            }
            i += 1;
        }
    }
    false
}

/// The claim context an assignment gives (`role`, `operation`, and a posture when it names one).
pub fn claim_context_of(assignment: &Value) -> ClaimContext {
    ClaimContext {
        role: assignment
            .get("role")
            .and_then(Value::as_str)
            .map(str::to_string),
        operation: assignment
            .get("operation")
            .and_then(Value::as_str)
            .map(str::to_string),
        posture_verdict: assignment
            .get("posture")
            .filter(|p| !p.is_null() && *p != &Value::Bool(false))
            .map(|p| p.get("verdict") == Some(&Value::Bool(true))),
    }
}

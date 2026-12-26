//! The evidence shape a review or validate claim must carry before its verdict counts: the mechanical part of what
//! the `review-item` and `validate-plan` task specs ask, read from the worker's claim and report. A verdict whose
//! claim lacks the shape is not a receipt; the case settle marks it (`packages/workflow/rust/src/admission/port.rs`).
//!
//! The rules are the ones the Node operation choice held (`src/runner/operation-choice.mjs`, deleted in
//! `471aa547aa`): a review cites a candidate diff and a verify result in `evidenceRefs` and carries a finding table its
//! verdict agrees with (only an open P0 or P1 row makes it `findings`); a validation scores the six
//! reality-gate dimensions, each PASS or FAIL with a concrete citation, and backs every medium+ risk the plan names
//! with a cited feasibility row; a plan check answers "still needed" and "still true", each with a concrete
//! citation. A validation or a plan check may carry them as structured claim keys (`realityGate`,
//! `feasibilityMatrix`, `planCheck`) or as lines of its report. Nothing here resolves a ref against a branch, and nothing here is
//! proof: it only refuses a claim that does not even say what it stands on. All text read is untrusted data.

use serde_json::Value;

/// The result kind of a review.
pub const REVIEW_VERDICT: &str = "review-verdict";
/// The result kind of a plan validation.
pub const GATE_VERDICT: &str = "gate-verdict";
/// The result kind of the short check that a ready plan still holds.
pub const PLAN_CHECK: &str = "plan-check";
/// The declared proof of an operation that owes no evidence shape.
pub const NO_PROOF: &str = "none";
/// What a Workflow activity's `proof` may say: a shape [`evidence_gaps`] checks, or none.
pub const PROOF_KINDS: [&str; 4] = [REVIEW_VERDICT, GATE_VERDICT, PLAN_CHECK, NO_PROOF];

/// The six reality-gate dimensions, each as the words that name it.
const GATE_DIMENSIONS: [(&str, &[&str]); 6] = [
    ("mode fit", &["mode"]),
    ("repo fit", &["repo"]),
    ("assumptions", &["assumption"]),
    ("smaller path", &["smaller path"]),
    ("proof surface", &["proof surface"]),
    ("impact-analysis posture", &["impact"]),
];
/// The two answers of a plan check.
const PLAN_CHECK_ANSWERS: [&str; 2] = ["still needed", "still true"];
const PLACEHOLDERS: [&str; 14] = [
    "none",
    "n/a",
    "todo",
    "tbd",
    "placeholder",
    "dummy",
    "unknown",
    "null",
    "undefined",
    "made-up",
    "made-up-ref",
    "fake",
    "foo",
    "bar",
];
const FILE_EXTENSIONS: [&str; 15] = [
    "js", "mjs", "cjs", "ts", "jsx", "tsx", "py", "json", "md", "yaml", "yml", "go", "rs", "c",
    "toml",
];
const EVIDENCE_PREFIXES: [&str; 4] = ["evidence", "diff", "verify", "test"];
const CITE_PREFIXES: [&str; 9] = [
    "citation", "cite", "ref", "file", "command", "doc", "proof", "src", "verified",
];
const COMMANDS: [&str; 11] = [
    "node", "npm", "pnpm", "yarn", "git", "fgos", "bash", "sh", "make", "cargo", "rg",
];
/// The finding table of a review: each row's severity, route and disposition. `open` is the reviewer's own mark; the
/// others are the driver's (`core/instructions/driver-discipline.md`). Only an open P0 or P1 blocks.
const SEVERITIES: [&str; 4] = ["P0", "P1", "P2", "P3"];
const BLOCKING: [&str; 2] = ["P0", "P1"];
const ROUTES: [&str; 3] = ["patch", "decision-needed", "defer"];
const DISPOSITIONS: [&str; 4] = ["open", "accepted", "rejected", "deferred"];
const CLOSED: [&str; 2] = ["rejected", "deferred"];
const MEDIUM_PLUS: [&str; 6] = ["medium", "med", "high", "critical", "severe", "extreme"];
const BELOW_MEDIUM: [&str; 4] = ["low", "light", "none", "negligible"];

/// What a claim's evidence is read from: the claim JSON, the report text, the plan the validation judged, and whether
/// a repo-relative path exists (a cited file must).
pub struct EvidenceInput<'a> {
    pub claim: Option<&'a Value>,
    pub report: Option<&'a str>,
    pub plan: Option<&'a str>,
    pub exists: &'a dyn Fn(&str) -> bool,
}

/// What the claim of an operation with `result_kind` lacks, one sentence per gap; empty when its shape is complete or
/// the kind asks for none.
pub fn evidence_gaps(result_kind: &str, input: &EvidenceInput<'_>) -> Vec<String> {
    match result_kind {
        REVIEW_VERDICT => review_gaps(input.claim),
        GATE_VERDICT => validation_gaps(input),
        PLAN_CHECK => plan_check_gaps(input),
        _ => Vec::new(),
    }
}

fn review_gaps(claim: Option<&Value>) -> Vec<String> {
    let refs: Vec<&str> = claim
        .and_then(|c| c.get("evidenceRefs"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .collect();
    let mut gaps = Vec::new();
    if !refs.iter().any(|r| is_diff_ref(r)) {
        gaps.push(
            "evidenceRefs names no candidate diff (evidence:candidate-diff or diff:<ref>)"
                .to_string(),
        );
    }
    if !refs.iter().any(|r| is_verify_ref(r)) {
        gaps.push(
            "evidenceRefs names no verify result (evidence:verify-<ref>, verify:<ref> or test:<ref>)".to_string(),
        );
    }
    gaps.extend(finding_table_gaps(claim));
    gaps
}

/// What the finding table of a review claim lacks: a verdict it can agree with, the table itself, a well-formed row
/// (named by its id, or its position when it has none), and agreement between the verdict and the open P0/P1 rows.
fn finding_table_gaps(claim: Option<&Value>) -> Vec<String> {
    let mut gaps = Vec::new();
    let verdict = claim
        .and_then(|c| c.get("assessment"))
        .and_then(|a| a.get("verdict"))
        .and_then(Value::as_str)
        .filter(|v| matches!(*v, "pass" | "findings"));
    if verdict.is_none() {
        gaps.push("assessment.verdict names neither pass nor findings".to_string());
    }
    let Some(rows) = claim
        .and_then(|c| c.get("findings"))
        .and_then(Value::as_array)
    else {
        gaps.push(
            "the claim names no finding table (findings: [{id, severity, route, evidence, disposition}]; an empty list on pass)"
                .to_string(),
        );
        return gaps;
    };
    let mut blocking: Vec<&str> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let id = row_text(row, "id").filter(|id| real_value(id));
        let name = id.map_or_else(|| format!("row {}", i + 1), |id| format!("\"{id}\""));
        let mut bad: Vec<&str> = Vec::new();
        if id.is_none() {
            bad.push("id");
        }
        let severity = row_text(row, "severity").filter(|s| SEVERITIES.contains(s));
        let disposition = row_text(row, "disposition").filter(|d| DISPOSITIONS.contains(d));
        for (key, ok) in [
            ("severity", severity.is_some()),
            (
                "route",
                row_text(row, "route").is_some_and(|r| ROUTES.contains(&r)),
            ),
            (
                "evidence",
                row_text(row, "evidence").is_some_and(real_value),
            ),
            ("disposition", disposition.is_some()),
        ] {
            if !ok {
                bad.push(key);
            }
        }
        if !bad.is_empty() {
            gaps.push(format!(
                "the finding {name} has no valid {}",
                bad.join(", ")
            ));
        }
        if let (Some(severity), Some(disposition)) = (severity, disposition) {
            if BLOCKING.contains(&severity) && !CLOSED.contains(&disposition) {
                blocking.push(id.unwrap_or("?"));
            }
        }
    }
    match verdict {
        Some("findings") if blocking.is_empty() => gaps.push(
            "the verdict is findings but the table holds no open P0 or P1 row (P2 and P3 ride a pass)".to_string(),
        ),
        Some("pass") if !blocking.is_empty() => gaps.push(format!(
            "the verdict is pass but the table holds open P0/P1 rows: {}",
            blocking.join(", ")
        )),
        _ => {}
    }
    gaps
}

fn row_text<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str).map(str::trim)
}

fn is_diff_ref(r: &str) -> bool {
    r == "evidence:candidate-diff"
        || r.starts_with("evidence:candidate-diff")
        || r.strip_prefix("diff:").is_some_and(real_value)
}

fn is_verify_ref(r: &str) -> bool {
    r.strip_prefix("evidence:verify-").is_some_and(real_value)
        || r.strip_prefix("verify:").is_some_and(real_value)
        || r.strip_prefix("test:").is_some_and(real_value)
}

fn real_value(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty() && !PLACEHOLDERS.contains(&value.to_lowercase().as_str())
}

fn validation_gaps(input: &EvidenceInput<'_>) -> Vec<String> {
    let claim = input.claim;
    let report = input.report.unwrap_or_default();
    let exists = input.exists;
    let mut gaps = Vec::new();
    let gate = claim.and_then(|c| c.get("realityGate").or_else(|| c.get("realityCheck")));
    for (name, words) in GATE_DIMENSIONS {
        let structured = gate.is_some_and(|g| {
            named_entries(g)
                .iter()
                .any(|(n, text)| names_any(n, words) && is_gate_row(text, exists))
        });
        let in_report = report
            .lines()
            .any(|line| names_any(line, words) && is_gate_row(line, exists));
        if !structured && !in_report {
            gaps.push(format!(
                "the reality gate does not score \"{name}\" PASS or FAIL with a concrete citation"
            ));
        }
    }
    let matrix = claim.and_then(|c| c.get("feasibilityMatrix").or_else(|| c.get("feasibility")));
    let rows = matrix.map(named_entries).unwrap_or_default();
    if let Some((name, _)) = rows.iter().find(|(_, text)| !is_citation(text, exists)) {
        gaps.push(format!(
            "the feasibility row \"{name}\" carries no concrete citation"
        ));
    }
    for risk in medium_plus_risks(input.plan.unwrap_or_default()) {
        let wanted = risk.to_lowercase();
        let structured = rows.iter().any(|(name, text)| {
            let name = plain(name).to_lowercase();
            !name.is_empty()
                && (name.contains(&wanted) || wanted.contains(&name))
                && is_citation(text, exists)
        });
        let in_report = report
            .lines()
            .any(|line| plain(line).to_lowercase().contains(&wanted) && is_citation(line, exists));
        if !structured && !in_report {
            gaps.push(format!(
                "no cited feasibility row covers the medium+ risk \"{risk}\""
            ));
        }
    }
    gaps
}

/// Which of the two plan-check answers the claim or report does not give with a concrete citation.
fn plan_check_gaps(input: &EvidenceInput<'_>) -> Vec<String> {
    let report = input.report.unwrap_or_default();
    let answers = input.claim.and_then(|c| c.get("planCheck"));
    PLAN_CHECK_ANSWERS
        .iter()
        .filter(|answer| {
            let structured = answers.is_some_and(|a| {
                named_entries(a).iter().any(|(name, text)| {
                    names_any(name, &[answer]) && is_citation(text, input.exists)
                })
            });
            let in_report = report
                .lines()
                .any(|line| names_any(line, &[answer]) && is_citation(line, input.exists));
            !structured && !in_report
        })
        .map(|answer| {
            format!("the plan check does not answer \"{answer}\" with a concrete citation")
        })
        .collect()
}

/// The entries of a gate or matrix as `(name, text)`: an object's keys with their values, or an array's rows with
/// the name taken from their `key`, `gate`, `name`, `dimension`, `risk` or `id` field. The text is the whole entry.
fn named_entries(value: &Value) -> Vec<(String, String)> {
    let text = |v: &Value| match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    match value {
        Value::Object(map) => map
            .iter()
            .map(|(k, v)| (k.clone(), format!("{k} {}", text(v))))
            .collect(),
        Value::Array(rows) => rows
            .iter()
            .map(|row| {
                let name = ["key", "gate", "name", "dimension", "risk", "riskName", "id"]
                    .iter()
                    .find_map(|k| row.get(*k).and_then(Value::as_str))
                    .map_or_else(|| text(row), str::to_string);
                (name, text(row))
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether `text` names one of `words`, case, spacing, `-` and `_` aside (`smallerPath` names "smaller path").
fn names_any(text: &str, words: &[&str]) -> bool {
    let squash = |s: &str| -> String {
        s.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_lowercase()
    };
    let text = squash(text);
    words.iter().any(|w| text.contains(&squash(w)))
}

fn is_gate_row(text: &str, exists: &dyn Fn(&str) -> bool) -> bool {
    tokens(text)
        .iter()
        .any(|t| t.eq_ignore_ascii_case("pass") || t.eq_ignore_ascii_case("fail"))
        && is_citation(text, exists)
}

/// Words of `text`, split on whitespace and on the punctuation that wraps a citation in prose or JSON.
fn tokens(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || "\"'`()[]{},;|<>*".contains(c))
        .map(|t| t.trim_end_matches(['.', ':']))
        .filter(|t| !t.is_empty())
        .collect()
}

/// Whether `text` cites something a reader can check: an existing repo file, a URL, an evidence ref, a command, or a
/// `cite:`-style prefix naming an existing file or a URL. A placeholder word is never a citation.
pub fn is_citation(text: &str, exists: &dyn Fn(&str) -> bool) -> bool {
    let words = tokens(text);
    words.iter().enumerate().any(|(i, word)| {
        let lower = word.to_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("git@")
        {
            return true;
        }
        if COMMANDS.contains(&lower.as_str()) && words.get(i + 1).is_some() {
            return true;
        }
        if let Some((prefix, value)) = word.split_once(':') {
            let prefix = prefix.to_lowercase();
            if EVIDENCE_PREFIXES.contains(&prefix.as_str()) && real_value(value) {
                return true;
            }
            if CITE_PREFIXES.contains(&prefix.as_str()) && real_value(value) {
                return is_existing_file(value, exists) || value.starts_with("http");
            }
        }
        is_existing_file(word, exists)
    })
}

/// A path with a known extension (an optional `:<line>` or `#L<line>` after it) that exists.
fn is_existing_file(word: &str, exists: &dyn Fn(&str) -> bool) -> bool {
    let path = word.trim_start_matches("file://");
    let path = path.split_once("#L").map_or(path, |(p, _)| p);
    let path = match path.rsplit_once(':') {
        Some((p, line)) if line.chars().all(|c| c.is_ascii_digit()) => p,
        _ => path,
    };
    let known = path
        .rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && FILE_EXTENSIONS.contains(&ext));
    known && !path.contains("..") && exists(path)
}

/// The risks a plan names at medium or above: rows of a markdown table whose header has a risk column (`risk`,
/// `hazard`, `item`) and a level column (`level`, `severity`, `impact`, `rating`, `tier`), and list lines like
/// `- name: high`.
pub fn medium_plus_risks(plan: &str) -> Vec<String> {
    let mut risks: Vec<String> = Vec::new();
    let mut add = |name: &str| {
        // An `_` inside a name is part of an identifier (`start_sync`); only one that wraps the name is emphasis.
        let name = plain(name).trim().trim_matches('_').trim().to_string();
        if !name.is_empty() && name != "-" && name != "—" && !risks.contains(&name) {
            risks.push(name);
        }
    };
    let mut columns: Option<(usize, usize)> = None;
    for line in plan.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            columns = None;
            if let Some(item) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                if let Some((name, level)) = item.split_once(':') {
                    let name = name.trim().trim_matches('*');
                    if !name.contains(' ')
                        && is_medium_plus(level.split_whitespace().next().unwrap_or(""))
                    {
                        add(name);
                    }
                }
            }
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        match columns {
            None => {
                let lower: Vec<String> = cells.iter().map(|c| c.to_lowercase()).collect();
                let risk = lower
                    .iter()
                    .position(|c| c.contains("risk") || c.contains("hazard") || c.contains("item"));
                let level = lower.iter().position(|c| {
                    ["level", "severity", "impact", "rating", "tier"]
                        .iter()
                        .any(|w| c.contains(w))
                });
                if let (Some(r), Some(l)) = (risk, level) {
                    if r != l {
                        columns = Some((r, l));
                    }
                }
            }
            Some((r, l)) => {
                if cells
                    .iter()
                    .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
                {
                    continue;
                }
                if let (Some(name), Some(level)) = (cells.get(r), cells.get(l)) {
                    if is_medium_plus(level) {
                        add(name);
                    }
                }
            }
        }
    }
    risks
}

/// `text` without the markdown marks a risk name is compared without, on both sides.
fn plain(text: &str) -> String {
    text.replace(['*', '`'], "")
}

fn is_medium_plus(level: &str) -> bool {
    let words: Vec<String> = level
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    words.iter().any(|w| MEDIUM_PLUS.contains(&w.as_str()))
        && !words.iter().any(|w| BELOW_MEDIUM.contains(&w.as_str()))
}

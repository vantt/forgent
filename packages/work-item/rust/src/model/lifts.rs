//! The grammar of a `lifts` text: the one reader both the write door and the keeper use, so a park that is
//! recorded is a park the keeper can judge over.

/// What a refused `lifts` is told to write instead.
pub const LIFTS_ACCEPTED: &str = "q-<id> of an owner question, a plan directory (YYMMDD-HHMM-slug) or a backlog row (p-/tsk-), joined by `,`, `and` or `+`; a wait with no such condition asks the owner (`fgos questions ask`) and names that q-id";

/// One machine-checkable condition of a `lifts` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lift {
    Question(String),
    Plan(String),
    Row(String),
}

/// The conditions a `lifts` text names, or `None` when any part of it is free text (a persona, a sentence, "phase 1
/// report"): then nothing here can tell that the wait is over, and no write door records it. Accepted: `q-<id>`, a plan directory (with or without
/// `plan `, `plan:` or `plans/`, optionally followed by ` reaching done`) and a `p-` or `tsk-` row, joined by `,`,
/// `and` or `+`. A parenthesis and everything after the first sentence end are remarks, not conditions.
pub fn lift_conditions(lifts: &str) -> Option<Vec<Lift>> {
    let mut bare = String::new();
    let mut depth = 0usize;
    for c in lifts.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => bare.push(c),
            _ => {}
        }
    }
    let first = bare.split(". ").next().unwrap_or_default();
    let joined = first.replace(" and ", ",").replace('+', ",");
    let found: Option<Vec<Lift>> = joined.split(',').map(condition).collect();
    found.filter(|f| !f.is_empty())
}

fn condition(part: &str) -> Option<Lift> {
    let part = part.trim().trim_end_matches('.');
    let part = part.strip_prefix("plan ").unwrap_or(part);
    let part = part.strip_suffix(" reaching done").unwrap_or(part);
    let part = part.strip_prefix("plan:").unwrap_or(part);
    let part = part
        .strip_prefix("plans/")
        .unwrap_or(part)
        .trim_end_matches('/');
    let slug = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if !slug(part) {
        return None;
    }
    if part.strip_prefix("q-").is_some_and(slug) {
        return Some(Lift::Question(part.to_owned()));
    }
    if part.starts_with("p-") || part.starts_with("tsk-") {
        return Some(Lift::Row(part.to_owned()));
    }
    let digits = |s: Option<&str>, n: usize| {
        s.is_some_and(|s| s.len() == n && s.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut pieces = part.splitn(3, '-');
    (digits(pieces.next(), 6) && digits(pieces.next(), 4) && pieces.next().is_some())
        .then(|| Lift::Plan(part.to_owned()))
}

//! `decide`: whether a guarded step may run without asking a human, from the facts of the action.
//!
//! Risk comes from what the action does, never from words: the paths it writes or deletes against the path classes
//! of `riskPaths`, whether it deletes tracked files, and whether it reaches outside its worktree. A step runs alone
//! only when its risk is `low`, the gate-bypass level covers its size, the gated artifact has no open item, and (plan
//! gate) the session's own cost verdict is `REVERSIBLE`. A caller's raised reason can only turn `auto` into `ask`;
//! facts that cannot be read deny, by name.

use crate::frame::{path_in, RiskClass};
use crate::risk::{risk_of, PathClass};
use crate::subject::{ApprovedScope, Subject, SubjectKind};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Auto,
    Ask,
    /// The facts the decision needs cannot be read; the step neither runs alone nor is asked about.
    Deny,
}

/// The verdict and every reason that asks or denies. A step that may run alone has none, except a merge granted on
/// its approved scope, whose one reason `approved-scope:<source>` names the basis the grant records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub decision: Verdict,
    pub reasons: Vec<String>,
}

/// The risk class of `subject` from its facts: `high` when it deletes tracked files, reaches outside its worktree, or
/// writes or deletes a path of a `high` class; `medium` for a path of a `medium` class; else `low`.
pub fn risk_class(subject: &Subject, classes: &[PathClass]) -> RiskClass {
    let facts = &subject.facts;
    if !facts.deletes.is_empty() || !facts.outside_reach.is_empty() {
        return RiskClass::High;
    }
    risk_of(&paths_of(subject), classes).risk_class
}

/// Every path the subject writes or deletes.
fn paths_of(subject: &Subject) -> Vec<String> {
    let facts = &subject.facts;
    facts.writes.iter().chain(&facts.deletes).cloned().collect()
}

/// Decides one gate at `level` under the path classes `classes`. A Workflow step always asks
/// (`kind-always-asks`). A merge is decided on the facts of its real diff alone, whatever the level: it asks only
/// when they are `high` (the earlier gates already asked about the declared work; the merge asks late only about what
/// the declared work did not show), then for each raised reason; a high merge that lies inside its approved scope
/// ([`inside_approved_scope`]) with no raised reason runs alone, with the reason `approved-scope:<source>`. A context or plan gate without the Work item's
/// facts denies (`work-facts-missing`). Otherwise the reasons, in check order: `risk:<class>` (with
/// `deletes-tracked-files`, `outside-reach` and `risk-path:<name>` naming why), `size-not-covered`, `open-items`,
/// `cost-not-reversible`, then `raised:<reason>` for each reason the caller raised.
pub fn decide(subject: &Subject, level: &str, classes: &[PathClass]) -> Decision {
    let ask = |reasons: Vec<String>| Decision {
        decision: if reasons.is_empty() {
            Verdict::Auto
        } else {
            Verdict::Ask
        },
        reasons,
    };
    let raised = || subject.raise.iter().map(|r| format!("raised:{r}"));
    match subject.kind {
        SubjectKind::WorkflowStep => return ask(vec!["kind-always-asks".to_owned()]),
        SubjectKind::Merge => {
            let high = risk_class(subject, classes) == RiskClass::High;
            if let Some(scope) = subject.hint.approved_scope.as_ref() {
                if high
                    && subject.raise.is_empty()
                    && inside_approved_scope(subject, scope, classes)
                {
                    return Decision {
                        decision: Verdict::Auto,
                        reasons: vec![format!("approved-scope:{}", scope.source)],
                    };
                }
            }
            let mut reasons = if high {
                risk_reasons(subject, classes)
            } else {
                Vec::new()
            };
            reasons.extend(raised());
            return ask(reasons);
        }
        SubjectKind::Context | SubjectKind::Plan => {}
    }
    let hint = &subject.hint;
    let Some(work) = hint.work.as_ref() else {
        return Decision {
            decision: Verdict::Deny,
            reasons: vec!["work-facts-missing".to_owned()],
        };
    };
    let mut reasons = risk_reasons(subject, classes);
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
    reasons.extend(raised());
    ask(reasons)
}

/// Whether a merge lies inside `scope`: it deletes nothing and reaches nothing outside its worktree, every path it
/// writes lies inside a scope entry, and every write of a `high` class lies inside an entry that names each `high`
/// class the write is in ([`names_class`]). One listed file of a class never opens the rest of it through a wide glob.
fn inside_approved_scope(subject: &Subject, scope: &ApprovedScope, classes: &[PathClass]) -> bool {
    let facts = &subject.facts;
    if !facts.deletes.is_empty() || !facts.outside_reach.is_empty() {
        return false;
    }
    facts.writes.iter().all(|write| {
        let entries: Vec<&String> = scope
            .paths
            .iter()
            .filter(|entry| path_in(write, std::slice::from_ref(*entry)))
            .collect();
        !entries.is_empty()
            && classes
                .iter()
                .filter(|class| class.risk == RiskClass::High && path_in(write, &class.patterns))
                .all(|class| entries.iter().any(|entry| names_class(entry, class)))
    })
}

/// Whether the scope entry `entry` names `class`, so a write it holds was shown as that class: a concrete entry the
/// class matches; an entry equal to one of its patterns; or a glob whose leading literal segments match, segment by
/// segment, the part `Q` of a class pattern `Q/**` that holds no `**`. `packages/**` and `**` name nothing, and a
/// class whose patterns start with `**` is named only by a concrete entry or its own pattern. An entry the
/// write-scope grammar refuses names nothing.
fn names_class(entry: &str, class: &PathClass) -> bool {
    let Ok(entry) = fgos_write_scope::canonicalize(entry) else {
        return false;
    };
    if !entry.contains('*') {
        return path_in(&entry, &class.patterns);
    }
    let literal = fgos_write_scope::prefix(&entry);
    let literal: Vec<&str> = literal.split('/').filter(|s| !s.is_empty()).collect();
    class.patterns.iter().any(|pattern| {
        let Ok(pattern) = fgos_write_scope::canonicalize(pattern) else {
            return false;
        };
        if pattern == entry {
            return true;
        }
        let Some(q) = pattern.strip_suffix("/**") else {
            return false;
        };
        let q_segments = q.split('/').count();
        !q.split('/').any(|s| s == "**")
            && literal.len() >= q_segments
            && path_in(&literal[..q_segments].join("/"), &[q.to_owned()])
    })
}

/// Why a subject is above `low`: its class first, then each fact that put it there.
fn risk_reasons(subject: &Subject, classes: &[PathClass]) -> Vec<String> {
    let class = risk_class(subject, classes);
    if class == RiskClass::Low {
        return Vec::new();
    }
    let label = match class {
        RiskClass::High => "high",
        _ => "medium",
    };
    let mut reasons = vec![format!("risk:{label}")];
    if !subject.facts.deletes.is_empty() {
        reasons.push("deletes-tracked-files".to_owned());
    }
    if !subject.facts.outside_reach.is_empty() {
        reasons.push("outside-reach".to_owned());
    }
    for matched in risk_of(&paths_of(subject), classes).matched {
        let reason = format!("risk-path:{}", matched.class);
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    }
    reasons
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

//! The body rules of the documentation check: links resolve, the metadata header, dead backticked paths, the verb
//! reference and the rule-claim owner. Each is a function of the documents it is given and of the ports in `mod.rs`;
//! none reads a file or runs a command itself. Ported from `scripts/doc-health.mjs`.

use super::markdown::{clickable, header_block, list_anchors, local_destination, related_links};
use super::{Classification, DocTree, Finding, Outside};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

/// The platform documents: the population the rules judge in an fgOS checkout.
pub fn is_platform_doc(file: &str) -> bool {
    file.starts_with("docs/platform/") && file.ends_with(".md")
}

fn regex(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("the pattern is a constant"))
}

/// The line of a byte offset, counted from 1.
fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// The baseline field names of `docs/platform/governance.md` section 5, from its text.
pub fn governance_baseline_fields(text: &str) -> Vec<String> {
    let Some(start) = text.find("Required baseline:") else {
        return Vec::new();
    };
    let rest = &text[start..];
    let Some(open) = rest.find("```txt\n") else {
        return Vec::new();
    };
    let body = &rest[open + 7..];
    let Some(close) = body.find("\n```") else {
        return Vec::new();
    };
    body[..close]
        .split('\n')
        .map(|line| line.trim_end().trim_end_matches(':').trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

fn header_fields(text: &str) -> Option<BTreeSet<String>> {
    static FIELD: OnceLock<Regex> = OnceLock::new();
    let block = header_block(text)?;
    Some(
        regex(&FIELD, r"(?m)^([A-Za-z][A-Za-z ]*):")
            .captures_iter(block)
            .map(|caps| caps[1].to_owned())
            .collect(),
    )
}

fn finding(kind: &str, path: &str, line: usize, message: String) -> Finding {
    Finding {
        kind: kind.to_owned(),
        path: path.to_owned(),
        line,
        target: None,
        reason: None,
        message,
    }
}

/// Links rule: every local link and anchor of the documents, `Related` included, resolves to a real file and heading.
/// Returns the findings and how many links were judged.
pub fn check_links(tree: &dyn DocTree, files: &[String]) -> Result<(Vec<Finding>, usize), String> {
    let mut findings = Vec::new();
    let mut judged = 0;
    let mut anchors: HashMap<String, HashSet<String>> = HashMap::new();
    for file in files {
        let text = tree.read(file)?;
        let links = clickable(&text).into_iter().chain(related_links(&text));
        for link in links {
            let mut resolved = match local_destination(file, &link.target) {
                Ok(None) => continue,
                Ok(Some(found)) => Some(found),
                Err(_) => None,
            };
            // Related has always accepted repository-relative paths as well as file-relative ones.
            let bare = link.target.split('#').next().unwrap_or("");
            if link.related && tree.exists(bare) {
                if let Some(found) = &mut resolved {
                    found.path = bare.to_owned();
                }
            }
            judged += 1;
            let reason = match &resolved {
                None => Some("missing-file"),
                Some(found)
                    if found.path == ".."
                        || found.path.starts_with("../")
                        || !tree.exists(&found.path) =>
                {
                    Some("missing-file")
                }
                Some(found) if !found.fragment.is_empty() => {
                    if !anchors.contains_key(&found.path) {
                        let set = list_anchors(&tree.read(&found.path)?)
                            .into_iter()
                            .flat_map(|a| [a.anchor, a.github_slug])
                            .filter(|name| !name.is_empty())
                            .collect();
                        anchors.insert(found.path.clone(), set);
                    }
                    (!anchors[&found.path].contains(&found.fragment)).then_some("missing-anchor")
                }
                Some(_) => None,
            };
            if let Some(reason) = reason {
                let kind = if reason == "missing-anchor" {
                    "unresolved-anchor"
                } else if link.related {
                    "unresolved-related"
                } else {
                    "unresolved-link"
                };
                let mut found = finding(
                    kind,
                    file,
                    line_of(&text, link.target_start),
                    format!("link target does not resolve: {} ({reason})", link.target),
                );
                found.target = Some(link.target.clone());
                found.reason = Some(reason.to_owned());
                findings.push(found);
            }
        }
    }
    Ok((findings, judged))
}

/// One candidate finding of a per-line rule, kept until the document is known to hold current claims.
struct Hit {
    line: usize,
    target: String,
}

/// What the rules found in one document before its classification is known.
struct Candidates {
    file: String,
    text: String,
    missing_fields: Vec<String>,
    misplaced: bool,
    has_header: bool,
    dead: Vec<Hit>,
    verbs: Vec<Hit>,
}

/// Kinds that record past state or dated evidence, not current claims.
const PAST_STATE_KINDS: &[&str] = &["history", "decision", "verification"];

/// The prose of a text with each fenced block emptied, one line to a line.
pub fn prose_lines(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        let opener = ["```", "~~~"].into_iter().find(|f| lines[i].starts_with(f));
        let closer =
            opener.and_then(|fence| (i + 1..lines.len()).find(|j| lines[*j].starts_with(fence)));
        match closer {
            Some(end) => {
                out.extend((i..=end).map(|_| String::new()));
                i = end + 1;
            }
            None => {
                out.push(lines[i].to_owned());
                i += 1;
            }
        }
    }
    out
}

/// A backticked repository-root path as a literal file reference, or `None` for a pattern, an elision or a URL.
fn referenced_path(raw: &str) -> Option<String> {
    static HASH: OnceLock<Regex> = OnceLock::new();
    static COLONS: OnceLock<Regex> = OnceLock::new();
    static LINE: OnceLock<Regex> = OnceLock::new();
    static PAREN: OnceLock<Regex> = OnceLock::new();
    static TAIL: OnceLock<Regex> = OnceLock::new();
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let target = regex(&HASH, r"[#?].*$").replace(raw, "");
    let target = regex(&COLONS, r"::.*$").replace(&target, "");
    let target = regex(&LINE, r":[0-9].*$").replace(&target, "");
    let target = regex(&PAREN, r"\(.*$").replace(&target, "");
    let target = regex(&TAIL, r"[.,;:)]+$").replace(&target, "").into_owned();
    if regex(&PATTERN, r"[*<>{}$|]|\.\.\.|\s").is_match(&target) || target.contains("://") {
        return None;
    }
    Some(target)
}

/// Whether a line pins a commit that resolves: a provenance coordinate exempts the line's references. A candidate is
/// a whole word of 7 to 40 hex digits holding a digit and a letter.
fn pins_commit(line: &str, outside: &mut dyn Outside) -> Result<bool, String> {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut word = String::new();
    for c in line.chars().chain(std::iter::once(' ')) {
        if is_word(c) {
            word.push(c);
            continue;
        }
        let hex = word.chars().all(|d| matches!(d, '0'..='9' | 'a'..='f'));
        if (7..=40).contains(&word.len())
            && hex
            && word.chars().any(|d| d.is_ascii_digit())
            && word.chars().any(|d| matches!(d, 'a'..='f'))
            && outside.is_commit(&word)?
        {
            return Ok(true);
        }
        word.clear();
    }
    Ok(false)
}

/// Candidate paths and verbs of the prose of one document, with the commit-pin exemption applied.
fn per_line_candidates(
    tree: &dyn DocTree,
    text: &str,
    outside: &mut dyn Outside,
    known: &mut Option<BTreeSet<String>>,
) -> Result<(Vec<Hit>, Vec<Hit>), String> {
    static REPO_PATH: OnceLock<Regex> = OnceLock::new();
    static SPAN: OnceLock<Regex> = OnceLock::new();
    static VERB: OnceLock<Regex> = OnceLock::new();
    let repo_path = regex(
        &REPO_PATH,
        r"`((?:src|scripts|bin|apps|packages|core|test|docs|plans)/[^`\s]+)`",
    );
    let span = regex(&SPAN, r"`([^`\n]+)`");
    let verb = regex(&VERB, r"^fgos ([a-z][a-z0-9-]*)");
    let mut dead = Vec::new();
    let mut unknown = Vec::new();
    for (index, line) in prose_lines(text).iter().enumerate() {
        let missing: Vec<String> = repo_path
            .captures_iter(line)
            .filter_map(|caps| referenced_path(&caps[1]))
            .filter(|target| !target.is_empty() && !tree.exists(target))
            .collect();
        let named: Vec<String> = span
            .captures_iter(line)
            .filter_map(|caps| verb.captures(&caps[1]).map(|v| v[1].to_owned()))
            .collect();
        let mut not_listed = Vec::new();
        if !named.is_empty() {
            if known.is_none() {
                *known = Some(outside.verbs()?);
            }
            let set = known.as_ref().expect("just read");
            not_listed = named.into_iter().filter(|v| !set.contains(v)).collect();
        }
        if (missing.is_empty() && not_listed.is_empty()) || pins_commit(line, outside)? {
            continue;
        }
        dead.extend(missing.into_iter().map(|target| Hit {
            line: index + 1,
            target,
        }));
        unknown.extend(not_listed.into_iter().map(|target| Hit {
            line: index + 1,
            target,
        }));
    }
    Ok((dead, unknown))
}

/// Everything the rules that depend on a document's classification found: metadata, dead references and verbs.
pub struct ClassifiedRules {
    pub metadata: Vec<Finding>,
    pub metadata_exempt: usize,
    pub dead: Vec<Finding>,
    pub verbs: Vec<Finding>,
}

/// The metadata, dead-reference and verb-reference rules over `files` (platform documents, sorted). A document is only
/// classified when a rule has a candidate finding in it.
pub fn check_classified(
    tree: &dyn DocTree,
    files: &[String],
    baseline: &[String],
    outside: &mut dyn Outside,
) -> Result<ClassifiedRules, String> {
    static MISPLACED: OnceLock<Regex> = OnceLock::new();
    if !files.is_empty() && baseline.is_empty() {
        return Err(
            "the governance required baseline could not be read from docs/platform/governance.md"
                .to_owned(),
        );
    }
    let misplaced = regex(&MISPLACED, r"(?m)^```txt\n(?:[^\n]*\n)*?Document type:");
    let mut known = None;
    let mut candidates = Vec::new();
    for file in files {
        let text = tree.read(file)?;
        let fields = header_fields(&text);
        let missing_fields: Vec<String> = baseline
            .iter()
            .filter(|field| fields.as_ref().is_none_or(|set| !set.contains(*field)))
            .cloned()
            .collect();
        let (dead, unknown) = per_line_candidates(tree, &text, outside, &mut known)?;
        let misplaced = fields.is_none() && misplaced.is_match(&text);
        candidates.push(Candidates {
            file: file.clone(),
            has_header: fields.is_some(),
            misplaced,
            missing_fields,
            dead,
            verbs: unknown,
            text,
        });
    }
    let wanted: Vec<String> = candidates
        .iter()
        .filter(|c| !c.missing_fields.is_empty() || !c.dead.is_empty() || !c.verbs.is_empty())
        .map(|c| c.file.clone())
        .collect();
    let answers = if wanted.is_empty() {
        BTreeMap::new()
    } else {
        outside.classify(&wanted)?
    };
    let answer = |file: &str| {
        answers
            .get(file)
            .ok_or_else(|| format!("classify gave no answer for {file}"))
    };
    let mut out = ClassifiedRules {
        metadata: Vec::new(),
        metadata_exempt: 0,
        dead: Vec::new(),
        verbs: Vec::new(),
    };
    for c in &candidates {
        if c.missing_fields.is_empty() {
            continue;
        }
        if answer(&c.file)?.metadata_exempt {
            out.metadata_exempt += 1;
            continue;
        }
        let missing = c.missing_fields.join(", ");
        let message = if c.misplaced {
            format!("the header block is not directly under the H1; missing: {missing}")
        } else if c.has_header {
            format!("missing header fields: {missing}")
        } else {
            format!("no header block; missing: {missing}")
        };
        out.metadata
            .push(finding("missing-metadata", &c.file, 1, message));
    }
    for c in &candidates {
        if c.dead.is_empty() && c.verbs.is_empty() {
            continue;
        }
        let Classification {
            kind, canonical, ..
        } = answer(&c.file)?;
        let draft = regex_header_says_not_canonical(&c.text);
        if !canonical || PAST_STATE_KINDS.contains(&kind.as_str()) || draft {
            continue;
        }
        for hit in &c.dead {
            let mut found = finding(
                "dead-reference",
                &c.file,
                hit.line,
                format!("backticked path does not exist: {}", hit.target),
            );
            found.target = Some(hit.target.clone());
            out.dead.push(found);
        }
        for hit in &c.verbs {
            let mut found = finding(
                "unknown-verb",
                &c.file,
                hit.line,
                format!(
                    "`fgos {}` is not a verb of the command listing (pin the removing commit on the line, or reword)",
                    hit.target
                ),
            );
            found.target = Some(hit.target.clone());
            out.verbs.push(found);
        }
    }
    Ok(out)
}

/// Whether the document's own header says `Canonical: No` (an unsigned draft).
fn regex_header_says_not_canonical(text: &str) -> bool {
    static DRAFT: OnceLock<Regex> = OnceLock::new();
    regex(&DRAFT, r"(?m)^Canonical:\s*No\b").is_match(header_block(text).unwrap_or(""))
}

/// A bold rule claim of a text: `**RULn (title)**`, a D-ADR number or a law L1 to L10.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleClaim {
    pub id: String,
    pub title: String,
    pub line: usize,
}

/// Every bold rule claim of a text, the title read to its balanced closing parenthesis.
pub fn rule_claims(text: &str) -> Vec<RuleClaim> {
    static START: OnceLock<Regex> = OnceLock::new();
    let start = regex(&START, r"\*\*(RUL[0-9]+|D-ADR[0-9]+|L(?:10|[1-9]))\s+\(");
    let prose = prose_lines(text).join("\n");
    let bytes = prose.as_bytes();
    let mut claims = Vec::new();
    for caps in start.captures_iter(&prose) {
        let whole = caps.get(0).expect("group 0");
        let mut depth = 1usize;
        let mut end = whole.end();
        while end < bytes.len() && depth > 0 && bytes[end] != b'\n' {
            match bytes[end] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            end += 1;
        }
        if depth != 0 {
            continue;
        }
        let title = prose[whole.end()..end - 1]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        claims.push(RuleClaim {
            id: caps[1].to_owned(),
            title,
            line: line_of(&prose, whole.start()),
        });
    }
    claims
}

/// A rule claim (id, title) and the documents that define it, each with its first claim.
type Holders = ((String, String), Vec<(String, RuleClaim)>);

/// Rule-claim owner rule: a rule id with the same title is defined in one document only. `files` is the whole
/// population (a repeat in a document that is not under check still counts); findings are for `report` only.
pub fn check_rule_claims(
    tree: &dyn DocTree,
    files: &[String],
    report: Option<&BTreeSet<String>>,
) -> Result<Vec<Finding>, String> {
    let mut holders: Vec<Holders> = Vec::new();
    for file in files {
        for claim in rule_claims(&tree.read(file)?) {
            let key = (claim.id.clone(), claim.title.clone());
            let at = match holders.iter().position(|(known, _)| *known == key) {
                Some(at) => at,
                None => {
                    holders.push((key, Vec::new()));
                    holders.len() - 1
                }
            };
            if !holders[at].1.iter().any(|(held, _)| held == file) {
                holders[at].1.push((file.clone(), claim));
            }
        }
    }
    let mut findings = Vec::new();
    for (_, by_file) in &holders {
        if by_file.len() < 2 {
            continue;
        }
        for (file, claim) in by_file {
            if report.is_some_and(|set| !set.contains(file)) {
                continue;
            }
            let others: Vec<&str> = by_file
                .iter()
                .map(|(other, _)| other.as_str())
                .filter(|o| *o != file)
                .collect();
            let mut found = finding(
                "duplicate-rule-claim",
                file,
                claim.line,
                format!(
                    "{} ({}) is also defined in {}; keep one owner and cite it from the other holder",
                    claim.id,
                    claim.title,
                    others.join(", ")
                ),
            );
            found.target = Some(claim.id.clone());
            findings.push(found);
        }
    }
    findings.sort_by(|a, b| a.path.cmp(&b.path).then(a.line.cmp(&b.line)));
    Ok(findings)
}

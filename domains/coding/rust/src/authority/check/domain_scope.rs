//! Domain-scope coupling edges: a JavaScript file naming a domain by import, path literal, `path.join` or a
//! quoted domain name.

use super::edges::{Edge, EdgeKind, EdgeReader};
use super::js_lex::extract_imports;
use super::node::is_js;
use super::paths::{dirname, join_normalize};
use super::scan::{is_space, is_word};
use super::tree::Tree;
use std::collections::HashSet;

const QUOTES: [char; 3] = ['\'', '"', '`'];

/// `source` without `/* ... */` blocks and `// ...` line tails, by plain text matching: a `//` inside a string
/// also starts a comment, as it did where this was first written.
fn without_comments(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
            let close = (i + 2..chars.len().saturating_sub(1))
                .find(|&k| chars[k] == '*' && chars[k + 1] == '/');
            if let Some(k) = close {
                i = k + 2;
                continue;
            }
        } else if chars[i] == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && !matches!(chars[i], '\n' | '\r' | '\u{2028}' | '\u{2029}') {
                i += 1;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Path literals `'<../>*domains/<name>[/rest]'`: a quote, optional `./` and `../` steps, `domains/`, a name,
/// an optional `/` or `\` and anything up to the next quote of any kind, then that quote.
fn domain_path_literals(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !QUOTES.contains(&chars[i]) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        loop {
            let mut k = j;
            if chars.get(k) != Some(&'.') {
                break;
            }
            k += 1;
            if chars.get(k) == Some(&'.') {
                k += 1;
            }
            if matches!(chars.get(k), Some('/') | Some('\\')) {
                j = k + 1;
            } else {
                break;
            }
        }
        let literal = "domains/";
        let matches_literal = chars.len() >= j + literal.len()
            && chars[j..j + literal.len()]
                .iter()
                .copied()
                .eq(literal.chars());
        if !matches_literal {
            i += 1;
            continue;
        }
        let mut n = j + literal.len();
        let name_start = n;
        while n < chars.len() && is_name_char(chars[n]) {
            n += 1;
        }
        if n == name_start {
            i += 1;
            continue;
        }
        let end = match chars.get(n) {
            Some(c) if QUOTES.contains(c) => Some(n + 1),
            Some('/') | Some('\\') => chars[n..]
                .iter()
                .position(|c| QUOTES.contains(c))
                .map(|p| n + p + 1),
            _ => None,
        };
        match end {
            Some(end) => {
                found.push(chars[i + 1..end - 1].iter().collect());
                i = end;
            }
            None => i += 1,
        }
    }
    found
}

/// Names `<name>` in `path.join(... 'domains', '<name>' ...)`.
fn path_join_names(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = "path.join".chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i + needle.len() <= chars.len() {
        if chars[i..i + needle.len()] != needle[..] {
            i += 1;
            continue;
        }
        let mut j = i + needle.len();
        while j < chars.len() && is_space(chars[j]) {
            j += 1;
        }
        if chars.get(j) != Some(&'(') {
            i += 1;
            continue;
        }
        let start = j + 1;
        let stop = chars[start..]
            .iter()
            .position(|&c| c == ')')
            .map_or(chars.len(), |p| start + p);
        let mut matched = None;
        for k in start..=stop.min(chars.len()) {
            if let Some((name, end)) = domains_pair_at(&chars, k) {
                matched = Some((name, end));
                break;
            }
        }
        match matched {
            Some((name, end)) => {
                found.push(name);
                i = end;
            }
            None => i += 1,
        }
    }
    found
}

/// `['"]domains['"]\s*,\s*['"]<name>['"]` at `k`: the name and the end index.
fn domains_pair_at(chars: &[char], k: usize) -> Option<(String, usize)> {
    let quote = |at: usize| matches!(chars.get(at), Some('\'') | Some('"'));
    if !quote(k) {
        return None;
    }
    let word = "domains";
    let mut j = k + 1;
    if chars.len() < j + word.len() || !chars[j..j + word.len()].iter().copied().eq(word.chars()) {
        return None;
    }
    j += word.len();
    if !quote(j) {
        return None;
    }
    j += 1;
    while j < chars.len() && is_space(chars[j]) {
        j += 1;
    }
    if chars.get(j) != Some(&',') {
        return None;
    }
    j += 1;
    while j < chars.len() && is_space(chars[j]) {
        j += 1;
    }
    if !quote(j) {
        return None;
    }
    j += 1;
    let start = j;
    while j < chars.len() && is_name_char(chars[j]) {
        j += 1;
    }
    if j == start || !quote(j) {
        return None;
    }
    Some((chars[start..j].iter().collect(), j + 1))
}

/// `^\s*(export\s+)?const\s+DEFAULT_DOMAIN\s*=`: the one line exempt from the quoted-name rule.
fn is_default_domain_declaration(line: &str) -> bool {
    let rest = line.trim_start_matches(is_space);
    let rest = match rest.strip_prefix("export") {
        Some(r) if r.starts_with(is_space) => r.trim_start_matches(is_space),
        _ => rest,
    };
    let Some(rest) = rest.strip_prefix("const") else {
        return false;
    };
    if !rest.starts_with(is_space) {
        return false;
    }
    let Some(rest) = rest
        .trim_start_matches(is_space)
        .strip_prefix("DEFAULT_DOMAIN")
    else {
        return false;
    };
    rest.trim_start_matches(is_space).starts_with('=') && !rest.starts_with(is_word)
}

/// Every domain target `file` names: import specifiers (relative ones made repository-relative), path
/// literals, `path.join` of a known domain, and, outside `domains/`, a quoted known domain name on a line.
fn couplings(file: &str, source: &str, domains: &[String]) -> Vec<String> {
    let mut targets = Vec::new();
    for spec in extract_imports(source) {
        if spec.starts_with('.') {
            targets.push(join_normalize(dirname(file), &spec));
        } else {
            targets.push(spec);
        }
    }
    let clean = without_comments(source);
    targets.extend(domain_path_literals(&clean));
    for name in path_join_names(&clean) {
        if domains.contains(&name) {
            targets.push(format!("domains/{name}"));
        }
    }
    if !file.starts_with("domains/") {
        for domain in domains {
            let quoted: Vec<String> = QUOTES.iter().map(|q| format!("{q}{domain}{q}")).collect();
            for line in clean.split('\n') {
                if is_default_domain_declaration(line) {
                    continue;
                }
                if quoted.iter().any(|q| line.contains(q.as_str())) {
                    targets.push(format!("domains/{domain}"));
                }
            }
        }
    }
    targets
}

/// The domain-scope reader over JavaScript files, for the domains the model names.
#[derive(Debug, Default, Clone)]
pub struct DomainScopeReader {
    domains: Vec<String>,
}

impl DomainScopeReader {
    pub fn new(domains: Vec<String>) -> Self {
        Self { domains }
    }
}

impl EdgeReader for DomainScopeReader {
    fn kind(&self) -> EdgeKind {
        EdgeKind::DomainScope
    }

    fn reads(&self, file: &str) -> bool {
        is_js(file)
    }

    fn edges(&self, tree: &dyn Tree, files: &[String]) -> Vec<Edge> {
        let mut seen: HashSet<(String, String)> = HashSet::new();
        let mut edges = Vec::new();
        for file in files.iter().filter(|f| self.reads(f)) {
            let Some(source) = tree.read(file) else {
                continue;
            };
            for raw in couplings(file, &source, &self.domains) {
                let normalized = if raw.starts_with('.') {
                    join_normalize(dirname(file), &raw)
                } else {
                    raw
                };
                if seen.insert((file.clone(), normalized.clone())) {
                    edges.push(Edge::new(file.clone(), normalized));
                }
            }
        }
        edges
    }
}

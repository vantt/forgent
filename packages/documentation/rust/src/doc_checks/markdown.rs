//! The reading of a Markdown document the body rules share: the prose with code masked out, the links and their
//! targets, the metadata header block, and the anchors of the headings. Positions are byte offsets of the original
//! text, and masking keeps every byte count and every newline, so an offset in the masked text is one in the text.
//! Ported from `scripts/lib/doc-links.mjs` and `scripts/list-doc-anchors.mjs`; the vectors of
//! `contracts/doc-checks-vectors.v1.json` hold the answers the script gave.

use regex::Regex;
use std::sync::OnceLock;

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("the pattern is a constant"))
}

/// One link of a document: its target text and where it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub target: String,
    pub target_start: usize,
    /// A target of the `Related:` header field: it also accepts a repository-relative path.
    pub related: bool,
}

fn blank(bytes: &mut [u8], from: usize, to: usize) {
    for byte in &mut bytes[from..to] {
        if *byte != b'\n' {
            *byte = b' ';
        }
    }
}

/// `text` with every fenced block, HTML comment and code span replaced by spaces (newlines kept).
pub fn prose(text: &str) -> String {
    let mut out = text.as_bytes().to_vec();
    let mut fence: Option<String> = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let marker = fence_marker(strip_quotes(line));
        if let Some(open) = &fence {
            blank(&mut out, offset, offset + line.len());
            if let Some((run, rest)) = marker {
                if run.as_bytes()[0] == open.as_bytes()[0]
                    && run.len() >= open.len()
                    && rest.trim().is_empty()
                {
                    fence = None;
                }
            }
        } else if let Some((run, rest)) = marker {
            if !run.starts_with('`') || !rest.contains('`') {
                fence = Some(run.to_owned());
                blank(&mut out, offset, offset + line.len());
            }
        }
        offset += line.len();
    }
    // The blanks are ASCII over whole lines, so the bytes are still UTF-8.
    let masked = String::from_utf8(out).expect("blanking keeps UTF-8");
    let mut bytes = masked.as_bytes().to_vec();
    let mut from = 0;
    while let Some(at) = masked[from..].find("<!--") {
        let start = from + at;
        let end = masked[start + 4..]
            .find("-->")
            .map_or(masked.len(), |close| start + 4 + close + 3);
        blank(&mut bytes, start, end);
        from = end;
    }
    let mut i = 0;
    while i < bytes.len() {
        let backslashes = bytes[..i].iter().rev().take_while(|b| **b == b'\\').count();
        if bytes[i] != b'`' || backslashes % 2 == 1 {
            i += 1;
            continue;
        }
        let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
        match closing_run(&bytes, i + run, run) {
            Some(end) => {
                blank(&mut bytes, i, end);
                i = end;
            }
            None => i += run,
        }
    }
    String::from_utf8(bytes).expect("blanking keeps UTF-8")
}

/// The line with every leading block-quote marker (up to three spaces, `>`, one optional space) removed.
fn strip_quotes(line: &str) -> &str {
    let mut rest = line;
    loop {
        let spaces = rest.bytes().take_while(|b| *b == b' ').count().min(3);
        match rest[spaces..].strip_prefix('>') {
            Some(after) => rest = after.strip_prefix(' ').unwrap_or(after),
            None => return rest,
        }
    }
}

/// A fence marker at the start of a line body: its run of backticks or tildes (three or more) and the rest of the line.
fn fence_marker(body: &str) -> Option<(&str, &str)> {
    let spaces = body.bytes().take_while(|b| *b == b' ').count().min(3);
    let after = &body[spaces..];
    let mark = after.bytes().next().filter(|b| *b == b'`' || *b == b'~')?;
    let run = after.bytes().take_while(|b| *b == mark).count();
    if run < 3 {
        return None;
    }
    let rest = &after[run..];
    let end = rest
        .find(['\n', '\r', '\u{2028}', '\u{2029}'])
        .unwrap_or(rest.len());
    Some((&after[..run], &rest[..end]))
}

/// The end of the first maximal run of exactly `n` backticks at or after `from`.
fn closing_run(bytes: &[u8], from: usize, n: usize) -> Option<usize> {
    let mut i = from;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
        if run == n {
            return Some(i + run);
        }
        i += run;
    }
    None
}

/// Every match of `pattern` in `text` whose start is not right after a backslash (the lookbehind the engine lacks).
fn unescaped_matches<'t>(pattern: &Regex, text: &'t str) -> Vec<regex::Captures<'t>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at <= text.len() {
        let Some(caps) = pattern.captures_at(text, at) else {
            break;
        };
        let whole = caps.get(0).expect("group 0");
        if whole.start() > 0 && text.as_bytes()[whole.start() - 1] == b'\\' {
            at = whole.start()
                + text[whole.start()..]
                    .chars()
                    .next()
                    .map_or(1, char::len_utf8);
            continue;
        }
        at = whole.end().max(whole.start() + 1);
        found.push(caps);
    }
    found
}

const DESTINATION: &str = r"<([^<>\n]*)>|((?:\\.|[^\s()<>]|\((?:\\.|[^()])*\))+)";

fn reference_key(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Every clickable link of a document: inline links, used reference definitions and HTML `href` or autolinks.
pub fn clickable(text: &str) -> Vec<Link> {
    static DEFINITION: OnceLock<Regex> = OnceLock::new();
    static INLINE: OnceLock<Regex> = OnceLock::new();
    static REFERENCE: OnceLock<Regex> = OnceLock::new();
    static HTML: OnceLock<Regex> = OnceLock::new();
    static CLOSING_TAG: OnceLock<Regex> = OnceLock::new();
    let masked = prose(text);
    let definition = re(
        &DEFINITION,
        &format!(r"(?m)^ {{0,3}}\[([^\]\n]+)\]:\s*(?:{DESTINATION})"),
    );
    let inline = re(
        &INLINE,
        &format!(r#"\[(?:\\.|[^\]\\])*\]\(\s*(?:{DESTINATION})(?:\s+["'][^\n]*?["'])?\s*\)"#),
    );
    let reference = re(&REFERENCE, r"\[([^\]\n]+)\](?:\[([^\]\n]*)\])?");
    let html = re(
        &HTML,
        r#"(?i)<[A-Za-z][A-Za-z0-9_:-]*\b[^>]*?\bhref\s*=\s*(?:"(.*?)"|'(.*?)')[^>]*>|<((?:\.?\.?/|/|docs/)[^<>\s]+)>"#,
    );
    let closing_tag = re(&CLOSING_TAG, r"(?i)^</[A-Za-z][A-Za-z0-9_:-]*\s*>$");
    let mut links = Vec::new();
    let mut occupied: Vec<(usize, usize)> = Vec::new();
    let mut definition_spans: Vec<(usize, usize)> = Vec::new();
    let mut definitions: Vec<(String, usize, usize)> = Vec::new();
    for caps in definition.captures_iter(&masked) {
        let whole = caps.get(0).expect("group 0");
        let key = reference_key(&caps[1]);
        if !definitions.iter().any(|(known, _, _)| *known == key) {
            let target = caps.get(2).or_else(|| caps.get(3)).expect("a destination");
            definitions.push((key, target.start(), target.end()));
        }
        definition_spans.push((whole.start(), whole.end()));
    }
    for caps in unescaped_matches(inline, &masked) {
        let whole = caps.get(0).expect("group 0");
        occupied.push((whole.start(), whole.end()));
        let target = caps.get(1).or_else(|| caps.get(2)).expect("a destination");
        links.push(Link {
            target: text[target.start()..target.end()].to_owned(),
            target_start: target.start(),
            related: false,
        });
    }
    let inside =
        |spans: &[(usize, usize)], at: usize| spans.iter().any(|(a, b)| *a <= at && at < *b);
    let mut used: Vec<String> = Vec::new();
    for caps in unescaped_matches(reference, &masked) {
        let at = caps.get(0).expect("group 0").start();
        if inside(&occupied, at) || inside(&definition_spans, at) {
            continue;
        }
        let label = caps
            .get(2)
            .map(|m| m.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&caps[1]);
        let key = reference_key(label);
        if definitions.iter().any(|(known, _, _)| *known == key) && !used.contains(&key) {
            used.push(key);
        }
    }
    for key in used {
        let (_, start, end) = definitions
            .iter()
            .find(|(known, _, _)| *known == key)
            .expect("a used key is defined");
        links.push(Link {
            target: text[*start..*end].to_owned(),
            target_start: *start,
            related: false,
        });
    }
    for caps in html.captures_iter(&masked) {
        let whole = caps.get(0).expect("group 0");
        if inside(&occupied, whole.start())
            || inside(&definition_spans, whole.start())
            || closing_tag.is_match(whole.as_str())
        {
            continue;
        }
        let target = caps
            .get(1)
            .or_else(|| caps.get(2))
            .or_else(|| caps.get(3))
            .expect("a target");
        links.push(Link {
            target: text[target.start()..target.end()].to_owned(),
            target_start: target.start(),
            related: false,
        });
    }
    links
}

/// The text of the fenced txt block directly under the first H1.
pub fn header_block(text: &str) -> Option<&str> {
    static H1: OnceLock<Regex> = OnceLock::new();
    let h1 = re(&H1, r"(?m)^# [^\n\r]+\n").find(text)?;
    let after = text[h1.end()..]
        .trim_start_matches('\n')
        .strip_prefix("```txt\n")?;
    let end = after.find("\n```")?;
    Some(&after[..end])
}

/// The targets of the `Related:` header field, the one structured field whose values are links.
pub fn related_links(text: &str) -> Vec<Link> {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    static ITEM: OnceLock<Regex> = OnceLock::new();
    static TOKEN: OnceLock<Regex> = OnceLock::new();
    static SCHEME: OnceLock<Regex> = OnceLock::new();
    let Some(block) = header_block(text) else {
        return Vec::new();
    };
    let value = re(&VALUE, r"^Related:\s*([^\r\n]*)");
    let item = re(&ITEM, r"^\s*-\s+([^\r\n]+)");
    let token = re(&TOKEN, r"^(?:`([^`]+)`|([^\s]+))");
    let scheme = re(&SCHEME, r"(?i)^[a-z][a-z0-9+.-]*:");
    let mut links = Vec::new();
    let mut active = false;
    let mut offset = text.find(block).unwrap_or(0);
    for line in block.split('\n') {
        let caps = if active {
            item.captures(line)
        } else {
            value.captures(line)
        };
        let Some(caps) = caps else {
            if active {
                break;
            }
            offset += line.len() + 1;
            continue;
        };
        active = true;
        let operand = caps.get(1).expect("group 1");
        if let Some(found) = token.captures(operand.as_str()) {
            let group = found.get(1).or_else(|| found.get(2)).expect("a token");
            let target = group.as_str().trim_end_matches([',', ';']);
            if (target.contains('/') || target.ends_with(".md"))
                && !target.contains('*')
                && !scheme.is_match(target)
            {
                links.push(Link {
                    target: target.to_owned(),
                    target_start: offset + operand.start() + group.start(),
                    related: true,
                });
            }
        }
        offset += line.len() + 1;
    }
    links
}

/// A link target that could not be read as a local destination (a malformed percent escape).
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidTarget;

/// A local link destination: the repository path it names and its fragment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub path: String,
    pub fragment: String,
}

fn unescape_html(value: &str) -> String {
    static ENTITY: OnceLock<Regex> = OnceLock::new();
    re(&ENTITY, r"(?i)&(#x[0-9a-f]+|#[0-9]+|amp|lt|gt|quot|apos);")
        .replace_all(value, |caps: &regex::Captures| {
            let entity = &caps[1];
            if let Some(number) = entity.strip_prefix('#') {
                let code = match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u64::from_str_radix(hex, 16).ok(),
                    None => number.parse::<u64>().ok(),
                };
                return code
                    .filter(|n| *n > 0 && *n <= 0x10ffff)
                    .and_then(|n| char::from_u32(n as u32))
                    .unwrap_or('\u{fffd}')
                    .to_string();
            }
            match entity.to_ascii_lowercase().as_str() {
                "amp" => "&",
                "lt" => "<",
                "gt" => ">",
                "quot" => "\"",
                _ => "'",
            }
            .to_owned()
        })
        .into_owned()
}

/// `decodeURIComponent`: every `%XX` is decoded; a stray `%` or a result that is not UTF-8 is an error.
fn decode_uri_component(value: &str) -> Result<String, InvalidTarget> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3).ok_or(InvalidTarget)?;
            let hex = std::str::from_utf8(hex).map_err(|_| InvalidTarget)?;
            out.push(u8::from_str_radix(hex, 16).map_err(|_| InvalidTarget)?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| InvalidTarget)
}

/// `path.posix.normalize` of a relative path.
pub fn normalize(path: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." if kept.last().is_some_and(|last| *last != "..") => {
                kept.pop();
            }
            other => kept.push(other),
        }
    }
    let mut joined = kept.join("/");
    if joined.is_empty() {
        return ".".to_owned();
    }
    if path.ends_with('/') {
        joined.push('/');
    }
    joined
}

fn dirname(file: &str) -> &str {
    match file.rfind('/') {
        Some(0) => "/",
        Some(at) => &file[..at],
        None => ".",
    }
}

/// Where a link target points, relative to the repository root: `None` for an external link or no destination.
pub fn local_destination(file: &str, target: &str) -> Result<Option<Destination>, InvalidTarget> {
    static SCHEME: OnceLock<Regex> = OnceLock::new();
    static ESCAPED: OnceLock<Regex> = OnceLock::new();
    let value = unescape_html(target);
    if re(&SCHEME, r"(?i)^(?:[a-z][a-z0-9+.-]*:|//)").is_match(&value) {
        return Ok(None);
    }
    let (before, fragment) = match value.find('#') {
        Some(hash) => (&value[..hash], decode_uri_component(&value[hash + 1..])?),
        None => (&value[..], String::new()),
    };
    let escaped = re(&ESCAPED, r##"\\([!"#$%&'()*+,\-./:;<=>?@\[\]\\^_`{|}~])"##);
    let unescaped = escaped
        .replace_all(before.split('?').next().unwrap_or(""), "$1")
        .into_owned();
    let mut pathname = decode_uri_component(&unescaped)?;
    if pathname.is_empty() {
        return Ok((!fragment.is_empty()).then(|| Destination {
            path: file.to_owned(),
            fragment,
        }));
    }
    if let Some(rest) = pathname.strip_prefix("repo/docs/") {
        pathname = format!("docs/{rest}");
    }
    let resolved = if pathname.starts_with("docs/") || pathname.starts_with('/') {
        normalize(pathname.trim_start_matches('/'))
    } else {
        normalize(&format!("{}/{pathname}", dirname(file)))
    };
    Ok(Some(Destination {
        path: resolved.strip_suffix('/').unwrap_or(&resolved).to_owned(),
        fragment,
    }))
}

/// One heading of a document as a link fragment names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub anchor: String,
    pub github_slug: String,
}

pub(crate) fn github_slug(title: &str) -> String {
    static OUT: OnceLock<Regex> = OnceLock::new();
    re(&OUT, r"[^\p{L}\p{N}\- _]")
        .replace_all(&title.trim().to_lowercase(), "")
        .replace(' ', "-")
}

pub(crate) fn heading_anchor(title: &str) -> String {
    static TAG: OnceLock<Regex> = OnceLock::new();
    static OUT: OnceLock<Regex> = OnceLock::new();
    let lowered = title.trim().to_lowercase();
    let untagged = re(&TAG, r"<[^>]*>").replace_all(&lowered, "");
    let plain: String = untagged
        .chars()
        .filter(|c| !matches!(c, '`' | '*' | '~'))
        .collect();
    let cleaned = re(&OUT, r"[^\p{L}\p{N}_\s -]")
        .replace_all(&plain, "")
        .into_owned();
    let joined = cleaned.split_whitespace().collect::<Vec<_>>().join("-");
    if joined.is_empty() {
        "section".to_owned()
    } else {
        joined
    }
}

/// One heading outside a fenced block: its level, its text, its line (1-based) and the anchors it answers to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: usize,
    pub title: String,
    pub line: usize,
    pub anchor: String,
    pub github_slug: String,
}

/// Every heading outside a fenced block, in order, duplicates numbered.
pub fn list_headings(content: &str) -> Vec<Heading> {
    static FENCE: OnceLock<Regex> = OnceLock::new();
    static HEADING: OnceLock<Regex> = OnceLock::new();
    let fence_re = re(&FENCE, r"^\s{0,3}(`{3,}|~{3,})");
    let heading_re = re(&HEADING, r"^(#{1,6})\s+(.+?)\s*#*\s*$");
    let mut headings = Vec::new();
    let mut seen: Vec<(String, usize)> = Vec::new();
    let mut fence: Option<String> = None;
    for (index, line) in content
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .enumerate()
    {
        if let Some(caps) = fence_re.captures(line) {
            let run = &caps[1];
            match &fence {
                None => fence = Some(run.to_owned()),
                Some(open)
                    if run.as_bytes()[0] == open.as_bytes()[0] && run.len() >= open.len() =>
                {
                    fence = None;
                }
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let Some(caps) = heading_re.captures(line) else {
            continue;
        };
        let title = caps[2].trim();
        let base = heading_anchor(title);
        let count = match seen.iter_mut().find(|(known, _)| *known == base) {
            Some((_, count)) => {
                *count += 1;
                *count - 1
            }
            None => {
                seen.push((base.clone(), 1));
                0
            }
        };
        headings.push(Heading {
            level: caps[1].len(),
            title: title.to_owned(),
            line: index + 1,
            anchor: if count > 0 {
                format!("{base}-{count}")
            } else {
                base
            },
            github_slug: github_slug(title),
        });
    }
    headings
}

/// Every heading's anchors, in order.
pub fn list_anchors(content: &str) -> Vec<Anchor> {
    list_headings(content)
        .into_iter()
        .map(|h| Anchor {
            anchor: h.anchor,
            github_slug: h.github_slug,
        })
        .collect()
}

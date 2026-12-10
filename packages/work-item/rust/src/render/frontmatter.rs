//! Frontmatter as text: split the fenced block off a file, read its top-level entries and write one entry back.
//! Pure functions, text in and text out. The byte layout is the one the item files have today: `key: value`
//! lines, a list as `key:` with two-space `- item` lines, a plain scalar whenever one reads back as the same
//! string and a double-quoted one otherwise.

use std::fmt;

/// A frontmatter value. `Raw` is anything the reader does not model (a nested map, a block scalar, a comment,
/// a null); it keeps the bytes after the colon so it compares and writes back unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field {
    Str(String),
    Int(i64),
    Bool(bool),
    List(Vec<String>),
    Raw(String),
}

impl Field {
    /// The text of a scalar field, `None` for a list or raw value.
    pub fn text(&self) -> Option<&str> {
        match self {
            Field::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The value as one line, for reasons and reports.
    pub fn display(&self) -> String {
        match self {
            Field::Str(s) | Field::Raw(s) => s.trim().to_string(),
            Field::Int(i) => i.to_string(),
            Field::Bool(b) => b.to_string(),
            Field::List(items) => items.join(", "),
        }
    }
}

/// A file whose frontmatter cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

/// A file cut at its frontmatter fences: `head + front + close + body` is the file.
#[derive(Debug, Clone, Copy)]
pub struct Split<'a> {
    /// A byte-order mark when present, then the opening fence line.
    pub head: &'a str,
    /// The lines between the fences.
    pub front: &'a str,
    /// The closing fence line.
    pub close: &'a str,
    /// Everything after the closing fence line: the prose, never touched by a render.
    pub body: &'a str,
}

pub fn split(text: &str) -> Option<Split<'_>> {
    let bom = if text.starts_with('\u{FEFF}') {
        '\u{FEFF}'.len_utf8()
    } else {
        0
    };
    let rest = &text[bom..];
    let first = rest.split_inclusive('\n').next()?;
    if first.trim_end() != "---" {
        return None;
    }
    let front_at = bom + first.len();
    let mut at = front_at;
    for line in text[front_at..].split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Some(Split {
                head: &text[..front_at],
                front: &text[front_at..at],
                close: line,
                body: &text[at + line.len()..],
            });
        }
        at += line.len();
    }
    None
}

/// One top-level entry: its key, the byte range of its lines inside the front text and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub start: usize,
    /// End of the entry's lines including the blank and comment lines that follow it.
    pub end: usize,
    /// End of the entry's own lines: `end` less the trailing blank and comment lines, which belong to no entry.
    pub body_end: usize,
    pub field: Field,
}

fn key_of(line: &str) -> Option<(&str, &str)> {
    let colon = line.find(':')?;
    let key = &line[..colon];
    let first = key.chars().next()?;
    if !(first.is_ascii_alphanumeric() || first == '_')
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        return None;
    }
    let rest = &line[colon + 1..];
    if rest.is_empty() || rest.starts_with([' ', '\t', '\r', '\n']) {
        Some((key, rest))
    } else {
        None
    }
}

/// The top-level entries of a front text, in file order. Lines before the first entry belong to none.
pub fn entries(front: &str) -> Vec<Entry> {
    let mut groups: Vec<(String, usize, usize, String)> = Vec::new();
    let mut at = 0;
    for line in front.split_inclusive('\n') {
        let end = at + line.len();
        match key_of(line) {
            Some((key, rest)) => groups.push((key.to_string(), at, end, rest.to_string())),
            None => {
                if let Some(last) = groups.last_mut() {
                    last.2 = end;
                }
            }
        }
        at = end;
    }
    groups
        .into_iter()
        .map(|(key, start, end, rest)| {
            let block = &front[start..end];
            let mut body_end = end;
            for line in block
                .split_inclusive('\n')
                .skip(1)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                let t = line.trim();
                if t.is_empty() || t.starts_with('#') {
                    body_end -= line.len();
                } else {
                    break;
                }
            }
            let field = read_field(&front[start..body_end], &rest);
            Entry {
                key,
                start,
                end,
                body_end,
                field,
            }
        })
        .collect()
}

fn read_field(block: &str, first_rest: &str) -> Field {
    let first_line_len = block.find('\n').map_or(block.len(), |i| i + 1);
    let continuation = &block[first_line_len..];
    let value = first_rest.trim();
    let raw = || {
        let colon = block.find(':').map_or(0, |i| i + 1);
        Field::Raw(block[colon..].to_string())
    };
    if continuation.trim().is_empty() {
        if value.is_empty() {
            return raw();
        }
        if value == "[]" {
            return Field::List(Vec::new());
        }
        return parse_scalar(value).unwrap_or_else(raw);
    }
    if !value.is_empty() {
        return raw();
    }
    let mut items = Vec::new();
    for line in continuation.lines().filter(|l| !l.trim().is_empty()) {
        let Some(item) = line.trim_start().strip_prefix('-') else {
            return raw();
        };
        if !item.starts_with([' ', '\t']) {
            return raw();
        }
        match parse_scalar(item.trim()) {
            Some(Field::Str(s)) => items.push(s),
            _ => return raw(),
        }
    }
    Field::List(items)
}

/// A quoted, boolean, canonical integer or plain string scalar; `None` for anything else.
pub fn parse_scalar(text: &str) -> Option<Field> {
    let text = text.trim();
    if let Some(inner) = text.strip_prefix('"') {
        return double_quoted_body(inner).map(Field::Str);
    }
    if let Some(inner) = text.strip_prefix('\'') {
        let body = inner.strip_suffix('\'')?;
        let mut out = String::new();
        let mut chars = body.chars();
        while let Some(c) = chars.next() {
            if c == '\'' && chars.next() != Some('\'') {
                return None;
            }
            out.push(c);
        }
        return Some(Field::Str(out));
    }
    if text.is_empty()
        || text.contains(" #")
        || text.contains("\t#")
        || text.starts_with(|c| ",[]{}#&*!|>%@`".contains(c))
    {
        return None;
    }
    match plain_kind(text) {
        Plain::Str => Some(Field::Str(text.to_string())),
        // Only the canonical spellings are modelled; any other form of the same meaning stays raw.
        Plain::Bool if text == "true" || text == "false" => Some(Field::Bool(text == "true")),
        Plain::Int => text
            .parse::<i64>()
            .ok()
            .filter(|i| i.to_string() == text)
            .map(Field::Int),
        _ => None,
    }
}

/// What a plain scalar means in the YAML 1.2 core schema, the table `fgos-yaml-doc` resolves by (its
/// `profile::resolve_plain`): `Other` is a null, float or non-decimal integer form.
#[derive(PartialEq)]
enum Plain {
    Str,
    Bool,
    Int,
    Other,
}

fn plain_kind(text: &str) -> Plain {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Plain::Other,
        "true" | "True" | "TRUE" | "false" | "False" | "FALSE" => return Plain::Bool,
        ".nan" | ".NaN" | ".NAN" | ".inf" | ".Inf" | ".INF" | "+.inf" | "+.Inf" | "+.INF"
        | "-.inf" | "-.Inf" | "-.INF" => return Plain::Other,
        _ => {}
    }
    let body = text.strip_prefix(['-', '+']).unwrap_or(text);
    if !body.is_empty() && body.bytes().all(|b| b.is_ascii_digit()) {
        return if text.starts_with('-') && body.bytes().all(|b| b == b'0') {
            Plain::Other
        } else {
            Plain::Int
        };
    }
    for (prefix, radix) in [("0x", 16), ("0o", 8)] {
        if let Some(digits) = text.strip_prefix(prefix) {
            if !digits.is_empty() && digits.chars().all(|c| c.is_digit(radix)) {
                return Plain::Other;
            }
        }
    }
    if is_float_form(body) && text.parse::<f64>().is_ok() {
        Plain::Other
    } else {
        Plain::Str
    }
}

/// `(\.[0-9]+ | [0-9]+(\.[0-9]*)?) ([eE][-+]?[0-9]+)?` with a dot or an exponent present.
fn is_float_form(body: &str) -> bool {
    let bytes = body.as_bytes();
    let digits = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let mut at = digits(0);
    let whole = at;
    let mut dotted = false;
    let mut fraction = 0;
    if bytes.get(at) == Some(&b'.') {
        dotted = true;
        fraction = digits(at + 1);
        at += 1 + fraction;
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    let mut exponent = false;
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(at + 1), Some(b'-' | b'+')));
        let count = digits(at + 1 + sign);
        if count == 0 {
            return false;
        }
        exponent = true;
        at += 1 + sign + count;
    }
    at == bytes.len() && (dotted || exponent)
}

fn double_quoted_body(inner: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = inner.chars();
    loop {
        match chars.next()? {
            '"' => return chars.as_str().trim().is_empty().then_some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
}

fn hidden(c: char) -> bool {
    matches!(
        c,
        '\u{2028}'
            | '\u{2029}'
            | '\u{FEFF}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2060}'
            | '\u{061C}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// A plain scalar that reads back as the same string; the rules of `fgos-yaml-doc`'s plain writer (a tab
/// inside a value is allowed, every other control character is not).
fn plain_ok(text: &str) -> bool {
    if text.is_empty()
        || text != text.trim()
        || text
            .chars()
            .any(|c| (c.is_control() && c != '\t') || hidden(c))
    {
        return false;
    }
    let mut chars = text.chars();
    let first = chars.next().unwrap_or(' ');
    if ",[]{}#&*!|>'\"%@`".contains(first) {
        return false;
    }
    if matches!(first, '-' | '?' | ':') && matches!(chars.next(), None | Some(' ' | '\t')) {
        return false;
    }
    if text.contains(": ")
        || text.contains(":\t")
        || text.contains(" #")
        || text.contains("\t#")
        || text.ends_with(':')
        || text.starts_with("---")
        || text.starts_with("...")
    {
        return false;
    }
    plain_kind(text) == Plain::Str
}

fn double_quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() || hidden(c) => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A string as a scalar: plain when it reads back as the same string, double-quoted otherwise.
pub fn emit_scalar(text: &str) -> String {
    if plain_ok(text) {
        text.to_string()
    } else {
        double_quoted(text)
    }
}

/// One entry as its lines, each ending in a newline.
pub fn emit_entry(key: &str, field: &Field) -> String {
    match field {
        Field::Str(s) => format!("{key}: {}\n", emit_scalar(s)),
        Field::Int(i) => format!("{key}: {i}\n"),
        Field::Bool(b) => format!("{key}: {b}\n"),
        Field::List(items) if items.is_empty() => format!("{key}: []\n"),
        Field::List(items) => {
            let mut out = format!("{key}:\n");
            for item in items {
                out.push_str(&format!("  - {}\n", emit_scalar(item)));
            }
            out
        }
        Field::Raw(raw) => format!("{key}:{raw}"),
    }
}

fn with_eol(text: String, crlf: bool) -> String {
    if crlf {
        text.replace('\n', "\r\n")
    } else {
        text
    }
}

/// Edit the entries of a front text in place. `edits` lists keys in `order`: `Some(field)` sets the key (an
/// entry that already reads as `field` is left as written), `None` drops it. A key the front lacks is inserted
/// before the entry of the next key of `order` the front has, else at the end. Every other byte stays: entries
/// the edits do not name, blank and comment lines after an entry, and the front's line ending (CRLF when the
/// front uses it).
///
/// Every replacement is located against the original text and applied from the last byte to the first, so a
/// replacement that changes length never shifts a range still to be applied.
pub fn patch_front(front: &str, order: &[&str], edits: &[(&str, Option<&Field>)]) -> String {
    let present = entries(front);
    let crlf = front.contains("\r\n");
    // (start, end, text); an insert has start == end.
    let mut ops: Vec<(usize, usize, String)> = Vec::new();
    for (key, want) in edits {
        let at = present.iter().find(|e| e.key == *key);
        match (at, want) {
            (Some(e), Some(field)) if &e.field != *field => {
                ops.push((e.start, e.body_end, with_eol(emit_entry(key, field), crlf)));
            }
            (Some(_), Some(_)) | (None, None) => {}
            (Some(e), None) => ops.push((e.start, e.body_end, String::new())),
            (None, Some(field)) => {
                let index = order.iter().position(|k| k == key).unwrap_or(order.len());
                let pos = order
                    .iter()
                    .skip(index + 1)
                    .filter(|next| !edits.iter().any(|(k, w)| k == *next && w.is_none()))
                    .find_map(|next| present.iter().find(|e| e.key == *next))
                    .map_or(front.len(), |e| e.start);
                ops.push((pos, pos, with_eol(emit_entry(key, field), crlf)));
            }
        }
    }
    // Last start first. At one start an entry's replacement goes before an insert in front of it, and inserts
    // at one position keep the order the edits listed them in.
    let mut indexed: Vec<(usize, (usize, usize, String))> = ops.into_iter().enumerate().collect();
    indexed.sort_by(|(ia, a), (ib, b)| {
        b.0.cmp(&a.0)
            .then((a.0 == a.1).cmp(&(b.0 == b.1)))
            .then(ib.cmp(ia))
    });
    let mut out = front.to_string();
    for (_, (start, end, text)) in indexed {
        out.replace_range(start..end, &text);
    }
    out
}

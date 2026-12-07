//! JavaScript source text with comments blanked, and the module specifiers found in what is left.
//!
//! The lexer tracks just enough of the token stream (the previous significant token, parenthesis heads, brace
//! kinds and template nesting) to tell a division from a regular expression literal, so a `//` or `/*` inside a
//! regular expression, string or template never starts a comment. Comments become spaces; newlines stay.

use super::scan::{boundary_before, from_specifiers, is_space, quoted, skip_space, starts_with};

const REGEX_AFTER_WORD: [&str; 14] = [
    "return",
    "typeof",
    "case",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "else",
    "do",
    "yield",
    "await",
    "instanceof",
];
const CONTROL_BEFORE_PAREN: [&str; 4] = ["if", "while", "for", "with"];
const BLOCK_AFTER_WORD: [&str; 2] = ["else", "do"];

#[derive(Clone)]
enum Last {
    None,
    Punct(char),
    Word { text: String, header: bool },
    Control,
    Value,
}

fn header_word() -> Last {
    Last::Word {
        text: "return".to_string(),
        header: true,
    }
}

fn opens_block(last: &Last, chars: &[char], index: usize) -> bool {
    match last {
        Last::None => true,
        Last::Word { header: true, .. } => true,
        Last::Word { text, .. } => BLOCK_AFTER_WORD.contains(&text.as_str()),
        Last::Punct(p) => {
            if *p == '>' {
                let mut e = index;
                while e > 0 && is_space(chars[e - 1]) {
                    e -= 1;
                }
                if e >= 2 && chars[e - 2] == '=' && chars[e - 1] == '>' {
                    return true;
                }
            }
            ")};".contains(*p)
        }
        Last::Control | Last::Value => true,
    }
}

fn blank(out: &mut [char], from: usize, to: usize) {
    let to = to.min(out.len());
    for c in out.iter_mut().take(to).skip(from) {
        if *c != '\n' {
            *c = ' ';
        }
    }
}

/// `source` with every comment blanked, same length and line numbers.
pub fn strip_comments(source: &str) -> Vec<char> {
    let src: Vec<char> = source.chars().collect();
    let mut code = src.clone();
    let n = src.len();
    let mut template_resume: Vec<usize> = Vec::new();
    let mut braces: usize = 0;
    let mut paren_is_header: Vec<bool> = Vec::new();
    let mut brace_is_block: Vec<bool> = Vec::new();
    let mut last = Last::None;
    let mut i = 0;

    // Scan a template literal body from `from`; returns the index after it and whether `${` opened.
    let scan_template = |from: usize| -> (usize, bool) {
        let mut j = from;
        while j < n {
            if src[j] == '\\' {
                j += 2;
                continue;
            }
            if src[j] == '`' {
                return (j + 1, false);
            }
            if src[j] == '$' && src.get(j + 1) == Some(&'{') {
                return (j + 2, true);
            }
            j += 1;
        }
        (n, false)
    };

    while i < n {
        let c = src[i];
        let next = src.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            let j = src[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(n, |p| i + p);
            blank(&mut code, i, j);
            i = j;
            continue;
        }
        if c == '/' && next == Some('*') {
            let mut j = n;
            let mut k = i + 2;
            while k + 1 < n {
                if src[k] == '*' && src[k + 1] == '/' {
                    j = k + 2;
                    break;
                }
                k += 1;
            }
            blank(&mut code, i, j);
            i = j;
            continue;
        }
        if c == '"' || c == '\'' {
            let mut j = i + 1;
            while j < n && src[j] != c && src[j] != '\n' {
                j += if src[j] == '\\' { 2 } else { 1 };
            }
            i = j + 1;
            last = Last::Value;
            continue;
        }
        if c == '`' || (c == '}' && braces > 0 && template_resume.last() == Some(&(braces - 1))) {
            let from = if c == '`' {
                i + 1
            } else {
                template_resume.pop();
                braces -= 1;
                i + 1
            };
            let (end, interpolation) = scan_template(from);
            if interpolation {
                template_resume.push(braces);
                braces += 1;
                last = Last::Punct('{');
            } else {
                last = Last::Value;
            }
            i = end;
            continue;
        }
        if c == '/' {
            let regex_allowed = match &last {
                Last::None => true,
                Last::Punct(p) => !")]}".contains(*p),
                Last::Word { text, .. } => REGEX_AFTER_WORD.contains(&text.as_str()),
                _ => false,
            };
            if regex_allowed {
                let mut j = i + 1;
                let mut in_class = false;
                while j < n && src[j] != '\n' {
                    if src[j] == '\\' {
                        j += 2;
                        continue;
                    }
                    if src[j] == '[' {
                        in_class = true;
                    } else if src[j] == ']' {
                        in_class = false;
                    } else if src[j] == '/' && !in_class {
                        break;
                    }
                    j += 1;
                }
                j += 1;
                while j < n && src[j].is_ascii_alphabetic() {
                    j += 1;
                }
                i = j;
                last = Last::Value;
                continue;
            }
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let mut j = i + 1;
            while j < n && (src[j].is_ascii_alphanumeric() || src[j] == '_' || src[j] == '$') {
                j += 1;
            }
            let word: String = src[i..j].iter().collect();
            last = if REGEX_AFTER_WORD.contains(&word.as_str()) {
                Last::Word {
                    text: word,
                    header: false,
                }
            } else if CONTROL_BEFORE_PAREN.contains(&word.as_str()) {
                Last::Control
            } else {
                Last::Value
            };
            i = j;
            continue;
        }
        if c.is_ascii_digit() {
            let mut j = i + 1;
            while j < n && (src[j].is_ascii_alphanumeric() || src[j] == '_' || src[j] == '.') {
                j += 1;
            }
            i = j;
            last = Last::Value;
            continue;
        }
        if c == '{' {
            braces += 1;
            brace_is_block.push(opens_block(&last, &src, i));
        } else if c == '}' {
            braces = braces.saturating_sub(1);
            if brace_is_block.pop() == Some(true) {
                last = header_word();
                i += 1;
                continue;
            }
        }
        if c == '(' {
            paren_is_header.push(matches!(last, Last::Control));
        } else if c == ')' {
            last = if paren_is_header.pop() == Some(true) {
                header_word()
            } else {
                Last::Punct(c)
            };
            i += 1;
            continue;
        }
        if !is_space(c) {
            last = Last::Punct(c);
        }
        i += 1;
    }
    code
}

/// Every module specifier `source` imports in code: static `import`/`export ... from`, side-effect `import
/// 'x'`, dynamic `import('x')` and `require('x')` with a literal. Comments are not read.
pub fn extract_imports(source: &str) -> Vec<String> {
    let code = strip_comments(source);
    let mut specs = from_specifiers(&code, &["import", "export"]);
    specs.extend(literal_after(&code, "import", false, &['\'', '"']));
    specs.extend(literal_after(&code, "import", true, &['\'', '"', '`']));
    specs.extend(literal_after(&code, "require", true, &['\'', '"', '`']));
    specs
}

/// The re-export specifiers: `export ... from '<spec>'`.
pub fn extract_reexport_specifiers(source: &str) -> Vec<String> {
    from_specifiers(&strip_comments(source), &["export"])
}

/// `\bword\s*'spec'` (a side-effect import), or with `call` `\bword\(\s*'spec'\s*[,)]` for `import` and
/// `\s*\)` for `require`.
fn literal_after(chars: &[char], word: &str, call: bool, quotes: &[char]) -> Vec<String> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !(starts_with(chars, i, word) && boundary_before(chars, i)) {
            i += 1;
            continue;
        }
        let mut j = i + word.len();
        if call {
            if chars.get(j) != Some(&'(') {
                i += 1;
                continue;
            }
            j += 1;
        }
        j = skip_space(chars, j);
        let Some((spec, after)) = quoted(chars, j, quotes) else {
            i += 1;
            continue;
        };
        let end = if call {
            let k = skip_space(chars, after);
            match chars.get(k) {
                Some(')') => Some(k + 1),
                Some(',') if word == "import" => Some(k + 1),
                _ => None,
            }
        } else {
            Some(after)
        };
        match end {
            Some(end) => {
                found.push(spec);
                i = end;
            }
            None => i += 1,
        }
    }
    found
}

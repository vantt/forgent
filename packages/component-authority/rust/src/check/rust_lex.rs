//! Rust source text with comments and `#[cfg(test)]` code blanked.
//!
//! Comments become spaces (newlines stay); string, raw string and character literals are skipped so a comment
//! marker inside one is not a comment, but their text is left as written. A `#[cfg(test)]` module or function
//! is found by one brace counter, so a brace inside a string or character literal there shifts the count.

use super::scan::{boundary_after, is_space, is_word, starts_with};

fn blank(out: &mut [char], from: usize, to: usize) {
    let to = to.min(out.len());
    for c in out.iter_mut().take(to).skip(from) {
        if *c != '\n' {
            *c = ' ';
        }
    }
}

/// `b?r#*"` at `i` (a raw string opener): the number of `#` and the opener's length.
fn raw_opener(src: &[char], i: usize) -> Option<(usize, usize)> {
    let mut j = i;
    if src.get(j) == Some(&'b') {
        j += 1;
    }
    if src.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let hashes = src[j..].iter().take_while(|&&c| c == '#').count();
    j += hashes;
    // The opener is matched inside a 12-character window.
    if src.get(j) == Some(&'"') && j + 1 - i <= 12 {
        Some((hashes, j + 1 - i))
    } else {
        None
    }
}

/// The length of a character literal at `i`: `'x'`, or `'\` then any character, then up to the next `'`.
fn char_literal(src: &[char], i: usize) -> Option<usize> {
    let window = &src[i..src.len().min(i + 12)];
    match window.get(1)? {
        '\\' => {
            let second = window.get(2)?;
            if *second == '\n' {
                return None;
            }
            let close = window[3.min(window.len())..]
                .iter()
                .position(|&c| c == '\'')?;
            Some(3 + close + 1)
        }
        '\'' => None,
        _ => (window.get(2) == Some(&'\'')).then_some(3),
    }
}

/// `source` with comments blanked, as chars of the same count.
pub fn strip_comments(source: &str) -> Vec<char> {
    let src: Vec<char> = source.chars().collect();
    let mut out = src.clone();
    let n = src.len();
    let mut i = 0;
    while i < n {
        let c = src[i];
        if c == '/' && src.get(i + 1) == Some(&'/') {
            let j = src[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(n, |p| i + p);
            blank(&mut out, i, j);
            i = j;
            continue;
        }
        if c == '/' && src.get(i + 1) == Some(&'*') {
            let mut j = n;
            let mut k = i + 2;
            while k + 1 < n {
                if src[k] == '*' && src[k + 1] == '/' {
                    j = k + 2;
                    break;
                }
                k += 1;
            }
            blank(&mut out, i, j);
            i = j;
            continue;
        }
        if let Some((hashes, len)) = raw_opener(&src, i) {
            if i == 0 || !is_word(src[i - 1]) {
                let close: Vec<char> = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', hashes))
                    .collect();
                let from = i + len;
                let found = (from..n).find(|&k| starts_with_slice(&src, k, &close));
                i = found.map_or(n, |k| k + close.len());
                continue;
            }
        }
        if c == '"' {
            let mut j = i + 1;
            while j < n && src[j] != '"' {
                j += if src[j] == '\\' { 2 } else { 1 };
            }
            i = j + 1;
            continue;
        }
        if c == '\'' {
            i += char_literal(&src, i).unwrap_or(1);
            continue;
        }
        i += 1;
    }
    out
}

fn starts_with_slice(chars: &[char], i: usize, pat: &[char]) -> bool {
    chars.len() >= i + pat.len() && chars[i..i + pat.len()] == *pat
}

fn skip_spaces(chars: &[char], mut i: usize) -> usize {
    while i < chars.len() && is_space(chars[i]) {
        i += 1;
    }
    i
}

/// `\s+` at `i`: the index after at least one space, else `None`.
fn spaces1(chars: &[char], i: usize) -> Option<usize> {
    let j = skip_spaces(chars, i);
    (j > i).then_some(j)
}

fn word_run(chars: &[char], i: usize) -> usize {
    let mut j = i;
    while j < chars.len() && is_word(chars[j]) {
        j += 1;
    }
    j
}

/// After `]` of a `#[cfg(test...)]` attribute at `i`: further attributes, an optional visibility, then a
/// `mod name {` or `fn name ... {`. The index of the opening brace.
fn test_item_brace(chars: &[char], mut i: usize) -> Option<usize> {
    i = skip_spaces(chars, i);
    while starts_with(chars, i, "#[") {
        let close = chars[i..].iter().position(|&c| c == ']')?;
        i = skip_spaces(chars, i + close + 1);
    }
    if starts_with(chars, i, "pub") {
        let mut j = i + 3;
        if chars.get(j) == Some(&'(') {
            let close = chars[j..].iter().position(|&c| c == ')')?;
            j += close + 1;
        }
        if let Some(after) = spaces1(chars, j) {
            i = after;
        }
    }
    if starts_with(chars, i, "mod") {
        let j = spaces1(chars, i + 3)?;
        let k = word_run(chars, j);
        if k > j {
            let m = skip_spaces(chars, k);
            if chars.get(m) == Some(&'{') {
                return Some(m);
            }
        }
    }
    if starts_with(chars, i, "fn") {
        let j = spaces1(chars, i + 2)?;
        let k = word_run(chars, j);
        if k > j {
            return chars[k..].iter().position(|&c| c == '{').map(|p| k + p);
        }
    }
    None
}

/// `[start, end]` offsets of each `#[cfg(test)]` module or function in lexed `code`.
pub fn test_ranges(code: &[char]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < code.len() {
        if starts_with(code, i, "#[cfg(") {
            let mut j = i + 6;
            if starts_with(code, j, "all(") {
                j += 4;
            }
            if starts_with(code, j, "test") && boundary_after(code, j + 4) {
                if let Some(close) = code[j + 4..].iter().position(|&c| c == ']') {
                    if let Some(open) = test_item_brace(code, j + 4 + close + 1) {
                        let mut depth = 0i64;
                        let mut end = open;
                        while end < code.len() {
                            if code[end] == '{' {
                                depth += 1;
                            } else if code[end] == '}' {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            end += 1;
                        }
                        ranges.push((i, end));
                        i = open + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    ranges
}

/// Rust code with comments and `#[cfg(test)]` code blanked, same length and line numbers.
pub fn code_text(source: &str) -> Vec<char> {
    let mut code = strip_comments(source);
    let ranges = test_ranges(&code);
    for (from, to) in ranges {
        blank(&mut code, from, to + 1);
    }
    code
}

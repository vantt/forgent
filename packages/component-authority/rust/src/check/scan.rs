//! Small text-scanning helpers over `char` slices, shared by the lexers and readers.

pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// JavaScript `\s`.
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// `\b` before a word character at `i`.
pub fn boundary_before(chars: &[char], i: usize) -> bool {
    i == 0 || !is_word(chars[i - 1])
}

/// `\b` after a word character ending just before `i`.
pub fn boundary_after(chars: &[char], i: usize) -> bool {
    i >= chars.len() || !is_word(chars[i])
}

pub fn starts_with(chars: &[char], i: usize, text: &str) -> bool {
    text.chars()
        .enumerate()
        .all(|(k, c)| chars.get(i + k) == Some(&c))
}

pub fn skip_space(chars: &[char], mut i: usize) -> usize {
    while i < chars.len() && is_space(chars[i]) {
        i += 1;
    }
    i
}

/// `(q)([^q-set]+)\1` at `i`: an opening quote from `quotes`, a non-empty run holding no quote of the set and
/// the same quote again. Returns the run and the index after the closing quote.
pub fn quoted(chars: &[char], i: usize, quotes: &[char]) -> Option<(String, usize)> {
    let q = *chars.get(i)?;
    if !quotes.contains(&q) {
        return None;
    }
    let mut j = i + 1;
    while j < chars.len() && !quotes.contains(&chars[j]) {
        j += 1;
    }
    if j == i + 1 || chars.get(j) != Some(&q) {
        return None;
    }
    Some((chars[i + 1..j].iter().collect(), j + 1))
}

/// The module specifiers named by `(import|export)... from '<spec>'` for the given leading words: the word at
/// a word boundary, any text up to the next `;`, then `from` and a quoted specifier. Scanning resumes after
/// each match.
pub fn from_specifiers(chars: &[char], words: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let word = words.iter().find(|w| {
            starts_with(chars, i, w)
                && boundary_before(chars, i)
                && boundary_after(chars, i + w.len())
        });
        let Some(word) = word else {
            i += 1;
            continue;
        };
        let mut k = i + word.len();
        let mut end = None;
        while k < chars.len() && chars[k] != ';' {
            if starts_with(chars, k, "from") && boundary_before(chars, k) {
                let j = skip_space(chars, k + 4);
                if let Some((spec, after)) = quoted(chars, j, &['\'', '"']) {
                    found.push(spec);
                    end = Some(after);
                    break;
                }
            }
            k += 1;
        }
        i = end.unwrap_or(i + 1);
    }
    found
}

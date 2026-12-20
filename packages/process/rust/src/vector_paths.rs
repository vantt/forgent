//! Paths of a vector recorded on Linux, read on another platform (feature `test-support`, dev-dependency only).
//!
//! The recordings name absolute paths in their POSIX spelling (`/r/run`) and join them with `/`. A platform whose
//! absolute paths carry a drive and whose joins write `\` answers `D:\r\run` for the same call. A test that replays a
//! recording on such a platform spells the recording's paths the platform's way ([`native`]) when the call needs an
//! absolute path, and compares both sides through [`posix`] (every separator a slash, no drive letter). On Linux and
//! macOS every function here returns its input unchanged.

use serde_json::Value;

/// A rooted path of a recording spelled as the platform spells an absolute one: `/runs/u1` is `D:\runs\u1` on
/// Windows (the drive of the current directory). Anything else is unchanged.
pub fn native_abs(recorded: &str) -> String {
    if cfg!(windows) && recorded.starts_with('/') {
        std::path::absolute(recorded)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|_| recorded.to_owned())
    } else {
        recorded.to_owned()
    }
}

/// `text` with every rooted path in it (a word that starts with `/` after a space, a quote, a bracket or a comma, or
/// at the start) spelled as [`native_abs`] spells it.
pub fn native_text(text: &str) -> String {
    rewrite_rooted_words(text, &native_abs)
}

fn rewrite_rooted_words(text: &str, spell: &dyn Fn(&str) -> String) -> String {
    if !cfg!(windows) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let opens = chars[at] == '/'
            && (at == 0 || matches!(chars[at - 1], ' ' | '"' | '\'' | '(' | '[' | ','));
        if !opens {
            out.push(chars[at]);
            at += 1;
            continue;
        }
        // A word ends at a delimiter, or at an escaped quote (`\"`) that closes a string inside the text.
        let end = (at..chars.len())
            .find(|&n| {
                matches!(chars[n], ' ' | '"' | '\'' | ')' | ']' | ',')
                    || (chars[n] == '\\' && chars.get(n + 1) == Some(&'"'))
            })
            .unwrap_or(chars.len());
        let word: String = chars[at..end].iter().collect();
        out.push_str(&spell(&word));
        at = end;
    }
    out
}

/// [`native_text`] for text that holds JSON or TOML strings: each path put in is escaped for a string (a backslash
/// written twice), so the text still parses.
pub fn native_string_text(text: &str) -> String {
    // The drive and the separators only: a `..` inside a recorded path is part of what the recording tests, so it is
    // not resolved here (unlike [`native_abs`]).
    rewrite_rooted_words(text, &|word| {
        let drive = native_abs("/");
        let drive = drive.trim_end_matches('\\');
        json_escaped(&format!("{drive}{}", word.replace('/', "\\")))
    })
}

/// `value` with every string read through [`native_text`].
pub fn native(value: Value) -> Value {
    map_strings(value, &native_text)
}

/// `text` as a recording spells its paths: every separator a slash and no drive letter before a rooted path
/// (`D:\r\run` reads `/r/run`).
pub fn posix_str(text: &str) -> String {
    if !cfg!(windows) {
        return text.to_owned();
    }
    let slashed: Vec<char> = text.replace('\\', "/").chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < slashed.len() {
        let drive = at + 2 < slashed.len()
            && slashed[at].is_ascii_alphabetic()
            && slashed[at + 1] == ':'
            && slashed[at + 2] == '/'
            && (at == 0
                || matches!(
                    slashed[at - 1],
                    ' ' | '"' | '\'' | '`' | '(' | '[' | ',' | '='
                ));
        if drive {
            at += 2;
        } else {
            out.push(slashed[at]);
            at += 1;
        }
    }
    out
}

/// `value` with every string read through [`posix_str`].
pub fn posix(value: Value) -> Value {
    map_strings(value, &posix_str)
}

/// JSON text read through [`posix_str`]: an escaped backslash (two characters in the text) is a separator.
pub fn posix_text(text: &str) -> String {
    if cfg!(windows) {
        posix_str(&text.replace("\\\\", "/"))
    } else {
        text.to_owned()
    }
}

/// `text` as it reads inside a JSON string (quotes and backslashes escaped), for a value substituted into JSON text:
/// a Windows path stays one valid string.
pub fn json_escaped(text: &str) -> String {
    let quoted = serde_json::to_string(text).expect("a string is JSON");
    quoted[1..quoted.len() - 1].to_owned()
}

fn map_strings(value: Value, change: &dyn Fn(&str) -> String) -> Value {
    match value {
        Value::String(text) => Value::String(change(&text)),
        Value::Array(items) => {
            Value::Array(items.into_iter().map(|v| map_strings(v, change)).collect())
        }
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| (change(&key), map_strings(value, change)))
                .collect(),
        ),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorded_path_is_read_the_same_whatever_the_platform_spelled_it() {
        assert_eq!(
            posix_str("D:\\r\\run\\out"),
            if cfg!(windows) {
                "/r/run/out"
            } else {
                "D:\\r\\run\\out"
            }
        );
        assert_eq!(
            posix_str("see D:/vec/ws-a now"),
            if cfg!(windows) {
                "see /vec/ws-a now"
            } else {
                "see D:/vec/ws-a now"
            }
        );
        assert_eq!(posix_str("a/b"), "a/b");
    }

    #[test]
    fn a_string_made_for_json_text_stays_one_string() {
        let text = format!("{{\"p\":\"{}\"}}", json_escaped("a\\b\"c"));
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["p"], "a\\b\"c");
    }

    #[cfg(windows)]
    #[test]
    fn a_dot_dot_inside_a_recorded_path_inside_a_string_is_kept() {
        let text = native_string_text("{\"trusted\":[\"/a/b/../repo/\"]}");
        assert!(text.contains("\\\\a\\\\b\\\\..\\\\repo\\\\"), "{text}");
    }
}

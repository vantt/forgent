//! The CLI argument parser, the Rust twin of `src/cli/parse-args.mjs`.
//!
//! Both read a call the same way: `--name value` takes the next token unless it starts with `--`, a bare
//! `--name` is `true`, everything else is positional in order. There is no `--name=value` form and no short
//! flag; `-h` is a positional here, as in Node. A repeated flag keeps its last use, except the repeatable
//! flags, which collect every use. The rows of `test/rust-host/fixtures/parse-args-vectors.json` are the shared
//! contract; Node reads the same file in `test/cli/parse-args-vectors.test.mjs`.

use std::ffi::OsString;

/// Levenshtein edit distance between two names, counted in characters. The one copy in the Rust tree: command-line
/// and config-key did-you-mean and friction signature matching all call it. Callers that ignore case lower both sides.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(ca != *cb))
                .min(above + 1)
                .min(row[j] + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}

/// Flags given more than once collect every use into a list (`REPEATABLE_FLAGS` in `parse-args.mjs`).
pub const REPEATABLE_FLAGS: [&str; 2] = ["context-ref", "param"];

/// One use of a flag: bare, or with a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlagScalar {
    Bool,
    Str(String),
}

/// What a flag name maps to: its last use, or every use for a repeatable flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlagValue {
    One(FlagScalar),
    Many(Vec<FlagScalar>),
}

/// The flags in order of first appearance, and the positionals in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedArgs {
    pub flags: Vec<(String, FlagValue)>,
    pub positional: Vec<String>,
    /// The index, in the tokens read, of the first positional: the token a verb takes as its sub-command.
    pub first_positional_at: Option<usize>,
}

impl ParsedArgs {
    pub fn flag(&self, name: &str) -> Option<&FlagValue> {
        self.flags
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }
}

/// Whether `name` is a JavaScript array index (a canonical whole number below 2^32 - 1), the keys an object lists
/// before every other name.
fn is_array_index(name: &str) -> bool {
    let canonical = name == "0" || (!name.starts_with('0') && !name.is_empty());
    canonical
        && name.bytes().all(|b| b.is_ascii_digit())
        && name.parse::<u64>().is_ok_and(|n| n < u64::from(u32::MAX))
}

impl ParsedArgs {
    /// The flag names in the order `Object.keys` lists them for the Node parser's `flags` object: whole-number names
    /// ascending first, then every other name by first appearance. Picking "the first unknown flag" in this order
    /// names the same flag the Node CLI names.
    pub fn names_in_node_order(&self) -> Vec<&str> {
        let (mut indexes, others): (Vec<&str>, Vec<&str>) = self
            .flags
            .iter()
            .map(|(name, _)| name.as_str())
            .partition(|name| is_array_index(name));
        indexes.sort_by_key(|name| name.parse::<u64>().unwrap_or(u64::MAX));
        indexes.extend(others);
        indexes
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ParseArgsError {
    #[error("argument {index} is not valid UTF-8: {lossy:?}")]
    NonUtf8 { index: usize, lossy: String },
}

/// Reads `args` (the tokens after the verb, Node's `rest`) with Node's rules. A token that is not UTF-8 is refused by
/// position, never lossily converted.
pub fn parse_args(args: &[OsString]) -> Result<ParsedArgs, ParseArgsError> {
    parse_args_repeating(args, &[])
}

/// [`parse_args`] where the flags in `repeatable` (written as `--name`) also collect every use, beside the shared
/// `REPEATABLE_FLAGS`: a verb whose grammar repeats its own flags keeps each use instead of the last.
pub fn parse_args_repeating(
    args: &[OsString],
    repeatable: &[&str],
) -> Result<ParsedArgs, ParseArgsError> {
    let tokens = args
        .iter()
        .enumerate()
        .map(|(index, token)| {
            token.to_str().ok_or_else(|| ParseArgsError::NonUtf8 {
                index,
                lossy: token.to_string_lossy().into_owned(),
            })
        })
        .collect::<Result<Vec<&str>, _>>()?;
    let mut parsed = ParsedArgs::default();
    let mut i = 0;
    while i < tokens.len() {
        let Some(key) = tokens[i].strip_prefix("--") else {
            parsed.first_positional_at.get_or_insert(i);
            parsed.positional.push(tokens[i].to_owned());
            i += 1;
            continue;
        };
        let scalar = match tokens.get(i + 1) {
            Some(next) if !next.starts_with("--") => {
                i += 1;
                FlagScalar::Str((*next).to_owned())
            }
            _ => FlagScalar::Bool,
        };
        i += 1;
        record(&mut parsed.flags, key, scalar, repeatable);
    }
    Ok(parsed)
}

fn record(
    flags: &mut Vec<(String, FlagValue)>,
    key: &str,
    scalar: FlagScalar,
    repeatable: &[&str],
) {
    // Assigning a non-object to `__proto__` is a no-op in JavaScript, so Node never records that flag.
    if key == "__proto__" {
        return;
    }
    let slot = flags.iter().position(|(name, _)| name == key);
    if REPEATABLE_FLAGS.contains(&key)
        || repeatable
            .iter()
            .any(|flag| flag.strip_prefix("--") == Some(key))
    {
        match slot.map(|at| &mut flags[at].1) {
            Some(FlagValue::Many(all)) => all.push(scalar),
            _ => flags.push((key.to_owned(), FlagValue::Many(vec![scalar]))),
        }
    } else if let Some(at) = slot {
        flags[at].1 = FlagValue::One(scalar);
    } else {
        flags.push((key.to_owned(), FlagValue::One(scalar)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    const VECTORS: &str =
        include_str!("../../../../test/rust-host/fixtures/parse-args-vectors.json");

    fn scalar_json(scalar: &FlagScalar) -> Value {
        match scalar {
            FlagScalar::Bool => json!(true),
            FlagScalar::Str(text) => json!(text),
        }
    }

    fn flags_json(parsed: &ParsedArgs) -> Value {
        let mut map = serde_json::Map::new();
        for (key, value) in &parsed.flags {
            map.insert(
                key.clone(),
                match value {
                    FlagValue::One(one) => scalar_json(one),
                    FlagValue::Many(many) => Value::Array(many.iter().map(scalar_json).collect()),
                },
            );
        }
        Value::Object(map)
    }

    #[test]
    fn every_shared_vector_row_parses_as_node_parses_it() {
        let doc: Value = serde_json::from_str(VECTORS).expect("vector file is JSON");
        let rows = doc["rows"].as_array().expect("rows array");
        assert!(!rows.is_empty());
        for row in rows {
            let name = row["name"].as_str().expect("row name");
            let argv: Vec<OsString> = row["argv"]
                .as_array()
                .expect("row argv")
                .iter()
                .map(|token| OsString::from(token.as_str().expect("argv token")))
                .collect();
            let parsed =
                parse_args(&argv).unwrap_or_else(|err| panic!("row {name:?} refused: {err}"));
            assert_eq!(flags_json(&parsed), row["flags"], "row {name:?} flags");
            assert_eq!(
                json!(parsed.positional),
                row["positional"],
                "row {name:?} positional"
            );
            if let Some(keys) = row.get("keys") {
                assert_eq!(
                    json!(parsed.names_in_node_order()),
                    *keys,
                    "row {name:?} key order"
                );
            }
        }
    }

    #[test]
    fn flags_keep_first_appearance_order_when_a_flag_repeats() {
        let argv: Vec<OsString> = ["--a", "1", "--b", "2", "--a", "3"]
            .iter()
            .map(OsString::from)
            .collect();
        let parsed = parse_args(&argv).unwrap();
        let names: Vec<&str> = parsed.flags.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
        assert_eq!(
            parsed.flag("a"),
            Some(&FlagValue::One(FlagScalar::Str("3".into())))
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_token_that_is_not_utf8_is_refused_by_position() {
        use std::os::unix::ffi::OsStringExt;
        let argv = vec![
            OsString::from("start"),
            OsString::from_vec(vec![b'-', b'-', 0xff]),
        ];
        let err = parse_args(&argv).unwrap_err();
        assert_eq!(
            err,
            ParseArgsError::NonUtf8 {
                index: 1,
                lossy: "--\u{fffd}".into()
            }
        );
    }

    #[test]
    fn the_first_positional_is_found_wherever_it_stands_among_the_flags() {
        let at = |list: &[&str]| {
            let argv: Vec<OsString> = list.iter().map(OsString::from).collect();
            parse_args(&argv).unwrap().first_positional_at
        };
        assert_eq!(at(&["list", "--json"]), Some(0));
        assert_eq!(at(&["--limit", "3", "list"]), Some(2));
        assert_eq!(
            at(&["--json", "list"]),
            None,
            "the flag took it as its value"
        );
        assert_eq!(at(&[]), None);
    }
}

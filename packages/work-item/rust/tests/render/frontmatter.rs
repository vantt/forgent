//! Frontmatter text: fences, entries, scalar quoting and the blob sha.

use fgos_work_item::render::frontmatter::{emit_entry, emit_scalar, entries, parse_scalar, split};
use fgos_work_item::render::{blob_sha, Field};

#[test]
fn a_file_splits_at_its_fences_and_the_pieces_join_back_to_the_file() {
    let text = "---\nid: a\ntitle: t\n---\n\n# Why\n\nbody\n";
    let s = split(text).unwrap();
    assert_eq!(s.front, "id: a\ntitle: t\n");
    assert_eq!(s.body, "\n# Why\n\nbody\n");
    assert_eq!(format!("{}{}{}{}", s.head, s.front, s.close, s.body), text);
    assert!(split("no fence\n").is_none());
    assert!(split("---\nid: a\n").is_none());
}

#[test]
fn strings_that_would_read_back_as_something_else_are_quoted() {
    for text in [
        "true",
        "12",
        "1.5",
        "null",
        "a: b",
        "x #y",
        "- a",
        "",
        " pad",
        "{a}",
        "it's: \"q\"",
        "tab\there",
        "line\nbreak",
        "2026-12-10 #",
        "0x1f",
    ] {
        let written = emit_scalar(text);
        assert_eq!(
            parse_scalar(&written),
            Some(Field::Str(text.to_string())),
            "{text:?} written as {written}"
        );
    }
    // The core-schema forms fgos-yaml-doc reads as a null, bool, number or infinity are quoted; "NaN" and
    // "inf" are plain strings there and stay plain.
    for text in [
        "~",
        "Null",
        "NULL",
        "True",
        "FALSE",
        ".inf",
        ".Inf",
        "+.INF",
        "-.inf",
        ".nan",
        ".NaN",
        "+1",
        "-3",
        "-0",
        "0o17",
        "0x1F",
        "1e3",
        "1.",
        ".5",
        "-2.5E-3",
        "99999999999999999999",
        "a\t#b",
        "- \tx",
        "k:\tv",
    ] {
        let written = emit_scalar(text);
        assert!(written.starts_with('"'), "{text:?} written as {written}");
        assert_eq!(parse_scalar(&written), Some(Field::Str(text.to_string())));
    }
    for text in [
        "NaN",
        "inf",
        "Infinity",
        "1_000",
        "0xZZ",
        "1e",
        "tab\there",
        "v1.2.3",
    ] {
        assert_eq!(emit_scalar(text), text, "{text:?}");
        assert_eq!(parse_scalar(text), Some(Field::Str(text.to_string())));
    }
    // Only canonical spellings read as a bool or an integer; other forms of the same meaning stay raw.
    assert_eq!(parse_scalar("true"), Some(Field::Bool(true)));
    assert_eq!(parse_scalar("True"), None);
    assert_eq!(parse_scalar("7"), Some(Field::Int(7)));
    assert_eq!(parse_scalar("+7"), None);
    assert_eq!(parse_scalar(".inf"), None);
    assert_eq!(emit_scalar("2026-12-10"), "2026-12-10");
    assert_eq!(
        emit_scalar("plain words (and more)"),
        "plain words (and more)"
    );
    assert_eq!(emit_scalar("a: b"), "\"a: b\"");
}

#[test]
fn entries_read_scalars_lists_and_keep_anything_else_as_raw() {
    let front = "id: a\ntitle: \"x: y\"\nactive: true\nrank: 3\nsource:\n  - one\n  - two\nnone: []\nnested:\n  k: v\nempty:\n";
    let got = entries(front);
    let field = |k: &str| got.iter().find(|e| e.key == k).unwrap().field.clone();
    assert_eq!(field("id"), Field::Str("a".into()));
    assert_eq!(field("title"), Field::Str("x: y".into()));
    assert_eq!(field("active"), Field::Bool(true));
    assert_eq!(field("rank"), Field::Int(3));
    assert_eq!(
        field("source"),
        Field::List(vec!["one".into(), "two".into()])
    );
    assert_eq!(field("none"), Field::List(vec![]));
    assert_eq!(field("nested"), Field::Raw("\n  k: v\n".into()));
    assert_eq!(field("empty"), Field::Raw("\n".into()));
    // Ranges cover every line once.
    assert_eq!(got.first().unwrap().start, 0);
    assert_eq!(got.last().unwrap().end, front.len());
    for pair in got.windows(2) {
        assert_eq!(pair[0].end, pair[1].start);
    }
}

#[test]
fn an_entry_written_reads_back_as_the_same_field() {
    for (key, field) in [
        ("a", Field::Str("v: w".into())),
        ("b", Field::Int(7)),
        ("c", Field::Bool(false)),
        ("d", Field::List(vec!["x".into(), "y z".into()])),
        ("e", Field::List(vec![])),
    ] {
        let text = emit_entry(key, &field);
        let got = entries(&text);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].field, field, "{text}");
    }
}

#[test]
fn the_blob_sha_is_the_one_git_gives() {
    assert_eq!(blob_sha(""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    assert_eq!(
        blob_sha("hello\n"),
        "ce013625030ba8dba906f756967f9e9ca394464a"
    );
}

//! The two generated indexes read off the docs tree: the end-user docs index (`knowledge::enduser_index`) and the
//! decisions index (`knowledge::decision_index`).

use fgos_documentation::knowledge::decision_index;
use fgos_documentation::knowledge::enduser_index::{
    build, captures, enumerate, render, DocEntry, EnumerateError, QUADRANTS, QUADRANT_META,
};
use fgos_documentation::knowledge::view::{Doc, Lifecycle, Topic, TopicStatus, View};
use fgos_documentation::knowledge::KnowledgeEvent;
use serde_json::{json, Value};
use std::fs;

// ---- the end-user docs index ----------------------------------------------------------------------------------

fn entry(quadrant: &str, path: &str, title: Option<&str>) -> DocEntry {
    DocEntry {
        quadrant: quadrant.to_owned(),
        doc_path: path.to_owned(),
        title: title.map(str::to_owned),
    }
}

fn capture(id: &str, path: &str) -> (String, String) {
    (id.to_owned(), path.to_owned())
}

/// A registry with one active topic and one live doc at `path` that was once at `alias`.
fn registry(path: &str, alias: &str) -> View {
    let mut view = View::default();
    view.topics.insert(
        "t1".into(),
        Topic {
            topic_id: "t1".into(),
            status: TopicStatus::Active,
            ..Topic::default()
        },
    );
    view.docs.insert(
        "t1:guide".into(),
        Doc {
            doc_id: "t1:guide".into(),
            topic_id: "t1".into(),
            role: "guide".into(),
            doc_lifecycle: Lifecycle::Active,
            current_path: path.into(),
            aliases: vec![json!(alias)],
            ..Doc::default()
        },
    );
    view
}

#[test]
fn every_quadrant_says_what_it_is_for_and_who_it_is_for() {
    for quadrant in QUADRANTS {
        let (_, purpose, audience) = QUADRANT_META
            .iter()
            .find(|(q, _, _)| *q == quadrant)
            .unwrap();
        assert!(!purpose.is_empty() && !audience.is_empty(), "{quadrant}");
    }
}

#[test]
fn an_entry_carries_its_quadrants_purpose_and_the_first_capture_that_recorded_its_path() {
    let docs = [
        entry("how-to", "docs/how-to/a.md", Some("A")),
        entry("explanation", "docs/explanation/b.md", None),
        entry("how-to", "docs/how-to/a.md", Some("A again")),
    ];
    let captures = [
        capture("other", "docs/how-to/z.md"),
        capture("first", "docs/how-to/a.md"),
        capture("second", "docs/how-to/a.md"),
    ];
    let entries = build(&docs, &captures, &View::default());
    assert_eq!(
        serde_json::to_value(&entries).unwrap(),
        json!([
            {
                "quadrant": "how-to",
                "purpose": "Show the steps to accomplish one specific, already-understood goal.",
                "audience": "A user who already knows the system and wants a concrete recipe.",
                "docPath": "docs/how-to/a.md",
                "title": "A",
                "sourceCaptureId": "first"
            },
            {
                "quadrant": "explanation",
                "purpose": "Clarify why the system is shaped the way it is, and the tradeoffs behind it.",
                "audience": "A user seeking understanding of the design, not a task to complete.",
                "docPath": "docs/explanation/b.md",
                "title": null,
                "sourceCaptureId": null
            }
        ]),
        "one entry per doc path, the first wins"
    );
    assert!(build(&[], &captures, &View::default()).is_empty());
}

#[test]
fn a_capture_recorded_at_a_docs_old_path_is_found_through_the_registry_with_the_docs_aliases() {
    let view = registry("docs/how-to/new.md", "docs/how-to/old.md");
    let docs = [entry("how-to", "docs/how-to/new.md", Some("New"))];
    let entries = build(&docs, &[capture("cap", "docs/how-to/old.md")], &view);
    assert_eq!(entries[0].source_capture_id.as_deref(), Some("cap"));
    assert_eq!(entries[0].aliases, [json!("docs/how-to/old.md")]);
    let text = render(&entries);
    assert!(text.starts_with("[\n  {\n    \"quadrant\": \"how-to\",\n"));
    assert!(text.ends_with(
        "    \"sourceCaptureId\": \"cap\",\n    \"aliases\": [\n      \"docs/how-to/old.md\"\n    ]\n  }\n]\n"
    ));
    assert_eq!(render(&[]), "[]\n");
}

#[test]
fn a_captures_doc_path_is_the_last_one_its_events_recorded_in_first_seen_order() {
    let outcome = |payload: Value| KnowledgeEvent {
        event_type: "work.outcome".into(),
        payload,
        ts: "2026-01-01T00:00:00.000Z".into(),
    };
    let events = [
        outcome(json!({ "id": "a", "predicted": "x" })),
        outcome(json!({ "id": "b", "docPath": "docs/b-first.md" })),
        outcome(json!({ "id": "a", "docPath": "docs/a.md" })),
        outcome(json!({ "id": "b", "docPath": "docs/b.md" })),
        outcome(json!({ "id": "a", "actual": "y" })),
        outcome(json!({ "id": "cleared", "docPath": "docs/c.md" })),
        outcome(json!({ "id": "cleared", "docPath": null })),
        outcome(json!({ "docPath": "docs/no-id.md" })),
        KnowledgeEvent {
            event_type: "work.add".into(),
            payload: json!({ "id": "w", "docPath": "docs/w.md" }),
            ts: String::new(),
        },
    ];
    assert_eq!(
        captures(&events),
        [capture("a", "docs/a.md"), capture("b", "docs/b.md")]
    );
}

/// The frontmatter `mode` of a test doc: the word after `mode: ` on its second line; `mode: !` cannot be read.
fn mode_of(content: &str, _path: &str) -> Result<Option<String>, String> {
    match content
        .lines()
        .nth(1)
        .and_then(|line| line.strip_prefix("mode: "))
    {
        Some("!") => Err("not yaml (line 2, column 7)".into()),
        mode => Ok(mode.map(str::to_owned)),
    }
}

#[test]
fn the_docs_tree_is_read_by_quadrant_alias_and_knowledge_mode_and_a_missing_directory_holds_none() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |path: &str, content: &str| {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    };
    assert!(enumerate(root, &mode_of).unwrap().is_empty());
    write("docs/how-to/b.md", "intro\n# B title  \n# Second\n");
    write("docs/how-to/a.md", "no heading\n");
    write("docs/how-to/notes.txt", "# Not markdown\n");
    write("docs/how-to/nested/deep.md", "# Too deep\n");
    write("docs/explanation/why.md", "#\n\n# Over a blank line\n");
    write("docs/decisions/adr.md", "#no space\n#\tTabbed\n");
    write(
        "docs/knowledge/topic/tut.md",
        "---\nmode: tutorial\n---\n# Tut\n",
    );
    write("docs/knowledge/topic/ref.md", "---\nmode: reference\n---\n");
    write(
        "docs/knowledge/topic/essay.md",
        "---\nmode: essay\n---\n# Skipped\n",
    );
    write("docs/knowledge/topic/plain.md", "# No mode\n");
    write("docs/knowledge/loose.md", "---\nmode: how-to\n---\n");
    let found = enumerate(root, &mode_of).unwrap();
    assert_eq!(
        found,
        [
            entry("explanation", "docs/decisions/adr.md", Some("Tabbed")),
            // The white space after a bare `#` runs over the blank line, so the next line is its title as written.
            entry(
                "explanation",
                "docs/explanation/why.md",
                Some("# Over a blank line")
            ),
            entry("how-to", "docs/how-to/a.md", None),
            entry("how-to", "docs/how-to/b.md", Some("B title")),
            entry("reference", "docs/knowledge/topic/ref.md", None),
            entry("tutorials", "docs/knowledge/topic/tut.md", Some("Tut")),
        ]
    );
    write("docs/knowledge/topic/bad.md", "---\nmode: !\n---\n");
    match enumerate(root, &mode_of) {
        Err(error @ EnumerateError::Refused(_)) => assert_eq!(
            error.to_string(),
            "end-user doc frontmatter refused by the YAML door:\n  docs/knowledge/topic/bad.md: not yaml (line 2, column 7)"
        ),
        other => panic!("a doc whose frontmatter cannot be read is refused by name, got {other:?}"),
    }
}

// ---- the decisions index --------------------------------------------------------------------------------------

const HEAD: &str = "\n# Decisions index\n\n<!-- generated by `fgos decision-index` from the rows of this file: it sorts them by scope then by when each was recorded and keeps one row per scope + decision ID (otherwise scope + timestamp), the later row winning. Add or remove a row here, then regenerate. -->\n\n";
const TABLE: &str = "| Scope | Decision | Rationale | Recorded |\n|---|---|---|---|\n";

fn no_holder(_: &str) -> Option<String> {
    None
}

fn index(rows: &[&str]) -> String {
    format!("{HEAD}{TABLE}{}\n", rows.join("\n"))
}

#[test]
fn an_index_with_no_rows_says_so_instead_of_an_empty_table() {
    let empty = format!("{HEAD}_No platform/repo-wide decisions recorded yet._\n");
    assert_eq!(decision_index::render("", &no_holder), empty);
    assert_eq!(decision_index::render(&empty, &no_holder), empty);
    assert_eq!(
        decision_index::render("# Notes\n\n| not | a | row |\n|---|---|---|\n", &no_holder),
        empty
    );
}

#[test]
fn rows_are_kept_sorted_by_scope_then_by_when_recorded_and_a_second_regenerate_changes_nothing() {
    let unsorted = index(&[
        "| repo | later | r | 2026-02-02T00:00:00.000Z |",
        "| questions | q | r | 2026-03-03T00:00:00.000Z |",
        "| repo | earlier, with a \\| pipe | r | 2026-01-01T00:00:00.000Z |",
    ]);
    let sorted = index(&[
        "| questions | q | r | 2026-03-03T00:00:00.000Z |",
        "| repo | earlier, with a \\| pipe | r | 2026-01-01T00:00:00.000Z |",
        "| repo | later | r | 2026-02-02T00:00:00.000Z |",
    ]);
    assert_eq!(decision_index::render(&unsorted, &no_holder), sorted);
    assert_eq!(decision_index::render(&sorted, &no_holder), sorted);
}

#[test]
fn one_row_per_scope_and_decision_id_the_later_row_winning_and_the_same_id_in_two_scopes_is_two_decisions(
) {
    let rendered = decision_index::render(
        &index(&[
            "| repo | D-ADR0002: first wording | r | 2026-02-02T00:00:00.000Z |",
            "| repo | D-ADR0002: restated | r2 | 2026-02-05T00:00:00.000Z |",
            "| questions | D-ADR0002: another scope | r | 2026-01-01T00:00:00.000Z |",
            "| repo | D-ADR0002x is no id | r | 2026-01-01T00:00:00.000Z |",
            "| repo | no id, same time | replaced | 2026-01-01T00:00:00.000Z |",
        ]),
        &no_holder,
    );
    assert_eq!(
        rendered,
        index(&[
            "| questions | D-ADR0002: another scope | r | 2026-01-01T00:00:00.000Z |",
            "| repo | no id, same time | replaced | 2026-01-01T00:00:00.000Z |",
            "| repo | D-ADR0002: restated | r2 | 2026-02-05T00:00:00.000Z |",
        ])
    );
}

#[test]
fn a_retired_spec_path_is_shown_as_the_scopes_holder_today_and_left_as_written_when_no_holder_is_known(
) {
    let holder = |scope: &str| {
        (scope == "work-state").then(|| "docs/platform/work-state/spec.md".to_owned())
    };
    let rendered = decision_index::render(
        &index(&[
            "| repo | see docs/specs/work-state.md | and docs/specs/unknown.md, docs/specs/work-state.mdx, docs/specs/.md | 2026-01-01T00:00:00.000Z |",
        ]),
        &holder,
    );
    assert_eq!(
        rendered,
        index(&[
            "| repo | see docs/platform/work-state/spec.md | and docs/specs/unknown.md, docs/platform/work-state/spec.mdx, docs/specs/.md | 2026-01-01T00:00:00.000Z |",
        ])
    );
}

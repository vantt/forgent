//! The one Workflow a follower reads with `workflow show`.

use std::path::Path;

use fgos_workflow::definition::show::{render, show_workflow};

#[test]
fn the_text_of_a_shown_workflow_holds_every_activity_every_decision_and_every_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let shown = show_workflow("sample/deliver", None, &root).unwrap();
    let text = render(&shown);
    let guide = &shown["workflow"]["guide"];
    let rows = |key: &str| guide[key].as_array().cloned().unwrap_or_default();
    assert!(!rows("activities").is_empty() && !rows("decisions").is_empty());
    for activity in rows("activities") {
        let line = format!("  {}: ", activity["id"].as_str().unwrap());
        assert!(text.contains(&line), "{line} is not in:\n{text}");
    }
    for decision in rows("decisions") {
        let line = format!("  at {}: ", decision["at"].as_str().unwrap());
        assert!(text.contains(&line), "{line} is not in:\n{text}");
    }
    for row in rows("decisions").into_iter().chain(rows("must")) {
        if let Some(reason) = row["reason"].as_str() {
            assert!(text.contains(reason), "{reason} is not in:\n{text}");
        }
    }
    assert!(text.contains("release definition"), "{text}");
    assert!(text.contains("routes to it:\n  plan:ready"), "{text}");
}

#[test]
fn a_shown_workflow_says_when_it_needs_a_person() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let shown = |id: &str| show_workflow(id, None, &root).unwrap();
    assert_eq!(shown("sample/brief")["declared"]["person"], "during");
    assert!(render(&shown("sample/brief")).contains("\nperson: during\n"));
    assert!(!render(&shown("sample/deliver")).contains("\nperson:"));
}

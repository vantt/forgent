//! The decision-question template check over its recorded vectors (`contracts/decision-question-vectors.v1.json`,
//! recorded from the Node check before it moved here): which parts a text lacks for each stage, the template a
//! refusal teaches, and the parts' labels. The hook's protocol over the same vectors is owned by
//! `apps/fgos/tests/decision_question_hook.rs`.

use fgos_questions::free_text::{
    describe, missing_parts, required_parts_for_stage, ALL_KEYS, PARTS,
};
use serde_json::Value;
use std::path::Path;

fn vectors() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts/decision-question-vectors.v1.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn every_free_text_vector_lacks_the_parts_the_node_check_found() {
    let vectors = vectors();
    let cases = vectors["check"].as_array().unwrap();
    assert!(cases.len() >= 90);
    for case in cases {
        let required = match case["stage"].as_str() {
            Some(stage) => required_parts_for_stage(stage),
            None => &ALL_KEYS,
        };
        let missing: Vec<&str> = missing_parts(case["text"].as_str().unwrap(), required)
            .iter()
            .map(|p| p.key)
            .collect();
        let want: Vec<&str> = case["missing"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k.as_str().unwrap())
            .collect();
        assert_eq!(missing, want, "{} (stage {})", case["name"], case["stage"]);
    }
}

#[test]
fn the_free_text_template_and_its_parts_are_the_ones_the_node_check_taught() {
    let vectors = vectors();
    assert_eq!(
        describe(&ALL_KEYS),
        vectors["template"]["all"].as_str().unwrap()
    );
    assert_eq!(
        describe(required_parts_for_stage("discovery")),
        vectors["template"]["discovery"].as_str().unwrap()
    );
    let parts = vectors["parts"].as_array().unwrap();
    assert_eq!(parts.len(), PARTS.len());
    for (part, want) in PARTS.iter().zip(parts) {
        assert_eq!(part.key, want["key"]);
        assert_eq!(part.title, want["title"]);
        assert_eq!(part.hint, want["hint"]);
        let labels: Vec<&str> = want["labels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l.as_str().unwrap())
            .collect();
        assert_eq!(part.labels, labels.as_slice());
    }
}

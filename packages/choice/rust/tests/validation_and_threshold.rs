//! Behaviour: an answer the model gives is only used when it passes validation and reaches the kind's threshold;
//! every failure is a `NoDecision{reason}`, never an error. Proved over a fake model.
use fgos_choice::testing::{raw, FakeModel, MemoryLog};
use fgos_choice::{choose, ChooseRequest, ModelError, Outcome, RawAnswer};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn payload() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn kinds() -> fgos_choice::kinds::Kinds {
    fgos_choice::kinds::Kinds::load(&payload()).unwrap()
}

/// One `intent` question; its options are `clear` (k1) and `unclear` (k2) in id order.
fn intent_request() -> ChooseRequest {
    serde_json::from_value(serde_json::json!({
        "job": "test",
        "state": {"text": "do the thing"},
        "questions": {"q": {"kind": "intent"}}
    }))
    .unwrap()
}

fn ask(reply: Result<BTreeMap<String, RawAnswer>, ModelError>) -> Outcome {
    let model = FakeModel::new(reply);
    let log = MemoryLog::default();
    let answered = choose(&intent_request(), &kinds(), Some(&model), &log).unwrap();
    answered.answers["q"].clone()
}

fn one(answer: RawAnswer) -> Result<BTreeMap<String, RawAnswer>, ModelError> {
    Ok(BTreeMap::from([("q".to_owned(), answer)]))
}

#[test]
fn a_malformed_answer_class_is_no_decision() {
    let classes = [
        ("choice not offered", raw("k9", &[("k1", 0.5), ("k2", 0.5)])),
        (
            "probability over a key not offered",
            raw("k1", &[("k1", 0.5), ("k9", 0.5)]),
        ),
        ("value over 1", raw("k1", &[("k1", 1.5), ("k2", 0.0)])),
        ("value below 0", raw("k1", &[("k1", 1.2), ("k2", -0.2)])),
        ("NaN", raw("k1", &[("k1", f64::NAN), ("k2", 0.5)])),
        (
            "sum off 1 by more than 0.1",
            raw("k1", &[("k1", 0.5), ("k2", 0.3)]),
        ),
        ("choice not the top", raw("k2", &[("k1", 0.8), ("k2", 0.2)])),
        ("no probabilities", raw("k1", &[])),
    ];
    for (name, answer) in classes {
        assert_eq!(
            ask(one(answer)),
            Outcome::NoDecision {
                reason: "malformed".into()
            },
            "{name}"
        );
    }
}

#[test]
fn a_question_missing_from_the_answer_is_no_decision() {
    assert_eq!(
        ask(Ok(BTreeMap::new())),
        Outcome::NoDecision {
            reason: "malformed".into()
        }
    );
}

#[test]
fn at_or_above_the_threshold_it_chose_and_below_it_is_unsure_with_the_runner_up() {
    // `intent` has threshold 0.6; keys map back to option ids (k1 = clear, k2 = unclear).
    match ask(one(raw("k1", &[("k1", 0.9), ("k2", 0.1)]))) {
        Outcome::Chose {
            choice,
            p_top,
            margin,
            source,
            ..
        } => {
            assert_eq!(choice, "clear");
            assert!((p_top - 0.9).abs() < 1e-9 && (margin - 0.8).abs() < 1e-9);
            assert_eq!(source, "fake");
        }
        other => panic!("{other:?}"),
    }
    match ask(one(raw("k2", &[("k1", 0.45), ("k2", 0.55)]))) {
        Outcome::Unsure {
            best, runner_up, ..
        } => {
            assert_eq!(best, "unclear");
            assert_eq!(runner_up.as_deref(), Some("clear"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_failure_of_the_model_is_a_no_decision_with_its_reason() {
    let failures = [
        (ModelError::Off, "off"),
        (ModelError::Timeout, "timeout"),
        (ModelError::Unreachable, "unreachable"),
        (ModelError::Http(500), "http-500"),
        (ModelError::Malformed, "malformed"),
    ];
    for (error, reason) in failures {
        assert_eq!(
            ask(Err(error)),
            Outcome::NoDecision {
                reason: reason.into()
            }
        );
    }
}

#[test]
fn with_no_model_every_question_is_off_and_a_bad_kind_never_reaches_the_model() {
    let log = MemoryLog::default();
    let off = choose(&intent_request(), &kinds(), None, &log).unwrap();
    assert_eq!(
        off.answers["q"],
        Outcome::NoDecision {
            reason: "off".into()
        }
    );

    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t", "questions": {"a": {"kind": "nope"}}
    }))
    .unwrap();
    let model = FakeModel::new(Err(ModelError::Malformed));
    let answered = choose(&request, &kinds(), Some(&model), &log).unwrap();
    assert_eq!(
        answered.answers["a"],
        Outcome::NoDecision {
            reason: "kind-unknown".into()
        }
    );
    assert!(
        model.seen.borrow().is_empty(),
        "no model call for no askable question"
    );
}

#[test]
fn the_model_sees_short_keys_and_clipped_text_never_option_ids() {
    let model = FakeModel::new(one(raw("k1", &[("k1", 0.9), ("k2", 0.1)])));
    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t",
        "state": {"text": "x".repeat(5000)},
        "questions": {"q": {"kind": "intent", "options": {"yes": "y".repeat(900), "no": "n"}}}
    }))
    .unwrap();
    choose(&request, &kinds(), Some(&model), &MemoryLog::default()).unwrap();
    let seen = model.seen.borrow();
    let (state, questions) = &seen[0];
    assert_eq!(state["text"].as_str().unwrap().chars().count(), 2000);
    let criteria = &questions["q"].criteria;
    assert_eq!(criteria.keys().collect::<Vec<_>>(), ["k1", "k2"]);
    // `no` sorts before `yes`: k1 = no, k2 = yes
    assert_eq!(criteria["k1"], "n");
    assert_eq!(criteria["k2"].chars().count(), 300);
}

//! The use case: one call, any number of questions, one decision record.
use crate::kinds::Kinds;
use crate::ports::{ChoiceModel, DecisionLog, LogError};
use crate::types::{
    Answered, AnsweredRecord, ChooseRequest, Outcome, QuestionRecord, WireQuestion,
};
use crate::validate::{
    clip, clip_state, state_hash, validate, Keyed, INSTRUCTIONS_CAP, MAX_OPTIONS, MEANING_CAP,
    MIN_OPTIONS,
};
use std::collections::BTreeMap;
use std::time::Instant;

fn no_decision(reason: &str) -> Outcome {
    Outcome::NoDecision {
        reason: reason.to_owned(),
    }
}

/// Ask every question of `request`. A question whose kind is unknown or switched off, or which ends with no
/// options or a number of them out of range, answers `NoDecision` without reaching the model; with no model every other
/// question answers `NoDecision{off}`; a model failure answers `NoDecision{reason}` for all of them. The
/// record is appended whatever the outcomes, once, and an error is returned only when it cannot be (the
/// caller then goes on as if there were no model).
pub fn choose(
    request: &ChooseRequest,
    kinds: &Kinds,
    model: Option<&dyn ChoiceModel>,
    log: &dyn DecisionLog,
) -> Result<Answered, LogError> {
    let state = clip_state(&request.state);
    let mut answers: BTreeMap<String, Outcome> = BTreeMap::new();
    let mut kind_of: BTreeMap<String, String> = BTreeMap::new();
    let mut pending: BTreeMap<String, (Keyed, f64)> = BTreeMap::new();
    let mut wire: BTreeMap<String, WireQuestion> = BTreeMap::new();

    for (id, question) in &request.questions {
        kind_of.insert(id.clone(), question.kind.clone());
        let Some(kind) = kinds.get(&question.kind) else {
            answers.insert(id.clone(), no_decision("kind-unknown"));
            continue;
        };
        if !kind.enabled {
            answers.insert(id.clone(), no_decision("kind-disabled"));
            continue;
        }
        let options = match &question.options {
            Some(options) => Ok(options.clone()),
            None => kinds.options_for(kind).map(Option::unwrap_or_default),
        };
        let options = match options {
            Ok(options) if options.is_empty() => {
                answers.insert(id.clone(), no_decision("options-missing"));
                continue;
            }
            Ok(options) if (MIN_OPTIONS..=MAX_OPTIONS).contains(&options.len()) => options,
            _ => {
                answers.insert(id.clone(), no_decision("malformed"));
                continue;
            }
        };
        let keyed = Keyed::new(&options);
        let criteria = keyed
            .keys
            .iter()
            .map(|(key, option)| (key.clone(), clip(&options[option], MEANING_CAP)))
            .collect();
        let instructions = question
            .instructions
            .as_deref()
            .unwrap_or(&kind.instructions);
        wire.insert(
            id.clone(),
            WireQuestion {
                instructions: clip(instructions, INSTRUCTIONS_CAP),
                criteria,
            },
        );
        pending.insert(id.clone(), (keyed, kind.threshold));
    }

    let started = Instant::now();
    let mut adapter = "none".to_owned();
    if !pending.is_empty() {
        match model {
            None => {
                for id in pending.keys() {
                    answers.insert(id.clone(), no_decision("off"));
                }
            }
            Some(model) => {
                adapter = model.id().to_owned();
                match model.ask(&state, &wire) {
                    Err(error) => {
                        for id in pending.keys() {
                            answers.insert(id.clone(), no_decision(&error.reason()));
                        }
                    }
                    Ok(raw) => {
                        for (id, (keyed, threshold)) in &pending {
                            let scored = raw.get(id).and_then(|a| validate(a, keyed));
                            answers.insert(
                                id.clone(),
                                scored.map_or_else(
                                    || no_decision("malformed"),
                                    |s| outcome(s, keyed, *threshold, &adapter),
                                ),
                            );
                        }
                    }
                }
            }
        }
    }
    let latency_ms = started.elapsed().as_millis() as u64;

    let record = AnsweredRecord {
        job: request.job.clone(),
        adapter,
        latency_ms,
        state_hash: state_hash(&state),
        questions: answers
            .iter()
            .map(|(id, outcome)| (id.clone(), question_record(&kind_of[id], outcome)))
            .collect(),
    };
    let decision_id = log.answered(&record)?;
    Ok(Answered {
        decision_id,
        answers,
    })
}

fn outcome(
    scored: crate::validate::Scored,
    keyed: &Keyed,
    threshold: f64,
    source: &str,
) -> Outcome {
    let name = |key: &str| keyed.id_of(key).unwrap_or(key).to_owned();
    let probabilities = scored
        .probabilities
        .iter()
        .map(|(key, p)| (name(key), *p))
        .collect();
    if scored.p_top >= threshold {
        Outcome::Chose {
            choice: name(&scored.choice),
            p_top: scored.p_top,
            margin: scored.margin,
            probabilities,
            source: source.to_owned(),
        }
    } else {
        Outcome::Unsure {
            best: name(&scored.choice),
            runner_up: scored.runner_up.as_deref().map(name),
            p_top: scored.p_top,
            margin: scored.margin,
            probabilities,
            source: source.to_owned(),
        }
    }
}

fn question_record(kind: &str, outcome: &Outcome) -> QuestionRecord {
    let kind = kind.to_owned();
    match outcome {
        Outcome::Chose {
            choice,
            p_top,
            margin,
            ..
        } => QuestionRecord {
            kind,
            outcome: "chose".into(),
            choice: Some(choice.clone()),
            p_top: Some(*p_top),
            margin: Some(*margin),
            reason: None,
        },
        Outcome::Unsure {
            best,
            p_top,
            margin,
            ..
        } => QuestionRecord {
            kind,
            outcome: "unsure".into(),
            choice: Some(best.clone()),
            p_top: Some(*p_top),
            margin: Some(*margin),
            reason: None,
        },
        Outcome::NoDecision { reason } => QuestionRecord {
            kind,
            outcome: "no-decision".into(),
            choice: None,
            p_top: None,
            margin: None,
            reason: Some(reason.clone()),
        },
    }
}

//! Short keys, clipping, answer validation and the numbers a threshold reads.
use crate::types::RawAnswer;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// A model answers 2 to 255 options per question.
pub const MIN_OPTIONS: usize = 2;
pub const MAX_OPTIONS: usize = 255;
/// A probability row may be off 1 by this much.
pub const SUM_TOLERANCE: f64 = 0.1;
/// Characters kept of one option meaning, of instructions, and of any one string of the state.
pub const MEANING_CAP: usize = 300;
pub const INSTRUCTIONS_CAP: usize = 1000;
pub const STATE_STRING_CAP: usize = 2000;

/// The first `cap` characters of `text`.
pub fn clip(text: &str, cap: usize) -> String {
    text.chars().take(cap).collect()
}

/// `state` with every string clipped to [`STATE_STRING_CAP`], recursively.
pub fn clip_state(state: &Value) -> Value {
    match state {
        Value::String(text) => Value::String(clip(text, STATE_STRING_CAP)),
        Value::Array(items) => Value::Array(items.iter().map(clip_state).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), clip_state(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The first 16 hex digits of the SHA-256 of the state's JSON (object keys sorted), the record's only trace of it.
pub fn state_hash(state: &Value) -> String {
    let text = serde_json::to_string(state).unwrap_or_default();
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Option ids in order and the key `k1..kn` of each, so a validated answer maps back.
pub struct Keyed {
    pub keys: Vec<(String, String)>,
}

impl Keyed {
    pub fn new(options: &BTreeMap<String, String>) -> Keyed {
        let keys = options
            .keys()
            .enumerate()
            .map(|(i, id)| (format!("k{}", i + 1), id.clone()))
            .collect();
        Keyed { keys }
    }
    pub fn id_of(&self, key: &str) -> Option<&str> {
        self.keys
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, id)| id.as_str())
    }
}

/// A checked answer: the chosen key, its probability, its lead over the runner-up, and every probability by key.
#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub choice: String,
    pub p_top: f64,
    pub margin: f64,
    pub runner_up: Option<String>,
    pub probabilities: BTreeMap<String, f64>,
}

/// `None` when the answer is malformed: the choice not offered, no probabilities, a probability over a key not
/// offered, a value outside 0..1 or NaN, a sum off 1 by more than [`SUM_TOLERANCE`], or a choice that is not the top.
pub fn validate(raw: &RawAnswer, offered: &Keyed) -> Option<Scored> {
    offered.id_of(&raw.choice)?;
    if raw.probabilities.is_empty() {
        return None;
    }
    let mut sum = 0.0;
    for (key, p) in &raw.probabilities {
        if offered.id_of(key).is_none() || p.is_nan() || *p < 0.0 || *p > 1.0 {
            return None;
        }
        sum += p;
    }
    if (sum - 1.0).abs() > SUM_TOLERANCE {
        return None;
    }
    let top = *raw.probabilities.get(&raw.choice).unwrap_or(&0.0);
    let mut runner: Option<(&String, f64)> = None;
    for (key, p) in &raw.probabilities {
        if *key != raw.choice && runner.is_none_or(|(_, best)| *p > best) {
            runner = Some((key, *p));
        }
    }
    let runner_p = runner.map_or(0.0, |(_, p)| p);
    if runner_p > top + 1e-9 {
        return None;
    }
    Some(Scored {
        choice: raw.choice.clone(),
        p_top: top,
        margin: top - runner_p,
        runner_up: runner.map(|(key, _)| key.clone()),
        probabilities: raw.probabilities.clone(),
    })
}

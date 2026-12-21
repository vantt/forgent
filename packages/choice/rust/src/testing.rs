//! Test doubles for callers: a scripted model and an in-memory log.
use crate::ports::{ChoiceModel, DecisionLog, LogError, ModelError};
use crate::types::{AnsweredRecord, RawAnswer, WireQuestion};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// Answers with what it was given, whatever it is asked; remembers the keyed questions and state it saw.
pub struct FakeModel {
    pub reply: Result<BTreeMap<String, RawAnswer>, ModelError>,
    pub seen: RefCell<Vec<(Value, BTreeMap<String, WireQuestion>)>>,
}

impl FakeModel {
    pub fn new(reply: Result<BTreeMap<String, RawAnswer>, ModelError>) -> FakeModel {
        FakeModel {
            reply,
            seen: RefCell::new(Vec::new()),
        }
    }
}

impl ChoiceModel for FakeModel {
    fn id(&self) -> &str {
        "fake"
    }
    fn ask(
        &self,
        state: &Value,
        questions: &BTreeMap<String, WireQuestion>,
    ) -> Result<BTreeMap<String, RawAnswer>, ModelError> {
        self.seen
            .borrow_mut()
            .push((state.clone(), questions.clone()));
        self.reply.clone()
    }
}

/// A raw answer from `(key, probability)` pairs choosing `choice`.
pub fn raw(choice: &str, probabilities: &[(&str, f64)]) -> RawAnswer {
    RawAnswer {
        choice: choice.to_owned(),
        probabilities: probabilities
            .iter()
            .map(|(k, p)| ((*k).to_owned(), *p))
            .collect(),
    }
}

#[derive(Default)]
pub struct MemoryLog {
    pub answered: RefCell<Vec<AnsweredRecord>>,
    pub settled: RefCell<Vec<(String, String, String, String)>>,
}

impl DecisionLog for MemoryLog {
    fn answered(&self, record: &AnsweredRecord) -> Result<String, LogError> {
        let mut all = self.answered.borrow_mut();
        all.push(record.clone());
        Ok(format!("dc-{}", all.len()))
    }
    fn settled(
        &self,
        decision_id: &str,
        question_id: &str,
        pick: &str,
        by: &str,
    ) -> Result<(), LogError> {
        self.settled.borrow_mut().push((
            decision_id.to_owned(),
            question_id.to_owned(),
            pick.to_owned(),
            by.to_owned(),
        ));
        Ok(())
    }
}

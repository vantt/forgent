//! Kept state: rows with a few declared fields, the rule that folds events into them, and the question asked of them.
use crate::{envelope::Envelope, error::Error, ledger::LedgerId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(untagged)]
pub enum FieldValue {
    Boolean(bool),
    Integer(i64),
    Text(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Row {
    pub key: String,
    pub value: Value,
    /// The values of the declared fields; a row without one does not match a filter on it and sorts first.
    #[serde(default)]
    pub fields: BTreeMap<String, FieldValue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Ascending,
    Descending,
}

/// Rows whose declared fields equal every wanted value, sorted by the fields of `order` and then by key.
#[derive(Debug, Clone, Default)]
pub struct Query {
    pub wanted: Vec<(String, FieldValue)>,
    pub order: Vec<(String, Direction)>,
    pub limit: Option<usize>,
}

impl Query {
    pub fn field_names(&self) -> impl Iterator<Item = &str> {
        self.wanted
            .iter()
            .map(|(name, _)| name.as_str())
            .chain(self.order.iter().map(|(name, _)| name.as_str()))
    }

    /// The answer over rows held in memory. An adapter with indexes answers the same without reading them all.
    pub fn answer(&self, rows: impl IntoIterator<Item = Row>) -> Vec<Row> {
        let mut out: Vec<Row> = rows
            .into_iter()
            .filter(|row| {
                self.wanted
                    .iter()
                    .all(|(name, value)| row.fields.get(name) == Some(value))
            })
            .collect();
        out.sort_by(|a, b| {
            for (name, direction) in &self.order {
                let ordering = a.fields.get(name).cmp(&b.fields.get(name));
                let ordering = match direction {
                    Direction::Ascending => ordering,
                    Direction::Descending => ordering.reverse(),
                };
                if ordering.is_ne() {
                    return ordering;
                }
            }
            a.key.cmp(&b.key)
        });
        out.truncate(self.limit.unwrap_or(usize::MAX));
        out
    }
}

/// The rows a fold rule reads and changes.
pub trait Rows {
    fn get(&mut self, key: &str) -> Result<Option<Row>, Error>;
    fn put(&mut self, row: Row);
    fn remove(&mut self, key: &str);
}

/// A component's rule for one kept state of one ledger. The store keeps the result and says what is new.
pub trait FoldRule {
    fn ledger(&self) -> &LedgerId;
    fn name(&self) -> &str;
    /// Raised whenever the rule gives another result for the same events.
    fn rule_version(&self) -> u32;
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error>;
    /// How two clones' states of this fold merge; a ledger is pruned only when every fold of it says.
    fn mergeable(&self) -> Option<&dyn crate::floor::MergeRule> {
        None
    }
}

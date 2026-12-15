//! The graph questions of a space whose notes carry validity dates and typed links (the rule units): which notes
//! are in force on a day, and what the graph index finds wrong. Neither touches the search index or the model, so
//! both also answer on a session opened with `open_graph`.

use std::collections::BTreeMap;

use pkm_core::{index, validate};
use serde_json::{json, Map, Value};

use crate::error::SearchError;
use crate::session::{Session, GRAPH_WAIT};

/// The index's "no limit" for a list question.
const NO_LIMIT: i64 = 1_000_000;

/// The notes of one type on one day, by what the graph index says of each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InForce {
    /// The notes in force, by their path inside the corpus.
    pub paths: Vec<String>,
    /// How many notes of the type have ended by that day.
    pub ended: usize,
    /// Notes left out for another reason, counted per reason.
    pub excluded: BTreeMap<String, usize>,
}

impl InForce {
    /// Every note the index counted: in force, ended, or excluded for a reason. A caller that read the corpus
    /// itself compares this with its own count to prove the index saw every file.
    pub fn accounted(&self) -> usize {
        self.paths.len() + self.ended + self.excluded.values().sum::<usize>()
    }
}

/// One thing the graph index finds wrong with the corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The rule of the graph index that found it (`R3`, `R12`, `R16`, ...).
    pub rule: String,
    /// The note it is about, by its path inside the corpus, when it is about one note.
    pub note: Option<String>,
    /// What is wrong, in the index's words.
    pub detail: Option<String>,
}

impl Session {
    /// The notes of type `node_type` in force on `as_of` (`YYYY-MM-DD`). Waits for the session's first graph
    /// index and checks it against the files first, so the answer is never stale.
    pub fn in_force(&self, node_type: &str, as_of: &str) -> Result<InForce, SearchError> {
        let mut args = Map::new();
        args.insert("type".into(), json!(node_type));
        args.insert("as_of".into(), json!(as_of));
        args.insert("limit".into(), json!(NO_LIMIT));
        let reply = self
            .index
            .query("in_force", args)
            .map_err(SearchError::Failed)?;
        if let Some(error) = reply.get("error") {
            return Err(SearchError::Failed(format!(
                "the in-force question failed: {error}"
            )));
        }
        let list = |key: &str| reply.get(key).and_then(Value::as_array);
        Ok(InForce {
            paths: list("items")
                .into_iter()
                .flatten()
                .filter_map(|item| item.get("id")?.as_str().map(str::to_owned))
                .collect(),
            ended: list("ended").map_or(0, Vec::len),
            excluded: reply
                .get("excluded")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(reason, n)| Some((reason.clone(), n.as_u64()? as usize)))
                .collect(),
        })
    }

    /// What the graph index finds wrong with the corpus: broken or incomplete links, duplicate ids, and the like.
    ///
    /// Waits for the session's first graph index, then reads it as the last question left it: on a `thread` space
    /// every question checks the index against the files, so ask this after [`Session::in_force`] (as a check of
    /// the corpus does) to read findings as fresh as that answer.
    pub fn findings(&self) -> Result<Vec<Finding>, SearchError> {
        if !self.index.wait_ready(Some(GRAPH_WAIT)) {
            return Err(SearchError::Failed(
                "the graph index did not finish building".to_owned(),
            ));
        }
        let failed = |e: &dyn std::fmt::Display| SearchError::Failed(e.to_string());
        let conn = index::connect(&self.graph_db, true).map_err(|e| failed(&e))?;
        Ok(validate::deviations(&conn, None, None)
            .map_err(|e| failed(&e))?
            .into_iter()
            .map(|d| Finding {
                rule: d.rule,
                note: d.node,
                detail: d.detail,
            })
            .collect())
    }
}

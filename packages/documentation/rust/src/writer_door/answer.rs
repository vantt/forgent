//! The locate answer as the door reads it back: the JSON `fgos doc locate --json` printed, held by the writer in a
//! file. Only what the checks need is read: how complete the search was, the first candidates of each part, the
//! mentions the search missed, and the place the writer meant before it searched.

use serde_json::Value;

use super::ticket::{Intended, Search};

/// How many candidates of each part the writer must account for.
pub const REVIEWED_CANDIDATES: usize = 3;

/// One section the scan found that the search did not return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missed {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerFacts {
    pub partial: bool,
    pub state: String,
    pub stale_documents: Option<u64>,
    pub intended: Intended,
    /// Per part, the paths of its first candidates, best first.
    pub top: Vec<Vec<String>>,
    /// Every mention the search missed, in order, a document once per term section.
    pub missed: Vec<Missed>,
}

impl AnswerFacts {
    /// Reads the answer: the `data` of the host's envelope, or that data itself.
    pub fn from_value(file: &Value) -> Result<AnswerFacts, String> {
        let answer = match file.get("data") {
            Some(data) if data.get("parts").is_some() => data,
            _ => file,
        };
        let state = answer
            .get("state")
            .and_then(Value::as_str)
            .ok_or(
                "the locate answer has no state: it is not the output of fgos doc locate --json",
            )?
            .to_owned();
        let partial = answer
            .get("partial")
            .and_then(Value::as_bool)
            .ok_or("the locate answer has no partial flag")?;
        let parts = answer
            .get("parts")
            .and_then(Value::as_array)
            .ok_or("the locate answer has no parts")?;
        let mut top = Vec::new();
        let mut missed: Vec<Missed> = Vec::new();
        for part in parts {
            top.push(
                part.get("candidates")
                    .and_then(Value::as_array)
                    .map(|list| {
                        list.iter()
                            .take(REVIEWED_CANDIDATES)
                            .filter_map(|c| c.get("path").and_then(Value::as_str))
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
            );
            let mentions = part
                .get("mentions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten();
            for at in mentions
                .filter_map(|m| m.get("sections").and_then(Value::as_array))
                .flatten()
            {
                if at.get("missedBySearch").and_then(Value::as_bool) == Some(true) {
                    if let Some(path) = at.get("path").and_then(Value::as_str) {
                        if !missed.iter().any(|m| m.path == path) {
                            missed.push(Missed {
                                path: path.to_owned(),
                            });
                        }
                    }
                }
            }
        }
        Ok(AnswerFacts {
            partial,
            state,
            stale_documents: answer.get("staleDocuments").and_then(Value::as_u64),
            intended: Intended::from_answer(answer),
            top,
            missed,
        })
    }

    /// The answer was `ready` and not partial.
    pub fn complete(&self) -> bool {
        self.state == "ready" && !self.partial
    }

    pub fn search(&self) -> Search {
        Search {
            complete: self.complete(),
            state: self.state.clone(),
            stale_documents: self.stale_documents,
        }
    }
}

//! The ticket: the writer's choice of place, saved before it writes. It carries the locate file that `knowledge
//! attest` and `knowledge handoff` take (read by the same normalizer, so there is no second shape), the claim, the
//! decision, the place it chose and the places that will be edited with it, and what the host adds: the place the
//! writer meant before it searched, and how complete the search was.

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::knowledge::fold::{normalize_locate, safe_doc_path};
use crate::knowledge::view::Locate;
use crate::knowledge::Refusal;

/// The ticket format.
pub const VERSION: u64 = 1;

fn refuse(message: impl Into<String>) -> Refusal {
    Refusal {
        message: message.into(),
    }
}

/// What the writer decided after reading the locate answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// A candidate section carries the claim; grow it.
    Grow,
    /// One section moves to another place in one commit.
    Move,
    /// Two places fit; the lead or head decides. No text is written.
    Ask,
    /// No place carries the claim; a new file is wanted.
    Create,
    /// No value of the closed list fits. No text is written.
    NoPlace,
}

impl Decision {
    pub const ALL: [Decision; 5] = [
        Decision::Grow,
        Decision::Move,
        Decision::Ask,
        Decision::Create,
        Decision::NoPlace,
    ];

    pub fn parse(text: &str) -> Option<Decision> {
        Decision::ALL.into_iter().find(|d| d.as_str() == text)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Grow => "grow",
            Decision::Move => "move",
            Decision::Ask => "ask",
            Decision::Create => "create",
            Decision::NoPlace => "no-place",
        }
    }

    /// `ask` and `no-place` allow no new text.
    pub fn allows_text(self) -> bool {
        !matches!(self, Decision::Ask | Decision::NoPlace)
    }
}

/// A place in a document: its path, and the heading path of a section (outermost first; empty for the whole file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub path: String,
    pub section: Vec<String>,
}

impl Place {
    pub fn to_value(&self) -> Value {
        if self.section.is_empty() {
            json!({ "path": self.path })
        } else {
            json!({ "path": self.path, "section": self.section })
        }
    }

    fn parse(value: &Value, label: &str) -> Result<Place, Refusal> {
        let Some(map) = value.as_object() else {
            return Err(refuse(format!(
                "{label} must be an object {{path, section}}"
            )));
        };
        let path = safe_doc_path(map.get("path"), &format!("{label}.path"))?;
        let section = match map.get("section") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::String(heading)) if !heading.trim().is_empty() => vec![heading.clone()],
            Some(Value::Array(list))
                if !list.is_empty()
                    && list
                        .iter()
                        .all(|h| h.as_str().is_some_and(|h| !h.trim().is_empty())) =>
            {
                list.iter()
                    .filter_map(|h| h.as_str().map(str::to_owned))
                    .collect()
            }
            Some(_) => {
                return Err(refuse(format!(
                    "{label}.section must be a heading or a heading path of non-empty text"
                )))
            }
        };
        Ok(Place { path, section })
    }
}

/// The place the writer meant to write before it searched. `None` is said on purpose (`--intend none`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intended {
    None,
    At {
        path: String,
        section: Option<String>,
    },
}

impl Intended {
    /// `<path>[#<section>]` or `none`.
    pub fn parse(text: &str) -> Result<Intended, String> {
        if text == "none" {
            return Ok(Intended::None);
        }
        let (path, section) = match text.split_once('#') {
            Some((path, section)) if !section.trim().is_empty() => {
                (path, Some(section.trim().to_owned()))
            }
            Some(_) => return Err("--intend: the section after # is empty".into()),
            None => (text, None),
        };
        let path = safe_doc_path(Some(&Value::String(path.to_owned())), "--intend")
            .map_err(|r| r.message)?;
        Ok(Intended::At { path, section })
    }

    pub fn to_value(&self) -> Value {
        match self {
            Intended::None => Value::String("none".into()),
            Intended::At { path, section } => match section {
                Some(section) => json!({ "path": path, "section": section }),
                None => json!({ "path": path }),
            },
        }
    }

    /// What a locate answer says: a missing or unreadable `intended` counts as none.
    pub fn from_answer(answer: &Value) -> Intended {
        match answer.get("intended") {
            Some(Value::Object(map)) => {
                map.get("path")
                    .and_then(Value::as_str)
                    .map_or(Intended::None, |path| Intended::At {
                        path: path.to_owned(),
                        section: map
                            .get("section")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                    })
            }
            _ => Intended::None,
        }
    }

    /// The text of a record attribute: the path with its section, or `none`.
    pub fn label(&self) -> String {
        match self {
            Intended::None => "none".into(),
            Intended::At { path, section } => match section {
                Some(section) => format!("{path}#{section}"),
                None => path.clone(),
            },
        }
    }
}

/// How complete the search behind the ticket was. A search that was not is only written here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    pub complete: bool,
    pub state: String,
    pub stale_documents: Option<u64>,
}

impl Search {
    fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("complete".into(), Value::Bool(self.complete));
        map.insert("state".into(), Value::String(self.state.clone()));
        if let Some(stale) = self.stale_documents {
            map.insert("staleDocuments".into(), json!(stale));
        }
        Value::Object(map)
    }
}

/// One ticket, as the door judges and saves it.
#[derive(Debug, Clone, PartialEq)]
pub struct Ticket {
    pub id: String,
    pub claim: String,
    pub decision: Decision,
    pub intended: Intended,
    /// Where the text goes. Absent only for `ask` and `no-place`, which allow no text.
    pub target: Option<Place>,
    /// The old place of a move.
    pub from: Option<Place>,
    /// The backlog row (an id) or the running plan (`plan:<dir>`) that asks for a new file.
    pub request: Option<String>,
    /// The places that will be edited with the target.
    pub also_edits: Vec<Place>,
    pub locate: Locate,
    pub search: Search,
}

impl Ticket {
    /// Reads the writer's input and joins what the host knows (`intended` and `search`, both from the locate
    /// answer). The writer cannot set those two: a key of that name in the input is not read.
    pub fn from_input(
        input: &Value,
        intended: Intended,
        search: Search,
    ) -> Result<Ticket, Refusal> {
        let Some(map) = input.as_object() else {
            return Err(refuse("a ticket is a JSON object"));
        };
        let claim = match map.get("claim") {
            Some(Value::String(claim)) if !claim.trim().is_empty() => claim.clone(),
            _ => {
                return Err(refuse(
                    "a ticket requires claim: the idea to write, in one sentence",
                ))
            }
        };
        let decision = map
            .get("decision")
            .and_then(Value::as_str)
            .and_then(Decision::parse)
            .ok_or_else(|| {
                refuse(format!(
                    "a ticket requires decision, one of {}",
                    Decision::ALL.map(Decision::as_str).join(", ")
                ))
            })?;
        let target = place_of(map, "target")?;
        let from = place_of(map, "from")?;
        if decision.allows_text() && target.is_none() {
            return Err(refuse(format!(
                "decision {} requires target: the place the text goes",
                decision.as_str()
            )));
        }
        match (decision, &from) {
            (Decision::Move, None) => {
                return Err(refuse(
                    "decision move requires from: the place the section leaves",
                ))
            }
            (Decision::Move, Some(_)) => {}
            (_, Some(_)) => return Err(refuse("only decision move takes from")),
            (_, None) => {}
        }
        let request = match map.get("request") {
            None | Some(Value::Null) => None,
            Some(Value::String(request)) if !request.trim().is_empty() => {
                Some(request.trim().to_owned())
            }
            Some(_) => return Err(refuse("request must be a backlog row id or plan:<dir>")),
        };
        let also_edits = match map.get("alsoEdits") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(list)) => list
                .iter()
                .enumerate()
                .map(|(i, place)| Place::parse(place, &format!("alsoEdits[{i}]")))
                .collect::<Result<_, _>>()?,
            Some(_) => return Err(refuse("alsoEdits must be an array of places")),
        };
        let locate = map
            .get("locate")
            .ok_or_else(|| refuse("a ticket requires locate: the locate file that attest takes"))?;
        let grown = match decision {
            Decision::Grow | Decision::Move => target.as_ref().map(|t| t.path.as_str()),
            _ => None,
        };
        let locate = normalize_locate(locate, "doc ticket", grown)?;
        let id = ticket_id(&claim, decision, target.as_ref());
        Ok(Ticket {
            id,
            claim,
            decision,
            intended,
            target,
            from,
            request,
            also_edits,
            locate,
            search,
        })
    }

    /// The file's JSON. The key order follows the ticket's own order.
    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("v".into(), json!(VERSION));
        map.insert("id".into(), Value::String(self.id.clone()));
        map.insert("claim".into(), Value::String(self.claim.clone()));
        map.insert(
            "decision".into(),
            Value::String(self.decision.as_str().into()),
        );
        map.insert("intended".into(), self.intended.to_value());
        if let Some(target) = &self.target {
            map.insert("target".into(), target.to_value());
        }
        if let Some(from) = &self.from {
            map.insert("from".into(), from.to_value());
        }
        if let Some(request) = &self.request {
            map.insert("request".into(), Value::String(request.clone()));
        }
        map.insert(
            "alsoEdits".into(),
            Value::Array(self.also_edits.iter().map(Place::to_value).collect()),
        );
        map.insert(
            "locate".into(),
            serde_json::to_value(&self.locate).unwrap_or(Value::Null),
        );
        map.insert("search".into(), self.search.to_value());
        Value::Object(map)
    }
}

/// A ticket as the committing host reads it back from `.fgos-doc/tickets/`: only what judges a commit, nothing of
/// the locate file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub id: String,
    pub decision: Decision,
    /// The place the writer meant before it searched; `None` when it said so, or the ticket does not hold it.
    pub intended: Intended,
    pub target: Option<Place>,
    pub from: Option<Place>,
    pub request: Option<String>,
    pub also_edits: Vec<Place>,
}

impl Saved {
    /// The ticket as a project's own check reads it: what judges a commit, and nothing of the locate file.
    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".into(), Value::String(self.id.clone()));
        map.insert(
            "decision".into(),
            Value::String(self.decision.as_str().into()),
        );
        map.insert("intended".into(), self.intended.to_value());
        if let Some(target) = &self.target {
            map.insert("target".into(), target.to_value());
        }
        if let Some(from) = &self.from {
            map.insert("from".into(), from.to_value());
        }
        if let Some(request) = &self.request {
            map.insert("request".into(), Value::String(request.clone()));
        }
        map.insert(
            "alsoEdits".into(),
            Value::Array(self.also_edits.iter().map(Place::to_value).collect()),
        );
        Value::Object(map)
    }

    /// Reads the file's JSON. A file this reader cannot make sense of is an error, never a guess.
    pub fn from_value(value: &Value) -> Result<Saved, String> {
        let map = value.as_object().ok_or("a ticket is a JSON object")?;
        let decision = map
            .get("decision")
            .and_then(Value::as_str)
            .and_then(Decision::parse)
            .ok_or("a ticket has a decision")?;
        let place = |key: &str| place_of(map, key).map_err(|r| r.message);
        let also_edits = match map.get("alsoEdits") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(list)) => list
                .iter()
                .enumerate()
                .map(|(i, place)| Place::parse(place, &format!("alsoEdits[{i}]")))
                .collect::<Result<_, _>>()
                .map_err(|r| r.message)?,
            Some(_) => return Err("alsoEdits must be an array of places".into()),
        };
        Ok(Saved {
            id: map
                .get("id")
                .and_then(Value::as_str)
                .ok_or("a ticket has an id")?
                .to_owned(),
            decision,
            intended: Intended::from_answer(value),
            target: place("target")?,
            from: place("from")?,
            request: map
                .get("request")
                .and_then(Value::as_str)
                .map(str::to_owned),
            also_edits,
        })
    }
}

fn place_of(map: &Map<String, Value>, key: &str) -> Result<Option<Place>, Refusal> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => Place::parse(value, key).map(Some),
    }
}

/// A local name for one ticket: the same claim, decision and place give the same id, so saving it again replaces
/// the file instead of leaving a second one. It travels nowhere.
fn ticket_id(claim: &str, decision: Decision, target: Option<&Place>) -> String {
    let mut digest = Sha256::new();
    digest.update(claim.trim().as_bytes());
    digest.update([0]);
    digest.update(decision.as_str().as_bytes());
    digest.update([0]);
    if let Some(target) = target {
        digest.update(target.path.as_bytes());
        for heading in &target.section {
            digest.update([0]);
            digest.update(heading.as_bytes());
        }
    }
    let hex: String = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("t-{}", &hex[..12])
}

//! The operations their owners declare and the closed list of those another machine may call.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Query,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ArgType {
    Id,
    Enum { values: Vec<String> },
    AgentName,
}

impl ArgType {
    pub fn admits(&self, value: &str) -> bool {
        match self {
            ArgType::Id => is_id(value),
            ArgType::Enum { values } => values.iter().any(|held| held == value),
            ArgType::AgentName => {
                (1..=32).contains(&value.len())
                    // A leading hyphen would read as a flag in the argv built from it.
                    && !value.starts_with('-')
                    && value
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            }
        }
    }
}

/// The closed id shape: it names a claim, a ticket and a reply directory, so no separator and no leading dot.
pub fn is_id(value: &str) -> bool {
    value.len() <= 64
        && value.starts_with(|c: char| c.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

#[derive(Debug, Clone, Deserialize)]
pub struct Arg {
    pub name: String,
    #[serde(flatten)]
    pub kind: ArgType,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub name: String,
    pub kind: Kind,
    pub meaning: String,
    /// The local verb the operation runs or reads the data of, when there is one.
    #[serde(default)]
    pub verb: Option<String>,
    pub args: Vec<Arg>,
    /// The closed list of setting keys the operation may answer about, when it answers settings.
    #[serde(default)]
    pub keys: Vec<String>,
    /// The only fields an answer may carry.
    pub answer: Vec<String>,
}

#[derive(Deserialize)]
struct Document {
    operations: Vec<Operation>,
}

#[derive(Deserialize)]
struct AllowList {
    operations: Vec<String>,
}

/// Every declared operation and the names another machine may call.
#[derive(Debug, Clone)]
pub struct Catalog {
    declared: BTreeMap<String, Operation>,
    listed: BTreeSet<String>,
}

impl Catalog {
    /// Refused: an unreadable document, a name declared twice, and a listed name nothing declares.
    pub fn parse(declarations: &[&str], allow_list: &str) -> Result<Catalog, String> {
        let mut declared = BTreeMap::new();
        for text in declarations {
            let document: Document = serde_json::from_str(text).map_err(|e| e.to_string())?;
            for operation in document.operations {
                let name = operation.name.clone();
                if declared.insert(name.clone(), operation).is_some() {
                    return Err(format!("{name} is declared twice"));
                }
            }
        }
        let list: AllowList = serde_json::from_str(allow_list).map_err(|e| e.to_string())?;
        if let Some(name) = list.operations.iter().find(|n| !declared.contains_key(*n)) {
            return Err(format!("{name} is listed and not declared"));
        }
        Ok(Catalog {
            declared,
            listed: list.operations.into_iter().collect(),
        })
    }

    /// The catalog this release is built with.
    pub fn built_in() -> Catalog {
        Catalog::parse(
            &[
                include_str!("../../../config/contracts/fleet-operations.v1.json"),
                include_str!("../../../distribution/contracts/fleet-operations.v1.json"),
                include_str!("../../../session-host/contracts/fleet-operations.v1.json"),
                include_str!("../../../supervision/contracts/fleet-operations.v1.json"),
            ],
            include_str!("../../contracts/remote-operations.v1.json"),
        )
        .expect("the declarations are part of this build")
    }

    /// The operation another machine may call by `name`: declared and listed.
    pub fn callable(&self, name: &str) -> Option<&Operation> {
        self.listed
            .contains(name)
            .then(|| self.declared.get(name))
            .flatten()
    }

    pub fn listed(&self) -> impl Iterator<Item = &Operation> {
        self.listed
            .iter()
            .filter_map(|name| self.declared.get(name))
    }
}

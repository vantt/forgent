//! The records inside a commit on an event ref, byte for byte as every release has written them: the marker that
//! closes a batch in `events.jsonl`, and `seal.json`.
use fgos_store_core::{
    envelope::{is_digest, line, Scope},
    error::{invalid, Error},
    ids::{lowercase_hex, positive_counter, valid_store_id},
    ledger::LedgerId,
};
use serde::{Deserialize, Serialize};

/// Two to 63 of `a-z`, `0-9` and `-`, not starting with `-`: the grammar of a machine id.
pub(crate) fn valid_machine_id(value: &str) -> bool {
    (2..=63).contains(&value.len())
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
fn valid_object_id(value: &str) -> bool {
    lowercase_hex(value, 40) || lowercase_hex(value, 64)
}
fn scope_matches(scope: Scope, stream: &str) -> bool {
    LedgerId::parse(stream).is_ok_and(|id| id.scope() == scope)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BatchCommit {
    pub v: u8,
    pub kind: String,
    pub origin: String,
    pub stream: String,
    pub first_seq: u64,
    pub last_seq: u64,
    pub count: u64,
    pub sha256: String,
}
impl BatchCommit {
    pub fn validate(&self) -> Result<(), Error> {
        if self.v != 4
            || self.kind != "batch-commit"
            || !valid_store_id(&self.origin)
            || LedgerId::parse(&self.stream).is_err()
            || !positive_counter(self.first_seq)
            || !positive_counter(self.last_seq)
            || self.last_seq < self.first_seq
            || self.count != self.last_seq - self.first_seq + 1
            || !is_digest(&self.sha256)
        {
            return Err(invalid("invalid batch commit marker"));
        }
        Ok(())
    }
    pub fn canonical_line(&self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        line(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
#[allow(clippy::enum_variant_names)] // the variants are the `kind` values on disk
pub enum Seal {
    #[serde(rename_all = "camelCase")]
    Seal {
        v: u8,
        machine_id: String,
        origin: String,
        stream: String,
        scope: Scope,
        first_seq: u64,
        last_seq: u64,
        count: u64,
        sha256: String,
    },
    #[serde(rename_all = "camelCase")]
    Merge {
        v: u8,
        machine_id: String,
        parents: [String; 2],
    },
    #[serde(rename_all = "camelCase")]
    Legacy {
        from_commit: String,
        tree_of_fgos_events: String,
    },
}
impl Seal {
    pub fn validate(&self) -> Result<(), Error> {
        match self {
            Self::Seal {
                v,
                machine_id,
                origin,
                stream,
                scope,
                first_seq,
                last_seq,
                count,
                sha256,
            } => {
                let marker = BatchCommit {
                    v: 4,
                    kind: "batch-commit".into(),
                    origin: origin.clone(),
                    stream: stream.clone(),
                    first_seq: *first_seq,
                    last_seq: *last_seq,
                    count: *count,
                    sha256: sha256.clone(),
                };
                marker.validate()?;
                if *v != 1 || !valid_machine_id(machine_id) || !scope_matches(*scope, stream) {
                    return Err(invalid("invalid seal header"));
                }
            }
            Self::Merge {
                v,
                machine_id,
                parents,
            } => {
                if *v != 1
                    || !valid_machine_id(machine_id)
                    || parents.iter().any(|p| !valid_object_id(p))
                    || parents[0] == parents[1]
                {
                    return Err(invalid("invalid merge header"));
                }
            }
            Self::Legacy {
                from_commit,
                tree_of_fgos_events,
            } => {
                if !valid_object_id(from_commit) || !valid_object_id(tree_of_fgos_events) {
                    return Err(invalid("invalid legacy header"));
                }
            }
        }
        Ok(())
    }
    pub fn canonical_line(&self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        line(self)
    }
    /// Accepts only the stored canonical form.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let seal: Self = serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))?;
        if seal.canonical_line()? != bytes {
            return Err(invalid("noncanonical seal"));
        }
        Ok(seal)
    }
}

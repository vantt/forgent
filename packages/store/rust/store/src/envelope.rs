//! Canonical protocol records. Hashes include the single framing newline. The envelope is the core's; the commit
//! forms are kept here.
use crate::{
    errors::{invalid, Error},
    validation::valid_object_id,
};
use fgos_identity::machine::valid_machine_id;
pub use fgos_store_core::envelope::{is_digest, line, sha256, valid_timestamp, Envelope, Scope};
use fgos_store_core::ids::{positive_counter, valid_store_id};
use serde::{Deserialize, Serialize};

fn scope_matches(scope: Scope, stream: &str) -> bool {
    crate::layout::StreamId::parse(stream).is_ok_and(|id| id.scope() == scope)
}
pub(crate) use fgos_store_core::envelope::valid_seen_key;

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
            || crate::layout::StreamId::parse(&self.stream).is_err()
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
    pub fn digest(&self) -> Result<String, Error> {
        Ok(sha256(&self.canonical_line()?))
    }
}

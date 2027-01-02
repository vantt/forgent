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

#[cfg(test)]
mod tests {
    use super::{BatchCommit, Seal};
    use fgos_store_core::envelope::{sha256, Envelope};
    use serde_json::{json, Value};

    #[test]
    fn record_bytes_and_digests_match_the_shared_vectors() {
        let records: Value =
            serde_json::from_str(include_str!("../../../contracts/vectors/records.v1.json"))
                .unwrap();
        for record in records.as_array().unwrap() {
            let input = record["input"].clone();
            let bytes = if input["kind"] == "batch-commit" {
                let marker: BatchCommit = serde_json::from_value(input).unwrap();
                marker.canonical_line().unwrap()
            } else {
                let seal: Seal = serde_json::from_value(input).unwrap();
                seal.canonical_line().unwrap()
            };
            assert_eq!(bytes, record["canonical"].as_str().unwrap().as_bytes());
            assert_eq!(sha256(&bytes), record["sha256"]);
        }
    }

    #[test]
    fn a_marker_is_no_event_and_counts_what_it_closes() {
        let marker = BatchCommit {
            v: 4,
            kind: "batch-commit".into(),
            origin: "0123456789abcdef0123456789abcdef".into(),
            stream: "project".into(),
            first_seq: 1,
            last_seq: 2,
            count: 2,
            sha256: sha256(b"events\n"),
        };
        let bytes = marker.canonical_line().unwrap();
        assert!(Envelope::parse(&bytes).is_err());
        assert!(serde_json::from_slice::<Value>(&bytes).unwrap()["h"].is_null());
        for broken in [
            BatchCommit {
                count: 1,
                ..marker.clone()
            },
            BatchCommit {
                origin: "origin".into(),
                ..marker
            },
        ] {
            assert!(broken.validate().is_err());
        }
    }

    #[test]
    fn a_malformed_commit_header_is_refused() {
        let origin = "0123456789abcdef0123456789abcdef";
        let parents = ["a".repeat(40), "b".repeat(40)];
        for value in [
            json!({"v":2,"kind":"merge","machineId":"machine","parents":parents}),
            json!({"v":1,"kind":"merge","machineId":"BAD","parents":parents}),
            json!({"v":1,"kind":"merge","machineId":"machine","parents":["a","a"]}),
            json!({"kind":"legacy","fromCommit":"","treeOfFgosEvents":"b"}),
            json!({"kind":"legacy","fromCommit":"A".repeat(40),"treeOfFgosEvents":"b".repeat(40)}),
            json!({"v":1,"kind":"seal","machineId":"machine","origin":origin,"stream":"local","scope":"project","firstSeq":1,"lastSeq":2,"count":1,"sha256":sha256(b"bytes")}),
        ] {
            let seal: Seal = serde_json::from_value(value.clone()).unwrap();
            assert!(seal.canonical_line().is_err(), "{value}");
        }
        assert!(serde_json::from_value::<Seal>(json!({"kind":"batch-commit"})).is_err());
    }
}

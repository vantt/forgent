//! Work observation source (Lane A - Phase F6/F7).
//!
//! Implements `ObservationSource` with `source_id: "work"`.
//! Reads the Event Store project stream for timing events
//! (`added`, `moved`, `asked`, `answered`). Gate consent is the human gate door's, read from its own stream.
//!
//! The folded Work view (`.fgos/cache/state.json`) has had no writer since harden 5m deleted the Node Work store, so
//! the outcome, settlement, learning and entropy channels it fed answer empty. A cache an older release left on disk
//! is still recognised by `read_state_json`, for the one reader that checks a `work:` reference against it.

use fgos_observe::contract::{OutcomeEntryRecord, WorkEntropySignalsRecord, WorkOutcomesRecord};
use fgos_observe::{Observation, ObservationSource, SourceError, Subject, SubjectKind, Window};
use serde_json::{Map, Value};
use std::fs;
use std::path::Path;

pub struct WorkSource;

impl WorkSource {
    pub fn new() -> Self {
        Self
    }

    /// The last view schema the retired Node writer saved.
    pub const VIEW_SCHEMA_VERSION: u64 = 7;

    /// Read raw state json from the Work cache `.fgos/cache/state.json` an older release left. The tracked
    /// `.fgos/state.json` view is retired and never read.
    pub fn read_state_json(root: &Path) -> Option<Value> {
        let path = root.join(".fgos").join("cache").join("state.json");
        let content = fs::read_to_string(path).ok()?;
        let val: Value = serde_json::from_str(&content).ok()?;
        if val.get("viewSchemaVersion").and_then(|v| v.as_u64()) != Some(Self::VIEW_SCHEMA_VERSION)
        {
            return None;
        }
        Some(val)
    }
}

impl Default for WorkSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ObservationSource for WorkSource {
    fn source_id(&self) -> &'static str {
        "work"
    }

    fn observations(&self, root: &Path, w: &Window) -> Result<Vec<Observation>, SourceError> {
        let mut observations = Vec::new();
        for (_default_src, val) in crate::event_reader::events(root)? {
            let event_type = val.get("type").and_then(|t| t.as_str()).unwrap_or("");
            let ts = val.get("ts").and_then(|t| t.as_str()).unwrap_or("");
            if ts.is_empty() {
                continue;
            }

            // Check window bounds if provided
            if let Some(since) = &w.since {
                if ts < since.as_str() {
                    continue;
                }
            }
            if let Some(until) = &w.until {
                if ts > until.as_str() {
                    continue;
                }
            }

            let payload = match val.get("payload").and_then(|p| p.as_object()) {
                Some(p) => p,
                None => continue,
            };

            let id = match payload.get("id").and_then(|id_val| id_val.as_str()) {
                Some(id) if !id.is_empty() => id,
                _ => continue,
            };

            let subject = Subject {
                kind: SubjectKind::Work,
                id: id.to_string(),
            };

            match event_type {
                "work.add" => {
                    let mut attrs = Map::new();
                    if let Some(kind) = payload.get("kind") {
                        attrs.insert("kind".to_string(), kind.clone());
                    }
                    if let Some(size) = payload.get("size").or_else(|| payload.get("tier")) {
                        attrs.insert("size".to_string(), size.clone());
                    }
                    if let Some(rigor) = payload.get("rigor") {
                        attrs.insert("rigor".to_string(), rigor.clone());
                    }
                    observations.push(Observation {
                        ts: ts.to_string(),
                        subject,
                        kind: "work.added".to_string(),
                        attrs,
                        source: "work",
                    });
                }
                "work.move" => {
                    let from = payload
                        .get("from")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let to = payload
                        .get("to")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    let mut attrs = Map::new();
                    attrs.insert("from".to_string(), Value::String(from.clone()));
                    attrs.insert("to".to_string(), Value::String(to.clone()));

                    observations.push(Observation {
                        ts: ts.to_string(),
                        subject: subject.clone(),
                        kind: "work.moved".to_string(),
                        attrs,
                        source: "work",
                    });

                    // work.asked: to == awaiting-human with payload.ask
                    if to == "awaiting-human" && payload.contains_key("ask") {
                        let mut ask_attrs = Map::new();
                        if let Some(ask) = payload.get("ask") {
                            ask_attrs.insert("ask".to_string(), ask.clone());
                        }
                        observations.push(Observation {
                            ts: ts.to_string(),
                            subject: subject.clone(),
                            kind: "work.asked".to_string(),
                            attrs: ask_attrs,
                            source: "work",
                        });
                    }

                    // work.answered: from == awaiting-human with payload.answer
                    if from == "awaiting-human" && payload.contains_key("answer") {
                        let mut ans_attrs = Map::new();
                        if let Some(ans) = payload.get("answer") {
                            ans_attrs.insert("answer".to_string(), ans.clone());
                        }
                        observations.push(Observation {
                            ts: ts.to_string(),
                            subject,
                            kind: "work.answered".to_string(),
                            attrs: ans_attrs,
                            source: "work",
                        });
                    }
                }
                _ => {}
            }
        }

        observations.sort_by(|a, b| a.ts.cmp(&b.ts));
        Ok(observations)
    }
}

impl fgos_observe::contract::WorkObservationSource for WorkSource {
    /// No view folds outcomes any more: a named item reports no prediction and no actual, and no channel has data.
    fn read_outcomes_report(
        &self,
        _root: &Path,
        filter_id: Option<&str>,
    ) -> Result<WorkOutcomesRecord, SourceError> {
        let outcomes = filter_id
            .map(|id| OutcomeEntryRecord {
                id: id.to_string(),
                predicted: None,
                actual: None,
                doc_type: None,
                doc_path: None,
            })
            .into_iter()
            .collect();
        Ok(WorkOutcomesRecord {
            outcomes,
            settlement: None,
            learning: None,
            missing_outcome_nag: None,
        })
    }

    /// No view folds Work state any more: every entropy signal is zero.
    fn read_entropy_signals(&self, _root: &Path) -> Result<WorkEntropySignalsRecord, SourceError> {
        Ok(WorkEntropySignalsRecord::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_work_source_parses_events() {
        let dir = std::env::temp_dir().join(format!("fgos_test_work_src_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let fgos_dir = dir.join(".fgos");
        fs::create_dir_all(&fgos_dir).unwrap();

        let event1 = r#"{"type":"work.add","seq":1,"ts":"2026-09-01T10:00:00Z","payload":{"id":"tsk-1","kind":"feature","size":"standard"}}"#;
        let event2 = r#"{"type":"work.move","seq":2,"ts":"2026-09-01T10:05:00Z","payload":{"id":"tsk-1","from":"todo","to":"awaiting-human","ask":"what is this?"}}"#;
        let event3 = r#"{"type":"work.move","seq":3,"ts":"2026-09-01T10:10:00Z","payload":{"id":"tsk-1","from":"awaiting-human","to":"doing","answer":"it is X"}}"#;
        // A self-declared approval of an older release decided nothing; it is no longer observed.
        let event4 = r#"{"type":"work.gate-approve","seq":4,"ts":"2026-09-01T10:15:00Z","payload":{"id":"tsk-1","gate":"plan","actor":"human"}}"#;

        let content = format!("{}\n{}\n{}\n{}\n", event1, event2, event3, event4);
        crate::event_reader::import_fixture(&dir, &content);

        let source = WorkSource::new();
        let w = Window {
            since: None,
            until: None,
        };
        let obs = source.observations(&dir, &w).unwrap();

        assert_eq!(obs.len(), 5); // added, moved, asked, moved, answered
        assert_eq!(obs[0].kind, "work.added");
        assert_eq!(obs[1].kind, "work.moved");
        assert_eq!(obs[2].kind, "work.asked");
        assert_eq!(obs[3].kind, "work.moved");
        assert_eq!(obs[4].kind, "work.answered");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_retired_view_channels_answer_empty_even_with_a_cache_on_disk() {
        use fgos_observe::contract::WorkObservationSource;
        let dir =
            std::env::temp_dir().join(format!("fgos_test_work_retired_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(".fgos").join("cache")).unwrap();
        fs::write(
            dir.join(".fgos").join("cache").join("state.json"),
            format!(
                r#"{{ "viewSchemaVersion": {}, "work": {{ "tsk-1": {{ "id": "tsk-1", "status": "done" }} }}, "outcomes": {{ "tsk-1": {{ "actual": null }} }} }}"#,
                WorkSource::VIEW_SCHEMA_VERSION
            ),
        )
        .unwrap();
        let source = WorkSource::new();

        let all = source.read_outcomes_report(&dir, None).unwrap();
        assert!(all.outcomes.is_empty());
        assert!(all.settlement.is_none() && all.learning.is_none() && all.missing_outcome_nag.is_none());
        let one = source.read_outcomes_report(&dir, Some("tsk-1")).unwrap();
        assert_eq!(one.outcomes.len(), 1);
        assert_eq!(one.outcomes[0].id, "tsk-1");
        assert!(one.outcomes[0].actual.is_none());
        let signals = source.read_entropy_signals(&dir).unwrap();
        assert_eq!(signals.missing_actual + signals.stale_doing + signals.stage_entry, 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_tracked_state_json_view_is_never_read() {
        let dir = std::env::temp_dir().join(format!(
            "fgos_test_work_tracked_view_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let fgos_dir = dir.join(".fgos");
        fs::create_dir_all(&fgos_dir).unwrap();

        // The tracked `.fgos/state.json` is a retired stale view: even at the current schema version it is not
        // the Work cache, so no reader may fall back to it.
        fs::write(
            fgos_dir.join("state.json"),
            format!(
                r#"{{ "viewSchemaVersion": {}, "work": {{ "tsk-1": {{ "id": "tsk-1", "status": "doing" }} }} }}"#,
                WorkSource::VIEW_SCHEMA_VERSION
            ),
        )
        .unwrap();

        assert!(WorkSource::read_state_json(&dir).is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_state_view_from_an_older_schema_version_is_not_read() {
        let dir =
            std::env::temp_dir().join(format!("fgos_test_work_entropy_old_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let fgos_dir = dir.join(".fgos");
        fs::create_dir_all(&fgos_dir).unwrap();

        // A view folded before work items recorded `workflowStep` carries `stage`; it is never read under the new
        // field name.
        let state_json = r#"{
            "viewSchemaVersion": 3,
            "work": { "tsk-3": { "id": "tsk-3", "status": "todo", "stage": "discovery", "domain": "coding" } }
        }"#;
        fs::create_dir_all(fgos_dir.join("cache")).unwrap();
        fs::write(fgos_dir.join("cache").join("state.json"), state_json).unwrap();

        assert!(WorkSource::read_state_json(&dir).is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}

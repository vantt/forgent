//! Work observation source (Lane A - Phase F6/F7).
//!
//! Implements `ObservationSource` with `source_id: "work"`.
//! Reads the Store project stream for timing events
//! (`added`, `moved`, `asked`, `answered`). Gate consent is the human gate door's, read from its own stream.
//!
//! The folded Work view (`.fgos/cache/state.json`) has had no writer since the Node Work store was deleted, so the
//! outcome, settlement, learning and entropy channels it fed answer empty, and nothing reads a cache an older release
//! left on disk.

use crate::event_reader::ReadHistory;
use fgos_observe::contract::{OutcomeEntryRecord, WorkEntropySignalsRecord, WorkOutcomesRecord};
use fgos_observe::{Observation, ObservationSource, SourceError, Subject, SubjectKind, Window};
use serde_json::{Map, Value};
use std::path::Path;

pub struct WorkSource {
    history: ReadHistory,
}

impl WorkSource {
    pub fn new(history: ReadHistory) -> Self {
        Self { history }
    }
}

impl ObservationSource for WorkSource {
    fn source_id(&self) -> &'static str {
        "work"
    }

    fn observations(&self, root: &Path, w: &Window) -> Result<Vec<Observation>, SourceError> {
        let mut observations = Vec::new();
        for val in crate::event_reader::events(self.history, root)? {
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
    use crate::History;
    use fgos_store_core::{
        ledger::LedgerId,
        memory::MemoryClone,
        order::Positions,
        ports::ledger::{EventInput, Ledger},
    };
    use serde_json::json;
    use std::fs;

    const DECLARATIONS: &str = include_str!("../../contracts/event-streams.v1.json");

    fn legacy(_: &Path) -> Result<History, String> {
        let events = [
            json!({"type":"work.add","seq":1,"ts":"2026-09-01T10:00:00Z","payload":{"id":"tsk-1","kind":"feature","size":"standard"}}),
            json!({"type":"work.move","seq":2,"ts":"2026-09-01T10:05:00Z","payload":{"id":"tsk-1","from":"todo","to":"awaiting-human","ask":"what is this?"}}),
            json!({"type":"work.move","seq":3,"ts":"2026-09-01T10:10:00Z","payload":{"id":"tsk-1","from":"awaiting-human","to":"doing","answer":"it is X"}}),
            // A self-declared approval of an older release decided nothing; it is no longer observed.
            json!({"type":"work.gate-approve","seq":4,"ts":"2026-09-01T10:15:00Z","payload":{"id":"tsk-1","gate":"plan","actor":"human"}}),
        ];
        Ok(History {
            legacy: events.to_vec(),
            ..History::default()
        })
    }

    #[test]
    fn test_work_source_parses_events() {
        let source = WorkSource::new(legacy);
        let w = Window {
            since: None,
            until: None,
        };
        let obs = source.observations(Path::new("unused"), &w).unwrap();

        assert_eq!(obs.len(), 5); // added, moved, asked, moved, answered
        assert_eq!(obs[0].kind, "work.added");
        assert_eq!(obs[1].kind, "work.moved");
        assert_eq!(obs[2].kind, "work.asked");
        assert_eq!(obs[3].kind, "work.moved");
        assert_eq!(obs[4].kind, "work.answered");
    }

    /// Two events another copy wrote, of which `from` arrived.
    fn peers_events(from: usize) -> Result<History, String> {
        let peer = MemoryClone::new(&[DECLARATIONS], 1).map_err(|e| e.to_string())?;
        let here = MemoryClone::new(&[DECLARATIONS], 2).map_err(|e| e.to_string())?;
        let id = LedgerId::parse("project").map_err(|e| e.to_string())?;
        let mut ledger = peer.ledger(id.as_str()).map_err(|e| e.to_string())?;
        for work in ["native-one", "native-two"] {
            ledger
                .append(&[EventInput {
                    event_type: "work.add".into(),
                    schema_version: 1,
                    payload: json!({"id":work,"kind":"task"}),
                    ts: "2026-10-20T00:00:00.000Z".into(),
                }])
                .map_err(|e| e.to_string())?;
        }
        let events = ledger
            .read(&Positions::new())
            .map_err(|e| e.to_string())?
            .events;
        here.receive(&events[from..]).map_err(|e| e.to_string())?;
        let current = here
            .ledger(id.as_str())
            .and_then(|ledger| ledger.read(&Positions::new()))
            .map_err(|e| e.to_string())?;
        Ok(History {
            current,
            ..History::default()
        })
    }

    #[test]
    fn a_history_with_a_missing_event_is_refused_and_a_whole_one_is_observed() {
        let window = Window {
            since: None,
            until: None,
        };
        let whole = WorkSource::new(|_| peers_events(0));
        let got = whole.observations(Path::new("unused"), &window).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].subject.id, "native-one");
        let gapped = WorkSource::new(|_| peers_events(1));
        assert!(gapped.observations(Path::new("unused"), &window).is_err());
    }

    #[test]
    fn the_retired_view_channels_answer_empty_even_with_a_cache_on_disk() {
        use fgos_observe::contract::WorkObservationSource;
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos_test_work_retired_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(".fgos").join("cache")).unwrap();
        fs::write(
            dir.join(".fgos").join("cache").join("state.json"),
            r#"{ "viewSchemaVersion": 7, "work": { "tsk-1": { "id": "tsk-1", "status": "done" } }, "outcomes": { "tsk-1": { "actual": null } } }"#,
        )
        .unwrap();
        let source = WorkSource::new(legacy);

        let all = source.read_outcomes_report(&dir, None).unwrap();
        assert!(all.outcomes.is_empty());
        assert!(
            all.settlement.is_none() && all.learning.is_none() && all.missing_outcome_nag.is_none()
        );
        let one = source.read_outcomes_report(&dir, Some("tsk-1")).unwrap();
        assert_eq!(one.outcomes.len(), 1);
        assert_eq!(one.outcomes[0].id, "tsk-1");
        assert!(one.outcomes[0].actual.is_none());
        let signals = source.read_entropy_signals(&dir).unwrap();
        assert_eq!(
            signals.missing_actual + signals.stale_doing + signals.stage_entry,
            0
        );

        let _ = fs::remove_dir_all(&dir);
    }
}

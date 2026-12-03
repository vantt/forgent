//! Metrics observation sources wiring (Lane A).

use fgos_observe::record::types::Record;
use fgos_observe::sources::claude_transcripts::ClaudeTranscriptsSource;
use fgos_observe::{ObservationSource, RecordSource, SourceError, Window};
use fgos_supervision::discussion_source::{
    DiscussionHistory, DiscussionSource, GitDiscussionHistory, HistoryCommit,
    DISCUSSION_STATUS_KIND,
};
use fgos_work_state::WorkSource;
use std::path::Path;

pub fn build_metrics_sources() -> Vec<Box<dyn ObservationSource>> {
    vec![
        Box::new(ClaudeTranscriptsSource::new()),
        Box::new(WorkSource::new()),
    ]
}

pub fn build_work_observation_source() -> Box<dyn fgos_observe::contract::WorkObservationSource> {
    Box::new(WorkSource::new())
}

pub fn build_unit_summary_scanner() -> fgos_observe::UnitSummaryScanner {
    fgos_run_result::scan_unit_summaries
}

/// The history of a source that has not opened a repository yet: it only tells the source's identity.
struct NoHistory;

impl DiscussionHistory for NoHistory {
    fn commits(&self, _prefixes: &[&str]) -> Result<Vec<HistoryCommit>, String> {
        Err("no repository is open".to_owned())
    }

    fn blob(&self, _commit: &str, _path: &str) -> Result<Option<String>, String> {
        Err("no repository is open".to_owned())
    }
}

/// The discussion status source, bound to the project root each query names: the history it walks is the
/// repository of that root, so the source opens it per call and holds none.
struct HostDiscussionSource;

impl RecordSource for HostDiscussionSource {
    fn source_id(&self) -> &'static str {
        DiscussionSource::new(NoHistory).source_id()
    }

    fn kinds(&self) -> &[&str] {
        &[DISCUSSION_STATUS_KIND]
    }

    fn records(&self, root: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
        let source_id = self.source_id();
        let failed = |message: String| SourceError::ReadFailed { source_id, message };
        // Outside a repository there is no trunk and no discussion.
        let Some(history) = GitDiscussionHistory::open(root, None).map_err(failed)? else {
            return Ok(Vec::new());
        };
        DiscussionSource::new(history).records(w).map_err(failed)
    }
}

/// The record sources the host adds to Observe's own: head state, plan history, main commits, owner questions and discussion status, projected from their owners.
pub fn build_host_record_sources() -> Vec<Box<dyn fgos_observe::RecordSource>> {
    vec![
        Box::new(super::observe_sources::head_state::HeadStateSource::new()),
        Box::new(super::observe_sources::plan_history::PlanHistorySource::new()),
        Box::new(super::observe_sources::main_commits::MainCommitsSource::new()),
        Box::new(question_source::QuestionSource::new(Box::new(
            super::questions::HostLogOpener::reader(),
        ))),
        Box::new(HostDiscussionSource),
    ]
}

/// The Observe record source over the question stream: the fold of the stream projected into `fgos.question.*`
/// records, one per event, so `fgos metrics query` and the definitions read question events that have synced across
/// machines from the one store, without a second write. The questions crate knows nothing of Observe; this adapter
/// is where the two meet.
pub mod question_source {
    use fgos_host_runtime::civil_time::parse_rfc3339_millis;
    use fgos_observe::contract::{RecordSource, SourceError, Window};
    use fgos_observe::record::types::{
        AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION,
    };
    use fgos_observe::time::ParsedWindow;
    use fgos_questions::record::{Answered, Asked, Event};
    use fgos_questions::store::{LogOpener, LoggedEvent};
    use std::collections::BTreeMap;
    use std::path::Path;

    pub const SOURCE_ID: &str = "fgos.questions.events";
    const KINDS: &[&str] = &[
        "fgos.question.asked",
        "fgos.question.answered",
        "fgos.question.acked",
        "fgos.question.cancelled",
    ];

    pub struct QuestionSource {
        opener: Box<dyn LogOpener>,
    }

    impl QuestionSource {
        pub fn new(opener: Box<dyn LogOpener>) -> Self {
            Self { opener }
        }
    }

    fn text(value: &str) -> AttrValue {
        AttrValue::Str(value.to_owned())
    }

    fn asker_attrs(attrs: &mut BTreeMap<String, AttrValue>, asked: &Asked) {
        let asker = &asked.asker;
        attrs.insert(
            "fgos.question.asker.session".into(),
            text(&asker.session_id),
        );
        attrs.insert("fgos.question.asker.handle".into(), text(&asker.handle));
        // Role, persona and pane are always written, empty when the asker had none: a definition that
        // groups by them would otherwise drop the record and never wake that asker. The role attr is the
        // head role when the asker held one, else the first role.
        let role = asker.head_roles().next().or(asker.roles.first());
        attrs.insert(
            "fgos.question.asker.role".into(),
            text(role.map_or("", |r| r.as_str())),
        );
        attrs.insert(
            "fgos.question.asker.persona".into(),
            text(asker.persona.as_deref().unwrap_or("")),
        );
        attrs.insert(
            "fgos.question.asker.pane".into(),
            text(asker.pane.as_deref().unwrap_or("")),
        );
        attrs.insert("fgos.question.asker.machine".into(), text(&asker.machine));
    }

    fn record(
        id: &str,
        kind: &'static str,
        ts: &str,
        attrs: BTreeMap<String, AttrValue>,
    ) -> Record {
        Record {
            v: RECORD_VERSION,
            id: format!("{id}:{}", kind.rsplit('.').next().unwrap_or(kind)),
            kind: kind.to_owned(),
            ts: ts.to_owned(),
            end_ts: None,
            subject: SubjectRef {
                kind: "question".into(),
                id: id.to_owned(),
            },
            refs: Vec::new(),
            attrs,
            measures: BTreeMap::new(),
            basis: Basis::Reported,
            origin: Origin {
                source: SOURCE_ID.into(),
                component: Some("questions".into()),
                ..Origin::default()
            },
            detail: None,
            redaction: None,
        }
    }

    fn answered_record(asked: &Asked, answered: &Answered) -> Record {
        let mut attrs = BTreeMap::new();
        attrs.insert("fgos.question.origin_ref".into(), text(&asked.origin.value));
        asker_attrs(&mut attrs, asked);
        attrs.insert(
            "fgos.question.answered_at".into(),
            text(&answered.answered_at),
        );
        attrs.insert("fgos.question.by".into(), text(&answered.by));
        if let Some(via) = &answered.via {
            attrs.insert("fgos.question.via".into(), text(via));
        }
        record(
            &answered.id,
            "fgos.question.answered",
            &answered.answered_at,
            attrs,
        )
    }

    /// One record per event, in the store's order. An answer needs the ask it answers; an ack or cancel projects
    /// without the asker attrs.
    pub fn project(events: &[LoggedEvent]) -> Vec<Record> {
        let mut asked_by_id: BTreeMap<String, Asked> = BTreeMap::new();
        let mut out = Vec::new();
        for logged in events {
            let Some(event) = Event::parse(&logged.event_type, &logged.payload) else {
                continue;
            };
            match event {
                Event::Asked(asked) => {
                    let mut attrs = BTreeMap::new();
                    attrs.insert("fgos.question.stage".into(), text(&asked.stage));
                    attrs.insert("fgos.question.origin_ref".into(), text(&asked.origin.value));
                    asker_attrs(&mut attrs, &asked);
                    attrs.insert(
                        "fgos.question.migrated".into(),
                        AttrValue::Bool(asked.migrated),
                    );
                    out.push(record(
                        &asked.id,
                        "fgos.question.asked",
                        &asked.asked_at,
                        attrs,
                    ));
                    asked_by_id.entry(asked.id.clone()).or_insert(*asked);
                }
                Event::Answered(answered) => {
                    if let Some(asked) = asked_by_id.get(&answered.id) {
                        out.push(answered_record(asked, &answered));
                    }
                }
                Event::Acked(acked) => {
                    let mut attrs = BTreeMap::new();
                    attrs.insert("fgos.question.by".into(), text(&acked.by));
                    out.push(record(&acked.id, "fgos.question.acked", &acked.at, attrs));
                }
                Event::Cancelled(cancelled) => {
                    let mut attrs = BTreeMap::new();
                    attrs.insert("fgos.question.by".into(), text(&cancelled.by));
                    attrs.insert("fgos.question.reason".into(), text(&cancelled.reason));
                    out.push(record(
                        &cancelled.id,
                        "fgos.question.cancelled",
                        &cancelled.at,
                        attrs,
                    ));
                }
            }
        }
        out
    }

    impl RecordSource for QuestionSource {
        fn source_id(&self) -> &'static str {
            SOURCE_ID
        }

        fn kinds(&self) -> &'static [&'static str] {
            KINDS
        }

        fn records(&self, root: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
            let failed = |message: String| SourceError::ReadFailed {
                source_id: SOURCE_ID,
                message,
            };
            let window = ParsedWindow::parse(w).map_err(failed)?;
            let log = match self.opener.open(root).map_err(|r| failed(r.to_string()))? {
                Some(log) => log,
                None => return Ok(Vec::new()),
            };
            let events = log.read().map_err(|r| failed(r.to_string()))?;
            Ok(project(&events)
                .into_iter()
                .filter(|r| parse_rfc3339_millis(&r.ts).is_some_and(|ms| window.contains(ms)))
                .collect())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use fgos_observe::metrics_cli::query::dispatch_query;
        use fgos_observe::metrics_cli::RecordEnvironment;
        use fgos_observe::record::registry::EmbeddedDeclaration;
        use fgos_observe::ObserveRequest;
        use fgos_questions::record::{ACKED, ANSWERED, ASKED, CANCELLED, OBSERVE_KINDS};
        use fgos_questions::store::QuestionLog;
        use fgos_questions::Refusal;
        use serde_json::{json, Value};
        use std::path::PathBuf;

        fn ev(event_type: &str, payload: Value) -> LoggedEvent {
            LoggedEvent {
                event_type: event_type.into(),
                payload,
            }
        }

        fn asked(id: &str) -> LoggedEvent {
            ev(
                ASKED,
                json!({
                    "id": id, "askedAt": "2026-11-18T01:00:00.000Z",
                    "asker": { "sessionId": "m-1/a", "handle": "a-handle", "roles": ["head:coder-x", "work:tsk-1"], "persona": "coder", "pane": "p1", "machine": "m-1" },
                    "stage": "planning", "ref": { "value": "plan:p", "branch": "work", "commit": "abcdef1" },
                    "headline": "h", "blocks": "b",
                    "parts": { "what": "w", "cause": "c", "options": [], "recommendation": "", "scope": { "allows": "x", "forbids": "y" } },
                    "migrated": false
                }),
            )
        }

        fn answered(id: &str, text: &str, at: &str) -> LoggedEvent {
            ev(
                ANSWERED,
                json!({ "id": id, "text": text, "by": "owner", "via": "secretary", "answeredAt": at }),
            )
        }

        struct FixedLog(Vec<LoggedEvent>);

        impl QuestionLog for FixedLog {
            fn append(&self, _: &str, _: Value) -> Result<(), Refusal> {
                unreachable!("the source never writes")
            }
            fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
                Ok(self.0.clone())
            }
        }

        struct Opener(Vec<LoggedEvent>);

        impl LogOpener for Opener {
            fn open(&self, _: &Path) -> Result<Option<Box<dyn QuestionLog>>, Refusal> {
                Ok(Some(Box::new(FixedLog(self.0.clone()))))
            }
        }

        #[test]
        fn the_source_projects_one_record_per_event_with_the_declared_kinds_and_attrs() {
            let at = "2026-11-18T05:00:00.000Z";
            let events = vec![
                asked("q-a1"),
                answered("q-a1", "yes", at),
                ev(ACKED, json!({ "id": "q-a1", "by": "a-handle", "at": at })),
                asked("q-b2"),
                ev(
                    CANCELLED,
                    json!({ "id": "q-b2", "by": "a-handle", "reason": "superseded:q-c3", "at": at }),
                ),
            ];
            let records = project(&events);
            let ids: Vec<_> = records.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(
                ids,
                [
                    "q-a1:asked",
                    "q-a1:answered",
                    "q-a1:acked",
                    "q-b2:asked",
                    "q-b2:cancelled"
                ]
            );
            let declared: Value = serde_json::from_str(OBSERVE_KINDS).unwrap();
            for record in &records {
                assert_eq!(record.subject.kind, "question");
                let kind = &declared["kinds"][&record.kind];
                assert!(kind.is_object(), "{} is declared", record.kind);
                let allowed: Vec<&str> = kind["attrs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .collect();
                for attr in record.attrs.keys() {
                    assert!(
                        allowed.contains(&attr.as_str()),
                        "{} may carry {attr}",
                        record.kind
                    );
                }
            }
            let answered = &records[1];
            let text = |name: &str| match &answered.attrs[name] {
                AttrValue::Str(s) => s.clone(),
                other => panic!("{other:?}"),
            };
            assert_eq!(text("fgos.question.asker.role"), "head:coder-x");
            assert_eq!(text("fgos.question.asker.machine"), "m-1");
            assert_eq!(text("fgos.question.origin_ref"), "plan:p");
            assert_eq!(text("fgos.question.via"), "secretary");
            assert_eq!(text("fgos.question.by"), "owner");
            assert_eq!(answered.ts, at);
        }

        #[test]
        fn the_source_reads_the_store_through_its_opener_and_keeps_the_records_inside_the_window() {
            let source = QuestionSource::new(Box::new(Opener(vec![
                asked("q-a1"),
                answered("q-a1", "yes", "2026-11-18T09:00:00.000Z"),
            ])));
            let all = source.records(Path::new("."), &Window::default()).unwrap();
            assert_eq!(all.len(), 2);
            let window = Window {
                since: Some("2026-11-18T08:00:00.000Z".into()),
                until: None,
            };
            let late = source.records(Path::new("."), &window).unwrap();
            assert_eq!(
                late.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
                ["q-a1:answered"]
            );
            for kind in source.kinds() {
                assert!(OBSERVE_KINDS.contains(kind));
            }
        }

        fn repo_file(relative: &str) -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(relative)
        }

        struct Env(Vec<LoggedEvent>);

        impl RecordEnvironment for Env {
            fn embedded_declarations(&self) -> Vec<EmbeddedDeclaration> {
                vec![EmbeddedDeclaration {
                    label: "fgos-questions",
                    json: OBSERVE_KINDS,
                }]
            }
            fn payload_root(&self) -> Option<PathBuf> {
                None
            }
            fn record_sources(&self) -> Vec<Box<dyn RecordSource>> {
                vec![Box::new(QuestionSource::new(Box::new(Opener(
                    self.0.clone(),
                ))))]
            }
            fn config_number(&self, _: &Path, _: &str) -> Result<Option<f64>, String> {
                Ok(None)
            }
        }

        fn run_definition() -> (Value, Value) {
            let fixture: Value = serde_json::from_str(
                &std::fs::read_to_string(repo_file("test/fixtures/questions/answered-fold.json"))
                    .unwrap(),
            )
            .unwrap();
            let events = fixture["events"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| LoggedEvent {
                    event_type: e["event_type"].as_str().unwrap().to_owned(),
                    payload: e["payload"].clone(),
                })
                .collect();
            let root = std::env::temp_dir().join(format!(
                "fgos-question-def-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&root).unwrap();
            let definition = repo_file("core/questions/definitions/question-answered.query.json");
            let request = ObserveRequest {
                operation: "observe.metrics".to_owned(),
                sub: "query".to_owned(),
                args: vec![
                    "--def".into(),
                    definition.to_str().unwrap().into(),
                    "--now".into(),
                    fixture["now"].as_str().unwrap().into(),
                ],
                root: root.clone(),
                stdin: None,
            };
            let all = dispatch_query(&request, &Env(events)).unwrap();
            let _ = std::fs::remove_dir_all(&root);
            (all, fixture["expectedAnswered"].clone())
        }

        #[test]
        fn the_definition_returns_only_answered_questions_that_are_neither_acked_nor_cancelled() {
            let (all, expected) = run_definition();
            let answer = &all["definitions"][0];
            assert_eq!(answer["name"], "question-answered");
            assert!(answer["unmeasured"].is_null(), "{answer}");
            assert!(answer["error"].is_null(), "{answer}");
            let ids: Vec<&str> = answer["rows"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["group"]["subject.id"].as_str().unwrap())
                .collect();
            let want: Vec<&str> = expected
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            assert_eq!(
                ids, want,
                "acked, cancelled and merely open questions are excluded"
            );
        }

        #[test]
        fn each_row_carries_the_attrs_the_watcher_needs() {
            let (all, _) = run_definition();
            let row = &all["definitions"][0]["rows"][0];
            let group = &row["group"];
            assert_eq!(group["subject.id"], "q-pending-1");
            assert_eq!(group["fgos.question.asker.role"], "head:coder-x");
            assert_eq!(group["fgos.question.asker.session"], "m-1/s1");
            assert_eq!(group["fgos.question.asker.handle"], "h1");
            assert_eq!(group["fgos.question.asker.persona"], "coder");
            assert_eq!(group["fgos.question.origin_ref"], "plan:p1");
            assert_eq!(
                group["fgos.question.answered_at"],
                "2026-11-18T02:01:00.000Z"
            );
            assert_eq!(group["fgos.question.asker.pane"], "p1");
            assert_eq!(group["fgos.question.asker.machine"], "m-1");

            // An asker with no role, persona or pane still gets its row, with those attrs empty.
            let bare = &all["definitions"][0]["rows"][1]["group"];
            assert_eq!(bare["subject.id"], "q-pending-2");
            assert_eq!(bare["fgos.question.asker.role"], "");
            assert_eq!(bare["fgos.question.asker.persona"], "");
            assert_eq!(bare["fgos.question.asker.pane"], "");
            assert_eq!(bare["fgos.question.asker.session"], "m-1/s4");
        }
    }
}

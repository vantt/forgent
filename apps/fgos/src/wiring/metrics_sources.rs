//! Metrics observation sources wiring (Lane A).

use fgos_observe::record::types::Record;
use fgos_observe::sources::claude_transcripts::ClaudeTranscriptsSource;
use fgos_observe::{ObservationSource, RecordSource, SourceError, Window};
use fgos_store_core::ports::ledger::Ledger;
use fgos_store_open::{open_failure, CloneLedger};
use fgos_supervision::discussion_source::{
    DiscussionHistory, DiscussionSource, GitDiscussionHistory, HistoryCommit,
    DISCUSSION_STATUS_KIND,
};
use fgos_work_state::{History, WorkSource};
use std::path::Path;

pub fn build_metrics_sources() -> Vec<Box<dyn ObservationSource>> {
    vec![
        Box::new(ClaudeTranscriptsSource::new()),
        Box::new(WorkSource::new(work_history)),
    ]
}

pub fn build_work_observation_source() -> Box<dyn fgos_observe::contract::WorkObservationSource> {
    Box::new(WorkSource::new(work_history))
}

/// The Work events of the project at `root`: its sealed history and its `project` ledger.
fn work_history(root: &Path) -> Result<History, String> {
    work_history_in(root, None)
}

/// [`work_history`] on a machine whose state is at `state_root`; `None` is this machine's.
fn work_history_in(root: &Path, state_root: Option<&Path>) -> Result<History, String> {
    let ledger = CloneLedger::open(
        root,
        state_root,
        super::store_host::setup,
        "project",
        "metrics",
    )
    .map_err(|e| open_failure(e).to_string())?
    .ok_or_else(|| "store-no-repository".to_owned())?;
    let legacy = fgos_store_open::legacy_events(root, state_root).map_err(|e| e.to_string())?;
    let current = ledger
        .read(&Default::default())
        .map_err(|e| e.to_string())?;
    Ok(History {
        legacy: legacy.into_iter().map(|e| e.event).collect(),
        current,
    })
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

/// The record sources the host adds to Observe's own: head state, plan history, phase status, main commits, owner questions and discussion status, projected from their owners.
pub fn build_host_record_sources() -> Vec<Box<dyn fgos_observe::RecordSource>> {
    vec![
        Box::new(super::observe_sources::head_state::HeadStateSource::new()),
        Box::new(super::observe_sources::plan_history::PlanHistorySource::new()),
        Box::new(super::observe_sources::phase_status::PhaseStatusSource::new()),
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
        "fgos.question.defaulted",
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

    /// The plan or Work item a question's own `ref` names, so a question joins to it with no lookup: a plan as the
    /// `plan` ref every other record uses (`plans/<dir>`), a human gate door ref `work:<id>[#<gate>]` as the `work`
    /// ref of its item (the scorecard counts gate answers per item through it). A ref of another kind (a case, a
    /// discussion) and a plan ref that names no directory carry none.
    fn origin_refs(origin_value: &str) -> Vec<SubjectRef> {
        if let Some(rest) = origin_value.strip_prefix("work:") {
            if !fgos_human_gate::subject::ref_form(origin_value) {
                return Vec::new();
            }
            let id = rest.split('#').next().unwrap_or_default();
            return vec![SubjectRef {
                kind: "work".into(),
                id: id.to_owned(),
            }];
        }
        let Some(rest) = origin_value.strip_prefix("plan:") else {
            return Vec::new();
        };
        let dir = rest.split('#').next().unwrap_or_default().trim();
        if dir.is_empty() {
            return Vec::new();
        }
        let id = if dir.starts_with("plans/") {
            dir.to_owned()
        } else {
            format!("plans/{dir}")
        };
        vec![SubjectRef {
            kind: "plan".into(),
            id,
        }]
    }

    /// How long the owner took to answer: the instant of the ask to the instant of the answer, in milliseconds;
    /// none when either instant does not parse or the answer is not later than the ask.
    fn wait_ms(asked: &Asked, answered: &Answered) -> Option<i64> {
        let from = parse_rfc3339_millis(&asked.asked_at)?;
        let to = parse_rfc3339_millis(&answered.answered_at)?;
        (to >= from).then_some(to - from)
    }

    fn record(
        id: &str,
        kind: &'static str,
        ts: &str,
        attrs: BTreeMap<String, AttrValue>,
        refs: Vec<SubjectRef>,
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
            refs,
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
        // Whether the answer came through a human channel, by the human gate door's own rule (an attested
        // answerer never is), so a reader counts human answers without a second copy of that rule.
        attrs.insert(
            "fgos.question.human_channel".into(),
            AttrValue::Bool(fgos_human_gate::channel::is_human_route(
                answered.via.as_deref(),
                answered.answerer.is_some(),
            )),
        );
        let mut record = record(
            &answered.id,
            "fgos.question.answered",
            &answered.answered_at,
            attrs,
            origin_refs(&asked.origin.value),
        );
        if let Some(ms) = wait_ms(asked, answered) {
            record
                .measures
                .insert("fgos.question.wait_ms".into(), ms.into());
        }
        record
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
                        origin_refs(&asked.origin.value),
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
                    let refs = asked_by_id
                        .get(&acked.id)
                        .map_or_else(Vec::new, |a| origin_refs(&a.origin.value));
                    out.push(record(
                        &acked.id,
                        "fgos.question.acked",
                        &acked.at,
                        attrs,
                        refs,
                    ));
                }
                Event::Defaulted(defaulted) => {
                    // A default needs the ask it applies to: the asker attrs let the definition resume that asker.
                    if let Some(asked) = asked_by_id.get(&defaulted.id) {
                        let mut attrs = BTreeMap::new();
                        attrs.insert("fgos.question.origin_ref".into(), text(&asked.origin.value));
                        asker_attrs(&mut attrs, asked);
                        attrs.insert("fgos.question.defaulted_at".into(), text(&defaulted.at));
                        attrs.insert("fgos.question.deadline".into(), text(&defaulted.deadline));
                        out.push(record(
                            &defaulted.id,
                            "fgos.question.defaulted",
                            &defaulted.at,
                            attrs,
                            origin_refs(&asked.origin.value),
                        ));
                    }
                }
                Event::Cancelled(cancelled) => {
                    let mut attrs = BTreeMap::new();
                    attrs.insert("fgos.question.by".into(), text(&cancelled.by));
                    attrs.insert("fgos.question.reason".into(), text(&cancelled.reason));
                    let refs = asked_by_id
                        .get(&cancelled.id)
                        .map_or_else(Vec::new, |a| origin_refs(&a.origin.value));
                    out.push(record(
                        &cancelled.id,
                        "fgos.question.cancelled",
                        &cancelled.at,
                        attrs,
                        refs,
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
        use fgos_questions::record::{ACKED, ANSWERED, ASKED, CANCELLED, DEFAULTED, OBSERVE_KINDS};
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

        fn asked_for(id: &str, origin: &str, at: &str) -> LoggedEvent {
            let mut event = asked(id);
            event.payload["ref"]["value"] = json!(origin);
            event.payload["askedAt"] = json!(at);
            event
        }

        // No other test proves the default projection: `fgos.question.defaulted` is new (plan
        // 261213-0816-fast-lane-and-unblocking); the `question-defaulted` definition groups by these attrs.
        #[test]
        fn a_default_projects_with_its_askers_attrs_and_a_default_without_its_ask_projects_nothing()
        {
            let events = vec![
                asked_for("q-1", "plan:261209-1124-gate", "2026-12-09T04:00:00.000Z"),
                ev(
                    DEFAULTED,
                    json!({ "id": "q-1", "at": "2026-12-09T06:00:00.000Z", "default": "d",
                        "deadline": "2026-12-09T06:00:00.000Z" }),
                ),
                ev(
                    DEFAULTED,
                    json!({ "id": "q-unknown", "at": "2026-12-09T06:00:00.000Z", "default": "d",
                        "deadline": "2026-12-09T06:00:00.000Z" }),
                ),
            ];
            let records = project(&events);
            let defaulted: Vec<_> = records
                .iter()
                .filter(|r| r.kind == "fgos.question.defaulted")
                .collect();
            assert_eq!(defaulted.len(), 1);
            let record = defaulted[0];
            assert_eq!(record.subject.id, "q-1");
            assert_eq!(record.ts, "2026-12-09T06:00:00.000Z");
            for attr in [
                "fgos.question.asker.role",
                "fgos.question.asker.machine",
                "fgos.question.origin_ref",
                "fgos.question.defaulted_at",
                "fgos.question.deadline",
            ] {
                assert!(record.attrs.contains_key(attr), "{attr}");
            }
            assert_eq!(record.refs[0].id, "plans/261209-1124-gate");
        }

        #[test]
        fn a_question_joins_to_its_plan_or_work_item_by_ref_and_its_answer_carries_how_long_the_owner_took_and_its_channel(
        ) {
            let events = vec![
                asked_for(
                    "q-plan",
                    "plan:261209-1124-gate#phase-01",
                    "2026-12-09T04:00:00.000Z",
                ),
                asked_for(
                    "q-dir",
                    "plan:plans/261208-1033-load",
                    "2026-12-09T04:00:00.000Z",
                ),
                asked_for("q-case", "case:head-window-c-1", "2026-12-09T04:00:00.000Z"),
                asked_for(
                    "q-gate",
                    "work:tsk-1#validateApprove",
                    "2026-12-09T04:00:00.000Z",
                ),
                answered("q-plan", "yes", "2026-12-09T04:30:00.500Z"),
                answered("q-case", "yes", "2026-12-09T05:00:00.000Z"),
                ev(
                    ACKED,
                    json!({ "id": "q-plan", "by": "a-handle", "at": "2026-12-09T04:31:00.000Z" }),
                ),
                ev(
                    ANSWERED,
                    json!({ "id": "q-gate", "option": "approve", "by": "owner", "via": "hook:claude", "answeredAt": "2026-12-09T04:40:00.000Z" }),
                ),
            ];
            let records = project(&events);
            let plan_ref = |id: &str, kind: &str| -> Vec<String> {
                records
                    .iter()
                    .find(|r| r.subject.id == id && r.kind == kind)
                    .unwrap()
                    .refs
                    .iter()
                    .map(|r| format!("{}:{}", r.kind, r.id))
                    .collect()
            };
            assert_eq!(
                plan_ref("q-plan", "fgos.question.asked"),
                ["plan:plans/261209-1124-gate"]
            );
            assert_eq!(
                plan_ref("q-dir", "fgos.question.asked"),
                ["plan:plans/261208-1033-load"],
                "a ref that already names plans/<dir> is not prefixed twice"
            );
            assert!(plan_ref("q-case", "fgos.question.asked").is_empty());
            assert_eq!(
                plan_ref("q-plan", "fgos.question.acked"),
                ["plan:plans/261209-1124-gate"],
                "an ack joins to the plan of the ask it settles"
            );
            let answer = records
                .iter()
                .find(|r| r.subject.id == "q-plan" && r.kind == "fgos.question.answered")
                .unwrap();
            assert_eq!(
                answer.measures["fgos.question.wait_ms"].as_i64(),
                Some(1_800_500)
            );
            let case_answer = records
                .iter()
                .find(|r| r.subject.id == "q-case" && r.kind == "fgos.question.answered")
                .unwrap();
            assert!(case_answer.refs.is_empty());
            assert_eq!(
                plan_ref("q-gate", "fgos.question.answered"),
                ["work:tsk-1"],
                "a gate question joins to its Work item"
            );
            let human = |id: &str| {
                records
                    .iter()
                    .find(|r| r.subject.id == id && r.kind == "fgos.question.answered")
                    .unwrap()
                    .attrs["fgos.question.human_channel"]
                    .clone()
            };
            assert_eq!(
                human("q-gate"),
                AttrValue::Bool(true),
                "the Claude hook is a human channel"
            );
            assert_eq!(
                human("q-plan"),
                AttrValue::Bool(false),
                "a relayed answer is not"
            );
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
            let root = fgos_process::test_support::temp_dir().join(format!(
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
        fn the_plan_owner_wait_definition_sums_the_owners_time_per_plan_with_no_per_question_lookup(
        ) {
            let events = vec![
                asked_for(
                    "q-1",
                    "plan:261209-1124-gate#phase-01",
                    "2026-12-09T04:00:00.000Z",
                ),
                asked_for(
                    "q-2",
                    "plan:261209-1124-gate#phase-02",
                    "2026-12-09T06:00:00.000Z",
                ),
                asked_for("q-3", "plan:261208-1033-load", "2026-12-09T04:00:00.000Z"),
                asked_for("q-4", "case:head-window-c-1", "2026-12-09T04:00:00.000Z"),
                answered("q-1", "a", "2026-12-09T04:30:00.000Z"),
                answered("q-2", "b", "2026-12-09T06:10:00.000Z"),
                answered("q-3", "c", "2026-12-09T05:00:00.000Z"),
                answered("q-4", "d", "2026-12-09T05:00:00.000Z"),
            ];
            let root = fgos_process::test_support::temp_dir().join(format!(
                "fgos-plan-owner-wait-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&root).unwrap();
            let definition =
                repo_file("domains/coding/observe/definitions/plan-owner-wait.query.json");
            let request = ObserveRequest {
                operation: "observe.metrics".to_owned(),
                sub: "query".to_owned(),
                args: vec![
                    "--def".into(),
                    definition.to_str().unwrap().into(),
                    "--now".into(),
                    "2026-12-10T00:00:00.000Z".into(),
                ],
                root: root.clone(),
                stdin: None,
            };
            let all = dispatch_query(&request, &Env(events)).unwrap();
            let _ = std::fs::remove_dir_all(&root);
            let answer = &all["definitions"][0];
            assert!(
                answer["error"].is_null() && answer["unmeasured"].is_null(),
                "{answer}"
            );
            let cell = |plan: &str, agg: &str| -> Value {
                answer["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["group"]["ref:plan"] == plan)
                    .unwrap_or_else(|| panic!("no row for {plan} in {answer}"))["aggs"][agg]
                    .clone()
            };
            // 30 min + 10 min for the gate plan, 60 min for the load plan.
            assert_eq!(
                cell("plans/261209-1124-gate", "sum:fgos.question.wait_ms"),
                2_400_000
            );
            assert_eq!(cell("plans/261209-1124-gate", "count"), 2);
            assert_eq!(
                cell("plans/261208-1033-load", "sum:fgos.question.wait_ms"),
                3_600_000
            );
            assert_eq!(
                answer["coverage"]["missing"]["ref:plan"], 1,
                "the question of a case carries no plan and is counted as missing, not as a plan"
            );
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

#[cfg(all(test, target_os = "linux"))]
mod work_history_tests {
    use super::*;
    use fgos_store_core::ports::ledger::EventInput;

    #[test]
    fn work_events_written_to_the_real_store_are_read_back_as_history() {
        use std::os::unix::fs::PermissionsExt;
        let base = fgos_process::test_support::temp_dir()
            .join(format!("fgos-work-history-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (root, state) = (base.join("repo"), base.join("state"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&state).unwrap();
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
        for args in [
            &["init", "-q"][..],
            &["config", "fgos.machineid", "m-history"],
        ] {
            assert!(std::process::Command::new("git")
                .args(args)
                .current_dir(&root)
                .status()
                .unwrap()
                .success());
        }
        let mut ledger = CloneLedger::open(
            &root,
            Some(&state),
            crate::wiring::store_host::setup,
            "project",
            "test",
        )
        .map_err(open_failure)
        .unwrap()
        .unwrap();
        ledger
            .append(&[EventInput {
                event_type: "work.add".into(),
                schema_version: 1,
                payload: serde_json::json!({"id": "native-one", "kind": "task"}),
                ts: "2026-10-20T00:00:00.000Z".into(),
            }])
            .unwrap();
        let history = work_history_in(&root, Some(&state)).unwrap();
        assert!(history.legacy.is_empty());
        assert_eq!(history.current.events.len(), 1);
        assert_eq!(history.current.events[0].payload["id"], "native-one");
        let _ = std::fs::remove_dir_all(base);
    }
}

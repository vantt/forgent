//! The knowledge registry over the recorded vectors (`contracts/knowledge-vectors.v1.json`): every case folds to the
//! recorded view or stops at the recorded event with the recorded message, and a writer answers the same way while
//! appending only what the fold accepts.

use std::cell::RefCell;
use std::path::Path;

use fgos_documentation::knowledge::fold::fold;
use fgos_documentation::knowledge::writer::{write, KnowledgeLog, LogFailure, WriteError};
use fgos_documentation::knowledge::{EventKind, KnowledgeEvent, STREAM};
use serde_json::Value;

fn contract(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts")
        .join(name);
    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap()
}

fn events_of(case: &Value) -> Vec<KnowledgeEvent> {
    case["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| KnowledgeEvent {
            event_type: e["type"].as_str().unwrap().to_owned(),
            payload: e.get("payload").cloned().unwrap_or(Value::Null),
            ts: e["ts"].as_str().unwrap().to_owned(),
        })
        .collect()
}

fn items_of(case: &Value) -> Vec<String> {
    case.get("items")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_owned()).collect())
        .unwrap_or_default()
}

fn cases() -> Vec<Value> {
    contract("knowledge-vectors.v1.json")["cases"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn every_recorded_case_folds_to_the_recorded_view_or_refusal() {
    let mut failures = Vec::new();
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let items = items_of(&case);
        let exists = |id: &str| items.iter().any(|i| i == id);
        let got = fold(&events_of(&case), &exists);
        let expect = &case["expect"];
        match (got, expect.get("refusal")) {
            (Ok(view), None) => {
                let view = serde_json::to_value(&view).unwrap();
                if view != expect["view"] {
                    failures.push(format!(
                        "{name}: view\n  got  {view}\n  want {}",
                        expect["view"]
                    ));
                }
            }
            (Err(e), Some(want)) => {
                let at = expect["failsAt"].as_u64().unwrap() as usize;
                if e.index != at || e.refusal.message != want.as_str().unwrap() {
                    failures.push(format!(
                        "{name}: refusal\n  got  [{}] {}\n  want [{at}] {}",
                        e.index, e.refusal.message, want
                    ));
                }
            }
            (Ok(_), Some(want)) => failures.push(format!("{name}: folded, want refusal {want}")),
            (Err(e), None) => failures.push(format!("{name}: refused [{}] {}", e.index, e.refusal)),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// An in-memory stream: what was appended, in order.
#[derive(Default)]
struct MemLog(RefCell<Vec<KnowledgeEvent>>);

impl KnowledgeLog for MemLog {
    fn read(&self) -> Result<Vec<KnowledgeEvent>, LogFailure> {
        Ok(self.0.borrow().clone())
    }
    fn append(&self, kind: EventKind, payload: Value, ts: &str) -> Result<Value, LogFailure> {
        let stored = serde_json::json!({"type": kind.as_str(), "payload": payload, "ts": ts});
        self.0.borrow_mut().push(KnowledgeEvent {
            event_type: kind.as_str().to_owned(),
            payload,
            ts: ts.to_owned(),
        });
        Ok(stored)
    }
}

#[test]
fn a_writer_appends_what_the_fold_accepts_and_refuses_the_rest_with_the_same_message() {
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let items = items_of(&case);
        let exists = |id: &str| items.iter().any(|i| i == id);
        let log = MemLog::default();
        let events = events_of(&case);
        let stop = case["expect"]["failsAt"].as_u64().map(|i| i as usize);
        for (index, event) in events.iter().enumerate() {
            let Some(kind) = EventKind::parse(&event.event_type) else {
                continue;
            };
            let before = log.0.borrow().len();
            let got = write(&log, &exists, kind, event.payload.clone(), &event.ts);
            if Some(index) == stop {
                let Err(WriteError::Refused(refusal)) = got else {
                    panic!("{name}: event {index} was not refused: {got:?}");
                };
                assert_eq!(refusal.message, case["expect"]["refusal"], "{name}");
                assert_eq!(
                    log.0.borrow().len(),
                    before,
                    "{name}: a refused write appends nothing"
                );
                break;
            }
            got.unwrap_or_else(|e| panic!("{name}: event {index}: {e:?}"));
            assert_eq!(log.0.borrow().len(), before + 1, "{name}");
        }
    }
}

#[test]
fn a_stream_the_fold_refuses_judges_no_write() {
    let log = MemLog::default();
    log.0.borrow_mut().push(KnowledgeEvent {
        event_type: "topic.retire".into(),
        payload: serde_json::json!({"topicId": "gone"}),
        ts: "t0".into(),
    });
    let none = |_: &str| false;
    let got = write(
        &log,
        &none,
        EventKind::TopicRegister,
        serde_json::json!({"topicId": "t1", "purposeSlug": "s"}),
        "t1",
    );
    let Err(WriteError::Unfoldable(e)) = got else {
        panic!("{got:?}");
    };
    assert_eq!(e.index, 0);
    assert_eq!(log.0.borrow().len(), 1);
}

#[test]
fn every_registry_event_is_a_type_the_documentation_component_declares() {
    let registry = contract("event-streams.v1.json");
    let registered: Vec<&str> = registry["types"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["scope"] == "project")
        .filter_map(|e| e["type"].as_str())
        .collect();
    for kind in EventKind::ALL {
        assert!(
            registered.contains(&kind.as_str()),
            "{} is not a declared type of the {STREAM} ledger",
            kind.as_str()
        );
    }
}

fn resolver_cases() -> Vec<Value> {
    contract("knowledge-resolver-vectors.v1.json")["cases"]
        .as_array()
        .unwrap()
        .clone()
}

/// The registry a recorded resolver case holds.
fn resolver_view(case: &Value) -> fgos_documentation::knowledge::view::View {
    use fgos_documentation::knowledge::view::{Doc, Topic, View};
    use indexmap::IndexMap;

    #[derive(serde::Deserialize)]
    struct Registry {
        #[serde(default)]
        topics: IndexMap<String, Topic>,
        #[serde(default)]
        docs: IndexMap<String, Doc>,
    }
    let registry: Registry = serde_json::from_value(case["view"].clone()).unwrap();
    View {
        topics: registry.topics,
        docs: registry.docs,
        ..View::default()
    }
}

/// Only a path that is the current path of exactly one live doc is a registered unit: what `knowledge attest`
/// accepts and `doc locate` marks `registered`.
#[test]
fn only_the_current_path_of_one_live_doc_is_a_registered_unit() {
    use fgos_documentation::knowledge::resolve::registered_unit;

    for (name, registered) in [
        ("exact currentPath", true),
        ("alias oldPath", false),
        ("split topic resolves to all current docs", false),
        ("a superseded doc's own currentPath", false),
        ("unresolvable path returns null", false),
    ] {
        // Two recorded cases share the superseded name; the one asking for the successor's own path is not about
        // a superseded path.
        let cases: Vec<Value> = resolver_cases()
            .into_iter()
            .filter(|c| c["name"].as_str().unwrap().contains(name))
            .filter(|c| c["path"] != "docs/t1/guide-v2.md")
            .collect();
        assert!(!cases.is_empty(), "no recorded case named {name}");
        for case in cases {
            let view = resolver_view(&case);
            let got = case["path"]
                .as_str()
                .and_then(|path| registered_unit(&view, path));
            assert_eq!(got.is_some(), registered, "{}", case["name"]);
        }
    }
}

/// The resolver over the cases recorded from the Node resolver (`contracts/knowledge-resolver-vectors.v1.json`).
#[test]
fn every_recorded_path_resolves_to_the_docs_the_node_resolver_named() {
    use fgos_documentation::knowledge::resolve::resolve_doc_path;

    let cases = resolver_cases();
    assert!(cases.len() >= 17);
    for case in cases {
        let view = resolver_view(&case);
        let got = case["path"]
            .as_str()
            .and_then(|path| resolve_doc_path(&view, path))
            .map(|resolved| resolved.ids());
        let want = match &case["expect"] {
            Value::Null => None,
            Value::String(id) => Some(vec![id.as_str()]),
            Value::Array(ids) => Some(ids.iter().map(|id| id.as_str().unwrap()).collect()),
            other => panic!("expect {other}"),
        };
        assert_eq!(got, want, "{}", case["name"]);
    }
}

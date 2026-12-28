//! A grant crosses machines: two clones, each with its own store. The door asks on A through the owner-question
//! door, the owner answers on B, and after one exchange `require` on A passes; before it A refuses
//! `consent-missing` naming the pending question. Test-only adapters wire the door's ports and the questions door's
//! ports to the ledger each clone holds, as the host does.

use fgos_human_gate::log::{GateLog, LoggedEvent, AUTO, STREAM};
use fgos_human_gate::ops::{AskAnswer, Asker, Clock, Door, LevelPolicy};
use fgos_human_gate::project::AskState;
use fgos_human_gate::subject::{Subject, SubjectKind};
use fgos_human_gate::Refusal;
use fgos_questions::caller::{Caller, CallerSource};
use fgos_questions::facts::Facts;
use fgos_questions::store::{fold, QuestionLog, State};
use fgos_questions::usecase::Questions;
use fgos_store_core::{
    memory::MemoryClone,
    order::Positions,
    ports::ledger::{EventInput, Ledger},
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const DECLARATIONS: &[&str] = &[
    include_str!("../../contracts/human-gate-event-streams.v1.json"),
    include_str!("../../../questions/contracts/question-event-streams.v1.json"),
];

const NOW: &str = "2026-12-14T10:00:00.000Z";

static NEXT: AtomicU32 = AtomicU32::new(0);

struct World {
    root: PathBuf,
}

impl World {
    fn new() -> Self {
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-human-gate-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    /// A clone with a checkout of its own, holding the workflow run the case ref names.
    fn clone(&self, name: &str, seed: u64) -> Store {
        let root = self.root.join(name);
        std::fs::create_dir_all(root.join(".fgos/workflow-runs/run-1")).unwrap();
        std::fs::write(root.join(".fgos/workflow-runs/run-1/run.json"), "{}\n").unwrap();
        Store {
            root,
            clone: MemoryClone::new(DECLARATIONS, seed).unwrap(),
        }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

struct Store {
    root: PathBuf,
    clone: MemoryClone,
}

fn fault(e: impl std::fmt::Display) -> Refusal {
    Refusal::new("store-io", e.to_string())
}

impl Store {
    fn append_all(&self, stream: &str, events: Vec<(String, Value)>) -> Result<(), Refusal> {
        let inputs: Vec<EventInput> = events
            .into_iter()
            .map(|(event_type, payload)| EventInput {
                event_type,
                schema_version: 1,
                payload,
                ts: NOW.into(),
            })
            .collect();
        self.clone
            .ledger(stream)
            .and_then(|mut ledger| ledger.append(&inputs))
            .map(drop)
            .map_err(fault)
    }

    fn events(&self, stream: &str) -> Result<Vec<fgos_store_core::envelope::Envelope>, Refusal> {
        self.clone
            .ledger(stream)
            .and_then(|ledger| ledger.read(&Positions::new()))
            .map(|reading| reading.events)
            .map_err(fault)
    }

    fn exchange(&self, other: &Store) {
        self.clone.exchange(&other.clone).unwrap();
    }
}

/// The door's log port over the store.
impl GateLog for Store {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.append_all(STREAM, vec![(event_type.to_owned(), payload)])
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        Ok(self
            .events(STREAM)?
            .into_iter()
            .map(|e| LoggedEvent {
                event_type: e.event_type,
                payload: e.payload,
                writer: Some(e.src),
                origin: Some(e.origin),
            })
            .collect())
    }
}

/// The questions log port over the same store.
struct QuestionStream<'a>(&'a Store);

impl QuestionLog for QuestionStream<'_> {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), fgos_questions::Refusal> {
        self.0
            .append_all(
                fgos_questions::record::STREAM,
                vec![(event_type.to_owned(), payload)],
            )
            .map_err(|r| fgos_questions::Refusal::new(r.code, r.detail))
    }

    fn read(&self) -> Result<Vec<fgos_questions::store::LoggedEvent>, fgos_questions::Refusal> {
        Ok(self
            .0
            .events(fgos_questions::record::STREAM)
            .map_err(|r| fgos_questions::Refusal::new(r.code, r.detail))?
            .into_iter()
            .map(|e| fgos_questions::store::LoggedEvent {
                event_type: e.event_type,
                payload: e.payload,
            })
            .collect())
    }
}

/// The owner at a terminal, or an agent session.
struct Who(bool);

impl CallerSource for Who {
    fn caller(&self) -> Result<Caller, fgos_questions::Refusal> {
        Ok(Caller {
            session_id: "m-1/s".into(),
            handle: "s".into(),
            roles: vec!["head:coder-x".into()],
            persona: None,
            pane: None,
            machine: "m-1".into(),
            is_agent: self.0,
        })
    }
}

struct TestFacts;

static MINTED: AtomicU32 = AtomicU32::new(0);

impl Facts for TestFacts {
    fn now(&self) -> String {
        NOW.into()
    }
    fn mint_question_id(&self) -> Result<String, String> {
        Ok(format!("q-g{}", MINTED.fetch_add(1, Ordering::SeqCst)))
    }
    fn role_problem(&self, _role: &str) -> Option<&'static str> {
        None
    }
    fn machine_names(&self) -> Vec<String> {
        Vec::new()
    }
    fn checkout_head(&self, _root: &Path) -> Result<(String, String), String> {
        Ok((
            "main".into(),
            "abcdef0123456789abcdef0123456789abcdef01".into(),
        ))
    }
    fn replace_file(&self, dir: &Path, file: &str, bytes: &[u8]) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(file), bytes).map_err(|e| e.to_string())
    }
}

/// The door's asker port over a real `Questions` (as the host wires it).
struct RealAsker<'a> {
    store: &'a Store,
    who: Who,
}

impl RealAsker<'_> {
    fn with<T>(
        &self,
        f: impl FnOnce(&Questions<'_>) -> Result<T, fgos_questions::Refusal>,
    ) -> Result<T, Refusal> {
        let log = QuestionStream(self.store);
        let cache = self.store.root.join(".fgos/cache");
        let questions = Questions {
            log: &log,
            caller: &self.who,
            facts: &TestFacts,
            checkout: &self.store.root,
            cache_dir: &cache,
        };
        f(&questions).map_err(|r| Refusal::new(r.code, r.detail))
    }
}

impl Asker for RealAsker<'_> {
    fn ask(&self, input: &Value) -> Result<String, Refusal> {
        self.with(|q| q.ask(input).map(|done| done.value))
    }

    fn answer_as_owner(&self, id: &str, option: &str) -> Result<(), Refusal> {
        self.with(|q| q.answer(id, Some(option), None, None, None).map(|_| ()))
    }

    fn answers(&self, ids: &[String]) -> Result<Vec<AskAnswer>, Refusal> {
        let events = QuestionStream(self.store)
            .read()
            .map_err(|r| Refusal::new(r.code, r.detail))?;
        let fold = fold(&events);
        Ok(ids
            .iter()
            .filter_map(|id| {
                let question = fold.get(id)?;
                let state = match question.state {
                    State::Open | State::Defaulted => AskState::Open,
                    State::Cancelled => AskState::Closed,
                    State::Answered | State::Acked => {
                        let answer = question.answer.as_ref()?;
                        AskState::Answered {
                            option: answer.option.clone(),
                            via: answer.via.clone(),
                            external: answer.answerer.is_some(),
                            at: answer.answered_at.clone(),
                        }
                    }
                };
                Some(AskAnswer {
                    ask_id: id.clone(),
                    state,
                })
            })
            .collect())
    }
}

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> String {
        NOW.into()
    }
}

fn step() -> Subject {
    let mut subject = Subject::new(SubjectKind::WorkflowStep, "case:run-1#approve");
    subject.digest = Some("sha256:step-1".into());
    subject
}

fn question() -> Value {
    json!({
        "stage": "workflow",
        "headline": "Approve the step?",
        "blocks": "the approve step",
        "parts": {
            "what": "w", "cause": "c",
            "options": [
                { "label": "approve", "does": "d", "gain": "g", "harm": "h", "cost": "c", "recommended": true },
                { "label": "decline", "does": "d", "gain": "g", "harm": "h", "cost": "c" }
            ],
            "recommendation": "approve", "default": "the step waits",
            "scope": { "allows": "a", "forbids": "f" }
        }
    })
}

#[test]
fn a_grant_answered_on_store_b_is_honoured_by_require_on_store_a_after_one_exchange() {
    let world = World::new();
    let a = world.clone("a", 1);
    let b = world.clone("b", 2);
    let policy = LevelPolicy {
        level: "off".into(),
        classes: Vec::new(),
    };
    // An agent session on A asks; its question and the door's ask travel to B.
    let asker_a = RealAsker {
        store: &a,
        who: Who(true),
    };
    let on_a = Door {
        log: &a,
        asker: &asker_a,
        clock: &FixedClock,
        policy: &policy,
        channel: None,
    };
    let id = on_a.ask(&step(), &question()).unwrap();
    a.exchange(&b);

    // The owner answers at a terminal on B.
    let owner_b = RealAsker {
        store: &b,
        who: Who(false),
    };
    let on_b = Door {
        log: &b,
        asker: &owner_b,
        clock: &FixedClock,
        policy: &policy,
        channel: None,
    };
    on_b.grant(&step(), None).unwrap();
    on_b.require(&step()).unwrap();

    // Nothing was exchanged since: the answer is not there, and require names the pending question.
    let refusal = on_a.require(&step()).unwrap_err();
    assert_eq!(
        (refusal.code.as_str(), refusal.pending.as_deref()),
        ("consent-missing", Some(id.as_str()))
    );

    a.exchange(&b);
    let grant = on_a.require(&step()).unwrap();
    assert_eq!(grant.ask_id.as_deref(), Some(id.as_str()));
    // A grant for another digest of the same step does not carry over.
    let mut changed = step();
    changed.digest = Some("sha256:step-2".into());
    assert_eq!(on_a.require(&changed).unwrap_err().code, "consent-stale");
}

/// The fold is rebuilt on every `require`; this reports what that costs on a stream of 1000 events.
#[test]
fn require_folds_a_stream_of_a_thousand_events() {
    let world = World::new();
    let a = world.clone("a", 1);
    let policy = LevelPolicy {
        level: "off".into(),
        classes: Vec::new(),
    };
    let asker = RealAsker {
        store: &a,
        who: Who(false),
    };
    let door = Door {
        log: &a,
        asker: &asker,
        clock: &FixedClock,
        policy: &policy,
        channel: None,
    };
    let autos: Vec<(String, Value)> = (0..1000)
        .map(|i| {
            let mut subject = Subject::new(SubjectKind::Plan, format!("work:w-{i}"));
            subject.facts.writes = vec![format!("docs/{i}.md")];
            let frame = json!({ "paths": [format!("docs/{i}.md")], "capabilities": [], "riskClass": "low" });
            (AUTO.to_owned(), json!({ "subject": subject, "frame": frame, "reasons": [], "at": NOW }))
        })
        .collect();
    a.append_all(STREAM, autos).unwrap();
    let mut last = Subject::new(SubjectKind::Plan, "work:w-999");
    last.facts.writes = vec!["docs/999.md".into()];
    let mut times = Vec::new();
    for _ in 0..20 {
        let started = std::time::Instant::now();
        door.require(&last).unwrap();
        times.push(started.elapsed());
    }
    times.sort();
    eprintln!("require over 1000 events: p95 {:?}", times[18]);
}

//! A grant crosses machines: two clones of one bare remote, each with its own real Event Store. The door asks on A
//! through a real owner-question store, the owner answers on B, and after one sync `require` on A passes; before
//! that sync A refuses `consent-missing` naming the pending question. Test-only adapters wire the door's ports and
//! the questions door's ports to the store, as the host does.
#![cfg(target_os = "linux")]

use fgos_event_store::{
    append::{append, AppendRequest, EventInput},
    identity::StoreIdentity,
    layout::{Layout, StreamId},
    read::{read, ReadRequest},
    registry::Registry,
    sync::{sync, SyncRequest},
};
use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
use fgos_human_gate::log::{GateLog, LoggedEvent, AUTO, STREAM};
use fgos_human_gate::ops::{AskAnswer, Asker, Clock, Door, LevelPolicy};
use fgos_human_gate::project::AskState;
use fgos_human_gate::subject::{Subject, SubjectKind};
use fgos_human_gate::Refusal;
use fgos_questions::caller::{Caller, CallerSource};
use fgos_questions::facts::Facts;
use fgos_questions::store::{fold, QuestionLog, State};
use fgos_questions::usecase::Questions;
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

const NOW: &str = "2026-12-14T10:00:00.000Z";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

static NEXT: AtomicU32 = AtomicU32::new(0);
static STATE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The Git driver's state root, private to this test process and pinned once (tests run on parallel threads).
fn pin_state_root() -> &'static Path {
    STATE.get_or_init(|| {
        let state = fgos_process::test_support::temp_dir()
            .join(format!("fgos-human-gate-state-{}", std::process::id()));
        std::fs::create_dir_all(&state).unwrap();
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::env::set_var("FGOS_STATE_ROOT", &state);
        state
    })
}

struct World {
    root: PathBuf,
    remote: PathBuf,
}

impl World {
    fn new() -> Self {
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-human-gate-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        pin_state_root();
        let remote = root.join("remote.git");
        git(
            &root,
            &[
                "init",
                "--bare",
                "-q",
                "-b",
                "main",
                remote.to_str().unwrap(),
            ],
        );
        // One commit, with the workflow run the case ref names.
        let seed = root.join("seed");
        git(&root, &["init", "-q", "-b", "main", seed.to_str().unwrap()]);
        std::fs::create_dir_all(seed.join(".fgos/workflow-runs/run-1")).unwrap();
        std::fs::write(seed.join(".fgos/workflow-runs/run-1/run.json"), "{}\n").unwrap();
        git(&seed, &["add", "-f", "."]);
        git(&seed, &["commit", "-q", "-m", "init"]);
        git(&seed, &["push", "-q", remote.to_str().unwrap(), "main"]);
        Self { root, remote }
    }

    fn clone(&self, name: &str, machine: &str) -> Store {
        let root = self.root.join(name);
        git(
            &self.root,
            &[
                "clone",
                "-q",
                self.remote.to_str().unwrap(),
                root.to_str().unwrap(),
            ],
        );
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        let driver = GitDriver::new(pin_state_root()).unwrap();
        let ResolveRepo::Repository(repo) = driver.resolve_repo(&root, &root).unwrap() else {
            panic!("not a repository");
        };
        let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
        let fence = root.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        std::fs::create_dir_all(layout.root.join("locks")).unwrap();
        for p in [layout.common_dir.join("fgos"), layout.root.join("locks")] {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_git::RepositoryConfig::ensure_fetch_mapping(
            &driver,
            &repo,
            "origin",
            &fgos_git::publication_fetch_mappings("origin").unwrap(),
            &format!("human-gate-test-{name}"),
        )
        .unwrap();
        Store {
            root,
            driver,
            repo,
            layout,
            registry: Registry::shipped().unwrap(),
            machine: machine.into(),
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
    driver: GitDriver,
    repo: RepoHandle,
    layout: Layout,
    registry: Registry,
    machine: String,
}

fn fault(e: impl std::fmt::Debug) -> Refusal {
    Refusal::new("event-store-io", format!("{e:?}"))
}

impl Store {
    fn origin(&self) -> String {
        match std::fs::symlink_metadata(self.layout.store()) {
            Ok(_) => {
                StoreIdentity::open(&self.layout, &self.machine)
                    .unwrap()
                    .store_id
            }
            Err(_) => String::new(),
        }
    }

    fn read_stream(
        &self,
        stream: &StreamId,
    ) -> Result<fgos_event_store::read::ReadResult, Refusal> {
        let origin = self.origin();
        read(
            &self.driver,
            &self.repo,
            ReadRequest {
                machine: &self.machine,
                layout: &self.layout,
                origin: &origin,
                streams: std::slice::from_ref(stream),
                cursor: &Default::default(),
                folded: &[],
                project: true,
            },
        )
        .map_err(fault)
    }

    fn append_all(&self, stream: &str, events: Vec<(String, Value)>) -> Result<(), Refusal> {
        let stream = StreamId::parse(stream).unwrap();
        let mut cursor = self.read_stream(&stream)?.cursor.cover;
        cursor.remove(&format!("{}:{}", self.origin(), stream.as_str()));
        let inputs: Vec<EventInput> = events
            .into_iter()
            .map(|(event_type, payload)| EventInput {
                event_type,
                schema_version: 1,
                payload,
                ts: NOW.into(),
            })
            .collect();
        append(
            &self.layout,
            &self.registry,
            AppendRequest {
                stream: &stream,
                events: &inputs,
                cursor: &cursor,
                writer: "human-gate-test",
                machine: &self.machine,
                held_ranks: &[],
            },
        )
        .map(|_| ())
        .map_err(fault)
    }

    fn sync(&self) {
        sync(
            &self.driver,
            &self.repo,
            SyncRequest {
                layout: &self.layout,
                machine: &self.machine,
                remote: "origin",
                no_push: false,
                opportunistic: false,
                held_ranks: &[],
                hot_lock_depth: 0,
            },
        )
        .unwrap();
    }
}

/// The door's log port over the store.
impl GateLog for Store {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.append_all(STREAM, vec![(event_type.to_owned(), payload)])
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        let stream = StreamId::parse(STREAM).unwrap();
        Ok(self
            .read_stream(&stream)?
            .sequence
            .into_iter()
            .filter(|e| e.stream == STREAM)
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
        let stream = StreamId::parse(fgos_questions::record::STREAM).unwrap();
        Ok(self
            .0
            .read_stream(&stream)
            .map_err(|r| fgos_questions::Refusal::new(r.code, r.detail))?
            .sequence
            .into_iter()
            .filter(|e| e.stream == stream.as_str())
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
fn a_grant_answered_on_store_b_is_honoured_by_require_on_store_a_after_one_sync() {
    let world = World::new();
    let a = world.clone("a", "machine-aa");
    let b = world.clone("b", "machine-bb");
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
    a.sync();
    b.sync();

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
    b.sync();

    // A has not synced since: the answer is not there, and require names the pending question.
    let refusal = on_a.require(&step()).unwrap_err();
    assert_eq!(
        (refusal.code.as_str(), refusal.pending.as_deref()),
        ("consent-missing", Some(id.as_str()))
    );

    a.sync();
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
    let a = world.clone("a", "machine-aa");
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

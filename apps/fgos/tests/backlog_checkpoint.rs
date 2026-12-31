//! `fgos backlog checkpoint` (`wiring/backlog_checkpoint.rs`, compiled here from its source): the work-item
//! record's render of the portfolio onto the trunk, as a plain client of the land door. Three layers, each the owner
//! of its proofs:
//!
//! - `load`: the reverse load, the render, the close of cited rows and the owner question over the work-item crate's
//!   real rules and the door's real fold; the stream is an in-memory `ItemLog`.
//! - `driver`: what the checkpoint does with the record's answers (judging plans, holding one back, committing and
//!   settling), against a real repository and bare remote with a stand-in record.
//! - `verb`: the whole checkpoint over the real record (`StoreItemLog`) and the real index generator, and a head's
//!   `session write` of a portfolio file (`publish_within`, `publish_edit`).
// The land refusal is the land door's by-value error; the proofs return it as it is.
#![allow(
    clippy::result_large_err,
    clippy::type_complexity,
    clippy::duplicated_attributes
)]
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/backlog_checkpoint.rs"]
mod backlog_checkpoint;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_door.rs"]
mod backlog_door;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_host.rs"]
mod backlog_host;
#[allow(dead_code)]
#[path = "../src/wiring/identity_log.rs"]
mod identity_log;
#[allow(dead_code)]
#[path = "../src/wiring/origin_ref.rs"]
mod origin_ref;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;
#[allow(dead_code)]
#[path = "../src/wiring/presence.rs"]
mod presence;
#[allow(dead_code)]
#[path = "../src/wiring/store_host.rs"]
mod store_host;

#[allow(dead_code)]
#[path = "../src/wiring/branch_refresh.rs"]
mod branch_refresh;
#[allow(dead_code)]
#[path = "../src/wiring/session_write_publish.rs"]
mod session_write_publish;
#[path = "../src/wiring/strategic_themes.rs"]
mod strategic_themes;
#[path = "../src/wiring/value_signals.rs"]
mod value_signals;
#[path = "../src/wiring/workflow_laws.rs"]
mod workflow_laws;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const ROLE: &str = "head:secretary-x";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A backlog item's text: the frontmatter contract and the three body sections.
fn item_text(id: &str, title: &str) -> String {
    let fence = concat!("-", "-", "-");
    format!(
        "{fence}\nid: {id}\ntitle: {title}\nstatus: proposed\npriority: P2\narea: general\ncreated: 2026-11-21\n{fence}\n\n# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n"
    )
}

fn run_in_child(test_name: &str, body: impl FnOnce()) {
    const CHILD: &str = "FGOS_TEST_CHILD_PROCESS";
    if std::env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new(test_name)) {
        body();
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, test_name)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "child test {test_name} failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_reparented_in_child(test_name: &str, body: impl FnOnce()) {
    const CHILD: &str = "FGOS_TEST_CHILD_PROCESS";
    if std::env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new(test_name)) {
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while fgos_identity::resolve::agent_in_ancestry(
            fgos_identity::os_process_tree().as_ref(),
            Some(std::process::id()),
        )
        .is_some()
        {
            assert!(
                std::time::Instant::now() < until,
                "reparented child test {test_name} still has an agent ancestor after 10 seconds"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        body();
        return;
    }
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-swp-reparent-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let out = dir.join("stdout");
    let err = dir.join("stderr");
    let rc = dir.join("rc");
    let script = r#"( "$@" > "$OUT" 2> "$ERR"; echo $? > "$RC" ) </dev/null >/dev/null 2>&1 &"#;
    let status = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("sh")
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, test_name)
        .env_remove("FGOS_HEAD_PERSONA")
        .env_remove("FGOS_SESSION_ID")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("CODEX_THREAD_ID")
        .env_remove("PI_SESSION_ID")
        .env_remove("FGOS_STATE_ROOT")
        .env_remove("FGOS_STATE_HOME")
        .env("OUT", &out)
        .env("ERR", &err)
        .env("RC", &rc)
        .status()
        .unwrap();
    assert!(status.success(), "reparent launcher failed: {status}");
    let until = std::time::Instant::now() + Duration::from_secs(60);
    while !rc.exists() {
        assert!(
            std::time::Instant::now() < until,
            "reparented child test {test_name} did not finish"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let code: i32 = fs::read_to_string(&rc).unwrap().trim().parse().unwrap();
    let stdout = fs::read_to_string(&out).unwrap_or_default();
    let stderr = fs::read_to_string(&err).unwrap_or_default();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        code, 0,
        "reparented child test {test_name} failed (exit {code}):\n{stdout}\n{stderr}"
    );
}

// ---- the portfolio checkpoint over the real record ----------------------------------------------------------------
//
// The reverse load, the render, the close of cited items and the owner question, over the work-item crate's real
// `classify` and render functions and the door's real fold; the stream is an in-memory `ItemLog`. What the land does
// with the answer (commits it, settles the pending files) is owned by the `driver` module below.

mod load {
    use super::backlog_checkpoint::{
        checkpoint_close_items, checkpoint_load, checkpoint_settle, owner_question_input,
        Checkpoint, CheckpointCaller, CheckpointEnv, CheckpointRefusal, CheckpointRequest,
        ClosingRow, OwnerQuestion, PlanRows, RenderLedger, Settlement, StoreSnapshot,
    };
    use super::backlog_door::{CompiledRegistry, Door, NewRow, SetItem, SystemClock, WriteOpts};
    use fgos_supervision::pending::{PendingFile, PendingFileStore};
    use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, Event, ItemLog, Refusal};
    use std::cell::RefCell;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    /// The full load (render included), with no supervision edit.
    fn load_of(
        env: &CheckpointEnv<'_>,
        request: &CheckpointRequest<'_>,
    ) -> Result<Checkpoint, CheckpointRefusal> {
        checkpoint_load(env, request, None)
    }

    const ID: &str = "p-aaaaaaaaaa";
    const PATH: &str = "plans/backlog/p-aaaaaaaaaa-a-row.md";

    #[derive(Clone, Default)]
    struct MemoryLog(Arc<Mutex<Vec<(u64, Event)>>>, Arc<AtomicBool>);

    impl MemoryLog {
        /// While on, every append is refused: a store that cannot be written for a moment.
        fn refuse_appends(&self, on: bool) {
            self.1.store(on, Ordering::SeqCst);
        }
    }

    impl ItemLog for MemoryLog {
        fn append(&self, event: &Event) -> Result<(), Refusal> {
            if self.1.load(Ordering::SeqCst) {
                return Err(Refusal::new("store-unavailable"));
            }
            let mut events = self.0.lock().unwrap();
            let at = events.len() as u64 + 1;
            events.push((at, event.clone()));
            Ok(())
        }
        fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|(at, _)| *at > sequence)
                .cloned()
                .collect())
        }
    }

    fn no_hold() -> Result<Box<dyn std::any::Any>, CheckpointRefusal> {
        Ok(Box::new(()))
    }

    fn fixture_caller() -> CheckpointCaller {
        CheckpointCaller {
            handle: "fixture".into(),
            roles: vec![],
            machine: "fg-server2-jdp2bv".into(),
            is_agent: true,
        }
    }

    struct Who;

    impl Caller for Who {
        fn caller(&self) -> Result<CallerInfo, Refusal> {
            Ok(CallerInfo {
                handle: "sam".into(),
                roles: vec!["lead".into()],
                machine: "m1".into(),
                is_agent: false,
            })
        }
    }

    struct NoClaims;

    impl ClaimRef for NoClaims {
        fn create(&self, _: &str, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
            Err(Refusal::new("claims-unavailable"))
        }
        fn advance(&self, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
            Err(Refusal::new("claims-unavailable"))
        }
        fn read_holder(&self, _: &str) -> Result<Option<ClaimHolder>, Refusal> {
            Ok(None)
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), Refusal> {
            Err(Refusal::new("claims-unavailable"))
        }
    }

    fn scratch(label: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-checkpoint-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("plans/backlog")).unwrap();
        fs::create_dir_all(dir.join("domains/coding")).unwrap();
        fs::write(
            dir.join("domains/coding/compiled.json"),
            r#"{"registry":{"classification":{"kind":["task"]},"statusLayerB":{}}}"#,
        )
        .unwrap();
        fs::canonicalize(dir).unwrap()
    }

    /// The file a new row is added with: its prose and a frontmatter that names the id (the render fills the rest).
    fn row_file() -> String {
        format!("---\nid: {ID}\ntitle: A row\n---\n\n# Why\n\nbecause\n")
    }

    struct Scene {
        main: PathBuf,
        log: MemoryLog,
        pending: PendingFileStore,
        asked: RefCell<Vec<OwnerQuestion>>,
        committed: RefCell<std::collections::BTreeMap<String, String>>,
        /// Each path's text in the commit that first held it.
        created: RefCell<std::collections::BTreeMap<String, String>>,
    }

    impl Scene {
        fn new(label: &str) -> Self {
            let main = scratch(label);
            let pending = PendingFileStore::under(&main);
            Self {
                main,
                log: MemoryLog::default(),
                pending,
                asked: RefCell::default(),
                committed: RefCell::default(),
                created: RefCell::default(),
            }
        }

        fn with_door<T>(&self, run: impl FnOnce(&Door<'_>, &CheckpointEnv<'_>) -> T) -> T {
            let registry = CompiledRegistry {
                root: self.main.clone(),
            };
            let door = Door {
                log: &self.log,
                caller: &Who,
                registry: &registry,
                clock: &SystemClock,
                claims: &NoClaims,
                pending: &self.pending,
            };
            let ask = |q: &OwnerQuestion| {
                self.asked.borrow_mut().push(q.clone());
                Ok(())
            };
            let env = CheckpointEnv {
                door: &door,
                main: &self.main,
                ask: &ask,
            };
            run(&door, &env)
        }

        fn add_row(&self) {
            self.with_door(|door, _| {
                door.add(
                    &NewRow {
                        id: ID.into(),
                        title: "A row".into(),
                        priority: "P2".into(),
                        area: "supervision".into(),
                        domain: "coding".into(),
                        work_type: "task".into(),
                        path: PATH.into(),
                        prose: row_file(),
                        discovered_from: None,
                        value: None,
                    },
                    &WriteOpts::default(),
                )
                .unwrap();
            });
        }

        /// One land: the checkpoint over `committing`, its files written into the checkout, the pending files
        /// cleared and the ledger recorded, as the publish step does after the push.
        fn land(&self, committing: &[&str]) -> Result<Checkpoint, String> {
            self.land_closing(committing, &[])
        }

        /// [`Scene::land`] for a land whose plan turns done citing `closing` (items the store knows).
        fn land_closing(
            &self,
            committing: &[&str],
            closing: &[String],
        ) -> Result<Checkpoint, String> {
            self.land_closing_between(committing, closing, &|| {})
        }

        /// [`Scene::land_closing`] with `between` run once the files are written and before the settle: what happens
        /// to the store after the checkpoint judged the land and before the publish replays its writes.
        fn land_closing_between(
            &self,
            committing: &[&str],
            closing: &[String],
            between: &dyn Fn(),
        ) -> Result<Checkpoint, String> {
            let pending = self.pending.list().unwrap();
            let closing: Vec<ClosingRow> = closing
                .iter()
                .map(|id| ClosingRow {
                    id: id.clone(),
                    plan: "demo".to_owned(),
                })
                .collect();
            // A land that closes rows judged the plan that cites them.
            let judged: Vec<String> = if closing.is_empty() {
                Vec::new()
            } else {
                vec!["demo".to_owned()]
            };
            let mut all: Vec<String> = committing.iter().map(|s| s.to_string()).collect();
            all.extend(pending.iter().map(|f| f.path.clone()));
            let committed = self.committed.borrow().clone();
            let base = |path: &str| Ok(committed.get(path).cloned());
            let origin = self.created.borrow().clone();
            let created = |path: &str| Ok(origin.get(path).cloned());
            let caller = fixture_caller();
            let frozen = self.log.read_since(0).unwrap();
            let answer = self.with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &self.main,
                        committing: &all,
                        pending: &pending,
                        closing: &closing,
                        judged: &judged,
                        caller: &caller,
                        base: &base,
                        created: &created,
                        reverse_only: false,
                    },
                )
            });
            let answer = answer.map_err(|why| format!("{}: {}", why.code, why.detail))?;
            // A file the load skipped is not taken: this one-file scene then takes nothing, as a refusal would.
            if let Some(skipped) = answer.skipped.first() {
                return Err(format!("{}: {}", skipped.code, skipped.detail));
            }
            // The land commits the plan it judged and accepted, whether or not its settle later fails.
            if answer.unclosed.is_none() && !judged.is_empty() {
                if let Ok(plan) = fs::read_to_string(self.main.join("plans/demo/plan.md")) {
                    self.committed
                        .borrow_mut()
                        .insert("plans/demo/plan.md".to_owned(), plan);
                }
            }
            for file in &answer.files {
                let full = self.main.join(&file.path);
                match &file.bytes {
                    Some(bytes) => {
                        fs::create_dir_all(full.parent().unwrap()).unwrap();
                        fs::write(full, bytes).unwrap();
                    }
                    None => {
                        let _ = fs::remove_file(full);
                    }
                }
            }
            between();
            // The publish step's own settle: the deferred store writes, the pending files, the render record.
            self.with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &self.pending,
                    &Settlement {
                        caller: &caller,
                        files: &pending,
                        widens: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                    &frozen,
                    &no_hold,
                )
            })?;
            let mut tip = self.committed.borrow_mut();
            let mut origin = self.created.borrow_mut();
            for path in &all {
                if let Ok(text) = fs::read_to_string(self.main.join(path)) {
                    origin.entry(path.clone()).or_insert_with(|| text.clone());
                    tip.insert(path.clone(), text);
                }
            }
            for file in &answer.files {
                match &file.bytes {
                    Some(bytes) => {
                        if let Ok(text) = String::from_utf8(bytes.clone()) {
                            origin
                                .entry(file.path.clone())
                                .or_insert_with(|| text.clone());
                            tip.insert(file.path.clone(), text);
                        }
                    }
                    None => {
                        tip.remove(&file.path);
                    }
                }
            }
            Ok(answer)
        }

        fn read(&self, path: &str) -> String {
            fs::read_to_string(self.main.join(path)).unwrap()
        }

        fn write(&self, path: &str, text: &str) {
            let full: &Path = &self.main.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, text).unwrap();
        }

        fn item(&self) -> fgos_work_item::model::item::Item {
            self.with_door(|door, _| door.view().unwrap().items[ID].clone())
        }
    }

    /// The row recorded as delivered, the way the delivering session's own event would be: the door's `set` cannot
    /// reach `delivered` for a caller that holds no item claim, and `done` is reachable only from it.
    fn deliver(scene: &Scene) {
        use fgos_work_item::model::event::{Envelope, StatusSet, Writer};
        let base = scene.with_door(|door, _| door.view().unwrap().version(ID).to_owned());
        scene
            .log
            .append(&Event::StatusSet(StatusSet {
                id: ID.into(),
                status: "delivered".into(),
                status_b: None,
                status_c: None,
                status_category: "active".into(),
                reason: None,
                park_reason: None,
                not_before: None,
                waiting_on: None,
                envelope: Envelope {
                    writer: Writer {
                        kind: Some("person".into()),
                        session_id: None,
                        handle: "sam".into(),
                        roles: vec![],
                        persona: None,
                        pane: None,
                        machine: "m1".into(),
                        author: None,
                        commit: None,
                    },
                    base_version: base,
                    idempotency_key: "deliver".into(),
                    at: "2026-12-10T00:00:00Z".into(),
                    claim_epoch: None,
                },
            }))
            .unwrap();
        // The stage a delivered item holds: the last (here the only) stage of the default workflow.
        scene
            .log
            .append(&Event::StageSet(fgos_work_item::model::event::StageSet {
                id: ID.into(),
                stage: "execute".into(),
                step: None,
                workflow: None,
                workflow_digest: None,
                envelope: Envelope {
                    writer: Writer {
                        kind: Some("person".into()),
                        session_id: None,
                        handle: "sam".into(),
                        roles: vec![],
                        persona: None,
                        pane: None,
                        machine: "m1".into(),
                        author: None,
                        commit: None,
                    },
                    base_version: "deliver".into(),
                    idempotency_key: "deliver-stage".into(),
                    at: "2026-12-10T00:00:00Z".into(),
                    claim_epoch: None,
                },
            }))
            .unwrap();
    }

    /// The row's status set through the door, as a person on this host sets it.
    fn set_status(scene: &Scene, status: &str) {
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    status: Some(status.to_owned()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
    }

    /// A scene whose one row has been added and landed once, so its file is the last render.
    fn rendered_row(label: &str) -> Scene {
        let scene = Scene::new(label);
        scene.add_row();
        scene.land(&[]).unwrap();
        scene
    }

    #[test]
    fn a_write_made_while_the_checkpoint_lands_is_not_replaced_by_the_imported_file_value() {
        let scene = Scene::new("write-while-landing");
        scene.add_row();
        scene.land(&[]).unwrap();
        let file = fs::read_to_string(scene.main.join(PATH)).unwrap();
        fs::write(
            scene.main.join(PATH),
            file.replacen("\n---\n", "\nwaitingOn: the file\n---\n", 1),
        )
        .unwrap();
        let other = || {
            scene.with_door(|door, _| {
                door.set(
                    ID,
                    &SetItem {
                        waiting_on: Some("another session".into()),
                        ..SetItem::default()
                    },
                    &WriteOpts::default(),
                )
                .unwrap();
            });
        };
        let why = scene
            .land_closing_between(&[PATH], &[], &other)
            .unwrap_err();
        assert!(
            why.contains("changed while the checkpoint was landing"),
            "{why}"
        );
        let waiting = || {
            scene.with_door(|door, _| {
                door.view().unwrap().items[ID]
                    .waiting_on
                    .clone()
                    .unwrap_or_default()
            })
        };
        assert_eq!(waiting(), "another session");
        // No render was recorded, so the next checkpoint judges the landed file against the store: both sides moved.
        // It names the file instead of taking either side; this row has no plan to file the question under.
        let again = scene.land(&[PATH]).unwrap_err();
        assert!(again.starts_with("land-question-ref-missing"), "{again}");
        assert_eq!(waiting(), "another session");
    }

    #[test]
    fn checkpoint_load_renders_a_new_row_from_the_store_and_carries_it() {
        let scene = Scene::new("new-row");
        scene.add_row();
        let answer = scene.land(&[]).unwrap();
        assert!(answer.files.iter().any(|f| f.path == PATH), "{answer:?}");
        let text = scene.read(PATH);
        assert!(text.contains("status: backlog"), "{text}");
        assert!(text.contains("# Why\n\nbecause"), "prose is kept: {text}");
        assert_eq!(answer.rendered.len(), 1);
        assert_eq!(answer.rendered[0].target, ID);
        // The ledger now holds it: a second checkpoint with nothing changed writes no item file.
        let again = scene.land(&[PATH]).unwrap();
        assert!(again.files.iter().all(|f| f.path != PATH), "{again:?}");
        assert!(again.rendered.is_empty());
    }

    #[test]
    fn reverse_load_imports_valid_edit_with_the_commit_writer() {
        let scene = rendered_row("import");
        let edited = scene
            .read(PATH)
            .replace("title: A row", "title: A better row");
        scene.write(PATH, &edited);
        scene.land(&[PATH]).unwrap();
        assert_eq!(scene.item().title, "A better row");
        assert!(scene.asked.borrow().is_empty());
        // The event is attributed to the commit's writer (the request's), not to the landing process.
        let events = scene.log.0.lock().unwrap();
        let last = &events.last().unwrap().1;
        assert_eq!(last.envelope().writer.handle, "fixture");
        drop(events);
        assert!(scene.read(PATH).contains("title: A better row"));
    }

    #[test]
    fn reverse_load_refuses_invalid_edit() {
        let scene = rendered_row("refuse");
        let edited = scene
            .read(PATH)
            .lines()
            .filter(|l| !l.starts_with("title:"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        scene.write(PATH, &edited);
        let events = scene.log.0.lock().unwrap().len();
        let refusal = scene.land(&[PATH]).unwrap_err();
        assert!(
            refusal.starts_with("land-reverse-load-refused"),
            "{refusal}"
        );
        assert!(refusal.contains("title"), "{refusal}");
        assert_eq!(scene.item().title, "A row", "nothing was imported");
        assert_eq!(scene.log.0.lock().unwrap().len(), events);
    }

    #[test]
    fn reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value() {
        let scene = rendered_row("both-sides");
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("the store".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        // The file changed the same field after the render.
        let rendered = scene.read(PATH);
        let edited = rendered.replace("\n---\n", "\nwaitingOn: the file\n---\n");
        scene.write(PATH, &edited);
        // An item-only land has no plan or discussion to file the question under: it is refused by name, nothing asked.
        let refusal = scene.land(&[PATH]).unwrap_err();
        assert!(
            refusal.starts_with("land-question-ref-missing"),
            "{refusal}"
        );
        assert!(scene.asked.borrow().is_empty());
        // Landed with its plan, the question is filed under the plan's ref.
        scene
            .land(&[PATH, "plans/260101-0000-demo/plan.md"])
            .unwrap();
        assert_eq!(scene.asked.borrow()[0].reference, "plan:260101-0000-demo");
        assert_eq!(scene.asked.borrow().len(), 1, "one question");
        assert_eq!(scene.asked.borrow()[0].store_value, "the store");
        assert_eq!(scene.asked.borrow()[0].file_value, "the file");
        assert_eq!(scene.item().waiting_on.as_deref(), Some("the store"));
        assert!(scene.read(PATH).contains("waitingOn: the store"));
        // The same both-sides change met again (a retried land) is not asked twice.
        scene.write(PATH, &edited);
        scene.land(&[PATH]).unwrap();
        assert_eq!(scene.asked.borrow().len(), 1);
        let input = owner_question_input(&scene.asked.borrow()[0]);
        assert_eq!(input["parts"]["options"].as_array().unwrap().len(), 2);
        assert!(input["parts"]["default"].is_string());
        // The question names the caller's machine, and both options do so in `does`: a label copies the field's free
        // text, which may itself read as a command.
        let mut commands = scene.asked.borrow()[0].clone();
        assert_eq!(commands.machine_name, "fg-server2");
        commands.store_value = "run `cargo test`".into();
        commands.file_value = "run `cargo build`".into();
        let input = owner_question_input(&commands);
        assert_eq!(
            input["parts"]["options"][0]["does"],
            "Leaves the store's value on fg-server2; the next render writes it into the file."
        );
        assert_eq!(
            input["parts"]["options"][1]["does"],
            "Sets the store to the file's value: run `fgos backlog set` on fg-server2."
        );

        // Discussion ordinals count per discussion, never across all questions on this machine.
        let set_waiting = |text: &str, val: &str| {
            let without: Vec<&str> = text
                .lines()
                .filter(|l| !l.starts_with("waitingOn:"))
                .collect();
            format!("{}\n", without.join("\n"))
                .replace("\n---\n", &format!("\nwaitingOn: {val}\n---\n"))
        };
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store-q1".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let edited_q1 = set_waiting(&scene.read(PATH), "file-q1");
        scene.write(PATH, &edited_q1);
        scene
            .land(&[PATH, "plans/discussions/ds-1111111111-alpha/DISCUSSION.md"])
            .unwrap();
        assert_eq!(
            scene.asked.borrow().last().unwrap().reference,
            "discussion:ds-1111111111-alpha#Q1",
            "first question on alpha starts at #Q1 despite earlier plan question"
        );

        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store-q2".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let edited_q2 = set_waiting(&scene.read(PATH), "file-q2");
        scene.write(PATH, &edited_q2);
        scene
            .land(&[PATH, "plans/discussions/ds-1111111111-alpha/DISCUSSION.md"])
            .unwrap();
        assert_eq!(
            scene.asked.borrow().last().unwrap().reference,
            "discussion:ds-1111111111-alpha#Q2",
            "second question on alpha advances to #Q2"
        );

        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store-beta".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let edited_beta = set_waiting(&scene.read(PATH), "file-beta");
        scene.write(PATH, &edited_beta);
        scene
            .land(&[PATH, "plans/discussions/ds-2222222222-beta/DISCUSSION.md"])
            .unwrap();
        assert_eq!(
            scene.asked.borrow().last().unwrap().reference,
            "discussion:ds-2222222222-beta#Q1",
            "first question on beta starts at #Q1"
        );

        // A land of two plans files the question under the plan whose field conflicts, though it is listed second.
        let (first, second) = ("plans/aaa/plan.md", "plans/bbb/plan.md");
        for plan in [first, second] {
            scene.write(plan, "---\nstatus: draft\n---\n\n# Plan\n");
        }
        scene.land(&[first, second]).unwrap();
        scene.with_door(|door, _| {
            for plan in ["plan:aaa", "plan:bbb"] {
                door.set_artifact(plan, "ready", None, None, &WriteOpts::default())
                    .unwrap();
            }
        });
        scene.land(&[]).unwrap();
        let asked = scene.asked.borrow().len();
        scene.with_door(|door, _| {
            door.set_artifact("plan:bbb", "withdrawn", None, None, &WriteOpts::default())
                .unwrap();
        });
        let edited = scene.read(second).replace("status: ready", "status: draft");
        scene.write(second, &edited);
        scene.land(&[first, second]).unwrap();
        assert_eq!(scene.asked.borrow().len(), asked + 1);
        assert_eq!(scene.asked.borrow().last().unwrap().reference, "plan:bbb");
    }

    #[test]
    fn checkpoint_renders_changed_items() {
        let scene = rendered_row("changed");
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("a review".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        // The land names a plan file, not the item: the item changed in the store still renders.
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let answer = scene.land(&["plans/demo/plan.md"]).unwrap();
        let item = answer
            .files
            .iter()
            .find(|f| f.path == PATH)
            .expect("item rendered");
        assert!(
            String::from_utf8_lossy(item.bytes.as_ref().unwrap()).contains("waitingOn: a review")
        );
        assert_eq!(answer.rendered.iter().filter(|b| b.target == ID).count(), 1);
        assert_eq!(answer.rendered[0].sha.len(), 40);
    }

    #[test]
    fn a_plan_landed_as_draft_and_set_ready_through_the_door_checkpoints_with_no_owner_question() {
        let scene = rendered_row("draft-then-ready");
        let plan = "plans/demo/plan.md";
        scene.write(plan, "---\nstatus: draft\n---\n\n# Demo\n");
        // The file lands as `draft`: no checkpoint has rendered it, so the record holds no render and no import.
        scene.land(&[plan]).unwrap();
        scene.with_door(|door, _| {
            door.set_artifact("plan:demo", "ready", None, None, &WriteOpts::default())
                .unwrap();
        });
        scene.land(&[]).unwrap();
        assert!(scene.asked.borrow().is_empty(), "{:?}", scene.asked);
        assert!(scene.read(plan).contains("status: ready"));

        // A checkpointed plan still asks once when a hand edit and a store write meet on the same field.
        let text = scene.read(plan);
        scene.with_door(|door, _| {
            door.set_artifact("plan:demo", "withdrawn", None, None, &WriteOpts::default())
                .unwrap();
        });
        scene.write(plan, &text.replace("status: ready", "status: draft"));
        scene.land(&[plan]).unwrap();
        assert_eq!(scene.asked.borrow().len(), 1, "{:?}", scene.asked);
        assert_eq!(scene.asked.borrow()[0].reference, "plan:demo");
        assert!(scene.read(plan).contains("status: withdrawn"));
    }

    #[test]
    fn a_landed_file_cannot_move_a_plan_to_ready_or_a_discussion_to_settled_and_is_put_back() {
        let scene = rendered_row("unapproved-landing");
        let plan = "plans/demo/plan.md";
        let discussion = "plans/discussions/ds-aaaaaaaaaa-topic/DISCUSSION.md";
        scene.write(plan, "---\nstatus: draft\n---\n\n# Demo\n");
        scene.write(discussion, "---\nstatus: open\n---\n\n# Topic\n");
        scene.with_door(|door, _| {
            for (address, status) in [("plan:demo", "draft"), ("discussion:ds-aaaaaaaaaa", "open")]
            {
                door.set_artifact(address, status, None, None, &WriteOpts::default())
                    .unwrap();
            }
        });
        scene.land(&[plan, discussion]).unwrap();
        let events = || scene.log.read_since(0).unwrap().len();
        let before = events();

        for (path, was, now) in [(plan, "draft", "ready"), (discussion, "open", "settled")] {
            let text = scene.read(path);
            scene.write(
                path,
                &text.replace(&format!("status: {was}"), &format!("status: {now}")),
            );
        }
        let answer = scene.land(&[plan, discussion]).unwrap();

        assert_eq!(events(), before, "nothing reaches the record");
        assert!(scene.read(plan).contains("status: draft"));
        assert!(scene.read(discussion).contains("status: open"));
        assert_eq!(answer.notes.len(), 2, "{:?}", answer.notes);
        for address in ["plan:demo", "discussion:ds-aaaaaaaaaa"] {
            assert!(
                answer
                    .notes
                    .iter()
                    .any(|n| n.contains(&format!("fgos backlog set {address} --status"))),
                "{:?}",
                answer.notes
            );
        }
    }

    #[test]
    fn checkpoint_renders_artifact_facts() {
        let scene = rendered_row("artifact");
        let plan = "---\nstatus: draft\n---\n\n# Demo\n\n| ID | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n";
        scene.write("plans/demo/plan.md", plan);
        scene.with_door(|door, _| {
            door.set_artifact("plan:demo", "ready", None, None, &WriteOpts::default())
                .unwrap();
            door.set_artifact(
                "plan:demo#phase-01",
                "done",
                None,
                None,
                &WriteOpts::default(),
            )
            .unwrap();
        });
        scene.land(&["plans/demo/plan.md"]).unwrap();
        let text = scene.read("plans/demo/plan.md");
        assert!(text.contains("status: ready"), "{text}");
        assert!(
            text.contains("| 01 | one | - | src/** | 1 | done |"),
            "{text}"
        );
        // A hand edit of the rendered status is imported like any frontmatter edit.
        scene.write(
            "plans/demo/plan.md",
            &text.replace("status: ready", "status: done"),
        );
        scene.land(&["plans/demo/plan.md"]).unwrap();
        let status =
            scene.with_door(|door, _| door.view().unwrap().artifacts["plan:demo"].status.clone());
        assert_eq!(status.as_deref(), Some("done"));
    }

    #[test]
    fn a_plan_turning_done_closes_the_cited_items_it_knows_through_the_store() {
        let scene = rendered_row("close");
        // An item not yet delivered is refused by the status table, with its code, and nothing is written.
        let ask = |rows: &[&str]| {
            vec![PlanRows {
                plan: "demo".to_owned(),
                rows: rows.iter().map(|id| id.to_string()).collect(),
            }]
        };
        // A backlog row is accepted: a done plan closes it.
        let accepted = scene
            .with_door(|_, env| checkpoint_close_items(env, &StoreSnapshot::default(), &ask(&[ID])))
            .unwrap();
        assert!(accepted[0].refused.is_none(), "{accepted:?}");
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        let snapshot = StoreSnapshot::default();
        let refused = scene
            .with_door(|_, env| checkpoint_close_items(env, &snapshot, &ask(&[ID])))
            .unwrap();
        let refusal = refused[0]
            .refused
            .as_ref()
            .expect("the table refuses the row");
        assert_eq!(refusal.row, ID);
        assert_eq!(refusal.refusal.code, "transition-not-allowed");
        set_status(&scene, "todo");
        deliver(&scene);
        let answered = scene
            .with_door(|_, env| {
                checkpoint_close_items(env, &StoreSnapshot::default(), &ask(&[ID, "p-zzzzzzzzzz"]))
            })
            .unwrap();
        assert_eq!(answered.len(), 1);
        assert_eq!(answered[0].unknown, vec!["p-zzzzzzzzzz".to_owned()]);
        assert!(answered[0].refused.is_none());
        assert_eq!(
            scene.item().status,
            "delivered",
            "the query writes nothing: the close waits for the publish"
        );
        // The checkpoint renders the new status into the file (a closed item's file then sits in the archive), and
        // the store is written once the land is published.
        let events = scene.log.0.lock().unwrap().len();
        scene.land_closing(&[], &[ID.to_owned()]).unwrap();
        assert_eq!(scene.item().status, "done");
        assert!(scene
            .read("plans/backlog-archive/p-aaaaaaaaaa-a-row.md")
            .contains("status: done"));
        // Already closed: nothing more is written.
        let events_after = scene.log.0.lock().unwrap().len();
        assert!(events_after > events);
        scene
            .with_door(|_, env| checkpoint_close_items(env, &StoreSnapshot::default(), &ask(&[ID])))
            .unwrap();
        assert_eq!(scene.log.0.lock().unwrap().len(), events_after);
    }

    const DONE_DEMO: &str = "---\nstatus: done\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n";
    const ARCHIVED: &str = "plans/backlog-archive/p-aaaaaaaaaa-a-row.md";

    #[test]
    fn a_close_that_fails_after_the_publish_is_recovered_by_the_next_land() {
        let scene = rendered_row("close-recovers");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        let failed = scene
            .land_closing_between(&[], &[ID.to_owned()], &|| scene.log.refuse_appends(true))
            .unwrap_err();
        scene.log.refuse_appends(false);
        assert!(failed.contains(&format!("close {ID}")), "{failed}");
        assert_eq!(scene.item().status, "backlog", "the store write failed");
        let ledger = RenderLedger::read(&scene.main).unwrap();
        assert_ne!(
            ledger.renders[ID].path, ARCHIVED,
            "a row whose close failed keeps no record of the render that said done: {:?}",
            ledger.renders[ID]
        );
        // What the failed land published is the tip the next land reads against.
        scene.committed.borrow_mut().remove(PATH);
        scene
            .committed
            .borrow_mut()
            .insert(ARCHIVED.to_owned(), scene.read(ARCHIVED));
        scene.land(&[ARCHIVED]).unwrap();
        assert_eq!(scene.item().status, "done");
    }

    /// What a land that failed in its settle published is the tip the next land reads against: the archived file.
    fn adopt_archived_as_tip(scene: &Scene) {
        scene.committed.borrow_mut().remove(PATH);
        scene
            .committed
            .borrow_mut()
            .insert(ARCHIVED.to_owned(), scene.read(ARCHIVED));
    }

    #[test]
    fn a_row_blocked_between_load_and_settle_keeps_its_value_and_never_stops_a_later_land() {
        let scene = rendered_row("blocked-between-load-and-settle");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        let failed = scene
            .land_closing_between(&[], &[ID.to_owned()], &|| {
                set_status(&scene, "todo");
                set_status(&scene, "blocked");
            })
            .unwrap_err();
        assert!(failed.contains(&format!("close {ID}")), "{failed}");
        assert_eq!(scene.item().status, "blocked");
        adopt_archived_as_tip(&scene);
        // The row's file says done and the table has no way from blocked to done: the next land, whatever it commits,
        // keeps the store's value and names the plan and the row.
        let answer = scene
            .land(&[])
            .expect("a row nobody can close does not stop an unrelated land");
        assert!(
            answer
                .notes
                .iter()
                .any(|note| note.contains("demo") && note.contains(ID)),
            "{:?}",
            answer.notes
        );
        assert_eq!(scene.item().status, "blocked");
        assert!(scene.asked.borrow().is_empty());
        assert!(
            scene.read(ARCHIVED).contains("status: blocked"),
            "the row's file is rendered back from the store: {}",
            scene.read(ARCHIVED)
        );
        scene
            .land(&[])
            .expect("a further unrelated land also succeeds");
        assert_eq!(scene.item().status, "blocked");
        assert!(scene.asked.borrow().is_empty(), "nothing was asked");
    }

    #[test]
    fn a_row_set_todo_after_the_last_render_is_closed_by_the_recovery_of_a_failed_close() {
        let scene = rendered_row("todo-then-failed-close");
        set_status(&scene, "todo");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        scene
            .land_closing_between(&[], &[ID.to_owned()], &|| scene.log.refuse_appends(true))
            .unwrap_err();
        scene.log.refuse_appends(false);
        assert_eq!(scene.item().status, "todo", "the store write failed");
        adopt_archived_as_tip(&scene);
        scene.land(&[ARCHIVED]).unwrap();
        assert_eq!(scene.item().status, "done");
        assert!(
            scene.asked.borrow().is_empty(),
            "done is final: no owner is asked: {:?}",
            scene.asked.borrow()
        );
    }

    #[test]
    fn a_row_set_todo_is_closed_by_the_recovery_of_a_failed_close_when_the_render_ledger_is_empty()
    {
        let scene = rendered_row("todo-then-failed-close-no-ledger");
        set_status(&scene, "todo");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        scene
            .land_closing_between(&[], &[ID.to_owned()], &|| scene.log.refuse_appends(true))
            .unwrap_err();
        scene.log.refuse_appends(false);
        adopt_archived_as_tip(&scene);
        fs::remove_file(scene.main.join(".fgos/cache/work-render.json")).unwrap();
        scene.land(&[ARCHIVED]).unwrap();
        assert_eq!(scene.item().status, "done");
        assert!(
            scene.asked.borrow().is_empty(),
            "done is final: no owner is asked: {:?}",
            scene.asked.borrow()
        );
    }

    #[test]
    fn a_row_that_stops_closing_after_the_land_asked_is_answered_with_its_plan_and_row_and_writes_nothing(
    ) {
        let scene = rendered_row("row-changed-after-ask");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        let answer = scene
            .land_closing(&[], &[ID.to_owned()])
            .expect("the load answers instead of refusing: the land decides");
        let unclosed = answer
            .unclosed
            .as_ref()
            .expect("the row the table will not close");
        assert_eq!(unclosed.plan, "demo");
        assert_eq!(unclosed.row, ID);
        assert_eq!(unclosed.code, "transition-not-allowed");
        assert!(
            answer.files.is_empty()
                && answer.rendered.is_empty()
                && answer.after_publish.is_empty()
                && answer.notes.is_empty(),
            "an answer that names an unclosed row carries no writes: {answer:?}"
        );
        assert_eq!(scene.item().status, "blocked");
    }

    #[test]
    fn a_plan_the_land_judged_closes_a_row_whose_file_says_done_though_its_own_file_says_running() {
        let scene = rendered_row("judged-plan-closes");
        scene.write(
            "plans/demo/plan.md",
            "---\nstatus: running\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n",
        );
        scene.write(
            PATH,
            &scene.read(PATH).replace("status: backlog", "status: done"),
        );
        let pending = scene.pending.list().unwrap();
        let committing = vec![PATH.to_owned()];
        let caller = fixture_caller();
        let tip = scene.committed.borrow().clone();
        let load = |judged: &[String]| {
            let base = |path: &str| Ok(tip.get(path).cloned());
            scene.with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &committing,
                        pending: &pending,
                        closing: &[],
                        judged,
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
        };
        let refused = load(&[]).expect("one refused file is skipped, not the checkpoint");
        assert_eq!(
            refused
                .skipped
                .iter()
                .map(|s| (s.path.as_str(), s.code.as_str()))
                .collect::<Vec<_>>(),
            vec![(PATH, "land-reverse-load-refused")],
            "no plan the checkpoint judged and none done: the hand-set done is skipped"
        );
        assert!(
            refused.files.iter().all(|f| f.path != PATH) && refused.after_publish.is_empty(),
            "a skipped file is neither rendered nor imported: {refused:?}"
        );
        let answer = load(&["demo".to_owned()]).expect("the judged plan closes the row");
        assert!(
            answer
                .after_publish
                .iter()
                .any(|write| write.contains("SetStatus") && write.contains("demo")),
            "{:?}",
            answer.after_publish
        );
    }

    #[test]
    fn a_hand_set_done_on_a_blocked_row_is_answered_unclosed_with_its_judged_plan_and_writes_nothing(
    ) {
        let scene = rendered_row("judged-plan-hand-set-done-blocked");
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        scene.write(
            "plans/demo/plan.md",
            "---\nstatus: running\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n",
        );
        scene.write(
            PATH,
            &scene.read(PATH).replace("status: backlog", "status: done"),
        );
        let pending = scene.pending.list().unwrap();
        let committing = vec![PATH.to_owned(), "plans/demo/plan.md".to_owned()];
        let caller = fixture_caller();
        let tip = scene.committed.borrow().clone();
        let base = |path: &str| Ok(tip.get(path).cloned());
        let judged = vec!["demo".to_owned()];
        let answer = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &committing,
                        pending: &pending,
                        closing: &[],
                        judged: &judged,
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .expect("the load answers; the land decides");
        let unclosed = answer
            .unclosed
            .as_ref()
            .expect("the table has no way from blocked to done");
        assert_eq!(unclosed.plan, "demo");
        assert_eq!(unclosed.row, ID);
        assert_eq!(unclosed.code, "transition-not-allowed");
        assert!(
            answer.files.is_empty() && answer.after_publish.is_empty(),
            "{answer:?}"
        );
        assert_eq!(scene.item().status, "blocked");
    }

    #[test]
    fn a_judged_plan_answers_for_a_blocked_row_before_a_plan_already_done_at_the_tip_that_sorts_first(
    ) {
        let scene = rendered_row("judged-plan-before-tip-done");
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        scene.write(
            "plans/demo/plan.md",
            "---\nstatus: running\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n",
        );
        scene
            .committed
            .borrow_mut()
            .insert("plans/aaa-first/plan.md".to_owned(), DONE_DEMO.to_owned());
        scene.write("plans/aaa-first/plan.md", DONE_DEMO);
        scene.write(
            PATH,
            &scene.read(PATH).replace("status: backlog", "status: done"),
        );
        let pending = scene.pending.list().unwrap();
        let committing = vec![PATH.to_owned(), "plans/demo/plan.md".to_owned()];
        let caller = fixture_caller();
        let tip = scene.committed.borrow().clone();
        let base = |path: &str| Ok(tip.get(path).cloned());
        let load = |judged: &[String]| {
            scene.with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &committing,
                        pending: &pending,
                        closing: &[],
                        judged,
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
        };
        let answer = load(&["demo".to_owned()]).expect("the load answers; the land decides");
        let unclosed = answer
            .unclosed
            .as_ref()
            .expect("the judged plan cannot close a blocked row");
        assert_eq!(unclosed.plan, "demo");
        assert_eq!(unclosed.row, ID);
        assert_eq!(scene.item().status, "blocked");
        let kept = load(&[]).expect("with no judged plan the store keeps its value");
        assert!(kept.unclosed.is_none(), "{kept:?}");
        assert!(
            kept.notes.iter().any(|note| note.contains("aaa-first")),
            "the note names the plan done at the tip: {:?}",
            kept.notes
        );
        assert_eq!(scene.item().status, "blocked");
    }

    #[test]
    fn a_left_over_done_in_a_plan_file_nobody_judged_is_neither_rendered_nor_shown_in_the_index() {
        let scene = rendered_row("left-over-done");
        let plan = "plans/demo/plan.md";
        let ready = format!(
            "---\nstatus: ready\nsource:\n  - {ID}\n---\n\n# Demo\n\n| ID | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n"
        );
        scene
            .committed
            .borrow_mut()
            .insert(plan.to_owned(), ready.clone());
        // The ready plan was landed and rendered: this machine's record holds the render, and so does the tip.
        let position = scene.with_door(|_, env| env.door.log.read_since(0).unwrap().len() as u64);
        RenderLedger::record(
            &scene.main,
            &[super::backlog_host::RenderedBlob {
                target: "plan:demo".to_owned(),
                path: plan.to_owned(),
                sha: fgos_work_item::render::blob_sha(&ready),
                text: ready.clone(),
                version: "v0".to_owned(),
                position,
            }],
        )
        .unwrap();
        // The checkout's file says `done`, which no land committed or judged; the store holds only a phase fact.
        // The reverse load compares the tip's file with the last render, never the checkout's file: the hand-made
        // `done` is not imported, not refused, and the target never reads it.
        scene.write(plan, &ready.replace("status: ready", "status: done"));
        scene.with_door(|door, _| {
            door.set_artifact(
                "plan:demo#phase-01",
                "done",
                None,
                None,
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let answer = scene.land(&[]).unwrap();
        assert!(
            answer.files.iter().all(|f| f.path != plan),
            "a plan nobody judged is not written: {:?}",
            answer.files
        );
        assert!(
            answer.rendered.iter().all(|b| b.target != "plan:demo"),
            "and its render record is left alone"
        );
        let index = answer
            .files
            .iter()
            .find(|f| f.path == "plans/backlog.md")
            .expect("the index is rendered from the store");
        let index = String::from_utf8(index.bytes.clone().unwrap()).unwrap();
        assert!(
            index.contains("[demo](demo/plan.md) (ready)"),
            "the index names the plan by the target tip's status: {index}"
        );
    }

    #[test]
    fn a_done_plan_whose_file_is_the_render_this_machine_recorded_is_not_answered_but_one_without_a_record_is(
    ) {
        let scene = Scene::new("done-plans-answered");
        let plan = "plans/demo/plan.md";
        let done = "---\nstatus: done\n---\n\n# Demo\n";
        scene.write(plan, done);
        scene.with_door(|door, _| {
            door.set_artifact("plan:demo", "done", None, None, &WriteOpts::default())
                .unwrap();
        });
        let answered = |scene: &Scene| {
            scene.with_door(|_, env| {
                super::backlog_checkpoint::checkpoint_done_plans(
                    env,
                    &StoreSnapshot::default(),
                    &scene.main,
                )
                .unwrap()
            })
        };
        assert_eq!(
            answered(&scene),
            vec!["demo".to_owned()],
            "a done file with no matching record is answered"
        );
        RenderLedger::record(
            &scene.main,
            &[super::backlog_host::RenderedBlob {
                target: "plan:demo".to_owned(),
                path: plan.to_owned(),
                sha: fgos_work_item::render::blob_sha(done),
                text: done.to_owned(),
                version: "v0".to_owned(),
                position: 0,
            }],
        )
        .unwrap();
        assert!(
            answered(&scene).is_empty(),
            "a done file equal to the recorded render was published"
        );
        scene.write(plan, &format!("{done}\nedited after the render\n"));
        assert_eq!(answered(&scene), vec!["demo".to_owned()]);
    }

    #[test]
    fn a_store_that_is_behind_imports_done_for_a_row_a_done_plan_closed_and_refuses_a_hand_set_done(
    ) {
        let scene = rendered_row("store-behind");
        let by_hand = scene.read(PATH).replace("status: backlog", "status: done");
        scene.write(PATH, &by_hand);
        let refusal = scene.land(&[PATH]).unwrap_err();
        assert!(
            refusal.starts_with("land-reverse-load-refused"),
            "no plan closed the row: {refusal}"
        );
        assert_eq!(scene.item().status, "backlog");
        // A `done` in a plan file nobody committed is no evidence either.
        scene.write("plans/demo/plan.md", DONE_DEMO);
        let dirty = scene.land(&[PATH]).unwrap_err();
        assert!(
            dirty.starts_with("land-reverse-load-refused"),
            "a done plan.md that is not at the target tip closed nothing: {dirty}"
        );
        assert_eq!(scene.item().status, "backlog");
        // The plan that finished it is on the target tip: the same file is now an import, with the plan as the reason.
        scene
            .committed
            .borrow_mut()
            .insert("plans/demo/plan.md".to_owned(), DONE_DEMO.to_owned());
        scene.land(&[PATH]).unwrap();
        assert_eq!(scene.item().status, "done");
        let reason = scene
            .log
            .0
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find_map(|(_, e)| match e {
                Event::StatusSet(s) => s.reason.clone(),
                _ => None,
            });
        assert!(
            reason.is_some_and(|r| r.contains("plan:demo")),
            "the reason names the plan"
        );
    }

    #[test]
    fn a_plan_the_store_calls_done_keeps_its_file_and_render_record_unless_the_land_judged_it() {
        let scene = Scene::new("withheld-plan");
        let plan = "plans/demo/plan.md";
        scene.write(plan, "---\nstatus: ready\n---\n\n# Demo\n");
        let set_status = |status: &str| {
            scene.with_door(|door, _| {
                door.set_artifact("plan:demo", status, None, None, &WriteOpts::default())
                    .unwrap();
            });
        };
        set_status("ready");
        // This land renders `ready` and records it, as the land that first publishes the plan does.
        scene.land(&[plan]).unwrap();
        // The store moves on to `done` after the land asked and before this load.
        set_status("done");
        let pending = scene.pending.list().unwrap();
        let committing = vec![plan.to_owned()];
        let caller = fixture_caller();
        let load = |judged: &[String], tip: &std::collections::BTreeMap<String, String>| {
            let base = |path: &str| Ok(tip.get(path).cloned());
            scene
                .with_door(|_, env| {
                    load_of(
                        env,
                        &CheckpointRequest {
                            root: &scene.main,
                            committing: &committing,
                            pending: &pending,
                            closing: &[],
                            judged,
                            caller: &caller,
                            base: &base,
                            created: &|_: &str| Ok(None),
                            reverse_only: false,
                        },
                    )
                })
                .unwrap()
        };
        let tip = scene.committed.borrow().clone();
        let unjudged = load(&[], &tip);
        assert!(
            unjudged.files.iter().all(|f| f.path != plan),
            "a plan nobody judged is not written: {:?}",
            unjudged.files
        );
        assert!(
            unjudged.rendered.iter().all(|b| b.target != "plan:demo"),
            "and its render record is left alone"
        );
        let judged = load(&["demo".to_owned()], &tip);
        let written = judged
            .files
            .iter()
            .find(|f| f.path == plan)
            .expect("a judged plan is rendered");
        assert!(String::from_utf8(written.bytes.clone().unwrap())
            .unwrap()
            .contains("status: done"));
        assert!(judged.rendered.iter().any(|b| b.target == "plan:demo"));
        // A target tip that already says done is rendered whatever this land judged.
        let mut done_tip = tip;
        done_tip.insert(
            plan.to_owned(),
            "---\nstatus: done\n---\n\n# Demo\n".to_owned(),
        );
        let on_tip = load(&[], &done_tip);
        assert!(on_tip.files.iter().any(|f| f.path == plan));
    }

    #[test]
    fn a_closed_item_moves_to_the_archive_with_the_land() {
        let scene = rendered_row("archive");
        deliver(&scene);
        let answer = scene.land_closing(&[], &[ID.to_owned()]).unwrap();
        let archived = "plans/backlog-archive/p-aaaaaaaaaa-a-row.md";
        assert!(answer
            .files
            .iter()
            .any(|f| f.path == PATH && f.bytes.is_none()));
        assert!(answer
            .files
            .iter()
            .any(|f| f.path == archived && f.bytes.is_some()));
        assert!(!scene.main.join(PATH).exists());
        assert!(scene.read(archived).contains("status: done"));
        // The index links the archived file, rendered from the store.
        let index = scene.read("plans/backlog.md");
        assert!(
            index.contains("(backlog-archive/p-aaaaaaaaaa-a-row.md)"),
            "{index}"
        );
        let _ = PendingFile {
            path: String::new(),
            bytes: Vec::new(),
        };
    }

    /// The load over `committing` with the scene's committed files as the tip, written nowhere.
    fn load_over(scene: &Scene, committing: &[String]) -> Checkpoint {
        let committed = scene.committed.borrow().clone();
        let base = |p: &str| Ok(committed.get(p).cloned());
        let caller = fixture_caller();
        scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing,
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap()
    }

    #[test]
    fn a_row_closed_on_another_machine_moves_to_the_archive_once() {
        // Why no existing test owns it: the archive move was only proven for a row this machine rendered. A row closed
        // on another machine reaches this one with no ledger entry and its file still open; its stale status read as a
        // refused hand edit from `wontfix`, the file was skipped and the archive copy written beside it (duplicate id).
        let scene = rendered_row("closed-elsewhere");
        set_status(&scene, "wontfix");
        fs::remove_file(scene.main.join(".fgos/cache/work-render.json")).unwrap();
        let answer = scene.land(&[]).unwrap();
        assert!(answer.skipped.is_empty(), "{:?}", answer.skipped);
        assert!(answer
            .files
            .iter()
            .any(|f| f.path == PATH && f.bytes.is_none()));
        assert!(!scene.main.join(PATH).exists());
        assert!(scene.read(ARCHIVED).contains("status: wontfix"));
        assert_eq!(scene.item().status, "wontfix", "the store keeps its value");
        assert!(scene.asked.borrow().is_empty(), "nothing was asked");
    }

    #[test]
    fn a_skipped_file_of_a_closed_row_is_not_moved_to_the_archive() {
        // Why no existing test owns it: a skip kept the open file but the archive move still wrote its twin.
        let scene = rendered_row("skipped-not-moved");
        set_status(&scene, "wontfix");
        let edited = scene
            .read(PATH)
            .lines()
            .filter(|l| !l.starts_with("title:"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        scene.write(PATH, &edited);
        let answer = load_over(&scene, &[PATH.to_owned()]);
        assert!(
            answer.skipped.iter().any(|s| s.path == PATH),
            "{:?}",
            answer.skipped
        );
        assert!(
            answer
                .files
                .iter()
                .all(|f| f.path != PATH && f.path != ARCHIVED),
            "{:?}",
            answer.files.iter().map(|f| &f.path).collect::<Vec<_>>()
        );
    }

    #[test]
    fn empty_ledger_classifies_hand_edit_already_on_tip_instead_of_overwriting_it() {
        let scene = rendered_row("empty-ledger-tip");
        let ledger_path = scene.main.join(".fgos/cache/work-render.json");
        let tip_text = scene
            .read(PATH)
            .replace("title: A row", "title: Hand edit on tip");
        scene.write(PATH, &tip_text);
        fs::remove_file(&ledger_path).unwrap();

        // Landing a plan (not PATH itself) with an empty ledger must classify PATH on the tip and import it.
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let tip_copy = tip_text.clone();
        let base = |p: &str| {
            if p == PATH {
                Ok(Some(tip_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let caller = fixture_caller();
        let answer = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        widens: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                    &scene.log.read_since(0).unwrap(),
                    &no_hold,
                )
            })
            .unwrap();
        assert_eq!(
            scene.item().title,
            "Hand edit on tip",
            "valid tip hand edit is imported, never overwritten"
        );

        // An invalid edit already on the tip with an empty ledger is skipped, never overwritten.
        fs::remove_file(&ledger_path).unwrap();
        let invalid_tip = tip_text
            .lines()
            .filter(|l| !l.starts_with("title:"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        scene.write(PATH, &invalid_tip);
        let invalid_copy = invalid_tip.clone();
        let base_invalid = |p: &str| {
            if p == PATH {
                Ok(Some(invalid_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let refused = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_invalid,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .expect("an invalid file is skipped, the checkpoint goes on");
        assert_eq!(
            refused
                .skipped
                .iter()
                .map(|s| (s.path.as_str(), s.code.as_str()))
                .collect::<Vec<_>>(),
            vec![(PATH, "land-reverse-load-refused")]
        );
        assert!(
            refused.files.iter().all(|f| f.path != PATH) && refused.rendered.is_empty(),
            "the invalid file is never overwritten: {refused:?}"
        );
        assert_eq!(scene.read(PATH), invalid_tip);

        // Both-sides change already on the tip with an empty ledger asks once and keeps the store's value.
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store val".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let both_tip = tip_text.replace("\n---\n", "\nwaitingOn: tip val\n---\n");
        scene.write(PATH, &both_tip);
        let both_copy = both_tip.clone();
        let base_both = |p: &str| {
            if p == PATH {
                Ok(Some(both_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let answer = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into(), "plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_both,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        widens: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                    &scene.log.read_since(0).unwrap(),
                    &no_hold,
                )
            })
            .unwrap();
        assert_eq!(scene.asked.borrow().len(), 1);
        assert_eq!(scene.item().waiting_on.as_deref(), Some("store val"));

        // Empty ledger + unrendered store write (`waitingOn: store val` vs tip without `waitingOn`) alongside a
        // valid hand edit on `title`: imports `title` without reverting `waitingOn` or filing a false question.
        fs::remove_file(&ledger_path).unwrap();
        let mixed_tip = tip_text.clone();
        let mixed_commit = tip_text.replace("title: Hand edit on tip", "title: Mixed edit");
        scene.write(PATH, &mixed_commit);
        let mixed_base = |p: &str| {
            if p == PATH {
                Ok(Some(mixed_tip.clone()))
            } else {
                Ok(None)
            }
        };
        let answer = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &mixed_base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        widens: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                    &scene.log.read_since(0).unwrap(),
                    &no_hold,
                )
            })
            .unwrap();
        assert_eq!(
            scene.asked.borrow().len(),
            1,
            "no false question on unrendered tip field"
        );
        assert_eq!(scene.item().title, "Mixed edit");
        assert_eq!(
            scene.item().waiting_on.as_deref(),
            Some("store val"),
            "importing title must not revert unrendered waitingOn"
        );
    }

    #[test]
    fn failed_settle_with_empty_ledger_does_not_lose_the_import_on_the_next_land() {
        let scene = rendered_row("failed-settle");
        let ledger_path = scene.main.join(".fgos/cache/work-render.json");
        fs::remove_file(&ledger_path).unwrap();
        let original_tip = scene.read(PATH);
        let edited = original_tip.replace("title: A row", "title: Deferred import");
        scene.write(PATH, &edited);

        // Land 1: loads the import into `after_publish`, pushes `edited` to tip, then settle fails (not called).
        let orig_copy = original_tip.clone();
        let base_1 = |p: &str| {
            if p == PATH {
                Ok(Some(orig_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let caller = fixture_caller();
        let land_1 = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_1,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap();
        assert!(!land_1.after_publish.is_empty());
        assert_eq!(scene.item().title, "A row", "nothing written before settle");
        assert!(!ledger_path.exists(), "no ledger entry recorded");

        // Land 2: tip already holds `edited`, ledger is still empty. Next land must still import it.
        let edited_copy = edited.clone();
        let base_2 = |p: &str| {
            if p == PATH {
                Ok(Some(edited_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let land_2 = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_2,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        widens: &[],
                        rendered: &land_2.rendered,
                        after_publish: &land_2.after_publish,
                    },
                    &scene.log.read_since(0).unwrap(),
                    &no_hold,
                )
            })
            .unwrap();
        assert_eq!(
            scene.item().title,
            "Deferred import",
            "deferred import must not be lost after a failed settle"
        );
    }

    #[test]
    fn checkpoint_load_makes_zero_tip_reads_for_unchanged_ledgered_items() {
        let scene = Scene::new("zero-tip-reads");
        const COUNT: usize = 25;
        let mut item_paths = Vec::with_capacity(COUNT);
        for i in 0..COUNT {
            let id = format!("p-item{:06}", i);
            let path = format!("plans/backlog/{id}-row-{i}.md");
            scene.with_door(|door, _| {
                door.add(
                    &NewRow {
                        id: id.clone(),
                        title: format!("Row {i}"),
                        priority: "P2".into(),
                        area: "supervision".into(),
                        domain: "coding".into(),
                        work_type: "task".into(),
                        path: path.clone(),
                        prose: format!("---\nid: {id}\ntitle: Row {i}\n---\n\n# Why\n\nbecause\n"),
                        discovered_from: None,
                        value: None,
                    },
                    &WriteOpts::default(),
                )
                .unwrap();
            });
            item_paths.push(path);
        }
        // Populate the ledger for all 25 items via an initial land.
        scene.land(&[]).unwrap();
        assert_eq!(
            super::backlog_checkpoint::RenderLedger::read(&scene.main)
                .unwrap()
                .renders
                .len(),
            COUNT
        );

        // Land a plan file without touching any of the 25 item files: `base` must not be called
        // for any unchanged ledgered item file.
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let base_calls: RefCell<Vec<String>> = RefCell::default();
        let committed = scene.committed.borrow().clone();
        let base = |path: &str| {
            base_calls.borrow_mut().push(path.to_owned());
            Ok(committed.get(path).cloned())
        };
        let caller = fixture_caller();
        let answer = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap();
        assert!(answer.files.iter().all(|f| !item_paths.contains(&f.path)));
        let calls = base_calls.borrow();
        let item_base_reads: Vec<_> = calls
            .iter()
            .filter(|p| p.starts_with("plans/backlog/"))
            .collect();
        assert!(
            item_base_reads.is_empty(),
            "unchanged ledgered items must cause zero tip reads; got {item_base_reads:?}"
        );
    }

    #[test]
    fn checkpoint_load_refuses_non_not_found_io_errors() {
        let scene = rendered_row("io-error");
        // Put non-UTF-8 bytes into an unrelated backlog item file so `read_to_string` fails with InvalidData.
        let broken = scene.main.join("plans/backlog/p-brokenaaaa-bad.md");
        fs::write(&broken, [0xff, 0xfe, 0x00]).unwrap();
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let base = |_: &str| Ok(None);
        let caller = fixture_caller();
        let refused = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap_err();
        assert_eq!(refused.code, "land-checkpoint-unreadable", "{refused:?}");
    }

    #[test]
    fn corrupt_render_ledger_refuses_load_and_is_not_overwritten_by_settle() {
        let scene = rendered_row("corrupt-ledger");
        let ledger_path = scene.main.join(".fgos/cache/work-render.json");
        fs::write(&ledger_path, b"{corrupt").unwrap();
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let base = |_: &str| Ok(None);
        let caller = fixture_caller();
        let err = scene
            .with_door(|_, env| {
                load_of(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                        created: &|_: &str| Ok(None),
                        reverse_only: false,
                    },
                )
            })
            .unwrap_err();
        assert_eq!(err.code, "land-render-ledger-unreadable", "{err:?}");

        let settle_err = scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        widens: &[],
                        rendered: &[super::backlog_host::RenderedBlob {
                            target: ID.into(),
                            path: PATH.into(),
                            sha: "0".repeat(40),
                            text: "x".into(),
                            version: "v1".into(),
                            position: 1,
                        }],
                        after_publish: &[],
                    },
                    &scene.log.read_since(0).unwrap(),
                    &no_hold,
                )
            })
            .unwrap_err();
        assert!(
            settle_err.contains("corrupt render ledger"),
            "settle must report corrupt ledger: {settle_err}"
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).unwrap(),
            "{corrupt",
            "corrupt ledger must never be overwritten"
        );
    }
}

// ---- the whole checkpoint over the real record ---------------------------------------------------------------------
//
// `checkpoint` under the land door's merge slot, with the port `with_record_port` builds over `StoreItemLog`, the real
// index generator, a real repository and its bare remote; and a head's `session write` of a portfolio file.

mod verb {
    use super::backlog_checkpoint::{
        checkpoint, resolve_checkpoint_caller, resolve_checkpoint_caller_at, with_record_port,
        CheckpointAnswer, CheckpointCaller, CheckpointRefusal, RenderLedger,
    };
    use super::backlog_host::{self, StoreItemLog};
    use super::portfolio::{self, AddCaller, DoorCall, NewBacklogRow};
    use super::session_write_publish::{self, publish_within};
    use super::{git, item_text, ROLE};
    use super::{run_in_child, run_reparented_in_child};
    use fgos_git::{GitDriver, RemoteGrant, ResolveRepo};
    use fgos_land::land::{land, LandCommand, LandOutcome, LandPorts, LandRefusal};
    use fgos_supervision::pending::{PendingFile, PendingFileStore};
    use fgos_work_item::model::event::{Envelope, Event, StageSet, StatusSet, Writer};
    use fgos_work_item::model::view::View;
    use fgos_work_item::ItemLog;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static OPS: AtomicU64 = AtomicU64::new(0);

    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    pub(super) struct RepoScene {
        root: PathBuf,
        pub(super) project: PathBuf,
        pub(super) remote: PathBuf,
        other: PathBuf,
        state: PathBuf,
    }

    impl RepoScene {
        pub(super) fn new(label: &str) -> Self {
            let root = fgos_process::test_support::temp_dir()
                .join(format!("fgos-ckpt-int-{label}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("home")).unwrap();
            fs::create_dir_all(root.join("state")).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let (project, remote, other, state) = (
                root.join("project"),
                root.join("remote.git"),
                root.join("other"),
                root.join("state"),
            );
            git(
                &root,
                &[
                    "init",
                    "-q",
                    "--bare",
                    "--initial-branch=trunk",
                    "remote.git",
                ],
            );
            git(&root, &["init", "-q", "--initial-branch=trunk", "project"]);
            git(&project, &["config", "user.name", "Fixture"]);
            git(
                &project,
                &["config", "user.email", "fixture@example.invalid"],
            );
            git(&project, &["config", "fgos.machineid", "m-test"]);
            fs::write(project.join(".git/info/exclude"), ".fgos/\n").unwrap();
            fs::create_dir_all(project.join("plans/backlog")).unwrap();
            fs::create_dir_all(project.join("plans/backlog-archive")).unwrap();
            fs::write(project.join("plans/backlog.md"), "# Backlog\n").unwrap();
            copy_tree(
                &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains"),
                &project.join("domains"),
            );
            git(&project, &["add", "."]);
            git(&project, &["commit", "-qm", "base"]);
            git(
                &project,
                &["remote", "add", "origin", remote.to_str().unwrap()],
            );
            git(&project, &["push", "-q", "-u", "origin", "trunk"]);
            git(&project, &["remote", "set-head", "origin", "-a"]);
            let fence = project.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&fence).unwrap();
            fs::write(
                fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            for dir in [&state, &project.join(".git")] {
                fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
            }
            let locks = project.join(".git/fgos/events/locks");
            fs::create_dir_all(&locks).unwrap();
            for dir in [".git/fgos", ".git/fgos/events", ".git/fgos/events/locks"] {
                fs::set_permissions(project.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
            }
            git(&root, &["clone", "-q", remote.to_str().unwrap(), "other"]);
            git(&other, &["config", "user.name", "Other"]);
            git(&other, &["config", "user.email", "other@example.invalid"]);
            git(&other, &["config", "fgos.machineid", "m-other"]);
            fs::write(other.join(".git/info/exclude"), ".fgos/\n").unwrap();
            let other_fence = other.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&other_fence).unwrap();
            fs::write(
                other_fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            fs::set_permissions(other.join(".git"), fs::Permissions::from_mode(0o700)).unwrap();
            let other_locks = other.join(".git/fgos/events/locks");
            fs::create_dir_all(&other_locks).unwrap();
            for dir in [".git/fgos", ".git/fgos/events", ".git/fgos/events/locks"] {
                fs::set_permissions(other.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
            }

            fgos_identity::machine::mint_here(&state).unwrap();
            // A claim ref is signed with the machine key.
            fgos_identity::signing::mint_key(&state).unwrap();
            std::env::set_var("FGOS_STATE_ROOT", &state);
            std::env::set_var("HOME", root.join("home"));

            Self {
                root,
                project,
                remote,
                other,
                state,
            }
        }

        /// The scene of `project`, `remote` and `state` another scene owns: dropping it removes nothing.
        fn borrowed(project: PathBuf, remote: PathBuf, state: PathBuf) -> Self {
            Self {
                root: PathBuf::new(),
                project,
                remote,
                other: PathBuf::new(),
                state,
            }
        }

        fn caller(&self) -> AddCaller {
            AddCaller {
                persona: "lead".into(),
                handle: "sam".into(),
                writer: "att-own".into(),
                machine: "m-test".into(),
                is_agent: true,
            }
        }

        fn shipped() -> Result<PathBuf, String> {
            Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        }

        fn add_row(&self, id: &str, title: &str, slug: &str) -> String {
            let path = format!("plans/backlog/{id}-{slug}.md");
            let row = NewBacklogRow {
                id: id.into(),
                title: title.into(),
                priority: "P2".into(),
                area: "supervision".into(),
                path: path.clone(),
                prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
                discovered_from: None,
                value: None,
                work_type: None,
            };
            backlog_host::record_row(&self.project, Self::shipped, &row, &self.caller()).unwrap();
            path
        }

        fn set_item(&self, id: &str, waiting_on: Option<&str>) {
            let call = DoorCall {
                sub: "set".into(),
                positional: vec![id.into()],
                status: None,
                reason: None,
                lifts: None,
                layer_c: None,
                work_type: None,
                ceiling: None,
                goal_rank: None,
                reviewed: None,
                active: None,
                not_before: None,
                waiting_on: waiting_on.map(str::to_owned),
                relations: Vec::new(),
                remove: false,
                base: None,
                key: None,
                ..Default::default()
            };
            backlog_host::run_call(&self.project, Self::shipped, &call, &self.caller()).unwrap();
        }

        fn view(&self) -> View {
            let log = StoreItemLog::open(&self.project, "reader").unwrap();
            View::fold_converging(log.read_since(0).unwrap())
        }

        fn events(&self) -> Vec<Event> {
            let log = StoreItemLog::open(&self.project, "reader").unwrap();
            log.read_since(0)
                .unwrap()
                .into_iter()
                .map(|(_, e)| e)
                .collect()
        }

        /// One checkpoint of the clone `dir` as `writer`, its caller resolved through the Identity door.
        fn checkpoint_in(&self, dir: &Path, writer: &str) -> Result<Landed, CheckpointRefusal> {
            self.checkpoint_as(dir, writer, resolve_checkpoint_caller(writer))
        }

        /// One checkpoint of the project as `att-own`.
        fn checkpoint(&self) -> Result<Landed, CheckpointRefusal> {
            self.checkpoint_in(&self.project, "att-own")
        }

        /// One checkpoint of the clone `dir` as `writer`, for `caller`.
        fn checkpoint_as(
            &self,
            dir: &Path,
            writer: &str,
            caller: CheckpointCaller,
        ) -> Result<Landed, CheckpointRefusal> {
            self.with_ports(dir, writer, |ports, driver, repo| {
                let index = |root: &Path, committing: &[String]| {
                    portfolio::backlog_index(
                        driver,
                        repo,
                        root,
                        committing,
                        &portfolio::IndexLens::none(),
                    )
                };
                let answer = with_record_port(dir, writer, caller, &index, None, |port, _| {
                    checkpoint(ports, port, None)
                })??;
                let main_sha = answer
                    .main_sha
                    .clone()
                    .unwrap_or_else(|| git(dir, &["rev-parse", "HEAD"]));
                Ok(Landed { main_sha, answer })
            })
        }

        /// A plain land through the land door: no render, no reverse load.
        fn land_plain(
            &self,
            dir: &Path,
            command: &LandCommand,
            writer: &str,
        ) -> Result<LandOutcome, LandRefusal> {
            self.with_ports(dir, writer, |ports, _, _| land(command, ports))
        }

        pub(super) fn with_ports<T>(
            &self,
            dir: &Path,
            writer: &str,
            run: impl FnOnce(&LandPorts<'_>, &GitDriver, &fgos_git::RepoHandle) -> T,
        ) -> T {
            let driver = GitDriver::new(&self.state).unwrap();
            let repo = match driver.resolve_repo(dir, dir).unwrap() {
                ResolveRepo::Repository(repo) => repo,
                _ => panic!("not a repo"),
            };
            let grant = RemoteGrant {
                name: "origin".into(),
                pinned_url: self.remote.to_string_lossy().into_owned(),
            };
            let next = || format!("op-{}", OPS.fetch_add(1, Ordering::Relaxed));
            let dead = |_: &str| false;
            let ports = LandPorts {
                git: &driver,
                repo: &repo,
                remote: &grant,
                writer,
                operation_id: &next,
                writer_is_dead: &dead,
                wait_ms: 30_000,
                slot_wait_ms: 30_000,
                load_1m: None,
                capacity: None,
                consent: None,
                sibling: None,
            };
            run(&ports, &driver, &repo)
        }

        pub(super) fn remote_tip(&self) -> String {
            git(&self.remote, &["rev-parse", "refs/heads/trunk"])
        }
    }

    /// A checkpoint's answer with the trunk commit it left: its own, or the tip it found when nothing needed writing.
    #[derive(Debug)]
    struct Landed {
        main_sha: String,
        answer: CheckpointAnswer,
    }

    impl Drop for RepoScene {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn a_backlog_set_between_two_checkpoints_is_never_reverted() {
        run_in_child(
            "verb::a_backlog_set_between_two_checkpoints_is_never_reverted",
            || {
                let scene = RepoScene::new("two-publishes");
                let row_path = scene.add_row("p-abcdefghij", "First row", "first-row");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                let c1 = scene.checkpoint().expect("first checkpoint lands").main_sha;
                assert!(git(&scene.project, &["show", &format!("{c1}:{row_path}")])
                    .contains("status: proposed"));

                // A `backlog set` between the checkpoints, then the stale pending row recorded again, so the second
                // checkpoint sees both.
                scene.set_item("p-abcdefghij", Some("store fact"));
                PendingFileStore::under(&scene.project)
                    .record(&PendingFile {
                        path: row_path.clone(),
                        bytes: b"# Why\n\nstale raw bytes\n".to_vec(),
                    })
                    .unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo v2\n",
                )
                .unwrap();
                let c2 = scene
                    .checkpoint()
                    .expect("second checkpoint lands")
                    .main_sha;
                let committed_row = git(&scene.project, &["show", &format!("{c2}:{row_path}")]);
                assert!(
                    committed_row.contains("waitingOn: store fact"),
                    "the second checkpoint commits the rendered store fact, never stale raw bytes: {committed_row}"
                );
                assert_eq!(
                    scene.view().items["p-abcdefghij"].waiting_on.as_deref(),
                    Some("store fact"),
                    "store fact must never be reverted"
                );
            },
        );
    }

    #[test]
    fn backlog_add_then_a_checkpoint_lists_the_new_row_in_the_real_index() {
        run_in_child(
            "verb::backlog_add_then_a_checkpoint_lists_the_new_row_in_the_real_index",
            || {
                let scene = RepoScene::new("add-then-plan");
                // One pre-store tracked row ensures `checkpoint_index` defers to the real `portfolio::backlog_index`.
                let existing = "plans/backlog/p-aaaaaaaaaa-existing.md";
                fs::write(
                    scene.project.join(existing),
                    item_text("p-aaaaaaaaaa", "Existing"),
                )
                .unwrap();
                git(&scene.project, &["add", existing]);
                git(&scene.project, &["commit", "-qm", "pre-store row"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                let new_path = scene.add_row("p-bcdefghijk", "Added via door", "added-via-door");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                let out = scene.checkpoint().unwrap();
                assert!(
                    out.answer.paths.contains(&"plans/demo/plan.md".to_owned()),
                    "{out:?}"
                );
                let index = git(
                    &scene.project,
                    &["show", &format!("{}:plans/backlog.md", out.main_sha)],
                );
                assert!(index.contains("p-aaaaaaaaaa"), "{index}");
                assert!(
                    index.contains("p-bcdefghijk"),
                    "real index must list new row: {index}"
                );
                assert!(git(
                    &scene.project,
                    &["show", &format!("{}:{new_path}", out.main_sha)]
                )
                .contains("Added via door"));
            },
        );
    }

    // The keep-open proofs land `status: todo` only where the store renders the index; none goes through the real
    // index generator, whose row reader refused the name the store rendered (`checkpoint-row-invalid`).
    #[test]
    fn a_pending_row_set_todo_checkpoints_through_the_real_index() {
        run_in_child(
            "verb::a_pending_row_set_todo_checkpoints_through_the_real_index",
            || {
                let scene = RepoScene::new("pending-todo");
                // One pre-store tracked row ensures `checkpoint_index` defers to the real `portfolio::backlog_index`.
                let existing = "plans/backlog/p-aaaaaaaaaa-existing.md";
                fs::write(
                    scene.project.join(existing),
                    item_text("p-aaaaaaaaaa", "Existing"),
                )
                .unwrap();
                git(&scene.project, &["add", existing]);
                git(&scene.project, &["commit", "-qm", "pre-store row"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                let row_path = scene.add_row("p-bcdefghijk", "Set to todo", "set-to-todo");
                let call = DoorCall {
                    sub: "set".into(),
                    positional: vec!["p-bcdefghijk".into()],
                    status: Some("todo".into()),
                    ..Default::default()
                };
                backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &scene.caller())
                    .unwrap();
                let item = &scene.view().items["p-bcdefghijk"];
                assert_eq!(
                    (item.status.as_str(), item.status_b.as_deref()),
                    ("todo", Some("todo"))
                );

                let out = scene
                    .checkpoint()
                    .expect("the checkpoint lands the todo row");
                let row = git(
                    &scene.project,
                    &["show", &format!("{}:{row_path}", out.main_sha)],
                );
                assert!(row.contains("status: todo\n"), "{row}");
                let index = git(
                    &scene.project,
                    &["show", &format!("{}:plans/backlog.md", out.main_sha)],
                );
                assert!(
                    index
                        .lines()
                        .any(|l| l.contains("p-bcdefghijk") && l.contains("| todo |")),
                    "{index}"
                );
            },
        );
    }

    // The archive proofs move rows this checkpoint renders; none starts from a row already archived on the trunk while
    // this machine still holds it pending at its open path, which the real index refused as one id used twice. A stale
    // file names its row in its frontmatter or, when it is prose only, in its file name.
    #[test]
    fn a_pending_row_the_checkout_already_archived_is_dropped_and_cleared() {
        run_in_child(
            "verb::a_pending_row_the_checkout_already_archived_is_dropped_and_cleared",
            || {
                let scene = RepoScene::new("stale-pending");
                let rows = [("p-aaaaaaaaaa", "Closed"), ("p-cccccccccc", "Prose")];
                let archived = rows.map(|(id, _)| format!("plans/backlog-archive/{id}-closed.md"));
                let stale = rows.map(|(id, _)| format!("plans/backlog/{id}-closed.md"));
                for ((id, title), path) in rows.iter().zip(&archived) {
                    fs::write(
                        scene.project.join(path),
                        item_text(id, title).replace("status: proposed", "status: done"),
                    )
                    .unwrap();
                    git(&scene.project, &["add", path]);
                }
                git(&scene.project, &["commit", "-qm", "archived rows"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                let fresh = scene.add_row("p-bcdefghijk", "Fresh row", "fresh-row");
                let record = |path: &str, bytes: Vec<u8>| {
                    PendingFileStore::under(&scene.project)
                        .record(&PendingFile {
                            path: path.into(),
                            bytes,
                        })
                        .unwrap();
                };
                let left = || {
                    let left = PendingFileStore::under(&scene.project).list().unwrap();
                    left.into_iter().map(|f| f.path).collect::<Vec<String>>()
                };
                let tree = |sha: &str| {
                    git(
                        &scene.project,
                        &["ls-tree", "-r", "--name-only", sha, "plans"],
                    )
                };
                let full_row = item_text("p-aaaaaaaaaa", "Closed").into_bytes();
                record(&stale[0], full_row.clone());
                record(&stale[1], b"# Why\n\nstale raw bytes\n".to_vec());

                let out = scene.checkpoint().expect("the checkpoint lands");
                let files = tree(&out.main_sha);
                assert!(files.lines().any(|l| l == fresh), "{files}");
                let index = git(
                    &scene.project,
                    &["show", &format!("{}:plans/backlog.md", out.main_sha)],
                );
                assert!(index.contains("p-bcdefghijk"), "{index}");
                for (archived, stale) in archived.iter().zip(&stale) {
                    assert!(files.lines().any(|l| l == archived), "{files}");
                    assert!(!files.lines().any(|l| l == stale), "{files}");
                    assert!(!scene.project.join(stale).exists());
                    let link = archived.trim_start_matches("plans/");
                    assert!(index.contains(&format!("({link})")), "{index}");
                    let name = link.trim_start_matches("backlog-archive/");
                    assert_eq!(index.matches(name).count(), 1, "{index}");
                }
                assert!(left().is_empty(), "{:?}", left());

                // Only a stale file is pending now: nothing is left to publish.
                record(&stale[0], full_row);
                let again = scene.checkpoint().expect("the second checkpoint succeeds");
                let files = tree(&again.main_sha);
                assert!(!files.lines().any(|l| l == stale[0]), "{files}");
                assert!(!scene.project.join(&stale[0]).exists());
                assert!(left().is_empty(), "{:?}", left());
                assert_eq!(again.main_sha, out.main_sha, "{again:?}");
            },
        );
    }

    #[test]
    fn a_plan_citing_an_archived_item_turns_done_without_refusal_for_store_known_and_unknown() {
        run_in_child(
            "verb::a_plan_citing_an_archived_item_turns_done_without_refusal_for_store_known_and_unknown",
            || {
                let scene = RepoScene::new("archive-cited");
                // 1. Store-unknown archived item (`status: in-flight` -> closed to `done` by file).
                let unknown_path = "plans/backlog-archive/p-2222222222-unknown-arch.md";
                fs::write(
                    scene.project.join(unknown_path),
                    item_text("p-2222222222", "Unknown arch").replace("status: proposed", "status: in-flight"),
                )
                .unwrap();

                // 2. Store-known archived item (`delivered` in store and file -> closed via `checkpoint_close_items`).
                let known_id = "p-bcdefghijk";
                let known_path = "plans/backlog-archive/p-bcdefghijk-known-arch.md";
                scene.add_row(known_id, "Known arch", "known-arch");
                let log = StoreItemLog::open(&scene.project, "sam").unwrap();
                let view = scene.view();
                let base_ver = view.version(known_id).to_owned();
                log.append(&Event::StatusSet(StatusSet {
                    id: known_id.into(),
                    status: "delivered".into(),
                    status_b: None,
                    status_c: None,
                    status_category: "active".into(),
                    reason: None,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
                    envelope: Envelope {
                        writer: Writer {
                            kind: Some("person".into()),
                            session_id: None,
                            handle: "sam".into(),
                            roles: vec![],
                            persona: None,
                            pane: None,
                            machine: "m-test".into(),
                            author: None,
                            commit: None,
                        },
                        base_version: base_ver,
                        idempotency_key: "deliver-known".into(),
                        at: "2026-12-10T00:00:00Z".into(),
                     claim_epoch: None, },
                }))
                .unwrap();
                log.append(&Event::StageSet(StageSet {
                    id: known_id.into(),
                    stage: "execute".into(),
                    step: None,
                    workflow: None,
                    workflow_digest: None,
                    envelope: Envelope {
                        writer: Writer {
                            kind: Some("person".into()),
                            session_id: None,
                            handle: "sam".into(),
                            roles: vec![],
                            persona: None,
                            pane: None,
                            machine: "m-test".into(),
                            author: None,
                            commit: None,
                        },
                        base_version: "deliver-known".into(),
                        idempotency_key: "stage-known".into(),
                        at: "2026-12-10T00:00:00Z".into(),
                     claim_epoch: None, },
                }))
                .unwrap();
                let delivered_text =
                    fgos_work_item::render::render_item_over(&scene.view(), known_id, &item_text(known_id, "Known arch"))
                        .unwrap()
                        .text;
                fs::write(scene.project.join(known_path), &delivered_text).unwrap();
                PendingFileStore::under(&scene.project)
                    .clear(&PendingFileStore::under(&scene.project).list().unwrap())
                    .unwrap();

                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                let plan_path = "plans/demo/plan.md";
                fs::write(
                    scene.project.join(plan_path),
                    format!("---\nstatus: running\nsource:\n  - p-2222222222\n  - {known_id}\n---\n\n# Demo\n"),
                )
                .unwrap();
                git(&scene.project, &["add", unknown_path, known_path, plan_path]);
                git(&scene.project, &["commit", "-qm", "archived items and running plan"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                // Plan turns `done`.
                fs::write(
                    scene.project.join(plan_path),
                    format!("---\nstatus: done\nsource:\n  - p-2222222222\n  - {known_id}\n---\n\n# Demo\n"),
                )
                .unwrap();
                let out = scene.checkpoint().unwrap();
                assert_eq!(scene.view().items[known_id].status, "done");
                assert!(git(&scene.project, &["show", &format!("{}:{unknown_path}", out.main_sha)]).contains("status: done"));
                assert!(git(&scene.project, &["show", &format!("{}:{known_path}", out.main_sha)]).contains("status: done"));
                let index = git(&scene.project, &["show", &format!("{}:plans/backlog.md", out.main_sha)]);
                assert!(index.contains("(backlog-archive/p-2222222222-unknown-arch.md)"), "{index}");
                assert!(index.contains("(backlog-archive/p-bcdefghijk-known-arch.md)"), "{index}");
            },
        );
    }

    #[test]
    fn one_invalid_hand_edit_on_main_skips_that_file_and_the_checkpoint_lands_the_rest() {
        run_in_child(
            "verb::one_invalid_hand_edit_on_main_skips_that_file_and_the_checkpoint_lands_the_rest",
            || {
                let scene = RepoScene::new("skip-one");
                let good = scene.add_row("p-goodaaaaaa", "Good row", "good-row");
                let bad = scene.add_row("p-badaaaaaaa", "Bad row", "bad-row");
                scene.checkpoint().unwrap();
                let good_text = fs::read_to_string(scene.project.join(&good))
                    .unwrap()
                    .replace("title: Good row", "title: Good edit");
                fs::write(scene.project.join(&good), &good_text).unwrap();
                // `backlog` -> `done` by hand: no plan closes it, so the reverse load refuses this file alone.
                let bad_text = fs::read_to_string(scene.project.join(&bad))
                    .unwrap()
                    .replace("status: backlog", "status: done")
                    .replace("status: proposed", "status: done");
                assert!(bad_text.contains("status: done"), "{bad_text}");
                fs::write(scene.project.join(&bad), &bad_text).unwrap();

                let out = scene
                    .checkpoint()
                    .expect("one refused file never stops the checkpoint");
                assert_skipped(&out, &bad, "transition-not-allowed");
                assert_eq!(out.answer.skipped[0].code, "land-reverse-load-refused");
                assert!(out.answer.paths.contains(&good), "{out:?}");
                assert_eq!(scene.view().items["p-goodaaaaaa"].title, "Good edit");
                assert_eq!(scene.view().items["p-badaaaaaaa"].status, "backlog");
                assert!(landed(&scene, &out.main_sha, &good).contains("title: Good edit"));
                assert!(!landed(&scene, &out.main_sha, &bad).contains("status: done"));
                assert_eq!(
                    fs::read_to_string(scene.project.join(&bad)).unwrap(),
                    bad_text,
                    "the skipped file stays as written for its author to fix"
                );
                let json = out.answer.to_json();
                assert_eq!(json["skipped"][0]["path"], bad.as_str(), "{json}");
                assert_eq!(json["landed"], true, "{json}");
            },
        );
    }

    // No existing proof reaches the land door with pending bytes that equal the trunk: the others commit something.
    #[test]
    fn a_checkpoint_whose_files_all_equal_the_trunk_lands_nothing_and_still_settles() {
        run_in_child(
            "verb::a_checkpoint_whose_files_all_equal_the_trunk_lands_nothing_and_still_settles",
            || {
                let scene = RepoScene::new("equal-trunk");
                // A first land generates the index, so the index equals the trunk too.
                scene.add_row("p-cdefghijkl", "A row", "a-row");
                scene.checkpoint().unwrap();
                let path = "plans/demo/notes.md";
                let bytes = b"# Notes\n".to_vec();
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(scene.project.join(path), &bytes).unwrap();
                git(&scene.project, &["add", path]);
                git(&scene.project, &["commit", "-qm", "notes"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                // The checkout's copy lags, so the checkpoint writes the pending bytes and takes the path to the
                // land door, which finds the trunk already holds them.
                fs::write(scene.project.join(path), "# Older notes\n").unwrap();
                PendingFileStore::under(&scene.project)
                    .record(&PendingFile {
                        path: path.into(),
                        bytes,
                    })
                    .unwrap();
                let tip = scene.remote_tip();

                let out = scene.checkpoint().expect("nothing to commit is a success");
                assert!(!out.answer.landed, "{:?}", out.answer);
                assert!(out.answer.paths.is_empty(), "{:?}", out.answer);
                assert!(out.answer.main_sha.is_none(), "{:?}", out.answer);
                assert_eq!(scene.remote_tip(), tip);
                assert_eq!(
                    PendingFileStore::under(&scene.project).list().unwrap(),
                    Vec::new(),
                    "the record is settled"
                );
            },
        );
    }

    #[test]
    fn a_checkpoint_whose_land_fails_after_an_import_leaves_no_import_event() {
        run_in_child(
            "verb::a_checkpoint_whose_land_fails_after_an_import_leaves_no_import_event",
            || {
                let scene = RepoScene::new("land-refused");
                let row_path = scene.add_row("p-cdefghijkl", "Before land", "before-land");
                scene.checkpoint().unwrap();
                let events_before = scene.events().len();

                let edited = fs::read_to_string(scene.project.join(&row_path))
                    .unwrap()
                    .replace("title: Before land", "title: After land");
                fs::write(scene.project.join(&row_path), &edited).unwrap();
                // The remote refuses every write, so the land fails after the load imported the edit.
                let objects = scene.remote.join("objects");
                fs::set_permissions(&objects, fs::Permissions::from_mode(0o500)).unwrap();
                let tip = scene.remote_tip();
                let err = scene
                    .checkpoint()
                    .expect_err("a land that cannot push refuses");
                fs::set_permissions(&objects, fs::Permissions::from_mode(0o755)).unwrap();
                assert!(err.code.starts_with("land-"), "{err:?}");
                assert_eq!(scene.remote_tip(), tip);
                assert_eq!(scene.view().items["p-cdefghijkl"].title, "Before land");
                assert_eq!(
                    scene.events().len(),
                    events_before,
                    "a refused land leaves no import event"
                );
                assert_eq!(
                    fs::read_to_string(scene.project.join(&row_path)).unwrap(),
                    edited,
                    "the hand edit stays for the next checkpoint"
                );
                let out = scene.checkpoint().expect("the next checkpoint lands it");
                assert_eq!(scene.view().items["p-cdefghijkl"].title, "After land");
                assert!(git(
                    &scene.project,
                    &["show", &format!("{}:{row_path}", out.main_sha)]
                )
                .contains("title: After land"));
            },
        );
    }

    #[test]
    fn with_record_port_refuses_store_and_pending_errors() {
        run_in_child(
            "verb::with_record_port_refuses_store_and_pending_errors",
            || {
                let scene = RepoScene::new("open-errors");
                let index = |_: &Path, _: &[String]| Ok(String::new());

                let caller = || resolve_checkpoint_caller("att-own");
                // A directory outside any repository has no record to render from.
                let non_repo = scene.root.join("plain-dir");
                fs::create_dir_all(&non_repo).unwrap();
                let err = with_record_port(&non_repo, "att-own", caller(), &index, None, |_, _| ())
                    .unwrap_err();
                assert_eq!(err.code, "checkpoint-store-unreadable", "{err:?}");

                // A store open error (untrusted git config) refuses.
                git(&scene.project, &["config", "core.sshCommand", "false"]);
                let err =
                    with_record_port(&scene.project, "att-own", caller(), &index, None, |_, _| ())
                        .unwrap_err();
                git(&scene.project, &["config", "--unset", "core.sshCommand"]);
                assert_eq!(err.code, "checkpoint-store-unreadable", "{err:?}");

                // Unreadable pending-files store refuses the land instead of returning empty.
                let row_path = scene.add_row("p-defghijklm", "Pending err", "pending-err");
                let _ = row_path;
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(
                    &scene.project,
                    "plans/demo/plan.md",
                    ROLE,
                    "att-own",
                    30_000,
                )
                .unwrap();
                let pending_dir = scene.project.join(".fgos/runtime/pending-files");
                let _ = fs::remove_dir_all(&pending_dir);
                fs::write(&pending_dir, "not a directory").unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo 2\n",
                )
                .unwrap();
                let err = scene.checkpoint().unwrap_err();
                assert_eq!(err.code, "pending-file-unreadable", "{err:?}");
            },
        );
    }

    // Existing reverse-load proofs cover head/branch edits, not the legacy supervision door's own delta.
    #[test]
    fn supervision_edits_record_claims_only_after_publish_and_still_refuse_hand_edits() {
        run_in_child(
            "verb::supervision_edits_record_claims_only_after_publish_and_still_refuse_hand_edits",
            || {
                let scene = RepoScene::new("supervision-edit");
                scene.add_row("p-efghijklmn", "Initial title", "initial-title");
                let plan = "plans/demo/plan.md";
                let discussion = "plans/discussions/ds-demo-topic/DISCUSSION.md";
                for (path, status) in [(plan, "ready"), (discussion, "settled")] {
                    fs::create_dir_all(scene.project.join(path).parent().unwrap()).unwrap();
                    fs::write(
                        scene.project.join(path),
                        format!("---\nstatus: {status}\n---\n\n# Demo\n"),
                    )
                    .unwrap();
                    publish_within(&scene.project, path, ROLE, "att-own", 30_000).unwrap();
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec![if path == plan {
                            "plan:demo"
                        } else {
                            "discussion:ds-demo"
                        }
                        .into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(
                        &scene.project,
                        RepoScene::shipped,
                        &call,
                        &scene.caller(),
                    )
                    .unwrap();
                }
                // This checkpoint first renders both artifacts, so the claim must work with an existing ledger too.
                fs::write(
                    scene.project.join(plan),
                    "---\nstatus: ready\n---\n\n# Demo 2\n",
                )
                .unwrap();
                scene.checkpoint().unwrap();
                let machine = fgos_identity::machine::read(&scene.state).unwrap();
                let caller = AddCaller {
                    machine: machine.clone(),
                    ..scene.caller()
                };
                let door =
                    |sub: &str, address: &str, holder: Option<&str>, status: Option<&str>| {
                        let call = DoorCall {
                            sub: sub.into(),
                            positional: vec![address.into()],
                            holder: holder.map(str::to_owned),
                            status: status.map(str::to_owned),
                            ..Default::default()
                        };
                        backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &caller)
                            .unwrap();
                    };
                // Admission is the door's claim then its status write: nothing is committed or pushed.
                let tip_before = scene.remote_tip();
                door("claim", "plan:demo", Some("head:lead-demo"), None);
                door("set", "plan:demo", None, Some("running"));
                assert_eq!(
                    scene.remote_tip(),
                    tip_before,
                    "a claim and a status write commit nothing"
                );
                let view = scene.view();
                let admitted = &view.artifacts["plan:demo"];
                assert_eq!(admitted.status.as_deref(), Some("running"));
                assert_eq!(admitted.claim.as_ref().unwrap().holder, "head:lead-demo");
                assert_eq!(admitted.claim.as_ref().unwrap().host, machine);
                door(
                    "claim",
                    "discussion:ds-demo",
                    Some("head:planner-demo"),
                    None,
                );
                // Claimed under the short address, recorded under the directory form: one item under both.
                let view = scene.view();
                assert_eq!(
                    view.claim_address("discussion:ds-demo"),
                    Some("discussion:ds-demo-topic")
                );
                assert_eq!(
                    view.claim_of("discussion:ds-demo").unwrap().holder,
                    "head:planner-demo"
                );
                // A later normal checkpoint must retain both facts, not strip them as stale frontmatter.
                let claimed = fs::read_to_string(scene.project.join(discussion)).unwrap();
                fs::write(
                    scene.project.join(discussion),
                    format!("{claimed}\nprose\n"),
                )
                .unwrap();
                publish_within(&scene.project, discussion, ROLE, "att-own", 30_000).unwrap();
                scene.checkpoint().unwrap();
                let plan_text = fs::read_to_string(scene.project.join(plan)).unwrap();
                assert!(plan_text.contains("status: running"));
                assert!(plan_text.contains("lead: head:lead-demo"));
                assert!(
                    git(&scene.remote, &["show", &format!("trunk:{discussion}")])
                        .contains("planner: head:planner-demo")
                );
                let claimed = fs::read_to_string(scene.project.join(discussion)).unwrap();
                let hand_edit = claimed.replace(&machine, "foreign-machine");
                fs::write(scene.project.join(discussion), &hand_edit).unwrap();
                let events_before = scene.events().len();
                let refused =
                    publish_within(&scene.project, discussion, "planner", "att-own", 30_000)
                        .unwrap_err();
                assert_eq!(
                    refused.code, "land-reverse-load-refused",
                    "a role name grants no bypass"
                );
                // Even a foreign hand edit already committed on the target tip is checked before a door edit.
                git(&scene.project, &["add", discussion]);
                git(&scene.project, &["commit", "-qm", "hand edit"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                let refused = session_write_publish::publish_edit(
                    &scene.project,
                    discussion,
                    "planner",
                    "att-own",
                    30_000,
                    |original| Ok(Some(format!("{original}\nmore prose\n"))),
                )
                .unwrap_err();
                assert_eq!(refused.code, "land-reverse-load-refused");
                assert_eq!(scene.events().len(), events_before);
                assert_eq!(
                    fs::read_to_string(scene.project.join(discussion)).unwrap(),
                    hand_edit
                );
            },
        );
    }

    #[test]
    fn publish_within_reverse_loads_one_file_and_a_checkpoint_imports_a_foreign_edit_on_the_tip() {
        run_in_child(
            "verb::publish_within_reverse_loads_one_file_and_a_checkpoint_imports_a_foreign_edit_on_the_tip",
            || {
                let scene = RepoScene::new("publish-within-rl");
                let row_path = scene.add_row("p-efghijklmn", "Initial title", "initial-title");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000).unwrap();
                scene.checkpoint().unwrap();

                // 1. Valid edit driven through `publish_within`.
                let expected_caller = resolve_checkpoint_caller("att-own");
                let v1 = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    v1.replace("title: Initial title", "title: Edited via publish"),
                )
                .unwrap();
                publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000).unwrap();
                assert_eq!(scene.view().items["p-efghijklmn"].title, "Edited via publish");
                let last_env = scene.events().last().unwrap().envelope().clone();
                assert_eq!(last_env.writer.handle, expected_caller.handle);
                assert_eq!(last_env.writer.machine, expected_caller.machine);

                // 2. Invalid transition (`backlog` -> `done`) passes `check_backlog_item` and is refused by `checkpoint_load`.
                let v2 = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                let tip_before = scene.remote_tip();
                let events_before = scene.events().len();
                fs::write(
                    scene.project.join(&row_path),
                    v2.replace("status: proposed", "status: done"),
                )
                .unwrap();
                let err = publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000)
                    .expect_err("invalid transition refused");
                assert_eq!(err.code, "land-reverse-load-refused", "{err:?}");
                assert_eq!(scene.remote_tip(), tip_before);
                assert_eq!(scene.events().len(), events_before);
                fs::write(scene.project.join(&row_path), &v2).unwrap();

                // 3. Both-sides change driven through `publish_within` keeps the store's value.
                scene.set_item("p-efghijklmn", Some("store wins"));
                fs::write(
                    scene.project.join(&row_path),
                    v2.replace("\n---\n", "\nwaitingOn: file loses\n---\n"),
                )
                .unwrap();
                let err_no_plan = publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000)
                    .expect_err("item-only both-sides has no question ref");
                assert_eq!(err_no_plan.code, "land-question-ref-missing", "{err_no_plan:?}");
                // A ref-bearing file: the plan's own both-sides change on `plans/demo/plan.md`.
                fs::write(scene.project.join(&row_path), &v2).unwrap();
                let call_plan = DoorCall {
                    sub: "set".into(),
                    positional: vec!["plan:demo".into()],
                    status: Some("ready".into()),
                    reason: None,
                    lifts: None,
                    layer_c: None,
                    work_type: None,
                    ceiling: None,
                    goal_rank: None,
                    reviewed: None,
                    active: None,
                    not_before: None,
                    waiting_on: None,
                    relations: Vec::new(),
                    remove: false,
                    base: None,
                    key: None,
                    ..Default::default()
                };
                backlog_host::run_call(&scene.project, RepoScene::shipped, &call_plan, &scene.caller()).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: withdrawn\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000)
                    .expect("both-sides keeps store value");
                // The write lands the file as written; the next checkpoint renders the store's value over it.
                let c_both = scene.checkpoint().unwrap().main_sha;
                assert!(
                    git(&scene.project, &["show", &format!("{c_both}:plans/demo/plan.md")]).contains("status: ready")
                );
                assert_eq!(
                    scene.view().artifacts["plan:demo"].status.as_deref(),
                    Some("ready")
                );

                // A remote that moves while the land runs is the land door's to retry (`fgos-land`'s own retry
                // proofs); a write's import is settled only once its land is published, so a retry imports once.

                // 5. Second clone with empty `.fgos/cache` and a foreign-push hand edit already on tip imports it.
                git(&scene.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
                let other_row = fs::read_to_string(scene.other.join(&row_path)).unwrap();
                fs::write(
                    scene.other.join(&row_path),
                    other_row.replace("title: Edited via publish", "title: Foreign push on tip"),
                )
                .unwrap();
                git(&scene.other, &["commit", "-qam", "foreign hand edit"]);
                git(&scene.other, &["push", "-q", "origin", "trunk"]);
                // Clear project's `.fgos/cache` (simulating a second clone with empty cache) and sync to tip.
                let _ = fs::remove_dir_all(scene.project.join(".fgos/cache"));
                git(&scene.project, &["pull", "-q", "--ff-only", "origin", "trunk"]);
                scene.checkpoint().unwrap();
                assert_eq!(
                    scene.view().items["p-efghijklmn"].title,
                    "Foreign push on tip",
                    "empty-cache second clone must import tip hand edit"
                );
                assert!(!RenderLedger::read(&scene.project).unwrap().renders.is_empty());

                // 6. A branch landed through the land door carries a row edit onto the tip; the next checkpoint
                // imports it as a hand edit on the tip and renders the store's facts over it.
                git(&scene.project, &["checkout", "-qb", "feat"]);
                let branch_row = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    branch_row.replace("title: Foreign push on tip", "title: Branch edit"),
                )
                .unwrap();
                git(&scene.project, &["commit", "-qam", "branch item edit"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);
                scene.set_item("p-efghijklmn", Some("store in branch land"));
                scene
                    .land_plain(
                        &scene.project,
                        &LandCommand {
                            branch: Some("feat".into()),
                            message: "land feat".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                    )
                    .unwrap();
                let out = scene.checkpoint().unwrap();
                assert_eq!(scene.view().items["p-efghijklmn"].title, "Branch edit");
                let landed_row = git(&scene.project, &["show", &format!("{}:{row_path}", out.main_sha)]);
                assert!(landed_row.contains("title: Branch edit"), "{landed_row}");
                assert!(landed_row.contains("waitingOn: store in branch land"), "{landed_row}");
            },
        );
    }

    /// A door call `sub` on `target` (a plan address or a row id), as a lead on this host makes it.
    fn door_call(
        scene: &RepoScene,
        sub: &str,
        target: &str,
        holder: Option<&str>,
        status: Option<&str>,
    ) {
        let caller = AddCaller {
            machine: fgos_identity::machine::read(&scene.state).unwrap(),
            ..scene.caller()
        };
        let call = DoorCall {
            sub: sub.into(),
            positional: vec![target.into()],
            holder: holder.map(str::to_owned),
            status: status.map(str::to_owned),
            ..Default::default()
        };
        backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &caller).unwrap();
    }

    /// A status call for `target` through the door verb, as a lead sets it.
    fn set_status_call(scene: &RepoScene, target: &str, status: &str) {
        door_call(scene, "set", target, None, Some(status));
    }

    /// A plan in `plans/<dir>` that cites `sources`: landed `ready`, claimed and set `running` through the store,
    /// then checkpointed so the render of `status: running` is on record; `front` is appended to its frontmatter.
    fn running_plan(scene: &RepoScene, dir: &str, sources: &[&str], front: &str) -> String {
        fs::create_dir_all(scene.project.join(format!("plans/{dir}"))).unwrap();
        let plan_path = format!("plans/{dir}/plan.md");
        let address = format!("plan:{dir}");
        let cited: String = sources.iter().map(|id| format!("  - {id}\n")).collect();
        let text =
            |body: &str| format!("---\nstatus: ready\nsource:\n{cited}{front}---\n\n# {body}\n");
        fs::write(scene.project.join(&plan_path), text("Demo")).unwrap();
        publish_within(&scene.project, &plan_path, ROLE, "att-own", 30_000).unwrap();
        set_status_call(scene, &address, "ready");
        door_call(
            scene,
            "claim",
            &address,
            Some(&format!("head:lead-{dir}")),
            None,
        );
        set_status_call(scene, &address, "running");
        // This checkpoint renders the store's `running` and the claim into the file and records the render.
        fs::write(scene.project.join(&plan_path), text("Demo again")).unwrap();
        scene.checkpoint().unwrap();
        plan_path
    }

    // No existing proof judges a widen over a phase the record and `plan.md` disagree on.
    #[test]
    fn a_widen_sharing_a_path_with_a_phase_recorded_done_lands_in_the_first_checkpoint() {
        run_in_child(
            "verb::a_widen_sharing_a_path_with_a_phase_recorded_done_lands_in_the_first_checkpoint",
            || {
                let scene = RepoScene::new("widen-on-record");
                let plan_path = "plans/demo/plan.md";
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join(plan_path),
                    "---\nstatus: running\nfootprint:\n  - src/**\n---\n\n## Acceptance criteria\n\n1. One.\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `src/a.rs` | 1 | running |\n| 2 | b | - | `src/b.rs` | 1 | running |\n",
                )
                .unwrap();
                git(&scene.project, &["add", "-A", "plans"]);
                git(&scene.project, &["commit", "-qm", "plan with two phases"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                set_status_call(&scene, "plan:demo#phase-2", "done");
                fgos_supervision::pending::PendingStore::under(&scene.project)
                    .record(
                        "demo",
                        &fgos_supervision::portfolio::PendingWiden {
                            phase: "1".into(),
                            paths: vec!["src/b.rs".into()],
                            criterion: 1,
                        },
                    )
                    .unwrap();

                let out = scene.checkpoint().unwrap();
                assert_eq!(out.answer.widens, ["demo"], "{out:?}");
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                let landed = git(
                    &scene.project,
                    &["show", &format!("{}:{plan_path}", out.main_sha)],
                );
                let phase_one = landed.lines().find(|l| l.starts_with("| 1 |")).unwrap();
                assert!(phase_one.contains("src/b.rs"), "{landed}");
            },
        );
    }

    #[test]
    fn a_draft_plan_on_the_trunk_set_ready_in_the_store_is_checkpointed_with_no_question_over_real_history(
    ) {
        run_in_child(
            "verb::a_draft_plan_on_the_trunk_set_ready_in_the_store_is_checkpointed_with_no_question_over_real_history",
            || {
                let scene = RepoScene::new("draft-then-ready");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                let plan_path = "plans/demo/plan.md";
                fs::write(
                    scene.project.join(plan_path),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(&scene.project, plan_path, ROLE, "att-own", 30_000).unwrap();
                set_status_call(&scene, "plan:demo", "ready");
                let out = scene.checkpoint().unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                let landed = git(
                    &scene.project,
                    &["show", &format!("{}:{plan_path}", out.main_sha)],
                );
                assert!(landed.contains("status: ready"), "{landed}");
                let ledger = RenderLedger::read(&scene.project).unwrap();
                assert!(ledger.asked.is_empty(), "{:?}", ledger.asked);
            },
        );
    }

    #[test]
    fn a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_at_the_checkpoint() {
        run_in_child(
            "verb::a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_at_the_checkpoint",
            || {
                let scene = RepoScene::new("close-cited");
                let (open, queued) = ("p-fghijklmno", "p-fghijklmnp");
                let open_path = scene.add_row(open, "To close", "to-close");
                let queued_path = scene.add_row(queued, "Queued", "queued");
                set_status_call(&scene, queued, "todo");
                assert_eq!(scene.view().items[open].status, "backlog");
                assert_eq!(scene.view().items[queued].status, "todo");
                let plan_path = running_plan(&scene, "demo", &[open, queued], "");
                assert!(scene.project.join(&open_path).exists());
                assert!(scene.project.join(&queued_path).exists());

                // The lead sets the plan done in the store alone: its file still says running.
                set_status_call(&scene, "plan:demo", "done");
                assert!(fs::read_to_string(scene.project.join(&plan_path))
                    .unwrap()
                    .contains("status: running"));
                let out = scene.checkpoint().unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                let mut closed = out.answer.closed.clone();
                closed.sort();
                assert_eq!(closed, [open, queued], "{out:?}");
                for id in [open, queued] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                let reasons: Vec<Option<String>> = scene
                    .events()
                    .iter()
                    .filter_map(|e| match e {
                        Event::StatusSet(s)
                            if s.status == "done" && s.id.starts_with("p-fghijklmn") =>
                        {
                            Some(s.reason.clone())
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(reasons.len(), 2, "{reasons:?}");
                assert!(
                    reasons
                        .iter()
                        .all(|r| r.as_deref().is_some_and(|r| r.contains("plan:demo"))),
                    "{reasons:?}"
                );
                for archived in [
                    "plans/backlog-archive/p-fghijklmno-to-close.md",
                    "plans/backlog-archive/p-fghijklmnp-queued.md",
                ] {
                    let landed = git(
                        &scene.project,
                        &["show", &format!("{}:{archived}", out.main_sha)],
                    );
                    assert!(landed.contains("status: done"), "{archived}: {landed}");
                }
                assert!(!scene.project.join(&open_path).exists());
                assert!(!scene.project.join(&queued_path).exists());
                let plan = git(
                    &scene.project,
                    &["show", &format!("{}:{plan_path}", out.main_sha)],
                );
                assert!(plan.contains("status: done"), "{plan}");
                let index = git(
                    &scene.project,
                    &["show", &format!("{}:plans/backlog.md", out.main_sha)],
                );
                assert!(
                    index.contains("(backlog-archive/p-fghijklmno-to-close.md)"),
                    "{index}"
                );
            },
        );
    }

    const OPEN_ROW: &str = "p-fghijklmno";
    const QUEUED_ROW: &str = "p-fghijklmnp";
    const OPEN_ARCHIVED: &str = "plans/backlog-archive/p-fghijklmno-to-close.md";
    const QUEUED_ARCHIVED: &str = "plans/backlog-archive/p-fghijklmnp-queued.md";

    /// A project with a `backlog` row and a `todo` row cited by the running plan `demo` (whose frontmatter also holds
    /// `front`), and a second running plan `other` that cites nothing. The plan paths come back as `(demo, other)`.
    fn two_running_plans(scene: &RepoScene, front: &str) -> (String, String) {
        scene.add_row(OPEN_ROW, "To close", "to-close");
        scene.add_row(QUEUED_ROW, "Queued", "queued");
        set_status_call(scene, QUEUED_ROW, "todo");
        let demo = running_plan(scene, "demo", &[OPEN_ROW, QUEUED_ROW], front);
        let other = running_plan(scene, "other", &[], "");
        (demo, other)
    }

    /// A checkpoint after the plan file `path` was edited by hand.
    fn land_path(scene: &RepoScene, path: &str) -> Result<Landed, CheckpointRefusal> {
        let _ = path;
        scene.checkpoint()
    }

    /// The body of the plan file edited, so a land of it has a change to commit.
    fn touch_plan(scene: &RepoScene, path: &str, label: &str) {
        let text = fs::read_to_string(scene.project.join(path)).unwrap();
        let body = text.lines().last().unwrap().to_owned();
        fs::write(
            scene.project.join(path),
            text.replace(&body, &format!("# {label}")),
        )
        .unwrap();
    }

    fn landed(scene: &RepoScene, sha: &str, path: &str) -> String {
        git(&scene.project, &["show", &format!("{sha}:{path}")])
    }

    #[test]
    fn a_plan_the_store_calls_done_closes_its_rows_when_a_checkpoint_carries_another_plans_edit() {
        run_in_child(
            "verb::a_plan_the_store_calls_done_closes_its_rows_when_a_checkpoint_carries_another_plans_edit",
            || {
                let scene = RepoScene::new("close-by-other-plan");
                let (_, other) = two_running_plans(&scene, "");
                set_status_call(&scene, "plan:demo", "done");
                touch_plan(&scene, &other, "Other edited");
                let out = land_path(&scene, &other).unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                for id in [OPEN_ROW, QUEUED_ROW] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                for archived in [OPEN_ARCHIVED, QUEUED_ARCHIVED] {
                    assert!(landed(&scene, &out.main_sha, archived).contains("status: done"));
                }
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
                assert!(landed(&scene, &out.main_sha, &other).contains("status: running"));
                let reasons: Vec<Option<String>> = scene
                    .events()
                    .iter()
                    .filter_map(|e| match e {
                        Event::StatusSet(s) if s.status == "done" && s.id.starts_with("p-fghijklmn") => {
                            Some(s.reason.clone())
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(reasons.len(), 2, "{reasons:?}");
                assert!(reasons.iter().all(|r| r.as_deref().is_some_and(|r| r.contains("plan:demo"))));
            },
        );
    }

    #[test]
    fn a_plan_the_store_calls_done_closes_its_rows_at_the_checkpoint_after_a_branch_land() {
        run_in_child(
            "verb::a_plan_the_store_calls_done_closes_its_rows_at_the_checkpoint_after_a_branch_land",
            || {
                let scene = RepoScene::new("close-by-branch");
                let (_, other) = two_running_plans(&scene, "");
                set_status_call(&scene, "plan:demo", "done");
                branch_editing(&scene, &other);
                let out = land_feat(&scene).unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                for id in [OPEN_ROW, QUEUED_ROW] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                for archived in [OPEN_ARCHIVED, QUEUED_ARCHIVED] {
                    assert!(landed(&scene, &out.main_sha, archived).contains("status: done"));
                }
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
            },
        );
    }

    #[test]
    fn a_blocked_row_holds_its_plan_back_named_in_the_warnings_and_the_checkpoint_still_lands() {
        run_in_child(
            "verb::a_blocked_row_holds_its_plan_back_named_in_the_warnings_and_the_checkpoint_still_lands",
            || {
                let scene = RepoScene::new("blocked-row");
                let (demo, other) = two_running_plans(&scene, "");
                set_status_call(&scene, QUEUED_ROW, "blocked");
                set_status_call(&scene, "plan:demo", "done");

                // The plan's own hand edit is held with it: the checkpoint lands the rest and names the row.
                touch_plan(&scene, &demo, "Demo edited");
                touch_plan(&scene, &other, "Other edited");
                let out = land_path(&scene, &other).unwrap();
                let warning = out.answer.warnings.join("\n");
                assert!(
                    warning.contains("demo") && warning.contains(QUEUED_ROW) && warning.contains("transition-not-allowed"),
                    "the held plan and its row are named: {warning}"
                );
                assert!(!out.answer.paths.contains(&demo), "a held plan's file is not landed: {out:?}");
                assert!(out.answer.paths.contains(&other), "{out:?}");
                assert!(landed(&scene, &out.main_sha, &other).contains("Other edited"));
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: running"));
                let index = landed(&scene, &out.main_sha, "plans/backlog.md");
                assert!(index.contains("[demo](demo/plan.md) (running)"), "{index}");
                assert_eq!(scene.view().items[OPEN_ROW].status, "backlog");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "blocked");
                let ledger = RenderLedger::read(&scene.project).unwrap();
                assert!(
                    ledger
                        .renders
                        .get("plan:demo")
                        .is_none_or(|last| !last.text.contains("status: done")),
                    "a held plan keeps its last render record"
                );

                // Once the row can close, the next checkpoint renders the plan done and closes both rows.
                set_status_call(&scene, QUEUED_ROW, "todo");
                touch_plan(&scene, &other, "Other edited again");
                let out = land_path(&scene, &other).unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                for id in [OPEN_ROW, QUEUED_ROW] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
            },
        );
    }

    // ---- a done plan whose file the load skips is held together with its rows ----

    /// A valid row file the store does not hold: the index is then the generator's to write, not the store's.
    fn row_the_store_lacks(scene: &RepoScene) {
        let path = "plans/backlog/p-aaaaaaaaaa-existing.md";
        fs::write(
            scene.project.join(path),
            item_text("p-aaaaaaaaaa", "Existing"),
        )
        .unwrap();
        git(&scene.project, &["add", path]);
        git(&scene.project, &["commit", "-qm", "row the store lacks"]);
        git(&scene.project, &["push", "-q", "origin", "trunk"]);
    }

    fn render_ledger_path(scene: &RepoScene) -> PathBuf {
        scene.project.join(".fgos/cache/work-render.json")
    }

    fn set_parked(scene: &RepoScene, target: &str) {
        let call = DoorCall {
            sub: "set".into(),
            positional: vec![target.into()],
            status: Some("parked".into()),
            reason: Some("waiting".into()),
            lifts: Some(OPEN_ROW.into()),
            ..Default::default()
        };
        backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &scene.caller()).unwrap();
    }

    fn assert_row_open(scene: &RepoScene, sha: &str, id: &str, slug: &str) {
        assert_ne!(scene.view().items[id].status, "done", "{id}");
        let text = landed(scene, sha, &format!("plans/backlog/{id}-{slug}.md"));
        assert!(!text.contains("status: done"), "{id}: {text}");
    }

    /// Plan `demo` turns `done` while this machine's render ledger is older than the trunk's file, as after another
    /// machine rendered it last: `parked` changes only phase 1 between the two renders, else the plan's own status.
    fn another_machines_render(generator: bool, parked: bool) {
        let scene = RepoScene::new(&format!("other-render-{generator}-{parked}"));
        if generator {
            row_the_store_lacks(&scene);
        }
        scene.add_row(OPEN_ROW, "To close", "to-close");
        let plan_path = "plans/demo/plan.md";
        fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
        fs::write(
            scene.project.join(plan_path),
            format!("---\nstatus: ready\nsource:\n  - {OPEN_ROW}\n---\n\n## Phases\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `src/a.rs` | 1 | draft |\n"),
        )
        .unwrap();
        publish_within(&scene.project, plan_path, ROLE, "att-own", 30_000).unwrap();
        set_status_call(&scene, "plan:demo", "ready");
        scene.checkpoint().unwrap();
        let claim = || {
            door_call(&scene, "claim", "plan:demo", Some("head:lead-demo"), None);
            set_status_call(&scene, "plan:demo", "running");
        };
        let older = if parked {
            claim();
            set_status_call(&scene, "plan:demo#phase-1", "running");
            scene.checkpoint().unwrap();
            let older = fs::read(render_ledger_path(&scene)).unwrap();
            set_parked(&scene, "plan:demo#phase-1");
            older
        } else {
            let older = fs::read(render_ledger_path(&scene)).unwrap();
            claim();
            older
        };
        scene.checkpoint().unwrap();
        let newer = fs::read(render_ledger_path(&scene)).unwrap();
        fs::write(render_ledger_path(&scene), older).unwrap();
        if parked {
            set_status_call(&scene, "plan:demo#phase-1", "done");
        }
        set_status_call(&scene, "plan:demo", "done");
        let third = "plans/third/plan.md";
        fs::create_dir_all(scene.project.join("plans/third")).unwrap();
        fs::write(
            scene.project.join(third),
            "---\nstatus: draft\n---\n\n# Third\n",
        )
        .unwrap();

        let out = scene.checkpoint().unwrap();
        let warning = out.answer.warnings.join("\n");
        assert!(
            warning.contains("plan demo was held back"),
            "generator={generator} parked={parked}: {out:?}"
        );
        let reason = if parked {
            "plans/demo/plan.md"
        } else {
            "claim-not-held"
        };
        assert!(warning.contains(reason), "{warning}");
        assert!(out.answer.closed.is_empty(), "{out:?}");
        assert!(out.answer.paths.contains(&third.to_owned()), "{out:?}");
        assert!(!out.answer.paths.contains(&plan_path.to_owned()), "{out:?}");
        assert!(landed(&scene, &out.main_sha, plan_path).contains("status: running"));
        assert_row_open(&scene, &out.main_sha, OPEN_ROW, "to-close");

        // The machine that rendered the plan last runs the next checkpoint.
        fs::write(render_ledger_path(&scene), newer).unwrap();
        let out = scene.checkpoint().unwrap();
        assert!(out.answer.warnings.is_empty(), "{out:?}");
        assert_eq!(scene.view().items[OPEN_ROW].status, "done");
        assert!(landed(&scene, &out.main_sha, plan_path).contains("status: done"));
        assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
    }

    #[test]
    fn a_done_plan_last_rendered_elsewhere_is_held_with_its_row_generator_index() {
        run_in_child(
            "verb::a_done_plan_last_rendered_elsewhere_is_held_with_its_row_generator_index",
            || another_machines_render(true, false),
        );
    }

    #[test]
    fn a_done_plan_last_rendered_elsewhere_is_held_with_its_row_store_index() {
        run_in_child(
            "verb::a_done_plan_last_rendered_elsewhere_is_held_with_its_row_store_index",
            || another_machines_render(false, false),
        );
    }

    #[test]
    fn a_done_plan_with_a_phase_parked_elsewhere_is_held_with_its_row_generator_index() {
        run_in_child(
            "verb::a_done_plan_with_a_phase_parked_elsewhere_is_held_with_its_row_generator_index",
            || another_machines_render(true, true),
        );
    }

    #[test]
    fn a_done_plan_with_a_phase_parked_elsewhere_is_held_with_its_row_store_index() {
        run_in_child(
            "verb::a_done_plan_with_a_phase_parked_elsewhere_is_held_with_its_row_store_index",
            || another_machines_render(false, true),
        );
    }

    /// An uncommitted edit of the plan's `lead`, which the load refuses.
    fn edit_lead(scene: &RepoScene, dir: &str) {
        let path = scene.project.join(format!("plans/{dir}/plan.md"));
        let text = fs::read_to_string(&path).unwrap();
        let edited = text.replace(&format!("head:lead-{dir}"), "head:lead-other");
        assert_ne!(edited, text);
        fs::write(path, edited).unwrap();
    }

    fn revert(scene: &RepoScene, path: &str) {
        git(&scene.project, &["checkout", "--", path]);
    }

    fn two_skipped_plans(generator: bool) {
        let scene = RepoScene::new(&format!("two-skipped-{generator}"));
        if generator {
            row_the_store_lacks(&scene);
        }
        scene.add_row(OPEN_ROW, "To close", "to-close");
        scene.add_row(QUEUED_ROW, "Queued", "queued");
        let demo = running_plan(&scene, "demo", &[OPEN_ROW], "");
        let beta = running_plan(&scene, "beta", &[QUEUED_ROW], "");
        let other = running_plan(&scene, "other", &[], "");
        set_status_call(&scene, "plan:demo", "done");
        set_status_call(&scene, "plan:beta", "done");
        edit_lead(&scene, "demo");
        edit_lead(&scene, "beta");
        touch_plan(&scene, &other, "Other edited");

        let out = scene.checkpoint().unwrap();
        let warning = out.answer.warnings.join("\n");
        for dir in ["demo", "beta"] {
            assert!(
                warning.contains(&format!("plan {dir} was held back")),
                "{out:?}"
            );
        }
        assert!(warning.contains("claim-not-held"), "{warning}");
        assert!(out.answer.closed.is_empty(), "{out:?}");
        assert!(landed(&scene, &out.main_sha, &other).contains("Other edited"));
        for plan in [&demo, &beta] {
            assert!(!out.answer.paths.contains(plan), "{out:?}");
            assert!(landed(&scene, &out.main_sha, plan).contains("status: running"));
        }
        assert_row_open(&scene, &out.main_sha, OPEN_ROW, "to-close");
        assert_row_open(&scene, &out.main_sha, QUEUED_ROW, "queued");

        revert(&scene, &demo);
        revert(&scene, &beta);
        let out = scene.checkpoint().unwrap();
        assert!(out.answer.warnings.is_empty(), "{out:?}");
        for id in [OPEN_ROW, QUEUED_ROW] {
            assert_eq!(scene.view().items[id].status, "done", "{id}");
        }
        for plan in [&demo, &beta] {
            assert!(landed(&scene, &out.main_sha, plan).contains("status: done"));
        }
    }

    #[test]
    fn done_plans_whose_files_the_load_skips_are_held_and_the_rest_lands_generator_index() {
        run_in_child(
            "verb::done_plans_whose_files_the_load_skips_are_held_and_the_rest_lands_generator_index",
            || two_skipped_plans(true),
        );
    }

    #[test]
    fn done_plans_whose_files_the_load_skips_are_held_and_the_rest_lands_store_index() {
        run_in_child(
            "verb::done_plans_whose_files_the_load_skips_are_held_and_the_rest_lands_store_index",
            || two_skipped_plans(false),
        );
    }

    fn skipped_row_file(generator: bool) {
        let scene = RepoScene::new(&format!("skipped-row-{generator}"));
        if generator {
            row_the_store_lacks(&scene);
        }
        let (demo, other) = two_running_plans(&scene, "");
        set_status_call(&scene, "plan:demo", "done");
        let row = format!("plans/backlog/{OPEN_ROW}-to-close.md");
        let text = fs::read_to_string(scene.project.join(&row)).unwrap();
        let edited = text.replace("status: proposed", "status: blocked");
        assert_ne!(edited, text);
        fs::write(scene.project.join(&row), edited).unwrap();
        touch_plan(&scene, &other, "Other edited");

        let out = scene.checkpoint().unwrap();
        let warning = out.answer.warnings.join("\n");
        assert!(
            warning.contains("plan demo was held back")
                && warning.contains(OPEN_ROW)
                && warning.contains("transition-not-allowed"),
            "{out:?}"
        );
        assert!(out.answer.closed.is_empty(), "{out:?}");
        assert!(landed(&scene, &out.main_sha, &other).contains("Other edited"));
        assert!(landed(&scene, &out.main_sha, &demo).contains("status: running"));
        assert_eq!(scene.view().items[OPEN_ROW].status, "backlog");
        assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");

        revert(&scene, &row);
        let out = scene.checkpoint().unwrap();
        assert!(out.answer.warnings.is_empty(), "{out:?}");
        for id in [OPEN_ROW, QUEUED_ROW] {
            assert_eq!(scene.view().items[id].status, "done", "{id}");
        }
        assert!(landed(&scene, &out.main_sha, &demo).contains("status: done"));
    }

    #[test]
    fn a_skipped_row_file_holds_its_done_plan_and_the_plans_other_rows_generator_index() {
        run_in_child(
            "verb::a_skipped_row_file_holds_its_done_plan_and_the_plans_other_rows_generator_index",
            || skipped_row_file(true),
        );
    }

    #[test]
    fn a_skipped_row_file_holds_its_done_plan_and_the_plans_other_rows_store_index() {
        run_in_child(
            "verb::a_skipped_row_file_holds_its_done_plan_and_the_plans_other_rows_store_index",
            || skipped_row_file(false),
        );
    }

    #[derive(Clone, Copy, PartialEq)]
    enum HeldBy {
        /// The load skips `demo`'s file.
        Skip,
        /// The load skips `demo`'s file, which lists the shared row under `keepOpen`.
        SkipKeepOpen,
        /// The judge holds `demo`: a row it cites does not resolve, or (with the generator, which refuses any
        /// checkout citing a missing row) a row it cites cannot close.
        Judge,
    }

    /// `demo` and `zeta` are done and share a row; `demo` sorts first, so the judge lists that row under it alone.
    fn shared_row(generator: bool, by: HeldBy) {
        const MISSING: &str = "p-zzzzzzzzzz";
        let scene = RepoScene::new(&format!("shared-row-{generator}-{}", by as u8));
        if generator {
            row_the_store_lacks(&scene);
        }
        scene.add_row(OPEN_ROW, "To close", "to-close");
        scene.add_row(QUEUED_ROW, "Queued", "queued");
        set_status_call(&scene, QUEUED_ROW, "todo");
        let demo = match by {
            HeldBy::Skip => running_plan(&scene, "demo", &[OPEN_ROW, QUEUED_ROW], ""),
            HeldBy::SkipKeepOpen => running_plan(
                &scene,
                "demo",
                &[OPEN_ROW, QUEUED_ROW],
                &format!("keepOpen:\n  - {OPEN_ROW}\n"),
            ),
            HeldBy::Judge if generator => running_plan(&scene, "demo", &[OPEN_ROW, QUEUED_ROW], ""),
            HeldBy::Judge => running_plan(&scene, "demo", &[OPEN_ROW, MISSING], ""),
        };
        let zeta = running_plan(&scene, "zeta", &[OPEN_ROW], "");
        let other = running_plan(&scene, "other", &[], "");
        set_status_call(&scene, "plan:demo", "done");
        set_status_call(&scene, "plan:zeta", "done");
        if by != HeldBy::Judge {
            edit_lead(&scene, "demo");
        } else if generator {
            set_status_call(&scene, QUEUED_ROW, "blocked");
        }
        touch_plan(&scene, &other, "Other edited");

        let out = scene.checkpoint().unwrap();
        let warning = out.answer.warnings.join("\n");
        for dir in ["demo", "zeta"] {
            assert!(
                warning.contains(&format!("plan {dir} was held back")),
                "{out:?}"
            );
        }
        assert!(out.answer.closed.is_empty(), "{out:?}");
        assert!(landed(&scene, &out.main_sha, &other).contains("Other edited"));
        for plan in [&demo, &zeta] {
            assert!(landed(&scene, &out.main_sha, plan).contains("status: running"));
        }
        assert_row_open(&scene, &out.main_sha, OPEN_ROW, "to-close");
        assert_row_open(&scene, &out.main_sha, QUEUED_ROW, "queued");

        if by == HeldBy::Judge && generator {
            set_status_call(&scene, QUEUED_ROW, "todo");
        } else if by == HeldBy::Judge {
            scene.add_row(MISSING, "Found", "found");
            // The added row is a pending file: this checkpoint writes it, the next one can close it.
            scene.checkpoint().unwrap();
        } else {
            revert(&scene, &demo);
        }
        let out = scene.checkpoint().unwrap();
        assert!(out.answer.warnings.is_empty(), "{out:?}");
        assert_eq!(scene.view().items[OPEN_ROW].status, "done");
        for plan in [&demo, &zeta] {
            assert!(landed(&scene, &out.main_sha, plan).contains("status: done"));
        }
    }

    #[test]
    fn a_done_plan_sharing_a_row_with_a_skipped_plan_is_held_with_it_generator_index() {
        run_in_child(
            "verb::a_done_plan_sharing_a_row_with_a_skipped_plan_is_held_with_it_generator_index",
            || shared_row(true, HeldBy::Skip),
        );
    }

    #[test]
    fn a_done_plan_sharing_a_row_with_a_skipped_plan_is_held_with_it_store_index() {
        run_in_child(
            "verb::a_done_plan_sharing_a_row_with_a_skipped_plan_is_held_with_it_store_index",
            || shared_row(false, HeldBy::Skip),
        );
    }

    #[test]
    fn a_done_plan_closing_a_row_a_skipped_plan_keeps_open_is_held_with_it_generator_index() {
        run_in_child(
            "verb::a_done_plan_closing_a_row_a_skipped_plan_keeps_open_is_held_with_it_generator_index",
            || shared_row(true, HeldBy::SkipKeepOpen),
        );
    }

    #[test]
    fn a_done_plan_closing_a_row_a_skipped_plan_keeps_open_is_held_with_it_store_index() {
        run_in_child(
            "verb::a_done_plan_closing_a_row_a_skipped_plan_keeps_open_is_held_with_it_store_index",
            || shared_row(false, HeldBy::SkipKeepOpen),
        );
    }

    #[test]
    fn a_done_plan_sharing_a_row_with_a_plan_the_judge_holds_is_held_with_it_generator_index() {
        run_in_child(
            "verb::a_done_plan_sharing_a_row_with_a_plan_the_judge_holds_is_held_with_it_generator_index",
            || shared_row(true, HeldBy::Judge),
        );
    }

    #[test]
    fn a_done_plan_sharing_a_row_with_a_plan_the_judge_holds_is_held_with_it_store_index() {
        run_in_child(
            "verb::a_done_plan_sharing_a_row_with_a_plan_the_judge_holds_is_held_with_it_store_index",
            || shared_row(false, HeldBy::Judge),
        );
    }

    #[test]
    fn a_row_under_keep_open_is_untouched_when_the_store_alone_calls_its_plan_done() {
        run_in_child(
            "verb::a_row_under_keep_open_is_untouched_when_the_store_alone_calls_its_plan_done",
            || {
                let scene = RepoScene::new("keep-open");
                let (demo, _) =
                    two_running_plans(&scene, &format!("keepOpen:\n  - {QUEUED_ROW}\n"));
                set_status_call(&scene, "plan:demo", "done");
                let out = land_path(&scene, &demo).unwrap();
                assert_eq!(scene.view().items[OPEN_ROW].status, "done");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");
                assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
                let kept = "plans/backlog/p-fghijklmnp-queued.md";
                assert!(landed(&scene, &out.main_sha, kept).contains("status: todo"));
                assert!(landed(&scene, &out.main_sha, &demo).contains("status: done"));
            },
        );
    }

    #[test]
    fn a_row_under_keep_open_is_untouched_when_a_checkpoint_carries_another_plans_edit() {
        run_in_child(
            "verb::a_row_under_keep_open_is_untouched_when_a_checkpoint_carries_another_plans_edit",
            || {
                let scene = RepoScene::new("keep-open-other-plan");
                let (_, other) =
                    two_running_plans(&scene, &format!("keepOpen:\n  - {QUEUED_ROW}\n"));
                set_status_call(&scene, "plan:demo", "done");
                touch_plan(&scene, &other, "Other edited");
                let out = land_path(&scene, &other).unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                assert_eq!(scene.view().items[OPEN_ROW].status, "done");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");
                assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
                let kept = "plans/backlog/p-fghijklmnp-queued.md";
                assert!(landed(&scene, &out.main_sha, kept).contains("status: todo"));
                assert!(
                    landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done")
                );
            },
        );
    }

    /// A branch `feat` that edits the plan `other` alone, left unlanded, with the checkout back on `trunk`.
    fn branch_editing(scene: &RepoScene, other: &str) {
        git(&scene.project, &["checkout", "-qb", "feat"]);
        touch_plan(scene, other, "Other edited on a branch");
        git(&scene.project, &["commit", "-qam", "edit the other plan"]);
        git(&scene.project, &["checkout", "-q", "trunk"]);
    }

    /// `feat` landed through the land door, then one checkpoint.
    fn land_feat(scene: &RepoScene) -> Result<Landed, CheckpointRefusal> {
        scene
            .land_plain(
                &scene.project,
                &LandCommand {
                    branch: Some("feat".into()),
                    message: "land feat".into(),
                    ..LandCommand::default()
                },
                "att-own",
            )
            .map_err(|why| CheckpointRefusal {
                code: why.code,
                detail: why.detail,
            })?;
        scene.checkpoint()
    }

    #[test]
    fn a_row_under_keep_open_is_untouched_at_the_checkpoint_after_a_branch_land() {
        run_in_child(
            "verb::a_row_under_keep_open_is_untouched_at_the_checkpoint_after_a_branch_land",
            || {
                let scene = RepoScene::new("keep-open-branch");
                let (_, other) =
                    two_running_plans(&scene, &format!("keepOpen:\n  - {QUEUED_ROW}\n"));
                set_status_call(&scene, "plan:demo", "done");
                branch_editing(&scene, &other);
                let out = land_feat(&scene).unwrap();
                assert!(out.answer.warnings.is_empty(), "{out:?}");
                assert_eq!(scene.view().items[OPEN_ROW].status, "done");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");
                assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
                let kept = "plans/backlog/p-fghijklmnp-queued.md";
                assert!(landed(&scene, &out.main_sha, kept).contains("status: todo"));
                assert!(
                    landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done")
                );
            },
        );
    }

    #[test]
    fn a_checkpoint_after_a_branch_land_holds_a_plan_whose_row_is_blocked_and_still_lands() {
        run_in_child(
            "verb::a_checkpoint_after_a_branch_land_holds_a_plan_whose_row_is_blocked_and_still_lands",
            || {
                let scene = RepoScene::new("blocked-row-branch");
                let (_, other) = two_running_plans(&scene, "");
                set_status_call(&scene, QUEUED_ROW, "blocked");
                set_status_call(&scene, "plan:demo", "done");
                branch_editing(&scene, &other);
                let out = land_feat(&scene).expect("another plan's row never stops a checkpoint");
                let warning = out.answer.warnings.join("\n");
                assert!(warning.contains("demo") && warning.contains(QUEUED_ROW), "{warning}");
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: running"));
                assert!(landed(&scene, &out.main_sha, &other).contains("Other edited on a branch"));
                assert_eq!(scene.view().items[OPEN_ROW].status, "backlog");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "blocked");
            },
        );
    }

    /// A second checkpoint that starts while the first one settles waits for the merge slot, and once it runs it
    /// renders over the first one's import and close, never back over them.
    #[test]
    fn a_checkpoint_started_while_another_settles_waits_and_cannot_revert_its_import() {
        run_in_child(
            "verb::a_checkpoint_started_while_another_settles_waits_and_cannot_revert_its_import",
            || {
                let scene = RepoScene::new("between-publish-and-settle");
                let row_a = scene.add_row("p-ghijklmnop", "Original title", "orig-title");
                let row_close = scene.add_row("p-closeaaaaa", "To close", "to-close");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::create_dir_all(scene.project.join("plans/other")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: running\nsource:\n  - p-closeaaaaa\n---\n\n# Demo\n",
                )
                .unwrap();
                fs::write(
                    scene.project.join("plans/other/plan.md"),
                    "---\nstatus: draft\n---\n\n# Other\n",
                )
                .unwrap();
                scene.checkpoint().unwrap();

                // The store moves `row_a`'s waitingOn (a both-sides question once the file moves it too), and
                // `row_close` is delivered at the last stage, so the demo plan turning `done` closes it.
                scene.set_item("p-ghijklmnop", Some("store prio"));
                {
                    let log = StoreItemLog::open(&scene.project, "att-own").unwrap();
                    let base = scene.view().version("p-closeaaaaa").to_owned();
                    let writer = Writer {
                        kind: Some("person".into()),
                        session_id: None,
                        handle: "sam".into(),
                        roles: vec![],
                        persona: None,
                        pane: None,
                        machine: "m-test".into(),
                        author: None,
                        commit: None,
                    };
                    log.append(&Event::StatusSet(StatusSet {
                        id: "p-closeaaaaa".into(),
                        status: "delivered".into(),
                        status_b: None,
                        status_c: None,
                        status_category: "active".into(),
                        reason: None,
                        park_reason: None,
                        not_before: None,
                        waiting_on: None,
                        envelope: Envelope {
                            writer: writer.clone(),
                            base_version: base,
                            idempotency_key: "deliver-close".into(),
                            at: "2026-12-10T00:00:00Z".into(),
                            claim_epoch: None,
                        },
                    }))
                    .unwrap();
                    log.append(&Event::StageSet(StageSet {
                        id: "p-closeaaaaa".into(),
                        stage: "execute".into(),
                        step: None,
                        workflow: None,
                        workflow_digest: None,
                        envelope: Envelope {
                            writer,
                            base_version: "deliver-close".into(),
                            idempotency_key: "deliver-close-stage".into(),
                            at: "2026-12-10T00:00:00Z".into(),
                            claim_epoch: None,
                        },
                    }))
                    .unwrap();
                }

                // Checkpoint A takes: (1) a valid hand edit of `row_a`'s title, (2) a both-sides edit of its
                // waitingOn, and (3) `plans/demo/plan.md` turning `done` citing `row_close`.
                let row_a_text = fs::read_to_string(scene.project.join(&row_a)).unwrap();
                fs::write(
                    scene.project.join(&row_a),
                    row_a_text
                        .replace("title: Original title", "title: A's import")
                        .replace("\n---\n", "\nwaitingOn: branch edit\n---\n"),
                )
                .unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: done\nsource:\n  - p-closeaaaaa\n---\n\n# Demo\n",
                )
                .unwrap();

                // A's record port is the real one but for its owner question (recorded here) and its settle, which
                // starts checkpoint B on its own thread first, while A still holds the merge slot.
                let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
                let b_done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                type CheckpointB = std::thread::JoinHandle<(std::time::Instant, String)>;
                let b_handle: std::sync::Arc<std::sync::Mutex<Option<CheckpointB>>> =
                    std::sync::Arc::default();
                let settle_finished = std::sync::Arc::new(std::sync::Mutex::new(None));

                let log_a = StoreItemLog::open(&scene.project, "att-own").unwrap();
                let registry_a = super::backlog_door::CompiledRegistry {
                    root: scene.project.clone(),
                };
                let pending_a = PendingFileStore::under(&scene.project);
                let widens_a = fgos_supervision::pending::PendingStore::under(&scene.project);
                let asked_a = std::sync::Arc::clone(&asked);
                let ask_a = |q: &super::backlog_checkpoint::OwnerQuestion| {
                    asked_a.lock().unwrap().push(q.clone());
                    Ok(())
                };
                let door_a = super::backlog_door::Door {
                    log: &log_a,
                    caller: &TestCaller("att-own"),
                    registry: &registry_a,
                    clock: &super::backlog_door::SystemClock,
                    claims: &NoClaimsTest,
                    pending: &pending_a,
                };
                let env_a = super::backlog_checkpoint::CheckpointEnv {
                    door: &door_a,
                    main: &scene.project,
                    ask: &ask_a,
                };
                let refused = |code: &str, detail: String| CheckpointRefusal {
                    code: code.to_owned(),
                    detail,
                };
                let hold_a = || {
                    super::backlog_host::hold_write(&scene.project)
                        .map_err(|e| refused(&e.code, e.detail))
                };
                let pending_fn = || {
                    pending_a
                        .list()
                        .map_err(|why| refused("pending-file-unreadable", why))
                };
                let widens_fn = || {
                    widens_a
                        .read_all()
                        .map_err(|why| refused("pending-widen-unreadable", why))
                };
                let frozen_a: std::cell::RefCell<Vec<(u64, Event)>> = Default::default();
                let freeze_a = || {
                    *frozen_a.borrow_mut() = log_a.read_since(0).unwrap();
                    Ok(())
                };
                let hold_record_a = hold_a;
                let hold_slot_a = || {
                    super::backlog_host::hold_checkpoint(&scene.project)
                        .map_err(|e| refused(&e.code, e.detail))
                };
                let load_a = |req: &super::backlog_checkpoint::CheckpointRequest<'_>| {
                    super::backlog_checkpoint::checkpoint_load(&env_a, req, None)
                };
                let snapshot_a = super::backlog_checkpoint::StoreSnapshot::default();
                let done_a = |root: &Path| {
                    super::backlog_checkpoint::checkpoint_done_plans(&env_a, &snapshot_a, root)
                };
                let close_a = |plans: &[super::backlog_checkpoint::PlanRows]| {
                    super::backlog_checkpoint::checkpoint_close_items(&env_a, &snapshot_a, plans)
                };
                let project_b = scene.project.clone();
                let remote_b = scene.remote.clone();
                let state_b = scene.state.clone();
                let b_done_flag = std::sync::Arc::clone(&b_done);
                let b_handle_slot = std::sync::Arc::clone(&b_handle);
                let settle_finished_a = std::sync::Arc::clone(&settle_finished);
                let settle_a = |s: &super::backlog_checkpoint::Settlement<'_>| {
                    // B's own edit, then B itself, right as A enters settle (before A settles its store writes).
                    fs::write(
                        project_b.join("plans/other/plan.md"),
                        "---\nstatus: draft\n---\n\n# Other B\n",
                    )
                    .unwrap();
                    let (project_b, remote_b, state_b) =
                        (project_b.clone(), remote_b.clone(), state_b.clone());
                    let b_done_flag = std::sync::Arc::clone(&b_done_flag);
                    let handle = std::thread::spawn(move || {
                        let scene_b = RepoScene::borrowed(project_b, remote_b, state_b);
                        let out = scene_b.checkpoint().expect("checkpoint B lands");
                        let done_at = std::time::Instant::now();
                        b_done_flag.store(true, Ordering::SeqCst);
                        (done_at, out.main_sha)
                    });
                    *b_handle_slot.lock().unwrap() = Some(handle);
                    // B must still wait on the merge slot while A settles.
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    assert!(
                        !b_done.load(Ordering::SeqCst),
                        "checkpoint B must wait on the merge slot while checkpoint A settles"
                    );
                    let res = super::backlog_checkpoint::checkpoint_settle(
                        &env_a,
                        &pending_a,
                        s,
                        &frozen_a.borrow(),
                        &hold_record_a,
                    );
                    *settle_finished_a.lock().unwrap() = Some(std::time::Instant::now());
                    res
                };
                let caller_a = CheckpointCaller {
                    handle: "att-own".into(),
                    roles: Vec::new(),
                    machine: "m-test".into(),
                    is_agent: true,
                };
                let out_a = scene.with_ports(&scene.project, "att-own", |ports, driver, repo| {
                    let index_a = |root: &Path, committing: &[String]| {
                        portfolio::backlog_index(
                            driver,
                            repo,
                            root,
                            committing,
                            &portfolio::IndexLens::none(),
                        )
                    };
                    let port_a = super::backlog_checkpoint::CheckpointPort {
                        caller: &caller_a,
                        hold: &hold_slot_a,
                        freeze: &freeze_a,
                        pending: &pending_fn,
                        widens: &widens_fn,
                        artifacts: &|| Ok(Default::default()),
                        done_plans: &done_a,
                        load: &load_a,
                        close_items: &close_a,
                        settle: &settle_a,
                        classify: &portfolio::classify_backlog_ref,
                        index: &index_a,
                    };
                    checkpoint(ports, &port_a, None)
                });
                let out_a = out_a.expect("checkpoint A lands");
                assert!(out_a.warnings.is_empty(), "{out_a:?}");
                let a_sha = out_a.main_sha.clone().expect("A committed");

                let (b_finished, b_sha) = b_handle
                    .lock()
                    .unwrap()
                    .take()
                    .expect("checkpoint B spawned")
                    .join()
                    .expect("checkpoint B joined");
                let a_settled = settle_finished.lock().unwrap().expect("A settled");
                assert!(
                    b_finished >= a_settled,
                    "checkpoint B must finish only after checkpoint A finishes settling"
                );
                assert_ne!(a_sha, b_sha, "B landed its own edit");
                assert!(git(
                    &scene.project,
                    &["show", &format!("{b_sha}:plans/other/plan.md")]
                )
                .contains("# Other B"));
                let row_at_b = git(&scene.project, &["show", &format!("{b_sha}:{row_a}")]);
                assert!(
                    row_at_b.contains("title: A's import"),
                    "checkpoint B must not revert A's import: {row_at_b}"
                );
                assert!(
                    row_at_b.contains("waitingOn: store prio"),
                    "the store's value wins over the both-sides edit: {row_at_b}"
                );
                let archived_close = "plans/backlog-archive/p-closeaaaaa-to-close.md";
                let archived_text = git(
                    &scene.project,
                    &["show", &format!("{b_sha}:{archived_close}")],
                );
                assert!(
                    archived_text.contains("status: done"),
                    "the cited row's close and archive move are settled before B reads them: {archived_text}"
                );
                assert!(
                    !scene.project.join(&row_close).exists(),
                    "archived source path must be removed"
                );
                let view = scene.view();
                assert_eq!(view.items["p-ghijklmnop"].title, "A's import");
                assert_eq!(
                    view.items["p-ghijklmnop"].waiting_on.as_deref(),
                    Some("store prio")
                );
                assert_eq!(view.items["p-closeaaaaa"].status, "done");
                assert_eq!(
                    asked.lock().unwrap().len(),
                    1,
                    "the both-sides owner question is asked once, by A, before B runs"
                );
            },
        );
    }

    #[test]
    fn reverse_load_imports_person_only_transition_for_owner_and_skips_it_for_agent() {
        run_in_child(
            "verb::reverse_load_imports_person_only_transition_for_owner_and_skips_it_for_agent",
            || {
                let scene = RepoScene::new("writer-identity");
                let row_path = scene.add_row("p-pausedaaaa", "Paused row", "paused-row");
                for status in ["todo", "paused"] {
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec!["p-pausedaaaa".into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(
                        &scene.project,
                        RepoScene::shipped,
                        &call,
                        &scene.caller(),
                    )
                    .unwrap();
                }
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                scene.checkpoint().unwrap();
                assert_eq!(scene.view().items["p-pausedaaaa"].status, "paused");

                // Hand edit paused -> todo (in-flight in markdown frontmatter, person-only in vocabulary).
                let paused_text = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                let edited = paused_text.replace("status: paused", "status: in-flight");
                fs::write(scene.project.join(&row_path), &edited).unwrap();

                // 1. Agent caller injected through the same seam: the file is skipped, transition-not-allowed
                // (person-only), and the checkpoint goes on.
                let agent_caller = CheckpointCaller {
                    handle: "agent@m-test".into(),
                    roles: vec!["lead:P09".into()],
                    machine: "m-test".into(),
                    is_agent: true,
                };
                let out = scene
                    .checkpoint_as(&scene.project, "att-own", agent_caller)
                    .expect("one refused file never stops the checkpoint");
                assert_skipped(&out, &row_path, "transition-not-allowed");
                assert_eq!(scene.view().items["p-pausedaaaa"].status, "paused");

                // 2. Person caller carried through load and settle imports paused -> todo even when the process
                // environment holds an agent session / unminted state root (never re-resolved at settle).
                std::env::set_var("CLAUDE_CODE_SESSION_ID", "sess-agent-env");
                let empty_state = scene.root.join("empty-state");
                fs::create_dir_all(&empty_state).unwrap();
                fs::set_permissions(&empty_state, fs::Permissions::from_mode(0o700)).unwrap();
                std::env::set_var("FGOS_STATE_ROOT", &empty_state);
                let owner_caller = CheckpointCaller {
                    handle: "owner@m-test".into(),
                    roles: vec!["work:tsk-4f2a7q9zb3".into()],
                    machine: "m-test".into(),
                    is_agent: false,
                };
                let outcome = scene
                    .checkpoint_as(&scene.project, "att-own", owner_caller)
                    .expect("carried person caller must succeed at both load and settle");
                assert!(outcome.answer.warnings.is_empty(), "{outcome:?}");
                assert!(outcome.answer.skipped.is_empty(), "{outcome:?}");
                assert_eq!(scene.view().items["p-pausedaaaa"].status, "todo");
                let last_env = scene.events().last().unwrap().envelope().clone();
                assert_eq!(last_env.writer.handle, "owner@m-test");
                assert_eq!(
                    last_env.writer.roles,
                    vec!["work:tsk-4f2a7q9zb3".to_owned()]
                );
                assert_eq!(last_env.writer.machine, "m-test");
                assert_eq!(last_env.writer.kind.as_deref(), Some("person"));
            },
        );
    }

    #[test]
    fn unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent() {
        run_in_child(
            "verb::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent",
            || {
                let scene = RepoScene::new("unresolvable-caller");
                let row_path = scene.add_row("p-pausedbbbb", "Paused row", "paused-row-2");
                for status in ["todo", "paused"] {
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec!["p-pausedbbbb".into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(
                        &scene.project,
                        RepoScene::shipped,
                        &call,
                        &scene.caller(),
                    )
                    .unwrap();
                }
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                scene.checkpoint().unwrap();

                // When the state root has a minted machine id but IdentityCaller fails (no session key and
                // unreadable pid), the unresolved fallback keeps the machine id and fails closed as agent.
                for var in [
                    "FGOS_SESSION_ID",
                    "CLAUDE_CODE_SESSION_ID",
                    "CODEX_THREAD_ID",
                    "PI_SESSION_ID",
                ] {
                    std::env::remove_var(var);
                }
                let minted_id = fgos_identity::machine_info(&scene.state).unwrap().id;
                let with_minted = resolve_checkpoint_caller_at(&scene.state, u32::MAX, "att-own");
                assert!(with_minted.is_agent);
                assert_eq!(with_minted.handle, "att-own");
                assert_eq!(with_minted.machine, minted_id);

                // Point FGOS_STATE_ROOT to an unminted directory so IdentityCaller cannot resolve the caller.
                let unminted = scene.root.join("unminted-state");
                fs::create_dir_all(&unminted).unwrap();
                fs::set_permissions(&unminted, fs::Permissions::from_mode(0o700)).unwrap();
                let resolved =
                    resolve_checkpoint_caller_at(&unminted, std::process::id(), "att-own");
                assert!(
                    resolved.is_agent,
                    "unresolvable caller must fail closed as agent"
                );
                assert_eq!(resolved.handle, "att-own");
                assert_eq!(resolved.machine, "");

                std::env::set_var("FGOS_STATE_ROOT", &unminted);
                let paused_text = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    paused_text.replace("status: paused", "status: in-flight"),
                )
                .unwrap();
                let out = scene
                    .checkpoint_in(&scene.project, "att-own")
                    .expect("an unresolvable caller's refused file is skipped");
                assert_skipped(&out, &row_path, "transition-not-allowed");
                assert_eq!(scene.view().items["p-pausedbbbb"].status, "paused");
            },
        );
    }

    #[test]
    fn lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition() {
        run_reparented_in_child(
            "verb::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition",
            || {
                assert_eq!(
                    fgos_identity::resolve::agent_in_ancestry(
                        fgos_identity::os_process_tree().as_ref(),
                        Some(std::process::id()),
                    ),
                    None,
                    "reparented child must have no agent CLI ancestor"
                );

                let scene = RepoScene::new("lead-role-no-agent");
                let pid = std::process::id();
                let head = fgos_identity::HeadRef {
                    pid,
                    start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
                        .unwrap()
                        .start_time,
                };
                let key = fgos_identity::WriterKey {
                    source: "FGOS_SESSION_ID",
                    value: "att-lead",
                };
                fgos_identity::directory::register_writer(
                    &scene.state,
                    None,
                    &key,
                    &head,
                    &["lead:P09".to_owned()],
                    false,
                    None,
                )
                .unwrap();
                std::env::set_var("FGOS_SESSION_ID", "att-lead");
                std::env::remove_var("FGOS_HEAD_PERSONA");

                let resolved = resolve_checkpoint_caller("att-lead");
                assert!(
                    resolved.is_agent,
                    "resolved lead: role caller must be agent even with no agent ancestor: {resolved:?}"
                );
                assert_eq!(resolved.roles, vec!["lead:P09".to_owned()]);

                let row_path = scene.add_row("p-pausedcccc", "Paused row", "paused-row-3");
                for status in ["todo", "paused"] {
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec!["p-pausedcccc".into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(
                        &scene.project,
                        RepoScene::shipped,
                        &call,
                        &scene.caller(),
                    )
                    .unwrap();
                }
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                scene.checkpoint_in(&scene.project, "att-lead").unwrap();

                let paused_text = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    paused_text.replace("status: paused", "status: in-flight"),
                )
                .unwrap();
                let out = scene
                    .checkpoint_in(&scene.project, "att-lead")
                    .expect("a lead's refused file is skipped");
                assert_skipped(&out, &row_path, "transition-not-allowed");
                assert_eq!(scene.view().items["p-pausedcccc"].status, "paused");
            },
        );
    }

    const UNCLAIMED_PLAN: &str = "plans/demo/plan.md";
    const CLAIMED_TEXT: &str =
        "---\nstatus: ready\nlead: head:lead-x\nhost: machine-x\nbase: abc123\n---\n\n# Demo\n";

    /// Trunk carries a plan with lead/host/base, and the record knows it (a status fact) but holds no claim.
    fn scene_with_plan_the_record_knows_without_a_claim(name: &str) -> RepoScene {
        let scene = RepoScene::new(name);
        fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
        fs::write(scene.project.join(UNCLAIMED_PLAN), CLAIMED_TEXT).unwrap();
        // The checkpoint writes the index only where the portfolio's backlog folder exists.
        fs::create_dir_all(scene.project.join("plans/backlog")).unwrap();
        fs::write(scene.project.join("plans/backlog/.gitkeep"), "").unwrap();
        git(
            &scene.project,
            &["add", UNCLAIMED_PLAN, "plans/backlog/.gitkeep"],
        );
        git(&scene.project, &["commit", "-qm", "add plan"]);
        git(&scene.project, &["push", "-q", "origin", "trunk"]);
        let log = StoreItemLog::open(&scene.project, "att-own").unwrap();
        let caller = TestCaller("att-own");
        let registry = super::backlog_door::CompiledRegistry {
            root: scene.project.clone(),
        };
        let pending = PendingFileStore::under(&scene.project);
        let door = super::backlog_door::Door {
            log: &log,
            caller: &caller,
            registry: &registry,
            clock: &super::backlog_door::SystemClock,
            claims: &NoClaimsTest,
            pending: &pending,
        };
        door.set_artifact(
            "plan:demo",
            "ready",
            None,
            None,
            &super::backlog_door::WriteOpts::default(),
        )
        .unwrap();
        scene
    }

    /// `feat` landed through the land door, then one checkpoint as a lead.
    fn land_branch(scene: &RepoScene) -> Landed {
        scene
            .land_plain(
                &scene.project,
                &LandCommand {
                    branch: Some("feat".into()),
                    message: "land feat".into(),
                    ..LandCommand::default()
                },
                "att-own",
            )
            .unwrap();
        scene
            .checkpoint_as(
                &scene.project,
                "att-own",
                CheckpointCaller {
                    handle: "att-own".into(),
                    roles: vec!["lead:P09".into()],
                    machine: "m-test".into(),
                    is_agent: true,
                },
            )
            .unwrap()
    }

    #[test]
    fn a_checkpoint_after_a_branch_that_never_touched_an_unclaimed_plan_keeps_its_claim_lines() {
        run_in_child(
            "verb::a_checkpoint_after_a_branch_that_never_touched_an_unclaimed_plan_keeps_its_claim_lines",
            || {
                let scene = scene_with_plan_the_record_knows_without_a_claim("unclaimed-plan-untouched");
                git(&scene.project, &["checkout", "-qb", "feat"]);
                // The branch changes another portfolio file and leaves the demo plan alone.
                fs::create_dir_all(scene.project.join("plans/other")).unwrap();
                fs::write(scene.project.join("plans/other/plan.md"), "---\nstatus: draft\n---\n\n# Other\n").unwrap();
                git(&scene.project, &["add", "plans/other/plan.md"]);
                git(&scene.project, &["commit", "-qm", "another plan"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);
                let out = land_branch(&scene);
                assert!(out.answer.skipped.is_empty(), "{out:?}");
                let landed = git(&scene.project, &["show", &format!("{}:{UNCLAIMED_PLAN}", out.main_sha)]);
                assert_eq!(landed, CLAIMED_TEXT.trim_end_matches('\n'), "lead/host/base are unchanged on the target");
            },
        );
    }

    #[test]
    fn a_hand_edit_that_changes_the_lead_of_an_unclaimed_plan_is_skipped_claim_not_held() {
        run_in_child(
            "verb::a_hand_edit_that_changes_the_lead_of_an_unclaimed_plan_is_skipped_claim_not_held",
            || {
                let scene = scene_with_plan_the_record_knows_without_a_claim("unclaimed-plan-changed");
                let edited = CLAIMED_TEXT.replace("head:lead-x", "head:lead-y");
                fs::write(scene.project.join(UNCLAIMED_PLAN), &edited).unwrap();
                let out = scene
                    .checkpoint_as(
                        &scene.project,
                        "att-own",
                        CheckpointCaller {
                            handle: "att-own".into(),
                            roles: vec!["lead:P09".into()],
                            machine: "m-test".into(),
                            is_agent: true,
                        },
                    )
                    .unwrap();
                assert_skipped(&out, UNCLAIMED_PLAN, "claim-not-held");
                assert_eq!(fs::read_to_string(scene.project.join(UNCLAIMED_PLAN)).unwrap(), edited);
                assert_eq!(
                    git(&scene.project, &["show", &format!("trunk:{UNCLAIMED_PLAN}")]),
                    CLAIMED_TEXT.trim_end_matches('\n'),
                    "the trunk keeps the lead the record knows nothing against"
                );
            },
        );
    }

    #[test]
    fn a_base_landed_on_trunk_after_the_last_render_is_not_reverse_loaded_but_a_hand_edit_of_it_is_still_refused(
    ) {
        run_in_child(
            "verb::a_base_landed_on_trunk_after_the_last_render_is_not_reverse_loaded_but_a_hand_edit_of_it_is_still_refused",
            || {
                let scene = scene_with_plan_the_record_knows_without_a_claim("unclaimed-plan-base-landed");
                let lead = || CheckpointCaller {
                    handle: "att-own".into(),
                    roles: vec!["lead:P09".into()],
                    machine: "m-test".into(),
                    is_agent: true,
                };
                // A first checkpoint leaves this machine a render ledger entry for the plan.
                scene.checkpoint_as(&scene.project, "att-own", lead()).unwrap();
                let ledger = fs::read_to_string(scene.project.join(".fgos/cache/work-render.json")).unwrap();
                assert!(ledger.contains("plan:demo"), "{ledger}");
                // A planner rewrites `base` in an ordinary landed commit: the ledger entry is now older than the tip.
                let landed = CLAIMED_TEXT.replace("base: abc123", "base: def456");
                fs::write(scene.project.join(UNCLAIMED_PLAN), &landed).unwrap();
                git(&scene.project, &["add", UNCLAIMED_PLAN]);
                git(&scene.project, &["commit", "-qm", "planner rewrites base"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                let out = scene.checkpoint_as(&scene.project, "att-own", lead()).unwrap();
                assert!(out.answer.skipped.is_empty(), "{out:?}");
                assert_eq!(
                    git(&scene.project, &["show", &format!("{}:{UNCLAIMED_PLAN}", out.main_sha)]),
                    landed.trim_end_matches('\n'),
                    "the landed base stays on the target"
                );
                // A hand edit of `base` the tip does not carry is still an unclaimed claim write.
                let edited = landed.replace("base: def456", "base: 999999");
                fs::write(scene.project.join(UNCLAIMED_PLAN), &edited).unwrap();
                let out = scene.checkpoint_as(&scene.project, "att-own", lead()).unwrap();
                assert_skipped(&out, UNCLAIMED_PLAN, "claim-not-held");
            },
        );
    }

    fn give_a_question_history_with_a_gap(project: &Path) {
        use fgos_store_core::{
            memory::MemoryClone,
            order::Positions,
            ports::ledger::{EventInput, Ledger},
        };
        const DECLARATIONS: &str =
            include_str!("../../../packages/questions/contracts/question-event-streams.v1.json");
        let peer = MemoryClone::new(&[DECLARATIONS], 11).unwrap();
        let mut ledger = peer.ledger(fgos_questions::record::STREAM).unwrap();
        for id in ["q-peerfirst", "q-peersecond"] {
            ledger
                .append(&[EventInput {
                    event_type: "questions.cancelled".into(),
                    schema_version: 1,
                    payload: serde_json::json!({
                        "id": id, "by": "peer", "reason": "closed", "at": "2026-11-29T00:00:00.000Z"
                    }),
                    ts: "2026-11-29T00:00:00.000Z".into(),
                }])
                .unwrap();
        }
        let events = ledger.read(&Positions::new()).unwrap().events;
        fgos_store_open::open_for_writing(
            project,
            super::store_host::setup().unwrap(),
            fgos_store_open::Writer::named("test"),
        )
        .unwrap()
        .unwrap()
        .receive(&events[1..])
        .unwrap();
    }

    #[test]
    fn a_write_refuses_when_the_question_store_is_unreadable() {
        run_in_child(
            "verb::a_write_refuses_when_the_question_store_is_unreadable",
            || {
                let scene = RepoScene::new("bad-qstore");
                let disc_path = "plans/discussions/ds-aaaaaaaaaa-q/DISCUSSION.md";
                fs::create_dir_all(scene.project.join("plans/discussions/ds-aaaaaaaaaa-q"))
                    .unwrap();
                fs::write(
                    scene.project.join(disc_path),
                    "---\nid: ds-aaaaaaaaaa\ntitle: Q\nstatus: open\nsource: []\ncreated: 2026-12-10\n---\n\n# Q\n",
                )
                .unwrap();
                git(&scene.project, &["add", disc_path]);
                git(&scene.project, &["commit", "-qm", "add discussion"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                // Seed the discussion in the work-item store, render it once, then create a both-sides change.
                let log = StoreItemLog::open(&scene.project, "att-own").unwrap();
                let caller = TestCaller("att-own");
                let registry = super::backlog_door::CompiledRegistry {
                    root: scene.project.clone(),
                };
                let pending = PendingFileStore::under(&scene.project);
                let door = super::backlog_door::Door {
                    log: &log,
                    caller: &caller,
                    registry: &registry,
                    clock: &super::backlog_door::SystemClock,
                    claims: &NoClaimsTest,
                    pending: &pending,
                };
                door.set_artifact(
                    "discussion:ds-aaaaaaaaaa",
                    "open",
                    None,
                    None,
                    &super::backlog_door::WriteOpts::default(),
                )
                .unwrap();
                scene.checkpoint().unwrap();

                // Both sides change `status`.
                door.set_artifact(
                    "discussion:ds-aaaaaaaaaa",
                    "settled",
                    None,
                    None,
                    &super::backlog_door::WriteOpts::default(),
                )
                .unwrap();
                let current = fs::read_to_string(scene.project.join(disc_path)).unwrap();
                fs::write(
                    scene.project.join(disc_path),
                    current.replace("status: open", "status: paused"),
                )
                .unwrap();

                // Another copy's second question event without its first: the questions are not all here.
                give_a_question_history_with_a_gap(&scene.project);

                let err = publish_within(&scene.project, disc_path, ROLE, "att-own", 30_000)
                    .expect_err(
                        "corrupt question store must refuse instead of reading as 0 questions",
                    );
                assert_eq!(err.code, "land-question-store-unreadable", "{err:?}");
            },
        );
    }

    /// The checkpoint skipped `path` alone, for a refusal whose detail names `cause`, and did not land it.
    fn assert_skipped(out: &Landed, path: &str, cause: &str) {
        let skipped: Vec<&str> = out.answer.skipped.iter().map(|s| s.path.as_str()).collect();
        assert_eq!(skipped, [path], "{out:?}");
        assert!(
            out.answer.skipped[0].detail.contains(cause),
            "expected {cause}: {out:?}"
        );
        assert!(!out.answer.paths.iter().any(|p| p == path), "{out:?}");
    }

    struct TestCaller(&'static str);
    impl fgos_work_item::Caller for TestCaller {
        fn caller(&self) -> Result<fgos_work_item::CallerInfo, fgos_work_item::Refusal> {
            Ok(fgos_work_item::CallerInfo {
                handle: self.0.to_owned(),
                roles: Vec::new(),
                machine: String::new(),
                is_agent: true,
            })
        }
    }

    struct NoClaimsTest;
    impl fgos_work_item::ClaimRef for NoClaimsTest {
        fn create(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<fgos_work_item::ClaimHolder, fgos_work_item::Refusal> {
            Err(fgos_work_item::Refusal::new("claims-unavailable"))
        }
        fn advance(
            &self,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<fgos_work_item::ClaimHolder, fgos_work_item::Refusal> {
            Err(fgos_work_item::Refusal::new("claims-unavailable"))
        }
        fn read_holder(
            &self,
            _: &str,
        ) -> Result<Option<fgos_work_item::ClaimHolder>, fgos_work_item::Refusal> {
            Ok(None)
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), fgos_work_item::Refusal> {
            Err(fgos_work_item::Refusal::new("claims-unavailable"))
        }
    }
}

// ---- the driver over a stand-in record ----------------------------------------------------------------------------
//
// What `checkpoint` does with the record's answers (which plans turn done, holding one back, what it commits and when it
// settles), against a real repository and bare remote with every record call answered by a stand-in.

mod driver {
    use super::backlog_checkpoint::{
        checkpoint, Checkpoint, CheckpointAnswer, CheckpointCaller, CheckpointFile, CheckpointPort,
        CheckpointRefusal, CheckpointRequest, ClosingRow, PlanClose, PlanRows, RowRefusal,
        Settlement, UnclosedRow,
    };
    use super::verb::RepoScene;
    use super::{git, run_in_child};
    use fgos_supervision::pending::{PendingFile, PendingPlan};
    use fgos_supervision::portfolio::{IndexError, PendingWiden};
    use std::cell::{Cell, RefCell};
    use std::fs;
    use std::path::Path;

    const DEMO: &str = "260101-0000-demo";
    const PLAN_PATH: &str = "plans/260101-0000-demo/plan.md";
    const ITEM_A: &str = "plans/backlog/p-aaaaaaaaaa-first.md";
    const ITEM_B: &str = "plans/backlog/p-bbbbbbbbbb-second.md";
    const OTHER_ROW: &str = "plans/backlog/p-hhhhhhhhhh-other.md";
    const INDEX: &str = "plans/backlog.md";
    const ID_A: &str = "p-aaaaaaaaaa";
    const ID_B: &str = "p-bbbbbbbbbb";
    const CITED: [&str; 3] = [
        "p-aaaaaaaaaa",
        "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md",
        "p-bbbbbbbbbb",
    ];

    fn item_text(id: &str, status: &str) -> String {
        format!("---\ncontract: backlog-item-v1\nid: {id}\ntitle: t\nstatus: {status}\npriority: P2\n---\n\n## Why\n\nBecause.\n")
    }

    fn plan_with(status: &str, sources: &[&str], extra: &str) -> String {
        let lines: String = sources.iter().map(|s| format!("  - {s}\n")).collect();
        format!("---\ncontract: plan-v1\ntitle: demo\nstatus: {status}\nsource:\n{lines}{extra}created: 2026-01-01\n---\n\n# Demo\n")
    }

    fn plan_with_sources(status: &str, sources: &[&str]) -> String {
        plan_with(status, sources, "")
    }

    /// Stands in for the generator: one `<file> <status>` line per item file in the checkout.
    fn fixture_index(root: &Path, committing: &[String]) -> Result<String, IndexError> {
        let mut unique = committing.to_vec();
        unique.sort();
        unique.dedup();
        if unique.len() != committing.len() || committing.iter().any(|c| c.contains(['*', '?'])) {
            return Err(format!("committing must be concrete files: {committing:?}").into());
        }
        let mut names: Vec<_> = fs::read_dir(root.join("plans/backlog"))
            .map_err(|e| e.to_string())?
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let mut out = String::new();
        for name in names {
            let text = fs::read_to_string(root.join("plans/backlog").join(&name)).unwrap();
            let status = text
                .lines()
                .find_map(|l| l.strip_prefix("status: "))
                .unwrap_or("?");
            out.push_str(&format!("{name} {status}\n"));
        }
        Ok(out)
    }

    /// A trunk holding the demo plan `running` over two rows (and a discussion path), with an index.
    fn running_plan_with_items(scene: &RepoScene) {
        let main = &scene.project;
        fs::create_dir_all(main.join(format!("plans/{DEMO}"))).unwrap();
        fs::write(main.join(ITEM_A), item_text(ID_A, "in-flight")).unwrap();
        fs::write(main.join(ITEM_B), item_text(ID_B, "proposed")).unwrap();
        fs::write(main.join(INDEX), fixture_index(main, &[]).unwrap()).unwrap();
        fs::write(main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        commit_all(scene, "plan and items");
    }

    /// The demo plan running over two rows, and one new row file waiting beside it.
    fn demo_with_a_new_row(scene: &RepoScene) {
        running_plan_with_items(scene);
        fs::write(
            scene.project.join(OTHER_ROW),
            item_text("p-hhhhhhhhhh", "proposed"),
        )
        .unwrap();
    }

    fn commit_all(scene: &RepoScene, message: &str) {
        git(&scene.project, &["add", "-A", "plans"]);
        git(&scene.project, &["commit", "-qm", message]);
        git(&scene.project, &["push", "-q", "origin", "trunk"]);
    }

    fn committed(scene: &RepoScene, path: &str) -> String {
        git(&scene.project, &["show", &format!("trunk:{path}")])
    }

    fn closing(id: &str) -> ClosingRow {
        ClosingRow {
            id: id.into(),
            plan: DEMO.into(),
        }
    }

    fn caller() -> CheckpointCaller {
        CheckpointCaller {
            handle: "fixture".into(),
            roles: vec!["lead:P09".into()],
            machine: "m1".into(),
            is_agent: true,
        }
    }

    /// What one settle saw: the pending files, the widened plans and the deferred store writes.
    type Settled = (Vec<String>, Vec<String>, Vec<String>);

    /// A stand-in record: the plans it calls `done`, its answer for a plan's rows, what the load answers, and what the
    /// checkpoint asked, handed over and settled.
    struct Record<'a> {
        done: Vec<String>,
        answer: &'a dyn Fn(&PlanRows) -> PlanClose,
        pending: Vec<PendingFile>,
        widens: Vec<PendingPlan>,
        /// The artifacts the record holds.
        artifacts: super::backlog_checkpoint::ArtifactsOnRecord,
        /// What every load answers to settle after the publish, and keeps as notes.
        after_publish: Vec<String>,
        notes: Vec<String>,
        /// The files a load renders while it has a judged plan, as the checkpoint renders the plan's `done`.
        judged_render: Vec<CheckpointFile>,
        /// The (plan, row) pairs a load cannot close while it holds that plan judged.
        unclosed: Vec<(String, String)>,
        settle_error: Option<String>,
        asked_done: Cell<u32>,
        asks: RefCell<Vec<Vec<PlanRows>>>,
        loads: RefCell<Vec<(Vec<ClosingRow>, Vec<String>, Vec<String>)>>,
        settled: RefCell<Vec<Settled>>,
        /// The widens each settle was told to clear.
        settled_widens: RefCell<Vec<Vec<PendingPlan>>>,
        /// Whether the merge slot was still held when settle ran.
        slot_held_at_settle: Cell<Option<bool>>,
    }

    impl<'a> Record<'a> {
        fn new(done: &[&str], answer: &'a dyn Fn(&PlanRows) -> PlanClose) -> Self {
            Self {
                done: done.iter().map(|d| d.to_string()).collect(),
                answer,
                pending: Vec::new(),
                widens: Vec::new(),
                artifacts: Default::default(),
                after_publish: Vec::new(),
                notes: Vec::new(),
                judged_render: Vec::new(),
                unclosed: Vec::new(),
                settle_error: None,
                asked_done: Cell::new(0),
                asks: RefCell::default(),
                loads: RefCell::default(),
                settled: RefCell::default(),
                settled_widens: RefCell::default(),
                slot_held_at_settle: Cell::new(None),
            }
        }
    }

    fn knows_every_row(_: &PlanRows) -> PlanClose {
        PlanClose::default()
    }

    fn refuses_row(row: &'static str) -> impl Fn(&PlanRows) -> PlanClose {
        move |_| PlanClose {
            unknown: Vec::new(),
            refused: Some(RowRefusal {
                row: row.to_owned(),
                refusal: CheckpointRefusal {
                    code: "transition-not-allowed".into(),
                    detail: "from blocked to done".into(),
                },
            }),
        }
    }

    /// One checkpoint of the scene's project over `record`.
    fn run(scene: &RepoScene, record: &Record<'_>) -> Result<CheckpointAnswer, CheckpointRefusal> {
        scene.with_ports(&scene.project, "att-own", |ports, driver, repo| {
            let caller = caller();
            let hold = || Ok(Box::new(()) as Box<dyn std::any::Any>);
            let pending = || Ok(record.pending.clone());
            let widens = || Ok(record.widens.clone());
            let artifacts = || Ok(record.artifacts.clone());
            let done_plans = |_: &Path| {
                record.asked_done.set(record.asked_done.get() + 1);
                Ok(record.done.clone())
            };
            let load = |request: &CheckpointRequest<'_>| {
                let mut committing = request.committing.to_vec();
                committing.sort();
                record.loads.borrow_mut().push((
                    request.closing.to_vec(),
                    request.judged.to_vec(),
                    committing,
                ));
                if let Some((plan, row)) = record
                    .unclosed
                    .iter()
                    .find(|(plan, _)| request.judged.contains(plan))
                {
                    return Ok(Checkpoint {
                        unclosed: Some(UnclosedRow {
                            plan: plan.clone(),
                            row: row.clone(),
                            code: "transition-not-allowed".into(),
                            detail: "from blocked to done".into(),
                        }),
                        ..Checkpoint::default()
                    });
                }
                Ok(Checkpoint {
                    files: if request.judged.is_empty() {
                        Vec::new()
                    } else {
                        record.judged_render.clone()
                    },
                    notes: record.notes.clone(),
                    after_publish: record.after_publish.clone(),
                    ..Checkpoint::default()
                })
            };
            let close = |plans: &[PlanRows]| {
                record.asks.borrow_mut().push(plans.to_vec());
                Ok(plans.iter().map(|plan| (record.answer)(plan)).collect())
            };
            let settle = |s: &Settlement<'_>| {
                let trunk = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
                let busy = driver.acquire_merge_slot(repo, &trunk, 0).is_err();
                record.slot_held_at_settle.set(Some(busy));
                record.settled_widens.borrow_mut().push(s.widens.to_vec());
                record.settled.borrow_mut().push((
                    s.files.iter().map(|f| f.path.clone()).collect(),
                    s.widens.iter().map(|p| p.dir.clone()).collect(),
                    s.after_publish.to_vec(),
                ));
                record.settle_error.clone().map_or(Ok(()), Err)
            };
            let freeze = || Ok(());
            let port = CheckpointPort {
                caller: &caller,
                hold: &hold,
                freeze: &freeze,
                pending: &pending,
                widens: &widens,
                artifacts: &artifacts,
                done_plans: &done_plans,
                load: &load,
                close_items: &close,
                settle: &settle,
                classify: &super::portfolio::classify_backlog_ref,
                index: &fixture_index,
            };
            checkpoint(ports, &port, None)
        })
    }

    /// The scene of one driver proof, run in its own child process (the scene sets process-global variables).
    fn scene_in_child(name: &str, body: impl FnOnce(&RepoScene)) {
        run_in_child(&format!("driver::{name}"), || {
            let scene = RepoScene::new(name);
            body(&scene);
        });
    }

    #[test]
    fn the_checkpoint_settles_only_after_publishing_under_the_slot_and_a_failed_settle_is_its_warning(
    ) {
        scene_in_child(
            "the_checkpoint_settles_only_after_publishing_under_the_slot_and_a_failed_settle_is_its_warning",
            |scene| {
                running_plan_with_items(scene);
                let row = PendingFile {
                    path: "plans/backlog/p-eeeeeeeeee-new.md".into(),
                    bytes: item_text("p-eeeeeeeeee", "proposed").into_bytes(),
                };
                fs::write(scene.project.join(&row.path), &row.bytes).unwrap();
                let mut record = Record::new(&[], &knows_every_row);
                record.pending = vec![row.clone()];
                record.after_publish = vec!["write-1".into()];

                // A land that cannot publish settles nothing: no deferred store write is replayed.
                let objects = scene.remote.join("objects");
                fs::set_permissions(&objects, std::os::unix::fs::PermissionsExt::from_mode(0o500)).unwrap();
                run(scene, &record).expect_err("a land that cannot push refuses");
                fs::set_permissions(&objects, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
                assert!(record.settled.borrow().is_empty(), "a refused land settles nothing");

                // Published: settled once, under the merge slot, with the pending files and the deferred writes.
                let out = run(scene, &record).unwrap();
                assert!(out.landed && out.warnings.is_empty(), "{out:?}");
                assert_eq!(
                    *record.settled.borrow(),
                    vec![(vec![row.path.clone()], Vec::new(), vec!["write-1".to_owned()])]
                );
                assert_eq!(record.slot_held_at_settle.get(), Some(true), "settle runs before the slot is released");
                assert!(committed(scene, &row.path).contains("p-eeeeeeeeee"));
                assert!(committed(scene, INDEX).contains("p-eeeeeeeeee-new.md proposed"));

                // A settle that fails after the publish is the answer's warning; the commit stands. (The settle
                // above carried the pending row, as the real record's settle clears it.)
                record.pending.clear();
                fs::write(scene.project.join(&row.path), item_text("p-eeeeeeeeee", "todo")).unwrap();
                record.settle_error = Some("store unwritable".into());
                let out = run(scene, &record).unwrap();
                assert!(out.landed, "{out:?}");
                assert!(out.warnings.iter().any(|w| w.contains("store unwritable")), "{out:?}");
                assert!(committed(scene, &row.path).contains("status: todo"));
            },
        );
    }

    #[test]
    fn a_checkpoint_with_nothing_to_write_lands_nothing_and_still_settles_nothing() {
        scene_in_child(
            "a_checkpoint_with_nothing_to_write_lands_nothing_and_still_settles_nothing",
            |scene| {
                running_plan_with_items(scene);
                let tip = scene.remote_tip();
                let record = Record::new(&[], &knows_every_row);
                let out = run(scene, &record).unwrap();
                assert!(
                    !out.landed && out.main_sha.is_none() && out.paths.is_empty(),
                    "{out:?}"
                );
                assert_eq!(scene.remote_tip(), tip);
                assert_eq!(out.to_json()["landed"], false);
            },
        );
    }

    #[test]
    fn a_plan_the_store_calls_done_is_asked_once_for_all_its_rows_and_handed_to_the_load_with_its_plan(
    ) {
        scene_in_child(
            "a_plan_the_store_calls_done_is_asked_once_for_all_its_rows_and_handed_to_the_load_with_its_plan",
            |scene| {
                demo_with_a_new_row(scene);
                let record = Record::new(&[DEMO], &knows_every_row);
                let out = run(scene, &record).unwrap();
                assert_eq!(
                    *record.asks.borrow(),
                    vec![vec![PlanRows {
                        plan: DEMO.into(),
                        rows: vec![ID_A.into(), ID_B.into()],
                    }]]
                );
                assert_eq!(record.asked_done.get(), 1);
                let loads = record.loads.borrow();
                assert_eq!(loads.len(), 1, "{loads:?}");
                assert_eq!(loads[0].0, vec![closing(ID_A), closing(ID_B)]);
                assert_eq!(loads[0].1, vec![DEMO.to_owned()]);
                assert_eq!(loads[0].2, vec![OTHER_ROW.to_owned()], "the load is handed the uncommitted portfolio files");
                assert!(
                    committed(scene, ITEM_A).contains("status: in-flight"),
                    "a row the store closes after the publish is not closed through its file"
                );
                let mut closed = out.closed.clone();
                closed.sort();
                assert_eq!(closed, [ID_A, ID_B], "{out:?}");
            },
        );
    }

    #[test]
    fn a_row_the_store_does_not_know_closes_through_its_file_and_the_rest_through_the_store() {
        scene_in_child(
            "a_row_the_store_does_not_know_closes_through_its_file_and_the_rest_through_the_store",
            |scene| {
                demo_with_a_new_row(scene);
                let unknown_b = |_: &PlanRows| PlanClose {
                    unknown: vec![ID_B.into()],
                    refused: None,
                };
                let record = Record::new(&[DEMO], &unknown_b);
                let out = run(scene, &record).unwrap();
                assert!(committed(scene, ITEM_B).contains("status: done"));
                assert!(committed(scene, ITEM_A).contains("status: in-flight"));
                assert!(out.paths.contains(&ITEM_B.to_owned()), "{out:?}");
                assert!(committed(scene, INDEX).contains("p-bbbbbbbbbb-second.md done"));
                let loads = record.loads.borrow();
                assert_eq!(loads[0].0, vec![closing(ID_A)]);
                assert!(
                    loads[0].2.contains(&ITEM_B.to_owned()),
                    "the row closed by file is committed: {loads:?}"
                );
            },
        );
    }

    #[test]
    fn a_row_the_table_refuses_holds_its_plan_back_named_in_the_warnings_and_the_rest_lands() {
        scene_in_child(
            "a_row_the_table_refuses_holds_its_plan_back_named_in_the_warnings_and_the_rest_lands",
            |scene| {
                demo_with_a_new_row(scene);
                // The plan's own file says done too: a held plan's file stays as written and is not landed.
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                let refuse_b = refuses_row(ID_B);
                let record = Record::new(&[DEMO], &refuse_b);
                let out = run(scene, &record).unwrap();
                let warning = out.warnings.join("\n");
                for part in [DEMO, ID_B, "transition-not-allowed"] {
                    assert!(warning.contains(part), "{part} missing from {warning}");
                }
                let loads = record.loads.borrow();
                assert_eq!(loads.len(), 1, "{loads:?}");
                assert!(
                    loads[0].0.is_empty() && loads[0].1.is_empty(),
                    "a held plan hands the load neither its rows nor its name: {loads:?}"
                );
                assert!(
                    !loads[0].2.contains(&PLAN_PATH.to_owned()),
                    "a held plan's file is not loaded: {loads:?}"
                );
                assert!(committed(scene, ITEM_B).contains("status: proposed"));
                assert!(committed(scene, OTHER_ROW).contains("p-hhhhhhhhhh"));
                assert!(committed(scene, PLAN_PATH).contains("status: running"));
                assert!(fs::read_to_string(scene.project.join(PLAN_PATH))
                    .unwrap()
                    .contains("status: done"));
                assert!(!out.paths.contains(&PLAN_PATH.to_owned()), "{out:?}");
            },
        );
    }

    #[test]
    fn a_plan_whose_cited_row_file_is_missing_is_held_naming_the_row() {
        scene_in_child(
            "a_plan_whose_cited_row_file_is_missing_is_held_naming_the_row",
            |scene| {
                demo_with_a_new_row(scene);
                git(&scene.project, &["rm", "-q", "-f", ITEM_B]);
                git(&scene.project, &["commit", "-qm", "drop row file"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                let record = Record::new(&[DEMO], &knows_every_row);
                let out = run(scene, &record).unwrap();
                let warning = out.warnings.join("\n");
                assert!(
                    warning.contains(DEMO)
                        && warning.contains(ID_B)
                        && warning.contains("checkpoint-item-missing"),
                    "{warning}"
                );
                assert!(
                    record.asks.borrow().is_empty(),
                    "a plan held before the ask is never asked about"
                );
                assert!(committed(scene, OTHER_ROW).contains("p-hhhhhhhhhh"));
            },
        );
    }

    #[test]
    fn a_plan_done_in_its_file_and_in_the_store_is_judged_once() {
        scene_in_child(
            "a_plan_done_in_its_file_and_in_the_store_is_judged_once",
            |scene| {
                running_plan_with_items(scene);
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                let record = Record::new(&[DEMO], &knows_every_row);
                run(scene, &record).unwrap();
                let asks = record.asks.borrow();
                assert_eq!(asks.len(), 1);
                assert_eq!(asks[0].len(), 1, "{asks:?}");
                assert!(committed(scene, PLAN_PATH).contains("status: done"));
            },
        );
    }

    #[test]
    fn a_plan_the_target_tip_already_calls_done_is_not_judged_again() {
        scene_in_child(
            "a_plan_the_target_tip_already_calls_done_is_not_judged_again",
            |scene| {
                demo_with_a_new_row(scene);
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                git(&scene.project, &["add", PLAN_PATH]);
                git(&scene.project, &["commit", "-qm", "plan done"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                let record = Record::new(&[DEMO], &knows_every_row);
                run(scene, &record).unwrap();
                assert!(record.asks.borrow().is_empty());
                let loads = record.loads.borrow();
                assert!(loads[0].0.is_empty() && loads[0].1.is_empty(), "{loads:?}");
            },
        );
    }

    #[test]
    fn a_note_the_load_keeps_reaches_the_warnings() {
        scene_in_child("a_note_the_load_keeps_reaches_the_warnings", |scene| {
            demo_with_a_new_row(scene);
            let mut record = Record::new(&[], &knows_every_row);
            record.notes = vec![format!("{DEMO}: row {ID_B} kept as the store has it")];
            let out = run(scene, &record).unwrap();
            assert!(out.warnings.contains(&record.notes[0]), "{out:?}");
        });
    }

    #[test]
    fn a_plan_the_load_cannot_close_a_row_of_is_held_and_the_checkpoint_judges_again_without_it() {
        scene_in_child(
            "a_plan_the_load_cannot_close_a_row_of_is_held_and_the_checkpoint_judges_again_without_it",
            |scene| {
                demo_with_a_new_row(scene);
                let mut record = Record::new(&[DEMO], &knows_every_row);
                record.unclosed = vec![(DEMO.to_owned(), ID_B.to_owned())];
                record.judged_render = vec![CheckpointFile {
                    path: PLAN_PATH.into(),
                    bytes: Some(plan_with_sources("done", &CITED).into_bytes()),
                }];
                let out = run(scene, &record).unwrap();
                let loads = record.loads.borrow();
                assert_eq!(loads.len(), 2, "judged, then again without the held plan: {loads:?}");
                assert_eq!(loads[0].1, vec![DEMO.to_owned()]);
                assert!(loads[1].0.is_empty() && loads[1].1.is_empty(), "{loads:?}");
                let warning = out.warnings.join("\n");
                assert!(warning.contains(DEMO) && warning.contains(ID_B), "{warning}");
                assert!(committed(scene, PLAN_PATH).contains("status: running"));
                assert!(committed(scene, OTHER_ROW).contains("p-hhhhhhhhhh"));
            },
        );
    }

    #[test]
    fn a_row_cited_by_two_accepted_plans_closes_once_under_the_first_plan_by_name() {
        scene_in_child(
            "a_row_cited_by_two_accepted_plans_closes_once_under_the_first_plan_by_name",
            |scene| {
                running_plan_with_items(scene);
                let second = "260102-0000-second";
                fs::create_dir_all(scene.project.join(format!("plans/{second}"))).unwrap();
                fs::write(
                    scene.project.join(format!("plans/{second}/plan.md")),
                    plan_with_sources("running", &[ID_B]),
                )
                .unwrap();
                commit_all(scene, "second plan");
                let record = Record::new(&[DEMO, second], &knows_every_row);
                run(scene, &record).unwrap();
                let loads = record.loads.borrow();
                assert_eq!(loads[0].0, vec![closing(ID_A), closing(ID_B)], "{loads:?}");
                assert_eq!(loads[0].1, vec![DEMO.to_owned(), second.to_owned()]);
            },
        );
    }

    #[test]
    fn a_keep_open_row_is_left_as_it_is_and_an_invalid_keep_open_entry_holds_the_plan() {
        scene_in_child(
            "a_keep_open_row_is_left_as_it_is_and_an_invalid_keep_open_entry_holds_the_plan",
            |scene| {
                running_plan_with_items(scene);
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with("running", &CITED, &format!("keepOpen:\n  - {ID_B}\n")),
                )
                .unwrap();
                commit_all(scene, "keep one row open");
                let unknown_both = |_: &PlanRows| PlanClose {
                    unknown: vec![ID_A.into(), ID_B.into()],
                    refused: None,
                };
                let record = Record::new(&[DEMO], &unknown_both);
                run(scene, &record).unwrap();
                assert_eq!(
                    *record.asks.borrow(),
                    vec![vec![PlanRows {
                        plan: DEMO.into(),
                        rows: vec![ID_A.into()],
                    }]]
                );
                assert!(committed(scene, ITEM_A).contains("status: done"));
                assert!(committed(scene, ITEM_B).contains("status: proposed"));

                // A keepOpen entry that is not one of the plan's own backlog sources holds the plan by name.
                let scene_text = plan_with("running", &[ID_B], "keepOpen:\n  - p-cccccccccc\n");
                fs::write(scene.project.join(PLAN_PATH), scene_text).unwrap();
                commit_all(scene, "keep a stranger open");
                fs::write(
                    scene.project.join(OTHER_ROW),
                    item_text("p-hhhhhhhhhh", "proposed"),
                )
                .unwrap();
                let record = Record::new(&[DEMO], &knows_every_row);
                let out = run(scene, &record).unwrap();
                let warning = out.warnings.join("\n");
                assert!(
                    warning.contains(DEMO) && warning.contains("checkpoint-plan-keep-open-invalid"),
                    "{warning}"
                );
                assert!(committed(scene, OTHER_ROW).contains("p-hhhhhhhhhh"));
            },
        );
    }

    #[test]
    fn pending_widens_are_written_into_their_plan_once_and_settled_and_a_dropped_one_is_named() {
        scene_in_child(
            "pending_widens_are_written_into_their_plan_once_and_settled_and_a_dropped_one_is_named",
            |scene| {
                fs::create_dir_all(scene.project.join(format!("plans/{DEMO}"))).unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    "---\ntitle: demo\nstatus: running\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/**\n---\n\n## Acceptance criteria\n\n1. One.\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `src/a.rs` | 1 | running |\n",
                )
                .unwrap();
                commit_all(scene, "plan with a phase table");
                let widen = |phase: &str, path: &str| PendingWiden {
                    phase: phase.into(),
                    paths: vec![path.into()],
                    criterion: 1,
                };
                let mut record = Record::new(&[], &knows_every_row);
                record.widens = vec![PendingPlan {
                    dir: DEMO.into(),
                    widens: vec![widen("1", "src/b.rs"), widen("1", "src/c.rs"), widen("9", "src/z.rs")],
                }];
                let out = run(scene, &record).unwrap();
                assert_eq!(out.widens, [DEMO], "{out:?}");
                let plan = committed(scene, PLAN_PATH);
                assert!(plan.contains("src/b.rs") && plan.contains("src/c.rs"), "{plan}");
                assert!(!plan.contains("src/z.rs"), "{plan}");
                assert!(
                    out.warnings
                        .iter()
                        .any(|w| w.contains(DEMO) && w.contains("phase 9") && w.contains("phase-not-found")),
                    "a widen that cannot apply is named: {out:?}"
                );
                assert_eq!(
                    record.settled.borrow()[0].1,
                    vec![DEMO.to_owned()],
                    "applied and dropped widens settle alike"
                );
            },
        );
    }

    fn plan_with_two_phases(extra: &str, status: &str, phase_one: &str) -> String {
        format!(
            "---\ntitle: demo\n{extra}status: {status}\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/**\n---\n\n## Acceptance criteria\n\n1. One.\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `{phase_one}` | 1 | running |\n| 2 | b | - | `src/b.rs` | 1 | draft |\n"
        )
    }

    fn widen_of(path: &str) -> PendingWiden {
        PendingWiden {
            phase: "1".into(),
            paths: vec![path.into()],
            criterion: 1,
        }
    }

    #[test]
    fn a_widen_that_breaks_an_open_plan_stays_pending_and_never_stops_the_valid_one() {
        scene_in_child(
            "a_widen_that_breaks_an_open_plan_stays_pending_and_never_stops_the_valid_one",
            |scene| {
                let second = "260102-0000-second";
                let second_path = format!("plans/{second}/plan.md");
                for dir in [DEMO, second] {
                    fs::create_dir_all(scene.project.join(format!("plans/{dir}"))).unwrap();
                    fs::write(
                        scene.project.join(format!("plans/{dir}/plan.md")),
                        plan_with_two_phases("", "running", "src/a.rs"),
                    )
                    .unwrap();
                }
                commit_all(scene, "two plans with two phases");
                let mut record = Record::new(&[], &knows_every_row);
                // `src/b.rs` is phase 2's own file in the same wave: phase 1 may not take it too.
                record.widens = vec![
                    PendingPlan {
                        dir: DEMO.into(),
                        widens: vec![widen_of("src/b.rs")],
                    },
                    PendingPlan {
                        dir: second.into(),
                        widens: vec![widen_of("src/c.rs")],
                    },
                ];
                let out = run(scene, &record).unwrap();
                assert_eq!(out.widens, [second], "{out:?}");
                let landed = committed(scene, &second_path);
                let phase_one = landed.lines().find(|l| l.starts_with("| 1 |")).unwrap();
                assert!(phase_one.contains("src/c.rs"), "{landed}");
                let untouched = committed(scene, PLAN_PATH);
                let phase_one = untouched.lines().find(|l| l.starts_with("| 1 |")).unwrap();
                assert!(!phase_one.contains("src/b.rs"), "{untouched}");
                let warning = out.warnings.join("\n");
                assert!(
                    warning.contains(DEMO)
                        && warning.contains("widen-breaks-plan")
                        && warning.contains("kept pending")
                        && warning.contains("--withdraw"),
                    "{warning}"
                );
                assert_eq!(
                    *record.settled_widens.borrow(),
                    vec![vec![PendingPlan {
                        dir: second.into(),
                        widens: vec![widen_of("src/c.rs")],
                    }]],
                    "the breaking widen is not settled, so the store keeps it"
                );
            },
        );
    }

    #[test]
    fn a_withdrawn_widen_path_is_not_written_into_the_plan_and_the_kept_one_is() {
        scene_in_child(
            "a_withdrawn_widen_path_is_not_written_into_the_plan_and_the_kept_one_is",
            |scene| {
                fs::create_dir_all(scene.project.join(format!("plans/{DEMO}"))).unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_two_phases("", "running", "src/a.rs"),
                )
                .unwrap();
                commit_all(scene, "plan with two phases");
                let store = fgos_supervision::pending::PendingStore::under(&scene.project);
                store
                    .record(
                        DEMO,
                        &PendingWiden {
                            phase: "1".into(),
                            paths: vec!["src/kept.rs".into(), "src/gone.rs".into()],
                            criterion: 1,
                        },
                    )
                    .unwrap();
                store
                    .withdraw(DEMO, "1", &["src/gone.rs".to_owned()])
                    .unwrap();
                let mut record = Record::new(&[], &knows_every_row);
                record.widens = store.read_all().unwrap();
                let out = run(scene, &record).unwrap();
                assert_eq!(out.widens, [DEMO], "{out:?}");
                let plan = committed(scene, PLAN_PATH);
                assert!(plan.contains("src/kept.rs"), "{plan}");
                assert!(!plan.contains("src/gone.rs"), "{plan}");
            },
        );
    }

    /// A plan check whose fast-lane rule fails a plan.md that names `.fgos/config.yaml` and passes any other: the
    /// rule is the pack's (`domains/coding/rust/tests/plan_check.rs`), the checkpoint only asks it.
    fn fast_lane_refusing_config(
        _plan_file: &str,
        args: &[&str],
        stdin: Option<&[u8]>,
        _: &Path,
    ) -> Result<Option<std::process::Output>, String> {
        use std::os::unix::process::ExitStatusExt;
        let fails = args.contains(&"fast-lane")
            && String::from_utf8_lossy(stdin.unwrap_or_default()).contains(".fgos/config.yaml");
        let errors = if fails {
            serde_json::json!([{ "code": "fast-lane-not-small", "message": ".fgos/config.yaml matches a guarded path" }])
        } else {
            serde_json::json!([])
        };
        let report =
            serde_json::json!({ "data": { "ok": !fails, "plans": [{ "errors": errors }] } });
        Ok(Some(std::process::Output {
            status: std::process::ExitStatus::from_raw(if fails { 1 << 8 } else { 0 }),
            stdout: report.to_string().into_bytes(),
            stderr: Vec::new(),
        }))
    }

    #[test]
    fn a_widen_that_breaks_a_closed_fast_plan_is_dropped_and_named_beside_the_valid_one() {
        scene_in_child(
            "a_widen_that_breaks_a_closed_fast_plan_is_dropped_and_named_beside_the_valid_one",
            |scene| {
                super::backlog_host::install_plan_check(fast_lane_refusing_config);
                fs::create_dir_all(scene.project.join(format!("plans/{DEMO}"))).unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    "---\ntitle: demo\nlane: fast\nstatus: done\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/a.rs\n---\n\n## Acceptance criteria\n\n1. One.\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `src/a.rs` | 1 | done |\n",
                )
                .unwrap();
                commit_all(scene, "closed fast plan");
                let mut record = Record::new(&[], &knows_every_row);
                record.widens = vec![PendingPlan {
                    dir: DEMO.into(),
                    widens: vec![widen_of(".fgos/config.yaml"), widen_of("src/ok.rs")],
                }];
                let out = run(scene, &record).unwrap();
                let plan = committed(scene, PLAN_PATH);
                assert!(plan.contains("src/ok.rs"), "{plan}");
                assert!(!plan.contains(".fgos/config.yaml"), "{plan}");
                let warning = out.warnings.join("\n");
                assert!(
                    warning.contains("fast-lane-not-small")
                        && warning.contains("dropped")
                        && warning.contains(".fgos/config.yaml"),
                    "{warning}"
                );
                assert_eq!(
                    record.settled_widens.borrow()[0][0].widens.len(),
                    2,
                    "a closed plan's breaking widen is removed with the applied one"
                );
            },
        );
    }

    #[test]
    fn an_index_the_generator_refuses_refuses_the_checkpoint_naming_the_rows() {
        scene_in_child(
            "an_index_the_generator_refuses_refuses_the_checkpoint_naming_the_rows",
            |scene| {
                running_plan_with_items(scene);
                // A glob-like file name makes the stand-in generator refuse the list it is handed.
                fs::write(
                    scene.project.join(OTHER_ROW),
                    item_text("p-hhhhhhhhhh", "proposed"),
                )
                .unwrap();
                let tip = scene.remote_tip();
                let failing = |_: &Path, _: &[String]| -> Result<String, IndexError> {
                    Err(IndexError {
                        detail: "duplicate id p-hhhhhhhhhh".into(),
                        row_invalid: true,
                        items: vec![fgos_supervision::portfolio::RefusedItem {
                            item: "p-hhhhhhhhhh".into(),
                            rule: "duplicate-id".into(),
                        }],
                    })
                };
                let err = scene
                    .with_ports(&scene.project, "att-own", |ports, _, _| {
                        let caller = caller();
                        let hold = || Ok(Box::new(()) as Box<dyn std::any::Any>);
                        let none = || Ok(Vec::new());
                        let no_widens = || Ok(Vec::new());
                        let done = |_: &Path| Ok(Vec::new());
                        let load = |_: &CheckpointRequest<'_>| Ok(Checkpoint::default());
                        let close = |plans: &[PlanRows]| {
                            Ok(plans.iter().map(|_| PlanClose::default()).collect())
                        };
                        let settle = |_: &Settlement<'_>| Ok(());
                        let freeze = || Ok(());
                        let port = CheckpointPort {
                            caller: &caller,
                            hold: &hold,
                            freeze: &freeze,
                            pending: &none,
                            widens: &no_widens,
                            artifacts: &|| Ok(Default::default()),
                            done_plans: &done,
                            load: &load,
                            close_items: &close,
                            settle: &settle,
                            classify: &super::portfolio::classify_backlog_ref,
                            index: &failing,
                        };
                        checkpoint(ports, &port, None)
                    })
                    .unwrap_err();
                assert_eq!(err.code, "checkpoint-row-invalid", "{err:?}");
                assert!(err.detail.contains("p-hhhhhhhhhh"), "{err:?}");
                assert_eq!(scene.remote_tip(), tip, "nothing lands");
            },
        );
    }

    // ---- rows a plan turning done closes through their file, and the regenerated index ----------------------------
    //
    // The record knows none of the rows here, so each closes through its file (as on a trunk the store has not
    // imported yet); re-expressed from the legacy land door's index and cited-item proofs.

    fn unknown_all(plan: &PlanRows) -> PlanClose {
        PlanClose {
            unknown: plan.rows.clone(),
            refused: None,
        }
    }

    /// `paths` sorted, as `changed_in_tip` lists them.
    fn sorted(paths: &[&str]) -> Vec<String> {
        let mut paths: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
        paths.sort();
        paths
    }

    fn changed_in_tip(scene: &RepoScene) -> Vec<String> {
        let mut changed: Vec<String> = git(
            &scene.project,
            &["show", "--name-only", "--format=", "trunk"],
        )
        .lines()
        .map(str::to_owned)
        .collect();
        changed.sort();
        changed
    }

    /// The trunk's index made stale on purpose, so a checkpoint that regenerates it has a change to carry.
    fn stale_index_on_trunk(scene: &RepoScene) {
        fs::write(scene.project.join(INDEX), "stale\n").unwrap();
        commit_all(scene, "stale index");
    }

    #[test]
    fn a_plan_that_turns_done_closes_its_cited_items_and_regenerates_the_index_in_one_commit() {
        scene_in_child(
            "a_plan_that_turns_done_closes_its_cited_items_and_regenerates_the_index_in_one_commit",
            |scene| {
                running_plan_with_items(scene);
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                // An untracked report beside the plan is not the checkpoint's to commit (moved from the retired land
                // suite's `..._leaves_untracked_report_siblings_untracked`).
                let report = format!("plans/{DEMO}/reports/r.md");
                fs::create_dir_all(scene.project.join(format!("plans/{DEMO}/reports"))).unwrap();
                fs::write(scene.project.join(&report), "report\n").unwrap();
                let record = Record::new(&[], &unknown_all);
                let out = run(scene, &record).unwrap();
                assert_eq!(
                    changed_in_tip(scene),
                    sorted(&[INDEX, ITEM_A, ITEM_B, PLAN_PATH]),
                    "{out:?}"
                );
                assert!(
                    scene.project.join(&report).exists(),
                    "the report stays in place, untracked"
                );
                assert_eq!(committed(scene, ITEM_A), item_text(ID_A, "done").trim());
                assert_eq!(committed(scene, ITEM_B), item_text(ID_B, "done").trim());
                assert_eq!(
                    committed(scene, INDEX),
                    "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done"
                );
                let mut closed = out.closed.clone();
                closed.sort();
                assert_eq!(closed, [ID_A, ID_B]);
            },
        );
    }

    #[test]
    fn a_legacy_id_does_not_match_the_file_of_a_longer_id_that_it_prefixes() {
        scene_in_child(
            "a_legacy_id_does_not_match_the_file_of_a_longer_id_that_it_prefixes",
            |scene| {
                running_plan_with_items(scene);
                // `p-aaaaaaaa` is a legacy shape that prefixes `p-aaaaaaaaaa-first.md`: not its file. A legacy id
                // with no file of its own needs no closing.
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &["p-aaaaaaaa"]),
                )
                .unwrap();
                let out = run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert!(out.warnings.is_empty() && out.closed.is_empty(), "{out:?}");
                assert_eq!(
                    committed(scene, ITEM_A),
                    item_text(ID_A, "in-flight").trim()
                );
                assert!(committed(scene, PLAN_PATH).contains("status: done"));
            },
        );
    }

    #[test]
    fn a_plan_edit_that_is_not_a_turn_to_done_touches_no_item() {
        scene_in_child(
            "a_plan_edit_that_is_not_a_turn_to_done_touches_no_item",
            |scene| {
                running_plan_with_items(scene);
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("running", &CITED) + "\nNote.\n",
                )
                .unwrap();
                let record = Record::new(&[], &unknown_all);
                run(scene, &record).unwrap();
                assert_eq!(changed_in_tip(scene), sorted(&[PLAN_PATH]));
                assert!(record.asks.borrow().is_empty());
                // Already done at the tip: a later edit of the done plan changes no item, even one reopened since.
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                run(scene, &record).unwrap();
                fs::write(scene.project.join(ITEM_A), item_text(ID_A, "in-flight")).unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED) + "\nMore.\n",
                )
                .unwrap();
                run(scene, &record).unwrap();
                assert_eq!(
                    committed(scene, ITEM_A),
                    item_text(ID_A, "in-flight").trim()
                );
            },
        );
    }

    #[test]
    fn one_new_row_lands_with_the_regenerated_index_only() {
        scene_in_child(
            "one_new_row_lands_with_the_regenerated_index_only",
            |scene| {
                running_plan_with_items(scene);
                fs::write(
                    scene.project.join(OTHER_ROW),
                    item_text("p-hhhhhhhhhh", "proposed"),
                )
                .unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert_eq!(changed_in_tip(scene), sorted(&[INDEX, OTHER_ROW]));
                assert!(committed(scene, INDEX).contains("p-hhhhhhhhhh-other.md proposed"));
            },
        );
    }

    #[test]
    fn a_discussion_edit_lands_with_the_regenerated_index() {
        scene_in_child(
            "a_discussion_edit_lands_with_the_regenerated_index",
            |scene| {
                running_plan_with_items(scene);
                stale_index_on_trunk(scene);
                let discussion = "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md";
                fs::create_dir_all(scene.project.join("plans/discussions/ds-aaaaaaaaaa-x"))
                    .unwrap();
                fs::write(scene.project.join(discussion), "---\ntitle: d\n---\n").unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert_eq!(changed_in_tip(scene), sorted(&[discussion, INDEX]));
                assert_eq!(
                    committed(scene, INDEX),
                    "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md proposed"
                );
            },
        );
    }

    #[test]
    fn a_change_outside_the_portfolio_is_not_the_checkpoints_and_leaves_the_index_alone() {
        scene_in_child(
            "a_change_outside_the_portfolio_is_not_the_checkpoints_and_leaves_the_index_alone",
            |scene| {
                running_plan_with_items(scene);
                stale_index_on_trunk(scene);
                fs::write(scene.project.join("a"), "changed\n").unwrap();
                let out = run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert!(!out.landed, "{out:?}");
                assert_eq!(committed(scene, INDEX), "stale");
                assert_eq!(
                    fs::read_to_string(scene.project.join("a")).unwrap(),
                    "changed\n"
                );
            },
        );
    }

    #[test]
    fn a_hand_edited_index_is_replaced_by_the_generators_bytes() {
        scene_in_child(
            "a_hand_edited_index_is_replaced_by_the_generators_bytes",
            |scene| {
                running_plan_with_items(scene);
                stale_index_on_trunk(scene);
                fs::write(scene.project.join(INDEX), "hand edit\n").unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                let two_rows = "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md proposed";
                assert_eq!(committed(scene, INDEX), two_rows);
                assert_eq!(
                    fs::read_to_string(scene.project.join(INDEX))
                        .unwrap()
                        .trim(),
                    two_rows
                );
            },
        );
    }

    #[test]
    fn a_cited_item_with_uncommitted_edits_closes_with_its_edits_kept() {
        scene_in_child(
            "a_cited_item_with_uncommitted_edits_closes_with_its_edits_kept",
            |scene| {
                running_plan_with_items(scene);
                let edited = item_text(ID_B, "proposed").replace("Because.", "Because, edited.");
                fs::write(scene.project.join(ITEM_B), &edited).unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                let landed = committed(scene, ITEM_B);
                assert!(
                    landed.contains("status: done") && landed.contains("Because, edited."),
                    "{landed}"
                );
            },
        );
    }

    #[test]
    fn items_already_marked_done_in_the_tree_land_with_the_plan_that_closes_them() {
        scene_in_child(
            "items_already_marked_done_in_the_tree_land_with_the_plan_that_closes_them",
            |scene| {
                running_plan_with_items(scene);
                // As an interrupted checkpoint leaves them: the items already say done, the plan too.
                fs::write(scene.project.join(ITEM_A), item_text(ID_A, "done")).unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert_eq!(committed(scene, ITEM_A), item_text(ID_A, "done").trim());
                assert_eq!(committed(scene, ITEM_B), item_text(ID_B, "done").trim());
            },
        );
    }

    #[test]
    fn a_source_that_looks_like_a_backlog_id_but_is_not_minted_holds_its_plan_while_other_shapes_pass(
    ) {
        scene_in_child(
            "a_source_that_looks_like_a_backlog_id_but_is_not_minted_holds_its_plan_while_other_shapes_pass",
            |scene| {
                running_plan_with_items(scene);
                fs::write(scene.project.join(PLAN_PATH), plan_with_sources("done", &["p-aaaaaaaaaa", "p-short"])).unwrap();
                let out = run(scene, &Record::new(&[], &unknown_all)).unwrap();
                let warning = out.warnings.join("\n");
                assert!(warning.contains("checkpoint-plan-source-invalid") && warning.contains("p-short"), "{warning}");
                assert_eq!(committed(scene, ITEM_A), item_text(ID_A, "in-flight").trim());
                // Shapes that are not backlog ids are not items the checkpoint closes.
                fs::write(scene.project.join(PLAN_PATH), plan_with_sources("done", &["p-aaaaaaaaaa", "pbi-12", "legacy-7"])).unwrap();
                let out = run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert!(out.warnings.is_empty(), "{out:?}");
                assert_eq!(committed(scene, ITEM_A), item_text(ID_A, "done").trim());
            },
        );
    }

    #[test]
    fn a_dropped_cited_item_is_left_as_it_is() {
        scene_in_child("a_dropped_cited_item_is_left_as_it_is", |scene| {
            running_plan_with_items(scene);
            let dropped = "plans/backlog/p-cccccccccc-third.md";
            fs::write(
                scene.project.join(dropped),
                item_text("p-cccccccccc", "dropped"),
            )
            .unwrap();
            commit_all(scene, "dropped item");
            fs::write(
                scene.project.join(PLAN_PATH),
                plan_with_sources("done", &["p-aaaaaaaaaa", "p-cccccccccc"]),
            )
            .unwrap();
            run(scene, &Record::new(&[], &unknown_all)).unwrap();
            assert_eq!(
                committed(scene, dropped),
                item_text("p-cccccccccc", "dropped").trim()
            );
            assert_eq!(committed(scene, ITEM_A), item_text(ID_A, "done").trim());
        });
    }

    #[test]
    fn a_plan_turning_done_whose_cited_items_are_all_done_still_regenerates_the_index() {
        scene_in_child(
            "a_plan_turning_done_whose_cited_items_are_all_done_still_regenerates_the_index",
            |scene| {
                running_plan_with_items(scene);
                fs::write(scene.project.join(ITEM_A), item_text(ID_A, "done")).unwrap();
                fs::write(scene.project.join(ITEM_B), item_text(ID_B, "done")).unwrap();
                commit_all(scene, "items done");
                stale_index_on_trunk(scene);
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &CITED),
                )
                .unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert_eq!(changed_in_tip(scene), sorted(&[INDEX, PLAN_PATH]));
                assert_eq!(
                    committed(scene, INDEX),
                    "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done"
                );
            },
        );
    }

    #[test]
    fn a_legacy_id_that_names_an_item_file_is_closed_and_a_malformed_p_entry_holds_the_plan() {
        scene_in_child(
            "a_legacy_id_that_names_an_item_file_is_closed_and_a_malformed_p_entry_holds_the_plan",
            |scene| {
                running_plan_with_items(scene);
                let legacy = "plans/backlog/p-0123abcd-legacy.md";
                fs::write(
                    scene.project.join(legacy),
                    item_text("p-0123abcd", "proposed"),
                )
                .unwrap();
                commit_all(scene, "legacy item");
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &["p-0123abcd", "p-XYZ"]),
                )
                .unwrap();
                let out = run(scene, &Record::new(&[], &unknown_all)).unwrap();
                let warning = out.warnings.join("\n");
                assert!(
                    warning.contains("checkpoint-plan-source-invalid") && warning.contains("p-XYZ"),
                    "{warning}"
                );
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &["p-0123abcd"]),
                )
                .unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert_eq!(
                    committed(scene, legacy),
                    item_text("p-0123abcd", "done").trim()
                );
            },
        );
    }

    #[test]
    fn a_new_item_and_the_plan_that_cites_it_close_in_the_same_commit() {
        scene_in_child(
            "a_new_item_and_the_plan_that_cites_it_close_in_the_same_commit",
            |scene| {
                running_plan_with_items(scene);
                fs::write(
                    scene.project.join(OTHER_ROW),
                    item_text("p-hhhhhhhhhh", "proposed"),
                )
                .unwrap();
                fs::write(
                    scene.project.join(PLAN_PATH),
                    plan_with_sources("done", &["p-hhhhhhhhhh"]),
                )
                .unwrap();
                run(scene, &Record::new(&[], &unknown_all)).unwrap();
                assert_eq!(
                    changed_in_tip(scene),
                    sorted(&[INDEX, OTHER_ROW, PLAN_PATH])
                );
                assert_eq!(
                    committed(scene, OTHER_ROW),
                    item_text("p-hhhhhhhhhh", "done").trim()
                );
            },
        );
    }
}

//! `fgos backlog add`: the one door a head opens its own backlog row through, run over a real repository with its
//! own Store and the host's recorder (`wiring/backlog_host.rs`, compiled here from its source). The caller is
//! the door's own input here (the verb takes it from Identity); what Identity answers for a process is owned by the
//! identity crate, and the socket a confined head reaches the verb through by
//! `packages/run-supervisor/rust/tests/head_request.rs`. This file owns what the verb does with a row: the caps and
//! their refusal codes, the near-duplicate check, the one `created` event and pending file it records with no
//! commit, and the `createdBy` it records; and the discovered-work port's use of it (`wiring/discovered_work.rs`):
//! the source item it resolves, the `discoveredFrom` link and the refusal of work already captured (RUL45).
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/backlog_door.rs"]
mod backlog_door;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_host.rs"]
mod backlog_host;
#[allow(dead_code)]
#[path = "../src/wiring/branch_refresh.rs"]
mod branch_refresh;
#[allow(dead_code)]
#[path = "../src/wiring/discovered_work.rs"]
mod discovered_work;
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

#[path = "../src/wiring/strategic_themes.rs"]
mod strategic_themes;
#[path = "../src/wiring/value_signals.rs"]
mod value_signals;
#[path = "../src/wiring/workflow_laws.rs"]
mod workflow_laws;

use fgos_agent_context_engine::store::EmbedderChoice;
use portfolio::{AddCaller, AddRefusal, AdvisedRow, BacklogAddEnv, NearRows, RowNear, RowSearch};
use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};

const TODAY: &str = "2026-11-30";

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

/// The state root and home of the process, shared by every scene: they are process environment.
fn shared_root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-backlog-add-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        fs::set_permissions(root.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        std::env::set_var("FGOS_STATE_ROOT", root.join("state"));
        std::env::set_var("HOME", root.join("home"));
        root
    })
}

/// A repository on `trunk` with a bare remote, one landed backlog row to be near, and the project's land gates.
struct Scene {
    project: PathBuf,
    remote: PathBuf,
    env: BacklogAddEnv,
}

fn shipped_payload() -> Result<PathBuf, String> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

impl Scene {
    /// A scene whose near-duplicate search is the real one, over an empty model folder: it cannot run.
    fn new(name: &str) -> Self {
        let shared = shared_root();
        let base = shared.join(name);
        let (project, remote) = (base.join("project"), base.join("remote.git"));
        fs::create_dir_all(&base).unwrap();
        git(
            &base,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=trunk",
                "remote.git",
            ],
        );
        git(&base, &["init", "-q", "--initial-branch=trunk", "project"]);
        git(&project, &["config", "user.name", "Fixture"]);
        git(
            &project,
            &["config", "user.email", "fixture@example.invalid"],
        );
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::create_dir_all(project.join("plans/backlog")).unwrap();
        fs::write(project.join("plans/backlog.md"), "old\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-qm", "base"]);
        git(
            &project,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git(&project, &["push", "-q", "-u", "origin", "trunk"]);
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        fs::set_permissions(project.join(".git"), fs::Permissions::from_mode(0o700)).unwrap();
        // The Store's lock directory, as `fgos doctor --fix` (store-lock-dirs) leaves a clone.
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [".git/fgos", ".git/fgos/events", ".git/fgos/events/locks"] {
            fs::set_permissions(project.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
        }
        let project = fs::canonicalize(project).unwrap();
        let scene = Scene {
            project,
            remote,
            env: BacklogAddEnv {
                hold: Arc::new(backlog_host::hold_add),
                record: Arc::new(|root, row, caller| {
                    backlog_host::record_row(root, shipped_payload, row, caller)
                }),
                near: portfolio::model_search(RowSearch {
                    model_dir: base.join("models"),
                    embedder: EmbedderChoice::Model,
                }),
                recorded: Arc::new(backlog_host::recorded_rows),
            },
        };
        scene
    }

    /// The same scene with the search answered by `near`: the threshold and the search are the engine's own proof
    /// (`packages/agent-context-engine/rust/tests/store.rs`); what the door does with an answer is proved here.
    fn with_near(mut self, near: Arc<NearRows>) -> Self {
        self.env.near = near;
        self
    }

    fn add(&self, input: &Value, persona: &str) -> Result<Value, AddRefusal> {
        let caller = AddCaller {
            persona: persona.to_owned(),
            handle: "sam".to_owned(),
            writer: "att-own".to_owned(),
            machine: "m-test".to_owned(),
            is_agent: true,
        };
        portfolio::add_backlog_row(
            &self.project,
            input.to_string().as_bytes(),
            || Ok(caller),
            &self.env,
            TODAY,
        )
    }

    fn remote_tip(&self) -> String {
        git(&self.remote, &["rev-parse", "refs/heads/trunk"])
    }

    /// The pending portfolio files, by path.
    fn pending(&self) -> Vec<fgos_supervision::pending::PendingFile> {
        fgos_supervision::pending::PendingFileStore::under(&self.project)
            .list()
            .unwrap()
    }

    /// The row `id` as the record holds it, in the form of its file.
    fn recorded_text(&self, id: &str) -> String {
        let row = backlog_host::recorded_rows(&self.project)
            .unwrap()
            .rows
            .into_iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("no row {id} in the record"));
        String::from_utf8(row.text.expect("the record holds the row's text")).unwrap()
    }

    /// The row `id` of the record, read as a backlog item.
    fn item(&self, id: &str) -> portfolio::BacklogItem {
        let path = format!("plans/backlog/{id}-row.md");
        portfolio::read_backlog_item(Path::new(&path), &self.recorded_text(id)).unwrap()
    }

    /// Every work-item event the stream holds, in order.
    fn events(&self) -> Vec<serde_json::Value> {
        use fgos_work_item::ItemLog;
        backlog_host::StoreItemLog::open(&self.project, "reader")
            .unwrap()
            .read_since(0)
            .unwrap()
            .into_iter()
            .map(|(_, event)| serde_json::to_value(event).unwrap())
            .collect()
    }

    fn head(&self) -> String {
        git(&self.project, &["rev-parse", "HEAD"])
    }

    fn commit_count(&self) -> String {
        git(&self.project, &["rev-list", "--count", "--all"])
    }

    fn row_files(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.project.join("plans/backlog"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.project.parent().unwrap());
    }
}

fn row(title: &str) -> Value {
    json!({
        "title": title,
        "why": "Heads mail the secretary for every row, which waits on a session that may be asleep.",
        "doneWhen": "A head opens its own row with one verb and the row is on origin.",
        "notes": "Opened through the door.",
        "area": "supervision",
    })
}

fn refused(result: Result<Value, AddRefusal>) -> String {
    result.expect_err("the door refuses this row").code
}

#[test]
fn one_created_row_is_one_event_with_its_text_and_no_file_and_no_commit() {
    let scene = Scene::new("records");
    let (head, commits, tip) = (scene.head(), scene.commit_count(), scene.remote_tip());
    let answer = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let id = answer["id"].as_str().unwrap();
    assert!(portfolio::is_valid_backlog_id(id), "{id}");
    // The stream holds exactly one created event, written by the caller.
    let events = scene.events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0]["kind"], "work-item.created");
    assert_eq!(events[0]["id"], id);
    assert_eq!(events[0]["title"], "Open a row without mail");
    assert_eq!(events[0]["status"], "backlog");
    assert_eq!(events[0]["createdBy"], "shaper:sam");
    assert_eq!(events[0]["writer"]["handle"], "sam");
    // The event carries the text; no pending file is made, and the tree, the index and the history are untouched.
    assert_eq!(
        events[0]["text"],
        json!({
            "why": row("x")["why"],
            "doneWhen": row("x")["doneWhen"],
            "notes": row("x")["notes"],
        })
    );
    assert!(scene.pending().is_empty(), "no pending file");
    let item = scene.item(id);
    assert_eq!(item.status, "proposed");
    assert_eq!(events[0]["created"], item.created.as_str());
    assert_eq!(item.created_by.as_deref(), Some("shaper:sam"));
    assert!(scene.row_files().is_empty(), "no row file in the tree");
    assert_eq!(
        fs::read_to_string(scene.project.join("plans/backlog.md")).unwrap(),
        "old\n",
        "the index is rendered by the next `fgos backlog checkpoint`"
    );
    assert_eq!(
        (scene.head(), scene.commit_count(), scene.remote_tip()),
        (head, commits, tip),
        "no commit"
    );
}

#[test]
fn each_broken_cap_or_rule_is_refused_by_its_own_code_and_writes_nothing() {
    let scene = Scene::new("refusals");
    let with = |key: &str, value: Value| {
        let mut input = row("A row");
        input[key] = value;
        input
    };
    assert_eq!(
        refused(scene.add(&with("why", json!("   ")), "lead")),
        "section-missing"
    );
    assert_eq!(
        refused(scene.add(&with("doneWhen", Value::Null), "lead")),
        "section-missing"
    );
    assert_eq!(
        refused(scene.add(&with("title", json!("")), "lead")),
        "section-missing"
    );
    assert_eq!(
        refused(scene.add(&with("title", json!("x".repeat(201))), "lead")),
        "text-over-cap"
    );
    assert_eq!(
        refused(scene.add(&with("title", json!("two\nlines")), "lead")),
        "text-over-cap"
    );
    assert_eq!(
        refused(scene.add(&with("notes", json!("n".repeat(8 * 1024 + 1))), "lead")),
        "text-over-cap"
    );
    // Three sections at their own cap still make a file over 24 KiB.
    let mut big = row("A row");
    for key in ["why", "doneWhen", "notes"] {
        big[key] = json!("w".repeat(8 * 1024));
    }
    assert_eq!(refused(scene.add(&big, "lead")), "text-over-cap");
    assert_eq!(
        refused(scene.add(&with("status", json!("in-flight")), "lead")),
        "status-not-proposed"
    );
    assert_eq!(
        refused(scene.add(&with("priority", json!("P0")), "lead")),
        "priority-owner-only"
    );
    assert_eq!(
        refused(scene.add(&with("priority", json!("P9")), "lead")),
        "priority-unknown"
    );
    // P1-P3 are retired (VO-D10): a new row names none or the owner's P0.
    for retired in ["P1", "P2", "P3"] {
        assert_eq!(
            refused(scene.add(&with("priority", json!(retired)), "lead")),
            "priority-retired"
        );
    }
    let unresolved = portfolio::add_backlog_row(
        &scene.project,
        row("A row").to_string().as_bytes(),
        || {
            Err(AddRefusal {
                code: "caller-unresolved".into(),
                detail: "no head role".into(),
            })
        },
        &scene.env,
        TODAY,
    );
    assert_eq!(refused(unresolved), "caller-unresolved");
    assert!(scene.row_files().is_empty(), "no refusal leaves a file");
    assert_eq!(
        scene.remote_tip(),
        git(&scene.project, &["rev-parse", "HEAD"])
    );
}

#[test]
fn a_row_takes_the_work_type_the_input_names_and_an_unknown_one_records_nothing() {
    let scene = Scene::new("work-type");
    let mut unknown = row("A row of no known kind");
    unknown["workType"] = json!("incident");
    assert_eq!(refused(scene.add(&unknown, "lead")), "unknown-work-type");
    assert!(scene.events().is_empty() && scene.pending().is_empty());

    let mut bug = row("Saving a row twice loses the second save");
    bug["workType"] = json!("bug");
    scene.add(&bug, "lead").unwrap();
    scene
        .add(&row("Name the release on the dashboard header"), "lead")
        .unwrap();
    let types: Vec<Value> = scene
        .events()
        .iter()
        .map(|e| e["workType"].clone())
        .collect();
    assert_eq!(types, [json!("bug"), json!("task")]);
}

// The area rule left the core (plan 261215-1236-coding-pack-and-authority): `area` is a free label, so a word that
// names no component is recorded as any other (the refusals `area-not-a-component` and `area-model-unreadable` are
// retired with it). Choosing a component for a code row is the coding pack's `fgos coding authority locate`.
#[test]
fn a_row_with_any_area_label_is_recorded() {
    let scene = Scene::new("area-label");
    for area in ["supervisionn", "unplaced", "marketing launch"] {
        let mut input = row(&format!("A row labelled {area}"));
        input["area"] = json!(area);
        let answer = scene
            .add(&input, "lead")
            .expect("any area label is accepted");
        let text = scene.recorded_text(answer["id"].as_str().unwrap());
        assert!(text.contains(area), "{text}");
    }
}

#[test]
fn only_the_secretary_may_open_a_p0_row() {
    let scene = Scene::new("p0");
    let mut input = row("The owner's own urgent row");
    input["priority"] = json!("P0");
    let answer = scene.add(&input, "secretary").unwrap();
    let text = scene.recorded_text(answer["id"].as_str().unwrap());
    assert!(text.contains("priority: P0"), "{text}");
    assert_eq!(scene.events()[0]["priority"], "P0");
}

#[test]
fn a_created_by_in_the_input_is_ignored_and_the_callers_role_and_handle_are_written() {
    let scene = Scene::new("created-by");
    let mut input = row("A row that claims another author");
    input["createdBy"] = json!("secretary:miu");
    input["created"] = json!("1999-01-01");
    input["id"] = json!("p-bbbbbbbbbb");
    let answer = scene.add(&input, "supervisor").unwrap();
    assert_ne!(answer["id"], "p-bbbbbbbbbb");
    let item = scene.item(answer["id"].as_str().unwrap());
    assert_eq!(item.created_by.as_deref(), Some("supervisor:sam"));
    assert_eq!(scene.events()[0]["createdBy"], "supervisor:sam");
    assert_ne!(item.created, "1999-01-01", "the input's date is not read");
}

#[test]
fn shell_metacharacters_in_the_title_reach_the_file_as_text() {
    let scene = Scene::new("metacharacters");
    // Named twice in the title, which has a length cap, so its path does not depend on the length of `TMPDIR`.
    let marker = fgos_process::test_support::short_temp_dir().join("pwned");
    let title = format!(
        "$(touch {}); `touch {}` | \"quoted\" 'single' & done",
        marker.display(),
        marker.display()
    );
    let answer = scene.add(&row(&title), "planner").unwrap();
    let item = scene.item(answer["id"].as_str().unwrap());
    assert_eq!(item.title, title);
    assert_eq!(scene.events()[0]["title"], title.as_str());
    assert!(!marker.exists(), "no part of the title ran");
}

#[test]
fn a_row_that_restates_an_open_row_is_refused_naming_it_and_leaves_no_file() {
    let scene = Scene::new("near-duplicate");
    let first = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let near_id = first["id"].as_str().unwrap().to_owned();
    let near_path = format!("plans/backlog/{near_id}.md");
    // The search answers the first row for the next one; it gets the candidate's text and no file exists for it.
    let answer = RowNear {
        duplicate: Some((near_id.clone(), near_path.clone())),
        advice: Vec::new(),
        ..RowNear::default()
    };
    let scene = scene.with_near(Arc::new(move |root, id, path, text, _| {
        assert!(
            !root.join(path).exists(),
            "{path} is never written into the tree"
        );
        assert!(String::from_utf8_lossy(text).contains(id));
        assert!(path.contains(id));
        Ok(answer.clone())
    }));
    let before = scene.row_files();
    let again = scene
        .add(&row("Open a row without mail"), "lead")
        .expect_err("the same row again is a near duplicate");
    assert_eq!(again.code, "near-duplicate", "{again:?}");
    assert!(again.detail.contains(&near_id), "{again:?}");
    assert!(again.detail.contains(&near_path), "{again:?}");
    assert!(again.detail.contains("--append-note"), "{again:?}");
    assert_eq!(scene.row_files(), before, "the refused row was taken back");
    assert_eq!(scene.events().len(), 1, "the refused row wrote no event");
}

#[test]
fn a_second_near_duplicate_of_a_row_with_no_file_is_refused_and_no_row_file_ever_appears() {
    // The real search over the fake embedder: identical text is as near as text gets, and the first row has no file,
    // so only the record's text can show it to the second add.
    let mut scene = Scene::new("pending-near-duplicate");
    // As in every fgOS project, git ignores `.fgos/`, where the search keeps its copy of the rows: the search must
    // find the near row all the same (the index leaves out what the enclosing repository ignores; that the copy
    // is exempt is proved in `packages/semantic-search/rust/tests/thread_spaces.rs`, and here that the door's
    // search runs through it).
    fs::write(scene.project.join(".gitignore"), ".fgos/\n").unwrap();
    scene.env.near = portfolio::model_search(RowSearch {
        model_dir: scene.project.parent().unwrap().join("models"),
        embedder: EmbedderChoice::Fake,
    });
    let first = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    assert_eq!(first["warnings"], json!([]), "{first}");
    assert!(
        scene.row_files().is_empty(),
        "no row file after the first add"
    );
    let again = scene
        .add(&row("Open a row without mail"), "lead")
        .expect_err("the same row again is a near duplicate of the pending one");
    assert_eq!(again.code, "near-duplicate", "{again:?}");
    assert!(
        again.detail.contains(first["id"].as_str().unwrap()),
        "{again:?}"
    );
    assert!(
        scene.row_files().is_empty(),
        "no row file after the refusal"
    );
    assert_eq!(scene.events().len(), 1, "the refused row wrote no event");
}

#[test]
fn two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate() {
    // The search and the record share one hold of the write lock: without it both adds search before either row is
    // recorded, both pass, and the search's own index rebuild deletes the other's working files.
    let mut scene = Scene::new("concurrent-near-duplicate");
    scene.env.near = portfolio::model_search(RowSearch {
        model_dir: scene.project.parent().unwrap().join("models"),
        embedder: EmbedderChoice::Fake,
    });
    let barrier = std::sync::Barrier::new(2);
    let results: Vec<Result<Value, AddRefusal>> = std::thread::scope(|threads| {
        let handles: Vec<_> = ["shaper", "lead"]
            .into_iter()
            .map(|persona| {
                let (scene, barrier) = (&scene, &barrier);
                threads.spawn(move || {
                    barrier.wait();
                    scene.add(&row("Open a row without mail"), persona)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let recorded: Vec<&Value> = results.iter().filter_map(|r| r.as_ref().ok()).collect();
    let refusals: Vec<&AddRefusal> = results.iter().filter_map(|r| r.as_ref().err()).collect();
    assert_eq!(recorded.len(), 1, "{results:?}");
    assert_eq!(refusals.len(), 1, "{results:?}");
    assert_eq!(refusals[0].code, "near-duplicate", "{refusals:?}");
    assert_eq!(
        recorded[0]["warnings"],
        json!([]),
        "the search ran: {recorded:?}"
    );
    assert_eq!(scene.events().len(), 1, "one created event");
}

#[test]
fn concurrent_writers_through_the_record_lock_end_with_one_accepted_and_the_rest_refused() {
    // Six writers read the same base (the row's one `created` event) and race to set it. The record's write lock
    // makes each one's read, check and append a single section, so exactly one is accepted and every other is
    // refused `stale-base-version`; the stream then holds the created event plus only the accepted write.
    let scene =
        Scene::new("record-lock").with_near(Arc::new(|_, _, _, _, _| Ok(RowNear::default())));
    let added = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let id = added["id"].as_str().unwrap().to_owned();
    let created_key = added["version"].as_str().unwrap().to_owned();
    let barrier = std::sync::Barrier::new(6);
    let results: Vec<Result<Value, AddRefusal>> = std::thread::scope(|threads| {
        let handles: Vec<_> = (1..=6u64)
            .map(|rank| {
                let (project, id, barrier, created_key) =
                    (&scene.project, &id, &barrier, &created_key);
                threads.spawn(move || {
                    let call = portfolio::DoorCall {
                        sub: "set".to_owned(),
                        positional: vec![id.clone()],
                        base: Some(created_key.clone()),
                        goal_rank: Some(rank),
                        ..Default::default()
                    };
                    let caller = AddCaller {
                        persona: "shaper".to_owned(),
                        handle: "sam".to_owned(),
                        writer: "att-own".to_owned(),
                        machine: "m-test".to_owned(),
                        is_agent: true,
                    };
                    barrier.wait();
                    backlog_host::run_call(project, shipped_payload, &call, &caller)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let accepted = results.iter().filter(|r| r.is_ok()).count();
    let refused: Vec<&str> = results
        .iter()
        .filter_map(|r| r.as_ref().err().map(|e| e.code.as_str()))
        .collect();
    assert_eq!(accepted, 1, "{results:?}");
    assert_eq!(refused, ["stale-base-version"; 5], "{results:?}");
    assert_eq!(
        scene.events().len(),
        2,
        "the stream holds the created event and the one accepted write"
    );
}

#[test]
fn a_row_unlike_every_open_row_is_created_without_a_warning() {
    let scene = Scene::new("distinct").with_near(Arc::new(|_, _, _, _, _| Ok(RowNear::default())));
    let answer = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    assert_eq!(answer["warnings"], json!([]), "{answer}");
}

#[test]
fn a_row_with_advised_near_rows_is_created_and_answers_their_warnings_in_order() {
    let scene = Scene::new("advised-rows").with_near(Arc::new(|_, _, _, _, _| {
        Ok(RowNear {
            duplicate: None,
            advice: vec![
                AdvisedRow {
                    id: "p-aaaaaaaaaa".to_owned(),
                    path: "plans/backlog/p-aaaaaaaaaa-first.md".to_owned(),
                    score: 0.942,
                },
                AdvisedRow {
                    id: "p-bbbbbbbbbb".to_owned(),
                    path: "plans/backlog/p-bbbbbbbbbb-second.md".to_owned(),
                    score: 0.915,
                },
            ],
            ..RowNear::default()
        })
    }));
    let answer = scene
        .add(&row("Open a row with near advice"), "shaper")
        .unwrap();
    assert_eq!(
        answer["warnings"],
        json!([
            "near-row: p-aaaaaaaaaa (plans/backlog/p-aaaaaaaaaa-first.md) scores 0.942: if it is the same work, extend that row and close this one",
            "near-row: p-bbbbbbbbbb (plans/backlog/p-bbbbbbbbbb-second.md) scores 0.915: if it is the same work, extend that row and close this one"
        ]),
        "{answer}"
    );
    assert_eq!(scene.events().len(), 1);
}

#[test]
fn add_answers_at_most_three_related_rows_with_reasons_and_writes_no_edge() {
    let mut scene = Scene::new("related-rows");
    let named = scene.add(&row("Named row"), "shaper").unwrap();
    let other = scene.add(&row("Other row"), "shaper").unwrap();
    let (named_id, other_id) = (
        named["id"].as_str().unwrap().to_owned(),
        other["id"].as_str().unwrap().to_owned(),
    );
    let advice = |id: &str| AdvisedRow {
        id: id.to_owned(),
        path: format!("plans/backlog/{id}.md"),
        score: 0.93,
    };
    let advised = vec![advice(&other_id), advice(&named_id)];
    scene.env.near = Arc::new(move |_, _, _, _, _| {
        Ok(RowNear {
            duplicate: None,
            advice: advised.clone(),
            ..RowNear::default()
        })
    });
    let mut input = row("A third row");
    input["notes"] = json!(format!("This waits for {named_id} to land."));
    let answer = scene.add(&input, "lead").unwrap();
    let related = answer["related"].as_array().unwrap();
    assert_eq!(related.len(), 2, "{answer}");
    assert_eq!(related[0]["id"], named_id.as_str());
    assert_eq!(related[0]["title"], "Named row");
    assert_eq!(related[0]["reason"], format!("\"waits for {named_id}\""));
    assert_eq!(related[1]["id"], other_id.as_str());
    assert_eq!(related[1]["reason"], "meaning rank 1");
    assert!(answer["relatedNote"].as_str().unwrap().contains("no edge"));
    assert!(
        scene
            .events()
            .iter()
            .all(|event| event["kind"] == "work-item.created"),
        "the add writes no link event"
    );
}

#[test]
fn the_real_search_reaches_advice_for_an_open_row_in_the_advice_band() {
    let mut scene = Scene::new("real-search-advice");
    scene.env.near = portfolio::model_search(RowSearch {
        model_dir: scene.project.parent().unwrap().join("models"),
        embedder: EmbedderChoice::Fake,
    });
    let shared = "Never pin a provider, model, executor, or tier in a plan; dispatch resolves them when the unit runs.";
    let mut first_row = row("Open a row without mail");
    first_row["why"] = json!(shared);
    first_row["notes"] = json!("First draft from the shaper session.");
    let first = scene.add(&first_row, "shaper").unwrap();
    let first_id = first["id"].as_str().unwrap().to_owned();
    let first_path = format!("plans/backlog/{first_id}.md");

    let mut second_row = row("Open a row without mail");
    second_row["why"] = json!(shared);
    second_row["doneWhen"] =
        json!("A head opens its own row with one verb and the row lands cleanly.");
    second_row["notes"] = json!("First draft from the shaper session.");
    let second = scene.add(&second_row, "lead").unwrap();
    let warnings = second["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{second}");
    let warning = warnings[0].as_str().unwrap();
    assert!(warning.starts_with("near-row: "), "{warning}");
    assert!(warning.contains(&first_id), "{warning}");
    assert!(warning.contains(&first_path), "{warning}");
    let score: f32 = warning
        .split(" scores ")
        .nth(1)
        .and_then(|rest| rest.split(':').next())
        .unwrap()
        .parse()
        .unwrap();
    assert!((0.91..0.956).contains(&score), "{warning}");
    assert_eq!(scene.events().len(), 2);
}

/// A plan directory under `plans/` holding `plan.md` with `status` and `body`.
fn write_plan(project: &Path, dir: &str, status: &str, body: &str) {
    let plan_dir = project.join("plans").join(dir);
    fs::create_dir_all(&plan_dir).unwrap();
    fs::write(
        plan_dir.join("plan.md"),
        format!("---\ncontract: plan-v1\nstatus: {status}\n---\n{body}\n"),
    )
    .unwrap();
}

#[test]
fn the_closed_corpus_is_the_archived_rows_and_the_done_plans_of_the_tree() {
    let scene = Scene::new("closed-corpus");
    let open = scene.add(&row("Stays open"), "shaper").unwrap();
    let archive = scene.project.join("plans/backlog-archive");
    fs::create_dir_all(&archive).unwrap();
    fs::write(
        archive.join("p-closedrowa-gets-closed.md"),
        "---\nid: p-closedrowa\ntitle: \"Gets closed\"\nstatus: done\npriority: P2\narea: supervision\ncreated: 2026-11-01\n---\n\n# Why\n\nOld.\n\n# Done when\n\nOld.\n\n# Notes\n\nOld.\n",
    )
    .unwrap();
    write_plan(
        &scene.project,
        "260101-0000-finished",
        "done",
        "Finished work.",
    );
    write_plan(
        &scene.project,
        "260101-0001-running",
        "ready",
        "Running work.",
    );
    let recorded = backlog_host::recorded_rows(&scene.project).unwrap();
    let mut found: Vec<(String, String)> = portfolio::closed_rows(&scene.project, &recorded)
        .unwrap()
        .into_iter()
        .map(|c| (c.file.path, c.title))
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            (
                "done/260101-0000-finished.md".to_owned(),
                "260101-0000-finished".to_owned()
            ),
            ("done/p-closedrowa.md".to_owned(), "Gets closed".to_owned()),
        ],
        "open row {} and the running plan are not closed",
        open["id"]
    );
}

/// A scene whose search is the fake-embedder one, with a closed row archived whose file repeats `input` under
/// `closed_area`.
fn scene_with_archived_repeat(name: &str, input: &Value, closed_area: &str) -> Scene {
    let mut scene = Scene::new(name);
    scene.env.near = portfolio::model_search(RowSearch {
        model_dir: scene.project.parent().unwrap().join("models"),
        embedder: EmbedderChoice::Fake,
    });
    let text = format!(
        "---\nid: p-closedrowb\ntitle: \"{}\"\nstatus: done\npriority: P2\narea: {closed_area}\ncreated: 2026-11-01\n---\n\n# Why\n\n{}\n\n# Done when\n\n{}\n\n# Notes\n\n{}\n",
        input["title"].as_str().unwrap(),
        input["why"].as_str().unwrap(),
        input["doneWhen"].as_str().unwrap(),
        input["notes"].as_str().unwrap()
    );
    let archive = scene.project.join("plans/backlog-archive");
    fs::create_dir_all(&archive).unwrap();
    fs::write(archive.join("p-closedrowb-open-a-row.md"), text).unwrap();
    scene
}

#[test]
fn a_row_that_repeats_a_closed_row_gets_it_as_related_advice_and_is_never_refused() {
    let input = row("Open a row without mail");
    let scene = scene_with_archived_repeat("closed-advice", &input, "supervision");
    let answer = scene.add(&input, "shaper").unwrap();
    let related = answer["related"].as_array().unwrap();
    assert_eq!(related.len(), 1, "{answer}");
    assert_eq!(related[0]["id"], "p-closedrowb");
    assert!(
        related[0]["reason"]
            .as_str()
            .unwrap()
            .starts_with("closed, meaning score "),
        "{answer}"
    );
    assert!(
        answer.get("suggestedArea").is_none(),
        "the area already agrees: {answer}"
    );
}

#[test]
fn add_suggests_the_area_the_nearest_closed_row_carried_and_still_records_the_area_it_was_given() {
    let mut input = row("Open a row without mail");
    input["area"] = json!("unplaced");
    let scene = scene_with_archived_repeat("suggested-area", &input, "supervision");
    let answer = scene.add(&input, "shaper").unwrap();
    assert_eq!(answer["suggestedArea"], "supervision", "{answer}");
    let text = scene.recorded_text(answer["id"].as_str().unwrap());
    assert!(text.contains("area: unplaced"), "{text}");
}

#[test]
fn a_search_that_cannot_run_keeps_the_row_and_says_the_check_was_skipped() {
    // The embedding model folder is empty: the search is unavailable, and the row is still created.
    let scene = Scene::new("search-unavailable");
    let answer = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let warnings = answer["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{answer}");
    assert!(
        warnings[0]
            .as_str()
            .unwrap()
            .starts_with("dup-check-skipped: "),
        "{answer}"
    );
    assert_eq!(scene.events().len(), 1);
}

#[test]
fn a_persona_the_environment_names_counts_only_when_a_held_head_role_spells_it() {
    let shaper = "head:shaper-bob".to_owned();
    let both = ["head:shaper-bob".to_owned(), "head:lead-x".to_owned()];
    let held = both.iter().collect::<Vec<_>>();
    assert_eq!(
        portfolio::held_persona(Some("shaper"), &[&shaper]).unwrap(),
        "shaper"
    );
    assert_eq!(
        portfolio::held_persona(Some("lead"), &held).unwrap(),
        "lead"
    );
    assert_eq!(
        portfolio::held_persona(None, &[&shaper]).unwrap(),
        "shaper",
        "with none named, the held role decides"
    );
    assert!(
        portfolio::held_persona(Some("secretary"), &[&shaper]).is_err(),
        "a persona no held role spells is not taken from the environment"
    );
    assert_eq!(
        portfolio::held_persona(None, &[]).unwrap(),
        "agent",
        "an agent that holds no head role still opens a row, as `agent`"
    );
    assert!(
        portfolio::held_persona(Some("secretary"), &[]).is_err(),
        "no head role means no head persona can be claimed from the environment"
    );
}

#[test]
fn an_untracked_row_file_is_not_an_open_row() {
    let scene = Scene::new("untracked-rows");
    let landed = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let tracked = landed["id"].as_str().unwrap().to_owned();
    let leftover = scene
        .project
        .join("plans/backlog/p-zzzzzzzzzz-left-by-a-killed-call.md");
    // A row not copied into the record is read from its tracked file; commit one as main holds it.
    let landed_path = &format!("plans/backlog/{tracked}-open-a-row-without-mail.md");
    let tracked_text = scene.recorded_text(&tracked);
    fs::write(scene.project.join(landed_path), &tracked_text).unwrap();
    git(&scene.project, &["add", landed_path]);
    git(&scene.project, &["commit", "-qm", "land the row"]);
    fs::write(&leftover, tracked_text.replace(&tracked, "p-zzzzzzzzzz")).unwrap();
    let open = portfolio::open_rows(&scene.project, "p-none", &[]).unwrap();
    let ids: Vec<&str> = open.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, [tracked.as_str()], "{open:?}");
}

#[test]
fn a_directory_whose_tracked_files_cannot_be_listed_answers_the_search_failed_not_no_rows() {
    let scene = Scene::new("open-rows-unlistable");
    let not_a_repository = shared_root().join("open-rows-unlistable-plain");
    fs::create_dir_all(&not_a_repository).unwrap();
    assert!(portfolio::open_rows(&not_a_repository, "p-none", &[]).is_err());
    let why = (scene.env.near)(
        &not_a_repository,
        "p-none",
        "plans/backlog/p-none-x.md",
        b"",
        &portfolio::Recorded::default(),
    )
    .expect_err("a listing that failed is not an empty list of rows");
    assert!(why.contains("cannot list the open rows"), "{why}");
    let _ = fs::remove_dir_all(&not_a_repository);
}

#[test]
fn the_size_cap_is_held_on_the_row_as_written_with_its_author() {
    let scene = Scene::new("real-size");
    // Pad the notes until the row, rendered without an author, is exactly at the cap: the author line then tips the
    // real row over it.
    let mut input = row("A row at the cap");
    input["why"] = json!("w".repeat(8 * 1024));
    input["doneWhen"] = json!("d".repeat(8 * 1024));
    let mut pad = 1;
    loop {
        input["notes"] = json!("n".repeat(pad));
        let text = |key: &str| input[key].as_str().unwrap().to_owned();
        let size = portfolio::format_backlog_item(&portfolio::BacklogItemFields {
            id: "p-aaaaaaaaaa",
            title: &text("title"),
            status: "proposed",
            priority: "P2",
            area: "supervision",
            created: TODAY,
            why: &text("why"),
            done_when: &text("doneWhen"),
            notes: &text("notes"),
        })
        .unwrap()
        .len();
        if size >= 24 * 1024 {
            assert_eq!(size, 24 * 1024, "the pad steps one byte at a time");
            break;
        }
        pad += 1;
        assert!(pad <= 8 * 1024, "notes alone cannot reach the cap");
    }
    assert_eq!(refused(scene.add(&input, "shaper")), "text-over-cap");
    assert!(
        scene.row_files().is_empty(),
        "the oversize row was taken back"
    );
}

impl Scene {
    /// The coding domain's compiled registry in the project, as a project that keeps its own domains has it; the
    /// real binary run here has no active release to fall back to.
    fn keep_the_coding_domain(&self) {
        let dir = self.project.join("domains/coding");
        fs::create_dir_all(&dir).unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding/compiled.json"),
            dir.join("compiled.json"),
        )
        .unwrap();
    }

    fn register_head(&self, role: &str, session: &str) {
        let pid = std::process::id();
        let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
            .unwrap()
            .start_time;
        let key = fgos_identity::WriterKey {
            source: "FGOS_SESSION_ID",
            value: session,
        };
        fgos_identity::directory::register_writer(
            &shared_root().join("state"),
            None,
            &key,
            &fgos_identity::HeadRef { pid, start_time },
            &[role.to_owned()],
            false,
            None,
        )
        .unwrap();
    }

    /// The real binary with a head's step environment as the launcher builds it: the minted session id, the persona,
    /// the state root, and nothing else of the caller's environment.
    fn run_as_head(
        &self,
        session: &str,
        persona: &str,
        args: &[&str],
        stdin: &[u8],
    ) -> std::process::Output {
        use std::io::Write;
        let launcher = fgos_identity::launcher_env(session, None).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_fgos"))
            .current_dir(&self.project)
            .env_clear()
            .env("HOME", shared_root().join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", shared_root().join("state"))
            .env("FGOS_HEAD_PERSONA", persona)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(launcher.set)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin);
        child.wait_with_output().unwrap()
    }
}

fn said(out: &std::process::Output, needle: &str) -> bool {
    String::from_utf8_lossy(&out.stdout).contains(needle)
        || String::from_utf8_lossy(&out.stderr).contains(needle)
}

#[test]
fn the_real_verb_run_with_a_shaper_heads_environment_reads_stdin_and_records_the_shaper_as_author()
{
    let scene = Scene::new("real-binary");
    scene.keep_the_coding_domain();
    scene.register_head("head:shaper-bob", "att-shaper-bob");
    let body = row("Open a row from a head").to_string();
    let out = scene.run_as_head(
        "att-shaper-bob",
        "shaper",
        &["backlog", "add", "--input", "-", "--json"],
        body.as_bytes(),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let answer: Value = serde_json::from_str(stdout.trim()).unwrap();
    let data = if answer["data"].is_object() {
        &answer["data"]
    } else {
        &answer
    };
    let item = scene.item(data["id"].as_str().expect(&stdout));
    assert!(
        item.created_by
            .as_deref()
            .unwrap_or("")
            .starts_with("shaper:"),
        "{item:?}"
    );
    assert!(
        scene.row_files().is_empty(),
        "the real verb leaves no row file in the tree"
    );

    // An unconfined head (no request socket) passes its own file and the verb reads it.
    let file = scene.project.parent().unwrap().join("row.json");
    fs::write(&file, body.replace("Open a row from a head", "Another row")).unwrap();
    let by_path = scene.run_as_head(
        "att-shaper-bob",
        "shaper",
        &[
            "backlog",
            "add",
            "--input",
            file.to_str().unwrap(),
            "--json",
        ],
        b"",
    );
    assert!(by_path.status.success(), "{by_path:?}");
    assert_eq!(scene.events().len(), 2, "the file's row was recorded");

    // A persona the session does not hold is not taken from the environment.
    let forged = scene.run_as_head(
        "att-shaper-bob",
        "secretary",
        &["backlog", "add", "--input", "-", "--json"],
        body.as_bytes(),
    );
    assert!(!forged.status.success());
    assert!(said(&forged, "caller-unresolved"), "{forged:?}");
    assert_eq!(scene.events().len(), 2);
}

#[test]
fn a_head_bound_to_its_agent_session_still_opens_a_row_as_its_role() {
    let scene = Scene::new("bound-session");
    scene.keep_the_coding_domain();
    scene.register_head("head:shaper-carol", "att-bound-bob");
    let pid = std::process::id();
    let gate = fgos_identity::HeadRef {
        pid,
        start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
            .unwrap()
            .start_time,
    };
    let attempt = fgos_identity::WriterKey {
        source: "FGOS_SESSION_ID",
        value: "att-bound-bob",
    };
    let agent = fgos_identity::WriterKey {
        source: "CLAUDE_CODE_SESSION_ID",
        value: "uuid-bound-bob",
    };
    fgos_identity::directory::bind_agent_session(
        &shared_root().join("state"),
        None,
        &attempt,
        &agent,
        &gate,
        pid,
        None,
    )
    .unwrap();
    // What the supervisor runs the forwarded verb with: the launcher environment of the bound agent session.
    let body = row("Open a row from a bound head").to_string();
    let out = scene.run_as_head(
        "uuid-bound-bob",
        "shaper",
        &["backlog", "add", "--input", "-", "--json"],
        body.as_bytes(),
    );
    assert!(
        out.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let events = scene.events();
    assert_eq!(events.len(), 1, "{events:?}");
    let item = scene.item(events[0]["id"].as_str().unwrap());
    assert!(
        item.created_by
            .as_deref()
            .unwrap_or("")
            .starts_with("shaper:"),
        "{item:?}"
    );
}

fn call(words: &[&str]) -> Result<portfolio::BacklogRequest, String> {
    let args: Vec<std::ffi::OsString> = words.iter().map(std::ffi::OsString::from).collect();
    portfolio::project_backlog_request(&args, std::path::PathBuf::from("."), None)
        .map_err(|e| format!("{e:?}"))
}

#[test]
fn the_door_verbs_read_their_flags_into_one_call_and_refuse_a_wrong_call() {
    let set = call(&[
        "backlog",
        "set",
        "p-1",
        "--status",
        "doing",
        "--goal-rank",
        "3",
        "--inactive",
        "--base",
        "k-last",
        "--key",
        "k",
    ])
    .unwrap()
    .door
    .unwrap();
    assert_eq!(set.sub, "set");
    assert_eq!(set.positional, vec!["p-1".to_owned()]);
    assert_eq!(
        (
            set.status.as_deref(),
            set.goal_rank,
            set.active,
            set.base.as_deref(),
            set.key.as_deref()
        ),
        (
            Some("doing"),
            Some(3),
            Some(false),
            Some("k-last"),
            Some("k")
        )
    );

    let link = call(&["backlog", "link", "p-1", "--depends-on", "p-2", "--remove"])
        .unwrap()
        .door
        .unwrap();
    assert_eq!(
        link.relations,
        vec![("dependsOn".to_owned(), "p-2".to_owned())]
    );
    assert!(link.remove);

    let query = call(&["backlog", "query", "what-if", "p-1"])
        .unwrap()
        .door
        .unwrap();
    assert_eq!(
        query.positional,
        vec!["what-if".to_owned(), "p-1".to_owned()]
    );
    assert!(call(&["backlog", "add", "--input", "-"])
        .unwrap()
        .door
        .is_none());

    for wrong in [
        &["backlog", "link", "p-1"][..],
        &["backlog", "set"][..],
        &["backlog", "set", "p-1", "--active", "--inactive"][..],
        &["backlog", "set", "p-1", "--goal-rank", "x"][..],
        &["backlog", "claim", "plan:x"][..],
    ] {
        assert!(call(wrong).is_err(), "{wrong:?} should be refused");
    }
}

// ---- discovered work (RUL45): the settle step's port over this door ----

fn discovering_caller() -> Result<AddCaller, AddRefusal> {
    Ok(AddCaller {
        persona: "agent".to_owned(),
        handle: "worker".to_owned(),
        writer: "att-own".to_owned(),
        machine: "m-test".to_owned(),
        is_agent: false,
    })
}

fn today() -> String {
    TODAY.to_owned()
}

fn block(title: &str) -> fgos_execution_engine::run_result::discovered::DiscoveredBlock {
    fgos_execution_engine::run_result::discovered::DiscoveredBlock {
        title: title.to_owned(),
        description: Some("Found while doing other work.".to_owned()),
    }
}

fn source(
    work_id: Option<&str>,
    plan_dir: Option<&str>,
) -> fgos_execution_engine::settlement::DiscoverySource {
    fgos_execution_engine::settlement::DiscoverySource {
        run_id: "run-1".to_owned(),
        work_id: work_id.map(str::to_owned),
        plan_dir: plan_dir.map(str::to_owned),
    }
}

/// A reported block becomes a row discovered from the run's item, in one `created` event that carries the link, the
/// source's area and no priority (a block has no priority field); the same title from the same source again,
/// case and spacing aside, is refused by the door; a run with no single source item records nothing.
#[test]
fn discovered_work_is_recorded_from_its_source_item_once_through_the_door() {
    use discovered_work::WorkItemDiscoveries;
    use fgos_execution_engine::settlement::DiscoveredWorkSink;
    let scene =
        Scene::new("discovered").with_near(Arc::new(|_, _, _, _, _| Ok(RowNear::default())));
    let from = scene.add(&row("Source row"), "shaper").unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let port = WorkItemDiscoveries {
        env: scene.env.clone(),
        caller: discovering_caller,
        today,
    };
    let id = port
        .capture(
            &scene.project,
            &source(Some(&from), None),
            &block("Fix the\ncache"),
        )
        .unwrap();
    let view = backlog_host::view(&scene.project, "reader").unwrap();
    let item = &view.items[&id];
    assert_eq!(item.links.discovered_from.as_deref(), Some(from.as_str()));
    assert_eq!(
        (
            item.title.as_str(),
            item.area.as_str(),
            item.priority.as_str()
        ),
        ("Fix the cache", "supervision", "")
    );
    let created = scene
        .events()
        .into_iter()
        .find(|e| e["id"] == id.as_str())
        .unwrap();
    assert_eq!(created["links"]["discoveredFrom"], from.as_str());

    let again = port
        .capture(
            &scene.project,
            &source(Some(&from), None),
            &block("fix  the CACHE"),
        )
        .unwrap_err();
    assert!(again.starts_with("discovered-already-captured"), "{again}");
    let none = port
        .capture(
            &scene.project,
            &source(Some("p-nosuchrow0"), None),
            &block("Other"),
        )
        .unwrap_err();
    assert!(none.starts_with("no source item"), "{none}");

    // A plan's source rows name the item when exactly one of them is an item.
    let plan = scene.project.join("plans/261217-0000-p");
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        format!("---\ntitle: p\nsource:\n  - plans/discussions/x.md\n  - {from}\n---\n"),
    )
    .unwrap();
    let by_plan = port
        .capture(
            &scene.project,
            &source(None, Some("261217-0000-p")),
            &block("Add a probe"),
        )
        .unwrap();
    let view = backlog_host::view(&scene.project, "reader").unwrap();
    assert_eq!(
        view.items[&by_plan].links.discovered_from.as_deref(),
        Some(from.as_str())
    );
}

#[test]
fn the_near_duplicate_search_of_an_add_leaves_other_writes_the_record_lock() {
    let scene = Scene::new("search-without-record-lock");
    let project = scene.project.clone();
    let scene = scene.with_near(Arc::new(move |_, _, _, _, _| {
        // Taking it here is what another session's write does meanwhile.
        drop(
            backlog_host::hold_write(&project).expect("the record lock is free during the search"),
        );
        Err("off in this test".to_owned())
    }));
    scene
        .add(&row("A row added beside other writes"), "lead")
        .unwrap();
    assert_eq!(scene.events().len(), 1);
}

fn recorded_row(id: &str, closed: bool) -> portfolio::RecordedRow {
    portfolio::RecordedRow {
        id: id.into(),
        title: format!("row {id}"),
        area: "supervision".into(),
        closed,
        text: None,
    }
}

fn row_file_text(id: &str, status: &str) -> String {
    let front = format!("id: {id}\ntitle: \"row\"\nstatus: {status}\npriority: P2\n");
    format!("---\n{front}area: supervision\ncreated: 2026-11-01\n---\n\n# Why\n\nOld.\n\n# Done when\n\nOld.\n\n# Notes\n\nOld.\n")
}

/// Where the record knows a row or a plan, its word decides what is closed, not the file's.
#[test]
fn the_record_alone_says_which_rows_and_plans_it_knows_are_closed() {
    let scene = Scene::new("closed-by-record");
    let archive = scene.project.join("plans/backlog-archive");
    fs::create_dir_all(&archive).unwrap();
    for id in ["p-reopenedaa", "p-uncopiedaa", "p-unknownrow"] {
        let path = archive.join(format!("{id}-a.md"));
        fs::write(path, row_file_text(id, "done")).unwrap();
    }
    write_plan(&scene.project, "260101-0000-closed-in-record", "ready", "x");
    write_plan(&scene.project, "260101-0001-reopened", "done", "x");
    let recorded = portfolio::Recorded {
        rows: vec![
            recorded_row("p-reopenedaa", false),
            recorded_row("p-uncopiedaa", true),
        ],
        plans: [
            ("plan:260101-0000-closed-in-record", "done"),
            ("plan:260101-0001-reopened", "ready"),
        ]
        .map(|(a, s)| (a.to_owned(), s.to_owned()))
        .into(),
    };
    let mut found: Vec<String> = portfolio::closed_rows(&scene.project, &recorded)
        .unwrap()
        .into_iter()
        .map(|c| c.file.path)
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            "done/260101-0000-closed-in-record.md",
            "done/p-uncopiedaa.md",
            "done/p-unknownrow.md"
        ]
    );
}

#[test]
fn a_tracked_row_the_record_holds_open_is_open_whatever_its_file_prints() {
    let scene = Scene::new("open-by-record");
    let path = "plans/backlog/p-reopenedaa-a.md";
    fs::create_dir_all(scene.project.join("plans/backlog")).unwrap();
    fs::write(
        scene.project.join(path),
        row_file_text("p-reopenedaa", "done"),
    )
    .unwrap();
    git(&scene.project, &["add", path]);
    git(&scene.project, &["commit", "-qm", "land the row"]);
    let recorded = [recorded_row("p-reopenedaa", false)];
    let open = portfolio::open_rows(&scene.project, "p-none", &recorded).unwrap();
    let ids: Vec<&str> = open.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["p-reopenedaa"]);
}

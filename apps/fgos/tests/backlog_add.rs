//! `fgos backlog add`: the one door a head opens its own backlog row through, run over a real repository with a bare
//! remote and the host's own publisher (the paths land, `wiring/session_write_publish.rs`, compiled here from its
//! source). The caller is the door's own input here (the verb takes it from Identity); what Identity answers for a
//! process is owned by the identity crate, and the socket a confined head reaches the verb through by
//! `packages/run-supervisor/rust/tests/head_request.rs`. This file owns what the door does with a row: the caps and
//! their refusal codes, the near-duplicate check, the one commit that carries the row and the index, and the
//! `createdBy` it records.
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;
#[allow(dead_code)]
#[path = "../src/wiring/session_write_publish.rs"]
mod session_write_publish;

use fgos_agent_context_engine::store::EmbedderChoice;
use portfolio::{AddCaller, AddRefusal, BacklogAddEnv, NearRows, RowSearch};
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
        let root = std::env::temp_dir().join(format!("fgos-backlog-add-{}", std::process::id()));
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
        let project = fs::canonicalize(project).unwrap();
        let scene = Scene {
            project,
            remote,
            env: BacklogAddEnv {
                publisher: session_write_publish::publisher(),
                near: portfolio::model_search(RowSearch {
                    payload_root: shipped_payload,
                    model_dir: base.join("models"),
                    embedder: EmbedderChoice::Model,
                }),
            },
        };
        scene.gates("nothing/**", "true");
        scene
    }

    /// The same scene with the search answered by `near`: the threshold and the index are the engine's own proof
    /// (`packages/agent-context-engine/rust/tests/store.rs`); what the door does with an answer is proved here.
    fn with_near(mut self, near: Arc<NearRows>) -> Self {
        self.env.near = near;
        self
    }

    /// The project's one land gate: `run`, only for paths matching `when`.
    fn gates(&self, when: &str, run: &str) {
        fs::write(
            self.project.join(".fgos/config.yaml"),
            format!("land:\n  gates:\n    - run: {run:?}\n      when: [{when:?}]\n"),
        )
        .unwrap();
    }

    fn add(&self, input: &Value, persona: &str) -> Result<Value, AddRefusal> {
        let caller = AddCaller {
            persona: persona.to_owned(),
            handle: "sam".to_owned(),
            writer: "att-own".to_owned(),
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
        "priority": "P2",
    })
}

fn refused(result: Result<Value, AddRefusal>) -> String {
    result.expect_err("the door refuses this row").code
}

#[test]
fn one_created_row_lands_with_the_index_in_one_commit_with_its_date_and_author() {
    let scene = Scene::new("lands");
    let answer = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let (id, path, commit) = (
        answer["id"].as_str().unwrap(),
        answer["path"].as_str().unwrap(),
        answer["commit"].as_str().unwrap(),
    );
    assert!(portfolio::is_valid_backlog_id(id), "{id}");
    assert_eq!(
        path,
        format!("plans/backlog/{id}-open-a-row-without-mail.md")
    );
    assert_eq!(commit, scene.remote_tip(), "the row reached origin");
    let changed = git(
        &scene.project,
        &["show", "--name-only", "--format=", commit],
    );
    let mut files: Vec<&str> = changed.lines().collect();
    files.sort();
    assert_eq!(
        files,
        ["plans/backlog.md", path],
        "the index is in the row's own commit"
    );
    let text = fs::read_to_string(scene.project.join(path)).unwrap();
    let item = portfolio::parse_backlog_item(Path::new(path), &text).unwrap();
    assert_eq!(item.status, "proposed");
    assert_eq!(item.created, TODAY);
    assert_eq!(item.created_by.as_deref(), Some("shaper:sam"));
    assert!(
        fs::read_to_string(scene.project.join("plans/backlog.md"))
            .unwrap()
            .contains(id),
        "the generated index names the row"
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
fn only_the_secretary_may_open_a_p0_row() {
    let scene = Scene::new("p0");
    let mut input = row("The owner's own urgent row");
    input["priority"] = json!("P0");
    let answer = scene.add(&input, "secretary").unwrap();
    let text = fs::read_to_string(scene.project.join(answer["path"].as_str().unwrap())).unwrap();
    assert!(text.contains("priority: P0"), "{text}");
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
    let path = answer["path"].as_str().unwrap();
    let item = portfolio::parse_backlog_item(
        Path::new(path),
        &fs::read_to_string(scene.project.join(path)).unwrap(),
    )
    .unwrap();
    assert_eq!(item.created_by.as_deref(), Some("supervisor:sam"));
    assert_eq!(item.created, TODAY);
}

#[test]
fn shell_metacharacters_in_the_title_reach_the_file_as_text() {
    let scene = Scene::new("metacharacters");
    let marker = scene.project.parent().unwrap().join("pwned");
    let title = format!(
        "$(touch {}); `touch {}` | \"quoted\" 'single' & done",
        marker.display(),
        marker.display()
    );
    let answer = scene.add(&row(&title), "planner").unwrap();
    let path = answer["path"].as_str().unwrap();
    let item = portfolio::parse_backlog_item(
        Path::new(path),
        &fs::read_to_string(scene.project.join(path)).unwrap(),
    )
    .unwrap();
    assert_eq!(item.title, title);
    assert!(!marker.exists(), "no part of the title ran");
}

#[test]
fn a_row_that_restates_an_open_row_is_refused_naming_it_and_leaves_no_file() {
    let scene = Scene::new("near-duplicate");
    let first = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    let (near_id, near_path) = (
        first["id"].as_str().unwrap().to_owned(),
        first["path"].as_str().unwrap().to_owned(),
    );
    // The search answers the first row for the next one; the candidate is on disk at its final path when asked.
    let answer = (near_id.clone(), near_path.clone());
    let scene = scene.with_near(Arc::new(move |root, id, path| {
        assert!(
            root.join(path).is_file(),
            "{path} is written before it is searched"
        );
        assert!(path.contains(id));
        Ok(Some(answer.clone()))
    }));
    let before = scene.row_files();
    let again = scene
        .add(&row("Open a row without mail"), "lead")
        .expect_err("the same row again is a near duplicate");
    assert_eq!(again.code, "near-duplicate", "{again:?}");
    assert!(again.detail.contains(&near_id), "{again:?}");
    assert!(again.detail.contains(&near_path), "{again:?}");
    assert!(again.detail.contains("session write"), "{again:?}");
    assert_eq!(scene.row_files(), before, "the refused row was taken back");
    assert_eq!(scene.remote_tip(), first["commit"].as_str().unwrap());
}

#[test]
fn a_row_unlike_every_open_row_is_created_without_a_warning() {
    let scene = Scene::new("distinct").with_near(Arc::new(|_, _, _| Ok(None)));
    let answer = scene
        .add(&row("Open a row without mail"), "shaper")
        .unwrap();
    assert_eq!(answer["warnings"], json!([]), "{answer}");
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
    assert_eq!(scene.row_files().len(), 1);
}

#[test]
fn a_refused_land_takes_the_file_back_and_answers_the_lands_own_code() {
    let scene = Scene::new("land-refused");
    scene.gates("plans/backlog/*", "false");
    let refusal = scene
        .add(&row("Open a row without mail"), "shaper")
        .expect_err("the gate refuses the land");
    assert!(!refusal.code.is_empty());
    assert!(!matches!(
        refusal.code.as_str(),
        "near-duplicate" | "section-missing"
    ));
    assert!(scene.row_files().is_empty(), "{refusal:?}");
    assert_eq!(
        scene.remote_tip(),
        git(&scene.project, &["rev-parse", "HEAD"])
    );
}

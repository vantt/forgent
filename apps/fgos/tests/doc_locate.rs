//! `fgos doc locate` as a process, the wiring proof over the locate use case: on a project with a small `docs/` tree
//! and no embedding model, the first call answers partial and starts the index worker as a detached process; a later
//! call finds text candidates; every call leaves one `fgos.doc.locate` record; a bad question is the caller's error.
//! What locate answers is owned by the `fgos-documentation` crate's tests; this file proves the binary over them.
//! The same scene proves the lifecycle door `fgos search-space` over the index that call built: what each
//! lifecycle call does is owned by the `fgos-semantic-search` crate's tests.
#![cfg(target_os = "linux")]

use fgos_semantic_search::{
    catalogue, status, stop, worker_running, EmbedderChoice, IndexHome, IndexState, SpaceId,
    DOC_LOCATE, RULES,
};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000dd";
const DRAFT: &str = "the land door rebases and pushes branches to main";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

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

/// A repository whose `docs/` is the documentation crate's fixture corpus, a private state root (so the model
/// folder is empty) and no release.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new() -> Self {
        static SCENES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-doc-locate-{}-{}",
            std::process::id(),
            SCENES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        git(&root, &["init", "-q", "-b", "main", "project"]);
        let project = root.join("project");
        git(&project, &["config", "fgos.machineid", "m-test"]);
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../packages/documentation/rust/tests/fixtures/vault"),
            &project.join("docs"),
        );
        git(&project, &["add", "."]);
        git(&project, &["commit", "-q", "-m", "init"]);
        // What an initialised project holds before its first append.
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [root.join("state"), project.join(".git/fgos"), locks] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    /// Whether an index worker holds the `doc-locate` index of this project.
    fn worker_running(&self) -> bool {
        worker_running(&docs_space(), &self.project())
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(fgos_bin())
            .current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .args(args)
            .output()
            .unwrap()
    }

    /// The `data` of a successful `--json` call.
    fn data(&self, args: &[&str]) -> Value {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        let envelope: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", String::from_utf8_lossy(&out.stdout)));
        assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
        envelope["data"].clone()
    }
}

fn docs_space() -> SpaceId {
    SpaceId::parse(DOC_LOCATE).unwrap()
}

/// Stops the worker the first call started, also when an assertion failed, then removes the scene.
impl Drop for Scene {
    fn drop(&mut self) {
        let _ = stop(&docs_space(), &self.project(), Duration::from_secs(30));
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn locate_answers_partial_starts_the_worker_finds_text_candidates_and_logs_every_call() {
    let scene = Scene::new();
    let first = scene.data(&["doc", "locate", "--draft", DRAFT, "--json"]);
    assert_eq!(
        first["partial"], true,
        "no model, so never a full answer: {first}"
    );
    for key in ["partial", "state", "action", "parts", "group"] {
        assert!(
            first.get(key).is_some(),
            "the answer carries {key}: {first}"
        );
    }
    assert!(
        scene.worker_running(),
        "the first call started the index worker"
    );

    // The worker indexes text without the model; a later call answers from it.
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut calls = 1;
    let answer = loop {
        let answer = scene.data(&["doc", "locate", "--draft", DRAFT, "--json"]);
        calls += 1;
        if answer["parts"][0]["candidates"]
            .as_array()
            .is_some_and(|c| !c.is_empty())
        {
            break answer;
        }
        assert!(
            Instant::now() < deadline,
            "no text candidates within 120 s: {answer}"
        );
        std::thread::sleep(Duration::from_millis(500));
    };
    assert_eq!(answer["partial"], true, "{answer}");
    assert_eq!(answer["state"], "model-missing", "{answer}");
    assert_eq!(
        answer["parts"][0]["candidates"][0]["path"], "docs/platform/git/decisions/land-door.md",
        "{answer}"
    );

    // The place the writer meant before it searched is in the answer for the ticket to copy; a call without it has none.
    let meant = scene.data(&[
        "doc",
        "locate",
        "--draft",
        DRAFT,
        "--intend",
        "docs/platform/git/spec.md#Rules",
        "--json",
    ]);
    assert_eq!(
        meant["intended"],
        serde_json::json!({ "path": "docs/platform/git/spec.md", "section": "Rules" })
    );
    let none = scene.data(&[
        "doc", "locate", "--draft", DRAFT, "--intend", "none", "--json",
    ]);
    assert_eq!(none["intended"], "none");
    assert!(answer.get("intended").is_none(), "{answer}");
    calls += 2;

    let records = scene.data(&["metrics", "query", "--kind", "fgos.doc.locate", "--json"]);
    assert_eq!(
        records["rows"][0]["count"], calls,
        "one record per call: {records}"
    );

    // A question with no draft, or a region the corpus does not have, is refused before anything runs.
    let empty = scene.run(&["doc", "locate", "--json"]);
    assert_eq!(empty.status.code(), Some(4), "{empty:?}");
    let area = scene.run(&["doc", "locate", "--draft", DRAFT, "--area", "nowhere"]);
    assert_eq!(area.status.code(), Some(4), "{area:?}");
    assert!(
        String::from_utf8_lossy(&area.stderr).contains("unknown area \"nowhere\""),
        "{area:?}"
    );

    // The retired index verb is no host verb any more: it reaches the payload, which this scene has none of.
    let retired = scene.run(&["doc", "index", "status"]);
    assert!(!retired.status.success(), "{retired:?}");

    // The lifecycle door. With no space it lists every declared space and the state of its index, and builds none.
    let listed = scene.data(&["search-space", "status", "--json"]);
    let ids: Vec<&str> = listed["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|space| space["id"].as_str().unwrap())
        .collect();
    let declared: Vec<&str> = catalogue().iter().map(|space| space.id.as_str()).collect();
    assert_eq!(ids, declared, "{listed}");
    let entry = |id: &str| {
        listed["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|space| space["id"] == id)
            .unwrap()
            .clone()
    };
    let docs = entry(DOC_LOCATE);
    assert_eq!(docs["state"], "model-missing", "{docs}");
    assert_eq!(docs["workerRunning"], true, "{docs}");
    assert_eq!(docs["door"], "fgos doc locate", "{docs}");
    assert!(
        docs["question"].as_str().is_some_and(|q| !q.is_empty()),
        "{docs}"
    );
    assert_eq!(
        entry(RULES)["state"],
        "absent",
        "a listing builds no index: {listed}"
    );

    // One space: status sees the running worker and its state, stop ends it, reset needs it stopped.
    fn call<'a>(words: &[&'a str]) -> Vec<&'a str> {
        let mut argv = vec!["search-space"];
        argv.extend(words);
        argv.extend(["--space", DOC_LOCATE]);
        argv
    }
    let status = scene.data(&call(&["status", "--json"]));
    assert_eq!(status["state"], "model-missing", "{status}");
    assert_eq!(status["workerRunning"], true, "{status}");
    assert_eq!(status["space"], DOC_LOCATE, "{status}");
    let busy = scene.run(&call(&["reset"]));
    assert_eq!(
        busy.status.code(),
        Some(2),
        "a running worker refuses reset: {busy:?}"
    );
    assert_eq!(
        scene.data(&call(&["stop", "--json"])),
        serde_json::json!({ "stopped": true })
    );
    let status = scene.data(&call(&["status", "--json"]));
    assert_eq!(status["workerRunning"], false, "{status}");
    assert!(!scene.worker_running(), "no worker remains");
    assert_eq!(
        scene.data(&call(&["stop", "--json"])),
        serde_json::json!({ "stopped": false })
    );
    // A wait has nothing to wait for without a worker, so it starts one; a bare status above started none.
    let waited = scene.data(&call(&["status", "--wait", "3", "--json"]));
    assert_eq!(waited["workerRunning"], true, "{waited}");
    assert_eq!(
        scene.data(&call(&["stop", "--json"])),
        serde_json::json!({ "stopped": true })
    );
    let reset = scene.data(&call(&["reset", "--json"]));
    assert_eq!(reset["result"], "reset", "{reset}");

    // The worker entry is refused by name for a space whose worker is a thread of its caller, and a word that
    // acts on one index is refused without a space.
    let thread = scene.run(&["search-space", "run", "--space", RULES]);
    assert_eq!(thread.status.code(), Some(2), "{thread:?}");
    assert!(
        String::from_utf8_lossy(&thread.stderr).contains("[not-external]"),
        "{thread:?}"
    );
    let unnamed = scene.run(&["search-space", "stop"]);
    assert_eq!(unnamed.status.code(), Some(4), "{unnamed:?}");
}

#[test]
fn a_linked_worktree_reads_the_main_index_without_writing_drops_a_vanished_file_and_every_call_is_counted(
) {
    let scene = Scene::new();
    // Main builds its index; a worker is started by the first call and answers text once it has the documents.
    scene.data(&["doc", "locate", "--draft", DRAFT, "--json"]);
    let deadline = Instant::now() + Duration::from_secs(120);
    while !scene.data(&["doc", "locate", "--draft", DRAFT, "--json"])["parts"][0]["candidates"]
        .as_array()
        .is_some_and(|c| !c.is_empty())
    {
        assert!(
            Instant::now() < deadline,
            "main's index gave no candidates in 120 s"
        );
        std::thread::sleep(Duration::from_millis(500));
    }
    let worktree = scene.root.join("linked");
    git(
        &scene.project(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "side",
            worktree.to_str().unwrap(),
        ],
    );
    let from_worktree = |args: &[&str]| {
        let out = Command::new(fgos_bin())
            .current_dir(&worktree)
            .env_clear()
            .env("HOME", scene.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", scene.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            // A worktree has no `.fgos/` of its own, so it names the project by `--dir`.
            .args(&args[..2])
            .args(["--dir", scene.project().to_str().unwrap()])
            .args(&args[2..])
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"].clone()
    };

    let answer = from_worktree(&["doc", "locate", "--draft", DRAFT, "--json"]);
    assert_eq!(
        answer["parts"][0]["candidates"][0]["path"], "docs/platform/git/decisions/land-door.md",
        "the worktree is answered from main's index: {answer}"
    );
    assert_eq!(
        answer["parts"][0]["candidates"][0]["registration"], "unregistered",
        "main's registry is empty: {answer}"
    );
    assert!(answer["indexUpdatedAt"].is_string(), "{answer}");
    assert!(answer["staleDocuments"].is_number(), "{answer}");
    // The model directory is never read: an index that does not exist answers before it.
    let home = IndexHome {
        project_root: &worktree,
        model_dir: &worktree,
        embedder: EmbedderChoice::Model,
    };
    assert_eq!(
        status(&docs_space(), &home, None).state,
        IndexState::Absent,
        "the worktree holds no index of its own"
    );

    // A document this branch removed is not a candidate, although main's index still holds it.
    fs::remove_file(worktree.join("docs/platform/git/decisions/land-door.md")).unwrap();
    let removed = from_worktree(&["doc", "locate", "--draft", DRAFT, "--json"]);
    assert!(
        removed["parts"][0]["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["path"] != "docs/platform/git/decisions/land-door.md"),
        "{removed}"
    );

    // Every call counts, a refused one too, and all of them reach main's store.
    let refused = scene.run(&["doc", "locate", "--json"]);
    assert_eq!(refused.status.code(), Some(4), "{refused:?}");
    let records = scene.data(&["metrics", "query", "--kind", "fgos.doc.locate", "--json"]);
    let counted: u64 = records["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["count"].as_u64())
        .sum();
    assert!(
        counted >= 5,
        "main's calls, the worktree's and the refused one: {records}"
    );
}

//! `fgos doc ticket` as a process, the wiring proof over the checks of the write moment: in a project that is not
//! fgOS (no governance document, no Cargo) a ticket that passes is saved in the checkout's own ignored directory,
//! one that does not is refused with nothing saved and the way to ask, a running plan whose footprint names the
//! file is a request, and from a linked worktree the ticket lands in that worktree. What each check finds is owned
//! by the `fgos-documentation` crate's tests; this file proves the binary over them.
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000ef";

fn git(dir: &Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A project that is not fgOS: a repository with a `docs/` tree and the `.fgos` marks of an initialised project.
struct Project {
    root: PathBuf,
}

impl Project {
    fn new() -> Self {
        static SCENES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-doc-ticket-{}-{}",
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
        fs::write(project.join(".gitignore"), ".fgos/\n").unwrap();
        let this = Self { root };
        this.write("docs/guide.md", "# Guide\n\n## Rules\n\ntext\n");
        this.write("docs/other.md", "# Other\n");
        git(&project, &["add", "-A"]);
        git(&project, &["commit", "-q", "-m", "state"]);
        this
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn write(&self, path: &str, text: &str) {
        let at = self.project().join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }

    /// A call from `dir`; a linked worktree has no `.fgos/` of its own, so it names the project by `--dir`.
    fn run_in(&self, dir: &Path, args: &[&str]) -> Output {
        let mut call = Command::new(fgos_bin());
        call.current_dir(dir)
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .args(&args[..2]);
        if dir != self.project() {
            call.args(["--dir", self.project().to_str().unwrap()]);
        }
        call.args(&args[2..]).output().unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.project(), args)
    }

    /// Files for one call: the ticket and the answer it came from.
    fn files(&self, name: &str, ticket: &Value, answer: &Value) -> (String, String) {
        let ticket_file = self.root.join(format!("{name}-ticket.json"));
        let answer_file = self.root.join(format!("{name}-answer.json"));
        fs::write(&ticket_file, ticket.to_string()).unwrap();
        fs::write(&answer_file, answer.to_string()).unwrap();
        (
            ticket_file.to_string_lossy().into_owned(),
            answer_file.to_string_lossy().into_owned(),
        )
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn data_of(out: &Output) -> Value {
    let envelope: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    envelope["data"].clone()
}

/// What `fgos doc locate --json` printed: the guide first, the other document second.
fn answer(intended: Option<Value>) -> Value {
    let mut data = json!({
        "partial": false,
        "state": "ready",
        "parts": [{
            "candidates": [{ "path": "docs/guide.md" }, { "path": "docs/other.md" }],
            "places": [],
            "mentions": []
        }],
        "group": null
    });
    if let Some(intended) = intended {
        data["intended"] = intended;
    }
    json!({ "contract": "fgos.v1", "ok": true, "data": data })
}

fn grow() -> Value {
    json!({
        "claim": "A guide rule grows by one sentence.",
        "decision": "grow",
        "target": { "path": "docs/guide.md", "section": "Rules" },
        "locate": {
            "query": "guide rule",
            "candidates": [
                { "path": "docs/guide.md" },
                { "path": "docs/other.md", "why_not": "states another subject" }
            ]
        }
    })
}

fn create(request: Option<&str>, decision: &str) -> Value {
    let mut ticket = json!({
        "claim": "A new guide covers the second subject.",
        "decision": decision,
        "target": { "path": "docs/second.md" },
        "locate": {
            "query": "second subject",
            "candidates": [
                { "path": "docs/guide.md", "why_not": "states the first subject" },
                { "path": "docs/other.md", "why_not": "states another subject" }
            ]
        }
    });
    if let Some(request) = request {
        ticket["request"] = json!(request);
    }
    ticket
}

#[test]
fn a_ticket_that_passes_is_saved_in_the_checkouts_ignored_directory_with_the_place_meant_and_the_search(
) {
    let project = Project::new();
    let meant = answer(Some(json!({ "path": "docs/other.md", "section": "Where" })));
    let (ticket, located) = project.files("grow", &grow(), &meant);
    let out = project.run(&[
        "doc", "ticket", "--input", &ticket, "--answer", &located, "--json",
    ]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let data = data_of(&out);
    assert_eq!(data["saved"], true, "{data}");
    let file = project.project().join(data["file"].as_str().unwrap());
    assert!(
        file.starts_with(project.project().join(".fgos-doc/tickets")),
        "{file:?}"
    );
    let saved: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved["decision"], "grow");
    assert_eq!(
        saved["intended"],
        json!({ "path": "docs/other.md", "section": "Where" })
    );
    assert_eq!(
        saved["search"],
        json!({ "complete": true, "state": "ready" })
    );
    // A call that said nothing of the place is saved too, as none, and counted apart rather than as a change.
    let (ticket, located) = project.files("none", &grow(), &answer(None));
    let out = project.run(&[
        "doc", "ticket", "--input", &ticket, "--answer", &located, "--json",
    ]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let saved: Value = serde_json::from_str(
        &fs::read_to_string(
            project
                .project()
                .join(data_of(&out)["file"].as_str().unwrap()),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(saved["intended"], "none");
    // The directory ignores itself: Git sees no change, and no project file was asked to.
    assert_eq!(
        fs::read_to_string(project.project().join(".fgos-doc/.gitignore")).unwrap(),
        "*\n"
    );
    assert_eq!(git(&project.project(), &["status", "--porcelain"]), "");
    assert_eq!(
        fgos_checkout::SCRATCH_DIR,
        ".fgos-doc",
        "the removal door names the directory the writer uses"
    );
}

#[test]
fn a_ticket_a_check_refuses_saves_nothing_and_a_writer_without_a_request_saves_it_as_ask() {
    let project = Project::new();
    let ready = answer(None);
    // A new file and no request to name: refused, and the sentence says what to do, never to open an area.
    let (ticket, located) = project.files("create", &create(None, "create"), &ready);
    let out = project.run(&["doc", "ticket", "--input", &ticket, "--answer", &located]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        text.contains("decision ask") && text.contains("lead or head"),
        "{text}"
    );
    assert!(
        !project.project().join(".fgos-doc").exists(),
        "a refusal leaves nothing behind"
    );
    // A backlog row the record does not hold is no request.
    let (ticket, located) = project.files("row", &create(Some("p-nothing"), "create"), &ready);
    let out = project.run(&[
        "doc", "ticket", "--input", &ticket, "--answer", &located, "--json",
    ]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(data_of(&out)["saved"], false);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("no such backlog row"),
        "{out:?}"
    );
    // The same claim saved as ask writes no file and passes.
    let (ticket, located) = project.files("ask", &create(None, "ask"), &ready);
    let out = project.run(&[
        "doc", "ticket", "--input", &ticket, "--answer", &located, "--json",
    ]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(data_of(&out)["decision"], "ask");
    assert!(!project.project().join("docs/second.md").exists());
    // A section the file does not have, and a candidate left unexplained, are refused.
    let mut wrong = grow();
    wrong["target"]["section"] = json!("Nowhere");
    let (ticket, located) = project.files("section", &wrong, &ready);
    let out = project.run(&["doc", "ticket", "--input", &ticket, "--answer", &located]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("has no section"),
        "{out:?}"
    );
    let mut unexplained = grow();
    unexplained["locate"]["candidates"] = json!([{ "path": "docs/guide.md" }]);
    let (ticket, located) = project.files("unexplained", &unexplained, &ready);
    let out = project.run(&["doc", "ticket", "--input", &ticket, "--answer", &located]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("docs/other.md"),
        "{out:?}"
    );
    // A call without its files is the caller's error.
    let missing = project.run(&["doc", "ticket", "--input", &ticket]);
    assert_eq!(missing.status.code(), Some(4), "{missing:?}");
}

#[test]
fn a_running_plan_whose_footprint_names_the_exact_file_is_the_request_for_it() {
    let project = Project::new();
    let ready = answer(None);
    let plan = |status: &str, footprint: &str| {
        format!(
            "---\ncontract: plan-v1\nstatus: {status}\nfootprint:\n  - {footprint}\n---\n# Plan\n"
        )
    };
    project.write("plans/p-run/plan.md", &plan("running", "docs/second.md"));
    project.write("plans/p-glob/plan.md", &plan("running", "docs/**"));
    project.write("plans/p-ready/plan.md", &plan("ready", "docs/second.md"));
    let call = |name: &str, request: &str| {
        let (ticket, located) = project.files(name, &create(Some(request), "create"), &ready);
        project.run(&[
            "doc", "ticket", "--input", &ticket, "--answer", &located, "--json",
        ])
    };
    assert_eq!(call("run", "plan:p-run").status.code(), Some(0));
    for (name, request, why) in [
        ("glob", "plan:p-glob", "does not name"),
        ("ready", "plan:p-ready", "not running"),
        ("gone", "plan:p-gone", "no such plan"),
    ] {
        let out = call(name, request);
        assert_eq!(out.status.code(), Some(1), "{request}: {out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(why),
            "{request}: {out:?}"
        );
    }
}

#[test]
fn from_a_linked_worktree_the_ticket_is_saved_in_that_worktree_and_main_holds_none() {
    let project = Project::new();
    let worktree = project.root.join("linked");
    git(
        &project.project(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "side",
            worktree.to_str().unwrap(),
        ],
    );
    let (ticket, located) = project.files("linked", &grow(), &answer(None));
    let out = project.run_in(
        &worktree,
        &[
            "doc", "ticket", "--input", &ticket, "--answer", &located, "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let file = data_of(&out)["file"].as_str().unwrap().to_owned();
    assert!(worktree.join(&file).exists(), "{file}");
    assert!(
        !project.project().join(".fgos-doc").exists(),
        "main keeps no ticket of a branch"
    );
}

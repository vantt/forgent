//! Two clones of one origin for the approval of a discussion on its branch: a shaper's linked worktree on the first,
//! a second machine that only holds what origin holds, and the owner answering from outside any agent.

use super::{git, orphan::run_orphaned};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub const DIR: &str = "ds-aaaaaaaaaa-topic";
const BRANCH: &str = "discussion/ds-aaaaaaaaaa-topic";
const SESSION: &str = "00000000-0000-4000-8000-0000000000cc";
const DISCUSSION: &str = "---\nstatus: open\n---\n\ndiscussion: open\n\n# Topic\n\n## Criteria\n\n1. It works.\n\n## Log\n\n- 2026-12-31, round 1.\n";

/// One machine: its own clone and private state.
pub struct Machine {
    pub project: PathBuf,
    state: PathBuf,
}

pub struct World {
    pub root: PathBuf,
    pub a: Machine,
    /// The branch's worktree on the first machine.
    pub tree: PathBuf,
}

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

pub fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn identify(project: &Path) {
    git(project, &["config", "user.name", "t"]);
    git(project, &["config", "user.email", "t@example.invalid"]);
}

/// What an initialised repository holds before its first append, and this machine's identity.
fn initialise(project: &Path, state: &Path) {
    let store = project.join(".git/fgos");
    let locks = store.join("events/locks");
    fs::create_dir_all(&locks).unwrap();
    fs::create_dir_all(state).unwrap();
    for private in [
        project.join(".git"),
        store.clone(),
        store.join("events"),
        locks,
        state.to_path_buf(),
    ] {
        fs::set_permissions(private, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let fence = project.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
    )
    .unwrap();
    fgos_identity::machine::mint_here(state).unwrap();
    fgos_identity::signing::mint_key(state).unwrap();
}

impl World {
    /// A trunk with no discussion, and the worktree of a branch that holds one, saved.
    pub fn new(tag: &str) -> Self {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-approval-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        git(
            &root,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=main",
                "origin.git",
            ],
        );
        git(&root, &["init", "-q", "-b", "main", "project"]);
        let project = root.join("project");
        identify(&project);
        fs::write(project.join(".gitignore"), ".fgos/\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-qm", "base"]);
        let origin = root.join("origin.git").display().to_string();
        git(&project, &["remote", "add", "origin", &origin]);
        git(&project, &["push", "-q", "-u", "origin", "main"]);
        git(&project, &["remote", "set-head", "origin", "main"]);
        let state = root.join("state");
        initialise(&project, &state);
        let mut manifest = json!({
            "schemaVersion": 2,
            "entries": { "fgos": "target/debug/fgos" },
            "components": { "payload": { "root": ".", "digest": format!("sha256:{:x}", Sha256::digest(b"[]")) } },
            "target": { "os": "linux", "arch": "x64" },
            "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
            "files": [],
        });
        let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
        manifest["artifactDigest"] =
            json!(format!("sha256:{:x}", Sha256::digest(canonical.as_bytes())));
        fs::write(root.join("manifest.json"), manifest.to_string()).unwrap();
        let tree = root.join("tree");
        let shown = tree.display().to_string();
        git(&project, &["worktree", "add", "-q", "-b", BRANCH, &shown]);
        let world = Self {
            a: Machine { project, state },
            tree,
            root,
        };
        world.write("DISCUSSION.md", DISCUSSION);
        world.write("advice.md", "advice\n");
        world.save("the discussion");
        world
    }

    /// A second machine on the same origin.
    pub fn second(&self) -> Machine {
        let origin = self.root.join("origin.git").display().to_string();
        git(&self.root, &["clone", "-q", &origin, "other"]);
        let project = self.root.join("other");
        identify(&project);
        let state = self.root.join("other-state");
        initialise(&project, &state);
        Machine { project, state }
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.tree.join("plans/discussions").join(DIR).join(name)
    }

    pub fn write(&self, name: &str, text: &str) {
        fs::create_dir_all(self.file(name).parent().unwrap()).unwrap();
        fs::write(self.file(name), text).unwrap();
    }

    /// Rewrites `from` into `to` in `DISCUSSION.md` of the branch.
    pub fn rewrite(&self, from: &str, to: &str) {
        let text = fs::read_to_string(self.file("DISCUSSION.md")).unwrap();
        assert!(text.contains(from), "{from} in {text}");
        self.write("DISCUSSION.md", &text.replacen(from, to, 1));
    }

    pub fn save(&self, message: &str) {
        git(&self.tree, &["add", "plans"]);
        git(&self.tree, &["commit", "-qm", message]);
    }

    /// Another's commit on the trunk that does not touch the discussion, then that trunk merged into the branch.
    pub fn trunk_moves(&self) {
        fs::write(self.a.project.join("other.txt"), "another's work\n").unwrap();
        git(&self.a.project, &["add", "other.txt"]);
        git(&self.a.project, &["commit", "-qm", "another"]);
        git(&self.a.project, &["push", "-q", "origin", "main"]);
        git(&self.tree, &["merge", "-q", "--no-edit", "main"]);
    }

    /// The squash land of the branch on the trunk.
    pub fn land(&self) {
        git(&self.a.project, &["merge", "--squash", "-q", BRANCH]);
        git(&self.a.project, &["commit", "-qm", "land"]);
        git(&self.a.project, &["push", "-q", "origin", "main"]);
    }

    fn command(&self, program: &Path, machine: &Machine, cwd: &Path, head: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(cwd)
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", &machine.state)
            .env("FGOS_STATE_HOME", &machine.state)
            .env("FGOS_SESSION_ID", SESSION)
            .env("FGOS_HEAD_ROLE", head)
            .env("HERDR_SOCKET_PATH", "/nonexistent")
            .env(
                "FGOS_ACTIVE_RELEASE_PATH",
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
            )
            .env("FGOS_ACTIVE_MANIFEST_PATH", self.root.join("manifest.json"));
        command
    }

    fn run(&self, machine: &Machine, cwd: &Path, head: &str, args: &[&str], stdin: &str) -> Output {
        let mut child = self
            .command(&fgos_bin(), machine, cwd, head)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        child.wait_with_output().unwrap()
    }

    /// Asks the approval question from `cwd` with `allows` as the asker writes it.
    pub fn ask_from(&self, cwd: &Path, allows: &str) -> Output {
        let input = json!({
            "stage": "approve-end-state",
            "headline": "Approve the discussion?",
            "blocks": "the settle",
            "parts": {
                "what": "it is ready",
                "cause": "every point is settled",
                "options": [
                    {"label": "Approve", "does": "d", "gain": "g", "harm": "h", "cost": "c", "recommended": true},
                    {"label": "Keep open", "does": "d", "gain": "g", "harm": "h", "cost": "c"},
                ],
                "recommendation": "Approve",
                "default": "The discussion stays open.",
                "scope": {"allows": allows, "forbids": "anything else"},
            },
        });
        self.run(
            &self.a,
            cwd,
            "",
            &[
                "questions",
                "ask",
                "--ref",
                "discussion:topic#Q1",
                "--input",
                "-",
            ],
            &input.to_string(),
        )
    }

    /// Asks from `cwd` and has the owner approve; the question id.
    pub fn approved(&self, cwd: &Path) -> String {
        let out = self.ask_from(cwd, "settling it");
        assert!(out.status.success(), "ask: {}", said(&out));
        let id = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        self.approve(&id);
        id
    }

    pub fn approve(&self, id: &str) {
        let sh = self.command(Path::new("sh"), &self.a, &self.a.project, "");
        let out = run_orphaned(
            sh,
            &self.root,
            &fgos_bin(),
            &["questions", "answer", id, "--option", "A"],
        );
        assert!(out.status.success(), "answer: {}", said(&out));
    }

    /// The question as `show --json` answers it.
    pub fn question(&self, id: &str) -> Value {
        let out = self.run(
            &self.a,
            &self.a.project,
            "",
            &["questions", "show", id, "--json"],
            "",
        );
        let doc: Value =
            serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)));
        doc["data"]["question"].clone()
    }

    /// `set discussion:<id> --status settled` by a head on `machine`.
    pub fn settle(&self, machine: &Machine) -> Output {
        self.run(
            machine,
            &machine.project,
            "head:shaper-t-topic",
            &[
                "backlog",
                "set",
                "discussion:ds-aaaaaaaaaa",
                "--status",
                "settled",
                "--json",
            ],
            "",
        )
    }

    /// The discussion put on record under its directory's name, as a head does when it makes one.
    pub fn record(&self) {
        let address = format!("discussion:{DIR}");
        let out = self.run(
            &self.a,
            &self.tree,
            "",
            &["backlog", "set", &address, "--status", "open"],
            "",
        );
        assert!(out.status.success(), "open: {}", said(&out));
    }

    /// `fgos store sync` on `machine`, after the fetch mappings `fgos doctor --fix` records on a real clone: how the
    /// record and the questions of one machine reach another.
    pub fn sync(&self, machine: &Machine) {
        use fgos_git::RepositoryConfig;
        let driver = fgos_git::GitDriver::new(&machine.state).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) = driver
            .resolve_repo(&machine.project, &machine.project)
            .unwrap()
        else {
            panic!("a repository")
        };
        let mappings = fgos_git::publication_fetch_mappings("origin").unwrap();
        driver
            .ensure_fetch_mapping(&repo, "origin", &mappings, "test-mapping")
            .unwrap();
        let out = self.run(
            machine,
            &machine.project,
            "",
            &["store", "sync", "--json"],
            "",
        );
        assert!(out.status.success(), "sync: {}", said(&out));
    }

    pub fn shown(&self, machine: &Machine) -> String {
        said(&self.run(
            machine,
            &machine.project,
            "",
            &["backlog", "show", "discussion:ds-aaaaaaaaaa", "--json"],
            "",
        ))
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

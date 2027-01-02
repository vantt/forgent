//! `fgos session start|stop|list|write|save` answered by the host itself (`apps/fgos/src/wiring/head_session/`, and
//! for a confined head its request socket). The rules are owned by the unit tests in `head_session/` (the join of
//! `list`, the start and stop use cases, and the refusal vectors of `head-session-refusals.v1.json`); this file is the
//! one wiring proof of the verb: the host parses it, refuses a malformed call with its exit code and serves it.
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

fn scratch(tag: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-session-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn fgos(project: &Path, state: &Path, args: &[&str]) -> Output {
    fgos_with(project, state, args, &[], None)
}

/// `fgos <args>` in `project` with `env` set and `stdin` piped in (none: an empty stdin).
fn fgos_with(
    project: &Path,
    state: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    stdin: Option<&str>,
) -> Output {
    use std::io::Write;
    let mut command = Command::new(fgos_bin());
    command
        .args(args)
        .current_dir(project)
        .env("FGOS_STATE_HOME", state)
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env_remove("FGOS_CONFINED")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for (key, value) in env {
        command.env(key, value);
    }
    let mut child = command.spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input
        .write_all(stdin.unwrap_or_default().as_bytes())
        .unwrap();
    drop(input);
    child.wait_with_output().unwrap()
}

/// Serves one request frame per reply on `socket` (head-request.v1.json framing) and returns the requests it saw.
fn stub_socket(socket: &Path, replies: Vec<Value>) -> std::thread::JoinHandle<Vec<Value>> {
    use std::io::{Read, Write};
    let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        for mut reply in replies {
            let (mut conn, _) = listener.accept().unwrap();
            let mut len = [0u8; 4];
            conn.read_exact(&mut len).unwrap();
            let mut body = vec![0u8; u32::from_be_bytes(len) as usize];
            conn.read_exact(&mut body).unwrap();
            let request: Value = serde_json::from_slice(&body).unwrap();
            reply["type"] = json!("REPLY");
            reply["id"] = request["id"].clone();
            seen.push(request);
            let out = reply.to_string();
            conn.write_all(&(out.len() as u32).to_be_bytes()).unwrap();
            conn.write_all(out.as_bytes()).unwrap();
        }
        seen
    })
}

/// A git project with a minted handle and an empty Identity directory.
fn project(root: &Path) -> (PathBuf, PathBuf) {
    let project = root.join("project");
    let state = root.join("state");
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(&state).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let git = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(&project)
        .status()
        .unwrap();
    assert!(git.success());
    let minted = fgos(
        &project,
        &state,
        &["identity", "project", "--init", "--handle", "t"],
    );
    assert!(
        minted.status.success(),
        "{}",
        String::from_utf8_lossy(&minted.stderr)
    );
    (project, state)
}

const DISCUSSION: &str = "plans/discussions/ds-aaaaaaaaaa-topic/DISCUSSION.md";

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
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

/// A project with a bare origin whose `origin/main` this checkout last saw BEFORE the discussion reached main:
/// `published` says whether origin holds the discussion by now.
fn discussion_project(root: &Path, published: bool) -> (PathBuf, PathBuf) {
    let (project, state) = project(root);
    use std::os::unix::fs::PermissionsExt;
    let origin = root.join("origin.git");
    git(
        root,
        &[
            "init",
            "-q",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(&project, &["config", "user.name", "Fixture"]);
    git(
        &project,
        &["config", "user.email", "fixture@example.invalid"],
    );
    fs::write(project.join(".gitignore"), ".fgos/runtime/\n.fgos/locks/\n").unwrap();
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "base"]);
    let base = git(&project, &["rev-parse", "HEAD"]);
    git(
        &project,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    git(&project, &["push", "-q", "-u", "origin", "main"]);
    git(&project, &["remote", "set-head", "origin", "main"]);
    fs::create_dir_all(project.join(DISCUSSION).parent().unwrap()).unwrap();
    fs::write(
        project.join(DISCUSSION),
        "---\nstatus: open\n---\n\n# Topic\n",
    )
    .unwrap();
    if published {
        git(&project, &["add", "plans"]);
        git(&project, &["commit", "-qm", "discussion"]);
        git(&project, &["push", "-q", "origin", "main"]);
        git(&project, &["update-ref", "refs/remotes/origin/main", &base]);
    }
    fs::set_permissions(project.join(".git"), fs::Permissions::from_mode(0o700)).unwrap();
    (project, state)
}

// The claim a start takes, asked below the start itself: a start runs only in an unconfined session.
#[test]
fn a_shapers_discussion_is_claimed_through_the_hosts_own_claim_door() {
    let world = World::new("claim", true);
    let claimed = world.ok(
        "asker",
        &[
            "internal",
            "claim-head",
            "--discussion",
            "ds-aaaaaaaaaa-topic",
            "--head",
            "head:shaper-t-topic",
            "--json",
        ],
    );
    assert_eq!(claimed["claim"], "claimed");
    assert!(world
        .holder("ds-aaaaaaaaaa-topic")
        .contains("head:shaper-t-topic"));
    let _ = fs::remove_dir_all(&world.root);
}

#[test]
fn a_shapers_branch_holds_a_discussion_that_only_just_reached_origin_and_lands_without_add_add() {
    let world = World::new("stale", true);
    let (root, project) = (world.root.clone(), world.project.clone());
    // The start goes on to launch a head, which this fixture has no runner for; the worktree is made before that.
    let said = world.start("asker", "t-topic");
    let tree = root.join("project-worktrees/ds-aaaaaaaaaa-topic");
    assert!(tree.join(DISCUSSION).is_file(), "{said}");

    // The head writes its round and the branch is merged into what origin holds: no add/add.
    let text = fs::read_to_string(tree.join(DISCUSSION)).unwrap();
    fs::write(tree.join(DISCUSSION), format!("{text}\nround one\n")).unwrap();
    git(&tree, &["commit", "-qam", "round"]);
    git(&project, &["fetch", "-q", "origin"]);
    git(
        &project,
        &["merge", "-q", "--no-edit", "discussion/ds-aaaaaaaaaa-topic"],
    );
    let landed = fs::read_to_string(project.join(DISCUSSION)).unwrap();
    assert!(landed.contains("round one"), "{landed}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_shaper_whose_discussion_the_trunk_does_not_hold_is_refused_and_leaves_no_worktree() {
    let world = World::new("missing", false);
    let (root, project) = (world.root.clone(), world.project.clone());
    let said = world.start("asker", "t-topic");
    assert!(said.contains("head-discussion-missing"), "{said}");
    assert!(said.contains(DISCUSSION), "{said}");
    assert!(
        said.contains(&git(&project, &["rev-parse", "origin/main"])),
        "{said}"
    );
    assert!(!root.join("project-worktrees/ds-aaaaaaaaaa-topic").exists());
    assert_eq!(git(&project, &["branch", "--list", "discussion/*"]), "");
    let _ = fs::remove_dir_all(&root);
}

// Why no existing test proves it: the refusal tests look at worktrees; this looks at what a failed start leaves on
// origin, through the host's own claim and release doors. This fixture has no runner, so every start fails.
#[test]
fn starts_that_keep_failing_leave_no_claim_on_origin_and_one_that_stood_before_stays() {
    let world = World::new("give-back", true);
    let (root, dir) = (world.root.clone(), "ds-aaaaaaaaaa-topic");
    // More starts than the planner cap: none of them may leave the discussion held.
    for _ in 0..3 {
        let said = world.start("asker", "t-topic");
        assert!(!said.contains("was not given back"), "{said}");
        assert_eq!(world.holder(dir), "", "{said}");
    }
    // A head that may still be starting keeps what its start claimed.
    let placement = world.pending_shaper("t-topic");
    let said = world.start("asker", "t-topic");
    assert!(world.holder(dir).contains("head:shaper-t-topic"), "{said}");
    // The claim now stands from before: a later failed start keeps it, with no head of the role left.
    fs::remove_file(&placement).unwrap();
    let said = world.start("asker", "t-topic");
    assert!(world.holder(dir).contains("head:shaper-t-topic"), "{said}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_session_start_brings_a_branch_that_lacks_the_discussion_up_to_the_trunk_first() {
    let world = World::new("existing", true);
    let (root, project) = (world.root.clone(), world.project.clone());
    // A branch cut before the discussion reached main.
    git(
        &project,
        &["branch", "discussion/ds-aaaaaaaaaa-topic", "origin/main"],
    );
    let said = world.start("asker", "t-topic");
    let tree = root.join("project-worktrees/ds-aaaaaaaaaa-topic");
    assert!(tree.join(DISCUSSION).is_file(), "{said}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn session_list_is_answered_by_the_host_and_shows_a_slept_head_as_sleeping_with_its_wake_instant() {
    let root = scratch("list");
    let (project, state) = project(&root);
    // A head retired for sleep lists as `sleeping` with the instant it wakes; one retired for good as `retired`.
    for (name, record) in [
        (
            "lead-p03",
            json!({"role": "head:lead-p03", "persona": "lead", "gen": 1, "placement": {"key": "head-lead-p03-1"},
            "startedAt": "2026-11-26T12:00:00Z", "retiredReason": "sleep", "retiredAt": "2026-11-26T13:00:00Z",
            "wakeAt": "2026-11-27T12:00:00Z", "plan": "plans/261129-0719-stop-wake-never-fire", "phase": "03"}),
        ),
        (
            "shaper-a",
            json!({"role": "head:shaper-a", "persona": "shaper", "placement": {"host": "terminal", "key": "k"},
            "startedAt": "2026-12-15T00:00:00.000Z", "retiredAt": "2026-12-15T01:00:00.000Z", "retiredReason": "done"}),
        ),
    ] {
        let lineage = project.join(".fgos/runtime/session-rotation").join(name);
        fs::create_dir_all(&lineage).unwrap();
        fs::write(lineage.join("placement.json"), record.to_string()).unwrap();
    }
    let out = fgos(&project, &state, &["session", "list", "--json"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let answer: Value = serde_json::from_str(stdout.trim()).unwrap();
    let rows = answer.get("data").unwrap_or(&answer);
    assert_eq!(
        rows,
        &json!([
            {"role": "head:lead-p03", "persona": "lead", "state": "sleeping", "startedAt": "2026-11-26T12:00:00Z",
                "wakeAt": "2026-11-27T12:00:00Z", "plan": "plans/261129-0719-stop-wake-never-fire", "phase": "03",
                "retiredAt": "2026-11-26T13:00:00Z"},
            {"role": "head:shaper-a", "persona": "shaper", "state": "retired",
                "startedAt": "2026-12-15T00:00:00.000Z", "retiredAt": "2026-12-15T01:00:00.000Z"},
        ])
    );
    let refused = fgos(&project, &state, &["session", "list", "extra"]);
    assert_eq!(
        refused.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_malformed_session_call_is_refused_as_validation_naming_the_cause_and_a_head_no_one_holds_is_not_stopped(
) {
    let root = scratch("args");
    let (project, state) = project(&root);
    for (args, why) in [
        (&["session", "start", "secretary"][..], "--name"),
        (
            &["session", "start", "secretary", "--name", "Bad_Name"][..],
            "bad-name",
        ),
        (
            &[
                "session",
                "start",
                "secretary",
                "--name",
                "miu",
                "--for-question",
            ][..],
            "--for-question",
        ),
        (&["session", "stop", "secretary"][..], "--name"),
        (
            &["session", "stop", "Bad_Persona", "--name", "miu"][..],
            "bad-persona",
        ),
        (
            &["session", "stop", "--role", "lead:L1", "--name", "x"][..],
            "takes no persona",
        ),
        (
            &[
                "session", "stop", "lead", "--name", "x", "--reason", "sleep",
            ][..],
            "wake-at-invalid",
        ),
        (&["session", "rotate", "--name", "miu"][..], "persona"),
        (&["session", "rotate", "secretary"][..], "--name"),
        (
            &["session", "rotate", "Bad_Persona", "--name", "miu"][..],
            "bad-persona",
        ),
        (
            &[
                "session",
                "rotate",
                "secretary",
                "--name",
                "miu",
                "--reason",
                "nope",
            ][..],
            "bad-reason",
        ),
        (
            &["session", "bogus", "secretary", "--name", "miu"][..],
            "unknown session subcommand",
        ),
        (&["session", "finish", "other"][..], "takes no argument"),
        (&["session", "write"][..], "requires a path"),
        (&["session", "save"][..], "at least one path"),
        (&["session", "save", "docs/backlog.md"][..], "--message"),
    ] {
        let out = fgos(&project, &state, args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(4), "{args:?}: {stderr}");
        assert!(stderr.contains(why), "{args:?}: {stderr}");
    }
    // `finish` ends the calling head, so outside a head there is no session for it to end.
    let out = fgos(&project, &state, &["session", "finish"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && stderr.contains("no-request-socket"),
        "{stderr}"
    );
    let out = fgos(
        &project,
        &state,
        &["session", "stop", "secretary", "--name", "miu", "--json"],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let answer: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(
        answer.get("data").unwrap_or(&answer),
        &json!({"stopped": false, "reason": "not-live"})
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_confined_caller_without_a_request_socket_starts_rotates_and_writes_nothing() {
    let root = scratch("nosocket");
    let (project, state) = project(&root);
    for args in [
        &["session", "start", "secretary", "--name", "miu"][..],
        &["session", "rotate", "secretary", "--name", "miu"][..],
        &["session", "write", "docs/backlog.md"][..],
        &["session", "save", "docs/backlog.md", "--message", "m"][..],
    ] {
        let out = fgos_with(
            &project,
            &state,
            args,
            &[("FGOS_CONFINED", "1")],
            Some("new\n"),
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains("no-request-socket"), "{args:?}: {stderr}");
    }
    assert!(!project.join(".fgos/runtime/session-rotation").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_heads_write_and_save_go_to_its_socket_print_the_commit_and_a_write_not_published_is_refused_by_its_code(
) {
    let root = scratch("socket");
    let (project, state) = project(&root);
    let socket = root.join("req.sock");
    let shown = socket.display().to_string();
    let env = [
        ("FGOS_CONFINED", "1"),
        ("FGOS_HEAD_REQUEST_SOCKET", shown.as_str()),
    ];
    let done = |data: Value| json!({"result": "done", "data": data});
    let server = stub_socket(
        &socket,
        vec![
            done(json!({"path": "docs/backlog.md", "bytes": 4, "commit": "c0ffee"})),
            done(json!({"path": "docs/backlog.md", "bytes": 4, "commit": "c0ffee"})),
            done(json!({"commit": "c0ffee", "paths": ["docs/a.md", "docs/b.md"]})),
            done(
                json!({"path": "docs/backlog.md", "bytes": 4, "publish": {"refusal": "land-busy", "detail": "merge slot"}}),
            ),
        ],
    );
    let write = fgos_with(
        &project,
        &state,
        &["session", "write", "docs/backlog.md"],
        &env,
        Some("new\n"),
    );
    assert!(
        write.status.success(),
        "{}",
        String::from_utf8_lossy(&write.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&write.stdout), "committed c0ffee\n");
    let based = fgos_with(
        &project,
        &state,
        &["session", "write", "docs/backlog.md", "--base", "abc123"],
        &env,
        Some("new\n"),
    );
    assert!(
        based.status.success(),
        "{}",
        String::from_utf8_lossy(&based.stderr)
    );
    let save = fgos_with(
        &project,
        &state,
        &[
            "session",
            "save",
            "docs/a.md",
            "docs/b.md",
            "--message",
            "docs: save both",
        ],
        &env,
        None,
    );
    assert_eq!(
        String::from_utf8_lossy(&save.stdout),
        "committed c0ffee\n",
        "{}",
        String::from_utf8_lossy(&save.stderr)
    );
    let unpublished = fgos_with(
        &project,
        &state,
        &["session", "write", "docs/backlog.md"],
        &env,
        Some("new\n"),
    );
    assert_eq!(unpublished.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&unpublished.stderr).contains("write-not-published"));
    let seen = server.join().unwrap();
    assert_eq!(
        (seen[0]["verb"].as_str(), &seen[0]["args"]),
        (
            Some("session write"),
            &json!({"path": "docs/backlog.md", "content": "new\n"})
        )
    );
    assert_eq!(seen[1]["args"]["base"], json!("abc123"));
    assert_eq!(
        (seen[2]["verb"].as_str(), &seen[2]["args"]),
        (
            Some("session save"),
            &json!({"paths": ["docs/a.md", "docs/b.md"], "message": "docs: save both"})
        )
    );
    let _ = fs::remove_dir_all(&root);
}

pub(crate) const ROW: &str = "p-aaaaaaaaaa";

/// [`discussion_project`] on a machine that can claim: its own id, signing key and private store directories. Its
/// HOME holds no runner config, so a start ends at the launch with everything before it done.
pub(crate) struct World {
    pub(crate) root: PathBuf,
    pub(crate) project: PathBuf,
    pub(crate) state: PathBuf,
}

impl World {
    pub(crate) fn new(tag: &str, published: bool) -> Self {
        let root = scratch(tag);
        let (project, state) = discussion_project(&root, published);
        fs::create_dir_all(root.join("home")).unwrap();
        fgos_identity::machine::mint_here(&state).unwrap();
        fgos_identity::signing::mint_key(&state).unwrap();
        hold_repository(&project);
        Self {
            root,
            project,
            state,
        }
    }

    /// A world with one proposed row `ROW` that has no `Done when` and no discussion, landed and in the record.
    pub(crate) fn with_row(tag: &str) -> Self {
        let world = Self::new(tag, false);
        fs::remove_dir_all(world.project.join("plans")).unwrap();
        let row = format!("plans/backlog/{ROW}-a-row.md");
        fs::create_dir_all(world.project.join("plans/backlog")).unwrap();
        fs::write(
            world.project.join(&row),
            format!("---\nid: {ROW}\ntitle: A row\nstatus: proposed\narea: platform\ncreated: 2026-11-20\n---\n\n# Why\n\nbecause\n"),
        )
        .unwrap();
        world.publish("a row");
        world.ok("as-person", &["backlog", "import", &row, "--json"]);
        world
    }

    /// A second machine on the same origin: its own clone, identity and private store.
    pub(crate) fn clone_world(&self, tag: &str) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch(tag);
        let (project, state) = (root.join("project"), root.join("state"));
        fs::create_dir_all(&state).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        fs::create_dir_all(root.join("home")).unwrap();
        let origin = self.root.join("origin.git").display().to_string();
        git(&root, &["clone", "-q", &origin, "project"]);
        git(&project, &["config", "user.name", "Fixture"]);
        git(
            &project,
            &["config", "user.email", "fixture@example.invalid"],
        );
        fs::set_permissions(project.join(".git"), fs::Permissions::from_mode(0o700)).unwrap();
        fgos_identity::machine::mint_here(&state).unwrap();
        fgos_identity::signing::mint_key(&state).unwrap();
        hold_repository(&project);
        Self {
            root,
            project,
            state,
        }
    }

    /// A world whose trunk holds the discussions `dirs`, each naming the row.
    fn named(tag: &str, dirs: &[&str]) -> Self {
        let world = Self::with_row(tag);
        for dir in dirs {
            world.discussion(dir);
        }
        world
    }

    /// Commits the plan files of the checkout and lands them on origin.
    pub(crate) fn publish(&self, message: &str) {
        git(&self.project, &["add", "plans"]);
        git(&self.project, &["commit", "-qm", message]);
        git(&self.project, &["push", "-q", "origin", "main"]);
    }

    /// Lands discussion `dir` that names `ROW`.
    pub(crate) fn discussion(&self, dir: &str) {
        let file = self
            .project
            .join(format!("plans/discussions/{dir}/DISCUSSION.md"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            file,
            format!("---\nstatus: open\nsource:\n  - {ROW}\n---\n\n# Topic\n"),
        )
        .unwrap();
        self.publish("a discussion of the row");
    }

    /// Makes the session `writer` hold `role`, as a launched head's session does.
    pub(crate) fn hold(&self, writer: &str, role: &str) {
        let pid = std::process::id();
        let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
            .unwrap()
            .start_time;
        fgos_identity::directory::register_writer(
            &self.state,
            None,
            &fgos_identity::WriterKey {
                source: "FGOS_SESSION_ID",
                value: writer,
            },
            &fgos_identity::HeadRef { pid, start_time },
            &[role.to_owned()],
            false,
            None,
        )
        .unwrap();
    }

    /// The manifest of the release the verbs run under: this checkout's payload.
    fn manifest(&self) -> PathBuf {
        use sha2::{Digest, Sha256};
        let path = self.root.join("manifest.json");
        if !path.exists() {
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
            fs::write(&path, manifest.to_string()).unwrap();
        }
        path
    }

    /// The variables a host process of the session `writer` runs under in this world.
    pub(crate) fn vars(&self, writer: &str) -> Vec<(&'static str, PathBuf)> {
        vec![
            ("HOME", self.root.join("home")),
            ("FGOS_STATE_ROOT", self.state.clone()),
            (
                "FGOS_ACTIVE_RELEASE_PATH",
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
            ),
            ("FGOS_ACTIVE_MANIFEST_PATH", self.manifest()),
            ("FGOS_SESSION_ID", PathBuf::from(writer)),
            ("FGOS_HEAD_ROLE", PathBuf::new()),
            ("HERDR_SOCKET_PATH", PathBuf::from("/nonexistent")),
        ]
    }

    pub(crate) fn run(&self, writer: &str, args: &[&str]) -> Output {
        self.run_with(writer, args, None)
    }

    /// [`World::run`] with `stdin` piped in.
    pub(crate) fn run_with(&self, writer: &str, args: &[&str], stdin: Option<&str>) -> Output {
        let vars = self.vars(writer);
        let vars: Vec<(&str, &str)> = vars
            .iter()
            .map(|(key, value)| (*key, value.to_str().unwrap()))
            .collect();
        fgos_with(&self.project, &self.state, args, &vars, stdin)
    }

    /// `fgos store sync`, after the fetch mappings `fgos doctor --fix` records on a real clone: how the record of
    /// one machine reaches another.
    pub(crate) fn sync_record(&self) {
        use fgos_git::RepositoryConfig;
        let driver = fgos_git::GitDriver::new(&self.state).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) =
            driver.resolve_repo(&self.project, &self.project).unwrap()
        else {
            panic!("a repository")
        };
        let mappings = fgos_git::publication_fetch_mappings("origin").unwrap();
        driver
            .ensure_fetch_mapping(&repo, "origin", &mappings, "test-mapping")
            .unwrap();
        self.ok("as-person", &["store", "sync", "--json"]);
    }

    /// `args` as the owner types them at a terminal: a person writes, and no agent CLI is above the call.
    pub(crate) fn ok_as_owner(&self, args: &[&str]) -> Value {
        let mut sh = Command::new("sh");
        sh.current_dir(&self.project)
            .env("FGOS_STATE_HOME", &self.state)
            .env_remove("FGOS_HEAD_PERSONA")
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .env_remove("FGOS_CONFINED")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .envs(self.vars("as-person"));
        let out = crate::human_gate_verb::run_orphaned(sh, &self.root, &fgos_bin(), args);
        assert!(out.status.success(), "{args:?}: {}", said(&out));
        serde_json::from_slice(&out.stdout).unwrap_or(Value::Null)
    }

    pub(crate) fn ok(&self, writer: &str, args: &[&str]) -> Value {
        let out = self.run(writer, args);
        assert!(out.status.success(), "{args:?}: {}", said(&out));
        serde_json::from_slice(&out.stdout).unwrap_or(Value::Null)
    }

    /// `session start shaper --name <name>`, asked by `writer`.
    fn start(&self, writer: &str, name: &str) -> String {
        said(&self.run(writer, &["session", "start", "shaper", "--name", name]))
    }

    /// What a start of the head `role` on the row leaves, without the start itself: the row's claim on origin and the
    /// head's worktree on the row's branch.
    pub(crate) fn open_row(&self, role: &str) -> PathBuf {
        let claim = [
            "internal",
            "claim-head",
            "--row",
            ROW,
            "--head",
            role,
            "--json",
        ];
        self.ok("asker", &claim);
        let tree = self.tree(ROW);
        let branch = format!("discussion/{ROW}");
        let at = tree.display().to_string();
        git(
            &self.project,
            &["worktree", "add", "-q", "-b", &branch, &at],
        );
        tree
    }

    /// Records that a head of `shaper-<name>` was placed and has not ended, so one of it may still be starting: a
    /// start that fails here keeps what it claimed. Answers the record.
    fn pending_shaper(&self, name: &str) -> PathBuf {
        let lineage = self
            .project
            .join(format!(".fgos/runtime/session-rotation/shaper-{name}"));
        fs::create_dir_all(&lineage).unwrap();
        let record = lineage.join("placement.json");
        let placed = r#"{"placement":{"host":"terminal","key":"k"},"runDir":"/none"}"#;
        fs::write(&record, placed).unwrap();
        record
    }

    pub(crate) fn start_on_row(&self, writer: &str) -> String {
        self.start(writer, &format!("t-{ROW}"))
    }

    pub(crate) fn tree(&self, dir: &str) -> PathBuf {
        self.root.join("project-worktrees").join(dir)
    }

    /// What origin's claim ref of `address` says, empty when there is none.
    pub(crate) fn holder(&self, address: &str) -> String {
        git(
            &self.root.join("origin.git"),
            &[
                "for-each-ref",
                "--format=%(contents)",
                &format!("refs/fgos/claims/discussion/{address}"),
            ],
        )
    }

    fn intent(&self) -> Value {
        let shown = self.ok("as-person", &["backlog", "show", ROW, "--json"]);
        shown.get("data").unwrap_or(&shown)["intent"].clone()
    }
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// What an initialised repository holds before its first append.
fn hold_repository(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let store = root.join(".git/fgos");
    let locks = store.join("events/locks");
    fs::create_dir_all(&locks).unwrap();
    for private in [store.clone(), store.join("events"), locks] {
        fs::set_permissions(private, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let fence = root.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
    )
    .unwrap();
}

// Why no existing test proves it: a shaper was refused on a row, and only the start records what the owner asked.
#[test]
fn a_shaper_opens_on_a_row_and_only_a_caller_that_speaks_for_the_owner_records_discuss() {
    for (persona, recorded) in [("supervisor", false), ("secretary", true)] {
        let world = World::with_row(&format!("row-{persona}"));
        world.hold("asker", &format!("head:{persona}-miu"));
        world.pending_shaper(&format!("t-{ROW}"));
        let said = world.start_on_row("asker");
        let tree = world.tree(ROW);
        assert!(tree.is_dir(), "{persona}: {said}");
        assert_eq!(
            git(&tree, &["branch", "--show-current"]),
            format!("discussion/{ROW}"),
            "{said}"
        );
        assert!(tree.join("plans/discussions").is_dir(), "{said}");
        assert!(
            world.holder(ROW).contains(&format!("head:shaper-t-{ROW}")),
            "{said}"
        );
        assert_eq!(
            world.intent()["word"] == "discuss",
            recorded,
            "{persona}: {said}"
        );
        let _ = fs::remove_dir_all(&world.root);
    }
}

// Why no existing test proves it: the binding is the claim's, which only a row's shaper has. A rotation and a wake
// resolve the task as this restart does.
#[test]
fn a_restart_of_a_rows_shaper_keeps_its_worktree_and_unlanded_round_after_a_discussion_reaches_main(
) {
    let world = World::with_row("row-restart");
    world.pending_shaper(&format!("t-{ROW}"));
    let first = world.start_on_row("asker");
    let tree = world.tree(ROW);
    assert!(tree.is_dir(), "{first}");
    let round = tree.join("plans/discussions/ds-bbbbbbbbbb-own/DISCUSSION.md");
    fs::create_dir_all(round.parent().unwrap()).unwrap();
    fs::write(&round, "round one\n").unwrap();
    git(&tree, &["add", "plans"]);
    git(&tree, &["commit", "-qm", "round one"]);
    // The head claims the discussion it made; it still holds the bare row's worktree.
    world.ok(
        "asker",
        &[
            "backlog",
            "claim",
            "discussion:ds-bbbbbbbbbb",
            "--holder",
            &format!("head:shaper-t-{ROW}"),
            "--why",
            "its own",
            "--json",
        ],
    );
    world.discussion("ds-cccccccccc-landed");

    let again = world.start_on_row("asker");
    assert!(!world.tree("ds-cccccccccc-landed").exists(), "{again}");
    assert_eq!(
        git(&tree, &["branch", "--show-current"]),
        format!("discussion/{ROW}"),
        "{again}"
    );
    assert_eq!(
        fs::read_to_string(&round).unwrap(),
        "round one\n",
        "{again}"
    );
    let _ = fs::remove_dir_all(&world.root);
}

// Why no existing test proves it: the vectors drive a rotation and a wake over faked ports; this is the one wiring
// proof that the host's own ports resolve them on a real worktree.
#[test]
fn a_rotation_and_a_wake_of_a_rows_shaper_keep_its_worktree_branch_and_saved_round() {
    for wake in [false, true] {
        let tag = if wake { "row-wake" } else { "row-rotate" };
        let world = World::with_row(tag);
        let name = format!("t-{ROW}");
        let tree = world.open_row(&format!("head:shaper-{name}"));
        let round = tree.join("plans/discussions/ds-bbbbbbbbbb-own/DISCUSSION.md");
        fs::create_dir_all(round.parent().unwrap()).unwrap();
        fs::write(&round, "round one\n").unwrap();
        git(&tree, &["add", "plans"]);
        git(&tree, &["commit", "-qm", "round one"]);
        // What main gains is brought into the worktree the successor takes: it shows which one that was.
        world.discussion("ds-cccccccccc-landed");

        let lineage = world
            .project
            .join(format!(".fgos/runtime/session-rotation/shaper-{name}"));
        fs::create_dir_all(&lineage).unwrap();
        let mut record = json!({
            "role": format!("head:shaper-{name}"), "persona": "shaper", "gen": 1,
            "placement": { "host": "terminal", "key": "k1" }, "runDir": world.root.join("old-run"),
        });
        if wake {
            record["retiredReason"] = json!("sleep");
        }
        fs::write(lineage.join("placement.json"), record.to_string()).unwrap();
        let said = if wake {
            world.start_on_row("asker")
        } else {
            world.hold("old-head", &format!("head:shaper-{name}"));
            let request = world.root.join("rotate.json");
            let asked = json!({ "persona": "shaper", "name": name, "reason": "manual", "projectRoot": world.project });
            fs::write(&request, asked.to_string()).unwrap();
            let request = request.display().to_string();
            said(&world.run(
                "asker",
                &["internal", "session-rotate", "--request", &request],
            ))
        };

        assert!(
            tree.join("plans/discussions/ds-cccccccccc-landed/DISCUSSION.md")
                .is_file(),
            "{tag}: {said}"
        );
        assert_eq!(
            git(&tree, &["branch", "--show-current"]),
            format!("discussion/{ROW}"),
            "{tag}: {said}"
        );
        assert_eq!(
            fs::read_to_string(&round).unwrap(),
            "round one\n",
            "{tag}: {said}"
        );
        assert!(
            !world.tree("ds-cccccccccc-landed").exists(),
            "{tag}: {said}"
        );
        let _ = fs::remove_dir_all(&world.root);
    }
}

// Why no existing test proves it: the one above the router keeps every work type on the same words.
#[test]
fn a_rows_own_work_type_decides_whether_a_shaper_opens_on_it_and_no_word_is_recorded_when_not() {
    let world = World::with_row("row-type");
    let registry = include_str!("../../../domains/coding/registry.yaml");
    let every = "onIntent:\n  \"*\":\n";
    assert!(registry.contains(every));
    // The imported row is a `feature`: its own entry sends the owner's intent elsewhere than `*` does.
    let own = "onIntent:\n  feature:\n    \"item:init\":\n      investigate: coding/investigate\n  \"*\":\n";
    let domain = world.project.join("domains/coding");
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding");
    for sub in ["workflows", "task-specs"] {
        fs::create_dir_all(domain.join(sub)).unwrap();
        for entry in fs::read_dir(shipped.join(sub)).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), domain.join(sub).join(entry.file_name())).unwrap();
            }
        }
    }
    fs::write(domain.join("registry.yaml"), registry.replace(every, own)).unwrap();
    fgos_workflow::definition::compile::compile_fixture(&world.project).unwrap();
    let claim = |world: &World| {
        said(&world.run(
            "asker",
            &[
                "internal",
                "claim-head",
                "--row",
                ROW,
                "--head",
                "head:shaper-t",
                "--json",
            ],
        ))
    };
    let refused = claim(&world);
    assert!(refused.contains("claim-usage"), "{refused}");
    assert_eq!(world.holder(ROW), "", "{refused}");
    // The same row once it takes the words of every work type: the head opens on it.
    fs::remove_dir_all(&domain).unwrap();
    let taken = claim(&world);
    assert!(world.holder(ROW).contains("head:shaper-t"), "{taken}");
    let _ = fs::remove_dir_all(&world.root);
}

// Why no existing test proves it: which discussion a row nobody holds goes to is new.
#[test]
fn a_row_nobody_holds_goes_to_the_discussion_that_names_it_and_two_or_a_settled_one_are_refused() {
    let world = World::named("row-open", &["ds-cccccccccc-one"]);
    world.pending_shaper(&format!("t-{ROW}"));
    for _ in 0..2 {
        // A restart stays in the discussion's worktree although it now holds the row too.
        let said = world.start_on_row("asker");
        assert!(world.tree("ds-cccccccccc-one").is_dir(), "{said}");
        assert!(!world.tree(ROW).exists(), "{said}");
        for address in ["ds-cccccccccc-one", ROW] {
            assert!(
                world.holder(address).contains("head:shaper-"),
                "{address}: {said}"
            );
        }
    }
    let _ = fs::remove_dir_all(&world.root);

    let world = World::named("row-two", &["ds-cccccccccc-one", "ds-dddddddddd-two"]);
    let said = world.start_on_row("asker");
    assert!(said.contains("task-ambiguous"), "{said}");
    assert!(!world.tree(ROW).exists(), "{said}");
    let _ = fs::remove_dir_all(&world.root);

    let world = World::named("row-settled", &["ds-cccccccccc-one"]);
    world.ok(
        "as-person",
        &[
            "backlog",
            "set",
            "discussion:ds-cccccccccc",
            "--status",
            "settled",
            "--json",
        ],
    );
    let said = world.start_on_row("asker");
    assert!(said.contains("discussion-not-open"), "{said}");
    assert!(!world.tree(ROW).exists(), "{said}");
    assert_eq!(world.holder(ROW), "", "{said}");
    let _ = fs::remove_dir_all(&world.root);
}

// ---- approval on the branch ---------------------------------------------------------------------------------

/// Two clones of one origin for the approval of a discussion on its branch: a shaper's linked worktree on the
/// first, a second machine that only holds what origin holds, and the owner answering from outside any agent.
mod approval {
    use super::{fgos_bin, git, said};
    use serde_json::{json, Value};
    use sha2::{Digest, Sha256};
    use std::fs;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output, Stdio};

    /// The structs that read `questions.asked` at the branch point: `packages/questions/rust/src/record.rs` of
    /// d80e487f6a, without its comments. Never follow a later change of the crate.
    #[allow(dead_code)]
    mod base {
        use serde::Deserialize;

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum Boundary {
            Grant,
            Sandbox,
            ProtectedConfig,
            LockedLaw,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
        pub enum Recipient {
            Role {
                #[serde(rename = "ref")]
                reference: String,
            },
            Party {
                #[serde(rename = "ref")]
                reference: String,
            },
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        pub struct Asker {
            pub session_id: String,
            pub handle: String,
            pub roles: Vec<String>,
            #[serde(default)]
            pub persona: Option<String>,
            #[serde(default)]
            pub pane: Option<String>,
            pub machine: String,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Ref {
            pub value: String,
            pub branch: String,
            pub commit: String,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct QuestionOption {
            pub label: String,
            pub does: String,
            pub gain: String,
            pub harm: String,
            pub cost: String,
            #[serde(default)]
            pub recommended: Option<bool>,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Scope {
            pub allows: String,
            pub forbids: String,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Parts {
            pub what: String,
            pub cause: String,
            pub options: Vec<QuestionOption>,
            pub recommendation: String,
            #[serde(default)]
            pub default: Option<String>,
            pub scope: Scope,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        pub struct Asked {
            pub id: String,
            #[serde(default)]
            pub to: Option<Recipient>,
            pub asked_at: String,
            pub asker: Asker,
            pub stage: String,
            #[serde(rename = "ref")]
            pub origin: Ref,
            pub headline: String,
            pub blocks: String,
            pub parts: Parts,
            pub migrated: bool,
            #[serde(default)]
            pub supersedes: Option<String>,
            #[serde(default)]
            pub deadline: Option<String>,
            #[serde(default)]
            pub boundary: Option<Boundary>,
        }
    }

    const DIR: &str = "ds-aaaaaaaaaa-topic";
    const BRANCH: &str = "discussion/ds-aaaaaaaaaa-topic";
    const SESSION: &str = "00000000-0000-4000-8000-0000000000cc";
    const DISCUSSION: &str = "---\nstatus: open\n---\n\ndiscussion: open\n\n# Topic\n\n## Criteria\n\n1. It works.\n\n## Log\n\n- 2026-12-31, round 1.\n";

    /// One machine: its own clone and private state.
    struct Machine {
        project: PathBuf,
        state: PathBuf,
    }

    struct World {
        root: PathBuf,
        a: Machine,
        /// The branch's worktree on the first machine.
        tree: PathBuf,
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
        fn new(tag: &str) -> Self {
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
            // A directory inside the discussion's own: every case approves it with the rest.
            world.write("notes/deep.md", "deep\n");
            world.save("the discussion");
            world
        }

        /// A second machine on the same origin.
        fn second(&self) -> Machine {
            let origin = self.root.join("origin.git").display().to_string();
            git(&self.root, &["clone", "-q", &origin, "other"]);
            let project = self.root.join("other");
            identify(&project);
            let state = self.root.join("other-state");
            initialise(&project, &state);
            Machine { project, state }
        }

        fn file(&self, name: &str) -> PathBuf {
            self.tree.join("plans/discussions").join(DIR).join(name)
        }

        fn write(&self, name: &str, text: &str) {
            fs::create_dir_all(self.file(name).parent().unwrap()).unwrap();
            fs::write(self.file(name), text).unwrap();
        }

        /// Rewrites `from` into `to` in `DISCUSSION.md` of the branch.
        fn rewrite(&self, from: &str, to: &str) {
            let text = fs::read_to_string(self.file("DISCUSSION.md")).unwrap();
            assert!(text.contains(from), "{from} in {text}");
            self.write("DISCUSSION.md", &text.replacen(from, to, 1));
        }

        fn save(&self, message: &str) {
            git(&self.tree, &["add", "plans"]);
            git(&self.tree, &["commit", "-qm", message]);
        }

        /// Another's commit on the trunk that does not touch the discussion, then that trunk merged into the branch.
        fn trunk_moves(&self) {
            fs::write(self.a.project.join("other.txt"), "another's work\n").unwrap();
            git(&self.a.project, &["add", "other.txt"]);
            git(&self.a.project, &["commit", "-qm", "another"]);
            git(&self.a.project, &["push", "-q", "origin", "main"]);
            git(&self.tree, &["merge", "-q", "--no-edit", "main"]);
        }

        /// The squash land of the branch on the trunk.
        fn land(&self) {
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

        fn run(
            &self,
            machine: &Machine,
            cwd: &Path,
            head: &str,
            args: &[&str],
            stdin: &str,
        ) -> Output {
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
        fn ask_from(&self, cwd: &Path, allows: &str) -> Output {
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
        fn approved(&self, cwd: &Path) -> String {
            let out = self.ask_from(cwd, "settling it");
            assert!(out.status.success(), "ask: {}", said(&out));
            let id = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            self.approve(&id);
            id
        }

        fn approve(&self, id: &str) {
            let sh = self.command(Path::new("sh"), &self.a, &self.a.project, "");
            let out = crate::human_gate_verb::run_orphaned(
                sh,
                &self.root,
                &fgos_bin(),
                &["questions", "answer", id, "--option", "A"],
            );
            assert!(out.status.success(), "answer: {}", said(&out));
        }

        /// The question as `show --json` answers it.
        fn question(&self, id: &str) -> Value {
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
        fn settle(&self, machine: &Machine) -> Output {
            self.settle_as(machine, "discussion:ds-aaaaaaaaaa")
        }

        /// The same, naming the discussion by `address`.
        fn settle_as(&self, machine: &Machine, address: &str) -> Output {
            self.run(
                machine,
                &machine.project,
                "head:shaper-t-topic",
                &["backlog", "set", address, "--status", "settled", "--json"],
                "",
            )
        }

        /// The discussion put on record under its directory's name, as a head does when it makes one.
        fn record(&self) {
            self.record_as(&format!("discussion:{DIR}"));
        }

        /// The discussion put on record under `address`.
        fn record_as(&self, address: &str) {
            let out = self.run(
                &self.a,
                &self.tree,
                "",
                &["backlog", "set", address, "--status", "open"],
                "",
            );
            assert!(out.status.success(), "open: {}", said(&out));
        }

        /// `fgos store sync` on `machine`, after the fetch mappings `fgos doctor --fix` records on a real clone:
        /// how the record and the questions of one machine reach another.
        fn sync(&self, machine: &Machine) {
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

        fn shown(&self, machine: &Machine) -> String {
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

    /// Every case starts calls that need this machine's private store, which the fgOS gate does not give.
    fn gated(name: &str) -> bool {
        let confined = fgos_identity::confined_by_os() == Some(true);
        if confined {
            eprintln!("skip: {name}: running under the fgOS gate");
        }
        confined
    }

    fn assert_refused(out: &Output, parts: &[&str]) {
        assert!(!out.status.success(), "{}", said(out));
        for part in parts {
            assert!(said(out).contains(part), "{part} in {}", said(out));
        }
    }

    #[test]
    fn approved_commit_asked_before_the_land_is_settled_after_one_land_and_a_merge_of_main() {
        if gated("approved_commit_asked_before_the_land") {
            return;
        }
        let world = World::new("land");
        world.record();
        let id = world.approved(&world.tree);
        let allows = world.question(&id)["asked"]["parts"]["scope"]["allows"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(
            allows.starts_with("settling it\nApproved text: sha256:"),
            "{allows}"
        );
        assert_refused(
            &world.settle(&world.a),
            &["end-state-not-approved", "is not on the trunk"],
        );
        world.trunk_moves();
        // The status line, the marker and the one log line of the approval are all the land adds.
        world.rewrite("status: open", "status: settled");
        world.rewrite("discussion: open", "discussion: settled");
        world.rewrite(
            "- 2026-12-31, round 1.\n",
            &format!("- 2026-12-31, round 1.\n- 2027-01-01, {id}, Approve\n"),
        );
        world.save("record the approval");
        world.land();
        let settled = world.settle(&world.a);
        assert!(settled.status.success(), "{}", said(&settled));
        let shown = world.shown(&world.a);
        let approved = world.question(&id)["asked"]["ref"]["commit"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(
            shown.contains(&format!("approved {approved}, landed ")),
            "{shown}"
        );
    }

    #[test]
    fn approved_commit_refuses_a_changed_criterion_and_free_text_in_the_log_line() {
        if gated("approved_commit_refuses_a_changed_criterion") {
            return;
        }
        let world = World::new("changed");
        world.record();
        let id = world.approved(&world.tree);
        world.rewrite("1. It works.", "1. It half works.");
        world.save("narrow a criterion");
        world.land();
        assert_refused(
            &world.settle(&world.a),
            &[
                "end-state-not-approved",
                "plans/discussions/ds-aaaaaaaaaa-topic/DISCUSSION.md",
                "ask again",
            ],
        );
        world.rewrite("1. It half works.", "1. It works.");
        world.rewrite(
            "- 2026-12-31, round 1.\n",
            &format!("- 2026-12-31, round 1.\n- 2027-01-01, {id}, Approve, but only part 1\n"),
        );
        world.save("a log line with more than the approval");
        git(&world.a.project, &["checkout", BRANCH, "--", "."]);
        git(&world.a.project, &["commit", "-qm", "land again"]);
        git(&world.a.project, &["push", "-q", "origin", "main"]);
        assert_refused(&world.settle(&world.a), &["differs from what", "ask again"]);
    }

    #[test]
    fn approved_commit_old_question_is_judged_as_before_and_an_askers_own_line_is_refused() {
        if gated("approved_commit_old_question") {
            return;
        }
        let world = World::new("old");
        world.record();
        let forged = format!("settling it\nApproved text: sha256:{}", "0".repeat(64));
        assert_refused(
            &world.ask_from(&world.tree, &forged),
            &["[question-unclear]", "never by the asker"],
        );
        // Asked from the main checkout, as a question of before this line was: no digest, and no landed text to hold.
        world.land();
        let id = world.approved(&world.a.project);
        assert_eq!(
            world.question(&id)["asked"]["parts"]["scope"]["allows"],
            "settling it"
        );
        world.rewrite("1. It works.", "1. It half works.");
        world.save("change after the approval");
        let settled = world.settle(&world.a);
        assert!(settled.status.success(), "{}", said(&settled));
    }

    #[test]
    fn approved_commit_asks_nothing_of_text_the_branch_has_not_saved() {
        if gated("approved_commit_asks_nothing_of_text_the_branch_has_not_saved") {
            return;
        }
        let world = World::new("unsaved");
        world.rewrite("1. It works.", "1. It half works.");
        assert_refused(
            &world.ask_from(&world.tree, "settling it"),
            &["[ref-invalid]", "DISCUSSION.md is not saved"],
        );
    }

    #[test]
    fn approved_commit_is_settled_from_the_other_machine_that_lacks_the_branch() {
        if gated("approved_commit_is_settled_from_the_other_machine") {
            return;
        }
        let world = World::new("other");
        world.record();
        // Cloned before the land: its main checkout holds no directory of the discussion, and no branch commit.
        let other = world.second();
        world.approved(&world.tree);
        world.land();
        world.sync(&world.a);
        world.sync(&other);
        let settled = world.settle(&other);
        assert!(settled.status.success(), "{}", said(&settled));
        assert!(!other.project.join("plans/discussions").exists());
    }

    // Why no existing test proves it: the other cases record the directory's name, which alone names the topic. A head
    // that makes a discussion records the short id only.
    #[test]
    fn approved_commit_on_record_by_short_id_is_found_by_topic_before_the_land() {
        if gated("approved_commit_on_record_by_short_id_before_the_land") {
            return;
        }
        let world = World::new("short-early");
        world.record_as("discussion:ds-aaaaaaaaaa");
        world.approved(&world.tree);
        // Neither the trunk nor the main checkout holds a directory of it yet.
        for address in ["discussion:ds-aaaaaaaaaa", &format!("discussion:{DIR}")] {
            assert_refused(
                &world.settle_as(&world.a, address),
                &["end-state-not-approved", "land it first"],
            );
        }
    }

    #[test]
    fn approved_commit_on_record_by_short_id_is_settled_from_the_other_machine() {
        if gated("approved_commit_on_record_by_short_id_is_settled") {
            return;
        }
        let long = format!("discussion:{DIR}");
        for (tag, address) in [
            ("short", "discussion:ds-aaaaaaaaaa"),
            ("long", long.as_str()),
        ] {
            let world = World::new(&format!("short-record-{tag}"));
            world.record_as("discussion:ds-aaaaaaaaaa");
            let other = world.second();
            world.approved(&world.tree);
            world.land();
            world.sync(&world.a);
            world.sync(&other);
            let settled = world.settle_as(&other, address);
            assert!(settled.status.success(), "{address}: {}", said(&settled));
            assert!(!other.project.join("plans/discussions").exists());
        }
    }

    // Why no existing test proves it: the question structs refuse unknown fields, so a release at the branch point
    // loses for good any question whose event grew one. The event as the store holds it is read by a frozen copy.
    #[test]
    fn approved_commit_event_is_read_by_the_question_structs_of_base() {
        if gated("approved_commit_event_is_read_by_the_question_structs_of_base") {
            return;
        }
        let world = World::new("structs");
        let id = world.approved(&world.tree);
        let asked: Vec<Value> =
            crate::store_fixture::events(&world.a.state, &world.a.project, "project:questions")
                .into_iter()
                .filter(|event| event.event_type == "questions.asked")
                .map(|event| event.payload)
                .collect();
        assert_eq!(asked.len(), 1, "{asked:?}");
        let read: base::Asked = serde_json::from_value(asked[0].clone())
            .unwrap_or_else(|error| panic!("{error}: {}", asked[0]));
        assert_eq!(read.id, id);
        let allows = read.parts.scope.allows;
        assert!(
            allows.starts_with("settling it\nApproved text: sha256:"),
            "{allows}"
        );
    }
}

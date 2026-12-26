//! The mailbox's host routes as processes: the native `hook mailbox` kind
//! (served before the composition root, a kind the host does not name refused) and
//! the `mailbox send|inbox [--claim]` verbs. One wiring proof per path; the
//! behaviours behind them are owned by the store's tests
//! (`packages/mailbox/rust/store/tests/`).
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The shell the adapters contract names for a hook, as the process table reports it: macOS's `/bin/sh` is bash,
/// which it reports as `/bin/bash`, so a test that runs a hook under a shell uses `/bin/dash` there.
fn hook_shell() -> &'static str {
    if cfg!(target_os = "macos") {
        "/bin/dash"
    } else {
        "/bin/sh"
    }
}

/// The adapters contract with every CLI's hook facts stated as measured on this platform (the hook shell as
/// [`hook_shell`] spells it), in a file the hook and the verbs read through the variable that names it. The
/// facts are measured on Linux and the product uses them only there; a wiring proof of the hook runs the same
/// logic over the same facts wherever it runs.
fn facts_here_env() -> (&'static str, &'static Path) {
    static FILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let path = FILE.get_or_init(|| {
        let text =
            fs::read_to_string(repo_root().join("packages/mailbox/contracts/adapters.v1.json"))
                .unwrap();
        let mut contract: serde_json::Value = serde_json::from_str(&text).unwrap();
        for facts in contract["hookFacts"].as_object_mut().unwrap().values_mut() {
            facts["measuredOn"]["platform"] = serde_json::Value::from(std::env::consts::OS);
            if facts["hookShell"].is_string() {
                facts["hookShell"] = serde_json::Value::from(hook_shell());
            }
            // macOS keeps no command name a process sets for itself (pi names itself `pi` under `node`): its
            // command name is the executable's file name, so the head is told by that alone there.
            if cfg!(target_os = "macos") {
                facts.as_object_mut().unwrap().remove("headComm");
            }
        }
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "mailbox-routes-adapters-{}.json",
            std::process::id()
        ));
        fs::write(&path, contract.to_string()).unwrap();
        path
    });
    (fgos_mailbox::adapters::ADAPTERS_CONTRACT_PATH_ENV, path)
}

/// The writer key the recorded Claude Code payloads name.
const WRITER: &str = "00000000-0000-4000-8000-000000000001";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

/// A temporary tree: a main checkout `main/` with `.fgos`, a `HOME`, and a
/// directory outside every repository.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        // Short: unix sockets are bound under it, and the process's temp directory is already its own.
        let root = fgos_process::test_support::temp_dir().join(format!(
            "mbr-{tag}-{}",
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("outside")).unwrap();
        fs::create_dir_all(root.join("home/.claude/sessions")).unwrap();
        git(&root, &["init", "-q", "--initial-branch=trunk", "main"]);
        fs::create_dir_all(root.join("main/.fgos")).unwrap();
        Self {
            root: fs::canonicalize(root).unwrap(),
        }
    }

    fn main(&self) -> PathBuf {
        self.root.join("main")
    }

    fn home(&self) -> PathBuf {
        self.root.join("home")
    }

    fn mailbox_dir(&self) -> PathBuf {
        self.main().join(".fgos/runtime/mailbox")
    }

    /// A command with only the variables the mailbox reads, as `writer`.
    fn command(&self, cwd: &Path, writer: Option<&str>) -> Command {
        let mut command = Command::new(fgos_bin());
        command
            .current_dir(cwd)
            .env_clear()
            .env(facts_here_env().0, facts_here_env().1)
            .env("HOME", self.home())
            .env("PATH", std::env::var_os("PATH").unwrap_or_default());
        if let Some(writer) = writer {
            command.env("FGOS_SESSION_ID", writer);
        }
        command
    }

    /// `fgos <args>` from `cwd` as `writer`, with `stdin`.
    fn run(&self, cwd: &Path, writer: Option<&str>, args: &[&str], stdin: &[u8]) -> Output {
        self.run_env(cwd, writer, args, stdin, &[])
    }

    /// [`Scene::run`] with `env` added to the command's variables.
    fn run_env(
        &self,
        cwd: &Path,
        writer: Option<&str>,
        args: &[&str],
        stdin: &[u8],
        env: &[(&str, &Path)],
    ) -> Output {
        let mut child = self
            .command(cwd, writer)
            .envs(env.iter().copied())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin);
        child.wait_with_output().unwrap()
    }

    /// The hook as Claude Code runs it: through `/bin/sh` (not exec'd), so
    /// this test process is the head; its session file names it.
    fn claude_hook(&self, event: &str, payload: &[u8]) -> Output {
        self.hook_as_head(&["--cli", "claude", "--event", event], payload)
    }

    /// `fgos hook mailbox <flags>` run the way [`Scene::claude_hook`] runs
    /// it, so a call that parses as Claude Code's reaches the record.
    fn hook_as_head(&self, flags: &[&str], payload: &[u8]) -> Output {
        self.hook_as_head_env(flags, payload, &[])
    }

    /// [`Scene::hook_as_head`] with `env` added to the hook's variables.
    fn hook_as_head_env(&self, flags: &[&str], payload: &[u8], env: &[(&str, &Path)]) -> Output {
        let own = fgos_process::facts::self_identity().unwrap();
        let pid = std::process::id();
        let session = serde_json::json!({
            "pid": pid,
            "sessionId": WRITER,
            "procStart": own.start_time,
            "kind": "interactive",
            "entrypoint": "sdk-cli",
            "name": "routes-test-5c",
            "nameSource": "derived",
        });
        fs::write(
            self.home().join(format!(".claude/sessions/{pid}.json")),
            session.to_string(),
        )
        .unwrap();
        let mut child = Command::new(hook_shell())
            .args(["-c", "\"$0\" \"$@\"; :"])
            .arg(fgos_bin())
            .args(["hook", "mailbox"])
            .args(flags)
            .current_dir(self.main())
            .env_clear()
            .env(facts_here_env().0, facts_here_env().1)
            .env("HOME", self.home())
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("CLAUDE_CODE_SESSION_ID", WRITER)
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A call refused before it reads its payload (a usage error) may close
        // stdin first; the broken pipe is then this writer's, not the hook's.
        let _ = child.stdin.take().unwrap().write_all(payload);
        child.wait_with_output().unwrap()
    }

    /// The registered head's short name, from the snapshot.
    fn head_name(&self) -> String {
        let snapshot: serde_json::Value = serde_json::from_slice(
            &fs::read(self.mailbox_dir().join("record/snapshot.json")).unwrap(),
        )
        .unwrap();
        let bindings = snapshot["bindings"].as_object().unwrap();
        bindings.values().next().unwrap()["name"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// The state of every mail in the snapshot.
    fn mail_states(&self) -> Vec<String> {
        let snapshot: serde_json::Value = serde_json::from_slice(
            &fs::read(self.mailbox_dir().join("record/snapshot.json")).unwrap(),
        )
        .unwrap();
        snapshot["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                m["state"]
                    .as_str()
                    .map(String::from)
                    .or_else(|| {
                        m["state"]
                            .as_object()
                            .and_then(|o| o.keys().next().cloned())
                    })
                    .unwrap()
            })
            .collect()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The recorded Claude Code `PostToolUse` payload.
fn post_tool_use() -> Vec<u8> {
    fs::read(
        repo_root().join("packages/mailbox/contracts/fixtures/hooks/claude/post-tool-use.json"),
    )
    .unwrap()
}

/// A spy `node` first on `PATH` that logs each start; returns its log.
fn node_spy(dir: &Path) -> (String, PathBuf) {
    let real =
        String::from_utf8(Command::new("which").arg("node").output().unwrap().stdout).unwrap();
    let log = dir.join("spy.log");
    let spy = dir.join("node");
    fs::create_dir_all(dir).unwrap();
    fgos_process::test_support::install_script(
        &spy,
        format!(
            "#!/bin/sh\necho start >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.trim()
        )
        .as_bytes(),
    );
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    (path, log)
}

#[test]
fn hook_mailbox_runs_natively_and_spawns_no_node() {
    let scene = Scene::new("native");
    let (path, log) = node_spy(&scene.root.join("spy"));
    let out = scene
        .command(&scene.main(), None)
        .env("PATH", path)
        .args([
            "hook",
            "mailbox",
            "--cli",
            "claude",
            "--event",
            "post-tool-use",
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{out:?}");
    assert!(!log.exists(), "no node child ran");
}

/// `fgos hook` runs only the kinds the host names: one it does not name is refused on stderr with the kinds it
/// does, exit 1; no kind at all prints the usage, exit 0; and a help request prints the `hook` entry. None starts
/// Node. The text is `routing::hook_refusal`'s, proved there; this proves the host answers with it.
#[test]
fn a_hook_kind_the_host_does_not_name_is_refused_and_starts_no_node() {
    let scene = Scene::new("unknown-kind");
    let (path, log) = node_spy(&scene.root.join("spy"));
    let run = |args: &[&str]| {
        scene
            .command(&scene.main(), None)
            .env("PATH", &path)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let out = run(&["hook", "no-such-kind"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).starts_with(
            "Error: Unknown hook kind \"no-such-kind\". Allowed kinds: decision-question,"
        ),
        "{out:?}"
    );
    let out = run(&["hook"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).starts_with("Usage: fgos hook <decision-question|"),
        "{out:?}"
    );
    let out = run(&["hook", "mailbox", "--help"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).starts_with("fgos — the fgOS work-item CLI"),
        "{out:?}"
    );
    assert!(!log.exists(), "no node child ran");
}

#[test]
fn every_hook_mailbox_usage_error_exits_0_with_empty_stdout_and_stderr() {
    let scene = Scene::new("usage");
    let base = ["hook", "mailbox"];
    let cases: &[&[&str]] = &[
        &["--cli", "claude", "--event", "stop", "--x", "y"],
        &["--cli", "claude"],
        &["--cli", "agy", "--event", "stop"],
        &["--cli", "claude", "--event", "pre-tool-use"],
        &["--cli", "claude", "--event", "stop", "extra"],
        &["--cli", "claude", "--cli", "codex", "--event", "stop"],
        &["--cli"],
    ];
    for case in cases {
        let args: Vec<&str> = base.iter().chain(case.iter()).copied().collect();
        let out = scene.run(&scene.main(), Some(WRITER), &args, &post_tool_use());
        assert_eq!(out.status.code(), Some(0), "{case:?}");
        assert!(
            out.stdout.is_empty() && out.stderr.is_empty(),
            "{case:?}: {out:?}"
        );
    }
    // A repeated flag is a usage error even when its last value would make a
    // call that reaches the record: run as the head, it still touches nothing.
    let repeated: [&[&str]; 2] = [
        &[
            "--cli",
            "codex",
            "--cli",
            "claude",
            "--event",
            "post-tool-use",
        ],
        &[
            "--cli",
            "claude",
            "--event",
            "stop",
            "--event",
            "post-tool-use",
        ],
    ];
    for flags in repeated {
        let out = scene.hook_as_head(flags, &post_tool_use());
        assert_eq!(out.status.code(), Some(0), "{flags:?}");
    }
    assert!(
        !scene.mailbox_dir().exists(),
        "no usage error touched the record"
    );
}

#[test]
fn hook_mailbox_outside_a_repository_or_without_dot_fgos_or_home_is_quiet_and_exits_0() {
    let scene = Scene::new("quiet");
    let hook = ["hook", "mailbox", "--cli", "claude", "--event", "stop"];
    let outside = scene.root.join("outside");
    let out = scene.run(&outside, Some(WRITER), &hook, &post_tool_use());
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());

    git(&scene.root, &["init", "-q", "bare-of-fgos"]);
    let out = scene.run(
        &scene.root.join("bare-of-fgos"),
        Some(WRITER),
        &hook,
        &post_tool_use(),
    );
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());

    // HOME unset: quiet before anything is resolved, so nothing is created
    // relative to the cwd either (tsk-43x4).
    let out = Command::new(fgos_bin())
        .args(hook)
        .current_dir(scene.main())
        .env_clear()
        .env(facts_here_env().0, facts_here_env().1)
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("FGOS_SESSION_ID", WRITER)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{out:?}");
    assert!(!scene.main().join(".local").exists());
    assert!(!scene.mailbox_dir().exists());
}

#[test]
fn hook_mailbox_and_the_verbs_use_the_main_checkouts_record_from_a_linked_worktree_a_subdirectory_and_claude_project_dir(
) {
    let scene = Scene::new("roots");
    git(
        &scene.main(),
        &[
            "-c",
            "user.name=F",
            "-c",
            "user.email=f@example.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "first",
        ],
    );
    git(&scene.main(), &["worktree", "add", "-q", "../linked"]);
    let linked = scene.root.join("linked");
    fs::create_dir_all(linked.join(".fgos")).unwrap();
    fs::create_dir_all(linked.join("deep/er")).unwrap();
    let send = ["mailbox", "send", "--to", "nobody", "hi"];

    let out = scene.run(&linked.join("deep/er"), Some("sender-a"), &send, b"");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        scene.mailbox_dir().join("record").is_dir(),
        "the main checkout's record"
    );
    assert!(
        !linked.join(".fgos/runtime").exists(),
        "never the worktree's .fgos"
    );

    fs::remove_dir_all(scene.mailbox_dir()).unwrap();
    let out = scene
        .command(&scene.root.join("outside"), Some("sender-a"))
        .env("CLAUDE_PROJECT_DIR", &linked)
        .args(send)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        scene.mailbox_dir().join("record").is_dir(),
        "CLAUDE_PROJECT_DIR, not the cwd, chose the repository"
    );
}

#[test]
fn the_verbs_name_a_place_with_no_record_as_permanent_and_a_relative_worktree_as_its_main_checkout()
{
    let scene = Scene::new("unavailable");
    let commit = [
        "-c",
        "user.name=F",
        "-c",
        "user.email=f@example.invalid",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "first",
    ];
    git(&scene.main(), &commit);
    let inbox = ["mailbox", "inbox"];
    let permanent = |out: &Output, code: &str| {
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(stdout.contains(&format!("({code})")), "{stdout}");
        assert!(
            stdout.contains("trying again will not change that"),
            "{stdout}"
        );
    };
    permanent(
        &scene.run(&scene.root.join("outside"), Some("a"), &inbox, b""),
        "no-repository",
    );

    git(
        &scene.root,
        &["init", "-q", "--initial-branch=trunk", "child"],
    );
    git(&scene.root.join("child"), &commit);
    git(
        &scene.main(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            "../child",
            "sub",
        ],
    );
    permanent(
        &scene.run(&scene.main().join("sub"), Some("a"), &inbox, b""),
        "unsupported-checkout",
    );

    git(
        &scene.main(),
        &[
            "-c",
            "worktree.useRelativePaths=true",
            "worktree",
            "add",
            "-q",
            "../rel",
        ],
    );
    let out = scene.run(&scene.root.join("rel"), Some("a"), &inbox, b"");
    assert_eq!(
        out.status.code(),
        Some(0),
        "a relative worktree reads its main checkout: {out:?}"
    );
}

#[test]
fn a_send_then_a_post_tool_use_hook_with_a_recorded_payload_delivers_and_finishes() {
    let scene = Scene::new("deliver");
    let first = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(first.status.code(), Some(0));
    assert!(
        first.stdout.is_empty(),
        "the first hook registers: {first:?}"
    );
    let name = scene.head_name();

    let sent = scene.run(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", &name, "hello from a peer"],
        b"",
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");

    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0));
    let reply: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let context = reply["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(context.contains("| hello from a peer"), "{context}");
    assert_eq!(scene.mail_states(), vec!["offered".to_string()]);
}

#[test]
fn mailbox_send_inbox_and_inbox_claim_print_contract_text_and_exit_by_outcome() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: mailbox_send_inbox_and_inbox_claim_print_contract_text_and_exit_by_outcome: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("verbs");
    let main = scene.main();
    let no_address = "This session has no mailbox address yet; it gets one at its first hook.\n";
    let out = scene.run(&main, Some(WRITER), &["mailbox", "inbox"], b"");
    assert_eq!(
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned()
        ),
        (Some(0), no_address.to_string())
    );
    let out = scene.run(&main, Some(WRITER), &["mailbox", "inbox", "--claim"], b"");
    assert_eq!(
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned()
        ),
        (Some(0), no_address.to_string())
    );
    let out = scene.run(
        &main,
        Some("sender-a"),
        &["mailbox", "send", "--to", "nobody", "hi"],
        b"",
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout).starts_with("Refused: unknown-name."),
        "{out:?}"
    );
    let out = scene.run(&main, Some("sender-a"), &["mailbox", "send", "hi"], b"");
    assert_eq!(
        out.status.code(),
        Some(4),
        "a send without --to is a usage error"
    );
    assert!(out.stdout.is_empty());
    let out = scene.run(
        &main,
        Some("sender-a"),
        &["mailbox", "send", "--bogus", "hi"],
        b"",
    );
    assert_eq!(
        out.status.code(),
        Some(4),
        "an unknown flag is a usage error"
    );

    scene.claude_hook("post-tool-use", &post_tool_use());
    let name = scene.head_name();
    let out = scene.run(
        &main,
        Some("sender-a"),
        &[
            "mailbox",
            "send",
            "--to",
            &name,
            "--",
            "--looks like a flag",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("recorded "));
    assert!(String::from_utf8_lossy(&out.stdout).contains("path: local-next-tool-call"));
    let listed = scene.run(&main, Some(WRITER), &["mailbox", "inbox"], b"");
    assert!(
        String::from_utf8_lossy(&listed.stdout).contains("state=recorded"),
        "{listed:?}"
    );
    // A head session attempt (runner id, CLI session, head request socket) reads the inbox of its CLI session;
    // without the socket it is a runner attempt with no address.
    let cli = [("CLAUDE_CODE_SESSION_ID", Path::new(WRITER))];
    let head = [
        cli[0],
        ("FGOS_HEAD_REQUEST_SOCKET", Path::new("/run/s.sock")),
    ];
    let as_head = scene.run_env(&main, Some("att-cmd_1"), &["mailbox", "inbox"], b"", &head);
    assert!(
        String::from_utf8_lossy(&as_head.stdout).contains("state=recorded"),
        "{as_head:?}"
    );
    let as_worker = scene.run_env(&main, Some("att-cmd_1"), &["mailbox", "inbox"], b"", &cli);
    assert_eq!(String::from_utf8_lossy(&as_worker.stdout), no_address);
}

#[test]
fn inbox_claim_writes_its_frames_once_and_finishes_only_after_the_write() {
    let scene = Scene::new("claim");
    let main = scene.main();
    scene.claude_hook("post-tool-use", &post_tool_use());
    let name = scene.head_name();
    scene.run(
        &main,
        Some("sender-a"),
        &["mailbox", "send", "--to", &name, "first"],
        b"",
    );

    // A stdout whose reader is gone: the write fails and nothing finishes.
    let mut child = scene
        .command(&main, Some(WRITER))
        .args(["mailbox", "inbox", "--claim"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(1), "an unwritten claim is not done");
    assert_eq!(scene.mail_states(), vec!["in-flight".to_string()]);

    // A fresh mail is claimed, written once and finished.
    scene.run(
        &main,
        Some("sender-a"),
        &["mailbox", "send", "--to", &name, "second"],
        b"",
    );
    let out = scene.run(&main, Some(WRITER), &["mailbox", "inbox", "--claim"], b"");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.matches("| second").count(), 1, "{text}");
    assert_eq!(
        scene.mail_states(),
        vec!["in-flight".to_string(), "offered".to_string()]
    );
}

#[test]
fn json_flag_wraps_the_same_answer_in_the_envelope() {
    let scene = Scene::new("json");
    let out = scene.run(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", "nobody", "hi", "--json"],
        b"",
    );
    assert_eq!(out.status.code(), Some(1));
    let envelope: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(envelope["contract"], "fgos.v1");
    assert_eq!(envelope["data"]["recorded"], false);
    assert!(envelope["data"]["text"]
        .as_str()
        .unwrap()
        .starts_with("Refused: unknown-name."));
    let out = scene.run(
        &scene.main(),
        Some(WRITER),
        &["mailbox", "inbox", "--json"],
        b"",
    );
    let envelope: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        envelope["data"]["text"],
        "This session has no mailbox address yet; it gets one at its first hook."
    );
}

/// The id a `recorded <id> for <name>` answer names.
fn recorded_id(out: &Output) -> String {
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.strip_prefix("recorded ")
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap_or_else(|| panic!("not a recorded answer: {text}"))
        .to_string()
}

#[test]
fn send_need_ack_to_a_local_head_shows_the_ack_line_in_the_receivers_frame_and_a_reply_marks_it_acknowledged_in_status(
) {
    const SENDER: &str = "00000000-0000-4000-8000-0000000000aa";
    let scene = Scene::new("need-ack");
    let main = scene.main();
    scene.claude_hook("post-tool-use", &post_tool_use());
    let _sender_head = CodexHead::start(&scene, SENDER);
    let receiver = name_of_key(&scene, WRITER);
    let sender = name_of_key(&scene, SENDER);
    let ack = |scene: &Scene| status_json(scene).1["signals"]["ack"].clone();

    let sent = scene.run(
        &main,
        Some(SENDER),
        &[
            "mailbox",
            "send",
            "--to",
            &receiver,
            "--need-ack",
            "please confirm",
        ],
        b"",
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    let report = String::from_utf8_lossy(&sent.stdout).into_owned();
    assert!(
        report.contains("You asked for an acknowledgement within 10 min"),
        "{report}"
    );
    let id = recorded_id(&sent);
    assert_eq!(
        ack(&scene),
        serde_json::json!({ "awaiting": 1, "acked": 0, "overdue": 0, "overdueIds": [] })
    );

    let frame = scene.claude_hook("post-tool-use", &post_tool_use());
    let frame: serde_json::Value = serde_json::from_slice(&frame.stdout).unwrap();
    let frame = frame["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(
        frame.contains("The sender needs to know you have taken this in, within 10 min")
            && frame.contains(&format!("--reply-to {id}")),
        "{frame}"
    );

    // An acknowledgement asks for nothing back.
    let refused = scene.run(
        &main,
        Some(WRITER),
        &[
            "mailbox",
            "send",
            "--to",
            &sender,
            "--reply-to",
            &id,
            "--need-ack",
            "ok?",
        ],
        b"",
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let text = String::from_utf8_lossy(&refused.stdout).into_owned();
    assert!(
        text.starts_with("Refused: ack-on-ack.") && text.contains("without --need-ack"),
        "{text}"
    );

    let replied = scene.run(
        &main,
        Some(WRITER),
        &[
            "mailbox",
            "send",
            "--to",
            &sender,
            "--reply-to",
            &id,
            "read, nothing to add",
        ],
        b"",
    );
    assert_eq!(replied.status.code(), Some(0), "{replied:?}");
    assert!(
        !String::from_utf8_lossy(&replied.stdout).contains("acknowledgement"),
        "a reply asks for no acknowledgement"
    );
    assert_eq!(
        ack(&scene),
        serde_json::json!({ "awaiting": 0, "acked": 1, "overdue": 0, "overdueIds": [] })
    );
    let text = scene.run(&main, Some(SENDER), &["mailbox", "status"], b"");
    assert!(
        String::from_utf8_lossy(&text.stdout)
            .contains("acknowledgement requests: awaiting=0 acknowledged=1 overdue=0"),
        "{text:?}"
    );
}

#[test]
fn a_bad_or_out_of_range_reply_by_or_one_without_need_ack_is_a_usage_error_that_records_nothing() {
    let scene = Scene::new("reply-by-usage");
    let main = scene.main();
    scene.claude_hook("post-tool-use", &post_tool_use());
    let name = scene.head_name();
    for (flags, cause) in [
        (&["--need-ack", "--reply-by", "10"][..], "wants a duration"),
        (
            &["--need-ack", "--reply-by", "ten minutes"],
            "wants a duration",
        ),
        (&["--need-ack", "--reply-by", "0m"], "wants a duration"),
        (&["--need-ack", "--reply-by", "-5m"], "wants a duration"),
        (
            &["--need-ack", "--reply-by", "30s"],
            "outside what a local acknowledgement can wait",
        ),
        (
            &["--need-ack", "--reply-by", "9999h"],
            "outside what a local acknowledgement can wait",
        ),
        (&["--reply-by", "10m"], "--reply-by needs --need-ack"),
    ] {
        let mut args = vec!["mailbox", "send", "--to", name.as_str()];
        args.extend_from_slice(flags);
        args.push("hi");
        let out = scene.run(&main, Some("sender-a"), &args, b"");
        assert_eq!(out.status.code(), Some(4), "{flags:?}: {out:?}");
        assert!(out.stdout.is_empty(), "{flags:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(cause),
            "{flags:?}: {out:?}"
        );
    }
    assert!(scene.mail_states().is_empty(), "nothing was recorded");
    let (_, status) = status_json(&scene);
    assert_eq!(status["signals"]["refusals"], serde_json::json!({}));

    let ok = scene.run(
        &main,
        Some("sender-a"),
        &[
            "mailbox",
            "send",
            "--to",
            &name,
            "--need-ack",
            "--reply-by",
            "30m",
            "hi",
        ],
        b"",
    );
    assert_eq!(ok.status.code(), Some(0), "{ok:?}");
    assert!(
        String::from_utf8_lossy(&ok.stdout).contains("within 30 min"),
        "{ok:?}"
    );
}

/// A copy of the hook shell named `codex`: an executable whose file name is the
/// one the adapters contract lists for Codex's head, standing at the direct
/// head position (the entry is its child; `; :` keeps it from exec'ing).
fn codex_like(dir: &Path) -> PathBuf {
    cli_like(dir, "codex")
}

/// A shell under the file name `name`, so the direct head check reads that
/// CLI's head executable (`codex`; pi runs `node`; `omp`).
fn cli_like(dir: &Path, name: &str) -> PathBuf {
    let bin = dir.join("bin").join(name);
    if !bin.exists() {
        fs::create_dir_all(bin.parent().unwrap()).unwrap();
        // Copied by a child process, so no descriptor open for writing is
        // inherited by a sibling test's fork (which would make the exec
        // fail with "text file busy").
        let status = Command::new("install")
            .args(["-m", "755"])
            .arg(fs::canonicalize(hook_shell()).unwrap())
            .arg(&bin)
            .status()
            .unwrap();
        assert!(status.success());
    }
    bin
}

/// The Codex hook through `codex_like` with `home` (or none), and a
/// `CLAUDE_PROJECT_DIR` its environment may carry.
fn codex_hook(scene: &Scene, home: Option<&Path>, claude_project_dir: Option<&Path>) -> Output {
    let mut payload: serde_json::Value = serde_json::from_slice(
        &fs::read(
            repo_root().join("packages/mailbox/contracts/fixtures/hooks/codex/post-tool-use.json"),
        )
        .unwrap(),
    )
    .unwrap();
    payload["session_id"] = serde_json::Value::from(WRITER);
    let mut command = Command::new(codex_like(&scene.root));
    command
        .args(["-c", "\"$0\" \"$@\"; :"])
        .arg(fgos_bin())
        .args([
            "hook",
            "mailbox",
            "--cli",
            "codex",
            "--event",
            "post-tool-use",
        ])
        .current_dir(scene.main())
        .env_clear()
        .env(facts_here_env().0, facts_here_env().1)
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(home) = home {
        command.env("HOME", home);
    }
    if let Some(dir) = claude_project_dir {
        command.env("CLAUDE_PROJECT_DIR", dir);
    }
    let mut child = command.spawn().unwrap();
    // Without HOME the hook exits at once without reading its payload, so the pipe may already be closed here;
    // the assertions are on the child's result.
    let _ = child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&payload).unwrap());
    child.wait_with_output().unwrap()
}

#[test]
fn a_codex_hook_registers_from_its_payload_only_when_home_is_set() {
    let scene = Scene::new("codex-home");
    let out = codex_hook(&scene, None, None);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{out:?}");
    assert!(
        !scene.mailbox_dir().exists(),
        "without HOME the hook resolves nothing"
    );
    assert!(!scene.main().join(".local").exists());

    // A Claude Code variable a Codex session inherited never picks the record.
    git(
        &scene.root,
        &["init", "-q", "--initial-branch=trunk", "other"],
    );
    fs::create_dir_all(scene.root.join("other/.fgos")).unwrap();
    let out = codex_hook(&scene, Some(&scene.home()), Some(&scene.root.join("other")));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        !scene.root.join("other/.fgos/runtime").exists(),
        "CLAUDE_PROJECT_DIR is read for Claude Code only"
    );
    assert!(
        scene.head_name().starts_with("main-codex"),
        "{}",
        scene.head_name()
    );
}

/// A live pi or omp head running the extension's hook call with `payload`,
/// alive until dropped: for pi, Node titled `pi` (the real head runs the
/// `node` executable and names itself `pi`); for omp, a shell under the file
/// name `omp` (omp's own binary).
struct ExtensionHead(std::process::Child);

impl ExtensionHead {
    fn start(scene: &Scene, cli: &str, key: &str) -> Self {
        let mut payload: serde_json::Value = serde_json::from_slice(
            &fs::read(repo_root().join(format!(
                "packages/mailbox/contracts/fixtures/hooks/{cli}/post-tool-use.json"
            )))
            .unwrap(),
        )
        .unwrap();
        payload["session_id"] = serde_json::Value::from(key);
        let hook = ["hook", "mailbox", "--cli", cli, "--event", "post-tool-use"];
        let mut command = if cli == "pi" {
            let mut node = Command::new("node");
            node.args([
                "-e",
                "process.title = 'pi'; const [bin, ...args] = process.argv.slice(1); \
                 require('child_process').spawnSync(bin, args, { input: require('fs').readFileSync(0), stdio: ['pipe', 'ignore', 'ignore'] }); \
                 setTimeout(() => {}, 60000);",
            ])
            .arg(fgos_bin())
            .args(hook);
            node
        } else {
            let mut sh = Command::new(cli_like(&scene.root, "omp"));
            // The trailing `:` keeps the shell from exec'ing `sleep`, which would end it as the omp executable.
            sh.args(["-c", "\"$0\" \"$@\"; sleep 60; :"])
                .arg(fgos_bin())
                .args(hook);
            sh
        };
        let mut child = command
            .current_dir(scene.main())
            .env_clear()
            .env(facts_here_env().0, facts_here_env().1)
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", scene.home())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&serde_json::to_vec(&payload).unwrap())
            .unwrap();
        Self(child)
    }

    fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for ExtensionHead {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_pi_or_omp_head_registers_with_identity_under_its_own_cli_and_is_reached_by_handle_and_by_role()
{
    for cli in ["pi", "omp"] {
        let scene = Scene::new(&format!("{cli}-head"));
        let root = identity_root(&scene);
        let head = ExtensionHead::start(&scene, cli, WRITER);
        let entries = || {
            fgos_identity::directory::list(
                &root,
                None,
                false,
                &fgos_process::facts::judge_here,
                None,
            )
            .map(|listed| listed.sessions)
            .unwrap_or_default()
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while (entries().is_empty() || !scene.mailbox_dir().join("record/snapshot.json").exists())
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(
            scene.head_name().starts_with(&format!("main-{cli}")),
            "{cli}: {}",
            scene.head_name()
        );
        let outcome =
            fs::read_to_string(scene.mailbox_dir().join("hook-outcome.json")).unwrap_or_default();
        let listed = entries();
        assert_eq!(
            listed.len(),
            1,
            "{cli}: Identity knows the head; outcome {outcome}"
        );
        let entry = &listed[0];
        assert!(
            entry.handle.starts_with(&format!("{cli}-")),
            "{cli}: the handle names the CLI from the head's ancestry: {}",
            entry.handle
        );
        // The head takes a role through Identity's own door.
        let with_role = fgos_identity::directory::Entry::new(
            entry.id.clone(),
            entry.handle.clone(),
            entry.cli.clone(),
            None,
            None,
            vec!["lead:PIOMP".to_string()],
            fgos_identity::current::os_record(head.pid()),
        );
        fgos_identity::directory::register(
            &root,
            with_role,
            true,
            &fgos_process::facts::judge_here,
        )
        .unwrap();
        for to in [entry.handle.as_str(), "lead:PIOMP"] {
            let out = send_to(&scene, to, false);
            assert_eq!(out.status.code(), Some(0), "{cli} {to}: {out:?}");
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(
                text.contains(&format!(" for {}", scene.head_name())),
                "{cli} {to}: {text}"
            );
        }
    }
}

#[test]
fn a_hook_payload_over_the_read_cap_leaves_its_reason_in_the_hook_outcome_file() {
    let scene = Scene::new("outcome");
    // Identity can take the head, so the registering call is benign too.
    identity_root(&scene);
    // The file goes only into a mailbox directory that exists: the head's
    // first call registers it.
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        !scene.mailbox_dir().join("hook-outcome.json").exists(),
        "a benign call writes no outcome"
    );
    fs::write(
        scene.main().join(".fgos/config.json"),
        r#"{"mailbox":{"hook":{"maxReadBytes":16}}}"#,
    )
    .unwrap();
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    let line: serde_json::Value = serde_json::from_slice(
        &fs::read(scene.mailbox_dir().join("hook-outcome.json"))
            .expect("the entry recorded the skipped drain"),
    )
    .unwrap();
    assert_eq!(line["reason"], "over-read-cap");
    assert_eq!(line["cli"], "claude");
}

#[test]
fn a_send_with_wake_to_a_codex_head_with_no_pane_at_an_untested_version_says_it_could_not_be_nudged_and_never_promises_its_turn_end(
) {
    let scene = Scene::new("codex-no-stop");
    let _head = CodexHead::start(&scene, WRITER);
    let name = scene.head_name();

    // The version the send reads is the `codex` first on PATH: a stand-in that names a version no contract lists.
    let bin = scene.root.join("untested-codex-bin");
    fs::create_dir_all(&bin).unwrap();
    let program = bin.join("codex");
    fgos_process::test_support::install_script(&program, b"#!/bin/sh\necho 'codex-cli 9.9.9'\n");
    let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .unwrap();
    let sent = scene.run_env(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "send", "--wake", "--to", &name, "wake up"],
        b"",
        &[("PATH", Path::new(&path))],
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    let text = String::from_utf8_lossy(&sent.stdout);
    assert!(
        text.contains("queued: it sees it at its next tool call."),
        "{text}"
    );
    // The typed channel, the only one left at an untested version, exists on Linux alone.
    let refusal = if cfg!(target_os = "linux") {
        "It could not be nudged (no-pane)"
    } else {
        "It could not be nudged (version-not-tested)"
    };
    assert!(text.contains(refusal), "{text}");
    assert!(!text.contains("or when its turn ends."), "{text}");
}

/// A Codex head that stays alive after its first hook (a copy of `/bin/sh`
/// named `codex` runs the hook with the payload naming `key`, then sleeps),
/// so a send can reach it; killed when dropped. `start` returns once that
/// first hook, its Identity step included, has finished.
struct CodexHead(std::process::Child);

impl CodexHead {
    fn start(scene: &Scene, key: &str) -> Self {
        let mut payload: serde_json::Value = serde_json::from_slice(
            &fs::read(
                repo_root()
                    .join("packages/mailbox/contracts/fixtures/hooks/codex/post-tool-use.json"),
            )
            .unwrap(),
        )
        .unwrap();
        payload["session_id"] = serde_json::Value::from(key);
        let payload_file = scene.root.join(format!("codex-payload-{key}.json"));
        let done = scene.root.join(format!("codex-hooked-{key}"));
        fs::write(&payload_file, serde_json::to_vec(&payload).unwrap()).unwrap();
        let head = Command::new(codex_like(&scene.root))
            .args([
                "-c",
                "\"$0\" hook mailbox --cli codex --event post-tool-use < \"$1\"; : > \"$2\"; exec sleep 60",
            ])
            .arg(fgos_bin())
            .arg(&payload_file)
            .arg(&done)
            .current_dir(scene.main())
            .env_clear()
            .env(facts_here_env().0, facts_here_env().1)
            .env("HOME", scene.home())
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        for _ in 0..400 {
            if done.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(done.exists(), "the Codex head's first hook did not finish");
        Self(head)
    }

    fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for CodexHead {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The short name the record gave the head of `key`.
fn name_of_key(scene: &Scene, key: &str) -> String {
    let snapshot: serde_json::Value = serde_json::from_slice(
        &fs::read(scene.mailbox_dir().join("record/snapshot.json")).unwrap(),
    )
    .unwrap();
    snapshot["bindings"][key]["name"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Identity's state root of the scene: the default under its `HOME`, with a
/// machine id minted the way `fgos doctor --fix` mints it.
fn identity_root(scene: &Scene) -> PathBuf {
    let root = scene.home().join(".local/state/fgos");
    fs::create_dir_all(&root).unwrap();
    fgos_identity::machine::mint(&root, "routes-test").unwrap();
    root
}

/// Identity's id and handle of the session `key` of `source`.
fn identity_of(root: &Path, source: &str, key: &str) -> fgos_identity::SessionInfo {
    fgos_identity::session_for(
        root,
        &fgos_identity::resolve::WriterKey { source, value: key },
        None,
    )
    .unwrap()
    .info
}

/// Registers a session in Identity's directory through Identity's own door,
/// with this test process as its live head.
fn register_identity(root: &Path, source: &str, key: &str, roles: &[&str]) -> String {
    let info = identity_of(root, source, key);
    let entry = fgos_identity::directory::Entry::new(
        info.id,
        info.handle.clone(),
        "claude".to_string(),
        None,
        None,
        roles.iter().map(|r| r.to_string()).collect(),
        fgos_identity::current::os_record(std::process::id()),
    );
    fgos_identity::directory::register(root, entry, false, &fgos_process::facts::judge_here)
        .unwrap();
    info.handle
}

/// A scene whose record holds one live Claude Code head (this test process,
/// key `WRITER`), and Identity's root.
fn scene_with_head(tag: &str) -> (Scene, PathBuf) {
    let scene = Scene::new(tag);
    let root = identity_root(&scene);
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    (scene, root)
}

fn send_to(scene: &Scene, to: &str, json: bool) -> Output {
    let mut args = vec!["mailbox", "send", "--to", to];
    if json {
        args.push("--json");
    }
    args.push("hi");
    scene.run(&scene.main(), Some("sender-a"), &args, b"")
}

#[test]
fn a_handle_identity_resolves_to_a_session_that_is_not_a_head_of_this_record_is_refused_as_unknown_like_a_name_no_session_has(
) {
    let (scene, root) = scene_with_head("alias-elsewhere");
    let elsewhere = register_identity(
        &root,
        "CLAUDE_CODE_SESSION_ID",
        "00000000-0000-4000-8000-0000000000ee",
        &[],
    );

    let out = send_to(&scene, &elsewhere, false);

    assert_eq!(out.status.code(), Some(1), "{out:?}");
    // The same answer as for a name no session has: it does not tell that a
    // session elsewhere on this machine holds it.
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "Refused: unknown-name. Candidates: none.\n"
    );
    let nobody = send_to(&scene, "claude-zzzz@nowhere", false);
    assert_eq!(nobody.stdout, out.stdout);
    assert!(scene.mail_states().is_empty());
}

#[test]
fn mailbox_list_shows_the_head_role_its_identity_entry_holds_and_none_for_a_head_without_one() {
    let (scene, root) = scene_with_head("list-role");
    let list = |scene: &Scene| {
        let out = scene.run(&scene.main(), Some("sender-a"), &["mailbox", "list"], b"");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let handle = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER).handle;
    assert!(
        !list(&scene).contains(" role="),
        "a head with no role prints no role"
    );

    register_identity(
        &root,
        "CLAUDE_CODE_SESSION_ID",
        WRITER,
        &["head:secretary-miu"],
    );

    assert_eq!(
        list(&scene),
        format!(
            "{} {handle} agent=claude tier=turn alive role=head:secretary-miu\n",
            scene.head_name()
        )
    );
}

#[test]
fn send_to_a_role_reaches_the_head_of_this_record_that_holds_it_and_names_the_holder() {
    let (scene, root) = scene_with_head("alias-role");
    let handle = register_identity(&root, "CLAUDE_CODE_SESSION_ID", WRITER, &["lead:MAIL"]);

    let out = send_to(&scene, "lead:MAIL", false);

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.starts_with("recorded ") && text.contains(&format!(" for {}", scene.head_name())),
        "{text}"
    );
    assert!(
        text.ends_with(&format!(
            "delivered to the current holder of lead:MAIL, {handle}\n"
        )),
        "{text}"
    );
    assert_eq!(scene.mail_states(), vec!["recorded".to_string()]);
}

#[test]
fn send_to_an_alias_lists_only_this_records_heads_as_candidates() {
    let (scene, root) = scene_with_head("alias-candidates");
    let ours = register_identity(&root, "CLAUDE_CODE_SESSION_ID", WRITER, &[]);
    let foreign = register_identity(
        &root,
        "CLAUDE_CODE_SESSION_ID",
        "00000000-0000-4000-8000-0000000000ff",
        &[],
    );

    let out = send_to(&scene, "@", true);

    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let envelope: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let data = &envelope["data"];
    let text = data["text"].as_str().unwrap();
    assert!(text.contains(&ours), "{text}");
    assert!(!text.contains(&foreign), "{text}");
    let candidates = data["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0]["handle"], ours);
    assert_eq!(
        candidates[0]["id"],
        identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER).id
    );
    assert_eq!(candidates[0]["liveness"], "alive");
}

#[test]
fn a_handle_identity_does_not_know_reaches_the_head_whose_derived_handle_it_is() {
    // The head registers before the machine has an id, so Identity never
    // took it; the id is minted afterwards.
    let scene = Scene::new("alias-derived");
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let root = identity_root(&scene);
    assert!(identity_sessions(&root).is_empty());
    let handle = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER).handle;

    let out = send_to(&scene, &handle, false);

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(&format!(" for {}", scene.head_name())),
        "{out:?}"
    );
}

/// The sessions Identity's directory under `root` holds.
fn identity_sessions(root: &Path) -> Vec<(String, String)> {
    fgos_identity::directory::list(root, None, false, &fgos_process::facts::judge_here, None)
        .unwrap()
        .sessions
        .into_iter()
        .map(|s| (s.id, s.handle))
        .collect()
}

fn hook_outcome(scene: &Scene) -> Option<String> {
    let bytes = fs::read(scene.mailbox_dir().join("hook-outcome.json")).ok()?;
    let line: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    line["reason"].as_str().map(String::from)
}

#[test]
fn a_registering_call_registers_the_head_with_identity_once_and_a_second_call_of_the_same_head_does_not_ask_identity(
) {
    let scene = Scene::new("ident-once");
    let root = identity_root(&scene);
    let own = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);

    let first = scene.claude_hook("post-tool-use", &post_tool_use());

    assert_eq!(first.status.code(), Some(0), "{first:?}");
    assert_eq!(identity_sessions(&root), vec![(own.id, own.handle)]);
    assert_eq!(hook_outcome(&scene), None);
    // Gone from Identity: a refreshing call of the same head does not put it back.
    fs::remove_dir_all(fgos_identity::directory::directory(&root)).unwrap();
    let again = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(again.status.code(), Some(0), "{again:?}");
    assert!(!fgos_identity::directory::directory(&root).exists());
}

/// The context a delivering Claude Code hook call injected.
fn injected(out: &Output) -> String {
    let reply: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)));
    reply["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn the_record_a_head_registers_from_its_hook_finds_it_by_its_pane_and_its_frames_name_the_senders_handle(
) {
    let scene = Scene::new("ident-ids");
    let root = identity_root(&scene);
    let pane = Path::new("w9:p42");
    let first = scene.hook_as_head_env(
        &["--cli", "claude", "--event", "post-tool-use"],
        &post_tool_use(),
        &[
            ("HERDR_PANE_ID", pane),
            ("HERDR_TAB_ID", Path::new("w9:t7")),
        ],
    );
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    let name = scene.head_name();
    let own = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);
    // One record holds the head's CLI session, pane and mailbox name.
    let record = fgos_identity::directory::resolve(
        &root,
        "w9:p42",
        &fgos_process::facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .unwrap();
    assert_eq!(record.id, own.id);
    let ids = record.ids.expect("the hook records the head's identifiers");
    assert_eq!(
        ids.cli_session.map(|c| (c.id, c.name)),
        Some((WRITER.to_string(), Some("routes-test-5c".to_string())))
    );
    assert_eq!(ids.mailbox.map(|m| m.name), Some(name.clone()));

    // `--to <pane id>` reaches the head the record names.
    let sent = send_to(&scene, "w9:p42", false);
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    assert!(
        String::from_utf8_lossy(&sent.stdout).contains(&format!(" for {name}")),
        "{sent:?}"
    );

    // Another head holding a role sends: the frame names the sender by its handle.
    const SENDER: &str = "00000000-0000-4000-8000-0000000000ab";
    let _sender_head = CodexHead::start(&scene, SENDER);
    let sender = register_identity(&root, "CODEX_THREAD_ID", SENDER, &["head:secretary-miu"]);
    let sent = scene.run(
        &scene.main(),
        Some(SENDER),
        &["mailbox", "send", "--to", &name, "from the secretary"],
        b"",
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    let context = injected(&out);
    assert!(
        context.contains(&format!(" handle=\"{sender}\" ")),
        "{context}"
    );
    assert!(context.contains("| from the secretary"), "{context}");
}

/// A role holder's send carries the role Identity gave it; once the holder
/// has ended, a reply to the role alias (all a confined lead may address)
/// finds no live holder, is held for the role, and the role's next holder
/// reads it at its drain. A role nobody ever held is still refused.
#[test]
fn a_reply_to_a_role_alias_with_no_live_holder_is_held_for_the_role_and_claimed_by_its_next_holder()
{
    const ROLE: &str = "head:supervisor-held";
    const HOLDER: &str = "00000000-0000-4000-8000-0000000000cd";
    let (scene, root) = scene_with_head("reply-held-role");
    let receiver = name_of_key(&scene, WRITER);
    let holder = CodexHead::start(&scene, HOLDER);
    let info = identity_of(&root, "CODEX_THREAD_ID", HOLDER);
    let entry = fgos_identity::directory::Entry::new(
        info.id,
        info.handle,
        "codex".to_string(),
        None,
        None,
        vec![ROLE.to_string()],
        fgos_identity::current::os_record(holder.pid()),
    );
    fgos_identity::directory::register(&root, entry, true, &fgos_process::facts::judge_here)
        .unwrap();
    let sent = scene.run(
        &scene.main(),
        Some(HOLDER),
        &["mailbox", "send", "--to", &receiver, "wake"],
        b"",
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    let snapshot: serde_json::Value = serde_json::from_slice(
        &fs::read(scene.mailbox_dir().join("record/snapshot.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(snapshot["messages"][0]["reply_role"], ROLE);
    assert_eq!(snapshot["schema_version"], 4);

    let never_held = send_to(&scene, "head:supervisor-never", false);
    assert_eq!(never_held.status.code(), Some(1), "{never_held:?}");
    assert!(
        String::from_utf8_lossy(&never_held.stdout).starts_with("Refused: unknown-name."),
        "{never_held:?}"
    );

    drop(holder);
    let reply = send_to(&scene, ROLE, false);
    assert_eq!(reply.status.code(), Some(0), "{reply:?}");
    assert_eq!(
        scene.mail_states(),
        vec!["recorded".to_string(), "recorded".to_string()]
    );

    // The next holder of the role drains it.
    register_identity(&root, "CLAUDE_CODE_SESSION_ID", WRITER, &[ROLE]);
    let drained = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(drained.status.code(), Some(0), "{drained:?}");
    let context = injected(&drained);
    assert!(context.contains("| hi"), "{context}");
}

#[test]
fn a_registering_call_whose_handle_identity_already_holds_for_another_id_registers_nothing_and_records_ident_handle_in_use(
) {
    let scene = Scene::new("ident-in-use");
    let root = identity_root(&scene);
    let own = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);
    let machine = fgos_identity::machine_info(&root).unwrap().id;
    let squatter = format!("{machine}/someone-else");
    let entry = fgos_identity::directory::Entry::new(
        squatter.clone(),
        own.handle.clone(),
        "claude".to_string(),
        None,
        None,
        Vec::new(),
        fgos_identity::current::os_record(std::process::id()),
    );
    fgos_identity::directory::register(&root, entry, false, &fgos_process::facts::judge_here)
        .unwrap();

    let out = scene.claude_hook("post-tool-use", &post_tool_use());

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(identity_sessions(&root), vec![(squatter, own.handle)]);
    assert_eq!(hook_outcome(&scene).as_deref(), Some("ident-handle-in-use"));
}

#[test]
fn a_hook_call_whose_identity_step_fails_still_exits_0_with_empty_stdout_and_records_the_failure() {
    let scene = Scene::new("ident-fails");
    // No machine id: Identity refuses to name the session.

    let out = scene.claude_hook("post-tool-use", &post_tool_use());

    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{out:?}");
    assert!(
        scene.head_name().starts_with("main-claude"),
        "still registered in the mailbox"
    );
    assert_eq!(
        hook_outcome(&scene).as_deref(),
        Some("ident:machine-id-missing")
    );
}

#[test]
fn the_hook_and_a_sender_resolve_the_same_identity_state_root_under_an_explicit_fgos_state_root() {
    let scene = Scene::new("ident-root");
    let pinned = scene.root.join("pinned-state");
    fs::create_dir_all(&pinned).unwrap();
    fgos_identity::machine::mint(&pinned, "routes-test").unwrap();
    let env = [("FGOS_STATE_ROOT", pinned.as_path())];

    let out = scene.hook_as_head_env(
        &["--cli", "claude", "--event", "post-tool-use"],
        &post_tool_use(),
        &env,
    );

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let own = identity_of(&pinned, "CLAUDE_CODE_SESSION_ID", WRITER);
    assert_eq!(
        identity_sessions(&pinned),
        vec![(own.id, own.handle.clone())]
    );
    assert!(
        !scene.home().join(".local/state/fgos").exists(),
        "HOME's root untouched"
    );
    let sent = scene.run_env(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", &own.handle, "hi"],
        b"",
        &env,
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    // Without the pinned root the sender reads HOME's, which knows no machine.
    let unpinned = send_to(&scene, &own.handle, false);
    assert_eq!(unpinned.status.code(), Some(1), "{unpinned:?}");
}

/// `fgos mailbox status --json` from the main checkout: its exit code and envelope data.
fn status_json(scene: &Scene) -> (Option<i32>, serde_json::Value) {
    let out = scene.run(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );
    let envelope: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    (out.status.code(), envelope["data"].clone())
}

#[test]
fn a_project_migrated_to_config_yaml_has_its_mailbox_section_applied_through_the_config_door() {
    let scene = Scene::new("config-migrated");
    identity_root(&scene);
    scene.claude_hook("post-tool-use", &post_tool_use());
    let name = scene.head_name();
    // What `fgos config migrate` leaves: the section in config.yaml, the tombstone in config.json.
    fs::write(
        scene.main().join(".fgos/config.yaml"),
        "mailbox:\n  maxBodyBytes: 4\n",
    )
    .unwrap();
    fs::write(
        scene.main().join(".fgos/config.json"),
        format!("{}\n", fgos_config::files::TOMBSTONE),
    )
    .unwrap();
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{out:?}");
    assert_eq!(hook_outcome(&scene), None, "the migrated config reads");
    let (code, data) = status_json(&scene);
    assert_eq!((code, &data["config"]), (Some(0), &serde_json::Value::Null));

    let sent = scene.run(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", &name, "hello"],
        b"",
    );
    assert_eq!(sent.status.code(), Some(1), "{sent:?}");
    assert!(
        String::from_utf8_lossy(&sent.stdout).contains("too-large"),
        "config.yaml's body cap applies: {sent:?}"
    );
}

#[test]
fn a_pre_migration_config_json_with_a_wrong_mailbox_value_leaves_the_config_doors_reason_until_it_is_fixed(
) {
    let scene = Scene::new("config-wrong");
    identity_root(&scene);
    scene.claude_hook("post-tool-use", &post_tool_use());
    let config = scene.main().join(".fgos/config.json");
    fs::write(&config, r#"{"mailbox":{"hook":{"budgetMs":"fast"}}}"#).unwrap();
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    // The schema refuses the read as a whole; the mailbox uses none of it.
    assert_eq!(
        hook_outcome(&scene).as_deref(),
        Some("config:config-schema")
    );
    let (code, data) = status_json(&scene);
    assert_eq!(
        (code, &data["config"]),
        (Some(1), &serde_json::json!("config:config-schema"))
    );

    fs::write(&config, r#"{"mailbox":{"hook":{"budgetMs":4000}}}"#).unwrap();
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        hook_outcome(&scene),
        None,
        "a config read again clears its reason"
    );
    let (code, data) = status_json(&scene);
    assert_eq!((code, &data["config"]), (Some(0), &serde_json::Value::Null));
}

#[test]
fn mailbox_list_and_status_run_natively_read_the_record_and_create_nothing() {
    let scene = Scene::new("list-status");
    let (path, log) = node_spy(&scene.root.join("spy"));
    let native = |args: &[&str]| {
        scene
            .command(&scene.main(), Some("sender-a"))
            .env("PATH", &path)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };

    let empty = native(&["mailbox", "status", "--json"]);
    assert_eq!(empty.status.code(), Some(0), "{empty:?}");
    let envelope: serde_json::Value = serde_json::from_slice(&empty.stdout).unwrap();
    assert_eq!(envelope["data"]["record"], "none");
    assert!(
        !scene.main().join(".fgos/runtime").exists(),
        "status created nothing"
    );
    let none = native(&["mailbox", "list"]);
    assert_eq!(
        String::from_utf8_lossy(&none.stdout),
        "No heads in this project's mailbox yet.\n"
    );
    assert!(
        !scene.main().join(".fgos/runtime").exists(),
        "list created nothing"
    );

    let root = identity_root(&scene);
    scene.claude_hook("post-tool-use", &post_tool_use());
    let handle = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER).handle;
    let listed = native(&["mailbox", "list"]);
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    assert_eq!(
        String::from_utf8_lossy(&listed.stdout),
        format!(
            "{} {handle} agent=claude tier=turn alive\n",
            scene.head_name()
        )
    );
    let status = native(&["mailbox", "status", "--json"]);
    let envelope: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(envelope["data"]["record"], "ok");
    assert_eq!(envelope["data"]["heads"], 1);
    assert!(
        envelope["data"].get("incoming").is_none(),
        "no pending mail, no incoming section"
    );

    // Pending mail shows in the recipient's status by sender and age, without its body, and stays pending.
    let name = scene.head_name();
    let sent = native(&["mailbox", "send", "--to", &name, "secret-body-text"]);
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    let as_head = |args: &[&str]| scene.run(&scene.main(), Some(WRITER), args, b"");
    let status = as_head(&["mailbox", "status"]);
    let said = String::from_utf8_lossy(&status.stdout).into_owned();
    assert!(
        said.contains("incoming: 1 pending for this session")
            && said.contains("from unregistered_sender_a"),
        "{said}"
    );
    assert!(!said.contains("secret-body-text"), "{said}");
    let status = as_head(&["mailbox", "status", "--json"]);
    let envelope: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(envelope["data"]["incoming"]["pending"], 1);
    assert_eq!(
        envelope["data"]["incoming"]["shown"][0]["crossMachine"],
        false
    );
    assert!(envelope["data"]["incoming"]["shown"][0]["ageSecs"].is_u64());
    let inbox = as_head(&["mailbox", "inbox"]);
    assert!(
        String::from_utf8_lossy(&inbox.stdout).contains("state=recorded"),
        "status left the mail pending: {inbox:?}"
    );
    assert!(!log.exists(), "no node child ran");
}

#[test]
fn a_role_and_a_handle_reach_the_head_identity_resolved_among_two_heads_and_the_holder_line_names_that_head(
) {
    let (scene, root) = scene_with_head("alias-two-heads");
    // The second head's key sorts after the first's, so a delivery to the
    // first head of the record would be wrong.
    let holder_key = "zzz-holder";
    let info = identity_of(&root, "CODEX_THREAD_ID", holder_key);
    let codex = CodexHead::start(&scene, holder_key);
    let entry = fgos_identity::directory::Entry::new(
        info.id.clone(),
        info.handle.clone(),
        "codex".to_string(),
        None,
        None,
        vec!["lead:PROBE".to_string(), "work:probe-run".to_string()],
        fgos_identity::current::os_record(codex.pid()),
    );
    fgos_identity::directory::register(&root, entry, true, &fgos_process::facts::judge_here)
        .unwrap();
    let holder = name_of_key(&scene, holder_key);

    let by_role = send_to(&scene, "lead:PROBE", false);
    let by_work_role = send_to(&scene, "work:probe-run", false);
    let by_handle = send_to(&scene, &info.handle, false);

    assert_eq!(by_work_role.status.code(), Some(0), "{by_work_role:?}");
    let text = String::from_utf8_lossy(&by_work_role.stdout);
    assert!(text.contains(&format!(" for {holder}\n")), "{text}");
    assert_eq!(by_role.status.code(), Some(0), "{by_role:?}");
    let text = String::from_utf8_lossy(&by_role.stdout);
    assert!(text.contains(&format!(" for {holder}\n")), "{text}");
    assert!(
        text.ends_with(&format!(
            "delivered to the current holder of lead:PROBE, {}\n",
            info.handle
        )),
        "{text}"
    );
    let text = String::from_utf8_lossy(&by_handle.stdout);
    assert!(text.contains(&format!(" for {holder}\n")), "{text}");

    // Identity, not mailbox registration, moves the role after a successor
    // answers. The predecessor remains alive throughout this handover.
    let successor = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);
    let entry = fgos_identity::directory::Entry::new(
        successor.id,
        successor.handle,
        "claude".into(),
        None,
        None,
        vec!["lead:PROBE".into(), "work:probe-run".into()],
        fgos_identity::current::os_record(std::process::id()),
    );
    fgos_identity::directory::register(&root, entry, true, &fgos_process::facts::judge_here)
        .unwrap();
    let drained = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(drained.status.code(), Some(0), "{drained:?}");
    assert!(
        !drained.stdout.is_empty(),
        "role mail must reach the successor through the hook"
    );
    assert_eq!(
        scene.mail_states(),
        vec!["offered", "offered", "recorded"],
        "role mail follows Identity's holder; exact-handle mail stays with the predecessor"
    );

    // Queue another role delivery, then move the role back through Identity
    // before an explicit tool drain. This must re-route, not merely claim
    // mail already addressed to the draining key and generation.
    let sent = send_to(&scene, "lead:PROBE", false);
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    let entry = fgos_identity::directory::Entry::new(
        info.id,
        info.handle,
        "codex".into(),
        None,
        None,
        vec!["lead:PROBE".into(), "work:probe-run".into()],
        fgos_identity::current::os_record(codex.pid()),
    );
    fgos_identity::directory::register(&root, entry, true, &fgos_process::facts::judge_here)
        .unwrap();
    let claimed = scene.run(
        &scene.main(),
        Some(holder_key),
        &["mailbox", "inbox", "--claim"],
        b"",
    );
    assert_eq!(claimed.status.code(), Some(0), "{claimed:?}");
    assert!(
        String::from_utf8_lossy(&claimed.stdout).contains("<mailbox-mail"),
        "{claimed:?}"
    );
    assert_eq!(
        scene.mail_states(),
        vec!["offered", "offered", "offered", "offered"],
        "the explicit role-aware drain offers redirected role mail and its own fixed-handle mail"
    );
}

/// A Codex key whose Identity handle suffix equals `victim`'s: what a
/// same-user process can choose, since a handle keeps 4 characters.
fn colliding_codex_key(victim: &str) -> String {
    let target = fgos_identity::session::suffix(victim);
    (0u64..)
        .map(|i| format!("squat-{i}"))
        .find(|key| fgos_identity::session::suffix(key) == target)
        .unwrap()
}

#[test]
fn a_handle_two_heads_of_the_record_derive_is_refused_ambiguous_and_the_victim_is_still_reached_by_its_full_id(
) {
    let scene = Scene::new("alias-squat");
    let root = identity_root(&scene);
    let victim_key = "victim-key";
    let squatter_key = colliding_codex_key(victim_key);
    let victim = identity_of(&root, "CODEX_THREAD_ID", victim_key);
    let squatter = identity_of(&root, "CODEX_THREAD_ID", &squatter_key);
    assert_eq!(victim.handle, squatter.handle);
    // The squatter registers first and takes the handle in Identity.
    let _squatting = CodexHead::start(&scene, &squatter_key);
    let _victim_head = CodexHead::start(&scene, victim_key);
    assert_eq!(hook_outcome(&scene).as_deref(), Some("ident-handle-in-use"));

    let by_handle = send_to(&scene, &victim.handle, false);
    let by_id = send_to(&scene, &victim.id, false);
    let status = scene.run(
        &scene.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );

    assert_eq!(by_handle.status.code(), Some(1), "{by_handle:?}");
    let text = String::from_utf8_lossy(&by_handle.stdout);
    assert!(text.starts_with("Refused: ambiguous-name."), "{text}");
    assert!(text.contains(&format!("({})", victim.id)), "{text}");
    assert!(text.contains(&format!("({})", squatter.id)), "{text}");
    assert_eq!(by_id.status.code(), Some(0), "{by_id:?}");
    assert!(
        String::from_utf8_lossy(&by_id.stdout)
            .contains(&format!(" for {}\n", name_of_key(&scene, victim_key))),
        "{by_id:?}"
    );
    let envelope: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    let conflicts = envelope["data"]["handleConflicts"].as_array().unwrap();
    assert!(
        conflicts
            .iter()
            .any(|c| c["id"] == victim.id && c["handle"] == victim.handle),
        "{conflicts:?}"
    );
}

#[test]
fn a_registering_call_of_a_head_identity_already_holds_under_its_own_id_records_nothing() {
    let scene = Scene::new("ident-own");
    let root = identity_root(&scene);
    register_identity(&root, "CLAUDE_CODE_SESSION_ID", WRITER, &[]);
    let before = identity_sessions(&root);

    let out = scene.claude_hook("post-tool-use", &post_tool_use());

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(hook_outcome(&scene), None);
    assert_eq!(identity_sessions(&root), before);
}

#[test]
fn a_head_that_registered_before_the_machine_had_an_id_is_registered_with_identity_at_its_next_quiet_call(
) {
    let scene = Scene::new("ident-retry");
    let first = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(
        hook_outcome(&scene).as_deref(),
        Some("ident:machine-id-missing")
    );
    let root = identity_root(&scene);

    let again = scene.claude_hook("post-tool-use", &post_tool_use());

    assert_eq!(again.status.code(), Some(0));
    assert!(
        again.stdout.is_empty() && again.stderr.is_empty(),
        "{again:?}"
    );
    let own = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);
    assert_eq!(identity_sessions(&root), vec![(own.id, own.handle)]);
    assert_eq!(
        hook_outcome(&scene),
        None,
        "the repaired outcome is cleared"
    );
}

/// Holds the scene's mailbox lock in a thread, as a hook writing a
/// registration does, until `release` is sent (or dropped); returns once the
/// lock is held. A refusal check releases it only after the refused process
/// returned, so a slow process start cannot find the lock already free.
fn hold_lock_until(scene: &Scene) -> (std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>) {
    let fgos_dir = scene.main().join(".fgos");
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (held, wait) = std::sync::mpsc::channel();
    let holder = std::thread::spawn(move || {
        let record = fgos_mailbox::record::Record::open(fgos_dir).unwrap();
        let limits = fgos_mailbox::limits::load(None).unwrap().limits;
        let now = fgos_mailbox_core::Timestamp::from_millis(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        );
        record
            .hold(fgos_mailbox::record::Wait::Try, now, &limits, |_, _| {
                held.send(()).unwrap();
                let _ = released.recv();
                fgos_mailbox::record::Reported {
                    value: (),
                    changed: false,
                }
            })
            .unwrap();
    });
    wait.recv().unwrap();
    (release, holder)
}

/// Holds the lock for `ms`, as a hook that is still writing.
fn hold_lock(scene: &Scene, ms: u64) -> std::thread::JoinHandle<()> {
    let (release, holder) = hold_lock_until(scene);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        let _ = release.send(());
        holder.join().unwrap();
    })
}

#[test]
fn a_send_racing_a_hook_that_holds_the_lock_longer_than_the_hooks_skip_budget_waits_and_records() {
    let scene = Scene::new("send-waits");
    let first = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(first.status.code(), Some(0));
    let name = scene.head_name();
    let send = ["mailbox", "send", "--to", name.as_str(), "after the hook"];

    let holder = hold_lock(&scene, 400);
    let sent = scene.run(&scene.main(), Some("sender-a"), &send, b"");
    holder.join().unwrap();
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    assert!(String::from_utf8_lossy(&sent.stdout).starts_with("recorded "));

    // The falsifier: with the hook's 100 ms as the verbs' wait, the same race is refused.
    fs::write(
        scene.main().join(".fgos/config.json"),
        r#"{"mailbox":{"verbs":{"lockWaitMs":100}}}"#,
    )
    .unwrap();
    let (release, holder) = hold_lock_until(&scene);
    let refused = scene.run(&scene.main(), Some("sender-a"), &send, b"");
    release.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stdout).contains("lock-busy"),
        "{refused:?}"
    );
}

/// The hook starts its detached sync child only when the project turned
/// cross-machine mail on and the last child that took mail started longer ago
/// than the interval; a recent plain Store sync does not count. The child's own start
/// leaves its log file beside the record.
#[test]
fn the_hook_starts_the_detached_sync_child_only_when_cross_machine_is_on_and_a_sync_is_due() {
    use fgos_store::layout::Layout;
    let scene = Scene::new("sync-child");
    fs::create_dir_all(scene.mailbox_dir()).unwrap();
    let log = scene.mailbox_dir().join("sync.log");
    let hook = || {
        let out = scene.run(
            &scene.main(),
            Some("writer"),
            &[
                "hook",
                "mailbox",
                "--cli",
                "claude",
                "--event",
                "post-tool-use",
            ],
            &post_tool_use(),
        );
        assert_eq!(out.status.code(), Some(0));
    };
    hook();
    assert!(
        !log.exists(),
        "cross-machine mail is off by default: no child"
    );

    fs::write(
        scene.main().join(".fgos/config.json"),
        r#"{"mailbox":{"crossMachine":{"enabled":true}}}"#,
    )
    .unwrap();
    let layout = Layout::from_common_dir(Some(&scene.main().join(".git"))).unwrap();
    let recent = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    fs::create_dir_all(&layout.root).unwrap();
    let attempt = format!(
        r#"{{"v":1,"time":{recent},"remote":"origin","tips":{{}},"error":null,"warnings":[],"unpublishedSince":null}}"#
    );
    let stamp = scene.mailbox_dir().join("mail-taken");
    fs::write(&stamp, "origin").unwrap();
    hook();
    assert!(
        !log.exists(),
        "a child that took mail inside the interval makes the next one not due: no child"
    );

    fs::remove_file(&stamp).unwrap();
    hook();
    assert!(
        !log.exists(),
        "a project that never migrated its events has nothing to sync: no child"
    );

    fs::write(scene.main().join(".fgos/events"), "fence\n").unwrap();
    fs::write(layout.root.join("sync.json"), attempt).unwrap();
    hook();
    assert!(
        log.exists(),
        "a plain sync inside the interval does not hold the child back"
    );
}

/// The main checkout of `scene` as a clone of a migrated project with a
/// remote: what the Store needs before anything is appended there.
fn migrate_main(scene: &Scene, state: &Path, project_id: &str) -> fgos_store::layout::Layout {
    let remote = scene.root.join("remote.git");
    git(
        &scene.root,
        &["init", "--bare", "-q", remote.to_str().unwrap()],
    );
    migrate_main_to(scene, state, project_id, &remote)
}

/// [`migrate_main`] with `origin` at an existing bare repository, so two scenes can share one remote.
fn migrate_main_to(
    scene: &Scene,
    state: &Path,
    project_id: &str,
    remote: &Path,
) -> fgos_store::layout::Layout {
    use fgos_git::{GitDriver, ResolveRepo};
    use fgos_store::layout::Layout;
    use std::os::unix::fs::PermissionsExt;
    let main = scene.main();
    git(
        &main,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    fs::set_permissions(&main, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(
        main.join(".fgos/project.json"),
        format!(r#"{{"v":1,"projectId":"{project_id}","handle":"demo","createdAt":"2026-10-24T00:00:00.000Z"}}"#),
    )
    .unwrap();
    let fence = main.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
    fs::write(main.join(".fgos/events"), "fence\n").unwrap();
    fs::set_permissions(state, fs::Permissions::from_mode(0o700)).unwrap();
    let driver = GitDriver::new(state).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("the main checkout is a repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    fs::create_dir_all(layout.root.join("locks")).unwrap();
    for dir in [layout.common_dir.join("fgos"), layout.root.join("locks")] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fgos_git::RepositoryConfig::ensure_fetch_mapping(
        &driver,
        &repo,
        "origin",
        &fgos_git::publication_fetch_mappings("origin").unwrap(),
        "test-mapping-setup",
    )
    .unwrap();
    layout
}

/// A head the hook registered in a project's clone reaches the shared
/// directory only through the sync child, and only once: the entry carries
/// the project id the hook found in the clone, the child appends one signed
/// `identity.session-published`, and a second child appends nothing.
#[test]
fn the_sync_child_publishes_a_registered_head_into_the_shared_directory_once() {
    use fgos_store::layout::StreamId;
    let scene = Scene::new("publish-head");
    let root = identity_root(&scene);
    fgos_identity::signing::mint_key(&root).unwrap();
    let layout = migrate_main(&scene, &root, "0123456789abcdef0123456789abcdef");
    let out = scene.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let own = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);
    let entry =
        fgos_identity::directory::list(&root, None, false, &fgos_process::facts::judge_here, None)
            .unwrap()
            .sessions
            .into_iter()
            .find(|listed| listed.id == own.id)
            .expect("the hook registered the head");
    assert_eq!(
        entry.project_id.as_deref(),
        Some("0123456789abcdef0123456789abcdef"),
        "the entry carries the project of the clone the hook ran in"
    );
    // Cross-machine mail goes on only now, so the hook above started no child of its own.
    fs::write(
        scene.main().join(".fgos/config.json"),
        r#"{"mailbox":{"crossMachine":{"enabled":true}}}"#,
    )
    .unwrap();

    // The child's sync seals the stream, so the events are the sealed ones plus those still open.
    let stream = layout.stream(&StreamId::parse("project:identity").unwrap());
    let published = || {
        let sealed = fgos_store::receipt::Receipt::read(&stream.sealed())
            .map_or(0, |receipt| receipt.last_seq as usize);
        let open = fs::read_to_string(stream.active())
            .map_or(0, |text| text.matches("identity.session-published").count());
        sealed + open
    };
    let child = || {
        let main = scene.main();
        let out = scene.run(
            &main,
            None,
            &[
                "hook",
                "mailbox-sync",
                "--dir",
                main.to_str().unwrap(),
                "--remote",
                "origin",
            ],
            b"",
        );
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    assert_eq!(published(), 0, "the hook publishes nothing");
    let said = child();
    assert_eq!(published(), 1, "the child published the head: {said}");
    child();
    assert_eq!(published(), 1, "an unchanged head is not published again");
}

/// Two machines of one project sharing a bare remote: each has its own state root with a machine id and
/// a signing key, a record with one registered head, and cross-machine mail on. Beta's head is published
/// into the shared directory and both sync children ran once, so alpha can address it by `target`.
struct Cross {
    alpha: Scene,
    beta: Scene,
    alpha_root: PathBuf,
    beta_root: PathBuf,
    target: String,
}

fn two_machines() -> Cross {
    const PROJECT: &str = "0123456789abcdef0123456789abcdef";
    let alpha = Scene::new("xsend-alpha");
    let beta = Scene::new("xsend-beta");
    let alpha_root = identity_root(&alpha);
    let beta_root = identity_root(&beta);
    for root in [&alpha_root, &beta_root] {
        fgos_identity::signing::mint_key(root).unwrap();
    }
    migrate_main(&alpha, &alpha_root, PROJECT);
    // Both clones share alpha's bare remote.
    migrate_main_to(&beta, &beta_root, PROJECT, &alpha.root.join("remote.git"));

    // Beta's head registers with Identity, then beta's sync child publishes and pushes it.
    let out = beta.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let target = identity_of(&beta_root, "CLAUDE_CODE_SESSION_ID", WRITER).id;
    let own = identity_of(&alpha_root, "CLAUDE_CODE_SESSION_ID", WRITER).id;
    assert_ne!(target, own, "the two machines name their sessions apart");
    let out = alpha.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    for scene in [&beta, &alpha] {
        fs::write(
            scene.main().join(".fgos/config.json"),
            r#"{"mailbox":{"crossMachine":{"enabled":true}}}"#,
        )
        .unwrap();
        sync_child(scene);
    }

    Cross {
        alpha,
        beta,
        alpha_root,
        beta_root,
        target,
    }
}

/// The pids of the detached `hook mailbox-sync` children running on `scene`'s main checkout.
fn detached_sync_pids(scene: &Scene) -> Vec<u32> {
    let main = scene.main();
    let fgos_process::facts::Scan::Views(views) =
        fgos_process::facts::scan(&fgos_process::facts::ScanFilter::default())
    else {
        panic!("this platform cannot list processes");
    };
    views
        .into_iter()
        .filter(|view| {
            view.cmdline.as_ref().is_some_and(|argv| {
                argv.windows(2)
                    .any(|pair| pair[0] == "hook" && pair[1] == "mailbox-sync")
                    && argv.iter().any(|arg| Path::new(arg) == main)
            })
        })
        .map(|view| view.pid.0)
        .collect()
}

/// Waits until no detached sync child of `scene` runs. A send that records starts one, and a
/// foreground sync that finds it holding the seal skips, so a machine would read the remote before
/// a push still in flight lands; once it has ended, the foreground run is the only sync there is.
fn await_detached_syncs(scene: &Scene) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !detached_sync_pids(scene).is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "a detached sync child is still running after 60s"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// One run of `scene`'s detached sync child, in the foreground; what it says on stderr.
fn sync_child_said(scene: &Scene) -> String {
    await_detached_syncs(scene);
    let main = scene.main();
    let out = scene.run(
        &main,
        None,
        &[
            "hook",
            "mailbox-sync",
            "--dir",
            main.to_str().unwrap(),
            "--remote",
            "origin",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// One run of `scene`'s sync child; it says nothing but the outcome of a nudge it tried.
fn sync_child(scene: &Scene) {
    let stderr = sync_child_said(scene);
    assert!(
        stderr
            .lines()
            .all(|l| l.starts_with("mailbox-sync: nudge for ")),
        "{stderr}"
    );
}

/// Two machines sharing one remote: the session machine beta published into
/// the shared directory is reached from alpha by its full id. A send there is
/// recorded in the shared log, never delivered locally: the answer says so,
/// alpha's record gains no mail, the event is signed by alpha's key (and
/// verifies under the domain of `remote.v1.json`), and a body over the wire
/// cap is refused without writing anything.
#[test]
fn a_send_to_a_session_on_another_machine_appends_one_signed_event_and_reports_recorded_not_delivered(
) {
    let Cross {
        alpha,
        beta,
        alpha_root,
        beta_root,
        target,
    } = two_machines();
    let send = |body: &str| {
        alpha.run(
            &alpha.main(),
            Some("sender-a"),
            &["mailbox", "send", "--to", &target, body],
            b"",
        )
    };
    let out = send("hello from alpha");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.starts_with("recorded ")
            && text.contains("not delivered")
            && text.contains("path: remote-recorded"),
        "{text}"
    );
    assert_eq!(
        alpha.mail_states().len(),
        0,
        "a cross-machine send leaves no header in the local record"
    );

    let sent = || sent_events(&alpha_root, &alpha.main());
    let sent_now = sent();
    assert_eq!(sent_now.len(), 1, "{sent_now:?}");
    let sent = &sent_now;
    let payload = sent[0].clone();
    assert_eq!(payload["body"], "hello from alpha");
    // The signed kind stays the word an older receiver takes.
    assert_eq!(payload["kind"], "message");
    assert_eq!(payload["to"]["id"], target.as_str());
    let machine = fgos_identity::machine::read(&alpha_root).unwrap();
    let sender = payload["from"]["id"].as_str().unwrap();
    assert!(
        sender.starts_with(&format!("{machine}/")),
        "the sender is named by its full session id: {sender}"
    );
    assert_eq!(payload["from"]["machine"], machine.as_str());
    let mut unsigned = payload.clone();
    let sig: fgos_identity::Signature =
        serde_json::from_value(unsigned.as_object_mut().unwrap().remove("sig").unwrap()).unwrap();
    let canonical = fgos_canonical_json::canonical_json(&unsigned).unwrap();
    let bytes = format!("fgos-mailbox-message/1\n{canonical}").into_bytes();
    let verified = fgos_identity::signing::verify(&beta_root, &bytes, &sig).unwrap();
    assert_eq!(
        verified.machine_id,
        payload["from"]["machine"].as_str().unwrap(),
        "the signer is the sender's machine"
    );

    // Alpha's sync child pushes the mail; beta's fetches it and takes it into beta's record, where
    // the head beta registered receives it at its next tool call, once.
    let sync = sync_child;
    // Beta takes mail only from a machine whose key its owner confirmed: alpha's key is pinned as seen
    // once beta verifies anything of it, and the owner confirms it by the fingerprint alpha reports.
    let alpha_machine = fgos_identity::machine::read(&alpha_root).unwrap();
    let probe = fgos_identity::signing::sign(&alpha_root, b"probe").unwrap();
    fgos_identity::signing::verify(&beta_root, b"probe", &probe).unwrap();
    let fingerprint = fgos_identity::signing::key_fingerprint(&alpha_root)
        .unwrap()
        .unwrap();
    fgos_identity::pins::confirm(&beta_root, &alpha_machine, &fingerprint).unwrap();
    sync(&alpha);
    sync(&beta);
    let frame = beta.claude_hook("post-tool-use", &post_tool_use());
    let frame = String::from_utf8_lossy(&frame.stdout).into_owned();
    assert!(
        frame.contains("hello from alpha") && frame.contains("remote_"),
        "beta's head received the mail: {frame:?}"
    );
    sync(&beta);
    let again = beta.claude_hook("post-tool-use", &post_tool_use());
    assert!(
        !String::from_utf8_lossy(&again.stdout).contains("hello from alpha"),
        "the mail is delivered once"
    );

    // Until beta settles it, alpha shows the send as waiting; once beta's child tells alpha it was
    // offered (the head took it above), alpha's status folds that settlement, signed by beta.
    let status = || {
        let out = alpha.run(
            &alpha.main(),
            Some("sender-a"),
            &["mailbox", "status", "--json"],
            b"",
        );
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["data"]["crossMachine"]
            .clone()
    };
    let waiting = status();
    assert_eq!(waiting["waiting"], 1, "no settlement yet: {waiting}");
    assert_eq!(
        (
            &waiting["recent"][0]["preview"],
            &waiting["recent"][0]["answer"]["state"]
        ),
        (&"hello from alpha".into(), &"none".into()),
        "the send is listed with its body and no answer: {waiting}"
    );
    assert_eq!(
        waiting["receiptLatencyMs"],
        serde_json::json!({ "n": 0 }),
        "no receipt yet: {waiting}"
    );
    sync(&beta);
    sync(&alpha);
    let folded = status();
    assert_eq!(
        (
            folded["sent"].clone(),
            folded["offered"].clone(),
            folded["waiting"].clone()
        ),
        (1.into(), 1.into(), 0.into()),
        "{folded}"
    );
    assert_eq!(
        folded["recent"][0]["answer"]["state"], "offered",
        "the listed send carries beta's signed answer: {folded}"
    );
    // The delay is from the send's signed time to beta's signed answer, in whole seconds.
    let sent_at = fgos_identity::text::iso_utc_secs(
        sent_events(&alpha_root, &alpha.main())[0]["sentAt"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let delay = (folded["recent"][0]["answer"]["at"].as_u64().unwrap() - sent_at) * 1000;
    assert_eq!(
        folded["receiptLatencyMs"],
        serde_json::json!({ "n": 1, "p50": delay, "p95": delay, "max": delay }),
        "{folded}"
    );
    let text = alpha.run(&alpha.main(), Some("sender-a"), &["mailbox", "status"], b"");
    let text = String::from_utf8_lossy(&text.stdout).into_owned();
    assert!(
        text.contains("send to receipt (ms): n=1") && text.contains("includes clock skew"),
        "{text}"
    );

    let over = send(&"x".repeat(2049));
    assert_eq!(over.status.code(), Some(1), "{over:?}");
    assert!(
        String::from_utf8_lossy(&over.stdout).contains("too-large"),
        "{over:?}"
    );
    assert_eq!(
        sent_events(&alpha_root, &alpha.main()).len(),
        1,
        "a refused send writes no event"
    );
}

#[test]
fn need_ack_to_a_session_on_another_machine_signs_the_request_and_is_watched_until_the_answer() {
    let Cross {
        alpha,
        beta,
        alpha_root,
        beta_root,
        target,
    } = two_machines();
    let own = identity_of(&alpha_root, "CLAUDE_CODE_SESSION_ID", WRITER).id;
    let send = |extra: &[&str]| {
        let mut args = vec!["mailbox", "send", "--to", &target, "--need-ack"];
        args.extend_from_slice(extra);
        args.push("hello");
        alpha.run(&alpha.main(), Some("sender-a"), &args, b"")
    };
    let out = send(&["--reply-by", "10m"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{text} {out:?}");
    assert!(text.contains("Reply wanted within"), "{text}");
    let events = sent_events(&alpha_root, &alpha.main());
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["ackWithinSec"], 600, "{events:?}");

    let status = alpha.run(
        &alpha.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(
        status["data"]["signals"]["ack"],
        serde_json::json!({ "awaiting": 1, "acked": 0, "overdue": 0, "overdueIds": [] }),
        "{status}"
    );
    assert_eq!(
        status["data"]["crossMachine"]["recent"][0]["ackWithinSec"], 600,
        "{status}"
    );

    // Each machine takes the other's mail only once its owner confirmed the key.
    let alpha_machine = fgos_identity::machine::read(&alpha_root).unwrap();
    let beta_machine = fgos_identity::machine::read(&beta_root).unwrap();
    for (signer_root, signer, reader_root) in [
        (&alpha_root, &alpha_machine, &beta_root),
        (&beta_root, &beta_machine, &alpha_root),
    ] {
        let probe = fgos_identity::signing::sign(signer_root, b"probe").unwrap();
        fgos_identity::signing::verify(reader_root, b"probe", &probe).unwrap();
        let fingerprint = fgos_identity::signing::key_fingerprint(signer_root)
            .unwrap()
            .unwrap();
        fgos_identity::pins::confirm(reader_root, signer, &fingerprint).unwrap();
    }
    sync_child(&alpha);
    sync_child(&beta);
    let frame = beta.claude_hook("post-tool-use", &post_tool_use());
    assert!(
        String::from_utf8_lossy(&frame.stdout).contains("hello"),
        "beta's head was offered the flagged mail: {frame:?}"
    );
    let snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(beta.mailbox_dir().join("record/snapshot.json")).unwrap())
            .unwrap();
    let local_id = snapshot["messages"][0]["id"].as_str().unwrap().to_owned();

    // Beta answers with a reply that names it; once alpha fetches and takes the reply, the watch
    // counts as acknowledged and nothing is overdue.
    let reply = beta.run(
        &beta.main(),
        Some(WRITER),
        &[
            "mailbox",
            "send",
            "--to",
            &own,
            "--reply-to",
            &local_id,
            "read it",
        ],
        b"",
    );
    assert_eq!(reply.status.code(), Some(0), "{reply:?}");
    sync_child(&beta);
    sync_child(&alpha);
    let status = alpha.run(
        &alpha.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(
        status["data"]["signals"]["ack"],
        serde_json::json!({ "awaiting": 0, "acked": 1, "overdue": 0, "overdueIds": [] }),
        "{status}"
    );
}

#[test]
fn a_reply_by_longer_than_the_age_another_machine_takes_is_refused_and_writes_no_event() {
    let Cross {
        alpha,
        alpha_root,
        target,
        ..
    } = two_machines();
    // The longest wait a record can keep is its header horizon, which an owner can raise past the
    // one day another machine reads mail at.
    fs::write(
        alpha.main().join(".fgos/config.json"),
        r#"{"mailbox":{"crossMachine":{"enabled":true},"record":{"ttlSec":172800}}}"#,
    )
    .unwrap();
    let out = alpha.run(
        &alpha.main(),
        Some("sender-a"),
        &[
            "mailbox",
            "send",
            "--to",
            &target,
            "--need-ack",
            "--reply-by",
            "25h",
            "hello",
        ],
        b"",
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(1), "{text} {out:?}");
    assert!(
        text.contains("longer than mail to another machine"),
        "{text}"
    );
    assert!(sent_events(&alpha_root, &alpha.main()).is_empty());
}

/// Beta takes mail only from a machine whose key its owner confirmed; this is that confirmation.
fn confirm_alpha_on_beta(cross: &Cross) {
    let alpha_machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let probe = fgos_identity::signing::sign(&cross.alpha_root, b"probe").unwrap();
    fgos_identity::signing::verify(&cross.beta_root, b"probe", &probe).unwrap();
    let fingerprint = fgos_identity::signing::key_fingerprint(&cross.alpha_root)
        .unwrap()
        .unwrap();
    fgos_identity::pins::confirm(&cross.beta_root, &alpha_machine, &fingerprint).unwrap();
}

/// The `wake` and `effective_wake` of each mail in `scene`'s record, oldest first.
fn recorded_wakes(scene: &Scene) -> Vec<(bool, bool)> {
    let snapshot: serde_json::Value = serde_json::from_slice(
        &fs::read(scene.mailbox_dir().join("record/snapshot.json")).unwrap(),
    )
    .unwrap();
    snapshot["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["wake"].as_bool().unwrap(),
                m["effective_wake"].as_bool().unwrap(),
            )
        })
        .collect()
}

/// A send with `--wake` to a session on another machine is signed as version 2 with its flag, a send
/// without it stays version 1, and the receiver decides: each verified sender session wakes up to the
/// receiver's own remote cap (set to 2 here), after which its mail still lands, as plain mail.
#[test]
fn a_wake_asked_from_another_machine_is_signed_as_version_two_and_takes_effect_only_up_to_the_receivers_own_cap(
) {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    fs::write(
        cross.beta.main().join(".fgos/config.json"),
        r#"{"mailbox":{"crossMachine":{"enabled":true},"wake":{"remoteLifetimeCap":2}}}"#,
    )
    .unwrap();
    let send = |args: &[&str]| {
        let mut argv = vec!["mailbox", "send"];
        argv.extend_from_slice(args);
        let out = cross
            .alpha
            .run(&cross.alpha.main(), Some("sender-a"), &argv, b"");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    for body in ["wake one", "wake two", "wake three"] {
        let text = send(&["--wake", "--to", &cross.target, body]);
        assert!(text.contains("Wake requested"), "{text}");
    }
    let text = send(&["--to", &cross.target, "plain one"]);
    assert!(!text.contains("Wake requested"), "{text}");

    let events = sent_events(&cross.alpha_root, &cross.alpha.main());
    let shape = |body: &str| {
        let event = events.iter().find(|e| e["body"] == body).unwrap();
        (event["v"].clone(), event.get("wake").cloned())
    };
    assert_eq!(shape("wake one"), (2.into(), Some(true.into())));
    assert_eq!(
        shape("plain one"),
        (1.into(), None),
        "a send without --wake is unchanged"
    );

    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    assert_eq!(
        recorded_wakes(&cross.beta),
        vec![(true, true), (true, true), (true, false), (false, false)],
        "the third wake is over the receiver's cap and its mail landed anyway"
    );
}

/// A machine whose record has no baseline delivers the mail addressed to it that is still inside the
/// age window at its first ingest, once: taking the baseline again over the same log does not deliver
/// it a second time. The age bound itself is owned by the unit test of `within_age_window`; mail to
/// another machine is left out by the recipient filter every ingest shares.
#[test]
fn a_record_with_no_baseline_delivers_young_mail_addressed_to_it_once() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    let snapshot_path = cross.beta.mailbox_dir().join("record/snapshot.json");
    let forget_baseline = || {
        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&fs::read(&snapshot_path).unwrap()).unwrap();
        snapshot["remote"]["baselined"] = false.into();
        snapshot["remote"]["cursor"] = serde_json::json!({});
        fs::write(&snapshot_path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
    };
    // Beta's first ingest is still to come: take back the baseline its setup syncs took.
    forget_baseline();

    let out = cross.alpha.run(
        &cross.alpha.main(),
        Some("sender-a"),
        &[
            "mailbox",
            "send",
            "--to",
            &cross.target,
            "sent before your first sync",
        ],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    assert_eq!(
        cross.beta.mail_states().len(),
        1,
        "young mail is delivered at the first ingest"
    );

    forget_baseline();
    sync_child(&cross.beta);
    assert_eq!(
        cross.beta.mail_states().len(),
        1,
        "a mail the record already knows is not delivered twice"
    );
    sync_child(&cross.alpha);
    let status = cross.alpha.run(
        &cross.alpha.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );
    let folded = serde_json::from_slice::<serde_json::Value>(&status.stdout).unwrap()["data"]
        ["crossMachine"]
        .clone();
    assert!(
        folded["refused"].get("before-first-sync").is_none(),
        "{folded}"
    );
}

/// The payloads of every `mailbox.message-sent` event the clone at `main` holds, sealed or still open.
fn sent_events(state: &Path, main: &Path) -> Vec<serde_json::Value> {
    use fgos_git::{GitDriver, ResolveRepo};
    use fgos_store::{
        identity::StoreIdentity,
        layout::{Layout, StreamId},
        read::{read, ReadRequest},
    };
    let driver = GitDriver::new(state).unwrap();
    let repo = match driver.resolve_repo(main, main).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("the main checkout is a repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    let machine = fgos_identity::machine::read(state).unwrap();
    let origin = StoreIdentity::open(&layout, &machine).unwrap().store_id;
    let stream = StreamId::parse("project:mailbox").unwrap();
    let result = read(
        &driver,
        &repo,
        ReadRequest {
            machine: &machine,
            layout: &layout,
            origin: &origin,
            streams: std::slice::from_ref(&stream),
            cursor: &Default::default(),
            folded: &[],
            project: true,
        },
    )
    .unwrap();
    result
        .sequence
        .into_iter()
        .filter(|event| event.event_type == "mailbox.message-sent")
        .map(|event| event.payload)
        .collect()
}

/// Mail from a machine whose key the owner did not confirm is not taken: the head receives nothing,
/// and the sender's status names the refusal, so its owner can see why and confirm the key.
#[test]
fn mail_from_a_machine_whose_key_is_not_confirmed_is_not_taken_and_the_sender_is_told_why() {
    let Cross {
        alpha,
        beta,
        alpha_root,
        target,
        ..
    } = two_machines();
    let out = alpha.run(
        &alpha.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", &target, "unconfirmed hello"],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    // Beta already folded alpha's published session, so alpha's key is pinned there as seen, never confirmed.
    for scene in [&alpha, &beta, &beta, &alpha] {
        sync_child(scene);
    }
    let frame = beta.claude_hook("post-tool-use", &post_tool_use());
    assert!(
        !String::from_utf8_lossy(&frame.stdout).contains("unconfirmed hello"),
        "{frame:?}"
    );
    let status = alpha.run(
        &alpha.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(
        status["data"]["crossMachine"]["refused"]["remote-unconfirmed"], 1,
        "{status}"
    );
    let counted = beta.run(
        &beta.main(),
        Some(WRITER),
        &["mailbox", "status", "--json"],
        b"",
    );
    let counted: serde_json::Value = serde_json::from_slice(&counted.stdout).unwrap();
    assert_eq!(
        counted["data"]["signals"]["refusals"]["remote-unconfirmed"], 1,
        "{counted}"
    );
    assert_eq!(
        counted["data"]["crossMachine"]["acceptedPayloadVersions"],
        serde_json::json!([1, 2, 3]),
        "{counted}"
    );
    let alpha_machine = fgos_identity::machine::read(&alpha_root).unwrap();
    assert_eq!(
        counted["data"]["crossMachine"]["unconfirmedMachines"],
        serde_json::json!([alpha_machine]),
        "{counted}"
    );
    assert!(String::from_utf8_lossy(
        &beta
            .run(&beta.main(), Some(WRITER), &["mailbox", "status"], b"")
            .stdout
    )
    .contains("seen, not confirmed"));
    assert!(String::from_utf8_lossy(
        &beta
            .run(&beta.main(), Some(WRITER), &["mailbox", "status"], b"")
            .stdout
    )
    .contains("takes mail payload versions 1, 2, 3"));
    assert_eq!(
        counted["data"]["crossMachine"]["takesAckRequests"], true,
        "{counted}"
    );
    assert!(String::from_utf8_lossy(
        &beta
            .run(&beta.main(), Some(WRITER), &["mailbox", "status"], b"")
            .stdout
    )
    .contains("this machine takes acknowledgement requests"));
}

/// A mail alpha appends for beta's head: its text inline (version 1), or only the hash and length
/// of a body kept in alpha's mail-body ref (version 3).
enum Mail<'a> {
    Inline(&'a str),
    BodyRef(&'a str),
}

fn sha256_hex(text: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Appends to alpha's mailbox stream one signed `mailbox.message-sent` for beta's head, the way a
/// sender of that payload version would; the receiver tests use it for headers a real send never
/// leaves (a body that is not on the remote, an event ahead of its body).
fn append_mail(cross: &Cross, id: &str, mail: &Mail<'_>) {
    append_mail_at(cross, id, mail, &fgos_identity::text::iso_utc_now());
}

/// [`append_mail`] with the time the signed header says it was sent.
fn append_mail_at(cross: &Cross, id: &str, mail: &Mail<'_>, sent_at: &str) {
    append_mail_signed_by(cross, id, mail, sent_at, &cross.alpha_root);
}

/// [`append_mail_at`] signed with the key under `signer` instead of alpha's own.
fn append_mail_signed_by(cross: &Cross, id: &str, mail: &Mail<'_>, sent_at: &str, signer: &Path) {
    let from = identity_of(&cross.alpha_root, "CLAUDE_CODE_SESSION_ID", WRITER).id;
    let payload = signed_mail(cross, id, &from, mail, sent_at, signer);
    append_payload(cross, payload);
}

/// The signed payload of one mail of `from` on alpha for beta's head.
fn signed_mail(
    cross: &Cross,
    id: &str,
    from: &str,
    mail: &Mail<'_>,
    sent_at: &str,
    signer: &Path,
) -> serde_json::Value {
    let alpha_machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let beta_machine = fgos_identity::machine::read(&cross.beta_root).unwrap();
    let mut payload = serde_json::json!({
        "id": id,
        "from": { "id": from, "machine": alpha_machine },
        "to": { "id": cross.target, "machine": beta_machine },
        "kind": "message",
        "sentAt": sent_at,
    });
    let domain = match mail {
        Mail::Inline(body) => {
            payload["v"] = 1.into();
            payload["body"] = (*body).into();
            "fgos-mailbox-message/1\n"
        }
        Mail::BodyRef(body) => {
            payload["v"] = 3.into();
            payload["bodyHash"] = sha256_hex(body).into();
            payload["bodyBytes"] = body.len().into();
            "fgos-mailbox-message/3\n"
        }
    };
    let canonical = fgos_canonical_json::canonical_json(&payload).unwrap();
    let signature =
        fgos_identity::signing::sign(signer, format!("{domain}{canonical}").as_bytes()).unwrap();
    payload["sig"] = serde_json::to_value(signature).unwrap();
    payload
}

/// Appends `payload` to alpha's mailbox stream as one `mailbox.message-sent`.
fn append_payload(cross: &Cross, payload: serde_json::Value) {
    use fgos_git::{GitDriver, ResolveRepo};
    use fgos_store::{
        append::{append, AppendRequest, EventInput},
        layout::{Layout, StreamId},
        registry::Registry,
    };
    let alpha_machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let main = cross.alpha.main();
    let driver = GitDriver::new(&cross.alpha_root).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("the main checkout is a repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    append(
        &layout,
        &Registry::shipped().unwrap(),
        AppendRequest {
            stream: &StreamId::parse("project:mailbox").unwrap(),
            events: &[EventInput {
                event_type: "mailbox.message-sent".to_owned(),
                schema_version: 1,
                payload,
                ts: fgos_identity::text::iso_utc_now(),
            }],
            cursor: &Default::default(),
            writer: "test",
            machine: &alpha_machine,
            held_ranks: &[],
        },
    )
    .unwrap();
}

/// `git` with `args` in `dir`, `stdin` given to it; what it printed.
fn git_out(dir: &Path, args: &[&str], stdin: &str) -> String {
    git_out_env(dir, args, stdin, &[])
}

fn git_out_env(dir: &Path, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> String {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .envs(env.iter().copied())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// Alpha's mail-body ref becomes one commit holding `bodies`, a blob each named by its sha256, and
/// is pushed to the shared remote: what a sender does before it appends the event.
fn push_bodies(cross: &Cross, bodies: &[&str]) {
    push_bodies_at(cross, bodies, None);
}

/// [`push_bodies`] with the commit dated `committed` (git's raw date, `<seconds> +0000`).
fn push_bodies_at(cross: &Cross, bodies: &[&str], committed: Option<&str>) {
    let main = cross.alpha.main();
    let machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let mut entries = String::new();
    for body in bodies {
        let blob = git_out(&main, &["hash-object", "-w", "--stdin"], body);
        entries.push_str(&format!("100644 blob {blob}\t{}\n", sha256_hex(body)));
    }
    let tree = git_out(&main, &["mktree"], &entries);
    let dated: Vec<(&str, &str)> = committed
        .map(|d| ("GIT_COMMITTER_DATE", d))
        .into_iter()
        .collect();
    let commit = git_out_env(&main, &["commit-tree", &tree, "-m", "bodies"], "", &dated);
    let reference = format!("refs/fgos/mail-bodies/{machine}");
    git_out(&main, &["update-ref", &reference, &commit], "");
    git_out(
        &main,
        &["push", "-q", "origin", &format!("+{reference}:{reference}")],
        "",
    );
}

/// Beta's clone gets the mail-body fetch mapping, as `fgos doctor --fix` installs it.
fn install_body_mapping(cross: &Cross) {
    use fgos_git::{GitDriver, ResolveRepo};
    let main = cross.beta.main();
    let driver = GitDriver::new(&cross.beta_root).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("the main checkout is a repository"),
    };
    fgos_git::RepositoryConfig::ensure_fetch_mapping(
        &driver,
        &repo,
        "origin",
        &fgos_git::granted_fetch_mappings("origin").unwrap(),
        "test-body-mapping",
    )
    .unwrap();
}

/// How far beta's ingest cursor has read alpha's store origin (0: nothing).
fn cursor_on_alpha(cross: &Cross) -> u64 {
    use fgos_git::{GitDriver, ResolveRepo};
    use fgos_store::{identity::StoreIdentity, layout::Layout};
    let main = cross.alpha.main();
    let driver = GitDriver::new(&cross.alpha_root).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("the main checkout is a repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    let machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let origin = StoreIdentity::open(&layout, &machine).unwrap().store_id;
    let snapshot: serde_json::Value = serde_json::from_slice(
        &fs::read(cross.beta.mailbox_dir().join("record/snapshot.json")).unwrap(),
    )
    .unwrap();
    snapshot["remote"]["cursor"][origin.as_str()]
        .as_u64()
        .unwrap_or(0)
}

/// What alpha's status counts as refused by a receiver, by code.
fn alpha_refusals(cross: &Cross) -> serde_json::Value {
    let status = cross.alpha.run(
        &cross.alpha.main(),
        Some("sender-a"),
        &["mailbox", "status", "--json"],
        b"",
    );
    serde_json::from_slice::<serde_json::Value>(&status.stdout).unwrap()["data"]["crossMachine"]
        ["refused"]
        .clone()
}

/// Alpha's config with `mailbox.remote.bodyRef` on: its sends keep the body out of the event.
fn turn_on_body_ref(cross: &Cross) {
    fs::write(
        cross.alpha.main().join(".fgos/config.json"),
        r#"{"mailbox":{"crossMachine":{"enabled":true},"remote":{"bodyRef":true}}}"#,
    )
    .unwrap();
}

/// A send from alpha to beta's head; the verb's output.
fn alpha_send(cross: &Cross, args: &[&str]) -> Output {
    let mut argv = vec!["mailbox", "send", "--to", &cross.target];
    argv.extend_from_slice(args);
    cross
        .alpha
        .run(&cross.alpha.main(), Some("sender-a"), &argv, b"")
}

/// The remote's tree of alpha's mail-body ref: the blob named `hash`, if the ref has one.
fn remote_body(cross: &Cross, hash: &str) -> Option<String> {
    let machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let remote = cross.alpha.root.join("remote.git");
    let spec = format!("refs/fgos/mail-bodies/{machine}:{hash}");
    Command::new("git")
        .arg("-C")
        .arg(&remote)
        .args(["cat-file", "blob", &spec])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// With `bodyRef` on a send is version 3: the signed event holds the body's hash and length (and the
/// wake flag, under the same domain), the body is a blob named by that hash on the sender's mail-body
/// ref at the remote, and one sync of the receiver delivers it to the head, wake included.
#[test]
fn a_send_with_the_body_ref_on_signs_a_version_three_header_and_the_body_reaches_the_head_through_the_body_ref(
) {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    install_body_mapping(&cross);
    turn_on_body_ref(&cross);
    let body = "body that travelled through the body ref";
    let out = alpha_send(&cross, &["--wake", body]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{text} {out:?}");
    assert!(text.contains("Wake requested"), "{text}");

    let events = sent_events(&cross.alpha_root, &cross.alpha.main());
    assert_eq!(events.len(), 1, "{events:?}");
    let mut header = events[0].clone();
    let hash = sha256_hex(body);
    assert_eq!(header["v"], 3);
    assert_eq!(header["bodyHash"], hash.as_str());
    assert_eq!(header["bodyBytes"], body.len());
    assert_eq!(header["wake"], true);
    assert!(
        header.get("body").is_none(),
        "the body is not in the event: {header}"
    );
    let sig: fgos_identity::Signature =
        serde_json::from_value(header.as_object_mut().unwrap().remove("sig").unwrap()).unwrap();
    let canonical = fgos_canonical_json::canonical_json(&header).unwrap();
    let bytes = format!("fgos-mailbox-message/3\n{canonical}").into_bytes();
    let verified = fgos_identity::signing::verify(&cross.beta_root, &bytes, &sig).unwrap();
    assert_eq!(
        verified.machine_id,
        header["from"]["machine"].as_str().unwrap()
    );
    assert_eq!(
        remote_body(&cross, &hash).as_deref(),
        Some(body),
        "the remote holds the body under the sender's mail-body ref"
    );

    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    assert_eq!(cross.beta.mail_states().len(), 1);
    assert!(recorded_wakes(&cross.beta)[0].0, "the wake survived");
    let frame = cross.beta.claude_hook("post-tool-use", &post_tool_use());
    assert!(
        String::from_utf8_lossy(&frame.stdout).contains(body),
        "{frame:?}"
    );
}

/// Every commit of every event ref the remote holds, with its files, as text.
fn remote_event_history(cross: &Cross) -> String {
    let remote = cross.alpha.root.join("remote.git");
    let refs = git_out(
        &remote,
        &["for-each-ref", "--format=%(refname)", "refs/fgos/events/"],
        "",
    );
    refs.lines()
        .map(|name| git_out(&remote, &["log", "-p", "--format=%H", name], ""))
        .collect()
}

/// The body is on the remote, acknowledged, before the event exists. A remote that refuses the body
/// push makes the send refuse and record nothing: no event is appended, so no sync of either machine
/// can publish a header without its body; the same send repeated once the remote takes the push
/// records the event and delivers.
#[test]
fn a_body_push_the_remote_refuses_leaves_the_send_unrecorded_and_no_header_published_until_it_is_retried(
) {
    use std::os::unix::fs::PermissionsExt;
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    install_body_mapping(&cross);
    turn_on_body_ref(&cross);
    // The remote cannot create a ref under the mail-body namespace: its directory is read-only.
    let namespace = cross.alpha.root.join("remote.git/refs/fgos/mail-bodies");
    fs::create_dir_all(&namespace).unwrap();
    fs::set_permissions(&namespace, fs::Permissions::from_mode(0o555)).unwrap();

    let body = "body the remote will not take at first";
    let out = alpha_send(&cross, &[body]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(1), "{text} {out:?}");
    assert!(
        text.contains("not recorded") && text.contains("body-not-published"),
        "{text}"
    );
    assert_eq!(
        sent_events(&cross.alpha_root, &cross.alpha.main()).len(),
        0,
        "a refused body push appends no event"
    );
    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    sync_child(&cross.alpha);
    assert!(
        !remote_event_history(&cross).contains("mailbox.message-sent"),
        "no header reached the remote while its body is not there"
    );
    assert_eq!(cross.beta.mail_states().len(), 0);

    fs::set_permissions(&namespace, fs::Permissions::from_mode(0o755)).unwrap();
    let out = alpha_send(&cross, &[body]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        remote_body(&cross, &sha256_hex(body)).as_deref(),
        Some(body)
    );
    assert_eq!(sent_events(&cross.alpha_root, &cross.alpha.main()).len(), 1);
    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    assert_eq!(cross.beta.mail_states().len(), 1);
}

/// Local work on the body ref waits its turn: a send that finds the ref's lock held waits for it
/// instead of refusing, so the body is on the remote and the event is recorded once the lock is free.
#[test]
fn a_send_with_the_body_ref_on_waits_out_a_held_body_ref_lock() {
    use fgos_holder_lock::{acquire, release, Acquire, Mode, Resource, Wait};
    use std::os::unix::fs::DirBuilderExt;
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    install_body_mapping(&cross);
    turn_on_body_ref(&cross);
    let locks = cross.alpha.main().join(".git").join("fgos/git/locks");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&locks)
        .unwrap();
    let holder = match acquire(
        &Resource::new("mail-body-ref", locks.join("mail-body-ref.lock")),
        Mode::Ex,
        Wait::Try,
        2_000,
    ) {
        Acquire::Acquired(handle) => handle,
        other => panic!("{other:?}"),
    };
    let held = std::time::Instant::now();
    let freed = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(8));
        let _ = release(holder);
    });
    let body = "body sent while another writer holds the body ref";
    let out = alpha_send(&cross, &[body]);
    freed.join().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{text} {out:?}");
    assert!(
        held.elapsed() >= std::time::Duration::from_secs(8),
        "the send ended before the lock was free"
    );
    assert_eq!(
        remote_body(&cross, &sha256_hex(body)).as_deref(),
        Some(body)
    );
    assert_eq!(sent_events(&cross.alpha_root, &cross.alpha.main()).len(), 1);
}

/// A clone without the mail-body fetch mapping cannot tell a gone body from one it never fetched, so
/// the header is held: the origin's cursor stays before it, nothing is refused to the sender, and the
/// mail after it is still taken, once, however often it is read again. When the mapping is installed
/// the next sync delivers the held mail.
#[test]
fn a_clone_without_the_body_mapping_holds_the_header_and_delivers_it_once_the_mapping_is_installed()
{
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    let body = "body held for a clone without the mapping";
    push_bodies(&cross, &[body]);
    append_mail(&cross, "v3-held", &Mail::BodyRef(body));
    append_mail(
        &cross,
        "v1-after",
        &Mail::Inline("plain mail after the held one"),
    );
    sync_child(&cross.alpha);
    let before = cursor_on_alpha(&cross);

    let said = sync_child_said(&cross.beta);
    assert!(said.contains("mailbox-sync: held "), "{said}");
    assert_eq!(cross.beta.mail_states().len(), 1, "only the plain mail");
    assert_eq!(
        cursor_on_alpha(&cross),
        before,
        "the cursor stays before the held header"
    );

    sync_child_said(&cross.beta);
    assert_eq!(
        cross.beta.mail_states().len(),
        1,
        "reading the plain mail again takes nothing twice"
    );
    sync_child(&cross.alpha);
    assert_eq!(
        alpha_refusals(&cross),
        serde_json::json!({}),
        "a hold refuses nothing to the sender"
    );

    install_body_mapping(&cross);
    sync_child(&cross.beta);
    assert_eq!(cross.beta.mail_states().len(), 2, "the held mail arrived");
    assert_ne!(cursor_on_alpha(&cross), before, "the cursor moved past it");
    sync_child(&cross.beta);
    assert_eq!(cross.beta.mail_states().len(), 2);
}

/// A body fetch that ran after the event fetch and found the blob gone (the sender's ref was reset
/// without it) settles the header as expired, and the sender is told.
#[test]
fn a_header_whose_blob_is_absent_after_a_successful_body_fetch_is_expired_and_the_sender_is_told() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    install_body_mapping(&cross);
    push_bodies(&cross, &["a different body the ref still holds"]);
    append_mail(
        &cross,
        "v3-expired",
        &Mail::BodyRef("a body the ref no longer holds"),
    );
    sync_child(&cross.alpha);
    let before = cursor_on_alpha(&cross);
    let said = sync_child_said(&cross.beta);
    assert!(!said.contains("held"), "{said}");
    assert_eq!(cross.beta.mail_states().len(), 0);
    assert_ne!(
        cursor_on_alpha(&cross),
        before,
        "an expired header is settled, not held"
    );
    sync_child(&cross.alpha);
    assert_eq!(alpha_refusals(&cross)["remote-body-expired"], 1);
}

/// A body fetch that fails proves nothing about the blob: the header is held, not expired, and is
/// delivered by the first sync whose fetch works.
#[test]
fn a_failed_body_fetch_holds_the_header_instead_of_expiring_it() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    install_body_mapping(&cross);
    let body = "body behind a broken advertisement";
    push_bodies(&cross, &[body]);
    append_mail(&cross, "v3-fetch-failed", &Mail::BodyRef(body));
    sync_child(&cross.alpha);
    // The remote advertises a mail-body ref whose object it does not have: the fetch of the
    // mail-body mirrors fails, while the event sync does not look at that namespace.
    let broken = cross
        .alpha
        .root
        .join("remote.git/refs/fgos/mail-bodies/zz-broken-aaaaaa");
    fs::write(&broken, "1234567890123456789012345678901234567890\n").unwrap();
    let before = cursor_on_alpha(&cross);

    let said = sync_child_said(&cross.beta);
    assert!(said.contains("mailbox-sync: held "), "{said}");
    assert_eq!(cross.beta.mail_states().len(), 0);
    assert_eq!(cursor_on_alpha(&cross), before);
    sync_child(&cross.alpha);
    assert_eq!(alpha_refusals(&cross), serde_json::json!({}));

    fs::remove_file(&broken).unwrap();
    sync_child(&cross.beta);
    assert_eq!(
        cross.beta.mail_states().len(),
        1,
        "delivered once the fetch worked"
    );
}

/// A second full clone of alpha's machine: same state root (so the same machine id and key), its own
/// checkout of the same remote, bodyRef on.
fn second_clone_of_alpha(cross: &Cross) -> Scene {
    let clone = Scene::new("xsend-alpha-two");
    let state = clone.home().join(".local/state");
    fs::create_dir_all(&state).unwrap();
    let copied = Command::new("cp")
        .arg("-a")
        .arg(&cross.alpha_root)
        .arg(state.join("fgos"))
        .status()
        .unwrap();
    assert!(copied.success());
    migrate_main_to(
        &clone,
        &state.join("fgos"),
        "0123456789abcdef0123456789abcdef",
        &cross.alpha.root.join("remote.git"),
    );
    let out = clone.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    fs::write(
        clone.main().join(".fgos/config.json"),
        r#"{"mailbox":{"crossMachine":{"enabled":true},"remote":{"bodyRef":true}}}"#,
    )
    .unwrap();
    sync_child(&clone);
    clone
}

/// Two full clones of one machine share its machine id, so they share one mail-body ref, and each
/// builds on what the remote holds: the second clone fetches the mirror first and its tree is the
/// mirror's plus its own blob, so the remote ends with both bodies and nothing is replaced.
#[test]
fn two_clones_of_one_machine_sending_one_mail_each_leave_both_bodies_on_the_remote() {
    let cross = two_machines();
    turn_on_body_ref(&cross);
    let other = second_clone_of_alpha(&cross);
    let first = "body sent from the first clone";
    let second = "body sent from the second clone";
    let out = alpha_send(&cross, &[first]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let out = other.run(
        &other.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", &cross.target, second],
        b"",
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    for body in [first, second] {
        assert_eq!(
            remote_body(&cross, &sha256_hex(body)).as_deref(),
            Some(body),
            "{body}"
        );
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

const DAY: u64 = 86_400;

/// Every object reachable from the remote's tip of alpha's mail-body ref, and how many commits lead
/// to it: what a clone of the remote could still read.
fn remote_reachable(cross: &Cross) -> (String, usize) {
    let machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let remote = cross.alpha.root.join("remote.git");
    let reference = format!("refs/fgos/mail-bodies/{machine}");
    let objects = git_out(&remote, &["rev-list", "--objects", &reference], "");
    let commits = git_out(&remote, &["rev-list", "--count", &reference], "");
    (objects, commits.parse().unwrap())
}

/// The owner machine's sync child resets its mail-body ref to a new root that holds only the bodies
/// whose mail was sent less than the lifetime ago. A body the remote holds that this clone never
/// had, and that is young, survives (the root is built on what the fetch brought); an old body is not
/// reachable from the ref any more; a body no mail names is dropped.
#[test]
fn the_owner_resets_its_body_ref_to_a_new_root_holding_only_the_bodies_younger_than_the_lifetime() {
    let cross = two_machines();
    turn_on_body_ref(&cross);
    let (old, young, remote_only, orphan) = (
        "body sent eight days ago",
        "body sent one day ago",
        "young body only the remote holds",
        "body no mail names",
    );
    let now = unix_now();
    let sent = |ago: u64| fgos_identity::text::iso_utc(now - ago, 0);
    push_bodies_at(
        &cross,
        &[old, young, orphan],
        Some(&format!("{} +0000", now - 2 * 3600)),
    );
    append_mail_at(&cross, "old", &Mail::BodyRef(old), &sent(8 * DAY));
    append_mail_at(&cross, "young", &Mail::BodyRef(young), &sent(DAY));
    append_mail_at(
        &cross,
        "remote-only",
        &Mail::BodyRef(remote_only),
        &sent(DAY),
    );
    // Another clone of the machine pushed one more young body; this clone's own ref lacks it.
    let main = cross.alpha.main();
    let machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let reference = format!("refs/fgos/mail-bodies/{machine}");
    let listed = git_out(&main, &["ls-tree", &reference], "");
    let blob = git_out(&main, &["hash-object", "-w", "--stdin"], remote_only);
    let tree = git_out(
        &main,
        &["mktree"],
        &format!(
            "{listed}\n100644 blob {blob}\t{}\n",
            sha256_hex(remote_only)
        ),
    );
    let ahead = git_out_env(
        &main,
        &["commit-tree", &tree, "-p", &reference, "-m", "ahead"],
        "",
        &[("GIT_COMMITTER_DATE", &format!("{} +0000", now - 3600))],
    );
    git_out(
        &main,
        &["push", "-q", "origin", &format!("{ahead}:{reference}")],
        "",
    );
    let before = remote_reachable(&cross);
    assert!(before.0.contains(&sha256_hex(old)), "{}", before.0);

    sync_child(&cross.alpha);

    for gone in [old, orphan] {
        assert_eq!(remote_body(&cross, &sha256_hex(gone)), None, "{gone}");
    }
    for kept in [young, remote_only] {
        assert_eq!(
            remote_body(&cross, &sha256_hex(kept)).as_deref(),
            Some(kept)
        );
    }
    let (reachable, commits) = remote_reachable(&cross);
    assert_eq!(commits, 1, "a new root, no history");
    for gone in [old, orphan] {
        assert!(
            !reachable.contains(&sha256_hex(gone)),
            "{gone} is still reachable: {reachable}"
        );
    }
    // Nothing is left to cut: another sync changes nothing.
    let remote = cross.alpha.root.join("remote.git");
    let tip = git_out(&remote, &["rev-parse", &reference], "");
    sync_child(&cross.alpha);
    assert_eq!(git_out(&remote, &["rev-parse", &reference], ""), tip);
}

/// With `bodyRef` off nothing rotates: the ref keeps every body and its history.
#[test]
fn a_machine_whose_body_ref_setting_is_off_never_rotates_its_body_ref() {
    let cross = two_machines();
    let (old, orphan) = ("body sent eight days ago", "body no mail names");
    let now = unix_now();
    push_bodies_at(
        &cross,
        &[old, orphan],
        Some(&format!("{} +0000", now - 2 * 3600)),
    );
    append_mail_at(
        &cross,
        "old",
        &Mail::BodyRef(old),
        &fgos_identity::text::iso_utc(now - 8 * DAY, 0),
    );
    let before = remote_reachable(&cross);
    sync_child(&cross.alpha);
    assert_eq!(remote_reachable(&cross), before);
    for body in [old, orphan] {
        assert_eq!(
            remote_body(&cross, &sha256_hex(body)).as_deref(),
            Some(body)
        );
    }
}

/// `fgos mailbox status` says whether the body ref is on and how old the oldest kept body is.
#[test]
fn status_names_the_body_ref_setting_and_the_age_of_the_oldest_body_kept() {
    let cross = two_machines();
    let status = || {
        let run = |flag: &[&str]| {
            let mut argv = vec!["mailbox", "status"];
            argv.extend_from_slice(flag);
            cross
                .alpha
                .run(&cross.alpha.main(), Some("sender-a"), &argv, b"")
        };
        let json: serde_json::Value = serde_json::from_slice(&run(&["--json"]).stdout).unwrap();
        (
            json["data"]["crossMachine"]["bodyRef"].clone(),
            String::from_utf8_lossy(&run(&[]).stdout).into_owned(),
        )
    };
    let (data, text) = status();
    assert_eq!(data, serde_json::json!({ "on": false }));
    assert!(text.contains("mailbox.remote.bodyRef is off"), "{text}");

    turn_on_body_ref(&cross);
    let (data, text) = status();
    assert_eq!(data["kept"], 0, "{data}");
    assert!(text.contains("bodyRef is on); none kept"), "{text}");

    let (older, newer) = ("the older body", "the newer body");
    let now = unix_now();
    push_bodies(&cross, &[older, newer]);
    append_mail_at(
        &cross,
        "older",
        &Mail::BodyRef(older),
        &fgos_identity::text::iso_utc(now - 3 * DAY, 0),
    );
    append_mail_at(
        &cross,
        "newer",
        &Mail::BodyRef(newer),
        &fgos_identity::text::iso_utc(now - DAY, 0),
    );
    let (data, text) = status();
    assert_eq!(data["kept"], 2, "{data}");
    assert_eq!(data["on"], true);
    let oldest = data["oldestSentSecs"].as_u64().unwrap();
    assert!(oldest.abs_diff(now - 3 * DAY) <= 2, "{data}");
    assert!(
        text.contains("2 kept, the oldest was sent 72 h ago"),
        "{text}"
    );
}

/// Two clones of one machine share its key but each has its own store origin. The first clone's
/// rotation counts a header the second clone sent (signed by the machine's key), so the second
/// clone's young body stays; a header whose signature is another machine's names a body that is
/// dropped all the same.
#[test]
fn a_rotation_keeps_a_young_body_that_another_clone_of_the_machine_sent_and_ignores_a_forged_header(
) {
    let cross = two_machines();
    turn_on_body_ref(&cross);
    let other = second_clone_of_alpha(&cross);
    let (young, forged, old) = (
        "young body sent from the other clone",
        "body named only by a forged header",
        "body sent eight days ago",
    );
    let out = other.run(
        &other.main(),
        Some("sender-a"),
        &["mailbox", "send", "--to", &cross.target, young],
        b"",
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    sync_child(&other);

    // Alpha's own clone adds an old body, a body only a forged header names, and a commit dated
    // beyond the orphan grace on top of what the other clone pushed.
    let now = unix_now();
    let main = cross.alpha.main();
    let machine = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let reference = format!("refs/fgos/mail-bodies/{machine}");
    git_out(
        &main,
        &[
            "fetch",
            "-q",
            "origin",
            &format!("+{reference}:{reference}"),
        ],
        "",
    );
    let listed = git_out(&main, &["ls-tree", &reference], "");
    let mut entries = format!("{listed}\n");
    for text in [forged, old] {
        let blob = git_out(&main, &["hash-object", "-w", "--stdin"], text);
        entries.push_str(&format!("100644 blob {blob}\t{}\n", sha256_hex(text)));
    }
    let tree = git_out(&main, &["mktree"], &entries);
    let ahead = git_out_env(
        &main,
        &["commit-tree", &tree, "-p", &reference, "-m", "ahead"],
        "",
        &[("GIT_COMMITTER_DATE", &format!("{} +0000", now - 3600))],
    );
    git_out(&main, &["update-ref", &reference, &ahead], "");
    git_out(
        &main,
        &["push", "-q", "origin", &format!("{reference}:{reference}")],
        "",
    );
    let sent = |ago: u64| fgos_identity::text::iso_utc(now - ago, 0);
    append_mail_at(&cross, "old", &Mail::BodyRef(old), &sent(8 * DAY));
    append_mail_signed_by(
        &cross,
        "forged",
        &Mail::BodyRef(forged),
        &sent(60),
        &cross.beta_root,
    );

    sync_child(&cross.alpha);

    assert_eq!(
        remote_body(&cross, &sha256_hex(young)).as_deref(),
        Some(young)
    );
    for gone in [old, forged] {
        assert_eq!(remote_body(&cross, &sha256_hex(gone)), None, "{gone}");
    }
}

/// A real request listener and real host child, with identity taken from the protected envelope.
struct MailHost {
    socket: PathBuf,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pump: Option<std::thread::JoinHandle<()>>,
}

impl MailHost {
    fn start(scene: &Scene, root: &Path) -> Self {
        use fgos_identity::directory::{CliSessionIds, Entry, Ids};
        let role = "head:supervisor-mail-test";
        let info = identity_of(root, "FGOS_SESSION_ID", "att-mail-host");
        let mut entry = Entry::new(
            info.id,
            info.handle,
            "claude".into(),
            None,
            None,
            vec![role.into()],
            fgos_identity::current::os_record(std::process::id()),
        );
        entry.ids = Some(Ids {
            cli_session: Some(CliSessionIds {
                source: "CLAUDE_CODE_SESSION_ID".into(),
                id: WRITER.into(),
                name: None,
                name_source: None,
                socket: None,
                pid: None,
                start_time: None,
            }),
            ..Ids::default()
        });
        fgos_identity::directory::register(root, entry, false, &fgos_process::facts::judge_here)
            .unwrap();
        Self::serve(scene, root, "att-mail-host", role, "supervisor", None)
    }

    /// The request listener of the head attempt `writer` holding `role` as `persona`; Identity already knows the
    /// attempt.
    fn serve(
        scene: &Scene,
        root: &Path,
        writer: &str,
        role: &str,
        persona: &str,
        gate: Option<fgos_identity::resolve::HeadRef>,
    ) -> Self {
        use fgos_run_supervisor::head_request::HeadRequests;
        use fgos_run_supervisor::route::WritePublisher;
        use std::sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        };
        // Under /tmp: the scene's own directory is too long for a socket path on macOS.
        static SOCKETS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let socket = fgos_process::test_support::short_temp_dir().join(format!(
            "mail-{}.sock",
            SOCKETS.fetch_add(1, Ordering::Relaxed)
        ));
        let envelope = serde_json::json!({
            "cwd": scene.main(), "hostBin": fgos_bin(), "identity": {"writerId": writer},
            "session": {"role": role, "persona": persona, "requestSocketPath": socket},
            "steps": [{"env": {"HOME": scene.home(), "PATH": std::env::var("PATH").unwrap_or_default(),
                "FGOS_STATE_ROOT": root, "FGOS_SESSION_ID": writer}}],
        });
        let publisher = WritePublisher {
            catch_up: Arc::new(|_, _| unreachable!("no session write")),
            path_clean: Arc::new(|_, _| unreachable!("no session write")),
            path_oid: Arc::new(|_, _| unreachable!("no session write")),
            publish: Arc::new(|_, _, _, _| unreachable!("no session write")),
            save: Arc::new(|_, _, _, _| unreachable!("no session save")),
            check_records: Arc::new(fgos_run_supervisor::route::NoCheckRecords),
        };
        let (_, server) = HeadRequests::from_envelope(&envelope, &scene.root, root, &publisher)
            .unwrap()
            .unwrap();
        if let Some(gate) = gate {
            server.set_gate(gate);
        }
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let pump = std::thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                server.poll(&listener);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        });
        Self {
            socket,
            stop,
            pump: Some(pump),
        }
    }

    fn confined(&self, scene: &Scene, args: &[&str]) -> Output {
        // Exercise the confined routing door, not the confinement driver's policy (owned by its own suite).
        // A local mailbox call cannot locate a record with this project-dir; only the host's protected cwd works.
        scene
            .command(&scene.main(), Some("att-forged-caller"))
            .args(args)
            .env("FGOS_CONFINED", "1")
            .env("FGOS_HEAD_REQUEST_SOCKET", &self.socket)
            .env("CLAUDE_PROJECT_DIR", scene.root.join("outside"))
            .env("CLAUDE_CODE_SESSION_ID", "another-head")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}

impl Drop for MailHost {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        self.pump.take().unwrap().join().unwrap();
    }
}

// Existing local-route cases do not cross a socket or isolate the caller's project and identity from the host's.
#[test]
fn a_confined_send_is_recorded_by_the_host_with_the_envelope_callers_identity() {
    const PEER: &str = "00000000-0000-4000-8000-0000000000bb";
    let (scene, root) = scene_with_head("socket-send");
    let _peer = CodexHead::start(&scene, PEER);
    let to = name_of_key(&scene, PEER);
    let host = MailHost::start(&scene, &root);
    let out = host.confined(
        &scene,
        &[
            "mailbox",
            "send",
            "--to",
            &to,
            "through the socket",
            "--json",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["recorded"], true, "{data}");
    let snapshot: serde_json::Value = serde_json::from_slice(
        &fs::read(scene.mailbox_dir().join("record/snapshot.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(snapshot["messages"][0]["from"], WRITER);
    let claimed = scene.run(
        &scene.main(),
        Some(PEER),
        &["mailbox", "inbox", "--claim"],
        b"",
    );
    assert!(claimed.status.success(), "{claimed:?}");
    assert!(
        String::from_utf8_lossy(&claimed.stdout).contains("| through the socket"),
        "{claimed:?}"
    );
    let refused = host.confined(
        &scene,
        &["mailbox", "send", "--to", "nobody", "hi", "--json"],
    );
    assert!(!refused.status.success());
    let data: serde_json::Value = serde_json::from_slice(&refused.stdout).unwrap();
    assert_eq!(data["code"], "unknown-name", "{refused:?}");
}

#[test]
fn a_confined_inbox_claim_reads_only_the_envelope_callers_mail_through_the_socket() {
    let (scene, root) = scene_with_head("socket-inbox");
    let sent = send_to(&scene, &scene.head_name(), false);
    assert!(sent.status.success(), "{sent:?}");
    let host = MailHost::start(&scene, &root);
    let out = host.confined(&scene, &["mailbox", "inbox", "--claim", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let text = data["text"].as_str().unwrap();
    assert!(text.contains("| hi"), "{data}");
    assert_eq!(data["claimed"], serde_json::json!([recorded_id(&sent)]));
    assert_eq!(scene.mail_states(), vec!["offered"]);
}

#[test]
fn a_confined_hook_that_cannot_take_the_record_still_asks_its_supervisor_to_bind_the_session() {
    use std::os::unix::fs::PermissionsExt;
    let scene = Scene::new("confined-hook-bind");
    let _root = identity_root(&scene);
    let runtime = scene.main().join(".fgos/runtime");
    fs::create_dir_all(&runtime).unwrap();
    fs::set_permissions(&runtime, fs::Permissions::from_mode(0o500)).unwrap();
    let socket = scene.root.join("hook.sock");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let out = scene.hook_as_head_env(
        &["--cli", "claude", "--event", "post-tool-use"],
        &post_tool_use(),
        &[("FGOS_HEAD_REQUEST_SOCKET", &socket)],
    );
    fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(listener.accept().is_ok(), "the hook never asked for a bind");
}

// A lead's hook cannot write the record, so nothing of it is there: the host registers it on the first mail verb
// that names it, from what Identity holds after the supervisor's bind.
#[test]
fn a_confined_head_the_hook_could_not_register_is_registered_by_the_host_so_a_role_send_reaches_it_and_its_inbox_claim_drains_it(
) {
    let scene = Scene::new("confined-role");
    let root = identity_root(&scene);
    register_identity(&root, "CLAUDE_CODE_SESSION_ID", WRITER, &["lead:MAIL"]);
    let info = identity_of(&root, "CLAUDE_CODE_SESSION_ID", WRITER);
    let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(std::process::id()))
        .unwrap()
        .start_time;
    let ids = fgos_identity::directory::Ids {
        cli_session: Some(fgos_identity::directory::CliSessionIds {
            source: "CLAUDE_CODE_SESSION_ID".into(),
            id: WRITER.into(),
            name: None,
            name_source: None,
            socket: None,
            pid: Some(std::process::id()),
            start_time: Some(start_time),
        }),
        ..Default::default()
    };
    fgos_identity::directory::refresh_ids(&root, &info.id, &info.handle, &ids).unwrap();

    let sent = send_to(&scene, "lead:MAIL", false);
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    assert_eq!(scene.mail_states(), vec!["recorded".to_string()]);

    let drained = scene.run(
        &scene.main(),
        Some(WRITER),
        &["mailbox", "inbox", "--claim"],
        b"",
    );
    assert_eq!(drained.status.code(), Some(0), "{drained:?}");
    assert!(
        String::from_utf8_lossy(&drained.stdout).contains("hi"),
        "{drained:?}"
    );
    let name = name_of_key(&scene, WRITER);
    let held = fgos_identity::directory::resolve(
        &root,
        WRITER,
        &fgos_process::facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .unwrap();
    assert_eq!(held.ids.unwrap().mailbox.unwrap().name, name);
}

/// A session this test process ran before a switch: Identity still holds it with its roles, bound to this process.
const LEFT: &str = "00000000-0000-4000-8000-0000000000aa";

fn register_session_of_this_process(root: &Path, key: &str, roles: &[&str]) {
    register_identity(root, "CLAUDE_CODE_SESSION_ID", key, roles);
    let info = identity_of(root, "CLAUDE_CODE_SESSION_ID", key);
    let own = fgos_process::facts::self_identity().unwrap();
    let ids = fgos_identity::directory::Ids {
        cli_session: Some(fgos_identity::directory::CliSessionIds {
            source: "CLAUDE_CODE_SESSION_ID".into(),
            id: key.into(),
            name: None,
            name_source: None,
            socket: None,
            pid: Some(std::process::id()),
            start_time: Some(own.start_time),
        }),
        ..Default::default()
    };
    fgos_identity::directory::refresh_ids(root, &info.id, &info.handle, &ids).unwrap();
}

fn bindings(scene: &Scene) -> serde_json::Value {
    let snapshot: serde_json::Value = serde_json::from_slice(
        &fs::read(scene.mailbox_dir().join("record/snapshot.json")).unwrap(),
    )
    .unwrap();
    snapshot["bindings"].clone()
}

fn assert_recipient_not_running(out: &Output) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "Refused: recipient-session-not-running.\n"
    );
}

#[test]
fn a_role_send_to_a_session_its_process_has_left_is_refused_and_the_running_session_keeps_its_binding(
) {
    // The hook binds the running session and writes the session file that names it.
    let (scene, root) = scene_with_head("left-session");
    let running = name_of_key(&scene, WRITER);
    assert_eq!(send_to(&scene, &running, false).status.code(), Some(0));
    register_session_of_this_process(&root, LEFT, &["lead:MAIL"]);
    let before = bindings(&scene)[WRITER].clone();

    let out = send_to(&scene, "lead:MAIL", false);

    assert_recipient_not_running(&out);
    assert_eq!(scene.mail_states(), vec!["recorded".to_string()]);
    let after = bindings(&scene);
    assert_eq!(after[WRITER], before, "{after}");
    assert!(after.get(LEFT).is_none(), "{after}");
}

#[test]
fn a_role_send_to_a_left_session_is_not_held_for_the_role_an_ended_head_once_held() {
    const ROLE: &str = "head:supervisor-left";
    const HOLDER: &str = "00000000-0000-4000-8000-0000000000cd";
    let (scene, root) = scene_with_head("left-held");
    let receiver = name_of_key(&scene, WRITER);
    let holder = CodexHead::start(&scene, HOLDER);
    let info = identity_of(&root, "CODEX_THREAD_ID", HOLDER);
    let entry = fgos_identity::directory::Entry::new(
        info.id,
        info.handle,
        "codex".to_string(),
        None,
        None,
        vec![ROLE.to_string()],
        fgos_identity::current::os_record(holder.pid()),
    );
    fgos_identity::directory::register(&root, entry, true, &fgos_process::facts::judge_here)
        .unwrap();
    // The holder's own mail stamps the role on the record, so a send after it ended is held.
    let sent = scene.run(
        &scene.main(),
        Some(HOLDER),
        &["mailbox", "send", "--to", &receiver, "wake"],
        b"",
    );
    assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    drop(holder);
    let held = send_to(&scene, ROLE, false);
    assert_eq!(held.status.code(), Some(0), "{held:?}");
    register_session_of_this_process(&root, LEFT, &[ROLE]);

    let out = send_to(&scene, ROLE, false);

    assert_recipient_not_running(&out);
    assert_eq!(scene.mail_states().len(), 2);
}

#[test]
fn a_role_send_to_a_left_session_does_not_go_to_a_holder_of_the_role_on_another_machine() {
    const ROLE: &str = "lead:MAIL";
    let Cross {
        alpha,
        beta,
        alpha_root,
        beta_root,
        ..
    } = two_machines();
    // Beta's head takes the role through the door that keeps its project, so the shared directory carries it.
    let own = fgos_process::facts::self_identity().unwrap();
    fgos_identity::directory::register_writer(
        &beta_root,
        Some(&beta.main()),
        &fgos_identity::resolve::WriterKey {
            source: "CLAUDE_CODE_SESSION_ID",
            value: WRITER,
        },
        &fgos_identity::resolve::HeadRef {
            pid: std::process::id(),
            start_time: own.start_time,
        },
        &[ROLE.to_string()],
        false,
        None,
    )
    .unwrap_or_else(|r| panic!("register: {} {}", r.reason, r.detail));
    sync_child(&beta);
    sync_child(&alpha);
    let remote = send_to(&alpha, ROLE, false);
    assert!(
        String::from_utf8_lossy(&remote.stdout).contains("path: remote-recorded"),
        "{remote:?}"
    );
    await_detached_syncs(&alpha);
    let events = sent_events(&alpha_root, &alpha.main()).len();
    register_session_of_this_process(&alpha_root, LEFT, &[ROLE]);

    let out = send_to(&alpha, ROLE, false);

    assert_recipient_not_running(&out);
    assert_eq!(sent_events(&alpha_root, &alpha.main()).len(), events);
}

/// A herdr whose one tab, `t9`, carries `label`.
fn herdr_with_tab(scene: &Scene, label: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = scene.home().join("herdr");
    let tabs = serde_json::json!({ "result": { "tabs": [{ "tab_id": "t9", "label": label }] } });
    fs::write(&bin, format!("#!/bin/sh\necho '{tabs}'\n")).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    bin
}

/// A name with `@` is a handle: a local tab labelled with it neither judges nor registers that tab's session, whose own
/// handle differs, so a send to a session on another machine still goes there.
#[test]
fn a_local_tab_labelled_with_a_remote_handle_neither_refuses_nor_registers_for_a_send_to_it() {
    let Cross {
        alpha,
        alpha_root,
        beta,
        beta_root,
        ..
    } = two_machines();
    // A session only beta has: the two machines' hook heads share a key, so they derive one handle.
    const REMOTE: &str = "00000000-0000-4000-8000-0000000000bb";
    let _head = CodexHead::start(&beta, REMOTE);
    sync_child(&beta);
    sync_child(&alpha);
    let remote = identity_of(&beta_root, "CODEX_THREAD_ID", REMOTE).handle;
    register_session_of_this_process(&alpha_root, LEFT, &[]);
    let local = identity_of(&alpha_root, "CLAUDE_CODE_SESSION_ID", LEFT);
    let ids = fgos_identity::directory::Ids {
        terminal: Some(fgos_identity::directory::TerminalIds {
            driver: "herdr".into(),
            key: None,
            pane_id: "p9".into(),
            tab_id: Some("t9".into()),
            workspace_id: None,
        }),
        ..Default::default()
    };
    fgos_identity::directory::refresh_ids(&alpha_root, &local.id, &local.handle, &ids).unwrap();
    let herdr = herdr_with_tab(&alpha, &remote);
    let send = || {
        let out = alpha.run_env(
            &alpha.main(),
            Some("sender-a"),
            &["mailbox", "send", "--to", &remote, "hi"],
            b"",
            &[("FGOS_HERDR_BIN", &herdr)],
        );
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("path: remote-recorded"),
            "{out:?}"
        );
        await_detached_syncs(&alpha);
    };

    // The tab's session is one this process has left: the session file names the hook's session.
    send();

    // With no session file nothing says it was left; it is still not the handle's holder.
    let file = format!(".claude/sessions/{}.json", std::process::id());
    fs::remove_file(alpha.home().join(file)).unwrap();
    send();
    let after = bindings(&alpha);
    assert!(after.get(LEFT).is_none(), "{after}");
}

/// The file alone never refuses: between `/clear` and the next hook the record still binds the process to the old
/// session, a caged head shows no readable file, and a file written for an earlier process of the pid says nothing.
#[test]
fn a_role_send_is_delivered_unless_the_session_file_and_the_record_both_name_another_session() {
    let own = fgos_process::facts::self_identity().unwrap();
    let pid = std::process::id();
    let file = |scene: &Scene| scene.home().join(format!(".claude/sessions/{pid}.json"));
    let write = |scene: &Scene, session: &str, start: &str| {
        let text = serde_json::json!({ "pid": pid, "sessionId": session, "procStart": start });
        fs::write(file(scene), text.to_string()).unwrap();
    };
    let delivered = |scene: &Scene| {
        let out = send_to(scene, "lead:MAIL", false);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(scene.mail_states(), vec!["recorded".to_string()]);
    };

    // An uncaged head after `/clear`: the file names the new session, the record the old one.
    let (cleared, root) = scene_with_head("after-clear");
    register_session_of_this_process(&root, WRITER, &["lead:MAIL"]);
    write(&cleared, LEFT, &own.start_time);
    delivered(&cleared);

    // A caged head after `/clear`: no file to read.
    let (caged, root) = scene_with_head("after-clear-caged");
    register_session_of_this_process(&root, WRITER, &["lead:MAIL"]);
    fs::remove_file(file(&caged)).unwrap();
    delivered(&caged);

    // A file of an earlier process of this pid, naming the session the record binds.
    let (stale, root) = scene_with_head("stale-file");
    register_session_of_this_process(&root, LEFT, &["lead:MAIL"]);
    write(&stale, WRITER, "1");
    delivered(&stale);
}

const LEAD_SUPERVISOR: &str = "00000000-0000-4000-8000-0000000000cc";
const LEAD_ROLE: &str = "head:lead-mail-test";

/// A lead with no writable record of its own: its hook sees a record directory it cannot create, and reaches the
/// mailbox only through the request socket of its supervisor, a real host child holding the record. This test
/// process is the lead's agent under the gate (its parent).
struct Lead {
    scene: Scene,
    root: PathBuf,
    host: MailHost,
    view: PathBuf,
    _supervisor: CodexHead,
}

impl Lead {
    fn start(tag: &str) -> Self {
        use fgos_identity::resolve::{HeadRef, ENV_ORDER};
        use std::os::unix::fs::PermissionsExt;
        let scene = Scene::new(tag);
        let root = identity_root(&scene);
        // The store the parked step goes to: an initialised project (activation fence, private directories,
        // a machine id), and a state directory others cannot write.
        let main = scene.main();
        let fence = main.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = main.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [root.clone(), main.join(".git/fgos"), locks] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        git(&main, &["config", "fgos.machineid", "m-lead-round-trip"]);
        // The supervisor: an ordinary head with a writable record.
        let supervisor = CodexHead::start(&scene, LEAD_SUPERVISOR);
        // The lead's attempt, gated by this test process's parent.
        let gate_pid = std::os::unix::process::parent_id();
        let gate = HeadRef {
            pid: gate_pid,
            start_time: fgos_process::facts::identity_of(fgos_process::ProcId(gate_pid))
                .unwrap()
                .start_time,
        };
        let key = fgos_identity::resolve::WriterKey {
            source: ENV_ORDER[0],
            value: "att-lead-mail",
        };
        fgos_identity::directory::register_writer(
            &root,
            None,
            &key,
            &gate,
            &[LEAD_ROLE.to_string()],
            false,
            None,
        )
        .unwrap_or_else(|r| panic!("register: {} {}", r.reason, r.detail));
        let host = MailHost::serve(
            &scene,
            &root,
            "att-lead-mail",
            LEAD_ROLE,
            "lead",
            Some(gate),
        );
        // The lead's own view of the record cannot be created: its hook never holds it.
        let view = scene.root.join("lead-view");
        git(
            &scene.root,
            &["init", "-q", "--initial-branch=trunk", "lead-view"],
        );
        fs::create_dir_all(view.join(".fgos/runtime")).unwrap();
        fs::set_permissions(
            view.join(".fgos/runtime"),
            fs::Permissions::from_mode(0o500),
        )
        .unwrap();
        Self {
            scene,
            root,
            host,
            view,
            _supervisor: supervisor,
        }
    }

    /// The lead's hook for `event` with `payload`, through the supervisor's socket `socket`.
    fn hook_through(&self, event: &str, payload: &[u8], socket: &Path) -> Output {
        self.scene.hook_as_head_env(
            &["--cli", "claude", "--event", event],
            payload,
            &[
                ("FGOS_HEAD_REQUEST_SOCKET", socket),
                ("FGOS_SESSION_ID", Path::new("att-lead-mail")),
                ("CLAUDE_PROJECT_DIR", &self.view),
            ],
        )
    }

    fn hook(&self, event: &str, payload: &[u8]) -> Output {
        self.hook_through(event, payload, &self.host.socket)
    }

    /// What the lead sees of the host's record in a sandbox: a copy of it as it is now, readable and not writable.
    fn show_record_read_only(&self) {
        use std::os::unix::fs::PermissionsExt;
        fn copy(from: &Path, to: &Path) {
            fs::create_dir_all(to).unwrap();
            for entry in fs::read_dir(from).unwrap().flatten() {
                let (source, target) = (entry.path(), to.join(entry.file_name()));
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    copy(&source, &target);
                } else if kind.is_file() {
                    fs::copy(&source, &target).unwrap();
                }
            }
        }
        fn set_modes(dir: &Path, dir_mode: u32, file_mode: u32) {
            for entry in fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if entry.file_type().unwrap().is_dir() {
                    set_modes(&path, dir_mode, file_mode);
                } else {
                    fs::set_permissions(&path, fs::Permissions::from_mode(file_mode)).unwrap();
                }
            }
            fs::set_permissions(dir, fs::Permissions::from_mode(dir_mode)).unwrap();
        }
        let runtime = self.view.join(".fgos/runtime");
        let shown = runtime.join("mailbox");
        fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700)).unwrap();
        if shown.exists() {
            set_modes(&shown, 0o700, 0o600);
            fs::remove_dir_all(&shown).unwrap();
        }
        copy(&self.scene.mailbox_dir(), &shown);
        set_modes(&shown, 0o500, 0o400);
        fs::set_permissions(&runtime, fs::Permissions::from_mode(0o500)).unwrap();
    }

    /// The supervisor mails `body` to the lead's role.
    fn mail(&self, body: &str, wake: bool) {
        let mut args = vec!["mailbox", "send"];
        if wake {
            args.push("--wake");
        }
        args.extend(["--to", LEAD_ROLE, body]);
        let sent = self
            .scene
            .run(&self.scene.main(), Some(LEAD_SUPERVISOR), &args, b"");
        assert_eq!(sent.status.code(), Some(0), "{sent:?}");
    }
}

impl Drop for Lead {
    fn drop(&mut self) {
        let _ = Command::new("chmod")
            .args(["-R", "u+rwx"])
            .arg(self.view.join(".fgos/runtime"))
            .status();
    }
}

// The lead's whole mail path, with no writable record of its own: its hook binds the session through the socket
// (a real `session bind session`), a host step is parked on the supervisor, the supervisor mails the result to
// the lead's role before the lead ever ran a mail verb, and the lead's next hook drains it through the socket.
#[test]
fn a_lead_without_a_writable_record_binds_through_the_socket_and_reads_the_mail_its_supervisor_sends_to_its_role(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_lead_without_a_writable_record_binds_through_the_socket_and_reads_the_mail_its_supervisor_sends_to_its_role: running under the fgOS gate");
        return;
    }
    let lead = Lead::start("lead-round-trip");
    let first = lead.hook("post-tool-use", &post_tool_use());
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    assert!(first.stdout.is_empty(), "{first:?}");
    // The bind moved the role to the lead's agent session, with its CLI profile.
    let bound = fgos_identity::directory::resolve(
        &lead.root,
        LEAD_ROLE,
        &fgos_process::facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .unwrap();
    assert_eq!(bound.cli.as_str(), "claude");
    assert_eq!(bound.ids.unwrap().cli_session.unwrap().id, WRITER);

    // The lead parks a host step on its supervisor.
    let args = serde_json::json!({"argv": ["supervisor", "raise", "--kind", "coordination-help", "--ref", "host-step-1", "--reason", "run the host step", "--json"]});
    let parked = fgos_run_supervisor::head_client::request_head(
        &lead.host.socket,
        "fgos",
        &args,
        "lead-raise",
        std::time::Duration::from_secs(30),
    );
    assert!(parked.is_ok(), "{parked:?}");

    // The supervisor mails the result to the lead's role: the lead never ran a mail verb.
    lead.mail("host step done", false);

    let second = lead.hook("post-tool-use", &post_tool_use());
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    let text = String::from_utf8_lossy(&second.stdout);
    assert!(text.contains("additionalContext"), "{second:?}");
    assert!(text.contains("host step done"), "{second:?}");
    assert!(lead.scene.mail_states().contains(&"offered".to_string()));
    // Delivered once.
    let third = lead.hook("post-tool-use", &post_tool_use());
    assert!(third.stdout.is_empty(), "{third:?}");
}

// Each mail is claimed only up to the bound a tool-call checkpoint shows inline, so a reply is never larger than
// what one socket answer carries and nothing claimed is refused: the rest stays unclaimed for the next hook.
#[test]
fn a_lead_drains_several_large_mails_over_consecutive_hooks_through_the_socket_and_loses_none() {
    let lead = Lead::start("lead-large-bodies");
    let bind = lead.hook("post-tool-use", &post_tool_use());
    assert_eq!(bind.status.code(), Some(0), "{bind:?}");
    let markers = ["alpha", "bravo", "charlie", "delta", "echo"];
    for marker in markers {
        lead.mail(&format!("{marker} {}", "x".repeat(5000)), false);
    }
    let mut delivered = String::new();
    for _ in 0..markers.len() + 1 {
        let out = lead.hook("post-tool-use", &post_tool_use());
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(out.stdout.len() < 20_000, "{}", out.stdout.len());
        delivered.push_str(&String::from_utf8_lossy(&out.stdout));
    }
    for marker in markers {
        let frames = delivered.matches(&format!("{marker} xxxx")).count();
        assert_eq!(frames, 1, "{marker} was delivered {frames} times");
    }
    assert!(
        lead.scene.mail_states().iter().all(|s| s == "offered"),
        "{:?}",
        lead.scene.mail_states()
    );
}

// A head that has mail neither pending nor owed costs no round trip on the supervisor's host.
#[test]
fn a_lead_with_no_mail_pending_does_not_ask_the_socket_at_a_tool_call() {
    let lead = Lead::start("lead-no-mail");
    let bind = lead.hook("post-tool-use", &post_tool_use());
    assert_eq!(bind.status.code(), Some(0), "{bind:?}");
    lead.mail("seen", false);
    let seen = lead.hook("post-tool-use", &post_tool_use());
    assert!(String::from_utf8_lossy(&seen.stdout).contains("seen"));
    lead.show_record_read_only();
    let counting = lead.scene.root.join("counting.sock");
    let listener = std::os::unix::net::UnixListener::bind(&counting).unwrap();
    listener.set_nonblocking(true).unwrap();
    let out = lead.hook_through("post-tool-use", &post_tool_use(), &counting);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(
        listener.accept().is_err(),
        "the hook asked the socket with no mail pending"
    );
}

// The Stop block through the door counts its blocks in the record the local drain counts in, and stops blocking
// at the configured maximum.
#[test]
fn a_lead_stop_through_the_socket_blocks_at_most_the_configured_times_in_a_row() {
    let lead = Lead::start("lead-stop-cap");
    let stop =
        fs::read(repo_root().join("packages/mailbox/contracts/fixtures/hooks/claude/stop.json"))
            .unwrap();
    // The same Stop of the same session, continued after a block: the later Stops of one run.
    let mut continued: serde_json::Value = serde_json::from_slice(&stop).unwrap();
    continued["stop_hook_active"] = serde_json::json!(true);
    let continued = continued.to_string().into_bytes();
    let bind = lead.hook("post-tool-use", &post_tool_use());
    assert_eq!(bind.status.code(), Some(0), "{bind:?}");
    let max = 3;
    for turn in 0..max {
        lead.mail(&format!("wake number {turn}"), true);
        let payload = if turn == 0 { &stop } else { &continued };
        let out = lead.hook("stop", payload);
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains(&format!("wake number {turn}")), "{out:?}");
    }
    lead.mail("wake beyond the cap", true);
    let capped = lead.hook("stop", &continued);
    assert_eq!(capped.status.code(), Some(0), "{capped:?}");
    assert!(capped.stdout.is_empty(), "{capped:?}");
    assert_eq!(
        lead.scene.mail_states().last().map(String::as_str),
        Some("recorded"),
        "the mail past the cap stays pending"
    );
}

// Pending wakes beyond what one socket answer carries are claimed a few at a time: each Stop shows the oldest that
// fit, the rest stays unclaimed for the next Stop, and none is refused as too large or lost.
#[test]
fn a_lead_stop_through_the_socket_shows_quote_heavy_wakes_over_consecutive_stops_and_loses_none() {
    let lead = Lead::start("lead-stop-large");
    let stop =
        fs::read(repo_root().join("packages/mailbox/contracts/fixtures/hooks/claude/stop.json"))
            .unwrap();
    let mut continued: serde_json::Value = serde_json::from_slice(&stop).unwrap();
    continued["stop_hook_active"] = serde_json::json!(true);
    let continued = continued.to_string().into_bytes();
    let bind = lead.hook("post-tool-use", &post_tool_use());
    assert_eq!(bind.status.code(), Some(0), "{bind:?}");
    let markers = ["alpha", "bravo", "charlie"];
    for marker in markers {
        lead.mail(&format!("{marker} {}", "\"".repeat(16 * 1024 - 8)), true);
    }
    let mut delivered = String::new();
    for turn in 0..markers.len() {
        let out = lead.hook("stop", if turn == 0 { &stop } else { &continued });
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(out.stdout.len() < 60_000, "{}", out.stdout.len());
        delivered.push_str(&String::from_utf8_lossy(&out.stdout));
    }
    for marker in markers {
        assert!(delivered.contains(marker), "{marker} was never shown");
    }
    assert!(
        lead.scene.mail_states().iter().all(|s| s == "offered"),
        "{:?}",
        lead.scene.mail_states()
    );
}

/// One mail as the link hands it to beta: the item message-bus gives `deliver`.
fn link_item(payload: &serde_json::Value, from: &str, body: Option<&str>) -> serde_json::Value {
    let mut item = serde_json::json!({ "payload": payload, "ts": payload["sentAt"] });
    if let Some(body) = body {
        item["body"] = body.into();
    }
    serde_json::json!({
        "v": 1, "id": format!("i-{}", payload["id"].as_str().unwrap()), "channel": "mail",
        "from": from, "createdAtMs": 1, "deadlineMs": 2, "body": item,
    })
}

/// `deliver --channel mail` on `scene`'s project; each answer's word and code, in order.
fn deliver_mail(scene: &Scene, items: &[serde_json::Value]) -> Vec<(String, Option<String>)> {
    let main = scene.main();
    let input: String = items.iter().map(|item| format!("{item}\n")).collect();
    let out = scene.run(
        &main,
        None,
        &[
            "internal",
            "message-bus",
            "deliver",
            "--channel",
            "mail",
            "--dir",
            main.to_str().unwrap(),
        ],
        input.as_bytes(),
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| {
            let answer: serde_json::Value = serde_json::from_str(line).unwrap();
            (
                answer["answer"].as_str().unwrap().to_owned(),
                answer["code"].as_str().map(str::to_owned),
            )
        })
        .collect()
}

fn word(answer: &str) -> (String, Option<String>) {
    (answer.to_owned(), None)
}

fn refused(code: &str) -> (String, Option<String>) {
    ("refused".to_owned(), Some(code.to_owned()))
}

fn snapshot_of(scene: &Scene) -> serde_json::Value {
    serde_json::from_slice(&fs::read(scene.mailbox_dir().join("record/snapshot.json")).unwrap())
        .unwrap()
}

/// Where the read of the shared log stands, which only that read may move.
fn read_position(scene: &Scene) -> (serde_json::Value, serde_json::Value) {
    let remote = snapshot_of(scene)["remote"].clone();
    (remote["baselined"].clone(), remote["cursor"].clone())
}

fn mail_count(scene: &Scene) -> usize {
    snapshot_of(scene)["messages"].as_array().unwrap().len()
}

fn configure(scene: &Scene, config: &str) {
    fs::write(scene.main().join(".fgos/config.json"), config).unwrap();
}

/// A hundred mails from ten senders taken over the link stay one each when Git brings the same
/// events: the ids outlive `counters.maxKeys`, and the link moves neither cursor nor baseline.
#[test]
fn a_hundred_mails_taken_over_the_link_are_not_taken_again_from_git_and_move_no_cursor() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    configure(
        &cross.beta,
        r#"{"mailbox":{"crossMachine":{"enabled":true},"counters":{"maxKeys":1},"queue":{"cap":200}}}"#,
    );
    let alpha = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let now = fgos_identity::text::iso_utc_now();
    let items: Vec<serde_json::Value> = (0..100)
        .map(|n| {
            let from = format!("{alpha}/s{}", n % 10);
            let payload = signed_mail(
                &cross,
                &format!("m{n}"),
                &from,
                &Mail::Inline("hi"),
                &now,
                &cross.alpha_root,
            );
            append_payload(&cross, payload.clone());
            link_item(&payload, &alpha, None)
        })
        .collect();

    let before = read_position(&cross.beta);
    let answers = deliver_mail(&cross.beta, &items);
    assert_eq!(answers, vec![word("received"); 100]);
    assert_eq!(mail_count(&cross.beta), 100);
    assert_eq!(read_position(&cross.beta), before);

    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    assert_eq!(mail_count(&cross.beta), 100);
    assert_ne!(read_position(&cross.beta), before, "Git read them");
    assert!(snapshot_of(&cross.beta)["remote"]
        .get("refusals")
        .is_none_or(|r| r == &serde_json::json!([])));
    // Git first, then the link: the record holds it, so the sender hears it arrived.
    assert_eq!(
        deliver_mail(&cross.beta, &items[..3]),
        vec![word("received"); 3]
    );
    assert_eq!(mail_count(&cross.beta), 100);
}

#[test]
fn a_mail_arriving_by_link_and_by_git_at_once_is_recorded_once() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    let alpha = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let payload = signed_mail(
        &cross,
        "both",
        &format!("{alpha}/s1"),
        &Mail::Inline("hi"),
        &fgos_identity::text::iso_utc_now(),
        &cross.alpha_root,
    );
    append_payload(&cross, payload.clone());
    sync_child(&cross.alpha);
    let item = [link_item(&payload, &alpha, None)];
    std::thread::scope(|scope| {
        let links: Vec<_> = (0..3)
            .map(|_| scope.spawn(|| deliver_mail(&cross.beta, &item)))
            .collect();
        sync_child(&cross.beta);
        for link in links {
            let answers = link.join().unwrap();
            assert!(
                answers == [word("received")] || answers == [word("not-ready")],
                "{answers:?}"
            );
        }
    });
    assert_eq!(mail_count(&cross.beta), 1);
}

/// What the link cannot judge records nothing, so the Git copy is judged as without a link; what
/// it refuses before the record records nothing either; a refusal by the record is remembered.
#[test]
fn a_link_mail_that_cannot_or_must_not_be_taken_leaves_the_record_as_it_was() {
    let cross = two_machines();
    let alpha = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let from = format!("{alpha}/s1");
    let now = fgos_identity::text::iso_utc_now();
    let at = |offset: i64| {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        fgos_identity::text::iso_utc(secs.saturating_add_signed(offset), 0)
    };
    let mail = |id: &str, mail: &Mail<'_>, sent_at: &str| {
        signed_mail(&cross, id, &from, mail, sent_at, &cross.alpha_root)
    };
    let plain = mail("plain", &Mail::Inline("hi"), &now);
    let item = link_item(&plain, &alpha, None);
    let remote = || snapshot_of(&cross.beta)["remote"].clone();
    let untouched = remote();
    let one = |item: serde_json::Value| deliver_mail(&cross.beta, &[item]).remove(0);

    assert_eq!(one(item.clone()), refused("remote-unconfirmed"));
    confirm_alpha_on_beta(&cross);

    assert_eq!(
        one(link_item(&plain, "another-machine", None)),
        refused("remote-signature")
    );
    let mut elsewhere = plain.clone();
    elsewhere["to"]["machine"] = "another-machine".into();
    assert_eq!(
        one(link_item(&elsewhere, &alpha, None)),
        refused("remote-signature"),
        "the addressee is signed"
    );
    let stale = mail("stale", &Mail::Inline("hi"), &at(-90_000));
    assert_eq!(
        one(link_item(&stale, &alpha, None)),
        refused("remote-stale")
    );
    let ahead = mail("ahead", &Mail::Inline("hi"), &at(900));
    assert_eq!(one(link_item(&ahead, &alpha, None)), word("not-ready"));
    let held = mail("held", &Mail::BodyRef("kept beside"), &now);
    assert_eq!(
        one(link_item(&held, &alpha, Some("kept Beside"))),
        refused("remote-malformed")
    );
    assert_eq!(
        one(link_item(&held, &alpha, None)),
        refused("remote-malformed")
    );

    configure(
        &cross.beta,
        r#"{"mailbox":{"crossMachine":{"enabled":false}}}"#,
    );
    assert_eq!(one(item.clone()), word("not-ready"));
    configure(
        &cross.beta,
        r#"{"mailbox":{"crossMachine":{"enabled":true}}}"#,
    );
    assert_eq!(remote(), untouched);
    assert_eq!(mail_count(&cross.beta), 0);

    let snapshot_path = cross.beta.mailbox_dir().join("record/snapshot.json");
    let mut fresh = snapshot_of(&cross.beta);
    fresh["remote"]["baselined"] = false.into();
    fs::write(&snapshot_path, serde_json::to_vec(&fresh).unwrap()).unwrap();
    assert_eq!(one(item.clone()), word("not-ready"));
    assert_eq!(snapshot_of(&cross.beta)["remote"]["baselined"], false);
    fresh["remote"]["baselined"] = true.into();
    fs::write(&snapshot_path, serde_json::to_vec(&fresh).unwrap()).unwrap();

    assert_eq!(
        one(link_item(&held, &alpha, Some("kept beside"))),
        word("received")
    );
    // The record's own refusal: said once, then the id is known and holds nothing.
    let big = mail("big", &Mail::Inline(&"x".repeat(2049)), &now);
    let big = link_item(&big, &alpha, None);
    assert_eq!(one(big.clone()), refused("too-large"));
    assert_eq!(one(big), word("already-judged"));
    assert_eq!(mail_count(&cross.beta), 1);
}

#[test]
fn a_link_mail_naming_a_machine_that_did_not_send_it_pins_no_machine() {
    let cross = two_machines();
    let alpha = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let from = format!("{alpha}/s1");
    let now = fgos_identity::text::iso_utc_now();
    let signed = signed_mail(
        &cross,
        "made-up",
        &from,
        &Mail::Inline("hi"),
        &now,
        &cross.alpha_root,
    );
    let pins = || {
        fgos_identity::pins::list(&cross.beta_root)
            .unwrap()
            .into_iter()
            .map(|pin| pin.machine_id)
            .collect::<Vec<_>>()
    };
    let before = pins();

    // The made-up id in the sender and the signature, then in the signature alone.
    let mut both = signed.clone();
    both["from"]["machine"] = "made-up-machine".into();
    both["from"]["id"] = "made-up-machine/s1".into();
    both["sig"]["machineId"] = "made-up-machine".into();
    let mut signature_only = signed.clone();
    signature_only["sig"]["machineId"] = "made-up-machine".into();
    for payload in [both, signature_only] {
        let item = link_item(&payload, &alpha, None);
        assert_eq!(
            deliver_mail(&cross.beta, &[item]),
            [refused("remote-signature")]
        );
    }
    assert_eq!(pins(), before);
}

/// A machine that holds 1,024 ids is left to Git by the link; at 4,096 its Git mail waits in the
/// log with the cursor before it. Another machine's ids never count against it.
#[test]
fn a_machine_at_its_id_limit_waits_and_no_other_machine_does() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    let alpha = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let snapshot_path = cross.beta.mailbox_dir().join("record/snapshot.json");
    let hold_ids = |machine: &str, count: usize| {
        let mut snapshot = snapshot_of(&cross.beta);
        let at = snapshot["last_now"].clone();
        let seen = snapshot["remote"]["seen"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let mut seen: serde_json::Map<_, _> = seen
            .into_iter()
            .filter(|(key, _)| !key.starts_with(&format!("{machine}\n")))
            .collect();
        for n in 0..count {
            seen.insert(format!("{machine}\nold{n}"), at.clone());
        }
        snapshot["remote"]["seen"] = seen.into();
        fs::write(&snapshot_path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
    };
    let payload = |id: &str| {
        signed_mail(
            &cross,
            id,
            &format!("{alpha}/s1"),
            &Mail::Inline("hi"),
            &fgos_identity::text::iso_utc_now(),
            &cross.alpha_root,
        )
    };

    hold_ids("other-machine", 4096);
    hold_ids(&alpha, 1023);
    let first = link_item(&payload("first"), &alpha, None);
    assert_eq!(deliver_mail(&cross.beta, &[first]), [word("received")]);
    let second = payload("second");
    assert_eq!(
        deliver_mail(&cross.beta, &[link_item(&second, &alpha, None)]),
        [word("not-ready")]
    );
    append_payload(&cross, second);
    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    assert_eq!(mail_count(&cross.beta), 2, "Git still takes it");

    hold_ids(&alpha, 4096);
    append_payload(&cross, payload("third"));
    sync_child(&cross.alpha);
    let before = read_position(&cross.beta);
    let said = sync_child_said(&cross.beta);
    assert!(said.contains("holds 4096 ids"), "{said}");
    assert_eq!(mail_count(&cross.beta), 2);
    assert_eq!(read_position(&cross.beta), before);
    hold_ids(&alpha, 0);
    sync_child(&cross.beta);
    assert_eq!(mail_count(&cross.beta), 3);
}

/// Over the link a wake takes effect only for a confirmed machine.
#[test]
fn a_wake_over_the_link_needs_a_confirmed_machine() {
    let cross = two_machines();
    configure(
        &cross.beta,
        r#"{"mailbox":{"crossMachine":{"enabled":true},"remote":{"requireConfirmed":false}}}"#,
    );
    let alpha = fgos_identity::machine::read(&cross.alpha_root).unwrap();
    let beta = fgos_identity::machine::read(&cross.beta_root).unwrap();
    let wake = |id: &str| {
        let from = format!("{alpha}/s1");
        let mut payload = serde_json::json!({
            "v": 2, "id": id, "from": { "id": from, "machine": alpha },
            "to": { "id": cross.target, "machine": beta }, "kind": "message", "body": "hi",
            "sentAt": fgos_identity::text::iso_utc_now(), "wake": true,
        });
        let canonical = fgos_canonical_json::canonical_json(&payload).unwrap();
        let signature = fgos_identity::signing::sign(
            &cross.alpha_root,
            format!("fgos-mailbox-message/2\n{canonical}").as_bytes(),
        )
        .unwrap();
        payload["sig"] = serde_json::to_value(signature).unwrap();
        link_item(&payload, &alpha, None)
    };
    assert_eq!(
        deliver_mail(&cross.beta, &[wake("seen")]),
        [word("received")]
    );
    confirm_alpha_on_beta(&cross);
    assert_eq!(
        deliver_mail(&cross.beta, &[wake("confirmed")]),
        [word("received")]
    );
    assert_eq!(
        recorded_wakes(&cross.beta),
        vec![(false, false), (true, true)]
    );
}

/// The sender shows a mail the other machine answered `received` as received until a settlement
/// says more, and only an answer from the machine it went to counts.
#[test]
fn an_answer_over_the_link_shows_a_send_as_received_until_its_settlement() {
    let cross = two_machines();
    confirm_alpha_on_beta(&cross);
    let out = alpha_send(&cross, &["over the link"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let sent = sent_events(&cross.alpha_root, &cross.alpha.main()).remove(0);
    let beta = fgos_identity::machine::read(&cross.beta_root).unwrap();
    // No message-bus runs here, so the receipt the send would have written is written for it.
    let sent_at = fgos_identity::text::iso_utc_secs(sent["sentAt"].as_str().unwrap()).unwrap();
    fs::write(
        cross.alpha.mailbox_dir().join("link-receipts.json"),
        serde_json::json!([{
            "id": sent["id"], "item": "i-1", "machine": beta, "sentAtMs": sent_at * 1000,
        }])
        .to_string(),
    )
    .unwrap();
    let status = || {
        let out = cross.alpha.run(
            &cross.alpha.main(),
            Some("sender-a"),
            &["mailbox", "status", "--json"],
            b"",
        );
        let status: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        (
            status["data"]["crossMachine"]["recent"][0]["answer"]["state"].clone(),
            status["data"]["linkReceipts"]["answered"].clone(),
        )
    };
    let answer = |from: &str| {
        serde_json::json!({
            "v": 1, "id": "a-1", "channel": "mail", "from": from, "createdAtMs": 1,
            "deadlineMs": 2, "body": { "id": "i-1", "answer": "received" },
        })
    };
    assert_eq!(
        deliver_mail(&cross.alpha, &[answer("another-machine")]),
        [word("done")]
    );
    assert_eq!(status(), ("none".into(), 0.into()));
    assert_eq!(deliver_mail(&cross.alpha, &[answer(&beta)]), [word("done")]);
    assert_eq!(status(), ("received".into(), 1.into()));

    sync_child(&cross.alpha);
    sync_child(&cross.beta);
    let frame = cross.beta.claude_hook("post-tool-use", &post_tool_use());
    assert_eq!(frame.status.code(), Some(0), "{frame:?}");
    sync_child(&cross.beta);
    sync_child(&cross.alpha);
    assert_eq!(status(), ("offered".into(), 1.into()));
}

/// Alpha's clone gets an activated release whose host is this build, which may then convert the store and take it
/// back.
fn activate_this_build(cross: &Cross) -> PathBuf {
    let digest = "a".repeat(64);
    let bin = cross
        .alpha_root
        .join(format!("releases/sha256-{digest}/bin"));
    fs::create_dir_all(&bin).unwrap();
    let host = bin.join("fgos");
    fs::copy(fgos_bin(), &host).unwrap();
    let installation = cross.alpha.main().join(".fgos/installation");
    fs::create_dir_all(&installation).unwrap();
    fs::write(
        installation.join("activation.json"),
        format!(r#"{{"status":"ready","artifactDigest":"sha256:{digest}"}}"#),
    )
    .unwrap();
    host
}

/// `program` in alpha's checkout with the environment of alpha's own commands; whether it succeeded and all it
/// printed.
fn alpha_runs(cross: &Cross, program: &Path, args: &[&str], stdin: &[u8]) -> (bool, String) {
    await_detached_syncs(&cross.alpha);
    let like = cross.alpha.command(&cross.alpha.main(), Some("sender-a"));
    let mut run = Command::new(program);
    run.env_clear()
        .current_dir(cross.alpha.main())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in like.get_envs() {
        if let Some(value) = value {
            run.env(name, value);
        }
    }
    let mut child = run.spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin);
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn alpha_ok(cross: &Cross, program: &Path, args: &[&str], stdin: &[u8]) -> String {
    let (ok, said) = alpha_runs(cross, program, args, stdin);
    assert!(ok, "{args:?}: {said}");
    said
}

fn claim_as(cross: &Cross, program: &Path, id: &str) {
    let topic = cross.alpha.main().join("plans/discussions").join(id);
    fs::create_dir_all(&topic).unwrap();
    fs::write(topic.join("DISCUSSION.md"), "x\n").unwrap();
    let target = format!("discussion:{id}");
    alpha_ok(
        cross,
        program,
        &["backlog", "claim", &target, "--holder", "shaper"],
        b"",
    );
}

/// The way back run by this build's own verb, with this program's ref families, leaves claims, mail bodies and the
/// store usable by the previous release's program. Needs an installed release:
/// `FGOS_PREVIOUS_RELEASE=<release dir> cargo test -p fgos --test all previous_release -- --ignored`.
/// Everything runs in scratch repositories with a home and state of their own.
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn the_previous_release_claims_and_sends_mail_bodies_again_after_the_way_back() {
    let previous = PathBuf::from(
        std::env::var_os("FGOS_PREVIOUS_RELEASE").expect("FGOS_PREVIOUS_RELEASE names the release"),
    )
    .join("bin/fgos");
    let cross = two_machines();
    turn_on_body_ref(&cross);
    let this = fgos_bin();
    let send = |program: &Path, body: &str| {
        alpha_runs(
            &cross,
            program,
            &["mailbox", "send", "--to", &cross.target, body],
            b"",
        )
    };
    let on_remote = |body: &str| remote_body(&cross, &sha256_hex(body)).as_deref() == Some(body);

    // This build's claim and mail body leave records under its own locks.
    claim_as(&cross, &this, "ds-before");
    let (ok, said) = send(&this, "sent before the conversion");
    assert!(ok, "{said}");
    assert!(on_remote("sent before the conversion"));

    let host = activate_this_build(&cross);
    let converted = alpha_ok(&cross, &host, &["internal", "store", "convert"], b"");
    assert!(converted.contains(r#""result":"converted""#), "{converted}");
    let (ok, said) = send(&previous, "refused while converted");
    assert!(!ok, "{said}");
    assert!(!on_remote("refused while converted"), "{said}");
    println!("converted, previous send: {}", said.trim());

    let back = alpha_ok(
        &cross,
        &host,
        &["events", "revert-conversion", "--json"],
        b"",
    );
    println!("way back: {}", back.trim());
    let answered: serde_json::Value = serde_json::from_str(&back).unwrap();
    assert_eq!(
        answered["data"]["leftChains"],
        serde_json::json!([]),
        "{back}"
    );
    fs::remove_file(
        cross
            .alpha
            .main()
            .join(".fgos/installation/activation.json"),
    )
    .unwrap();

    let (ok, said) = send(&previous, "sent after the way back");
    assert!(ok, "{said}");
    assert!(on_remote("sent after the way back"), "{said}");
    assert!(on_remote("sent before the conversion"));
    claim_as(&cross, &previous, "ds-after");
    // The claim made before the conversion still holds for the previous release.
    let (ok, said) = alpha_runs(
        &cross,
        &previous,
        &[
            "backlog",
            "claim",
            "discussion:ds-before",
            "--holder",
            "shaper",
        ],
        b"",
    );
    assert!(!ok && said.contains("held-claimed"), "{said}");
    let row = r#"{"title":"added by the previous release","why":"w","doneWhen":"d","notes":"n","area":"a"}"#;
    alpha_ok(
        &cross,
        &previous,
        &["backlog", "add", "--input", "-"],
        row.as_bytes(),
    );
    alpha_ok(&cross, &previous, &["events", "sync"], b"");
    alpha_ok(&cross, &previous, &["doctor", "--fix"], b"");
    let out = cross.alpha.root.join("export");
    alpha_ok(
        &cross,
        &previous,
        &["events", "export", "--out", out.to_str().unwrap()],
        b"",
    );
    let events = fs::read_to_string(out.join("events.jsonl")).unwrap();
    assert!(events.contains("added by the previous release"));
}

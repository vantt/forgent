//! The native `hook main-checkout-delete-guard` kind as a process: it reads each CLI's payload and answers in its
//! protocol. One wiring proof; which commands are refused is owned by `packages/git/rust/tests/delete_guard.rs`
//! over the recorded vectors, and a panicking verdict by the wiring module's own unit test.
#![cfg(unix)]

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const INCIDENT: &str =
    "cd /nonexistent/forgent-worktrees/x && npm ci; git status --porcelain --ignored | grep '^!!' | xargs rm -rf";
const SPLIT_LIST: &str = "IDS=\"a b c\"; for i in $IDS; do echo \"$i\"; done";

/// A main checkout (`.git` and `.fgos` directories) and a plain directory, removed on drop.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(name: &str) -> Self {
        let dir = fgos_process::test_support::temp_dir().join(format!(
            "fgos-delete-guard-hook-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        for sub in ["main/.git", "main/.fgos", "plain"] {
            fs::create_dir_all(dir.join(sub)).unwrap();
        }
        Self {
            root: fs::canonicalize(dir).unwrap(),
        }
    }

    fn dir(&self, name: &str) -> String {
        self.root.join(name).display().to_string()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn hook(payload: &str, flags: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .args(["hook", "main-checkout-delete-guard"])
        .args(flags)
        .env("HOME", "/nonexistent-home")
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn status(payload: Value, flags: &[&str]) -> i32 {
    hook(&payload.to_string(), flags).status.code().unwrap()
}

#[test]
fn the_standard_form_refuses_with_exit_2_and_lets_other_calls_through() {
    let scene = Scene::new("standard");
    let main = scene.dir("main");
    let refused = hook(
        &json!({ "tool_name": "Bash", "tool_input": { "command": INCIDENT }, "cwd": main })
            .to_string(),
        &[],
    );
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert_eq!(refused.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("fgos worktree remove <path> --delivered-to <ref> --discard-ignored"),
        "{stderr}"
    );
    assert!(stderr.contains("git -C <linked-worktree>") && refused.stdout.is_empty());
    let argv = json!({ "tool_name": "Bash", "tool_input": { "command": ["bash", "-lc", "git clean -fdx"] }, "cwd": main });
    assert_eq!(status(argv, &[]), 2, "a Codex argv command is unwrapped");
    for allowed in [
        json!({ "tool_name": "Bash", "tool_input": { "command": "rm sc.log" }, "cwd": main }),
        json!({ "tool_name": "Read", "tool_input": { "file_path": "x" }, "cwd": main }),
        json!({}),
    ] {
        assert_eq!(status(allowed, &[]), 0);
    }
    let garbage = hook("not json", &[]);
    assert_eq!(
        (
            garbage.status.code(),
            garbage.stdout.len(),
            garbage.stderr.len()
        ),
        (Some(0), 0, 0),
        "fails open"
    );
}

#[test]
fn the_agy_form_answers_a_json_decision_on_stdout() {
    let scene = Scene::new("agy");
    let call = |line: &str| {
        let payload = json!({ "toolCall": { "name": "run_command", "args": { "CommandLine": line } }, "workspacePaths": [scene.dir("main")] });
        let out = hook(&payload.to_string(), &["--format=agy"]);
        assert_eq!(out.status.code(), Some(0));
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    assert_eq!(call(INCIDENT)["decision"], "deny");
    assert_eq!(call("ls")["decision"], "allow");
    let garbage = hook("not json", &["--format=agy"]);
    assert_eq!(
        String::from_utf8_lossy(&garbage.stdout),
        "{\"decision\":\"allow\"}\n",
        "fails open in its own format"
    );
}

#[test]
fn the_codex_row_judges_the_zsh_traps_from_the_payloads_shell_and_no_other_row_does() {
    let scene = Scene::new("traps");
    let plain = scene.dir("plain");
    let codex = |extra: Value| {
        let mut payload = json!({ "session_id": "s", "hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": { "command": SPLIT_LIST }, "cwd": plain });
        for (k, v) in extra.as_object().unwrap() {
            payload[k] = v.clone();
        }
        payload
    };
    let refused = hook(
        &codex(json!({ "shell": "/usr/bin/zsh" })).to_string(),
        &["--cli=codex"],
    );
    assert_eq!(refused.status.code(), Some(2), "codex row under zsh");
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(
        stderr.contains("word-splitting trap:") && stderr.contains("array"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("Safe doors"),
        "a trap refusal omits the mass-delete paragraph"
    );
    assert_eq!(
        status(codex(json!({ "shell": "/usr/bin/bash" })), &["--cli=codex"]),
        0,
        "codex row under bash"
    );
    assert_eq!(
        status(codex(json!({ "shell": "/usr/bin/zsh" })), &[]),
        0,
        "no --cli: a pinned CLI"
    );
    let shell_path = json!({ "tool_name": "Bash", "tool_input": { "command": SPLIT_LIST, "shell_path": "/bin/zsh" }, "cwd": plain });
    assert_eq!(
        status(shell_path, &["--cli=codex"]),
        2,
        "the tool input's shell_path names the shell"
    );
    let argv = json!({ "tool_name": "Bash", "tool_input": { "command": ["/bin/zsh", "-lc", SPLIT_LIST] }, "cwd": plain });
    assert_eq!(
        status(argv, &["--cli=codex"]),
        2,
        "the argv's program names the shell"
    );
    let argv_bash = json!({ "tool_name": "Bash", "tool_input": { "command": ["bash", "-lc", SPLIT_LIST] }, "cwd": plain });
    assert_eq!(
        status(argv_bash, &["--cli=codex"]),
        0,
        "a bash argv is not trapped"
    );
    let agy = json!({ "toolCall": { "name": "run_command", "args": { "CommandLine": SPLIT_LIST, "Cwd": plain, "shell": "/usr/bin/zsh" } } });
    let out = hook(&agy.to_string(), &["--format=agy"]);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("\"allow\""),
        "agy runs bash: not trapped"
    );
}

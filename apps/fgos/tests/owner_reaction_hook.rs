//! The `hook owner-reaction` kind as a process: which prompts record an owner-communication friction, that the
//! owner's words and the agent message they answer reach only the private detail store, and that the hook exits 0
//! with empty streams on every path. Where the private store keeps its text and how `friction show` reads it is owned
//! by `packages/observe/rust/src/private_detail.rs`.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const AGENT_MESSAGE: &str = "Asked OPC to handle question 2";

fn project(tag: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-owner-reaction-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".fgos")).unwrap();
    let transcript = [
        r#"{"type":"user","message":{"content":"what now"}}"#.to_owned(),
        serde_json::json!({"type": "assistant", "message": {"content": [{"type": "text", "text": AGENT_MESSAGE}]}})
            .to_string(),
    ];
    fs::write(dir.join("transcript.jsonl"), transcript.join("\n") + "\n").unwrap();
    dir
}

fn hook(dir: &Path, prompt: &str) -> Output {
    let payload = serde_json::json!({
        "session_id": "s-owner",
        "prompt": prompt,
        "transcript_path": dir.join("transcript.jsonl"),
        "hook_event_name": "UserPromptSubmit",
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .args(["hook", "owner-reaction", "--event", "user-prompt-submit"])
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// Every line of every file under `dir`, or none when it does not exist.
fn lines_under(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                lines_under(&path)
            } else {
                let text = fs::read_to_string(&path).unwrap_or_default();
                text.lines().map(str::to_owned).collect()
            }
        })
        .collect()
}

fn frictions(dir: &Path) -> Vec<serde_json::Value> {
    lines_under(&dir.join(".fgos/observe/records"))
        .iter()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| record["kind"] == "fgos.friction.recorded")
        .collect()
}

fn assert_silent_exit_0(out: &Output) {
    assert_eq!(
        (
            out.status.code(),
            out.stdout.as_slice(),
            out.stderr.as_slice()
        ),
        (Some(0), &b""[..], &b""[..]),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn an_owner_asking_back_records_one_owner_communication_friction_whose_words_reach_only_the_private_store(
) {
    let dir = project("asked-back");
    assert_silent_exit_0(&hook(&dir, "khoan, cái này là gì"));
    let recorded = frictions(&dir);
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    let attrs = &recorded[0]["attrs"];
    assert_eq!(attrs["fgos.friction.layer"], "owner-communication");
    assert_eq!(attrs["fgos.friction.class"], "unexplained-id");
    assert_eq!(attrs["fgos.friction.kind"], "awkward");
    assert_eq!(attrs["fgos.friction.producer"], "owner-reaction-hook");
    assert_eq!(recorded[0]["subject"]["id"], "s-owner");
    let records = lines_under(&dir.join(".fgos/observe/records")).join("\n");
    for private in ["khoan", "là gì", AGENT_MESSAGE] {
        assert!(
            !records.contains(private),
            "{private:?} reached the records store"
        );
    }
    let stored = lines_under(&dir.join(".fgos/observe/private")).join("\n");
    assert!(
        stored.contains("khoan, cái này là gì") && stored.contains(AGENT_MESSAGE),
        "{stored}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_neutral_prompt_records_nothing_even_where_a_signal_phrase_is_inside_a_longer_word() {
    let dir = project("neutral");
    // "hai" holds the T3 phrase "ai" inside a word.
    assert_silent_exit_0(&hook(&dir, "thêm hai test cho phần này"));
    assert!(frictions(&dir).is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_store_that_cannot_be_written_still_exits_0_with_empty_streams() {
    use std::os::unix::fs::PermissionsExt;
    let dir = project("unwritable");
    let fgos = dir.join(".fgos");
    fs::set_permissions(&fgos, fs::Permissions::from_mode(0o555)).unwrap();
    let out = hook(&dir, "khoan, cái này là gì");
    fs::set_permissions(&fgos, fs::Permissions::from_mode(0o755)).unwrap();
    assert_silent_exit_0(&out);
    assert!(frictions(&dir).is_empty());
    let _ = fs::remove_dir_all(&dir);
}

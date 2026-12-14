//! `fgos session start|stop|list` answered by the host itself (`apps/fgos/src/wiring/head_session/`). The join rules
//! of `list` are owned by the unit test in `head_session/list.rs`; this file proves the route: the host serves the verb
//! natively from the project's own placement records and Identity's directory.
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fgos-head-session-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn fgos(project: &Path, state: &Path, args: &[&str]) -> Output {
    Command::new(fgos_bin())
        .args(args)
        .current_dir(project)
        .env("FGOS_STATE_HOME", state)
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .output()
        .unwrap()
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
